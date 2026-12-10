r"""Listens to the voice of the lessons with a speech recogniser, and keeps what it heard.

    PYTHON tools/check_voice.py               hears every recording that has not been heard
    PYTHON tools/check_voice.py smd sensors   only those of the lessons named
    python tools/check_voice.py --check       hears nothing: says whether every recording
                                              that is in the application has been heard,
                                              as it is there, and says what its step says

Whoever makes the voice may not be able to hear it. A recogniser (faster-whisper, run on
this computer) writes down a recording, and what it wrote is compared with what the step
says. A line that comes back with other words is one to listen to.

What it listens to is the recording as it is in the application: `assets/voice/L/NN.kva`,
packed at four bits a sample, unpacked here as the application unpacks it (`tools/kva.py`).
For a year it listened to the plain recording the packed one was made from, which is not
what anybody hears, and which lies in a folder that is nobody's to keep.

What was heard is kept in `assets/voice/heard.json`: for each recording the mark of its
bytes, the words of its step, what the recogniser wrote, and how alike the two are, from
nothing to one. A recording is heard once: when it is made again its mark changes, and it
is heard again. `--check` needs no recogniser and takes a second. It fails when a recording
was never heard, was heard in another shape than it has now, says other words than its
step, or came back less than `ALIKE` like its words and is not among those the ear has
judged (`assets/voice/by_ear.json`: the recording, its mark, and why it is right although
the recogniser wrote something else). `tools\check.ps1` runs it in its step `voice`.

The name is checked on its own: set to Tagalog the recogniser should hear "Kislap" in
docs/voice/kislap-tagalog.wav.

PYTHON is one with faster-whisper: `hearing_python` of tools/local.json on the computer
Kislap is made on, and its models are kept at `hearing_model` of that file (tools/local.py
says what the file is).
"""

import hashlib
import json
import re
import struct
import sys
import wave
from difflib import SequenceMatcher
from pathlib import Path

from kva import unpacked
from local import place

ROOT = Path(__file__).resolve().parents[1]
VOICE = ROOT / "assets" / "voice"
HEARD = VOICE / "heard.json"
BY_EAR = VOICE / "by_ear.json"
# Where a recording is unpacked to be listened to, and where the recogniser keeps its models
# when nobody has said: beside the build, where nothing is kept.
WORK = ROOT / "target-next" / "voice-heard"
# How alike what was heard and what was meant have to be, from nothing to one.
ALIKE = 0.8

NUMBERS = {
    "zero": "0", "one": "1", "two": "2", "three": "3", "four": "4", "five": "5", "six": "6",
    "seven": "7", "eight": "8", "nine": "9", "ten": "10", "twelve": "12", "fifteen": "15",
}


def words(text):
    """A text as bare words, with numbers as figures and units spelled out, to compare."""
    text = text.lower().replace("ω", " ohms").replace("%", " percent")
    text = re.sub(r"(\d) v\b", r"\1 volts", text)
    text = re.sub(r"(\d) ma\b", r"\1 milliamps", text)
    text = re.sub(r"(\d) nh\b", r"\1 nanohenries", text)
    text = re.sub(r"(\d) pf\b", r"\1 picofarads", text)
    text = re.sub(r"[^a-z0-9. ]+", " ", text)
    return [NUMBERS.get(word.strip("."), word.strip(".")) for word in text.split() if word.strip(".")]


def mark_of(data):
    """The mark of a recording: the same bytes have the same mark, and no others."""
    return hashlib.sha256(data).hexdigest()[:16]


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}


def write_heard(heard):
    HEARD.write_text(json.dumps(dict(sorted(heard.items())), ensure_ascii=False, indent=0) + "\n", encoding="utf-8", newline="\n")


def steps_of():
    """Every recording there is: where it is kept, its lesson, its step and its words."""
    for entry in json.loads((VOICE / "words.json").read_text(encoding="utf-8")):
        yield f"{entry['lesson']}/{entry['step']:02d}", entry["lesson"], entry["step"], entry["say"]


def check():
    """Whether every recording was heard as it is, and says what its step says."""
    heard, by_ear = read_json(HEARD), read_json(BY_EAR)
    wrong = []
    count, least, judged = 0, 1.0, 0
    for key, lesson, step, say in steps_of():
        clip = VOICE / f"{key}.kva"
        if not clip.exists():
            wrong.append(f"{lesson} {step + 1}: there is no recording")
            continue
        count += 1
        mark, entry = mark_of(clip.read_bytes()), heard.get(key)
        if entry is None:
            wrong.append(f"{lesson} {step + 1}: never heard")
        elif entry["clip"] != mark:
            wrong.append(f"{lesson} {step + 1}: made again since it was heard")
        elif entry["say"] != say:
            wrong.append(f"{lesson} {step + 1}: heard for other words than its step has now")
        elif entry["alike"] < ALIKE:
            ear = by_ear.get(key)
            if ear and ear.get("clip") == mark and ear.get("why"):
                judged += 1
            else:
                wrong.append(f"{lesson} {step + 1}: heard as \"{entry['heard']}\" ({entry['alike']:.2f}), and nobody has judged it by ear")
        else:
            least = min(least, entry["alike"])
    left_over = sorted(set(heard) - {key for key, _, _, _ in steps_of()})
    if left_over:
        wrong.append(f"{len(left_over)} recording(s) that are gone are still in heard.json: {', '.join(left_over[:5])}")
    for line in wrong[:40]:
        print(line)
    if wrong:
        print(f"{len(wrong)} of {count} recordings are not heard as they are: PYTHON tools/check_voice.py hears them")
        return 1
    print(f"{count} recordings, each heard as it is in the application: the least alike {least:.2f}, {judged} judged by ear")
    return 0


def listen(only):
    from faster_whisper import WhisperModel

    models = place("hearing_model") or WORK / "models"
    model = WhisperModel("small", device="cpu", compute_type="int8", download_root=str(models))
    WORK.mkdir(parents=True, exist_ok=True)
    plain = WORK / "now.wav"
    heard = read_json(HEARD)
    doubtful, done, since = 0, 0, 0
    worst = 1.0
    for key, lesson, step, say in steps_of():
        if only and lesson not in only:
            continue
        clip = VOICE / f"{key}.kva"
        if not clip.exists():
            continue
        data = clip.read_bytes()
        mark, entry = mark_of(data), heard.get(key)
        if entry and entry["clip"] == mark and entry["say"] == say:
            alike = entry["alike"]
        else:
            rate, samples = unpacked(data)
            with wave.open(str(plain), "wb") as sound:
                sound.setnchannels(1)
                sound.setsampwidth(2)
                sound.setframerate(rate)
                sound.writeframes(struct.pack(f"<{len(samples)}h", *samples))
            segments, _ = model.transcribe(str(plain), language="en", beam_size=5)
            written = " ".join(segment.text.strip() for segment in segments)
            alike = round(SequenceMatcher(None, words(say), words(written)).ratio(), 3)
            heard[key] = {"clip": mark, "say": say, "heard": written, "alike": alike}
            done += 1
            since += 1
            print(f"{'  ' if alike >= ALIKE else '? '}{lesson} {step + 1:2d}  {alike:4.2f}  {written}", flush=True)
            # Kept as it goes: three hours of listening are not lost to a window that closes.
            if since >= 20:
                write_heard(heard)
                since = 0
        worst = min(worst, alike)
        doubtful += alike < ALIKE
    if not only:
        # What is no longer there is no longer kept.
        there = {key for key, _, _, _ in steps_of()}
        heard = {key: entry for key, entry in heard.items() if key in there}
    write_heard(heard)
    name = ROOT / "docs" / "voice" / "kislap-tagalog.wav"
    if name.exists() and done:
        segments, _ = model.transcribe(str(name), language="tl", beam_size=5)
        print("the name, heard as Tagalog:", " ".join(segment.text.strip() for segment in segments))
    print(f"{done} recording(s) heard now; {doubtful} line(s) to listen to; the least alike scored {worst:.2f}")
    return 0


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    asked = sys.argv[1:]
    if "--check" in asked:
        return check()
    return listen([name for name in asked if not name.startswith("--")])


if __name__ == "__main__":
    sys.exit(main())
