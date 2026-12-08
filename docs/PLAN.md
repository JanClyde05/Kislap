# Plan

What Kislap is meant to become, what was decided, and what is done. Last brought up to date
on 2026-12-06, after the first milestone and three passes over it.

## What was asked

In the owner's words, shortened: an LTspice-like application in Rust with a better interface
than KiCad, where the schematic can be switched to the real components in 3D and seen working;
with multimeters, oscilloscopes and more to connect; with the formulas to use and help in
reading signals; with microcontrollers such as the ESP32-S3 SuperMini and a small IDE to
program them in C, Python or Rust; with parts generated from a datasheet or a link; with
thermal imaging; and with modules that can be built from the chip up (the S3 chip alone, the
WROOM module, the whole ESP32 family). For JIECEP - CSU students, to build and try circuits
without spending anything. Built by the owner and the assistant; in Rust wherever Rust can do it.

Asked for later, and where each stands:

| Asked for | Stands |
|---|---|
| Many more components, as in the libraries of KiCad, LTspice and Multisim; known ICs | A library by part number is in (63 semiconductors and 10 op-amps). The libraries of LTspice and Multisim are their makers' property and cannot be taken over; KiCad's can be read (phase 6). More kinds of part: phase 2 |
| Antennas (the Johanson chip antenna, small and big coax, Yagi-Uda), LoRa, nRF24L01, the Smith chart | Done: the radio bench |
| Radio circuits to learn from | An AM crystal radio is in; more in phase 2 |
| Practice problems as in Boylestad's *Electronic Devices and Circuit Theory* | 43 problems of our own in the order of that course, each run in the simulator by a test and each with a lesson that works one like it. The book's problems are its publisher's and are not copied |
| Sounds, an opening, an animated credit, a link to the creator's Facebook page | Done |
| Fills the screen, its own exit, saving with a folder of the user's choice | Done |
| Voiced videos and lessons, for those who learn by watching | Thirty-three lessons to watch are in: a drawing that moves explains the idea, then the application operates itself, and a recorded voice says what is happening. Any lesson can be made into a film for YouTube (`tools/make_films.py`, each far under fifteen minutes), with its title, description, chapters and tags in `docs/videos/YOUTUBE.md` |
| The voice of the RAMS video | Done: Kokoro, voice `af_heart` |
| The word Kislap said the Tagalog way | Done in the recordings: /kɪsˈlap/; a recogniser set to Tagalog hears "Kislap" |
| A more stunning opening, with the mark still flying to its corner | Done, twice: a circuit draws itself across the screen from the mark; then (2026-12-06) motes that gather before the spark, a second circuit behind the first for depth, and a ring of light that wipes it away and lets the application in. The second of work that used to be lost out of its beginning now happens before it, in the dark |
| A radio bench that does not confuse | Done: it opens as Simple, with numbered things to do; Everything is one click away. Seven lessons to watch explain radio from nothing, two of them one click away on the bench itself |
| Lessons that go slower, with drawings and animation in them, and many more of them (2026-12-06) | Done: the voice speaks more slowly, the hands wait for it, a lesson can wait after every step and say a step again; seventeen drawings that move; thirty-three lessons on four shelves of a Watch page |
| Lessons for the practice problems, with formulas and direction | Done: every problem has a lesson that works one like it out on a sheet beside the circuit, checks it with the circuit, and then opens the problem |
| A lesson offered when a part is clicked or about to be placed | Done: every part that can be placed has one, and a test says so |
| Clicks on the top bar that did nothing while the Watch page was open; another sound for the opening (2026-12-06, the eighth message) | Done: a press on the top bar closes the page and does what was pressed; the opening has a spark, a rising hum, a click for each chip and a chime |
| Graphics that point: a box of light round the term of a formula | Done: formulas, tables, rows of kinds and sums are drawn from data, and the piece being spoken of has the box |
| Many lessons for every part: concepts, kinds, how to pick, how to apply, sums done | Done: twenty on the Parts shelf, three on the instruments; every part, example, exercise and antenna lists its lessons |
| Radio in full: SWR, return loss, impedance, matching by hand on the Smith chart, each antenna designed by hand, communications as a subject | Done: nine lessons by hand, six on antennas, ten on communications |
| Matching by oneself, only sizes that are sold, a cleaner radio bench, the antenna in 3D, the wave leaving it | Done: Match it yourself with a coach, Only sizes that are sold, lessons one click from every word, the bench in 3D with the pattern and the waves |
| Surface-mount parts, to design PCB antennas with | Done for two-legged parts (0402 to 2512) and in the 3D radio bench; a lesson on antennas on a board. No PCB layout: phase 3 |
| More parts, instruments and the modules people use (OLED, sensors, infrared), and lessons with a voice that build each module step by step | Begun: a light sensor and a thermistor, and two modules built step by step (night light, thermometer). Infrared and the OLED: phase 7 |
| Microcontrollers, IoT with ESP32 boards, OLED and LCD displays | Phases 3, 4 and 7 |
| Phone boards and repair lessons, as on iFixit | Phase 8, with what the licences allow |
| A section for building a PC | Parked: see the end |
| Not flagged as malware; a set-up file; a website on Netlify | Phase 9. A first set-up zip and a first page are there; signing is by the Microsoft Store, since the licence forbids selling |

## Decisions

| Question | Decision | Why |
|---|---|---|
| Who is it for | JIECEP - CSU students | The owner said so. It sets the priorities: clear over complete, free of cost, runs on a modest laptop. |
| Platform | Windows desktop first | The laptop it is built on, and most likely the members' own. Nothing in the code is tied to Windows: `egui` and `wgpu` also run on Linux, macOS and in a browser, so those stay possible. |
| Graphics interface | Direct3D 12 first, then Vulkan, then OpenGL | Checked on this laptop: all three draw the same picture. The Vulkan drivers crashed once on closing the program, and the Intel one again when it was asked for by name; Direct3D 12 has not in more than thirty runs. `eframe` leaves Direct3D 12 out by default, so it is switched on in `Cargo.toml`. |
| Language | Rust for everything so far | Asked for. The one place where another program is proposed is the processor of a microcontroller (phase 3); that is the owner's call. |
| Engine | Our own, not ngspice | Live interaction needs a solver that can be stepped, changed and restarted from the interface thread's commands. It is checked against closed-form answers; checking it against ngspice as well is a later step. |
| Interface library | `egui` 0.31 with `wgpu` 24, on purpose not the newest (0.38 / 31) | These are the versions whose programming interface was known for certain, which mattered for getting a large first version right. Moving up is ordinary upkeep and has no user-visible effect. |
| 3D models | Made in code | No files to find, license or download, and each model can follow its part: a resistor's bands are its value. |
| Name | Kislap, a working title | To be confirmed by the owner. |
| Look | The owner's own design language: zinc black, white type, one accent (amber), Plus Jakarta Sans with JetBrains Mono, no decoration | He asked for it after the first version, which used the navy and gold of the JIECEP emblem with gradients and glows and looked machine-made. RAMS and VIBE, his own applications, were the model; the rules are in `docs/DESIGN.md`. |
| Credit | Jan Clyde Talosig is named as the creator, in the application and in its files | The owner asked for it, as something to leave to the students who use it after him. Where it shows is listed in `docs/DESIGN.md`. |
| Voice | Recorded ahead of time with Kokoro in the voice `af_heart`, built into the program | The owner chose it: it is the voice of his RAMS video. He heard the first voice (Piper with LJ Speech) and did not like it. Kokoro is free, runs on the PC and needs no account |
| Sound | Follows the speakers Windows plays through, and says which they are | The owner heard nothing at first: the sound went where Windows had sent it when the application started, not to the headphones he put in afterwards |
| The code open to all | Yes: the code goes to a GitHub repository, which the owner does not hand round for now | His decision, 2026-12-06 |
| The licence | PolyForm Noncommercial 1.0.0: free to use, change and hand on where no money is earned; never sold | His decision, 2026-12-07: "they should not sell Kislap at all cost. It is free." It is not open source in the strict sense, which would have to allow selling. See phase 9 |
| Microcontrollers | Real firmware, not boards that run a small script | His decision, 2026-12-06: phase 4 as written |
| Lessons to watch | The application operating itself, not films | A lesson is checked by the same tests as everything else, stays right when the interface changes, takes 22 MB for thirty-one minutes of voice, and leaves the user with what it built. A film is made by recording one (phase 9) |
| A worked lesson uses other numbers than its problem | The twin of the problem: same circuit, other values | A lesson that gave the answer away would leave nothing to practise. A test checks that the number each lesson arrives at is what its circuit does, and that it is not the problem's own |
| Other people's work | Nothing copied: no vendor libraries, no textbook problems, no repair guides | Their licences do not allow it, and a student's free tool should not start with a debt |
| Mark | A dash, a dot, a dash | K in Morse code, a spark between two contacts, a junction on a wire. His RAMS logo is the name in Morse; this is in the same family. To be confirmed by the owner. |

## Phases

### 1. The live lab: done

Schematic editor, live simulation, oscilloscope, learn panel, 3D view, thermal view, eight
examples, tests. See `README.md` for what is in it and `CONTEXT.md` for how it was checked.

A second pass, the same day, was about the look and about beginners: a new palette, type and
mark; a welcome screen with the examples; plain words for every part; a hint for the next
step at all times; figures and pictures in the learn panel; feedback in motion; names that
keep clear of each other on the schematic and on the board; part numbers on the 3D parts.

A third pass, on 2026-12-05 and 06, made it an application to hand out and to learn from:
it fills the screen and has its own File menu, saving, folder and exit; it has sounds, an
opening and an About window with the creator's name keyed in from Morse; a library of parts
by number; an AM radio to tune; fourteen practice problems; the radio bench with the Smith
chart; and lessons to watch with a voice.

A fourth pass, on 2026-12-06, was about being understood. The owner said he still did not
understand the radio part or the screen, that the lessons went too fast and that the
practice problems had none. Since then: drawings that move (`figures.rs`) explain an idea
before the application shows it; the lessons are slower and can wait; there are thirty-three
of them on a Watch page with a picture for each; every practice problem has a worked lesson;
every part offers its lesson; the radio has a course of seven that starts from nothing; and
the opening was done again.

A fifth pass, the same day, was about teaching the whole subject and not only the program.
The owner asked for many lessons for every part, a full course in radio by hand, antennas
designed by hand, communications as a subject, a bench where he matches by himself, the
antenna in 3D with its wave, and surface-mount parts. Since then: eighty-three lessons on
ten shelves; drawings that are made from data and that point (a box of light round the
piece being spoken of); lessons listed beside every part, example, exercise and antenna;
*Match it yourself* and *Only sizes that are sold* on the radio bench; the bench in 3D with
the pattern as a cloud and the wave as ripples; two-legged parts as chips from 0402 to
2512; a light sensor and a thermistor; and the first two modules to build.

### 2. A fuller bench

- A multimeter with probes to hold on any two points (the voltmeter and ammeter parts are in),
  a second generator, a bench supply with a current limit, a logic analyser.
- Scope: cursors, a choice of trigger channel and edge, X-Y mode, a spectrum (FFT).
- Analyses over a whole run instead of live: frequency response (Bode plot), sweep of a value,
  tolerances (Monte Carlo).
- Parts: 555 timer, voltage regulators (7805, LM317, AMS1117), relay, motor, buzzer, seven
  segment display, logic gates, transformer, crystal, fuse, lamp.
- Editor: copy and paste, net labels, wires that reroute, sheets within sheets.
- A breadboard view next to the board view.

### 3. Modules, from the chip up

What the owner asked not to forget. A circuit can be saved as a module: it gets pins, a
symbol, and its own small board in 3D, and can then be placed in other circuits like any
part. Three levels of the same family follow from that:

1. **The chip**: ESP32-S3 in its QFN package, with every pin.
2. **The module**: the chip with its flash, crystal, antenna and decoupling, as ESP32-S3-WROOM
   or -MINI; built in Kislap from the chip, by the reference design.
3. **The board**: the module with regulator, USB and buttons, as the SuperMini or a DevKitC.

Students can open each level, see why every part is there, and build their own. The work is:
sheets within sheets in the editor (from phase 2), a netlist that flattens them, a module
editor for pins and outline, and 3D models for SMD packages. Of those, the two-legged chips
(0402 to 2512) and SOT-23 are in; the radio bench's 3D view has a QFN for the radio, drawn
for that view only.

### 4. Microcontrollers

Running real firmware against the simulated circuit.

- **The hard part is known.** Espressif's QEMU runs the ESP32-S3 processor but does not
  emulate its GPIO, ADC, PWM, I2C or SPI; Wokwi's simulator is closed. The peripherals have to
  be written here, in Rust, and tied to the analog solver: a pin is an output stage with
  resistance, an input with thresholds and protection diodes, an ADC that samples a node.
- **The processor itself** is the open decision. Either QEMU runs it as a helper program
  (works soonest; QEMU is C and GPL, so it stays a separate program), or an emulator is
  written in Rust (all Rust; months of work for Xtensa, much less for the RISC-V ESP32-C3,
  which has near-identical peripherals and could come first).
- **The small IDE**: an editor, build, upload to the simulated chip, serial monitor. It wraps
  the real toolchains instead of replacing them: Arduino and ESP-IDF for C and C++, `espup`
  for Rust (already installed on the owner's laptop), MicroPython firmware for Python.
  Because the simulated chip runs the compiled program, the language makes no difference.
- Expect it to run slower than real time when the analog circuit is busy.

### 5. Parts from datasheets

A link or a PDF becomes a part: identify it, read the values with the page each came from,
fill the model of its class, add the module's own circuit, draw the symbol and the 3D model,
and run a test bench that checks the result against the datasheet. The owner reviews it.

It gives a part that matches the datasheet's typical values, with every gap marked; a
datasheet does not contain a part's full behaviour. Works for analog parts and simple modules
(the ADXL335 module the owner named is a good first case); complex digital chips need
hand-checked models, and microcontrollers cannot be made this way.

This phase needs a language model to read datasheets, so it needs either a network service
or a model on the PC. Which, and who pays if anything costs, is for the owner to decide.

### 6. Depth

Model accuracy (body diodes, capacitor losses, temperature dependence), checking against
ngspice, heat spreading across the board, sharing circuits through the JIECEP site.

Reading KiCad's symbol and footprint libraries, so that any part KiCad knows can be drawn
here. Its libraries are under CC BY-SA 4.0 with an exception for designs made with them:
reading them from a user's own KiCad is free of conditions; shipping a copy with Kislap would
need their attribution and the same licence for that copy. A symbol is not a model: a part
only simulates once it has one (phases 2 and 5).

On the radio bench: more than two parts in a match (the pi network Espressif asks for),
measured antennas from files a network analyser writes (Touchstone), a second chart for parts
to ground, and what a LoRa or nRF24 packet looks like in time and in frequency.

### 7. Boards, displays and the internet of things

What a student building an IoT project needs around the microcontroller of phase 4: boards
as parts (ESP32-S3 SuperMini, DevKitC, the Ra-02 and nRF24L01+ modules, sensors such as the
MPU-6050), displays that show what the program draws (SSD1306 OLED over I2C, HD44780
character LCD, a WS2812B strip), and a stand-in for the network, so that a simulated board
can publish to something.

The owner has chosen real firmware over boards that run a small script: phase 4 comes
first, and a display then shows what an unchanged Arduino sketch draws.

**Modules to build, with a lesson for each.** What the owner asked for on 2026-12-06: the
modules people buy, built here from their parts, each with a lesson to watch (and its film)
that goes from the idea through the sums to the finished module. The ones that need no
microcontroller come first, because they can be done now:

1. **Done:** a night light (an LDR, a transistor, an LED: the example `night`, the lesson
   `night-light`) and a thermometer (a thermistor in a divider: `thermo`, `thermometer`).
   The LDR and the thermistor are parts with the light or the temperature as a slider.
2. An infrared obstacle sensor (the FC-51 kind): an infrared LED, a photodiode, an LM393
   comparator, a trimmer for the threshold, an indicator LED. Needs what the simulator does
   not have yet: light that goes from one part to another (how much of the LED's light the
   photodiode sees, set by a slider for the obstacle), and a comparator with an
   open-collector output.
3. An infrared remote receiver (the TSOP kind) and the 38 kHz carrier it listens for.
4. A sound sensor with an electret microphone and an amplifier.

Then, with phase 4: an OLED display on I2C, the MPU-6050, a WS2812B strip.

### 8. The repair bench

A board with a fault, a multimeter, a bench supply and a thermal camera: find it. The fault
is one that happens (a shorted capacitor on a supply rail, a dead regulator, a cracked joint,
a blown fuse), and the lesson is the method: look, measure the rails, follow the heat, change
one part.

What the licences allow decides the boards. iFixit's guides are under CC BY-NC-SA 3.0: they
can be linked and learnt from, and quoting them would put that licence on the part quoted.
Schematics of ordinary phones are not published by their makers and are not ours to use. The
phones with published schematics are few: the PinePhone and PinePhone Pro, the Librem 5, and
partly the Fairphone; each has its own terms to read first. So the first repair lessons are
on boards made here (a phone charger, a power bank with the DW01A and FS8205A the owner
has, an ESP32 board), and an open-hardware phone comes after its licence is read.

### 9. Getting it to people

- **A set-up file: a first one is there.** `tools\make_setup.ps1` makes
  `dist\Kislap-Setup.zip`: the program, *Install Kislap* (a script that copies it to the
  user's own Programs folder, makes the Start menu and desktop shortcuts and an entry in
  "Installed apps" with its uninstaller; no administrator) and a note to read first. It was
  tried into a scratch folder, not on a second computer. It is not an MSI and not signed:
  the `.kislap` file type and a signed installer (MSIX, or Inno Setup once it is on the
  laptop) are still to do.
- **Not being warned about.** Windows warns about any program it has not seen from a known
  publisher; this is about reputation, not about anything in the file. The ways out, by cost:
  the Microsoft Store (registration is free for individuals; a Store app is not warned
  about); SignPath Foundation, which signs open-source projects for free, if Kislap is made
  open source; a certificate for open-source developers from Certum, about 69 euros a year;
  Azure Artifact Signing, about 10 dollars a month, and at the time of writing not offered to
  individuals in the Philippines. Until one of these: keep the version information and icon
  the file already has, do not pack or compress the executable, and report a wrong verdict to
  Microsoft Security Intelligence when one appears.
- **A website: a first page is there.** `site\index.html` is one page in the look of the
  application: what it does, with pictures, the ten shelves of lessons, the download and
  who made it. `tools\make_site.ps1` fills the folder with its pictures, fonts and the
  set-up zip; the folder is then dragged on to Netlify (it needs the owner's account). It
  was looked at in a browser at one width. Still to do: the films, once they are on
  YouTube, and a page for each shelf.
- **Films: done.** `tools/make_films.py` has the application film every lesson (it counts
  its own time while it does, so the film is the same on any computer) and writes the films,
  their captions, thumbnails and what to tell YouTube. A lesson without facts written for it
  by hand gets them from the lesson itself. Every lesson is one to two and a half minutes,
  far under the fifteen that YouTube allows an account that is not verified.
- **The licence: decided.** The owner wanted the code public and Kislap kept from being
  sold. An open-source licence (MIT, Apache, GPL) lets anyone build, hand on and sell the
  program, and only such a licence qualifies for free signing by SignPath. On 7 December 2026
  he chose: "they should not sell Kislap at all cost. It is free." `LICENSE` is therefore
  the PolyForm Noncommercial License 1.0.0: anyone may use, change and hand on Kislap where
  no money is earned, and nobody may sell it. That is "source available", not open source,
  so the free signing of SignPath falls away and the Microsoft Store is the free way.
- **More lessons to watch.** Every part, example, exercise and antenna now has lessons.
  The ones that are missing wait for what they would show: more modules (phase 7), the
  microcontroller (phase 4), a spectrum on the scope (phase 2). The fifty lessons of the
  fifth pass are to be filmed. And more than one voice: Tagalog needs a voice that speaks
  it, and no free one of that kind was found yet.

### Parked: building a PC

Choosing and fitting the parts of a desktop computer is its own subject, with its own 3D
models and no circuit simulation behind it. It would be a second application inside this
one. Not started and not planned until the owner says it is worth more than the phases above.

## Order

Phase 2 and 3 need no decision from outside. Phase 4 needs the decision about the processor,
phase 5 the one about the language model, phase 7 the one between scripted boards and real
firmware, phase 9 the one about open source, which decides how it is signed. Each phase
leaves a program that is usable on its own.
