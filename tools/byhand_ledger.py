"""The ledger of the sums that are held against the bench: docs/CALCULATIONS.md.

    python tools/byhand_ledger.py                 runs the tests of byhand.rs and writes
                                                  docs/CALCULATIONS.md again
    python tools/byhand_ledger.py --from LOG      writes it from what such a run printed into LOG
    python tools/byhand_ledger.py --check LOG     checks, by what the step `byhand` of
                                                  tools/check.ps1 printed into LOG, that every sum
                                                  was held, and that docs/CALCULATIONS.md lists the
                                                  sums as they stand
    python tools/byhand_ledger.py --target-dir D  where cargo builds: target-next by default

`crates/kislap-app/src/byhand.rs` builds the circuits of the textbook from the parts of the
application, runs them, and holds what they do against the sum a student works by hand. Each
sum that was held prints a line:

    held: steady currents | 9 V across 1 kΩ | I = V / R | 9.00 mA | 9.00 mA | 0.00 % apart, 0.1 % allowed

This turns those lines into a page somebody can read. The check fails when a sum was not held,
when there are none, or when the page is not the list as it stands: a sum that is added is added
there in the same commit. What the bench gave may differ in its last figure from one computer to
another, so the check compares the circuit, the sum, what it comes to by hand and how far apart
the two may be, and not the measured figures.
"""

import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LEDGER = ROOT / "docs" / "CALCULATIONS.md"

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
    return "\n".join(out) + "\n"


def listed(text):
    """What the page lists of each sum, without what the bench gave: for the check."""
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
        rows.append((topic, circuit, cells[1], cells[2], cells[5]))
    return rows


def run(target_dir):
    done = subprocess.run(
        ["cargo", "test", "--release", "-p", "kislap-app", "--target-dir", target_dir, "--bin", "kislap", "byhand::", "--", "--nocapture"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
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
    parser.add_argument("--target-dir", default="target-next")
    args = parser.parse_args()

    if args.check:
        text = Path(args.check).read_text(encoding="utf-8", errors="replace")
        held, wrong = read_lines(text)
        problems = []
        if wrong:
            problems.append(f"{len(wrong)} sums were not held:\n" + "\n".join(" | ".join(fields) for fields in wrong))
        if not held:
            problems.append("no sum was held: the tests of byhand.rs printed nothing")
        on_page = listed(LEDGER.read_text(encoding="utf-8")) if LEDGER.exists() else []
        now = [(fields[0], fields[1], fields[2], fields[3], room_of(fields[5])) for fields in held]
        if sorted(on_page) != sorted(now):
            missing = sorted(set(now) - set(on_page))
            gone = sorted(set(on_page) - set(now))
            problems.append(
                "docs/CALCULATIONS.md is not the list as it stands: run python tools/byhand_ledger.py\n"
                + "\n".join(f"  not on the page: {' | '.join(row)}" for row in missing[:20])
                + "\n".join(f"  on the page and no longer held: {' | '.join(row)}" for row in gone[:20])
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
    LEDGER.write_text(page(held), encoding="utf-8", newline="\n")
    print(f"docs/CALCULATIONS.md: {len(held)} sums in {len({(f[0], f[1]) for f in held})} circuits")
    return 0


if __name__ == "__main__":
    sys.exit(main())
