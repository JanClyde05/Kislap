"""Makes the pictures and the film of the website again, from the application as it is now.

    PYTHON tools/make_site_pictures.py                      the pictures
    PYTHON tools/make_site_pictures.py --film               and the film
    PYTHON tools/make_site_pictures.py --only hero,scope    only these pictures
    PYTHON tools/make_site_pictures.py --program dist/try/kislap.exe

Each picture is the application itself, operated by a few lines of script (see
crates/kislap-app/src/script.rs) and photographed by itself: nothing on the website is drawn
by anything else. The application is started to one side of the screen (--aside), so that it
is not in the way of whoever is at the computer. The pictures are kept as they were taken in
docs/pictures/site/ and packed as WebP into site/pictures/. A scene that fails is said, and
the others are still taken.

Three pictures are not taken here. What the members of the Arcade Club get is shown with the
picture the Store has of it (store/pictures/05-esp32.png, from tools/make_store_pictures.py),
because it needs a member signed in. Kisla as she moves (site/pictures/kisla-live.png) is cut
from the sheets her own crate writes. And the picture that is shown where the page is linked
to (site/pictures/share.jpg, 1200 by 630) is put together from the first picture, the name,
the fonts and Kisla, with the number of lessons that the page itself gives.

The film of the website is the trailer (tools/make_trailer.py makes
store/upload/Kislap-trailer.mp4), made smaller: 1280 by 720.

PYTHON is one with Pillow and imageio-ffmpeg, as for the other tools. Build the application
first (cargo build --release -p kislap-app), or name another one with --program. After this,
tools/make_site.ps1 fills in the rest of site/, and the folder is deployed.
"""

import re
import subprocess
import sys
from pathlib import Path

import imageio_ffmpeg
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[1]
EXE = ROOT / "target" / "release" / "kislap.exe"
WORK = ROOT / "target" / "scratch" / "site-shots"
KEPT = ROOT / "docs" / "pictures" / "site"
SITE = ROOT / "site"
FILM = ROOT / "store" / "upload" / "Kislap-trailer.mp4"
CLUB = ROOT / "store" / "pictures" / "05-esp32.png"
# The program that writes the sheets of Kisla, wherever it was last built.
SHEETS = [ROOT / folder / "release" / "examples" / "sheet.exe" for folder in ("target", "target-next")]
# What Kisla does on the page as she moves: a row each, in this order. The page gives each
# row its number (--row), how many pictures it has (--frames) and how long they take (--time).
LIVE = [
    "wave", "solder", "watch the oscilloscope", "light an LED", "write a program", "send the letter K",
    "hold up an antenna", "listen to the radio", "tinikling", "graduate", "milk tea", "send a heart",
    "welcome", "upload a program", "jump for joy",
]

# The name of each picture on the website, how the application is started for it, and what
# is done in it before the picture is taken.
SCENES = {
    "hero": (["--example", "led"], ["wait 1.2", "gclick 10 -4", "wait 2.4", "away", "wait 0.4"]),
    "scope": (["--example", "blinker"], ["wait 3.4", "away", "wait 0.3"]),
    "bench": (["--example", "night"], ["wait 1.0", "view 3d", "wait 1.6", "drag 560 300 700 330", "wait 1.6", "away", "wait 0.4"]),
    "thermal": (["--example", "led"], ["wait 1.0", "set R1=150", "view thermal", "wait 3.2", "away", "wait 0.3"]),
    "sketch": (["--example", "voltmeter"], ["wait 1.0", "select A1", "wait 0.6", "click @write", "wait 1.6", "away", "wait 0.4"]),
    "pickit": (
        ["--example", "pic"],
        ["wait 1.0", "select U1", "wait 0.5", "click @socket", "wait 0.9", "select PG1", "set PG1=power",
         "wait 0.6", "click @program", "wait 2.2", "away", "wait 0.4"],
    ),
    "radio-hand": (["--radio", "chip"], ["wait 1.6", "click @match", "wait 3.6", "click @hand", "wait 2.2", "away", "wait 0.4"]),
    "radio-3d": (["--radio", "chip"], ["wait 1.6", "click @match", "wait 3.6", "bench view 3d", "wait 3.0", "away", "wait 0.4"]),
    "antenna": (["--radio", "chip"], ["wait 1.4", "antenna open", "wait 0.8", "antenna kind f", "wait 3.2", "away", "wait 0.3"]),
    "watch": (["--example", "led"], ["wait 1.0", "click @watch", "wait 1.6", "away", "wait 0.4"]),
    "lesson": (["--example", "led", "--tour", "ohm"], ["wait 0.8", "tourstep 8", "wait 3.0"]),
    "apply": (["--example", "led"], ["wait 1.0", "click @apply", "wait 1.2", "click @apply:supply", "wait 1.6", "away", "wait 0.4"]),
    "practice": (["--practice", "ohm-current"], ["wait 1.2", "click @answer", "type 5.45 mA", "key Enter", "wait 2.6", "away", "wait 0.4"]),
}


def pictures(program, only):
    """Takes the pictures, and gives back the names of those that could not be taken."""
    WORK.mkdir(parents=True, exist_ok=True)
    KEPT.mkdir(parents=True, exist_ok=True)
    (SITE / "pictures").mkdir(parents=True, exist_ok=True)
    failed = []
    for name, (options, commands) in SCENES.items():
        if only and name not in only:
            continue
        taken = WORK / f"{name}.png"
        taken.unlink(missing_ok=True)
        script = WORK / f"{name}.script"
        script.write_text("\n".join([*commands, f"shot {taken}", "quit"]) + "\n", encoding="utf-8")
        try:
            subprocess.run(
                [str(program), "--windowed", "--aside", *options, "--script", str(script)], check=True, timeout=180
            )
            picture = Image.open(taken).convert("RGB")
        except (subprocess.SubprocessError, OSError) as problem:
            failed.append(name)
            print(f"{name:12s} was not taken: {problem}", flush=True)
            continue
        picture.save(KEPT / f"{name}.png")
        packed = SITE / "pictures" / f"{name}.webp"
        picture.save(packed, "WEBP", quality=90, method=6)
        print(f"{name:12s} {picture.width} by {picture.height} {packed.stat().st_size / 1024:5.0f} KB", flush=True)
    return failed


def club_picture():
    """What the members of the Arcade Club get, with the picture the Store has of it."""
    picture = Image.open(CLUB).convert("RGB")
    packed = SITE / "pictures" / "club.webp"
    picture.save(packed, "WEBP", quality=90, method=6)
    print(f"{'club':12s} {picture.width} by {picture.height} {packed.stat().st_size / 1024:5.0f} KB", flush=True)


def without_ground(cell):
    """The cell with its ground made clear: whatever has the colour of the ground and reaches the edge."""
    ground = (9, 9, 11)
    wide, high = cell.size
    pixels = cell.load()
    clear = set()
    waiting = [(x, y) for x in range(wide) for y in (0, high - 1)] + [(x, y) for y in range(high) for x in (0, wide - 1)]
    while waiting:
        x, y = waiting.pop()
        if (x, y) in clear or not (0 <= x < wide and 0 <= y < high) or pixels[x, y] != ground:
            continue
        clear.add((x, y))
        waiting.extend(((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)))
    cut = cell.convert("RGBA")
    for place in clear:
        cut.putpixel(place, (0, 0, 0, 0))
    return cut


def kisla_live():
    """Kisla as she moves: a row for each thing she does on the page, a picture for each step of it.

    The sheets come from her own crate (cargo build --release -p kislap-mascot --example sheet):
    a row for each film, twelve pictures at most, at twice their size. Here they are brought
    back to one dot for one dot, and the ground is taken out, so that the page can lay her on
    anything and make her as large as it likes.
    """
    built = [each for each in SHEETS if each.exists()]
    if not built:
        print("Kisla as she moves is left as she is: cargo build --release -p kislap-mascot --example sheet", flush=True)
        return
    folder = WORK / "kisla"
    folder.mkdir(parents=True, exist_ok=True)
    newest = max(built, key=lambda each: each.stat().st_mtime)
    subprocess.run([str(newest), str(folder)], check=True, timeout=300, stdout=subprocess.DEVNULL)
    where = {}
    for line in (folder / "index.txt").read_text(encoding="utf-8").splitlines():
        found = re.match(r"page (\d+) row\s+(\d+): (.+) \((\d+) pictures, (\d+) a second\)", line)
        where[found.group(3)] = tuple(int(found.group(at)) for at in (1, 2, 4, 5))
    cell_wide, cell_high, across = 45, 43, 12
    sheet = Image.new("RGBA", (cell_wide * across, cell_high * len(LIVE)), (0, 0, 0, 0))
    for row, name in enumerate(LIVE):
        page, line, frames, speed = where[name]
        if frames > across:
            raise SystemExit(f"{name} has {frames} pictures, and a row holds {across}")
        strip = Image.open(folder / f"films-{page:02}.png").convert("RGB")
        strip = strip.crop((0, (line - 1) * cell_high * 2, cell_wide * across * 2, line * cell_high * 2))
        strip = strip.resize((cell_wide * across, cell_high), Image.NEAREST)
        for column in range(frames):
            cell = strip.crop((column * cell_wide, 0, (column + 1) * cell_wide, cell_high))
            sheet.paste(without_ground(cell), (column * cell_wide, row * cell_high))
        print(f"  row {row:2d}: {name}, {frames} pictures in {frames / speed:.2f} s", flush=True)
    packed = SITE / "pictures" / "kisla-live.png"
    sheet.save(packed, optimize=True)
    print(f"{'kisla-live':12s} {sheet.width} by {sheet.height} {packed.stat().st_size / 1024:5.0f} KB", flush=True)


def lessons_on_the_page():
    """The number of lessons that the page gives, so that the picture says the same."""
    page = (SITE / "index.html").read_text(encoding="utf-8")
    found = re.search(r"<b>(\d+)</b><span>lessons", page)
    if not found:
        raise SystemExit("site/index.html no longer gives the number of lessons where it did")
    return found.group(1)


FONTS = ROOT / "assets" / "fonts"


def font(name, size):
    return ImageFont.truetype(str(FONTS / f"{name}.ttf"), size)


def share_picture():
    """The picture shown where the page is linked to: 1200 by 630, as Facebook asks."""
    wide, high = 1200, 630
    ground = (9, 9, 11)
    gold = (255, 178, 36)
    card = Image.new("RGB", (wide, high), ground)

    # The dots of the canvas, strongest in the upper middle.
    dots = Image.new("L", (wide, high), 0)
    pen = ImageDraw.Draw(dots)
    for y in range(14, high, 28):
        for x in range(14, wide, 28):
            pen.point((x, y), fill=255)
            pen.point((x + 1, y), fill=255)
            pen.point((x, y + 1), fill=255)
            pen.point((x + 1, y + 1), fill=255)
    fall = Image.new("L", (wide, high), 0)
    ImageDraw.Draw(fall).ellipse((-200, -260, wide + 200, high + 80), fill=70)
    fall = fall.filter(ImageFilter.GaussianBlur(120))
    dots = Image.composite(fall, Image.new("L", (wide, high), 0), dots)
    card = Image.composite(Image.new("RGB", (wide, high), (255, 255, 255)), card, dots)

    # Light behind the window.
    glow = Image.new("L", (wide, high), 0)
    ImageDraw.Draw(glow).ellipse((600, 20, 1260, 420), fill=92)
    glow = glow.filter(ImageFilter.GaussianBlur(90))
    card = Image.composite(Image.new("RGB", (wide, high), gold), card, glow)

    # The window of the application, running off the right edge.
    shot = Image.open(KEPT / "hero.png").convert("RGB")
    window_wide = 760
    scale = window_wide / shot.width
    shot = shot.resize((window_wide, round(shot.height * scale)), Image.LANCZOS)
    bar_high = 30
    window = Image.new("RGB", (window_wide, shot.height + bar_high), (15, 15, 18))
    window.paste(shot, (0, bar_high))
    bar = ImageDraw.Draw(window)
    bar.line((0, bar_high - 1, window_wide, bar_high - 1), fill=(34, 34, 38))
    bar.rounded_rectangle((14, 12, 23, 18), radius=3, fill=(237, 237, 239))
    bar.ellipse((26, 12, 32, 18), fill=gold)
    bar.rounded_rectangle((35, 12, 44, 18), radius=3, fill=(237, 237, 239))
    bar.text((54, 6), "Kislap", font=font("PlusJakartaSans-Medium", 13), fill=(161, 161, 170))
    left, top = 548, 150
    shadow = Image.new("L", (wide, high), 0)
    ImageDraw.Draw(shadow).rounded_rectangle((left - 6, top + 14, left + window_wide + 6, top + window.height + 40), radius=20, fill=215)
    shadow = shadow.filter(ImageFilter.GaussianBlur(26))
    card = Image.composite(Image.new("RGB", (wide, high), (0, 0, 0)), card, shadow)
    mask = Image.new("L", window.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, window.width - 1, window.height - 1), radius=14, fill=255)
    card.paste(window, (left, top), mask)
    ImageDraw.Draw(card).rounded_rectangle((left, top, left + window.width - 1, top + window.height - 1), radius=14, outline=(58, 58, 64), width=1)

    pen = ImageDraw.Draw(card)
    # The mark and the name.
    pen.rounded_rectangle((64, 62, 88, 76), radius=7, fill=(237, 237, 239))
    pen.ellipse((95, 62, 109, 76), fill=gold)
    pen.rounded_rectangle((116, 62, 140, 76), radius=7, fill=(237, 237, 239))
    pen.text((156, 47), "Kislap", font=font("PlusJakartaSans-Bold", 34), fill=(237, 237, 239))

    # What it is for, large.
    large = font("PlusJakartaSans-Bold", 64)
    y = 138
    for line in (("See your", None), ("circuit work", None), ("before", " you"), ("build it.", None)):
        first, rest = line
        if rest is None:
            pen.text((62, y), first, font=large, fill=(245, 245, 247))
        else:
            pen.text((62, y), first, font=large, fill=gold)
            pen.text((62 + pen.textlength(first, font=large), y), rest, font=large, fill=(245, 245, 247))
        y += 68
    pen.text((64, y + 22), "A free, live circuit lab", font=font("PlusJakartaSans-Medium", 27), fill=(190, 190, 198))
    pen.text((64, y + 58), "for students of electronics.", font=font("PlusJakartaSans-Medium", 27), fill=(190, 190, 198))
    pen.text(
        (64, 566),
        f"{lessons_on_the_page()} LESSONS WITH A VOICE  ·  FREE  ·  WINDOWS",
        font=font("JetBrainsMono-Medium", 16),
        fill=gold,
    )

    # Kisla, in front of the window.
    sheet_picture = Image.open(SITE / "pictures" / "kisla.png").convert("RGB")
    cell = sheet_picture.crop((0, 0, 180, 172))
    pixels = np.asarray(cell).astype(int)
    solid = (np.abs(pixels - np.array(ground)).sum(axis=2) > 6).astype(np.uint8) * 255
    rows = np.where(solid.any(axis=1))[0]
    columns = np.where(solid.any(axis=0))[0]
    box = (int(columns.min()), int(rows.min()), int(columns.max()) + 1, int(rows.max()) + 1)
    kisla = cell.crop(box)
    cut = Image.fromarray(solid).crop(box)
    grow = 3
    kisla = kisla.resize((kisla.width * grow, kisla.height * grow), Image.NEAREST)
    cut = cut.resize(kisla.size, Image.NEAREST)
    feet = (618, 606)
    pool = Image.new("L", (wide, high), 0)
    ImageDraw.Draw(pool).ellipse((feet[0] - 90, feet[1] - 16, feet[0] + 90, feet[1] + 12), fill=200)
    pool = pool.filter(ImageFilter.GaussianBlur(10))
    card = Image.composite(Image.new("RGB", (wide, high), (0, 0, 0)), card, pool)
    card.paste(kisla, (feet[0] - kisla.width // 2, feet[1] - kisla.height), cut)
    return card


def film():
    if not FILM.exists():
        raise SystemExit(f"{FILM} is not there: tools/make_trailer.py makes it")
    (SITE / "media").mkdir(parents=True, exist_ok=True)
    ffmpeg = imageio_ffmpeg.get_ffmpeg_exe()
    target = SITE / "media" / "kislap-trailer.mp4"
    subprocess.run(
        [ffmpeg, "-hide_banner", "-loglevel", "error", "-y", "-i", str(FILM),
         "-vf", "scale=1280:720:flags=lanczos", "-c:v", "libx264", "-preset", "slow", "-crf", "26",
         "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "128k", "-movflags", "+faststart", str(target)],
        check=True,
    )
    print(f"{target.name}: {target.stat().st_size / 1e6:.1f} MB", flush=True)


def option(name):
    """What follows an option on the command line, or nothing."""
    if name in sys.argv and sys.argv.index(name) + 1 < len(sys.argv):
        return sys.argv[sys.argv.index(name) + 1]
    return None


if __name__ == "__main__":
    program = Path(option("--program") or EXE).resolve()
    if not program.exists():
        raise SystemExit(f"{program} is not there: build the application, or name one with --program")
    only = set((option("--only") or "").split(",")) - {""}
    if only - set(SCENES):
        raise SystemExit("no such picture: " + ", ".join(sorted(only - set(SCENES))))
    failed = pictures(program, only)
    club_picture()
    kisla_live()
    share_picture().save(SITE / "pictures" / "share.jpg", "JPEG", quality=91, optimize=True)
    if "--film" in sys.argv:
        film()
    if failed:
        raise SystemExit("not taken: " + ", ".join(failed))
