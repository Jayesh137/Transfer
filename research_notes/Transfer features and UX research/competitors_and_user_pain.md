# Competitors and User Pain: iPhone-to-Windows/Mac File Transfer (as of Dec 2026)

Research scope note: about 20 search/fetch calls. Reddit was not reachable directly; user voice comes from App Store reviews, HN (via mirrors), Microsoft/Apple/KDE forums and bug trackers, and tech press. Where a search-engine summary was the only source, the claim is marked "(search-summary only)". Claims from my own background knowledge that I could not verify this session are kept in Gaps, not Findings.

## Q1. Feature matrix: what do AirDrop, LocalSend, PairDrop/Snapdrop, KDE Connect, Phone Link, Intel Unison, Quick Share, Send Anywhere, Blip, Warpinator, Feem, Dukto offer?

### Takeaway
LocalSend is the de facto free, open, LAN-only reference. It has HTTPS with per-device certs, a documented REST protocol, favorites, send-by-IP, text sending, a CLI and a tray/hidden start. Microsoft Phone Link's iPhone file sharing exists via the "Link to Windows" share-sheet target, but it needs Bluetooth LE plus a Microsoft account and is widely called flaky. Quick Share for Windows still does not talk to iPhones; its iPhone bridge is Android-to-AirDrop only. Intel Unison is dead (June 30, 2025), and Snapdrop now belongs to LimeWire. None of them uses an iOS Shortcut as the sender, so Transfer's architecture is unusual.

### Feature matrix (verified items only; "?" = not verified this session)

| Tool | iPhone sender | Win/Mac receiver | Transport | Discovery / pairing | Accept prompt | Text/clipboard | HEIC handling | Notable extras | Status 2026 |
|---|---|---|---|---|---|---|---|---|---|
| AirDrop | Native | Mac only | BT+P2P Wi-Fi (Wi-Fi Aware groundwork in iOS 26) | Contacts Only / Everyone for 10 min; iOS 26.2 "AirDrop codes" for non-contacts | Yes (auto-accept same Apple ID) | Links/text yes | iPhone may convert to JPEG/MOV on send (user reports) | Pixel 10+ interop via Quick Share | Active |
| LocalSend | App (share sheet iOS 14+) | Win/Mac/Linux app | HTTPS REST on port 53317 TCP/UDP | Multicast discovery, favorites (direct probe), manual IP | Yes (quick-save option exists, see Gaps) | Text messages; users praise clipboard | Not documented | CLI, portable mode, `--hidden` tray start, share-via-link for non-app users | Active |
| PairDrop | Browser/PWA, iOS share menu | Browser | WebRTC, TURN fallback | Same-network auto plus persistent pairing via 6-digit code/QR; public rooms via 5-letter code | Yes | Text from share/context menu, paste-then-choose-recipient | Uses heic2any (HEIC to PNG/GIF/JPEG) | Multi-file arrives as ZIP; warns before closing mid-transfer; self-hostable | Active fork |
| Snapdrop | Browser | Browser | WebRTC | Same network | Yes | Text | ? | n/a | Acquired by LimeWire; sign-up for some features |
| KDE Connect (iOS) | App, share files/URLs from any app | Win/Mac/Linux | LAN, paired | Pairing | ? | Manual clipboard send (no auto-sync on iOS) | ? | Virtual touchpad/keyboard, ping | Active; backgrounding problems |
| Phone Link / Link to Windows | "Link to Windows" in share sheet | Windows only | BT LE plus MS account (Wi-Fi involvement unclear) | Pairing via Phone Link | PC notification on arrival | Fewer features on iPhone than Android | ? | PC-to-iPhone via right-click Share, "My Phone" | Active, reliability complaints |
| Intel Unison | App | Windows | ? | ? | ? | ? | Users reported format change during transfer (forum) | n/a | Discontinued June 30, 2025 |
| Quick Share (Google) | No iPhone app | Windows (Android peers only) | ? | n/a | n/a | n/a | n/a | Android-to-AirDrop bridge | No iPhone-to-Windows path |
| Blip | App, share menu, scan and send docs | Win/Mac (Linux early access) | Direct; works across networks too | Account login | Tap notification to auto-open/accept; "blind receive" asked for but not documented | Clipboard (user review) | ? | Right-click "blip" on Windows; resume after connection loss; no size limit; free personal license; proprietary | Active |
| Warpinator | iOS listing exists (iOS 13+) | Linux (Mint); Windows via ports | LAN | Group code | ? | Android port added text messaging Dec 2025 | ? | n/a | iOS listing exists; officialness unverified |
| Send Anywhere | App | Win/Mac/Linux | Relay/P2P | One-time 6-digit code | ? | ? | ? | Freemium | Active (details unverified) |
| Feem | App | Desktop | LAN, "no servers, no cloud" | ? | ? | ? | ? | n/a | Status unverified |
| Dukto | No iOS | Desktop | LAN | n/a | n/a | n/a | n/a | n/a | Marked discontinued |

### Cited Findings
- **LocalSend: transport and security.** Uses a REST API with a separately documented protocol. All data goes over HTTPS with a TLS certificate generated on each device. — [LocalSend GitHub](https://github.com/localsend/localsend)
- **LocalSend: sending and discovery.** You can send directly to a receiver's IP. Favorites are probed directly, which works around multicast discovery failures. — [LocalSend GitHub](https://github.com/localsend/localsend)
- **LocalSend: desktop modes.** Portable mode (v1.13.0+) and `--hidden` tray-only start (v1.15.0+). The CLI sends files, directories and text, keeps directory structure, and skips empty directories. — [LocalSend GitHub](https://github.com/localsend/localsend)
- **LocalSend: setup requirements.** Needs inbound TCP+UDP 53317. AP isolation on the router or guest Wi-Fi blocks it. The Windows network must be "Private". iOS and macOS need the Local Network permission. VPNs must allow LAN. For slow speeds the advice is 5 GHz or disabling encryption. iOS 13 minimum; sharing from other apps needs iOS 14. — [LocalSend GitHub](https://github.com/localsend/localsend)
- **LocalSend: settings.** Has a Destination (save folder) setting and "Quick Save", which auto-accepts with no prompt. PCWorld advises against Quick Save outside your home network. An optional PIN adds verification before accepting. — [PCWorld](https://www.pcworld.com/article/2288153/localsend-a-free-super-fast-way-to-transfer-files-over-wi-fi.html); [TechSpot](https://www.techspot.com/downloads/7814-localsend.html?rand=98523)
- **LocalSend: destination UX.** The default save location is reportedly ~/Downloads. A user asked for the destination picker on the main Receive page instead of buried in Settings. — [engineered.at](https://engineered.at/articles/sharing-files-between-your-devices-with-localsend); [GitHub discussion #1348](https://fr.github.com/localsend/localsend/discussions/1348)
- **PairDrop: pairing.** Persistent pairing via 6-digit code or QR ("you find your devices even after reopening"). Temporary public rooms via 5-letter code. TURN fallback for devices behind NAT. — [PairDrop GitHub](https://github.com/schlagmichdoch/PairDrop)
- **PairDrop: content handling.** Multiple files download as a ZIP. It warns before you close during a transfer. You can paste files or text first and pick the recipient afterwards. HEIC is converted via heic2any. — [PairDrop GitHub](https://github.com/schlagmichdoch/PairDrop)
- **Snapdrop.** The README says it was acquired by LimeWire; PitchBook dates this Feb 11, 2025. Some features now need sign-up. — [Snapdrop GitHub](https://github.com/RobinLinus/snapdrop); [PitchBook](https://pitchbook.com/profiles/company/752589-55); [Privacy Guides forum](https://discuss.privacyguides.net/t/pairdrop-and-snapdrop/28416)
- **Phone Link (iPhone): flow.** Share sheet, then "Link to Windows", then pick the PC. The PC shows a notification. PC-to-phone goes through right-click Share, then "My Phone". Started as an Insider rollout in Dec 2024. — [Windows Insider blog](https://blogs.windows.com/windows-insider/2024/12/11/sharing-files-between-your-iphone-and-windows-pc-rolling-out-to-windows-insiders/); [MS Answers](https://answers.microsoft.com/en-us/insider/forum/all/sharing-your-files-between-your-iphone-and-windows/356329f5-107c-4c57-91c1-5906dfe29c6a)
- **Phone Link (iPhone): requirements.** Microsoft's Start-menu mobile device page lists "Send Files" for iPhone. It requires a Bluetooth LE connection and a Microsoft account. — [Microsoft Support](https://support.microsoft.com/en-us/windows/mobile-device-in-start-menu-21676d6a-3bc3-439a-aaa3-7463b91cda79)
- **Intel Unison.** Discontinued June 30, 2025. — [Tom's Hardware](https://www.tomshardware.com/software/intel-discontinues-unison-app-for-connecting-pcs-and-smartphones); [9to5Google](https://9to5google.com/2025/04/03/intel-unison-app-shutting-down/)
- **Quick Share for Windows.** Supports Android phones only. The iPhone path is Android (Pixel 10 first, then more, including Galaxy S24–S26) to AirDrop, and the iPhone must set "Everyone for 10 minutes". — [Android.com Quick Share with iPhone](https://www.android.com/intl/en_ph/quick-share/with-iphone/); [Google blog](https://blog.google/products/android/quick-share-airdrop/); [MacRumors Feb 2026](https://www.macrumors.com/2026/02/11/airdrop-quick-share-interoperability-more-phones/)
- **Blip: platforms and integration.** iOS 15+, macOS 12.1+, Android 9+, Windows 10+. Windows has a right-click "blip" menu item. iPhone adds "Scan & Send Documents" and appears in the share menu. — [MakeTechEasier](https://maketecheasier.com/blip-fastest-file-transfer-cross-platforms); [Android Authority](https://www.androidauthority.com/blip-hands-on-better-quick-share-airdrop-3659836/); [Cult of Mac](https://www.cultofmac.com/reviews/blip-file-transfer)
- **Blip: transfer behavior.** Claims to keep progress if the connection drops (resume) and no size limit. Tapping the notification auto-opens the app and accepts. A user asked about "blind receive" (no acknowledgement) but it isn't documented. — [App Store](https://apps.apple.com/app/id6463305181); [Podfeet](https://www.podfeet.com/blog/2025/02/blip/); [TidBITS comment](https://tidbits.com/?p=67825)
- **KDE Connect iOS: features.** Manual shared clipboard, file and URL sharing from any app, touchpad/keyboard. Received files land in a KDE Connect folder in Files, which users struggle to find. — [App Store](https://apps.apple.com/us/app/kde-connect/id1580245991)
- **KDE Connect iOS: background limits.** Automatic clipboard sync is not possible because of iOS background limits (developer reply). — [App Store](https://apps.apple.com/us/app/kde-connect/id1580245991)
- **Warpinator.** An iOS App Store listing exists (iOS 13+). The Android port added text messaging Dec 28, 2025. — [App Store](https://apps.apple.com/mx/app/warpinator/id1609289992); [F-Droid](https://f-droid.org/en/packages/slowscript.warpinator) (search-summary only)
- **Send Anywhere, Feem, Dukto.** Send Anywhere uses a one-time 6-digit code and is freemium. Feem is "no servers, no cloud". Dukto is marked discontinued with no iOS. — [AlternativeTo Feem](https://alternativeto.net/software/feem/); [AlternativeTo Warpinator](https://alternativeto.net/software/warpinator/) (search-summary only; weak source)
- **Prior art for Transfer's exact architecture.** Community projects use an iOS Shortcut "Get Contents of URL" POST to a PC server: a filename header with "Repeated Item", or a Form body with field name "file" (described as "the key fix after hours of trouble"). — [bariseksi/iphone-shortcuts-media-transfer](https://www.Github.com/bariseksi/iphone-shortcuts-media-transfer); [file-upload-server-python](https://github.com/nadikaprabhath/file-upload-server-python); [noenic/sharefall](https://github.com/noenic/sharefall)

### Inferences
- **Steal from LocalSend:** a fixed default port plus a configurable override, a manual-IP fallback, favorites with direct probing, start-hidden, and explicit firewall/Private-network guidance. Transfer could even speak the LocalSend protocol, since it is documented, so the LocalSend app also works as a sender.
- **Steal from PairDrop:** persistent pairing via code or QR, a warning before closing mid-transfer, and paste-then-choose-recipient.
- **Steal from Blip:** resume after a dropped connection.
- **Avoid:** account requirements (Phone Link, Blip) and cloud dependence or acquisition risk (Snapdrop/LimeWire).
- **Transfer's main weakness:** it is a Shortcut sender with no discovery. It needs a stable address for each PC (static IP/DHCP reservation, mDNS hostname, or a "choose device" menu in the Shortcut). Shortcut HTTP POST has known bugs, so test multipart vs file body early.

### Gaps
- **Unverified from background knowledge:**
  - LocalSend's Quick Save, PIN and Destination are now confirmed by secondary sources (see above). How Quick Save and PIN interact, and whether there is a transfer history, remain unverified. The Nov 2024 App Store complaint of "no path setting" likely refers to the iOS app, where saving goes to the Files/Photos sandbox.
  - AirDrop auto-accept for same Apple ID.
  - Feem, Send Anywhere and Dukto details.
- **Phone Link:** whether iPhone file sharing is now GA for all users, and its actual transport speed (Wi-Fi vs BLE), are not confirmed.
- **Warpinator iOS:** whether the listing is an official Mint project or a third-party port is unverified.

## Q2. What do users repeatedly complain about?

### Takeaway
Discovery and network setup are by far the top pain for LAN tools: firewall, Public network profile, AP/guest isolation, VPNs, iOS Local Network permission, port binding. iOS background limits come next: transfers stall when the sending app leaves the foreground or the screen locks. After that come files landing in hard-to-find folders and Live Photo/HEIC format surprises. Phone Link on iPhone is widely called unreliable.

### Cited Findings
- **LocalSend: asymmetric discovery.** "Computers can't find iPhone easily or the connection gets refused. Works ok the other way around" (App Store review, via search summary). — [App Store LocalSend](https://apps.apple.com/gb/app/localsend/id1661733229)
- **LocalSend: port binding on Windows.** A Windows user reports LocalSend can't bind its default port 53317 after reboots; the workaround is another port. — [TechSpot/Neowin via search](https://www.neowin.net/forum/topic/1443832-localsend-1150/) (search-summary only)
- **LocalSend: receiver must be open.** One test found discovery worked only while the receiver was actively on its tab. — [WindowsForum](https://windowsforum.com/news/windows-11-iphone-transfers-localsend-for-lan-blip-remote.442524/?amp=1) (search-summary only)
- **LocalSend: Windows fixes.** Third-party fix guides cover re-enabling the firewall and adding an allow rule, Network Discovery, and the Private profile. — [TheWindowsClub](https://www.thewindowsclub.com/localsend-not-working-or-finding-device-on-windows-pc); [TecnoBits](https://tecnobits.com/en/fix-localsend-not-finding-devices/)
- **LocalSend App Store complaints:**
  - "I see no path setting or clear button of any kind in the app" (Gamcrazy, 11/13/2024). Received files are stuck in a system folder.
  - "the media filtering is pretty poor"; the limited-photo-access warning covers items on screen (Yesimahuman).
  - The Windows Store build "has an old application name so it doesn't work" (kemcards, 11/22/2025).
  - Failure on a corporate network (ErisDaCatgirl, 04/14/2025).
  — [App Store reviews](https://apps.apple.com/us/app/localsend/id1661733229?see-all=reviews)
- **HN on LocalSend and similar tools.** Main critique: they only do "the last step" of AirDrop, because both devices must already be on the same Wi-Fi. — [HN mirror](https://brianlovin.com/hn/39662721); [HN mirror 2](https://hn.nuxt.dev/item/47933208)
- **KDE Connect iOS: foreground dependence.**
  - Reviewers say transfers stall when the app leaves the foreground, and ping only works while the app is open. — [App Store](https://apps.apple.com/us/app/kde-connect/id1580245991)
  - Bug tracker entries: "Lose connection to remote device on screen lock" and "no connect when Device is locked". — [KDE Bug 452183](https://bugs.kde.org/show_bug.cgi?id=452183); [KDE Bug 454041](https://bugs.kde.org/show_bug.cgi?id=454041)
  - The maintainer view (via search summary): "iOS is very much designed around foreground interactions". — [KDE Bug 498238](https://bugs.kde.org/show_bug.cgi?id=498238)
- **Apple developer forums: screen lock.** Even BGContinuedProcessingTask (the iOS 26 API) expires on screen lock during an ongoing upload. — [Apple Dev Forums 796138](https://developer.apple.com/forums/thread/796138)
- **Phone Link on iPhone:**
  - "File failed to send" errors. — [MS Answers](https://answers.microsoft.com/en-us/insider/forum/all/sharing-your-files-between-your-iphone-and-windows/356329f5-107c-4c57-91c1-5906dfe29c6a)
  - "every time I try to transfer my photos… it fails"; it may use Bluetooth even on Wi-Fi. — [MS Tech Community](https://techcommunity.microsoft.com/discussions/Windows10space/cant-transfer-photos-from-my-phone-via-phone-link-app/4418273)
  - Called "problematic on Apple phones… iOS 26 simply aggravated the problems". — [MS Q&A](https://learn.microsoft.com/en-us/answers/questions/5855713/partially-successful-phone-link-ios)
  - A memory leak in the Cross Device service when transferring many files (Windows build 26200.x). — [MS Tech Community](https://techcommunity.microsoft.com/discussions/windows11/cross-device-service-seems-to-leak-memory-when-transferring-a-lot-of-files-over-/4522669)
- **Live Photos.** They lose pairing (HEIC plus .mov sidecar) outside Apple's ecosystem. — [Apple Community 255509521](https://discussions.apple.com/thread/255509521)
- **HEIC conversion by iOS:**
  - iPhones convert to JPEG/MOV when sharing ("Most Compatible" vs "Keep Originals"). — [Apple Community 251309845](https://discussions-cn-prz.apple.com/thread/251309845)
  - "Getting HEIC photos, not JPG when copying to Win 11 PC". — [Apple Community](https://discussions-jp-prz.apple.com/thread/256121184)
  - Intel Unison users reported a "file format change during transfer". — [Intel Community](https://community.intel.com/t5/Intel-Unison-App/File-format-change-during-transfer/m-p/1540698)
- **iOS Shortcuts HTTP POST pitfalls.** POST to insecure HTTP can fail with "there was a problem running the shortcut". There are reported bugs with File/JSON bodies. — [Apple Dev Forums 731834](https://developer.apple.com/forums/thread/731834); [Apple Community 254598909](https://discussions-jp-prz.apple.com/thread/254598909)

### Inferences
- **Transfer's biggest risks** are Windows firewall/Public profile on first run and the Shortcut being suspended on lock for large videos.
- **Mitigations:**
  - Add a firewall rule automatically at install/first run, or detect the Public profile and show a fix button.
  - Show the PC's address and a test URL in the window.
  - Show save-folder location and "Open folder" prominently.
- **"Receiver only runs while window open"** matches users' top LocalSend complaint (needs app open). If Transfer keeps this, it should be very loud about it. Ideally offer minimize-to-tray (which LocalSend has via `--hidden`).
- **Live Photos:** Shortcuts' "Get" of a Live Photo usually yields only the still. Decide whether to send both parts or accept still-only (unverified, needs test).

### Gaps
- **Reddit not mined directly** (no direct fetch). Complaint frequency is qualitative, not counted.
- **No LocalSend-specific GitHub issue found** for iOS lock/background interruptions or HEIC/Live Photos. The search tool didn't surface them, which doesn't mean they don't exist.
- **No benchmarked speed data** for any tool on iPhone-to-PC.

## Q3. What do users praise or call "magic"?

### Takeaway
Praise centers on four things: "it just works" cross-platform, no account or internet, free/open source, and reliability that beats AirDrop itself. The "magic" moments are the ones with zero ceremony: the device appears in the share sheet, a tap on the notification accepts, and the clipboard arrives instantly.

### Cited Findings
- **LocalSend App Store praise:**
  - "as seamless as Airdrop but works with Windows", about 5 minutes of setup (12/11/2024).
  - "my clipboard is shared easily and instantly".
  - "Way Better than Apple's Own AirDrop", succeeding where AirDrop to a MacBook often failed.
  - "doesn't pull any of the arbitrary restrictions of airdrop", and the share-with-link option works for people without the app.
  - "basically AirDrop but for everything… works without internet".
  — [App Store reviews](https://apps.apple.com/us/app/localsend/id1661733229?see-all=reviews)
- **LocalSend on HN.** Praised for wide platform availability and easy GUI; reported 850 points on HN. — [HN mirror](https://brianlovin.com/hn/39662721); [Dev.to](https://dev.to/jtorchia/localsend-i-installed-it-across-my-entire-stack-and-it-replaced-airdrop-but-theres-a-tradeoff-1dcf)
- **Blip praise.** "This file transfer app has changed my life". The transfer happens "instantly" if logged in. Tapping the notification auto-opens and accepts. — [Tom's Guide](https://www.tomsguide.com/phones/this-file-transfer-app-has-changed-my-life-im-annoyed-i-didnt-find-it-sooner); [Podfeet](https://www.podfeet.com/blog/2025/02/blip/)
- **Phone Link press framing.** Coverage called share-sheet integration "AirDrop for Windows is finally here", showing appetite for native share-sheet presence. — [Tom's Guide](https://www.tomsguide.com/computing/windows-operating-systems/airdrop-for-windows-is-finally-here-microsoft-announces-new-way-to-easily-share-files-between-your-iphone-and-pc); [TechRadar](https://techradar.com/phones/microsoft-finally-delivers-airdrop-style-file-sharing-between-iphones-and-pcs-heres-how-it-works)

### Inferences
- **The "magic" bar** is: share sheet, one tap on the target PC, file appears on the PC with a toast, and one click opens it. A Shortcut can get close if it skips a device-picker when only one PC is reachable, or remembers the last target.

### Gaps
- No quantitative satisfaction data. Praise quotes are a small App Store sample.

## Q4. Which features are rare but highly valued?

### Takeaway
Text/clipboard and link handoff, persistent pairing (QR/code), resume, a choosable and visible save folder, auto-accept from trusted devices, and multi-device targets are valued and uneven across tools. Nobody does "HEIC to JPG on receive, optional" plus "Live Photo preserved" well.

### Cited Findings
- **Clipboard/text.** LocalSend reviewers praise instant clipboard. KDE Connect iOS clipboard is manual only, because of iOS limits. Blip's clipboard is praised by a Windows user. PairDrop sends text. Warpinator's Android port only added text messaging in Dec 2025. — [LocalSend reviews](https://apps.apple.com/us/app/localsend/id1661733229?see-all=reviews); [KDE Connect App Store](https://apps.apple.com/us/app/kde-connect/id1580245991); [AlternativeTo Blip](https://alternativeto.net/software/blip/about); [PairDrop](https://github.com/schlagmichdoch/PairDrop)
- **Links.** KDE Connect shares URLs from any app. — [KDE Connect App Store](https://apps.apple.com/us/app/kde-connect/id1580245991)
- **Persistent pairing via QR/code.** PairDrop (6-digit/QR); Send Anywhere (6-digit one-time). — [PairDrop](https://github.com/schlagmichdoch/PairDrop); [AlternativeTo](https://alternativeto.net/software/feem/)
- **Resume after a dropped connection.** Blip only among those checked. — [App Store Blip](https://apps.apple.com/app/id6463305181)
- **Save folder control.** Users complain when it's missing (LocalSend iOS review; KDE Connect folder hard to find). — [LocalSend reviews](https://apps.apple.com/us/app/localsend/id1661733229?see-all=reviews); [KDE Connect App Store](https://apps.apple.com/us/app/kde-connect/id1580245991)
- **Trust and auto-accept.** Blip has notification-tap accept; "blind receive" was requested and is undocumented. AirDrop 26.2 adds "Known AirDrop Contacts" management. — [TidBITS](https://tidbits.com/?p=67825); [iDownloadBlog](https://www.idownloadblog.com/2026/01/13/airdrop-contacts-iphone/)
- **HEIC conversion.** Only PairDrop documents conversion (heic2any). — [PairDrop](https://github.com/schlagmichdoch/PairDrop)
- **Document scanning as a send source.** Blip on iPhone. — [Cult of Mac](https://www.cultofmac.com/reviews/blip-file-transfer)

### Inferences
- **Feature priorities for Transfer.** Each is cheap to build with the Shortcut plus local-server model:
  - Text/URL payloads: open URLs in the browser or copy text to the clipboard on receipt.
  - Transfer history with "show in folder".
  - Save-folder picker with optional date/sub-folder rules.
  - Optional HEIC to JPG on the receiver side. Windows lacks native HEIC without the extension.
  - Per-device shared token instead of accept prompts (trusted sender auto-accept).
  - QR code in the desktop window to provision the Shortcut with IP/port/token.
- **Gap no tool fills well.** Reliable large-video send while the phone locks, with honest progress and resume. Even Apple's new background API expires on lock.

### Gaps
- Whether any tool preserves Live Photos (still plus video pair) to Windows was not verified.

## Q5. What changed in 2025–2026?

### Takeaway
- iOS 26 shipped Wi-Fi Aware worldwide under DMA pressure.
- The EU is pushing for AirDrop alternatives to get equal OS integration, such as the share menu. Full compliance status in late 2026 is unverified.
- Google made Quick Share interoperate with AirDrop (Pixel 10 in Nov 2025, expanding in 2026), but only in "Everyone for 10 minutes" mode.
- iOS 26.2 added AirDrop codes for non-contacts.
- Intel Unison died, and Snapdrop went to LimeWire.
- None of this created a native iPhone-to-Windows path. A third-party app or Shortcut is still required.

### Cited Findings
- **Wi-Fi Aware.** iOS/iPadOS 26 supports Wi-Fi Aware, enabling cross-platform P2P Wi-Fi, and Apple made the framework available worldwide. The EU spec requires Wi-Fi Aware 4.0 in iOS 26 and 5.0 within 9 months of the spec. — [heise](https://heise.de/-10446649); [MacRumors](https://www.macrumors.com/2025/06/21/ios-26-adding-two-new-wi-fi-features/); [EU DMA portal](https://digital-markets-act.ec.europa.eu/businesses-portal/interoperability/apple-specification-proceedings-interoperability-connected-devices-and-request-based-process_en)
- **EU equal-integration push.** The EU reportedly demands that AirDrop alternatives be integrated as prominently as AirDrop (e.g., the sharing menu). — [heise](https://heise.de/-10962179); [heise](https://heise.de/-11118775)
- **Wi-Fi Aware limits.** Macwelt argues Wi-Fi Aware won't replace AirDrop: reportedly iPhone 12+ only, and app adoption is up to developers. — [Macwelt](https://www.macwelt.de/article/2824392/warum-airdrop-trotz-eu-verordnung-geschlossen-bleibt.html)
- **Quick Share–AirDrop interop.** Launched on Pixel 10 Nov 20, 2025. It works only with iPhone "Everyone for 10 minutes"; Google wants Contacts Only later. It expanded to more phones in 2026. — [9to5Google](https://9to5google.com/2025/11/20/android-quick-share-airdrop-pixel-10/); [MacRumors](https://www.macrumors.com/2025/11/20/iphone-android-airdrop-quickshare/); [MacRumors Feb 2026](https://www.macrumors.com/2026/02/11/airdrop-quick-share-interoperability-more-phones/)
- **iOS 26.2 AirDrop codes.** Non-contacts must exchange a code. Requires 26.2 on both sides. Managed via Settings > General > AirDrop > Manage Known AirDrop Contacts. Reports of a 30-day window conflict with later reports. — [9to5Mac](https://9to5mac.com/2025/12/12/ios-26-2-adds-new-airdrop-codes-feature-heres-how-it-works/); [Six Colors](https://sixcolors.com/post/2025/12/airdrop-codes-allow-temporary-persistent-contact/); [heise](https://heise.de/-11083899)
- **Phone Link iPhone file sharing.** Insider rollout Dec 2024. — [Windows Insider blog](https://blogs.windows.com/windows-insider/2024/12/11/sharing-files-between-your-iphone-and-windows-pc-rolling-out-to-windows-insiders/)
- **Unison and Snapdrop.** Intel Unison discontinued June 30, 2025. Snapdrop acquired by LimeWire (Feb 2025). — [Tom's Hardware](https://www.tomshardware.com/software/intel-discontinues-unison-app-for-connecting-pcs-and-smartphones); [PitchBook](https://pitchbook.com/profiles/company/752589-55)
- **iOS 26 background API.** BGContinuedProcessingTask exists but expires on lock during uploads (developer report). — [Apple Dev Forums](https://developer.apple.com/forums/thread/796138)

### Inferences
- **Wi-Fi Aware won't help Transfer.** Shortcuts can't use Wi-Fi Aware, and Windows/Mac receivers don't speak it. Same-LAN HTTP stays the right transport.
- **An EU share-sheet opening would favor native apps.** If it materializes, LocalSend-style native apps could become stronger competitors to a Shortcut. That matters little for a personal tool.

### Gaps
- Whether Apple met the 2026 EU deadlines (Wi-Fi Aware 5.0, share-menu parity) could not be confirmed.
- An unverified user claim that an iOS 26.3 changelog fixed an AirDrop flaw letting unauthorized phones send files. Not checked against Apple notes.
- Whether Phone Link iPhone file sharing is generally available outside Insiders by Dec 2026 is unconfirmed.
