# Setting up Transfer on your iPhone

Setup takes about 5 minutes, once. The iPhone side of Transfer is a free Shortcut that you build with 3 actions. You don't type anything long: the laptop gives you an address and a pairing code to copy and paste.

Keep the laptop next to you with **Transfer** open.

## 1. One iPhone setting (30 seconds)

Go to **Settings › Apps › Shortcuts › Advanced** and turn on **Allow Sharing Large Amounts of Data**. Without this, big videos fail.

## 2. Get your address and pairing code

1. On the laptop, click the **QR code button** at the top of the Transfer window.
2. On the iPhone, open the **Camera** app and point it at the code. Tap the yellow **link** that appears.
3. Safari opens **Set up Transfer**, with two things to copy. **Leave this page open.** You'll come back to it.

## 3. Build the Shortcut

Open the **Shortcuts** app and tap **+** (top right).

**Name it and put it in the Share menu**
1. Tap the name at the top, then **Rename**, and type `Transfer`.
2. Tap the **ⓘ** button at the bottom (on some iPhones it's in the menu under the name). Turn on **Show in Share Sheet**, then tap **Done**.

**Action 1: Repeat with Each**
1. Tap **Search Actions** at the bottom, type `repeat with each`, and tap it.
2. It should read *Repeat with each item in **Shortcut Input***. If it says *Items* instead, tap *Items* and choose **Shortcut Input**.

**Action 2: Get Contents of URL**, which goes *inside* the repeat
1. Search `get contents of url` and tap it. If it lands below **End Repeat**, drag it up so it sits between **Repeat** and **End Repeat**.
2. **URL:** switch to Safari, tap **Copy address**, come back, tap the **URL** box, and **Paste**.
3. Tap the small **›** arrow on the action to show more options.
4. **Method:** change *GET* to **POST**.
5. **Headers:** tap **Add new header**.
   - In **Key**, type `X-Transfer-Token`.
   - In **Text**, paste the code: switch to Safari, tap **Copy pairing code**, come back, and paste.
6. Tap **Add new header** again.
   - In **Key**, type `X-Filename`.
   - In **Text**, tap the box, then tap **Repeat Item** in the bar above the keyboard.
   - Tap the blue **Repeat Item** bubble you just added and choose **Name**. It should now read *Repeat Item Name*. iOS leaves the extension (.PNG, .pdf…) off the name; Transfer adds it back by looking at the file.
7. **Request Body:** change *JSON* to **File**. Tap **File** and choose **Repeat Item**.

**Action 3: Show Notification**, which goes *after* End Repeat
1. Search `show notification` and tap it. It should land at the bottom, below **End Repeat**.
2. Replace *Hello World!* with `Sent to ThinkPad ✓`.

Tap **Done** (top right). Then on the laptop, close the QR sheet.

## 4. Try it

1. Take a screenshot.
2. Tap the thumbnail, then **Share** (top right), and scroll the app row to find **Transfer**.
3. The first time, iOS asks to find devices on your **local network**. Tap **Allow**. It may also ask to *connect to* the laptop: tap **Always Allow**.
4. The screenshot appears in the Transfer window on the laptop, and in **Documents › From iPhone**.

The Transfer icon will be far down the Share menu at first. Scroll to the end of the app row, tap **More**, then **Edit**, and drag Transfer near the front.

## Your Shortcut should look like this

```
Receive  Images and 18 more  from  Share Sheet
Repeat with each item in  Shortcut Input
    Get contents of  http://transfer.local:8765/upload
        Method: POST
        Headers:  X-Transfer-Token = (your code)
                  X-Filename       = Repeat Item › Name
        Request Body: File = Repeat Item
End Repeat
Show notification  Sent to ThinkPad ✓
```

## More than one laptop? Use the same Shortcut

You need **one Transfer Shortcut**. It sends to `transfer.local`, which is whichever Transfer laptop is open. If two laptops are open at once, it goes to the one that was opened first.

The laptops just need to share a pairing code. To set that up:
1. Install Transfer on the second laptop and open it.
2. On the **first** laptop, the one your iPhone already works with, click the **QR code button**.
3. On the **second** laptop, click the **QR code button**, then **Link**. It shows *Linked with …*.

That's it: nothing changes on the iPhone.

## If something goes wrong

| You see | Do this |
|---|---|
| "Could not connect to the server" | 1. Make sure Transfer is open on the laptop and says **Receiving**. 2. Make sure the iPhone and laptop are on the **same Wi-Fi**. 3. Hotel, guest and office Wi-Fi often block this. Turn on the iPhone's **Personal Hotspot** and join it from the laptop. |
| The Camera shows no link | Make sure the QR sheet is open on the laptop and the screen isn't too dim. |
| The Safari page says "Almost there" | Click the QR button on the laptop again, then reload the page. |
| Nothing arrives, but the iPhone says "Sent" | The pairing code is probably wrong. Redo step 2, and paste the code into the **X-Transfer-Token** header again. |
| Large videos stop part-way | Check the setting in step 1, and keep the iPhone unlocked until it finishes. |
