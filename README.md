<p align="center"><img src="app-icon.png" width="96" alt="Transfer icon" /></p>

<h1 align="center">Transfer</h1>

<p align="center">AirDrop-style sending from your iPhone to Windows and Mac, directly over your own network.<br/>Free, private, and no cloud.</p>

---

On your iPhone, tap **Share**, then **Transfer**, then choose your laptop. A second later the file is in the Transfer window and in **Documents › From iPhone**.

- **Anything:** photos (original HEIC, with previews on Windows too), videos, PDFs, documents, text and links. A shared link arrives as a link with Copy and Open, not as a downloaded web page.
- **Back to the iPhone too:** drag files onto the window (or click **Send to iPhone**) and scan the code with the iPhone Camera. Safari opens a page to save them. No second Shortcut, and the link ends after 15 minutes.
- **Fast and private:** files go straight from phone to laptop over your Wi-Fi and never touch the internet.
- **Only on when you want it:** opening Transfer starts receiving and closing it stops. Nothing runs in the background.
- **Works on any shared network:** the laptop announces itself as `<name>-transfer.local`, and a QR code re-pairs it if a network gets in the way.
- **A calm timeline** that reads like a chat with yourself:
  - live progress while a file is arriving
  - photo stacks
  - Copy and Open buttons on links and text
  - drag files out into other apps
  - search
  - what you sent to the iPhone, and when it opened it
  - **Clear history** (the bin icon) empties the list; your files stay put
- **Updates itself:** when a new version is out, a bar offers *Restart to update*.- **Tells you what's wrong.** It spots firewall problems, "Public" networks and lost connections, and offers the fix.

## Install

| | |
|---|---|
| **Windows 10/11** | Run `Transfer_x.y.z_x64-setup.exe`. Windows SmartScreen may warn the first time because the app isn't code-signed: choose *More info › Run anyway*. The installer adds the firewall rule Transfer needs. |
| **macOS 11+** (Intel or Apple chip) | Download `Transfer_x.y.z_universal.dmg` from [Releases](https://github.com/Jayesh137/Transfer/releases) and drag **Transfer** to Applications. The app isn't notarized by Apple, so macOS will refuse to open it at first ("Apple cannot check it for malicious software"). Run this once in Terminal, then open it normally: `xattr -cr /Applications/Transfer.app` |
| **iPhone** | Build the Transfer Shortcut by following **[docs/shortcut-setup.md](docs/shortcut-setup.md)**, which takes about 10 minutes. Then pair by scanning the QR code in the laptop app. |

After the first install, Transfer updates itself: when a new version is out, click **Restart to update** in the app. On Windows the installer may briefly show its progress.

## How it works

```
iPhone Shortcut ──HTTP on your LAN──▶ Transfer (Tauri app)
  Share › Transfer                     ├─ Rust: axum receiver, pairing code, mDNS, SQLite history
  POST /upload + pairing code          └─ Svelte 5: timeline UI
```

- **Phone side:** an Apple Shortcut, so there's no App Store app or developer account. It streams each item to the laptop with a secret pairing code in a header.
- **Receiving:** the laptop app streams uploads to disk. Interrupted uploads are cleaned up and shown as "didn't finish".
- **Security:** requests without the pairing code are rejected, and only devices on your local subnet are allowed through the firewall.
- **Sending to the iPhone:** the laptop serves the chosen files at a secret, random link (`/s/<id>`) for 15 minutes; nothing else on the laptop is reachable without the pairing code.
- **Updates:** the app checks GitHub Releases for a signed `latest.json` and only installs updates signed with this project's key.
- **More detail:** [`PRD.md`](PRD.md) has the requirements, and [`architecture.md`](architecture.md) has the design.

## Build from source

You need Node 20+, Rust stable, and the platform prerequisites for [Tauri 2](https://v2.tauri.app/start/prerequisites/). On Windows that means Microsoft C++ Build Tools; on macOS, Xcode Command Line Tools.

```bash
npm install
npm run tauri dev                 # run locally
npm test                          # UI tests (vitest)
cargo test --manifest-path src-tauri/Cargo.toml   # Rust tests
npm run tauri build               # installer (Windows) / .app + .dmg (macOS)
                                  # needs TAURI_SIGNING_PRIVATE_KEY (update signing); CI has it
```

`node scripts/fake-phone.mjs http://localhost:8765 <code> <files…>` sends files exactly the way the Shortcut does. Use it for testing without a phone. The pairing code is in the app's pairing sheet.

## Licence

MIT
