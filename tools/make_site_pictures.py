"""Makes the pictures and the film of the website again, from the application as it is now.

    PYTHON tools/make_site_pictures.py            the pictures
    PYTHON tools/make_site_pictures.py --film     and the film, from videos/ (tools/make_showcase.py makes that)

Each picture is the application itself, operated by a few lines of script (see
crates/kislap-app/src/script.rs) and photographed by itself: nothing on the website is drawn
by anything else. They are kept as they were taken in docs/pictures/site/ and packed as WebP
into site/pictures/. The picture that is shown where the page is linked to
(site/pictures/share.jpg, 1200 by 630) is put together here from the first of them, the
name, the fonts and Kisla. The film of the website is the film that shows the whole application,
made smaller: 1280 by 720, about 19 MB.

PYTHON is one with Pillow and imageio-ffmpeg, as for the other tools. Build the application
first (cargo build --release -p kislap-app). After this, tools/make_site.ps1 fills in the rest
of site/, and the folder is deployed.
"""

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
FILM = ROOT / "videos" / "Kislap - the whole application in five minutes.mp4"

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


def pictures():
    WORK.mkdir(parents=True, exist_ok=True)
    KEPT.mkdir(parents=True, exist_ok=True)
    (SITE / "pictures").mkdir(parents=True, exist_ok=True)
    for name, (options, commands) in SCENES.items():
        taken = WORK / f"{name}.png"
        script = WORK / f"{name}.script"
        script.write_text("\n".join([*commands, f"shot {taken}", "quit"]) + "\n", encoding="utf-8")
        subprocess.run([str(EXE), "--windowed", *options, "--script", str(script)], check=True, timeout=180)
        picture = Image.open(taken).convert("RGB")
        picture.save(KEPT / f"{name}.png")
        packed = SITE / "pictures" / f"{name}.webp"
        picture.save(packed, "WEBP", quality=90, method=6)
        print(f"{name:12s} {packed.stat().st_size / 1024:5.0f} KB", flush=True)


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
    pen.text((64, 566), "114 LESSONS WITH A VOICE  ·  FREE  ·  WINDOWS", font=font("JetBrainsMono-Medium", 16), fill=gold)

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
        raise SystemExit(f"{FILM} is not there: tools/make_showcase.py makes it")
    (SITE / "media").mkdir(parents=True, exist_ok=True)
    ffmpeg = imageio_ffmpeg.get_ffmpeg_exe()
    target = SITE / "media" / "kislap-tour.mp4"
    subprocess.run(
        [ffmpeg, "-hide_banner", "-loglevel", "error", "-y", "-i", str(FILM),
         "-vf", "scale=1280:720:flags=lanczos", "-c:v", "libx264", "-preset", "medium", "-crf", "27",
         "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "96k", "-movflags", "+faststart", str(target)],
        check=True,
    )
    print(f"{target.name}: {target.stat().st_size / 1e6:.1f} MB", flush=True)


if __name__ == "__main__":
    pictures()
    share_picture().save(SITE / "pictures" / "share.jpg", "JPEG", quality=91, optimize=True)
    if "--film" in sys.argv:
        film()
