# Updating Kislap in the Microsoft Store

This folder is everything about Kislap in the Store: how an update is sent, what the Store
has now, every word of the listing, and the pictures it shows.

| Here | What it is |
|---|---|
| `store/README.md` | This page: how an update is sent, step by step |
| `store/update.cmd` | Double-click it: it makes the package and the page of the steps |
| `store/update.ps1` | The same as a command, for a terminal |
| `store/upload/` | What it makes: the package to upload, and `update.html` with the four steps. Not kept in git |
| `store/LISTING.md` | Every word of the listing, the notes for those who certify it, and what the package is |
| `store/SENT.md` | The listing as it was last sent in, box by box. `update.html` is held against it and names what has changed since. `python tools\make_store_page.py --sent` writes it |
| `store/pictures/` | The screenshots and the logos of the listing |

## What the Store has

Write a line here every time something is sent in or comes back, so that the next update
knows where things stand.

| Kislap | Package | Sent in | What became of it |
|---|---|---|---|
| 0.1.9 | `Kislap-1.1.9.0.msix` | 9 December 2026, at noon | Being certified. Nothing can be sent until the e-mail about it comes |
| 0.1.17 | `Kislap-1.1.17.0.msix` | Never | Packed, and passed over for 0.1.18 |
| 0.1.18 | `Kislap-1.1.18.0.msix` | Never | Packed, and passed over for 0.1.19 |
| 0.1.19 | `Kislap-1.1.19.0.msix` | Never | Packed, and passed over for 0.1.20 |
| 0.1.20 | `Kislap-1.1.20.0.msix` | Not yet | Packed in `store/upload`. By his word of 11 December no update is sent until the open part is resolved (`docs/NEXT.md`) |

0.1.10 to 0.1.19 were packed and never sent: 0.1.20 has all of them. Each package
has a higher version than the one before, which is all the Store asks of an update.

## Sending an update

### 1. Wait until the Store is ready

Partner Center holds one submission of a product at a time. While the last one says "In
certification", nothing new can be sent. An e-mail comes when it is published, or when
something has to be changed. Up to three working days.

### 2. Make the package

Double-click `store/update.cmd`.

A black window opens and says what it is doing: it builds Kislap (some minutes), packs it,
and makes the page of the steps. When it says "Done", your browser opens that page, and a
folder opens with the package in it. Press a key to close the black window.

If it says "STOPPED" in red, it says why in the same line. Nothing was sent anywhere.

### 3. Try it

Double-click `dist/try/kislap.exe`. It is the same program that was just packed. Open a
circuit, see that it runs, close it.

### 4. Do the four steps

They are on the page that opened, `store/upload/update.html`, each text with a button that
copies it. In words:

1. **Start the update.** Open
   [Partner Center, Apps and games](https://partner.microsoft.com/dashboard/apps-and-games/overview)
   and click Kislap. Under "Product release", click **Start update**. The new submission
   begins as a copy of the last one.
2. **Put the new package in.** Click **Packages**, then **browse your files**. In the
   window that asks for a file, paste the path of the package (the Copy button of the page
   gives it) into the box "File name" and press Enter. Wait until it says the package was
   validated. Click **Save**.
3. **Say what is new.** Click **Store listings**, then **English (United States)**. Click
   in the box "What's new in this version", press Ctrl+A, and paste the text of the page
   over what is there. Under it the page names every other box that is no longer as the
   Store has it, each with its text or its picture: put those right too. Click **Save**.
4. **Send it.** Back on the overview, click **Submit for certification** (it may say
   "Submit to the Store").

Then write the day into the table above, and run `python tools\make_store_page.py --sent`. It
keeps the listing as it was sent in, in `store/SENT.md`, and the page of the next update is
held against that. `tools/docs_check.py` stops for as long as the table and that file
disagree.

### If it comes back

The e-mail names the rule and what was seen. Send it on to whoever builds Kislap. It is
mended, the third number of the version goes up by one, so that the package is plainly a
new one, and the same steps are done again.

### To send something while one is still being certified

It can be done, and is seldom worth it: on the overview, on the card that shows the state
of the certification, the three dots hold "Cancel certification". The submission can then
be changed and sent again, and its wait begins anew.

## For whoever builds the next version

1. Raise `version` in the workspace's `Cargo.toml`. The same number stands in
   `tools/setup/kislap.iss`, in the head of `docs/PRIVACY.md` and in
   `crates/kislap-app/tests/e2e.rs`.
2. In `store/LISTING.md`, write what is new under "What's new in this version", beginning
   with "Version" and the number. `store/update.ps1` stops if that text is still the one of
   the version before. What is new is counted from the version the Store has, which the
   table above names, and not from the version before this one: where versions were passed
   over, the text says what came since that one and names it, and `tools/docs_check.py`
   stops if it does not.
3. If the description, the features or what the screenshots show have changed, change them
   in `store/LISTING.md` too, and take the pictures again with
   `tools/make_store_pictures.py`. Nothing has to be said of it anywhere: the page finds
   what is no longer as the Store has it, and names it at step 3.
   The trailer and the two pictures that go with it are made by `tools/make_trailer.py`,
   out of a film the application makes of itself: it is made again when Kislap looks
   different.
4. Run `tools\check.ps1`. All of it has to be well.
5. Run `store\update.ps1`.

`store/update.ps1 -NoBuild` packs the program that is already in `target-next\ship`, for
when only a word of the listing has changed.
