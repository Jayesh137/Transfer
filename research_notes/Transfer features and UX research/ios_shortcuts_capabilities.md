# iPhone-side sender built only from Apple Shortcuts: capabilities and limits (as of December 2026)

Scope: what a free Apple Shortcut (no custom app, no paid developer account) can do to send files from an iPhone 13 mini to the "Transfer" desktop receiver at `http://<name>-transfer.local:8765` (POST /upload with a raw body and X-Filename/X-Transfer-Token headers), and the free fallbacks.

**Version caveat (read first):** It is December 2026, so iOS 27 has very likely shipped. WWDC26 (June 2026) presented new Shortcuts features, and a RoutineHub listing is already titled "iOS 27 Apple Shortcut" ([RoutineHub](https://routinehub.co/shortcut/5195/)). The WWDC26 session transcript itself refers to "iOS 26" in one place, so the version that ships its features is ambiguous ([Apple WWDC26 session 310](https://developer.apple.com/videos/play/wwdc2026/310/)). The iPhone 13 mini runs iOS 26. Whether it gets iOS 27 was not checked. This was not verified and should be confirmed. Where a source names an iOS version, these notes keep that version.

**Method caveat:** About 16 searches and fetches. Most hard limits (body size, timeout, background behavior) are not documented by Apple. The evidence is open-source projects that do almost exactly what Transfer does, plus forum and blog reports. Nothing here was tested on a device. Several secondary sources look AI-written (for example bryanwhiting.com and some HEIC how-to blogs) and are marked as weak.

---

## 1. Share Sheet input: HEIC vs JPEG, Live Photos, ProRAW, HDR/Cinematic video, filenames and metadata

### Takeaway
The best first-hand evidence says a Share Sheet Shortcut that posts the input item gets the original file: HEIC stays HEIC, with its original IMG_xxxx name and embedded EXIF capture date. Live Photos arrive only as the still image, with the paired MOV dropped. No source covered ProRAW (DNG) or Cinematic/HDR video, so those are gaps.

### Cited Findings
- The open-source "phone-inbox" project (a Shortcut that POSTs to a Windows PC) says files arrive "as originals, uncompressed, with their original names". Its example shows `IMG_4821.HEIC` arriving and a 47.9 MB .MOV. The PC sets file dates from the capture date embedded in the file (via ExifTool), which implies EXIF survives the trip. — [4rvyn/phone-inbox](https://github.com/4rvyn/phone-inbox)
- The same project says "Live Photos arrive as still images, because Shortcuts passes only the image". — [4rvyn/phone-inbox](https://github.com/4rvyn/phone-inbox)
- phone-inbox gets the filename from Shortcut variables. It sends the headers `X-Name` = the item's Name and `X-Ext` = the item's File Extension. Without them, files are named by date. This is directly analogous to Transfer's `X-Filename` design. — [4rvyn/phone-inbox](https://github.com/4rvyn/phone-inbox)
- Images that have no embedded date (web and messenger images) get the send date. — [4rvyn/phone-inbox](https://github.com/4rvyn/phone-inbox)
- A MacRumors thread says the Name of a photo item from Photos is a generic name like "IMG_5243". — [MacRumors forum](https://spy.macrumors.com/threads/shortcut-to-save-photos-to-a-specific-album.2434522)
- The "Get Details of Images" action offers fields such as Date Taken. One tester found that "Creation Date" and "Last Modified Date" returned the current time, while "Date Taken" returned the correct capture date. — [Leancrew (Dr. Drang), 2018](https://leancrew.com/all-this/2018/10/image-info-shortcut/); action reference: [Matthew Cassinelli – Get Details of Images](https://matthewcassinelli.com/actions/get-details-of-images/)
- "Convert Image" can convert to JPEG. Many HEIC-to-JPG shortcuts use it, which confirms the input is HEIC unless you convert it. — [Danny White](https://www.dannywhite.net/notes/heic-to-jpg/); [bigbrin utility shortcut](https://shortcuts.bigbrin.com/heic-to-jpg.html)
- Blog claim: a Live Photo is a HEIC still plus a short MOV, and converting it gives only the still frame. — [Compresto blog](https://compresto.app/blog/convert-heic-to-jpg-iphone) (weak secondary source)
- The actions "Get Latest Photos", "Get Latest Live Photos", "Get Latest Videos" (and, per the same index, "Get Latest Screenshots") exist. Cassinelli also publishes a "Convert Live Photo into Video or GIF" shortcut, which suggests the motion part can be extracted with extra actions. — [Cassinelli – Get Latest Live Photos](https://matthewcassinelli.com/actions/get-latest-live-photos/); [Cassinelli – Photos actions](https://matthewcassinelli.com/action_groups/media/photos); [Convert Live Photo into Video or GIF](https://matthewcassinelli.com/shortcuts/convert-live-photo-into-video-or-gif)
- The "clipbridge" project suggests adding Convert Image to JPEG before upload when the source format may cause problems. — [matyaskovecses/clipbridge](https://github.com/matyaskovecses/clipbridge)

### Inferences
- Transfer should send the input item untouched (Request Body = File) and read the name from `Name` + `File Extension`. Do not add Convert Image, because that would lose HEIC and possibly EXIF. JPEG conversion could be an optional desktop-side feature instead.
- Live Photos: to send the MOV too, the Shortcut would need extra steps (for example a Live Photo to video conversion). Those produce a re-encoded video, not the original paired .MOV with its matching content identifier. So a true Live Photo pair can't be reproduced by Shortcuts alone. This is unverified and needs a device test.
- The receiver should take dates from embedded EXIF/QuickTime metadata, not from the upload time, as phone-inbox does.

### Gaps
- ProRAW (DNG): no source says whether the Share Sheet hands a Shortcut the DNG or a rendered HEIC/JPEG. The iPhone 13 mini can't shoot ProRAW anyway (that is a Pro-model feature, from general knowledge, not sourced here), but it may receive DNGs from other devices.
- Cinematic video and HDR (Dolby Vision) video: no source says whether the original HEVC/Dolby Vision file is passed through or transcoded. The phone-inbox .MOV example suggests the original is passed through, but HDR was not addressed.
- Whether photos stored only in iCloud ("Optimize iPhone Storage") are downloaded in full before being handed to the Shortcut was not found.
- Apple publishes no official documentation on the Share Sheet input format for Shortcuts.

---

## 2. "Get Contents of URL": body size, streaming, memory, timeouts, background, progress, http:// LAN, Local Network prompt, .local

### Takeaway
"Get Contents of URL" can POST a raw File body to a plain-http LAN address, and projects like this one work for photos and ordinary videos (tens of MB). The hard limits are undocumented. The evidence points to memory and time limits (especially when the Shortcut runs outside the Shortcuts app, as from the Share Sheet), a reported but unofficial timeout of roughly 30-60 s, no progress UI, and conflicting reports on whether the upload survives a screen lock. Multi-GB videos are high risk and should be treated as unsupported until tested on a device.

### Cited Findings
- **Request body options:** Apple says that when the method is POST, PUT or PATCH, a "Request Body" parameter appears with JSON, Form, or File options. — [Apple Support – Request your first API in Shortcuts](https://support.apple.com/en-au/guide/shortcuts/apd58d46713f/ios)
- **Raw File body precedent:** clipbridge POSTs to a LAN `/file` endpoint with Request Body = File and the filename in a header or query parameter, at an `http://192.168.x.x:port/...` URL with a token. This is the same pattern as Transfer. — [clipbridge](https://github.com/matyaskovecses/clipbridge)
- **Form/multipart precedent:** phone-inbox uses a form field named "File" containing the item. — [phone-inbox](https://github.com/4rvyn/phone-inbox). Cassinelli says that for multipart, choose "Form" and add files as field values. — [Cassinelli – Get Contents of URL](https://matthewcassinelli.com/actions/get-contents-of-url/)
- A weak source claims the "File" body option "may not work reliably" and recommends Form. It cites only unnamed community reports. — [bryanwhiting.com (Jan 2026)](https://www.bryanwhiting.com/ai/2026-01-11-can-ios-send-payloads/). The working File-body project above contradicts this. — [clipbridge](https://github.com/matyaskovecses/clipbridge)
- **Memory and time limits:** The developer of the free "Actions" app says iOS "limits how much memory and time an action gets when it runs in the background". The failure is usually "a large file, like a video", because some actions "must load the whole file into memory". Shortcuts then shows an "unknown error", and the same file can work on a Mac. His suggested workarounds are to run from inside the Shortcuts app, restart, or use a Mac. — [Sindre Sorhus – Actions](https://sindresorhus.com/actions)
- **Timeout:** There are unofficial reports of a ~60 s network-request timeout. — [bryanwhiting.com](https://www.bryanwhiting.com/ai/2026-01-11-can-ios-send-payloads/) (weak, unsourced). An Apple Developer Forums thread describes a ~30 s intent timeout that blocks large uploads over slow links. That concerns custom App Intents, not the built-in action. — [Apple Dev Forums 788242](https://developer.apple.com/forums/thread/788242)
- The free "Actions" app adds a "Get Contents of URL (Extended)" action with a timeout setting and full response details (status and headers). — [Sindre Sorhus – Actions](https://sindresorhus.com/actions)
- **"Allow Sharing Large Amounts of Data":**
  - Location: Settings > Shortcuts > Advanced. — [Apple Support – privacy settings](https://support.apple.com/guide/shortcuts/adjust-privacy-settings-apd961a4fc65/ios)
  - phone-inbox says that on iOS 18.7 the path is Settings > Apps > Shortcuts > Advanced. — [phone-inbox](https://github.com/4rvyn/phone-inbox)
  - Both phone-inbox and ios-shortcuts-files-to-pc require this setting for large or bulk transfers. — [drshajul/ios-shortcuts-files-to-pc](https://github.com/drshajul/ios-shortcuts-files-to-pc)
- **Screen lock / background, conflicting reports:**
  - "Transfer stops as soon as iPhone screen goes off… keep the screen on while you are transfering too many photos or huge videos." — [drshajul/ios-shortcuts-files-to-pc](https://github.com/drshajul/ios-shortcuts-files-to-pc)
  - Contradicted by "You can lock the phone while it sends." — [phone-inbox](https://github.com/4rvyn/phone-inbox)
  - The difference may come from the iOS version or file size. This is unresolved.
- **Local Network permission:** phone-inbox says to allow Shortcuts under Settings > Privacy & Security > Local Network, which implies Shortcuts triggers the standard Local Network prompt. — [phone-inbox](https://github.com/4rvyn/phone-inbox). Developers report inconsistent Local Network permission behavior on iOS 17.x-18.x:
  - Access worked even when denied.
  - Granting access didn't take effect until a reboot.
  - Bug FB18502752 was filed against the iOS 18.6 beta.
  - Sources: [Apple Dev Forums 790307](https://developer.apple.com/forums/thread/790307); [766133](https://developer.apple.com/forums/thread/766133); [750576](https://developer.apple.com/forums/thread/750576)
- **Plain http:// works:** The LAN projects above use `http://` to IP addresses. — [clipbridge](https://github.com/matyaskovecses/clipbridge); [phone-inbox](https://github.com/4rvyn/phone-inbox)
- **.local / mDNS:**
  - Several write-ups use `.local` URLs in Get Contents of URL (for example `http://raspberrypi.local:3001/...`) without reporting problems. — [Steve Simkins](https://stevedylan.dev/posts/api-calls-in-ios-shortcuts/); [Jan Alonzo (Jul 2026)](https://janalonzo.info/posts/20260712-ios-shortcuts-api)
  - One author could not use a `.local` Bonjour name in the Shortcuts *SSH* action and had to use the IP address. — [TheDigitalPictureFrame](https://thedigitalpictureframe.com/how-to-use-ios-shortcuts-to-control-your-digital-picture-frame-via-iphone-siri-or-your-apple-watch/)
  - iOS resolves `.local` names via mDNS. — [Wikipedia – .local](https://en.wikipedia.org/wiki/.local)
- **Progress:** No source documents any upload progress indicator for Get Contents of URL. phone-inbox lists none and shows only a final "Sent to laptop" notification. — [phone-inbox](https://github.com/4rvyn/phone-inbox)

### Inferences
- Size guidance for the Transfer UX: photos and short videos (up to a few hundred MB) are probably fine. 1-10 GB videos are likely to fail, from memory pressure in the Share Sheet extension context and/or timeouts. This is unverified, and Transfer should test 100 MB, 500 MB, 1 GB and 4 GB files on iOS 26 with the screen on and locked.
- Because the receiver gets a raw body, it must handle truncated uploads (compare the Content-Length header with the bytes received) and report clear errors, since the phone may show only "unknown error".
- `.local` will probably resolve, but Windows mDNS responders and VPNs can break it. The Shortcut should store a fallback IP and the receiver should show it.
- The first run will probably show the Local Network prompt, attributed to "Shortcuts". Onboarding should tell users to tap Allow, and to reboot if access still fails after allowing it.
- Running the Shortcut from inside the Shortcuts app (or a Home Screen icon) rather than the Share Sheet may get more memory. That is a possible workaround for big files (inferred from the Sorhus FAQ).

### Gaps
- No official Apple figure for the maximum body size, the timeout, or whether File bodies are streamed or fully loaded in memory.
- No first-hand test of uploads over 1 GB from Shortcuts was found.
- Whether Get Contents of URL lets you set a Content-Type header for File bodies was not documented. Transfer should not rely on Content-Type.

---

## 3. Other entry points: Back Tap, Home Screen, widget, Control Center, Siri, Lock Screen, automations ("send latest screenshot", "send clipboard")

### Takeaway
Free Shortcuts can be started from the Share Sheet, a Home Screen icon, a widget, a Control Center control (iOS 18+), Siri, and Back Tap, which the iPhone 13 mini has (it has no Action Button). On iOS 26 or 27, the new screenshot, notification and keyboard automations let "send latest screenshot" run automatically. One tap from Back Tap or Control Center running "Get Latest Screenshots → POST" is the simplest one-tap path.

### Cited Findings
- Control Center: add a "Shortcut" control via Control Center > Add > Add a Control > Shortcut > Choose. — [Apple Support – Use Control Center to run shortcuts](https://support.apple.com/en-nz/guide/shortcuts/apd06a9201d4/ios)
- Apple's iOS 26 notes list Run Shortcut, Open App and Show Collection as Control Center/menu bar controls. — [Apple – What's new in Shortcuts 26](https://support.apple.com/en-us/125148)
- WWDC26 introduced "three new types: the screenshot automation, which runs when a screenshot is saved, the keyboard automation…, and the notification automation". It also says automations now live in the Shortcuts editor, and that shortcuts run from "Siri, Control Center, Action Button, and more". — [Apple WWDC26 session 310](https://developer.apple.com/videos/play/wwdc2026/310/)
- Conflicting reports:
  - A blog says iOS 26 has no screenshot trigger. — [automatemylife.blog](https://automatemylife.blog/ios-26-shortcuts-new-automations/)
  - Another places it in iOS 27. — [clipboardai.app](https://clipboardai.app/blog/articles/iphone-automation-shortcuts-clipboard)
  - Taken together with the WWDC26 = 2026 cycle, the screenshot automation is most likely an iOS 27 feature. This is unverified.
- Lock Screen: Gadget Hacks lists six ways to run shortcuts from the Lock Screen. — [Gadget Hacks](https://ios.gadgethacks.com/how-to/you-can-run-shortcuts-right-from-your-iphones-lock-screen-here-are-6-ways-do-0384270/)
- phone-inbox: tapping the shortcut's own icon (not the Share Sheet) runs a fallback that asks for photos. — [phone-inbox](https://github.com/4rvyn/phone-inbox)
- Wi-Fi trigger: Apple lists Wi-Fi among the automation triggers in the iOS 26 notes. That page describes the triggers for macOS personal automations. iOS has had a Wi-Fi trigger longer (general knowledge, not re-verified here). — [Apple – What's new 26](https://support.apple.com/en-us/125148)

### Inferences
- Recommended shortcut set:
  1. "Transfer" (Share Sheet + Home Screen fallback: Select Photos / Select File).
  2. "Send latest screenshot" (Get Latest Screenshots, count 1 → POST), bound to Back Tap (Settings > Accessibility > Touch > Back Tap; general knowledge) and to a Control Center control.
  3. "Send clipboard" (Get Clipboard → POST as a .txt file, or as text with a different X-Filename).
- On iOS 27 or later, an optional screenshot automation could auto-send every screenshot. Automations may need "Run Immediately" to be turned on so they don't ask for confirmation (general knowledge, unverified for the new trigger).
- A "When joining Wi-Fi X" automation could ping the receiver or show a "Transfer ready" notification. Auto-sending on Wi-Fi join is of limited use without a queue.

### Gaps
- Not confirmed which iOS version first offers the screenshot automation, or whether it runs without confirmation.
- No source in this session verified the Back Tap steps or widget behavior. These come from general knowledge.

---

## 4. Sending clipboard, Safari URL or text; reading the response; non-blocking "Sent" feedback

### Takeaway
A Shortcut can send any text it can get: the clipboard, Share Sheet input from Safari (URL or page), or typed text. It can read the HTTP response and show it in a notification, which is how existing projects give "Sent" feedback without blocking. There is no progress bar.

### Cited Findings
- clipbridge offers clipboard-to-PC and file-to-PC shortcuts against a local HTTP server. — [clipbridge](https://github.com/matyaskovecses/clipbridge)
- ios-shortcuts-files-to-pc includes one-way clipboard sync to the PC. — [drshajul/ios-shortcuts-files-to-pc](https://github.com/drshajul/ios-shortcuts-files-to-pc)
- phone-inbox ends with a "Show notification: Sent to laptop" step. — [phone-inbox](https://github.com/4rvyn/phone-inbox)
- The built-in Get Contents of URL returns only the response body. Status code and headers need a third-party action such as Actions' "Get Contents of URL (Extended)". — [Sindre Sorhus – Actions](https://sindresorhus.com/actions)
- 2026 write-ups show parsing JSON responses from Get Contents of URL into dictionaries. — [Jan Alonzo](https://janalonzo.info/posts/20260712-ios-shortcuts-api); [Apple Support API guide](https://support.apple.com/en-au/guide/shortcuts/apd58d46713f/ios)

### Inferences
- The receiver should return a short JSON body (for example `{"ok":true,"saved_as":"IMG_4821.HEIC","bytes":...}`). The Shortcut can show it with "Show Notification", which is non-blocking, as opposed to "Show Result" or "Show Alert", which block.
- The built-in action can't see status codes, so the receiver should put error information in the body (for example `{"ok":false,"error":"bad token"}`), and the Shortcut should branch with "If".

### Gaps
- No source confirmed whether "Get Contents of URL" throws or returns the body on HTTP 4xx/5xx in iOS 26. This needs a device test.

---

## 5. "Scan QR Code" and persisting data (pairing token and host)

### Takeaway
A "Scan QR/Bar Code" action is documented by Shortcuts experts. No source shows it was removed, but none confirms it on iOS 18/26 either. For storing pairing data, the WWDC26 Storage feature (Get/Set and iCloud-synced global values) is new and native. Saving to a file in iCloud Drive/Shortcuts, or a Dictionary inside the Shortcut, has long been the fallback.

### Cited Findings
- Cassinelli documents a "Scan QR/Bar Code" action that returns the text or URL found by the camera. — [Cassinelli – Scan QR/Bar Code](https://matthewcassinelli.com/shortcuts/copy-url-from-qr/); [Scan QR code](https://matthewcassinelli.com/shortcuts/scan-qr-code)
- Apple's iOS 26 notes mention updates to "Create QR Code" (color/styling). The iOS 18 notes show no removal. — [Apple – What's new 26](https://support.apple.com/en-gb/125148); [Apple – What's new 18](https://support.apple.com/121131)
- WWDC26: "Storage lets shortcuts persist data between runs using Get, Set, and global storage values that sync across all of someone's devices via iCloud". Global values are shared across shortcuts, for example an API key. — [Apple WWDC26 session 310](https://developer.apple.com/videos/play/wwdc2026/310/)
- phone-inbox stores the token directly in the URL configured in the Shortcut. — [phone-inbox](https://github.com/4rvyn/phone-inbox)

### Inferences
- Pairing flow: the desktop shows a QR code containing `{"host":"name-transfer.local","ip":"192.168.x.y","port":8765,"token":"..."}`. A "Pair Transfer" shortcut runs Scan QR Code → Get Dictionary from Input → store it (Storage on new iOS, or Save File to Shortcuts/transfer.json on iOS 26). The send shortcuts read it back.
- Alternative pairing that needs no scanning: the desktop serves an iCloud shortcut link, or the user imports the shortcut and enters the token in "Import Questions". Import Questions is general knowledge and was not verified here.

### Gaps
- No device confirmation that "Scan QR/Bar Code" is present in iOS 26 or 27.
- Not verified: which iOS version introduced Storage (iOS 27 is presumed).

---

## 6. Known bugs and quirks with large uploads (2024-2026)

### Takeaway
The recurring pattern is "unknown error" or a silent failure with large videos. Causes are memory and time limits outside the app, transfers stopping when the screen sleeps, needing "Allow Sharing Large Amounts of Data", and flaky Local Network permission. No authoritative Reddit thread with a test was found.

### Cited Findings
- "Unknown error" with large files (videos) is caused by iOS memory and time limits. — [Sindre Sorhus – Actions](https://sindresorhus.com/actions)
- "This Shortcut is trying to share more than [x] photos" warnings are fixed by "Allow Sharing Large Amounts of Data". — [Apple Support privacy settings](https://support.apple.com/guide/shortcuts/adjust-privacy-settings-apd961a4fc65/ios) (setting location); the warning text is from search result summaries and is unverified.
- The transfer stops when the screen turns off. — [drshajul](https://github.com/drshajul/ios-shortcuts-files-to-pc). This conflicts with [phone-inbox](https://github.com/4rvyn/phone-inbox).
- Get Contents of URL body formatting bugs: a JSON payload passed as a file failed in Shortcuts but worked in Postman. — [Apple Community 254598909](https://discussions.apple.com/thread/254598909)
- Local Network permission inconsistencies on iOS 17-18.6 (see Q2). — [Apple Dev Forums 790307](https://developer.apple.com/forums/thread/790307)
- A RoutineHub downloader shortcut lists "Allow Running Scripts" and "Allow Sharing Large Amounts of Data" as standard fixes, and "could not convert from Rich Text to Dictionary" as a Get Contents of URL error. — [RoutineHub 5195](https://routinehub.co/shortcut/5195/)

### Inferences
- The Transfer onboarding checklist should cover:
  - "Allow Sharing Large Amounts of Data"
  - Local Network → Shortcuts allowed
  - Keep the screen on for big videos (or set Auto-Lock to Never during large sends)
  - A Content-Length check on the receiver

### Gaps
- Searches for Reddit r/shortcuts threads with measured size or time limits found nothing directly. Reddit was not reached through search.

---

## 7. Free alternatives if Shortcuts falls short

### Takeaway
The main free fallbacks are:
- **A web page served by the laptop:** Safari's file picker works without installing anything, but it may transcode HEIC to JPEG or compress images, and uploads stop when Safari is backgrounded (general iOS behavior).
- **LocalSend (free, open source):** better for big files, but reportedly needs the app in the foreground and has had Share Sheet regressions.
- **Scriptable or a-Shell:** possible, but they are subject to the same background limits. Not researched in depth.

### Cited Findings
- Safari `<input type=file>`:
  - Several developers report that iOS converts HEIC to JPEG on upload. One GitHub discussion says `accept="image/*"` hands over the HEIC original since a March 2024 WebKit change, while listing specific types makes iOS transcode to JPEG. — [HN 23261216](https://news.ycombinator.com/item?id=23261216); [GitHub issue tsueri/PDF-QR-Scanner #37](https://github.com/tsueri/PDF-QR-Scanner/issues/37); [health-tracker #294](https://github.com/bhh1893/health-tracker/issues/294) (unverified, conflicting)
  - A Safari 17+ report says images were unexpectedly labeled as HEIC. — [Apple Dev Forums 743049](https://developer.apple.com/forums/thread/743049)
  - A 2020 report says Safari compressed a 10 MB image to ~657 KB. — [Apple Dev Forums 665632](https://developer.apple.com/forums/thread/665632)
- LocalSend:
  - Free with optional donations, open source, LAN only, available on iOS. — [App Store](https://apps.apple.com/us/app/id1661733229)
  - User reviews say you can't switch away from the app while sending, and that Share Sheet sending from Photos broke after an update on iOS 18.1. One user reports a 100-file limit. — [App Store reviews](https://apps.apple.com/us/app/id1661733229) (user reports)
  - The maintainer says Share Menu support works on newer iOS. — [LocalSend discussion #920](https://fr.github.com/localsend/localsend/discussions/920)
- Apple DTS says iOS generally suspends app networking in the background, except for URLSession background sessions. — [Apple Dev Forums 780753](https://developer.apple.com/forums/thread/780753)
- Alternative Shortcut helper: the free Actions app (Get Contents of URL Extended, with a timeout and status code). — [Sindre Sorhus – Actions](https://sindresorhus.com/actions)

### Inferences
- Hybrid recommendation:
  - Shortcuts as the primary path for photos, screenshots, clipboard and small videos.
  - A Safari upload page served by the receiver (`http://<name>-transfer.local:8765/`) as the zero-install fallback, which also lets users pick from Files.
  - Implementing LocalSend's open protocol on the receiver so the free LocalSend app can send large videos, which avoids the Shortcuts memory and time limits. Whether LocalSend iOS can finish a multi-GB transfer is unverified.
- A PWA adds no background-upload ability over a plain page. iOS has no Background Fetch API (general knowledge, unverified here).

### Gaps
- Not researched due to the call budget: Scriptable and a-Shell, specifically their file-access and upload size limits, and whether they continue uploading in the background.
- No source shows how Safari handles video uploads (transcoding or "Most Compatible").
- Whether LocalSend iOS uses background URLSession was not found.
