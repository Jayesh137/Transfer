# Transfer: Architecture

Version: 1.0
Date: 2026-12-16
Requirements: `PRD.md` (requirement IDs like L4 and N2 refer to it)

## 1. Overview

```
 iPhone 13 mini                               Laptop (ThinkPad / MacBook Air)
┌──────────────────────┐   same LAN, HTTP   ┌──────────────────────────────────────┐
│ Share → "Transfer"   │ ─────────────────▶ │  Transfer.app / Transfer.exe (Tauri) │
│ (iOS Shortcut)       │  GET  /ping        │  ┌────────────────┐  events/commands │
│  • pick laptop       │  POST /upload      │  │ Svelte UI      │◀───────────────┐ │
│  • resolve address   │  X-Transfer-Token  │  │ (webview)      │                │ │
│  • send each item    │ ◀───────────────── │  └────────────────┘                │ │
│                      │   200 / 401 / …    │  ┌──────────────────────────────┐  │ │
│ addresses.json       │                    │  │ Rust core                    │──┘ │
│ (iCloud Drive)       │                    │  │  receiver (HTTP :8765)       │    │
└──────────────────────┘                    │  │  storage → Desktop/From iPhone│   │
                                            │  │  mDNS advertiser             │    │
                                            │  │  notifier, config, net info  │    │
                                            │  └──────────────────────────────┘    │
                                            └──────────────────────────────────────┘
```

There are three parts:

1. **The laptop app.** Built with Tauri 2: a Rust core with a Svelte 5 + Vite UI. One codebase builds for both Windows and macOS.
2. **The iPhone Shortcut.** Built in Apple's Shortcuts app. It needs no code, just the API contract below.
3. **The wire protocol.** Plain HTTP on the local network, authenticated with a pairing token.

## 2. Stack decision

| Layer | Choice | Why |
|---|---|---|
| App shell | **Tauri 2** | Makes a real native `Transfer.exe` / `Transfer.app` with its own icon and no console window (PRD L1). Install size is about 10 MB, versus about 150 MB for Electron. It uses little memory, includes a notification plugin, and is free and open source. |
| UI | **Svelte 5 + Vite + TypeScript** | Your request. Small and fast, and suits a one-window UI. |
| Core | **Rust** (comes with Tauri) | The HTTP server runs in the same process as the window. When the window closes, the process exits and the server goes with it (PRD L4). It streams large uploads to disk efficiently. |
| HTTP server | `axum` on `tokio` | Supports streaming request bodies and graceful shutdown for Stop/Start. |
| mDNS | `mdns-sd` crate | Advertises the laptop as `<name>-transfer.local` while receiving, which improves Windows `.local` reliability (PRD N2). |
| QR code | `qrcode` crate, rendered to an SVG string | Generated in Rust and passed to Svelte as an SVG. |
| Notifications | `tauri-plugin-notification` | Shows a native toast on Windows and Notification Center alerts on macOS. |
| Open file/folder | `tauri-plugin-opener` | Handles "Open folder" and clicking a notification (PRD L10). |
| Local IP | `local-ip-address` crate | Gets the address shown in the window and the QR code. |

**This replaces the earlier Python/tkinter plan.** Svelte needs a webview, and Tauri is the free, lightweight way to get one inside a native app. PRD §8 has been updated to match.

**What's deliberately left out:**
- `tauri-plugin-autostart` (PRD L5)
- Tray or menu-bar icon (L4: closing the window has to mean everything is off)
- Updater
- Any cloud service

## 2a. Backend decision

**There is no cloud backend.** That means no hosted server, database, accounts, or relay. The only "backend" is the Rust core inside the laptop app, and it runs only while the window is open.

**Why no hosted backend:**
- The phone talks to the laptop directly over the shared network, so nothing in between is needed.
- A hosted server would add cost (PRD: must be free).
- It would send files over the internet, which the PRD rules out.
- It would add latency.
- It would be one more thing to keep running.

**Why the backend is Rust inside Tauri:**

| Option | Verdict |
|---|---|
| **Rust core (axum) in the Tauri process** | **Chosen.** The server and the window are one process, so closing the window stops receiving with no orphaned server (L4). It streams large files to disk using little memory. There's no extra runtime to ship. |
| Node/Express sidecar process | Rejected. A second process to start and kill, a bundled Node runtime (+40 MB), and a risk of it outliving the window. |
| Python sidecar | Rejected for the same reasons, plus a Python runtime to bundle. |
| Hosted server (Firebase, Supabase, a VPS…) | Rejected. It's off-network, may cost money, and isn't needed. |

**State:**
- The token and name live in one small `config.json` (§4.6).
- The recent files list is in memory only.
- No database is needed.

**When a hosted backend would become necessary:** only if the scope grows to sending between *different* networks or over cellular, which is a PRD non-goal. Even then a free option exists, e.g. a Cloudflare Worker with R2 free tier as a relay. Laptop → iPhone (deferred) doesn't need one either: the phone pulls from the laptop's existing server.

## 2b. Changes from research (2026-12-16)

These changes come from the research report `reports/Transfer features and UX research.md` and the updated PRD. **Where they conflict with later sections, this section wins.**

**Wire protocol**
- **Errors in the response body.** Every error response carries a JSON body: `{"error":"<plain-English message>"}`. The Shortcut's "Get Contents of URL" action returns the body but doesn't throw on HTTP status codes, so the Shortcut reads `error` and shows it (P5).
- **New text endpoint: `POST /text`.**
  - Body: UTF-8 text. Header: `X-Kind: text|url`.
  - Stored as a timeline item and also saved as a `.txt` file (L16).
- **Pairing QR code.**
  - Contents: `transfer://pair?name=<Name>&slug=<slug>&url=http://<ip>:8765&token=<token>`.
  - One scan sets up the laptop on the phone (P8).
  - Because the code contains the token, the QR is hidden behind a "Pair a phone" button and is only shown on demand.
- **Address-only QR code.** For network fallback, the window shows a separate code that contains only the address (N4).

**Upload progress and failures**
- Each upload is tracked from the moment its headers arrive.
- The receiver emits `upload-started {id, name, expectedSize?}`, `upload-progress {id, bytes}` (throttled to about 10 per second), then `upload-finished` or `upload-failed`. These events drive the live bubble (L14) and the "didn't finish" item (L15).
- `expectedSize` comes from the `Content-Length` header when the client sends one.

**History**
- `history.rs` uses `rusqlite` to store a `history.db` file in the app config folder.
- Table `items(id, kind, name, path, size, mime, created_at, batch_id, status, text)`, plus a full-text search index over `name` and `text`.
- Only Rust writes to it. The UI reads through commands `list_items(cursor, filter)` and `search(q)` (L18).

**Network check**
- `diagnostics.rs` reports:
  - whether there is a LAN IP address
  - whether the port is bound
  - (Windows) whether the firewall rule exists, via `netsh`
  - (Windows) the current network profile, Private or Public
  - whether mDNS registered successfully

  The UI turns these into fix-it messages (L17).

**Firewall**
- The installer adds a program-scoped rule for `profile=private,public` with `remoteip=localsubnet` (S4).

**Look and feel (PRD §5.5)**

| Area | Detail |
|---|---|
| Window | `decorations: false` with a custom draggable title bar, `transparent: true`, about 400×640 with min/max size limits |
| Background material | Windows: `windowEffects: ["mica"]` (Windows 11). macOS: `["sidebar"]` vibrancy |
| Tokens | Defined in `src/app.css`: one accent colour, a neutral scale, 4/8 px spacing, 12–16 px radius, two shadow levels, Segoe UI Variable / SF Pro system font stack |
| Motion | Implemented with `svelte/transition` and `svelte/motion` (spring for the progress ring). Every animation is gated on `prefers-reduced-motion` |
| Components | Built by hand with no component library, to keep it small and distinctive. Design pass done with the ui-ux-pro-max skill |

**Removed**
- Single-file Desktop-only behaviour beyond what the PRD needs.
- Any gamification or stats views.

**Phone test before the real build (Milestone 0)**
- `spike/receiver.mjs` is a throwaway Node server that accepts the same `POST /upload` contract, logs progress and timing, and writes to `spike/inbox/`.
- It's used with a test Shortcut to measure what the real phone can do. Its results decide whether a Safari upload page or LocalSend support is needed.

## 3. Repository layout

```
Transfer/
├─ PRD.md
├─ architecture.md
├─ docs/
│  ├─ superpowers/specs/…            design doc
│  └─ shortcut-setup.md              step-by-step iPhone Shortcut guide
├─ package.json                      Vite + Svelte + Tauri CLI scripts
├─ vite.config.ts
├─ svelte.config.js
├─ tsconfig.json
├─ index.html
├─ src/                              ── Svelte UI ──
│  ├─ main.ts
│  ├─ App.svelte                     the single window
│  ├─ lib/
│  │  ├─ api.ts                      typed wrappers around Tauri invoke/listen
│  │  ├─ state.svelte.ts             app state with Svelte 5 runes
│  │  └─ components/
│  │     ├─ StatusCard.svelte        ● Receiving / Stopped + Start/Stop button
│  │     ├─ NetworkCard.svelte       address + QR code
│  │     ├─ RecentFiles.svelte       last received files, click to open
│  │     └─ PairingCode.svelte       show/copy token (collapsed by default)
│  └─ app.css
├─ src-tauri/                        ── Rust core ──
│  ├─ Cargo.toml
│  ├─ tauri.conf.json                window, bundle, icon, identifier
│  ├─ capabilities/default.json      allowed plugin permissions
│  ├─ icons/                         generated by `tauri icon`
│  └─ src/
│     ├─ main.rs                     entry (windows_subsystem = "windows")
│     ├─ lib.rs                      builder, plugins, commands, lifecycle
│     ├─ receiver.rs                 axum server, start/stop, routes
│     ├─ storage.rs                  target dir, safe names, dedupe, streaming write
│     ├─ auth.rs                     token create/load, constant-time check
│     ├─ config.rs                   config.json in app config dir
│     ├─ discovery.rs                mDNS advertise/unadvertise
│     ├─ net.rs                      local IP, hostname
│     ├─ notify.rs                   batched notifications
│     └─ qr.rs                       QR → SVG
└─ scripts/
   └─ fake-phone.mjs                 simulates the Shortcut (ping + uploads) for testing
```

## 4. Laptop app: components

### 4.1 Lifecycle (PRD L2–L5)

- **App launch:**
  1. Load config.
  2. Create the token if it doesn't exist.
  3. Start the receiver.
  4. Advertise on mDNS.
  5. Show the window.
- **Stop button:**
  - Shut the server down gracefully: in-progress uploads finish, new connections are refused.
  - Stop advertising on mDNS.
  - The window shows "Stopped".
- **Start button:** start the receiver and advertise on mDNS again.
- **Window closed:** the app exits. Tauri exits when its last window closes, and we never hide the window instead. The server, mDNS and all threads end with the process.
- **Autostart:** none at all. There's no plugin, no registry key and no LaunchAgent.

### 4.2 Receiver (`receiver.rs`)

- Binds to `0.0.0.0:8765`.
- If the port is busy, the UI shows "Port 8765 in use" with a retry button.
- The server runs on a tokio task, shut down through a `oneshot` signal.
- State is shared in an `Arc<AppState>`:
  - `receiving: bool`
  - the shutdown handle
  - the list of recent files
- Every route requires the `X-Transfer-Token` header to match. Otherwise it returns `401`.
- No request body size limit.
- Each upload streams in chunks to a temp file. If the client disconnects mid-upload, the partial file is deleted.

### 4.3 Storage (`storage.rs`, PRD L6–L8)

- **Target folder:** the system Desktop folder + `From iPhone`, found via Tauri's path API. This respects a OneDrive-redirected Desktop on Windows. The folder is created on demand.
- **Filename handling:**
  - URL-decode the name.
  - Strip any path parts (block `..`, `/`, `\`).
  - Replace characters that aren't allowed on Windows: `<>:"|?*`.
  - Fall back to `file-<timestamp>` if the name ends up empty.
- **Duplicate names:** if `name.ext` exists, try `name (1).ext`, `name (2).ext`, and so on.
- **Writes:**
  1. Write to `From iPhone/.partial-<uuid>`.
  2. Rename to the final name when complete. Renaming within the same folder is atomic.

### 4.4 Notifications (`notify.rs`, PRD L9–L10)

- Each saved file is added to a short batch window of about 1.5 s after the last arrival.
- When the window ends:
  - 1 file → "IMG_4412.HEIC from iPhone"
  - N files → "5 files from iPhone"
- Each saved file is also sent to the UI as a `file-received` event.
- **Clicking the notification** opens the file, or the folder if there were several files. This works on macOS. Windows toast click actions are limited in Tauri 2, so on Windows the guaranteed fallback is clicking the file in the window's Recent list. Making the Windows toast clickable is listed as a "Should".

### 4.5 Discovery (`discovery.rs`, PRD N1–N4)

- **While receiving**, the app registers an mDNS host record:
  - Name: `<slug>-transfer.local`, for example `thinkpad-transfer.local` or `macbook-transfer.local`.
  - Points to the current LAN IPv4 address.
  - Service: `_transfer._tcp` on port 8765.
- **When stopped**, the record is removed. If the laptop isn't receiving, it can't be found.
- The slug comes from config and is set once at first run (default: hostname).
- **QR code content:** `http://<lan-ip>:8765`. It doesn't contain the token, since the token is already stored in the Shortcut.

### 4.6 Config (`config.rs`)

`config.json` lives in the app's config folder:
- Windows: `%APPDATA%\com.transfer.app\`
- Mac: `~/Library/Application Support/com.transfer.app/`

```json
{ "name": "ThinkPad", "slug": "thinkpad", "token": "<64 hex chars>", "port": 8765 }
```

- **Token:** 32 random bytes from the OS random number generator, stored as hex. It's created once and can be shown and copied from the UI.
- **Rotation:** none in v1.

### 4.7 Tauri commands and events (Rust ⇄ Svelte)

| Command | Returns |
|---|---|
| `get_status()` | `{ receiving, name, address, port, qrSvg, folder }` |
| `start_receiving()` / `stop_receiving()` | the updated status |
| `get_token()` | the pairing token, for the setup screen |
| `open_path(path)` | opens a file or folder in Explorer or Finder |

| Event | Payload |
|---|---|
| `status-changed` | the status |
| `file-received` | `{ name, path, size, at }` |
| `network-changed` | new address and QR code (checked by polling about every 10 s) |

### 4.8 UI (Svelte 5)

The UI is a single fixed-size window, about 360×480. It shows:
- name
- ● Receiving or ○ Stopped, with a Start/Stop button
- current address and QR code
- the last 5 received files, each clickable to open
- an "Open folder" button
- a collapsed "Pairing code" section

State uses runes (`$state`, `$derived`) in `state.svelte.ts`. It's filled from `get_status()` on mount and kept current by event listeners. There's no router and no component library. It's plain CSS with light and dark themes that follow the system.

## 5. Wire protocol (iPhone → laptop)

The protocol is plain HTTP/1.1, unencrypted, on the local network only. The token stops other people on the network from sending files, but it doesn't hide file contents from someone on the same network who is watching traffic. That's acceptable for v1. Adding TLS would need certificate pinning in Shortcuts, which isn't practical.

### `GET /ping`

| Headers | Response |
|---|---|
| `X-Transfer-Token: <token>` | `200 {"app":"transfer","name":"ThinkPad","version":"1.0.0"}`, or `401` if the token is wrong |

### `POST /upload`

| Headers | Body | Response |
|---|---|---|
| `X-Transfer-Token`, `X-Filename: <url-encoded name>` | raw file bytes | `201 {"saved":"IMG_4412 (1).HEIC"}`, or `400` / `401` / `507` (disk full) |

- The request body is raw bytes, not multipart, because "Get Contents of URL" in Shortcuts can send a file directly as the body.
- One request per file. The Shortcut loops over the shared items.
- If the laptop is stopped or closed, the connection is refused. The Shortcut turns that into "isn't receiving".

## 6. iPhone Shortcut ("Transfer")

The step-by-step build guide will be in `docs/shortcut-setup.md`. Here's the logic:

```
Receive  Any  from Share Sheet
Choose from Menu: ThinkPad | MacBook   → set Slug, Name, Token (stored in the Shortcut)
Resolve address:
  1. GET http://<slug>-transfer.local:8765/ping       (timeout ~2 s)
  2. else GET <addresses.json[slug]>/ping
  3. else Show "Can't find <Name>. Scan the code on its Transfer window"
          → Scan QR Code → GET <scanned>/ping → save to addresses.json[slug]
  ping must return app=="transfer" and name==Name, or else stop with an error
Repeat with each item in Shortcut Input:
  if Text/URL → Make text file "<date>.txt"
  POST <address>/upload  headers: X-Transfer-Token, X-Filename=(URL-encoded Name of item)
Show notification "Sent N item(s) to <Name> ✓"
On failure → "<Name> isn't receiving. Open Transfer on it."
```

- `addresses.json` is stored in `iCloud Drive/Shortcuts/Transfer/` and holds the last address that worked for each laptop (PRD N3).
- Photos stay in their original format: HEIC stays HEIC. Testing will confirm that the Share Sheet passes the original rather than a converted JPEG.

## 7. Packaging and distribution (PRD L1)

| | Windows (ThinkPad) | macOS (MacBook Air) |
|---|---|---|
| Build command | `npm run tauri build` | `npm run tauri build` (**must be built on the Mac**, because Tauri can't cross-compile for macOS) |
| Output | NSIS installer → `Transfer.exe` installed with Start menu and Desktop shortcuts | `Transfer.app` and a `.dmg` to drag into Applications |
| Icon | `npm run tauri icon app-icon.png` generates all sizes | same |
| Console window | Hidden via `windows_subsystem = "windows"` | n/a |
| Firewall | The installer adds an inbound rule for port 8765 (NSIS hook). Otherwise Windows prompts the first time. | macOS asks "accept incoming connections?" the first time, if the firewall is on |
| Signing | Unsigned. SmartScreen will warn once; choose "More info → Run anyway". | Unsigned/ad-hoc. Right-click → Open the first time. A paid Apple certificate would remove this, but that's ruled out because it costs money. |

## 8. Developer prerequisites (all free)

| Tool | ThinkPad status | Mac |
|---|---|---|
| Node.js + npm | ✅ Node 24 / npm 11 installed | install |
| Rust (rustup) | ❌ needs install | install |
| Microsoft C++ Build Tools (MSVC) + Windows SDK | ❌ needs install, required by Rust on Windows | n/a |
| WebView2 | ✅ built into Windows 11 | n/a (uses WebKit) |
| Xcode Command Line Tools | n/a | install (`xcode-select --install`) |

## 9. Testing strategy

| Level | What | How |
|---|---|---|
| Rust unit | name sanitising, dedupe, token check, config load/create | `cargo test` |
| Rust integration | start the server on a random port, then: ping, upload a small file, upload 1 GB streamed, missing or wrong token, stop → connection refused, partial upload cleaned up | `cargo test` with `reqwest` |
| UI | the Start/Stop button calls the command and the status re-renders | `vitest` + `@testing-library/svelte`, with Tauri mocked |
| Fake phone | runs the Shortcut's full flow from another machine or a terminal | `node scripts/fake-phone.mjs <host> <token> <files…>` |
| Real device | PRD §9 acceptance tests 1–11, on two networks | manual, on the iPhone |

## 10. Risks

| Risk | Mitigation |
|---|---|
| `.local` lookups fail on some networks | Fall back to the last address that worked, then the QR scan (N3/N4) |
| The network isolates clients from each other (guest Wi-Fi) | Can't be fixed in software. The setup guide explains the symptom and possibly the Personal Hotspot workaround, if testing confirms it. |
| The Shortcut gets a converted JPEG instead of the original HEIC | Check in testing. If it happens, use the Shortcut's "Get File" / "original" options |
| Windows toast notifications can't be clicked | The Recent list in the window is the fallback (§4.4) |
| Desktop redirected to OneDrive | Resolve the real Desktop path through the OS API (§4.3) |
| The Mac build needs the Mac | Milestone 5 runs on the MacBook. The code itself stays cross-platform. |
