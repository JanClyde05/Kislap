"""The page of what every circuit that comes with Kislap gives: docs/FIGURES.md.

    python tools/figures_ledger.py                 runs the test of gives.rs and writes
                                                   docs/FIGURES.md again
    python tools/figures_ledger.py --from LOG      writes it from what such a run printed into LOG
    python tools/figures_ledger.py --check LOG     checks, by what the step `figures` of
                                                   tools/check.ps1 printed into LOG, that every
                                                   figure of the run is the figure of the page
    python tools/figures_ledger.py --why "..."     with either of the first two: the reason for
                                                   every figure that moved, which is then written
                                                   into tools/figures-moved.txt
    python tools/figures_ledger.py --target-dir D  where cargo builds: target-next by default

`crates/kislap-app/src/gives.rs` leaves every circuit of the menu to itself for a while, watches
it for a while of its own time, and prints what every wire of it stood at:

    watch: led | A light and its resistor | 50.00 ms | 1.000 s
    gives: led | R1 a | 9.000 V | 9.000 V | 9.000 V

the least, the mean and the most. This turns those lines into a page somebody can read, and
holds a run against the page.

Nothing here says that a figure is right: the sums do that (docs/CALCULATIONS.md). It says that
a figure is what it was. A change to the solver or to the model of a part that moves what a
circuit gives is seen here and by nothing else, where no sum was written for that circuit. So
the check holds every figure of a run against the page, to one in its last place, and the page
is not written again while a figure has moved further and no reason was given for it. The
reasons are kept in tools/figures-moved.txt, and the page prints them at its end.
"""

import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

from byhand_ledger import moved, sure

# A program that is started is started without a window of its own: nothing of this
# comes up on the screen of whoever works at the computer.
NO_WINDOW = 0x08000000 if os.name == "nt" else 0

ROOT = Path(__file__).resolve().parents[1]
PAGE = ROOT / "docs" / "FIGURES.md"
MOVED = ROOT / "tools" / "figures-moved.txt"
KINDS = ("least", "mean", "most")

MOVED_HEAD = """# Figures on the page of what every circuit of the menu gives (docs/FIGURES.md) that
# moved from one version of Kislap to the next, each with its reason.
#
# tools/figures_ledger.py does not write the page again while a figure has moved by more than
# one in its last place and no reason was given for it (--why), and tools\\check.ps1 holds
# every figure of a run against the page. The page prints this list at its end. A line is:
#
#   version | the circuit | the wire | before: least, mean, most | now: least, mean, most | why
#
# The lines are written by the tool, from the page as it was and the run as it is.
"""


def read_lines(text):
    """What a run printed: how each circuit was watched, and what each of its wires gave."""
    watches, gives = {}, {}
    for line in text.splitlines():
        line = line.strip()
        fields = [field.strip() for field in line.split(" | ")]
        if line.startswith("watch: ") and len(fields) == 4:
            watches[fields[0][len("watch: "):]] = (fields[1], fields[2], fields[3])
        elif line.startswith("gives: ") and len(fields) == 5:
            gives[(fields[0][len("gives: "):], fields[1])] = tuple(fields[2:5])
    return watches, gives


def version():
    """The version of Kislap, as Cargo.toml has it."""
    found = re.search(r'^version\s*=\s*"([^"]+)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8"), re.M)
    return found.group(1) if found else "?"


def recorded():
    """The moves that are on record, each with its reason: tools/figures-moved.txt."""
    entries = []
    if not MOVED.exists():
        return entries
    for number, line in enumerate(MOVED.read_text(encoding="utf-8").splitlines(), 1):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        fields = [field.strip() for field in line.split(" | ")]
        if len(fields) != 6 or not all(fields):
            sys.exit(f"tools/figures-moved.txt, line {number}: six fields are expected, with ' | ' between them")
        entries.append(fields)
    return entries


def page(watches, gives):
    """The page, from what a run printed."""
    circuits = list(watches)
    wires = sum(1 for (_, wire) in gives if wire != "the heat of its parts")
    rows = [
        "# What every circuit that comes with Kislap gives",
        "",
        "Written by `tools/figures_ledger.py` from a run of the test of",
        "`crates/kislap-app/src/gives.rs`. Do not edit it by hand.",
        "",
        "Each circuit of the menu is left to itself for a while and then watched for a while of its",
        "own time, with 400 looks at it, evenly apart. For every wire that two pins or more are on,",
        "the page has the least, the mean and the most it stood at, and for the circuit the heat its",
        "parts gave off. A wire goes by the label on it, and where it has none by the pin on it that",
        "comes first in the alphabet.",
        "",
        "Nothing here says that a figure is right: the sums do that (`docs/CALCULATIONS.md`). It says",
        "what the figure was, so that a change which moves it is seen. The regular check holds every",
        "figure of a run against this page, to one in its last place. A figure that moved needs its",
        "reason before the page is written again, and the reasons are at the end of the page.",
        "",
        f"{len(circuits)} circuits, {wires} wires, {3 * len(gives)} figures.",
        "",
    ]
    for circuit in circuits:
        title, first, long = watches[circuit]
        rows += [
            f"## {circuit}: {title}",
            "",
            f"Left to itself for {first}, then watched for {long}.",
            "",
            "| The wire | Least | Mean | Most |",
            "|---|---|---|---|",
        ]
        for (of, wire), figures in gives.items():
            if of == circuit:
                name = "The heat of its parts" if wire == "the heat of its parts" else wire
                rows.append(f"| {name} | {figures[0]} | {figures[1]} | {figures[2]} |")
        rows.append("")
    rows += ["## Figures that moved, and why", ""]
    entries = recorded()
    if not entries:
        rows += ["None has moved since the page was first written, in 0.1.20.", ""]
    else:
        rows += [
            "| Version | The circuit | The wire | Before: least, mean, most | Now: least, mean, most | Why |",
            "|---|---|---|---|---|---|",
        ]
        rows += ["| " + " | ".join(fields) + " |" for fields in entries]
        rows.append("")
    return "\n".join(rows)


def on_page(text):
    """What the page has: how each circuit was watched, and what each of its wires gave."""
    watches, gives = {}, {}
    circuit = None
    for line in text.splitlines():
        heading = re.match(r"^## ([^:]+): (.*)$", line)
        if heading:
            circuit = heading.group(1)
            watches[circuit] = [heading.group(2), "", ""]
            continue
        if line.startswith("## "):
            circuit = None
            continue
        if circuit is None:
            continue
        said = re.match(r"^Left to itself for (.+), then watched for (.+)\.$", line)
        if said:
            watches[circuit][1:] = [said.group(1), said.group(2)]
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split(" | ")]
        if line.startswith("| ") and len(cells) == 4 and cells[0] != "The wire":
            wire = "the heat of its parts" if cells[0] == "The heat of its parts" else cells[0]
            gives[(circuit, wire)] = tuple(cells[1:4])
    return {circuit: tuple(watch) for circuit, watch in watches.items()}, gives


def differences(before, now):
    """What is gone, what is new, and what moved, between the page and a run."""
    was_watched, was = before
    is_watched, gives = now
    gone = [key for key in was if key not in gives]
    new = [key for key in gives if key not in was]
    watched_otherwise = [circuit for circuit in is_watched if circuit in was_watched and was_watched[circuit] != is_watched[circuit]]
    went = []
    for key, figures in gives.items():
        earlier = was.get(key)
        if earlier and any(moved(gave, measured) for gave, measured in zip(earlier, figures)):
            went.append((key, earlier, figures))
    return gone, new, watched_otherwise, went


def told(went, limit=40):
    """The figures that moved, as lines to read."""
    lines = [f"  {circuit} | {wire} | {', '.join(earlier)} | {', '.join(figures)}" for (circuit, wire), earlier, figures in went[:limit]]
    if len(went) > limit:
        lines.append(f"  and {len(went) - limit} more")
    return "\n".join(lines)


def run(target_dir):
    """Runs the test and gives back what it printed."""
    command = [
        "cargo", "test", "--release", "-p", "kislap-app", "--target-dir", target_dir,
        "--bin", "kislap", "gives::", "--", "--nocapture",
    ]
    done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace", creationflags=NO_WINDOW)
    if done.returncode != 0:
        sys.stderr.write(done.stdout[-3000:] + done.stderr[-3000:])
        sys.exit("the test of gives.rs did not pass: nothing was written")
    return done.stdout


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--from", dest="source", help="write the page from what a run printed into this file")
    parser.add_argument("--check", help="hold what a run printed into this file against the page")
    parser.add_argument("--why", help="the reason for every figure that moved")
    parser.add_argument("--target-dir", default="target-next", help="where cargo builds")
    arguments = parser.parse_args()
    sure()

    if arguments.check:
        printed = Path(arguments.check).read_text(encoding="utf-8", errors="replace")
        now = read_lines(printed)
        if not now[1]:
            sys.exit("no circuit said what it gives: the test of gives.rs printed no line")
        if not PAGE.exists():
            sys.exit("there is no docs/FIGURES.md: write it with tools/figures_ledger.py")
        text = PAGE.read_text(encoding="utf-8")
        gone, new, otherwise, went = differences(on_page(text), now)
        wrong = []
        if gone:
            wrong.append(f"{len(gone)} wire(s) of the page were not in the run: {gone[:5]}")
        if new:
            wrong.append(f"{len(new)} wire(s) of the run are not on the page: {new[:5]}")
        if otherwise:
            wrong.append(f"watched otherwise than the page says: {otherwise[:8]}")
        if went:
            wrong.append(f"{len(went)} wire(s) moved by more than one in the last place (the page, then the run):\n{told(went)}")
        if text != page(*now) and not wrong:
            wrong.append("the page is not what the tool would write from this run: write it again")
        if wrong:
            sys.exit("docs/FIGURES.md is not what Kislap gives:\n" + "\n".join(wrong))
        print(f"{len(now[0])} circuits, {len(now[1])} lines and {3 * len(now[1])} figures are what the page has")
        return

    printed = Path(arguments.source).read_text(encoding="utf-8", errors="replace") if arguments.source else run(arguments.target_dir)
    now = read_lines(printed)
    if not now[1]:
        sys.exit("no circuit said what it gives: nothing was written")
    if PAGE.exists():
        gone, new, otherwise, went = differences(on_page(PAGE.read_text(encoding="utf-8")), now)
        if gone:
            print(f"{len(gone)} wire(s) are gone from the page: {gone[:8]}")
        if new:
            print(f"{len(new)} wire(s) are new on the page: {new[:8]}")
        if otherwise:
            print(f"watched otherwise than before: {otherwise[:8]}")
        if went and not arguments.why:
            sys.exit(
                f"{len(went)} wire(s) moved by more than one in the last place (the page, then the run):\n{told(went)}\n"
                "Nothing was written. If they are meant to move, say why: --why \"...\""
            )
        if went:
            if not MOVED.exists():
                MOVED.write_text(MOVED_HEAD, encoding="utf-8", newline="\n")
            reason = " ".join(arguments.why.split()).replace(" | ", " / ")
            with MOVED.open("a", encoding="utf-8", newline="\n") as record:
                for (circuit, wire), earlier, figures in went:
                    record.write(f"{version()} | {circuit} | {wire} | {', '.join(earlier)} | {', '.join(figures)} | {reason}\n")
            print(f"{len(went)} wire(s) moved, and the reason is written down")
    PAGE.write_text(page(*now), encoding="utf-8", newline="\n")
    print(f"docs/FIGURES.md: {len(now[0])} circuits, {len(now[1])} lines, {3 * len(now[1])} figures")


if __name__ == "__main__":
    main()
