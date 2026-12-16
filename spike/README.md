# Phone test (throwaway)

This finds out what the iPhone can actually upload through Shortcuts before the real app is built. It's plan Task S and PRD milestone 0.

## 1. Start the test receiver on the laptop

```
node spike/receiver.mjs
```

It prints the addresses it can be reached at. Windows may ask whether to allow Node through the firewall. Tick **both Private and Public** and click **Allow**.

## 2. Build the test Shortcut on the iPhone

Open the **Shortcuts** app, tap **+**, and name the shortcut **Transfer Test**.

1. Tap the **ⓘ** (details) button and turn on **Show in Share Sheet**.
2. At the top, set the input to **Receive Any from Share Sheet**.
3. Add the **Get Name** action, with **Shortcut Input** as its input.
4. Add the **URL Encode** action, with **Name** as its input.
5. Add the **Get Contents of URL** action:
   - URL: `http://<laptop IP>:8765/upload` (use the IP the receiver printed)
   - Method: **POST**
   - Headers: add `X-Filename` and set its value to **URL Encoded Text**
   - Request Body: **File**, set to **Shortcut Input**
6. Add the **Show Result** action, with **Contents of URL** as its input.

## 3. Tests: fill in the table

For each test, share the item to **Transfer Test** and note what the phone shows and what the laptop logs.

| # | Test | Result | Time / speed | Notes |
|---|---|---|---|---|
| 1 | Screenshot | | | |
| 2 | HEIC photo: does it arrive as `.HEIC` with the same size as on the phone? | | | |
| 3 | Live Photo: what arrives? | | | |
| 4 | Several photos at once | | | |
| 5 | 100 MB video, screen on | | | |
| 6 | 500 MB video, screen on | | | |
| 7 | 1 GB video, screen on | | | |
| 8 | 4 GB video, screen on | | | |
| 9 | 500 MB video, lock the phone right after tapping send | | | |
| 10 | URL `http://<ip>:8765/upload?fail=1`: what does the phone show? | | | |
| 11 | URL `http://<laptop name>.local:8765/upload` instead of the IP: does it work? | | | |
| 12 | Does a **Scan QR Code** action exist in the Shortcuts action search? | | | |
| 13 | Did iOS ask about "Allow Sharing Large Amounts of Data" or Local Network access? | | | |

## Outcome

To be filled in after testing: the max reliable size for L8, and whether a Safari upload page or LocalSend support is needed.
