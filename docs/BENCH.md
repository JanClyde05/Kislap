# A sheet for a real bench

This page is written by `python tools/bench_sheet.py`. Do not edit it by hand: fill in a copy.

Every figure Kislap shows is held to a sum worked by hand, to the sheets of the makers, to a
second working in another language and to laws that no circuit breaks
([CALCULATIONS.md](CALCULATIONS.md), [TESTS.md](TESTS.md)). None of that is a part on a bench,
and no one has yet put a meter on a real circuit beside Kislap and written down both. This is
the sheet for doing that. It asks for a breadboard, a meter, a watch, and parts a starter kit
has.

## How to take a reading

1. Build the circuit. Read your supply and each resistor with the meter before you put them
   in, and write them down: a resistor of 5 % is not what is printed on it.
2. Build the same circuit in Kislap and give each part the value you read (double-click it).
   The column *Kislap shows* below is for the values as printed: yours will differ a little.
3. Read what the row asks for on the bench, and the same in Kislap.
4. Write both down, and whether the bench is inside what real parts allow (the last column).

A reading that is outside is the one worth having. Send the sheet, filled in, as an issue at
https://github.com/JanClyde05/Kislap/issues with the maker of each part where it is printed
on it. One sheet from one bench is already more than there is.

## The readings

| # | the circuit | read | Kislap shows | your bench | your Kislap | what real parts allow |
|---|---|---|---|---|---|---|
| 1 | 10 V over 3.3 kΩ and 4.7 kΩ | the voltage across the 4.7 kΩ, with a meter | 5.87 V | | | Two resistors of 5 % put it anywhere from 5.63 V to 6.12 V on exactly 10 V. Read your supply and both resistors first: what is held is Vout / V. |
| 2 | A fresh 9 V block, 9.72 V with 1.7 Ω inside it, on 330 Ω | the voltage of the block with nothing on it, and then across the 330 Ω | 9.67 V | | | A fresh block shows a little over 9.5 V with nothing on it. What is held is what it loses under the load: about 50 mV when it is fresh. |
| 3 | Two fresh AA cells in a row on 10 Ω | the voltage across the 10 Ω in the first seconds (it takes 0.3 A: a resistor of 1 W, and not for long) | 3.15 V | | | Fresh cells show a little over 1.5 V each with nothing on them, and have 0.15 Ω to 0.3 Ω inside (the handbook of their maker). |
| 4 | a 1N4148 and 1.00 kΩ on 5.00 V | the voltage across the 1 kΩ, divided by its resistance | 4.35 mA | | | Its sheet promises only that it drops less than 1 V at 10 mA. Pieces drop about 0.6 V to 0.75 V at this current: 4.25 mA to 4.4 mA. |
| 5 | an LED, red, with 470 Ω on 9.00 V | the voltage across the 470 Ω, divided by its resistance, and the voltage across the LED | 15.2 mA | | | Red LEDs drop about 1.8 V to 2.2 V at this current, by their maker: 14.5 mA to 15.3 mA. |
| 6 | an LED, blue, with 470 Ω on 9.00 V | the same two readings | 12.7 mA | | | Blue LEDs drop about 2.8 V to 3.4 V: 11.9 mA to 13.2 mA. |
| 7 | a 2N2222A switching 220 Ω on 5 V, its base fed through 1 kΩ | the voltage from collector to emitter, and across the 220 Ω | 22.5 mA | | | A transistor that is fully on keeps a few hundredths of a volt to 0.3 V. A PN2222A or a BC337 does as well here. |
| 8 | a 2N3904 on 12 V: 10 kΩ over 2.2 kΩ to its base, 3.3 kΩ above it, 1 kΩ below | the voltage at the base, at the emitter and at the collector, each to ground | 2.15 V | | | The gain of a small transistor differs from piece to piece by a factor of three, which moves the base by a few hundredths of a volt and everything after it. |
| 9 | a 2N3904 as a follower: 5 V at its base, 1 kΩ below its emitter | the voltage at the emitter | 4.30 V | | | About 4.25 V to 4.40 V, by the piece and by how warm the room is. |
| 10 | NE555 on 9 V: 10.0 kΩ to the supply, 100 kΩ below it, and 10.0 µF | an LED with 1 kΩ on its output, and a watch: how often it lights in a minute | 686 mHz | | | 41 times a minute by the marks. An electrolytic capacitor of 20 % makes that anything from 34 to 51: read the capacitor first if your meter can. |
| 11 | a 7805 fed 9 V, with 100 Ω on it | the voltage across the 100 Ω (it takes 50 mA: half a watt in the resistor) | 5.00 V | | | Its sheet allows 4.8 V to 5.2 V at 25 °C (Texas Instruments, LM340 and LM7805 family). |
| 12 | a 7805 fed 6 V, with 100 Ω on it | the same, fed 6 V | 4.00 V | | | Its sheet says 2 V typically at 1 A. At 40 mA a real one may need less, and show more than Kislap does: this is a reading worth having. |
| 13 | LM358 on ±12 V, 10 kΩ and 20 kΩ, not inverting | half a volt in (two resistors off the supply), and the voltage out. Two 9 V blocks do for the supplies | 2.9999 times | | | Two resistors of 5 % put the gain between 2.81 and 3.21. Read both first. |
| 14 | LM358 on ±12 V set for ten times, fed 2 V | the voltage out, and the positive supply: what is held is the difference | 10.5 V | | | Its sheet gives 3.5 V typically on a supply of 5 V with 2 kΩ on it, which is 1.5 V short (Texas Instruments, LM358). A real one may stop a little nearer. |

## A cell that is drawn on hard, and rests

New in 0.1.19, and the part of Kislap that most needs a bench. A fresh alkaline AA cell on
4.7 Ω (two resistors of 10 Ω side by side do, of half a watt each) for ten minutes, then the
load taken off. Kislap, by its second working (`tools/cells_second.py`), shows:

| the moment | Kislap shows | your bench |
|---|---|---|
| fresh, with nothing on it | 1.62 V | |
| after ten minutes, still on the load | 1.41 V | |
| the load just taken off | 1.45 V | |
| a minute later | 1.48 V | |
| ten minutes later | 1.54 V | |

What is asked is the shape more than the hundredth of a volt: it sags under the load, jumps
back at once by what its own resistance took, and then goes on rising for minutes as what is
deep in the cell comes up. Cells differ by their maker and their age by a tenth of a volt.

## What a bench cannot settle with one meter

- Anything faster than the eye: the page of sums has 1 kHz filters, slew rates and the pulse of
  a 555 in milliseconds. Those want an oscilloscope, and the same three columns.
- How long a cell lasts: a 9 V block on 300 Ω is 20 hours. It is worth doing once, with a
  reading every half hour: Kislap says 588.8 mAh until 4.8 V.
- Radios over ground, and the heat of a part: there the sums and the papers are all there is
  (`docs/RESEARCH.md`, sections 16 and 17).
