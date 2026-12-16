# Transfer: Product Requirements

Version: 1.0
Date: 2026-12-16
Owner: you
Design detail: `docs/superpowers/specs/2026-12-16-iphone-transfer-design.md`

## 1. Problem

Getting a file from the iPhone 13 mini onto a laptop today means emailing it to yourself:

1. Compose an email.
2. Attach the file and send it.
3. Wait for it to arrive.
4. Open the email on the laptop.
5. Download the file.
6. Find where it saved.

It's too many steps and it's slow, even for something as small as a screenshot.

## 2. Product

**Transfer** is an AirDrop-style way to send anything from the iPhone to the ThinkPad (Windows 11) or MacBook Air (macOS), directly over the network you're on. It's free and has no cloud.

## 3. Success criteria

- Sending a file takes **about 3 taps** on the phone: Share → Transfer → pick laptop.
- A screenshot shows up on the laptop in **about 1 second**.
- **Zero cost.** Nothing is paid now or later.
- **Original quality.** Files arrive byte-for-byte identical to what the phone shared.
- You stop using email to move files.

## 4. Users and devices

| Device | Role |
|---|---|
| iPhone 13 mini | Sender. Uses Apple's built-in Shortcuts app. No other app is installed. |
| ThinkPad, Windows 11 | Receiver. Runs the Transfer app. |
| MacBook Air, macOS | Receiver. Runs the Transfer app. |

There's one user: you. The two devices are always on the **same network**, but that network isn't always home Wi-Fi.

## 5. Requirements

### 5.1 Laptop app ("Transfer")

| # | Requirement | Priority |
|---|---|---|
| L1 | Looks and behaves like a **real app, not a folder or script**. | Must |
| L1a | Has its own Transfer icon. | Must |
| L1b | Launches from the Start menu, Desktop, Applications or Dock, without a console window. | Must |
| L1c | On Windows, it's a `Transfer.exe` with an icon. On Mac, it's `Transfer.app` in Applications. | Must |
| L2 | Opening Transfer **starts receiving** right away. | Must |
| L3 | Has a **Stop/Start** button to pause and resume receiving without closing. | Must |
| L4 | **Closing the window turns receiving off completely.** Nothing keeps running in the background. | Must |
| L5 | **Never starts on its own** at login or startup. | Must |
| L6 | Saves files to **`Desktop/From iPhone`** and creates the folder if it's missing. | Must |
| L7 | Keeps original filenames. A duplicate name becomes `name (1).ext`. Nothing is overwritten. | Must |
| L8 | Accepts any file type and any size, including videos over 1 GB. | Must |
| L9 | Shows a system notification when files arrive. A batch shows one notification, e.g. "5 files from iPhone". | Must |
| L10 | Clicking the notification opens the file, or the folder if opening the file isn't possible. | Should |
| L11 | Window shows: laptop name, receiving status, current network address, a QR code to scan, and the last file received. | Must |
| L12 | Rejects any request that doesn't carry the secret pairing code. | Must |
| L13 | Same codebase on Windows and Mac. | Should |

### 5.2 iPhone Shortcut ("Transfer")

| # | Requirement | Priority |
|---|---|---|
| P1 | Appears in the **Share menu** as "Transfer" and accepts anything: photos, videos, files, PDFs, text, URLs. | Must |
| P2 | Asks **ThinkPad or MacBook**, then sends. | Must |
| P3 | Sends multiple selected items in one go. | Must |
| P4 | Shows "Sent ✓" on success. | Must |
| P5 | Shows a plain-English error on failure, e.g. "ThinkPad isn't receiving. Open Transfer on it." | Must |
| P6 | Saves text and URLs as `.txt` files. | Should |
| P7 | No app install and no developer account. Built only with Shortcuts. | Must |

### 5.3 Networks

| # | Requirement | Priority |
|---|---|---|
| N1 | Works on any network the phone and laptop share: home Wi-Fi, another access point, or another network. | Must |
| N2 | Tries to reach the laptop by its network name first (`.local`). | Must |
| N3 | If that fails, tries the last address that worked. | Must |
| N4 | If that fails too, asks you to **scan the QR code** in the laptop's Transfer window. It remembers the result, so you scan at most once per new network. | Must |
| N5 | Checks it's talking to the right laptop (name + pairing code) before sending any file. | Must |
| N6 | Files never leave the local network. | Must |

### 5.4 Setup

| # | Requirement | Priority |
|---|---|---|
| S1 | One-time setup per laptop: install the app, allow it through the firewall, show the pairing code. | Must |
| S2 | A clear step-by-step guide for creating the iPhone Shortcut, or a ready-made Shortcut file. | Must |
| S3 | The guide explains what to do if a network blocks devices from talking to each other (e.g. guest Wi-Fi). | Should |

## 6. Out of scope (v1)

- Sending files from laptop to iPhone. This may come later, and the design leaves room for it.
- Sending files between the two laptops.
- Sending across different networks or over cellular, or any cloud relay.
- Camera roll sync or backup.
- A native or App Store iPhone app.

## 7. Will not do

- Anything that costs money.
- Anything that uploads files to the internet.
- Running in the background or starting automatically.
- Accepting files from anyone without the pairing code.

## 8. Tech decisions

- **Laptop app:**
  - **Tauri 2**: a Rust core with a **Svelte 5 + Vite + TypeScript** UI.
  - Builds to a real `Transfer.exe` and `Transfer.app` with a custom icon (L1).
  - See `architecture.md`.
- **Server:**
  - An `axum` HTTP server runs inside the app on port `8765` and stops when the window closes.
  - Large uploads are streamed straight to disk.
- **Discovery:**
  - The app advertises itself on the local network (mDNS) as `<name>-transfer.local` while receiving.
  - **QR code:** generated in Rust.
- **Notifications:** `tauri-plugin-notification` (Windows toasts, macOS Notification Center).
- **iPhone side:** the Shortcuts app. Its "Get Contents of URL" action uploads the files, "Scan QR Code" handles network fallback, and a small file in iCloud Drive or Files stores the last address that worked.

## 9. Acceptance tests (with the real phone)

1. Screenshot → ThinkPad arrives in about 1 s, with a notification.
2. HEIC photo → MacBook arrives still as HEIC, identical size.
3. 1 GB+ video arrives intact.
4. PDF and a `.docx` arrive.
5. 5 photos selected → all 5 arrive, with one notification.
6. Same filename sent twice → `name (1).ext`.
7. Transfer closed on the laptop → the phone shows "isn't receiving". Nothing is listening on port 8765.
8. Reboot the laptop → Transfer is **not** running.
9. Move both devices to a second network → the first send asks for a QR scan, and later sends just work.
10. A request without the pairing code is rejected.
11. Transfer looks like a normal app with its icon in the Start menu or Dock, and no console window appears.

## 10. Milestones

1. **Receiver core:** the server, saving files, pairing code. Tested on the ThinkPad with a script standing in for the phone.
2. **Window:** Start/Stop, status, QR code, notifications.
3. **iPhone Shortcut:** send, pick laptop, errors, network fallback.
4. **Packaging:** `Transfer.exe` and `Transfer.app` with icon, setup steps, firewall.
5. **Mac pass:** build and test on the MacBook.
6. **Full acceptance run** on two networks.
