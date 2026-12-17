# Setting up Transfer on your iPhone

Transfer on the iPhone is a **Shortcut**, built once in Apple's free Shortcuts app. Setup takes about 10 minutes. You only build it once, and then pair each laptop by scanning a QR code.

Afterwards, sending works like this: in any app, tap **Share**, then **Transfer**, then choose the laptop. The file appears in the Transfer window on the laptop, and in **Desktop › From iPhone**.

---

## 0. One-time iPhone settings

1. **Settings › Apps › Shortcuts › Advanced:** turn on **Allow Sharing Large Amounts of Data**. Without this, large videos fail.
2. The first time the Shortcut sends something, iOS asks to **find devices on your local network**. Tap **Allow**.
   - If you missed the prompt, go to **Settings › Privacy & Security › Local Network** and turn on **Shortcuts**.

## 1. Build the "Transfer" shortcut

Open **Shortcuts** and tap **+**. Tap the name at the top and call it **Transfer**. Then tap **ⓘ** and turn on **Show in Share Sheet**.

In the first block, tap **Images and 18 more** and choose **Any**. Set **If there's no input** to **Continue**.

Add these actions in order. You can find each one with the search bar at the bottom. Text in `code` is typed exactly. **Blue words** are variables: tap the field, then pick the variable from the bar above the keyboard.

### A. Load your paired laptops

| # | Action | Settings |
|---|---|---|
| 1 | **Get File** | Service: *iCloud Drive*. Turn **Show Document Picker** OFF. File path: `Shortcuts/Transfer/laptops.json`. Turn **Error If Not Found** OFF. |
| 2 | **Get Dictionary from Input** | Input: **File** |
| 3 | **Set Variable** | Name: `Laptops`. Value: **Dictionary** |

### B. Opened directly (from the Home Screen or Back Tap)? Show a menu

| # | Action | Settings |
|---|---|---|
| 4 | **If** | **Shortcut Input** · *does not have any value* |
| 5 | **Choose from Menu** | Prompt: `Transfer`. Items: `Pair a laptop`, `Send clipboard`, `Send latest screenshot` |

Under **Pair a laptop**:

| # | Action | Settings |
|---|---|---|
| 6 | **Scan QR or Barcode** | |
| 7 | **Get Dictionary from Input** | Input: **QR/Barcode** |
| 8 | **Get Dictionary Value** | Get **Value** for `name` in **Dictionary**. Rename the result to **Laptop name**. |
| 9 | **Set Dictionary Value** | Set **Laptop name** to **Dictionary** (from step 7) in **Laptops** |
| 10 | **Save File** | Input: the result of step 9. Turn **Ask Where to Save** OFF. Destination path: `Shortcuts/Transfer/laptops.json`. Turn **Overwrite If File Exists** ON. |
| 11 | **Show Notification** | `Paired with` **Laptop name** `✓` |
| 12 | **Stop This Shortcut** | |

Under **Send clipboard**:

| # | Action | Settings |
|---|---|---|
| 13 | **Get Clipboard** | |
| 14 | **Set Variable** | Name: `Items`. Value: **Clipboard** |

Under **Send latest screenshot**:

| # | Action | Settings |
|---|---|---|
| 15 | **Get Latest Screenshots** | Get **1** latest screenshot |
| 16 | **Set Variable** | `Items` = **Latest Screenshots** |

After **End Menu**, the If block continues:

| # | Action | Settings |
|---|---|---|
| 17 | **Otherwise** | (part of the If) |
| 18 | **Set Variable** | `Items` = **Shortcut Input** |
| 19 | **End If** | |

### C. Pick the laptop

| # | Action | Settings |
|---|---|---|
| 20 | **Get Dictionary Value** | Get **All Keys** in **Laptops** |
| 21 | **Count** | **Items** in **Keys** |
| 22 | **If** | **Count** · *is* · `0` |
| 23 | **Show Alert** | `No laptop paired yet. Open Transfer on your laptop, click the QR button, then run this shortcut and choose Pair a laptop.` |
| 24 | **Stop This Shortcut** | |
| 25 | **End If** | |
| 26 | **Choose from List** | Input: **Keys**. Prompt: `Send to`. If only one laptop is paired, it still asks once. You can swap this for **Get Item from List › First Item** if you only have one laptop. |
| 27 | **Get Dictionary Value** | Get **Value** for **Chosen Item** in **Laptops**. Rename the result to **Laptop**. |
| 28 | **Get Dictionary Value** | Get **Value** for `host` in **Laptop**. Rename the result to **Address**. |
| 29 | **Get Dictionary Value** | Get **Value** for `token` in **Laptop**. Rename the result to **Code**. |

### D. Send each item

| # | Action | Settings |
|---|---|---|
| 30 | **Repeat with Each** | Input: **Items** |
| 31 | **Get Name** | of **Repeat Item** |
| 32 | **URL Encode** | **Name** |
| 33 | **Get Contents of URL** | URL: **Address** `/upload`. Tap **Show More**. Method: **POST**. Headers: `X-Transfer-Token` = **Code**, `X-Filename` = **URL Encoded Text**. Request Body: **File**, with File set to **Repeat Item**. |
| 34 | **Get Dictionary from Input** | Input: **Contents of URL** |
| 35 | **Get Dictionary Value** | **Value** for `error` in **Dictionary** |
| 36 | **If** | **Dictionary Value** · *has any value* |
| 37 | **Show Alert** | **Dictionary Value** |
| 38 | **Stop This Shortcut** | |
| 39 | **End If** | |
| 40 | **End Repeat** | |
| 41 | **Show Notification** | `Sent to` **Chosen Item** `✓` |

Tap **Done**.

## 2. Pair your laptop

1. On the laptop, open **Transfer** and click the **QR button** at the top.
2. On the iPhone, open the Shortcuts app and tap **Transfer**. Choose **Pair a laptop** and point the camera at the code.
3. You'll see **Paired with ThinkPad ✓**. Do the same for the MacBook when its app is ready.

## 3. Try it

Share a screenshot, tap **Transfer**, then choose **ThinkPad**. It appears in the Transfer window straight away.

## 4. Optional: one-tap screenshot and clipboard

**Back Tap** runs the shortcut when you double-tap the back of the iPhone.

1. Go to **Settings › Accessibility › Touch › Back Tap › Double Tap** and choose **Transfer**.
2. Double-tap the back of the phone, then choose **Send latest screenshot** or **Send clipboard**.

**Control Center:** swipe down, press and hold an empty spot, tap **Add a Control**, then search for **Shortcuts** and pick **Transfer**.

## Troubleshooting

| You see | Do this |
|---|---|
| "Could not connect to the server" | 1. Make sure **Transfer is open** on the laptop and says **Receiving**. 2. Make sure both devices are on the **same Wi-Fi**. 3. If the laptop shows a firewall banner, click **Allow**. 4. Still failing? Some networks block `.local` names. In step 28, change `host` to `url` to use the laptop's IP address instead. You'll need to re-pair when the network changes. |
| "Wrong pairing code. Re-pair this phone." | Pair again (section 2). |
| "The laptop's disk is full." | Free some space on the laptop. |
| Large videos stop part-way | Check that **Allow Sharing Large Amounts of Data** is on (section 0), and keep the iPhone unlocked until it finishes. The laptop shows "didn't finish" if a send is cut off. |
| Nothing happens on guest or hotel Wi-Fi | Those networks often block devices from talking to each other. Use your iPhone's **Personal Hotspot**, and join it from the laptop. |
