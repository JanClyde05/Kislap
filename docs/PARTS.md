# The parts of Kislap: what there is, what is missing, and the order they come in

Written on 2026-12-07 for version 0.1.1, at the owner's word: "the app still lacks a lot of
electronics components... all the components should have pickable variation... all the
available modules for Arduino... all of the ESP32 family... all the KiCad components... make
a list of all the components needed, so we won't lose track." This is that list. It is the
ledger for the work: a line is ticked when the thing is in the application **and tried by a
test**; what was found is written under it. `docs/NEXT.md` says which stage is being worked
on now.

Marks: `[x]` in the application · `[ ]` to do · the stage it belongs to stands after it
(`S1` to `S7`, below). A part number without a mark in a table is planned for the stage of
its section.

## What is in, stage by stage

**S1, in the build of 2026-12-07 (`target-next`), tried by 112 unit tests and the 21 scripts:**
- **The choice of kinds is in sight.** Every part that comes in kinds has a card at the head
  of its panel, "Which one": the kind it is, what sets it apart, and all the others to choose
  from (`variety.rs`, `kinds_picker` in `inspector.rs`). It is there before the part is put
  down too. Its tile on the left carries the number of its kinds. Search finds a kind by
  its name ("tantalum", "metal film", "bead") as it finds a part by its number. A script and
  a lesson choose a kind with `set C1=Tantalum`, `set R1=Metal film`, `set U1=LM358`.
- **Resistors**: carbon film, metal film, metal oxide, wirewound (a cement block), shunt;
  each with its tolerance, what it does as it warms, the powers it is sold in, its body.
- **Capacitors**: ideal, C0G, X7R, X5R, Y5V, polyester film, polypropylene film, aluminium
  electrolytic, tantalum, polymer, supercapacitor, silver mica (`kinds.rs`). A kind sets
  the resistance in series with the capacitor (a node of its own in the solver), what
  leaks through it, its tolerance, the voltages it is sold for, whether it has a plus, and
  how it ends: a tantalum reversed by half a volt or a tenth over its voltage becomes a
  short. New tiles: Tantalum, Film cap, Supercap.
- **Coils**: ideal, air core, axial choke, drum, toroid, shielded power, chip, and the
  **ferrite bead** (told by its ohms at 100 MHz: a resistor beside a small coil), each with
  the wire resistance such a part has and the current at which it saturates (shown; the
  fall of inductance above it is not simulated yet).
- **Parts as they are bought**: a switch for the whole circuit in the panel (nothing
  selected). On, every resistor and capacitor is off by something within its tolerance,
  the same piece always by the same amount. Off by default.
- **Part numbers**: 25 more diodes (36 now), 38 more transistors (55), 22 more MOSFETs (32),
  19 more op-amps (29), five more LED colours (ten, infrared and ultraviolet among them),
  nine more crystal frequencies.
- **In 3D** each kind has its own body: tan, blue and grey-green resistors and the cement
  block; ceramic discs in three colours, green and blue film boxes, the mica box, the can,
  the bare polymer can, the yellow tantalum drop, the fat supercapacitor; the drum, the
  green axial choke, the toroid, the shielded block, the air coil, the bead, the chip.
- Found on the way and put right: parts lying about unwired were islands that only the
  solver's smallest conductance held, and a large capacitor among them stopped the
  simulation ("no unique solution"). Every island now has a point of its own to be
  reckoned from (`netlist.rs`).
- Not in S1 after all, moved to S2: the zero-ohm link, the trimmer and slide
  potentiometers, crystal cases, Darlingtons (two transistors in one), RGB and WS2812B.

**S2, the first part, in the build of 2026-12-07 (`target-next`), tried by 130 unit tests of
the application, 46 of the engine, the 22 scripts, and the audit of every lesson (1100
steps, none wrong):**
- **A new way for a part to be in: a unit** (`units.rs`). One line of a catalogue for each
  part number; what it is to the solver is put together from the devices there are (a
  bridge is four diodes, a transformer a coupling with the current that magnetises its core
  and the resistance of its wire, a JFET a transistor with a gate that is a junction); what
  has a memory or a moving part is looked after beside the solver, after every step of it
  (`unitlive.rs`): the latch of a 555, the armature of a relay, a thyristor that stays on, a
  filament that warms. Where the moment matters, the unit says when it expects to act and
  the solver stops exactly there: a 555 is within two hundredths of its formula from 7 Hz to
  48 kHz. **119 part numbers in 14 families.**
- **Two new devices in the engine** (`kislap-sim`): a **regulator** (holds a voltage above
  its reference leg, with its headroom, its limit, the current it takes for itself, an
  enable leg, and a negative kind) and the **coupling** of two windings. And one made
  sound: a phototransistor given more light than its resistor lets through no longer sends
  the solver back and forth for ever.
- **Regulators**, 34: 7805 to 7824, 78L05, 78L12, 78M05, LM2940, LM1084, LD1117V33, LF33CV,
  AMS1117 (1.8, 3.3, 5.0, ADJ), HT7333, HT7550, MCP1700, XC6206, 7905, 7912, LM317T, LM317L,
  LM338T, LM337T; with an enable leg AP2112K (3.3 and 1.8), RT9013-33, ME6211C33, LP2985,
  MIC5219. Each holds its voltage, falls out of regulation without headroom, limits, and
  **shuts itself down when it is too hot and starts again when it has cooled**; too much at
  its input ends it. Its panel says which of these it is doing and what to change.
- **The 555**: NE555, LM555, TLC555, LMC555, ICM7555. Drawn as schematics draw it (what
  times it on the left, numbered by its legs), a real DIP-8 on the board. Its panel works
  out the frequency or the pulse from the resistors and the capacitor that are wired to it.
- **Comparators**: LM393, LM339, LM2903, LMV393, LM311 (open collector: they need their
  resistor, and the panel says so when it is missing), TLV3501, MCP6541 (drive both ways).
- **Bridge rectifiers**: W10M, 2W10, DB107, MB6S, KBP307, KBL410, GBU808, KBPC3510.
- **Relays**: SRD-05/12/24VDC-SL-C, HK4100F. The coil is a coil: switched off without a
  diode it kicks, and **the transistor that switched it burns out** with the reason given
  (`spans` in `live.rs`: a transistor ends when more is put across it than it stands).
- **Transformers** for the mains: 6, 9, 12, 15, 24 V and 6-0-6 to 15-0-15 V, with the sag of
  each from no load to full load; and the **mains** itself as a source, 220 V at 60 Hz.
- **JFETs** (2N5457/8/9, J201, 2N3819, MPF102, BF245B, J310, 2N5460, J175), **Darlingtons**
  (TIP120, TIP122, BD679, BC517, MPSA13, TIP125, TIP127), **SCRs** (2N5061, BT169D, C106D,
  BT151, TYN612), **TRIACs** (MAC97A6, BT136, BT138, BTA16), the **DIAC** (DB3, DB4),
  **optocouplers** (PC817, 4N25, 4N35, TLP281), **lamps** (2.5 V to 220 V, with the rush of
  a cold filament) and **fuses** (fast and slow, 100 mA to 10 A; they blow).
- **Sources come in kinds too**: a 9 V battery, AA and AAA cells, NiMH, a coin cell (15 Ω
  inside it), Li-ion, LiPo, lead-acid, USB, a bench supply: fifteen, each with what it has
  inside (`variety.rs`). That they run down is not simulated.
- Six circuits to open: a steady 5 V (and what it costs in heat), a supply from the wall,
  a 555 that blinks, a relay and its diode, a comparator that decides, a lamp dimmer.
- Still to do in S2: the lessons of these parts, written and spoken (each has the lessons
  there are about what it is made of, for now); references (TL431); the NE556; RGB and
  two-colour LEDs, the 7-segment display; switches that change over; speaker and
  microphone; reed, latching and solid-state relays; audio and pulse transformers; the
  optocouplers with a logic or a TRIAC output; TVS, varistor, resettable fuse; connectors.

**E2 of the ESP32, in the build of 2026-12-07 (`target-next`), tried by 254 tests:** Wi-Fi.
A board joins the Wi-Fi of the place or makes a network of its own, serves web pages and
asks for them, sends and hears packets and frames of ESP-NOW, asks the hour, and keeps
things through a restart (`WiFi`, `WiFiClient`, `WiFiServer`, `WiFiUDP`, `HTTPClient`,
`WebServer`, `esp_now.h`, `configTime`, `Preferences`, `EEPROM`, `ESPmDNS`). The boards of
one circuit reach each other; the page of a board opens in the browser of the computer;
the internet is reached when the user allows it. `docs/NEXT.md`, stream E, has what is in
and what is not (https, Bluetooth, Zigbee).

**E3 of the ESP32, the first part, in the build of 2026-12-07 (`target-next`), tried by 305
tests and 23 scripts:** MQTT. The air has a broker (MQTT 3.1.1: wills, retained messages, the three
qualities of service, keep-alive, sessions), and the real PubSubClient comes with Kislap
and runs on the chip unchanged. A sketch written for a broker at home or on the internet is
answered by the one inside while the internet is off. The window of the broker shows who is
connected and every message, and publishes what is typed into it. One circuit to open:
two boards, a button and a lamp, and no wire between them (`esp-mqtt`). And the **OLED
display on an ESP32**: on any two pins, with the real Adafruit SSD1306 and GFX libraries,
which come with Kislap too. One circuit to open: a clock from the network (`esp-oled`).

**0.1.5, the pass of 7 and 8 December 2026, tried by 317 unit tests, 25 scripts, the look of
every lesson and a real browser (`tools/check.ps1`):**
- **The two buttons of the ESP32 boards**: BOOT and RST (EN on the DevKit) are on the symbol
  and on the board in 3D, and are held with the mouse. BOOT held through a reset makes the
  chip wait for a program, as the real one does. The ESP32-C3 SuperMini has the three
  10 kΩ resistors of its schematic on GPIO 2, 8 and 9. One circuit to open: `esp-button`.
- **WebSockets**: the real WebSockets library (Markus Sattler, LGPL 2.1) comes with Kislap
  and runs on the chip unchanged. Every board has an address of the computer to itself
  (10.77.0.11 is at 127.77.0.11), so a page it serves finds its other servers on their own
  ports. One circuit to open: a page with a slider, a knob and a button (`esp-socket`).
- **One Kislap, 0.1.5, for everybody.** The 45 tiles and 25 circuits of 0.1.0 are open to
  all, with every fix. All of the rest opens for a member of the Arcade Club who signs in,
  and is shown to everybody else with a lock. `docs/NEXT.md` has how.
- **The sketches that come with it are small ones written for it.** The owner's own are out.
- An audit of this ledger against what he named and against the 159 libraries of his
  Arduino IDE is section 14; the footprints of KiCad that the parts are to stand on are in
  `docs/FOOTPRINTS.md`.

**M1, in 0.1.8 (8 December 2026), tried by the tests of `units.rs` and by the look of the
circuit that comes with it:** motors with brushes, six part numbers in a family of their
own. With the two motion sensors that came with the ESP32 that is **127 part numbers in
16 families** now.
- **130** (Mabuchi's FA-130RA-18100: 3 V, 12 300 turns a minute and 0.15 A with nothing on
  its shaft, 2.1 A held still), the yellow **TT gear motor** at 1:48 and 1:120 (6 V, 200 and
  80 turns a minute, 1.5 A held still), and the **N20** with a gearbox at 1:30, 1:100 and
  1:298 (Pololu's figures for 6 V, high power: 1000, 310 and 100 turns a minute, 1.6 A held
  still).
- To the solver a motor is its winding and its shaft, and the shaft is a capacitor: what
  is across it is what the motor generates as it turns, and a current into it is a torque.
  So it takes its rush at the start, takes less as it gains speed, and feeds current back
  when it is switched off (which is what the diode across it is for) without anything
  being stepped by hand. Beside the solver: dry friction, a load set in its panel as a
  share of what stalls it, and a hand that holds the shaft.
- Its symbol has a mark that goes round with the shaft; in 3D the can, the yellow gearbox
  and the small metal one each have their body, with a propeller or a wheel that turns.
  Held still for long it gets hot and burns.
- One circuit to open: "A motor and its speed", pulses through a MOSFET with the diode
  across the motor.
- Not in yet: the 775, encoders, and everything else of the line "Motors" in section 6.

**M2 and M3, in 0.1.9 (9 December 2026), tried by the tests of `units.rs` and by the look of
the circuits that come with them:** what drives a motor both ways, five part numbers in a
family of their own, and servos, four in another. That is **136 part numbers in 18
families** now.
- **Drivers**: the **L298N** on its red board (2 A a bridge on 7 to 35 V, with the
  regulator that makes its 5 V and the jumpers that hold ENA and ENB high), the **L293D**
  (0.6 A, its diodes inside), the **TB6612FNG** (1.2 A, MOSFETs, asleep until STBY is high),
  the **DRV8833** (1.5 A, one supply for everything) and the **MX1508** (the "mini L298N":
  1.5 A and 0.8 A, its inputs measured against its own supply). Each has the figures of its
  maker's datasheet (`docs/RESEARCH.md`, 9.1): what it keeps for itself, what a bridge
  stands, where an input is high and low and what one left alone does, what it takes when
  it drives nothing, how hot it may get before it switches itself off.
- To the solver a driver is eight switches with their diodes, so a motor behind it is
  driven, braked and let go as in the real thing, its current goes back into the supply
  when it is let go, and pulses on an input set the speed. The table of each chip (which
  inputs do what) is kept beside the solver. Its panel says what each bridge does and
  why, and what is missing when nothing turns.
- **Servos**: the **SG90**, the **MG90S**, the **MG996R** and the **FS90R**, which turns
  without end (Tower Pro's and Feetech's sheets, `docs/RESEARCH.md`, 9.2). Inside each is
  the motor of M1 with its gears and four switches, and beside the solver what the chip
  of every servo does: it measures each pulse, compares it with where the horn is, and
  drives the motor for as long as the difference asks. 544 µs is 0° and 2400 µs is 180°,
  as the Servo library sends them. It takes what it takes held still at the start of a
  move and against a stop, and is limp without pulses.
- In 3D: the red board with its heat sink and screw terminals, the chip of sixteen legs,
  three small boards, the blue case of nine grams and the black one of the standard size,
  each with a horn that turns.
- A sixteenth kind of supply: two lithium cells in a holder, 7.4 V, which is what a robot
  kit comes with (`variety.rs`).
- Four circuits to open: a motor driven both ways by hand, two motors and a board, a
  knob and a servo, and a page of an ESP32 with a slider that turns a servo.
- Not in yet: the ULN2003, MOSFET and relay modules, the PCA9685, the L9110S and the
  BTS7960; a weight on the arm of a servo (it resists as friction does); the DRV8833's
  current limit.

**M4 and the rest of M2, in 0.1.13 (10 December 2026), tried by the tests of `units.rs`,
by a test that runs each circuit for what it is there for, and by the look of them:**
what switches a load for a pin, and a motor that steps. Seven part numbers in four
families of their own: **143 part numbers in 22 families** now.
- **Relays on their boards**: the **KY-019** of the kit of 37 sensors (a high level on S
  pulls it in) and the blue board with an **optocoupler** (a low level on IN does, and a
  pin of 3.3 V lets it go as well as one of 5 V). On each are the relay there was
  already, the transistor that switches its coil, the diode across the coil and a light,
  all as devices of the solver: what a pin has to give, what the board takes and that
  3.3 V of supply do not pull the coil in come out of those, and are not written in.
- **MOSFETs on their boards**: the red board with the **IRF520**, which is made for 10 V
  at its gate and is a resistor of an ohm with the 5 V of a pin, and the board with two
  **AOD4184A** (the "D4184"), which is a switch from 3.3 V. Each says what it keeps and
  what that is in heat, says so when it is half open, and tells how it divides its time
  where it is given pulses.
- **The ULN2003A**, as the chip of sixteen legs and on the **board that comes with a
  stepper**, with a light for each coil. Seven switches to ground that keep about a volt,
  with their diodes to one shared pin.
- **The 28BYJ-48**: four coils of 50 Ω, 32 steps a turn inside and gears of 63.68 to one.
  Where its rotor is, is reckoned beside the solver from what flows in its coils: it
  makes a step for every change, pulls less the faster it is stepped, stands still and
  says so when it is asked for more than it can follow (about 650 steps a second with
  nothing on its shaft), and goes nowhere when its four pins are given to the library
  in the wrong order. A load can be put on its shaft, and a hand.
- In 3D: the two relay boards with the blue block, the red board with its transistor
  standing and the blue one with two lying flat, the chip, the green board with its
  lights and its white plug, and the steel can with its blue cap, its five wires in
  their colours and a pointer on its shaft.
- A sketch more, `stepper` (the Stepper library of Arduino, compiled as it is), and
  three circuits to open: a board and a relay, a MOSFET and a lamp, a stepper step by
  step. Three things to design end in them: a lamp switched from a board, a strip of
  lights dimmed, a blind that opens half way.
- Not in yet: relay boards of two, four and eight; the solid-state relay; the A4988 and
  the NEMA 17; the PCA9685, the L9110S and the BTS7960; what a stepper generates as it
  turns; lessons with a voice for these parts (they have the lessons there are about
  what they are made of).

**M6 and M5, in 0.1.14 (10 December 2026), tried by the tests of `supply.rs` and of
`units.rs`, by a test that runs each circuit for what it is there for, and by the look of
them:** what feeds a board, and a motor without brushes. Four part numbers in two
families of their own: **147 part numbers in 24 families** now.
- **A board has a supply** (it is no part number, and every board has it): an Arduino
  Nano is fed through its USB cable, which can be taken out, through its regulator from
  the new pin VIN, or at its 5 V pin; a board of the ESP32 family through its plug and
  the regulator its board has. Each takes what a real one takes, its pins give no more
  than its rail has, the detector of its chip stops it when the rail falls too low, and
  it starts again when the rail is back. The panel of a board has a card for all of it.
- **Brushless motors**: the **A2212** wound for **1000**, **1400** and **2200** turns a
  minute for each volt, with a propeller to choose: none, 6 × 4, 8 × 4.5 or 10 × 4.5. It
  is reckoned as a battery and a controller see it on average over a turn, and held
  against the one loaded line of its sheet and against what its sellers measure
  (`docs/RESEARCH.md`, 12.3): what it takes, how fast it turns, what its propeller
  pushes with and what it turns into heat. A propeller too large for its winding burns
  it. Its three wires show their average; what they carry is said on its card.
- **The speed controller** of 30 A that is sold with it: armed by half a second of zero
  throttle, told how much by the pulse of a servo, with a regulator of 5 V for the board,
  a count of the cells of its battery and a floor of 3.15 V for each. It beeps through
  the motor as a real one does.
- A motor is driven by the controller whose three outputs its three wires are on, and
  turns the other way with two of them changed over.
- In 3D: the motor standing on its foot with its bell and its propeller, which is a disc
  one sees through when it is too fast to follow, and the controller in its yellow sleeve
  with its wires.
- Two kinds of supply more, lithium packs of two and of three cells: eighteen now.
- Two sketches more, `servo-ends` and `esc-throttle`, and three circuits to open: a
  board that starts again, a radio on a coin cell, a propeller and its throttle. Two
  things to design end in them: a servo arm that does not reset its board, and four
  propellers for a drone of 1.2 kg.
- Not in yet: the diode after the plug of a board; the three
  wires of a brushless motor as the scope would show them; controllers of other sizes,
  with a brake or with settings; motors of other sizes; a flight controller.

**U2 and A1 to A3, in 0.1.15 (10 December 2026), tried by the tests of
`kislap-esp/src/radios.rs`, of `netlist.rs` and of `kislap-avr`, by a test that runs each
circuit for what it is there for, by a test in a real window, and by the look of them:**
a wire by its name, and radios on the four-wire bus. Three part numbers in a family of
their own: **150 part numbers in 25 families** now.
- **A net label** (it is no part number: it is a way of drawing a wire). It names the
  wire it sits on, and wires of one name are one wire. A label whose name no other has
  is told of. Its tile is beside Ground, and on the board in 3D its name is printed
  beside its pad.
- **The four-wire bus** (SPI) of both families of chips: an Arduino has it on its pins
  13, 11 and 12, a board of the ESP32 family on whichever pins a sketch names. What
  hangs on it is picked by a wire of its own and spoken to a byte at a time.
- **The nRF24L01+**, on its small board with its antenna as a track: 126 channels at
  2.4 GHz, three speeds, four powers, packets of up to 32 bytes that are numbered,
  checked and answered by themselves, sent again up to fifteen times and then given
  up, six addresses to listen for. It takes 3.3 V and no more: the 5 V of a board ends
  it. Its pins stand 5 V.
- **The nRF24L01+ PA LNA**: the same chip behind an amplifier each way, with an antenna
  that is screwed on. 20 dBm out, read 10 dB fainter, and ten times the current: more
  than the 3.3 V pin of a small board gives.
- **The Ra-02**: Semtech's SX1278, a LoRa modem for 433 MHz, with a spring for an
  antenna. Spreading factors 6 to 12, ten bandwidths, four coding rates; how long a
  packet is in the air and how far below the noise it is read follow from those, as in
  Semtech's guide. It is for 3.3 V altogether, its pins too, and says so when a board
  of 5 V drives one.
- **An air between them**: every radio stands so many metres along a line, in a place
  where a signal fades fast or slowly, and can be carried while the circuit runs. A
  packet arrives as strong as the way leaves it, or is not read; the panel of each
  radio does the sum of its link and says what became of the last packet that passed.
- In 3D: the small black board with its track for an antenna and its eight pins, the
  long one with its can, its gold socket and its black antenna, and the blue module
  with its spring.
- Six sketches more: `nrf-send`, `nrf-receive`, `lora-send` and `lora-receive` for an
  Arduino (the libraries NRFLite and LoRa, compiled as they are), `esp-lora-send` and
  `esp-lora-receive` for the ESP32 family. Two circuits to open: a knob here and a
  light there, and a reading from far away. Two things to design end in them: a lamp
  that follows a knob thirty metres away, and a tank in a field that is read three
  kilometres away.
- Not in yet: anything else on the bus (a card, a display, a memory); a bus a sketch
  makes pin by pin; the RFM95W for 868 and 915 MHz; the other kind of modem of the
  SX1278; an nRF24L01+ sketch for the ESP32 among those that come with Kislap; radios
  that stand anywhere but on one line; lessons with a voice for these parts.

**In 0.1.16 (11 December 2026) no part was added: 150 part numbers in 25 families still.
What changed in the parts that are there, each tried by a test:**
- **An op-amp that is fed the wrong way round says so**: in its panel, in the overview
  and by a plus and a minus at its two supply pins. After half a second it burns out,
  and says why. Only the op-amp does: a comparator, a timer or a regulator that is fed
  so is as it was.
- **An op-amp of a fast type stops at the swing of its sheet.** Driven all the way, a
  TL072 went a quarter of a volt past it and an LM318 more than a volt.
- **A regulator that is fed through next to nothing** gives nothing, and the circuit
  goes on: it could not be solved before, and a circuit with one stood still.
- **What a source stands goes with its size**: a pack of lithium cells gives its 15 A
  and stays cool, and a 9 V block is done for at four watts, as it was.
- **Another kind of a part put where one burnt is a whole part.**
- **The sums of the textbook hold for them**: `docs/CALCULATIONS.md` lists 483 sums in
  299 circuits, each worked by hand and measured, with all 29 types of op-amp, ten
  colours of LED, four regulators, two makes of the 555 and three MOSFETs among them.
- Lessons with a voice for the parts of the club: the regulator, the 555, the relay, the
  ESP32, and fifteen that design a thing with them (`docs/LESSONS.md` has what is left).

**In 0.1.17 (11 December 2026) one part was added, which makes 151 part numbers in 26
families:**

- **The electret microphone CMA-4544PF-W** (family `MK`, in the group "Sound" of the
  parts of the club): a capsule with two legs, fed through a resistor as its sheet draws
  it. Its sheet gives 6.3 mV for a pascal across 2.2 kΩ, and at the most 0.5 mA and 10 V.
  What it hears moves the gate of a small transistor inside, as in a real one, so it
  answers with a current: across a larger resistor it gives more. What it stands in is
  set in its panel: how loud it is there, in decibels, at what pitch, and a clap at a
  press. A script sets the same (`set MK1=sound:70|tone:440|clap:1`). Typical and not
  from the sheet: 0.3 mA at rest. Assumed: a clap beside it as 110 dB at 2.5 kHz for a
  fiftieth of a second. Not in the model: its own noise, and that a real capsule hears
  high and low pitches a little differently (`docs/RESEARCH.md`, 14.10).

**In 0.1.18 (11 December 2026) eight parts were added, which makes 159 part numbers in 27
families:**

- **Cells and batteries that run down** (family `BT`, in a group of their own among the
  parts of the club): a 9 V block (6LR61), an AA cell (LR6), an AAA cell (LR03), four AA
  cells in a holder, a coin cell (CR2032), a lithium-ion cell (INR18650-25R), two of those
  in a row, and a NiMH cell (BK-3MCC). Each is a voltage with a resistance inside it, and
  both follow what is left: the voltage falls along the curve of its kind, and what is
  inside grows. What is drawn is counted, and when nothing is left the voltage falls away.
  In its panel: how full it starts, how fast it runs down (not at all, as on a bench, an
  hour in a minute or an hour in a second), and another one put in its place at a press.
  A script sets the same (`set BT1=left:50|pace:3600|fresh:1`). Cells that are used once
  say so when a current is pushed into them; a lithium-ion and a NiMH cell are charged.
  The battery of 0.1.0 stays what it was, a steady voltage for sums: these are beside it.
  What the sheets give, what is usual and what is taken, and how far the model is from
  the chart of a 9 V block at a heavy drain (a sixth too generous at 300 mA), are in
  `docs/RESEARCH.md`, 15.

**What changed in the parts that are there, each tried by a test:**

- **A regulator, a timer and a comparator that are fed the wrong way round say so**, in
  the panel, in the overview and at their pins, and burn after half a second with the
  reason, as the op-amp has done since 0.1.16.
- **A chip that stands too much for too long burns.** The count of how long was taken
  off again in the frame that added to it: no 555 and no comparator had ever burnt of
  anything.
- **An op-amp that clips on batteries is followed at the pace of its signal.** Where its
  output reached the end of its swing the solver crawled, hundreds of times slower than
  the circuit asked for (`docs/LEARNED.md`, 119).
- **What is wrong with a part is said at the top of its overview**, where it stood below
  the description and out of sight.
- **With parts as they are bought, sums are held**: six draws of the pieces of three
  circuits, each between the worst cases its tolerances give and to the thousandth with
  the pieces as they came. `docs/CALCULATIONS.md` lists 519 sums in 317 circuits now.
- Lessons with a voice for the parts of the club: the 27 that were left
  (`docs/LESSONS.md`), among them the fuse, the JFET and the thyristor.

**In 0.1.19 (11 December 2026) no part was added, and the parts there are changed in four
ways:**

- **The alkaline cells** (6LR61, LR6, LR03 and the holder of four) give less the harder
  they are drawn on, come back when they rest, give less in the cold and lose a little on
  the shelf. The block holds 0.62 Ah, the AA cell 2.9 Ah and the AAA cell 1.25 Ah, and a
  fresh cell shows 1.62 V: the figures of the handbook of their maker, read off its
  drawings (`docs/RESEARCH.md`, 20). The panel of a cell says how much of it has not come
  up yet, and that it is coming back.
- **Every resistor, capacitor, diode, zener, transistor, MOSFET, coil and winding** drifts
  as it warms when the circuit asks for it, by the figure of its kind (`docs/RESEARCH.md`,
  16).
- **The radios** (nRF24L01+ and the LoRa modules) have a place on the ground and an antenna
  at a height, and the curve of the earth is in what a link loses (`docs/RESEARCH.md`, 17).
- **An op-amp with less supply than it loses at its two rails** rests inside its supply,
  and no longer below ground (`docs/LEARNED.md`, 149).

**In 0.1.20 (12 December 2026) no part was added, and the parts there are changed in three
ways:**

- **The op-amps, the regulators and the 555** drift as they warm when the circuit asks
  for it, each by what the sheet of its maker states, and a part whose sheet states
  nothing does not move (`docs/RESEARCH.md`, 23, has the table of every part). A 7805
  gives 66 mV less in a room at 85 °C than at 25 °C, an LM358 that makes a hundred and
  one of what stands between its inputs shows 42.4 mV more, and an NE555 that runs by
  itself at 481 Hz runs at 475 Hz.
- **The regulator of a board** is the same part and moves the same: the AMS1117-5.0 of an
  Arduino, and the AMS1117-3.3 of the one board of the ESP32 family that has it.
- **A PIC makes a bus pin by pin**, over two wires and over four, and the parts on it
  answer as they answer a sketch: `assets/pic/TwoWire.c` asks a sensor who it is, and
  `assets/pic/FourWire.c` sets the channel of a radio and reads it back.

## 0. What "a part is in" means

A part is finished when it has all of these, and not before:

1. **A symbol** on the schematic and **a body** in the 3D view (its real case).
2. **A model**: it does in the simulation what the real part does, with the numbers of its
   datasheet where Kislap has them. Where it has only typical numbers, the panel says so.
3. **Its panel**: what it is, what it is doing now ("Works", "Rests" and why, "Wrong" and
   why), its values, its formulas, how it fails.
4. **A choice of kinds** where the real part comes in kinds: by part number, by material,
   by case. The choice is in sight, not in a small list at the foot of the panel.
5. **A test** that puts it in its smallest circuit and sees it work
   (`every_part_of_the_list_does_something_in_its_smallest_circuit`), and for a part with a
   protocol, a test that a real library talks to it.
6. **An example circuit**, and in time **a lesson** with a voice. (Lessons are spoken in
   batches at the end of a stage: the voice takes hours.)

## 1. The four ways a part gets into Kislap

| Way | What it is | Where it lives | Used for |
| --- | --- | --- | --- |
| **A. A device** | An element of the analog engine with its parameters | `kislap-sim`, `library.rs` | resistors, capacitors, coils, diodes, transistors, op-amps |
| **B. A unit that behaves** | A small state machine beside the engine: it reads its pins and drives them, a step behind (as the microcontrollers already do) | `units.rs` (new), `live.rs` | 555, logic, regulators, relays, sensors and modules with a protocol |
| **C. A chip that runs a program** | An emulator that runs what the real compiler made | `kislap-avr`, `kislap-pic`, `kislap-esp` (new) | ATmega328P, ATtiny85, PIC16F; the ESP family |
| **D. A part from KiCad's library** | Its symbol, pins and facts as KiCad has them. It is drawn, wired and checked; it is simulated when one of A to C is bound to it | `kicad.rs` (new), `assets/kicad/` | everything else: 22,860 symbols |

## 2. Passives

### 2.1 Resistors `S1`
Today: one resistor (value, power), surface-mount sizes 0402 to 2512. To add, as **kinds**:

| Kind | Tolerance | Power to choose from | What is different |
| --- | --- | --- | --- |
| [x] Carbon film (the tan one of every kit) | 5 % | 1/8, 1/4, 1/2, 1, 2 W | cheap, noisy, drifts with heat (about -400 ppm/K) |
| [x] Metal film (the blue one) | 1 % | 1/8, 1/4, 1/2, 1 W | exact and quiet (50 ppm/K): for dividers, filters, gain |
| [x] Metal oxide | 5 % | 1, 2, 3, 5 W | takes heat and surges |
| [x] Wirewound, cement | 5 % | 5, 10, 20 W | power; it is also a coil (a few µH) |
| [x] Thick film chip (0402 to 2512) | 1 %, 5 % | by its size | what is on every board now |
| [x] Shunt (current sense) | 1 % | 1 to 3 W | milliohms: 10 mΩ to 1 Ω |
| [ ] Zero ohm link | - | - | a bridge that is fitted or left out |

Also as parts of their own: [x] NTC thermistor, [x] LDR, [ ] PTC resettable fuse `S2`,
[ ] varistor (MOV) `S2`, [x] fuse, fast and slow `S2`, [ ] trimmer potentiometer (3296 multi-
turn, RM065 single-turn) `S1`, [ ] slide potentiometer `S2`, [ ] resistor network (SIP) `S5`.

**Tolerance for real**: a switch for the whole circuit, "Parts as they are bought": every
part is then off by something inside its tolerance, the same piece always by the same
amount. Off by default: lessons and problems stay exact.

### 2.2 Capacitors `S1`
Today: one capacitor, polarized or not, with a voltage rating. To add, as **kinds**:

| Kind | Range | Polarized | Series resistance | What is different |
| --- | --- | --- | --- | --- |
| [x] Ceramic disc / MLCC, C0G (NP0) | 1 pF to 10 nF | no | ~0.01 Ω | does not change with heat or voltage: tuning, timing, RF |
| [x] Ceramic MLCC, X7R | 100 pF to 10 µF | no | ~0.02 Ω | the decoupling capacitor; loses capacitance near its voltage |
| [x] Ceramic MLCC, X5R | 100 nF to 100 µF | no | ~0.01 Ω | most capacitance for its size; loses much of it under DC |
| [x] Ceramic, Y5V / Z5U | 10 nF to 10 µF | no | ~0.05 Ω | cheap; +22 / -82 % with heat: only for bypass |
| [x] Film, polyester (the green or red box) | 1 nF to 2.2 µF | no | ~0.05 Ω | audio, timing; X2 kind for mains |
| [x] Film, polypropylene | 100 pF to 1 µF | no | ~0.01 Ω | lowest loss: crossovers, snubbers |
| [x] Aluminium electrolytic | 0.47 µF to 10,000 µF | yes | 0.05 to 3 Ω | bulk; dries out; reversed, it swells and vents |
| [x] Tantalum | 0.1 µF to 470 µF | yes | 0.1 to 3 Ω | small and steady; reversed or over its voltage it fails as a short, and burns |
| [x] Polymer (solid) electrolytic | 10 µF to 1,000 µF | yes | 0.005 to 0.03 Ω | for switching regulators |
| [x] Supercapacitor | 0.1 F to 100 F | yes | 0.05 to 30 Ω | a small battery: 2.7 V or 5.5 V only |
| [x] Mica / silver mica | 1 pF to 10 nF | no | - | RF, exact |
| [x] Variable (tuning) | to 365 pF | no | - | |
| [ ] Trimmer capacitor | 2 to 60 pF | no | - | `S2` |

What the kind changes in the simulation: its series resistance (ripple, heat, how well it
decouples), its leakage, its tolerance, its ratings and **how it fails**. What Kislap
leaves out and says so: the loss of capacitance of X5R/X7R under DC, ageing, self-resonance.

### 2.3 Coils and magnetics
| Part | Stage |
| --- | --- |
| [x] Inductor (value, winding resistance) | |
| [x] Kinds: air-core (RF), axial choke, drum/radial power, shielded SMD power, toroid, chip inductor 0402/0603 (nH), with winding resistance and the current at which each saturates | `S1` |
| [x] Ferrite bead (by its ohms at 100 MHz: 30, 80, 120, 220, 600, 1 k) | `S1` |
| [x] Transformer: mains to 6/9/12/15/24 V, centre-tapped or not | `S2` |
| [ ] Audio and pulse transformers | `S2` |
| [ ] Common-mode choke, current transformer, IF can | `S5` |

### 2.4 Things that keep time
[x] Crystal 32.768 kHz, 4/8/12/16/20 MHz · [x] 11.0592, 24, 25, 26, 27, 40, 48 MHz · [ ] in HC-49,
3225 and 2016 cases `S2` · [ ] ceramic resonator `S2` · [ ] crystal oscillator module, MEMS,
TCXO `S5`.

## 3. Semiconductors that stand alone

### 3.1 Diodes `S1`
In: 1N4148, 1N4148W, 1N4001, 1N4004, 1N4007, 1N5408, 1N5817, 1N5819, SS14, BAT85, 1N34A; Zeners
1N4728A to 1N4752A (3.3 to 33 V, 1 W). To add:

- Signal: 1N914, BAV21, BAS16, BAV99 (two in a case), 1N4448.
- Rectifiers: 1N4002/3/5/6, 1N5400 to 1N5407, 6A10, M7 (SMD 1N4007), FR107, UF4007, HER108.
- Schottky: 1N5818, 1N5822, SS12, SS24, SS34, SS54, BAT43, BAT54 (and BAT54S/C), MBR1045,
  SB560, B5819W.
- Germanium / detector: 1N60, OA90, 1N270.
- Zeners: 0.5 W BZX55C2V4 to 36 V; SMD MMSZ52xx; 1N53xx 5 W.
- [x] Bridge rectifiers as one part: W10M and 2W10 round, DB107, MB6S, KBP307, KBL410, GBU808, KBPC3510 `S2`.
- [ ] TVS: SMBJ5.0A to SMBJ33A, P6KE, USBLC6-2 (the owner has it), PESD5V0 `S2`.
- [ ] Varicap BB910, BB112; PIN diode BAR64; tunnel; current-regulator diode `S5`.
- [ ] LEDs: add orange, pink, warm white, infrared (850, 940 nm), ultraviolet; 3 mm, 5 mm,
  10 mm, 0603, 0805, 1206, 5050; **RGB** (common anode, common cathode); bicolour; flashing;
  1 W and 3 W power LED; **WS2812B** and SK6812 (they take data: `S3`); LED bar; laser diode
  module `S1`/`S2`.
- [x] Optocouplers PC817, 4N25, 4N35, TLP281 `S2`.
- [ ] Photodiode BPW34, phototransistor, IR receiver VS1838B / TSOP4838; optocouplers with a
  logic output (6N137) and with a TRIAC (MOC3021) `S2`.

### 3.2 Transistors `S1`
BJT in: 2N3904, 2N2222A, BC547B, BC337-25, S8050, BC817-25, BD139, TIP31C, TIP41C, 2N3906, 2N2907A,
BC557B, BC327-25, S8550, BD140, TIP32C, TIP42C. To add: BC546/548/549/550, BC556/558/560, S9012,
S9013, S9014, S9015, S9018, C1815, A1015, C945, A733, 2N5551, 2N5401, MPSA42, MPSA92, 2N4401, 2N4403,
D882, B772, BD135, BD136, 2N3055, MJ2955, TIP3055, MJE13003, MJE13007, 2SC5200, 2SA1943, MMBT3904,
MMBT3906, MMBT2222A, BC807, BC847, BC857, SS8050, SS8550; Darlingtons TIP120, TIP122, TIP127,
BC517, MPSA13; arrays ULN2003A, ULN2803A (`S2`).

MOSFET in: 2N7000, BS170, AO3400, IRLZ44N, IRF520, IRF540N, IRFZ44N, BS250, AO3401, IRF9540N. To
add: 2N7002, BSS138, BSS84, SI2302, SI2301, AO3402, AO3407, IRLML2502, IRLML6402, DMN2056U (the
owner has it), FS8205A (two in a case), IRF510, IRF530, IRF630, IRF640, IRF740, IRF840, IRF3205,
IRF1404, IRLB8721, IRL540N, IRL2203N, IRF9Z34N, IRF4905, FQP30N06L, FQP27P06, STP55NF06L.

- [x] JFET: J201, 2N5457, 2N5458, 2N5459, J310, BF245B, 2N3819, MPF102, and the P-channel 2N5460 and J175 `S2`.
- [x] Darlingtons: TIP120, TIP122, BD679, BC517, MPSA13, TIP125, TIP127 `S2`.
- [x] Thyristors: SCR 2N5061, BT169D, C106D, BT151, TYN612; TRIAC MAC97A6, BT136, BT138, BTA16; DIAC DB3, DB4 `S2`.
- [ ] IGBT IRG4PC40, FGA25N120; unijunction 2N2646 `S5`.

## 4. Analog integrated circuits

### 4.1 Op-amps
In: LM741, LM358, TL072, TL081, LM324, NE5532, MCP6002, LMV358, OP07, CA3140 (ten: they are
there since 0.1.0, in a small list that was easy to miss: `S1` puts the choice in sight).
To add `S1`: TL071, TL074, TL082, TL084, LM2904, LM833, JRC4558, NE5534, OPA2134, OPA2604, LF353,
LF356, LMC6482, MCP6001, MCP6004, OP27, AD822, LM318, TLC272, uA741.
- [x] Comparators: LM393, LM339, LM311, LM2903, LMV393 (open collector), TLV3501, MCP6541 (both ways) `S2`.
- [ ] Instrumentation and special: INA128, AD620, INA333; AD8232 (heart signal); LM386, TDA2030,
  TDA2822, PAM8403, LM3886 (audio power); OTA LM13700; LM3914 bar driver `S3`.

### 4.2 Power
- [x] Linear regulators `S2`: 7805, 7806, 7808, 7809, 7812, 7815, 7824, 78L05, 78L12, 78M05; 7905,
  7912; LM317T, LM317L, LM338T, LM337T, AMS1117 (1.8, 3.3, 5.0, ADJ), LD1117V33, LF33CV,
  **AP2112K-3.3** and 1.8, **RT9013-33** (the owner has both), ME6211C33, LP2985, MIC5219,
  HT7333, HT7550, MCP1700, XC6206, LM2940, LM1084. Still to add: HT7533, LM1117 by that name.
- [ ] References: TL431, LM336, LM4040, REF3033, LM385 `S2`.
- [ ] Switching, as parts and as the modules sold `S3`: LM2596 (buck module), XL4015, MP1584,
  MT3608 (boost), XL6009, MC34063, TPS5430, AP3216.
- [ ] Battery: TP4056 (and its module), **LTC4054**, **DW01A + FS8205A** (the owner has all
  three), MCP73831, IP5306, BQ24075; fuel gauge MAX17048; HX711 is in 8.4 `S3`.
- [ ] Supervisors and switches: MAX809, TPS2051, load switch, ideal diode `S5`.

### 4.3 Timers and oscillators
- [x] **NE555**, LM555, TLC555, LMC555, ICM7555 `S2` · [ ] NE556 (two in a case) `S2` · [ ] CD4060, CD4541 `S3` · [ ] PLL CD4046,
  NE567 `S5`.

### 4.4 Data converters and switches `S3`
ADC: ADS1115, ADS1015, MCP3008, MCP3208, MCP3421, PCF8591, HX711. DAC: MCP4725, MCP4921, PCF8591,
DAC0808, R-2R ladder. Analog switches and muxes: CD4051, CD4052, CD4053, CD4066, 74HC4067.
Digital potentiometers: X9C103, MCP41010.

## 5. Digital integrated circuits `S3`

- **74HC / 74LS**: 00, 02, 04, 08, 10, 11, 14, 20, 21, 27, 30, 32, 86, 125, 126, 138, 139, 147, 148,
  151, 153, 154, 157, 161, 163, 164, 165, 166, 173, 174, 175, 190, 191, 192, 193, 194, 240, 244, 245,
  273, 283, 373, 374, 390, 393, 595, 597, 4040, 4060, 4511. Single gates 74LVC1G00/04/08/14/32/86/125.
- **CD4000**: 4001, 4011, 4013, 4017, 4020, 4022, 4023, 4024, 4026, 4027, 4028, 4029, 4040, 4043,
  4047, 4049, 4050, 4060, 4069, 4070, 4071, 4072, 4073, 4081, 4093, 4094, 4511, 4518, 4520, 4543.
- **Level and bus**: TXS0108E, TXB0104, **SN74LVC1T45** (the owner has it), 74LVC245, BSS138
  shifter module, PCA9306; I2C mux TCA9548A; expanders PCF8574, PCF8575, MCP23017, MCP23S17.
- **Memory**: 24C02/04/08/16/32/64/256, AT24C32, 93C46, W25Q32/64/128, 23LC1024, FM24C64.
- **Interface**: MAX232, MAX3232, MAX485, SN75176, CH340G, CH340C, CP2102, FT232RL, PL2303,
  MCP2515 + TJA1050 (CAN), ENC28J60, W5500, USB-C and micro-USB sockets with their resistors.
- **Display drivers**: MAX7219, TM1637, TM1638, HT16K33, 74HC595 chains, CD4511, PCA9685.

## 6. Things that move, switch, sound and supply

| Part | Kinds | Stage |
| --- | --- | --- |
| [x] Switch, [x] push button | add: slide SPDT (SS12D00, MSK-12C02), toggle SPST/SPDT/DPDT, rocker, DIP switch 2 to 8 ways, tactile 6x6 and 3x4x2 (the owner has it), micro switch with lever, limit switch, key switch, reed switch, tilt and vibration switch, rotary switch | `S2` |
| [x] Relay | SRD-05VDC-SL-C (5 V, the blue one), 12 V, 24 V, HK4100F: one contact that changes over | `S2` |
| [ ] More relays | two contacts (DPDT); reed relay; latching; solid-state SSR-25DA, G3MB-202P | `S2` |
| [x] DC motors with brushes: 130, TT gear motor (1:48, 1:120), N20 geared (1:30, 1:100, 1:298), `M1`; [x] servos: SG90, MG90S, MG996R and the FS90R that turns without end, `M3`; [x] the stepper 28BYJ-48, `M4`; [x] brushless: the A2212 in three windings with a 30 A speed controller, `M5`; [ ] the rest | 775, vibration coin, stepper NEMA 17, fan, pump, solenoid, solenoid valve, linear actuator | `S3` |
| [x] Buzzers (active, passive, THT, SMD); the electret microphone since 0.1.17 | add: speaker 8 Ω (0.5 W, 3 W), piezo disc, MEMS microphone, ultrasonic transducer 40 kHz | `S2` |
| [x] Battery 9 V, 5 V and 3.3 V supplies; [x] eighteen kinds with what each has inside (PP3, AA, AAA, NiMH, CR2032, 18650 and two of them in a holder, LiPo as one cell and as packs of two and of three, lead-acid, USB, adapter, bench supply); [x] the mains, 220 V 60 Hz | still to add: capacity that runs down, and: AA / AAA alkaline, NiMH, CR2032, CR123A, 18650 Li-ion, LiPo 1S (3.7 V) with 150 to 5,000 mAh, LiFePO4, 12 V lead-acid 7 Ah, 9 V PP3 alkaline; battery holders; solar cell 5 V / 6 V panels; USB 5 V; bench supply with a current limit; mains 220 V 60 Hz (Philippines) | `S2` |
| [x] Function generator, [x] radio signal | add: noise, pulse, sweep, an audio file `S5` |
| [x] Lamps | filament bulbs for 2.5, 6, 12 and 220 V, with the rush of the cold filament | `S2` |
| [ ] Displays of lights | neon, 7-segment (one digit, four digits, common anode/cathode), 14-segment, dot matrix 8x8, LED bar 10 | `S2` |
| [ ] Connectors | pin header, socket, screw terminal 2/3 way, JST-XH/PH/**SH 1.0** (the owner has it), barrel jack, USB-A/B/micro/**Type-C 16P** (the owner has it), audio jack 3.5 mm, SMA and U.FL, DB9, RJ45, IDC, alligator, test point, jumper, solder bridge | `S2` |
| [ ] Protection and mounting | heat sink (changes how hot a TO-220 gets), fuse holder, breadboard and its rails, perfboard | `S5` |

Instruments: [x] voltmeter, [x] ammeter, [x] oscilloscope. To add `S3`: ohmmeter and
continuity, a multimeter as one part, logic analyser (what a bus says, decoded: I2C, SPI,
UART, 1-Wire), frequency counter, bench power supply, wattmeter; `S6`: a phone, a router,
an MQTT broker, a Zigbee hub (see 10).

## 7. Displays `S3`
[x] SSD1306 OLED 128x64 I2C. To add: SSD1306 128x32 and SPI; SH1106 1.3"; SSD1309 2.42"; **LCD
1602 and 2004** (HD44780), plain and with the PCF8574 I2C backpack; Nokia 5110 (PCD8544); ST7735
0.96"/1.44"/1.8"; ST7789 1.3"/1.54"/2.0"; ILI9341 2.4"/2.8" with XPT2046 touch; ILI9488 3.5"; GC9A01
round 1.28"; e-paper 1.54"/2.13"/2.9" (SSD1680); TM1637 four digits; MAX7219 8x8 and eight digits;
HT16K33; 74HC595 four digits; WS2812B strip, ring 8/12/16/24 and matrix 8x8; P10 panel; Nextion.

## 8. Modules for Arduino: what the shops sell

Every one is a unit that behaves (way B) with the protocol of its chip, so that the real
Arduino library talks to it. The library to try it with is named; all of them are on this
computer. `S3` is the forty of the "37 in 1" kit and the most used; `S4` the rest.

### 8.1 The "37 in 1" kit (KY-0xx)
| No. | What | Chip / part | Speaks | Stage |
| --- | --- | --- | --- | --- |
| KY-001 | Temperature | DS18B20 | 1-Wire | `S3` |
| KY-002 | Vibration switch | SW-18015P | on/off | `S3` |
| KY-003 | Hall switch | A3144 | on/off | `S3` |
| KY-004 | Button | tactile | on/off | `S3` |
| KY-005 | Infrared sender | IR LED 940 nm | pulses | `S3` |
| KY-006 | Passive buzzer | piezo | tone | [x] as a part |
| KY-008 | Laser | 650 nm, 5 mW | on/off | `S3` |
| KY-009 | RGB LED, SMD | 5050 | PWM x3 | `S3` |
| KY-010 | Photo interrupter | slot, IR pair | on/off | `S3` |
| KY-011 | Two-colour LED 5 mm | red/green | on/off | `S3` |
| KY-012 | Active buzzer | | on/off | [x] as a part |
| KY-013 | Temperature, analog | NTC 10 k | analog | `S3` |
| KY-015 | Temperature and humidity | DHT11 | one wire of its own | `S3` |
| KY-016 | RGB LED 5 mm | | PWM x3 | `S3` |
| KY-017 | Tilt, mercury | | on/off | `S3` |
| KY-018 | Light | LDR | analog | [x] as a part |
| KY-019 | Relay 5 V | SRD-05VDC | on/off | `S3` |
| KY-020 | Tilt, ball | SW-520D | on/off | `S3` |
| KY-021 | Reed switch | | on/off | `S3` |
| KY-022 | Infrared receiver | VS1838B | NEC and others | `S3` |
| KY-023 | Joystick | two pots and a button | analog x2 | `S3` |
| KY-024 | Hall, linear | 49E + LM393 | analog + on/off | `S3` |
| KY-025 | Reed with comparator | LM393 | analog + on/off | `S3` |
| KY-026 | Flame | IR phototransistor + LM393 | analog + on/off | `S3` |
| KY-027 | Magic light cup | tilt + LED | on/off | `S4` |
| KY-028 | Temperature, with threshold | NTC + LM393 | analog + on/off | `S3` |
| KY-029 | Two-colour LED 3 mm | | on/off | `S3` |
| KY-031 | Knock | spring | on/off | `S3` |
| KY-032 | Obstacle | IR pair + 555 | on/off | [x] from its parts; as a module `S3` |
| KY-033 | Line follower | TCRT5000 | on/off | `S3` |
| KY-034 | Flashing LED, seven colours | | on/off | `S4` |
| KY-035 | Hall, analog | 49E | analog | `S3` |
| KY-036 | Touch (metal) | Darlington + LM393 | analog + on/off | `S3` |
| KY-037 / 038 | Sound, large and small microphone | electret + LM393 | analog + on/off | `S3` |
| KY-039 | Heartbeat | IR LED + phototransistor | analog | `S4` |
| KY-040 | Rotary encoder | EC11 | two phases + button | `S3` |

### 8.2 What it is like out there (environment)
DHT11 `S3`, DHT22 / AM2302 `S3`, DS18B20 probe `S3`, LM35 `S3`, TMP36, LM75, MAX6675 + K
thermocouple, MAX31855, MAX31865 + PT100, MLX90614 (without touching), BMP180, **BMP280**, BME280,
BME680, SHT21, SHT31, AHT10, AHT20, HTU21D, Si7021, HDC1080, SCD30, SCD40, CCS811, SGP30, ENS160,
PMS5003, GP2Y1010 (dust), MQ-2, MQ-3, MQ-4, MQ-5, MQ-6, MQ-7, MQ-8, MQ-9, MQ-135, MQ-136, MQ-137, MH-Z19
(CO2), soil moisture (resistive YL-69 and capacitive v1.2), rain YL-83, water level, TDS, pH (PH-4502C),
turbidity, flow YF-S201, UV ML8511 and GUVA-S12SD, anemometer, pressure MPX5010, load cell + HX711.

### 8.3 Where it is and how it moves
HC-SR04 `S3`, HC-SR04P (3.3 V), JSN-SR04T (waterproof), US-100, VL53L0X, VL53L1X, TF-Luna, Sharp
GP2Y0A21, HC-SR501 PIR `S3`, AM312 mini PIR, RCWL-0516 (microwave), LD2410 (mmWave), **MPU6050**
`S3` (the owner has the bare chip too), MPU9250, ICM-20948, **ADXL335** `S3` (the module the owner
asked for first), ADXL345, LIS3DH, BNO055, L3G4200D, HMC5883L, QMC5883L, AS5600 (angle), NEO-6M /
NEO-7M / NEO-M8N GPS `S4` (NMEA over UART), ATGM336H, flex sensor, force sensor FSR402, SW-420
vibration, tilt SW-520D, encoder disc + slot HC-020K, A3144 / 49E Hall, reed.

### 8.4 Light, colour, current and weight
BH1750 `S3`, TSL2561, TEMT6000, VEML6070, MAX44009, TCS3200, TCS34725, APDS-9960 (gesture),
MAX30102 (pulse oximeter), AS7341; **ACS712** 5/20/30 A `S3`, ACS758, INA219 `S4`, INA226, INA3221,
MAX471, voltage sensor 0-25 V (a divider) `S3`, ZMPT101B (mains voltage), SCT-013 (clamp),
PZEM-004T, HX711 + load cells `S4`.

### 8.5 Hands on it (input and identity)
Keypad 4x4 and 4x3 membrane `S3`, 1x4, TTP223 touch `S3`, TTP229 16 keys, MPR121, joystick
`S3`, rotary encoder `S3`, potentiometer module, slide pot, RC522 RFID `S4`, PN532 NFC, RDM6300
125 kHz, fingerprint R307 / AS608, GM65 barcode, DS1990 iButton, PS2 gamepad, IR remote + VS1838B
`S3`, microphone MAX9814 / MAX4466, INMP441 (I2S), voice module LD3320.

### 8.6 Makes it move (drivers)
Relay modules 1/2/4/8 channels (with optocoupler, active low) `S3`, SSR module, **L298N** `S3`,
L293D and its shield, TB6612FNG, DRV8833, MX1508, L9110S, BTS7960 (43 A), **ULN2003 + 28BYJ-48**
`S3`, A4988, DRV8825, TMC2208, PCA9685 16 servos `S4`, **SG90** `S3`, MG996R, MOSFET module
IRF520 `S3`, D4184, laser driver, DFPlayer Mini `S4`, PAM8403, MAX98357A (I2S), ISD1820.
In since 0.1.9 (`M2`, `M3`): the L298N module, the L293D, the TB6612FNG, the DRV8833, the
MX1508, and the servos SG90, MG90S, MG996R and FS90R.
In since 0.1.13 (`M4`, and the rest of `M2`): the relay boards KY-019 and the one with an
optocoupler, the MOSFET boards with the IRF520 and with two AOD4184A, the ULN2003A and
its board, and the 28BYJ-48.
In since 0.1.14 (`M5`): the A2212 for 1000, 1400 and 2200 kV with its propellers, and
the 30 A speed controller.

### 8.7 Remembers and keeps time
microSD module (SPI) `S4`, **DS3231** `S3`, DS1307 `S3`, PCF8563, DS1302, AT24C32/256, W25Q64 module.

### 8.8 Power modules
MB102 breadboard supply `S3`, LM2596 buck `S3`, MT3608 boost `S3`, XL6009, XL4015, MP1584,
AMS1117 board `S3`, TP4056 with protection `S3`, 18650 shield, IP5306 power-bank board, USB-C PD
trigger, HW-131, solar charge CN3791, battery indicator, buck-boost, INA219 is in 8.4.

## 9. Radio, and radio by software

| Module | Chip | Speaks | Band | Stage |
| --- | --- | --- | --- | --- |
| HC-05, HC-06 | BC417 | UART, AT | Bluetooth 2.0 SPP | `S4` |
| HM-10, AT-09, JDY-23 | CC2541 | UART, AT | Bluetooth LE | `S4` |
| [x] **nRF24L01+**, and with PA + LNA (in since 0.1.15) | nRF24L01+ | SPI | 2.4 GHz | `S4` |
| [x] **SX1278 Ra-02** (the owner has it; in since 0.1.15). Not yet: Ra-01, RFM95W / 96W / 98W, SX1276, E32-433T (UART), E220 (LLCC68), SX1262 / E22, RYLR998 | Semtech LoRa | SPI or UART | 433 / 868 / 915 MHz | `S4` |
| HC-12 | Si4463 | UART | 433 MHz | `S4` |
| FS1000A + XY-MK-5V, SYN115 / SYN480R | ASK | one wire | 315 / 433 MHz | `S4` |
| CC1101 | CC1101 | SPI | 315 to 915 MHz | `S5` |
| SIM800L, SIM900A, SIM7600, A7670 | GSM / LTE | UART, AT | cellular | `S5` |
| ESP-01 as a Wi-Fi modem | ESP8266 | UART, AT | 2.4 GHz | `S6` |
| NEO-6M and its kin | u-blox | UART | GPS L1 | `S4` |
| RDA5807M, TEA5767, Si4703 | FM receivers | I2C | 76 to 108 MHz | `S5` |
| **Si4732 / Si4735** (SSB patch) | radio by software on a chip | I2C | LW, MW, SW, FM | `S5` |
| **RTL-SDR** (RTL2832U + R820T2), HackRF One, ADALM-Pluto, LimeSDR mini, Airspy | software-defined radio | USB to a "computer" instrument | 24 MHz to 1.7 GHz and more | `S7` |
| AD9833, AD9850 (signal makers), Si5351 (clocks) | DDS / PLL | SPI / I2C | to 40 / 160 MHz | `S5` |
| PN532, RC522, RDM6300 | NFC / RFID | SPI / I2C / UART | 13.56 MHz / 125 kHz | `S4` |
| IR sender and receiver | 38 kHz | pulses | light | `S3` |

The radio bench already has the antennas, cables and the Smith chart. What these modules add
is **a link between two of them in the same circuit**: what one sends, the other hears,
with the loss the link budget of the bench gives. SDR (`S7`) is an instrument of its own: a
waterfall of what the radios of the circuit send.

## 10. Boards: programs that run

### 10.1 Arduino and its kin (ATmega, way C, the emulator there is)
[x] Nano (ATmega328P) · [x] ATtiny85 · [ ] Uno R3 `S3` · [ ] Pro Mini 5 V / 3.3 V `S3` · [ ] Mega
2560 `S4` (ATmega2560: more memory, four serial ports) · [ ] Leonardo / Pro Micro (ATmega32U4)
`S5` · [ ] ATmega328P as a bare chip on a breadboard, with its crystal `S3` · [ ] ATtiny13,
ATtiny84, ATtiny2313 `S5` · [ ] LGT8F328P (its core is on this computer) `S5` · [ ] Digispark `S5`.

[x] PIC16F877A, PIC16F84A with PICkit 3, seat and mikroProg · [ ] PIC16F628A, PIC12F675, PIC16F887,
PIC18F4550 `S5` (the owner's `stepperKeyLCD.c` waits for the LCD and the keypad of `S3`).

Others, as parts of way D first, and with an emulator when there is one: Raspberry Pi Pico
(RP2040), Pico W, STM32 "Blue Pill" (F103C8), "Black Pill" (F401/F411), Arduino Due, Nano 33 IoT,
Nano Every, Uno R4, Teensy 4.0, micro:bit, Raspberry Pi Zero (as a computer) `S7`.

### 10.2 The ESP family (way C, a new emulator: see 11) `S6`
| Chip | Core | Wi-Fi | Bluetooth | 802.15.4 (Zigbee, Thread) | Pins | Boards and modules to have |
| --- | --- | --- | --- | --- | --- | --- |
| ESP8266EX | L106, 160 MHz | 4, 2.4 GHz | - | - | 17 | ESP-01 / 01S, ESP-12E/F, NodeMCU v2 and v3, Wemos D1 mini |
| ESP32 | 2 x LX6, 240 MHz | 4 | Classic + LE 4.2 | - | 34 | WROOM-32 / 32E / 32U, WROVER-E, MINI-1, PICO-D4; DevKitC V4 (38 pins), DOIT DevKit V1 (30 pins), NodeMCU-32S, ESP32-CAM, LOLIN D32, TTGO T-Display, Heltec WiFi LoRa 32 |
| ESP32-S2 | 1 x LX7, 240 MHz | 4 | - | - | 43 | WROOM, WROVER, MINI-1; Saola-1, DevKitM-1, LOLIN S2 mini |
| **ESP32-S3** | 2 x LX7, 240 MHz | 4 | LE 5 | - | 45 | chips S3, S3FN8, S3R2, S3R8, **S3FH4R2** (the owner has five); WROOM-1 / 1U / 2, MINI-1; DevKitC-1, DevKitM-1, **SuperMini**, Zero, XIAO S3 and Sense, T-Display-S3, S3-CAM |
| ESP32-C2 (ESP8684) | 1 x RISC-V, 120 MHz | 4 | LE 5 | - | 14 | ESP8684-MINI-1, DevKitM-1 |
| ESP32-C3 | 1 x RISC-V, 160 MHz | 4 | LE 5 | - | 22 | MINI-1, WROOM-02; DevKitM-1, DevKitC-02, **C3 SuperMini**, XIAO C3, LOLIN C3 mini |
| ESP32-C5 | 1 x RISC-V, 240 MHz | 6, 2.4 and 5 GHz | LE 5 | yes | 29 | DevKitC-1 |
| ESP32-C6 | RISC-V 160 MHz + a low-power one | 6, 2.4 GHz | LE 5.3 | yes | 30 | WROOM-1, MINI-1; DevKitC-1, DevKitM-1, C6 SuperMini, XIAO C6, C6 Zero |
| ESP32-C61 | 1 x RISC-V, 160 MHz | 6, 2.4 GHz | LE 5 | - | 22 | DevKitC-1 |
| ESP32-H2 | 1 x RISC-V, 96 MHz | - | LE 5.3 | yes | 19 | H2-MINI-1; DevKitM-1, H2 SuperMini |
| ESP32-H4 | 2 x RISC-V, 96 MHz | - | LE 5.4 | yes | 36 | (new: as a chip of way D until there is a board) |
| ESP32-P4 | 2 x RISC-V, 400 MHz | - (with a C6 beside it) | - | - | 55 | Function EV board (way D) |

Each board has its own pins, its strapping pins, its ADC and touch pins, its LED, its USB,
its flash and RAM, and the radios of its chip and no others: a sketch that asks an H2 for
Wi-Fi is told what the real one would be told.

## 11. An ESP that behaves like the real one `S6`

What the owner asked: "the ESP32 should behave like the real one, so we can make IoT
projects here too: play with Wi-Fi, Bluetooth, Zigbee, ESP-NOW." And earlier: "for the
microcontroller, I don't want simple scripted ones."

**What is real.** The sketch is the student's own, compiled by the real compiler
(`riscv32-esp-elf-g++`, which the ESP32 package of the Arduino IDE installs: it is on this
computer under `Arduino15/packages/esp32/tools/esp-rv32`). What comes out runs instruction
by instruction in an emulator of a RISC-V processor (`kislap-esp`, RV32IMC: the core of the
C3, C6 and H2). Every library that is written against the Arduino functions compiles and
runs as it is: ArduinoJson, Adafruit GFX and SSD1306, PubSubClient, TinyGPS++, RF24, LoRa,
the owner's own BotEyes.

**What is Kislap's.** Under the Arduino functions is not Espressif's system but a small
one of Kislap's own: `digitalWrite`, `analogRead`, `ledcWrite`, `Wire`, `SPI`, `Serial`,
`WiFi`, `WebServer`, `HTTPClient`, `esp_now_*`, `BLEDevice`, `Zigbee`, `Preferences`, deep sleep
and FreeRTOS tasks are each a call out of the emulator into Kislap. The pins go to the
circuit; the radios go to **Kislap's air**:
- **Wi-Fi**: an access point that is a part ("a router"), with its name, its password, its
  channel and how far it is. Boards join it and get an address; they reach each other, and
  a few things that stand for the internet: a clock (NTP), a web page that answers in JSON
  (weather, a counter), an MQTT broker with a window to see and send messages. A board that
  is its own access point with a web page is opened in **a phone** (an instrument): what
  its `WebServer` sends is shown, and pressing a button on that page reaches the sketch.
- **ESP-NOW**: frames from one board to another by its address, in the same circuit, with
  whether they arrived.
- **Bluetooth LE**: a board advertises and serves; the phone scans, connects, reads, writes
  and is notified, as nRF Connect does. Two boards as central and peripheral.
- **Zigbee** (C6, H2, C5): a coordinator, routers and end devices; the on/off light, the
  switch and the temperature sensor of the Arduino Zigbee examples; a hub window to pair
  them and see what they report.
- The Xtensa chips (ESP32, S2, S3, ESP8266) get the same machine under their sketch: the
  processor is not theirs, their pins, memory, radios and limits are. The panel says so.

**What that leaves out, said plainly:** the timing of the real radio, Espressif's own
system calls (a library that reaches under Arduino into ESP-IDF needs each call made for
it), Bluetooth Classic audio, the camera (a still picture stands for it), and speed: the
emulator runs slower than 160 MHz, which matters only to code that counts cycles.

**Without the compiler** (most students): the sketches that come with Kislap are built in,
as the Arduino ones are today. With the Arduino IDE and its ESP32 package installed, the
window where a sketch is written compiles any sketch.

**Sketches to come with it**, from the owner's own projects on this computer and from the
examples of the Arduino ESP32 core: Blink; a button and `Serial`; `analogRead` and PWM; an OLED
on I2C (his BotEyes); Wi-Fi scan; station that asks a time server; **a web page that
switches an LED** (and a captive portal); MQTT with a DHT22; **ESP-NOW
ping** between two boards; BLE UART and a BLE beacon; a Zigbee light and its switch; deep
sleep with a wake-up pin; **LoRa SX1278 point to point**; **GPS** read-out;
**MPU6050**; WS2812B.

**A module from scratch.** The bare chips (ESP32-S3FH4R2 in QFN56, and the rest) come in
through way D with what Kislap knows about bringing them up: the 3.3 V supply and its
capacitors on every supply pin, the 40 MHz crystal and its two capacitors, EN held up
through a resistor with a capacitor to ground, the strapping pins as they must be at the
start, the flash (inside the FH4R2), USB D+ and D- to the Type-C socket with its two 5.1 k
resistors, the regulator (AP2112 / RT9013), the ESD chip (USBLC6-2), the battery charger
(LTC4054) and protector (DW01A + FS8205A), and the antenna with its matching parts, which the
radio bench already works out. The chip says, pin by pin, what it still waits for; when
nothing is missing it starts, and runs a sketch as its board would. That is the owner's own
ESP32-S3 board, part for part, from the list of what he has.

## 12. Everything in KiCad's library `S5`

KiCad 10 is on this computer with **22,860 symbols in 223 libraries** (the largest: linear
regulators 1,629, isolated DC-DC 1,162, switching regulators 1,069, diodes 763, FETs 608,
`Device` 536, ATmega 440, op-amps 434, isolators 431, BJTs 391, and every STM32, PIC, MSP430).

- **What comes in**: for every symbol its name, what it is, its keywords, the link to its
  datasheet, its footprint, its drawing, and every pin with its number, its name and what
  kind it is (input, output, power, open collector, passive...). A tool
  (`tools/make_kicad_index.py`) reads KiCad's files and packs them into one file inside
  Kislap (a few MB). Students need not have KiCad.
- **The licence**: KiCad's libraries are under CC-BY-SA 4.0, with leave to use them in
  designs freely. Kislap carries them on with their names, says where they are from in
  About, and offers its packed copy under the same licence.
- **In the application**: a window to search all of it ("lm358", "esp32", "buck 3 A"), see
  the symbol and its pins, and put it on the canvas. It is wired like any part. In 3D it has
  the case its footprint names (DIP-8, SOIC-8, SOT-23-5, QFN-56, TO-220...).
- **What it does when the circuit runs**: Kislap looks for a model to bind:
  1. the part itself, by its number (the tables of sections 3 to 5);
  2. its family, with typical numbers and the words "typical values, not this part's
     own" (any op-amp of `Amplifier_Operational`, any diode of `Diode`, any fixed regulator
     whose name ends in its voltage, any 74xx by its number);
  3. nothing: the part is drawn, wired and **checked** (a supply pin without a supply, two
     outputs on one wire, an input left open), and its panel says: "Kislap has no model of
     this part yet. It is in the circuit and does nothing."
- **Out again**: the circuit as a KiCad netlist, and in time as a `.kicad_sch`, to go on to a
  board in KiCad.

## 13. The stages

Each stage ends with: every test passing, the audit of the lessons with nothing wrong, the
installer built and tried. Nothing goes to the website until the owner says so.

| Stage | What | Roughly how many parts |
| --- | --- | --- |
| **S1** | The choice of kinds put in sight for every part that has kinds. Kinds of resistor, capacitor and coil with what each changes; ferrite bead. More diodes, Zeners, transistors, MOSFETs, op-amps, LED colours, crystals. "Parts as they are bought" (tolerance). | 12 kinds of capacitor, 7 of resistor, 7 of coil; about 180 part numbers |
| **S2** | Units that behave, first batch: regulators and references, 555, comparators, relay, bridge rectifier, RGB and bicolour LED, 7-segment, transformer, fuse, kinds of switch and of battery, JFET, SCR and TRIAC, optocoupler, speaker and microphone, connectors. | about 120 |
| **S3** | Logic (74HC, CD4000), data converters, the logic analyser; modules, first batch: the 37 of the kit, DHT11/22, DS18B20, HC-SR04, PIR, MPU6050, ADXL335, BH1750, ACS712, DS3231, LCD 1602 / 2004, keypad, joystick, encoder, IR remote, relay modules, L298N, ULN2003 + stepper, SG90, power modules. Uno and Pro Mini. | about 150 |
| **S4** | Modules, second batch: every display, nRF24L01, LoRa, HC-05, HC-12, 433 MHz, GPS, RFID, SD card, INA219, HX711, PCA9685, DFPlayer, and a radio link between two modules of a circuit. Mega 2560. | about 120 |
| **S5** | Everything in KiCad's library, with the binding of models by number and by family, and the checks. FM and SDR-on-a-chip receivers, DDS, the rest of sections 2 to 6. | 22,860 symbols |
| **S6** | The ESP family: the emulator, Kislap's Arduino system for it, the boards and bare chips, Wi-Fi, ESP-NOW, Bluetooth LE, Zigbee, the phone, the router, the broker, the hub; the sketches of 11; a module from scratch. | 12 chips, about 40 boards and modules |
| **S7** | SDR as an instrument, Pico and STM32, the lessons for all of it spoken, the films. | |

Since 8 December 2026 there is one Kislap (`docs/NEXT.md`, "One Kislap, a home page, and
the Store"): **0.1.5** is 0.1.0 with its faults mended, open to everybody, and with it S1, as
much of S2 as is finished, and the ESP32 as far as it has come, which open for the members
of the Arcade Club. What each later stage adds is the club's when it comes. What is not
finished is not shown as if it were.

## 14. The audit of 8 December 2026, and three stages that are new

He asked: "check if we missed any component", and named motors (TT, N20, servos, brushless
for drones and planes), a section for 3D designs, a section for boards, and radios (SDR,
LoRa, nRF24L01, a walkie-talkie). The ledger above was read against that, and against the
159 libraries his Arduino IDE has installed, which is a fair picture of what a student here
reaches for.

**Already in the ledger, each with its stage:** every motor he named (section 6), every
driver (8.6), nRF24L01+, LoRa and SDR (section 9), the displays, the sensors of 8.2 to 8.5,
KiCad's library (section 12). None of them was in the application then except the
MPU-6050; the motors with brushes came with 0.1.8, five of the drivers and the servos
with 0.1.9.

**Was not in the ledger, and is now:**

| What | Why | Stage |
| --- | --- | --- |
| APA102 / DotStar strips | he has the library; the two-wire kin of the WS2812B | `S3` |
| DRV2605L haptic driver, vibration motors with it | he has the library | `S4` |
| **SA818 / DRA818** | the module walkie-talkies are built from: FM voice on VHF or UHF, set over a serial port | `A4` |
| INMP441 and MAX98357A as a pair | sound in and out over I2S: a voice over nRF24 or LoRa | `A4` |
| Wheel encoders (the slotted disc of the TT motor with its fork sensor, the magnet of the N20) | a robot that knows how far it went | `M1` |
| Propellers (1045, 5045, 8045) by thrust and torque; frames; LiPo 2S to 4S with what they sag | drones and planes | `M5` |
| Flight parts: a barometer (BMP280) and a compass (QMC5883L) beside the MPU-6050, a GPS, a receiver that gives pulses (PPM, SBUS) | a flight controller a student writes | `M5`, `W3` |
| Designs of one's own: STL, OBJ, 3MF | the workshop | `W1` |
| A footprint for every part | the board | `B1` |

**The three stages that are new** stand in `docs/NEXT.md` with their steps: **M**, things that
move; **W**, the workshop for designs in 3D; **B**, the board. **A**, the air, is section 9
of this ledger with its steps set out; SDR moves from `S7` to `A5`.

**What each thing that moves is, in figures.** These are the usual figures of what the shops
sell. Makes differ: each is checked against a datasheet, or against a part on the bench,
when it is put in. That is said in the application too.

| Part | Supply | Unloaded | Held still | What else |
| --- | --- | --- | --- | --- |
| 130 toy motor | 3 V | about 12,000 rpm, 0.2 A | about 2 A | no gears |
| TT gear motor, 1:48 (yellow) | 3 to 6 V | about 200 rpm at 6 V, 0.15 A | about 1 A, 0.8 kg cm | two shafts; 1:120 is the slow one |
| N20 gear motor | 6 V (3 and 12 V too) | 30:1 about 1000 rpm, 100:1 about 300, 298:1 about 100; 40 mA | 0.4 to 1.6 A | a magnet encoder on some |
| SG90 servo | 4.8 to 6 V | 0.1 s for 60 degrees | about 0.65 A, 1.8 kg cm | 500 to 2400 µs at 50 Hz, 180 degrees |
| MG90S | 4.8 to 6 V | 0.1 s for 60 degrees | about 0.8 A, 2.2 kg cm | metal gears |
| MG996R | 4.8 to 7.2 V | 0.17 s for 60 degrees | about 2.5 A, 11 kg cm | its current resets a board that shares its supply |
| 28BYJ-48 with ULN2003 | 5 V | 4096 half steps to a turn (64 by about 63.7); about 15 rpm at most | about 0.1 A a winding, 50 Ω | one winding in four is on |
| NEMA 17 (17HS4401) with A4988 | 12 to 24 V | 200 steps to a turn, 1.8 degrees | 1.7 A a winding, 1.5 Ω, 2.8 mH, 40 N cm | microsteps to 1/16; DRV8825 to 1/32 |
| A2212 1000 kV with a 30 A ESC | LiPo 3S, 11.1 V | about 1000 rpm for each volt | 12 to 15 A with a 1045 propeller, about 0.8 kg of thrust | pulses of 1000 to 2000 µs; it must be armed |

| Driver | Kind | Supply | Current | What it drops |
| --- | --- | --- | --- | --- |
| L298N module | two bridges of bipolar transistors | 5 to 35 V | 2 A each | 1.8 to 3.2 V: a 6 V motor sees 4 |
| L293D | two bridges, diodes inside | 4.5 to 36 V | 0.6 A each | about 2.6 V |
| TB6612FNG | two bridges of MOSFETs | 2.5 to 13.5 V | 1.2 A each, 3.2 A for a moment | about 0.5 Ω in all |
| DRV8833 | two bridges of MOSFETs | 2.7 to 10.8 V | 1.5 A each | about 0.36 Ω in all |
| MX1508 | two bridges of MOSFETs | 2 to 10 V | 1.5 A each | small |
| ULN2003A | seven Darlingtons to ground | to 50 V | 0.5 A each | about 1 V |
| A4988, DRV8825 | a stepper by STEP and DIR | 8 to 35 V, 8.2 to 45 V | 2 A, 2.5 A a winding | the limit is set by a small potentiometer |
| PCA9685 | sixteen pulses over the two-wire bus | 2.3 to 5.5 V | servos have their own supply | 12 bits, 24 to 1526 Hz |
