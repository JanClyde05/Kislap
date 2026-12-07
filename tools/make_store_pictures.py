"""Makes the pictures the Microsoft Store shows for Kislap.

    PYTHON tools/make_store_pictures.py [--program PATH/kislap.exe] [--only NAME ...]

Each screenshot is the application itself, operated by a few lines of script (see
crates/kislap-app/src/script.rs) and photographed by itself while it fills the screen: the
Store takes screenshots of 1366 by 768 dots or larger, and a window is smaller than that on
the laptop Kislap is made on. The logos of the listing are drawn here, as tools/make_logo.py
draws the icon. Everything goes into docs/pictures/store:

    01-home.png ... 08-practice.png    the screenshots, in the order the listing shows them
    tile-300.png                       the 1:1 "app tile icon" of the listing, 300 by 300
    poster-720x1080.png                the 2:3 "poster art"
    box-1080.png                       the 1:1 "box art"

One of the screenshots shows a board of the ESP32 family, which is for the members of the
Arcade Club: the Kislap that is photographed has to be one built for the tests
(`--features club-test`), which is signed in by `--member`. What it shows is what a member
sees. PYTHON is one with Pillow, as for the other tools that make pictures (`voice_python`
of tools/local.json). The screen is Kislap's for about a minute while it runs.
"""

import argparse
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

from make_logo import AMBER, CREATOR, FONTS, GREY, INK, NIGHT, draw_icon, draw_mark

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "docs" / "pictures" / "store"

# The name of each screenshot, how the application is started for it, and what is done in
# it before the picture is taken. The first is what somebody who is new sees; the board of
# the ESP32 family is what a member of the Arcade Club has.
SCENES = {
    "01-home": (["--home"], ["wait 2.6", "away", "wait 0.3"]),
    "02-live": (["--member", "--example", "blinker"], ["wait 3.4", "away", "wait 0.3"]),
    "03-bench": (["--member", "--example", "night"], ["wait 1.0", "view 3d", "wait 1.6", "drag 560 300 700 330", "wait 1.6", "away", "wait 0.4"]),
    "04-thermal": (["--member", "--example", "led"], ["wait 1.0", "set R1=150", "view thermal", "wait 3.2", "away", "wait 0.3"]),
    "05-esp32": (["--member", "--example", "esp-socket"], ["wait 3.0", "select U1", "wait 1.2", "away", "wait 0.3"]),
    "06-lesson": (["--member", "--example", "led", "--tour", "ohm"], ["wait 0.8", "tourstep 8", "wait 3.0"]),
    "07-radio": (["--member", "--radio", "chip"], ["wait 1.6", "click @match", "wait 3.6", "click @hand", "wait 2.2", "away", "wait 0.4"]),
    "08-practice": (["--member", "--practice", "ohm-current"], ["wait 1.2", "click @answer", "type 5.45 mA", "key Enter", "wait 2.6", "away", "wait 0.4"]),
}
# The smallest screenshot the Store takes for a desktop.
LEAST = (1366, 768)


def screenshots(program, only):
    taken = []
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        for name, (options, commands) in SCENES.items():
            if only and name not in only and name.split("-", 1)[1] not in only:
                continue
            shot = work / f"{name}.png"
            script = work / f"{name}.script"
            script.write_text("\n".join([*commands, f"shot {shot}", "quit"]) + "\n", encoding="utf-8")
            subprocess.run([str(program), "--fullscreen", *options, "--script", str(script)], cwd=str(work), check=True, timeout=180)
            picture = Image.open(shot).convert("RGB")
            if picture.width < LEAST[0] or picture.height < LEAST[1]:
                print(f"{name}: {picture.width} by {picture.height} is smaller than the Store takes ({LEAST[0]} by {LEAST[1]}).")
                return None
            picture.save(OUT / f"{name}.png", optimize=True)
            taken.append((name, picture.size))
            print(f"{name:12s} {picture.width} by {picture.height}", flush=True)
    return taken


def lettering(size, weight="Bold"):
    return ImageFont.truetype(str(FONTS / f"PlusJakartaSans-{weight}.ttf"), size)


def centred(draw, middle, top, words, font, ink):
    left, upper, right, lower = draw.textbbox((0, 0), words, font=font)
    draw.text((middle - (right - left) / 2 - left, top - upper), words, font=font, fill=ink)
    return lower - upper


def art(across, down):
    """The name under the mark on the night of the application, for a poster or a box."""
    picture = Image.new("RGB", (across, down), NIGHT)
    draw = ImageDraw.Draw(picture)
    unit = across / 22
    middle = across / 2
    top = down * 0.36
    draw_mark(draw, middle - 4.5 * unit, top, unit, INK, AMBER)
    name = lettering(round(across * 0.19))
    high = centred(draw, middle, top + 2.6 * unit, "Kislap", name, (255, 255, 255))
    centred(draw, middle, top + 2.6 * unit + high + 0.9 * unit, "A live circuit lab", lettering(round(across * 0.052), "Medium"), GREY)
    centred(draw, middle, down - 2.6 * unit, f"Created by {CREATOR}", lettering(round(across * 0.034), "Regular"), GREY)
    centred(draw, middle, down - 1.6 * unit, "for the students of JIECEP - CSU", lettering(round(across * 0.034), "Regular"), GREY)
    return picture


def logos():
    tile = Image.new("RGBA", (300, 300), NIGHT + (255,))
    tile.alpha_composite(draw_icon(300))
    tile.convert("RGB").save(OUT / "tile-300.png", optimize=True)
    art(720, 1080).save(OUT / "poster-720x1080.png", optimize=True)
    art(1080, 1080).save(OUT / "box-1080.png", optimize=True)
    print("tile-300.png, poster-720x1080.png, box-1080.png")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--program", default=str(ROOT / "target-next" / "release" / "kislap.exe"))
    parser.add_argument("--only", nargs="*", default=[], help="only these screenshots, by name (home, esp32 ...)")
    parser.add_argument("--logos", action="store_true", help="only the logos of the listing")
    args = parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    logos()
    if args.logos:
        return 0
    program = Path(args.program)
    if not program.exists():
        print(f"{program} is not there: build it first.")
        return 2
    said = subprocess.run([str(program), "--version"], capture_output=True, text=True, timeout=30).stdout
    if "built for the tests" not in said:
        print("This Kislap is one to hand out: it does not take --member, and one of the screenshots shows what a member has.")
        print("Build one for the tests first: cargo build --release -p kislap-app --features club-test --target-dir target-next")
        return 2
    taken = screenshots(program, args.only)
    if taken is None:
        return 1
    print(f"{len(taken)} screenshot(s) in {OUT}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
