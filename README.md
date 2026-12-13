# Kislap

A live circuit lab for JIECEP - CSU, written in Rust. You draw a circuit and it runs while you
draw it: wires take the colour of their voltage, dots move with the current, LEDs light, and
parts that are asked for too much get hot and fail the way real ones do. One click turns the
schematic into the same circuit as real parts on a board, and another into what a thermal
camera would see. A second bench is for radio: antennas, matching and the Smith chart, by
button or by hand, and the same set-up in 3D with the antenna's pattern and its waves. And
for those who would rather be shown than read, there are 199 lessons to watch:
Kislap draws the idea on a board, then operates itself, while a voice says what it is doing.

*Kislap* is Tagalog for a spark or a glint, said kis-LAP. It is a working title: say so if you
want another.

**Created by Jan Clyde Talosig** for the students of JIECEP - CSU, 2026.

**State on 2026-12-12: version 0.1.20.** What a desk can resolve of the open part of
0.1.19, and a second opinion. An op-amp, a regulator and a 555 drift as they warm when a
circuit asks for it, by the figures of their sheets, and so does the regulator of a board.
A PIC makes the two-wire and the four-wire bus pin by pin, and the parts on it answer. The
clap of the lessons is held against two papers that measured claps. Eleven sums more are
held, which makes 563 sums in 356 circuits (`docs/CALCULATIONS.md`). Most of the pass went
to the checking. ngspice, a simulator other people wrote, solves every circuit the tests
ran that it has the parts for, 2403 of them, and the two agree. `docs/FIGURES.md` holds
what each of the 68 circuits of the menu gives, 1290 figures, from one version to the next.
732 changes were aimed at the solver, and the 68 that no test noticed were read one by one:
45 are held by tests now, and three of them were one rule of the oscilloscope that did
nothing, so that levels that creep were called a sawtooth (`docs/LEARNED.md`, 178).
The tests of the solver and of the two chips were run over and over on a computer made
busy on purpose, a hundred rounds where there was time for it, which found the one test
that asked the clock on the wall how fast the chip of a board is (176).
`docs/RESEARCH.md`, 22 to 24, has what was read. Nothing of it was sent anywhere: no update
goes out until what is open is resolved, and `docs/NEXT.md` says what still is.

**On 2026-12-13 it was handed out**, at the owner's word. The installer of 0.1.20 is a release
on GitHub (<https://github.com/JanClyde05/Kislap/releases/latest>, put there by
`tools/publish_installer.py`), and the website gives two ways to get Kislap side by side: that
installer, and the Microsoft Store (<https://apps.microsoft.com/detail/9N120L3790ZJ>), which
has version 0.1.9 until its update has been sent in and looked at.

Version 0.1.19 before it was the open part of 0.1.18, and what trying every part on every
supply found: radios anywhere on the ground with the curve of the earth, parts that drift
as they warm, a bus made pin by pin, cells that rest and feel the cold, and three faults in
the solver that a sweep of every op-amp on every supply found.

Version 0.1.18 before it was a battery that runs down, the first line
of what 0.1.17 left open. Eight cells and batteries are new for members of the club: a 9 V
block, an AA and an AAA cell, four AA cells in a holder, a coin cell, a lithium-ion cell
and two of them in a row, and a NiMH cell. Each is a voltage with a resistance inside it,
and both follow what is left: the voltage falls along the curve of its kind, more stays
inside as it empties, the harder it is drawn on the less it gives, and at the end its
voltage falls away. It runs down as on a bench, an hour in a minute or an hour in a second,
and a new circuit shows it: a 9 V block that feeds a light for a day and a half. Ten sums
more were held for them, which made 529 sums in 324 circuits (`docs/CALCULATIONS.md`).
`docs/RESEARCH.md`, 15, has what the sheets give and how far the model is from them, and
`docs/LEARNED.md`, 137 to 141, what went wrong on the way: three tests that failed on a
busy computer for one cause, which is mended in how the tests wait.

![A 9 V block feeds a light, an hour in every second, and its voltage falls on the oscilloscope](docs/pictures/0.1.18/rundown.png)

Version 0.1.17 before it was the open part of 0.1.16, and checks that check the checks.
There are 27 lessons more, 199 lessons in all, and
twelve circuits were drawn for them: a fuse, a JFET, a thyristor that latches, a touch
switch, a water alarm, a battery tester, a continuity tester, a fan that starts when it
gets warm, a servo tester, a tone decoder, a clap switch and an intercom. One part was
made for the last two, because Kislap had nothing that hears: an electret microphone,
and the sound it stands in is set in its panel. 42 of the 199 lessons carry a lock for
whoever is not signed in to the Arcade Club. A regulator, a timer and a comparator that
are fed the wrong way round say so now and burn out, as the op-amp did. And with "parts
as they are bought" switched on, sums are held too: between the worst cases that the
tolerances give, and to the thousandth with the pieces as they came. That made 519 sums
in 317 circuits.

What was added to the checking, after reading how others check a simulator
(`docs/RESEARCH.md`, 14). The solver keeps books: at every step of every circuit that a
test runs, nothing may collect at a node or inside a part, and the power into a part has
to be its heat and what it stores. Circuits that nobody drew, four hundred of resistors
and sources and a hundred and twenty of coils and capacitors, are held against equations
that were written a second time. A tool changed the solver in 200 places, one at a time,
to see whether any test notices: 155 changes were noticed at first, and 195 of 199 after
thirty tests more. Every slope a part hands the solver is held against the difference it
is the slope of. The crates Kislap is built from are held against the list of known holes:
three were found in one of them, and closed. Every recording of the voice, 1780 of them,
was written down by a recogniser from the bytes that are in the application, and its
figures have to be the figures of its step. Every line of every sheet of working is
measured against the sheet it is written on, and followed to the step that writes it. Between them these found three faults in the
solver that 483 sums by hand had not: a step a millionth of a billionth of a second long,
after which the current of every capacitor was noise; a solving that was taken for the
answer too early; and
an amplifier that clips on batteries, which ran hundreds of times slower than it should.
`docs/LEARNED.md`, 117 to 136, has each of them, and what else went wrong on the way.

![The clap switch after a clap: the thyristor has fired, and the LED stays lit until the switch is opened](docs/pictures/0.1.17/clap-switch-lit.png)

![The intercom while somebody talks: a third of a volt at the speaker](docs/pictures/0.1.17/intercom-talking.png)

![The same with a raised voice: the amplifier clips, and the circuit still runs at the pace of a watch](docs/pictures/0.1.17/intercom-raised-voice.png)

![The lesson on the intercom at its sums: what the microphone gives, and the gain that is needed](docs/pictures/0.1.17/intercom-lesson-sums.png)

**Version 0.1.16, also of 11 December 2026.** Lessons that design a thing, and the sums of the
textbook held against the bench. There are nineteen lessons more, 172 in all. Fifteen of
them begin with a need and end in a circuit that runs: a switch for a lamp that a board
works, a dimmer for a 12 V lamp, a blind that opens half way, a supply for a servo arm,
one arm of a drone, the drive of a small robot, a dimmer for a lamp on the mains, a
counter for a door, a radio link for thirty metres and one for three kilometres, a lamp
that a phone switches, a switch and a lamp that do not know each other, a clock that sets
itself, an alarm for a parcel that tilts, and a sine wave out of pulses. Each draws its
idea first and does its sums with the numbers of the circuit, and where there is a wrong
choice to make, it is made and seen to fail: the MOSFET board that is sold for the job
burns under a brake lamp, and a servo on the 5 V of a board starts the board again and
again. Four more are about a part or a board: the regulator with three legs, the 555, the
relay and the diode across its coil, and the ESP32. The page of things to design has
eight more (a lamp switched from a phone, a switch and a lamp that do not know each
other, a clock that sets itself, a dimmer for a lamp on the mains, two wheels for a small
robot, an alarm for a parcel that must stay upright, a count of who comes through a door,
and a sine wave from a pin that knows on and off), which makes 33 real things to design,
in 194 stages. A lesson that begins with a circuit of the Arcade Club is for its members,
as the circuit is: 18 of the 172 carry a lock for whoever is not signed in, and a press
on one leads to the page where a member signs in.

A student held Kislap against another simulator with an inverting amplifier (10 kΩ and
20 kΩ, a sine of 2 V from peak to peak), and got 28 mV where the other gave 3.99 V. The
two were not the same circuit. In the other program the symbol of the op-amp had been
turned over, and drawn in Kislap as it looked there, the two supplies came to the wrong
pins. Wired as the other was, Kislap gives 3.98 V: the generator has 50 Ω of its own, so
by hand it is 2 V × 20 000 / 10 050. What Kislap did wrong was to say nothing. An op-amp
that is fed the wrong way round now says so in its panel and in the overview, its supply
pins carry a plus and a minus, and after half a second it burns out as a real one does,
with the reason. The question behind it, whether a circuit of the textbook gives in
Kislap what the textbook says, is now asked by a check of its own (`byhand.rs`, the step
`byhand` of `tools\check.ps1`): 483 sums in 299 circuits, each worked by hand in the test
and measured on the simulator, from Ohm's law and Thévenin through diodes, rectifiers and
their ripple, the bias and the gain of transistors, RC, RL and RLC in time and in
frequency, the transformer, the 555 and the regulators to all 29 types of op-amp. Each
holds within a tolerance that is written beside it, and `docs/CALCULATIONS.md` lists
every one. Writing it found two faults, both mended: an op-amp of a fast type that was
driven all the way went past the swing of its sheet (a TL072 by a quarter of a volt, an
LM318 by more than a volt), and a regulator fed through next to nothing could not be
solved at all, which froze the circuit of the brushless motor when its battery was taken
out at full throttle. `docs/NEXT.md` has what is still open; `docs/LEARNED.md`, 107 to
116, what went wrong on the way.

![The amplifier of the comparison, wired as it should be: 2 V from peak to peak go in, and 3.98 V come out](docs/pictures/0.1.16/comparison-right.png)

![The same amplifier with its two supplies the wrong way round: it has burnt out, and Kislap says why](docs/pictures/0.1.16/comparison-wrong-way.png)

![A lesson that designs a dimmer for a lamp on the mains, at its sums: when in each half wave the switch closes, and what the lamp gets](docs/pictures/0.1.16/design-mains-drawn.png)

![The same lesson at its circuit: the knob at nothing, and the lamp has nearly all of its 40 W](docs/pictures/0.1.16/design-mains-running.png)

**Version 0.1.15, of 10 December 2026.** A wire by its name, and radios on a bus: for the
members of the Arcade Club. A **net label** names the wire it sits on, and wires of one
name are one wire, so a circuit with two boards and ten wires between them stays
readable; a label whose name no other has is told of, and on the board in 3D the name is
printed beside its pad. The **four-wire bus** (SPI) is on both families of chips now:
what hangs on it is picked by a wire of its own and spoken to a byte at a time. On it are
three radios: the **nRF24L01+**, the same chip behind an amplifier and a screwed-on
antenna, and the **Ra-02**, a LoRa modem for 433 MHz. Each is the registers of its
sheet, so the libraries people use run as they are (NRFLite and LoRa come with Kislap).
Between the radios there is an air: every radio stands so many metres along a line, in a
place where a signal fades fast or slowly, and a packet arrives as strong as the way
leaves it, or not at all. An nRF24L01+ answers what it hears, sends a packet again up to
fifteen times when no answer comes, and then gives it up; two that send at once spoil
each other; a LoRa modem reads a line twelve decibels under the noise when both ends take
a second over it. The panel of a radio does the sum of its link with the figures it has, and says
what became of the last packet that passed it, and why. Two circuits (a knob here and a
light there, on two Arduino Nanos; a reading from far away, on two ESP32-C3), six
sketches, and two things to design that end in those circuits: a lamp that follows a
knob thirty metres away, and a tank in a field that is read three kilometres away. That
made 25 real things to design, in 137 stages. `docs/RESEARCH.md`, 13, has the sheets and
what was fitted; `docs/NEXT.md` what is still open; `docs/LEARNED.md`, 95 to 106, what
went wrong on the way.

![Two boards and no wire between them: the knob of the first sets the light of the second, and the panel of the radio that listens does the sum of the link at thirty metres](docs/pictures/0.1.15/radio-link.png)

![A line of text by LoRa over thirty kilometres: with the highest spreading factor it is a second in the air, which is the low part of the trace, and it is read twelve decibels under the noise](docs/pictures/0.1.15/lora-link.png)

![The first of the two as parts on a board: the names of the wires are printed beside their pads, and the second radio is the one with an amplifier and an antenna that is screwed on](docs/pictures/0.1.15/radio-link-3d.png)

**Version 0.1.14, also of 10 December 2026.** What feeds a board, and a motor without brushes:
for the members of the Arcade Club. Until now a board had its 5 V whatever was done to it.
It has a supply now, and can lose it: an Arduino Nano is fed through its USB cable, which
can be taken out, through its own regulator from VIN, or by the circuit, and an ESP32 board
through its plug and the regulator it has. Each takes what a real one takes, the detector
of its chip stops it when its supply falls too low, and it starts again when the supply is
back: the fault every robot meets first, when its motor starts on the battery its board
runs from. Two circuits show it and its cure (a servo that resets its board six times a
second until it has cells of its own; a radio on a coin cell), and the panel of every
board has a card that says what feeds it and how often that gave way. The second half is
a brushless motor, the A2212 in three windings with a propeller to choose, and the speed
controller it cannot turn without: armed with the throttle at zero, told how much by the
pulse of a servo, counting the cells of its battery and taking its power back when they
sag. It lifts what its sellers measure, takes what its sheet says, and turns the other way
when two of its three wires are changed over. One circuit, two sketches more
(`servo-ends`, `esc-throttle`), and two things to design that end in those circuits: a
servo arm that does not reset its board, and four propellers for a drone of 1.2 kg.
`docs/RESEARCH.md`, 12, has the sheets and what was fitted; `docs/NEXT.md` what is still
open; `docs/LEARNED.md`, 84 to 94, what went wrong on the way.

![A brushless motor on its speed controller: a knob is the throttle, the panel says how fast it turns and what its propeller pushes with, and the second trace is the battery](docs/pictures/0.1.14/brushless.png)

![The same circuit as parts on a board: the motor with the disc its propeller sweeps, the controller in its yellow sleeve, and three lithium cells](docs/pictures/0.1.14/brushless-3d.png)

![A board that starts again: a servo on its 5 V pulls the supply down, and the card of the board says how often and how far](docs/pictures/0.1.14/brownout.png)

**Version 0.1.13, also of 10 December 2026.** What switches and what steps: seven parts more
for the members of the Arcade Club. A relay on its board, in the two kinds that are sold
(the KY-019, which a high level switches, and the one with an optocoupler, which a low
level switches); a MOSFET on its board, also in two (the IRF520, which the 5 V of a pin
only half open, and says so, and two AOD4184A, which are a switch from 3.3 V); the
ULN2003A, as a chip and on the board that comes with a stepper; and the 28BYJ-48, a motor
that makes one step for every change of its coils, pulls less the faster it is stepped,
and stands still and buzzes when it is asked for more than it can follow. Each is made of
the devices of the solver where that is what teaches (what a pin has to give a relay
board comes out of its transistor, and is not written in), and reckoned beside the solver
where that is what a real one does (where the rotor of the stepper is). Three circuits to
open, a sketch more (`stepper`, with Arduino's own Stepper library), and three things to
design that end in those circuits: a lamp switched from a board, a strip of lights dimmed,
a blind that opens half way. `docs/RESEARCH.md`, 11, has the sheets and what was fitted;
`docs/NEXT.md` what is still open; `docs/LEARNED.md`, 78 to 83, what went wrong on the way.

![A stepper on its board: the program counts 2038 steps, the lights of the board go round, and the shaft makes its turn](docs/pictures/0.1.13/stepper.png)

![A relay module switches a lamp that has a battery of its own, at the press of a button on the board](docs/pictures/0.1.13/relay-board.png)

![A MOSFET module dims a 12 V lamp with the pulses of pin 9: its panel says what it keeps](docs/pictures/0.1.13/fet-board.png)

**Version 0.1.12, also of 10 December 2026.** What a fault costs, and a chip that runs faster.
A circuit that is not saved is no longer lost when Kislap or the computer goes down without
a word: while it has changes that are not saved a copy of it is kept beside the settings, a
few times a minute, and the next start opens it on the bench and says so. Saving, opening
another circuit and closing Kislap take the copy away. A start that is gone before its
window is there (a graphics driver that breaks takes the whole program with it, and nothing
can be said) leaves a mark behind; the next start finds it, sets the graphics card aside and
draws by the processor from then on, says so in the bar at its foot, and has "Try the
graphics card again" in the File menu. And the chip of an Arduino no longer takes every
instruction apart each time it runs it: a program is read into a table once, when it is
loaded, and runs about a third faster (1.3 to 1.5 times on six of the programs that come
with Kislap), doing instruction by instruction what it did before, which a test holds on all
fourteen. The check has a twelfth step, which opens sixty files with nonsense in them of
every circuit, and two tests more that work a real window: one of them stops Kislap as the
task manager does, and starts it again. `docs/NEXT.md` has what was measured and what is
still open; `docs/LEARNED.md`, 71 to 77, what this pass found.

![The circuit that was open when Kislap was stopped from outside, there again at the next start: the line under it says so, and "not saved" stands beside File](docs/pictures/0.1.12/brought-back.png)

![The File menu of a Kislap that has set the graphics card aside: "Try the graphics card again", and the bar at the foot says what draws](docs/pictures/0.1.12/card-aside.png)

**Version 0.1.11, of 9 December 2026.** A scan for faults, and what Kislap takes of a
computer. Nothing new to see: every circuit, page and window was looked at, eleven thousand
circuit files with nonsense in them were opened, and Kislap itself was read as Windows sees
it. It held 792 MB of memory with a small circuit on the screen and holds 184 MB; put away
(minimised) its drawing took a fifth of a processor and takes a thirtieth; two graphics
drivers that it loaded and never used are no longer loaded. A computer whose graphics card
will not start now gets a Kislap drawn by the processor, which says so, and a fault inside
Kislap is told and written down where it used to close without a word. What is handed out
is built as one piece, and the folder `store` holds everything for the Microsoft Store, with
`store/README.md` for how an update is sent. `docs/NEXT.md` has the figures and under what
they were taken; `docs/LEARNED.md`, 61 to 70, what this pass found.

![What Kislap holds of a computer's memory, and what it takes of a processor while nobody looks: version 0.1.10 beside 0.1.11](docs/pictures/0.1.11/what-it-takes.png)

![A circuit drawn by the processor, on a computer whose graphics card will not start: the bar at the foot says so](docs/pictures/0.1.11/without-the-card.png)

![The page an update is sent to the Microsoft Store from: four steps, each text and path behind a button that copies it](docs/pictures/0.1.11/store-update.png)

**Version 0.1.10, also of 9 December 2026.** What keeps up. Three of the circuits that come
with Kislap did not keep up with a watch on an ordinary laptop: two motors that an Arduino
drives through an L298N ran at an eighth of its speed, a tone made by two transistors at a
fifth, a motor on pulses at eight tenths. The solver now works with what is in its matrix
and not with the nothing, sets out on each solving from where the circuit was heading, gives
up at once a solving that stands still, and judges a step by what can be seen and not by a
hundred picofarads. Counted, the three ask for 0.34, 0.29 and 0.53 of the solvings they
asked for, and each solving costs less; what every circuit shows is the same to a
thousandth. Timed on that laptop while it did other work, they run at 0.85 to 1.0, 0.65 to
0.85 and 1.0 of the speed of a watch. The chip of an Arduino is told of the time when
something in it is due, and not every microsecond. `docs/NEXT.md` says what of the long
list is done and what the next pass takes; `docs/LEARNED.md`, 51 to 60, says what this one
found, and what it tried and threw out.

**Version 0.1.9, also of 9 December 2026.** What drives a motor, and servos. Five drivers stand
between a board and a motor: the L298N on its red board, the L293D, the TB6612FNG, the
DRV8833 and the MX1508, each with the figures of its datasheet. A motor behind one turns
both ways, is braked, and is let go; and what the chip keeps for itself is missing at the
motor, which is the first thing a robot kit teaches and no kit says. Four servos (SG90,
MG90S, MG996R, and the FS90R that turns without end) go where the width of a pulse says, as
fast as they are sold to be, take all they can against a stop, and are limp without pulses.
An Arduino drives two motors, and turns a servo by a knob with the Servo library as it
comes; an ESP32 serves a page with a slider that turns one. Two more lessons are spoken:
the H-bridge, and the servo. And a circuit with a board costs the solver half of what it
did: the pins of a board that nothing is joined to are no longer worked out with the rest.
`docs/LEARNED.md`, 37 to 50, says what that pass found.

![Two motors and a board: a program drives them through an L298N, forwards, round and back. The oscilloscope shows the pulses that set their speed, and what the motor makes of them](docs/pictures/0.1.9/robot.png)

![A knob and a servo: the width of a pulse, fifty times a second, is an angle](docs/pictures/0.1.9/servo.png)

![The same two motors as real parts on a board: the red board of every robot kit, with its heat sink](docs/pictures/0.1.9/robot-3d.png)

**Version 0.1.8, also of 9 December 2026.** Things that move, and two instruments. There are
motors: the 130, the yellow TT gear motor and the N20 with its gearbox, each made from the
figures it is sold with. A motor takes its rush at the start, slows under a load, feeds
current back when it is switched off, hums when it gets too little, and burns when it is
held. The oscilloscope has two cursors, to read a time and a difference off its screen,
and one press sweeps the generator of a circuit and plots its frequency response, measured
as a network analyser measures it. And a part of a circuit that switches faster than can
be followed is read as a meter reads it, by its mean or, on alternating current, its RMS:
it used to be another figure in every frame. `docs/LEARNED.md`, 25 to 36, says what this
version found.

![A gear motor on pulses through a MOSFET. Its panel reads it as a meter does: the mean of a voltage that is somewhere else in every frame](docs/pictures/0.1.8/motor.png)

![The frequency response of the filter that comes with Kislap: decibels and degrees over four decades, and what was found said under the plot](docs/pictures/0.1.8/response.png)

![The cursors of the oscilloscope: the time between them, how often that happens in a second, and what the trace is under each](docs/pictures/0.1.8/cursors.png)

**Version 0.1.7, of 8 December 2026.** The home page is alive: at its head a circuit runs
and Kisla stands beside it, arrives, greets by name, does things of her own, and takes up
what goes with whatever the pointer is on. A member of the Arcade Club is called by the
name the club's list has for them. Parts are copied, pasted and made again with Ctrl+C,
Ctrl+V and Ctrl+D, and what is copied can be pasted into another Kislap or sent as words.
What the panel says of a part that switches faster than can be followed (a TRIAC on the
mains, a 555 at a hundred hertz, the filament of a lamp) is measured in the time of the
circuit and stays as it is: it used to be another figure four times a second.

![The home page of 0.1.7: a circuit that runs, and Kisla with a word about the room the pointer is on](docs/pictures/0.1.7/home.png)

**Version 0.1.6, also of 8 December 2026.** A version about being sure, and about more to learn
from. Every lesson, page, window and menu is drawn and read by a test to its last line;
everything that can be pressed is pressed; every sum that is written anywhere is worked
again by the machine; every practice problem is run in the simulator. `docs/TESTS.md` lists
every test and says what no test checks, and `docs/LEARNED.md` has the faults this found,
which had been there while every test was green, with the rule taken from each. There are
now 151 lessons on 12 shelves (the new shelf, *Design it: from a need to a circuit*, begins
with the antenna of a ship's radar), 43 practice problems, each with a lesson that works
one like it out, and 18 real things to design in 87 stages. `docs/LESSONS.md` says how each
kind is checked, how one is added, and what is planned next.

![The lesson that designs the antenna of a ship's radar: how far it can see over the curve of the sea](docs/pictures/0.1.6/radar-horizon.png)

![The same lesson: the width of the beam comes from the length of the antenna](docs/pictures/0.1.6/radar-beam.png)

**Version 0.1.5, also of 8 December 2026.** There is one Kislap, and everybody may have it. It
opens on a **home page**: what it is, who made it, and every way in. What the first Kislap
that was handed out (0.1.0) had is open to all, with its faults mended. What was made since
opens for a member of the **Arcade Club of JIECEP - CSU** who signs in once: 119 more parts
that are several devices (regulators, the 555, relays, transformers ...) and **the ESP32
family running real sketches**, with Wi-Fi, ESP-NOW, MQTT with a broker inside, web pages that
open in the browser of the computer, WebSockets, an OLED on any two pins, and the two buttons
of every board. `docs/NEXT.md` has what was asked, what is done and what comes next (motors, a
workshop for 3D designs, a board to lay out, radios); `docs/PARTS.md` is the ledger of parts.

![A board serves a page and keeps a WebSocket open to it: the slider dims the LED, the knob and the button move the page](docs/pictures/0.1.5/esp-socket.png)

![The page of that board, in a real browser](docs/pictures/0.1.5/esp-socket-page.png)

### The Arcade Club

What is the club's carries a lock for somebody who is not signed in: a tile of the palette, a
circuit in the menu of examples. A press on it leads to the page where a member signs in, with
the e-mail address or the ID number that is on the club's list.

![The page where a member signs in](docs/pictures/0.1.5/club.png)

Where the list has a name for a member, Kislap calls them by it (the member in these two
pictures is a made-up one, of the tests):

![The page of the club for somebody who is signed in: the name the list has for her, and a welcome by her given names](docs/pictures/0.1.7/club-member.png)

![Her home page: the card of the club says who is signed in, the circuits of the club are open, and Kisla wears a crown while the pointer is on the card](docs/pictures/0.1.7/home-member.png)

The list is the Google Sheet the club keeps, and it stays private: a small script that
may read the sheet answers yes or no, and with a yes the name of that row unless the club
has switched that off (`tools/club/README.md` says how the club sets it up,
and what this is and is not: a list of names at a door, not a lock). `club.json` here says where that script
is, so the club can move its list without a new Kislap. What Kislap keeps and what it sends
is written out in `docs/PRIVACY.md`. In the code it is three files: `edition.rs` (what is
open to whom, by name), `club.rs` (asking the list) and `clubpage.rs` (the page).

![The menu of examples for somebody who is not signed in: the circuits of the club are there, with a lock](docs/pictures/0.1.5/examples-locked.png)

**State on 2026-12-06:** the first milestone and seven passes over it. The simulator, the
editor, the oscilloscope, the learn panel, the 3D and thermal views, the parts library, the
practice problems, the radio bench, boards and chips that run real programs, the lessons to
watch and the applications from the three books work and are tested (below). There is an
installer (`dist/setup/Kislap-Setup.exe`, not signed, handed out as a release on GitHub), a
website (`site/`, deployed at <https://kislap-circuit-lab.netlify.app>) and a film that shows
the whole application (`videos/`, made by `tools/make_showcase.py`). `docs/NEXT.md` is the list of what was asked
last and what was done about each thing; `docs/PLAN.md` is the longer plan. Thirty-three
lessons are also films of their own for YouTube, in `videos/`, from an earlier pass: the
lessons have changed since, and `tools/make_films.py` films all of them again (hours).

![The mark, the name and what the mark stands for](docs/pictures/logo.png)

![Schematic with the scope and the formulas of the selected capacitor](docs/pictures/schematic.png)

![The Watch page: every lesson with its drawing, shelf by shelf](docs/pictures/watch-page.png)

![A lesson at the board: voltage, current and resistance as water in a pipe](docs/pictures/watch.png)

![A lesson in the application: Kislap places the parts itself and says what it is doing](docs/pictures/watch-first.png)

![A practice problem worked out: the working on the left, the circuit, and the circuit's own answer on the right](docs/pictures/worked.png)

![The radio bench: a chip antenna matched to an ESP32-S3 on the Smith chart](docs/pictures/radio.png)

![Matching by hand: the two circles to land on, where each part takes the dot, and the next move](docs/pictures/radio-hand.png)

![The radio bench in 3D: a Yagi on its mast, its pattern as a cloud and its waves as ripples](docs/pictures/radio-3d.png)

![A module to build: the night light, with every sum on the sheet beside the circuit](docs/pictures/night-light.png)

![The blinker as real parts](docs/pictures/bench.png)

![An overloaded resistor in the thermal view](docs/pictures/thermal.png)

## What the seventh pass added

- **A lesson shows what it speaks of**: its light goes to the thing that is named, a part of
  the panel included, and the bar keeps out of its way. `kislap --audit FOLDER` plays every
  lesson and keeps a picture and a line of every step, with what is wrong in it (`audit.rs`).
- **A part that does nothing says why** (`doing.rs`), every part of the list is tried in its
  smallest circuit by a test, and the lessons about a part come up every time it is taken.
- **Menus that scroll and say so** (`scroll.rs`), shelves on the Watch page, and a radio
  bench in three numbered sections.
- **The board antenna** drawn with its current and voltage, its sums by hand, and a lesson.
- **Apply** (`apply.rs`): ten real things to design, in 51 stages, each with its idea, its
  sums, where Boylestad, Frenzel and Tomasi teach it, and what to do in Kislap.
- **A closing** (`outro.rs`), as there is an opening.
- **The film that shows the whole application** (`showcase.rs`, the lesson `showcase`,
  `tools/make_showcase.py`): the application films itself as a presentation, with Kisla in
  front of the work, a camera that goes near and glides, a ring between the parts, and the
  closing; 1920 by 1080, four and a half minutes.
- **The website made again** (`site/index.html`, `tools/make_site_pictures.py`,
  `tools/make_site.ps1`): one page, with the film in it, the size and the SHA-256 of the
  download, and questions answered.

## What the sixth pass added

- **Boards and chips that run real programs**: an Arduino (ATmega328P) with the program the
  Arduino compiler makes, the ATtiny85 programmed through an Arduino as ISP, the PIC16F877A
  and PIC16F84A programmed with a PICkit 3 and its programming seat (the panel follows
  MPLAB IPE) or a mikroProg, an OLED, infrared, and buzzers that are heard. Twenty-five
  examples, a hundred and eleven lessons.
- **Kisla**, who gives the lessons: a Filipina in pixels, in a crate of her own
  (`crates/kislap-mascot`) with 148 films of what she does. She has a room at the foot of the
  right panel, from which she watches what is built and answers it; the room shows the
  application (its oscilloscope trace, whether the circuit runs, the hour in the Philippines,
  books and prizes for lessons watched and problems solved). `cargo run --release -p
  kislap-mascot --example sheet -- FOLDER` writes all of it to pictures.
- **The opening**: a pointer takes a battery and a key from a tray, wires them into a loop
  round the mark and keys the letter K, which lights it and sets the whole circuit off.
- **An antenna in the copper of a board** (Radio > Design an antenna for a board): a
  quarter-wave trace, a meander or an inverted F, worked out by hand, drawn to scale and
  saved as a KiCad footprint (`pcbant.rs`; the file was read back by KiCad 9).
- **An installer**: `dist/setup/Kislap-Setup.exe`, made with Inno Setup. It is not signed.

## Run it

The program is one file with nothing to install: `target\release\kislap.exe` (170 MB, of
which 140 MB are the voice of the lessons). Copy it
to any Windows 10 or 11 PC and start it. It needs a graphics driver with Direct3D 12, Vulkan
or OpenGL ES 3, which every laptop of the last ten years has. Windows will warn about it the
first time, because the file is not signed: `docs/PLAN.md`, phase 9, says what can be done
about that.

It opens filling the screen, on its home page, with its own buttons at the top right to
leave, to step down into a window (`F11`) and to put it away. The house in the top bar brings
the home page back at any time. An opening plays at the start: motes of light
gather to a point, the mark is keyed into it as Morse, a circuit draws itself across the
screen from its two ends with a fainter one behind it, and then a ring of light widens from
the mark, wipes the circuit away and lets the application in while the mark flies to its
place in the top bar. It and the sounds can be switched off in the File menu.

![The opening, from the first light to the ring that lets the application in](docs/pictures/opening-steps.png)

Sound and voice play through whatever Windows plays through at that moment, and follow it
when headphones are put in or taken out. The speaker button in the top bar says where the
sound is going: sound sent to headphones that nobody is wearing is not heard.

To build it yourself you need Rust 1.95 or newer with the MSVC build tools:

```
cargo build --release -p kislap-app
```

The first build takes about six minutes on an i5-8250U; later ones about a minute and a half.
`target\` holds what building leaves and can be deleted, with one exception: `target\voice`
has the recordings the voice of the lessons was made from (`tools/make_voice.py` leaves
them there). They can be spoken again, which takes hours: move that folder out first.

### If it does not open, or closes by itself

- **Its window does not come.** Kislap draws with the graphics card, through Direct3D 12
  (through Vulkan or OpenGL where the card has no Direct3D 12). If the card will not start,
  Kislap starts itself once more and draws with the processor instead, more slowly; the bar
  at its foot then says "drawn without the graphics card". If that fails too, a window of
  Windows says what the graphics said. A newer driver for the graphics card usually mends
  it. `kislap.exe --safe-graphics` asks for the processor from the start, and
  `WGPU_BACKEND=vulkan` (or `gl`, or `dx12`) in the environment names another way to the card.
- **It is slow, and the bar at its foot says "drawn without the graphics card".** Either
  the card did not start, as above, or a start of Kislap once ended before its window was
  there, and Kislap has left the card alone since (`%APPDATA%\Kislap\no-card.txt` says
  when). "Try the graphics card again" in the File menu, or deleting that file, has the
  card tried at the next start.
- **It closes by itself.** That is a fault in Kislap. A window of Windows says so, and a
  note of what went wrong is kept at `%APPDATA%\Kislap\last-fault.txt` (four lines: the
  version, where in the program, what, and the graphics card). It is sent nowhere. Put it
  in an issue and it can be mended. The circuit that was open is not lost, saved or not:
  the next start opens it again as it was at most a quarter of a minute before.
- **A circuit stands still.** If something in a circuit breaks the part of Kislap that
  runs it, that part is started again, and Kislap says so. The same note is kept.

"How it is built", below, says where everything is.

## Use it

`Ctrl+N` gives an empty canvas, which offers two lessons to watch (a first circuit being
built, and a tour of the screen), the examples, the practice problems and the radio bench. The bar at the bottom always says what the tool in use does
next. Resting the pointer on a part in the left panel says what it is for in plain words.

| Do this | To |
|---|---|
| **Watch** in the top bar | open the page of lessons. In a lesson `Space` holds it, `Esc` stops it, the right arrow skips a step; the bar has "say this step once more" and "wait for me after each step" |
| Click a part in the left panel, then click the canvas | place it; `R` rotates, `X` mirrors, `Esc` stops |
| Type in the search box above the parts | find a part by name or by part number (`BC547`, `1N5819`) |
| Click a pin, then click where the wire should go | draw a wire; each click is a corner, a pin or a wire ends it |
| Click a part | select it: its values, live readings and formulas show on the right |
| Drag a part | move it; its wires follow |
| Click a switch | throw it. Hold a push button to press it |
| Scroll the wheel over a potentiometer or a variable capacitor | turn it |
| Scroll the wheel over a light sensor or a thermistor | give it more or less light, or warm and cool it |
| **Made as**, in the panel of a resistor, capacitor, coil, diode or LED | make it a surface-mount chip: 0402, 0603, 0805, 1206, 2512 |
| `P`, then click a wire | put a scope channel on it (up to four); click again to remove |
| Right-drag, wheel | pan, zoom. `F` shows everything |
| `Space` | run or pause |
| `1` `2` `3` | schematic, 3D, thermal |
| `Del`, `Ctrl+Z`, `Ctrl+Y` | delete, undo, redo |
| `Ctrl+S`, `Ctrl+Shift+S`, `Ctrl+O`, `Ctrl+N` | save, save as, open, new |

**Saving.** The File menu says whether the circuit is saved, lists what was opened lately,
and lets you choose the folder your circuits are kept in (until you do, `Kislap` in
Documents). Nothing that replaces a circuit or closes the program throws unsaved work away
without asking.

**Examples:** LED with a series resistor, voltage divider, two-transistor blinker, RC low-pass
filter, rectifier, inverting amplifier, RLC ringing, an AM crystal radio with two stations to
tune between, heat and failure, a night light (a light sensor module) and a thermometer (a
thermistor in a divider). Each says what to try, and each lists the lessons that go with it.

**Practice:** 43 practice problems in the order of a devices-and-circuits course (Ohm's law,
several resistors, capacitors and coils, diodes, transistor biasing, MOSFETs, op-amps). You
work the answer out by hand and type it
in; the circuit stays dark until you do, then runs and shows whether you were right, with a
hint and the worked solution. Design problems ask for a part to be chosen instead. The
problems are our own: none is copied from a textbook. Every problem has two lessons beside
it: *Show me one like it, solved* works the same circuit out with other numbers, a line at a
time on a sheet beside the circuit, switches the circuit on to check, and then opens the
problem for you; *The idea behind it* is the lesson about the part.

**Radio bench:** pick a radio (ESP32-S3 chip, nRF24L01+, LoRa at 433 and 915 MHz), an antenna
(chip antenna, whip, dipole, folded dipole, Yagi-Uda, inverted-F, the spring of a LoRa
module, a test load) and what is between them (inductors, capacitors, eight kinds of coaxial
cable from 1.13 mm micro coax to LMR-400). The Smith chart shows the antenna, the path every
part draws from it and what the radio ends up seeing; the dots can be dragged. *Match it for
me* works out the parts, *Round to real parts* shows what sizes that are sold cost, and the
panel on the right says how much of the power reaches the antenna and how far the link
reaches. Seven exercises, from matching a chip antenna to "when a good SWR lies", each with
numbered things to do that are ticked as they are done. The bench opens as **Simple**: the
chart, the parts and the answer. **Everything**, at the top right, adds the figures, the
count of decibels, the curve across the band and the formulas.

*Match it yourself* turns the bench into the paper method. Five parts come out as buttons
(a coil and a capacitor in series, a coil and a capacitor to ground, a cable). The chart
shows the two dashed circles to land on (r = 1 and g = 1), the circle of resistance and the
circle of conductance through the dot, and four arrows for where each part would take it.
Beside the chart stand z and y as they are read off it, and the next move with its sum done:
"On the g = 1 circle. What is left is −j0.52 of y. A capacitor to ground of 35 Ω ÷ 0.52 =
67 Ω takes it away: C = 1 / (2π f X) = 0.96 pF." *Only sizes that are sold* makes every part
snap to a size you can buy, so the match is the one a real board would have.

**3D**, at the top, shows the same set-up as things: the radio's chip on its board, the
matching parts as the surface-mount chips they are, the cable, and the antenna (chip,
inverted-F, spring, whip, dipole, folded dipole, Yagi, test load). Gold lights run to the
antenna with the power, red ones come back with what it refuses. Round the antenna is its
radiation pattern as a cloud, and the wave leaves it as ripples, stronger where the antenna
sends more. A better match makes the cloud grow. It is drawn to be seen, not to scale, and
says so.

Every word the bench uses has a lesson one click away: *Lessons for this* on each
exercise, *About this antenna*, and small buttons beside the readings (What comes back,
SWR, Return loss, Decibels, Link budget, How waves travel).

**Lessons to watch:** 199 lessons on 12 shelves of the Watch page, each one to three minutes
long. 157 of them are for everybody; 42 begin with a circuit of the Arcade Club, and are
for its members.

- *Start here* (6): a tour of the screen, your first circuit, reading a live circuit,
  signals and the oscilloscope, the page of things to design, and all of Kislap in five
  minutes.
- *The basics, with pictures* (8): voltage, current and resistance; why an LED needs a
  resistor; the voltage divider; the capacitor; the diode; the transistor and the MOSFET; the
  op-amp; the inductor.
- *Parts: which one, and how to use it* (44): for resistors, capacitors, inductors, diodes,
  zeners, LEDs, transistors, MOSFETs and op-amps: their kinds, how to read them, how to
  choose one, and the circuits they are used in, with the sums done. The H-bridge that
  turns a motor both ways, and the servo. The regulator with three legs, the 555, and the
  relay with the diode across its coil. Then heat, surface-mount parts, sensors, buzzers,
  supplies, switches, potentiometers, crystals, displays and sensor modules.
- *Build a module, step by step* (15): a night light, a thermometer, infrared and an
  obstacle sensor, a tone generator, a touch switch, a water alarm, a battery tester, a
  continuity tester, a fan that starts with heat, a servo tester, a tone decoder, a clap
  switch and an intercom, each from "what is it for" through every sum to the circuit
  running.
- *Boards and chips: programs that run* (23): what a microcontroller is, a first sketch,
  pins, a knob and a dimmer, a display on two wires, a voltmeter and a counter built with
  one, writing a sketch of your own, how a program gets into an ATtiny85 and into a PIC,
  as on a bench, and the ESP32: a board with a radio.
- *The oscilloscope and the meters* (4): the scope control by control, measuring with it
  (peak, RMS, frequency, phase), and the voltmeter and ammeter.
- *Radio, from nothing* (7): what a radio wave is; why an antenna must match; the Smith
  chart from nothing; moving the dot with coils and capacitors; what is on the radio bench;
  matching an antenna; how far a link reaches.
- *Radio by hand: SWR, impedance, matching* (9): decibels and dBm, impedance, the reflection
  coefficient, SWR, return loss, an L-network by formula, the same on the Smith chart by
  hand, matching it yourself on the bench, and transmission lines.
- *Antennas, one by one* (7): how an antenna works, the dipole, the whip, the Yagi-Uda,
  antennas on a circuit board and one designed for a board, each by hand; and the bench in
  3D.
- *Communications: how a message gets through* (10): the spectrum, how waves travel, the link
  budget, AM, FM, digital modulation, LoRa's chirps, noise and sensitivity, the superhet
  receiver, and the AM radio example part by part.
- *Design it: from a need to a circuit* (23): how a circuit is designed, in five steps; then
  twenty-two things designed from what is needed to the circuit running: the antenna of a
  ship's radar, a 5 V supply, a filter for a noisy line, an amplifier for a small signal, a
  warning light that flashes, a temperature alarm and a battery gauge; and, since 0.1.16, a
  switch for a lamp worked by a board, a dimmer for a 12 V lamp, a blind that opens half
  way, a supply for a servo arm, one arm of a drone, the drive of a small robot, a dimmer
  for a lamp on the mains, a counter for a door, radio links for thirty metres and for
  three kilometres, a lamp that a phone switches, a switch and a lamp that do not know each
  other, a clock that sets itself, an alarm for a parcel that tilts, and a sine wave out of
  pulses.
- *Practice problems, worked through* (43): one for every practice problem.

The order and the ideas of the radio shelves are those of a course in electronic
communications (Tomasi; Frenzel), and those of the parts shelves of a course in devices
(Boylestad and Nashelsky). The words, the drawings and the numbers were made for Kislap:
nothing is copied from those books.

A lesson explains an idea at a board first, with a drawing that moves (water in a pipe for
current, a flap for a diode, a tap for a transistor, a lever for an op-amp, a heavy wheel
for a coil, the Smith chart built up from a line), and then shows the same thing in the
application itself, which it operates while you watch. Where a board has a formula, a table
or a row of kinds, a box of light runs round the piece being talked about. The words are spoken and shown. A
lesson can be held, a step said once more, and made to wait after every step; when it is
over, what it built is yours to carry on with and the next lesson is one click away. A part
that is selected, or about to be placed, lists the lessons about it (a resistor has seven);
so does an example, an exercise of the radio bench and each antenna.

![A problem to work out by hand, checked by the circuit](docs/pictures/practice.png)

![Ten metres of thin cable: a good SWR, and a tenth of the power at the antenna](docs/pictures/radio-cable.png)

## What is in it

- **Parts:** DC sources, function generator (sine, square, triangle, sawtooth, and an AM radio
  signal), ground, resistor, potentiometer, capacitor, electrolytic and variable capacitor,
  inductor, LED (five colours), a light sensor (LDR) and a thermistor (each with the light
  or the temperature as a slider), switch, push button, voltmeter, ammeter; and by part number
  11 diodes (1N4148 to SS14 and 1N34A), 25 zeners (1N47xx), 17 transistors (2N3904, BC547,
  BC817, TIP31 ...), 10 MOSFETs (2N7000, IRLZ44N, AO3401 ...) and 10 op-amps, each with what
  it is for, what it withstands and its case.
- **Real behaviour, not ideal:** a battery has internal resistance and sags, the generator has
  50 Ω inside, the voltmeter is 10 MΩ and the ammeter 0.1 Ω, an op-amp has a slew rate and
  clips short of its rails, and every part has a temperature it is rated for and one it does
  not survive. An LED without a resistor burns out and the program says why.
- **Oscilloscope:** four channels, triggered sweeps, automatic vertical scale, mean, peak to
  peak and frequency, and a sentence that says what the signal is ("a pulse train at 490 Hz,
  high 25 % of the time", "a radio signal: a carrier too fast to see at this sweep, whose
  strength rises and falls 1000 times a second").
- **Learn panel:** for the selected part, what it is for, its voltage, current and heat, and
  the formulas that apply, typeset, with the numbers of this circuit filled in.
- **3D view:** every part is modelled in code to the size of the real part (one grid step is
  2.54 mm): through-hole cases, TO-220, SOT-23 and SMD diodes. LEDs glow, pulses run along the
  traces, a burnt part is charred, names are printed on the board.
- **Surface-mount parts:** a resistor, capacitor, coil, diode or LED can be made as a chip of
  0402, 0603, 0805, 1206 or 2512. A chip resistor is rated by its size (an 0402 for a
  sixteenth of a watt, and it gets as hot as that means) and carries its value as it is
  printed in the shop: 471, 103, 4R7.
- **Thermal view:** the temperature each part settles at with the power it is dissipating,
  from typical thermal resistances. An estimate, and labelled as one.
- **Radio arithmetic:** reflection, SWR and return loss, chains of parts and lossy cable,
  matching networks, and reach over open ground (free space near by, the two-ray rule further
  out, the horizon at the end). Checked against worked examples from the textbooks.
- **Sound:** every action has a small sound, all made in code. The voice of the lessons is
  recorded ahead of time and built in (90 minutes, 65 MB, which is most of the program's
  80 MB); see "The voice" below. The opening is heard as it is seen: the mark keyed in Morse,
  a spark, a hum that rises, a run of notes that climbs as every trace reaches its end, a
  softer answer from the circuit behind, a shimmer as the light passes over the name, and a
  chime when the application is there.
- **Sound that holds:** the thread that feeds the speakers runs at the highest priority, so
  another program keeping the processor busy does not make the voice stutter; a sentence is
  never cut short when the sound runs late; the opening waits for the speakers to be open;
  and a breath of noise far below hearing keeps wireless earphones from falling asleep and
  swallowing the start of the next sound.

## How it is built

```
crates/kislap-sim    the simulation engine: no dependencies, no user interface
crates/kislap-avr    the ATmega328P and the ATtiny85 in software: they run what the Arduino compiler makes
crates/kislap-pic    the PIC16F877A and the PIC16F84A, and the two ends of their programming
crates/kislap-esp    the ESP32 family: its three chips, the air between its boards, the broker,
                     and the radios on the four-wire bus (radios.rs), which the Arduino boards use too
crates/kislap-mascot Kisla: her sprites, her 148 films, her room and what she does in it
crates/kislap-app    the application
    app, editor, inspector, scope, symbols, view3d   the circuit bench
    home                                             the page Kislap opens on
    library, units, practice, examples               parts by number, problems, examples
    esp, esplive, esppanel, brokerwin, sketch        the ESP32 boards on the bench, and their sketches
    supply, feedpanel, unitlive, radiolive           what feeds a board, and the parts that run beside the solver
    rf, radio, view3d/antenna                        the radio arithmetic, its bench, the bench in 3D
    tour, lessons, figures, voice, voice_clips, film lessons to watch: the player, their words, drawings, voice, films
    edition, club, clubpage                          what is open to whom, the club's list, signing in
    shell, settings, sound, intro, about             the frame, what is remembered, sounds
    script, looks                                    operating it without a person, and looking at it
tests/e2e            scripts that operate the application as a user would
assets/fonts         Plus Jakarta Sans and JetBrains Mono (OFL), built into the program
assets/logo          the mark, the logo and the icon, as SVG, PNG and ICO
assets/voice         the recordings of the lessons, one a step
assets/pic           programs for the PICs, written for Kislap (tools/make_pic.py builds them with mikroC)
assets/esp           the core, the libraries and the sketches of the ESP32 boards (tools/make_esp.py)
club.json            where the Arcade Club keeps its list, and the page where one joins
store/               Kislap in the Microsoft Store
    README.md        how an update is sent, step by step, and what the Store has now
    update.cmd       double-click it: the package and the page of the steps (update.ps1 from a terminal)
    LISTING.md       every word of the listing, the notes for those who certify it, what the package is
    pictures/        the screenshots and the logos of the listing
    upload/          what update.cmd makes: the package to upload and update.html (not kept in the repository)
tools/               what checks, packs and makes it, beside cargo: tools/README.md says which is which
    check.ps1        the regular check: everything there is a test for
    tidy.ps1         frees what building leaves behind (it came to 80 GB in three days)
    club/            the script that goes on the club's sheet, how to put it there, and its test
    make_logo.py     draws everything in assets/logo again (needs Python with Pillow)
    make_voice.py    speaks the words of the lessons again (needs Kokoro; see the file)
    check_voice.py   listens to them with a speech recogniser and says what it heard
    local.py         where the speech programs are on the computer Kislap is made on
    make_films.py    films every lesson for YouTube and writes what to tell YouTube
    make_showcase.py films the presentation of the whole application, and writes what to tell YouTube
    make_msix.py     makes the package for the Microsoft Store, into store/upload
    make_store_page.py      the page an update is sent from: four steps, each text with a button that copies it
    make_store_pictures.py  takes the screenshots of the Store's listing, and draws its logos
    make_notices.py  writes down what Kislap is built on, with the licences that go with it
    make_setup.ps1   makes the installer, dist/setup/Kislap-Setup.exe, with Inno Setup; tools/setup has its script
    publish_installer.py    puts the installer on GitHub as a release, where the button of the website asks for it
    make_site_pictures.py   takes the pictures of the website again, cuts Kisla as she moves, and makes its film
    make_site.ps1    fills site/ with the fonts, and with what the installer is: its version, size and SHA-256
site/                the website: one page
dist/                what is made to hand out (not kept in the repository)
    try/             the program by itself, the newest
    setup/           the installer
    old/             packages and programs of earlier versions
videos/              the films (not kept in the repository)
target-next/         where the work on the next version is built (not kept in the repository)
docs/NEXT.md         what was asked, what is done, and what comes next
docs/PLAN.md         where this is going, and what was decided on the way
docs/DESIGN.md       how it is meant to look, move and sound, and why
docs/PARTS.md        the ledger of parts: what there is, what is wanted
docs/TESTS.md        every test there is, and what no test checks
docs/CALCULATIONS.md the sums of the textbook, each worked by hand and measured on the bench
docs/LEARNED.md      the mistakes that were made, and the rule taken from each
docs/PRIVACY.md      what Kislap keeps and what it sends
```

- **Engine.** Modified nodal analysis, advanced in time with TR-BDF2. The step size follows a
  local error estimate on a power-of-two grid, so a linear circuit is factored once per step
  size. Nonlinear parts use Newton's method; diodes are solved in closed form with their
  series resistance.
- **Live.** The simulation runs on its own thread at the chosen speed and publishes snapshots;
  the interface never waits for it.
- **Graphics.** `egui` on `wgpu`. The 3D view is drawn into a texture: a shadow map, HDR with
  4x anti-aliasing, bloom, tone mapping. Measured on the laptop it was built on (GeForce
  MX110, Direct3D 12, a 1280 x 700 window): 16.7 ms a frame, the 60 Hz of the display.
- **Everything in the program is Rust.** The two Python files in `tools/` only make files that
  are then built in (the logo, the voice) and are not needed to build.

### The voice

The words of the lessons are in `lessons.rs`. `tools/make_voice.py` has them spoken by Kokoro, a
speech program that runs on the PC (no service, no account; Apache-2.0 licence), in the voice
`af_heart`: the voice of the RAMS prototype video, which the owner chose. The result is kept
at four bits a sample in `assets/voice` and built into the program, so a user's PC needs no
speech program. The films take the same recordings unpacked. The tool speaks only the steps
whose words are new or changed, so adding a lesson takes a minute or two.

The speech program reads *Kislap* as an English word. The tool gives it its Tagalog sounds
instead, /kɪsˈlap/, with the weight on the second half. A speech recogniser set to Tagalog
hears "Kislap" in the result; `docs/voice/kislap-tagalog.wav` and
`docs/voice/kislap-english.wav` are the word both ways.

### Ears

Whoever works on this may not be able to hear. Two tools stand in:
`cargo run --release -p kislap-app --example listen -- FILE.wav SECONDS` records what the PC
is really sending to its speakers, so a test can tell silence from sound; and
`tools/check_voice.py` writes down every recording with a speech recogniser and compares it
with the words it should say.

## Tests

```
powershell -ExecutionPolicy Bypass -File tools\check.ps1          everything, about 75 minutes
powershell -ExecutionPolicy Bypass -File tools\check.ps1 -Quick   what needs no window

cargo test --release --workspace                                  606 tests, nine minutes
cargo test --release -p kislap-app --features club-test --test e2e -- --ignored
                                                                  30 tests, each in a window off the edge of the screen
python tools\tests_ledger.py                                      writes docs\TESTS.md: every test there is
python tools\byhand_ledger.py                                     writes docs\CALCULATIONS.md: every sum, by hand and measured
python tools\browser_check.py                                     a real browser on the page of a board
node tools\club\check.js                                          the script of the club's sheet, without Google
```

`tools\check.ps1` is the regular check: it runs every unit test, looks at every page as
somebody who is not signed in to the Arcade Club, looks at every step of every lesson (each
by itself, then all of them in a row), presses everything there is to press, opens sixty
files with nonsense in them of every circuit that comes with Kislap, works the application
with the mouse, opens the page of a board in a real browser, tries the script of the
club's sheet, compiles the Kislap that is handed out and allows no warning, sees that
this one is nobody's until somebody signs in and builds a circuit in it that works, holds
the sums of the textbook against the bench (529 of them, in 324 circuits, each worked by
hand in the test and measured), holds what every circuit says of itself against the laws
that no circuit can break (the books of the solver), runs the unit tests of the solver and
of the chips once more as a debug build, counts what clippy remarks on, holds what is
written about Kislap against Kislap (the version in every place that says it, every link
and picture), holds every recording of the voice against the words and the figures of its
step, holds the crates Kislap is built from against the list of known holes, reads
everything that is written for a long dash, and at the end asks cargo which tests there are
and looks for each of them in what was printed: a test that was not run fails the check.
Run it before a change is kept, and always before a version is packed.
`.github/workflows/check.yml` runs the build, the unit tests and the lessons on GitHub at
every push. Among the unit tests, since 0.1.11: every circuit run for a good while, files
with nonsense in them opened, and the thread of a circuit broken on purpose.

`docs/TESTS.md` lists every test, says which step runs it and what a test of the look holds
against a screen, and has a section **What no test checks**. `docs/LEARNED.md` is the other
half: the faults that were in Kislap while every test passed, how each was found, and the
rule taken from it.

In the tests everybody is a member of the club, so that they try everything there is. The
tests that work the application from outside are built with the feature `club-test`: a Kislap
that is signed in by `--member`, and that asks a list of the test's own. The Kislap that is
handed out is built without it and takes neither; `kislap --version` tells the two apart, and
the scripts that pack will not pack the one for the tests.

The engine is checked against circuits with a closed-form answer. The library is checked
against datasheet ranges, every practice problem against its worked answer, the radio
arithmetic against textbook examples (Pozar's matching example, the quarter-wave line, Friis),
and every recording of the voice is checked to belong to a step and to be playable. Every
worked lesson is checked against the simulator: the number its last line arrives at is what
its circuit does. Every part that can be placed and every practice problem is checked to have
a lesson. The end-to-end tests build a circuit with mouse and keyboard, throw switches in the
schematic and in 3D, burn an LED, save and reopen, answer the question about unsaved work,
solve and fail a practice problem, match an antenna and drag a dot on the Smith chart, match
one by hand with two parts and look at it in 3D, switch an LED with a light sensor and make
its resistor a chip, open the Watch page, leave it by the top bar and start a lesson from
it, and let four lessons play to their end and check what they built or where they left the
student. All the lessons there were then, eighty-three, were also played through to their end by a script.

The same scripts take pictures; `crates/kislap-app/src/script.rs` lists the commands:

```
kislap --example blinker --view 3d --screenshot picture.png --after 4
kislap --radio lora --windowed
kislap --tour first --windowed
kislap --tour solve-diode-series --slow --script FILE     a lesson at the pace a person sees it
kislap --script tests\e2e\interact.script --example led
```

## Handing it out

```
powershell -ExecutionPolicy Bypass -File store\update.ps1         everything for the Microsoft Store, into store\upload
cargo build --profile ship -p kislap-app --target-dir target-next  the Kislap that is handed out, by itself
python tools\make_msix.py --program target-next\ship\kislap.exe   its package for the Store, by itself
powershell -ExecutionPolicy Bypass -File tools\make_setup.ps1     dist\setup\Kislap-Setup.exe
powershell -ExecutionPolicy Bypass -File tools\make_site.ps1      fills site\ for Netlify
```

What is handed out is built with the profile `ship`: the whole program as one piece, which
takes the compiler some minutes longer and makes it faster by what `docs/NEXT.md` (0.1.11)
says. The tests are built with the profile `release`, in pieces, so that a change is quick
to try. The scripts that pack ask the program for its version (`kislap --version`) and take
`-Program` or `--program` for a build that is somewhere else.

**The Microsoft Store** signs what it is sent, so nothing is bought and Windows does not
warn whoever installs it. The folder `store` is the whole of it: `store/README.md` is how
an update is sent, step by step; `store/update.cmd` makes the package and a page with the
steps and a button to copy each text; `store/LISTING.md` has the words of the listing, and
what to write to those who certify it. The Store takes no version that begins with 0, so
the package of Kislap 0.1.20 is 1.1.20.0.

The installer (Inno Setup 6: `winget install -e --id JRSoftware.InnoSetup --scope user`) puts
Kislap in the user's own Programs folder, in the Start menu and, if wanted, on the desktop,
makes `.kislap` files open with it, and adds an entry to "Installed apps" that removes it
again; no administrator is needed. The program is one file and also runs from where it is. It is not signed, so Windows
warns about it the first time; the note says what to click, and `docs/PLAN.md` (phase 9)
says what signing would take. The Kislap of the Store is the way without that warning.

`site\index.html` is a one-page website in the look of the application: the film that shows
it, what it does with a picture of each thing, the lessons, the download with its size and its
SHA-256, and questions answered. Its pictures are the application photographing itself
(`tools\make_site_pictures.py`); `tools\make_site.ps1` adds the fonts and the download.
Deploy the `site` folder to Netlify:

```
npx --yes netlify-cli deploy --prod --dir site --site a145632d-6b7e-4eef-a238-736091f1cb3b
```

## Limits to know about

- Nothing here was measured on a real bench. Kislap is held against sums by hand, against
  the laws of a circuit and against itself; `docs/CALCULATIONS.md` lists what a meter
  should read in 345 small circuits, and `docs/BENCH.md` is a sheet of fourteen of them to
  fill in, for whoever has the parts and a meter.
- No noise analysis and no Monte Carlo run. With "parts as they are bought" each part
  takes one value within its tolerance: one draw, not a statistic.
- Models are simple where simple is enough for teaching. The antennas and cables of the radio
  bench are typical values, not measurements: a real board is measured and then matched.
- A value drifts with heat only where "Parts drift as they warm" is switched on for the
  circuit, and then for resistors, capacitors, diodes, zeners, transistors, MOSFETs and
  copper, by one figure for each kind (`docs/RESEARCH.md`, 16), and for op-amps, regulators
  and the 555, by the figures of their sheets (`docs/RESEARCH.md`, 23). The chip of a board
  and the modules of the club do not drift.
- A battery runs down only if it is one of the cells of the club (the battery of the first
  Kislap is a steady voltage, for sums). An alkaline cell rests, feels the cold and loses
  a little on the shelf, and is a tenth to a sixth short of its handbook at one ampere; the
  other kinds do not rest or feel the cold, a lithium-ion cell loses nothing on the shelf,
  and no cell wears from being charged (`docs/RESEARCH.md`, 20).
- The air between two radios follows the ground between them and the curve of the earth,
  over smooth ground of one kind: no hill, no house, no wood and no rain is in it
  (`docs/RESEARCH.md`, 17). A bus that a sketch makes pin by pin is understood on an
  Arduino and on a board of the ESP32 family, not on a PIC, and the oscilloscope shows what
  the sketch drives on the wires, not what a part answers on them.
- The 3D board follows the schematic's positions. It is not a PCB layout and not a breadboard.
- Wires stretch when a part is moved; they are not rerouted.
- The radio bench is remembered from one run to the next, but is not part of a circuit file.
- The radio bench in 3D is a picture to learn from, not a field simulation: the patterns are
  the textbook ones for each kind of antenna, and nothing is to scale.
- Surface-mount is offered for two-legged parts only (resistor, capacitor, coil, diode,
  zener, LED). Transistors and chips keep the case their part number has.
- Not exercised by the tests: the Open, Save and folder dialogs (a script cannot click a
  system dialog), holding a push button, mirroring, panning. Animations were looked at as
  still pictures taken a fraction of a second apart, not as motion. The voice was written
  down by a recogniser and compared with the words; how pleasant it is, and whether the pace
  is right, is for a listener to say.

## Credit

Kislap was created by **Jan Clyde Talosig**, an electronics engineering student of Cagayan
State University and a member of JIECEP - CSU, in 2026. He made it for the students of the
chapter who come after him, so that they can build and try circuits without spending
anything.

The application says so itself: in the opening, on an empty canvas, in the file's properties,
and in the About window (click the name in the top bar), where his name is keyed in from a
tape of Morse code and a button and a square code lead to his Facebook page. All of them take
the name from `authors` in `Cargo.toml`.

![The About window](docs/pictures/about.png)

## Licences

**Kislap is free and may not be sold.** Its code, drawings, lessons and words are under the
PolyForm Noncommercial License 1.0.0 (`LICENSE`), which the owner chose on 7 December 2026
with the words "they should not sell Kislap at all cost. It is free." Anyone may use
Kislap, read how it is made, change it and hand it on, for any purpose that earns no money.
Schools, universities and other public bodies may use it however they are funded. Selling
it, a changed copy of it or a program built on it is not allowed, and neither is any other
use that earns money; whoever needs that asks Jan Clyde Talosig. What a person designs with
Kislap is their own. The line that begins `Required Notice:` in `LICENSE` goes with every
copy, so his name stays on it.

This is "free, with the source open to all", not open source in the sense of the Open
Source Initiative: a licence of that kind has to allow selling.

What others made keeps its own licence. `tools/make_notices.py` writes all of it down
in one file, each crate that is in the program with the text of its licence, and the package
of the Store carries that file beside `LICENSE`:

- Plus Jakarta Sans and JetBrains Mono are under the SIL Open Font License
  (`assets/fonts/PlusJakartaSans-OFL.txt`, `assets/fonts/JetBrainsMono-OFL.txt`).
- The voice was made with Kokoro (Apache-2.0); the speech program is not part of the
  program, only what it said.
- The Rust crates Kislap is built on (`Cargo.lock` names them) are under MIT, Apache-2.0,
  Zlib, BSD, ISC, Boost and Unicode licences, all of which allow this. None is under a GPL.
- The programs built in for the Arduino boards (`assets/firmware`) are Kislap's own
  sketches, compiled with the Arduino core for AVR (LGPL 2.1); where there is a display,
  with Adafruit's GFX and SSD1306 libraries (BSD); where a servo turns or a motor steps,
  with Arduino's Servo library and its Stepper library 1.1.3 (LGPL 2.1), which
  `tools/make_firmware.py` fetches from Arduino's own repository as it is and changes
  nothing of; where a radio is spoken to, with NRFLite 3.1.2 by Dave Parson and LoRa
  0.8.0 by Sandeep Mistry (both MIT), fetched the same way. `assets/firmware/isp/isp.ino` is
  ArduinoISP by Randall Bohn (BSD). The sketches for the ESP32 boards are compiled against
  Kislap's own core (`assets/esp/core`), with the C library of Espressif's compiler.
- The libraries for the ESP32 boards that come with Kislap (`assets/esp/libraries`) are
  other people's, unchanged, each with its licence beside it: PubSubClient 2.8 by Nick
  O'Leary (MIT); Adafruit GFX 1.12.4 and Adafruit SSD1306 2.5.16 (BSD) and Adafruit BusIO
  1.17.4 (MIT), by Adafruit Industries; LoRa 0.8.0 by Sandeep Mistry and NRFLite 3.1.2 by
  Dave Parson (MIT); WebSockets 2.7.2 by Markus Sattler (LGPL 2.1). The sketch that uses
  the last one (`assets/esp/sketches/esp-socket`) is in the program as the compiler made
  it, with that library in it: its source and the library's are both here, so anyone can
  change either and build it again.
- The library most sketches for the nRF24L01+ are written with, RF24, is under the GPL 2,
  and is not here: Kislap carries nothing under a GPL. A sketch that uses it, compiled
  with the Arduino IDE, runs on Kislap's radio as it is (it was tried on the bench).
- `docs/FOOTPRINTS.md` is a rewriting of footprints of KiCad's libraries (© the KiCad
  Library Team and its contributors, CC BY-SA 4.0 with the exception for designs), and
  stays under that licence.
- Nothing is taken from the libraries of KiCad, LTspice or Multisim, and no problem is
  copied from a textbook.
