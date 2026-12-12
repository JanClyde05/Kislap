"""The ledger of the sums that are held against the bench: docs/CALCULATIONS.md.

    python tools/byhand_ledger.py                 runs the tests of byhand.rs and writes
                                                  docs/CALCULATIONS.md again
    python tools/byhand_ledger.py --from LOG      writes it from what such a run printed into LOG
    python tools/byhand_ledger.py --check LOG     checks, by what the step `byhand` of
                                                  tools/check.ps1 printed into LOG, that every sum
                                                  was held, and that docs/CALCULATIONS.md lists the
                                                  sums as they stand
    python tools/byhand_ledger.py --since REF     lists what is new on the page, what is gone
                                                  from it and what moved since the page of
                                                  another commit: `--since main`
    python tools/byhand_ledger.py --target-dir D  where cargo builds: target-next by default

`crates/kislap-app/src/byhand.rs` builds the circuits of the textbook from the parts of the
application, runs them, and holds what they do against the sum a student works by hand. Each
sum that was held prints a line:

    held: steady currents | 9 V across 1 kΩ | I = V / R | 9.00 mA | 9.00 mA | 0.00 % apart, 0.1 % allowed

This turns those lines into a page somebody can read. The check fails when a sum was not held,
when there are none, or when the page is not the list as it stands: a sum that is added is added
there in the same commit.

What the bench gave may differ in its last figure from one computer to another. More than that
it may not differ, from one run to the next or from one version to the next, without a reason:
a change to the solver that moves what a circuit of the book gives, and stays inside what the
sum allows, is seen by nothing else. So the check holds every figure of a run against the page,
and the page is not written again while a figure has moved by more than one in its last place
and tools/sums-moved.txt does not say why. The page prints that list at its end.
"""

import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

# A program that is started is started without a window of its own: nothing of this
# comes up on the screen of whoever works at the computer.
NO_WINDOW = 0x08000000 if os.name == "nt" else 0

ROOT = Path(__file__).resolve().parents[1]
LEDGER = ROOT / "docs" / "CALCULATIONS.md"
MOVED = ROOT / "tools" / "sums-moved.txt"

# What stands before a unit and makes it a thousand times more, or less.
PREFIXES = {"p": 1e-12, "n": 1e-9, "µ": 1e-6, "u": 1e-6, "m": 1e-3, "k": 1e3, "M": 1e6, "G": 1e9}
# The units such a letter stands before: "min" is not a thousandth of an "in".
UNITS = {"V", "A", "Ω", "W", "Hz", "s", "F", "H", "C", "Ah", "Wh", "J", "S"}

# The kinds of sums in the order they are read, each with the heading it has on the page.
TOPICS = [
    ("the amplifier of the comparison", "The amplifier that was compared with another program"),
    ("steady currents", "Steady currents: Ohm, Kirchhoff, dividers, a bridge, meters"),
    ("cells", "Cells and batteries: what a load gets from one, and how long one lasts"),
    ("diodes", "Diodes, LEDs, zeners and rectifiers"),
    ("transistors", "Transistors: switches, bias, gain, MOSFETs and a JFET"),
    ("charging", "Capacitors and coils in time"),
    ("tones", "Alternating voltage: reactance, filters, resonance, what a meter reads, a transformer"),
    ("timers and regulators", "The 555 and regulators"),
    ("comparators", "Comparators and triggers"),
    ("op-amps, what they are built into", "Op-amps: adding, subtracting, integrating, clipping"),
    ("op-amps", "Op-amps: the gain two resistors set, for every op-amp on the list"),
    ("op-amps, their limits", "Op-amps: how far they swing and how fast they are, for every op-amp on the list"),
    ("parts as they are bought", "Parts as they are bought: between their worst cases, and exact for the pieces as they came"),
    ("parts as they warm", "Parts as they warm: what their sheets say a degree does to them"),
    ("a bus by hand on a PIC", "A two-wire bus that a PIC makes pin by pin: what the sensor on it says"),
    ("a four-wire bus by hand on a PIC", "A four-wire bus that a PIC makes pin by pin: what the radio on it says"),
]

HEAD = """# The sums Kislap is held to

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

There are {count} sums on this page, in {circuits} circuits. A test fails when one of them is
not held, and `tools\\check.ps1` counts them in its step `byhand`.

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
"""

MOVES = """
## Figures that moved from one version to the next

A sum is held when what the bench gives is within what the last column allows. That leaves room:
a change to Kislap can move a figure inside it, and no sum fails. So the figures themselves are
held as well. `tools\\check.ps1` holds every figure of a run against this page, to one in its last
place, and `python tools/byhand_ledger.py` does not write the page again while a figure has
moved further than that and `tools/sums-moved.txt` does not say why. `python
tools/byhand_ledger.py --since main` lists what is new, what is gone and what moved since the
page of another commit. These have moved, each with its reason:
"""


def read_lines(text):
    """The sums a run printed: those that were held, and those that were not."""
    held, wrong = [], []
    for line in text.splitlines():
        line = line.strip()
        for mark, into in (("held: ", held), ("NOT held: ", wrong)):
            if line.startswith(mark):
                fields = [field.strip() for field in line[len(mark):].split(" | ")]
                if len(fields) == 6:
                    into.append(fields)
    return held, wrong


def room_of(apart):
    """What is allowed, out of 'x apart, y allowed' or 'below it'."""
    match = re.search(r"apart, (.+) allowed$", apart)
    return match.group(1) if match else apart


def distance_of(apart):
    match = re.match(r"(.+) apart,", apart)
    return match.group(1) if match else ""


def figure(cell):
    """A figure of the page: its worth in its own unit, the worth of its last place, the unit."""
    match = re.match(r"^([-\u2212]?)(\d+)(?:\.(\d+))?\s*(.*)$", cell.strip())
    if not match:
        return None
    sign, whole, part, unit = match.groups()
    value = float(whole + "." + (part or "0"))
    place = 10.0 ** -len(part or "")
    if len(unit) >= 2 and unit[0] in PREFIXES and unit[1:] in UNITS:
        value, place, unit = value * PREFIXES[unit[0]], place * PREFIXES[unit[0]], unit[1:]
    return (-value if sign else value), place, unit


def moved(before, now):
    """Whether two figures are apart by more than one in the last place of the coarser of them."""
    if before == now:
        return False
    first, second = figure(before), figure(now)
    if first is None or second is None or first[2] != second[2]:
        return True
    return abs(first[0] - second[0]) > 1.01 * max(first[1], second[1])


def sure():
    """The rule above, tried on figures as the page has them."""
    for before, now, is_moved in (
        ("28.0 mV", "3.02 mV", True),
        ("9.55 V", "9.56 V", False),
        ("9.55 V", "9.57 V", True),
        ("999 mV", "1.00 V", False),
        ("1.00 V", "1.02 V", True),
        ("1175 h", "1242 h", True),
        ("45.00\u00b0", "45.01\u00b0", False),
        ("-1.50 V", "1.50 V", True),
        ("\u22121.50 V", "-1.50 V", False),
        ("12.50 %", "12.52 %", True),
        ("1.59 kHz", "1.59 kHz", False),
        ("1.59 kHz", "1.59 Hz", True),
        ("5.00 min", "5.00 mA", True),
        ("no figure", "3.02 mV", True),
    ):
        assert moved(before, now) == is_moved, f"{before} and {now}: moved should be {is_moved}"


def sums_of(held):
    """The sums of a run as the page keys them, each with what the bench gave."""
    return [((fields[0], fields[1], fields[2], fields[3], room_of(fields[5])), fields[4]) for fields in held]


def moves(before, now):
    """The sums that stand in both, with a figure that moved: what each is, what it gave, what it gives."""
    was = {}
    for key, measured in before:
        was.setdefault(key, []).append(measured)
    found = []
    for key, measured in now:
        earlier = was.get(key)
        if earlier:
            gave = earlier.pop(0)
            if moved(gave, measured):
                found.append((key, gave, measured))
    return found


def recorded():
    """The moves that are on record, each with its reason: tools/sums-moved.txt."""
    entries = []
    if not MOVED.exists():
        return entries
    for number, line in enumerate(MOVED.read_text(encoding="utf-8").splitlines(), 1):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        fields = [field.strip() for field in line.split(" | ")]
        if len(fields) != 6 or not all(fields):
            raise SystemExit(f"tools/sums-moved.txt, line {number}: version | the circuit | the sum | before | now | why")
        entries.append(fields)
    return entries


def unexplained(found):
    """Of the moves that were found, those that tools/sums-moved.txt does not explain."""
    known = {(entry[1], entry[2], entry[3], entry[4]) for entry in recorded()}
    return [move for move in found if (move[0][1], move[0][2], move[1], move[2]) not in known]


def told(found):
    """Moves as lines to read, and to put on record."""
    return "\n".join(f"  {key[1]} | {key[2]} | {gave} | {gives}" for key, gave, gives in found)


def committed(ref):
    """The page as git has it at a commit, or nothing where there is no git or no page there."""
    try:
        done = subprocess.run(
            ["git", "show", f"{ref}:docs/CALCULATIONS.md"],
            cwd=ROOT,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            creationflags=NO_WINDOW,
        )
    except OSError:
        return None
    return done.stdout if done.returncode == 0 else None


def page(held):
    """The page for these sums."""
    known = [topic for topic, _ in TOPICS]
    for fields in held:
        if fields[0] not in known:
            raise SystemExit(f"a kind of sum without a heading in tools/byhand_ledger.py: {fields[0]}")
    circuits = len({(fields[0], fields[1]) for fields in held})
    out = [HEAD.format(count=len(held), circuits=circuits)]
    out.append("\n## How many, of each kind\n")
    out.append("| kind | sums |")
    out.append("|---|---|")
    for topic, heading in TOPICS:
        count = sum(1 for fields in held if fields[0] == topic)
        if count:
            out.append(f"| {heading} | {count} |")
    for topic, heading in TOPICS:
        rows = [fields for fields in held if fields[0] == topic]
        if not rows:
            continue
        out.append(f"\n## {heading}\n")
        out.append("| the circuit | the sum | by hand | on the bench | apart | allowed |")
        out.append("|---|---|---|---|---|---|")
        last = None
        for _, circuit, working, by_hand, measured, apart in rows:
            shown = "〃" if circuit == last else circuit
            last = circuit
            cells = [shown, working, by_hand, measured, distance_of(apart), room_of(apart)]
            out.append("| " + " | ".join(cell.replace("|", "/") for cell in cells) + " |")
    out.append(MOVES)
    entries = recorded()
    for version, circuit, working, before, now, why in entries:
        out.append(f"- **{version}.** {circuit[0].upper() + circuit[1:]} ({working}): {before} before, {now} since. {why}")
    if not entries:
        out.append("None has moved since the page was first held this way, in 0.1.19.")
    return "\n".join(out) + "\n"


def listed(text):
    """What the page lists of each sum, without what the bench gave: for the check."""
    return [key for key, _ in on_page(text)]


def on_page(text):
    """The sums of a page as they are keyed, each with what the bench gave."""
    rows = []
    topic = None
    headings = {heading: name for name, heading in TOPICS}
    last = None
    for line in text.splitlines():
        if line.startswith("## "):
            topic = headings.get(line[3:].strip())
            last = None
            continue
        if topic is None or not line.startswith("| ") or line.startswith("| the circuit") or line.startswith("|---"):
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split(" | ")]
        if len(cells) != 6:
            continue
        circuit = last if cells[0] == "〃" else cells[0]
        last = circuit
        rows.append(((topic, circuit, cells[1], cells[2], cells[5]), cells[3]))
    return rows


def since(ref):
    """What is new on the page, what is gone from it and what moved since the page of a commit."""
    earlier = committed(ref)
    if earlier is None:
        raise SystemExit(f"git has no docs/CALCULATIONS.md at {ref}")
    before, now = on_page(earlier), on_page(LEDGER.read_text(encoding="utf-8"))
    keys_before, keys_now = [key for key, _ in before], [key for key, _ in now]
    gone = [key for key in keys_before if key not in set(keys_now)]
    new = [key for key in keys_now if key not in set(keys_before)]
    found = moves(before, now)
    both = len(keys_now) - len(new)
    print(f"{len(before)} sums on the page at {ref}, {len(now)} now: {both} stand in both, {len(new)} are new, {len(gone)} are gone")
    print(f"of the {both} that stand in both, {both - len(found)} give what they gave, to one in the last place, and {len(found)} moved")
    for key, gave, gives in found:
        print(f"  moved: {key[1]} | {key[2]} | {gave} then, {gives} now")
    if unexplained(found):
        print("not in tools/sums-moved.txt:")
        print(told(unexplained(found)))
    for word, keys in (("gone", gone), ("new", new)):
        for key in keys[:40]:
            print(f"  {word}: {key[1]} | {key[2]} | {key[3]}")
        if len(keys) > 40:
            print(f"  and {len(keys) - 40} more that are {word}")
    return 0


def run(target_dir):
    done = subprocess.run(
        ["cargo", "test", "--release", "-p", "kislap-app", "--target-dir", target_dir, "--bin", "kislap", "byhand::", "--", "--nocapture"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        creationflags=NO_WINDOW,
    )
    if done.returncode != 0:
        sys.stdout.write(done.stdout[-4000:])
        sys.stderr.write(done.stderr[-4000:])
        raise SystemExit("the tests of byhand.rs did not pass: nothing was written")
    return done.stdout


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", metavar="LOG", help="check a run against docs/CALCULATIONS.md")
    parser.add_argument("--from", dest="source", metavar="LOG", help="write the page from what a run printed")
    parser.add_argument("--since", metavar="REF", help="what is new, gone and moved since the page of a commit")
    parser.add_argument("--target-dir", default="target-next")
    args = parser.parse_args()
    sure()

    if args.since:
        return since(args.since)

    if args.check:
        text = Path(args.check).read_text(encoding="utf-8", errors="replace")
        held, wrong = read_lines(text)
        problems = []
        if wrong:
            problems.append(f"{len(wrong)} sums were not held:\n" + "\n".join(" | ".join(fields) for fields in wrong))
        if not held:
            problems.append("no sum was held: the tests of byhand.rs printed nothing")
        page_has = listed(LEDGER.read_text(encoding="utf-8")) if LEDGER.exists() else []
        now = [(fields[0], fields[1], fields[2], fields[3], room_of(fields[5])) for fields in held]
        if sorted(page_has) != sorted(now):
            missing = sorted(set(now) - set(page_has))
            gone = sorted(set(page_has) - set(now))
            problems.append(
                "docs/CALCULATIONS.md is not the list as it stands: run python tools/byhand_ledger.py\n"
                + "\n".join(f"  not on the page: {' | '.join(row)}" for row in missing[:20])
                + "\n".join(f"  on the page and no longer held: {' | '.join(row)}" for row in gone[:20])
            )
        elif LEDGER.exists():
            found = moves(on_page(LEDGER.read_text(encoding="utf-8")), sums_of(held))
            if found:
                problems.append(
                    f"{len(found)} of the figures {'is' if len(found) == 1 else 'are'} not what docs/CALCULATIONS.md has, by more than one in the last place\n"
                    "(the circuit | the sum | on the page | in this run):\n"
                    + told(found)
                    + "\nIf Kislap was meant to change them, put each in tools/sums-moved.txt with its reason,"
                    + "\nand write the page again: python tools/byhand_ledger.py"
                )
        if problems:
            print("\n".join(problems))
            print(f"{len(held)} sums held, and the ledger is not in order")
            return 1
        print(f"{len(held)} sums held against the bench, in {len({(f[0], f[1]) for f in held})} circuits: docs/CALCULATIONS.md lists them as they stand")
        return 0

    text = Path(args.source).read_text(encoding="utf-8", errors="replace") if args.source else run(args.target_dir)
    held, wrong = read_lines(text)
    if wrong or not held:
        raise SystemExit(f"{len(wrong)} sums were not held, {len(held)} were: nothing was written")
    # Against the page of the last commit, and without git against the page there is.
    earlier = committed("HEAD")
    if earlier is None and LEDGER.exists():
        earlier = LEDGER.read_text(encoding="utf-8")
    without_reason = unexplained(moves(on_page(earlier), sums_of(held))) if earlier else []
    if without_reason:
        print(f"{len(without_reason)} of the figures moved by more than one in the last place, and tools/sums-moved.txt does not say why")
        print("(the circuit | the sum | before | now):")
        print(told(without_reason))
        print("Read each. If Kislap was meant to change it, add a line to tools/sums-moved.txt:")
        print("  version | the circuit | the sum | before | now | why")
        raise SystemExit("nothing was written")
    LEDGER.write_text(page(held), encoding="utf-8", newline="\n")
    print(f"docs/CALCULATIONS.md: {len(held)} sums in {len({(f[0], f[1]) for f in held})} circuits")
    return 0


if __name__ == "__main__":
    sys.exit(main())
