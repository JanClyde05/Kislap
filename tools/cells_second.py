"""The cells of Kislap, worked a second time.

Kislap gives an alkaline cell less the harder it is drawn on, lets it come back when it
rests, gives less of it in the cold and loses a little of it on the shelf
(crates/kislap-app/src/units.rs, `Charge`). This file is the same law written again, in
another language and from the papers alone, and held to what the maker's handbook draws:

- the law is the diffusion model of Rakhmatov and Vrudhula (ICCAD 2001), as Jongerden and
  Haverkort set it out (2009): what a cell can give at a moment is what is left in it less
  what has not yet reached the electrode, a sum of terms that each fade at their own pace;
- the pace of that, and the resistance of the cell, go with the temperature as Arrhenius
  says, with one energy each;
- the figures it is held to were read off the drawings of the PDFs themselves (the lines
  of a chart are numbers in the file), not by eye and not from memory. A figure that was
  written down from memory for 0.1.18 and credited to the sheet of the 9 V block turned
  out not to be on that sheet: docs/LEARNED.md has it.

Run it with nothing to see the table. With --check it also ends with 1 when a figure of
the model leaves the band it is held to, or when one of the figures the tests of Kislap
cite has moved: the regular check runs it that way. With --sources FOLDER it says whether
the PDFs in that folder are the ones the figures were read from, by their SHA-256.

    python tools/cells_second.py --check
"""

import hashlib
import math
import pathlib
import sys

# ---------------------------------------------------------------------------------------
# What the makers draw. Each with the file it was read from, and where in it.
# ---------------------------------------------------------------------------------------

SHEETS = {
    "energizer_alkaline_handbook.pdf": (423648, "03dcd59e7cc2ebb91c5a025231754590842ae6007297982a297166a6bacad645",
                                        "Energizer, Alkaline Manganese Dioxide Handbook and Application Manual"),
    "energizer_522.pdf": (103312, "b9696ad69ac8ba54966db81173146766efa3c243aa87d4c9dbe3ab5c5fb13deb",
                          "Energizer 522 (6LR61), product datasheet, form 522GL1019"),
    "energizer_cr2032_eu0920.pdf": (122216, "3ebdfcb8d4d0303f269ab9899c2ff2c8e2ca21b99fa22068021f6f532c592b48",
                                    "Energizer CR2032, product datasheet"),
    "samsung_25r.pdf": (881239, "938499741cdc4fde9e36521691521c2020c888f2a87c29fabdcce2941f63db76",
                        "Samsung SDI, INR18650-25R, specification of product"),
}

# An AA cell (E91) drawn on steadily until 0.8 V, at 21 degrees C: milliamperes, and the
# milliampere hours it gave. Handbook page 11 (one chart) and page 12 (another): where the
# two charts both have a current, both readings stand here.
AA_STEADY = {25: [2848], 100: [2469], 250: [1898, 1790], 500: [1384, 1299], 1000: [903]}
# The same cell drawn on for 10 s in every 100 s. Handbook page 12.
AA_PULSED = {250: 2297, 500: 1854, 1000: 1394}
# The same cell at 250 mA in the cold: hours until 0.8 V. Handbook page 4.
AA_COLD_HOURS = {21.0: 7.557, 0.0: 3.500, -20.0: 0.980}
# A 9 V block (522) on a steady current until 4.8 V. Datasheet, the chart of capacity.
BLOCK_STEADY = {10: 603.7, 25: 565.0, 50: 445.0}

# ---------------------------------------------------------------------------------------
# The law, as Kislap has it. Nothing here is taken from the Rust: it was written first.
# ---------------------------------------------------------------------------------------

# What an alkaline cell shows with nothing drawn from it, V, by how much is left in it.
SHARES = [1.0, 0.9, 0.8, 0.6, 0.4, 0.2, 0.1, 0.0]
EMF = [1.62, 1.46, 1.365, 1.28, 1.27, 1.185, 0.88, 0.86]
# Past empty the voltage falls to nothing over this share.
BEYOND = 0.03
# How its resistance grows as it empties: R = R0 (1 + GROWS (1 - left)^2).
GROWS = 13.0
# How fast what is deep in the cell comes up, per hour, at the temperature of the sheet.
COMES_UP = 1.6
# The energies of the two things that go with the temperature, kJ/mol.
ENERGY_OF_COMING_UP = 46.0
ENERGY_OF_RESISTANCE = 10.0
TERMS = 10
SHEET_CELSIUS = 21.0
GAS = 8.314

# The cells in the catalogue: amp hours and ohms when fresh (of the whole row), and cells.
LR6 = {"amp_hours": 2.9, "ohms": 0.15, "cells": 1}
BLOCK = {"amp_hours": 0.62, "ohms": 1.7, "cells": 6}


def quickens(kilojoules, celsius):
    """Arrhenius: how many times faster at this temperature than at that of the sheet."""
    return math.exp(-kilojoules * 1000.0 / GAS * (1.0 / (celsius + 273.15) - 1.0 / (SHEET_CELSIUS + 273.15)))


def emf_at(level):
    """The table read at a level, straight between its rows, with the fall past empty."""
    if level < 0.0:
        return EMF[-1] * max(1.0 + level / BEYOND, 0.0)
    level = min(level, 1.0)
    for row in range(len(SHARES) - 1):
        high, low = SHARES[row], SHARES[row + 1]
        if level >= low:
            return EMF[row + 1] + (EMF[row] - EMF[row + 1]) * (level - low) / (high - low)
    return EMF[-1]


class Cell:
    """One row of cells: what is left, and what of it has not come up yet, term by term."""

    def __init__(self, kind, celsius=SHEET_CELSIUS):
        self.kind = kind
        self.left = 1.0
        self.deep = [0.0] * TERMS
        self.rate = COMES_UP * quickens(ENERGY_OF_COMING_UP, celsius)
        self.stiff = 1.0 / quickens(ENERGY_OF_RESISTANCE, celsius)

    def level(self):
        return self.left - 2.0 * sum(self.deep)

    def volts_open(self):
        return self.kind["cells"] * emf_at(self.level())

    def ohms(self):
        left = min(max(self.left, 0.0), 1.0)
        return self.kind["ohms"] * self.stiff * (1.0 + GROWS * (1.0 - left) ** 2)

    def passes(self, amps, hours):
        """Draws `amps` for `hours`: every term moves as its own exponential says, exactly."""
        drain = amps / self.kind["amp_hours"]
        for term in range(TERMS):
            decay = self.rate * (term + 1) ** 2
            keep = math.exp(-decay * hours)
            self.deep[term] = self.deep[term] * keep + drain * (1.0 - keep) / decay
        self.left -= drain * hours


def steady(kind, milliamps, cut, celsius=SHEET_CELSIUS, step_hours=None):
    """A steady current until the row shows less than `cut` under it: mAh, and hours."""
    amps = milliamps / 1000.0
    cell = Cell(kind, celsius)
    step = step_hours or 1.25 * kind["amp_hours"] / amps / 20000.0
    hours, before = 0.0, None
    while hours < 2.0 * kind["amp_hours"] / amps:
        shows = cell.volts_open() - amps * cell.ohms()
        if shows < cut:
            if before is None:
                return 0.0, 0.0
            # Straight between the last two moments.
            hours -= step * (cut - shows) / (before - shows)
            return milliamps * hours, hours
        before = shows
        cell.passes(amps, step)
        hours += step
    return milliamps * hours, hours


def pulsed(kind, milliamps, cut, on_seconds=10.0, off_seconds=90.0):
    """Drawn on for a while in every while: the mAh given until a pulse ends under `cut`."""
    amps = milliamps / 1000.0
    cell = Cell(kind)
    given = 0.0
    for _ in range(400000):
        cell.passes(amps, on_seconds / 3600.0)
        if cell.volts_open() - amps * cell.ohms() < cut:
            break
        given += milliamps * on_seconds / 3600.0
        cell.passes(0.0, off_seconds / 3600.0)
    return given


def on_a_resistor(kind, load_ohms, cut, celsius=SHEET_CELSIUS, step_hours=0.0002):
    """A resistor across the row until what stands across it falls under `cut`: mAh, hours."""
    cell = Cell(kind, celsius)
    given, hours = 0.0, 0.0
    while hours < 4000.0:
        amps = cell.volts_open() / (load_ohms + cell.ohms())
        if amps * load_ohms < cut:
            break
        cell.passes(amps, step_hours)
        given += amps * step_hours
        hours += step_hours
    return 1000.0 * given, hours


def rested(kind, milliamps, hours_on, hours_off):
    """Volts with nothing drawn: right after a spell of drawing, and after a rest."""
    cell = Cell(kind)
    cell.passes(milliamps / 1000.0, hours_on)
    at_once = cell.volts_open()
    cell.passes(0.0, hours_off)
    return at_once, cell.volts_open()


# ---------------------------------------------------------------------------------------
# The table, and what it is held to.
# ---------------------------------------------------------------------------------------

# What this file gave when the tests of Kislap were written against it. A figure that moves
# by more than half a percent has to be looked at: either the law here changed, or the
# tests and docs/RESEARCH.md (section 20) now cite figures that nothing gives.
CITED = {
    "AA steady 25 mA": 2852.0, "AA steady 100 mA": 2356.0, "AA steady 250 mA": 1955.0, "AA steady 500 mA": 1428.0,
    "AA steady 1000 mA": 808.0, "AA pulsed 250 mA": 2302.0, "AA pulsed 500 mA": 1789.0, "AA pulsed 1000 mA": 1183.0,
    "AA 250 mA at 0 C": 878.0, "AA 250 mA at -20 C": 254.0, "block steady 10 mA": 601.0, "block steady 25 mA": 528.0,
    "block steady 50 mA": 454.0, "block on 750 ohm": 608.0, "block on 300 ohm": 588.8, "block on 150 ohm": 491.3,
    "AA on 4.7 ohm at 21 C": 2138.0, "AA on 4.7 ohm at 0 C": 1109.0, "AA on 4.7 ohm at -20 C": 366.0,
}


def table():
    """Every row: (name, what the law gives, what the maker draws or None, band or None)."""
    rows = []
    for milliamps, drawn in AA_STEADY.items():
        gives, _ = steady(LR6, milliamps, 0.8)
        # One ampere is the far end of what the law reaches: it is let be 12 % under.
        rows.append((f"AA steady {milliamps} mA", gives, sum(drawn) / len(drawn), 0.12))
    for milliamps, drawn in AA_PULSED.items():
        rows.append((f"AA pulsed {milliamps} mA", pulsed(LR6, milliamps, 0.8), drawn, 0.17))
    for celsius, hours in AA_COLD_HOURS.items():
        if celsius == SHEET_CELSIUS:
            continue
        gives, _ = steady(LR6, 250, 0.8, celsius)
        rows.append((f"AA 250 mA at {celsius:.0f} C", gives, 250.0 * hours, 0.05))
    for milliamps, drawn in BLOCK_STEADY.items():
        gives, _ = steady(BLOCK, milliamps, 4.8)
        rows.append((f"block steady {milliamps} mA", gives, drawn, 0.07))
    for load in (750.0, 300.0, 150.0):
        gives, _ = on_a_resistor(BLOCK, load, 4.8)
        rows.append((f"block on {load:.0f} ohm", gives, None, None))
    for celsius in (21.0, 0.0, -20.0):
        gives, _ = on_a_resistor(LR6, 4.7, 0.8, celsius)
        rows.append((f"AA on 4.7 ohm at {celsius:.0f} C", gives, None, None))
    return rows


def sources(folder):
    """Whether the PDFs in a folder are the ones the figures were read from."""
    well = True
    for name, (size, digest, title) in SHEETS.items():
        path = pathlib.Path(folder) / name
        if not path.exists():
            print(f"  not there    {name}: {title}")
            well = False
            continue
        data = path.read_bytes()
        same = len(data) == size and hashlib.sha256(data).hexdigest() == digest
        print(f"  {'the same' if same else 'ANOTHER FILE'}     {name}: {title}")
        well = well and same
    return well


def main(arguments):
    check = "--check" in arguments
    wrong = []
    print(f"{'what':<26}{'the law':>10}{'the maker':>11}{'off by':>9}   held to")
    for name, gives, drawn, band in table():
        line = f"{name:<26}{gives:>10.1f}"
        if drawn is None:
            line += f"{'':>11}{'':>9}   "
        else:
            off = gives / drawn - 1.0
            line += f"{drawn:>11.1f}{100.0 * off:>8.1f}%   within {100.0 * band:.0f}%"
            if abs(off) > band:
                wrong.append(f"{name}: the law gives {gives:.1f} mAh and the maker draws {drawn:.1f} mAh")
        cited = CITED.get(name)
        if cited is not None and abs(gives / cited - 1.0) > 0.005:
            wrong.append(f"{name}: this file gave {cited} mAh when the tests were written, and gives {gives:.1f} mAh now")
        print(line.rstrip())
    at_once, later = rested(LR6, 500, 2.0, 2.0)
    print(f"an AA cell after two hours at 500 mA shows {at_once:.3f} V with nothing drawn, and {later:.3f} V after two hours of rest")
    if not later > at_once + 0.02:
        wrong.append("a cell that rests does not come back")
    if "--sources" in arguments:
        folder = arguments[arguments.index("--sources") + 1]
        print(f"the sheets in {folder}:")
        if not sources(folder):
            wrong.append("the sheets are not the ones the figures were read from")
    for line in wrong:
        print("NOT WELL:", line)
    print(f"{len(CITED)} figures cited by the tests and the notes, {len(wrong)} not well")
    return 1 if (check and wrong) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
