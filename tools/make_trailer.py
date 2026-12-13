r"""Makes the trailer of Kislap for the Microsoft Store, and the two pictures that go with it.

    PYTHON tools/make_trailer.py [--film FOLDER]     the trailer and both pictures
    PYTHON tools/make_trailer.py --pictures          the pictures only

The film that shows the whole application (the lesson `showcase`, filmed as
crates/kislap-app/src/film.rs says) is Kisla going through Kislap in four and a half
minutes. The trailer is a minute and a quarter of that film: its opening, some of its steps
whole, each with her voice and its words under it, and its closing; then a card with the
name the Store has. Nothing in it is drawn by anything but the application, except that card.

FOLDER is where the application left the film (picture.mp4, sound.wav and cues.json):

    kislap --film FOLDER --tour showcase --ffmpeg FFMPEG --intro --film-voice target\voice\wav --film-scale 2

The Kislap that is handed out (dist\try\kislap.exe) makes it off the edge of the screen, in
about twelve minutes. Out of it this writes

    store/upload/Kislap-trailer.mp4          1920 by 1080, thirty pictures a second, H.264 and AAC
    store/pictures/trailer-1920x1080.png     the picture the Store shows before the trailer plays
    store/pictures/hero-1920x1080.png        the "16:9 Super hero art": without it the Store does
                                             not put a trailer at the head of a listing. It has
                                             no word, no mark and nothing of the screen on it,
                                             which is what the Store asks of it

What the Store asks of a trailer, and the title that goes with this one, are in
store/LISTING.md under "Trailer".

PYTHON is one with Pillow, numpy and imageio-ffmpeg, as for the other films: `voice_python`
of tools/local.json on the computer Kislap is made on.
"""

import argparse
import json
import math
import re
import subprocess
import sys
import wave
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

from make_logo import AMBER, GREY, INK, NIGHT, draw_mark, mono_font, text_font

ROOT = Path(__file__).resolve().parents[1]
FILM = ROOT / "target-next" / "film" / "showcase"
LISTING = ROOT / "store" / "LISTING.md"
PICTURES = ROOT / "store" / "pictures"
TRAILER = ROOT / "store" / "upload" / "Kislap-trailer.mp4"
CARD = PICTURES / "trailer-1920x1080.png"
HERO = PICTURES / "hero-1920x1080.png"
KISLA = ROOT / "site" / "pictures" / "kisla.png"

WIDE, HIGH = 1920, 1080
FPS = 30
# The steps of the lesson that the trailer keeps, counted from 0 as cues.json counts them:
# a circuit that is alive, the same in 3D, what a thermal camera sees and an LED that burns
# out, the oscilloscope, a board that runs a program, the lessons, and the goodbye.
STEPS = (1, 3, 4, 5, 7, 11, 22, 26)
# How much of the opening is kept, how long a step stays after its last word, over how many
# pictures one piece gives way to the next, and how long the card at the end stays.
OPENING = 5.4
TAIL = 0.9
BLEND = 8
END = 4.8

HOT = (235, 87, 70)
WARM = (226, 140, 62)
COOL = (150, 150, 160)
PART = (228, 228, 231)
SPARK = (250, 204, 21)
LIT = (255, 62, 50)


def listing():
    """The name the Store has for Kislap, and how many lessons its listing says there are."""
    text = LISTING.read_text(encoding="utf-8")
    name = re.search(r"\*\*Product name\*\*\s*```\s*(.+?)\s*```", text, re.S)
    lessons = re.search(r"(?m)^(\d+) lessons, spoken and drawn$", text)
    if not name or not lessons:
        raise SystemExit("store/LISTING.md does not say the name of the product, or how many lessons there are")
    return name.group(1), int(lessons.group(1))


def night(lights=()):
    """The dark of the application with its dots, and lights on it: where, how far, which colour, how strong."""
    ground = np.zeros((HIGH, WIDE, 3), dtype=np.float32) + np.array(NIGHT, dtype=np.float32)
    for down in (28, 29):
        for across in (28, 29):
            ground[down::40, across::40] = (38, 38, 43)
    rows, columns = np.mgrid[0:HIGH, 0:WIDE].astype(np.float32)
    for across, down, reach, colour, strength in lights:
        far = ((columns - across) ** 2 + (rows - down) ** 2) / reach ** 2
        ground += strength * np.exp(-far)[..., None] * np.array(colour, dtype=np.float32)
    return Image.fromarray(np.clip(ground, 0, 255).astype(np.uint8))


def kisla(cell, grow):
    """Kisla out of her sheet: the picture in one cell of it, so many times as large, and what of it is she."""
    across, down = cell
    picture = Image.open(KISLA).convert("RGB").crop((across * 180, down * 172, across * 180 + 180, down * 172 + 172))
    dots = np.asarray(picture).astype(int)
    solid = (np.abs(dots - dots[0, 0]).sum(axis=2) > 6).astype(np.uint8) * 255
    rows, columns = np.where(solid.any(axis=1))[0], np.where(solid.any(axis=0))[0]
    box = (int(columns.min()), int(rows.min()), int(columns.max()) + 1, int(rows.max()) + 1)
    size = ((box[2] - box[0]) * grow, (box[3] - box[1]) * grow)
    return picture.crop(box).resize(size, Image.NEAREST), Image.fromarray(solid).crop(box).resize(size, Image.NEAREST)


def stand(picture, cell, grow, feet):
    """Kisla standing in a picture, her feet at a place, with the dark she stands on."""
    pool = Image.new("L", picture.size, 0)
    ImageDraw.Draw(pool).ellipse((feet[0] - 30 * grow, feet[1] - 5 * grow, feet[0] + 30 * grow, feet[1] + 4 * grow), fill=190)
    picture.paste(Image.new("RGB", picture.size, (0, 0, 0)), (0, 0), pool.filter(ImageFilter.GaussianBlur(3 * grow)))
    she, cut = kisla(cell, grow)
    picture.paste(she, (feet[0] - she.width // 2, feet[1] - she.height), cut)


def loop(left, top, right, bottom, bend, apart=2.0):
    """The way round a frame with round corners, from the middle of its left side upwards: points, `apart` apart."""
    points = []

    def line(x0, y0, x1, y1):
        length = math.hypot(x1 - x0, y1 - y0)
        for index in range(int(length / apart)):
            points.append((x0 + (x1 - x0) * index * apart / length, y0 + (y1 - y0) * index * apart / length))

    def arc(x, y, first, last):
        for index in range(int(bend * abs(last - first) / apart)):
            angle = first + (last - first) * index * apart / (bend * abs(last - first))
            points.append((x + bend * math.cos(angle), y + bend * math.sin(angle)))

    middle = (top + bottom) / 2
    line(left, middle, left, top + bend)
    arc(left + bend, top + bend, math.pi, 1.5 * math.pi)
    line(left + bend, top, right - bend, top)
    arc(right - bend, top + bend, 1.5 * math.pi, 2.0 * math.pi)
    line(right, top + bend, right, bottom - bend)
    arc(right - bend, bottom - bend, 0.0, 0.5 * math.pi)
    line(right - bend, bottom, left + bend, bottom)
    arc(left + bend, bottom - bend, 0.5 * math.pi, math.pi)
    line(left, bottom - bend, left, middle)
    return points


def hero():
    """The art the Store lays behind a trailer: a circuit that is alive, and Kisla glad of it.

    A battery, a resistor and an LED that is lit, wires in the colours of their voltage and
    the dots of the current going round, as the application draws them, but drawn here: the
    Store takes no picture of the screen for this, and no word and no mark. What matters is
    in the middle and clear of the lowest third, which the Store darkens.
    """
    left, top, right, bottom, bend, apart, more = 590, 190, 1330, 570, 36, 2.0, 2
    middle = (top + bottom) / 2
    way = loop(left, top, right, bottom, bend, apart)
    at_resistor = min(range(len(way)), key=lambda index: math.hypot(way[index][0] - (left + right) / 2, way[index][1] - top))
    at_led = min(range(len(way)), key=lambda index: math.hypot(way[index][0] - right, way[index][1] - middle))

    def gap(index):
        """Whether a part stands at this place of the way, where no wire is drawn."""
        return (
            index * apart < 22 or (len(way) - index) * apart < 22
            or abs(index - at_resistor) * apart < 112 or abs(index - at_led) * apart < 44
        )

    picture = night([(960, 380, 640, AMBER, 0.085), (right, middle, 270, LIT, 0.62), (right, middle, 80, (255, 190, 170), 0.50)])
    layer = Image.new("RGBA", (WIDE * more, HIGH * more), (0, 0, 0, 0))
    pen = ImageDraw.Draw(layer)

    def stroke(points, colour, width):
        pen.line([(x * more, y * more) for x, y in points], fill=colour + (255,), width=round(width * more), joint="curve")
        for x, y in (points[0], points[-1]):
            pen.ellipse(((x - width / 2) * more, (y - width / 2) * more, (x + width / 2) * more, (y + width / 2) * more), fill=colour + (255,))

    # Behind the circuit, faintly: tracks of a board that run in from the sides, a few parts, and a wave.
    order = np.random.default_rng(1905)
    for side in (0, 1):
        for row in range(13):
            down = 70 + row * 48 + float(order.uniform(-12, 12))
            if side == 1 and abs(down - middle) < 135:
                continue
            reach = float(order.uniform(130, 320))
            jog = float(order.choice([-34, 34]))
            ends = (reach, reach + abs(jog), reach + abs(jog) + float(order.uniform(30, 110)))
            track = [(0, down), (ends[0], down), (ends[1], down + jog), (ends[2], down + jog)]
            track = [(x if side == 0 else WIDE - x, y) for x, y in track]
            stroke(track, (40, 40, 46), 3)
            x, y = track[-1]
            pen.ellipse(((x - 7) * more, (y - 7) * more, (x + 7) * more, (y + 7) * more), outline=(96, 76, 34, 255), width=3 * more)
    dim = (66, 66, 74)
    stroke([(250, 270), (292, 270)], dim, 5), stroke([(292, 244), (292, 296)], dim, 5), stroke([(308, 244), (308, 296)], dim, 5), stroke([(308, 270), (350, 270)], dim, 5)
    stroke([(330, 450), (330, 480)], dim, 5), stroke([(304, 480), (356, 480)], dim, 5), stroke([(314, 491), (346, 491)], dim, 5), stroke([(323, 502), (337, 502)], dim, 5)
    pen.ellipse(((1626 - 36) * more, (270 - 36) * more, (1626 + 36) * more, (270 + 36) * more), outline=dim + (255,), width=5 * more)
    stroke([(1574, 270), (1612, 270)], dim, 5), stroke([(1612, 250), (1612, 290)], dim, 5)
    stroke([(1612, 261), (1640, 242), (1640, 216)], dim, 5), stroke([(1612, 279), (1640, 298), (1640, 324)], dim, 5)
    stroke([(1590, 444), (1590, 516), (1662, 480), (1590, 444)], dim, 5)
    wave = [(x, 652 + 30 * math.sin((x - 150) / 30.2) * math.sin(math.pi * (x - 150) / 1620) ** 2) for x in range(150, 1771, 4)]
    stroke(wave, (150, 106, 26), 4)

    run = []
    for index, point in enumerate(way + [way[0]]):
        colour = HOT if index < at_resistor else WARM if index < at_led else COOL
        if index >= len(way) or gap(index) or (run and run[0][1] != colour):
            if len(run) > 1:
                stroke([place for place, _ in run], run[0][1], 6)
            run = []
        if index < len(way) and not gap(index):
            run.append((point, colour))

    # The battery: the long plate is its plus, from which the current sets out upwards.
    stroke([(left - 46, middle - 14), (left + 46, middle - 14)], PART, 6)
    stroke([(left - 24, middle + 14), (left + 24, middle + 14)], PART, 12)
    stroke([(left, middle - 14), (left, middle - 22)], HOT, 6)
    stroke([(left, middle + 14), (left, middle + 22)], COOL, 6)
    # The resistor, as a zigzag.
    across = (left + right) / 2 - 112
    teeth = [(across, top)] + [(across + 19 + 37 * tooth, top + (-26 if tooth % 2 == 0 else 26)) for tooth in range(6)] + [(across + 224, top)]
    stroke(teeth, PART, 6)
    # The LED, lit: the current goes down through it.
    pen.polygon([((right - 40) * more, (middle - 32) * more), ((right + 40) * more, (middle - 32) * more), (right * more, (middle + 28) * more)], fill=LIT + (255,))
    stroke([(right - 40, middle + 32), (right + 40, middle + 32)], (255, 160, 150), 7)
    stroke([(right, middle - 32), (right, middle - 44)], WARM, 6)
    stroke([(right, middle + 32), (right, middle + 44)], COOL, 6)

    # The dots of the current, each with a little light round it.
    lights = Image.new("RGBA", layer.size, (0, 0, 0, 0))
    glow = ImageDraw.Draw(lights)
    for index in range(int(26 / apart), len(way), int(46 / apart)):
        if gap(index):
            continue
        x, y = way[index]
        glow.ellipse(((x - 15) * more, (y - 15) * more, (x + 15) * more, (y + 15) * more), fill=SPARK + (80,))
        pen.ellipse(((x - 6.5) * more, (y - 6.5) * more, (x + 6.5) * more, (y + 6.5) * more), fill=SPARK + (255,))
    picture = picture.convert("RGBA")
    picture.alpha_composite(lights.filter(ImageFilter.GaussianBlur(7 * more)).resize((WIDE, HIGH), Image.LANCZOS))
    picture.alpha_composite(layer.resize((WIDE, HIGH), Image.LANCZOS))
    picture = picture.convert("RGB")
    stand(picture, (10, 2), 3, (960, 536))
    return picture


def lockup(pen, left, middle, unit, name, size):
    """The mark with the name the Store has beside it. Where the name ends comes back."""
    draw_mark(pen, left, middle, unit, INK, AMBER)
    lettering = text_font("Bold", size)
    box = pen.textbbox((0, 0), name, font=lettering)
    pen.text((left + 11 * unit, middle - (box[1] + box[3]) / 2), name, font=lettering, fill=INK)
    return left + 11 * unit + box[2]


def card(view=None):
    """The picture the Store shows before the trailer plays: what Kislap is for, the screen, and Kisla."""
    name, lessons = listing()
    picture = night([(1500, 120, 620, AMBER, 0.16)])
    pen = ImageDraw.Draw(picture)
    lockup(pen, 120, 122, 12, name, 46)
    down = 246
    for line in (("See your",), ("circuit work",), ("before", " you"), ("build it.",)):
        across = 120
        for place, words in enumerate(line):
            gold = line[0] == "before" and place == 0
            pen.text((across, down), words, font=text_font("Bold", 104), fill=AMBER if gold else INK)
            across += pen.textlength(words, font=text_font("Bold", 104))
        down += 117
    pen.text((120, 776), "A free, live circuit lab", font=text_font("Medium", 46), fill=GREY)
    pen.text((120, 834), "for students of electronics.", font=text_font("Medium", 46), fill=GREY)
    for place, sign in enumerate(("spark", "cube", "heat", "scope", "chip", "book")):
        picture.paste(disc(sign, 60), (120 + place * 78, 924), disc(sign, 60))
    pen.text((120, 1012), f"{lessons} LESSONS WITH A VOICE  ·  FREE  ·  WINDOWS", font=mono_font(27), fill=AMBER)
    if view is not None:
        # The screen of the application, as a window that goes off the right edge.
        wide, high, left, top, bend = 1180, 664, 900, 232, 18
        window = view.convert("RGB").resize((wide, high), Image.LANCZOS)
        shape = Image.new("L", (wide, high), 0)
        ImageDraw.Draw(shape).rounded_rectangle((0, 0, wide - 1, high - 1), bend, fill=255)
        shade = Image.new("L", picture.size, 0)
        ImageDraw.Draw(shade).rounded_rectangle((left - 6, top + 22, left + wide + 6, top + high + 34), bend, fill=170)
        picture.paste(Image.new("RGB", picture.size, (0, 0, 0)), (0, 0), shade.filter(ImageFilter.GaussianBlur(30)))
        picture.paste(window, (left, top), shape)
        ImageDraw.Draw(picture).rounded_rectangle((left, top, left + wide - 1, top + high - 1), bend, outline=(70, 70, 78), width=2)
        stand(picture, (0, 0), 3, (902, 958))
    return picture


def end_card():
    """The card at the end of the trailer: the name the Store has, and where to get it."""
    name, lessons = listing()
    picture = night([(960, 430, 560, AMBER, 0.13)])
    pen = ImageDraw.Draw(picture)
    draw_mark(pen, 960 - 4.5 * 24, 330, 24, INK, AMBER)

    def centred(down, words, lettering, ink):
        pen.text((960 - pen.textlength(words, font=lettering) / 2, down), words, font=lettering, fill=ink)

    centred(420, name, text_font("Bold", 104), INK)
    centred(566, "A free, live circuit lab for students of electronics", text_font("Medium", 42), GREY)
    centred(700, "Free on the Microsoft Store", text_font("Bold", 50), AMBER)
    centred(820, f"{lessons} LESSONS WITH A VOICE  ·  FREE  ·  WINDOWS", mono_font(26), GREY)
    return picture


# The icons of the tags: lines in a square of 24, as the application draws its own.
ICONS = {
    "spark": [("line", [(13, 2), (4, 14), (11, 14), (10, 22), (20, 9), (13, 9), (13, 2)])],
    "cube": [
        ("line", [(12, 2), (21, 7), (21, 17), (12, 22), (3, 17), (3, 7), (12, 2)]),
        ("line", [(3, 7), (12, 12), (21, 7)]),
        ("line", [(12, 12), (12, 22)]),
    ],
    "heat": [
        ("line", [(10, 14.4), (10, 4.5), (10.6, 3.1), (12, 2.5), (13.4, 3.1), (14, 4.5), (14, 14.4)]),
        ("ring", (12, 18), 4),
        ("dot", (12, 18), 1.6),
        ("line", [(12, 9), (12, 16.5)]),
    ],
    "flame": [("line", [(12, 2), (14.5, 6.5), (17, 9.5), (18.5, 13), (18, 17), (15.5, 20.5), (12, 22), (8.5, 20.5), (6, 17),
                        (5.5, 13.5), (7.5, 10.5), (9, 12.5), (10, 9), (11, 5.5), (12, 2)])],
    "scope": [
        ("line", [(5, 4.5), (19, 4.5), (21, 6.5), (21, 17.5), (19, 19.5), (5, 19.5), (3, 17.5), (3, 6.5), (5, 4.5)]),
        ("line", [(6, 12), (7.5, 9.2), (9, 8.2), (10.5, 9.2), (12, 12), (13.5, 14.8), (15, 15.8), (16.5, 14.8), (18, 12)]),
    ],
    "chip": [
        ("line", [(7.5, 6), (16.5, 6), (18, 7.5), (18, 16.5), (16.5, 18), (7.5, 18), (6, 16.5), (6, 7.5), (7.5, 6)]),
        ("line", [(10, 10), (14, 10), (14, 14), (10, 14), (10, 10)]),
        ("line", [(9, 2.5), (9, 6)]), ("line", [(15, 2.5), (15, 6)]), ("line", [(9, 18), (9, 21.5)]), ("line", [(15, 18), (15, 21.5)]),
        ("line", [(2.5, 9), (6, 9)]), ("line", [(2.5, 15), (6, 15)]), ("line", [(18, 9), (21.5, 9)]), ("line", [(18, 15), (21.5, 15)]),
    ],
    "book": [
        ("line", [(12, 7), (12, 21)]),
        ("line", [(12, 7), (9.5, 4.5), (3, 4.5), (3, 18.5), (9.5, 18.5), (12, 21)]),
        ("line", [(12, 7), (14.5, 4.5), (21, 4.5), (21, 18.5), (14.5, 18.5), (12, 21)]),
    ],
    "heart": [("line", [(12, 20.5), (4.2, 12.8), (3.2, 9.5), (4.5, 6.5), (7.5, 5), (10.2, 6), (12, 8.2), (13.8, 6), (16.5, 5),
                        (19.5, 6.5), (20.8, 9.5), (19.8, 12.8), (12, 20.5)])],
    "about": [("ring", (12, 12), 9.5), ("line", [(12, 11), (12, 16.5)]), ("dot", (12, 7.6), 1.3)],
    "code": [("line", [(8, 7), (3, 12), (8, 17)]), ("line", [(16, 7), (21, 12), (16, 17)]), ("line", [(13.6, 5), (10.4, 19)])],
    "check": [("ring", (12, 12), 9.5), ("line", [(7.8, 12.4), (10.8, 15.4), (16.2, 9)])],
    "antenna": [
        ("line", [(12, 11), (8, 21)]), ("line", [(12, 11), (16, 21)]), ("line", [(9.6, 17), (14.4, 17)]),
        ("dot", (12, 9.6), 1.6),
        ("line", [(7.6, 5.6), (6.2, 9.6), (7.6, 13.6)]), ("line", [(16.4, 5.6), (17.8, 9.6), (16.4, 13.6)]),
        ("line", [(4.4, 3.4), (2.6, 9.6), (4.4, 15.8)]), ("line", [(19.6, 3.4), (21.4, 9.6), (19.6, 15.8)]),
    ],
    "waves": [
        ("dot", (12, 12), 2.0),
        ("line", [(15.6, 8.4), (17.1, 12), (15.6, 15.6)]), ("line", [(8.4, 8.4), (6.9, 12), (8.4, 15.6)]),
        ("line", [(18.6, 5.4), (21.3, 12), (18.6, 18.6)]), ("line", [(5.4, 5.4), (2.7, 12), (5.4, 18.6)]),
    ],
}
# What is laid over a step while it plays: an icon and a few words. {lessons} is the number of the listing.
TAGS = {
    1: ("spark", "A circuit that is alive"),
    3: ("cube", "The same circuit in 3D"),
    4: ("heat", "What a thermal camera sees"),
    5: ("flame", "Parts fail as real ones do"),
    7: ("scope", "An oscilloscope on any wire"),
    11: ("chip", "Boards run real programs"),
    22: ("book", "{lessons} lessons, spoken and drawn"),
    26: ("heart", "Free, with nothing to buy"),
}
# The steps that begin with a ring closing over the picture before: the trailer comes in
# where the ring is shut, and lets the voice begin a moment before the picture.
WIPES = (7, 11, 22, 26)
# The six frames of the split screen: the step, how far into it, the icon, the words, and
# the corner of the picture that is shown (it is 1575 wide and 886 high, clear of the words
# Kisla says, which are under it).
MORE = (
    (2, 3.4, "about", "Every part explains itself", (345, 0)),
    (12, 3.0, "code", "A program of your own", (0, 0)),
    (14, 0.8, "chip", "Chips, programmed as on a bench", (0, 0)),
    (16, 2.2, "check", "Practice the circuit checks", (300, 0)),
    (18, 0.6, "antenna", "A radio bench", (60, 0)),
    (20, 1.6, "waves", "Antennas in 3D", (345, 0)),
)
MORE_SECONDS = 5.4
# The split screen comes before this step.
MORE_BEFORE = 22
# The picture in the window of the card: the step, and how far into it.
CARD_AT = (1, 5.2)
# How long the last step is kept: until the ring has closed round the name.
GOODBYE = 9.3


def icon(name, size, ink):
    """An icon, so many dots across, in one colour."""
    more = 4
    scale = size * more / 24
    picture = Image.new("RGBA", (size * more, size * more), (0, 0, 0, 0))
    pen = ImageDraw.Draw(picture)
    width = max(1.0, 2.0 * scale)
    for shape in ICONS[name]:
        if shape[0] == "line":
            points = [(x * scale, y * scale) for x, y in shape[1]]
            pen.line(points, fill=ink + (255,), width=round(width), joint="curve")
            for x, y in points:
                pen.ellipse((x - width / 2, y - width / 2, x + width / 2, y + width / 2), fill=ink + (255,))
        else:
            (x, y), reach = shape[1], shape[2]
            box = ((x - reach) * scale, (y - reach) * scale, (x + reach) * scale, (y + reach) * scale)
            if shape[0] == "ring":
                pen.ellipse(box, outline=ink + (255,), width=round(width))
            else:
                pen.ellipse(box, fill=ink + (255,))
    return picture.resize((size, size), Image.LANCZOS)


def disc(name, size):
    """An icon in the dark of the application, on a round of amber."""
    picture = Image.new("RGBA", (size * 4, size * 4), (0, 0, 0, 0))
    ImageDraw.Draw(picture).ellipse((0, 0, size * 4 - 1, size * 4 - 1), fill=AMBER + (255,))
    picture = picture.resize((size, size), Image.LANCZOS)
    sign = icon(name, round(size * 0.62), NIGHT)
    picture.alpha_composite(sign, ((size - sign.width) // 2, (size - sign.height) // 2))
    return picture


def tag(name, words, high=76):
    """A tag: an icon on amber and a few words, on a pill of the night."""
    lettering = text_font("Bold", round(high * 0.45))
    long = ImageDraw.Draw(Image.new("L", (1, 1))).textlength(words, font=lettering)
    wide = round(high * 1.16 + long + high * 0.46)
    more = 2
    pill = Image.new("RGBA", (wide * more, high * more), (0, 0, 0, 0))
    ImageDraw.Draw(pill).rounded_rectangle((0, 0, wide * more - 1, high * more - 1), high * more // 2, fill=(20, 20, 24, 240), outline=(86, 86, 94, 255), width=2 * more)
    picture = pill.resize((wide, high), Image.LANCZOS)
    round_of = round(high * 0.74)
    edge = (high - round_of) // 2
    picture.alpha_composite(disc(name, round_of), (edge, edge))
    pen = ImageDraw.Draw(picture)
    box = pen.textbbox((0, 0), words, font=lettering)
    pen.text((edge + round_of + round(high * 0.24), (high - (box[1] + box[3])) / 2), words, font=lettering, fill=INK + (255,))
    return picture


def ease(share):
    """From 0 to 1, quick at first and gentle at the end."""
    return 1.0 - (1.0 - min(max(share, 0.0), 1.0)) ** 3


def lay(picture, over, left, top, share=1.0):
    """Lays a small picture, with what of it can be seen through, over a large one, which is changed."""
    left, top = round(left), round(top)
    piece = np.asarray(over, dtype=np.float32)
    first, upper = max(left, 0), max(top, 0)
    last, lower = min(left + piece.shape[1], picture.shape[1]), min(top + piece.shape[0], picture.shape[0])
    if last <= first or lower <= upper or share <= 0.0:
        return
    cut = piece[upper - top:lower - top, first - left:last - left]
    through = cut[..., 3:4] / 255.0 * share if cut.shape[2] == 4 else np.full(cut.shape[:2] + (1,), share, dtype=np.float32)
    under = picture[upper:lower, first:last].astype(np.float32)
    picture[upper:lower, first:last] = (under * (1.0 - through) + cut[..., :3] * through).astype(np.uint8)


def pictures_of(ffmpeg, film, first, count, size=(WIDE, HIGH), corner=None):
    """So many pictures of the film from the one numbered `first`, each as rows of red, green and blue.

    With a corner, it is the part of the picture that begins there, 1575 wide and 886 high.
    """
    seen = f"scale={size[0]}:{size[1]}:flags=lanczos"
    if corner:
        seen = f"crop=1575:886:{corner[0]}:{corner[1]}," + seen
    showing = subprocess.Popen(
        [str(ffmpeg), "-hide_banner", "-loglevel", "error", "-ss", f"{max(first - 0.5, 0.0) / FPS:.5f}", "-i", str(film),
         "-frames:v", str(count), "-vf", seen, "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
        stdout=subprocess.PIPE,
    )
    much = size[0] * size[1] * 3
    for _ in range(count):
        data = showing.stdout.read(much)
        if len(data) < much:
            break
        yield np.frombuffer(data, dtype=np.uint8).reshape(size[1], size[0], 3)
    showing.stdout.close()
    showing.wait()


def shut(ffmpeg, film, first):
    """How many pictures after a step begins the ring over it is shut: where the picture is darkest."""
    light = [float(picture.mean()) for picture in pictures_of(ffmpeg, film, first, 48, (96, 54))]
    return int(np.argmin(light))


def more_scenes(ffmpeg, film, cues):
    """The split screen: six things the trailer has no time for, each alive in a frame of its own."""
    count = round(MORE_SECONDS * FPS)
    wide, high, gap, left, top = 624, 351, 12, 12, 178
    ground = np.asarray(night([(960, 520, 700, AMBER, 0.09)]))
    head = Image.new("RGBA", (WIDE, 120), (0, 0, 0, 0))
    words, lettering = "And there is more on the bench", text_font("Bold", 62)
    ImageDraw.Draw(head).text((960 - ImageDraw.Draw(head).textlength(words, font=lettering) / 2, 22), words, font=lettering, fill=INK + (255,))
    shape = Image.new("L", (wide * 2, high * 2), 0)
    ImageDraw.Draw(shape).rounded_rectangle((0, 0, wide * 2 - 1, high * 2 - 1), 32, fill=255)
    shape = np.asarray(shape.resize((wide, high), Image.LANCZOS), dtype=np.float32)[..., None]
    rim = Image.new("RGBA", (wide * 2, high * 2), (0, 0, 0, 0))
    ImageDraw.Draw(rim).rounded_rectangle((1, 1, wide * 2 - 2, high * 2 - 2), 32, outline=(92, 92, 100, 255), width=4)
    rim = rim.resize((wide, high), Image.LANCZOS)
    shows, names = [], []
    for step, after, sign, said, corner in MORE:
        first = round((cues["steps"][step]["time"] + after) * FPS)
        shows.append(pictures_of(ffmpeg, film, first, count, (wide, high), corner))
        names.append(tag(sign, said, 50))
    for number in range(count):
        picture = ground.copy()
        lay(picture, head, 0, 14 - 16 * (1.0 - ease(number / 12)), ease(number / 12))
        for place, show in enumerate(shows):
            view = next(show, None)
            if view is None:
                continue
            came = ease((number - 3 - 4 * place) / 11)
            across, down = left + (place % 3) * (wide + gap), top + (place // 3) * (high + gap) + 26 * (1.0 - came)
            framed = np.concatenate([view.astype(np.float32), shape], axis=2)
            lay(picture, framed, across, down, came)
            lay(picture, rim, across, down, came)
            lay(picture, names[place], across + 14, down + high - 64, ease((number - 12 - 4 * place) / 10))
        yield picture


def ending(count):
    """The card at the end, coming in a thing at a time: the mark, the name, six of what there is, and where to get it."""
    name, lessons = listing()
    ground = np.asarray(night([(960, 430, 560, AMBER, 0.13)]))

    def written(words, lettering, ink, pad=8):
        long = ImageDraw.Draw(Image.new("L", (1, 1))).textbbox((0, 0), words, font=lettering)
        picture = Image.new("RGBA", (long[2] + 2 * pad, long[3] + 2 * pad), (0, 0, 0, 0))
        ImageDraw.Draw(picture).text((pad, pad), words, font=lettering, fill=ink + (255,))
        return picture

    mark = Image.new("RGBA", (9 * 26 + 8, 3 * 26), (0, 0, 0, 0))
    draw_mark(ImageDraw.Draw(mark), 4, 39, 26, INK, AMBER)
    title = written(name, text_font("Bold", 104), INK)
    under = written("A free, live circuit lab for students of electronics", text_font("Medium", 42), GREY)
    rounds = [
        (disc(sign, 104), written(said, mono_font(22), GREY))
        for sign, said in (("spark", "LIVE"), ("cube", "3D"), ("heat", "THERMAL"), ("scope", "SCOPE"), ("chip", "BOARDS"), ("book", f"{lessons} LESSONS"))
    ]
    lettering = text_font("Bold", 40)
    long = ImageDraw.Draw(Image.new("L", (1, 1))).textlength("Free on the Microsoft Store", font=lettering)
    button = Image.new("RGBA", (round(long) + 120, 92), (0, 0, 0, 0))
    ImageDraw.Draw(button).rounded_rectangle((0, 0, button.width - 1, 91), 46, fill=AMBER + (255,))
    box = ImageDraw.Draw(button).textbbox((0, 0), "Free on the Microsoft Store", font=lettering)
    ImageDraw.Draw(button).text((60, (92 - (box[1] + box[3])) / 2), "Free on the Microsoft Store", font=lettering, fill=NIGHT + (255,))

    def popped(picture, share):
        """A thing that grows into its place, a little past it and back."""
        size = 0.6 + 0.4 * ease(share) + 0.08 * math.sin(math.pi * min(max(share, 0.0), 1.0))
        return picture.resize((max(1, round(picture.width * size)), max(1, round(picture.height * size))), Image.LANCZOS)

    for number in range(count):
        seconds = number / FPS
        picture = ground.copy()
        grown = popped(mark, seconds / 0.42) if seconds < 0.42 else mark
        lay(picture, grown, 960 - grown.width / 2, 300 - grown.height / 2, ease(seconds / 0.3))
        lay(picture, title, 960 - title.width / 2, 396 + 26 * (1.0 - ease((seconds - 0.25) / 0.45)), ease((seconds - 0.25) / 0.45))
        lay(picture, under, 960 - under.width / 2, 560, ease((seconds - 0.55) / 0.45))
        for place, (sign, said) in enumerate(rounds):
            began = 0.95 + 0.13 * place
            if seconds < began:
                continue
            middle = 960 + (place - 2.5) * 196
            grown = popped(sign, (seconds - began) / 0.32) if seconds < began + 0.32 else sign
            lay(picture, grown, middle - grown.width / 2, 706 - grown.height / 2, ease((seconds - began) / 0.2))
            lay(picture, said, middle - said.width / 2, 770, ease((seconds - began - 0.1) / 0.3))
        if seconds >= 2.0:
            grown = popped(button, (seconds - 2.0) / 0.36) if seconds < 2.36 else button
            lay(picture, grown, 960 - grown.width / 2, 904 - grown.height / 2, ease((seconds - 2.0) / 0.25))
        left = count - 1 - number
        if left < 12:
            picture = (picture.astype(np.float32) * (left / 12.0)).astype(np.uint8)
        yield picture


def plan(ffmpeg, folder, cues):
    """The pieces of the trailer in their order, and how many pictures it has in all.

    A piece of the film is its pictures from `first` to before `last`, and its sound from
    `sound`: where a step begins under a ring, the voice begins that much before the picture
    and is heard over the end of the piece before, which is therefore kept a little longer.
    """
    film, steps = folder / "picture.mp4", cues["steps"]
    groups = []
    for step in STEPS:
        if groups and groups[-1][-1] == step - 1:
            groups[-1].append(step)
        else:
            groups.append([step])
    begins = round(steps[0]["time"] * FPS)
    pieces = [{"kind": "film", "first": begins - round(OPENING * FPS), "sound": begins - round(OPENING * FPS), "last": begins, "lead": 0}]
    for group in groups:
        if group[0] == MORE_BEFORE:
            pieces.append({"kind": "more", "count": round(MORE_SECONDS * FPS), "lead": 0})
        cue, after = round(steps[group[0]]["time"] * FPS), group[-1] + 1
        lead = shut(ffmpeg, film, cue) if group[0] in WIPES else 0
        pieces.append({
            "kind": "film", "first": cue + lead, "sound": cue, "lead": lead,
            "words": steps[group[-1]]["time"] + steps[group[-1]]["seconds"],
            "room": steps[after]["time"] if after < len(steps) else steps[group[-1]]["time"] + GOODBYE,
        })
    pieces.append({"kind": "end", "count": round(END * FPS), "lead": 0})
    at = 0
    for index, piece in enumerate(pieces):
        if "words" in piece:
            follows = pieces[index + 1]
            tail = max(TAIL, (follows["lead"] + BLEND) / FPS + 0.17) if follows["kind"] == "film" else TAIL
            piece["last"] = round((piece["room"] if follows["kind"] == "end" else min(piece["room"], piece["words"] + tail)) * FPS)
        if piece["kind"] == "film":
            piece["count"] = piece["last"] - piece["first"]
        piece["at"] = at
        at += piece["count"] - (BLEND if index + 1 < len(pieces) else 0)
    return pieces, at


def shown(ffmpeg, film, cues, piece, tags):
    """The pictures of a piece, one after another, with the tag that lies over each."""
    if piece["kind"] == "more":
        yield from more_scenes(ffmpeg, film, cues)
        return
    if piece["kind"] == "end":
        yield from ending(piece["count"])
        return
    for number, picture in enumerate(pictures_of(ffmpeg, film, piece["first"], piece["count"])):
        at = piece["first"] + number
        for first, last, label in tags:
            if first <= at < last:
                picture = picture.copy()
                lay(picture, label, 56, 968 + 18 * (1.0 - ease((at - first) / 9)), ease((at - first) / 9) * ease((last - at) / 9))
        yield picture


def trailer(ffmpeg, folder):
    """Puts the trailer together: the sound first, then the pictures, which go straight to ffmpeg."""
    from make_showcase import music

    cues = json.loads((folder / "cues.json").read_text(encoding="utf-8"))
    film, steps = folder / "picture.mp4", cues["steps"]
    lessons = listing()[1]
    pieces, length = plan(ffmpeg, folder, cues)
    tags = [
        (round(steps[step]["time"] * FPS) + 48, round((steps[step]["time"] + steps[step]["seconds"]) * FPS) - 4, tag(sign, said.format(lessons=lessons)))
        for step, (sign, said) in TAGS.items()
    ]

    with wave.open(str(folder / "sound.wav"), "rb") as clip:
        rate = clip.getframerate()
        sound = np.frombuffer(clip.readframes(clip.getnframes()), dtype=np.int16).astype(np.float32) / 32768.0
        if clip.getnchannels() > 1:
            sound = sound.reshape(-1, clip.getnchannels()).mean(axis=1)
    per = rate // FPS
    heard = np.zeros(length * per, dtype=np.float32)
    edge = int(0.012 * rate)
    for piece in pieces:
        if piece["kind"] != "film":
            continue
        part = sound[piece["sound"] * per:piece["last"] * per].copy()
        part[:edge] *= np.linspace(0.0, 1.0, edge, dtype=np.float32)
        part[-edge:] *= np.linspace(1.0, 0.0, edge, dtype=np.float32)
        begins = (piece["at"] - (piece["first"] - piece["sound"])) * per
        part = part[:len(heard) - begins]
        heard[begins:begins + len(part)] += part
    both = np.clip(heard + music(heard, rate, 0.4), -1.0, 1.0)
    mixed = folder / "trailer-sound.wav"
    with wave.open(str(mixed), "wb") as clip:
        clip.setnchannels(1)
        clip.setsampwidth(2)
        clip.setframerate(rate)
        clip.writeframes((both * 32767.0).astype(np.int16).tobytes())

    TRAILER.parent.mkdir(parents=True, exist_ok=True)
    packing = subprocess.Popen(
        [str(ffmpeg), "-hide_banner", "-loglevel", "error", "-y",
         "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{WIDE}x{HIGH}", "-r", str(FPS), "-i", "-", "-i", str(mixed),
         # The colours as a screen of today reads them, and said to be so.
         "-vf", "scale=out_color_matrix=bt709:out_range=tv",
         "-c:v", "libx264", "-profile:v", "high", "-preset", "slow", "-crf", "15", "-pix_fmt", "yuv420p",
         "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709",
         # The sound at the loudness films are played at, as two channels.
         "-af", "loudnorm=I=-16:TP=-1.5:LRA=11", "-c:a", "aac", "-b:a", "384k", "-ar", "48000", "-ac", "2",
         "-movflags", "+faststart", "-shortest", str(TRAILER)],
        stdin=subprocess.PIPE,
    )
    kept, written = [], 0
    for index, piece in enumerate(pieces):
        fresh, seen = [], 0
        for number, picture in enumerate(shown(ffmpeg, film, cues, piece, tags)):
            seen += 1
            if number < len(kept):
                # The piece before gives way to this one, a picture at a time.
                share = (number + 1) / (BLEND + 1)
                picture = (kept[number].astype(np.float32) * (1.0 - share) + picture.astype(np.float32) * share).astype(np.uint8)
            if index + 1 < len(pieces) and number >= piece["count"] - BLEND:
                fresh.append(picture)
            else:
                packing.stdin.write(picture.tobytes())
                written += 1
        if seen != piece["count"]:
            raise SystemExit(f"a piece of the trailer has {seen} pictures and was to have {piece['count']}: is the film whole?")
        kept = fresh
        print(f"   piece {index + 1} of {len(pieces)}: {piece['kind']}, {piece['count'] / FPS:.1f} s", flush=True)
    packing.stdin.close()
    if packing.wait() != 0:
        raise SystemExit("ffmpeg did not pack the trailer")
    return written


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--film", type=Path, default=FILM, help="where the application left the film of the lesson showcase")
    parser.add_argument("--ffmpeg", help="ffmpeg, where it is not the one imageio-ffmpeg brings along")
    parser.add_argument("--pictures", action="store_true", help="only the two pictures")
    asked = parser.parse_args()
    ffmpeg = asked.ffmpeg
    if not ffmpeg:
        import imageio_ffmpeg

        ffmpeg = imageio_ffmpeg.get_ffmpeg_exe()
    for needed in ("picture.mp4", "sound.wav", "cues.json"):
        if not (asked.film / needed).exists():
            raise SystemExit(f"{asked.film / needed} is not there: the head of this file says how the application films it")
    cues = json.loads((asked.film / "cues.json").read_text(encoding="utf-8"))
    PICTURES.mkdir(parents=True, exist_ok=True)
    hero().save(HERO, optimize=True)
    moment = round((cues["steps"][CARD_AT[0]]["time"] + CARD_AT[1]) * FPS)
    card(Image.fromarray(next(pictures_of(ffmpeg, asked.film / "picture.mp4", moment, 1)))).save(CARD, optimize=True)
    print(HERO)
    print(CARD)
    if not asked.pictures:
        count = trailer(ffmpeg, asked.film)
        print(f"{TRAILER}: {count / FPS:.1f} s, {TRAILER.stat().st_size / 1e6:.0f} MB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
