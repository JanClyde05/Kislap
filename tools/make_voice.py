"""Makes the voice of the lessons to watch.

The words of every step of every lesson (they are in crates/kislap-app/src/tour.rs) are
spoken by Kokoro, a speech program that runs on this computer, in the voice `af_heart`: the
voice of the RAMS prototype video, which the owner chose. Each step becomes one small
recording, assets/voice/LESSON/NN.kva. The application is built with those recordings inside
it and plays them; it needs no speech program itself.

    PYTHON tools/make_voice.py            every lesson
    PYTHON tools/make_voice.py first      only the lesson called "first"
    PYTHON tools/make_voice.py --dry      says which steps would be spoken, and speaks none

PYTHON is one with kokoro-onnx, soundfile and numpy: `voice_python` of tools/local.json on
the computer Kislap is made on (tools/local.py says what that file is).

The voice itself (kokoro-v1.0.onnx and voices-v1.0.bin, Apache-2.0 licence, 350 MB) is looked
for in tools/voice/kokoro/ and then at `voice_model` of that file. Nothing is sent anywhere.

How a word is said is decided here, in two places. SPOKEN turns what is written for the eye
(9 V, 470 Ω, LED) into what is said. SOUNDS gives the sounds of words an English voice gets
wrong: it reads "Kislap" as an English word, with the weight on the first half. It is a
Tagalog word, kis-LAP, and is given its Tagalog sounds here. A speech recogniser set to
Tagalog hears "Kislap" in them; set to English it hears "his lap" (tools/check_voice.py).
"""

import json
import os
import re
import struct
import subprocess
import sys
import wave
from pathlib import Path

import numpy as np
from kokoro_onnx import Kokoro

from kva import packed
from local import place

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets" / "voice"
# What each recording was made from: the voice, its speed and the sounds asked of it. It
# is kept with the recordings, so that it is known of each of them whether it still says
# what its step says, on any computer and after any clearing out. For a year it was known
# only by the plain recordings in target/voice, a folder that is nobody's to keep: had it
# been cleared, every one of 1555 steps would have been spoken again, six hours of it.
RECIPES = OUT / "recipes.json"
# Plain recordings, for the films and for listening: made beside the packed ones, and
# needed for nothing.
WORK = ROOT / "target" / "voice"
VOICE = "af_heart"
# A little slower than the voice speaks by itself: the owner found the lessons too fast.
SPEED = 0.92
MODEL_PLACES = [where for where in [ROOT / "tools" / "voice" / "kokoro", place("voice_model")] if where is not None]

# What is written, and how it is said. In this order.
SPOKEN = [
    # Names of chips and programs, said as those who use them say them. A capital A that
    # stands alone is taken by the voice for the word "a": where it is a letter it is
    # written "eigh", which the voice says as the letter is said.
    (r"\bATtiny85\b", "A-T tiny eighty five"),
    (r"\bATtiny\b", "A-T tiny"),
    (r"\bATmega328P\b", "A-T mega three two eight P"),
    (r"\bPIC16F877A\b", "pick sixteen F eight seven seven eigh"),
    (r"\bPIC16F84A\b", "pick sixteen F eighty four eigh"),
    (r"\bPICkit\b", "pick kit"),
    # By itself the voice says it now as a word and now letter by letter: it is a word.
    (r"\bPICs\b", "picks"),
    (r"\bPIC\b", "pick"),
    (r"\bMPLAB\b", "em pee lab"),
    (r"\bIPE\b", "I P E"),
    (r"\bIDE\b", "I D E"),
    (r"\bavrdude\b", "AVR dude"),
    (r"\bHEX\b", "hex"),
    (r"\bTRISB\b", "triss B"),
    (r"\bPORTB\b", "port B"),
    (r"\bOSC(\d)\b", r"O S C \1"),
    (r"\bIR(\d)\b", r"I R \1"),
    (r"\bLED(\d)\b", r"L E D \1"),
    (r"\bSchottky\b", "shot key"),
    # The words of the lessons of 0.1.17 that the voice would spell or run together.
    (r"\bJFETs\b", "jay fets"),
    (r"\bJFET\b", "jay fet"),
    (r"\bLM393\b", "L M three nine three"),
    (r"\bLM386\b", "L M three eight six"),
    (r"\bESP-NOW\b", "E S P now"),
    (r"\bWebSockets\b", "web sockets"),
    (r"\bWebSocket\b", "web socket"),
    (r"\bSCK(\d)\b", r"S C K \1"),
    (r"\bCE\b", "C E"),
    # Parts and words of the lessons that design a thing. The parts are said as those who
    # buy them say them; what a sketch or a browser writes is said as it is read aloud.
    (r"\b28BYJ-48\b", "twenty eight B Y J forty eight"),
    (r"\b78L05\b", "seventy eight L oh five"),
    (r"\b7805\b", "seventy eight oh five"),
    (r"\bD4184\b", "D forty one eighty four"),
    (r"\bIRF520\b", "I R F five twenty"),
    (r"\bULN2003\b", "U L N two thousand and three"),
    (r"\bLED_BUILTIN\b", "L E D built in"),
    (r"\bsetSpeed\b", "set speed"),
    (r"\bGPIO\b", "G P I O"),
    (r"\bTRIACs\b", "try acks"),
    (r"\bTRIAC\b", "try ack"),
    (r"\bDIAC\b", "die ack"),
    (r"\bBOOT\b", "boot"),
    (r"\bGET\b", "get"),
    # The three ends of the contact of a relay, as they are printed on it.
    (r"\bCOM\b", "com"),
    (r"\bNC\b", "N C"),
    (r"\bNO\b", "N O"),
    # What a brushless motor is sold by: said as two letters, it is not a kilovolt.
    (r"\bkV\b", "K V"),
    (r"(?<=\s)/on\b", "slash on"),
    (r"(?<=\s)/off\b", "slash off"),
    (r"\bkislap/lamp/set\b", "Kislap slash lamp slash set"),
    # A level below nought is written with the sign of the printer, which the voice passes over.
    (r"−(\d)", r"minus \1"),
    # KiCad is said "key cad" by those who make it; JIECEP as its members say it.
    (r"\bKiCad\b", "key cad"),
    (r"\bJIECEP\b", "Jaysep"),
    (r"\bmarked A\b", "marked eigh"),
    (r"\bAn AA\b", "A double eigh"),
    (r"\ban AA\b", "a double eigh"),
    (r"\bAA\b", "double eigh"),
    (r"(\d) mAh\b", r"\1 milliamp hours"),
    # Written out, the voice reads it "kye-lohms"; as two words it says it as it says kΩ.
    (r"\bkilohms\b", "kilo ohms"),
    (r"\bkilohm\b", "kilo ohm"),
    (r"ESP32-S3", "E S P thirty two S three"),
    (r"ESP32", "E S P thirty two"),
    (r"\bnRF24\b", "N R F twenty four"),
    (r"1N4148", "one N forty one forty eight"),
    (r"1N4007", "one N four thousand and seven"),
    (r"1N5819", "one N fifty eight nineteen"),
    (r"2N3904", "two N thirty nine oh four"),
    (r"BC547", "B C five four seven"),
    (r"LM358", "L M three five eight"),
    (r"TL081", "T L oh eight one"),
    (r"LM741", "L M seven four one"),
    (r"RG-174", "R G one seventy four"),
    (r"LMR-400", "L M R four hundred"),
    (r"\b0402\b", "oh four oh two"),
    (r"\b0603\b", "oh six oh three"),
    (r"\b0805\b", "oh eight oh five"),
    (r"\b1206\b", "twelve oh six"),
    (r"\b2512\b", "twenty five twelve"),
    (r"\b103\b", "one oh three"),
    (r"\b471\b", "four seven one"),
    (r"\bLDR1\b", "L D R one"),
    (r"\bLDR\b", "L D R"),
    (r"(\d) °C", r"\1 degrees Celsius"),
    (r"(\d) mm\b", r"\1 millimetres"),
    (r"\bSWR\b", "S W R"),
    (r"\bRMS\b", "R M S"),
    (r"\bNPN\b", "N P N"),
    (r"\bPNP\b", "P N P"),
    (r"\bFM\b", "F M"),
    (r"\bSF(\d+)\b", r"S F \1"),
    # As they stand, the voice says AM as the word "am" before a comma; spelt out as
    # "A M" it says the word "a". Written so, it says the two letters every time.
    (r"\bAM\b", "eigh em"),
    (r"\bAC\b", "eigh see"),
    (r"\bMOSFETs\b", "moss fets"),
    (r"\bMOSFET\b", "moss fet"),
    (r"\bDC\b", "D C"),
    (r"\bdBm\b", "d B m"),
    (r"\bdBi\b", "d B i"),
    (r"(\d) dB\b", r"\1 decibels"),
    (r"\bdB\b", "decibels"),
    (r"(\d) MHz\b", r"\1 megahertz"),
    (r"(\d) GHz\b", r"\1 gigahertz"),
    (r"(\d) cm\b", r"\1 centimetres"),
    (r"(?<![\d.])1 km\b", "1 kilometre"),
    (r"(\d) km\b", r"\1 kilometres"),
    (r"(\d) m\b", r"\1 metres"),
    (r"\bLEDs\b", "L E Ds"),
    (r"\bLED\b", "L E D"),
    (r"\b3D\b", "three D"),
    (r"(?<![\d.])1 kΩ", "1 kilo ohm"),
    (r"(\d) kΩ", r"\1 kilo ohms"),
    (r"(\d) Ω", r"\1 ohms"),
    (r"(\d) V (battery|supply|pin|mains)", r"\1 volt \2"),
    (r"(?<![\d.])1 V\b", "1 volt"),
    (r"(\d) V\b", r"\1 volts"),
    (r"(\d) mA\b", r"\1 milliamps"),
    (r"(?<![\d.])1 mV\b", "1 millivolt"),
    (r"(\d) mV\b", r"\1 millivolts"),
    (r"(\d) µA\b", r"\1 microamps"),
    (r"(?<![\d.])1 A\b", "1 ampere"),
    (r"(\d) A\b", r"\1 amperes"),
    (r"(?<![\d.])1 mW\b", "1 milliwatt"),
    (r"(\d) mW\b", r"\1 milliwatts"),
    (r"(?<![\d.])1 W\b", "1 watt"),
    (r"(\d) W\b", r"\1 watts"),
    (r"(\d) nH\b", r"\1 nanohenries"),
    (r"(\d) µH\b", r"\1 microhenries"),
    (r"(\d) pF\b", r"\1 picofarads"),
    (r"(\d) nF\b", r"\1 nanofarads"),
    (r"(\d) µF\b", r"\1 microfarads"),
    (r"(\d) kHz\b", r"\1 kilohertz"),
    (r"(\d) Hz\b", r"\1 hertz"),
    (r"(\d) µs\b", r"\1 microseconds"),
    (r"(\d) ms\b", r"\1 milliseconds"),
    (r"(\d) %", r"\1 percent"),
]

# Words an English voice gets wrong, with their own sounds in the International Phonetic
# Alphabet. Kislap: /kis'lap/, the weight on the second half and an open a, as in Tagalog.
# Kisla, who gives the lessons, is named after it and sounds like it: /kis'la/.
SOUNDS = {
    "Kislap": "kɪslˈap",
    "Kisla": "kɪslˈa",
    "LoRa": "lˈɔːɹə",
    # Names of people and places of the Philippines, and goodbye in Tagalog: ta-LO-sig,
    # ka-ga-YAN, and pa-A-lam: three beats with the weight on the second. It is written
    # here as two words, because the voice runs two a's that stand together into one
    # ("palam"), and makes a t of the sign for the catch between them ("patalam"). A
    # recogniser hears "Paalam" in this, set to Tagalog, and "Pa'alam" set to English.
    "Paalam": "pɑ ˈɑːlɑm",
    "Talosig": "tɑlˈɔsɪɡ",
    "Cagayan": "kɑɡɑjˈɑn",
}
# A stand-in is put where such a word is, so that the rest of the sentence is sounded around
# it as it should be; its sounds are then exchanged for the right ones.
STAND_INS = ["Zanzibar", "Kalamazoo", "Timbuktu", "Chattanooga", "Albuquerque"]

# The quiet left before the first sound and after the last, in seconds.
HEAD = 0.03
TAIL = 0.14


def spoken(text):
    """What is written for the eye, as it is said."""
    for written, said in SPOKEN:
        text = re.sub(written, said, text)
    return text


def sounds_of(tokenizer, sentence):
    """The sounds of a sentence, with the words of SOUNDS given their own."""
    stand_in_of = {}
    working = sentence
    for word, ipa in SOUNDS.items():
        pattern = re.compile(rf"\b{re.escape(word)}\b")
        if pattern.search(working):
            stand_in = STAND_INS[len(stand_in_of)]
            stand_in_of[stand_in] = ipa
            working = pattern.sub(stand_in, working)
    phonemes = tokenizer.phonemize(working, "en-us")
    for stand_in, ipa in stand_in_of.items():
        alone = tokenizer.phonemize(stand_in, "en-us").strip()
        if alone not in phonemes:
            raise SystemExit(f"The stand-in {stand_in!r} ({alone!r}) was not found in {phonemes!r}")
        phonemes = phonemes.replace(alone, ipa)
    return phonemes


def trimmed(audio, rate):
    """Without the quiet before the first sound and after the last, and as loud as is safe."""
    loud = np.flatnonzero(np.abs(audio) > 0.012)
    if loud.size == 0:
        return audio
    first = max(0, loud[0] - int(HEAD * rate))
    last = min(len(audio), loud[-1] + int(TAIL * rate))
    piece = audio[first:last].copy()
    fade = int(0.008 * rate)
    piece[:fade] *= np.linspace(0.0, 1.0, fade)
    piece[-fade:] *= np.linspace(1.0, 0.0, fade)
    return piece * (0.89 / max(float(np.abs(piece).max()), 1e-6))


def write_index(spoken_now):
    """Lists every recording for the application, with the words each one says.

    `spoken_now` holds the words of the steps spoken in this run, by lesson and step. A test
    of the application compares them with the words of the lessons: a recording that no
    longer says what its step says is found out.
    """
    words_file = OUT / "words.json"
    words = {}
    if words_file.exists():
        for entry in json.loads(words_file.read_text(encoding="utf-8")):
            words[(entry["lesson"], entry["step"])] = entry["say"]
    words.update(spoken_now)
    entries = [
        {"lesson": lesson, "step": step, "say": say}
        for (lesson, step), say in sorted(words.items())
        if (OUT / lesson / f"{step:02d}.kva").exists()
    ]
    words_file.write_text(
        json.dumps(entries, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n"
    )
    lines = [
        "// Made by tools/make_voice.py from the words of the lessons in tour.rs. Do not edit.",
        "",
        "/// What every recording says, as it was when it was made.",
        'pub const WORDS: &str = include_str!("../../../assets/voice/words.json");',
        "",
        "/// The recordings: the lesson, the step and the recording itself. It is one table in",
        "/// one place of the program (`static`). As a `const` it was written out anew wherever",
        "/// it was named, all 140 MB of it, into the pieces the compiler builds the program of.",
        "pub static CLIPS: &[(&str, usize, &[u8])] = &[",
    ]
    for clip in sorted(OUT.glob("*/*.kva")):
        lines.append(
            f'    ("{clip.parent.name}", {int(clip.stem)}, '
            f'include_bytes!("../../../assets/voice/{clip.parent.name}/{clip.name}")),'
        )
    lines.append("];")
    clips = ROOT / "crates" / "kislap-app" / "src" / "voice_clips.rs"
    clips.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")



def main():
    sys.stdout.reconfigure(encoding="utf-8")
    asked = sys.argv[1:]
    # `--dry` says what would be spoken, and speaks and writes nothing.
    dry = "--dry" in asked
    wanted = {name for name in asked if not name.startswith("--")}
    (WORK / "wav").mkdir(parents=True, exist_ok=True)
    place = next((place for place in MODEL_PLACES if (place / "kokoro-v1.0.onnx").exists()), None)
    if place is None:
        raise SystemExit("kokoro-v1.0.onnx was not found: see the top of this file")
    kokoro = Kokoro(str(place / "kokoro-v1.0.onnx"), str(place / "voices-v1.0.bin"))

    # What the lessons say comes from the application itself.
    texts = WORK / "texts.json"
    # KISLAP_PROGRAM names the build to ask, when it is not the one in target/release: the
    # work on a next version is built in target-next.
    program = os.environ.get("KISLAP_PROGRAM") or str(ROOT / "target" / "release" / "kislap.exe")
    subprocess.run([program, "--tour-texts", str(texts)], check=True)
    steps = json.loads(texts.read_text(encoding="utf-8"))

    # What each recording was made from, and with it what has been spoken before: words
    # that have only moved to another step, or are said in two lessons, are not spoken
    # again. They are read now, before anything is written, because a step may take the
    # place of the one it copies.
    recipes = json.loads(RECIPES.read_text(encoding="utf-8")) if RECIPES.exists() else {}
    spoken_before = {}
    for key, recipe in recipes.items():
        packed_clip = OUT / f"{key}.kva"
        if packed_clip.exists():
            spoken_before.setdefault(recipe, key)
    before = {recipe: (OUT / f"{key}.kva").read_bytes() for recipe, key in spoken_before.items()} if not dry else {}

    log = []
    done = []
    seconds = 0.0
    size = 0
    to_speak = 0
    for entry in steps:
        lesson, step, text = entry["lesson"], entry["step"], entry["say"]
        if wanted and lesson not in wanted:
            continue
        phonemes = sounds_of(kokoro.tokenizer, spoken(text))
        key = f"{lesson}/{step:02d}"
        plain = WORK / "wav" / f"{lesson}-{step:02d}.wav"
        target = OUT / lesson / f"{step:02d}.kva"
        recipe = f"{VOICE}|{SPEED}|{phonemes}"
        log.append(f"{lesson} {step + 1}: {text}\n    {phonemes}")
        done.append(entry)
        if not (target.exists() and recipes.get(key) == recipe):
            if dry:
                to_speak += recipe not in spoken_before
                print(f"{'moved ' if recipe in spoken_before else 'to say'}  {lesson} {step + 1:2d}  {text[:70]}")
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            if recipe in before:
                target.write_bytes(before[recipe])
            else:
                raw, rate = kokoro.create(phonemes, voice=VOICE, speed=SPEED, is_phonemes=True)
                audio = trimmed(np.asarray(raw, dtype=np.float32), rate)
                samples = [int(value) for value in np.clip(audio * 32767.0, -32768, 32767)]
                # As plain sound, for the films and for listening; and packed, for the application.
                with wave.open(str(plain), "wb") as clip:
                    clip.setnchannels(1)
                    clip.setsampwidth(2)
                    clip.setframerate(rate)
                    clip.writeframes(struct.pack(f"<{len(samples)}h", *samples))
                target.write_bytes(packed(rate, samples))
                before[recipe] = target.read_bytes()
                print(f"{lesson} {step + 1:2d}  {len(samples) / rate:5.1f} s  {phonemes[:70]}", flush=True)
            recipes[key] = recipe
        rate, count = struct.unpack_from("<II", target.read_bytes()[:12], 4)
        seconds += count / rate
        size += target.stat().st_size

    if dry:
        print(f"{to_speak} step(s) would be spoken. Nothing was written.")
        return

    # Recordings of steps that are no longer there are cleared away, when every lesson was
    # gone through.
    if not wanted:
        there = {(entry["lesson"], entry["step"]) for entry in steps}
        for clip in list(OUT.glob("*/*.kva")):
            if (clip.parent.name, int(clip.stem)) not in there:
                clip.unlink()
                recipes.pop(f"{clip.parent.name}/{clip.stem}", None)
                for left_over in (WORK / "wav").glob(f"{clip.parent.name}-{clip.stem}.*"):
                    left_over.unlink()
        for folder in OUT.iterdir():
            if folder.is_dir() and not any(folder.iterdir()):
                folder.rmdir()

    RECIPES.write_text(json.dumps(dict(sorted(recipes.items())), ensure_ascii=False, indent=0) + "\n", encoding="utf-8", newline="\n")
    write_index({(entry["lesson"], entry["step"]): entry["say"] for entry in done})
    (WORK / "said.txt").write_text("\n".join(log) + "\n", encoding="utf-8")

    # The name by itself, to listen to: docs/voice.
    for name, sounds in (("kislap-tagalog", SOUNDS["Kislap"]), ("kislap-english", "kˈɪslæp")):
        raw, rate = kokoro.create(f"{sounds}.", voice=VOICE, speed=SPEED, is_phonemes=True)
        audio = trimmed(np.asarray(raw, dtype=np.float32), rate)
        target = ROOT / "docs" / "voice" / f"{name}.wav"
        target.parent.mkdir(parents=True, exist_ok=True)
        with wave.open(str(target), "wb") as clip:
            clip.setnchannels(1)
            clip.setsampwidth(2)
            clip.setframerate(rate)
            clip.writeframes(struct.pack(f"<{len(audio)}h", *[int(v) for v in np.clip(audio * 32767.0, -32768, 32767)]))
    print(f"{seconds:.0f} s of voice in {size / 1e6:.2f} MB. What was said: {WORK / 'said.txt'}")


if __name__ == "__main__":
    main()
