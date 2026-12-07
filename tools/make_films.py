"""Makes a film of every lesson to watch, ready for YouTube.

    PYTHON tools/make_films.py            every lesson (an hour or more of work for the computer)
    PYTHON tools/make_films.py led wave   only the lessons called "led" and "wave"
    PYTHON tools/make_films.py --page     only the page for YouTube, from the films there are

For each lesson the application plays it and films itself (`kislap --film`, see
crates/kislap-app/src/film.rs): the pictures go to ffmpeg as they are drawn and the sound is
written beside them. This tool then joins picture and sound and writes, into videos/:

    NN Title.mp4      1280 x 720, thirty pictures a second, well under fifteen minutes
    NN Title.srt      the words with their times, for YouTube's captions
    NN Title.png      a picture for the thumbnail: the card with the name of the lesson

and docs/videos/YOUTUBE.md: for every film its title, description with chapters, tags and
the rest of what YouTube asks for.

PYTHON is one with imageio-ffmpeg, which brings ffmpeg along: `voice_python` of
tools/local.json on the computer Kislap is made on (tools/local.py says what that file is).

The voice comes from target/voice/wav, where tools/make_voice.py leaves it: run that first.
"""

import json
import subprocess
import sys
from pathlib import Path

import imageio_ffmpeg

ROOT = Path(__file__).resolve().parents[1]
EXE = ROOT / "target" / "release" / "kislap.exe"
WORK = ROOT / "target" / "film"
OUT = ROOT / "videos"
VOICE = ROOT / "target" / "voice" / "wav"
FFMPEG = imageio_ffmpeg.get_ffmpeg_exe()

CREDIT = "Jan Clyde Talosig"
ABOUT = (
    "Kislap is a free, live circuit lab for students: draw a circuit and it runs while you draw "
    "it. Wires take the colour of their voltage, dots move with the current, parts get hot and "
    "fail the way real ones do, and one click shows the same circuit as real parts in 3D. It was "
    f"created by {CREDIT}, an electronics engineering student of Cagayan State University, for "
    "the students of JIECEP - CSU. Kislap is Tagalog for a spark."
)
COMMON_TAGS = [
    "Kislap", "circuit simulator", "electronics for beginners", "electronics tutorial",
    "JIECEP", "Cagayan State University", "ECE", "electronics engineering", "learn electronics",
    "free circuit simulator",
]

# What YouTube is told about each film. A chapter is the number of the step it begins with
# (counted from 1) and its name; the first chapter is the card at the start.
FILMS = {
    "first": {
        "title": "Your First Circuit in Kislap: Light an LED From Nothing",
        "hook": (
            "Never built a circuit before? Watch one being built from an empty canvas: a battery, "
            "a resistor and an LED, wired into a loop, and running the moment the loop is closed."
        ),
        "learn": [
            "How to put parts down and wire them from pin to pin",
            "What the moving dots and the colours of the wires mean",
            "How to read a part's voltage and current, with the formula behind them",
            "The same circuit as real parts in 3D, and where its heat goes",
        ],
        "chapters": [(1, "What we will build"), (4, "Putting the parts down"), (8, "Wiring it up"),
                     (11, "The circuit comes alive"), (14, "3D and thermal views")],
        "tags": ["LED circuit", "first circuit", "how to wire an LED", "series resistor", "breadboard basics"],
    },
    "led": {
        "title": "Why an LED Needs a Resistor: Ohm's Law You Can See",
        "hook": (
            "An LED is not a lamp: without a resistor it takes all the current it can get, and "
            "burns. See where the 9 volts go, work the resistor out with Ohm's law, then watch "
            "what happens when the resistor is ten times too small."
        ),
        "learn": [
            "Why an LED cannot limit its own current",
            "How the supply voltage is shared between the LED and its resistor",
            "Ohm's law with real numbers: 7 V across 470 ohms is 15 mA",
            "How to choose the resistor for any LED and any supply",
        ],
        "chapters": [(1, "An LED is not a lamp"), (3, "Where the 9 volts go"),
                     (7, "Ten times too much current"), (10, "How to choose the resistor")],
        "tags": ["LED resistor", "Ohm's law", "current limiting resistor", "why LED burns", "LED calculator"],
    },
    "smith": {
        "title": "The Smith Chart Made Simple: Matching a Chip Antenna to an ESP32-S3",
        "hook": (
            "A radio only gives its full power to an antenna that looks the way it expects. On the "
            "Smith chart that is one picture: a dot that has to be moved to the middle. Two parts "
            "do it, and you can watch each of them move the dot."
        ),
        "learn": [
            "What an impedance match is, and what it costs when it is missing",
            "How to read a Smith chart: the middle, the upper half, the lower half",
            "How an inductor in series and a capacitor to ground move the dot",
            "Why real designs round to parts that are sold, and how little that costs",
        ],
        "chapters": [(1, "Why a radio needs a match"), (2, "Reading the Smith chart"),
                     (4, "Two parts that move the dot"), (6, "Parts you can buy"),
                     (8, "Across the band, and how far it reaches")],
        "tags": ["Smith chart", "impedance matching", "ESP32-S3", "chip antenna", "antenna matching",
                 "RF design", "LoRa", "2.4 GHz antenna"],
    },
}


SHELF_TAGS = {
    "Start here": ["how to use Kislap", "circuit simulator tutorial", "oscilloscope basics"],
    "The basics, with pictures": ["Ohm's law", "electronics basics", "how circuits work", "electronic components"],
    "Radio, from nothing": ["Smith chart", "antenna matching", "impedance matching", "RF basics", "LoRa", "SWR"],
    "Practice problems, worked through": ["circuit analysis", "solved problems", "electronics problems",
                                          "diode circuits", "transistor biasing", "op-amp"],
}


def lessons():
    """Every lesson as the application has it: its name, what it shows, its shelf, its steps."""
    texts = WORK / "texts.json"
    WORK.mkdir(parents=True, exist_ok=True)
    subprocess.run([str(EXE), "--tour-texts", str(texts)], check=True)
    found = {}
    for entry in json.loads(texts.read_text(encoding="utf-8")):
        lesson = found.setdefault(entry["lesson"], {
            "number": len(found) + 1, "title": entry["title"], "gist": entry["gist"],
            "shelf": entry["shelf"], "steps": [],
        })
        lesson["steps"].append(entry)
    return found


def facts_of(lesson, known):
    """What YouTube is told about the film of a lesson: written by hand above, or made from
    the lesson itself."""
    facts = dict(FILMS.get(lesson, {}))
    facts["number"] = known["number"]
    steps = known["steps"]
    worked = known["shelf"].startswith("Practice")
    if "title" not in facts:
        facts["title"] = f"Solving a Practice Problem: {known['title']}" if worked else known["title"]
    if "hook" not in facts:
        facts["hook"] = known["gist"] + (
            " A problem like the one in Kislap's practice section, with other numbers, worked out a "
            "line at a time, and then checked by the circuit itself." if worked else
            " One of the lessons Kislap plays inside the application: it draws, operates itself "
            "and explains, step by step."
        )
    facts.setdefault("learn", [])
    if "chapters" not in facts:
        # Where the lesson changes place: from the board to the circuit, from the working to
        # the check.
        live = {
            "Start here": "On the screen",
            "The basics, with pictures": "In a real circuit",
            "Radio, from nothing": "On the radio bench",
        }.get(known["shelf"], "In the application")
        names = {
            ("board", False): "The idea, in a picture", ("live", False): live,
            ("sheet", False): "Working it out",
        }
        listed = []
        before = None
        for number, step in enumerate(steps, start=1):
            place = step["at"]
            if worked:
                if number == 1:
                    name = "The problem"
                elif "cover off" in step["does"] or step["does"].startswith("set "):
                    name = "The circuit checks it"
                elif step["does"].startswith("practice "):
                    name = "Your turn"
                elif number == 2:
                    name = "Working it out"
                else:
                    continue
                listed.append((number, name))
            elif place != before:
                listed.append((number, names[(place, False)]))
                before = place
        facts["chapters"] = listed
    facts.setdefault("tags", [])
    facts["tags"] = facts["tags"] + [tag for tag in SHELF_TAGS.get(known["shelf"], []) if tag not in facts["tags"]]
    return facts


def file_name(facts):
    safe = facts["title"].replace(":", " -").replace("?", "").replace("/", " ")
    return f"{facts['number']:02d} {safe}"


def ffmpeg(*arguments):
    done = subprocess.run(
        [FFMPEG, "-hide_banner", "-loglevel", "error", "-nostats", "-y", *map(str, arguments)],
        capture_output=True, text=True,
    )
    if done.returncode != 0:
        raise SystemExit("ffmpeg stopped with an error:\n" + done.stderr[-2000:])


def clock(seconds, comma=False):
    """A time as a film counts it: 1:05 for a chapter, 00:01:05,250 for a caption."""
    whole = int(seconds)
    if comma:
        return f"{whole // 3600:02d}:{whole % 3600 // 60:02d}:{whole % 60:02d},{int((seconds - whole) * 1000):03d}"
    return f"{whole // 60}:{whole % 60:02d}"


def film(lesson, facts):
    folder = WORK / lesson
    folder.mkdir(parents=True, exist_ok=True)
    for old in folder.glob("*"):
        old.unlink()
    command = [str(EXE), "--film", str(folder), "--tour", lesson, "--ffmpeg", FFMPEG]
    if VOICE.exists():
        command += ["--film-voice", str(VOICE)]
    subprocess.run(command, check=True, timeout=1500)
    cues = json.loads((folder / "cues.json").read_text(encoding="utf-8"))
    name = file_name(facts)
    OUT.mkdir(exist_ok=True)
    target = OUT / f"{name}.mp4"
    # Picture and sound together; the sound brought to the loudness YouTube plays at.
    ffmpeg("-i", folder / "picture.mp4", "-i", folder / "sound.wav", "-c:v", "copy",
           "-af", "loudnorm=I=-16:TP=-1.5:LRA=11", "-c:a", "aac", "-b:a", "192k", "-ar", "48000",
           "-movflags", "+faststart", "-shortest", target)
    ffmpeg("-ss", "2.9", "-i", target, "-frames:v", "1", OUT / f"{name}.png")
    lines = []
    for number, step in enumerate(cues["steps"], start=1):
        lines += [str(number), f"{clock(step['time'], True)} --> {clock(step['time'] + step['seconds'], True)}",
                  step["say"], ""]
    (OUT / f"{name}.srt").write_text("\n".join(lines), encoding="utf-8")
    return target, cues


def chapters(facts, cues):
    """The chapters with their times. YouTube wants the first at 0:00 and none under ten seconds."""
    starts = {step["step"] + 1: step["time"] for step in cues["steps"]}
    listed = [(0.0, "Kislap")]
    for step, title in facts["chapters"]:
        time = starts.get(step)
        if time is not None and time - listed[-1][0] >= 10.0:
            listed.append((time, title))
        elif time is not None:
            listed[-1] = (listed[-1][0], title)
    return listed


def page(made, facts_by_lesson):
    lines = [
        "# The films, and what to tell YouTube about each",
        "",
        "Made by `tools/make_films.py` from the lessons to watch. The films are in `videos/`,",
        "each with its captions (`.srt`, to add under Subtitles) and a picture for the thumbnail.",
        "Every film is far below fifteen minutes. Copy a block as it is.",
        "",
        "For all of them: category **Education**, language **English**, audience **not made for",
        "kids** (it is for students, not for children), playlist **Kislap lessons**.",
        "",
    ]
    for lesson, (target, cues) in made.items():
        facts = facts_by_lesson[lesson]
        minutes = cues["seconds"] / 60
        tags = ", ".join(facts["tags"] + COMMON_TAGS)
        lines += [
            f"## {facts['number']}. {facts['title']}",
            "",
            f"File: `videos/{target.name}` ({minutes:.1f} minutes)",
            "",
            "**Title**",
            "",
            "```",
            facts["title"] + " | Kislap",
            "```",
            "",
            "**Description**",
            "",
            "```",
            facts["hook"],
            "",
            *(["In this lesson:", *[f"- {point}" for point in facts["learn"]], ""] if facts["learn"] else []),
            "Chapters:",
            *[f"{clock(time)} {title}" for time, title in chapters(facts, cues)],
            "",
            ABOUT,
            "",
            f"Created by {CREDIT}",
            "https://www.facebook.com/profile.php?id=61586341401672",
            "",
            "#Kislap #Electronics #ECE",
            "```",
            "",
            "**Tags**",
            "",
            "```",
            tags,
            "```",
            "",
        ]
    target = ROOT / "docs" / "videos" / "YOUTUBE.md"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("\n".join(lines), encoding="utf-8", newline="\n")
    return target


def main():
    known = lessons()
    facts_by_lesson = {lesson: facts_of(lesson, entry) for lesson, entry in known.items()}
    # `--page` writes only the page for YouTube, from the films that are there.
    wanted = [] if "--page" in sys.argv else (sys.argv[1:] or list(known))
    made = {}
    for lesson in wanted:
        if lesson not in known:
            raise SystemExit(f"There is no lesson called {lesson!r}. There are: {', '.join(known)}")
        target, cues = film(lesson, facts_by_lesson[lesson])
        made[lesson] = (target, cues)
        print(f"{target.name}: {cues['seconds'] / 60:.1f} minutes, {target.stat().st_size / 1e6:.1f} MB", flush=True)
    # The page lists every film there is cues for, also those made in an earlier run.
    for lesson, facts in facts_by_lesson.items():
        cues_file = WORK / lesson / "cues.json"
        target = OUT / f"{file_name(facts)}.mp4"
        if lesson not in made and cues_file.exists() and target.exists():
            made[lesson] = (target, json.loads(cues_file.read_text(encoding="utf-8")))
    made = dict(sorted(made.items(), key=lambda entry: facts_by_lesson[entry[0]]["number"]))
    print("what to tell YouTube:", page(made, facts_by_lesson))


if __name__ == "__main__":
    main()
