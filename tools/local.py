"""Where things are on the computer Kislap is made on that are not part of the project.

Speaking the lessons and hearing them back need programs and models of several hundred
megabytes, which are kept outside the project. Where they are is written in
tools/local.json, a file of that computer alone, which git does not keep:

    {
      "voice_python": "D:/somewhere/venv/Scripts/python.exe",
      "voice_model": "D:/somewhere/tts_model",
      "hearing_python": "D:/somewhere/stt_venv/Scripts/python.exe",
      "hearing_model": "D:/somewhere/stt_model"
    }

`voice_python` has kokoro-onnx, soundfile, numpy and imageio-ffmpeg; `voice_model` holds
kokoro-v1.0.onnx and voices-v1.0.bin; `hearing_python` has faster-whisper, and
`hearing_model` is where its models are kept. An environment variable of the same name,
in capitals with KISLAP_ before it (KISLAP_VOICE_MODEL), says the same and comes first.

    python tools/local.py        says what is written there, and what is missing
"""

import json
import os
import sys
from pathlib import Path

FILE = Path(__file__).resolve().parent / "local.json"
NAMES = ["voice_python", "voice_model", "hearing_python", "hearing_model"]


def place(name):
    """Where the thing called `name` is on this computer, or None when nobody has said."""
    said = os.environ.get(f"KISLAP_{name.upper()}")
    if not said and FILE.exists():
        said = json.loads(FILE.read_text(encoding="utf-8")).get(name)
    return Path(said) if said else None


if __name__ == "__main__":
    for name in NAMES:
        where = place(name)
        if where is None:
            print(f"{name}: not said (tools/local.json, or KISLAP_{name.upper()})")
        else:
            print(f"{name}: {where}{'' if where.exists() else '   (which is not there)'}")
    sys.exit(0)
