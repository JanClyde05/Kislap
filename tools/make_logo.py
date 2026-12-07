"""Draws the Kislap mark, the application icon and the logo sheet.

    python tools/make_logo.py

It needs Pillow and nothing else. Everything it writes goes into assets/logo, except the
sheet that shows the logo, which goes into docs/pictures. The application draws the same
mark itself (crates/kislap-app/src/icons.rs); this script exists for the files that have to
be files: the icon of the executable and the pictures for documents and slides.

The mark is a dash, a dot and a dash:

    the letter K in Morse code,
    two contacts with a spark between them, which is what "kislap" means,
    a wire with a junction on it.

A dash is three dots long and the gaps are one, as Morse has them. The icon is the same
mark made heavier and a little shorter, so that it still reads at sixteen pixels.
"""

from __future__ import annotations

import struct
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
FONTS = ROOT / "assets" / "fonts"
LOGO = ROOT / "assets" / "logo"
PICTURES = ROOT / "docs" / "pictures"

# The creator of Kislap is named in every file this writes.
CREATOR = "Jan Clyde Talosig"
CREDIT = f"Kislap, a live circuit lab created by {CREATOR} for the students of JIECEP - CSU."

INK = (250, 250, 250)
NIGHT = (9, 9, 11)
PANEL = (24, 24, 27)
AMBER = (255, 178, 36)
GREY = (161, 161, 170)
FAINT = (82, 82, 91)
PAPER = (250, 250, 250)

SUPER = 4


def hex_color(color: tuple[int, int, int]) -> str:
    return "#{:02X}{:02X}{:02X}".format(*color)


# --- The mark -----------------------------------------------------------------------------


def mark_shapes(left: float, middle: float, unit: float):
    """The two dashes as (x0, y0, x1, y1) and the dot as (cx, cy, r), for a mark nine units
    wide whose left end is at `left` and whose centre line is at `middle`."""
    dashes = [
        (left + start * unit, middle - 0.5 * unit, left + (start + 3) * unit, middle + 0.5 * unit)
        for start in (0, 6)
    ]
    # A circle looks smaller than a bar of the same height, so the dot is drawn a little larger.
    dot = (left + 4.5 * unit, middle, 0.56 * unit)
    return dashes, dot


def draw_mark(draw: ImageDraw.ImageDraw, left: float, middle: float, unit: float, ink, dot_color):
    dashes, (cx, cy, radius) = mark_shapes(left, middle, unit)
    for x0, y0, x1, y1 in dashes:
        draw.rounded_rectangle((x0, y0, x1, y1), radius=0.5 * unit, fill=ink)
    draw.ellipse((cx - radius, cy - radius, cx + radius, cy + radius), fill=dot_color)


def mark_svg(ink: tuple[int, int, int]) -> str:
    unit = 20.0
    dashes, (cx, cy, radius) = mark_shapes(0.0, 12.0, unit)
    bars = "\n".join(
        f'  <rect x="{x0:g}" y="{y0:g}" width="{x1 - x0:g}" height="{y1 - y0:g}" rx="{0.5 * unit:g}" fill="{hex_color(ink)}"/>'
        for x0, y0, x1, y1 in dashes
    )
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 180 24" role="img" aria-label="Kislap">\n'
        "  <title>Kislap</title>\n"
        f"  <desc>{CREDIT}</desc>\n"
        f"{bars}\n"
        f'  <circle cx="{cx:g}" cy="{cy:g}" r="{radius:g}" fill="{hex_color(AMBER)}"/>\n'
        "</svg>\n"
    )


# --- The icon -----------------------------------------------------------------------------


def icon_geometry(size: int) -> dict[str, float]:
    """Thickness, dash length, gap and margin of the mark inside an icon of `size` pixels.

    At the sizes Windows shows most, the numbers are whole pixels, so that the bars have
    sharp edges."""
    snapped = {
        16: (2, 4, 1),
        20: (2, 5, 2),
        24: (3, 6, 2),
        32: (4, 8, 3),
        40: (4, 10, 4),
        48: (6, 12, 4),
    }
    if size in snapped:
        thick, dash, gap = snapped[size]
    else:
        thick = size * 28 / 256
        dash = 2.25 * thick
        gap = 0.75 * thick
    width = 2 * dash + 2 * gap + thick
    return {"thick": thick, "dash": dash, "gap": gap, "left": (size - width) / 2}


def draw_icon(size: int) -> Image.Image:
    geometry = icon_geometry(size)
    scale = SUPER if size < 128 else 2
    big = size * scale
    image = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    draw.rounded_rectangle((0, 0, big - 1, big - 1), radius=0.22 * big, fill=NIGHT + (255,))
    thick = geometry["thick"] * scale
    dash = geometry["dash"] * scale
    gap = geometry["gap"] * scale
    left = geometry["left"] * scale
    middle = big / 2
    for start in (left, left + dash + gap + thick + gap):
        draw.rounded_rectangle(
            (start, middle - thick / 2, start + dash - 1, middle + thick / 2 - 1),
            radius=thick / 2,
            fill=INK + (255,),
        )
    center = left + dash + gap + thick / 2
    # The dot keeps to its pixels at the small sizes, and is a touch larger where there is room.
    radius = thick / 2 * (1.12 if size >= 64 else 1.0)
    draw.ellipse(
        (center - radius, middle - radius, center + radius - 1, middle + radius - 1),
        fill=AMBER + (255,),
    )
    return image.resize((size, size), Image.LANCZOS)


def icon_svg() -> str:
    size = 256
    geometry = icon_geometry(size)
    thick, dash, gap, left = (geometry[key] for key in ("thick", "dash", "gap", "left"))
    middle = size / 2
    second = left + dash + gap + thick + gap
    center = left + dash + gap + thick / 2
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}" role="img" aria-label="Kislap">\n'
        "  <title>Kislap</title>\n"
        f"  <desc>{CREDIT}</desc>\n"
        f'  <rect width="{size}" height="{size}" rx="{0.22 * size:g}" fill="{hex_color(NIGHT)}"/>\n'
        f'  <rect x="{left:g}" y="{middle - thick / 2:g}" width="{dash:g}" height="{thick:g}" rx="{thick / 2:g}" fill="{hex_color(INK)}"/>\n'
        f'  <rect x="{second:g}" y="{middle - thick / 2:g}" width="{dash:g}" height="{thick:g}" rx="{thick / 2:g}" fill="{hex_color(INK)}"/>\n'
        f'  <circle cx="{center:g}" cy="{middle:g}" r="{thick / 2 * 1.12:g}" fill="{hex_color(AMBER)}"/>\n'
        "</svg>\n"
    )


# --- The word, as outlines ----------------------------------------------------------------
#
# A logo file must not depend on a font being installed, so the letters are written into the
# SVG as shapes. This reads them straight out of the TrueType file.


def font_tables(data: bytes) -> dict[str, int]:
    count = struct.unpack(">H", data[4:6])[0]
    return {
        data[12 + index * 16 : 16 + index * 16].decode("latin-1"): struct.unpack(
            ">I", data[20 + index * 16 : 24 + index * 16]
        )[0]
        for index in range(count)
    }


def glyph_of(data: bytes, tables: dict[str, int], character: str) -> int:
    """The glyph of a character, from the font's format 4 Unicode table."""
    cmap = tables["cmap"]
    count = struct.unpack(">H", data[cmap + 2 : cmap + 4])[0]
    for index in range(count):
        platform, encoding, offset = struct.unpack(">HHI", data[cmap + 4 + index * 8 : cmap + 12 + index * 8])
        start = cmap + offset
        if (platform, encoding) not in ((3, 1), (0, 3)) or struct.unpack(">H", data[start : start + 2])[0] != 4:
            continue
        segments = struct.unpack(">H", data[start + 6 : start + 8])[0] // 2
        ends = struct.unpack(f">{segments}H", data[start + 14 : start + 14 + 2 * segments])
        base = start + 16 + 2 * segments
        starts = struct.unpack(f">{segments}H", data[base : base + 2 * segments])
        deltas = struct.unpack(f">{segments}h", data[base + 2 * segments : base + 4 * segments])
        ranges_at = base + 4 * segments
        ranges = struct.unpack(f">{segments}H", data[ranges_at : ranges_at + 2 * segments])
        code = ord(character)
        for segment in range(segments):
            if starts[segment] <= code <= ends[segment]:
                if ranges[segment] == 0:
                    return (code + deltas[segment]) & 0xFFFF
                where = ranges_at + 2 * segment + ranges[segment] + 2 * (code - starts[segment])
                glyph = struct.unpack(">H", data[where : where + 2])[0]
                return (glyph + deltas[segment]) & 0xFFFF if glyph else 0
    raise ValueError(f"the font has no Unicode table that holds {character!r}")


def glyph_contours(data: bytes, tables: dict[str, int], glyph: int, depth: int = 0):
    """The contours of a glyph, each a list of (x, y, on the curve)."""
    head = tables["head"]
    long_offsets = struct.unpack(">h", data[head + 50 : head + 52])[0] == 1
    loca = tables["loca"]
    if long_offsets:
        start, end = struct.unpack(">II", data[loca + 4 * glyph : loca + 4 * glyph + 8])
    else:
        start, end = (2 * value for value in struct.unpack(">HH", data[loca + 2 * glyph : loca + 2 * glyph + 4]))
    if start == end:
        return []
    at = tables["glyf"] + start
    contour_count = struct.unpack(">h", data[at : at + 2])[0]
    at += 10
    if contour_count >= 0:
        ends = struct.unpack(f">{contour_count}H", data[at : at + 2 * contour_count])
        at += 2 * contour_count
        at += 2 + struct.unpack(">H", data[at : at + 2])[0]
        flags: list[int] = []
        while len(flags) < ends[-1] + 1:
            flag = data[at]
            at += 1
            flags.append(flag)
            if flag & 8:
                flags.extend([flag] * data[at])
                at += 1

        def coordinates(short_bit: int, same_bit: int) -> list[int]:
            nonlocal at
            values = []
            value = 0
            for flag in flags:
                if flag & short_bit:
                    value += data[at] if flag & same_bit else -data[at]
                    at += 1
                elif not flag & same_bit:
                    value += struct.unpack(">h", data[at : at + 2])[0]
                    at += 2
                values.append(value)
            return values

        xs = coordinates(2, 16)
        ys = coordinates(4, 32)
        contours = []
        first = 0
        for end in ends:
            contours.append([(xs[i], ys[i], bool(flags[i] & 1)) for i in range(first, end + 1)])
            first = end + 1
        return contours

    # A glyph made of other glyphs, each moved into place.
    if depth > 4:
        raise ValueError("glyphs nested too deeply")
    contours = []
    while True:
        flags, component = struct.unpack(">HH", data[at : at + 4])
        at += 4
        if flags & 1:
            dx, dy = struct.unpack(">hh", data[at : at + 4])
            at += 4
        else:
            dx, dy = struct.unpack(">bb", data[at : at + 2])
            at += 2
        if flags & (8 | 0x40 | 0x80) or not flags & 2:
            raise ValueError("scaled or point-matched components are not handled")
        for contour in glyph_contours(data, tables, component, depth + 1):
            contours.append([(x + dx, y + dy, on) for x, y, on in contour])
        if not flags & 0x20:
            return contours


def contour_points(contour):
    """A contour as on-curve points and control points in turn, starting on the curve, with
    the points that TrueType leaves implied put in."""
    points = list(contour)
    if not any(on for _, _, on in points):
        (x0, y0, _), (x1, y1, _) = points[0], points[1]
        points.insert(0, ((x0 + x1) / 2, (y0 + y1) / 2, True))
    while not points[0][2]:
        points.append(points.pop(0))
    filled = []
    for index, (x, y, on) in enumerate(points):
        filled.append((x, y, on))
        nx, ny, next_on = points[(index + 1) % len(points)]
        if not on and not next_on:
            filled.append(((x + nx) / 2, (y + ny) / 2, True))
    return filled


def word_outline(font: Path, word: str, size: float, origin: tuple[float, float]):
    """SVG path data of a word set at `size` with its baseline starting at `origin`, the same
    outlines as polygons for drawing, and the width of the word."""
    data = font.read_bytes()
    tables = font_tables(data)
    units = struct.unpack(">H", data[tables["head"] + 18 : tables["head"] + 20])[0]
    own_widths = struct.unpack(">H", data[tables["hhea"] + 34 : tables["hhea"] + 36])[0]
    scale = size / units
    pen = 0.0
    path = []
    polygons = []
    for character in word:
        glyph = glyph_of(data, tables, character)
        at = tables["hmtx"] + min(glyph, own_widths - 1) * 4
        advance = struct.unpack(">H", data[at : at + 2])[0]

        def place(x: float, y: float, pen: float = pen) -> tuple[float, float]:
            return origin[0] + (pen + x) * scale, origin[1] - y * scale

        for contour in glyph_contours(data, tables, glyph):
            points = contour_points(contour)
            x, y = place(points[0][0], points[0][1])
            path.append(f"M{x:.2f} {y:.2f}")
            polygon = [(x, y)]
            index = 1
            while index <= len(points):
                px, py, on = points[index % len(points)]
                if on:
                    x, y = place(px, py)
                    path.append(f"L{x:.2f} {y:.2f}")
                    polygon.append((x, y))
                    index += 1
                else:
                    ex, ey, _ = points[(index + 1) % len(points)]
                    (cx, cy), (x1, y1) = place(px, py), place(ex, ey)
                    path.append(f"Q{cx:.2f} {cy:.2f} {x1:.2f} {y1:.2f}")
                    x0, y0 = polygon[-1]
                    for step in range(1, 9):
                        t = step / 8
                        polygon.append(
                            (
                                (1 - t) ** 2 * x0 + 2 * t * (1 - t) * cx + t * t * x1,
                                (1 - t) ** 2 * y0 + 2 * t * (1 - t) * cy + t * t * y1,
                            )
                        )
                    index += 2
            path.append("Z")
            polygons.append(polygon)
        pen += advance
    return "".join(path), polygons, pen * scale


def logo_svg(ink: tuple[int, int, int]) -> str:
    """The mark and the word side by side."""
    size = 100.0
    cap = 0.745 * size  # the height of the capital K in this face
    unit = 0.2 * cap
    base = 92.0
    word_left = 9 * unit + 0.5 * cap
    path, _, width = word_outline(FONTS / "PlusJakartaSans-Bold.ttf", "Kislap", size, (word_left, base))
    dashes, (cx, cy, radius) = mark_shapes(0.0, base - 0.5 * cap, unit)
    bars = "\n".join(
        f'  <rect x="{x0:.2f}" y="{y0:.2f}" width="{x1 - x0:.2f}" height="{y1 - y0:.2f}" rx="{0.5 * unit:.2f}" fill="{hex_color(ink)}"/>'
        for x0, y0, x1, y1 in dashes
    )
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {word_left + width + 4:.0f} 120" role="img" aria-label="Kislap">\n'
        "  <title>Kislap</title>\n"
        f"  <desc>{CREDIT}</desc>\n"
        f"{bars}\n"
        f'  <circle cx="{cx:.2f}" cy="{cy:.2f}" r="{radius:.2f}" fill="{hex_color(AMBER)}"/>\n'
        f'  <path d="{path}" fill="{hex_color(ink)}"/>\n'
        "</svg>\n"
    )


# --- The sheet ----------------------------------------------------------------------------


def text_font(weight: str, size: float) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(str(FONTS / f"PlusJakartaSans-{weight}.ttf"), round(size))


def mono_font(size: float) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(str(FONTS / "JetBrainsMono-Medium.ttf"), round(size))


def draw_word(image: Image.Image, word: str, size: float, origin: tuple[float, float], ink) -> float:
    """Draws a word from its outlines, so that the sheet shows exactly what the SVG holds.
    Returns the width of the word."""
    _, polygons, width = word_outline(FONTS / "PlusJakartaSans-Bold.ttf", word, size, origin)
    # A point is inside a letter when it is inside an odd number of its contours.
    mask = Image.new("1", image.size, 0)
    for polygon in polygons:
        layer = Image.new("1", image.size, 0)
        ImageDraw.Draw(layer).polygon(polygon, fill=1)
        mask = ImageChops.logical_xor(mask, layer)
    image.paste(Image.new("RGB", image.size, ink), (0, 0), mask.convert("L"))
    return width


def lockup(image: Image.Image, left: float, base: float, size: float, ink) -> float:
    """The mark and the word. Returns where it ends."""
    cap = 0.745 * size
    unit = 0.2 * cap
    draw_mark(ImageDraw.Draw(image), left, base - 0.5 * cap, unit, ink, AMBER)
    word_left = left + 9 * unit + 0.5 * cap
    return word_left + draw_word(image, "Kislap", size, (word_left, base), ink)


def sheet() -> Image.Image:
    scale = 2
    width, height = 1600 * scale, 900 * scale
    image = Image.new("RGB", (width, height), NIGHT)
    draw = ImageDraw.Draw(image)

    def s(value: float) -> float:
        return value * scale

    # The logo, large.
    lockup(image, s(96), s(250), s(150), INK)
    draw.text(
        (s(96), s(296)),
        "A live circuit lab.  Kislap is Filipino for a spark.",
        font=text_font("Medium", s(25)),
        fill=GREY,
    )

    # What the mark is, three ways.
    top = s(420)
    column = s(470)
    readings = [
        ("K, in Morse code", "a dash, a dot, a dash"),
        ("A spark between two contacts", "the gap is where it jumps"),
        ("A junction on a wire", "where a circuit branches"),
    ]
    for index, (title, words) in enumerate(readings):
        left = s(96) + index * column
        unit = s(15)
        middle = top + s(48)
        if index == 0:
            draw_mark(draw, left, middle, unit, INK, AMBER)
            for at, word in ((1.5, "dah"), (4.5, "dit"), (7.5, "dah")):
                draw.text(
                    (left + at * unit, middle + s(34)),
                    word,
                    font=mono_font(s(14)),
                    fill=GREY,
                    anchor="mm",
                )
        elif index == 1:
            draw_mark(draw, left, middle, unit, INK, AMBER)
            # The spark: short rays around the dot.
            cx = left + 4.5 * unit
            for dx, dy in ((0, -1), (0, 1), (0.72, -0.72), (-0.72, -0.72), (0.72, 0.72), (-0.72, 0.72)):
                draw.line(
                    (cx + dx * s(15), middle + dy * s(15), cx + dx * s(25), middle + dy * s(25)),
                    fill=AMBER,
                    width=round(s(3)),
                )
        else:
            draw_mark(draw, left, middle, unit, INK, AMBER)
            # The wire runs on through the gaps, and a branch leaves the junction.
            for start in (3, 5):
                draw.line(
                    (left + start * unit - s(2), middle, left + (start + 1) * unit + s(2), middle),
                    fill=INK,
                    width=round(s(4)),
                )
            cx = left + 4.5 * unit
            draw.line((cx, middle, cx, middle + s(46)), fill=INK, width=round(s(4)))
            radius = 0.56 * unit
            draw.ellipse((cx - radius, middle - radius, cx + radius, middle + radius), fill=AMBER)
        draw.text((left, top + s(112)), title, font=text_font("SemiBold", s(22)), fill=INK)
        draw.text((left, top + s(144)), words, font=text_font("Regular", s(19)), fill=GREY)

    # The icon at the sizes it is seen at.
    row = s(690)
    left = s(96)
    for size in (128, 64, 48, 32, 24, 16):
        icon = draw_icon(size)
        shown = icon.resize((size * scale, size * scale), Image.NEAREST if size <= 48 else Image.LANCZOS)
        # A lighter tile behind, as a taskbar or a folder would be.
        tile = (left - s(10), row + s(128) - size * scale - s(10), left + size * scale + s(10), row + s(128) + s(10))
        draw.rounded_rectangle(tile, radius=s(12), fill=PANEL)
        image.paste(shown, (round(left), round(row + s(128) - size * scale)), shown)
        draw.text(
            (left + size * scale / 2, row + s(160)),
            f"{size}",
            font=mono_font(s(15)),
            fill=FAINT,
            anchor="mm",
        )
        left += size * scale + s(44)

    # On paper.
    card = (s(1010), s(96), s(1504), s(330))
    draw.rounded_rectangle(card, radius=s(20), fill=PAPER)
    lockup(image, s(1066), s(238), s(86), NIGHT)

    # The colours and the type.
    left = s(1010)
    top = s(690)
    for color, name in ((NIGHT, "09090B"), (INK, "FAFAFA"), (AMBER, "FFB224")):
        draw.rounded_rectangle((left, top, left + s(96), top + s(64)), radius=s(12), fill=color, outline=PANEL, width=round(s(2)))
        draw.text((left, top + s(78)), name, font=mono_font(s(15)), fill=GREY)
        left += s(116)
    draw.text((s(1010), top - s(54)), "Plus Jakarta Sans  ·  JetBrains Mono", font=text_font("Medium", s(19)), fill=GREY)

    # Who made it.
    draw.text((s(1010), s(826)), "Created by", font=text_font("Regular", s(17)), fill=GREY)
    draw.text((s(1104), s(825)), CREATOR, font=text_font("SemiBold", s(18)), fill=INK)
    draw.text(
        (s(1010), s(852)),
        "for the students of JIECEP - CSU, 2026",
        font=text_font("Regular", s(17)),
        fill=GREY,
    )

    return image.resize((width // scale, height // scale), Image.LANCZOS)


def main() -> None:
    LOGO.mkdir(parents=True, exist_ok=True)
    PICTURES.mkdir(parents=True, exist_ok=True)
    (LOGO / "kislap-mark.svg").write_text(mark_svg(INK), encoding="utf-8")
    (LOGO / "kislap-mark-dark.svg").write_text(mark_svg(NIGHT), encoding="utf-8")
    (LOGO / "kislap-logo.svg").write_text(logo_svg(INK), encoding="utf-8")
    (LOGO / "kislap-logo-dark.svg").write_text(logo_svg(NIGHT), encoding="utf-8")
    (LOGO / "kislap-icon.svg").write_text(icon_svg(), encoding="utf-8")

    sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
    icons = {size: draw_icon(size) for size in sizes}
    icons[256].save(LOGO / "kislap-icon.png")
    icons[256].save(
        LOGO / "kislap.ico",
        format="ICO",
        sizes=[(size, size) for size in sizes],
        append_images=[icons[size] for size in sizes if size != 256],
    )
    sheet().save(PICTURES / "logo.png")
    for path in sorted(LOGO.iterdir()):
        print(path)
    print(PICTURES / "logo.png")


if __name__ == "__main__":
    main()
