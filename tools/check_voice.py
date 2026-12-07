"""Listens to the voice of the lessons with a speech recogniser and says what it heard.

    PYTHON tools/check_voice.py               every lesson (about seven seconds a step)
    PYTHON tools/check_voice.py smd sensors   only the lessons named

Whoever makes the voice may not be able to hear it. A recogniser (faster-whisper, run on this
computer) writes down every recording in target/voice/wav, and what it wrote is compared with
what the step says. A line that comes back with other words is one to listen to. The name
is checked on its own: set to Tagalog the recogniser should hear "Kislap" in
docs/voice/kislap-tagalog.wav.

PYTHON is one with faster-whisper: `hearing_python` of tools/local.json on the computer
Kislap is made on, and its models are kept at `hearing_model` of that file (tools/local.py
says what the file is).
"""

import json
import re
import sys
from difflib import SequenceMatcher
from pathlib import Path

from faster_whisper import WhisperModel

from local import place

ROOT = Path(__file__).resolve().parents[1]
WORK = ROOT / "target" / "voice"
# Where the recogniser keeps its models; in the folder of the voice when nobody has said.
MODELS = place("hearing_model") or WORK / "hearing"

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


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    model = WhisperModel("small", device="cpu", compute_type="int8", download_root=str(MODELS))
    steps = json.loads((ROOT / "assets" / "voice" / "words.json").read_text(encoding="utf-8"))
    worst = 1.0
    doubtful = 0
    only = sys.argv[1:]
    for entry in steps:
        if only and entry["lesson"] not in only:
            continue
        wav = WORK / "wav" / f"{entry['lesson']}-{entry['step']:02d}.wav"
        if not wav.exists():
            continue
        segments, _ = model.transcribe(str(wav), language="en", beam_size=5)
        heard = " ".join(segment.text.strip() for segment in segments)
        alike = SequenceMatcher(None, words(entry["say"]), words(heard)).ratio()
        worst = min(worst, alike)
        mark = "  " if alike >= 0.8 else "? "
        doubtful += alike < 0.8
        print(f"{mark}{entry['lesson']} {entry['step'] + 1:2d}  {alike:4.2f}  {heard}", flush=True)
    name = ROOT / "docs" / "voice" / "kislap-tagalog.wav"
    if name.exists():
        segments, _ = model.transcribe(str(name), language="tl", beam_size=5)
        print("the name, heard as Tagalog:", " ".join(segment.text.strip() for segment in segments))
    print(f"{doubtful} line(s) to listen to; the least alike scored {worst:.2f}")


if __name__ == "__main__":
    main()
