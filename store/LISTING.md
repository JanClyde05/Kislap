# Kislap in the Microsoft Store: what it is there, and every word of its listing

Everything Partner Center asks for when Kislap is sent in, ready to paste, and what the
package is. `store/README.md`, beside this file, is how an update is sent; this file is the
book it is sent from. Written on 8 December 2026 for version 0.1.5. Version 0.1.9 was the
first that was sent in, at noon of 9 December 2026.

`python tools\make_store_page.py` makes one page of all of it, each text with a button that
copies it: `store\upload\update.html`. Change a word here, and make that page again.

`store/SENT.md` is this listing as it was last sent in, box by box. The page is held against
it and names every box that is no longer as the Store has it. On the day an update is sent
in, `python tools\make_store_page.py --sent` keeps the listing anew.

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
store\update.ps1
```

That builds the Kislap that is handed out and writes the package into `store\upload`:
`Kislap-1.1.20.0.msix` for Kislap 0.1.20 (188 MB: the voice of the lessons is most of it).
By hand it is these two, and `tools\check.ps1` is run before either, for a version that is
to go out:

```
cargo build --profile ship -p kislap-app --target-dir target-next
python tools\make_msix.py --program target-next\ship\kislap.exe
```

- **The version.** The Store takes no package whose version begins with 0, and keeps the
  fourth number for itself. So the first number of the package is one more than Kislap's:
  Kislap 0.1.20 is the package 1.1.20.0. Kislap says 0.1.20 of itself, in its window and in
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
  python tools\make_msix.py --program target-next\ship\kislap.exe --layout target-next\msix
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

`python tools\make_store_page.py` writes `store\upload\update.html`: the four steps of an
update first, and under them everything below on one page, in the order Partner Center asks
for it, each text with a button that copies it.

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

Upload the package that is in `store\upload`. Device family: Windows 10/11 Desktop, which
is what the package names. Partner Center reads the package and compares its identity with the product's;
if it objects, the three values of the table above are not what the product has.

### Store listing (English, United States)

**Product name**

```
Kislap: Circuit Simulator
```

The name was `Kislap` when version 0.1.9 was sent in, and it is `Kislap: Circuit Simulator`
since 13 December 2026. The box is a list of the names that are reserved for the product
(Product management, Manage app names). Both have to stay reserved: the package still says
`Kislap` (`<DisplayName>` in `tools/make_msix.py`), as the Start menu does, and the Store
refuses a package whose name is not a reserved one.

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
- 199 lessons to watch, 157 of them for everybody: Kisla, the guide, draws the idea, then builds it in front of you while a voice says what she is doing.
- 43 practice problems: solve them by hand, and the circuit checks your answer.
- A radio bench: antennas, matching and the Smith chart, by button or by hand.
- "Apply it": real things to design, a stage at a time.

Kislap opens on a home page that holds every way in. If you are new, start with "Watch it being done".

For members of the Arcade Club of JIECEP - CSU there is more: the ESP32 family running real sketches with Wi-Fi, web pages, WebSockets and MQTT, and regulators, timers, relays, transformers, motors with the drivers that turn them both ways, servos, radios that reach as far as their link allows (the nRF24L01+ and LoRa), many more parts and circuits, and the forty-two lessons that are built on them. A member signs in once, with the e-mail address or the ID number that is on the club's list. Everything else is open to everybody, with no account.

Kislap is Filipino for a spark. It was created by Jan Clyde Talosig for the students of JIECEP - CSU, Cagayan State University. It is free and may not be sold, and its source is open at github.com/JanClyde05/Kislap.
```

**What's new in this version**

```
Version 0.1.20. Everything since version 0.1.9 comes with it. Forty-six new lessons, 199 in all: fifteen design a thing from the need to the circuit running (a dimmer, a blind, one arm of a drone, a radio link), and the others take a part or a small circuit each. Four of the new ones are for everybody, the others for members of the Arcade Club. New for members as well: relay and MOSFET modules, the ULN2003A and a stepper motor; a brushless motor with its speed controller; a board that has a supply and can lose it; radios (the nRF24L01+ and LoRa) that reach as far as their link allows, over ground that curves; cells and batteries that run down; an electret microphone. Parts and chips drift as they warm when you switch it on, each by what its sheet states, in a room you can make warm or cold. A program that makes a bus pin by pin, on an Arduino, an ESP32 or a PIC, is understood by the parts on it. An op-amp, a regulator, a timer or a comparator that is fed the wrong way round says so and burns out. A circuit that was not saved is there again after a crash. Kislap takes a quarter of the memory it took, opens on a computer whose graphics card will not start, and runs circuits that switch fast several times as fast. Mended: three faults of the solver, and an op-amp with too little supply now rests inside its supply. Behind the window, every circuit of its tests that another simulator can read is solved a second time, by ngspice, and the two agree in all 2403.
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
199 lessons, spoken and drawn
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
`store/pictures`, and `tools\make_store_pictures.py` takes them again. Give them in this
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

**Trailer title**

```
Kislap: circuits that run while you draw them
```

One trailer goes with the listing: `store\upload\Kislap-trailer.mp4`, a minute and twenty
seconds of the film that shows the whole application, with Kisla's voice, made by
`tools\make_trailer.py`, which says how. The Store takes an MP4 or MOV of 1920 by 1080 and
2 GB at the most, a thumbnail with it (a PNG of 1920 by 1080) and a title of 255 characters
at the most. It puts a trailer at the head of a listing only when the listing has "16:9
Super hero art" as well: a PNG of 1920 by 1080 with no word, no mark and nothing of the
screen on it. Both pictures are in `store/pictures`: `trailer-1920x1080.png` and
`hero-1920x1080.png`.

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
in again. It is published: its page is <https://apps.microsoft.com/detail/9N120L3790ZJ>, and
the website and the README give that address.

An update is sent as `store/README.md` says, in four steps.
