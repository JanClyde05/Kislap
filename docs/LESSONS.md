# Lessons: what there is, how one is made, and the way to five hundred

Written on 8 December 2026, with Kislap 0.1.6, and counted again on 9 December 2026, with
Kislap 0.1.9. The numbers in this file are counted from the source by the tests: when a
lesson is added, change them here in the same commit.

## What there is

| | how many | where |
|---|---|---|
| Lessons to watch | **153**, in 1373 spoken steps, on 12 shelves | `crates/kislap-app/src/lessons.rs` |
| Practice problems | **43**, each with a worked lesson of its own (they are among the 153) | `crates/kislap-app/src/practice.rs` |
| Applications | **25** real things to design, in 137 stages | `crates/kislap-app/src/apply.rs` |
| Exercises of the radio bench | 7 | `crates/kislap-app/src/radio.rs` |
| Circuits that run | 55 (25 for everybody, 30 for the Arcade Club) | `crates/kislap-app/src/examples.rs` |

The owner asked for five hundred lessons. There are 153. This file says honestly how far
that is, and gives the list of the 388 that would make it 541, chapter by chapter of
the three books, so that whoever writes the next one knows which.

The shelves of the Watch page:

| shelf | lessons |
|---|---|
| Start here | 6 |
| The basics, with pictures | 8 |
| Parts: which one, and how to use it | 30 |
| Build a module, step by step | 5 |
| Boards and chips: programs that run | 17 |
| The oscilloscope and the meters | 3 |
| Radio, from nothing | 7 |
| Radio by hand: SWR, impedance, matching | 9 |
| Antennas, one by one | 7 |
| Communications: how a message gets through | 10 |
| Design it: from a need to a circuit | 8 |
| Practice problems, worked through | 43 |

## The four kinds of lesson, and what each is held to

Nothing here is taken on trust. A lesson that is added is checked by the same tests as the
ones that are there, and the check fails until it holds.

1. **A lesson at the board** (`draw(...)` steps): a drawing in stages, and what is said to
   each. Most drawings are made of data and need no code: a sheet of working
   (`Figure::Working`), a formula with its pieces pointed at (`Figure::Formula`), kinds side
   by side (`Figure::Kinds`), a table (`Figure::Table`). A drawing of its own is a function
   in `figures.rs` (the radar is the newest: `fn radar`).
2. **A lesson in the application** (`step(...)` steps): the application works itself, with
   the commands of `script.rs`, and a light goes to what is spoken of.
3. **A worked problem** (`work(...)` steps): the circuit of a practice problem with other
   numbers, solved a line at a time on a sheet beside it, then switched on.
4. **A design lesson** (the shelf "Design it"): a need, the idea, every sum, the parts
   that are sold, the check, and at the end the circuit measured. It is 1 and 2 together.

What the tests hold every lesson to:

- every step is 20 to 235 letters, so that it fits the bar in three lines (`tour.rs`);
- every command of every step is one the script reader knows, and every light names a
  place there is (`tour.rs`);
- every sum written on a sheet or in a formula is worked again by the machine and comes
  out as written (`sums.rs`);
- every step is played without a window and read: nothing cut off, nothing over anything
  else, the light where it is meant, and the same again with all the lessons in a row
  (`looks.rs`);
- every step has a recording of exactly its words (`voice.rs`);
- every lesson begins with a circuit that is open to everybody (`edition.rs`): all the
  lessons can be watched without the Arcade Club.

And a worked problem, besides:

- the answer by hand of the problem is what its circuit does in the simulator, within the
  tolerance of the problem;
- the last line of the sheet of its worked lesson is what the twin circuit does, with the
  numbers of that lesson;
- a problem in which the circuit is changed is solved by the resistor its solution names.

## How to add one

A practice problem with its worked lesson (about an hour, most of it the words):

1. In `practice.rs`: the circuit (a small function that places parts and wires on the
   grid, as the ones there do), and an entry in `PROBLEMS` with the task, the hint and the
   solution, a line to each step, the last line ending in the answer.
2. Run `cargo test --release -p kislap-app --bin kislap practice -- --nocapture`. It prints,
   for every problem, the answer by hand and what the circuit gives. A circuit that is
   wired wrongly is named, with the leg that hangs loose.
3. In `lessons.rs`: a sheet (`const WORK_...`) and a `Tour` that starts
   `Start::Like("the-problem", "BT1=9; R1=470")` with other numbers than the problem has,
   and ends by opening the problem (`practice the-problem`).
4. Run the same test again. The worked lesson is tried in the simulator too. A hand
   method that does not hold for the numbers you chose is found here: a transistor that
   the sum takes to be amplifying and the circuit shows saturated, for one.
5. Speak it: `PYTHON tools\make_voice.py` (see the top of that file). Only the steps that
   are new are spoken, about half a minute each.
6. `python tools\tests_ledger.py`, and `tools\check.ps1`.

A lesson at the board is step 3, 5 and 6 with `draw(...)` steps. An application is an
entry in `APPLICATIONS` of `apply.rs`: its stages, each with its idea, its method, its sums
and the sections of the books it rests on, by their numbers in
`docs/books/07-book-topics.md`. A section that is not in that list fails the check.

## The way to five hundred

By chapter of the three books: what there is, what is still to be written, and what the
program needs before it can be. "Problems to write" each come with a worked lesson, so
they count twice towards what there is to learn from and once towards the lessons.

### Boylestad and Nashelsky, *Electronic Devices and Circuit Theory* (Electronics Engineering)

| chapter | there is now | lessons to write | problems to write | needs first |
|---|---|---|---|---|
| 1 Semiconductor Diodes | diode, d-kinds, zener, led-uses; 5 problems | 4: reading a diode's curve and its load line; the three resistances of a diode; a diode's datasheet; testing a diode with a meter | 2 |  |
| 2 Diode Applications | d-uses, design-supply; 4 problems | 6: clippers, in series and in parallel; clampers; voltage multipliers; the centre tap against the bridge; gates from diodes; the range a zener regulator holds over | 6 | clippers and clampers need a problem that asks for a peak |
| 3 Bipolar Junction Transistors | transistor, q-kinds | 5: common base; common emitter; common collector; the limits of operation; which leg is which, and testing one | 2 |  |
| 4 DC Biasing: BJTs | q-switch, q-amp; 9 problems | 7: the load line and the working point; common-base bias; designing a bias; current mirrors; PNP circuits; what keeps a bias steady; finding the fault in a bias | 8 | a PNP problem needs its layout drawn |
| 5 BJT AC Analysis | q-amp | 13: the r-e model; gain with fixed bias; gain with a divider; the unbypassed emitter; the emitter follower for signals; common base for signals; collector feedback for signals; what a load and a source do to gain; an amplifier as two ports; stages in a row; the Darlington pair; the feedback pair; the hybrid model | 10 | a problem that asks for a gain: the generator in, the scope out |
| 6 Field-Effect Transistors | fet-kinds; 3 problems | 4: the JFET and Shockley's equation; the depletion MOSFET; the enhancement MOSFET; CMOS | 3 | the JFET is a part of the club |
| 7 FET Biasing | nothing yet | 5: fixed bias; self bias; divider bias; biasing an enhancement MOSFET; a FET as a resistor that a voltage sets | 5 |  |
| 8 FET Amplifiers | nothing yet | 5: transconductance; the common-source amplifier; the source follower; the common gate; an amplifier from a MOSFET | 4 | a problem that asks for a gain |
| 9 Frequency Response | db | 6: the low corner of an amplifier; the Miller effect; the high corner; several stages; testing with a square wave; reading a Bode plot | 4 | a sweep of frequency, drawn |
| 10 Operational Amplifiers | opamp, opamp-kinds, design-amp; 6 problems | 3: the differential pair; offsets; common mode, and how much of it is rejected | 3 |  |
| 11 Op-Amp Applications | opamp-circuits; in the 6 above | 5: sources that a voltage sets; the instrumentation amplifier; an active low-pass; an active high-pass; an active band-pass | 4 |  |
| 12 Power Amplifiers | heat | 6: class A; class A with a transformer; class B and the push-pull pair; distortion; class C and class D; a heat sink, worked out | 4 | a problem that asks for a power into a load |
| 13 Linear-Digital ICs | (circuits: threshold, timer) | 7: the comparator; from numbers to volts and back; the 555 as a clock; the 555 as a one-shot; an oscillator that a voltage sets; the phase-locked loop; joining logic to the world | 4 | lessons for the parts of the club |
| 14 Feedback and Oscillators | tone, design-flasher | 7: what feedback does; the four ways of feeding back; the phase-shift oscillator; the Wien bridge; Colpitts and Hartley; the crystal oscillator; the unijunction oscillator | 3 |  |
| 15 Power Supplies | supply-kinds, design-supply | 6: ripple, as a number; an RC filter after the capacitor; a regulator from a transistor in series; a regulator in shunt; the three-legged regulator; an adjustable regulator | 5 | lessons for the parts of the club |
| 16 Other Two-Terminal Devices | sensors, ir-how, display-kinds, thermometer | 5: the varactor; solar cells; photodiodes; tunnel diodes; the Schottky diode, by itself |  |  |
| 17 pnpn and Other Devices | (circuit: dimmer) | 6: the thyristor; the DIAC and the TRIAC; the unijunction transistor; the phototransistor and the opto-isolator; the programmable unijunction; dimming a lamp, by the numbers | 2 | lessons for the parts of the club |

100 lessons and 69 problems to write.

### Frenzel and Tomasi (Electronic Systems and Technologies)

| chapter | there is now | lessons to write | problems to write | needs first |
|---|---|---|---|---|
| Spectrum, bandwidth, decibels, noise (F 1, 2-1, 9-5; T 1) | spectrum, db, noise | 3: the noise figure of stages in a row; how much a channel can carry; noise as a temperature | 4 | a problem checked by a formula, without a circuit |
| Tuned circuits and filters (F 2-2, 2-3) | design-filter; rlc | 5: resonance in series; resonance in parallel; Q and bandwidth; the four kinds of filter; crystal, ceramic and SAW filters | 5 | a problem that asks for a frequency |
| Signals and mixing (F 2-4; T 2) | nothing yet | 3: a square wave as a sum of sines; time and frequency, two views of one signal; mixing: the sum and the difference | 2 |  |
| Oscillators, loops, synthesizers (T 3) | crystal-kinds | 4: LC oscillators; the phase-locked loop, in a radio; capture and lock; the frequency synthesizer | 2 |  |
| Amplitude modulation (F 3, 4; T 4, 5) | am, superhet, ex-radio | 7: how deep: the modulation index; power in the carrier and the sidebands; modulators, low level and high; the diode detector; double sideband without the carrier; automatic gain; what makes a receiver good | 6 | a problem checked by a formula |
| Single sideband (F 4-5; T 6) | nothing yet | 3: why one sideband is enough; the filter method and the phasing method; receiving single sideband | 2 |  |
| Frequency and phase modulation (F 5, 6; T 7, 8) | fm | 7: deviation and the modulation index; sidebands, and Carson's rule; pre-emphasis; modulators for FM; discriminators; FM in stereo; capture, and the threshold | 5 | a problem checked by a formula |
| Digital techniques (F 7, 11; T 9, 10) | digital, lora-chirp, pwm-adc | 12: sampling, and Nyquist's rule; PCM: steps, and companding; delta modulation; line codes; BPSK and QPSK; QAM and the constellation; bits and bauds; parity, CRC and Hamming; spread spectrum: hopping; spread spectrum: direct sequence; the eye pattern; bit errors against noise | 8 | a problem checked by a formula |
| Multiplexing (F 10; T 11) | nothing yet | 3: sharing by frequency; sharing by time; the T carriers | 2 |  |
| Transmitters and receivers (F 8, 9) | superhet, lmatch | 4: a transmitter, block by block; class C, and its tank; the image, and how to keep it out; squelch | 2 |  |
| Transmission lines (F 13; T 12) | line, swr, gamma, returnloss, smith, smithhand, lmatch, handbench | 5: the impedance of a line from its shape; how fast a wave runs in a cable; the quarter-wave transformer; stubs; finding a fault with a pulse | 6 | the radio bench as the answer key |
| Propagation (F 14-3; T 14) | propagation, linkbudget, reach | 4: ground wave, sky wave, space wave; the layers of the ionosphere; skip, and the highest usable frequency; fading, and the margin for it | 4 | a problem checked by a formula |
| Antennas (F 14; T 15) | antenna-basics, dipole, monopole, yagi, pcb-antenna, board-antenna, pattern, design-radar | 7: arrays: broadside and end-fire; the loop; the helix; the log-periodic; the dish; the horn; captured power, and the area of an antenna | 6 | more antennas on the radio bench |
| Microwaves (F 16; T 24) | design-radar | 8: waveguides: the cutoff and the modes; cavities; the klystron, the magnetron and the travelling-wave tube; Gunn, IMPATT and PIN diodes; a microwave link and its system gain; diversity; the radar equation; Doppler, and moving targets | 5 | a problem checked by a formula |
| Satellites (F 17; T 25, 26) | nothing yet | 6: orbits; where to point the dish; the uplink and the downlink; EIRP, G over T and C over N; sharing a satellite; how GPS finds you | 4 | a problem checked by a formula |
| Optical fibre (F 19; T 13) | nothing yet | 5: how light stays in a fibre; the kinds of fibre; loss and dispersion; sources and detectors; the power budget of a fibre link | 4 | a problem checked by a formula |
| Telephone, cells, data, networks (F 12, 15, 18, 20, 21; T 16 to 23) | the ESP32 circuits | 14: the telephone and its two wires; the telephone network; cells, and using a frequency again; handing a call over; generations of mobile phones; serial links; modems; the layers of a network; protocols, and asking again; Ethernet; the internet; Wi-Fi; Bluetooth and ZigBee; RFID and NFC |  |  |
| Tests and measurements (F 22) | scope, scope-measure, meters | 4: the spectrum analyser; the signal generator; measuring power and SWR; the frequency counter |  |  |

104 lessons and 67 problems to write.

### Kislap's own: boards, the parts of the club, modules

| chapter | there is now | lessons to write | problems to write | needs first |
|---|---|---|---|---|
| The ESP32 family (11 circuits of the club) | nothing yet | 12: what an ESP32 is; a first sketch; its two buttons; a page it serves; a live page: WebSockets; boards on one Wi-Fi; board to board: ESP-NOW; the hour from the network; a display on two pins; two boards and a broker: MQTT; a motion sensor; a sine from pulses |  | spoken lessons for the club's circuits |
| The parts of 0.1.5 (regulators, timers, relays, comparators, bridges, transformers, fuses, JFETs, thyristors) | nothing yet | 12: the three-legged regulator; the 555; the relay and its diode; the comparator; the bridge rectifier; the transformer; the fuse; the JFET; the thyristor and the TRIAC; a supply from the wall, part by part; a lamp dimmer, part by part; a comparator that decides, part by part |  | spoken lessons for the club's circuits |
| More modules to build | night-light, thermometer, ir-module, tone | 10: a touch switch; a water-level alarm; a battery tester; a continuity tester; a clap switch; a simple intercom; a fan that follows the heat; a line-following sensor; a servo tester; a tone decoder |  |  |
| What moves (motors, drivers and servos of 0.1.8 and 0.1.9; steppers and brushless motors to come) | h-bridge, servo | 8: a motor and the figures it is sold with; a motor on pulses, and the diode beside it; a robot's two motors, part by part; a knob and a servo, part by part; the stepper motor; the brushless motor and its controller; a supply for motors, and why a board resets; relay and MOSFET modules |  | spoken lessons for the club's circuits; the stepper and the brushless motor themselves |
| A wire by its name, and radios on a bus (0.1.15) | spectrum, linkbudget, propagation, noise, digital, lora-chirp, monopole (what they are made of) | 6: a wire by its name; four wires to a chip; the nRF24L01+: a packet and its answer; a knob here and a light there, part by part; LoRa on a bus: from its registers to a line of text; a reading from far away, part by part |  | spoken lessons for the club's circuits |

48 lessons to write.

### The sum

| | lessons |
|---|---|
| There are now | 153 |
| To write, at the board and in the application | 252 |
| To write, as worked problems | 136 |
| **Then** | **541** |

## What the program needs first

Four things stand between this list and its lessons. Each is one piece of work on the
program, after which many lessons become a matter of writing.

1. **A problem that is checked by a formula.** The communications subjects are sums
   without a circuit: a modulation index, a link budget, a noise figure. A problem of that
   kind holds its formula as a function, and its worked lesson is checked against the
   same function with other numbers. About 40 of the problems above wait for it.
2. **A problem that asks for a gain, a peak or a frequency.** Today a problem asks for a
   steady voltage, current or power. Amplifiers, clippers and filters need what the scope
   measures: the generator in, the size of the wave out.
3. **Spoken lessons for the parts and circuits of the Arcade Club.** A lesson must begin
   with a circuit that is open to everybody, so the regulator, the 555, the relay and the
   ESP32 have circuits and no lessons. Either such a lesson is shown with a lock, as the
   circuits are, or it begins on an empty canvas and builds its circuit.
4. **More on the radio bench.** A dish, a horn and a slotted waveguide, so that the radar
   and the microwave lessons end on the bench and not at a Yagi.

## What a lesson costs

From the 37 lessons written for 0.1.6: a worked problem is about seven steps and 80 words
of working; a design lesson about nine steps. Speaking a step takes the computer half a
minute. The words are what takes the time, and the check is what makes them safe to write
fast: of those 37 lessons, the tests refused one worked example (a transistor that was
saturated, which the sum had not noticed), one step that was too long for the bar, and no
sum, because the sums were worked by the machine before they were written down.
