# The sums Kislap is held to

This page is written by `python tools/byhand_ledger.py`. Do not edit it by hand.

A student works a circuit out on paper and then builds it in Kislap. If the two do not agree,
one of them is wrong, and the student cannot tell which. So the sums of the textbook are tried
against Kislap itself, every time the tests are run (`crates/kislap-app/src/byhand.rs`):

- the circuit is built from the parts of the application as they come off the list (a 1N4148,
  an LM741, an NE555), wired pin to pin, and run as the application runs it;
- what is measured is measured as the application measures it: a voltage between two points,
  the current into a leg, the readings of the oscilloscope, or the part of a trace that is a
  sine of the frequency that was fed in, with its phase;
- the sum is worked out beside it from the values of the parts, as the book has it;
- the two have to agree to within what is said in the last column. Where the sum is exact that
  is a thousandth. Where the book rounds (a diode drops 0.7 V, a transistor that is on keeps
  0.2 V) it is a few hundredths, and where that is so there is usually a second line with the
  sum done to the end, which agrees far closer.

There are 563 sums on this page, in 356 circuits. A test fails when one of them is
not held, and `tools\check.ps1` counts them in its step `byhand`.

What stands under "on the bench" changes only when Kislap does. The same step holds every
figure of a run against this page, and the page is not written again while one has moved by
more than its last place without a reason on record. The end of the page has every figure
that has moved from one version to the next, and why.

## What it does not hold

- **More of real parts than their tolerance.** Every part has the value that is printed on
  it, but for the last part of this page. There "Parts as they are bought" is switched on: each
  piece is off by its own share of what its kind allows, and the circuit is held between its
  worst cases, reckoned by hand from the tolerances, and to the sum itself with the pieces as
  they came. No part drifts with its age here, and no two pieces of a circuit are matched.
- **Heat.** What a part turns into heat is held; how warm it gets, and what burns, is the
  application's (`docs/TESTS.md`).
- **Radio, motors, boards and their programs.** They have tests of their own, against their
  sheets and against real programs.
- **Whether a real part does the same.** These are the sums of the book against the model of
  the part. The model has the figures of the sheet (`docs/PARTS.md`); a real LM741 on a real
  bench is within the spread of its sheet, not on its typical value.

## What it found when it was first run

- An op-amp that was driven all the way went on past where its sheet says it stops: by 30 mV
  for each volt a microsecond of slew rate. That is nothing for an LM741, a quarter of a volt
  for a TL072, 1.2 V for an LM318, and it put the output of an op-amp that reaches its rails
  beyond its own supply. Mended in 0.1.16 (`kislap-sim`, `OPAMP_OVER`), and held here for all
  of them.
- A 555 with a small resistor to the supply runs a little slower than `1.44 / ((RA + 2 RB) C)`
  says: the leg that empties the capacitor keeps a tenth of a volt. A real one does the same.
  Both sums are on the page.
- The ripple behind a rectifier is less than `I / (f C)` by a tenth or more, as the books say
  when they give that sum: it takes the capacitor to empty for the whole time between two
  peaks.


## How many, of each kind

| kind | sums |
|---|---|
| The amplifier that was compared with another program | 5 |
| Steady currents: Ohm, Kirchhoff, dividers, a bridge, meters | 21 |
| Cells and batteries: what a load gets from one, and how long one lasts | 10 |
| Diodes, LEDs, zeners and rectifiers | 44 |
| Transistors: switches, bias, gain, MOSFETs and a JFET | 32 |
| Capacitors and coils in time | 15 |
| Alternating voltage: reactance, filters, resonance, what a meter reads, a transformer | 32 |
| The 555 and regulators | 23 |
| Comparators and triggers | 6 |
| Op-amps: adding, subtracting, integrating, clipping | 15 |
| Op-amps: the gain two resistors set, for every op-amp on the list | 145 |
| Op-amps: how far they swing and how fast they are, for every op-amp on the list | 145 |
| Parts as they are bought: between their worst cases, and exact for the pieces as they came | 36 |
| Parts as they warm: what their sheets say a degree does to them | 29 |
| A two-wire bus that a PIC makes pin by pin: what the sensor on it says | 2 |
| A four-wire bus that a PIC makes pin by pin: what the radio on it says | 3 |

## The amplifier that was compared with another program

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| an LM741 with 10 kΩ and 20 kΩ, fed 2 V from peak to peak at 1 kHz, on two batteries of 15 V | Vout = Vin × R2 / R1 = 4 V from peak to peak | 4.00 V | 3.98 V | 0.50 % | 1 % |
| 〃 | with the 50 Ω of the generator beside R1: Vin × R2 / (R1 + 50 Ω) | 3.98 V | 3.98 V | 0.00 % | 0.2 % |
| the same on ±12 V, as the other program had it | what the other program shows: 3.99 V | 3.99 V | 3.98 V | 0.25 % | 0.5 % |
| the same on ±12 V with a generator that has no resistance, as the other program's has | what the other program shows: 3.99 V | 3.99 V | 4.00 V | 0.25 % | 0.5 % |
| the same with its two supplies changed over, as it was copied from the picture | it does not amplify: a few thousandths of a volt come through its two resistors | at most 10.0 mV | 3.02 mV |  | below it |

## Steady currents: Ohm, Kirchhoff, dividers, a bridge, meters

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| 9 V across 1 kΩ | I = V / R | 9.00 mA | 9.00 mA | 0.00 % | 0.1 % |
| 〃 | P = V × I = V² / R | 81.0 mW | 81.0 mW | 0.00 % | 0.1 % |
| 12 V over 1 kΩ, 2.2 kΩ and 3.3 kΩ in a row | I = V / (R1 + R2 + R3) | 1.85 mA | 1.85 mA | 0.00 % | 0.1 % |
| 〃 | V1 = I × R1 | 1.85 V | 1.85 V | 0.00 % | 0.1 % |
| 〃 | V2 = I × R2 | 4.06 V | 4.06 V | 0.00 % | 0.1 % |
| 〃 | V3 = I × R3 | 6.09 V | 6.09 V | 0.00 % | 0.1 % |
| 12 V over 1 kΩ, 2.2 kΩ and 4.7 kΩ side by side | I = V / R with 1 / R = 1 / R1 + 1 / R2 + 1 / R3 | 20.0 mA | 20.0 mA | 0.00 % | 0.1 % |
| 〃 | what leaves the source is what the three take together | 20.0 mA | 20.0 mA | 0.00 % | 0.1 % |
| 10 V over 3.3 kΩ and 4.7 kΩ | Vout = V × R2 / (R1 + R2) | 5.88 V | 5.87 V | 0.00 % | 0.1 % |
| the same with 10 kΩ on its output | Vout = V × Rp / (R1 + Rp), Rp = R2 and RL side by side | 4.92 V | 4.92 V | 0.00 % | 0.1 % |
| 12 V over 6 kΩ and 3 kΩ, with 2.00 kΩ on it | V = Vth × RL / (Rth + RL), Vth = 4 V, Rth = 2 kΩ | 2.00 V | 2.00 V | 0.00 % | 0.1 % |
| 12 V over 6 kΩ and 3 kΩ, with 1.00 kΩ on it | V = Vth × RL / (Rth + RL), Vth = 4 V, Rth = 2 kΩ | 1.33 V | 1.33 V | 0.00 % | 0.1 % |
| 12 V over 6 kΩ and 3 kΩ, with 470 Ω on it | V = Vth × RL / (Rth + RL), Vth = 4 V, Rth = 2 kΩ | 761 mV | 761 mV | 0.00 % | 0.1 % |
| 9 V through 1 kΩ and 5 V through 2.2 kΩ on one point, with 3.3 kΩ to ground | V = (V1 / R1 + V2 / R2) / (1 / R1 + 1 / R2 + 1 / R3) | 6.41 V | 6.41 V | 0.00 % | 0.1 % |
| a bridge on 10 V: 1 kΩ over 2 kΩ, and 1.5 kΩ over 3 kΩ | R1 / R2 = R3 / R4: nothing across it | 0 V | 2.22 nV | 2.22 nV | 1.00 µV |
| the same with 3.3 kΩ for the 3 kΩ | Vab = V × (R2 / (R1 + R2) - R4 / (R3 + R4)) | -208 mV | -208 mV | 0.00 % | 0.1 % |
| a 9 V battery with 1.5 Ω of its own, feeding 10 Ω | V = E × R / (R + r) | 7.83 V | 7.83 V | 0.00 % | 0.1 % |
| the same feeding 1.5 Ω, as much as it has itself | P = E² / (4 r): the most it can give | 13.5 W | 13.5 W | 0.00 % | 0.1 % |
| a 10 kΩ knob across 5 V, three tenths of the way down from its top | V = 5 V × (1 - 0.3) | 3.50 V | 3.50 V | 0.02 % | 0.1 % |
| a voltmeter of 10 MΩ across the lower of two 1 MΩ on 10 V | it reads V × Rp / (R + Rp), Rp = 1 MΩ and 10 MΩ side by side: not 5 V | 4.76 V | 4.76 V | 0.00 % | 0.1 % |
| an ammeter in a row with 100 Ω on 5 V | I = V / (R + 0.1 Ω of the meter) | 50.0 mA | 50.0 mA | 0.00 % | 0.1 % |

## Cells and batteries: what a load gets from one, and how long one lasts

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| A fresh 9 V block, 9.72 V with 1.7 Ω inside it, on 330 Ω | V = E × R / (R + r) | 9.67 V | 9.67 V | 0.00 % | 0.1 % |
| 〃 | I = E / (R + r) | 29.3 mA | 29.3 mA | 0.00 % | 0.1 % |
| The same block half empty, 7.65 V with 7.225 Ω inside it, on 330 Ω | V = E × R / (R + r) | 7.49 V | 7.49 V | 0.00 % | 0.1 % |
| 〃 | I = E / (R + r) | 22.7 mA | 22.7 mA | 0.00 % | 0.1 % |
| Two fresh AA cells in a row on 10 Ω | V = 2 E × R / (R + 2 r) | 3.15 V | 3.15 V | 0.00 % | 0.1 % |
| Two fresh AA cells side by side on 1 Ω | V = E × R / (R + r / 2) | 1.51 V | 1.51 V | 0.00 % | 0.1 % |
| 〃 | each cell gives half of what the load takes | 753 mA | 753 mA | 0.00 % | 0.1 % |
| A holder of four fresh AA cells on 10 Ω | V = 4 E × R / (R + r) | 6.06 V | 6.06 V | 0.00 % | 0.1 % |
| A coin cell, 0.235 Ah, on 15 kΩ until nothing is left | t = Q / I, with I = V / R at the 3 V printed on it | 1175 h | 1240 h | 5.53 % | 6 % |
| A lithium-ion cell, 2.5 Ah, on 1.44 Ω until nothing is left | t = Q / I, with I = V / R at the 3.6 V printed on it | 1.00 h | 0.97 h | 3.20 % | 6 % |

## Diodes, LEDs, zeners and rectifiers

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| a 1N4148 and 1.00 kΩ on 5.00 V | I = (V - 0.7 V) / R | 4.30 mA | 4.35 mA | 1.10 % | 3 % |
| 〃 | the same by the curve of the diode itself | 4.35 mA | 4.35 mA | 0.00 % | 0.2 % |
| a 1N4007 and 100 Ω on 12.0 V | I = (V - 0.7 V) / R | 113 mA | 112 mA | 0.70 % | 3 % |
| 〃 | the same by the curve of the diode itself | 112 mA | 112 mA | 0.00 % | 0.2 % |
| a 1N5819 and 100 Ω on 5.00 V | I = (V - 0.3 V) / R | 47.0 mA | 47.2 mA | 0.38 % | 5 % |
| 〃 | the same by the curve of the diode itself | 47.2 mA | 47.2 mA | 0.00 % | 0.2 % |
| an LED, red, with 155 Ω on 5.00 V | I = (V - 1.9 V) / R | 20.0 mA | 20.0 mA | 0.00 % | 1 % |
| an LED, red, with 470 Ω on 9.00 V | I = (V - 1.9 V) / R | 15.1 mA | 15.2 mA | 0.52 % | 2 % |
| an LED, orange, with 150 Ω on 5.00 V | I = (V - 2 V) / R | 20.0 mA | 20.0 mA | 0.00 % | 1 % |
| an LED, orange, with 470 Ω on 9.00 V | I = (V - 2 V) / R | 14.9 mA | 15.0 mA | 0.55 % | 2 % |
| an LED, yellow, with 148 Ω on 5.00 V | I = (V - 2.05 V) / R | 20.0 mA | 20.0 mA | 0.00 % | 1 % |
| an LED, yellow, with 470 Ω on 9.00 V | I = (V - 2.05 V) / R | 14.8 mA | 14.9 mA | 0.57 % | 2 % |
| an LED, green, with 145 Ω on 5.00 V | I = (V - 2.1 V) / R | 20.0 mA | 20.0 mA | 0.00 % | 1 % |
| an LED, green, with 470 Ω on 9.00 V | I = (V - 2.1 V) / R | 14.7 mA | 14.8 mA | 0.59 % | 2 % |
| an LED, blue, with 95.0 Ω on 5.00 V | I = (V - 3.1 V) / R | 20.0 mA | 20.0 mA | 0.00 % | 1 % |
| an LED, blue, with 470 Ω on 9.00 V | I = (V - 3.1 V) / R | 12.6 mA | 12.7 mA | 1.42 % | 2 % |
| an LED, white, with 95.0 Ω on 5.00 V | I = (V - 3.1 V) / R | 20.0 mA | 20.0 mA | 0.00 % | 1 % |
| an LED, white, with 470 Ω on 9.00 V | I = (V - 3.1 V) / R | 12.6 mA | 12.7 mA | 1.42 % | 2 % |
| an LED, warm white, with 100 Ω on 5.00 V | I = (V - 3 V) / R | 20.0 mA | 20.0 mA | 0.00 % | 1 % |
| an LED, warm white, with 470 Ω on 9.00 V | I = (V - 3 V) / R | 12.8 mA | 12.9 mA | 1.35 % | 2 % |
| an LED, pink, with 95.0 Ω on 5.00 V | I = (V - 3.1 V) / R | 20.0 mA | 20.0 mA | 0.00 % | 1 % |
| an LED, pink, with 470 Ω on 9.00 V | I = (V - 3.1 V) / R | 12.6 mA | 12.7 mA | 1.42 % | 2 % |
| an LED, infrared (940 nm), with 188 Ω on 5.00 V | I = (V - 1.25 V) / R | 20.0 mA | 20.0 mA | 0.00 % | 1 % |
| an LED, infrared (940 nm), with 470 Ω on 9.00 V | I = (V - 1.25 V) / R | 16.5 mA | 16.5 mA | 0.34 % | 2 % |
| an LED, ultraviolet (395 nm), with 85.0 Ω on 5.00 V | I = (V - 3.3 V) / R | 20.0 mA | 20.0 mA | 0.00 % | 1 % |
| an LED, ultraviolet (395 nm), with 470 Ω on 9.00 V | I = (V - 3.3 V) / R | 12.1 mA | 12.3 mA | 1.56 % | 2 % |
| a 3.3 V zener behind 1.4 kΩ on 10.3 V | Vout = Vz, with (V - Vz) / R = 5 mA through it | 3.30 V | 3.30 V | 0.00 % | 1 % |
| a 3.3 V zener behind 1.4 kΩ on 10.3 V, with a load that takes 2 mA | Vout = Vz still: 3 mA are left to the zener | 3.30 V | 3.28 V | 0.59 % | 1 % |
| a 5.1 V zener behind 1.4 kΩ on 12.1 V | Vout = Vz, with (V - Vz) / R = 5 mA through it | 5.10 V | 5.10 V | 0.00 % | 1 % |
| a 5.1 V zener behind 1.4 kΩ on 12.1 V, with a load that takes 2 mA | Vout = Vz still: 3 mA are left to the zener | 5.10 V | 5.08 V | 0.38 % | 1 % |
| a 9.1 V zener behind 1.4 kΩ on 16.1 V | Vout = Vz, with (V - Vz) / R = 5 mA through it | 9.10 V | 9.10 V | 0.00 % | 1 % |
| a 9.1 V zener behind 1.4 kΩ on 16.1 V, with a load that takes 2 mA | Vout = Vz still: 3 mA are left to the zener | 9.10 V | 9.08 V | 0.22 % | 1 % |
| a 12 V zener behind 1.4 kΩ on 19 V | Vout = Vz, with (V - Vz) / R = 5 mA through it | 12.0 V | 12.0 V | 0.00 % | 1 % |
| a 12 V zener behind 1.4 kΩ on 19 V, with a load that takes 2 mA | Vout = Vz still: 3 mA are left to the zener | 12.0 V | 12.0 V | 0.16 % | 1 % |
| 20 V of alternating voltage, 50 Hz, through a 1N4007 into 1 kΩ | the peak: Vp - 0.7 V | 19.3 V | 19.3 V | 0.03 % | 2 % |
| 〃 | its mean: (Vp - 0.7 V) / π | 6.14 V | 6.04 V | 1.70 % | 3 % |
| 〃 | it comes once in every turn: 50 Hz | 50.0 Hz | 50.0 Hz | 0.00 % | 0.5 % |
| the same with 470 µF across the 1 kΩ | the ripple: I / (f C), I = (Vp - 0.7 V) / R | 821 mV | 751 mV | 8.57 % | 15 % |
| 〃 | its mean: the peak less half the ripple | 18.9 V | 18.9 V | 0.12 % | 1 % |
| the same 20 V through four 1N4007 as a bridge into 1 kΩ | the peak: Vp - 2 × 0.7 V | 18.6 V | 18.6 V | 0.09 % | 2 % |
| 〃 | its mean: 2 (Vp - 1.4 V) / π | 11.8 V | 11.4 V | 3.38 % | 5 % |
| 〃 | it comes twice in every turn: 100 Hz | 100 Hz | 100 Hz | 0.00 % | 0.5 % |
| the bridge with 470 µF across the 1 kΩ | the ripple: I / (2 f C), I = (Vp - 1.4 V) / R | 396 mV | 339 mV | 14.41 % | 15 % |
| the same 20 V through a W10M bridge into 1 kΩ | the peak: Vp - 2 × 0.7 V | 18.6 V | 18.7 V | 0.32 % | 2 % |

## Transistors: switches, bias, gain, MOSFETs and a JFET

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| a 2N2222A switching 220 Ω on 5 V, its base fed through 1 kΩ | IC = (VCC - 0.2 V) / RC | 21.8 mA | 22.5 mA | 3.08 % | 5 % |
| 〃 | IB = (VCC - 0.7 V) / RB | 4.30 mA | 4.27 mA | 0.80 % | 3 % |
| 〃 | it is all the way on: VCE under 0.3 V | at most 300 mV | 52.0 mV |  | below it |
| a 2N3906 above 220 Ω on 5 V, its base pulled down through 1 kΩ | IC = (VCC - 0.2 V) / RC | 21.8 mA | 22.6 mA | 3.64 % | 5 % |
| a 2N3904 on 12 V with 1 MΩ to its base and 2.2 kΩ to its collector | IB = (VCC - 0.7 V) / RB | 11.3 µA | 11.3 µA | 0.13 % | 1 % |
| 〃 | IC = β × IB, β = 200 | 2.26 mA | 2.26 mA | 0.13 % | 2 % |
| 〃 | VC = VCC - IC × RC | 7.03 V | 7.02 V | 0.09 % | 2 % |
| a 2N3904 on 12 V: 10 kΩ over 2.2 kΩ to its base, 3.3 kΩ above it, 1 kΩ below | VB = VCC × R2 / (R1 + R2) | 2.16 V | 2.15 V | 0.61 % | 2 % |
| 〃 | VE = VB - 0.7 V | 1.46 V | 1.48 V | 0.78 % | 3 % |
| 〃 | IC = IE = VE / RE | 1.46 mA | 1.48 mA | 0.78 % | 3 % |
| 〃 | VC = VCC - IC × RC | 7.17 V | 7.16 V | 0.19 % | 2 % |
| the same amplifying 10.0 mV at 1 kHz | Av = -RC / (RE + re), re = 26 mV / IE | 3.2424 times | 3.2269 times | 0.48 % | 2 % |
| 〃 | and turned over: half a turn | 180.00° | 180.50° | 0.50° | 3.00° |
| the same amplifying 1.00 mV at 1 kHz | Av = -RC / re, re = 26 mV / IE, with 100 µF round RE | 185.8071 times | 186.4489 times | 0.35 % | 3 % |
| 〃 | and turned over: half a turn, less the few degrees the 100 µF takes at 1 kHz | 180.00° | 185.94° | 5.94° | 8.00° |
| a 2N3904 as a follower: 5 V at its base, 1 kΩ below its emitter | VE = VB - 0.7 V | 4.30 V | 4.30 V | 0.05 % | 2 % |
| 2N7000 switching 100 Ω on 12.0 V, 10 V at its gate | I = V / (R + RDS), RDS = 1 / (k (VGS - Vth)) | 119 mA | 119 mA | 0.00 % | 0.5 % |
| 〃 | by the rule of thumb, a switch that is shut: I = V / R | 120 mA | 119 mA | 0.62 % | 5 % |
| 2N7000 with half its threshold at its gate | it is off: nothing passes | at most 1.00 µA | 24.0 pA |  | below it |
| IRLZ44N switching 6.00 Ω on 12.0 V, 10 V at its gate | I = V / (R + RDS), RDS = 1 / (k (VGS - Vth)) | 2.00 A | 2.00 A | 0.00 % | 0.5 % |
| 〃 | by the rule of thumb, a switch that is shut: I = V / R | 2.00 A | 2.00 A | 0.17 % | 5 % |
| IRLZ44N with half its threshold at its gate | it is off: nothing passes | at most 1.00 µA | 24.0 pA |  | below it |
| IRF520 switching 12.0 Ω on 12.0 V, 10 V at its gate | I = V / (R + RDS), RDS = 1 / (k (VGS - Vth)) | 978 mA | 978 mA | 0.03 % | 0.5 % |
| 〃 | by the rule of thumb, a switch that is shut: I = V / R | 1.00 A | 978 mA | 2.23 % | 5 % |
| IRF520 with half its threshold at its gate | it is off: nothing passes | at most 1.00 µA | 24.0 pA |  | below it |
| a 2N7000 with 2 V at its gate and 270 Ω to 5 V | ID = k / 2 × (VGS - Vth)² | 15.2 mA | 15.5 mA | 1.66 % | 3 % |
| 〃 | the same with what the drain voltage adds: × (1 + λ VDS), λ = 0.02 / V | 15.5 mA | 15.5 mA | 0.00 % | 0.5 % |
| a 2N5457 with its gate on its source, and 1 kΩ to 5 V | ID = IDSS | 3.00 mA | 3.06 mA | 1.94 % | 3 % |
| 〃 | the same with what the drain voltage adds: × (1 + λ VDS), λ = 0.01 / V | 3.06 mA | 3.06 mA | 0.00 % | 0.5 % |
| a 2N5457 on 12 V with 2.2 kΩ above it and 470 Ω below, its gate to ground | ID = IDSS (1 - VGS / VP)², with VGS = -ID × RS | 1.19 mA | 1.23 mA | 3.84 % | 6 % |
| 〃 | VGS = -ID × RS | -557 mV | -579 mV | 3.84 % | 6 % |
| 〃 | the same with what the drain voltage adds: × (1 + λ VDS), λ = 0.01 / V | 1.23 mA | 1.23 mA | 0.00 % | 0.5 % |

## Capacitors and coils in time

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| 5 V into 100 nF through 10 kΩ | after 1 τ: V (1 - e^-1), τ = R C = 1 ms | 3.16 V | 3.16 V | 0.00 % | 0.3 % |
| 〃 | after 2 τ: V (1 - e^-2), τ = R C = 1 ms | 4.32 V | 4.32 V | 0.00 % | 0.3 % |
| 〃 | after 3 τ: V (1 - e^-3), τ = R C = 1 ms | 4.75 V | 4.75 V | 0.00 % | 0.3 % |
| 〃 | after 5 τ: V (1 - e^-5), τ = R C = 1 ms | 4.97 V | 4.97 V | 0.00 % | 0.3 % |
| 100 nF at 5 V, left to 10 kΩ | after 1 τ: V e^-1 | 1.84 V | 1.84 V | 0.00 % | 0.5 % |
| 〃 | after 2 τ: V e^-2 | 677 mV | 677 mV | 0.00 % | 0.5 % |
| 〃 | after 3 τ: V e^-3 | 249 mV | 249 mV | 0.02 % | 0.5 % |
| two 100 nF side by side, charged through 10 kΩ | C = C1 + C2: after one τ = R C, 63.2 % of V | 3.16 V | 3.16 V | 0.00 % | 0.3 % |
| two 100 nF in a row, charged through 10 kΩ | C = C1 C2 / (C1 + C2): after one τ = R C, 63.2 % of V | 3.16 V | 3.16 V | 0.00 % | 0.3 % |
| 5 V into 10 mH through 100 Ω | after 1 τ: V / R × (1 - e^-1), τ = L / R | 31.6 mA | 31.6 mA | 0.00 % | 0.3 % |
| 〃 | after 3 τ: V / R × (1 - e^-3), τ = L / R | 47.5 mA | 47.5 mA | 0.00 % | 0.3 % |
| the same with a coil that has 20 Ω of its own | after 1 τ: V / R × (1 - e^-1), τ = L / R | 26.3 mA | 26.3 mA | 0.00 % | 0.3 % |
| 〃 | after 3 τ: V / R × (1 - e^-3), τ = L / R | 39.6 mA | 39.6 mA | 0.00 % | 0.3 % |
| 5 V into 10 mH and 100 nF in a row, through 10 Ω | it rings at f = 1 / (2 π) × √(1 / (L C) - (R / 2 L)²) | 5.03 kHz | 5.04 kHz | 0.06 % | 1 % |
| 〃 | and first swings to V (1 + e^(-π R / (2 L ω))) | 9.76 V | 9.76 V | 0.00 % | 1 % |

## Alternating voltage: reactance, filters, resonance, what a meter reads, a transformer

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| 100 nF across 1 V at 1 kHz | I = V / Xc, Xc = 1 / (2 π f C) | 628 µA | 628 µA | 0.01 % | 0.5 % |
| 〃 | the current is a quarter turn ahead of the voltage | 90.00° | 90.00° | 0.00° | 1.00° |
| 10 mH across 1 V at 1 kHz | I = V / XL, XL = 2 π f L | 15.9 mA | 15.9 mA | 0.00 % | 0.5 % |
| 〃 | the current is a quarter turn behind the voltage | -90.00° | -90.00° | 0.00° | 1.00° |
| 1 kΩ and 100 nF as a low-pass filter, at a tenth of its corner of 1.59 kHz | Vout / Vin = 1 / √(1 + (f / fc)²), fc = 1 / (2 π R C) | 0.9950 times | 0.9950 times | 0.00 % | 0.5 % |
| 〃 | and late by atan(f / fc) | -5.71° | -5.71° | 0.00° | 1.00° |
| 1 kΩ and 100 nF as a low-pass filter, at just its corner of 1.59 kHz | Vout / Vin = 1 / √(1 + (f / fc)²), fc = 1 / (2 π R C) | 0.7071 times | 0.7071 times | 0.00 % | 0.5 % |
| 〃 | and late by atan(f / fc) | -45.00° | -45.00° | 0.00° | 1.00° |
| 1 kΩ and 100 nF as a low-pass filter, at ten times its corner of 1.59 kHz | Vout / Vin = 1 / √(1 + (f / fc)²), fc = 1 / (2 π R C) | 0.0995 times | 0.0995 times | 0.00 % | 0.5 % |
| 〃 | and late by atan(f / fc) | -84.29° | -84.29° | 0.00° | 1.00° |
| 1 kΩ and 100 nF as a high-pass filter, at a tenth of its corner of 1.59 kHz | Vout / Vin = (f / fc) / √(1 + (f / fc)²), fc = 1 / (2 π R C) | 0.0995 times | 0.0995 times | 0.00 % | 0.5 % |
| 〃 | and early by 90° - atan(f / fc) | 84.29° | 84.29° | 0.00° | 1.00° |
| 1 kΩ and 100 nF as a high-pass filter, at just its corner of 1.59 kHz | Vout / Vin = (f / fc) / √(1 + (f / fc)²), fc = 1 / (2 π R C) | 0.7071 times | 0.7071 times | 0.00 % | 0.5 % |
| 〃 | and early by 90° - atan(f / fc) | 45.00° | 45.00° | 0.00° | 1.00° |
| 1 kΩ and 100 nF as a high-pass filter, at ten times its corner of 1.59 kHz | Vout / Vin = (f / fc) / √(1 + (f / fc)²), fc = 1 / (2 π R C) | 0.9950 times | 0.9950 times | 0.00 % | 0.5 % |
| 〃 | and early by 90° - atan(f / fc) | 5.71° | 5.71° | 0.00° | 1.00° |
| 10 mH and 100 Ω as a low-pass filter, at its corner | Vout / Vin = 1 / √2 at fc = R / (2 π L) | 0.7071 times | 0.7071 times | 0.00 % | 0.5 % |
| 〃 | and late by an eighth of a turn | -45.00° | -45.00° | 0.00° | 1.00° |
| 10 mH, 100 nF and 100 Ω in a row, at its resonance: 5.03 kHz | VR / Vin = R / √(R² + (XL - Xc)²) | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| 〃 | f0 = 1 / (2 π √(L C)): the current is in step with the voltage | 0.00° | -0.01° | 0.01° | 1.00° |
| 〃 | and the capacitor has Q times what is fed in, Q = √(L / C) / R | 3.1623 times | 3.1621 times | 0.00 % | 1 % |
| 10 mH, 100 nF and 100 Ω in a row, at half its resonance: 2.52 kHz | VR / Vin = R / √(R² + (XL - Xc)²) | 0.2063 times | 0.2063 times | 0.01 % | 0.5 % |
| 10 mH, 100 nF and 100 Ω in a row, at twice its resonance: 10.1 kHz | VR / Vin = R / √(R² + (XL - Xc)²) | 0.2063 times | 0.2063 times | 0.01 % | 0.5 % |
| 10 mH, 100 nF and 100 Ω in a row, at the lower edge of its band: 4.30 kHz | VR / Vin = R / √(R² + (XL - Xc)²) | 0.7071 times | 0.7072 times | 0.01 % | 0.5 % |
| a sine of 10 V at 1 kHz across 1 kΩ | Vrms = Vp / √2 | 7.07 V | 7.07 V | 0.00 % | 0.5 % |
| 〃 | P = Vrms² / R | 50.0 mW | 50.0 mW | 0.00 % | 1 % |
| a square of 10 V at 1 kHz across 1 kΩ | Vrms = Vp | 10.0 V | 10.0 V | 0.00 % | 0.5 % |
| 〃 | P = Vrms² / R | 100 mW | 100 mW | 0.00 % | 1 % |
| a triangle of 10 V at 1 kHz across 1 kΩ | Vrms = Vp / √3 | 5.77 V | 5.77 V | 0.00 % | 0.5 % |
| 〃 | P = Vrms² / R | 33.3 mW | 33.3 mW | 0.00 % | 1 % |
| 220 V of mains into a transformer of 220 V to 12 V, 1 A, with 12 Ω on it | Vs = Vp × Ns / Np = 12 V, at the 1 A it is made for | 12.0 V | 12.0 V | 0.07 % | 1 % |
| the same with nothing on it | fifteen hundredths more than it is named for, as its sheet says of one of 12 VA | 13.8 V | 13.8 V | 0.06 % | 1 % |

## The 555 and regulators

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| NE555 on 9 V: 1.00 kΩ to the supply, 10.0 kΩ below it, and 100 nF | f = 1.44 / ((RA + 2 RB) C) | 686 Hz | 678 Hz | 1.12 % | 3 % |
| 〃 | the same with what its discharge leg keeps while it empties the capacitor | 678 Hz | 678 Hz | 0.01 % | 0.5 % |
| 〃 | it is high for (RA + RB) / (RA + 2 RB) of the time | 52.38 % | 51.66 % | 1.37 % | 3 % |
| NE555 on 9 V: 10.0 kΩ to the supply, 100 kΩ below it, and 10.0 µF | f = 1.44 / ((RA + 2 RB) C) | 686 mHz | 686 mHz | 0.00 % | 3 % |
| 〃 | the same with what its discharge leg keeps while it empties the capacitor | 686 mHz | 686 mHz | 0.06 % | 0.5 % |
| 〃 | it is high for (RA + RB) / (RA + 2 RB) of the time | 52.38 % | 52.00 % | 0.73 % | 3 % |
| TLC555 on 9 V: 4.70 kΩ to the supply, 47.0 kΩ below it, and 10.0 nF | f = 1.44 / ((RA + 2 RB) C) | 1.46 kHz | 1.46 kHz | 0.07 % | 3 % |
| 〃 | the same with what its discharge leg keeps while it empties the capacitor | 1.46 kHz | 1.46 kHz | 0.16 % | 0.5 % |
| 〃 | it is high for (RA + RB) / (RA + 2 RB) of the time | 52.38 % | 52.01 % | 0.70 % | 3 % |
| an NE555 with 100 kΩ and 1 µF, pushed once | its pulse lasts 1.1 × R × C | 110 ms | 110 ms | 0.18 % | 1 % |
| a 7805 fed 9 V, with 100 Ω on it | Vout = 5 V, whatever it is fed above 7 V | 5.00 V | 5.00 V | 0.00 % | 1 % |
| a 7805 fed 12 V, with 100 Ω on it | Vout = 5 V, whatever it is fed above 7 V | 5.00 V | 5.00 V | 0.03 % | 1 % |
| a 7805 fed 24 V, with 100 Ω on it | Vout = 5 V, whatever it is fed above 7 V | 5.00 V | 5.01 V | 0.15 % | 1 % |
| a 7805 fed 6 V, with 100 Ω on it | it needs 2 V for itself: Vout = Vin - 2 V | 4.00 V | 4.00 V | 0.03 % | 1 % |
| a 7805 fed 12 V, with 10 Ω on it | the heat: P = (Vin - Vout) × I | 3.50 W | 3.56 W | 1.67 % | 3 % |
| an AMS1117-3.3 fed 5 V, with 33 Ω on it | Vout = 3.3 V | 3.30 V | 3.30 V | 0.13 % | 1 % |
| an LM317T with 240 Ω and 720 Ω on 15 V | Vout = 1.25 V × (1 + R2 / R1) | 5.00 V | 5.05 V | 1.02 % | 1.5 % |
| 〃 | the same with the 50 µA of its third leg: + 50 µA × R2 | 5.04 V | 5.05 V | 0.30 % | 0.5 % |
| an LM317T with 240 Ω and 1.50 kΩ on 15 V | Vout = 1.25 V × (1 + R2 / R1) | 9.06 V | 9.15 V | 0.95 % | 1.5 % |
| 〃 | the same with the 50 µA of its third leg: + 50 µA × R2 | 9.14 V | 9.15 V | 0.12 % | 0.5 % |
| a 7905 fed -9 V, with 100 Ω on it | Vout = -5 V | -5.00 V | -5.00 V | 0.01 % | 1 % |
| 220 V of mains, a transformer to 12 V, a W10M bridge and 1000 µF, feeding a 7805 with 100 Ω on it | at the capacitor: Vs × √2 - 2 × 0.7 V, Vs = 13.8 V with next to nothing taken | 18.1 V | 17.3 V | 4.63 % | 6 % |
| 〃 | and 5 V behind the regulator | 5.00 V | 5.00 V | 0.08 % | 1 % |

## Comparators and triggers

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| an LM393 on 5 V, 10 kΩ over 15 kΩ at one input, a slow triangle at the other, 10 kΩ pulling its output up | it lets go where the triangle passes V × R2 / (R1 + R2) on its way up | 3.00 V | 3.00 V | 0.03 % | 0.5 % |
| 〃 | and pulls down again where it passes it on its way down | 3.00 V | 3.00 V | 0.03 % | 0.5 % |
| 〃 | let go, its output is at the supply | 5.00 V | 5.00 V | 0.00 % | 0.5 % |
| 〃 | pulling down, it is under 0.4 V | at most 400 mV | 40.3 mV |  | below it |
| an LM741 on ±12 V, a slow triangle at its inverting input, 10 kΩ and 100 kΩ from its output to the other | it goes low where the triangle passes +Vsat × R1 / (R1 + R2), Vsat = 10.5 V | 955 mV | 956 mV | 0.18 % | 1 % |
| 〃 | and high again where it passes -Vsat × R1 / (R1 + R2) | -955 mV | -956 mV | 0.18 % | 1 % |

## Op-amps: adding, subtracting, integrating, clipping

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| LM741 adding 1 V through 10 kΩ and 0.5 V through 20 kΩ, with 20 kΩ back | Vout = -(Rf / R1 × V1 + Rf / R2 × V2) | -2.50 V | -2.50 V | 0.00 % | 0.5 % |
| LM741 taking 1 V from 1.5 V, 10 kΩ and 20 kΩ on either side | Vout = R2 / R1 × (V2 - V1) | 1.00 V | 1.00 V | 0.00 % | 0.5 % |
| LM741 integrating a square wave of 1 V at 1 kHz, 10 kΩ and 100 nF | the triangle is Vp × (T / 2) / (R C) from foot to top | 500 mV | 498 mV | 0.48 % | 2 % |
| LM741 on ±12 V set for ten times, fed 2 V | it clips 1.50 V short of its upper rail | 10.5 V | 10.5 V | 0.14 % | 1 % |
| 〃 | and 1.50 V short of its lower rail | -10.5 V | -10.5 V | 0.14 % | 1 % |
| LM358 adding 1 V through 10 kΩ and 0.5 V through 20 kΩ, with 20 kΩ back | Vout = -(Rf / R1 × V1 + Rf / R2 × V2) | -2.50 V | -2.50 V | 0.00 % | 0.5 % |
| LM358 taking 1 V from 1.5 V, 10 kΩ and 20 kΩ on either side | Vout = R2 / R1 × (V2 - V1) | 1.00 V | 1.00 V | 0.00 % | 0.5 % |
| LM358 integrating a square wave of 1 V at 1 kHz, 10 kΩ and 100 nF | the triangle is Vp × (T / 2) / (R C) from foot to top | 500 mV | 498 mV | 0.48 % | 2 % |
| LM358 on ±12 V set for ten times, fed 2 V | it clips 1.50 V short of its upper rail | 10.5 V | 10.5 V | 0.19 % | 1 % |
| 〃 | and 20.0 mV short of its lower rail | -12.0 V | -12.0 V | 0.19 % | 1 % |
| TL072 adding 1 V through 10 kΩ and 0.5 V through 20 kΩ, with 20 kΩ back | Vout = -(Rf / R1 × V1 + Rf / R2 × V2) | -2.50 V | -2.50 V | 0.00 % | 0.5 % |
| TL072 taking 1 V from 1.5 V, 10 kΩ and 20 kΩ on either side | Vout = R2 / R1 × (V2 - V1) | 1.00 V | 1.00 V | 0.00 % | 0.5 % |
| TL072 integrating a square wave of 1 V at 1 kHz, 10 kΩ and 100 nF | the triangle is Vp × (T / 2) / (R C) from foot to top | 500 mV | 498 mV | 0.43 % | 2 % |
| TL072 on ±12 V set for ten times, fed 2 V | it clips 1.50 V short of its upper rail | 10.5 V | 10.5 V | 0.20 % | 1 % |
| 〃 | and 1.50 V short of its lower rail | -10.5 V | -10.5 V | 0.20 % | 1 % |

## Op-amps: the gain two resistors set, for every op-amp on the list

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| LM741 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.83° | 0.17° | 1.00° |
| LM741 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9999 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.17° | 0.17° | 1.00° |
| LM741 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| LM358 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 1.9999 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.83° | 0.17° | 1.00° |
| LM358 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9999 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.17° | 0.17° | 1.00° |
| LM358 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| TL072 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.94° | 0.06° | 1.00° |
| TL072 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 3.0000 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.06° | 0.06° | 1.00° |
| TL072 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| TL081 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.94° | 0.06° | 1.00° |
| TL081 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 3.0000 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.06° | 0.06° | 1.00° |
| TL081 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| LM324 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 1.9999 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.83° | 0.17° | 1.00° |
| LM324 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9999 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.17° | 0.17° | 1.00° |
| LM324 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| NE5532 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 1.9999 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.98° | 0.02° | 1.00° |
| NE5532 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9999 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.02° | 0.02° | 1.00° |
| NE5532 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| MCP6002 on ±2.5 V, 10 kΩ and 20 kΩ, inverting, 500 mV at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.83° | 0.17° | 1.00° |
| MCP6002 on ±2.5 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9999 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.17° | 0.17° | 1.00° |
| MCP6002 on ±2.5 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| LMV358 on ±2.5 V, 10 kΩ and 20 kΩ, inverting, 500 mV at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 1.9999 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.83° | 0.17° | 1.00° |
| LMV358 on ±2.5 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9999 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.17° | 0.17° | 1.00° |
| LMV358 on ±2.5 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| OP07 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.71° | 0.29° | 1.00° |
| OP07 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9999 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.29° | 0.29° | 1.00° |
| OP07 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| CA3140 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 1.9999 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.96° | 0.04° | 1.00° |
| CA3140 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9999 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.04° | 0.04° | 1.00° |
| CA3140 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| TL071 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.94° | 0.06° | 1.00° |
| TL071 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 3.0000 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.06° | 0.06° | 1.00° |
| TL071 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| TL074 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.94° | 0.06° | 1.00° |
| TL074 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 3.0000 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.06° | 0.06° | 1.00° |
| TL074 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| TL082 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.96° | 0.04° | 1.00° |
| TL082 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 3.0000 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.04° | 0.04° | 1.00° |
| TL082 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| TL084 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.96° | 0.04° | 1.00° |
| TL084 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 3.0000 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.04° | 0.04° | 1.00° |
| TL084 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| LM2904 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 1.9999 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.83° | 0.17° | 1.00° |
| LM2904 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9999 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.17° | 0.17° | 1.00° |
| LM2904 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| LM833 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.99° | 0.01° | 1.00° |
| LM833 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 3.0000 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.01° | 0.01° | 1.00° |
| LM833 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| JRC4558 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 1.9999 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.94° | 0.06° | 1.00° |
| JRC4558 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9999 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.06° | 0.06° | 1.00° |
| JRC4558 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| NE5534 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 1.9999 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.98° | 0.02° | 1.00° |
| NE5534 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9999 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.02° | 0.02° | 1.00° |
| NE5534 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| OPA2134 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.98° | 0.02° | 1.00° |
| OPA2134 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 3.0000 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.02° | 0.02° | 1.00° |
| OPA2134 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| LF353 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 1.9999 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.96° | 0.04° | 1.00° |
| LF353 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9999 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.04° | 0.04° | 1.00° |
| LF353 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| LF356 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.97° | 0.03° | 1.00° |
| LF356 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 3.0000 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.03° | 0.03° | 1.00° |
| LF356 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| LMC6482 on ±5 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.88° | 0.12° | 1.00° |
| LMC6482 on ±5 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 3.0000 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.12° | 0.12° | 1.00° |
| LMC6482 on ±5 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| MCP6001 on ±2.5 V, 10 kΩ and 20 kΩ, inverting, 500 mV at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.83° | 0.17° | 1.00° |
| MCP6001 on ±2.5 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9999 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.17° | 0.17° | 1.00° |
| MCP6001 on ±2.5 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| MCP6004 on ±2.5 V, 10 kΩ and 20 kΩ, inverting, 500 mV at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.83° | 0.17° | 1.00° |
| MCP6004 on ±2.5 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9999 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.17° | 0.17° | 1.00° |
| MCP6004 on ±2.5 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| OP27 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.98° | 0.02° | 1.00° |
| OP27 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 3.0000 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.02° | 0.02° | 1.00° |
| OP27 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| AD822 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.90° | 0.10° | 1.00° |
| AD822 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 3.0000 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.10° | 0.10° | 1.00° |
| AD822 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| LM318 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.99° | 0.01° | 1.00° |
| LM318 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 3.0000 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.01° | 0.01° | 1.00° |
| LM318 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| TLC272 on ±5 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 1.9997 times | 0.01 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.90° | 0.10° | 1.00° |
| TLC272 on ±5 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9996 times | 0.01 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.10° | 0.10° | 1.00° |
| TLC272 on ±5 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |
| uA741 on ±12 V, 10 kΩ and 20 kΩ, inverting, 1.00 V at 1 kHz | Vout / Vin = -R2 / R1 | 2.0000 times | 2.0000 times | 0.00 % | 0.5 % |
| 〃 | and turned over: half a turn | 180.00° | 179.83° | 0.17° | 1.00° |
| uA741 on ±12 V, 10 kΩ and 20 kΩ, not inverting | Vout / Vin = 1 + R2 / R1 | 3.0000 times | 2.9999 times | 0.00 % | 0.5 % |
| 〃 | and in step | 0.00° | -0.17° | 0.17° | 1.00° |
| uA741 on ±12 V as a follower | Vout = Vin | 1.0000 times | 1.0000 times | 0.00 % | 0.5 % |

## Op-amps: how far they swing and how fast they are, for every op-amp on the list

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| LM741 on ±12 V, driven all the way | as high as it goes: 1.50 V short of its upper rail | 10.5 V | 10.5 V | 212 µV | 5.00 mV |
| 〃 | as low as it goes: 1.50 V short of its lower rail | -10.5 V | -10.5 V | 212 µV | 5.00 mV |
| LM741 set for ten times, at 100 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 1.00 MHz | 7.0711 times | 7.0330 times | 0.54 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.30° | 0.30° | 2.50° |
| LM741 as a follower, its input leaping by 10 V | its output moves at its slew rate: 500 mV a microsecond | 500 kV/s | 500 kV/s | 0.07 % | 2 % |
| LM358 on ±12 V, driven all the way | as high as it goes: 1.50 V short of its upper rail | 10.5 V | 10.5 V | 52.2 µV | 5.00 mV |
| 〃 | as low as it goes: 20.0 mV short of its lower rail | -12.0 V | -12.0 V | 200 µV | 5.00 mV |
| LM358 set for ten times, at 100 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 1.00 MHz | 7.0711 times | 7.0117 times | 0.84 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.47° | 0.47° | 2.50° |
| LM358 as a follower, its input leaping by 10 V | its output moves at its slew rate: 300 mV a microsecond | 300 kV/s | 300 kV/s | 0.08 % | 2 % |
| TL072 on ±12 V, driven all the way | as high as it goes: 1.50 V short of its upper rail | 10.5 V | 10.5 V | 430 µV | 5.00 mV |
| 〃 | as low as it goes: 1.50 V short of its lower rail | -10.5 V | -10.5 V | 430 µV | 5.00 mV |
| TL072 set for ten times, at 300 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 3.00 MHz | 7.0711 times | 7.0319 times | 0.55 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.31° | 0.31° | 2.50° |
| TL072 as a follower, its input leaping by 10 V | its output moves at its slew rate: 13.0 V a microsecond | 13.0 MV/s | 13.0 MV/s | 0.10 % | 2 % |
| TL081 on ±12 V, driven all the way | as high as it goes: 1.50 V short of its upper rail | 10.5 V | 10.5 V | 430 µV | 5.00 mV |
| 〃 | as low as it goes: 1.50 V short of its lower rail | -10.5 V | -10.5 V | 430 µV | 5.00 mV |
| TL081 set for ten times, at 300 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 3.00 MHz | 7.0711 times | 7.0319 times | 0.55 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.31° | 0.31° | 2.50° |
| TL081 as a follower, its input leaping by 10 V | its output moves at its slew rate: 13.0 V a microsecond | 13.0 MV/s | 13.0 MV/s | 0.10 % | 2 % |
| LM324 on ±12 V, driven all the way | as high as it goes: 1.50 V short of its upper rail | 10.5 V | 10.5 V | 51.6 µV | 5.00 mV |
| 〃 | as low as it goes: 20.0 mV short of its lower rail | -12.0 V | -12.0 V | 200 µV | 5.00 mV |
| LM324 set for ten times, at 100 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 1.00 MHz | 7.0711 times | 7.0204 times | 0.72 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.40° | 0.40° | 2.50° |
| LM324 as a follower, its input leaping by 10 V | its output moves at its slew rate: 400 mV a microsecond | 400 kV/s | 400 kV/s | 0.09 % | 2 % |
| NE5532 on ±12 V, driven all the way | as high as it goes: 2.00 V short of its upper rail | 10.0 V | 10.0 V | 497 µV | 5.00 mV |
| 〃 | as low as it goes: 2.00 V short of its lower rail | -10.0 V | -10.0 V | 497 µV | 5.00 mV |
| NE5532 set for ten times, at 1.00 MHz | at GBW / 10 the gain is down to 10 / √2, GBW = 10.0 MHz | 7.0711 times | 7.0384 times | 0.46 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.26° | 0.26° | 2.50° |
| NE5532 as a follower, its input leaping by 10 V | its output moves at its slew rate: 9.00 V a microsecond | 9.00 MV/s | 8.99 MV/s | 0.06 % | 2 % |
| MCP6002 on ±2.5 V, driven all the way | as high as it goes: 25.0 mV short of its upper rail | 2.48 V | 2.48 V | 752 µV | 5.00 mV |
| 〃 | as low as it goes: 25.0 mV short of its lower rail | -2.48 V | -2.48 V | 752 µV | 5.00 mV |
| MCP6002 set for ten times, at 100 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 1.00 MHz | 7.0711 times | 7.0270 times | 0.62 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.35° | 0.35° | 2.50° |
| MCP6002 as a follower, its input leaping by 2 V | its output moves at its slew rate: 600 mV a microsecond | 600 kV/s | 599 kV/s | 0.10 % | 2 % |
| LMV358 on ±2.5 V, driven all the way | as high as it goes: 100 mV short of its upper rail | 2.40 V | 2.40 V | 756 µV | 5.00 mV |
| 〃 | as low as it goes: 65.0 mV short of its lower rail | -2.44 V | -2.44 V | 753 µV | 5.00 mV |
| LMV358 set for ten times, at 100 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 1.00 MHz | 7.0711 times | 7.0300 times | 0.58 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.33° | 0.33° | 2.50° |
| LMV358 as a follower, its input leaping by 2 V | its output moves at its slew rate: 1.00 V a microsecond | 1.00 MV/s | 999 kV/s | 0.10 % | 2 % |
| OP07 on ±12 V, driven all the way | as high as it goes: 2.00 V short of its upper rail | 10.0 V | 10.0 V | 400 µV | 5.00 mV |
| 〃 | as low as it goes: 2.00 V short of its lower rail | -10.0 V | -10.0 V | 400 µV | 5.00 mV |
| OP07 set for ten times, at 60.0 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 600 kHz | 7.0711 times | 7.0404 times | 0.43 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.25° | 0.25° | 2.50° |
| OP07 as a follower, its input leaping by 10 V | its output moves at its slew rate: 300 mV a microsecond | 300 kV/s | 300 kV/s | 0.06 % | 2 % |
| CA3140 on ±12 V, driven all the way | as high as it goes: 2.00 V short of its upper rail | 10.0 V | 10.0 V | 317 µV | 5.00 mV |
| 〃 | as low as it goes: 130 mV short of its lower rail | -11.9 V | -11.9 V | 205 µV | 5.00 mV |
| CA3140 set for ten times, at 450 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 4.50 MHz | 7.0711 times | 7.0468 times | 0.34 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.19° | 0.19° | 2.50° |
| CA3140 as a follower, its input leaping by 10 V | its output moves at its slew rate: 9.00 V a microsecond | 9.00 MV/s | 8.99 MV/s | 0.06 % | 2 % |
| TL071 on ±12 V, driven all the way | as high as it goes: 1.50 V short of its upper rail | 10.5 V | 10.5 V | 430 µV | 5.00 mV |
| 〃 | as low as it goes: 1.50 V short of its lower rail | -10.5 V | -10.5 V | 430 µV | 5.00 mV |
| TL071 set for ten times, at 300 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 3.00 MHz | 7.0711 times | 7.0319 times | 0.55 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.31° | 0.31° | 2.50° |
| TL071 as a follower, its input leaping by 10 V | its output moves at its slew rate: 13.0 V a microsecond | 13.0 MV/s | 13.0 MV/s | 0.10 % | 2 % |
| TL074 on ±12 V, driven all the way | as high as it goes: 1.50 V short of its upper rail | 10.5 V | 10.5 V | 430 µV | 5.00 mV |
| 〃 | as low as it goes: 1.50 V short of its lower rail | -10.5 V | -10.5 V | 430 µV | 5.00 mV |
| TL074 set for ten times, at 300 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 3.00 MHz | 7.0711 times | 7.0319 times | 0.55 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.31° | 0.31° | 2.50° |
| TL074 as a follower, its input leaping by 10 V | its output moves at its slew rate: 13.0 V a microsecond | 13.0 MV/s | 13.0 MV/s | 0.10 % | 2 % |
| TL082 on ±12 V, driven all the way | as high as it goes: 1.50 V short of its upper rail | 10.5 V | 10.5 V | 303 µV | 5.00 mV |
| 〃 | as low as it goes: 1.50 V short of its lower rail | -10.5 V | -10.5 V | 303 µV | 5.00 mV |
| TL082 set for ten times, at 400 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 4.00 MHz | 7.0711 times | 7.0318 times | 0.56 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.31° | 0.31° | 2.50° |
| TL082 as a follower, its input leaping by 10 V | its output moves at its slew rate: 13.0 V a microsecond | 13.0 MV/s | 13.0 MV/s | 0.10 % | 2 % |
| TL084 on ±12 V, driven all the way | as high as it goes: 1.50 V short of its upper rail | 10.5 V | 10.5 V | 303 µV | 5.00 mV |
| 〃 | as low as it goes: 1.50 V short of its lower rail | -10.5 V | -10.5 V | 303 µV | 5.00 mV |
| TL084 set for ten times, at 400 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 4.00 MHz | 7.0711 times | 7.0318 times | 0.56 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.31° | 0.31° | 2.50° |
| TL084 as a follower, its input leaping by 10 V | its output moves at its slew rate: 13.0 V a microsecond | 13.0 MV/s | 13.0 MV/s | 0.10 % | 2 % |
| LM2904 on ±12 V, driven all the way | as high as it goes: 1.50 V short of its upper rail | 10.5 V | 10.5 V | 52.2 µV | 5.00 mV |
| 〃 | as low as it goes: 20.0 mV short of its lower rail | -12.0 V | -12.0 V | 200 µV | 5.00 mV |
| LM2904 set for ten times, at 100 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 1.00 MHz | 7.0711 times | 7.0117 times | 0.84 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.47° | 0.47° | 2.50° |
| LM2904 as a follower, its input leaping by 10 V | its output moves at its slew rate: 300 mV a microsecond | 300 kV/s | 300 kV/s | 0.08 % | 2 % |
| LM833 on ±12 V, driven all the way | as high as it goes: 1.50 V short of its upper rail | 10.5 V | 10.5 V | 580 µV | 5.00 mV |
| 〃 | as low as it goes: 1.50 V short of its lower rail | -10.5 V | -10.5 V | 580 µV | 5.00 mV |
| LM833 set for ten times, at 1.50 MHz | at GBW / 10 the gain is down to 10 / √2, GBW = 15.0 MHz | 7.0711 times | 7.0290 times | 0.59 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.34° | 0.34° | 2.50° |
| LM833 as a follower, its input leaping by 10 V | its output moves at its slew rate: 7.00 V a microsecond | 7.00 MV/s | 7.00 MV/s | 0.06 % | 2 % |
| JRC4558 on ±12 V, driven all the way | as high as it goes: 1.50 V short of its upper rail | 10.5 V | 10.5 V | 211 µV | 5.00 mV |
| 〃 | as low as it goes: 1.50 V short of its lower rail | -10.5 V | -10.5 V | 211 µV | 5.00 mV |
| JRC4558 set for ten times, at 300 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 3.00 MHz | 7.0711 times | 7.0249 times | 0.65 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.37° | 0.37° | 2.50° |
| JRC4558 as a follower, its input leaping by 10 V | its output moves at its slew rate: 1.00 V a microsecond | 1.00 MV/s | 999 kV/s | 0.06 % | 2 % |
| NE5534 on ±12 V, driven all the way | as high as it goes: 2.00 V short of its upper rail | 10.0 V | 10.0 V | 484 µV | 5.00 mV |
| 〃 | as low as it goes: 2.00 V short of its lower rail | -10.0 V | -10.0 V | 484 µV | 5.00 mV |
| NE5534 set for ten times, at 1.00 MHz | at GBW / 10 the gain is down to 10 / √2, GBW = 10.0 MHz | 7.0711 times | 7.0183 times | 0.75 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.42° | 0.42° | 2.50° |
| NE5534 as a follower, its input leaping by 10 V | its output moves at its slew rate: 13.0 V a microsecond | 13.0 MV/s | 13.0 MV/s | 0.10 % | 2 % |
| OPA2134 on ±12 V, driven all the way | as high as it goes: 1.00 V short of its upper rail | 11.0 V | 11.0 V | 740 µV | 5.00 mV |
| 〃 | as low as it goes: 1.00 V short of its lower rail | -11.0 V | -11.0 V | 740 µV | 5.00 mV |
| OPA2134 set for ten times, at 800 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 8.00 MHz | 7.0711 times | 7.0667 times | 0.06 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.03° | 0.03° | 2.50° |
| OPA2134 as a follower, its input leaping by 10 V | its output moves at its slew rate: 20.0 V a microsecond | 20.0 MV/s | 20.0 MV/s | 0.01 % | 2 % |
| LF353 on ±12 V, driven all the way | as high as it goes: 1.50 V short of its upper rail | 10.5 V | 10.5 V | 303 µV | 5.00 mV |
| 〃 | as low as it goes: 1.50 V short of its lower rail | -10.5 V | -10.5 V | 303 µV | 5.00 mV |
| LF353 set for ten times, at 400 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 4.00 MHz | 7.0711 times | 7.0316 times | 0.56 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.31° | 0.31° | 2.50° |
| LF353 as a follower, its input leaping by 10 V | its output moves at its slew rate: 13.0 V a microsecond | 13.0 MV/s | 13.0 MV/s | 0.10 % | 2 % |
| LF356 on ±12 V, driven all the way | as high as it goes: 2.00 V short of its upper rail | 10.0 V | 10.0 V | 136 µV | 5.00 mV |
| 〃 | as low as it goes: 2.00 V short of its lower rail | -10.0 V | -10.0 V | 136 µV | 5.00 mV |
| LF356 set for ten times, at 500 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 5.00 MHz | 7.0711 times | 7.0317 times | 0.56 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.32° | 0.32° | 2.50° |
| LF356 as a follower, its input leaping by 10 V | its output moves at its slew rate: 12.0 V a microsecond | 12.0 MV/s | 12.0 MV/s | 0.10 % | 2 % |
| LMC6482 on ±5 V, driven all the way | as high as it goes: 20.0 mV short of its upper rail | 4.98 V | 4.98 V | 500 µV | 5.00 mV |
| 〃 | as low as it goes: 20.0 mV short of its lower rail | -4.98 V | -4.98 V | 500 µV | 5.00 mV |
| LMC6482 set for ten times, at 150 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 1.50 MHz | 7.0711 times | 7.0297 times | 0.58 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.33° | 0.33° | 2.50° |
| LMC6482 as a follower, its input leaping by 4 V | its output moves at its slew rate: 1.30 V a microsecond | 1.30 MV/s | 1.30 MV/s | 0.10 % | 2 % |
| MCP6001 on ±2.5 V, driven all the way | as high as it goes: 25.0 mV short of its upper rail | 2.48 V | 2.48 V | 752 µV | 5.00 mV |
| 〃 | as low as it goes: 25.0 mV short of its lower rail | -2.48 V | -2.48 V | 752 µV | 5.00 mV |
| MCP6001 set for ten times, at 100 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 1.00 MHz | 7.0711 times | 7.0270 times | 0.62 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.35° | 0.35° | 2.50° |
| MCP6001 as a follower, its input leaping by 2 V | its output moves at its slew rate: 600 mV a microsecond | 600 kV/s | 599 kV/s | 0.10 % | 2 % |
| MCP6004 on ±2.5 V, driven all the way | as high as it goes: 25.0 mV short of its upper rail | 2.48 V | 2.48 V | 752 µV | 5.00 mV |
| 〃 | as low as it goes: 25.0 mV short of its lower rail | -2.48 V | -2.48 V | 752 µV | 5.00 mV |
| MCP6004 set for ten times, at 100 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 1.00 MHz | 7.0711 times | 7.0270 times | 0.62 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.35° | 0.35° | 2.50° |
| MCP6004 as a follower, its input leaping by 2 V | its output moves at its slew rate: 600 mV a microsecond | 600 kV/s | 599 kV/s | 0.10 % | 2 % |
| OP27 on ±12 V, driven all the way | as high as it goes: 2.00 V short of its upper rail | 10.0 V | 10.0 V | 300 µV | 5.00 mV |
| 〃 | as low as it goes: 2.00 V short of its lower rail | -10.0 V | -10.0 V | 300 µV | 5.00 mV |
| OP27 set for ten times, at 800 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 8.00 MHz | 7.0711 times | 7.0288 times | 0.60 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.34° | 0.34° | 2.50° |
| OP27 as a follower, its input leaping by 10 V | its output moves at its slew rate: 2.80 V a microsecond | 2.80 MV/s | 2.80 MV/s | 0.07 % | 2 % |
| AD822 on ±12 V, driven all the way | as high as it goes: 30.0 mV short of its upper rail | 12.0 V | 12.0 V | 242 µV | 5.00 mV |
| 〃 | as low as it goes: 10.0 mV short of its lower rail | -12.0 V | -12.0 V | 244 µV | 5.00 mV |
| AD822 set for ten times, at 180 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 1.80 MHz | 7.0711 times | 7.0315 times | 0.56 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.32° | 0.32° | 2.50° |
| AD822 as a follower, its input leaping by 10 V | its output moves at its slew rate: 3.00 V a microsecond | 3.00 MV/s | 3.00 MV/s | 0.10 % | 2 % |
| LM318 on ±12 V, driven all the way | as high as it goes: 2.00 V short of its upper rail | 10.0 V | 10.0 V | 87.0 µV | 5.00 mV |
| 〃 | as low as it goes: 2.00 V short of its lower rail | -10.0 V | -10.0 V | 87.0 µV | 5.00 mV |
| LM318 set for ten times, at 1.50 MHz | at GBW / 10 the gain is down to 10 / √2, GBW = 15.0 MHz | 7.0711 times | 7.0502 times | 0.30 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.17° | 0.17° | 2.50° |
| LM318 as a follower, its input leaping by 10 V | its output moves at its slew rate: 70.0 V a microsecond | 70.0 MV/s | 70.0 MV/s | 0.05 % | 2 % |
| TLC272 on ±5 V, driven all the way | as high as it goes: 1.20 V short of its upper rail | 3.80 V | 3.80 V | 522 µV | 5.00 mV |
| 〃 | as low as it goes: 50.0 mV short of its lower rail | -4.95 V | -4.95 V | 406 µV | 5.00 mV |
| TLC272 set for ten times, at 170 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 1.70 MHz | 7.0711 times | 7.0302 times | 0.58 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.31° | 0.31° | 2.50° |
| TLC272 as a follower, its input leaping by 4 V | its output moves at its slew rate: 3.60 V a microsecond | 3.60 MV/s | 3.60 MV/s | 0.10 % | 2 % |
| uA741 on ±12 V, driven all the way | as high as it goes: 1.50 V short of its upper rail | 10.5 V | 10.5 V | 212 µV | 5.00 mV |
| 〃 | as low as it goes: 1.50 V short of its lower rail | -10.5 V | -10.5 V | 212 µV | 5.00 mV |
| uA741 set for ten times, at 100 kHz | at GBW / 10 the gain is down to 10 / √2, GBW = 1.00 MHz | 7.0711 times | 7.0330 times | 0.54 % | 2 % |
| 〃 | and an eighth of a turn late | -45.00° | -45.30° | 0.30° | 2.50° |
| uA741 as a follower, its input leaping by 10 V | its output moves at its slew rate: 500 mV a microsecond | 500 kV/s | 500 kV/s | 0.07 % | 2 % |

## Parts as they are bought: between their worst cases, and exact for the pieces as they came

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| draw 1: 9 V over 10 kΩ of carbon film (5 %) and 4.7 kΩ of metal film (1 %) | Vout = V × R2 / (R1 + R2), R1 at its most with R2 at its least, and the other way | from 2.76 V to 3.00 V | 2.83 V | 30 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 2.83 V | 2.83 V | 0.00 % | 0.1 % |
| draw 1: 10 kΩ of metal film (1 %) and 10 nF of X7R ceramic (10 %), at the 1.59 kHz their marks give | Vout / Vin = 1 / √(1 + (2 π f R C)²), both at their most, and both at their least | from 0.6690 times to 0.7466 times | 0.7030 times | 44 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 0.7030 times | 0.7030 times | 0.00 % | 0.5 % |
| draw 1: a TL081 with 9.1 kΩ of carbon film (5 %) back and 1 kΩ of metal film (1 %) to ground | gain = 1 + R2 / R1, R2 at its least with R1 at its most, and the other way | from 9.5594 times to 10.6515 times | 10.5226 times | 88 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 10.5231 times | 10.5226 times | 0.01 % | 0.5 % |
| draw 2: 9 V over 10 kΩ of carbon film (5 %) and 4.7 kΩ of metal film (1 %) | Vout = V × R2 / (R1 + R2), R1 at its most with R2 at its least, and the other way | from 2.76 V to 3.00 V | 2.86 V | 39 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 2.86 V | 2.86 V | 0.00 % | 0.1 % |
| draw 2: 10 kΩ of metal film (1 %) and 10 nF of X7R ceramic (10 %), at the 1.59 kHz their marks give | Vout / Vin = 1 / √(1 + (2 π f R C)²), both at their most, and both at their least | from 0.6690 times to 0.7466 times | 0.7333 times | 83 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 0.7333 times | 0.7333 times | 0.00 % | 0.5 % |
| draw 2: a TL081 with 9.1 kΩ of carbon film (5 %) back and 1 kΩ of metal film (1 %) to ground | gain = 1 + R2 / R1, R2 at its least with R1 at its most, and the other way | from 9.5594 times to 10.6515 times | 10.0300 times | 43 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 10.0305 times | 10.0300 times | 0.01 % | 0.5 % |
| draw 3: 9 V over 10 kΩ of carbon film (5 %) and 4.7 kΩ of metal film (1 %) | Vout = V × R2 / (R1 + R2), R1 at its most with R2 at its least, and the other way | from 2.76 V to 3.00 V | 2.94 V | 76 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 2.94 V | 2.94 V | 0.00 % | 0.1 % |
| draw 3: 10 kΩ of metal film (1 %) and 10 nF of X7R ceramic (10 %), at the 1.59 kHz their marks give | Vout / Vin = 1 / √(1 + (2 π f R C)²), both at their most, and both at their least | from 0.6690 times to 0.7466 times | 0.7259 times | 73 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 0.7259 times | 0.7259 times | 0.00 % | 0.5 % |
| draw 3: a TL081 with 9.1 kΩ of carbon film (5 %) back and 1 kΩ of metal film (1 %) to ground | gain = 1 + R2 / R1, R2 at its least with R1 at its most, and the other way | from 9.5594 times to 10.6515 times | 10.4322 times | 80 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 10.4328 times | 10.4322 times | 0.01 % | 0.5 % |
| draw 4: 9 V over 10 kΩ of carbon film (5 %) and 4.7 kΩ of metal film (1 %) | Vout = V × R2 / (R1 + R2), R1 at its most with R2 at its least, and the other way | from 2.76 V to 3.00 V | 2.91 V | 62 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 2.91 V | 2.91 V | 0.00 % | 0.1 % |
| draw 4: 10 kΩ of metal film (1 %) and 10 nF of X7R ceramic (10 %), at the 1.59 kHz their marks give | Vout / Vin = 1 / √(1 + (2 π f R C)²), both at their most, and both at their least | from 0.6690 times to 0.7466 times | 0.7344 times | 84 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 0.7344 times | 0.7344 times | 0.00 % | 0.5 % |
| draw 4: a TL081 with 9.1 kΩ of carbon film (5 %) back and 1 kΩ of metal film (1 %) to ground | gain = 1 + R2 / R1, R2 at its least with R1 at its most, and the other way | from 9.5594 times to 10.6515 times | 9.8256 times | 24 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 9.8261 times | 9.8256 times | 0.00 % | 0.5 % |
| draw 5: 9 V over 10 kΩ of carbon film (5 %) and 4.7 kΩ of metal film (1 %) | Vout = V × R2 / (R1 + R2), R1 at its most with R2 at its least, and the other way | from 2.76 V to 3.00 V | 2.96 V | 86 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 2.96 V | 2.96 V | 0.00 % | 0.1 % |
| draw 5: 10 kΩ of metal film (1 %) and 10 nF of X7R ceramic (10 %), at the 1.59 kHz their marks give | Vout / Vin = 1 / √(1 + (2 π f R C)²), both at their most, and both at their least | from 0.6690 times to 0.7466 times | 0.6827 times | 18 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 0.6827 times | 0.6827 times | 0.00 % | 0.5 % |
| draw 5: a TL081 with 9.1 kΩ of carbon film (5 %) back and 1 kΩ of metal film (1 %) to ground | gain = 1 + R2 / R1, R2 at its least with R1 at its most, and the other way | from 9.5594 times to 10.6515 times | 10.0321 times | 43 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 10.0326 times | 10.0321 times | 0.01 % | 0.5 % |
| draw 6: 9 V over 10 kΩ of carbon film (5 %) and 4.7 kΩ of metal film (1 %) | Vout = V × R2 / (R1 + R2), R1 at its most with R2 at its least, and the other way | from 2.76 V to 3.00 V | 2.80 V | 17 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 2.80 V | 2.80 V | 0.00 % | 0.1 % |
| draw 6: 10 kΩ of metal film (1 %) and 10 nF of X7R ceramic (10 %), at the 1.59 kHz their marks give | Vout / Vin = 1 / √(1 + (2 π f R C)²), both at their most, and both at their least | from 0.6690 times to 0.7466 times | 0.7043 times | 45 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 0.7043 times | 0.7043 times | 0.00 % | 0.5 % |
| draw 6: a TL081 with 9.1 kΩ of carbon film (5 %) back and 1 kΩ of metal film (1 %) to ground | gain = 1 + R2 / R1, R2 at its least with R1 at its most, and the other way | from 9.5594 times to 10.6515 times | 10.0808 times | 48 % of the way up | anywhere between the two |
| 〃 | the same sum with the two as they came | 10.0813 times | 10.0808 times | 0.01 % | 0.5 % |

## Parts as they warm: what their sheets say a degree does to them

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| 9 V over 10 kΩ of carbon film (400 millionths less a kelvin) and 4.7 kΩ of metal film (50 more), where parts do not drift | Vout = V × R2 / (R1 + R2) | 2.88 V | 2.88 V | 0.00 % | 0.1 % |
| 9 V over 10 kΩ of carbon film (400 millionths less a kelvin) and 4.7 kΩ of metal film (50 more), in a room at 25 °C | the same: a sheet states a part at 25 °C | 2.88 V | 2.88 V | 0.00 % | 0.1 % |
| 9 V over 10 kΩ of carbon film (400 millionths less a kelvin) and 4.7 kΩ of metal film (50 more), in a room at 85 °C | the same with each 60 K warmer: 9.76 kΩ and 4.714 kΩ | 2.93 V | 2.93 V | 0.00 % | 0.1 % |
| 9 V over 10 kΩ of carbon film (400 millionths less a kelvin) and 4.7 kΩ of metal film (50 more), in a room at -40 °C | the same with each 65 K colder: 10.26 kΩ and 4.685 kΩ | 2.82 V | 2.82 V | 0.00 % | 0.1 % |
| a 1N4148 behind 8.2 kΩ on 9 V, in a room at 85 °C | it drops 2 mV less for every kelvin: 120 mV less than at 25 °C | 466 mV | 466 mV | 0.11 % | 0.5 % |
| a 1N4148 behind 8.2 kΩ on 9 V, in a room at -40 °C | and 2 mV more for every kelvin it is colder: 130 mV more than at 25 °C | 716 mV | 715 mV | 0.08 % | 0.5 % |
| a red LED behind 8.2 kΩ on 9 V, in a room at 85 °C | it drops 2 mV less for every kelvin: 120 mV less than at 25 °C | 1.55 V | 1.55 V | 0.04 % | 0.5 % |
| a red LED behind 8.2 kΩ on 9 V, in a room at -40 °C | and 2 mV more for every kelvin it is colder: 130 mV more than at 25 °C | 1.80 V | 1.80 V | 0.04 % | 0.5 % |
| a 3.3 V zener behind 1.4 kΩ on 10.3 V, in a room at 85 °C | Vz × (1 - 0.065 % × 60 K): under 5 V a zener holds less as it warms | 3.17 V | 3.17 V | 0.02 % | 0.5 % |
| a 5.1 V zener behind 1.4 kΩ on 12.1 V, in a room at 85 °C | Vz: at 5.1 V it stays where it is | 5.10 V | 5.10 V | 0.00 % | 0.5 % |
| a 12 V zener behind 1.4 kΩ on 19 V, in a room at 85 °C | Vz × (1 + 0.07 % × 60 K): over 6 V it holds more as it warms | 12.5 V | 12.5 V | 0.03 % | 0.5 % |
| a 12 V zener behind 1.4 kΩ on 19 V, in a room at -40 °C | Vz × (1 - 0.07 % × 65 K): and less in the cold | 11.5 V | 11.5 V | 0.03 % | 0.5 % |
| a 2N3904 on 12 V with 1 MΩ to its base and 1 kΩ above it, in a room at 85 °C | its gain IC / IB is half a hundredth more for every kelvin than at 25 °C | 260.0002 times | 260.0002 times | 0.00 % | 0.5 % |
| 〃 | VBE = what it is at 25 °C, less 2 mV for every kelvin, and VT ln(IC / IC at 25 °C) for the current that is another | 573 mV | 573 mV | 0.00 % | 0.2 % |
| a 2N3904 on 12 V with 1 MΩ to its base and 1 kΩ above it, in a room at -40 °C | its gain IC / IB is half a hundredth more for every kelvin than at 25 °C | 135.0001 times | 135.0001 times | 0.00 % | 0.5 % |
| 〃 | VBE = what it is at 25 °C, less 2 mV for every kelvin, and VT ln(IC / IC at 25 °C) for the current that is another | 805 mV | 805 mV | 0.00 % | 0.2 % |
| a 2N7000 with 10 V at its gate and 470 Ω to 5 V, in a room at 85 °C | RDS(on) = what it is at 25 °C × (T / 298.15 K)² × (VGS - Vth) / (VGS - Vth + 3 mV for every kelvin) | 885 mΩ | 885 mΩ | 0.01 % | 0.5 % |
| a 2N7000 with 10 V at its gate and 470 Ω to 5 V, in a room at -40 °C | RDS(on) = what it is at 25 °C × (T / 298.15 K)² × (VGS - Vth) / (VGS - Vth + 3 mV for every kelvin) | 392 mΩ | 392 mΩ | 0.01 % | 0.5 % |
| 10 kΩ of metal film and 10 nF of Ceramic C0G (NP0), at the 1.59 kHz their marks give, in a room at 85 °C | a C0G holds what it holds: Vout / Vin = 1 / √(1 + (2 π f R C)²), with R 0.3 % more | 0.7060 times | 0.7060 times | 0.00 % | 0.5 % |
| 10 kΩ of metal film and 10 nF of Ceramic X7R, at the 1.59 kHz their marks give, in a room at 85 °C | an X7R at the edge of its class holds 1 - 0.15 × (60 K / 100 K)² of its 10 nF: 9.46 nF | 0.7254 times | 0.7254 times | 0.00 % | 0.5 % |
| 10 kΩ of metal film and 10 nF of Ceramic Y5V, at the 1.59 kHz their marks give, in a room at 85 °C | a Y5V holds e^-(60 K / 46 K)² of its 10 nF: 1.82 nF, and the tone comes through nearly whole | 0.9837 times | 0.9837 times | 0.00 % | 0.5 % |
| a coil of 100 mH with 100 Ω of copper on 12 V, in a room at 85 °C | I = V / R, R = 100 Ω × (1 + 0.00393 × 65 K) / (1 + 0.00393 × 5 K): copper is counted from 20 °C | 97.5 mA | 97.5 mA | 0.00 % | 0.2 % |
| a coil of 100 mH with 100 Ω of copper on 12 V, in a room at -40 °C | the same 60 K under 20 °C: 74.95 Ω | 160 mA | 160 mA | 0.00 % | 0.2 % |
| a 7805 on 9 V with 1 kΩ on it, in a room at 85 °C | its sheet has 1.1 mV less for every kelvin: 66 mV less than at 25 °C | 66.0 mV | 66.0 mV | 0.06 % | 1 % |
| a 7805 on 9 V with 1 kΩ on it, in a room at -40 °C | and 1.1 mV more for every kelvin it is colder: 71.5 mV more | 71.5 mV | 71.5 mV | 0.06 % | 1 % |
| an AMS1117-3.3 on 5 V with 1 kΩ on it, in a room at 85 °C | half a percent between the top of a bow at 42.5 °C and its ends at -40 and 125 °C: 3.6 mV less than at 25 °C | 3.64 mV | 3.63 mV | 0.17 % | 2 % |
| an NE555 that runs by itself on 9 V, 10 kΩ and 10 kΩ of metal film and 100 nF, in a room at 85 °C | its sheet has 150 millionths slower for every kelvin, and its resistors are 50 millionths more: f / (1.009 × 1.003) | 475 Hz | 475 Hz | 0.01 % | 0.1 % |
| an NE555 that runs by itself on 9 V, 10 kΩ and 10 kΩ of metal film and 100 nF, in a room at -35 °C | and as much faster 60 K colder: f / (0.991 × 0.997) | 486 Hz | 486 Hz | 0.00 % | 0.1 % |
| an LM358 on 9 V either side with its inputs on the ground, 1 kΩ and 100 kΩ round it, in a room at 85 °C | its sheet has 7 µV more between its inputs for every kelvin, and it makes 101 of that: 42.4 mV more than at 25 °C | 42.4 mV | 42.4 mV | 0.09 % | 1 % |

## A two-wire bus that a PIC makes pin by pin: what the sensor on it says

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| a PIC16F877A with 20 MHz, its program TwoWire, RC3 and RC4 each with 4.7 kΩ up to 5 V, port B read across 10 kΩ a pin, and a GY-521 on those two | register 0x75 of an MPU-6050 says who it is: 0x68, which is 104 | 104 | 104 | 0.00 % | 0 % |
| a PIC16F877A with 20 MHz, its program TwoWire, RC3 and RC4 each with 4.7 kΩ up to 5 V, port B read across 10 kΩ a pin, and nothing on those two | nobody holds the data wire low: eight ones, which is 255 | 255 | 255 | 0.00 % | 0 % |

## A four-wire bus that a PIC makes pin by pin: what the radio on it says

| the circuit | the sum | by hand | on the bench | apart | allowed |
|---|---|---|---|---|---|
| a PIC16F877A with 20 MHz, its program FourWire, RB0 with 10 kΩ up to 3.3 V, port D read across 10 kΩ a pin, and an nRF24L01+ on RC2, RC3, RC5 and RB0 | it writes 76 into the register of the channel and reads that register: 76 | 76.0 | 76.0 | 0.00 % | 0 % |
| the channel that radio is then on, by its own word | channel 76 of an nRF24L01+ is 2400 MHz + 76 MHz | 2.48 kMHz | 2.48 kMHz | 0.00 % | 0 % |
| a PIC16F877A with 20 MHz, its program FourWire, RB0 with 10 kΩ up to 3.3 V, port D read across 10 kΩ a pin, and nothing on those wires | the wire back stays up: eight ones, which is 255 | 255 | 255 | 0.00 % | 0 % |

## Figures that moved from one version to the next

A sum is held when what the bench gives is within what the last column allows. That leaves room:
a change to Kislap can move a figure inside it, and no sum fails. So the figures themselves are
held as well. `tools\check.ps1` holds every figure of a run against this page, to one in its last
place, and `python tools/byhand_ledger.py` does not write the page again while a figure has
moved further than that and `tools/sums-moved.txt` does not say why. `python
tools/byhand_ledger.py --since main` lists what is new, what is gone and what moved since the
page of another commit. These have moved, each with its reason:

- **0.1.19.** The same with its two supplies changed over, as it was copied from the picture (it does not amplify: a few thousandths of a volt come through its two resistors): 28.0 mV before, 3.02 mV since. An op-amp without room to work is held where it rests as firmly as it is held at the ends of its swing, so all its input stage gives moves it a millivolt where it was fifteen (`docs/LEARNED.md`, 150). What is left comes through the two resistors into its output. The sum was written anew with it: it said a few hundredths of a volt and allowed 50 mV, and allows 10 mV now. Nothing said that the figure had moved until this page was held against the page of 0.1.18 (`docs/LEARNED.md`, 155).
- **0.1.19.** A coin cell, 0.235 Ah, on 15 kΩ until nothing is left (t = Q / I, with I = V / R at the 3 V printed on it): 1242 h before, 1240 h since. A cell now loses on the shelf what its kind loses, a coin of this kind a hundredth in a year by its sheet (`docs/RESEARCH.md`, 20). This one is on its load for 52 days, a seventh of a year, and a seventh of a hundredth of 1242 h is the 2 h.
