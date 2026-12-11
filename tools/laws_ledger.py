r"""The books of every circuit the tests run, counted.

Every bench a test of the application sets up keeps its books (`kislap_sim::Ledger`): at
the end of every step, what collects at a node, what the legs of a device add up to, and
the power into a device against its heat and what it holds. They are read when the test
lets go of the bench (`crates/kislap-app/src/laws.rs`), and a circuit whose books are out
fails its test there. With `KISLAP_BOOKS` set to a file, a line is written for each bench
as well, and this counts them:

    python tools\laws_ledger.py --check target-next\check\books.tsv

It says how many circuits kept their books and how near the worst came to each limit, and
ends with 1 when there are too few of them, or when one is over a limit: a check that has
quietly stopped reading any books looks, from outside, like a check that finds nothing.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

# The limits of `laws.rs`, and the fewest benches a full run of the unit tests sets up.
NODE = 1e-3
LEGS = 1e-12
POWER = 1e-6
INNER = 1e-3
FEWEST = 900


def read(path: Path) -> list[dict]:
    rows = []
    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        cells = line.split("\t")
        if len(cells) < 13:
            continue
        rows.append(
            {
                "test": cells[0],
                "steps": int(cells[1]),
                "unsettled": int(cells[2]),
                "seconds": float(cells[3]),
                "node": float(cells[4]),
                "node_amps": float(cells[5]),
                "legs": float(cells[6]),
                "power": float(cells[7]),
                "power_kind": cells[8],
                "devices": int(cells[12]),
                # The node inside a device: written since 0.1.17, after the devices.
                "inner": float(cells[13]) if len(cells) > 13 else 0.0,
            }
        )
    return rows


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", required=True, help="the file the tests wrote their books to")
    parser.add_argument("--fewest", type=int, default=FEWEST, help="the fewest circuits there have to be")
    asked = parser.parse_args()
    path = Path(asked.check)
    if not path.exists():
        print(f"no books were written: {path} is not there")
        return 1
    rows = read(path)
    wrong = []
    if len(rows) < asked.fewest:
        wrong.append(f"only {len(rows)} circuits kept their books, and there should be {asked.fewest} or more")
    worst = {}
    for name, limit in (("node", NODE), ("legs", LEGS), ("power", POWER), ("inner", INNER)):
        row = max(rows, key=lambda row: row[name], default=None)
        worst[name] = row
        if row is not None and row[name] > limit:
            wrong.append(f"{row['test']}: {name} is out by {row[name]:.3e}, and {limit:.0e} is the most")
    steps = sum(row["steps"] for row in rows)
    unsettled = sum(row["unsettled"] for row in rows)
    tests = len({row["test"] for row in rows})
    for line in wrong:
        print(line)
    if rows:
        print(
            f"{len(rows)} circuits of {tests} tests kept their books over {steps} steps "
            f"({unsettled} of them not settled): the worst node kept {worst['node']['node']:.1e} "
            f"of what flowed through it, the worst legs {worst['legs']['legs']:.1e} A, "
            f"the worst power {worst['power']['power']:.1e} of what went in, "
            f"the worst node inside a device {worst['inner']['inner']:.1e} of what flowed there"
        )
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
