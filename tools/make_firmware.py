"""Compiles the sketches in assets/firmware with the Arduino IDE's own compiler.

    python tools/make_firmware.py            every sketch
    python tools/make_firmware.py blink      only the one named

Each sketch is real Arduino code for an Uno or a Nano (an ATmega328P at 16 MHz), or, when its
name begins with "tiny-", for an ATtiny85 (the `attiny` core must be installed). What comes
out, NAME.hex beside NAME.ino, is the file the Arduino IDE would send to a board, and it is
what Kislap's ATmega328P runs. The compiler is looked for where the Arduino IDE 2 keeps it;
any arduino-cli with the arduino:avr core will do.
"""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIRMWARE = ROOT / "assets" / "firmware"
PLACES = [
    Path("C:/Program Files/Arduino IDE/resources/app/lib/backend/resources/arduino-cli.exe"),
    Path.home() / "AppData/Local/Programs/Arduino IDE/resources/app/lib/backend/resources/arduino-cli.exe",
]


def compiler():
    found = shutil.which("arduino-cli")
    if found:
        return Path(found)
    for place in PLACES:
        if place.exists():
            return place
    raise SystemExit("arduino-cli was not found: install the Arduino IDE 2, or arduino-cli with the arduino:avr core")


def main():
    cli = compiler()
    only = sys.argv[1:]
    for sketch in sorted(FIRMWARE.iterdir()):
        source = sketch / f"{sketch.name}.ino"
        if not source.exists() or (only and sketch.name not in only):
            continue
        with tempfile.TemporaryDirectory() as out:
            # A sketch whose name begins with "tiny-" is for an ATtiny85 on its own 8 MHz clock.
            board = "attiny:avr:ATtinyX5:cpu=attiny85,clock=internal8" if sketch.name.startswith("tiny-") else "arduino:avr:uno"
            done = subprocess.run(
                [str(cli), "compile", "--fqbn", board, "--output-dir", out, str(sketch)],
                capture_output=True,
                text=True,
            )
            if done.returncode != 0:
                raise SystemExit(f"{sketch.name} does not compile:\n{done.stderr}")
            shutil.copyfile(Path(out) / f"{sketch.name}.ino.hex", sketch / f"{sketch.name}.hex")
        size = next((line for line in done.stdout.splitlines() if line.startswith("Sketch uses")), "")
        print(f"{sketch.name}: {size}")


if __name__ == "__main__":
    main()
