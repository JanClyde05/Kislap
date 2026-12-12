"""Makes the programs for the PICs that come with Kislap.

Each is a small program written for Kislap in the C of mikroC PRO for PIC, in assets/pic.
This compiles every one of them with that compiler, as its own window does when Build is
pressed (the same command line, a project file and a file of configuration bits), and
puts the HEX file it makes beside the source. The application is built with both inside.

    python tools/make_pic.py            every program
    python tools/make_pic.py Blink      only that one

It needs mikroC PRO for PIC on the computer (the free version is enough: these programs
are far below its limit). It is looked for where it usually is; KISLAP_MIKROC names
another folder.
"""

import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# The compiler is started without a window of its own: nothing comes up on the screen.
NO_WINDOW = 0x08000000 if os.name == "nt" else 0
PIC = ROOT / "assets" / "pic"

# Each program: the chip it is for, the crystal its project is told of in MHz, and the
# configuration word (a fast crystal, no watchdog), as crates/kislap-app/src/firmware.rs
# has them.
PROGRAMS = {
    "Blink": ("P16F877A", 20, 0x2F4A),
    "Count": ("P16F877A", 20, 0x2F4A),
    "Button": ("P16F877A", 20, 0x2F4A),
    "Blink8": ("P16F877A", 8, 0x2F4A),
    "Count84A": ("P16F84A", 20, 0x3FF2),
    "TwoWire": ("P16F877A", 20, 0x2F4A),
    "FourWire": ("P16F877A", 20, 0x2F4A),
}

PROJECT = """[DEVICE]
Name={device}
Clock={hertz}
[MEMORY_MODEL]
Value=0
[BUILD_TYPE]
Value=0
[ACTIVE_TAB]
Value=program.c
[USE_EEPROM]
Value=0
[USE_HEAP]
Value=0
[HEAP_SIZE]
Value=0
[EEPROM_DEFINITION]
Value=
[FILES]
File0=program.c
Count=1
[BINARIES]
Count=0
[IMAGES]
Count=0
ActiveImageIndex=-1
[OPENED_FILES]
File0=program.c
Count=1
[EEPROM]
Count=0
[ACTIVE_COMMENTS_FILES]
Count=0
[OTHER_FILES]
Count=0
[SEARCH_PATH]
Count=0
[HEADER_PATH]
Count=0
[HEADERS]
Count=0
[PLDS]
Count=0
[Useses]
Count=0
[EXPANDED_NODES]
Count=0
[LIB_EXPANDED_NODES]
Count=0
[PROGRAMMER_TYPE]
Value=mikroE mikroProg
"""

BITS = """<?xml version="1.0"?>
<MCU_DEVICE_FLAGS>
  <DEVICE>
    <DEVICE_NAME>{device}</DEVICE_NAME>
    <VALUE>
      <COUNT>1</COUNT>
      <VALUE0>
        <VAL>$002007:${word:04X}</VAL>
      </VALUE0>
    </VALUE>
  </DEVICE>
</MCU_DEVICE_FLAGS>
"""


def mikroc():
    places = []
    if os.environ.get("KISLAP_MIKROC"):
        places.append(Path(os.environ["KISLAP_MIKROC"]))
    for drive in ["C:", "D:", "E:"]:
        places += [
            Path(drive + r"\mikroC PRO for PIC"),
            Path(drive + r"\Program Files (x86)\mikroC PRO for PIC"),
            Path(drive + r"\Program Files (x86)\mikroElektronika\mikroC PRO for PIC"),
            Path(drive + r"\Program Files\mikroC PRO for PIC"),
        ]
    return next((place for place in places if (place / "mikroCPIC1618.exe").exists()), None)


def words_of(hex_text):
    """How many words of program a HEX file holds, below the configuration bits."""
    count = 0
    upper = 0
    for line in hex_text.splitlines():
        if not line.startswith(":") or len(line) < 11:
            continue
        length, address, kind = int(line[1:3], 16), int(line[3:7], 16), int(line[7:9], 16)
        if kind == 4:
            upper = int(line[9:13], 16)
        elif kind == 0 and upper == 0 and address < 0x4000:
            count += length // 2
    return count


def compile_one(home, name):
    device, megahertz, word = PROGRAMS[name]
    source = (PIC / f"{name}.c").read_text(encoding="utf-8")
    with tempfile.TemporaryDirectory(prefix="kislap-pic-") as folder:
        folder = Path(folder)

        def write(file, text):
            (folder / file).write_bytes(text.replace("\r\n", "\n").replace("\n", "\r\n").encode("utf-8"))

        write("program.c", source)
        write("program.mcppi", PROJECT.format(device=device, hertz=megahertz * 1_000_000))
        write("program.cfg", BITS.format(device=device, word=word))
        # The compiler reads its command line its own way: it is given exactly what its own
        # window gives it.
        line = (
            f'"{home}\\mikroCPIC1618.exe" -MSF -DBG -p{device} -DL -O11111114 -fo{megahertz} -N"{folder}\\program.mcppi" '
            f'-SP"{home}\\Defs\\" -SP"{home}\\Uses\\P16\\" -SP"{folder}\\" -IP"{home}\\Uses\\P16\\" '
            '"program.c" "__Lib_Math.mcl" "__Lib_MathDouble.mcl" "__Lib_System.mcl" "__Lib_Delays.mcl"'
        )
        done = subprocess.run(line, cwd=str(folder), capture_output=True, timeout=120, creationflags=NO_WINDOW)
        made = folder / "program.hex"
        if not made.exists():
            said = done.stdout.decode("latin-1", "replace")
            return None, said[-1200:]
        text = made.read_text(encoding="latin-1").replace("\r\n", "\n")
        (PIC / f"{name}.hex").write_bytes(text.encode("ascii"))
        return words_of(text), ""


def main():
    only = sys.argv[1:]
    home = mikroc()
    if home is None:
        print("mikroC PRO for PIC was not found on this computer. KISLAP_MIKROC names its folder.")
        return 2
    wrong = 0
    for name in PROGRAMS:
        if only and name not in only:
            continue
        words, said = compile_one(home, name)
        if words is None:
            wrong += 1
            print(f"{name}: not made\n{said}")
        else:
            device, megahertz, word = PROGRAMS[name]
            print(f"{name}: {words} words for a {device} at {megahertz} MHz, configuration bits {word:04X}")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
