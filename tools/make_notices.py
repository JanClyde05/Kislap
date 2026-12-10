"""Writes down what Kislap is built on, and the licences that go with every copy of it.

    python tools/make_notices.py [FILE]

Kislap is built on some 180 crates of other people, two families of type, and a few
libraries for the boards it runs. Their licences (MIT, Apache 2.0, BSD, Zlib and the like)
let anybody use them, and ask one thing: that their notice goes with every copy. This
writes that notice: every crate that is in the program for Windows, by name and version,
with the text of its licence as it stands in the crate itself, each text once.

It asks cargo which crates those are (`cargo metadata`, for Windows on a PC, the ones the
program is made of and not those that only build it or test it) and reads the licence files
where cargo keeps the crates. Nothing is fetched: the crates are there once Kislap has been
built. Without FILE it writes dist/THIRD-PARTY-NOTICES.txt. `tools/make_msix.py` puts the
same text into the package of the Store, beside Kislap's own licence.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = "x86_64-pc-windows-msvc"
# The files of a crate that hold a licence or a notice, by the beginning of their names.
LICENCE_FILES = re.compile(r"^(licen[sc]e|copying|notice|unlicense|copyright)", re.IGNORECASE)

# What is in Kislap that is not a crate: where its licence is, and what to say of it.
OTHERS = [
    (
        "Plus Jakarta Sans (the type of the words)",
        "SIL Open Font License 1.1",
        [ROOT / "assets" / "fonts" / "PlusJakartaSans-OFL.txt"],
    ),
    (
        "JetBrains Mono (the type of the figures)",
        "SIL Open Font License 1.1",
        [ROOT / "assets" / "fonts" / "JetBrainsMono-OFL.txt"],
    ),
]
# The libraries for the ESP32 boards that come with Kislap, each with its licence beside it.
LIBRARIES = ROOT / "assets" / "esp" / "libraries"


def crates():
    """The crates of other people that the program for Windows is made of."""
    said = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--filter-platform", TARGET, "--locked"],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=True,
    )
    metadata = json.loads(said.stdout)
    packages = {package["id"]: package for package in metadata["packages"]}
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    start = next(package["id"] for package in metadata["packages"] if package["name"] == "kislap-app")
    reached, waiting = set(), [start]
    while waiting:
        current = waiting.pop()
        if current in reached:
            continue
        reached.add(current)
        for needed in nodes[current]["deps"]:
            # A kind of None is what the program itself is made of; "build" and "dev" are not.
            if any(kind["kind"] is None for kind in needed["dep_kinds"]):
                waiting.append(needed["pkg"])
    own = set(metadata["workspace_members"])
    theirs = [packages[each] for each in reached if each not in own]
    return sorted(theirs, key=lambda package: (package["name"].lower(), package["version"]))


def licence_texts(folder):
    """The licence files of a folder: their names and what they say. A crate that carries
    type, or the work of others, keeps their licences in a folder of its own (`fonts`,
    `licenses`): what is written there is taken too."""
    folder = Path(folder)
    found = []
    for path in sorted(folder.iterdir()):
        if path.is_file() and LICENCE_FILES.match(path.name) and path.stat().st_size < 200_000:
            found.append((path.name, path.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip()))
    for inner in ("fonts", "licenses", "license", "LICENSES"):
        if not (folder / inner).is_dir():
            continue
        for path in sorted((folder / inner).iterdir()):
            if path.is_file() and path.suffix.lower() in (".txt", ".md", "") and path.stat().st_size < 200_000:
                found.append((f"{inner}/{path.name}", path.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip()))
    return found


def same(text):
    """A licence text with what does not matter left out, to tell two copies of one text."""
    return re.sub(r"\s+", " ", text).strip().lower()


def notices():
    theirs = crates()
    lines = [
        "Kislap: what it is built on, and the licences that go with it",
        "=" * 62,
        "",
        "Kislap itself is under the PolyForm Noncommercial License 1.0.0 (LICENSE). It is built",
        "on the work of other people, which keeps its own licences. They are named here, each",
        "with the text of its licence as it stands in the work itself.",
        "",
        f"The crates in the program ({len(theirs)}), by name, version and licence:",
        "",
    ]
    texts = {}
    order = []
    silent = []
    for package in theirs:
        name = f"{package['name']} {package['version']}"
        where = f"  {package['repository']}" if package.get("repository") else ""
        lines.append(f"  {name:38s} {package.get('license') or 'see its licence file'}{where}")
        folder = Path(package["manifest_path"]).parent
        found = licence_texts(folder)
        if not found:
            silent.append(name)
        for file_name, text in found:
            key = same(text)
            if key not in texts:
                texts[key] = (text, [])
                order.append(key)
            texts[key][1].append(f"{name} ({file_name})")
    if silent:
        lines += [
            "",
            "These carry no licence file of their own; their licence is the one named beside them",
            "above, in its usual words:",
            "",
        ]
        lines += [f"  {name}" for name in silent]

    lines += ["", "", "Type, and the libraries for the boards", "-" * 38, ""]
    extra = []
    for name, licence, files in OTHERS:
        lines.append(f"  {name}: {licence}")
        for path in files:
            extra.append((f"{name} ({path.name})", path.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip()))
    if LIBRARIES.exists():
        for library in sorted(path for path in LIBRARIES.iterdir() if path.is_dir()):
            found = licence_texts(library)
            said = ", ".join(file_name for file_name, _ in found) or "see its files"
            lines.append(f"  {library.name} (a library for the ESP32 boards, unchanged): {said}")
            for file_name, text in found:
                extra.append((f"{library.name} ({file_name})", text))
    for name, text in extra:
        key = same(text)
        if key not in texts:
            texts[key] = (text, [])
            order.append(key)
        texts[key][1].append(name)
    lines += [
        "",
        "The programs built in for the Arduino boards were compiled with the Arduino core for",
        "AVR (LGPL 2.1), those that turn a servo with Arduino's Servo library (LGPL 2.1), the",
        "one that steps a motor with Arduino's Stepper library 1.1.3 (LGPL 2.1), those that",
        "speak to a radio with NRFLite 3.1.2 and LoRa 0.8.0 (MIT, their texts are below), and",
        "the sketches for the ESP32 boards against Kislap's own core with the C library of",
        "Espressif's compiler. Their sources are in the project:",
        "https://github.com/JanClyde05/Kislap",
        "The voice of the lessons was made with Kokoro (Apache 2.0); the speech program is not",
        "part of Kislap, only what it said.",
        "",
        "",
        f"The texts of the licences ({len(order)})",
        "-" * 30,
    ]
    for key in order:
        text, names = texts[key]
        lines += ["", "", "For: " + ", ".join(names), "", text]
    return "\n".join(lines) + "\n", len(theirs), len(order), silent


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "dist" / "THIRD-PARTY-NOTICES.txt"
    out.parent.mkdir(parents=True, exist_ok=True)
    text, count, different, silent = notices()
    out.write_text(text, encoding="utf-8")
    print(f"{out}  ({out.stat().st_size / 1024:.0f} KB): {count} crates, {different} different texts, {len(silent)} crate(s) without a licence file of their own")
    return 0


if __name__ == "__main__":
    sys.exit(main())
