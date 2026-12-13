# What the Store has of Kislap: its listing as it was last sent in

The listing as it was sent in with version 0.1.9, box by box: the words of each box, and
for each picture the head of the SHA-256 of its file, by which a picture that was taken again
is told from one that was not. `python tools\make_store_page.py --sent` writes this file out
of `store/LISTING.md` on the day an update is sent in, and nobody writes in it by hand. The
page of the next update, `store/upload/update.html`, is held against it and names every box
that is no longer as the Store has it.

This first one was put together on 13 December 2026, out of the listing as it stood on the
morning of 9 December (`docs/STORE.md` of commit 7324718): the page that the listing was
pasted from an hour later was made of it. The pictures are the same files now as then.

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
Version 0.1.9, the first in the Microsoft Store. Kislap opens on a home page where a circuit runs and Kisla, the guide, greets you. New: cursors on the oscilloscope, and the frequency response of any circuit at one press; figures that read a fast circuit as a meter does, by its mean or its RMS; a shelf of design lessons, from a need to a working circuit, that begins with the antenna of a ship's radar; lessons on the H-bridge and the servo; 43 practice problems, each with a lesson that works one like it; 18 things to design. For members of the Arcade Club: the ESP32 family with Wi-Fi, web pages, WebSockets and MQTT, and 136 more parts, among them motors that turn as fast as their datasheets say, five drivers that turn them both ways, and four servos that go where a pulse says. Text that was cut off or covered is mended throughout.
```

**Product features**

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

**Keywords**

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

**Why the package asks for `runFullTrust`**

```
Kislap is a classic Win32 desktop application, written in Rust, packaged as an MSIX. It draws with Direct3D 12, plays sound through WASAPI and opens the circuit files the user chooses. A packaged desktop application runs as a full-trust process, so the package declares runFullTrust. It uses no other restricted capability.
```

**Notes for certification**

```
Kislap is a desktop application for learning electronics. It needs no account. It opens on a home page: press "Start a circuit", or one of the six circuits under "Circuits that already work".

Some parts and circuits carry a lock. They are for the members of a students' club (the Arcade Club of JIECEP - CSU). A member signs in with an e-mail address or ID number that is on the club's list; no password is asked. To try it: press "Sign in" at the foot of the home page (or File, "Arcade Club: sign in..."), type

    store.tester@kislap.example

and press "Sign in". Every lock is then gone, for example under Examples, "The ESP32 family".

Kislap uses the network for that sign-in (it asks a script on a spreadsheet the club keeps, which answers yes or no, and to a member the name the club has for them), and for nothing else by itself. The simulated ESP32 boards can reach the network only after the user switches that on in the panel of a board. The privacy policy is at https://github.com/JanClyde05/Kislap/blob/main/docs/PRIVACY.md
```

**Privacy policy URL**

```
https://github.com/JanClyde05/Kislap/blob/main/docs/PRIVACY.md
```

**Website**

```
https://github.com/JanClyde05/Kislap
```

**Support contact**

```
https://github.com/JanClyde05/Kislap/issues
```

**Screenshot 01-home.png**

```
cdda5b01b1b69f92
```

**Caption of 01-home.png**

```
The home page: every way into Kislap
```

**Screenshot 02-live.png**

```
5e8ec10699655d12
```

**Caption of 02-live.png**

```
A circuit that runs while you draw it, with its scope
```

**Screenshot 03-bench.png**

```
b0a5a5307d6304bc
```

**Caption of 03-bench.png**

```
The same circuit as real parts, in 3D
```

**Screenshot 04-thermal.png**

```
ee6d44f7d8cd16ca
```

**Caption of 04-thermal.png**

```
What a thermal camera would see
```

**Screenshot 05-esp32.png**

```
a30f028dd1aa0953
```

**Caption of 05-esp32.png**

```
An ESP32 board serving a web page (for members of the Arcade Club)
```

**Screenshot 06-lesson.png**

```
bafa40e9332bfc0f
```

**Caption of 06-lesson.png**

```
A lesson: the idea first, then the circuit
```

**Screenshot 07-radio.png**

```
73ef3536ff78b2d5
```

**Caption of 07-radio.png**

```
The radio bench: matching an antenna on the Smith chart
```

**Screenshot 08-practice.png**

```
109aa78181acb38d
```

**Caption of 08-practice.png**

```
A practice problem, checked by the circuit
```

**Logo tile-300.png**

```
e404a57ca71c8593
```

**Logo poster-720x1080.png**

```
abf9a69c2d5ddbb9
```

**Logo box-1080.png**

```
a3ad2410ba8fe607
```
