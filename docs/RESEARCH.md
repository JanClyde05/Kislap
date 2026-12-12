# What is not done, what the limits are, and what was looked up for the next update

Written on 2026-12-07 (about noon), at the owner's word: "what is not done yet, what are the
limitations currently, check, research things for them, so we can get the new update".
`docs/NEXT.md` stays the list to work from and `docs/PARTS.md` the ledger of parts. This file
adds three things: what was found by reading the code today, the limits in one place, and
what a search of the web gave for each thing that stands in the way.

## 0. How this was checked

- Read: `README.md`, `CONTEXT.md`, `docs/NEXT.md`, `docs/PARTS.md`, `docs/PLAN.md`, and the
  code of the six crates (96 Rust files, 82,302 lines).
- Run: `cargo test --release --workspace --target-dir target-next`. **230 tests pass, none
  fail**: 139 of the application, 46 of the engine, 12 of the AVR chips, 10 of the ESP32,
  7 of the PICs, 15 of Kisla, 1 in the documentation.
- Not run: the 22 end-to-end tests (each opens a window) and `kislap --audit` (it plays
  every lesson). Nothing was built into `target`, nothing was packed, nothing was deployed.
- Nothing in the code or in the other documents was changed. This file is the only new one.
- What comes from the search is marked with its source. It was not tried here. Where a
  number has no datasheet behind it, it says "confirm".

## 1. Where things stand

| What | Version | Made |
| --- | --- | --- |
| `target/release/kislap.exe`, the one the owner runs | 0.1.0 | 7 Dec, 00:30 |
| `dist/Kislap-Setup.exe` and the copy on the website | 0.1.0, 95.2 MB | 7 Dec, 00:57 |
| `target-next/release/kislap.exe`, the work on 0.1.1 | 0.1.1, 125.7 MB | 7 Dec, 09:57 |

The build in `target-next` is newer than every source file, so it holds all of the work so
far: stage S1, the first part of S2, and stage E1 of the ESP32. It is not packed and it is
not on the website. `CONTEXT.md` and `README.md` do not describe 0.1.1 yet; the README still
says "no infrared pair, no display and no microcontroller" and "114 tests".

## 2. What is not done yet

### 2.1 Before 0.1.1 can be packed

1. **The rest of stage S2** (`docs/PARTS.md`): references (TL431, LM336, LM4040), the NE556,
   RGB and two-colour LEDs, the 7-segment display, switches that change over and the other
   kinds of switch, speaker and microphone, more relays (two contacts, reed, latching,
   solid-state), audio and pulse transformers, optocouplers with a logic or a TRIAC output,
   TVS, varistor, the resettable fuse, trimmers, the zero-ohm link, crystal cases and the
   ceramic resonator, connectors.
2. **Lessons for the parts of 0.1.1.** There are 114 lessons, the same 114 as in 0.1.0, all
   with a voice. The regulators, the 555, comparators, bridges, relays, transformers, fuses,
   JFETs, thyristors, optocouplers, lamps, the ESP32 boards and the motion sensor borrow the
   lessons of what they are made of (`tour.rs`, `lessons_for_part`, lines 198 to 226).
3. **The ESP32 beyond stage E1**: see 3.4.
4. **Checks that go with a release**: there is no end-to-end script for the ESP32 boards;
   no run of the audit of the lessons is written down after the ESP32 work; the README and
   `CONTEXT.md` are to be brought up to date.
5. **Packing**: build into `target` once the owner has closed the application, make the
   installer, install and remove it once. The website only at his word.

### 2.2 Stages that are not begun

| Stage | What | State |
| --- | --- | --- |
| S3 | Logic (74HC, CD4000), data converters, a logic analyser, the first modules (the KY kit, DHT11/22, DS18B20, HC-SR04, PIR, LCD 1602, keypad, L298N, stepper, SG90 ...), Uno and Pro Mini | not begun; only the MPU-6050 is in |
| S4 | Every display, nRF24L01, LoRa, HC-05, GPS, RFID, SD card, a radio link between two modules, Mega 2560 | not begun |
| S5 | KiCad's library (22,860 symbols) with models bound by number and by family | not begun |
| S6 | The whole ESP family with its radios, the phone, the router, the broker, the hub, a module from the bare chip | E1 only |
| S7 | SDR as an instrument, Pico, STM32, the lessons and films of all of it | not begun |

### 2.3 Carried over from 0.1.0

- The films of single lessons: 33 of 114, made from the lessons as they were.
- The installer is not signed. The code had no licence (it has one since 7 December: 4.3).
  There is no GitHub repository.
- **There is no version control at all**: no `.git` folder in `kislap` or above it. 82,000
  lines of work have no history and no copy elsewhere. See 4.3.
- PICs on a resistor and a capacitor for a clock; other PICs than the 16F877A and 16F84A.
- The owner's `stepperKeyLCD.c`: it waits for the LCD, the keypad and the stepper of S3.
- The applications use 82 of the 683 sections of the three books.
- `docs/PLAN.md`, phase 2: a multimeter with probes, a second generator, a bench supply with
  a current limit; on the scope cursors, a choice of trigger, X-Y and a spectrum; frequency
  response, a sweep of a value, Monte Carlo; copy and paste, net labels, wires that
  reroute, sheets within sheets; a breadboard view.
- Phase 3 (modules from the chip up), phase 5 (parts from datasheets), phase 8 (the repair
  bench). Building a PC is parked.
- On the radio bench: the board antenna of `pcbant.rs` is not on the bench itself; a match
  of more than two parts; antennas measured by a network analyser.
- A voice that speaks Tagalog.

## 3. The limits of what there is

### 3.1 The simulator
- Transient only. No frequency response, no noise, no Monte Carlo. Nothing in the code
  makes a spectrum (no FFT anywhere).
- The solver is dense (`kislap-sim/src/linalg.rs`): right for tens of unknowns. Its work
  grows with the cube of their number once a circuit has diodes or transistors in it, and
  every pin of a board is a source of its own. Boards of thirty pins, and later the chips of
  KiCad's library, will make it slow. See 4.10.
- The smallest step is a tenth of a millionth of a millionth of a second. A circuit that
  drives the step down there looks hung (found with a test, `docs/NEXT.md`).
- It was checked against circuits with a known answer, not against another simulator.
- Shown but not simulated: a coil that saturates, a battery that runs down, a ceramic
  capacitor that loses capacitance under voltage. The thermal view is an estimate.

### 3.2 The editor and the views
- No copy and paste, no net labels, no sheets within sheets. Wires stretch; they are not
  rerouted.
- The 3D board follows the schematic. It is not a PCB layout and not a breadboard.
- Surface-mount for two-legged parts only.

### 3.3 The instruments
- Voltmeter, ammeter and a scope of four channels. No cursors, no X-Y, no spectrum, no
  multimeter with probes, no logic analyser.

### 3.4 The ESP32 (stage E1), read from the code
- Three boards: ESP32-S3 SuperMini, ESP32-C3 SuperMini, ESP32 DevKit V1 (`esp.rs`). The chip
  knows six kinds (ESP32, S2, S3, C3, C6, H2); the C2, C5, C61, H4, P4 and the ESP8266 are
  not there.
- **No radio.** `World::radio` in `kislap-esp/src/machine.rs` answers -1 and nothing
  implements it. Kislap's core (`assets/esp/core`) has no `WiFi.h`, no `WebServer`, no
  `HTTPClient`, no ESP-NOW, no BLE, no Zigbee: a sketch that includes one of them finds
  nothing to compile against.
- On its two-wire buses only the MPU-6050 answers (`esplive.rs`, `Wires::i2c`). The OLED is
  not reachable from an ESP32. On the four-wire bus nothing answers: every byte reads 0xFF.
- Every chip of the family runs on one RISC-V processor at 80 million instructions a
  second. For the ESP32 and the S3 that is not the processor they have; the panel says so.
- **A student's own sketch needs the Arduino IDE with its "esp32" boards on the same PC**
  (`make.rs` looks for `riscv32-esp-elf-g++` there). Without it only the sketches that
  come with Kislap run (`assets/esp/sketches`).

### 3.5 The other chips
- AVR: the ATmega328P as a Nano, and the ATtiny85. No Uno, Pro Mini, Mega.
- PIC: the 16F877A and the 16F84A, with a crystal only. Set to RC, the chip says "Kislap
  does not do" that (`chips.rs`, line 329).

### 3.6 The radio bench
- A bench of its own at one frequency, not part of a circuit file. Antennas and cables are
  typical values. The 3D patterns are the textbook ones, not a field simulation.

### 3.7 Lessons and voice
- One voice, in English. The parts of 0.1.1 have no lessons of their own.

### 3.8 Handing it out
- Windows only, tried on one laptop (Windows 10, 1366 by 768).
- Not signed: Windows warns the first time.
- **Nobody is told of a new version.** The program has no network code at all, so a student
  with 0.1.0 learns of 0.1.1 only by visiting the website again.
- **Every update is the whole 95 MB again**, because the voice (104.3 MB of the 125.7 MB
  program) is inside the executable.
- **The download draws on the Netlify credits**: see 4.1.

### 3.9 What no check here can say
- How it sounds and how it moves; other computers than this one; the system dialogs.

## 4. What was looked up

### 4.1 The website, the credits and where the download should live

Netlify's plans by credits ([how credits work](https://docs.netlify.com/manage/accounts-and-billing/billing/billing-for-credit-based-plans/how-credits-work/),
[billing questions](https://docs.netlify.com/manage/accounts-and-billing/billing/billing-for-credit-based-plans/billing-faq-for-credit-based-plans/)):

| | Credits |
| --- | --- |
| The Free plan, a month (nothing is carried over) | 300 |
| A production deploy | 15 |
| Bandwidth, a GB | 20 |
| Web requests, per 10,000 | 2 |
| Deploy previews and branch deploys | free |

At 100 % every project of the account is paused and shows "Site not available" until the
next month. More credits cannot be bought on the Free plan.

The installer is served by Netlify itself (`site/index.html` links to
`downloads/Kislap-Setup.exe`), so it is bandwidth. One download of 95.2 MB is about 1.9
credits. A whole month of free credits is about 158 downloads and nothing else. If half of
them are left, as `docs/NEXT.md` notes, that is about 79 downloads, or 71 after one more
deploy. A full view of the film on the page (18.8 MB) is about 0.4. **One class that
downloads it can pause the site, and every other site of the account, for the rest of the
month.**

Where the file could live instead:

| Where | Limits | Note |
| --- | --- | --- |
| GitHub Releases | 2 GB a file | A private repository can have public releases. GitHub's page has said releases have no bandwidth limit; one answer named a soft limit of 100 GB a month, which is still about a thousand downloads |
| Cloudflare R2 | 10 GB kept free, no charge for what goes out | needs an account; confirm whether it asks for a card |
| Cloudflare Pages | 25 MiB a file | too small for the installer; the page and the film would fit |
| SourceForge | none named | for open-source projects |

What it means: put `Kislap-Setup.exe` in a GitHub release, change the three links in
`site/index.html` and what `tools/make_site.ps1` writes, and leave `site/downloads/` with
only `info.js`. A deploy then costs its 15 credits and a download costs none.

### 4.2 Signing: not being warned about

From Microsoft's own page on [code signing options](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options)
and the pages of each service:

| Way | Cost | Open to him | What it asks |
| --- | --- | --- | --- |
| **Microsoft Store, as an MSIX package** | free | yes: registration is free for individuals, the Philippines included, with an ID and a selfie | The Store signs the package, there is no SmartScreen warning, and the Store brings the updates. The licence of the code does not matter. Kislap has to be packed as MSIX (it is one file, which helps) and ask for `runFullTrust` with a reason. Certification takes up to three working days |
| Microsoft Store, as an EXE | free | yes | The installer stays on his own HTTPS address and he must sign it himself: no gain |
| **SignPath Foundation** | free | only with an OSI licence | A public repository, an OSI-approved licence, two-step sign-in, a written signing policy. The publisher shown is "SignPath Foundation" |
| Certum Open Source Code Signing, in the cloud | from 49 euros a year | yes, for an open-source project that earns nothing | No card reader with the cloud kind. Reputation still has to grow |
| Azure Artifact Signing | 9.99 dollars a month | **no**: individuals only in the USA and Canada | |
| An EV certificate | the dearest of them | yes | Since 2024 it no longer gives a reputation at once |

What it means: the Store with MSIX is the one free way that also lets him stay the only one
who puts Kislap out. SignPath is free too but only if the licence lets everybody hand
Kislap on. Until one of them: keep reporting a wrong verdict to Microsoft, as
`docs/PLAN.md` says.

### 4.3 Version control, the licence and GitHub

- First of all, before any more work: `git init` in `kislap`, add `/target-next` to
  `.gitignore` (it names `/target` only), commit, and push to a **private** GitHub
  repository. A first commit would hold 1,429 files and 148 MB; the largest is the film of
  the website at 18.8 MB, far under GitHub's 100 MB a file.
- With no licence file, a public repository may be looked at and forked on GitHub and
  nothing more ([GitHub on licensing](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository)).
- An OSI licence (MIT, Apache, GPL, MPL) cannot stop anybody from handing on builds. What
  can keep the name is a trademark policy: others would have to call theirs something else.
- "Source to read, not to hand on" has licences written for it:
  [PolyForm Strict 1.0.0](https://polyformproject.org/licenses/strict/1.0.0) (use for
  purposes that earn nothing; no handing on, no changes), PolyForm Noncommercial (handing on
  allowed where nothing is earned, so not "only me"). Neither is open source in the strict
  sense, and neither qualifies for SignPath.
- **What he chose** (7 December 2026, "they should not sell Kislap at all cost. It is
  free"): [PolyForm Noncommercial 1.0.0](https://polyformproject.org/licenses/noncommercial/1.0.0).
  It allows use, changes and handing on for any purpose that earns no money, names schools
  and public bodies as allowed however they are funded, and keeps his name on every copy
  through the `Required Notice:` line. It forbids every use that earns money, which is more
  than the selling alone: a company may not use Kislap at work without asking him. The
  licence that forbids only the selling is MIT with the
  [Commons Clause](https://commonsclause.com/); it is the other choice if he wants that.
  Every crate Kislap is built on is under a licence that allows either (checked with
  `cargo tree -f "{p} {l}"`: MIT, Apache-2.0, Zlib, BSD, ISC, Boost, Unicode; no GPL).

### 4.4 Letting people know of an update

There are three ways, from the least work to the most:

1. **No network code**: a line in the File menu, "Look for a newer version", opens
   `https://kislap-circuit-lab.netlify.app/?have=0.1.1` in the browser. The page already
   loads `downloads/info.js` with the version; a few lines of script there say "you have the
   newest" or "0.1.2 is out". Nothing new in the program, nothing for an antivirus to wonder at.
2. **Ask from inside**: fetch a small JSON over HTTPS (the crate `ureq` is the usual small
   one), compare the versions, offer the download, check its SHA-256, and run the installer
   with `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /RESTARTAPPLICATIONS`.
   The `AppId` of `tools/setup/kislap.iss` must stay the same from version to version.
3. **[Velopack](https://docs.velopack.io/)**: has a crate for Rust, installs for one user
   without an administrator, serves from any place that holds files (GitHub Releases too)
   and sends only what changed. It takes the place of Inno Setup.

Through the Store (4.2) updates come by themselves.

The size of an update is a thing of its own: 104 MB of voice is built into the program
(`voice_clips.rs`), so each new version is the whole 95 MB. Either Velopack's updates of
only what changed, or the voice as a file of its own beside the program, would bring an
update down to roughly what the code is, some 20 MB.

### 4.5 An ESP32 with radios: how others do it, and what fits Kislap

- **Wokwi** gives the firmware an access point named `Wokwi-GUEST` and a gateway to the
  internet, and simulates the Wi-Fi layer under the chip's own network stack. HTTP, MQTT
  and NTP work. It has no Bluetooth and no ESP-NOW
  ([Wokwi, Wi-Fi](https://docs.wokwi.com/guides/esp32-wifi)).
- **Espressif's QEMU** has no Wi-Fi and no Bluetooth: firmware reaches a network through an
  Ethernet controller ([its notes](https://github.com/espressif/esp-toolchain-docs/blob/main/qemu/README.md)).
- **`espressif/esp-emulator`** (found by the search, said to be out since May 2026): runs
  unchanged firmware of the ESP32, S3, C3, C5, C6, H2 and P4, with Wi-Fi, BLE and Thread
  reached through stubs and bridges. It is given out as ready programs, not as source, it
  is in beta, and it has no way to be built into another program
  ([repository](https://github.com/espressif/esp-emulator)). So it is something to compare
  Kislap against, not something to build Kislap on. Confirm before relying on any of this.
- **What the Arduino core 3.x offers a sketch**, which is the surface Kislap would write
  ([its libraries](https://github.com/espressif/arduino-esp32/tree/master/libraries)): `WiFi`
  (station, access point, scan), `NetworkClient`, `NetworkServer`, `NetworkUDP` (the old
  names `WiFiClient`, `WiFiServer`, `WiFiUDP` are kept), `WebServer`, `HTTPClient`,
  `ESPmDNS`, `ESP32_NOW.h` (`ESP_NOW_Class`, `ESP_NOW_Peer`, `ESP_NOW_Serial`), BLE
  (`BLEDevice`, `BLEServer`, `BLEService`, `BLECharacteristic`, `BLEAdvertising`, `BLEScan`,
  `BLEClient`), Zigbee on the C6 and H2 (`ZigbeeCore`, `ZigbeeEP`, `ZigbeeLight`,
  `ZigbeeSwitch`, `ZigbeeTempSensor`; coordinator, router, end device), `Preferences`.

What fits Kislap, as a proposal (not built, not tried): a sketch is compiled against
Kislap's own core, so a radio is a matter of the Arduino classes, not of the silicon. The
door is already there: call 80 (`KISLAP_RADIO`) and `World::radio`. Behind it, a small
network inside Kislap: a router as a part, addresses, streams between the boards of a
circuit, and a clock, a page that answers and a broker to stand for the internet, as
section 11 of `docs/PARTS.md` describes. Libraries that only use `Client` and `Stream`
(PubSubClient, ArduinoJson) would then run as they are; those that reach under Arduino
(AsyncTCP, ESPAsyncWebServer, NimBLE-Arduino) would not. A sensible order: the OLED and the
four-wire bus for the ESP32 first, then ESP-NOW (frames between two boards, the simplest),
then Wi-Fi with `WebServer` and the phone, then MQTT, then BLE, then Zigbee. Keep the
traffic inside the program at first: a real listening socket makes Windows ask the student
about the firewall (to confirm when built).

### 4.6 The compiler, for students who have no Arduino IDE

The RISC-V compiler alone is [Espressif's release](https://github.com/espressif/crosstool-NG/releases):
the newest named by the search is `esp-16.2.0_20261109`, about 341 MB to download for
Windows and over 1 GB unpacked. It is GPL version 3 with the runtime exception, so what it
compiles is free of it. The whole "esp32" package of the Arduino IDE is over 1 GB. So the
choice is between telling students to install the boards in the Arduino IDE (as now), and a
button in Kislap that fetches the compiler alone from Espressif's own page when it is first
wanted. Either way, more sketches that come ready with Kislap is what helps most students.

### 4.7 The modules of S3: what each says on its wire

Check each against its datasheet when its model is written. A star marks a number given
here from memory of the datasheet, not by the search.

| Module | What its model must do |
| --- | --- |
| DHT11, DHT22 | The host holds the line low (DHT11 more than 18 ms, DHT22 more than 1 ms) and lets go. The sensor answers 80 µs low, 80 µs high, then 40 bits: each 50 µs low, then high for 26 to 28 µs (a 0) or 70 µs (a 1). The fifth byte is the sum of the first four. DHT11: ±5 % and ±2 °C, once a second*. DHT22: ±2 % and ±0.5 °C, once in two seconds* ([DHT11](https://media.digikey.com/pdf/Data%20Sheets/Adafruit%20PDFs/DHT11_ProdManual.pdf), [AM2302](https://cdn-shop.adafruit.com/datasheets/Digital%20humidity%20and%20temperature%20sensor%20AM2302.pdf)) |
| DS18B20 | Reset: 480 µs low; presence: 60 to 240 µs low. A slot is 60 to 120 µs, read within 15 µs* of its start. Commands 0x33 read ROM, 0x55 match, 0xCC skip, 0x44 convert, 0xBE read the nine bytes*. A conversion at 12 bits takes up to 750 ms ([datasheet](https://www.analog.com/media/en/technical-documentation/data-sheets/DS18B20.pdf)) |
| HC-SR04 | A trigger of 10 µs, eight bursts at 40 kHz*, then echo high for 58 µs a centimetre. 2 to 400 cm; not more often than every 60 ms |
| LCD 1602 (HD44780) | Four-bit start-up sequence; a command takes 37 µs, clear and home 1.52 ms; line 1 at 0x00, line 2 at 0x40. The I2C backpack (PCF8574) is at 0x27 or 0x3F |
| SG90 | 50 Hz; a pulse of 500 to 2400 µs for 0 to 180° |
| 28BYJ-48 with ULN2003 | Gear ratio 63.68395 to 1: 2048 steps a turn is the round figure, about 2038 the exact one (4076 in half steps*) |
| Infrared remote (NEC) | 38 kHz; 9 ms on and 4.5 ms off to begin; each bit a mark of 562.5 µs, then 562.5 µs (a 0) or 1687.5 µs (a 1); 32 bits: address, its inverse, command, its inverse* |
| Keypad 4x4 | Rows driven one at a time, columns read; three keys held can show a fourth that is not, unless each key has a diode |

These are what `stepperKeyLCD.c` waits for as well: the LCD, the keypad and the stepper.

### 4.8 The rest of S2: numbers for the models

| Part | Numbers | Source |
| --- | --- | --- |
| TL431 | 2.495 V; 2 µA into its reference leg; regulates from 0.4 mA (1 mA at most needed); to 36 V and 100 mA; 0.2 Ω | [TI](https://www.ti.com/lit/ds/symlink/tl431.pdf) |
| LM4040 | fixed voltages; regulates from about 45 µA; 15 mA at most | [TI](https://www.ti.com/lit/ds/symlink/lm4040.pdf) |
| NE556 | two 555 in fourteen legs: the model of the 555 twice | [TI](https://www.ti.com/lit/ds/symlink/ne556.pdf) |
| RGB and two-colour LEDs | red about 2.0 V, green and blue about 3.0 V at 20 mA | confirm for the part chosen |
| 7-segment 5161AS / 5161BS | common cathode / common anode; legs 3 and 8 are the common | confirm |
| WS2812B (S3) | 3.5 to 5.3 V; a 0 is 0.4 µs high, a 1 is 0.8 µs high, of 1.25 µs; more than 50 µs low ends a frame | confirm |
| Resettable fuse RXEF050 | holds 0.5 A, trips at 1 A within 4 s, 72 V, 0.5 to 0.77 Ω, up to 1.17 Ω after a trip | [Littelfuse](https://www.littelfuse.com/products/fuses-overcurrent-protection/polyswitch-resettable-pptc-devices/radial-leaded-polyswitch-resettable-pptc-devices/rxef/rxef050) |
| Varistor 14D471K | 470 V at 1 mA; for 300 V AC; clamps at 775 V at 50 A | confirm |
| TVS SMBJ5.0A | stands 5.0 V; breaks down at 6.40 to 7.00 V (10 mA); clamps at 9.2 V at 65.3 A; 600 W | [Littelfuse](https://www.littelfuse.com/assetdocs/tvs-diodes-smbj-series-datasheet?assetguid=ba555e99-a12d-4f72-a0b6-86b06c67171e) |
| TVS SMBJ12A | stands 12 V; 13.3 to 14.7 V (1 mA); clamps at 19.9 V at 30.2 A | the same |
| USBLC6-2SC6 (the owner has it) | 5 V; breaks down from 6 V; 3.5 pF a line at most | ST's datasheet; confirm |
| Electret microphone CMA-4544PF-W | 3 V (to 10 V); 0.5 mA at most; -44 dB; 2.2 kΩ; 20 Hz to 20 kHz | [Same Sky](https://www.sameskydevices.com/product/resource/cma-4544pf-w.pdf) |
| Solid-state relay G3MB-202P | input 5 V into 440 Ω; on by 4 V, off at 1 V; 100 to 240 V AC, 0.1 to 2 A; switches at the zero crossing; leaks 1.5 mA; drops 1.6 V | [Omron](https://media.digikey.com/pdf/Data%20Sheets/Omron%20PDFs/G3MB.pdf) |
| Solid-state relay SSR-25DA | input 3 to 32 V DC (7.5 mA at 12 V); 24 to 380 V AC, 25 A; zero crossing; drops 1.6 V; leaks 3 mA | Fotek's page |
| MOC3021 / MOC3041 | TRIAC out; triggers by 15 mA; its LED 1.15 V; 400 V; holds from 100 µA. The 3041 waits for the zero crossing | confirm in onsemi's datasheet |
| 6N137 | 10 Mbit/s; open collector, needs its resistor and 0.1 µF; 6.3 to 15 mA into its LED | confirm |

Not found by the search, still to look up: a reed relay (SIP-1A05), a relay with two
contacts, the small audio transformer, the 8 Ω speaker.

### 4.9 A PIC without a crystal

- In RC mode the 16F877A and 16F84A take their clock from a resistor of 3 kΩ to 100 kΩ and
  a capacitor above 20 pF on OSC1, and give a quarter of it out on OSC2. The datasheets
  give a table and curves for it, not a formula, and say it differs from chip to chip
  ([PIC16F84A](https://ww1.microchip.com/downloads/en/DeviceDoc/35007b.pdf)). A model would
  read its frequency off that table.
- The easier gain is the chips that have an oscillator inside, which is why students use
  them without a crystal: the 16F628A (4 MHz and 48 kHz), the 12F675 (4 MHz, with its
  trim value at 0x3FF), the 16F887 (8 MHz, divided down by its IRCF bits, and 31 kHz). The
  oscillator bits of the 16F628A: 111 RC, 110 RC with the pin free, 101 inside with the
  clock out, 100 inside, 011 EC, 010 HS, 001 XT, 000 LP
  ([PIC16F628A](https://ww1.microchip.com/downloads/en/DeviceDoc/40044G.pdf)).

### 4.10 The solver: larger circuits, frequency response, a spectrum

- **Sparse instead of dense.** The crate `faer` (0.24.4, MIT) has a sparse LU with partial
  pivoting, with the pattern worked out once and the numbers put in again each time, and it
  does complex numbers ([its page](https://docs.rs/faer/latest/faer/sparse/linalg/lu/index.html)).
  `kislap-sim` has no dependencies, on purpose. So the choice is the owner's: take `faer`,
  or write a small sparse LU into the engine (the way SPICE has always done it).
- **Frequency response** is the same matrix with complex numbers, solved once a frequency
  round the point the circuit rests at. It needs a complex LU: `faer`, or the one of the
  engine made to take either kind of number.
- **A spectrum on the scope**: `rustfft` (6.4.1) or `realfft` (3.5.1), both plain Rust.
- **A second opinion for the tests**: `ngspice-rs` (0.4.0, BSD), said by the search to be
  ngspice written again in Rust with no program beside it. As a dependency of the tests
  only, it would let every example be compared with ngspice's answer, which `docs/PLAN.md`,
  phase 6, asks for. Confirm that it exists and builds before planning on it.

### 4.11 KiCad's library

The libraries are CC-BY-SA 4.0 with one exception: designs made with them are free of the
share-alike ([the licence](https://www.kicad.org/libraries/license/)). A packed copy of the
symbols inside Kislap is the library handed on, not a design: that copy stays CC-BY-SA 4.0
with its attribution, and the rest of Kislap is not touched by it. That is what section 12
of `docs/PARTS.md` already plans. The kinds of pin to carry over: input, output,
bidirectional, tri_state, passive, power_in, power_out, open_collector, open_emitter, free,
unspecified, no_connect.

### 4.12 A voice that speaks Tagalog

Kokoro, the voice of the lessons, does not speak it. Two free ones that run on the PC were
found:

| Voice | Licence | Note |
| --- | --- | --- |
| Meta MMS, `facebook/mms-tts-tgl` | CC BY-NC 4.0 | [its page](https://huggingface.co/facebook/mms-tts-tgl) |
| Piper, `tl_PH-filipino-medium` | CC BY-NC-SA 4.0 | said to be out since November 2026, 22.05 kHz, [its page](https://huggingface.co/IhorShevchuk/piper-voice-tl-filipino). Piper itself is GPL now, which does not matter: only what it said would be built in |

Both forbid earning with them. For a free application that is in order as long as Kislap
stays free; whether such a licence binds the sound that a voice makes is not settled, so
the voice should be named in the licences either way. How good they sound is for a
listener to say: make one lesson with each and let the owner hear them.

### 4.13 The interface library

Kislap is on egui 0.31.1 with wgpu 24. The newest are egui 0.38.0 and wgpu 30
([egui's changes](https://github.com/emilk/egui/blob/main/CHANGELOG.md)). No reason of
safety was found to move. What a move would touch: menus and pop-ups were written again in
0.32; in 0.34 `App::update` became `App::ui`, the panels changed, and the letters are
drawn by another library, so text may sit a little differently; wgpu is set up differently.
It is a pass of its own, with every picture looked at again, and not part of 0.1.1.

## 5. An order for the next update, as a proposal

1. Put the work under version control and on a private GitHub repository (4.3). An hour.
2. Finish the rest of S2 with the numbers of 4.8.
3. An end-to-end script for the ESP32 boards; the audit of the lessons; the README and
   `CONTEXT.md` brought up to date.
4. The lessons of the new parts: written, spoken (hours), heard by the recogniser.
5. Move the download off Netlify (4.1) and add "Look for a newer version" (4.4, the first way).
6. Pack 0.1.1; the website at the owner's word.
7. 0.1.2: S3 (logic, the LCD, the keypad, the stepper and with them `stepperKeyLCD.c`, the
   first modules with the numbers of 4.7, the Uno) and the next stage of the ESP32 (4.5).

## 6. What waits for the owner's word

1. ~~The licence, and with it the way of signing.~~ Decided on 7 December 2026: "they
   should not sell Kislap at all cost. It is free." `LICENSE` is PolyForm Noncommercial
   1.0.0 (4.3), so the signing is the Store with MSIX; SignPath is closed to it.
2. **Where the download lives**: GitHub Releases is the proposal.
3. **Whether 0.1.1 is packed as soon as S2 is whole**, or waits for the lessons of its parts.
4. **The ESP32's radios**: inside Kislap only (the proposal), or reaching the real internet.
5. **A Tagalog voice**: wanted now that two exist, under licences that forbid earning?
6. **The engine**: may it take a dependency (`faer`), or does it stay with none?

## 7. Looked up on 7 and 8 December 2026, for 0.1.5

What `docs/NEXT.md` ("Version 0.1.5, and the two Kislaps") rests on. Sources are named; what
was tried on this computer says so.

### 7.1 The Microsoft Store costs him nothing
- Since September 2025 an individual registers as a developer **for nothing** (it was about
  19 US dollars, once), with an identity document and a picture of the face, through
  storedeveloper.microsoft.com. No yearly fee. He did it on 8 December: "I am now an
  Individual Developer".
- Under "New product" the choice for Kislap is **MSIX or PWA app**: the Store signs an MSIX
  itself, so no certificate is bought. "EXE or MSI app" must be signed by a certificate of
  the publisher's own.
- **Package flights** give other packages to a **known user group**: a list of e-mail
  addresses of Microsoft accounts, 10,000 at the most. The application must have one
  submission published first (it may be hidden). Whoever is in the group gets the packages
  of the flight; everybody else the ordinary ones. On a desktop the update comes by itself.
  The audience of a product can also be private: only the groups named see it at all.
  (learn.microsoft.com: "Package flights", "Create customer groups", "Choose visibility
  options".)
- On this computer: `makeappx.exe` and `signtool.exe` of the Windows SDK 10.0.26100 are
  there, so the package can be made here once he has the three values of "Product identity".

### 7.2 The two buttons, as the boards have them
- BOOT is GPIO 9 on the ESP32-C3, GPIO 0 on the ESP32 and the ESP32-S3. The chip reads it
  once as it comes out of reset: low means "wait for a program" (docs.espressif.com, esptool,
  "Boot Mode Selection").
- The schematic of the ESP32-C3 SuperMini has 10 kΩ from each of GPIO 2, 8 and 9 to 3.3 V,
  and 10 kΩ with a capacitor on the pin that resets it (deepbluembedded.com, "ESP32-C3
  Pinout (Super Mini)", with the schematic). The S3 SuperMini leaves GPIO 0 to the weak
  resistor inside the chip.
- What the ROM prints when it waits is in `esplive.rs` (`waiting_for_download`), chip by
  chip. The lines for the C6 and the H2 were written after those of the C3 and are to be
  compared with a real board.

### 7.3 WebSockets: what the library needed, and what the browser found
- WebSockets 2.7.2 (Markus Sattler, github.com/Links2004/arduinoWebSockets, LGPL 2.1) asks
  the core of Espressif for four things Kislap's core did not have: `WiFiClientSecure.h`,
  `sha/sha_parallel_engine.h` (`esp_sha`), `libb64` in the core itself, and `READ_PERI_REG`
  (it seeds its random numbers from the register of the hardware generator). All four are in
  `assets/esp/core` now, written for Kislap; the digests are checked by the greeting of the
  WebSocket itself, with the key and the answer the standard gives as its example
  (RFC 6455, 1.3).
- Tried on this computer: every address that begins with 127 is the computer itself, and a
  program may listen on 127.77.0.11, port 80 and 81, without being an administrator and
  without a question from the firewall. On Linux a port below 1024 needs more rights: the
  fallback (8080) is for that.
- **A real browser was the test that mattered.** The unit test spoke the protocol by hand
  and passed while the page itself was broken (see NEXT.md, "raw string"). `tools/
  browser_check.py` drives Edge without a window through its debugging port
  (chromedevtools.github.io/devtools-protocol) and is part of `tools/check.ps1`.
- Not done: `ESPAsyncWebServer`. It stands on `AsyncTCP`, which calls lwIP by its callbacks
  inside a task of FreeRTOS: there is no short way to run it unchanged. The plan (E4) is
  its classes written for Kislap's core, as `WebServer` was.

### 7.4 KiCad and LTspice: what may be taken from each
- **KiCad's libraries** are under CC BY-SA 4.0 with an exception: designs made with them,
  and the files made from those designs, are free of the share-alike. The library itself,
  also rewritten into another form and handed on, stays under CC BY-SA 4.0 and keeps its
  credit (kicad.org/libraries/license; SPDX "KiCad-libraries-exception"). So Kislap may
  carry footprints taken from KiCad, as a file of data that says where it is from and under
  which licence, beside its own code. KiCad 10.0 is on this computer: 155 libraries of
  footprints, 223 of symbols, 105 of bodies in 3D. The bodies are STEP files, which Kislap
  cannot read; its own bodies stay.
- **LTspice** is free to use and **may not be handed on**: not the program, not its models,
  nothing made from them (the licence of Analog Devices, ltspice.analog.com/software/
  License.pdf). It is a yardstick only: the same circuit in both, the curves compared. It
  is not installed here. The numbers of Kislap's models come from the makers' datasheets
  (`library.rs`), and that stays so. `CONTRIBUTING.md` already says the same.

### 7.5 What a student's Arduino IDE has
His own has 159 libraries. Those that say what Kislap must be able to run unchanged, by what
they stand on: `WebSockets` (in), `ESP_Async_WebServer` and `AsyncTCP` (E4), `LoRa`, `RF24`,
`RadioHead`, `NRFLite` (stage A: they need a device on the four-wire bus), `ESP32Servo`,
`Servo`, `MX1508`, `Cdrv8833`, `Adafruit_PWM_Servo_Driver` (stage M: they need only pulses,
which the chip already makes), `DHT`, `LiquidCrystal_I2C`, `MFRC522`, `TinyGPSPlus`,
`IRremote`, `Adafruit_NeoPixel`, `RTClib`, `Adafruit_BMP280`, `U8g2`, `TFT_eSPI` (S3 and S4),
`NimBLE-Arduino`, `BluetoothSerial` (E4).

## 8. Looked up on 8 December 2026, for the sign-in and the Store

What `docs/NEXT.md` ("One Kislap, a home page, and the Store") rests on.

### 8.1 A Google Sheet as the list of members
- The sheet he named answers **401** to whoever is not signed in to Google (tried from this
  computer: the page, its export as CSV, and the query address). So a program cannot read
  it, and it should not be able to: the list is names and addresses of students.
- A sheet can be published or shared "to anyone with the link". Then Kislap could read it,
  and so could anybody who looks into Kislap for its address. Not done.
- **A script that belongs to the sheet** (Extensions, Apps Script) can be deployed as a web
  app that runs as its owner and that anyone may call. It reads the sheet as the owner does
  and answers what it is written to answer: here yes or no, and since 0.1.7 the name of a
  member's own row (`tools/club/Code.gs`). The
  address ends in `/exec`, answers with a redirect to `script.googleusercontent.com`, and
  stays the same when a new version of the script is deployed. (developers.google.com,
  "Web Apps", "Content Service".) Google's limits for an ordinary account (about thirty
  calls at the same moment) are far above what a club needs.
- A Google Workspace of a school may forbid "anyone" and offer only "anyone within" the
  school: the script then answers with a sign-in page. Kislap takes anything that is not
  its two answers for no answer, and says so.
- What this is not: a lock. There is no password, the address of the script can be asked
  about one address at a time, and Kislap is open source. `tools/club/README.md` says so to
  the club in plain words.

### 8.2 The network, in a program that had none
- `ureq` 2 with `native-tls`: on Windows that is the encryption of Windows itself
  (schannel), so no certificates and no second TLS library come with Kislap. Both are
  under MIT or Apache 2.0.
- Where the script is, Kislap reads from `club.json` on GitHub
  (`raw.githubusercontent.com`, which keeps a copy for about five minutes). The address can
  also be written into `club.rs` (`LIST`), for a network that does not let GitHub through:
  to be done when he has it.

### 8.3 What the Microsoft Store asks of the package and of the listing
- **The version of a package may not begin with 0**, and its fourth number is the Store's
  (learn.microsoft.com, "Package version numbering": "the first section, which cannot be
  0"). Kislap 0.1.5 is therefore the package 1.1.5.0: `tools/make_msix.py`.
- **A privacy policy is asked of every desktop program** in the Store, whatever it collects
  (learn.microsoft.com, "Microsoft Store readiness checklist"). It is `docs/PRIVACY.md`, at
  its address on GitHub.
- Screenshots for a desktop are PNG, 1366 by 768 or larger; one is needed and four or more
  are asked for. The logos of a listing are a tile of 300 by 300, a poster of 720 by 1080
  and a box of 1080 by 1080. The description may be 10,000 characters.
- `runFullTrust` is a restricted capability: the submission asks why it is needed. A
  program with a sign-in is to be given to the testers with something to sign in with, in
  the notes for certification. Both are written out in `store/LISTING.md` (it was `docs/STORE.md` until 0.1.11).
- A packaged desktop program writes what it keeps in `%APPDATA%` to a place of its own
  under `%LOCALAPPDATA%\Packages`, which goes when it is uninstalled. Not tried here: the
  package was not installed.

## 9. Looked up on 9 December 2026, for what drives a motor and for servos (0.1.9)

What stage M2 and M3 of `docs/NEXT.md` rest on. Every figure below is in `units.rs`
(`Bridges::spec`, and the lines of the servos in `UNITS`), and a test holds the
application to it.

### 9.1 Five drivers, each from the datasheet of its maker
| | L298N (ST) | L293D (ST, TI) | TB6612FNG (Toshiba) | DRV8833 (TI) | MX1508 (Mixic) |
|---|---|---|---|---|---|
| Transistors | bipolar | bipolar | MOSFET | MOSFET | MOSFET |
| Towards the supply | 1.35 V at 1 A, 2.0 V at 2 A | 1.4 V at 0.6 A | 0.5 Ω for the two together | 0.2 Ω | 0.36 Ω for the two (first bridge), 0.47 Ω (second) |
| Towards ground | 1.2 V at 1 A, 1.7 V at 2 A | 1.2 V at 0.6 A | | 0.16 Ω | |
| Each bridge | 2 A | 0.6 A, 1.2 A for a moment | 1.2 A, 3.2 A for a moment | 1.5 A, 2 A for a moment | 1.5 A and 0.8 A |
| Supply of the motors | to 46 V (the board: 35 V) | 4.5 to 36 V | 2.5 to 13.5 V | 2.7 to 10.8 V | 2 to 9.6 V |
| Logic | 4.5 to 7 V | 4.5 V and more | 2.7 to 5.5 V | from the motors' supply | 1.8 to 5 V, on the board the motors' supply |
| An input is high above | 2.3 V | 2.3 V | 0.7 of its supply | 2.0 V | 0.6 of its supply |
| and low below | 1.5 V | 1.5 V | 0.3 of its supply | 0.7 V | 0.6 V |
| An input left alone | drifts high | drifts high | 200 kΩ down | 150 kΩ down | 15 kΩ down |
| Diodes for the windings | none in the chip: eight on the board | inside, 1.3 V | the MOSFETs' own | the MOSFETs' own | the MOSFETs' own |
| Too hot | switches off | switches off | 175 °C | 160 °C | 150 °C, back at 130 °C |

- The L298N's figures are "typical"; its largest are 1.7 V and 1.6 V at 1 A, 3.2 V in all,
  and 4.9 V in all at 2 A. At the 0.16 A of a yellow gear motor Kislap's keeps 1.5 V, which
  is what people measure with one. A 6 V motor behind it on 6 V gets 4.5 V then, and 3.5 V
  at 1 A. That is the first thing every robot kit teaches, and nothing in the kit says so.
- The red board has a 78M05 that makes the 5 V of the chip's logic from the motors'
  supply, and gives it out at a pin. It needs 7 V or more for that: on four AA cells the
  chip's logic is below what ST promises, and the board works or does not, from one to the
  next. In Kislap it does not, and says why.
- The MX1508 is sold as a "mini L298N". It has nothing of the L298N in it: MOSFETs, two
  bridges that are not alike (the first for the wheels of a toy car, the second for its
  steering), and inputs that are measured against its own supply. On a 2S battery (7.4 V) a
  pin of 3.3 V is not promised to be high.
- What a bridge does between two pulses decides how the speed follows them. One that
  brakes there (TB6612FNG, with the pulses on PWM) gives a motor six tenths of its speed
  for six tenths of the time. One that lets go there (the pulses on EN of an L298N or an
  L293D) leaves a motor with little on its shaft most of its speed: between the pulses
  nothing slows it but its load. Texas Instruments calls the two "slow decay" and "fast
  decay" (the DRV8833's sheet, under "Bridge Control and Decay Modes").

### 9.2 Servos
| | SG90 | MG90S | MG996R | FS90R |
|---|---|---|---|---|
| Figures at | 4.8 V | 4.8 V | 6 V | 4.8 V |
| Sixty degrees in | 0.1 s | 0.1 s | 0.14 s | (110 turns a minute) |
| Held still | 1.8 kg·cm, about 0.65 A | 1.8 kg·cm, about 0.7 A | 11 kg·cm, 2.5 A | 1.3 kg·cm, about 0.55 A |
| Moving, free | about 0.1 A | about 0.12 A | 0.5 A | about 0.1 A |
| At rest | 6 to 10 mA | 6 to 10 mA | 10 mA | 5 mA |
| Follows to within | 10 µs | 5 µs | 5 µs | stands still within 90 µs of 1500 µs |

- The sheets of Tower Pro give the torque and the speed. The currents are what people
  measure, and they differ from one servo to the next by a third: Kislap says "about".
- Every sheet of the SG90 says "1 ms to 2 ms for 180 degrees", and no SG90 does that. They
  turn about 180 degrees for 500 to 2400 µs. The Servo library of the Arduino sends 544 µs
  for `write(0)` and 2400 µs for `write(180)`, which was chosen to suit them: Kislap's
  servos stand at 0 and at 180 degrees for exactly those two, so that what a sketch writes
  is what it gets. Their stops are five degrees further out.
- The figures of a servo are the figures of a motor: its voltage, its speed with nothing
  on its horn, what it takes then and what it takes held, its torque held. Put into the
  motor of M1 as they are, the motor inside comes out with three quarters of its torque
  reaching the horn, for all four of them. That is what gears of that kind lose, which
  says the figures hang together.
- How a servo decides is the old chip all of them are built round (NJM2611, KC5188,
  AA51880): it stretches the difference between the pulse it is sent and the pulse its own
  position makes, and drives its motor for that long, once for every pulse it is sent. So
  the motor is driven fifty times a second, for longer the further the horn has to go, and
  not at all inside its dead band. Without pulses nothing drives it, and it is limp.

## 10. What the solver and the chip were measured against, for 0.1.10 (9 December 2026)

Nothing was looked up on the network for this pass: it was measured. What it leans on is
the common ground of circuit simulators, set down here from memory of the books and the
programs, so that whoever doubts a choice knows what to read. None of these was read
again for the pass, and none of their code is in Kislap.

### 10.1 Where the time went, before anything was changed

Taken with a clock round each part of a solving, on the two motors and their board (32
unknowns, 406 thousand solvings for a second of the circuit):

| Of one solving, in millionths of a second | before | after |
|---|---|---|
| Factoring the matrix | 6.4 | 0.9 |
| Working out the diodes and stamping them | 1.8 to 2.2 | not timed again after the diode was made quicker |
| Substituting back, and what hangs on open pins | 1.5 | 0.7 |
| Copying the matrix | 0.3 | 0.3 |

And of the tone from two transistors, 2.34 million solvings a second: 52 in a hundred
were tries of solvings that never settled.

### 10.2 What was taken from where

- **The order of the pivots.** Markowitz's rule (1957): of the entries that may be a
  pivot, take the one for which the product of the other entries in its row and in its
  column is least. SPICE has used it since SPICE2, in Kundert's Sparse, with a pivot
  that must be a set share of the largest in its column (a thousandth there; a tenth
  here, and a thousandth for an order to be kept). KLU does the same work another way,
  and is what newer simulators use.
- **The Wright omega function** for a diode with its resistance in series, which the
  model has had since 0.1.0. The iteration of Fritsch, Shafer and Crowley (1973) takes
  the fourth power of what is amiss at each step; Corless and Jeffrey, and Lawrence,
  Corless and Jeffrey (Algorithm 917), give the first values. Kislap fits its own
  polynomial between -2 and 6 and is held to the slow way to thirteen figures.
- **Limiting a junction on the way up** is Nagel's `pnjlim` of SPICE2, which Kislap has
  had. The same on the way down (`settle_junction`) is the same formula read the other
  way: the tangent gives a current, and the next try stands where the junction passes
  it. SPICE does not do that below a change of two thermal voltages.
- **A reference that is the largest a signal has been**, for the relative part of a
  tolerance, is what Spectre calls `relref=alllocal`. Kislap uses it for the current of
  a coil alone.
- **A floor on charge** for the error of a capacitor is SPICE's `chgtol`. SPICE sets it
  at a hundredth of a picocoulomb; Kislap at ten, which is the choice of a program for
  watching and not for designing an amplifier at 100 MHz. `SimOptions::lte_abs_q` is
  where it is changed.
- **Setting out from where the unknowns were heading** is the predictor every simulator
  with a variable step has; a parabola through three moments is the simplest that is
  right to the second order.

### 10.3 The chip

An ATmega328P at 16 MHz, running the sketch `blink`, by the time the processor worked on
an i5-8250U: 2.8 times as fast as the real chip before, 3.1 after. For each clock cycle
it carries out 0.77 instructions, and looked at a timer 0.035 times; it was told of the
time 0.088 times and is told 0.036 times. An instruction takes 28 thousand-millionths of
a second with nothing else going on, which is what is left to mend.

## 11. Looked up on 10 December 2026, for what switches and what steps (0.1.13)

What the relay boards, the MOSFET boards, the ULN2003A and the 28BYJ-48 of `units.rs`
rest on. What comes from a sheet is said to; what does not, says "fitted" or "typical",
and how.

### 11.1 Relays on their boards

- **The relay** on both is Songle's SRD-05VDC-SL-C: a coil of 70 Ω for 5 V (71 mA), a
  contact that changes over, for 10 A at 250 V AC.
- **The KY-019** of the kit of 37 sensors
  ([ArduinoModules](https://arduinomodules.info/ky-019-5v-relay-module/)): an S8050
  between the coil and ground, its base through 1 kΩ from S, a 1N4007 across the coil,
  and a light. Switched on by a high level.
- **The boards with an optocoupler**
  ([One Transistor](https://www.onetransistor.eu/2023/02/drive-relay-module-bus-expander.html)):
  from the supply through the light of a PC817, a light that is seen and 1 kΩ to IN, and
  an S8050 that the optocoupler feeds. Switched on by a low level, which has to take in
  what comes through the two lights: (5 V − 3.1 V) / 1 kΩ, about 2 mA. With IN at 3.3 V
  only 1.7 V are left across the two lights, which light at 3.1 V together: such a board
  is switched off by a pin of 3.3 V as well as by one of 5 V. Its coil wants 5 V all the
  same.
- In Kislap the coil pulls in from three quarters of its voltage and lets go at 15 %, in
  8 ms and 4 ms, as the relay by itself does. Those four figures are typical of the
  SRD-05VDC-SL-C and were not read off its sheet again for this pass.

### 11.2 MOSFETs on their boards

| | IRF520 (Vishay) | AOD4184A (Alpha and Omega) |
|---|---|---|
| Begins to conduct | 2 to 4 V; 3 V taken | about 2 V taken |
| Its resistance, fully on | 0.27 Ω at 10 V | 8.5 mΩ at 4.5 V |
| Stands | 100 V | 40 V |
| Carries | 9.2 A | 50 A; the board with two is sold for 15 A |
| Warms, in free air | 62 K for each watt | typical: 30 K for each watt taken for the two on their board |

- **The board with the IRF520** (HW-042;
  [ProtoSupplies](https://protosupplies.com/product/irf520-n-ch-mosfet-module/)): SIG to
  the gate, 1 kΩ from the gate to ground, a light through 1 kΩ on the same pin. Its pin
  VCC is joined to nothing. It has no diode for a coil.
- **What a gate voltage makes of it** is reckoned as Kislap reckons every MOSFET: its
  resistance is the sheet's, times how far the sheet's gate voltage is above the
  threshold, over how far this one is. For the IRF520 with 5 V that is 0.95 Ω, and 1.06 A
  at the most before it keeps the rest of the voltage for itself. Curves in sheets show
  more for a typical piece (some 4 A at 5 V); a piece with a threshold of 4 V shows far
  less. Kislap's is the same IRF520 as the transistor by itself in its library.
- **The D4184 board** is two AOD4184A side by side: half the resistance of one. What is
  on it beside them (10 kΩ to hold the gates down, no light) is typical of the boards
  sold under that name, and was not read off a drawing. Confirm on the piece.

### 11.3 The ULN2003A

By Texas Instruments' sheet (SLRS027), as it is remembered; the search for this pass gave
the 2.7 kΩ at each input, 500 mA for each output and "about 1 V" kept, and no more.

| | |
|---|---|
| Each output | 500 mA, 50 V |
| What a pair keeps | 0.9 V at 100 mA, 1.0 V at 200 mA, 1.2 V at 350 mA (typical) |
| Into an input | 0.93 mA at 3.85 V (typical): 2.7 kΩ to two junctions |
| On, for 200 mA | from 2.4 V at the input |
| Its diodes | from each output to COM, 1.7 V at 350 mA |

To the solver each of its switches is a switch with a junction behind it and 1 Ω, which
gives 0.86 V at 100 mA and 1.14 V at 350 mA; it is closed from 1.75 V at its input and
opened below 1.35 V. Two transistors for each, as the sheet draws them, were tried first
and made the solver work twice as hard for the same picture.

### 11.4 The 28BYJ-48

From Kiatronics' sheet for the motor of 5 V
([Mouser](https://www.mouser.com/datasheet/2/758/stepd-01-data-sheet-1143075.pdf);
[Seeed](https://www.seeedstudio.com/document/pdf/Stepper%20Motor%20Datasheet.pdf)):

| | |
|---|---|
| Coils | four, 50 Ω each (±7 %), with one wire in common |
| Step | 5.625° / 64 as it is sold: 64 half steps a turn of the motor inside, which are 32 whole steps |
| Pulls with | 34.3 mN·m or more, at 120 half steps a second |
| Starts at | 600 half steps a second or more, with nothing on its shaft |
| Keeps up to | 1000 half steps a second or more |
| What rubs | 600 to 1200 gf·cm, to turn its shaft by hand |
| Warms by | less than 40 K, at 120 half steps a second |

- **Its gears** are sold as 64 to 1. Counted tooth by tooth they are 63.68395 to 1
  ([42 Bots](https://42bots.com/tutorials/28byj-48-stepper-motor-with-uln2003-driver-and-arduino-uno/)):
  2037.9 whole steps for a turn of the shaft, and not the 2048 of every sketch. Kislap
  has the gears as counted.
- **Fitted, because no sheet gives them:** the inductance of a coil (45 mH, so that a
  coil comes up to its current in about a thousandth of a second), the inertia of the
  motor inside (1.7 × 10⁻⁸ kg·m²), what rubs there (0.16 mN·m), how much of the torque the
  gears pass (six tenths), and what the shaft holds with two coils on 5 V (60 mN·m). What
  slows it in proportion to its speed is not fitted: it is what its own coils do to it
  as it turns, the square of its torque for each ampere over the resistance of a coil.
- **What they were fitted to**, with a small model of the motor in Python before a line
  of Rust was written: that it carries 34.3 mN·m at 120 half steps a second on 5 V (it
  carries 36); that it starts at 512 whole steps a second, the fifteen turns a minute
  that every sketch asks of it, and not at much more (it starts at up to 650, which is
  19 turns a minute; people report 15 to 18); and that it loses no step when it is turned
  round at any pace up to 400 steps a second. Turned round at once at 500, it loses four,
  as a real one may.
- **Not in the model:** what the motor generates as it turns is not put back into its
  coils (at these speeds it is small beside 4 V), the two halves of a winding do not feel
  each other, and its gears have no play.

## 12. Looked up on 10 December 2026, for what feeds a board and for motors without brushes (0.1.14)

What `supply.rs` and the brushless motor and its controller in `units.rs` rest on. What
comes from a sheet is said to; what does not, says "typical" or "fitted", and to what.

### 12.1 What feeds an Arduino Nano

| | | From |
|---|---|---|
| Its plug | 5 V behind 0.2 Ω; a port of a computer gives 0.5 A, a charger more | typical: the cable, the fuse of the port and the track of the board together |
| Its regulator, from VIN | AMS1117-5.0: 1.1 V of headroom, 0.8 A at the most, 5 mA for itself, 15 V at the most | its sheet, as the catalogue of Kislap has it; an original Nano has an LM1117 there |
| What the board takes | 15 mA on 5 V | typical: the chip at 16 MHz, its light, and the chip of its plug at rest |
| Its detector | stops the chip below 2.7 V | the sheet of the ATmega328P (1.8, 2.7 or 4.3 V), with the fuses a Nano is sold with (extended fuse 0xFD) |
| Its start | 65 ms after its supply is back | the same sheet: the longest start-up time, which those fuses choose |
| On its 5 V | 4.7 µF | typical of the boards as they are drawn |

- **Not in:** the diode between the plug and the 5 V of the board, which takes 0.3 to
  0.4 V away at its current. A board on its cable has 5.0 V on its 5 V pin in Kislap
  and about 4.7 V on the bench. And a pin that is held above the rail does not feed the
  board through the diode a real pin has there.
- **The chip of an ESP32 board and the chip of a Nano are held to what they stand**
  (3.6 V and 5.5 V) only in what is said: more than that is told, and ends nothing.

### 12.2 What feeds a board of the ESP32 family

What each chip takes on 3.3 V, from the tables of what its radio takes in the sheet of
each (Espressif), in milliamperes:

| Chip | Running, radio off | Radio on, listening | Sending, at its peaks |
|---|---|---|---|
| ESP32 | 45 (30 to 68) | 97 (95 to 100) | 240 |
| ESP32-S2 | 23 | 63 | 310 |
| ESP32-S3 | 66 | 88 | 340 |
| ESP32-C3 | 23 | 84 | 335 |
| ESP32-C6 | 27 | 78 | 382 |
| ESP32-H2 | 13 | 17 | 140 |

- **Its detector** stops the chip below 2.43 V (ESP32), 2.44 V (S2, S3) or 2.51 V (C3,
  C6, H2), as a sketch of the Arduino IDE leaves it set, and the chip then says
  "Brownout detector was triggered" and starts again: that line and the lines of the
  loader that follow it are what the real chips print.
- **Its regulator** is the one the board has: an ME6211C33 on the two SuperMini boards
  (0.5 A, a quarter of a volt of headroom) and an AMS1117-3.3 on the DevKit.
- **Typical, not from a sheet:** 22 µF on its 3.3 V and 10 µF on its 5 V pin; 50 ms for
  its loader; and that its radio takes what it takes sending for the first three tenths
  of a second after it is switched on, while it looks for a network.
- **Not in:** the radio sends in bursts of thousandths of a second. In Kislap it takes
  its listening current steadily while it is on, and its sending current for that first
  moment. A coin cell gives way at the first, which is what the circuit shows; a
  supply that holds the average and not the bursts is not told apart from a good one.

### 12.3 The A2212, and its propellers

From the sheet of the A2212/13T
([Open Impulse](https://www.openimpulse.com/blog/wp-content/uploads/wpsc/downloadables/BLDC-A2212-13T-Datasheet.pdf)):

| | |
|---|---|
| kV | 1000 turns a minute for each volt |
| Resistance | 0.090 Ω |
| With nothing on it | 0.5 A at 10 V |
| Most | 13 A for 60 s; sellers say 12 A |
| Best | 80 % at the most, more than 75 % from 4 to 10 A |
| Magnets | 14 |
| Weighs | 52.7 g |
| With a propeller of 10 × 5 | 13 A and 7650 turns a minute on 11.1 V, 141 W |

- **Its other windings**, as the shops list them, and not from a sheet: 1400 kV with
  65 mΩ, 0.7 A idle and 16 A; 2200 kV with 45 mΩ, 1.4 A idle and 28 A.
- **Propellers**, standing still in the air, from the wind tunnel of the University of
  Illinois ([UIUC Propeller Data Site](https://m-selig.ae.illinois.edu/props/propDB.html)):
  the APC Slow Flyer 10 × 4.7 has a thrust coefficient of 0.1278 and a power coefficient
  of 0.0520 at 5960 turns a minute
  ([the file](https://m-selig.ae.illinois.edu/props/volume-1/data/apcsf_10x4.7_static_kt0835.txt)),
  and those are the two of Kislap's 10 × 4.5. The APC Thin Electric 10 × 5 has 0.0977 and
  0.0373 at 5869. The two of the 8 × 4.5 (0.115 and 0.048) and of the 6 × 4 (0.100 and
  0.050) are typical of propellers of that shape, and were not read off a file.
  Thrust is the first times the density of the air (1.225 kg/m³), the square of the
  turns a second and the fourth power of the diameter; power is the second times the
  density, the cube of the turns and the fifth power of the diameter.
- **What its three constants do not say.** A motor with its kV, its resistance and its
  idle current alone would turn at 9900 turns a minute with 13 A on 11.1 V. Its sheet
  has it at 7650. What is missing is that its windings are coils: the current is handed
  from one to the next 42 times a turn, and the faster that is, the less time it has
  to rise. To a battery that is a resistance that grows with the speed. Kislap adds
  0.0216 Ω for each volt the motor generates, which is 0.0216 Ω for every thousand turns
  a minute of this one: (11.1 V − 7.65 V − 13 A × 0.10 Ω) / 13 A / 7.65 V. That one figure
  is **fitted** to the line of the sheet above, and it turns into heat in the model.
  The same motor wound for another kV has it in proportion to its turns of wire: a
  thousand over its kV times as much.
- **What it was held against after that.** The first three lines are held by a test:

  | | Kislap | Measured |
  |---|---|---|
  | Nothing on it, 10 V | 9850 turns a minute, 0.50 A | 0.5 A (its sheet) |
  | 10 × 5 thin, 11.1 V | 7590 turns a minute, 13.3 A | 7650, 13 A (its sheet) |
  | 10 × 4.7 slow, three cells | 6880 turns a minute, 15.2 A, 873 g | 15.6 A, 885 g (its sellers, as remembered; other shops give 9 to 12 A and 800 g for a 1045) |
  | How much of what it is given reaches the air | 75 % at 2 to 5 A, 74 % at 6 A, 68 % at 11 A, 63 % at 15 A | "more than 75 % from 4 to 10 A"; 71 % at 13 A by the line of its sheet above |

  Kislap's motor wastes a little more than the real one when much is asked of it: all
  of what the speed adds to its resistance is counted as heat, and in a real one a part
  of it is only voltage that does not arrive.

- **Typical, because no sheet gives them:** the inertia of its bell (3.6 × 10⁻⁶ kg·m²)
  and of the propellers (3.5 × 10⁻⁶, 1.2 × 10⁻⁵ and 3.2 × 10⁻⁵ kg·m²); that three tenths of
  what it takes idle are taken at any speed and the rest grows with the speed; and
  that it warms by 1.6 K for each watt in the wind of its own propeller, which puts
  "too hot" where its sheet puts it, at 12 to 13 A.
- **Not in the model:** the three wires carry their average, the same voltage on all
  three and no current, and what they really carry is said in words and in a small
  picture. It starts whenever it is given anything, where a real one is started blind
  by its controller and may stutter. Its propeller is always in still air: on a plane
  that flies it takes less. And its magnets do not weaken with heat.

### 12.4 The speed controller

The yellow 30 A controller that is sold with those motors (the XXD HW30A;
[DYS](https://www.dys.hk/product/30030.html),
[its leaflet](https://www.dys.hk/upload/2017-05-03/speed%20control%20HW25A30A.pdf)):
30 A for long and 40 A for ten seconds, two or three lithium cells, and a regulator of
5 V and 2 A that is a linear one. What such a controller does is in the manual of the
ones it copies
([Hobbywing](https://www.hobbywing.com/en/uploads/file/20221015/5e04f417fa6be11b82aabba1d8bbc503.pdf)):

| | The manual | Kislap |
|---|---|---|
| Starts | three notes, a beep for each cell, a long beep when the throttle is at the bottom | the same, a second after it is switched on; armed after half a second of 1100 µs or less |
| Counts cells | by the voltage it wakes up on | so many of 4.35 V at the most, two to three |
| A battery that runs low | 2.85, 3.15 or 3.3 V a cell; it takes its power back by and by, or cuts it | 3.15 V a cell; it takes back three hundredths with every pulse, and gives it again after zero |
| Without pulses | less power after a second, none after two more | it lets the motor go after a second |
| Throttle | learnt from the stick, usually 1100 to 1940 µs | 1000 to 2000 µs always; the motor starts from 1060 µs |
| Brake | off as it is sold | none |

- **Typical, not from a sheet:** 10 mΩ for the two switches the current passes with
  their wire; 9 K for each watt in the wind of the propeller; that it lets what it
  gives grow from nothing to everything in a third of a second.
- **Not in:** it does not learn the range of a throttle, has no brake and no setting
  to change, and says nothing but its three kinds of beep.

## 13. Looked up on 10 December 2026, for radios on the four-wire bus (0.1.15)

What `kislap-esp/src/radios.rs`, the three radio boards in `units.rs` and the air of a
circuit rest on. What comes from a sheet is said to; what does not, says "typical" or
"fitted", and to what.

### 13.1 The nRF24L01+

From Nordic Semiconductor, *nRF24L01+ Single Chip 2.4GHz Transceiver, Product
Specification v1.0*:

| | |
|---|---|
| Supply | 1.9 to 3.6 V; its inputs stand 5.25 V |
| Channels | 126, a megahertz apart from 2400 MHz |
| Speeds | 250 kbit/s, 1 and 2 Mbit/s |
| Power | -18, -12, -6 and 0 dBm |
| Reads down to | -94, -85 and -82 dBm at its three speeds |
| Takes | 0.9 µA powered down, 26 µA standing by, 320 µA ready to send with nothing to send; 12.6, 13.1 and 13.5 mA listening at its three speeds; 7.0, 7.5, 9.0 and 11.3 mA sending at its four powers |
| Wakes | 1.5 ms from powered down, with a crystal; 130 µs from standing by to sending or listening |
| A packet | a byte of preamble, three to five of address, nine bits (its length, its number among four, whether it wants an answer), up to 32 bytes, one or two of check |
| An answer | begins 130 µs after the packet ends; can carry a payload back |
| Sending again | after a wait of 250 µs to 4 ms, in steps of 250 µs, up to fifteen times; then a flag, and nothing more until the flag is taken down |
| Its queues | three payloads each way |
| It listens for | six addresses, four of which share all but a byte with the second |

- **Its registers are the model.** What a sketch writes to them does what the sheet says
  it does, and what a sketch never sees is not there. The three libraries that were
  read, RF24 1.6.2, NRFLite 3.1.2 and LoRa 0.8.0, are what the model has to satisfy: a
  test runs the sketches that come with Kislap as their compiler made them, and RF24 was
  tried by hand with two sketches built in the Arduino IDE (it found the chip, took it
  for the "+" kind, had a packet answered in 556 µs, and gave one up after 26.2 ms and
  fifteen tries more).
- **Where the sheet and the wait of a library meet.** At 250 kbit/s an answer that
  carries a payload is longer than a wait of 500 µs: it comes after the sender has
  stopped waiting, and is lost. The sheet warns of it, and a test holds it.
- **Typical, not from a sheet:** that a packet is read whole or not at all at the figure
  above, and that of two signals that lie over each other the stronger is read when it
  is 6 dB the stronger.
- **Not in the model:** a carrier without a packet (for testing), bits that are wrong,
  and a neighbour a megahertz away that is strong enough to get in. What it says of a
  carrier is the one bit of its sheet: something stronger than -64 dBm is there, or
  not.

### 13.2 The board with an amplifier

What is sold as "nRF24L01+ PA LNA" has an RFX2401C between the chip and an antenna that
is screwed on. Its figures are **what its sellers give**, and no sheet of the board:
20 dBm out at the highest of the four steps, a signal read 10 dB fainter (-104 dBm at
250 kbit/s), 115 mA while it sends and 45 mA while it listens, a supply from 2.7 V, and
an antenna of 2 dB. Kislap adds the 20 dB to each of the four powers of the chip.

### 13.3 The SX1278, and the Ra-02

From Semtech, *SX1276/77/78/79, 137 MHz to 1020 MHz Low Power Long Range Transceiver,
rev. 7*, and *AN1200.13, LoRa Modem Designer's Guide*:

| | |
|---|---|
| Supply | 1.8 to 3.7 V, 3.9 V at the very most; no pin more than 0.3 V above it |
| Frequency | three bytes, in steps of 32 MHz / 2¹⁹ = 61 Hz; the SX1278 is for 137 to 525 MHz |
| Spreading factor | 6 to 12: a symbol is 2^SF chips, and lasts 2^SF / BW |
| Bandwidth | ten, from 7.8 to 500 kHz |
| Coding | 4/5 to 4/8 |
| Read below the noise | -5 dB at 6, -7.5 at 7, -10 at 8, -12.5 at 9, -15 at 10, -17.5 at 11, -20 dB at 12 |
| Power | 2 to 17 dBm through its boosted output, 20 dBm with its high-power setting; -4 to 15 dBm through the other |
| Takes | 0.2 µA asleep, 1.6 mA standing by, 11.5 mA listening, 87 mA sending at 17 dBm and 120 mA at 20 dBm, 29 mA at 13 dBm through the other output |
| A packet | a preamble (8 symbols as it comes), 4.25 symbols of sync, a header or none, up to 255 bytes, a check or none |

- **How long a packet is in the air** is the formula of the guide: the preamble and
  4.25 symbols, then 8 and, for what it carries, the next whole number of
  (8 PL − 4 SF + 28 + 16 CRC − 20 H) / (4 (SF − 2 DE)) times (CR + 4). Ten bytes at 125
  kHz, coded 4/5, with a header and a check: 40.25 symbols of 1.024 ms at 7, which is
  41 ms; 30.25 symbols of 32.8 ms at 12, with the setting for long symbols, which is
  991 ms. A test holds both, and the sketch measures the same with its own clock.
- **How weak a signal it reads** is reckoned, not read off the table of the sheet: the
  noise in a hertz (-174 dBm), ten times the logarithm of the bandwidth, 6 dB for the
  receiver itself, and the figure of the spreading factor above. At 125 kHz that is
  -124.5 dBm at 7 and -137 dBm at 12. The table of the sheet for that bandwidth has
  about -123 and -136 dBm: the 6 dB are **fitted** to it, to within a decibel and a
  half, and are one figure for every band.
- **What it says of a packet** is what its registers would hold: how far the packet
  stood from the noise, in quarters of a decibel, and a strength that is the noise
  itself when the packet was below it. The library works the same sum on both, which
  is why a line from thirty kilometres is printed as -117 dBm when -129 dBm arrived.
  How far above the noise is never said to be more than 12 dB: that is **typical** of
  where a real modem's figure stops rising, and not from the sheet.
- **The Ra-02** of Ai-Thinker is that chip for 410 to 525 MHz with a spring for an
  antenna, a quarter of a wave of wire wound up, which Kislap takes as 0 dB. Only the
  boosted output reaches its antenna: a sketch that chooses the other is 60 dB the
  weaker, a figure that is **typical** of a pin that goes nowhere and not measured.
- **Typical, not from a sheet:** what it takes while it sends at less than 17 dBm (a
  straight line from 45 mA at 2 dBm to the 87 mA of the sheet), and 5.8 mA while it
  settles.
- **Not in the model:** its other kind of modem (FSK and OOK); listening for one packet
  with a time after which it gives up, which is taken as listening on; hopping; an
  offset between two crystals, which a real pair has and which costs a narrow
  bandwidth its packets; and what a spreading factor of 6 needs set that the others do
  not.

### 13.4 The way between two radios

- **The first metre** is what empty space takes of a signal at its frequency,
  20 log (4π f / c): 40.3 dB at 2476 MHz and 25.2 dB at 433 MHz.
- **After it**, ten times an exponent for every tenfold of the distance: 2 in empty
  space, which is the law; 2.7 near the ground out of doors, 3.5 between houses and 4.5
  through walls, which are **typical** of what is measured in such places and not from
  one source.
- **The 2.7 is fitted** to the one figure every seller of the plain nRF24L01+ board
  gives, "100 m in the open": with it the board is heard 97 m off at 250 kbit/s and
  0 dBm, and 45 m off at 1 Mbit/s, which is what people find on a field.
- **What that leaves out** is said in `docs/NEXT.md` under 0.1.15: one exponent for the
  whole of the way, a flat earth, no hills, nothing that fades. For a link of some tens
  or hundreds of metres it is near what is found. For kilometres near the ground it is
  kind: at three kilometres over a flat field the rule of the two rays, which the radio
  bench uses, takes about 8 dB more than this sum does, and past ten kilometres two
  antennas at the height of a head no longer see each other at all.

### 13.5 The libraries, and under what they come

| Library | Version | Licence | In Kislap |
|---|---|---|---|
| NRFLite, by Dave Parson | 3.1.2 | MIT | the two sketches for the nRF24L01+; in `assets/esp/libraries` |
| LoRa, by Sandeep Mistry | 0.8.0 | MIT | the four sketches for the Ra-02; in `assets/esp/libraries` |
| RF24, by TMRh20 and others | 1.6.2 | GPL 2 | not in Kislap, which carries nothing under a GPL; tried on its radio by hand |

## 14. Looked up on 11 December 2026, for the checks that check the simulator (0.1.17)

He asked for the checking itself to be improved, "so take a research on that one". This
is what was read, what was taken from it, and where nothing was found and the check is
Kislap's own. A source whose content was not read to the end says so.

### 14.1 The laws as a check

- B. D. H. Tellegen, "A general network theorem, with applications", *Philips Research
  Reports* 7 (1952), 259 to 269; P. Penfield, R. Spence and S. Duinker, *Tellegen's
  Theorem and Electrical Networks* (MIT Press, 1970). In any network that keeps
  Kirchhoff's two laws, the powers of all branches add up to nothing, whatever the
  branches are made of.
- **Taken:** the books of `kislap-sim` (`Ledger`). Nothing collects at a node; nothing
  collects in a device; the power into a device is its heat and the rate at which what
  it holds grows. They are held on what the solver says after each step, not on what it
  solved, because the two are worked out in two places.
- **Not found:** a simulator that says in its manual that it audits its own readings
  this way while it runs. The page of ngspice on its quality
  (<https://ngspice.sourceforge.io/quality.html>) describes tests against kept results.
  So no such thing is claimed of any other program here.

### 14.2 When a solving is taken for the answer

- L. W. Nagel, *SPICE2: A Computer Program to Simulate Semiconductor Circuits*,
  ERL-M520, University of California, Berkeley, 1975
  (<https://www2.eecs.berkeley.edu/Pubs/TechRpts/1975/ERL-520.pdf>), and the manual of
  ngspice, 1.4 "Convergence"
  (<https://nmg.gitlab.io/ngspice-manual/introduction/convergence.html>): a solving has
  converged when two things hold, the voltages of the nodes to a thousandth or a
  microvolt, and the currents of the branches that bend to a thousandth or a picoampere.
- **Taken:** the second of the two, which Kislap did not have (`docs/LEARNED.md`, 118
  and 119). Kislap asks it in volts across what bends (`JUNCTION_VOLTS`, `CHANNEL_VOLTS`,
  `CLAMP_VOLTS`) and not in amperes: half a millivolt across a junction is two parts in
  a hundred of its current, whatever the current is.

### 14.3 Small circuits with answers that are known

- R. L. Schells, C. W. Bogdan and S. D. Wix, a first suite of verification circuits for
  a circuit simulator of Sandia National Laboratories, December 2001
  (<https://doi.org/10.2172/792869>), and the plan it belongs to, by S. D. Wix and
  others, February 2002 (<https://doi.org/10.2172/793323>): circuits small enough that
  the answer is known in closed form, kept and run again, tier by tier. Read in their
  summaries, not to the end.
- **Taken:** nothing new; it is what `byhand.rs` does, and it was good to find it done
  the same way where much more hangs on it. 519 sums in 317 circuits now.

### 14.4 Circuits that nobody drew

- W. M. McKeeman, "Differential Testing for Software", *Digital Technical Journal* 10
  (1998), 100 to 107: two programs that should agree are given the same random input.
  K. Claessen and J. Hughes, "QuickCheck: A Lightweight Tool for Random Testing of
  Haskell Programs", ICFP 2000: a property is stated and inputs are thrown at it.
- **Taken:** four hundred circuits of resistors and sources and a hundred and twenty of
  coils and capacitors, thrown by dice with a fixed seed, solved by the solver and by
  node equations written a second time in the test, with phasors for what swings.
- **Not found:** this done for a circuit simulator. It is Kislap's own, as far as was
  looked.

### 14.5 What the tests do not notice

- R. A. DeMillo, R. J. Lipton and F. G. Sayward, "Hints on Test Data Selection: Help for
  the Practicing Programmer", *Computer* 11 (4), 1978, 34 to 41: change the program a
  little, and see whether a test fails. The tool: `cargo-mutants`
  (<https://mutants.rs/>).
- **Taken:** one sixteenth of the solver, 200 changes: 155 noticed at first, 195 of 199
  after thirty tests. A change that alters nothing that can be measured (a "greater
  than" for a "greater or equal" where the two never meet) cannot be noticed, and four
  such are left.

### 14.6 A slope against the difference it is the slope of

- PETSc, `-snes_test_jacobian`
  (<https://petsc.org/release/manualpages/SNES/SNESTestJacobian/>), and MATLAB,
  `checkGradients` (<https://www.mathworks.com/help/optim/ug/checkgradients.html>):
  a slope that somebody wrote by hand is held against the difference of the function
  at two near points.
- C. C. McAndrew and others, "Best Practices for Compact Modeling in Verilog-A", *IEEE
  Journal of the Electron Devices Society* 3 (2015), DOI 10.1109/JEDS.2015.2454652, on
  how models of parts are written so that a solver gets on with them. Whether it
  describes this check was not read.
- **Taken:** `every_slope_a_part_writes_is_the_slope_of_what_it_writes`, 33 cases over
  the diode, the two transistors, the optocoupler, the regulator and the op-amp. A wrong
  slope still ends at the right answer, later or never, so no test from outside sees it.

### 14.7 What Kislap is built from

- The advisory database of RustSec (<https://rustsec.org/>) and `cargo audit`, which
  holds `Cargo.lock` against it.

### 14.8 The voice

- A. Radford and others, "Robust Speech Recognition via Large-Scale Weak Supervision",
  arXiv:2212.04356, appendix C: before the words of two texts are compared, both are
  brought to one way of writing, figures and spellings among the rest.
- **Taken:** `words` of `tools/check_voice.py` does that for what a lesson of
  electronics says (units, part numbers, number words).
- The same appendix makes one figure of a figure that is said in several words ("a
  hundred and twenty" is 120) before it counts. `words` did that for two words and not
  for more, and seven of the fourteen lines the check first rang for were that
  (`docs/LEARNED.md`, 134).
- **Kislap's own:** that the figures of a step have to be the figures that were heard.
  A measure of how alike two texts are forgives one word in ten, and in a lesson that
  word can be the figure.

### 14.9 A test that fails now and then

- Q. Luo, F. Hariri, L. Eloussi and D. Marinov, "An Empirical Analysis of Flaky Tests",
  FSE 2014, names waiting for something that has not yet happened among the frequent
  causes. Two figures were found for how frequent, so none is given here.
- **Taken:** `docs/LEARNED.md`, 132.

### 14.10 The electret microphone

From Same Sky (formerly CUI Devices), *CMA-4544PF-W*
(<https://www.sameskydevices.com/product/resource/cma-4544pf-w.pdf>):

| | |
|---|---|
| Sensitivity | −44 dB ± 2 dB at 1 kHz, where 0 dB is 1 V for a pascal: 6.3 mV for a pascal |
| Tested with | 3 V through 2.2 kΩ |
| Supply | 3 V standard, 10 V at the most |
| Takes | 0.5 mA at the most |
| Output impedance | 2.2 kΩ |
| Signal to noise | 60 dBA |
| Hears | 20 Hz to 20 kHz, from every side alike |
| Size | 9.7 mm across, 4.5 mm high, pins 2.54 mm apart |

- **The model:** a pascal is 94 dB. What it hears moves the gate of a small transistor
  inside the capsule, as in the real one, so that it answers with a current: across a
  larger resistor it gives more, as the sheet's own test circuit implies.
- **Typical, not from the sheet:** 0.3 mA at rest (the sheet gives only the most);
  talking as 65 to 70 dB at the microphone.
- **Assumed, and said so in the code:** a clap beside it as 110 dB at 2.5 kHz for a
  fiftieth of a second.
- **Not in the model:** its own noise, and that a real capsule hears high and low
  pitches a little differently.

## 15. Looked up on 11 December 2026, for cells and batteries that run down (0.1.18)

A battery in Kislap was a voltage with a resistance inside it that never changed. A real
one is spent in hours, gives less the harder it is drawn on, and keeps more inside as it
empties. What was looked up is what the sheets of the makers say of that, for the cells a
student has on the bench.

**Corrected in 0.1.19.** The row of the 9 V block in 15.1 and the table of 15.3 were written
from memory and credited to the sheet. The sheet does not hold them: its chart ends at
50 mA, and read off the drawing itself it gives 603.7 mAh at 10 mA, 565.0 at 25 and 445.0 at
50, down to 4.8 V. The row below is corrected. 15.2 and 15.3 are kept as they were written,
and are no longer what Kislap does; of 15.4 the first four lines are now in the model, for
alkaline cells. Section 20 has the cells as they are now, and `docs/LEARNED.md`, 143, what
went wrong.

### 15.1 What the sheets give

| Cell | From its sheet |
|---|---|
| 9 V alkaline block (6LR61), Energizer 522 (<https://data.energizer.com/pdfs/522.pdf>, form 522GL1019) | six cells in a row, 9 V; its chart of capacity down to 4.8 V, read off the drawing: 603.7 mAh at 10 mA, 565.0 at 25 mA and 445.0 at 50 mA, where the chart ends |
| AA alkaline (LR6), Energizer E91 | 1.5 V; 2800 to 3000 mAh at a light load, down to 0.8 V; 150 to 300 mΩ inside when fresh |
| AAA alkaline (LR03), Energizer E92 | 1.5 V; about 1250 mAh at a light load |
| Coin cell CR2032 (lithium and manganese dioxide) | 3 V; 235 mAh down to 2.0 V on 15 kΩ; 3 mA for long and 15 mA as a pulse; 10 to 40 Ω inside |
| Samsung INR18650-25R (lithium-ion) | 3.6 V on its label, 2500 mAh, charged to 4.2 V, cut off at 2.5 V, 20 A for long; no more than 18 mΩ at 1 kHz |
| Panasonic eneloop BK-3MCC (NiMH, AA) | 1.2 V; at least 1900 mAh; about 25 mΩ inside |

Also read: Energizer, *Alkaline Manganese Dioxide Handbook and Application Manual*, for
why an alkaline cell gives less at a heavy drain and why its voltage slopes all the way;
and Texas Instruments, SLVA194, *Characteristics of Rechargeable Batteries*, for the
shapes of the curves of lithium-ion and NiMH cells.

### 15.2 The model

- **A cell is a voltage with a resistance inside it, and both follow what is left.** The
  voltage with nothing drawn is read off a table at eight shares of what the cell holds
  (full, 90 %, 80 %, 60 %, 40 %, 20 %, 10 % and none), in a straight line between two of
  them. What is inside is what it is when fresh, times one plus a figure times the square
  of the share that has been taken.
- **What is drawn is counted.** The current that leaves the cell, over the time it leaves
  for, is taken off what the cell holds. Nothing else is: a cell on a shelf stays as it is.
- **The tables**, volts for one cell from full to none: alkaline 1.60, 1.50, 1.40, 1.30,
  1.20, 1.10, 1.00, 0.80; the coin 3.20, 3.05, 3.00, 2.95, 2.90, 2.80, 2.60, 2.00;
  lithium-ion 4.20, 4.06, 3.98, 3.87, 3.79, 3.74, 3.68, 3.00; NiMH 1.40, 1.32, 1.28, 1.26,
  1.24, 1.21, 1.17, 1.00. The ends are those of the sheets (4.2 V and 3.0 V, 0.8 V for an
  alkaline cell, 2.0 V for the coin). What lies between them is the usual shape of each
  curve and is from no one sheet.
- **How much more stays inside an empty cell**: twelve times as much in an alkaline cell
  (the figure is 11), 2.7 times in the coin, twice in a lithium-ion and a NiMH cell. The
  11 was chosen so that a 9 V block gives what its chart shows at three drains, see 15.3.
  The 1.7 Ω of a fresh block and the 0.7 Ω of four AA cells in their holder are usual
  figures, with the springs and the snaps in them; no sheet gives them.
- **Past the share the sheet counts** a cell has a little more: 3 % of what it holds,
  over which its voltage falls away to nothing. No sheet gives this. Their curves end
  where they stop counting, and are steep there. Without it a block that was "empty"
  went on lighting an LED for ever at 4.8 V.
- **Cells that are used once are not filled** by a current into them, and say so. A
  lithium-ion and a NiMH cell are filled, by the current that goes in. A lithium cell
  that is full and still fed says that a charger stops there.
- **Heat**: what stays inside is heat, and the kelvins for each watt of every cell are
  taken, not measured: no sheet gives them.

### 15.3 The model against the chart of the 9 V block

What a 9 V block gives down to 4.8 V, at a constant current. The model was worked a second
time outside Kislap, from the same tables, to get the figures below. A test holds Kislap
to that second working on three loads (584, 542 and 386 mAh on 300, 70 and 20 Ω), to a
hundredth.

| Drain | The chart reads | The model gives | Apart |
|---|---|---|---|
| 25 mA | 600 mAh (550) | 576 mAh | 4 % under (5 % over) |
| 100 mA | 480 mAh (450) | 509 mAh | 6 % over (13 % over) |
| 300 mA | 300 mAh (250) | 352 mAh | 17 % over (41 % over) |

The figures in brackets are the second reading of the chart. So the model is fair at a
light drain and too generous at a heavy one, by a sixth at least. It is said so here and
in the panel of the block ("little more than half of that at 300 mA").

### 15.4 Not in the model

- **A cell that rests recovers** some of its voltage. Here it does not.
- **Cold**: a cell gives less in the cold, and every figure here is for a room.
- **A cell loses what it holds on the shelf**, a NiMH cell fastest. Here nothing is lost
  that is not drawn.
- **What a cell gives depends on the drain** in more ways than through what stays inside
  it: at a heavy drain part of what it holds is never reached. The table of 15.3 shows by
  how much that is missed.
- **A cell that is charged wears**, and a lithium cell that is emptied too far is harmed.
  Here a cell is the same after any number of charges.

## 16. Looked up on 11 December 2026, for parts that drift as they warm (0.1.19)

A sheet states a part at 25 °C. With "Parts drift as they warm" switched on in the panel of
a circuit, a part is what it is at the temperature it has: that of the room, which can be
set, and what its own heat adds (`crates/kislap-app/src/heat.rs`). What each kind does, and
where the figure is from:

| What | By how much | From |
|---|---|---|
| A resistor of carbon film | 400 millionths less for every kelvin | the usual figure of its makers; not one sheet |
| A resistor of metal film | 50 millionths more | the class its makers sell (50 ppm/K) |
| Copper: a coil, a winding of a motor or a relay | 0.393 % more for every kelvin | the figure of every table of materials, at 20 °C |
| A junction of silicon, forward: a diode, an LED, base to emitter | 2 mV less for every kelvin, at any current | every textbook; held by making the saturation current grow |
| The gain of a transistor | 0.5 % more for every kelvin | the usual figure; sheets give curves, not one number |
| The threshold of a MOSFET | 3 mV less for every kelvin | the usual figure |
| The channel of a MOSFET | slower by the square of the absolute temperature: 1.57 times the resistance at 100 °C | the law of the mobility of carriers |
| A zener diode | by the voltage it holds: less as it warms under 5 V, more over 6 V, steady between | Vishay, BZX55 series, document 85604, the column TKVZ: the middle of what it allows each of 23 types |
| A ceramic capacitor, C0G | nothing (30 millionths a kelvin at most) | what the class stands for |
| X7R and X5R | 15 % less at the warm end of the range of the class | the limit the name stands for, taken at its edge |
| Y5V | 82 % less at 85 °C, as a bell about room temperature | the limit the name stands for |
| Film, mica, tantalum, polymer, electrolytic | a few hundred millionths a kelvin, each its own way; an electrolytic loses faster in the cold | the usual figures of the makers' notes |

No part is reckoned colder than −55 °C or warmer than 200 °C. Twenty-three sums hold it
(`docs/CALCULATIONS.md`, "Parts as they warm"), each worked from the figure above: a divider
of the two kinds of resistor where parts do not drift and at 25, 85 and −40 °C, a 1N4148 and
a red LED at 85 and −40 °C, zeners of 3.3, 5.1 and 12 V, a 2N3904, a 2N7000, a filter with
each of three classes of ceramic, and a coil of copper.

What is only taken: one figure for a kind where real parts spread (the gain of a transistor
most of all), and the kelvins a part rises for each watt, which were there before and are
from no sheet. What does not drift at all: an op-amp, a regulator, a 555, a chip of a board,
and the modules of the club.

## 17. Looked up on 11 December 2026, for radios that stand anywhere, and the curve of the earth (0.1.19)

Two radios had a distance between them and nothing else. Each now has a place: where it
stands on the ground, in metres east and north, and how high its antenna is (10 m until it
is set; never under 0.5 m or over 1000 m). The way between two of them is the ground
between their places, never less than a metre (`crates/kislap-esp/src/radios.rs`).

What the earth takes off a signal on top of what empty space takes is Recommendation ITU-R
P.526-15 (10/2019), *Propagation by diffraction*, section 3, as it was read from the text:

- **The radius** is four thirds of 6371 km, since the air bends a wave a little round the
  curve (the usual standard atmosphere).
- **In sight, and clear**: nothing, while the straight way clears the bulge of the earth by
  more than 0.55 of the first Fresnel zone (section 3.2).
- **Behind the horizon**: the first term of the residue series for upright antennas, with
  the distance and the two heights made into the numbers the section calls X, Y1 and Y2
  (3.1.1.2). The ground is taken as neither wet nor dry: it holds a field 15 times better
  than empty space and conducts 0.01 S/m.
- **Between the two**: a share of what the earth would take if the two antennas stood just
  at each other's horizon, by how far the way is from clear (3.2). So the horizon is no
  step: a test holds the loss just inside it and just behind it to 0.05 dB of each other.

Held by tests: figures of a second working of the same sections, done outside Kislap, to a
hundredth of a decibel; that the earth takes nothing near by and never less further out;
that it is the same whichever end is the higher one; and that over flat ground, well inside
the horizon, the whole comes to the law of the two rays that a textbook has
(40 log d − 20 log(h1 h2)). A link that the place alone would let go on is stopped by the
earth, and a test shows one.

Not in it: a hill, a house, a wood, rain, the sea, and ducts in the air. The ground is of
one kind everywhere. A place still fades as its kind says (open field, town, indoors), and
the larger of the two losses is the one that counts.

## 18. Looked up on 11 December 2026, for a bus that a sketch makes pin by pin (0.1.19)

A chip has a part of itself for each bus, and a library speaks through it. A sketch can
also make the bus by hand: put a bit on one pin, raise the clock on another, read a third.
Many first lessons do, to show what a bus is. The parts of Kislap understood only the first.

Now the wires are watched as a sketch moves them, on an Arduino and on a board of the ESP32
family (`crates/kislap-avr/src/bypins.rs`). On the two-wire bus a start is the data wire
falling while the clock is high and a stop is its rising; between them every bit is taken
as the clock rises, the ninth of each byte is the answer of the other side, and whoever
answers holds the data wire low for it. On the four-wire bus the clock rests low, a bit is
taken as it rises and the next is put out as it falls, the high bit first: what the sheets
of the radios here call mode 0. What hangs on the wires gets its bytes whole, as from the
hardware, and what it answers is put where the sketch reads it. Two sketches that come with
Kislap do it, one on each bus (`spi-by-hand` and `i2c-by-hand`).

Not in it: a PIC (its buses are still the hardware ones only); the other three modes of the
four-wire bus; and the oscilloscope shows what the sketch drives on the wires, not what the
part answers on them.

## 19. Looked up on 11 December 2026, for the clap and the microphone (0.1.19)

The open list of 0.1.17 said the level of a clap was an assumption and that the microphone
had no noise of its own and heard the same from every side. What was read:

- **The clap.** Papadakis and Stavroulakis, *Handclap for Acoustic Measurements: Optimal
  Application and Limitations*, Acoustics 2020, and Seetharaman and Tarzia, *The Hand Clap
  as an Impulse Source for Measuring Room Acoustics*, AES 132nd Convention, 2012. Neither
  gives one level for a clap. They give what matters more for a circuit that listens for
  one: a clap stood 26.4 dB above the noise of a hall, with 4.4 dB between one clap and the
  next; one person differs from another by 0.7 to 5.2 dB; and it is 15 dB louder in some
  directions than in others. So the 110 dB that Kislap puts at the microphone stays a
  figure that is taken, for a clap close by.
- **The microphone.** The capsule of the kind the lessons use (CUI Devices, CMA-4544PF-W)
  hears the same from every side by its sheet: that was not a limit but what the part is.
  Its sheet gives 60 dBA between a sound of 94 dB and its own noise, so its noise is that
  of a sound of 34 dBA, 76 dB under the clap: about 6 µV at its output, where the sheet
  gives −44 dB for a pascal. Kislap does not add that noise. After a stage that amplifies a
  hundred times it would be 0.6 mV, under what the oscilloscope shows at the scales the
  lessons use.

## 20. Looked up on 11 December 2026, for cells that are drawn on hard, rest, and are cold (0.1.19)

### 20.1 What the makers draw, read off the drawings

The charts of a sheet are lines, and the lines are numbers in the file. They were read from
there, not by eye (`tools/cells_second.py` has every figure with its page, and the SHA-256
of the four files they were read from).

Energizer, *Alkaline Manganese Dioxide Handbook and Application Manual*, for an AA cell:

| What | The handbook draws |
|---|---|
| Drawn on steadily until 0.8 V, at 21 °C (page 11) | 2848 mAh at 25 mA, 2469 at 100, 1898 at 250, 1384 at 500 |
| The same, another chart (page 12) | 1790 mAh at 250 mA, 1299 at 500, 903 at 1000 |
| Drawn on for 10 s in every 100 s (page 12) | 2297 mAh at 250 mA, 1854 at 500, 1394 at 1000 |
| At 250 mA in the cold (page 4) | 7.557 h at 20 °C, 3.500 h at 0 °C, 0.980 h at −20 °C |
| On the shelf | 95 % left after 14.3 years at 0 °C, 80 % after 10 years at 20 °C, 75 % after 5.7 years at 40 °C |
| Inside, fresh | 150 to 300 mΩ |
| Where it works | −18 to 55 °C |

Energizer 522 (the 9 V block, form 522GL1019), until 4.8 V: 603.7 mAh at 10 mA, 565.0 at
25 mA, 445.0 at 50 mA. Energizer CR2032: 1 % lost in a year at 21 °C, and it works from
−30 to 60 °C. Samsung INR18650-25R: 13.2 mΩ to an alternating current and 22.15 mΩ to a
steady one, 2.47 to 2.56 Ah from a light drain to 25 A, 92 to 97 % of that from 0 down to
−20 °C at 10 A, and 81.7 % kept after 50 days at 60 °C. That an eneloop keeps 70 % after
ten years is what its maker says of it, and was read from no sheet.

### 20.2 The law

What a cell can give at a moment is what is left in it, less what has not yet reached the
electrode. That is the diffusion model of Rakhmatov and Vrudhula (*An analytical high-level
battery model for use in energy management of portable electronic systems*, ICCAD 2001), as
Jongerden and Haverkort set it out beside the others (*Which battery model to use?*, IET
Software, 2009): what is held back is a sum of terms, ten here, each of which follows the
drain at its own pace and fades at its own pace when the drain stops. So a cell that is
drawn on hard seems empty early, and one that rests comes back. The steps are taken
exactly, each term as its own exponential, so a step of an hour is as right as one of a
second.

The model with two wells of Manwell and McGowan (*Lead acid battery storage model for
hybrid energy systems*, Solar Energy, 1993) was tried first. It has one pace, and could not
be made to give both what the handbook draws at 20 °C and what it draws at −20 °C.

For an alkaline cell: what is deep comes up at 1.6 in an hour at 21 °C; that pace goes with
the temperature as Arrhenius says with 46 kJ/mol, and the resistance of the cell with
10 kJ/mol the other way. One energy fits both cold curves. The table of its voltage is
fitted to the 100 mA curve of the handbook (1.62, 1.46, 1.365, 1.28, 1.27, 1.185, 0.88 and
0.86 V from full to none), and what stays inside an empty cell is fourteen times what
stays inside a fresh one. On the shelf it loses 0.35 %, 2 % and 4.4 % in a year at 0, 20
and 40 °C, which are the three points of the handbook; a coin cell 1 %, a NiMH cell 3.5 %,
a lithium-ion cell nothing.

### 20.3 The law against the handbook

Worked a second time outside Kislap (`python tools/cells_second.py`, which the regular
check runs); Kislap agrees with that second working to half a percent, and a test holds it.

| What | The handbook draws | The law gives | Apart |
|---|---|---|---|
| AA, steady, 25 mA | 2848 mAh | 2852 mAh | 0.2 % |
| 100 mA | 2469 | 2356 | 4.6 % under |
| 250 mA | 1844 (the mean of two charts) | 1955 | 6.0 % over |
| 500 mA | 1342 (the mean of two charts) | 1428 | 6.4 % over |
| 1000 mA | 903 | 808 | 10.6 % under |
| AA, 10 s in every 100 s, 250 mA | 2297 | 2302 | 0.2 % |
| 500 mA | 1854 | 1789 | 3.5 % under |
| 1000 mA | 1394 | 1183 | 15.1 % under |
| AA, 250 mA at 0 °C | 875 | 878 | 0.3 % |
| at −20 °C | 245 | 254 | 3.5 % over |
| 9 V block, 10 mA | 603.7 | 601 | 0.4 % under |
| 25 mA | 565.0 | 528 | 6.5 % under |
| 50 mA | 445.0 | 454 | 2.1 % over |

So it is within a fifteenth up to half an ampere, steady or in pulses, warm or cold, and a
tenth to a sixth short at one ampere, where a cell of this size is not meant to be used.

### 20.4 Not in the law

- **Only an alkaline cell** has what is held back and the cold. A coin, a lithium-ion and a
  NiMH cell give what the drain takes, at any temperature, as in 0.1.18.
- **An AAA cell and the block** take the pace of the AA cell: their sheets have no chart of
  pulses or of cold to fit one to.
- **A lithium-ion cell loses nothing on the shelf**, and no cell wears from being charged.
- **The kelvins for each watt of a cell** are taken, as before.
- **A cell is as cold as the room**, and the room is set only where parts drift as they
  warm. Elsewhere a cell is at the 21 °C of its sheet.

## 21. Looked up on 11 December 2026, for checks that hold where nobody worked the answer out (0.1.19)

His word was: "improve your verification checking, add things there too, that something we
might miss, so take a research on that one". Every sum on the page of sums has an answer that
somebody worked out. A fault can live where nobody worked one out. This is what was read on
how to look there, what was taken from each, where it stands in Kislap, and what it found.

### 21.1 A relation in place of an answer

T. Y. Chen, S. C. Cheung and S. M. Yiu, *Metamorphic testing: a new approach for generating
next test cases*, Hong Kong University of Science and Technology, report HKUST-CS98-01, 1998
(arXiv:2002.12543). S. Segura, G. Fraser, A. B. Sanchez and A. Ruiz-Cortés, *A Survey on
Metamorphic Testing*, IEEE Transactions on Software Engineering 42 (9), 2016, pages 805 to
824.

Where no answer is known, one run can still be held against another run of an input that
was changed in a way whose effect is known. Six such relations hold the solver now
(`crates/kislap-sim/src/tests.rs`, under "Relations"), over circuits that a generator draws
and nobody worked out:

| The relation | Over what |
|---|---|
| A circuit drawn in another order, its nodes numbered otherwise, stands where it stood | 300 drawings, half of them with diodes |
| With every source 2.5 times as large and the other way round, every voltage is that; with every resistance a tenth and every current source ten times as large, every voltage stays; and what all sources do together is the sum of what each does alone | 200 drawings of resistors, each three ways |
| A milliampere into one node raises another by as much as the same into that one raises the first | 200 networks, two nodes of each |
| With every source and every diode turned over, every voltage is as large and the other way; the same for an NPN stage against its PNP and a MOSFET of either kind | 150 drawings with diodes, and the two stages |
| With every capacitor, coil, period and step made longer by one factor, what stands anywhere after that many times the time is what stood there | a filter of two capacitors and a coil, ten times as slow and ten times as fast |
| Half the step is a quarter of the error (21.2) | a capacitor charged through a resistor by a sine, against its formula |

They found no fault when they were written. What they are for is what follows them: a change
to the solver that keeps every worked sum and breaks one of these.

### 21.2 Whether the method is as good as its order says

P. J. Roache, *Perspective: A Method for Uniform Reporting of Grid Refinement Studies*,
Journal of Fluids Engineering 116 (3), 1994, pages 405 to 413, and his book *Verification and
Validation in Computational Science and Engineering*, Hermosa, 1998.

A method of the second order has to lose three quarters of its error when its step is halved.
Run at three steps against a problem with a known answer, the order it shows can be reckoned,
and a slip in one coefficient shows as an order that is not the one the method has, while
every single answer is still inside its tolerance. `half_the_step_is_a_quarter_of_the_error`
runs a capacitor of 1 µF through 1 kΩ on a sine of 100 Hz in even steps of 100, 50 and 25 µs
and holds the order it shows to two.

### 21.3 Every part on every supply

D. R. Kuhn, D. R. Wallace and A. M. Gallo, *Software Fault Interactions and Implications for
Software Testing*, IEEE Transactions on Software Engineering 30 (6), 2004, pages 418 to 421:
failures in several fields "were caused by combinations of relatively few conditions". So
all the combinations of a few settings, each over its whole range, reach most of what there
is, where worked examples reach what their writer thought of.

`the_output_of_an_op_amp_stays_inside_its_supply` puts each of the three op-amps of the
solver on nine supplies from 0.6 V to 30 V with five voltages at its input, following and
comparing: 270 circuits, of which it asks that the output stay between the rails, that the
books add up, and, where the part has room to work, that it stop where its sheet says. It
found three faults in the solver, all of them mended (`docs/LEARNED.md`, 149 to 151): an
LM358 on 0.6 V that stood 0.43 V below ground; a 741 on exactly 3 V, two cells either side,
whose two halves of the model did not meet; and a try taken for the answer across the bend
of an input stage. No sum had asked for any of them, because every op-amp in a sum has
supply to spare.

`an_op_amp_without_room_to_work_rests_inside_whatever_feeds_it` asks the same of the one
function those faults were in, on every supply from nothing up to what the part loses, a
quarter of a millivolt at a time: five parts, some forty-two thousand supplies.

### 21.4 Changes made on purpose, to see whether a test notices

R. A. DeMillo, R. J. Lipton and F. G. Sayward, *Hints on Test Data Selection: Help for the
Practicing Programmer*, IEEE Computer 11 (4), 1978, pages 34 to 41. T. A. Budd and D.
Angluin, *Two notions of correctness and their relation to testing*, Acta Informatica, 1982
(doi:10.1007/BF00625279): whether a change alters anything that can be seen from outside
cannot be decided by a program in general, so each change that goes unnoticed has to be read.

The tool is `cargo-mutants`. It changes the solver in one place at a time (a plus made a
minus, a comparison turned, a function made to return nothing) and runs the tests.

- **A fresh sixteenth.** 0.1.17 tried a sixteenth of the places and wrote tests for what it
  found, so its figure was no longer a fair one. Another sixteenth was drawn, which no test
  had been written for: 207 changes, one of which could not be built. 193 of the 206 were
  noticed at the first run (148 by a test that failed, 45 by one that never ended), which is
  93.7 %. Of the 13 that were not, six are comparisons that take their equal case to the
  other side. The other seven are noticed now, by tests of the mean of a wave, of a function
  far to its left, of a ramp that rests at its top, of a potentiometer by where its wiper
  stands, and of an optocoupler that rides on what it feeds.
- **What 0.1.19 wrote.** 122 changes were aimed at the functions this version wrote or
  changed in the solver. 105 were noticed at first. Ten more are noticed by tests written
  for them: the four currents into the node inside an op-amp taken one by one, the bend of
  its input stage from both sides, and the sweep of 21.3 over every supply. Seven are left.
  Six are equal cases: at the one supply where two branches of a function meet they give
  the same answer by construction, which is what 150 of `docs/LEARNED.md` asked for. One
  switches on a check of every matrix that the solver's own tests have on in any case; a
  test of the application holds it (`netlist.rs`).

Seven eighths of the places the tool knows were never tried.

### 21.5 A second working

The law of an alkaline cell is written twice: in Kislap, and in `tools/cells_second.py`,
from the papers and not from the code (section 20). The regular check runs the second and
holds it to the handbook, and a test holds Kislap to the second. The loss over the curve of
the earth was worked a second time the same way (section 17). Two workings by one hand can
share a misreading. They do not share a slip of the pen, and those are most of what is found.

### 21.6 Figures that move from one version to the next

M. C. Feathers, *Working Effectively with Legacy Code*, Prentice Hall PTR, 2004, chapter 13,
calls a test that writes down what a program does now, so that a change in what it does is
seen, a characterization test.

A sum is held when what Kislap gives is within what the sum allows. That leaves room, and a
change can move a figure inside it. The page of sums of 0.1.19 was held against the page of
0.1.18 (`python tools/byhand_ledger.py --since 17bcf72`): of the 529 sums of 0.1.18, 521
stand on both pages, and 519 of those give what they gave, to one in the last place. Eight
were written anew with the figures of the handbook of the cells. Two had moved, and nothing
had said so:

- The amplifier of his comparison with its two supplies changed over gave 28.0 mV and gives
  3.02 mV. 28 mV is the figure he saw on his own screen. It is the mending of 150 that moved
  it. Either figure says that the part does not amplify, and the sum allowed 50 mV.
- A coin cell on 15 kΩ lasted 1242 h and lasts 1240 h: it now loses a hundredth in a year on
  the shelf, and is on its load for 52 days.

Both are right, and both are now written down with their reason (`tools/sums-moved.txt`,
printed at the end of `docs/CALCULATIONS.md`). So that the next one is not found by chance:
the step `byhand` of the regular check holds every figure of a run against the page, to one
in its last place, and `tools/byhand_ledger.py` does not write the page again while a figure
has moved further and no line says why.

### 21.7 What none of this is

- **Not a bench.** All of it holds Kislap against Kislap, against sums and against papers.
  `docs/BENCH.md` is the sheet for whoever has the parts and a meter.
- **Not the models of the parts.** A relation holds the solver. A model that is wrong the
  same way whichever way round it is drawn keeps every one of them.
- **Not all of the solver.** A sixteenth, twice, and 122 places more.
- **Not the figures that are on no page.** What moves is seen for the 552 sums. What a
  circuit of the examples gives at a moment nobody wrote down can still move unseen.

### 21.8 Tests that fail now and then

- **What they are, and how many.** Luo, Hariri, Eloussi and Marinov read 201 changes that
  mended a test which passed and failed by turns, in 51 projects of Apache ("An Empirical
  Analysis of Flaky Tests", FSE 2014, pp. 643 to 653, doi:10.1145/2635868.2635920). The
  commonest cause was a test that waits a set time for something that goes on at its own
  pace, then two threads with something between them, then tests that depend on the order
  they are run in: 37 %, 16 % and 9 % of the 201, as the survey of Parry, Kapfhammer, Hilton
  and McMinn counts them ("A Survey of Flaky Tests", ACM Transactions on Software
  Engineering and Methodology 31(1), article 17, 2021, doi:10.1145/3476105). At Google,
  Micco wrote, about 1.5 % of all runs of tests gave such a result, almost 16 % of the
  tests did so at some time, and 84 % of the changes from passing to failing that were
  seen had such a test in them ("Flaky Tests at Google and How We Mitigate Them", Google
  Testing Blog, May 2016).
- **Noise finds them.** Silva, Teixeira and d'Amorim keep the computer busy on purpose
  while the tests are run again ("Shake It! Detecting Flaky Tests Caused by Concurrency
  with Shaker", ICSME 2020, pp. 301 to 311, doi:10.1109/ICSME46990.2020.00037). Of the tests
  of their sample that fail now and then, that found 95 %, where running them again on a
  quiet computer found 37.5 %.
- **What Kislap took from it.** The faults the first whole check of 0.1.19 found were of the
  commonest kind: a second of the circuit's time allowed for a board to answer, four
  seconds by the wall for a name on the scope, three frames between the aim of a click and
  its press (LEARNED 158 to 160, and 137 before them). Each is mended by asking for the
  thing itself. And that check found them because somebody was working at the computer:
  noise is a test.
- **What it is not.** No test is run a hundred times. One that fails once in a thousand
  runs, for a cause that a busy computer does not touch, is not found by any of this.

## 22. Looked up on 12 December 2026, for a second opinion and for tests that say nothing (0.1.20)

His word stands: "please improve your verification checking, add things there too, that
something we might miss, so take a research on that one". Section 21 has what 0.1.19 read
for it. This is what 0.1.20 read, and what was done with each.

### 22.1 Two programs that check each other

- **The method.** McKeeman calls it differential testing: two or more programs that are
  meant to do the same thing are given the same input, and where they do not agree one of
  them is wrong (W. M. McKeeman, "Differential Testing for Software", Digital Technical
  Journal 10(1), 1998, pp. 100 to 107). He wrote it for compilers, where nobody can say what
  the right output of an arbitrary program is. A simulator of circuits stands the same way:
  the sums hold it where somebody worked the answer out (section 21), and for a circuit
  nobody worked out there is no answer to hold it against, only another program.
- **The other program** is ngspice, version 47, which other people wrote and which comes
  down from the SPICE of Berkeley. The two can be held against each other because they have
  the same laws from the same place: Shockley's equation for a junction, the two junctions of
  a transistor each with its own, and for a MOSFET the square law with the lengthening of
  the channel. `crates/kislap-sim/src/spice.rs` writes a circuit of Kislap the way SPICE
  reads one, and `tools/second_opinion.py` has ngspice solve it.
- **What cannot be written** is what only Kislap has a model for: an op-amp, a regulator and
  an optocoupler. A circuit with one of them is counted and left out.
- **Three questions are asked.** Held there: every wire is tied to where Kislap has it, and
  ngspice says what flows through each tie, which is what its own equations lack at that
  wire at Kislap's answer. By itself: ngspice solves the circuit from nothing and has to come
  to rest where Kislap did. In time: a circuit that still moved is run by ngspice from
  nothing for as long as it ran here, twice, once as carefully as Kislap runs it and once
  far more carefully; where its own two runs are apart the circuit keeps its own time and no
  moment of it can be compared, and where they agree Kislap has to stand where they stand.
- **What had to be made alike before they agreed.** Each of these showed first as a
  difference, was traced, and is not a fault of either program. They are the reason for
  every allowance in the tool, and each stands there with its figure:
  - The voltage of heat. Kislap has kT/q as 25.852 mV. By the constants ngspice is built
    with, 300 K gives it 25.851991 mV, and that seventh figure showed as a
    hundred-thousandth of every junction current. ngspice is told the temperature at which
    it has Kislap's figure: 26.8501 °C.
  - The leak of every wire. Kislap lets a picosiemens through from every wire to ground,
    so that a wire nothing holds still has an answer. SPICE has no such thing. Left out, it
    showed as half a part in a thousand at a divider of two gigaohms. It is written into
    the circuit as a part.
  - Where the other leaks are. Kislap leaks a picosiemens across the two ends of a
    transistor, ngspice across each of its junctions; and a source with nothing on it leaks
    nothing here and five picoamperes there.
  - A junction the wrong way round. Below three times n kT/q, SPICE has had since Berkeley
    I = -IS (1 + (3 n kT/q / (e v))^3) in place of Shockley's equation, which Kislap has. At
    0.69 V the wrong way round the two are 0.056 % of IS apart, which showed as 27 µV on ten
    megohms.
- **The check is tried itself.** In every tenth circuit at rest one wire is moved by a
  millivolt and a thousandth, and the check has to say that it differs. Left to itself it
  did so in 236 of 236, and held there in 232 of 236: a wire that hangs on nothing but its
  leak carries no current that says where it stands. A check that cannot fail is none.
- **What it gave in 0.1.20.** The tests of the application let go of 3127 circuits. 2353
  were at rest and could be written: all agree, and the one furthest apart uses 0.29 of
  what is allowed. Held where Kislap has them, ngspice's own equations lack 0.29 millionths
  of the largest current at a wire at the most; left to itself it comes to rest 27 µV from
  where Kislap did at the most. 50 were run in time: all agree, the furthest at 0.26 of what
  is allowed. 575 have a part SPICE has no word for (283 a regulator, 275 an op-amp, 17 an
  optocoupler), and 149 could not be held: a hand was on 101 while they ran, something
  beside the solver worked in 39, six keep their own time, two ask too many steps, and
  ngspice did not run one to its end.
- **A floor under it.** The step failed when a circuit differed, and when no circuit at all
  could be held. Between none and all there was nothing: a change that made every bench say
  that a hand was on it would have left a dozen circuits, all of them agreeing, and the step
  would have passed in good faith. The regular check asks for 2000 of the 2403 there are
  (`--least 2000`). The tool was tried on sixteen circuits with a floor of a hundred: it
  fails, and says how many it held (`docs/LEARNED.md`, 173).
- **What it is not.** Two programs with the same equations that agree say that the
  equations are solved alike. They say nothing of a part on a bench (`docs/BENCH.md`), and
  nothing of the three models that are Kislap's alone.

### 22.2 A test that does not end says nothing

- **What the tools call it.** A tool that changes a program in one place and runs its tests
  has three answers: the tests noticed, they did not, or they did not end in time. PIT and
  cargo-mutants both take the third for a change that was noticed, since something did
  change, and name an endless loop as its usual cause.
- **What it was here.** Of the 422 changes of 0.1.20's two sixteenths, 83 ended by the
  clock, and the first aimed run was 74 by the clock out of 174. Counted as a third kind of
  result, they were nobody's to explain. The logs were then read for the test that was being
  waited for: one test, `every_kind_of_device_keeps_its_books`, in 71 of those 74, and in 168
  logs of all the runs there have been. It gives the solver ten million steps to reach the
  end of its run. A change that breaks the model of the MOSFET does not make that test
  fail. Its circuit no longer settles, the solver takes its smallest step, and ten million of
  those are hours.
- **What was done.** Every simulator of a test of the solver's crate has a patience now
  (`TEST_STEPS`, `TEST_SOLVINGS` and `TEST_UNSETTLED` in `sim.rs`): 500 000 steps, 500 000
  solvings of a circuit that is not a straight line, and 1000 steps left unsettled. They were
  set by counting: over the 146 tests of the crate no simulator took 32 768 steps or as many
  solvings, and the one that is starved on purpose leaves 49 steps unsettled. A simulator
  that is asked for more stops its test and says what it was asked for. Two tests hold the
  patience itself: one that crawls is stopped, and one that does its work is let be.
- **What it changed.** The aimed run that followed made 732 changes, and 29 of them
  ended by the clock: four in a hundred, where it had been twenty in a hundred of the
  drawn sample (83 of 422) and forty-three in a hundred of the first aimed run (74 of
  174). The 29 were then made again, in a fresh copy of the tree, with nothing running
  beside them and five minutes for the tests where they had had two. Sixteen are noticed
  by a test after all: they had been slow, or a test written since notices them at once.
  Thirteen still end by the clock, and each was read. Eight never end, by what they are: a
  stage that was solved is thrown away and solved again, a step that was too long is tried
  again at the same length, the time of the circuit runs backwards, a run to a moment
  goes on past its moment, and the reading of a figure never leaves its first letter.
  Five send every step to the shortest there is, or keep it from growing; there the
  patience does end each test at 500 000 steps, but not every test of the crate within
  the five minutes. None of the 29 is a change that the tests let through.
- **What it is not.** It holds the tests of one crate. A test of the application that waits
  for a circuit is stopped by its own clock (`Bench::run`, two minutes), and a loop that is
  endless outside the solver is still ended by the tool alone.

### 22.3 Changes that change nothing

- **They cannot be told by a machine.** Whether a changed program does the same as the
  program it was made from is not decidable (T. A. Budd and D. Angluin, "Two Notions of
  Correctness and Their Relation to Testing", Acta Informatica 18, 1982, pp. 31 to 45,
  doi:10.1007/BF00625279). In the studies Madeyski, Orzeszyna, Torkar and Jozala read, 10 %
  to 40 % of all changes were of that kind ("Overcoming the Equivalent Mutant Problem",
  IEEE Transactions on Software Engineering 40(1), 2014, pp. 23 to 42,
  doi:10.1109/TSE.2013.44), and of 140 changes that no test noticed, which Schuler and Zeller
  went through by hand, 63 were ("Covering and Uncovering Equivalent Mutants", Software
  Testing, Verification and Reliability 23(5), 2013, pp. 353 to 374, doi:10.1002/stvr.1473).
- **So a change that was not noticed is read, one by one.** It is one of three things: a
  line no test holds, which gets a test; an equal case, where the change gives the same; or
  a change no test of this crate can see, which says where a test belongs.
- **What 0.1.20 found of each.** A line no test held: a MOSFET that is off and stands the
  wrong way round said of its slope the leak with the wrong sign, and a moment to stop at
  that was a real time away could be swallowed by the rule for a hair. An equal case: the
  two laws of a MOSFET meet where one hands over to the other, so which of them is asked
  there does not matter, and that is a test now, where it was a belief. And a change no test
  of the crate could see: inside the crate the usual options of a test already look through
  every matrix, so `SimOptions::checked` could be emptied without a test noticing. It is
  for the other crates, and is tested from where they stand (`tests/options.rs`).
- **The aimed run in figures.** 732 changes were aimed at what the last passes wrote or
  leaned on: 322 at the model of the MOSFET, a run to a moment, the options of a test, the
  solving of three equations and the reading and the writing of a figure, 254 at the naming
  of a signal, and 156 at the step of the solver. 629 were noticed at the first run, 70 were
  not, 29 ended by the clock (22.2) and four did not build. The 70 are 68 changes, two of
  which were asked for twice. Read one by one: 45 are held by tests now; three were the
  three changes of one rule, which was wrong and is replaced (below); eleven are equal
  cases; and nine stand on a border that only a figure made up bit by bit can stand on: a
  ratio that is worked out and would have to come to exactly 1, a tenth or an eightieth,
  or a threshold as small as a million-millionth that a figure would have to meet exactly.
- **Made again after the tests were written.** The 65 that are left of the 68 were made once
  more, by the tool, in a fresh copy of the tree with the new tests in it: the 45 are
  noticed and the 20 are not, which is what the reading had said. Before that every new
  test had been tried by hand against its own change, in a copy of the crate with the
  changes behind switches (`docs/LEARNED.md`, 174). The 20, by their lines in 0.1.20, for
  whoever reads them again. Equal cases: `device.rs` 580; `signal.rs` 164, 178, 202 (two),
  212, 286 (two), 287 and 360; `sim.rs` 2097. Borders: `signal.rs` 150, 256, 325, 327, 331
  and 344; `sim.rs` 2200, 2276 and 2281.
- **An equal case is tried, where it cannot be proved.** One way to prove it is to let the
  compiler: Papadakis, Jia, Harman and Le Traon compile the program and the changed program
  and compare the machine code, and where the two are the same the change is an equal case
  ("Trivial Compiler Equivalence: A Large Scale Empirical Study of a Simple, Fast and
  Effective Equivalent Mutant Detection Technique", ICSE 2015, doi:10.1109/ICSE.2015.103;
  it found about 7 % of all their changes to be equal, 30 % of the equal ones there were).
  A compiler does not make a comparison of two fractions the same as its neighbour, so that
  was not tried here. The other way is to look for an input that tells the two apart, and
  to say "probably equal" where none is found: Fraser and Zeller do it with tests that a
  machine writes ("Mutation-Driven Generation of Unit Tests and Oracles", IEEE Transactions
  on Software Engineering 38(2), 2012, pp. 278 to 292, doi:10.1109/TSE.2011.93). Here both
  forms of each line were put into one program, and 60 000 signals made up for it were
  measured both ways, and 30 000 more with waves among them. Seventeen changes were told
  apart, between 17 and 39 114 times. The eight equal cases of the naming of a signal and
  two of its borders were told apart by no signal. That proves nothing. It is a second
  reading by something that does not think like the first.
- **Six more that no signal told apart, and were not equal.** Three stand on a border that
  has a meaning (a swing of a tenth of the level, the edge of a level), which signals made
  up at random do not hit and a test written for the border does. The other three were the
  three changes of one line, and that nothing could tell any of them apart was the hint:
  the line did nothing (`docs/LEARNED.md`, 178).
- **The lines that were written because of it were changed in turn.** The tool can make 13
  changes to the new rule. Eleven were noticed, one does not build, and one was not
  noticed and is a test now (`seven_in_ten_steps_of_a_ramp_are_of_a_size`).

### 22.4 Many runs, and what none of them failing says

- **The bound.** After n runs without a failure, a test that fails more often than about
  3 times in n would have been seen with 95 chances in 100 (J. A. Hanley and
  A. Lippman-Hand, "If Nothing Goes Wrong, Is Everything All Right? Interpreting Zero
  Numerators", JAMA 249(13), 1983, pp. 1743 to 1745). To the figure: 1 - 0.05^(1/n), which
  is 2.95 % for a hundred runs and 0.3 % for a thousand.
- **The tool.** `tools/soak.py` runs the tests of one crate over and over, each round on a
  computer that is busy in another way: with nothing else going on, with every processor
  taken, and with twice as many things going on as there are processors; and with one test
  at a time, with as many as there are processors, and with four times as many. With
  `--alone` every test is also run once in a process of its own, which is where a test fails
  that only passes because another ran before it. Section 21.8 has why noise is what finds
  such tests.
- **What it gave in 0.1.20.** The tests of the solver ran a hundred rounds, the 152 there were
  then, and none failed; with the thirty written since, eighteen rounds more and every test
  once by itself, and none failed. The tests of the PIC ran a hundred rounds and none
  failed. The tests of the chip of a board failed in ten of their first twenty-three
  rounds, each time the one test of the three crates that asked the clock on the wall:
  that three programs run on the chip at more than 1.3 times real time. Nine of the ten
  were rounds on a computer made busy on purpose, and one had nothing going on but the
  other tests of its crate, thirty-two at a time. The test measures slices of a hundredth
  of a second of the chip's time now, each at its quickest, and has a step of the check to
  itself (`speed`). Mended and taken in again (`--ignored`), the crate ran eighteen rounds
  more, which is what an afternoon had room for where one round is five minutes, and
  none failed. That is a weak bound by itself, rarer than about 17 times in a hundred;
  but at the rate it failed before, the old test would have failed in about 8 of them.
- **What it is not.** The tests of the application and of the ESP32 were not run this
  way: one round of the application's is ten minutes. And it says how often a test fails
  on this computer, made busy in these nine ways. Another computer is busy in its own.

### 22.5 Two more ways of asking, used on what the changes showed

- **A relation in place of an answer, for the measuring of a signal.** Section 21.1 has the
  method and who described it, and 0.1.19 used it on the solver. What measures a signal for
  the oscilloscope has the same trouble: nobody can say what an arbitrary run of samples
  should be called. But whatever it is, its figures have to be possible (the least not
  above the most, the mean between them, the effective value not below the mean, a duty
  between nothing and one, whole periods that fit into the samples); twice as large it has
  the same name, frequency and duty, and every figure exactly doubled; sampled twice as
  fast it has twice the frequency and the same name; and a name it was given it keeps when
  it is asked again. `whatever_the_signal_the_measure_holds_together` holds that over 2000
  signals of seven makes that a generator picks, the kind of test QuickCheck made usual
  (K. Claessen and J. Hughes, ICFP 2000, as cited earlier in this file), and it asks that
  each of the nine names is given at least once, so that it cannot pass by calling
  everything alike.
- **A place where a test makes the program fail.** What the step of the solver does when
  the equations of a stage cannot be solved had never run in a test: no circuit of the
  tests makes a matrix that cannot be solved at one length of step and can at a shorter
  one. The way out is old: a place in the program where a test can ask for the failure.
  The kernel of FreeBSD calls such places fail points (its manual page fail(9)), and the
  crate `fail` gives them to programs in Rust; both names are remembered here and were not
  read again for this. Kislap has one, in the tests only: `UNSOLVABLE` in `sim.rs` says of
  one stage of a step, so many times, that its equations have no one answer. With it two
  tests hold what six changes had shown to be unheld: a step that cannot be solved is tried
  again shorter, for each of its two stages; at the shortest step the error is given and
  the circuit stays at its moment; and when the equations can be solved again the circuit
  goes on. The place itself stands in a function that is there for the tests only, so that
  the tool that changes the solver does not count it (`docs/LEARNED.md`, 179).

## 23. Looked up on 12 December 2026, for chips that drift as they warm (0.1.20)

Section 16 has the parts of one piece. These are the chips. Every figure is from the sheet
of the maker, read from the file of the sheet, and a part whose sheet states nothing does
not drift. With "Parts drift as they warm" switched off, and at 25 °C with it on, every part
is what it was, to the last bit.

### 23.1 Regulators

| The part | What its sheet states | Where |
|---|---|---|
| 7805 | -1.1 mV/K | ST, L78, the C grade |
| 7806, 7808 | -0.8 mV/K | the same |
| 7809, 7812, 7815 | -1.0 mV/K | the same |
| 7824 | -1.5 mV/K | the same |
| 78M05 | -0.5 mV/K | ST, L78M |
| 7905 | -0.4 mV/K on -5 V | ST, L79 |
| 7912 | -0.8 mV/K on -12 V | the same |
| LM317T | 0.7 % between 0 °C and 125 °C | TI, LM317, p. 8 |
| LM338T | 1 % between 0 °C and 125 °C | TI, LM338, p. 7 |
| LM1084-5.0 | 0.5 % between -40 °C and 125 °C | TI, LM1084, p. 6 |
| AMS1117, every voltage | 0.5 % between -40 °C and 125 °C | AMS, AMS1117, p. 3 |
| LD1117V33 | 0.5 % between 0 °C and 125 °C | ST, LD1117, p. 9 |

Nothing is stated, and nothing moves, for the 78L05 and 78L12, the LM2940, the LF33, the
HT73xx and HT75xx, the XC6206, the LM337, the RT9013, the ME6211, the LP2985, the MIC5219 and
the LM317L. The AP2112 has 100 millionths for every kelvin without a way, and the sheet of
the MCP1700 could not be read.

- **A slope** is taken as it stands.
- **A share between two ends**, which a sheet calls temperature stability, says how much
  and not which way. A reference of the kind these parts have is highest somewhere between
  and falls off to both sides. It is taken as a bow that is highest in the middle of the
  range and lower by the share at either end. That is an assumption, and the only one here
  that changes a figure: a real part may have its top elsewhere.
- **The regulator of a board** is the same part and moves the same: the AMS1117-5.0 of the
  Arduino, and the AMS1117-3.3 of the one board of the ESP32 family that has it. The other
  two have an ME6211, whose sheet states nothing. An Arduino fed with 9 V at VIN in a room
  at 85 °C has 5.5 mV less on its rail than at 25 °C.

### 23.2 The 555

- TI's sheet of the LM555 (SNAS548, p. 5) states 50 millionths for every kelvin for a pulse
  and 150 for a part that runs by itself. The sheet of the LMC555 (SNAS558, p. 5) states
  75 for a part that runs by itself. The sheets of the TLC555 and the ICM7555 that were read
  state nothing, and those parts do not move.
- **Two figures, two thresholds.** A pulse ends when the capacitor has filled from nothing
  to the upper threshold, two thirds of the supply: it lasts RC ln 3, and is longer by
  2 / ln 3 times as much as that threshold is higher. A part that runs by itself with two
  equal resistors fills through both from the lower threshold to the upper and empties
  through one: its round is 3 RC ln 2, and is longer by (5 a + 2 b) / (3 ln 2), where a is
  the share by which the upper threshold is higher and b the share by which the lower one
  is lower. The two figures of the LM555 give a = 27.5 and b = 87.3 millionths for every
  kelvin. The one figure of the LMC555 is shared between its two thresholds alike: 22.3
  each.
- **What that leaves.** With other resistors than two equal ones the round moves a little
  differently than the sheet's one figure: the model has the thresholds, not the figure.
- By hand and on the bench of Kislap: an NE555 that runs by itself on 9 V with twice
  10 kΩ of metal film and 100 nF gives 475 Hz in a room at 85 °C and 486 Hz at -35 °C.

### 23.3 Op-amps

What moves is the voltage between the two inputs at which the output stands at nought, in
microvolts for every kelvin:

| The part | µV/K | Where |
|---|---|---|
| LM741 | 15 | TI, SNOSC25, p. 5 |
| LM358, LM2904 | 7 | TI, SLOS068, pp. 10 and 11 |
| LM324 | 7 | TI, SLOS066, p. 7 |
| TL071, TL072, TL074, TL081, TL082, TL084 | 18 | TI, SLOS080, p. 15, and SLOS081, p. 14 |
| LMV358 | 5 | TI, p. 6 |
| LF353 | 10 | TI, p. 4 |
| LF356 | 5 | TI, p. 6 |
| LMC6482 | 1 | TI, p. 6 |
| TLC272 | 0.3 | TI, p. 5 |
| OPA2134 | 2 | TI, p. 7 |
| LM833 | 2 | TI, p. 3 |
| CA3140 | 8 | Renesas, p. 4 |

- The figure of the TL07x and TL08x is that of the parts as they were made for decades. The
  new grade of the same sheets has 2.
- A sheet states how much, not which way: it is taken as rising. In a circuit that makes a
  hundred and one of what stands between its inputs, an LM358 shows 42.4 mV more at 85 °C
  than at 25 °C.
- Nothing was read, and nothing moves, for the NE5532 and NE5534, the MCP6001, MCP6002 and
  MCP6004 (their sheet is locked), the OP07, the OP27, the AD822, the LM318, the 4558 and
  the uA741.
- **Not in the model:** the current into the inputs and how it moves, the gain and the
  speed as they move, and anything of the chip of a board or of a module but its regulator.

## 24. Looked up on 12 December 2026, for the clap, measured (0.1.20)

Section 19 said that no paper gives one level for a clap. Two give levels, and a third
its pitch.

- **How loud.** Papadakis and Stavroulakis had people clap 60 cm from a sound level meter,
  in the eleven ways of holding the hands that Repp described ("Handclap for Acoustic
  Measurements: Optimal Application and Limitations", Acoustics 2(2), 2020, pp. 224 to 245,
  doi:10.3390/acoustics2020015, table 1). The mean was between 76.0 dB and 85.2 dB by the
  way of holding them, with 4.5 dB to 7.5 dB of spread, and the loudest clap of a way between
  86.1 dB and 97.0 dB. The way most people clap when nobody tells them how (63.6 % of them)
  gave the 85.2 dB, and 96.3 dB at the most. De Vos, Papadakis and Stavroulakis measured
  0.6 m from the person, with the weighting of the ear: 89.5 dB for men and 87.9 dB for
  women with bare hands, a hundred and twenty claps each ("Improved Source Characteristics
  of a Handclap for Acoustic Measurements: Utilization of a Leather Glove", Acoustics 2(4),
  2020, doi:10.3390/acoustics2040045).
- **How high.** Seetharaman and Tarzia found the most of it around 1 kHz, falling by 5 dB an
  octave to either side ("The Hand Clap as an Impulse Source for Measuring Room Acoustics",
  132nd Convention of the Audio Engineering Society, 2012). A clap with flat hands reaches
  to about 10 kHz, as Repp is quoted in the first paper.
- **What they do not say** is how fast their meters were, and a clap is over in a few
  thousandths of a second: a meter with the usual fast needle (an eighth of a second) shows
  far less than the pressure at its height.
- **Kislap's clap** is 110 dB for 20 ms at 2.5 kHz. A fast meter would read that as
  110 + 10 log10(1 - e^(-0.02 / 0.125)) = 101.7 dB. If their meters were fast, it is the
  loudest clap of the first paper heard from 35 cm in place of 60 cm, since
  20 log10(60 / 35) = 4.7 dB. That is a clap beside a microphone, which is what the lessons
  say it is. Its pitch is inside what was measured. Its length is not held against anything.
- **What was done.** The figure was left as it is, and is no longer only taken: it stands
  at the loud end of what was measured, and the page of the part says where. The noise of
  the microphone is as section 19 left it.
