"""Makes the film that shows the whole of Kislap, with Kisla as the guide.

    PYTHON tools/make_showcase.py            the film, 1920 x 1080
    PYTHON tools/make_showcase.py --draft    a quick one, 1280 x 720, to look at before the real one
    PYTHON tools/make_showcase.py --join     only joins and writes the page, from the film there is

The film is the lesson `showcase` (crates/kislap-app/src/lessons.rs), played and filmed by the
application itself as a presentation (crates/kislap-app/src/showcase.rs): the opening comes
first, Kisla stands in front of the work and says the words, a camera goes in close and
glides, a ring closes and opens between the parts, and the closing ends it. The application
draws it with twice the dots (`--film-scale 2`) and ffmpeg makes it 1920 x 1080 from that,
which keeps the letters sharp where the camera is near.

This tool then joins picture and sound and writes, into videos/:

    Kislap - the whole application in five minutes.mp4
    Kislap - the whole application in five minutes.srt     the words with their times
    Kislap - the whole application in five minutes.png     a picture for the thumbnail
    Kislap - the whole application in five minutes (with music).mp4

The first has Kisla's voice and the sounds the application itself makes, and nothing else.
The last has quiet music under them as well, which this tool makes (see `music`): a slow
chord, and a few high notes. Whoever uploads it chooses by ear.

and docs/videos/SHOWCASE.md: the title, the description with chapters, and the tags for YouTube.

PYTHON is one with imageio-ffmpeg, as for tools/make_films.py. The voice comes from
target/voice/wav, where tools/make_voice.py leaves it: run that first, and build the
application after it.
"""

import json
import subprocess
import sys
import wave
from pathlib import Path

import imageio_ffmpeg
import numpy as np

ROOT = Path(__file__).resolve().parents[1]
EXE = ROOT / "target" / "release" / "kislap.exe"
WORK = ROOT / "target" / "film"
OUT = ROOT / "videos"
VOICE = ROOT / "target" / "voice" / "wav"
FFMPEG = imageio_ffmpeg.get_ffmpeg_exe()

NAME = "Kislap - the whole application in five minutes"
TITLE = "Kislap: A Live Circuit Lab for Students, All of It in Five Minutes"
CREDIT = "Jan Clyde Talosig"
SITE = "https://kislap-circuit-lab.netlify.app"

# The parts of the film: the step each begins with, counted from 1, and its name.
CHAPTERS = [
    (2, "A circuit that is alive"),
    (4, "3D, heat, and a part that burns"),
    (7, "Circuits ready to run, and the oscilloscope"),
    (9, "Parts, and a buzzer you can hear"),
    (12, "Boards, sketches and chips"),
    (16, "Practice problems"),
    (18, "The radio bench and the Smith chart"),
    (21, "Antennas: in 3D, and on your own board"),
    (23, "Lessons, and real things to design"),
    (25, "Kisla, and who made Kislap"),
]

DESCRIPTION = """Kislap is a free, live circuit lab for students of electronics. Draw a circuit and it runs while you draw it. In this film Kisla, who gives its lessons, shows all of it in five minutes.

What is in it:
- Circuits that run as you build them: wires take the colour of their voltage, dots move with the current
- The same circuit as real parts in 3D, and as a thermal camera would see it. Parts get hot and burn out the way real ones do
- 25 circuits ready to run and 45 parts, with an oscilloscope that explains what it shows
- Buzzers that sound through your speakers
- An Arduino Nano that runs real sketches, an ATtiny85, and PIC chips programmed with a PICkit 3 as on a real bench
- Practice problems that are worked out by hand first, then checked by the circuit
- A radio bench with a Smith chart: match an antenna with one press, or by your own hand
- A PCB antenna worked out, drawn to scale, and saved as a footprint for KiCad
- More than a hundred lessons, with drawings and a voice, and ten real things to design, with the chapters of Boylestad, Frenzel and Tomasi that each one uses

Download it for Windows, free: {site}

Chapters:
{chapters}

Kislap is Tagalog for a spark. It was created by {credit}, an electronics engineering student of Cagayan State University, for the students of JIECEP - CSU.
https://www.facebook.com/profile.php?id=61586341401672

#Kislap #Electronics #ECE #CircuitSimulator #JIECEP"""

TAGS = [
    "Kislap", "circuit simulator", "free circuit simulator", "electronics for beginners",
    "learn electronics", "ECE", "electronics engineering", "JIECEP", "Cagayan State University",
    "Arduino simulator", "PIC16F877A", "PICkit 3", "ATtiny85", "Smith chart", "impedance matching",
    "PCB antenna", "KiCad", "oscilloscope", "3D circuit", "thermal camera", "Boylestad", "Tomasi",
    "Frenzel", "Rust", "Philippines",
]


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


def film(folder, draft):
    """The application films itself: picture.mp4, sound.wav and cues.json in the folder."""
    folder.mkdir(parents=True, exist_ok=True)
    for old in folder.glob("*"):
        old.unlink()
    command = [str(EXE), "--film", str(folder), "--tour", "showcase", "--ffmpeg", FFMPEG, "--intro"]
    if VOICE.exists():
        command += ["--film-voice", str(VOICE)]
    if not draft:
        command += ["--film-scale", "2"]
    subprocess.run(command, check=True, timeout=3 * 3600)


def chapters(cues):
    """The chapters with their times. YouTube wants the first at 0:00 and none under ten seconds."""
    starts = {step["step"] + 1: step["time"] for step in cues["steps"]}
    listed = [(0.0, "Kislap")]
    for step, title in CHAPTERS:
        time = starts.get(step)
        if time is not None and time - listed[-1][0] >= 10.0:
            listed.append((time, title))
    return listed


def join(folder, name):
    cues = json.loads((folder / "cues.json").read_text(encoding="utf-8"))
    OUT.mkdir(exist_ok=True)
    target = OUT / f"{name}.mp4"
    # Picture and sound together; the sound brought to the loudness YouTube plays at.
    ffmpeg("-i", folder / "picture.mp4", "-i", folder / "sound.wav", "-c:v", "copy",
           "-af", "loudnorm=I=-16:TP=-1.5:LRA=11", "-c:a", "aac", "-b:a", "192k", "-ar", "48000",
           "-movflags", "+faststart", "-shortest", target)
    # The thumbnail: the picture the website is shared with, cut to the shape YouTube asks
    # for (1280 by 720). Without it, Kisla greeting, a moment into her first words.
    shared = ROOT / "site" / "pictures" / "share.jpg"
    if shared.exists():
        from PIL import Image

        picture = Image.open(shared).convert("RGB")
        picture = picture.resize((round(picture.width * 720 / picture.height), 720), Image.LANCZOS)
        picture.crop((24, 0, 24 + 1280, 720)).save(OUT / f"{name}.png")
    else:
        greeting = cues["steps"][0]["time"] + 2.4
        ffmpeg("-ss", f"{greeting:.2f}", "-i", target, "-frames:v", "1", OUT / f"{name}.png")
    lines = []
    for number, step in enumerate(cues["steps"], start=1):
        lines += [str(number), f"{clock(step['time'], True)} --> {clock(step['time'] + step['seconds'], True)}",
                  step["say"], ""]
    (OUT / f"{name}.srt").write_text("\n".join(lines), encoding="utf-8")
    return target, cues


def music(sound, rate, begins):
    """Quiet music to lie under the film: as long as its sound, and stepping back under it.

    Four slow chords in C major, eight seconds each, one flowing into the next, and above
    them now and then a high note that rings and fades: a spark. It begins where the
    application appears (`begins`, in seconds) and goes out with the last picture. Where
    the film itself is loud, with Kisla's voice or a buzzer, the music is half as loud.
    """
    length = len(sound)
    seconds = length / rate
    bed = np.zeros(length, dtype=np.float32)
    chords = [
        (130.81, 196.00, 329.63, 493.88),  # C major seven
        (110.00, 164.81, 261.63, 392.00),  # A minor seven
        (87.31, 130.81, 220.00, 329.63),   # F major seven
        (98.00, 146.83, 246.94, 329.63),   # G six
    ]
    bar, overlap = 8.0, 3.0
    for number in range(int(seconds / bar) + 2):
        first = int(max(0.0, number * bar - 0.5 * overlap) * rate)
        last = int(min(seconds, (number + 1) * bar + 0.5 * overlap) * rate)
        if last <= first:
            continue
        time = np.arange(last - first, dtype=np.float32) / rate
        # It comes and goes over three seconds, so that two chords are never both at full.
        shape = np.ones(last - first, dtype=np.float32)
        edge = min(int(overlap * rate), (last - first) // 2)
        swell = 0.5 - 0.5 * np.cos(np.linspace(0.0, np.pi, edge, dtype=np.float32))
        shape[:edge] = swell
        shape[-edge:] = swell[::-1]
        chord = np.zeros(last - first, dtype=np.float32)
        for note in chords[number % len(chords)]:
            # Two of each, a hair apart: they drift against each other, and it breathes.
            for apart in (-0.0017, 0.0017):
                turn = 2.0 * np.pi * note * (1.0 + apart) * time
                chord += np.sin(turn) + 0.22 * np.sin(2.0 * turn) + 0.06 * np.sin(3.0 * turn)
        bed[first:last] += shape * chord

    sparks = np.zeros(length, dtype=np.float32)
    notes = [523.25, 587.33, 659.25, 783.99, 880.00, 1046.50]
    order = np.random.default_rng(1986)
    at = begins + 2.0
    while at < seconds - 6.0:
        note = notes[int(order.integers(len(notes)))]
        for echo, (late, quiet) in enumerate(((0.0, 1.0), (0.42, 0.38), (0.84, 0.15))):
            first = int((at + late) * rate)
            ring = np.arange(min(int(4.0 * rate), length - first), dtype=np.float32) / rate
            sparks[first:first + len(ring)] += (
                quiet * np.sin(2.0 * np.pi * note * ring) * np.exp(-ring / 0.8) * (1.0 - np.exp(-ring / 0.006))
            )
        at += float(order.uniform(1.6, 3.4))

    def level(piece):
        return float(np.sqrt(np.mean(piece ** 2))) or 1.0

    mixed = bed / level(bed)
    if sparks.any():
        mixed = mixed + 0.30 * sparks / level(sparks[sparks != 0.0])

    # Where the film is loud the music steps back: quickly, and comes forward again slowly.
    frame = rate // 20
    frames = length // frame
    loud = np.sqrt(np.mean(sound[: frames * frame].reshape(frames, frame) ** 2, axis=1))
    heard = np.clip((20.0 * np.log10(np.maximum(loud, 1e-6)) + 46.0) / 14.0, 0.0, 1.0)
    held = np.zeros(frames, dtype=np.float32)
    now = 0.0
    for index, value in enumerate(heard):
        now += (value - now) * (0.45 if value > now else 0.06)
        held[index] = now
    gain = np.interp(np.arange(length), np.arange(frames) * frame + frame // 2, 1.0 - 0.5 * held)

    # It comes in where the application appears, and goes out with the last picture.
    time = np.arange(length, dtype=np.float32) / rate
    comes = np.clip((time - begins + 0.5) / 2.5, 0.0, 1.0)
    goes = np.clip((seconds - 0.3 - time) / 3.0, 0.0, 1.0)
    mixed = mixed * gain * comes * goes
    # Where nothing else sounds it is 29 decibels under full scale: far under the voice.
    return (mixed * 10.0 ** (-29.0 / 20.0)).astype(np.float32)


def with_music(folder, name, cues):
    """The same film with the music under its sound."""
    with wave.open(str(folder / "sound.wav"), "rb") as clip:
        rate = clip.getframerate()
        sound = np.frombuffer(clip.readframes(clip.getnframes()), dtype=np.int16).astype(np.float32) / 32768.0
    under = music(sound, rate, cues["steps"][0]["time"] - 0.6)
    both = np.clip(sound + under, -1.0, 1.0)
    mixed = folder / "sound-music.wav"
    with wave.open(str(mixed), "wb") as clip:
        clip.setnchannels(1)
        clip.setsampwidth(2)
        clip.setframerate(rate)
        clip.writeframes((both * 32767.0).astype(np.int16).tobytes())
    target = OUT / f"{name} (with music).mp4"
    ffmpeg("-i", folder / "picture.mp4", "-i", mixed, "-c:v", "copy",
           "-af", "loudnorm=I=-16:TP=-1.5:LRA=11", "-c:a", "aac", "-b:a", "192k", "-ar", "48000",
           "-movflags", "+faststart", "-shortest", target)
    return target


def page(target, cues):
    listed = "\n".join(f"{clock(time)} {title}" for time, title in chapters(cues))
    lines = [
        "# The film that shows the whole of Kislap, and what to tell YouTube about it",
        "",
        "Made by `tools/make_showcase.py` from the lesson `showcase`. It is the application",
        "filming itself: nothing in it is drawn by anything else.",
        "",
        f"File: `videos/{target.name}` ({cues['seconds'] / 60:.1f} minutes, "
        f"{target.stat().st_size / 1e6:.0f} MB). Captions: the `.srt` beside it, to add under",
        "Subtitles. Thumbnail: the `.png` beside it.",
        "",
        "Category **Education**, language **English**, audience **not made for kids** (it is for",
        "students, not for children).",
        "",
        "**Title**",
        "",
        "```",
        TITLE,
        "```",
        "",
        "**Description**",
        "",
        "```",
        DESCRIPTION.format(site=SITE, chapters=listed, credit=CREDIT),
        "```",
        "",
        "**Tags**",
        "",
        "```",
        ", ".join(TAGS),
        "```",
        "",
    ]
    place = ROOT / "docs" / "videos" / "SHOWCASE.md"
    place.parent.mkdir(parents=True, exist_ok=True)
    place.write_text("\n".join(lines), encoding="utf-8", newline="\n")
    return place


def main():
    draft = "--draft" in sys.argv
    folder = WORK / ("showcase-draft" if draft else "showcase")
    name = NAME + (" (draft)" if draft else "")
    if "--join" not in sys.argv:
        film(folder, draft)
    target, cues = join(folder, name)
    print(f"{target}: {cues['seconds'] / 60:.1f} minutes, {target.stat().st_size / 1e6:.1f} MB, {cues['size']}")
    print(with_music(folder, name, cues))
    if not draft:
        print("what to tell YouTube:", page(target, cues))


if __name__ == "__main__":
    main()
