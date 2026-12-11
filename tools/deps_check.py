r"""The crates Kislap is built from, held against the list of RustSec.

    cargo audit > deps.txt
    python tools\deps_check.py deps.txt

`cargo audit` reads `Cargo.lock` and says which crates have a hole that is known, which are
no longer looked after, and which were taken back by their own authors. This reads what it
said and holds it against `tools/deps-known.txt`, the list of what was looked at and why
it is left:

- a hole that is not on the list is wrong: the crate is to be updated, or the hole is to
  be read and written down with the reason it does not reach Kislap;
- so is a crate that is no longer looked after and not on the list;
- so is a version that was taken back, always: `cargo update -p` of it puts that right;
- and so is a line of the list that is no longer found, so that the list stays true.

It was written after the first run of `cargo audit` found three holes in the crate that
reads JSON, which reads the files of circuits and the answer of the club's list, both of
which come from outside. It ends with 0 when all of it holds, and with 1 when something
does not, and says what.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
KNOWN = ROOT / "tools" / "deps-known.txt"
FIELDS = ("Crate", "Version", "Warning", "Title", "Date", "ID", "URL", "Solution")


def records(said: str) -> list[dict[str, str]]:
    """What `cargo audit` said, one record a crate it has something to say about."""
    found: list[dict[str, str]] = []
    for line in said.splitlines():
        match = re.match(r"^(\w+):\s+(.*)$", line)
        if not match or match.group(1) not in FIELDS:
            continue
        if match.group(1) == "Crate":
            found.append({})
        if found:
            found[-1][match.group(1)] = match.group(2).strip()
    return found


def known(listed: str) -> dict[str, str]:
    """The list of what was looked at: the number of RustSec, and the crate it is about."""
    lines: dict[str, str] = {}
    for line in listed.splitlines():
        match = re.match(r"^(RUSTSEC-\d+-\d+)\s+(\S+)\s+\S", line)
        if match:
            lines[match.group(1)] = match.group(2)
    return lines


def held(said: str, listed: str) -> tuple[list[str], str]:
    """What is wrong, and one line that says how it stands."""
    scanned = re.search(r"Scanning .* \((\d+) crate", said)
    if not scanned:
        return [], "the list of RustSec could not be fetched: the crates were not held against it"
    accepted = known(listed)
    wrong: list[str] = []
    holes = 0
    remarked = 0
    seen: set[str] = set()
    for record in records(said):
        crate = f"{record.get('Crate', '?')} {record.get('Version', '?')}"
        number = record.get("ID", "")
        warning = record.get("Warning", "")
        if warning == "yanked":
            wrong.append(f"{crate} was taken back by its authors: cargo update -p {record.get('Crate', '?')}")
            continue
        seen.add(number)
        if not warning:
            holes += 1
        else:
            remarked += 1
        if accepted.get(number) == record.get("Crate"):
            continue
        what = "has a known hole" if not warning else f"is remarked on ({warning})"
        wrong.append(f"{crate} {what}, {number}: {record.get('Title', '')}. {record.get('Solution', '')}")
    for number, crate in accepted.items():
        if number not in seen:
            wrong.append(f"{number} ({crate}) stands in tools/deps-known.txt and is no longer found: take the line off")
    new = len([line for line in wrong if "stands in tools" not in line])
    line = (
        f"{scanned.group(1)} crates held against the list of RustSec: {holes} with a known hole, "
        f"{remarked} remarked on, {new} of them not looked at yet"
    )
    return wrong, line


EXAMPLE = """    Scanning Cargo.lock for vulnerabilities (3 crate dependencies)
Crate:     reads
Version:   1.0.0
Title:     Reading from outside can overflow the stack
ID:        RUSTSEC-2000-0001
Solution:  Upgrade to >=1.0.1

Crate:     left
Version:   0.2.0
Warning:   unmaintained
Title:     `left` is unmaintained
ID:        RUSTSEC-2000-0002
Solution:  No fixed upgrade is available!

Crate:     back
Version:   0.3.0
Warning:   yanked
"""


def tried() -> int:
    """The search itself: a hole, a crate left alone and a version taken back are all seen,
    what is on the list is let through, and a line of the list that is found no more is said."""
    all_wrong, _ = held(EXAMPLE, "")
    one_known, line = held(EXAMPLE, "RUSTSEC-2000-0002  left  nothing of Kislap reaches it\nRUSTSEC-2000-0009  gone  was once here\n")
    sees = (
        len(all_wrong) == 3
        and len(one_known) == 3
        and any("has a known hole" in said for said in one_known)
        and any("taken back" in said for said in one_known)
        and any("no longer found" in said for said in one_known)
        and "1 with a known hole, 1 remarked on, 2 of them not looked at yet" in line
    )
    print("a hole, a version taken back and a stale line of the list are seen" if sees else f"the search is blind: {all_wrong} / {one_known} / {line}")
    return 0 if sees else 1


def main() -> int:
    arguments = sys.argv[1:]
    if "--try" in arguments:
        return tried()
    if not arguments:
        print("say which file holds what cargo audit said")
        return 1
    said = Path(arguments[0]).read_text(encoding="utf-8", errors="replace")
    wrong, line = held(said, KNOWN.read_text(encoding="utf-8") if KNOWN.exists() else "")
    for each in wrong:
        print(each)
    print(line)
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
