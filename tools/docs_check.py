r"""What is written about Kislap agrees with Kislap, and points at things that are there.

    python tools\docs_check.py

Three things are held, in every file that is kept:

- The version. `Cargo.toml` says which version this is. Every other place that says it
  (the lock file, the test that asks the program, the privacy page, the listing of the
  Store and its table of packages, the scripts that pack, the installer) has to say the
  same, and the package for the Store has the number that goes with it: one more in its
  first place, since the Store takes no package that begins with 0.
- The links. Every picture and every file that a page of Markdown points to is there.
- The listing of the Store. "What's new in this version" begins with the version and is
  no longer than the 1500 characters the Store takes. It is counted from the version the
  Store has: `store/SENT.md` keeps the listing as it was last sent in, which is to be the
  last version the table of `store/README.md` gives a day for, and where versions were
  passed over since, what is new is to name that one.

It was written after a version went out with its number changed in nine places and
forgotten in a tenth. It ends with 0 when all of it holds, and with 1 when something does
not, and says what.
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WHATS_NEW_MOST = 1500


def text(relative: str) -> str:
    return (ROOT / relative).read_text(encoding="utf-8")


def tracked(pattern: str) -> list[str]:
    said = subprocess.run(["git", "ls-files", pattern], cwd=ROOT, capture_output=True, text=True, check=True)
    return [line for line in said.stdout.splitlines() if line]


def versions(wrong: list[str]) -> str:
    version = re.search(r'(?m)^version = "(\d+\.\d+\.\d+)"', text("Cargo.toml")).group(1)
    major, minor, patch = (int(part) for part in version.split("."))
    package = f"{major + 1}.{minor}.{patch}.0"
    # Each place, what is looked for there, and what it has to be. Every match is held.
    places = [
        ("Cargo.lock", r'name = "kislap-[a-z]+"\nversion = "([^"]+)"', version, 6),
        ("crates/kislap-app/tests/e2e.rs", r'Some\("(\d+\.\d+\.\d+)"\), Some\(false\)', version, 1),
        ("docs/PRIVACY.md", r"(?m)^\*Kislap (\d+\.\d+\.\d+)\.", version, 1),
        ("README.md", r"\*\*State on [^:]+: version (\d+\.\d+\.\d+)\.", version, 1),
        ("store/LISTING.md", r"`Kislap-(\d+\.\d+\.\d+\.\d+)\.msix` for Kislap", package, 1),
        ("store/LISTING.md", r"\.msix` for Kislap (\d+\.\d+\.\d+)", version, 1),
        ("store/LISTING.md", r"(?m)^Version (\d+\.\d+\.\d+)\.", version, 1),
        ("store/update.ps1", r"Kislap-(\d+\.\d+\.\d+\.\d+)\.msix", package, 1),
        ("store/update.ps1", r"\(for Kislap (\d+\.\d+\.\d+)\)", version, 1),
        ("tools/make_msix.py", r"Kislap-(\d+\.\d+\.\d+\.\d+)\.msix for Kislap", package, 1),
        ("tools/make_msix.py", r"\.msix for Kislap (\d+\.\d+\.\d+)", version, 1),
        ("tools/setup/kislap.iss", r'#define AppVersion "([^"]+)"', version, 1),
    ]
    for relative, pattern, wanted, fewest in places:
        found = re.findall(pattern, text(relative))
        if len(found) < fewest:
            wrong.append(f"{relative}: the version is said {len(found)} time(s) where {fewest} are looked for ({pattern})")
        for said in found:
            if said != wanted:
                wrong.append(f"{relative}: says {said}, and this is {wanted}")
    # The table of the packages ends with this version.
    rows = re.findall(r"(?m)^\| (\d+\.\d+\.\d+) \| `Kislap-(\d+\.\d+\.\d+\.\d+)\.msix`", text("store/README.md"))
    if not rows or rows[-1] != (version, package):
        wrong.append(f"store/README.md: the last package of its table is {rows[-1] if rows else None}, and this is {version} in {package}")
    return version


def missing(page: Path, body: str) -> tuple[int, list[str]]:
    """How many links and pictures a page has, and which of them point at nothing."""
    # What stands in a fence of code is an example, not a link.
    body = re.sub(r"(?s)```.*?```", "", body)
    looked, gone = 0, []
    for target in re.findall(r"!?\[[^\]]*\]\(<?([^)>\s]+)>?(?:\s+\"[^\"]*\")?\)", body):
        if re.match(r"(?i)[a-z][a-z0-9+.-]*:", target) or target.startswith("#"):
            continue
        looked += 1
        where = target.split("#")[0].replace("%20", " ")
        if where and not (page.parent / where).exists():
            gone.append(target)
    return looked, gone


def links(wrong: list[str]) -> int:
    looked = 0
    for relative in tracked("*.md"):
        page = ROOT / relative
        found, gone = missing(page, page.read_text(encoding="utf-8", errors="replace"))
        looked += found
        wrong.extend(f"{relative}: points to {target}, which is not there" for target in gone)
    return looked


def tried() -> int:
    """The search itself: of two links on a page, the one that points at nothing is seen."""
    looked, gone = missing(ROOT / "README.md", "A picture ![of nothing](docs/pictures/no-such-picture.png) and [a page](docs/NEXT.md).")
    seen = looked == 2 and gone == ["docs/pictures/no-such-picture.png"]
    print("a link that points at nothing is seen" if seen else f"the search is blind: it looked at {looked} and found {gone}")
    return 0 if seen else 1


def listing(version: str, wrong: list[str]) -> int:
    news = [line for line in text("store/LISTING.md").splitlines() if re.match(r"Version \d+\.\d+\.\d+\.", line)]
    if len(news) != 1:
        wrong.append(f"store/LISTING.md: {len(news)} lines begin as what is new in a version begins, and there is to be one")
        return 0
    if len(news[0]) > WHATS_NEW_MOST:
        wrong.append(f"store/LISTING.md: what is new in {version} is {len(news[0])} characters, and the Store takes {WHATS_NEW_MOST}")
    sent_in(version, news[0], wrong)
    return len(news[0])


def sent_in(version: str, news: str, wrong: list[str]) -> None:
    """What the Store has is what store/SENT.md keeps, and what is new is counted from there.

    Versions are packed and passed over, so the Store seldom has the version before this
    one. The page of an update is held against store/SENT.md, which is therefore to be the
    listing of the last version the table of store/README.md gives a day for; and where
    versions lie between, what is new is to name the one the Store has.
    """
    kept = re.search(r"sent in with version (\d+\.\d+\.\d+)", text("store/SENT.md")) if (ROOT / "store" / "SENT.md").exists() else None
    days = re.findall(r"(?m)^\| (\d+\.\d+\.\d+) \| `Kislap-[\d.]+\.msix` \| \d", text("store/README.md"))
    if not kept or not days:
        wrong.append("store/SENT.md and the table of store/README.md are to say which version was last sent in")
        return
    has = kept.group(1)
    if has != days[-1]:
        wrong.append(f"store/SENT.md keeps the listing of {has}, and the table of store/README.md says that {days[-1]} was the last sent in: python tools/make_store_page.py --sent keeps it anew")
    major, minor, patch = (int(number) for number in version.split("."))
    if has not in (version, f"{major}.{minor}.{patch - 1}") and not re.search(rf"version {re.escape(has)}(?!\d)", news):
        wrong.append(f"store/LISTING.md: the Store has {has}, and what is new in {version} does not name it: it is to say what came since version {has}, not since the version before")
    # The page of an update tries its own comparison on a listing that was made up: it is asked here too.
    sys.path.insert(0, str(ROOT / "tools"))
    import make_store_page

    wrong.extend(f"tools/make_store_page.py: {fault}" for fault in make_store_page.tried())


def tools(wrong: list[str]) -> int:
    """Every tool is named on the page that says which one to reach for.

    Seven had been written and never put there: a tool nobody knows of is run by nobody.
    """
    page = text("tools/README.md")
    count = 0
    for path in sorted((ROOT / "tools").iterdir()):
        if path.is_file() and path.suffix in (".py", ".ps1", ".txt"):
            count += 1
            if f"tools/{path.name}" not in page:
                wrong.append(f"tools/README.md does not name tools/{path.name}")
    return count


def main() -> int:
    if "--try" in sys.argv[1:]:
        return tried()
    wrong: list[str] = []
    version = versions(wrong)
    looked = links(wrong)
    on_the_page = tools(wrong)
    length = listing(version, wrong)
    for line in wrong:
        print(line)
    print(f"version {version} in every place that says it; {looked} links and pictures point at what is there; {on_the_page} tools are on their page; what is new is {length} of {WHATS_NEW_MOST} characters" if not wrong else f"{len(wrong)} thing(s) written about Kislap do not hold")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
