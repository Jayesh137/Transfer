# Desktop receiver capabilities (Tauri 2 + Svelte 5 + Rust, Windows 11 and macOS)

Scope: what the "Transfer" receiver (HTTP on the LAN, saves to Desktop/From iPhone, runs only while its window is open, free and unsigned) can do, and what works in practice. Research was capped at about 16 tool calls, so several areas are listed under Gaps rather than verified. Dates are as of December 2026.

## Notifications: thumbnails, action buttons and click handling on Windows and macOS

### Takeaway
The official tauri-plugin-notification now reports clicks on desktop (v2.6.0, Oct 2026), but its docs still say custom action buttons are mobile-only, and they make no clear statement on image attachments for desktop. On Windows, rich toasts (hero or inline image, custom sound) can be built with tauri-winrt-notification, but that crate's docs mention no action buttons or activation callbacks. Windows toasts only work properly for an installed app with an AUMID. A safe plan: a plain notification from the official plugin with a click handler that opens or focuses the app, and a richer image toast through tauri-winrt-notification on Windows only.

### Cited Findings
- Official docs: "The Actions API is only available on mobile platforms." Attachments: "Support varies by platform", with no per-platform list. — [Tauri notification plugin](https://v2.tauri.app/plugin/notification/)
- Windows caveat: notifications "only work for installed apps". In development they show the PowerShell name and icon. — [Tauri notification plugin](https://v2.tauri.app/plugin/notification/)
- Changelog 2.6.0 (Oct 10, 2026): "Report actions on desktop: a click on a notification (`tap`) or on one of the actions". `onAction` is now typed with `ActionPerformed`. 2.5.0 (Sep 26, 2026): fixed `isPermissionGranted()` always returning false on Windows. 2.3.1 (Aug 2025): sound support on desktop. No changelog entry mentions images or attachments on desktop, or macOS-specific behaviour. — [notification changelog](https://v2.tauri.app/release/notification/all-versions/)
- tauri-winrt-notification 0.8.1 (2026-07-17) supports `.hero()`, `.icon()` (optional circular crop), `.image()` inline images and `.sound(...)`/silent. It calls itself "An incomplete wrapper". Its docs page mentions no action buttons, on_activated or on_dismissed callbacks, or progress bars. Examples use `Toast::POWERSHELL_APP_ID` or your own AUMID. — [docs.rs tauri-winrt-notification](https://docs.rs/crate/tauri-winrt-notification/latest)
- The notify-rust Windows backend (which uses tauri-winrt-notification) had action support blocked on an upstream PR. — [notify-rust issue #186](https://github-redirect.dependabot.com/hoodie/notify-rust/issues/186)
- The community plugin `tauri-plugin-notifications` (Choochmeque) lists interactive action buttons but says Windows is not yet supported. — [GitHub](https://github.com/Choochmeque/tauri-plugin-notifications)
- Electron experience on Windows: toast action buttons only work with the right activation type. Others "lead to action buttons doing nothing". — [sipgate blog](https://sipgate.de/blog/how-to-create-native-notifications-with-action-buttons-on-windows-for-your-electron-app)
- macOS: Tauri sets the bundle id for notifications (#3839). If the bundle id is mismatched, macOS may show the notification but not recognise the app when it is clicked. — [tauri commit](https://www.github.com/tauri-apps/tauri/commit/f67ae6bd6052d5bc30305ecaa3b83d071da3cfca); [Apple forum](https://developer.apple.com/forums/thread/727193)

### Inferences
- "Open" and "Show in folder" as toast buttons are not reliably available through Tauri on desktop in Dec 2026. The practical pattern: a click on the notification (the 2.6.0 `tap` action) focuses the window and highlights the item, and the in-app list offers the Open and Show in folder buttons.
- A thumbnail in the toast on Windows: build the toast with tauri-winrt-notification `.hero()` or `.image()` pointing to a generated JPG thumbnail file, using the app AUMID that the NSIS installer registers. This means no click callback, unless you drop down to the `windows` crate (WinRT ToastNotification, `Activated` event) yourself.
- Test notifications only from an installed build on Windows, never from `tauri dev`.
- On macOS an unsigned or ad-hoc signed app can usually post notifications after the user grants permission. This was not verified (see Gaps).

### Gaps
- No primary source confirms whether desktop attachments or images work in tauri-plugin-notification on Windows or macOS. Test this.
- Whether notifications work for an unsigned (ad-hoc signed) macOS Tauri app in macOS 15/26 was not verified.
- Whether toast action buttons work with the raw `windows` crate inside a Tauri process (activation without a COM activator, while the app is running) was not verified.

## Previews: HEIC/HEVC thumbnails and video poster frames

### Takeaway
On Windows, decoding HEIC through the OS needs the HEIF Image Extension plus the HEVC Video Extensions (the HEVC one is a paid Store item, except for some OEM preinstalls). So you cannot rely on WIC, the shell thumbnails or WebView2 to render HEIC. The free route is libheif-rs (libheif + libde265, built via vcpkg on Windows). macOS decodes HEIC natively (ImageIO, and WKWebView via Safari).

### Cited Findings
- "Without the HEVC Video Extensions package, the HEIF Image Extension cannot read or write .heic files." The HEIF codec is exposed through WIC. — [Microsoft Learn: HEIF codec](https://learn.microsoft.com/en-ie/Windows/Win32/wic/heif-codec)
- Users report HEIC still failing with HEVC extension v2.2.10.0 installed. — [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/a/7546336)
- Edge/HEIF: there is a long-standing feature request for HEIF in Edge. I found no evidence that Edge or WebView2 renders HEIC natively. — [Tech Community](https://techcommunity.microsoft.com/t5/discussions/add-heif-support-to-the-edge-browser/m-p/1220762)
- libheif-rs 3.0.0 (2026-08-18). On Windows, libheif-sys finds libheif via vcpkg (`cargo vcpkg -v build`). An `embedded-libheif` feature is documented only for Linux. A statically linked libheif does not bundle libde265, libaom and similar libraries. — [docs.rs libheif-rs](https://docs.rs/crate/libheif-rs/latest)

### Inferences
- Windows HEIC thumbnail pipeline: libheif-rs decodes to RGB, then the `image` crate resizes and writes a JPEG thumbnail into an app cache dir, and the UI shows it via `convertFileSrc` (asset protocol). Expect build friction (vcpkg, DLLs to bundle with the NSIS installer). An alternative is to ask the iPhone Shortcut to "Convert Image" to JPEG before sending, which removes the need on the desktop entirely. That is likely the cheapest and most robust option.
- Licensing (from general knowledge, NOT verified in this session): libheif and libde265 are LGPL-3.0, which is fine with dynamic linking in a free app.
- Video poster frames: options are a bundled ffmpeg sidecar (`ffmpeg -ss 1 -frames:v 1`), Windows Shell `IShellItemImageFactory` (gives a thumbnail only when an HEVC decoder is installed; H.264 MOVs work), and macOS AVAssetImageGenerator or QuickLook. I did not verify these individually. Another option is an HTML `<video>` element in WKWebView (plays HEVC on macOS) or WebView2 (H.264 only without the paid extension) to grab a frame.

- HEVC Video Extensions costs $0.99 in the Microsoft Store. The free "HEVC Video Extensions from Device Manufacturer" is meant for OEM preinstall, and reports conflict on whether it can still be obtained from the Store. Copies exist on unofficial mirrors (do not rely on or recommend them). — [Windows Latest (Jul 2025)](https://windowslatest.com/2025/07/16/can-you-get-hevc-codec-for-free-on-windows-11); [Windows Central](https://www.windowscentral.com/microsoft-now-charging-hevc-video-extensions); [How-To Geek](https://www.howtogeek.com/804013/how-to-install-free-hevc-codecs-on-windows-11-for-h265-video/)
- Microsoft Q&A reports a remote-code-execution vulnerability in older versions of the HEVC extension, so a patched version is recommended. — [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/a/1180572)

### Gaps
- Whether the free OEM HEVC listing is still obtainable in Dec 2026 is unresolved, because sources conflict. Design as if users do NOT have HEVC (the requirement that everything be free rules out asking them to pay $0.99).
- No source checked on ffmpeg licensing or build (LGPL vs GPL builds, and the HEVC patent position for distributing an encoder). Treat conversion (below) as unverified.

## Optional conversion: HEIC to JPG, MOV to MP4

### Takeaway
HEIC to JPG is feasible for free with libheif-rs plus the `image` crate on Windows, and with ImageIO/`sips` on macOS. MOV to MP4 is mostly a remux (if the codec is H.264, or HEVC kept as HEVC), which ffmpeg can do with `-c copy` without re-encoding. A full HEVC to H.264 transcode means bundling ffmpeg, with license and size costs. The simplest route is to have the iOS Shortcut send "Most Compatible" formats.

### Cited Findings
- libheif-rs linking details as above. — [docs.rs libheif-rs](https://docs.rs/crate/libheif-rs/latest)

### Inferences
- Make conversion opt-in. Keep the original and write a converted copy.
- macOS: `sips -s format jpeg in.heic --out out.jpg` and `avconvert` are built in (general knowledge, not verified this session).

### Gaps
- ffmpeg license and bundle size, and the HEVC encoder patent constraints, were not researched in this pass.

## Drag-out, clipboard, and opening received text or links

### Takeaway
Drag-out of files works on Windows and macOS via CrabNebula's `tauri-plugin-drag` (crate `drag`, OLE on Windows, NSPasteboard on macOS). The official clipboard-manager plugin can write images, but it takes raw RGBA, so decode the file first. Received text and links can go through clipboard `writeText` and the opener plugin (opener not verified this pass).

### Cited Findings
- tauri-plugin-drag: `startDrag({ item: [paths], icon })`, for macOS, Windows and Linux (GTK). Needs the `drag:default` permission. — [CrabNebula docs](https://docs.crabnebula.dev/plugins/drag-rs/); [docs.rs tauri-plugin-drag](https://docs.rs/tauri-plugin-drag/latest/tauri_plugin_drag/)
- Version caution: 0.3.x targets Tauri 1, and 2.x targets Tauri 2. — [docs.rs 0.3.1](https://docs.rs/crate/tauri-plugin-drag/0.3.1/source/); [docs.rs 2.1.1](https://docs.rs/crate/tauri-plugin-drag/2.1.1/features)
- The Windows implementation uses an OLE data object (`init_ole()`). — [drag source](https://docs.rs/crate/drag/2.1.1/source/src/platform_impl/windows/mod.rs)
- Clipboard: `writeImage` accepts an Image, number[], ArrayBuffer or Uint8Array of RGBA. Not supported on Android or iOS. Needs `clipboard-manager:allow-write-image`. — [Tauri clipboard reference](https://v2.tauri.app/reference/javascript/clipboard-manager); [rescript-tauri guide](https://nagatatz.github.io/rescript-tauri/en/user/plugin-clipboard-manager.html)
- A changelog fix: read_image had set RGBA data from binary PNG data. — [clipboard changelog](https://v2.tauri.app/release/clipboard-manager/all-versions/)
- Third-party `tauri-plugin-clipboard` (CrossCopy) works with base64 PNG directly. — [JSR](https://jsr.io/@crosscopy/tauri-plugin-clipboard-api)

### Inferences
- "Copy image" for HEIC on Windows needs a decode first (libheif). Copy the JPEG thumbnail or converted version instead.
- The drag `icon` should be the generated thumbnail path. This gives a nice drag ghost.
- Received URLs: open them only after the user clicks, never automatically (see Security).

### Gaps
- Drag-out of a HEIC file into apps without HEIC support works as a file drop, but the receiving app may not open it. Not tested.
- No open bugs found for tauri-plugin-drag on Windows 11 (I did not search the issues in depth).

## Transfer progress and resume for large uploads from an iOS Shortcut

### Takeaway
Receiver-side progress is easy and worthwhile: stream the request body in Rust (axum/hyper), count bytes against Content-Length, and emit throttled Tauri events (for example every 100 ms) to the UI. Resume (tus, or Content-Range chunks) is probably not worthwhile with a plain Shortcut "Get Contents of URL" sender. Shortcuts cannot easily implement the tus handshake or retries, and I found no evidence it shows upload progress.

### Cited Findings
- Developer reports of a ~30 s timeout for Shortcuts *App Intents* on large uploads or downloads. Note: this is about third-party app intents, not necessarily the built-in "Get Contents of URL" action. — [Apple Developer Forums 788242](https://developer.apple.com/forums/thread/788242)
- Reports of "The network connection was lost" with Get Contents of URL POST, linked to malformed headers. — [Apple Developer Forums 720728](https://developer.apple.com/forums/thread/720728)
- Bug reports about Get Contents of URL POST with a JSON or file body. — [Apple Community](https://discussions-jp-prz.apple.com/thread/254598909)

### Inferences
- Implement: per-file progress bar plus speed and ETA from Content-Length (if the Shortcut sends multipart, Content-Length covers the whole body). Write to a `.part` temp file and rename on completion, so the Desktop folder never shows partial files. Clean up `.part` files on abort.
- Resume: skip tus. If the stream drops, delete the partial file and let the user resend. Add a "failed transfer" history entry.

### Gaps
- No verified limit on max upload size or time for "Get Contents of URL". Test with a 1–4 GB video over Wi-Fi.

## mDNS on Windows 11, LAN IP choice, firewall from NSIS, Public vs Private profile

### Takeaway
UDP 5353 can be shared by several processes on Windows (the dnscache service, Chrome, Edge and Teams all bind it), so mdns-sd normally coexists with the built-in responder. The real-world blockers are the Windows Firewall (the inbound rule for the app's TCP port and UDP 5353) and the network being marked Public. Add firewall rules in an NSIS `NSIS_HOOK_POSTINSTALL` hook (which needs admin rights) and remove them in an uninstall hook. Always show a fallback IP, a QR code or a manual entry.

### Cited Findings
- Microsoft networking blog: mDNS is UDP, "so you can have multiple listeners on UDP port 5353". PowerShell shows the svchost hosting DNSCache alongside Teams, Chrome and Edge on 5353. A registry value disables the DNS-client mDNS, and the inbound "mDNS (UDP-In)" firewall rules exist per profile. — [Microsoft Tech Community: mDNS in the Enterprise](https://techcommunity.microsoft.com/blog/networkingblog/mdns-in-the-enterprise/3275777)
- Mozilla found conflicts with Windows system processes on 5353 and moved queries to a dedicated socket. — [Mozilla bug 1286636](https://bugzilla.mozilla.org/show_bug.cgi?id=1286636)
- The mdns-sd daemon (re)uses port 5353. It replies unicast when the query's source port is not 5353. — [docs.rs mdns-sd](https://docs.rs/crate/mdns-sd/latest)
- Less authoritative claim: blocking outbound UDP 5353 while Windows mDNS stays enabled leads to silent failures. — [slightfuture technote](https://www.slightfuture.com/technote/windows-mdns-dnssd)
- Tauri NSIS hooks: `bundle > windows > nsis > installerHooks` points to a `.nsh` with `NSIS_HOOK_POSTINSTALL` / `NSIS_HOOK_PREUNINSTALL` etc. (added in bundler 2.0.1-beta.15, and the uninstall-hook timing changed in rc.0). — [bundler 2.0.1-beta.15](https://v2.tauri.app/release/tauri-bundler/v2.0.1-beta.15); [bundler 2.0.1-rc.0](https://v2.tauri.app/release/tauri-bundler/v2.0.1-rc.0); [Tauri Windows installer docs](https://v2.tauri.app/distribute/windows-installer/)
- Use `netsh advfirewall firewall add rule name=... dir=in action=allow program=... enable=yes` and the matching `delete rule`. PowerShell NetSecurity is an alternative. — [Advanced Installer guide](https://www.advancedinstaller.com/configure-firewall-rules-msi.html)

### Inferences
- The NSIS installer must run elevated (`installMode: perMachine` or `both`) to add rules. A currentUser install cannot. Otherwise Windows shows the "allow access" prompt the first time the app listens, and on a Public network the default choice often blocks it.
- Rule scope: program-based rule (the app exe), `profile=private,domain` (optionally public, with a warning to the user), `remoteip=localsubnet` for defence in depth.
- Detect the profile at runtime: show a warning card ("Your network is set to Public, so the iPhone may not reach this PC") with a link to `ms-settings:network-status`. The profile can be read via `Get-NetConnectionProfile` or the WinRT `NetworkInformation` API (not verified in this session).
- LAN IP choice: enumerate interfaces (the `if-addrs` or `local-ip-address` crates), and exclude loopback, link-local 169.254, virtual adapters (Hyper-V vEthernet, WSL, VPN, Docker) and the ZeroTier/Tailscale ranges. Prefer the interface with the default route. Show all candidates in the QR code or settings. mdns-sd lets you restrict the interfaces it uses (enable/disable interface API, general knowledge).
- macOS: the first listen triggers the "allow incoming connections" firewall prompt (only if the firewall is enabled). An ad-hoc signed app's prompt may reappear after each update. macOS 15+ also has a Local Network privacy prompt, mainly for apps that initiate connections. Not verified this session.

### Gaps
- I found no specific open mdns-sd issue about conflicts with Windows 11 dnscache. Coexistence is inferred from the Microsoft post, not tested.
- iOS Shortcuts cannot browse Bonjour. If the Shortcut targets a `.local` hostname, iOS resolves it via mDNS, which works if the PC answers. Not verified.

## Local history database, search, filters, stats

### Takeaway
Either approach works. tauri-plugin-sql (sqlx, queries from JS) is quick. rusqlite in Rust (with FTS5 for search) keeps the HTTP server and the DB in the same process without JS round-trips, which suits a receiver where the Rust server writes the rows. This was not researched in this pass beyond general knowledge.

### Cited Findings
- tauri-plugin-sql is built on sqlx. Cargo features `sqlite`/`mysql`/`postgres`. `Database.load('sqlite:x.db')`, where the path is relative to AppConfig. Migrations (`version`, `description`, `sql`, `kind` Up/Down) register through `add_migrations()`, and each runs in a transaction. They can be preloaded with `plugins.sql.preload`. Default permissions grant only load, close and select. You must add `sql:allow-execute` for writes. Requires Rust 1.94+. SQLite uses `$1` placeholders. — [Tauri SQL plugin](https://v2.tauri.app/plugin/sql/)

### Inferences
- Because the Rust HTTP server inserts the rows, rusqlite (bundled feature, FTS5) on the Rust side plus a few Tauri commands (`list_transfers`, `search`, `stats`) avoids granting `sql:allow-execute` to the webview. That is a smaller attack surface than tauri-plugin-sql.
- Schema: transfers(id, received_at, filename, path, kind, mime, size, sha256, sender_device, duration_ms, status). FTS5 over filename and text. Stats: count or bytes per day and kind.
- Handle files that are later moved or deleted from Desktop: check existence when listing and show "missing".

### Gaps
- Known open bugs in tauri-plugin-sql were not checked. The rusqlite FTS5 "bundled" build on Windows MSVC was not verified.

## Window patterns: compact always-on-top, global shortcut, drop zone, sounds, confetti

### Takeaway
The global-shortcut plugin is official and well documented, but needs explicit permissions. Always-on-top, size changes and resizing for a compact "mini" mode are core window APIs (`setAlwaysOnTop`, `setSize`). Sounds via HTML audio are trivial. Haptics are not applicable on desktop (apart from the macOS trackpad, which is not exposed by Tauri). Confetti (canvas-confetti) is fine if it is short. Avoid heavy backdrop-filter blur during animations.

### Cited Findings
- The global-shortcut plugin has no default permissions. You must add `global-shortcut:allow-register` etc. The Rust handler receives both `ShortcutState::Pressed` and `Released`, so act only on Pressed or the handler fires twice. Init it behind `#[cfg(desktop)]`. The docs require Rust 1.94+. — [Tauri global-shortcut](https://v2.tauri.app/plugin/global-shortcut/)
- Animation cost: backdrop-filter, fixed or sticky layers and overlapping layers make animation costly. Prefer transform and opacity. — [Motion: web animation performance tier list](https://motion.dev/blog/web-animation-performance-tier-list)
- WebView2 renders with the GPU by default. Newer Evergreen runtimes fixed many memory and CPU issues. — [Microsoft Learn: WebView2 performance](https://learn.microsoft.com/microsoft-edge/webview2/concepts/performance)
- Some report that WKWebView in Tauri performs worse than Safari for heavy WebGL. — [Babylon.js forum](https://forum.babylonjs.com/t/performance-between-safari-and-wkwebview-tauri/60811)

### Inferences
- "Global shortcut to show the window" only works while the app runs. That fits the "runs only while its window is open" model, but the window may be minimized. Use `show()` + `unminimize()` + `setFocus()`. Windows may block focus stealing (flashing taskbar instead).
- The drop zone into the app (for sending back, if ever) uses Tauri's built-in drag-drop event (`onDragDropEvent`).
- Confetti: canvas-confetti respects `disableForReducedMotion`. Limit it to the first transfer and milestones.

### Gaps
- No verified Tauri issues about always-on-top, transparency or decoration bugs on Windows 11 in 2026.

## Svelte 5 + Tauri 2 UI ecosystem and WebView2 pitfalls

### Takeaway
shadcn-svelte (on Bits UI) now targets Svelte 5 + Tailwind v4 and is the mainstream choice. Use svelte/transition and svelte/motion (Spring/Tween classes in Svelte 5) for most animation, and Motion (motion.dev, framework-agnostic `animate()`) for richer sequences. Keep the UI static-adapter friendly (SvelteKit `adapter-static` with SSR off, or plain Vite + Svelte).

### Cited Findings
- "The latest version of shadcn-svelte expects you to be using Svelte v5 and Tailwind v4." Legacy docs exist for Tailwind v3 and Svelte 4. — [shadcn-svelte migration](https://shadcn-svelte.com/docs/migration); [Tailwind v4 migration](https://shadcn-svelte.com/docs/migration/tailwind-v4)
- Components are built on Bits UI primitives. — [shadcn-svelte docs](https://shadcn-svelte.com/docs)
- Performance guidance as in the window section above. — [motion.dev](https://motion.dev/blog/web-animation-performance-tier-list); [Microsoft Learn](https://learn.microsoft.com/microsoft-edge/webview2/concepts/performance)

### Inferences
- WebView2 pitfalls to plan for: large lists of thumbnails (virtualize, and use the `asset:` protocol URLs, not base64 data URIs over IPC), sending big binary over IPC (use Tauri channels or raw `Response`), and blur effects on big surfaces.

### Gaps
- Bits UI v2 changelog and Svelte 5 svelte/motion API details were not verified this session. Neither were Tauri-specific WebView2 animation bugs.

## Security: token auth on plain HTTP over the LAN

### Takeaway
A shared random token (in a header) over plain HTTP stops casual or accidental uploads from other LAN devices, but anyone sniffing the same Wi-Fi can capture it and replay it. Self-signed HTTPS is impractical for a Shortcut. The mitigations below are cheap and sufficient for a home-LAN tool.

### Cited Findings
- None gathered this session. This section is reasoning from first principles.

### Inferences
- Use a 128-bit+ random token, generated at first run and shown in a QR code or pairing screen. Allow rotation. Compare in constant time.
- Bind only to LAN interfaces. Reject non-private source IPs. Use a firewall rule with `remoteip=localsubnet`.
- Sanitize filenames (strip paths and `..`, reserved Windows names like CON/NUL, and trailing dots or spaces). Never overwrite (append " (1)"). Set a size cap and check free disk space.
- Never auto-open received files or links. Show URLs as text with an explicit Open button, and block `file:`, `javascript:` and similar schemes.
- Rate-limit failed auth. Only listen while the window is open (which the design already does). Optionally use a "pairing mode" that accepts new tokens for 2 minutes only.

### Gaps
- No sources fetched on tokens over HTTP or Shortcut header handling (budget). Verify that the Shortcut can send custom headers reliably. One report says malformed or empty header pairs cause failures: [Apple Developer Forums 720728](https://developer.apple.com/forums/thread/720728).
