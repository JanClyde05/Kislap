"""Makes what the ESP32 family needs before the application is built.

1. Writes `crates/kislap-esp/src/core_files.rs`: the list of the files of Kislap's Arduino
   core (`assets/esp/core`), which the application carries with it for the compiler, and
   `crates/kislap-esp/src/library_files.rs`: the same for the libraries that come with
   Kislap (`assets/esp/libraries`).
2. Compiles every sketch of `assets/esp/sketches` again for the chips named below, with the
   compiler the Arduino IDE installs with its "esp32" boards, into the `.elf` files the
   application carries.

Run it from the folder `kislap` after a file of the core, a library or a sketch has changed:

    python tools/make_esp.py
"""

import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CORE = ROOT / "assets" / "esp" / "core"
LIBRARIES = ROOT / "assets" / "esp" / "libraries"
SKETCHES = ROOT / "assets" / "esp" / "sketches"
TEST_SKETCHES = ROOT / "crates" / "kislap-esp" / "tests" / "sketches"

# Each sketch, with the chips it is compiled for: those of the circuits it comes with.
BUILDS = {
    "esp-blink": ["esp32s3", "esp32c3", "esp32"],
    "esp-button": ["esp32s3", "esp32c3", "esp32"],
    "esp-motion": ["esp32s3", "esp32c3", "esp32"],
    "esp-sine": ["esp32s3", "esp32c3", "esp32"],
    "esp-web": ["esp32s3", "esp32c3", "esp32"],
    "esp-socket": ["esp32s3", "esp32c3", "esp32"],
    "esp-mirror": ["esp32s3", "esp32c3", "esp32"],
    "esp-now-ping": ["esp32s3", "esp32c3", "esp32"],
    "esp-time": ["esp32s3", "esp32c3", "esp32"],
    "esp-mqtt-lamp": ["esp32s3", "esp32c3", "esp32"],
    "esp-mqtt-switch": ["esp32s3", "esp32c3", "esp32"],
    "esp-oled": ["esp32s3", "esp32c3", "esp32"],
    "esp-servo": ["esp32s3", "esp32c3", "esp32"],
    "esp-lora-send": ["esp32s3", "esp32c3", "esp32"],
    "esp-lora-receive": ["esp32s3", "esp32c3", "esp32"],
}

# The sketches that only the tests of the chip run.
TEST_BUILDS = {
    "net-ask": ["esp32c3"],
    "net-host": ["esp32c3"],
    "net-guest": ["esp32c3"],
    "keep": ["esp32c3"],
    "mqtt-ask": ["esp32c3"],
    "mqtt-hear": ["esp32c3"],
    "motion-three": ["esp32s3"],
    "pins-spi": ["esp32c3"],
    "pins-i2c": ["esp32c3"],
}


def write_core_list():
    names = sorted(str(path.relative_to(CORE)).replace("\\", "/") for path in CORE.rglob("*") if path.is_file())
    lines = [
        "//! Kislap's Arduino core for the ESP32 family, as the files of `assets/esp/core`: the",
        "//! compiler is given them when a sketch is compiled. `tools/make_esp.py` writes this list.",
        "",
        "pub const CORE: &[(&str, &str)] = &[",
    ]
    for name in names:
        lines.append(f'    ("{name}", include_str!("../../../assets/esp/core/{name}")),')
    lines.append("];")
    target = ROOT / "crates" / "kislap-esp" / "src" / "core_files.rs"
    target.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(names)} files of the core listed in {target.relative_to(ROOT)}")


def write_library_list():
    # Every file of every library: its code, and the licence it comes under.
    names = sorted(
        str(path.relative_to(LIBRARIES)).replace("\\", "/")
        for path in LIBRARIES.rglob("*")
        if path.is_file() and path.parent != LIBRARIES
    )
    lines = [
        "//! The libraries that come with Kislap, as the files of `assets/esp/libraries`: other",
        "//! people's work, each under its own licence, which a sketch can name without the Arduino",
        "//! IDE having them. `tools/make_esp.py` writes this list.",
        "",
        "pub const LIBRARIES: &[(&str, &str)] = &[",
    ]
    for name in names:
        lines.append(f'    ("{name}", include_str!("../../../assets/esp/libraries/{name}")),')
    lines.append("];")
    target = ROOT / "crates" / "kislap-esp" / "src" / "library_files.rs"
    target.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(names)} files of libraries listed in {target.relative_to(ROOT)}")


def compile_sketches(folder, builds, only=None):
    failed = 0
    for name, chips in builds.items():
        if only and name not in only:
            continue
        for chip in chips:
            out = folder / name / f"{name}.{chip}.elf"
            done = subprocess.run(
                ["cargo", "run", "--release", "-p", "kislap-esp", "--target-dir", "target-next", "--example", "espc", "--", str(folder / name), chip, str(out)],
                cwd=ROOT,
                capture_output=True,
                text=True,
            )
            said = [line for line in done.stderr.splitlines() if not line.strip().startswith(("Compiling", "Finished", "Running", "warning"))]
            print(f"{name} for {chip}: {'ok' if done.returncode == 0 else 'FAILED'} {' '.join(said[-1:])}")
            if done.returncode != 0:
                failed += 1
                print("\n".join(said[-30:]))
    return failed


if __name__ == "__main__":
    write_core_list()
    write_library_list()
    only = sys.argv[1:]
    failed = compile_sketches(SKETCHES, BUILDS, only) + compile_sketches(TEST_SKETCHES, TEST_BUILDS, only)
    sys.exit(1 if failed else 0)
