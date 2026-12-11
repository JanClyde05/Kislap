"""Compiles the sketches in assets/firmware with the Arduino IDE's own compiler.

    python tools/make_firmware.py            every sketch
    python tools/make_firmware.py blink      only the one named

Each sketch is real Arduino code for an Uno or a Nano (an ATmega328P at 16 MHz), or, when its
name begins with "tiny-", for an ATtiny85 (the `attiny` core must be installed). What comes
out, NAME.hex beside NAME.ino, is the file the Arduino IDE would send to a board, and it is
what Kislap's ATmega328P runs. The compiler is looked for where the Arduino IDE 2 keeps it;
any arduino-cli with the arduino:avr core will do.

A sketch may use a library that the Arduino IDE 2 does not come with. Those are fetched
once into tools/arduino-libraries, which git does not keep, at the version that is named
here, and the compiler is pointed at that folder: nothing is installed into anybody's own
Arduino libraries. The Servo library is expected there or in the IDE.
"""

import io
import shutil
import subprocess
import sys
import tempfile
import urllib.request
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIRMWARE = ROOT / "assets" / "firmware"
LIBRARIES = ROOT / "tools" / "arduino-libraries"
# Libraries that a sketch here uses and the Arduino IDE does not bring: the name, and the
# packed release. Stepper is Arduino's own (LGPL 2.1); NRFLite by Dave Parson and LoRa by
# Sandeep Mistry are under the MIT licence.
FETCHED = {
    "Stepper": "https://github.com/arduino-libraries/Stepper/archive/refs/tags/1.1.3.zip",
    "NRFLite": "https://github.com/dparson55/NRFLite/archive/refs/tags/3.1.2.zip",
    "LoRa": "https://github.com/sandeepmistry/arduino-LoRa/archive/refs/tags/0.8.0.zip",
}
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


def libraries():
    """The folder of the libraries that were fetched, each fetched if it is not there yet."""
    for name, address in FETCHED.items():
        target = LIBRARIES / name
        if (target / "library.properties").exists():
            continue
        print(f"fetching the {name} library: {address}")
        request = urllib.request.Request(address, headers={"User-Agent": "kislap-make-firmware"})
        with urllib.request.urlopen(request, timeout=60) as answer:
            packed = zipfile.ZipFile(io.BytesIO(answer.read()))
        for member in packed.namelist():
            # Without the folder the release is packed in, and without its examples.
            inside = Path(*Path(member).parts[1:])
            if member.endswith("/") or not inside.parts or inside.parts[0] == "examples":
                continue
            out = target / inside
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(packed.read(member))
    return LIBRARIES


def main():
    cli = compiler()
    fetched = libraries()
    only = sys.argv[1:]
    for sketch in sorted(FIRMWARE.iterdir()):
        source = sketch / f"{sketch.name}.ino"
        if not source.exists() or (only and sketch.name not in only):
            continue
        with tempfile.TemporaryDirectory() as out:
            # A sketch whose name begins with "tiny-" is for an ATtiny85 on its own 8 MHz clock.
            board = "attiny:avr:ATtinyX5:cpu=attiny85,clock=internal8" if sketch.name.startswith("tiny-") else "arduino:avr:uno"
            done = subprocess.run(
                [str(cli), "compile", "--fqbn", board, "--libraries", str(fetched), "--output-dir", out, str(sketch)],
                capture_output=True,
                text=True,
            )
            if done.returncode != 0:
                raise SystemExit(f"{sketch.name} does not compile:\n{done.stderr}")
            shutil.copyfile(Path(out) / f"{sketch.name}.ino.hex", sketch / f"{sketch.name}.hex")
        # A sketch that can be compiled for other pins is compiled for those as well: a test
        # runs that one on a circuit that is wired to them. It is not handed out.
        if "#ifdef OTHER_PINS" in source.read_text(encoding="utf-8"):
            with tempfile.TemporaryDirectory() as out:
                other = subprocess.run(
                    [str(cli), "compile", "--fqbn", board, "--libraries", str(fetched), "--build-property", "build.extra_flags=-DOTHER_PINS", "--output-dir", out, str(sketch)],
                    capture_output=True,
                    text=True,
                )
                if other.returncode != 0:
                    raise SystemExit(f"{sketch.name} does not compile for its other pins:\n{other.stderr}")
                shutil.copyfile(Path(out) / f"{sketch.name}.ino.hex", sketch / f"{sketch.name}.other.hex")
        size = next((line for line in done.stdout.splitlines() if line.startswith("Sketch uses")), "")
        print(f"{sketch.name}: {size}")


if __name__ == "__main__":
    main()
