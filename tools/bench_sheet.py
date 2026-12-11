"""A sheet of readings to take on a real bench, written from the page of sums.

Every figure Kislap shows is held to a sum worked by hand (docs/CALCULATIONS.md), to the
sheets of the makers, to a second working, and to laws no circuit breaks. None of that is
a part on a bench. This writes docs/BENCH.md: circuits from the page of sums that one
meter can read, each with what Kislap shows, room for what the bench shows, and what real
parts are allowed to do to the figure.

What Kislap shows is not typed in here: it is read from docs/CALCULATIONS.md, which the
tests write, so the sheet cannot say anything of Kislap that the tests do not hold.

    python tools/bench_sheet.py            writes docs/BENCH.md
    python tools/bench_sheet.py --check    ends with 1 if docs/BENCH.md is not what this gives
"""

import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import cells_second  # noqa: E402  the cells worked a second time, for what a cell does

ROOT = pathlib.Path(__file__).resolve().parents[1]
SUMS = ROOT / "docs" / "CALCULATIONS.md"
SHEET = ROOT / "docs" / "BENCH.md"

# The circuits: how each is named on the page of sums (the whole name, or as far as it has
# no figure of a model in it), how the sum begins there, what to read and with what, and
# what real parts do to it.
READINGS = [
    ("10 V over 3.3 kΩ and 4.7 kΩ", "Vout = V × R2 / (R1 + R2)",
     "the voltage across the 4.7 kΩ, with a meter",
     "Two resistors of 5 % put it anywhere from 5.63 V to 6.12 V on exactly 10 V. Read your supply and both resistors first: what is held is Vout / V."),
    ("A fresh 9 V block, ", "V = E × R / (R + r)",
     "the voltage of the block with nothing on it, and then across the 330 Ω",
     "A fresh block shows a little over 9.5 V with nothing on it. What is held is what it loses under the load: about 50 mV when it is fresh."),
    ("Two fresh AA cells in a row on 10 Ω", "V = 2 E × R / (R + 2 r)",
     "the voltage across the 10 Ω in the first seconds (it takes 0.3 A: a resistor of 1 W, and not for long)",
     "Fresh cells show a little over 1.5 V each with nothing on them, and have 0.15 Ω to 0.3 Ω inside (the handbook of their maker)."),
    ("a 1N4148 and 1.00 kΩ on 5.00 V", "I = (V - 0.7 V) / R",
     "the voltage across the 1 kΩ, divided by its resistance",
     "Its sheet promises only that it drops less than 1 V at 10 mA. Pieces drop about 0.6 V to 0.75 V at this current: 4.25 mA to 4.4 mA."),
    ("an LED, red, with 470 Ω on 9.00 V", "I = (V - 1.9 V) / R",
     "the voltage across the 470 Ω, divided by its resistance, and the voltage across the LED",
     "Red LEDs drop about 1.8 V to 2.2 V at this current, by their maker: 14.5 mA to 15.3 mA."),
    ("an LED, blue, with 470 Ω on 9.00 V", "I = (V - 3.1 V) / R",
     "the same two readings",
     "Blue LEDs drop about 2.8 V to 3.4 V: 11.9 mA to 13.2 mA."),
    ("a 2N2222A switching 220 Ω on 5 V, its base fed through 1 kΩ", "IC = (VCC - 0.2 V) / RC",
     "the voltage from collector to emitter, and across the 220 Ω",
     "A transistor that is fully on keeps a few hundredths of a volt to 0.3 V. A PN2222A or a BC337 does as well here."),
    ("a 2N3904 on 12 V: 10 kΩ over 2.2 kΩ to its base, 3.3 kΩ above it, 1 kΩ below", "VB = VCC × R2 / (R1 + R2)",
     "the voltage at the base, at the emitter and at the collector, each to ground",
     "The gain of a small transistor differs from piece to piece by a factor of three, which moves the base by a few hundredths of a volt and everything after it."),
    ("a 2N3904 as a follower: 5 V at its base, 1 kΩ below its emitter", "VE = VB - 0.7 V",
     "the voltage at the emitter",
     "About 4.25 V to 4.40 V, by the piece and by how warm the room is."),
    ("NE555 on 9 V: 10.0 kΩ to the supply, 100 kΩ below it, and 10.0 µF", "f = 1.44 / ((RA + 2 RB) C)",
     "an LED with 1 kΩ on its output, and a watch: how often it lights in a minute",
     "41 times a minute by the marks. An electrolytic capacitor of 20 % makes that anything from 34 to 51: read the capacitor first if your meter can."),
    ("a 7805 fed 9 V, with 100 Ω on it", "Vout = 5 V",
     "the voltage across the 100 Ω (it takes 50 mA: half a watt in the resistor)",
     "Its sheet allows 4.8 V to 5.2 V at 25 °C (Texas Instruments, LM340 and LM7805 family)."),
    ("a 7805 fed 6 V, with 100 Ω on it", "it needs 2 V for itself",
     "the same, fed 6 V",
     "Its sheet says 2 V typically at 1 A. At 40 mA a real one may need less, and show more than Kislap does: this is a reading worth having."),
    ("LM358 on ±12 V, 10 kΩ and 20 kΩ, not inverting", "Vout / Vin = 1 + R2 / R1",
     "half a volt in (two resistors off the supply), and the voltage out. Two 9 V blocks do for the supplies",
     "Two resistors of 5 % put the gain between 2.81 and 3.21. Read both first."),
    ("LM358 on ±12 V set for ten times, fed 2 V", "it clips 1.50 V short of its upper rail",
     "the voltage out, and the positive supply: what is held is the difference",
     "Its sheet gives 3.5 V typically on a supply of 5 V with 2 kΩ on it, which is 1.5 V short (Texas Instruments, LM358). A real one may stop a little nearer."),
]


def sums():
    """The rows of the page of sums: (the circuit, the sum, by hand, what Kislap shows)."""
    rows, circuit = [], ""
    for line in SUMS.read_text(encoding="utf-8").splitlines():
        if not line.startswith("| ") or line.startswith("| the circuit") or line.startswith("|---"):
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) < 6:
            continue
        circuit = circuit if cells[0] == "〃" else cells[0]
        rows.append((circuit, cells[1], cells[2], cells[3]))
    return rows


def cell_lines():
    """What an AA cell does on 4.7 Ω for ten minutes and after, by the second working."""
    cell = cells_second.Cell(cells_second.LR6)
    fresh = cell.volts_open()
    seconds = 0
    while seconds < 600:
        amps = cell.volts_open() / (4.7 + cell.ohms())
        cell.passes(amps, 1.0 / 3600.0)
        seconds += 1
    under = cell.volts_open() * 4.7 / (4.7 + cell.ohms())
    at_once = cell.volts_open()
    cell.passes(0.0, 1.0 / 60.0)
    after_one = cell.volts_open()
    cell.passes(0.0, 9.0 / 60.0)
    after_ten = cell.volts_open()
    return fresh, under, at_once, after_one, after_ten


def page():
    held = sums()
    out = [
        "# A sheet for a real bench",
        "",
        "This page is written by `python tools/bench_sheet.py`. Do not edit it by hand: fill in a copy.",
        "",
        "Every figure Kislap shows is held to a sum worked by hand, to the sheets of the makers, to a",
        "second working in another language and to laws that no circuit breaks",
        "([CALCULATIONS.md](CALCULATIONS.md), [TESTS.md](TESTS.md)). None of that is a part on a bench,",
        "and no one has yet put a meter on a real circuit beside Kislap and written down both. This is",
        "the sheet for doing that. It asks for a breadboard, a meter, a watch, and parts a starter kit",
        "has.",
        "",
        "## How to take a reading",
        "",
        "1. Build the circuit. Read your supply and each resistor with the meter before you put them",
        "   in, and write them down: a resistor of 5 % is not what is printed on it.",
        "2. Build the same circuit in Kislap and give each part the value you read (double-click it).",
        "   The column *Kislap shows* below is for the values as printed: yours will differ a little.",
        "3. Read what the row asks for on the bench, and the same in Kislap.",
        "4. Write both down, and whether the bench is inside what real parts allow (the last column).",
        "",
        "A reading that is outside is the one worth having. Send the sheet, filled in, as an issue at",
        "https://github.com/JanClyde05/Kislap/issues with the maker of each part where it is printed",
        "on it. One sheet from one bench is already more than there is.",
        "",
        "## The readings",
        "",
        "| # | the circuit | read | Kislap shows | your bench | your Kislap | what real parts allow |",
        "|---|---|---|---|---|---|---|",
    ]
    for number, (circuit, begins, read, allow) in enumerate(READINGS, 1):
        found = [row for row in held if row[0].startswith(circuit) and row[1].startswith(begins)]
        if len(found) != 1:
            raise SystemExit(f"the page of sums has {len(found)} rows for '{circuit}' with a sum that begins '{begins}': one is needed")
        out.append(f"| {number} | {found[0][0]} | {read} | {found[0][3]} | | | {allow} |")
    fresh, under, at_once, after_one, after_ten = cell_lines()
    out += [
        "",
        "## A cell that is drawn on hard, and rests",
        "",
        "New in 0.1.19, and the part of Kislap that most needs a bench. A fresh alkaline AA cell on",
        "4.7 Ω (two resistors of 10 Ω side by side do, of half a watt each) for ten minutes, then the",
        "load taken off. Kislap, by its second working (`tools/cells_second.py`), shows:",
        "",
        "| the moment | Kislap shows | your bench |",
        "|---|---|---|",
        f"| fresh, with nothing on it | {fresh:.2f} V | |",
        f"| after ten minutes, still on the load | {under:.2f} V | |",
        f"| the load just taken off | {at_once:.2f} V | |",
        f"| a minute later | {after_one:.2f} V | |",
        f"| ten minutes later | {after_ten:.2f} V | |",
        "",
        "What is asked is the shape more than the hundredth of a volt: it sags under the load, jumps",
        "back at once by what its own resistance took, and then goes on rising for minutes as what is",
        "deep in the cell comes up. Cells differ by their maker and their age by a tenth of a volt.",
        "",
        "## What a bench cannot settle with one meter",
        "",
        "- Anything faster than the eye: the page of sums has 1 kHz filters, slew rates and the pulse of",
        "  a 555 in milliseconds. Those want an oscilloscope, and the same three columns.",
        "- How long a cell lasts: a 9 V block on 300 Ω is 20 hours. It is worth doing once, with a",
        "  reading every half hour: Kislap says 588.8 mAh until 4.8 V.",
        "- Radios over ground, and the heat of a part: there the sums and the papers are all there is",
        "  (`docs/RESEARCH.md`, sections 16 and 17).",
        "",
    ]
    return "\n".join(out)


def main(arguments):
    text = page()
    if "--check" in arguments:
        have = SHEET.read_text(encoding="utf-8") if SHEET.exists() else ""
        same = have.replace("\r\n", "\n") == text
        print(f"docs/BENCH.md: {len(READINGS)} readings, {'as the page of sums gives them' if same else 'NOT what the page of sums gives: run python tools/bench_sheet.py'}")
        return 0 if same else 1
    SHEET.write_text(text, encoding="utf-8", newline="\n")
    print(f"wrote {SHEET} with {len(READINGS)} readings")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
