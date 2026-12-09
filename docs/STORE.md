# Kislap in the Microsoft Store

What the Store has of Kislap, how the package is made, and everything Partner Center asks for
in a submission, ready to paste. Written on 8 December 2026 for version 0.1.5 and brought up to
0.1.9 the day after, which is the version that was sent in, at noon of 9 December. The same
day it was brought up to 0.1.10, which follows as an update: "Updating what the Store has",
at the end, is how.

## What there is

| | |
|---|---|
| Product | Kislap, an "MSIX or PWA app", in Partner Center under the account of Jan Clyde "JC" (individual) |
| Store ID | `9N120L3790ZJ` |
| Package/Identity/Name | `JanClydeJC.Kislap` |
| Package/Identity/Publisher | `CN=F7C8CE3C-64FB-4130-8632-68FAB51710D9` |
| PublisherDisplayName | `Jan Clyde "JC"` |
| Package family name | `JanClydeJC.Kislap_bazsqty0rqz9g` |
| Its page, once it is published | <https://apps.microsoft.com/detail/9N120L3790ZJ> |

The Store signs the package itself: nothing is bought, and Windows does not warn whoever
installs it. Updates reach everybody by themselves.

## The package

```
cargo build --release -p kislap-app --target-dir target-next
python tools\make_msix.py --program target-next\release\kislap.exe
```

That writes `dist\Kislap-1.1.10.0.msix` (137 MB: the voice of the lessons is most of
it). `tools\check.ps1` leaves the right program in `target-next\release` when it is over;
run it first.

- **The version.** The Store takes no package whose version begins with 0, and keeps the
  fourth number for itself. So the first number of the package is one more than Kislap's:
  Kislap 0.1.10 is the package 1.1.10.0. Kislap says 0.1.10 of itself, in its window and in
  the listing. Every package that is sent in must have a higher version than the one before.
- **What it declares.** `runFullTrust`, because Kislap is a desktop program;
  `internetClient` and `privateNetworkClientServer`, because it asks the club's list when a
  member signs in, and the sketches of ESP32 boards may reach the network when the user
  lets them. The Store shows those to whoever installs it. The file type `.kislap` opens
  with it.
- **What goes with the program.** `LICENSE.txt`, Kislap's own licence, and
  `THIRD-PARTY-NOTICES.txt`: the 179 crates Kislap is built on, the type and the libraries
  for the boards, each with the text of its licence (`tools\make_notices.py`). Their
  licences ask that this goes with every copy.
- **What is checked when it is made.** The program is asked for its version, and one that
  was built for the tests is refused. `makeappx.exe` of the Windows SDK reads the manifest
  against its schema as it packs. The package is then opened again and what it says of
  itself is compared with the table above.
- **What is not checked here.** The package was not installed on the computer it was made
  on: Windows installs only a package that is signed, or one that is laid out in a folder
  with Developer Mode switched on. To try it before it is sent in, switch Developer Mode on
  (Settings, System, For developers), then:

  ```
  python tools\make_msix.py --program target-next\release\kislap.exe --layout target-next\msix
  Add-AppxPackage -Register target-next\msix\AppxManifest.xml
  ```

  Kislap is then in the Start menu as the Store would put it there. Take it away again with
  `Get-AppxPackage JanClydeJC.Kislap | Remove-AppxPackage` before the real one is installed.

## Before it is sent in

All three were done by 9 December 2026.

1. **The club's list is open.** Those who certify Kislap try what it offers, and "Sign in"
   is one of those things. Put the script on the sheet and its address into `club.json`
   (`tools/club/README.md`, five minutes). Until then the page says that the club has not
   opened its list yet, and a tester may take that for something broken.
2. **A line on the list for the tester.** Add a row to the sheet with an address that is
   nobody's, for example `store.tester@kislap.example`, and write it into the notes for
   certification below. Take the row out again when Kislap is published, or leave it: it
   opens nothing but Kislap. (On 9 December the Kislap that is handed out signed in with
   that address against the club's real list, and was greeted as "Store Tester".)
3. **The project is on GitHub**, because the address of the page about privacy is there.

`python tools\make_store_page.py` writes `dist\store-submission.html`: everything below on
one page, in the order Partner Center asks for it, each text with a button that copies it.

## The submission, section by section

### Pricing and availability

- Markets: all of them (or the Philippines alone; it can be widened later).
- Visibility: public.
- Schedule: as soon as it passes certification.
- Price: **Free**. No trial, no sale.

### Properties

- Category: **Education**.
- Privacy policy URL (it must be given for a desktop program):
  `https://github.com/JanClyde05/Kislap/blob/main/docs/PRIVACY.md`
- Website: `https://github.com/JanClyde05/Kislap`
- Support contact: `https://github.com/JanClyde05/Kislap/issues`
- System requirements, both columns: a mouse and a keyboard. Memory: 4 GB at least, 8 GB
  recommended. Graphics: DirectX 12 (Vulkan or OpenGL will do where there is no DirectX 12).

### Age ratings

Every answer of the questionnaire is "no": no violence, no bad language, nobody talks to
anybody else through Kislap, nothing is bought in it, it does not say where the user is, and
it is not a browser. That gives the rating for everybody.

### Packages

Upload `dist\Kislap-1.1.10.0.msix`. Device family: Windows 10/11 Desktop, which is what the
package names. Partner Center reads the package and compares its identity with the product's;
if it objects, the three values of the table above are not what the product has.

### Store listing (English, United States)

**Product name**

```
Kislap
```

**Short description**

```
A live circuit lab for students of electronics. Draw a circuit and it runs while you draw it: wires take the colour of their voltage, dots move with the current, and parts get hot and fail as real ones do.
```

**Description**

```
Kislap is a free circuit lab for students of electronics. You draw a circuit, and it runs while you draw it.

- Wires take the colour of their voltage, and dots move with the current.
- Parts get warm and fail as real ones do: a resistor that is asked for too much smokes.
- One press shows the same circuit as real parts on a bench in 3D, and another as a thermal camera would see it.
- An oscilloscope with cursors, a voltmeter and an ammeter measure what you built, and one press plots the frequency response of a filter or an amplifier.
- An Arduino Nano, an ATtiny85 and two PIC microcontrollers run real programs, and a PICkit 3 programs a PIC as on the bench.
- 153 lessons to watch: Kisla, the guide, draws the idea, then builds it in front of you while a voice says what she is doing.
- 43 practice problems: solve them by hand, and the circuit checks your answer.
- A radio bench: antennas, matching and the Smith chart, by button or by hand.
- "Apply it": real things to design, a stage at a time.

Kislap opens on a home page that holds every way in. If you are new, start with "Watch it being done".

For members of the Arcade Club of JIECEP - CSU there is more: the ESP32 family running real sketches with Wi-Fi, web pages, WebSockets and MQTT, and regulators, timers, relays, transformers, motors with the drivers that turn them both ways, servos, and many more parts and circuits. A member signs in once, with the e-mail address or the ID number that is on the club's list. Everything else is open to everybody, with no account.

Kislap is Filipino for a spark. It was created by Jan Clyde Talosig for the students of JIECEP - CSU, Cagayan State University. It is free and may not be sold, and its source is open at github.com/JanClyde05/Kislap.
```

**What's new in this version**

```
Version 0.1.10. Circuits that switch fast run several times as fast as they did: two motors that an Arduino drives through an L298N, a tone made by two transistors and a motor on pulses were the three that could not keep up with a watch, and on an ordinary laptop they now do, or nearly. What they show is the same. The chip of an Arduino runs quicker too. Before it, version 0.1.9 brought a home page where a circuit runs and Kisla, the guide, greets you; cursors on the oscilloscope, and the frequency response of any circuit at one press; figures that read a fast circuit as a meter does; a shelf of design lessons that begins with the antenna of a ship's radar; lessons on the H-bridge and the servo; 43 practice problems and 18 things to design. For members of the Arcade Club: the ESP32 family with Wi-Fi, web pages, WebSockets and MQTT, and 136 more parts, among them motors, five drivers that turn them both ways, and four servos.
```

**Product features** (one a line)

```
Circuits that run while you draw them
Voltage as colour, current as moving dots
Parts that heat up and fail as real ones do
The same circuit in 3D, and as a thermal picture
An oscilloscope with four channels and cursors
The frequency response of a circuit at one press
Arduino Nano, ATtiny85 and PIC microcontrollers running real programs
153 lessons, spoken and drawn
Practice problems the circuit checks
A radio bench with the Smith chart
Free, with nothing to buy
```

**Keywords** (seven at most)

```
circuit simulator
electronics
Arduino
oscilloscope
ESP32
ECE
learn electronics
```

**Copyright and trademark info**

```
© 2026 Jan Clyde Talosig
```

**Additional license terms**

```
Kislap is free under the PolyForm Noncommercial License 1.0.0: https://github.com/JanClyde05/Kislap/blob/main/LICENSE
```

**Developed by**

```
Jan Clyde Talosig
```

**Screenshots** (desktop; each is 1366 by 768, as the Store asks). They are in
`docs/pictures/store`, and `tools\make_store_pictures.py` takes them again. Give them in this
order, with these captions:

| File | Caption |
|---|---|
| `01-home.png` | The home page: every way into Kislap |
| `02-live.png` | A circuit that runs while you draw it, with its scope |
| `03-bench.png` | The same circuit as real parts, in 3D |
| `04-thermal.png` | What a thermal camera would see |
| `05-esp32.png` | An ESP32 board serving a web page (for members of the Arcade Club) |
| `06-lesson.png` | A lesson: the idea first, then the circuit |
| `07-radio.png` | The radio bench: matching an antenna on the Smith chart |
| `08-practice.png` | A practice problem, checked by the circuit |

**Store logos** (in the same folder): `tile-300.png` as the 1:1 app tile icon,
`poster-720x1080.png` as the 2:3 poster art, `box-1080.png` as the 1:1 box art.

### Submission options

**Why the package asks for `runFullTrust`** (Partner Center asks, because it is a restricted
capability):

```
Kislap is a classic Win32 desktop application, written in Rust, packaged as an MSIX. It draws with Direct3D 12, plays sound through WASAPI and opens the circuit files the user chooses. A packaged desktop application runs as a full-trust process, so the package declares runFullTrust. It uses no other restricted capability.
```

**Notes for certification** (put the tester's line of the list where it says so):

```
Kislap is a desktop application for learning electronics. It needs no account. It opens on a home page: press "Start a circuit", or one of the six circuits under "Circuits that already work".

Some parts and circuits carry a lock. They are for the members of a students' club (the Arcade Club of JIECEP - CSU). A member signs in with an e-mail address or ID number that is on the club's list; no password is asked. To try it: press "Sign in" at the foot of the home page (or File, "Arcade Club: sign in..."), type

    store.tester@kislap.example

and press "Sign in". Every lock is then gone, for example under Examples, "The ESP32 family".

Kislap uses the network for that sign-in (it asks a script on a spreadsheet the club keeps, which answers yes or no, and to a member the name the club has for them), and for nothing else by itself. The simulated ESP32 boards can reach the network only after the user switches that on in the panel of a board. The privacy policy is at https://github.com/JanClyde05/Kislap/blob/main/docs/PRIVACY.md
```

## After it is sent in

Certification takes up to three working days. If it comes back with a failure, the report
names the policy and what was seen: mend it, make the package again with a higher version
(for a change to the package alone, raise the third number of Kislap's version), and send it
in again. When it is published, the address of its page goes on the website and into the
README.

## Updating what the Store has

0.1.9 went in at noon of 9 December 2026. Nothing can be sent after it while it is being
certified: Partner Center has one submission of a product at a time. When the e-mail says
that it is published (or that it failed, which is mended the same way):

1. Partner Center, Apps and games, Kislap. Beside the submission that is in the Store
   there is "Start update". Press it. The new submission begins as a copy of the last, so
   everything that was typed is still there.
2. "Packages": take the old package out (the three dots at the end of its line, Remove)
   and put `dist\Kislap-1.1.10.0.msix` in. The version of a package must be higher than
   the one before, which it is.
3. "Store listings", English (United States): replace what stands under "What's new in
   this version" with the text of that name above. Save.
4. "Submit to the Store".

`python tools\make_store_page.py` makes `dist\store-submission.html` again, with the new
text and the new path behind their buttons.

For the version after that: change `version` in the workspace's `Cargo.toml`, run
`tools\check.ps1`, make the package, and do the four steps. New screenshots are made by
`tools\make_store_pictures.py`, and are needed only when what they show has changed.
