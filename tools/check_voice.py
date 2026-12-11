r"""Listens to the voice of the lessons with a speech recogniser, and keeps what it heard.

    PYTHON tools/check_voice.py               hears every recording that has not been heard
    PYTHON tools/check_voice.py smd sensors   only those of the lessons named
    python tools/check_voice.py --check       hears nothing: says whether every recording
                                              that is in the application has been heard,
                                              as it is there, and says what its step says
    python tools/check_voice.py --again       hears nothing: works out again, from what was
                                              written down, how alike each is to its step
    python tools/check_voice.py --try         hears nothing: tries the reading itself, on
                                              texts it has to read as one and on texts it
                                              has to ring for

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
was never heard, was heard in another shape than it has now, or says other words than its
step. Two things are asked of what was heard. It has to be `ALIKE` like the words of the
step, word for word. And its figures have to be the figures of the step, all of them and
in their order: nine words in ten can be right while the one that is wrong is the 4.7 of
4.7 kilo ohms, and a lesson may least get a figure wrong. A recording that fails either is
let through only when it is among those judged one by one (`assets/voice/by_ear.json`:
the recording, its mark, and why it is right although the recogniser wrote something
else; whoever wrote the reason says there whether the recording was listened to or what
was heard was read). `tools\check.ps1` runs it in its step `voice`.

Both are worked out from the two texts each time, so a better way of comparing them needs
no listening again: `words` says how the texts are brought to one way of writing.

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

SMALL = {
    "zero": 0, "one": 1, "two": 2, "three": 3, "four": 4, "five": 5, "six": 6, "seven": 7, "eight": 8,
    "nine": 9, "ten": 10, "eleven": 11, "twelve": 12, "thirteen": 13, "fourteen": 14, "fifteen": 15,
    "sixteen": 16, "seventeen": 17, "eighteen": 18, "nineteen": 19,
}
TENS = {"twenty": 20, "thirty": 30, "forty": 40, "fifty": 50, "sixty": 60, "seventy": 70, "eighty": 80, "ninety": 90}
MANY = {"hundred": 100, "thousand": 1000, "million": 1000000}
# A share, or a place in a row: "a twentieth" is written down as "a 20th". Not "second",
# which is mostly the unit of time.
NTH = {
    "first": (1, "st"), "third": (3, "rd"), "fourth": (4, "th"), "fifth": (5, "th"), "sixth": (6, "th"),
    "seventh": (7, "th"), "eighth": (8, "th"), "ninth": (9, "th"), "tenth": (10, "th"), "eleventh": (11, "th"),
    "twelfth": (12, "th"), "sixteenth": (16, "th"), "twentieth": (20, "th"), "thirtieth": (30, "th"),
    "fortieth": (40, "th"), "fiftieth": (50, "th"), "sixtieth": (60, "th"), "hundredth": (100, "th"),
    "thousandth": (1000, "th"), "millionth": (1000000, "th"),
}

# A unit as a step writes it after a figure, and as it is said. The longer ones stand first:
# "mhz" is megahertz before any "m" is metres.
UNITS = [
    ("kω", "kiloohms"), ("mω", "megaohms"), ("ω", "ohms"),
    ("µf", "microfarads"), ("uf", "microfarads"), ("nf", "nanofarads"), ("pf", "picofarads"),
    ("µa", "microamps"), ("ua", "microamps"), ("ma", "milliamps"), ("a", "amps"),
    ("mv", "millivolts"), ("µv", "microvolts"), ("kv", "kilovolts"), ("v", "volts"),
    ("mw", "milliwatts"), ("µw", "microwatts"), ("kw", "kilowatts"), ("w", "watts"),
    ("khz", "kilohertz"), ("mhz", "megahertz"), ("ghz", "gigahertz"), ("hz", "hertz"),
    ("dbm", "dbm"), ("db", "decibels"),
    ("km", "kilometers"), ("cm", "centimeters"), ("mm", "millimeters"), ("m", "meters"),
    ("ms", "milliseconds"), ("µs", "microseconds"), ("us", "microseconds"), ("ns", "nanoseconds"), ("s", "seconds"),
    ("µh", "microhenries"), ("uh", "microhenries"), ("mh", "millihenries"), ("nh", "nanohenries"),
]
# What a recogniser writes in two words, or with another ending, for what is one word here.
PARTS = "micro|milli|nano|pico|kilo|mega|giga|centi"
WHOLE = "farads?|amps?|amperes?|volts?|watts?|hertz|henries|henrys?|ohms?|seconds?|meters?|metres?"
SAME = {
    "ohm": "ohms", "kiloohm": "kiloohms", "kilohm": "kiloohms", "kilohms": "kiloohms", "megaohm": "megaohms",
    "megohm": "megaohms", "megohms": "megaohms", "volt": "volts", "millivolt": "millivolts", "microvolt": "microvolts",
    "amp": "amps", "ampere": "amps", "amperes": "amps", "milliamp": "milliamps", "milliampere": "milliamps",
    "milliamperes": "milliamps", "microamp": "microamps", "microampere": "microamps", "microamperes": "microamps",
    "watt": "watts", "milliwatt": "milliwatts", "farad": "farads", "microfarad": "microfarads",
    "nanofarad": "nanofarads", "picofarad": "picofarads", "henry": "henries", "henrys": "henries",
    "nanohenry": "nanohenries", "nanohenrys": "nanohenries", "microhenry": "microhenries",
    "microhenrys": "microhenries", "millihenry": "millihenries", "millihenrys": "millihenries",
    "decibel": "decibels", "second": "seconds", "millisecond": "milliseconds", "microsecond": "microseconds",
    "nanosecond": "nanoseconds", "meter": "meters", "metre": "meters", "metres": "meters",
    "kilometer": "kilometers", "kilometre": "kilometers", "kilometres": "kilometers", "centimeter": "centimeters",
    "centimetre": "centimeters", "centimetres": "centimeters", "millimeter": "millimeters",
    "millimetre": "millimeters", "millimetres": "millimeters",
}


def words(text):
    """A text as bare words, to compare what was meant with what was heard.

    How a thing is written is not how it is said, and a recogniser writes what it hears its
    own way: "1,000 microfarads" for "1000 µF", "SF-7" for "SF7", "25" for "twenty-five",
    "a 20th" for "a twentieth", "it's" for "its". None of that is a word said wrongly. So
    both texts are brought to one way of writing first: figures without the comma of the
    thousands, number words as figures, a unit after a figure spelled out, a unit in two
    words or in the singular made the one word it is here, a name of letters and figures
    taken apart at each change from the one to the other, and no apostrophes. What is left
    to differ is words.
    """
    # A name of a sketch in two words written as one (pinMode, digitalRead) is said as two.
    text = re.sub(r"(?<=[a-z]{2})(?=[A-Z][a-z])", " ", text)
    text = text.lower().replace("μ", "µ").replace("%", " percent").replace("'", "").replace("’", "")
    text = text.replace("i²c", "i2c").replace("tenfold", "10 fold")
    text = re.sub(r"(\d),(?=\d{3}\b)", r"\1", text)
    # "three zeros" are written down as "3 0s", which is not no seconds.
    text = re.sub(r"\b0s\b", "zeros", text)
    for written, said in UNITS:
        text = re.sub(rf"(\d)\s*{written}(?![a-zµω])", rf"\1 {said}", text)
    text = text.replace("ω", " ohms")
    # A dot between two letters is a name in two parts (display.print), not a decimal.
    text = re.sub(r"(?<=[a-z])\.(?=[a-z])", " ", text)
    text = re.sub(r"[^a-z0-9. ]+", " ", text)
    text = re.sub(rf"\b({PARTS})\s+({WHOLE})\b", r"\1\2", text)
    text = re.sub(r"(?<=[a-z])(?=\d)|(?<=\d)(?=[a-z])", " ", text)
    found = []
    said = [word for word in (word.strip(".") for word in text.split()) if word]
    at = 0
    while at < len(said):
        word = said[at]
        figure, used = number_at(said, at)
        if used:
            at += used
            # What ends a share or a place in a row: "twenty-first" is written down as "21st",
            # and "23 thousandths" as "23,000ths".
            ending = said[at] if at < len(said) else ""
            many = ending[:-1] if ending.endswith("s") and ending[:-1] in NTH else ending
            if many in NTH:
                count, letters = NTH[many]
                takes_it = count < 10 and figure % 10 == 0 and figure % 100 >= 20
                takes_it = takes_it or (count < 100 and figure % 100 == 0 and said[at - 1] in ("hundred", "and"))
                if takes_it or count >= 100:
                    figure = figure + count if takes_it else figure * count
                    found.append(str(figure))
                    found.append(letters + ("s" if many != ending else ""))
                    at += 1
                    continue
            found.append(str(figure))
            continue
        at += 1
        many = word[:-1] if word.endswith("s") and word[:-1] in NTH else word
        if many in NTH:
            count, letters = NTH[many]
            # "23 thousandths" are written down as "23,000ths".
            if count >= 100 and found and found[-1].isdigit():
                found[-1] = str(int(found[-1]) * count)
            else:
                found.append(str(count))
            found.append(letters + ("s" if many != word else ""))
        elif word in ("zeros", "zeroes"):
            # "three zeros" are written down as "3 0s".
            found.extend(["0", "s"])
        elif word.isdigit() and len(word) > 1 and word.strip("0"):
            # 0402 is said "oh four oh two", and written down as 402.
            found.append(word.lstrip("0"))
        else:
            found.append(SAME.get(word, word))
    return found


def number_at(said, at):
    """The figure that is said in words from here on, and how many words it takes.

    "a hundred and twenty" is 120 in four words, "two thousand and three" is 2003, and
    "twenty" before "first" is the 20 of "21st". A figure written in figures takes part
    where it is said on in words: "4 thousand", and "2000 and three", which is how a
    recogniser writes down "2003" said in full. Nothing is taken that is not a figure:
    the answer is then no words at all.
    """
    total = 0
    now = None
    room = 0
    used = 0
    # A round figure in figures may take what follows an "and", and nothing without one.
    figures_only = False
    first = said[at]
    if first.isdigit() and not (len(first) > 1 and first.startswith("0")):
        now = int(first)
        room = 1000 if now and now % 1000 == 0 else 100 if now and now % 100 == 0 else 0
        figures_only = True
        used = 1
    elif first == "a" and at + 1 < len(said) and said[at + 1] in MANY:
        now = 1
        used = 1
    while at + used < len(said):
        word = said[at + used]
        if word in SMALL or word in TENS:
            value = SMALL[word] if word in SMALL else TENS[word]
            if figures_only:
                break
            if now is None:
                now = value
                room = 10 if word in TENS else 0
            elif 0 < value < room and (room > 10 or word in SMALL):
                now += value
                room = 10 if word in TENS else 0
            else:
                break
        elif word == "hundred" and now is not None and 0 < now < 100:
            now *= 100
            room = 100
            figures_only = False
        elif word in ("thousand", "million") and now is not None and now > 0:
            total += now * MANY[word]
            now = 0
            room = MANY[word]
            figures_only = False
        elif word == "and" and room >= 100 and at + used + 1 < len(said):
            after = said[at + used + 1]
            value = SMALL.get(after, TENS.get(after, 0))
            if not 0 < value < room:
                break
            figures_only = False
            used += 1
            continue
        else:
            break
        used += 1
    if now is None:
        return 0, 0
    # A figure in figures that nothing was said on to is left to be read as it stands.
    if used == 1 and first.isdigit():
        return 0, 0
    return total + now, used



def figures(found):
    """The figures of a text, in a row: what a lesson may least get wrong."""
    return "".join(word for word in found if any(letter.isdigit() for letter in word))


def likeness(say, written):
    """How alike what was meant and what was heard are, and whether their figures are the same."""
    meant, heard = words(say), words(written)
    return round(SequenceMatcher(None, meant, heard).ratio(), 3), figures(meant) == figures(heard)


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
        else:
            # Worked again from what was written down: the rule may have changed since.
            alike, same_figures = likeness(say, entry["heard"])
            if alike < ALIKE or not same_figures:
                ear = by_ear.get(key)
                if ear and ear.get("clip") == mark and ear.get("why"):
                    judged += 1
                else:
                    what = f"{alike:.2f}" if same_figures else f"{alike:.2f}, and with other figures"
                    wrong.append(f"{lesson} {step + 1}: heard as \"{entry['heard']}\" ({what}), and nobody has judged it")
            else:
                least = min(least, alike)
    left_over = sorted(set(heard) - {key for key, _, _, _ in steps_of()})
    if left_over:
        wrong.append(f"{len(left_over)} recording(s) that are gone are still in heard.json: {', '.join(left_over[:5])}")
    for line in wrong[:40]:
        print(line)
    if wrong:
        print(f"{len(wrong)} of {count} recordings are not heard as they are: PYTHON tools/check_voice.py hears them")
        return 1
    print(f"{count} recordings, each heard as it is in the application, with the figures of its step: the least alike {least:.2f}, {judged} judged one by one")
    return 0


def listen(only, again=False):
    model = None
    if not again:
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
            alike, same_figures = likeness(say, entry["heard"])
            entry["alike"] = alike
        elif again:
            # Nothing is listened to: what was written down is compared again, and no more.
            continue
        else:
            rate, samples = unpacked(data)
            with wave.open(str(plain), "wb") as sound:
                sound.setnchannels(1)
                sound.setsampwidth(2)
                sound.setframerate(rate)
                sound.writeframes(struct.pack(f"<{len(samples)}h", *samples))
            segments, _ = model.transcribe(str(plain), language="en", beam_size=5)
            written = " ".join(segment.text.strip() for segment in segments)
            alike, same_figures = likeness(say, written)
            heard[key] = {"clip": mark, "say": say, "heard": written, "alike": alike}
            done += 1
            since += 1
            sign = "  " if alike >= ALIKE and same_figures else ("? " if same_figures else "# ")
            print(f"{sign}{lesson} {step + 1:2d}  {alike:4.2f}  {written}", flush=True)
            # Kept as it goes: three hours of listening are not lost to a window that closes.
            if since >= 20:
                write_heard(heard)
                since = 0
        worst = min(worst, alike)
        doubtful += alike < ALIKE or not same_figures
    if not only:
        # What is no longer there is no longer kept.
        there = {key for key, _, _, _ in steps_of()}
        heard = {key: entry for key, entry in heard.items() if key in there}
    write_heard(heard)
    name = ROOT / "docs" / "voice" / "kislap-tagalog.wav"
    if name.exists() and done and model is not None:
        segments, _ = model.transcribe(str(name), language="tl", beam_size=5)
        print("the name, heard as Tagalog:", " ".join(segment.text.strip() for segment in segments))
    print(f"{done} recording(s) heard now; {doubtful} line(s) to listen to; the least alike scored {worst:.2f}")
    return 0


# How a text has to be read. Each line is what a step says or what a recogniser wrote, and
# the words it has to come to: a figure that is said in several words is one figure.
READ_AS = [
    ("a hundred and twenty times a second", "120 times a seconds"),
    ("one twenty-first of the supply", "1 21 st of the supply"),
    ("one 21st of the supply", "1 21 st of the supply"),
    ("there is a twenty-fifth left: an eighth of a milliampere", "there is a 25 th left an 8 th of a milliamps"),
    ("four fifths of the way", "4 5 ths of the way"),
    ("So a ULN2003 stands", "so a uln 2003 stands"),
    ("So a ULN 2000 and three stands", "so a uln 2003 stands"),
    ("flows 200 one times that", "flows 200 1 times that"),
    ("is 1, 0, and three zeros: 10 k\u03a9", "is 1 0 and 3 0 s 10 kiloohms"),
    ("is 1, 0, and 3, 0s, 10 kilo ohms", "is 1 0 and 3 0 s 10 kiloohms"),
    ("three thousand two hundred turns", "3200 turns"),
    ("a few thousand swings", "a few thousand swings"),
    ("a thousand times that", "1000 times that"),
    ("23 thousandths of a second", "23000 ths of a seconds"),
    ("18.7 thousandths of a second", "18.7 1000 ths of a seconds"),
    ("half a thousandth of a volt", "half a 1000 th of a volts"),
    ("two hundred and fifty thousand", "250000"),
    ("pins one, two, three and twenty one", "pins 1 2 3 and 21"),
    ("between 100 and 300 \u03a9", "between 100 and 300 ohms"),
    ("between 100 and 20 of them", "between 100 and 20 of them"),
    ("4 thousand turns and 0402 parts", "4000 turns and 402 parts"),
    ("one and a half volts, zero to nineteen", "1 and a half volts 0 to 19"),
    ("sixty-five decibels, twenty to thirty", "65 decibels 20 to 30"),
    ("a hundred and one, the hundredth", "101 the 100 th"),
    ("runs eight times too slowly", "runs 8 times too slowly"),
    ("two thousand and three", "2003"),
    ("one hundred twenty five ohms", "125 ohms"),
    ("a 20th of it, 2 thirds", "a 20 th of it 2 3 rds"),
    ("two hundredths of a volt", "200 ths of a volts"),
    ("1,000 \u00b5F at 25 V, on pinMode", "1000 microfarads at 25 volts on pin mode"),
]
# What a step says, what was heard, and whether the check has to ring. The first four are
# figures heard as other figures: the check is there for them. The rest is one thing
# written in two ways, and a check that rings for that is not listened to for long.
RINGS = [
    ("R1 is 4.7 k\u03a9, and the LED takes the rest.", "R1 is 47 kilo ohms, and the LED takes the rest.", True),
    ("A fast one melts within thousandths of a second.", "A fast one melts within thousands of a second.", True),
    ("A battery of 9 V drives a few millionths of an ampere.", "A battery of 9 volts drives a few millions of an ampere.", True),
    ("Through R1 flows 201 times that: 4.74 mA.", "Through R1 flows 200 one times that, 4.74 milliamps.", True),
    ("16 V with a ripple, a hundred and twenty times a second.", "16 volts with a ripple 120 times a second.", False),
    ("With 50 ohms there, it has one twenty-first of the supply.", "With 50 ohms there, it has one 21st of the supply.", False),
    ("So a ULN2003 stands between them, a chip with seven switches.", "So a ULN 2000 and three stands between them, a chip with seven switches.", False),
    ("Brown, black, orange is 1, 0, and three zeros: 10 k\u03a9.", "Brown, black, orange is 1, 0, and 3, 0s, 10 kilo ohms.", False),
    ("The capacitor is 1000 \u00b5F at 25 V.", "The capacitor is 1,000 microfarads at 25 volts.", False),
]


def tried():
    """Whether the reading reads as it should, and the check rings where it has to."""
    wrong = []
    for text, read in READ_AS:
        got = " ".join(words(text))
        if got != read:
            wrong.append(f'"{text}" is read as "{got}", and should be "{read}"')
    for say, heard, rings in RINGS:
        alike, same_figures = likeness(say, heard)
        rang = alike < ALIKE or not same_figures
        if rang and not rings:
            wrong.append(f'the check rings for "{heard}", which says what its step says')
        elif rings and not rang:
            wrong.append(f'the check is quiet about "{heard}", which is not what its step says')
    for line in wrong:
        print(line)
    if wrong:
        print(f"{len(wrong)} of {len(READ_AS) + len(RINGS)} trials of the reading went wrong")
        return 1
    print(f"the reading was tried on {len(READ_AS)} texts and {len(RINGS)} pairs: it reads them as it should, and rings where it has to")
    return 0


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    asked = sys.argv[1:]
    if "--try" in asked:
        return tried()
    if "--check" in asked:
        return check()
    return listen([name for name in asked if not name.startswith("--")], again="--again" in asked)


if __name__ == "__main__":
    sys.exit(main())
