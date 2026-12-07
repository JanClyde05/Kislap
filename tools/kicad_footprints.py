"""What the parts of Kislap are on a board, as KiCad has them.

Kislap's parts are to be laid out on a printed circuit board as the real ones are: the same
pads in the same places, the same holes, the same room around them. KiCad's libraries have
that for almost every part there is, measured and checked by many people, so they are the
yardstick. This reads the footprints of KiCad that the parts of Kislap stand on (the list is
below, part by part) and writes down what each is: its pads, their pitch, the holes, and the
room it takes.

    python tools/kicad_footprints.py                 writes docs/FOOTPRINTS.md
    python tools/kicad_footprints.py --json FILE     the same as data, for a program

It needs KiCad on the computer (https://www.kicad.org): it reads the folder
share/kicad/footprints of the newest one it finds, or the one named with --kicad.

KiCad's libraries are under CC BY-SA 4.0 with an exception for the designs made with them
(https://www.kicad.org/libraries/license/). A board laid out with these footprints is its
maker's own. The library data itself, also when it is rewritten in another form, stays
under that licence and keeps its credit: what this writes says so at its head.
"""

import argparse
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Each part of Kislap, and the footprint of KiCad it stands on: library, then name.
PARTS = [
    ("Resistor, 1/4 W, with leads", "Resistor_THT", "R_Axial_DIN0207_L6.3mm_D2.5mm_P10.16mm_Horizontal"),
    ("Resistor, 1/2 W", "Resistor_THT", "R_Axial_DIN0309_L9.0mm_D3.2mm_P12.70mm_Horizontal"),
    ("Resistor, 1 W", "Resistor_THT", "R_Axial_DIN0411_L9.9mm_D3.6mm_P15.24mm_Horizontal"),
    ("Resistor, 2 W", "Resistor_THT", "R_Axial_DIN0414_L11.9mm_D4.5mm_P20.32mm_Horizontal"),
    ("Resistor, 0603", "Resistor_SMD", "R_0603_1608Metric"),
    ("Resistor, 0805", "Resistor_SMD", "R_0805_2012Metric"),
    ("Resistor, 1206", "Resistor_SMD", "R_1206_3216Metric"),
    ("Potentiometer, 9 mm", "Potentiometer_THT", "Potentiometer_Alps_RK09K_Single_Vertical"),
    ("Trimmer, 3296W", "Potentiometer_THT", "Potentiometer_Bourns_3296W_Vertical"),
    ("Capacitor, ceramic disc", "Capacitor_THT", "C_Disc_D5.0mm_W2.5mm_P5.00mm"),
    ("Capacitor, small ceramic", "Capacitor_THT", "C_Disc_D3.0mm_W1.6mm_P2.50mm"),
    ("Capacitor, 0805", "Capacitor_SMD", "C_0805_2012Metric"),
    ("Capacitor, film", "Capacitor_THT", "C_Rect_L7.2mm_W2.5mm_P5.00mm_FKS2_FKP2_MKS2_MKP2"),
    ("Electrolytic, 5 mm", "Capacitor_THT", "CP_Radial_D5.0mm_P2.00mm"),
    ("Electrolytic, 6.3 mm", "Capacitor_THT", "CP_Radial_D6.3mm_P2.50mm"),
    ("Electrolytic, 8 mm", "Capacitor_THT", "CP_Radial_D8.0mm_P3.50mm"),
    ("Electrolytic, 10 mm", "Capacitor_THT", "CP_Radial_D10.0mm_P5.00mm"),
    ("Tantalum bead", "Capacitor_THT", "CP_Radial_Tantal_D4.5mm_P2.50mm"),
    ("Inductor, drum", "Inductor_THT", "L_Radial_D7.8mm_P5.00mm_Fastron_07HCP"),
    ("Inductor, axial", "Inductor_THT", "L_Axial_L5.3mm_D2.2mm_P10.16mm_Horizontal_Vishay_IM-1"),
    ("Diode, DO-35 (1N4148)", "Diode_THT", "D_DO-35_SOD27_P7.62mm_Horizontal"),
    ("Diode, DO-41 (1N400x)", "Diode_THT", "D_DO-41_SOD81_P10.16mm_Horizontal"),
    ("Diode, DO-201 (1N540x)", "Diode_THT", "D_DO-201AD_P15.24mm_Horizontal"),
    ("Diode, SOD-123", "Diode_SMD", "D_SOD-123"),
    ("Diode, SMA (SS14)", "Diode_SMD", "D_SMA"),
    ("Bridge, round (W10M)", "Diode_THT", "Diode_Bridge_Round_D9.8mm"),
    ("LED, 5 mm", "LED_THT", "LED_D5.0mm"),
    ("LED, 3 mm", "LED_THT", "LED_D3.0mm"),
    ("LED, 0805", "LED_SMD", "LED_0805_2012Metric"),
    ("Transistor, TO-92", "Package_TO_SOT_THT", "TO-92_Inline"),
    ("Transistor, TO-220", "Package_TO_SOT_THT", "TO-220-3_Vertical"),
    ("Transistor, TO-126", "Package_TO_SOT_THT", "TO-126-3_Vertical"),
    ("Transistor, SOT-23", "Package_TO_SOT_SMD", "SOT-23"),
    ("Regulator, SOT-223 (AMS1117)", "Package_TO_SOT_SMD", "SOT-223-3_TabPin2"),
    ("Chip, DIP-4 (PC817)", "Package_DIP", "DIP-4_W7.62mm"),
    ("Chip, DIP-8 (741, 555, LM393, ATtiny85)", "Package_DIP", "DIP-8_W7.62mm"),
    ("Chip, DIP-14", "Package_DIP", "DIP-14_W7.62mm"),
    ("Chip, DIP-16", "Package_DIP", "DIP-16_W7.62mm"),
    ("Chip, DIP-18 (PIC16F84A)", "Package_DIP", "DIP-18_W7.62mm"),
    ("Chip, DIP-28 (ATmega328P)", "Package_DIP", "DIP-28_W7.62mm"),
    ("Chip, DIP-40 (PIC16F877A)", "Package_DIP", "DIP-40_W15.24mm"),
    ("Chip, SOIC-8", "Package_SO", "SOIC-8_3.9x4.9mm_P1.27mm"),
    ("Crystal, HC-49", "Crystal", "Crystal_HC49-4H_Vertical"),
    ("Push button, 6 mm", "Button_Switch_THT", "SW_PUSH_6mm"),
    ("Buzzer, 12 mm", "Buzzer_Beeper", "Buzzer_12x9.5RM7.6"),
    ("Relay, SRD-05VDC-SL-C", "Relay_THT", "Relay_SPDT_SANYOU_SRD_Series_Form_C"),
    ("Fuse holder, 5 x 20 mm", "Fuse", "Fuseholder_Cylinder-5x20mm_Stelvio-Kontek_PTF78_Horizontal_Open"),
    ("Arduino Nano", "Module", "Arduino_Nano"),
    ("ESP32-WROOM-32, the module itself", "RF_Module", "ESP32-WROOM-32"),
    ("ESP32-C3-WROOM-02, the module itself", "RF_Module", "ESP32-C3-WROOM-02"),
    ("Arduino Uno R3", "Module", "Arduino_UNO_R3"),
    ("Raspberry Pi Pico", "Module", "RaspberryPi_Pico_Common_THT"),
    ("ESP32-S3-WROOM-1, the module itself", "RF_Module", "ESP32-S3-WROOM-1"),
    ("Header, 1 x 4, 2.54 mm (OLED, sensors)", "Connector_PinHeader_2.54mm", "PinHeader_1x04_P2.54mm_Vertical"),
    ("Header, 1 x 8, 2.54 mm (GY-521)", "Connector_PinHeader_2.54mm", "PinHeader_1x08_P2.54mm_Vertical"),
    ("Header, 1 x 15, 2.54 mm (a row of a board)", "Connector_PinHeader_2.54mm", "PinHeader_1x15_P2.54mm_Vertical"),
    ("USB-C socket, 16 pins", "Connector_USB", "USB_C_Receptacle_HRO_TYPE-C-31-M-12"),
    ("Screw terminal, 2 ways, 5 mm", "TerminalBlock", "TerminalBlock_MaiXu_MX126-5.0-02P_1x02_P5.00mm"),
]


def read(text):
    """Reads KiCad's brackets into lists: `(pad "1" thru_hole ...)` is ['pad', '1', 'thru_hole', ...]."""
    stack = [[]]
    word = []
    quoted = False
    index = 0
    while index < len(text):
        char = text[index]
        if quoted:
            if char == "\\" and index + 1 < len(text):
                word.append(text[index + 1])
                index += 1
            elif char == '"':
                quoted = False
                stack[-1].append("".join(word))
                word = []
            else:
                word.append(char)
        elif char == '"':
            quoted = True
        elif char in "()" or char.isspace():
            if word:
                stack[-1].append("".join(word))
                word = []
            if char == "(":
                stack.append([])
            elif char == ")":
                done = stack.pop()
                stack[-1].append(done)
        else:
            word.append(char)
        index += 1
    return stack[0][0] if stack[0] else []


def children(node, name):
    return [child for child in node if isinstance(child, list) and child and child[0] == name]


def first(node, name):
    found = children(node, name)
    return found[0] if found else None


def numbers(node):
    return [float(word) for word in node[1:] if not isinstance(word, list) and word.replace(".", "", 1).replace("-", "", 1).isdigit()]


def footprint(path):
    tree = read(path.read_text(encoding="utf-8"))
    pads = []
    for pad in children(tree, "pad"):
        at = numbers(first(pad, "at") or [])
        size = numbers(first(pad, "size") or [])
        drill = first(pad, "drill")
        hole = numbers(drill) if drill else []
        if len(at) < 2:
            continue
        pads.append({"name": pad[1], "kind": pad[2], "shape": pad[3], "x": at[0], "y": at[1], "size": size[:2], "drill": hole[:1]})
    # The room it takes: its courtyard, the outline nothing else may come inside.
    points = []
    for kind in ("fp_line", "fp_rect", "fp_poly", "fp_circle", "fp_arc"):
        for shape in children(tree, kind):
            layer = first(shape, "layer")
            if not layer or "CrtYd" not in layer[1]:
                continue
            if kind == "fp_circle":
                # A circle is given by its middle and one point on it.
                middle = numbers(first(shape, "center") or [])[:2]
                edge = numbers(first(shape, "end") or [])[:2]
                if len(middle) == 2 and len(edge) == 2:
                    radius = math.hypot(edge[0] - middle[0], edge[1] - middle[1])
                    points.append([middle[0] - radius, middle[1] - radius])
                    points.append([middle[0] + radius, middle[1] + radius])
                continue
            for corner in ("start", "end", "mid"):
                found = first(shape, corner)
                if found:
                    points.append(numbers(found)[:2])
            pts = first(shape, "pts")
            if pts:
                points.extend(numbers(xy)[:2] for xy in children(pts, "xy"))
    points = [point for point in points if len(point) == 2]
    room = None
    if points:
        xs = [point[0] for point in points]
        ys = [point[1] for point in points]
        room = [round(max(xs) - min(xs), 2), round(max(ys) - min(ys), 2)]
    model = first(tree, "model")
    numbered = [pad for pad in pads if pad["name"]]
    holes = sorted({pad["drill"][0] for pad in numbered if pad["drill"]})
    # The pitch: the least distance between two pads that are not in one place.
    pitch = None
    for index, one in enumerate(numbered):
        for other in numbered[index + 1:]:
            apart = math.hypot(one["x"] - other["x"], one["y"] - other["y"])
            if apart > 0.01 and (pitch is None or apart < pitch):
                pitch = apart
    names = []
    for pad in numbered:
        if pad["name"] not in names:
            names.append(pad["name"])
    xs = [pad["x"] for pad in numbered] or [0.0]
    ys = [pad["y"] for pad in numbered] or [0.0]
    return {
        "pads": len(names),
        "through": any(pad["kind"] == "thru_hole" for pad in numbered),
        "pitch": round(pitch, 2) if pitch else None,
        "span": [round(max(xs) - min(xs), 2), round(max(ys) - min(ys), 2)],
        "holes": holes,
        "room": room,
        "model": model[1] if model else None,
        "places": [[pad["name"], pad["x"], pad["y"]] for pad in numbered],
    }


def kicad_folder(named):
    if named:
        return Path(named)
    homes = sorted(Path(r"C:\Program Files\KiCad").glob("*/share/kicad/footprints"), reverse=True)
    homes += [Path("/usr/share/kicad/footprints"), Path("/Applications/KiCad/KiCad.app/Contents/SharedSupport/footprints")]
    return next((home for home in homes if home.exists()), None)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--kicad", help="the folder share/kicad/footprints of KiCad")
    parser.add_argument("--json", help="write the data to this file as well")
    parser.add_argument("--out", default=str(ROOT / "docs" / "FOOTPRINTS.md"))
    args = parser.parse_args()
    home = kicad_folder(args.kicad)
    if home is None:
        print("KiCad was not found on this computer. Name its footprints with --kicad.")
        return 2
    version = home.parents[2].name if len(home.parents) > 2 else "?"
    rows = []
    data = {}
    missing = []
    for part, library, name in PARTS:
        path = home / f"{library}.pretty" / f"{name}.kicad_mod"
        if not path.exists():
            missing.append(f"{part}: {library}:{name}")
            continue
        found = footprint(path)
        data[f"{library}:{name}"] = {"part": part, **found}
        holes = ", ".join(f"{hole:g}" for hole in found["holes"]) or "none"
        room = f"{found['room'][0]:g} x {found['room'][1]:g}" if found["room"] else "not drawn"
        pitch = f"{found['pitch']:g}" if found["pitch"] else ""
        span = f"{found['span'][0]:g} x {found['span'][1]:g}"
        rows.append(f"| {part} | `{library}:{name}` | {found['pads']} | {pitch} | {span} | {holes} | {room} |")
    lines = [
        "# What the parts of Kislap are on a board",
        "",
        f"Written by `tools/kicad_footprints.py` from the footprint libraries of KiCad {version}: do not",
        "change it by hand, run the tool again. It is the yardstick for the stage in which Kislap",
        "lays its parts out on a printed circuit board (`docs/NEXT.md`, stage P): each part is to",
        "have the pads, the pitch and the holes that are written here.",
        "",
        "The data is KiCad's: \u00a9 the KiCad Library Team and its contributors, under CC BY-SA 4.0",
        "with the exception for designs (https://www.kicad.org/libraries/license/). A board that",
        "is laid out with these footprints is its maker's own. This table, as a rewriting of the",
        "library, stays under that licence.",
        "",
        "Lengths are in millimetres. The pitch is the least distance between two pads. The span is",
        "how far apart the outermost pads are, across and along. The room is the courtyard: the",
        "outline that no other part may come inside.",
        "",
        "| Part of Kislap | Footprint of KiCad | Pads | Pitch | Span of its pads | Holes | Room |",
        "| --- | --- | --- | --- | --- | --- | --- |",
        *rows,
        "",
    ]
    if missing:
        lines += ["Not found in this KiCad, to be looked for under another name:", ""]
        lines += [f"- {each}" for each in missing]
        lines.append("")
    Path(args.out).write_bytes("\n".join(lines).encode("utf-8"))
    if args.json:
        Path(args.json).write_text(json.dumps(data, indent=1), encoding="utf-8")
    print(f"{len(rows)} footprints written to {args.out}; {len(missing)} not found.")
    for each in missing:
        print("  not found:", each)
    return 0


if __name__ == "__main__":
    sys.exit(main())
