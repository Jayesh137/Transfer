# Transfer: iPhone → Laptop file sending (design)

Date: 2026-12-16
Status: Approved 2026-12-16. Product requirements are in `/PRD.md`, which takes precedence. One addition: Transfer is packaged as a real `Transfer.exe` / `Transfer.app` with its own icon, using PyInstaller.

## Why

Right now, the way files get from the iPhone 13 mini to the laptops is by emailing them to yourself. The last time, it was a screenshot. That takes too many steps, and then you wait for the email to arrive.

The goal is something like AirDrop that's **easy and fast**: Share → pick the laptop → the file is already there.

## Goals

- **Any file type:** send any file from the iPhone's Share menu to either laptop. That includes screenshots, photos, videos, PDFs, documents, and anything else.
  - **ThinkPad** (Windows 11)
  - **MacBook Air** (macOS)
- **Few taps:** about 3 taps per send. A screenshot should arrive in about a second.
- **Original quality:** files arrive at their original quality and format. A HEIC photo stays HEIC, and nothing is recompressed.
- **Where files go:** `Desktop/From iPhone` on each laptop, with a notification when something arrives.
- **Several at once:** if you select 5 photos and share them, all 5 arrive.
- **Receiving is off unless you turn it on.** You open **Transfer** on a laptop when you want it to receive. Nothing starts automatically at login.
- **Works on whichever network you're on.** The phone and laptop are always on the same network, but that isn't always home Wi-Fi. Sometimes it's another network or access point. Switching networks should take at most a quick one-time step, and should never require editing the Shortcut.

## Non-goals

- Sending from a laptop to the phone. That can be added later. The design doesn't rule it out, but nothing gets built for it now.
- Sending files when the phone and laptop are on different networks, or over cellular.
- Syncing or backing up the camera roll.
- Sending files between the two laptops.
- A native iOS app or an App Store app.

## Anti-goals (it has failed if any of these happen, even if it technically works)

- Anything costs money: no paid Apple developer account, paid service, or subscription.
- Files leave the local network: no cloud upload.
- Each send takes more effort than email: extra confirmations, or having to open an app on the phone first.
- Anyone else on the network can drop files onto the laptops.
- It runs in the background without you asking it to.

## Constraints

- **iPhone:** a custom app can't be installed, because free sideloading expires every 7 days. That leaves only built-in Shortcuts.
- **Network:** the phone and laptop are on the same network, but which network can vary.
- **Software available:**
  - ThinkPad: Python 3.12 is installed.
  - MacBook: `python3` is available through Apple's free Command Line Tools.
- **Cost:** everything must be free.

## Approaches considered

| | Approach | Trade-off | Decision |
|---|---|---|---|
| A | **iPhone Shortcut in the Share menu + a "Transfer" app on each laptop** | Fewest taps, fastest, original quality, fully customizable. Needs a one-time setup. | **Chosen** |
| B | A web page hosted on the laptop; upload files from Safari | No setup on the phone, but more taps per send because there's no Share menu | Rejected: it adds steps |
| C | LocalSend (an existing free app) | Nothing to build | Rejected: you wanted something built for you |

## How it works

### 1. "Transfer" app (on each laptop)

There's one small Python program, using only the standard library and nothing to install, and both laptops run the same code. On each laptop it shows up as an app called **Transfer**:

- **Windows:** a Start menu entry and/or a Desktop shortcut.
- **Mac:** `Transfer.app` in Applications, which you can keep in the Dock.

When you open it, a small window appears, built with `tkinter`, which comes with Python:

```
┌─ Transfer ──────────────────────┐
│  ThinkPad                        │
│                                  │
│  ● Receiving            [ Stop ] │
│  Network: 192.168.1.23           │
│                                  │
│  ▢▢▢  ← code to scan if the      │
│  ▢▢▢    iPhone can't find this   │
│         laptop                   │
│                                  │
│  Last: IMG_4412.HEIC  (12:04)    │
└──────────────────────────────────┘
```

**Turning receiving on and off:**

- Opening Transfer starts receiving.
- **Stop** stops receiving, and **Start** turns it back on.
- Closing the window stops receiving completely. Nothing keeps running in the background.

**While it's receiving:**

- A small local server accepts files on port `8765`.
- Each file is streamed to disk, so large videos work, and saved to `Desktop/From iPhone/` under its original filename.
- The folder is created if it doesn't exist.
- If a file with the same name is already there, the new one becomes `name (1).ext`. Nothing is overwritten.

**Security:**

- Every request must carry a secret pairing code.
- The code is created the first time Transfer runs and is stored next to the app.
- Requests without the code are rejected.

**Notifications:**

- **Windows:** a toast notification. Clicking it opens the file if that's possible; otherwise it opens the folder.
- **Mac:** a Notification Center alert.
- When several files arrive in one batch, you get a single notification ("5 files from iPhone").

**Other details:**

- The window also shows the most recently received file.
- `GET /ping` (with the code) returns the laptop's name. The Shortcut uses this to check that it's reaching the right laptop.
- **One-time setup** on each laptop:
  - Install the Start menu/Desktop shortcut or `Transfer.app`.
  - Allow the port through the firewall (Windows will ask).
  - Print the pairing code so you can enter it into the Shortcut.
  - There is **no** autostart.

### 2. iPhone Shortcut: "Transfer"

The Shortcut appears in the Share menu as **Transfer** and accepts any input: images, media, files, PDFs, text, and URLs.

**When you run it:**

1. Choose **ThinkPad** or **MacBook** from a menu.
2. Each shared item is sent to that laptop's address, along with the pairing code.
3. You see a short "Sent ✓". If it fails, you get a clear message, for example: "ThinkPad isn't receiving. Open Transfer on it."

Shared text or a URL is saved as a `.txt` file.

### 3. Finding the laptop on whichever network you're on

The Shortcut can't scan the network for devices, so it tries to reach the chosen laptop in this order:

1. **Its local network name**, for example `MacBook-Air.local`. This works on most networks without any setup. It's reliable on Mac and less dependable on Windows.
2. **The last address that worked** for that laptop. The Shortcut stores this in a small file in iCloud Drive or Files.
3. **Scan the code shown in the Transfer window.** If neither of the first two answers within about 2 seconds, the Shortcut says "Can't find ThinkPad. Scan the code on its Transfer window" and opens the camera. The QR code contains the laptop's current address. The Shortcut saves it and sends the file.

In practice, on a new network you might scan the code once. After that it just works.

Before sending, the Shortcut always confirms the laptop's identity with `/ping` and the pairing code. That way, a stale address can't send your file to some other device.

## Decided by you

- Approach A.
- Files go to `Desktop/From iPhone`.
- The app is called **Transfer**.
- Receiving is turned on manually, and nothing starts automatically.
- Only iPhone → laptop for now.
- It must work on whichever network the phone and laptop share.
- Everything must be free.

## My calls (tell me if any are wrong)

- Built in Python with only the standard library, one codebase for both laptops.
- Receiving stays on until you press Stop or close the window. It doesn't switch itself off.
- The Share menu entry is also named "Transfer".
- Port `8765`.
- A secret pairing code is required for every request.
- Duplicate filenames get `(1)` added instead of overwriting.
- Several files arriving together produce one notification.
- Shared text and URLs are saved as `.txt`.
- When the network changes, the fallback is scanning a QR code.

## Left to the builder

- **QR code generation:**
  - Python's standard library has no QR encoder.
  - Either vendor a small pure-Python encoder into the project, or find another way to make the QR code.
- **The Shortcut:** either step-by-step build instructions, or a signed `.shortcut` file made on the MacBook with `shortcuts sign`.
- **Windows toast notifications:** how to show them, and whether clicking one can open the file on each laptop.
- **Mac `Transfer.app`:** how to package a minimal bundle that launches the Python script.
- **Testing with the real phone:**
  - On home Wi-Fi and on a second network.
  - A screenshot.
  - A HEIC photo.
  - A video over 1 GB.
  - A PDF.
  - Several files at once.
  - The error message when Transfer is closed on the laptop.
- **Caveat to note:** some networks block devices from talking to each other. Guest and public Wi-Fi often do. Transfer can't work around that. The setup guide should explain the symptom and suggest using the iPhone's Personal Hotspot for the laptop as an alternative, but only if testing confirms that works.
