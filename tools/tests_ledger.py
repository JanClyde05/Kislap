"""The ledger of what is tested: docs/TESTS.md, and the check that nothing slips out.

    python tools/tests_ledger.py                  writes docs/TESTS.md again
    python tools/tests_ledger.py --check LOGS     checks, by what the steps of tools/check.ps1
                                                  printed into the folder LOGS, that every test
                                                  there is was run and passed, and that
                                                  docs/TESTS.md lists the tests as they stand
    python tools/tests_ledger.py --target-dir D   where cargo builds: target-next by default

A test that is written and never run checks nothing, and nobody notices: it is left out of a
command, or marked `#[ignore]` for being slow and then forgotten. So the tests are counted
from the other end. Cargo is asked which tests there are, in every crate, those that are
marked `#[ignore]` too. Each has to be found, by its name, in what a step of the check
printed, with `ok` after it. One that is not found is named, and the check fails. The few
that are never run are written down below with the reason, and a name in that list that
no longer exists fails the check as well.

What a step printed is read by this tool, and a reader can be wrong about a form it has
not met. A test that is meant to panic is written with `- should panic` after its name,
and the first two of those were taken for tests that no step had run. So the reader is
tried first, every time, on a made-up log that has every form the harness writes, and
the check fails when it reads one of them as something else.

The same list of tests, by crate and by file, is written into docs/TESTS.md, with what the
check does with each kind and with what no test checks. The check fails when that file is
not the list as it stands: a test that is added is added there in the same commit.
"""

import argparse
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

# A program that is started is started without a window of its own: nothing of this
# comes up on the screen of whoever works at the computer.
NO_WINDOW = 0x08000000 if os.name == "nt" else 0

ROOT = Path(__file__).resolve().parents[1]
LEDGER = ROOT / "docs" / "TESTS.md"

# Tests that the check never runs, each with why.
NEVER_RUN = {
    ("kislap", "examples::tests::the_library_rf24_speaks_to_the_same_radio"): (
        "a helper for the bench, not a test: it runs the two boards of the radio link with two "
        "programs made with the library RF24, which are named by hand in `KISLAP_TRY_RF24`. That "
        "library is under the GPL, and no program made with it is kept here. Without that name "
        "it has nothing to run."
    ),
    ("kislap", "esplive::tests::a_program_named_by_hand_draws_on_the_display"): (
        "a helper for the bench, not a test: it runs a compiled sketch that is named by hand in "
        "`KISLAP_TRY_ELF` and shows what it draws. Without that name it has nothing to run."
    ),
    ("kislap", "looks::tests::what_this_build_does_with_a_second"): (
        "a measure for the bench, not a test: it prints what a build of Kislap does with a second "
        "of the processor (the solver, a chip, a frame), so that two builds can be compared. It "
        "holds nothing against anything, and what it prints depends on the computer."
    ),
    ("kislap_avr", "tests::what_an_instruction_costs"): (
        "a measure for the bench, not a test: it prints what an instruction of the ATmega328P "
        "costs when it is taken from the table of a program and when it is taken apart each "
        "time, turn about, on the programs that come with Kislap. That the two do the same is "
        "held by the tests beside it; how long they take depends on the computer."
    ),
}

# What each program of tests is, for somebody who reads the ledger.
PROGRAMS = {
    "kislap": ("kislap-app", "the application itself: every module, and the look of every screen"),
    "e2e": ("kislap-app, tests/e2e.rs", "the application worked from outside, with mouse and keyboard, in a window"),
    "kislap_sim": ("kislap-sim", "the circuit simulator"),
    "kislap_avr": ("kislap-avr", "the ATmega328P and the ATtiny85"),
    "firmware": ("kislap-avr, tests/firmware.rs", "real Arduino programs run on the chip"),
    "tiny": ("kislap-avr, tests/tiny.rs", "the ATtiny85 and how it is programmed"),
    "kislap_pic": ("kislap-pic", "the PIC16F877A and the PIC16F84A"),
    "programs": ("kislap-pic, tests/programs.rs", "real PIC programs, and their programming"),
    "kislap_esp": ("kislap-esp", "the ESP32 family"),
    "common": ("kislap-esp, tests/common.rs", "what the tests of the ESP32 share"),
    "debug": ("kislap-esp, tests/debug.rs", "a look at one sketch, for the bench"),
    "sketches": ("kislap-esp, tests/sketches.rs", "the sketches that come with Kislap, run as compiled"),
    "wifi": ("kislap-esp, tests/wifi.rs", "Wi-Fi, servers, sockets, MQTT and ESP-NOW"),
    "kislap_mascot": ("kislap-mascot", "Kisla: her pictures and her films"),
}

# Which step of tools/check.ps1 runs a test, by where it is and what it is called.
def step_of(program, name, ignored):
    if program == "e2e":
        return "windows"
    if program == "firmware" and ignored:
        return "speed"
    if program == "kislap" and ignored:
        if "nothing_breaks_when_anything_is_pressed" in name:
            return "presses"
        return "lessons"
    return "units"


NOTES = """## What the check does with them

`tools\\check.ps1` runs every test there is, in steps, and at its end asks this ledger
whether any slipped out (`python tools\\tests_ledger.py --check target-next\\check`):

| step | what it runs | how long |
|---|---|---|
| units | every test that is not marked `#[ignore]`, in all six crates: the simulator, the chips, the sums, the practice problems against the simulator, the look of every page at every size. They are run two to a processor, so that each has a busy computer: a test that counts on a quiet one fails here, and not on the day somebody works at the computer meanwhile | some minutes |
| guest | the pages again as somebody who is not signed in to the Arcade Club | a minute |
| byhand | the sums of the textbook against the bench: 563 sums in 356 small circuits, each worked by hand in the test and measured on the simulator, one line printed for each. The step fails when a sum does not hold, when fewer than 450 are printed, or when `docs/CALCULATIONS.md` is not what was printed. It is in the quick check too | seconds |
| figures | what every circuit that comes with Kislap gives: the 68 circuits of the menu, each left to itself and then watched, with the least, the mean and the most at every wire, 1290 figures. The step fails when a figure is not the figure of `docs/FIGURES.md`, the page of the version before, and no reason for it is written down (`tools/figures_ledger.py`). It is in the quick check too | a minute |
| speed | how fast the chip of a board is: three programs that come with Kislap have to run on it faster than on a real one. It is one test, marked `#[ignore]` and run here by itself, because its answer is about the computer as much as about the chip: among the other tests, on a computer made busy, it failed in ten rounds of twenty-three | seconds |
| laws | the books of every circuit a test ran, counted (`tools/laws_ledger.py`): nothing collected at a node, in a part or inside an amplifier beyond what the solver is allowed, and the power into every part was its heat and what it stores | seconds |
| second | a second opinion: every circuit the units let go of, written down the way SPICE reads one, and ngspice, a program other people wrote, asked about each (`tools/second_opinion.py`). A circuit at rest is asked twice, held where Kislap has it and left to itself; one that still moved is run there from nothing. The step fails when one differs, when a wire that is moved on purpose is not found, or when fewer than 2000 circuits could be held. Where ngspice is not on the computer, as on GitHub, it says so and holds nothing | some minutes |
| lessons | every lesson played and read step by step, side by side; then all of them once more in a row in one application, with the 3D views drawn | eight minutes |
| presses | everything there is to press, pressed, in every place: some 12 000 presses in more than 150 places | a quarter of an hour |
| files | every circuit that comes with Kislap as sixty files with nonsense in them (a number made nought, or less, or beyond all measure, a name that names nothing): opened, drawn and run. The units do four of each | two minutes |
| windows | the application itself in a window, worked with mouse and keyboard by scripts. The windows are made off the edge of the screen and are not the window in front (`--aside`): out of the way of whoever works at the computer, who is then not in theirs | five minutes |
| browser, club, build, ship, words | a real browser at the page of a board; the script of the club's sheet; the build without a warning; what is handed out is nobody's until somebody signs in, and a circuit built in it works; no long dash | a few minutes |
| debug | the unit tests of the solver and of the chips once more, built as a debug build: a sum that overflows, and whatever the code asserts of itself, stops there | some minutes |
| style | what clippy remarks on, held to the count in `tools/clippy-baseline.txt` | a minute |
| docs | what is written against what is there: the version in every place that says it, every link and picture, every tool on its page, the lengths of the listing (`tools/docs_check.py`), and the search itself tried on a link that points at nothing | seconds |
| voice | every recording against the words and the figures of its step, from what a recogniser wrote down (`tools/check_voice.py --check`), and the reading itself tried (`--try`) | seconds |
| deps | the crates Kislap is built from against the list of known holes (`tools/deps_check.py`) | seconds |
| every | this ledger: each test that cargo lists was seen to pass in one of the steps above | seconds |

## What a test of the look holds against a screen

They are in `crates/kislap-app/src/looks.rs`. The application is drawn without a window,
frame after frame, and each frame is read as a list of shapes:

- words cut off at the left or the right of what they are in;
- words cut off at the top or the foot of a card, a button or a box (what scrolls says that
  it scrolls, and cuts a line at its own edge on purpose);
- words drawn over other words;
- a letter no font has, which would be drawn as an empty box;
- a line that jumps, or keeps changing its width, with nobody touching anything;
- a signal that the scope calls now one thing and now another while its circuit only runs:
  every circuit that comes with a probe on it is run and watched for it;
- a click of a script that lands beside where it was aimed because the window changed size
  between the aim and the press: the size is changed at every frame of every click in turn;
- words past the edge of the window;
- a light of a lesson that is not where the lesson means it, and a step that never arrives;
- the name a lesson gives to what it has lit lying on something that is written, or on
  something there is to press;
- something to press that cannot be pressed where it is drawn, because a line of text
  behind it takes the press;
- a press that breaks the application.

A page is read to its foot. The sign that there is more below is pressed until there is no
more; what scrolls without such a sign is turned with the wheel of the mouse until it
stands still, and read at every stop; and the longest pages are also drawn in a window tall
enough for all of them at once.

## What the sums are held to

- Every sum written on a sheet, in a formula, in the solution of a problem or in a stage of
  an application is worked again by the machine (`sums.rs`), and has to come out as it is
  written, to the last figure that is written.
- Every practice problem is built and run in the simulator: its answer by hand has to be
  what the circuit does. So is the twin of it that its worked lesson solves, with the
  numbers of that lesson. A problem in which the circuit is changed is solved by the
  resistor its solution names.
- Every step of every lesson has a recording of exactly its words.
- What the README and `docs/LESSONS.md` say there is of lessons, problems and things to
  design is counted against what there is.
- What a lesson says a driver keeps and a servo takes is read off its sheet and measured
  on the part (`units.rs`).
- The sums of the textbook are held against the bench (`byhand.rs`, since 0.1.16): Ohm's
  law to Thévenin, diodes and rectifiers, the bias and the gain of transistors, RC, RL
  and RLC in time and in frequency, the transformer, the 555, the regulators, and all 29
  types of op-amp. Each circuit is built of the parts of Kislap and run in its
  simulator, each sum is worked by hand in the test, and the two are held together
  within a tolerance that has its reason beside it. `docs/CALCULATIONS.md` lists every
  one as the last run printed it (`python tools/byhand_ledger.py` writes it).

## What no test checks

Said plainly, so that nobody takes a green check for more than it is.

- **Whether a lesson teaches well.** The tests know that every step is played, lit, spoken
  and drawn without a fault, and that its sums are right. Whether the words are the best
  ones is for a person to say.
- **What the voice sounds like.** A recogniser wrote every recording down from the bytes
  that are in the application, and what it wrote has the words and the figures of its
  step (step `voice`). Whether a word is said well, and whether the pace is right, is for
  a listener: nothing here can hear. Five lines in which the recogniser wrote a word that
  sounds the same were passed by reading them (`assets/voice/by_ear.json`).
- **The figures that are drawn by hand** (the water in the pipe, the radar, the Smith
  chart): that they are drawn without words cut off is checked, at every stage. That the
  picture is a good picture is not.
- **Colours, and the picture as a whole.** The tests read shapes and words, not pixels.
  A wrong colour or an ugly spacing is seen by a person, in the pictures
  `kislap --audit FOLDER` takes of every step.
- **Sound out of the speakers.** The effects are made and counted; nothing listens to them.
- **The 3D view where there is no graphics card.** On such a computer (the one that checks
  on GitHub is one) the views show a sentence in place of the board, and the tests of the
  board say that they did not look.
- **A real part on a real bench.** The sums of the textbook are held against the
  simulator (`docs/CALCULATIONS.md`), with every part at the value that is printed on
  it, for three circuits with parts as they are bought, between the worst cases their
  tolerances give, and for parts as they warm, by the figures of their sheets. That a
  real part gives the same on a bench was measured by nobody. `docs/BENCH.md` is the
  sheet for it: fourteen of those circuits, each with what Kislap shows and room for
  what a meter shows, and nobody has filled it in. Another simulator is held against
  Kislap at every check since 0.1.20: ngspice, which other people wrote, solves the 2403
  circuits the tests of the application ran that it has the parts for, and the two agree
  (step `second`; `docs/RESEARCH.md`, 22.1). That is a second program with the same laws
  and no bench, and the op-amp, the regulator and the optocoupler, whose models are
  Kislap's alone, have no second opinion at all.
- **Whether a test would notice a change to the solver, for most of it.** A tool
  changes the solver in one place at a time and runs the tests (`docs/RESEARCH.md`,
  21.4). A first sixteenth of the places it knows (0.1.17) ended with 195 of 199 changes
  noticed, but the tests for what it found were written knowing the sample. So a second
  sixteenth was drawn for 0.1.19, which no test had been written for: 193 of its 206
  changes were noticed at the first run, and that is the fair figure. Of the 13 that
  were not, six are comparisons that take their equal case to the other side, and the
  other seven are noticed now. Then 122 changes were aimed at what 0.1.19 wrote in the
  solver: 105 were noticed at first and ten more by tests written for them. Of the seven
  that are left, six are equal cases that change nothing which can be measured, and one
  is held by a test of the application. For 0.1.20 two sixteenths more were drawn, which
  makes a quarter: 309 of 422 changes were noticed at the first run, 28 were not, and 83
  ran out of time, nearly all of them waiting for one test (`docs/RESEARCH.md`, 22.2).
  And 732 changes were aimed at what the last passes wrote: 629 were noticed at first. Of
  the 68 that were not, 45 are noticed now, three were of a rule that was wrong and is
  replaced, eleven are equal cases, and nine stand on a border that only a figure made
  up bit by bit can stand on (22.3). More than half of the places the tool knows were
  tried by nothing, and the tests of the application were not tried by changes at all.
- **What a circuit gives at a moment nobody wrote down.** The 563 figures of the page of
  sums are held from one run to the next and from one version to the next: one that moves
  has to stand in `tools/sums-moved.txt` with its reason (`docs/RESEARCH.md`, 21.6). Since
  0.1.20 the 68 circuits of the menu are held the same way, wire by wire: the least, the
  mean and the most over a time of its own, 1290 figures in `docs/FIGURES.md` (step
  `figures`). What a wire does between its least and its most, and what a circuit gives
  that somebody draws for himself, is held by the tests of its parts and by nothing else.
- **A test that fails one time in a thousand.** The tests of the solver and of the PIC
  were run a hundred times over, each round on a computer made busy in another way, and
  those of the chip of a board 41 times (`tools/soak.py`; `docs/RESEARCH.md`, 22.4). A
  hundred rounds without a failure say that a test fails less often than about three
  times in a hundred, and no more than that. The tests of the application were not run
  that way: one round of them is ten minutes.
- **Real hardware.** A sketch runs on the chip of Kislap as the compiler made it. That a
  real board does the same is the claim of the simulator, tested against known programs,
  not against a board on the bench.
- **A real radio.** The radios on the four-wire bus are what their sheets say a sketch
  can see of them, and are held to the libraries that drive them: the sketches that come
  with Kislap run as their compiler made them, and one more library was tried by hand.
  That a real nRF24L01+ or a real Ra-02 on the bench answers as Kislap's does at every
  point was not tried, and how far a real one reaches depends on what is not in the sum
  (`docs/RESEARCH.md`, 17: smooth ground of one kind under the usual air, with the curve
  of the earth as Recommendation ITU-R P.526 has it; no hill, no house, no rain).
- **The compilers of others.** The Arduino compiler, mikroC and the compilers of Espressif
  are used when they are installed. The tests do not need them, and do not try them.
- **The list of the Arcade Club on Google.** The script that answers for it is tried
  without Google (`tools/club/check.js`); the sheet itself is the club's to keep.
- **The installer and the Store package.** They are built by scripts and looked at by hand.
- **Windows other than the one it is built on.** Every size and three scales of screen are
  drawn; another version of Windows or another graphics driver is not.
- **Whether a circuit keeps up with the clock.** What each circuit that comes with Kislap
  asks of the solver is counted and held to what it was (`examples.rs`), and so is how
  often the chip of a board is told of the time (`kislap-avr`), because a count is the
  same on every computer. How long a circuit takes on a given computer is not tested: a
  test by the clock on the wall fails when the computer is busy, as the one such test of
  the chip did in ten rounds of twenty-three (`docs/LEARNED.md`, 176). That test asks for
  the chip alone now, at its quickest, in a step of its own while nothing else runs
  (`speed`). On the computer Kislap is
  made on, with other programs running, two of them were a little short of a watch
  when they were last timed (`docs/NEXT.md`, 0.1.10; `docs/LEARNED.md`, 51 to 59).
  `what_this_build_does_with_a_second` (`looks.rs`) prints what a build does with a
  second of the processor, for two builds to be compared by hand; it holds nothing.
- **What Kislap keeps of the computer's memory, and what it takes of the processor
  while nothing moves.** Both were read off the process for 0.1.11, with the numbers
  Windows has for it (`docs/NEXT.md`, 0.1.11). No test reads them: they are looked at
  again before a version goes out.
- **A graphics card that will not start.** Which adapter is taken, and what the notes
  and the windows say, is tested. That Kislap starts itself again without the card, and
  says so when nothing helps, was tried by hand with a card that was made to fail: a
  test cannot break the card of the computer it runs on.
- **A start that really dies.** That a Kislap which is stopped from outside leaves the
  copy of its circuit, and that the next start opens it, is tested with a real window
  (`tests/e2e.rs`), and so is what a start does that finds the mark of one before it.
  That mark is put there by the test. That a Kislap which is gone before its window
  leaves one was tried by hand for 0.1.12, with a build that was made to leave at once:
  a test cannot make the graphics of the computer it runs on break.
- **The Kislap that is handed out, test by test.** The tests run on a build made in
  pieces (the profile `release`); what goes out is built as one piece (`ship`). The
  step `ship` of the check starts that one, sees that it is nobody's, and builds a
  circuit in it with mouse and keyboard. The rest is tried on the other build.
"""


def run(arguments):
    done = subprocess.run(arguments, cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace", creationflags=NO_WINDOW)
    return done.returncode, (done.stdout or "") + "\n" + (done.stderr or "")


PROGRAM = re.compile(r"[\\/]deps[\\/]([A-Za-z0-9_]+)-[0-9a-f]{8,}(?:\.exe)?\)")


def listed(target_dir, only_ignored):
    """Every test cargo knows of, as (program, name), in the order cargo names them."""
    found = []
    commands = [
        ["cargo", "test", "--release", "--workspace", "--target-dir", target_dir, "--", "--list"],
        ["cargo", "test", "--release", "-p", "kislap-app", "--features", "club-test", "--test", "e2e", "--target-dir", target_dir, "--", "--list"],
    ]
    for command in commands:
        if only_ignored:
            command = command + ["--ignored"]
        code, out = run(command)
        if code != 0:
            raise SystemExit(f"cargo could not list the tests:\n{out[-3000:]}")
        # What cargo says of a program ("Running ...") comes on another stream than the
        # names of its tests, and the two are not in step when both are caught: so each
        # program is asked by itself, in the order cargo named them.
        programs = [match.group(0) for match in re.finditer(r"\(([^()]*[\\/]deps[\\/][^()]+)\)", out)]
        for path in programs:
            program = PROGRAM.search(path)
            if not program:
                continue
            exe = ROOT / path.strip("()")
            if not exe.exists():
                continue
            arguments = [str(exe), "--list"] + (["--ignored"] if only_ignored else [])
            done = subprocess.run(arguments, cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace", creationflags=NO_WINDOW)
            for line in done.stdout.splitlines():
                if line.endswith(": test"):
                    pair = (program.group(1), line[: -len(": test")])
                    if pair not in found:
                        found.append(pair)
    return found


def seen_in(logs):
    """The tests the steps of the check ran, with how each ended: (program, name) -> words."""
    seen = {}
    for log in sorted(Path(logs).glob("*.txt")):
        raw = log.read_bytes()
        text = raw.decode("utf-16") if raw[:2] in (b"\xff\xfe", b"\xfe\xff") else raw.decode("utf-8", errors="replace")
        program = None
        # A test that is run alone in its thread has its name printed when it begins and
        # how it ended when it is over; what it printed meanwhile stands between the two,
        # on the same line as its name. Its end is then the next line that says only that.
        begun = None

        def ended(name, how):
            key = (program, name)
            # Passed once is passed; failed anywhere is failed.
            if how == "FAILED":
                seen[key] = "FAILED"
            elif how == "ok" and seen.get(key) != "FAILED":
                seen[key] = "ok"
            else:
                seen.setdefault(key, how)

        for line in text.splitlines():
            running = PROGRAM.search(line) if "Running" in line else None
            if running:
                program = running.group(1)
                begun = None
                continue
            line = line.strip()
            # After the name of a test that is meant to panic the harness writes
            # " - should panic" (and " - compile fail" or " - compile" where a test is
            # only built). That is no part of the name cargo lists.
            named = re.match(r"^test (\S+)(?: - (?:should panic|compile fail|compile))? \.\.\. (.*)$", line)
            if named and program:
                how = re.match(r"^(ok|FAILED|ignored)\b", named.group(2))
                if how:
                    ended(named.group(1), how.group(1))
                    begun = None
                else:
                    begun = named.group(1)
            elif begun and line in ("ok", "FAILED", "ignored"):
                ended(begun, line)
                begun = None
    return seen


# What the harness writes for a test, in every form it has, and what is to be made of each.
# The reader below is tried on this every time it is asked to check. A form it does not
# know is a test it does not see, and one it reads wrongly is a failure taken for a pass.
MADE_UP = r"""
     Running unittests src\lib.rs (target-next\release\deps\made_up-0123456789abcdef.exe)

running 11 tests
test plain::passes ... ok
test plain::fails ... FAILED
test left::out ... ignored
test left::out_and_says_why ... ignored, it is slow
test meant::to_panic - should panic ... ok
test meant::to_panic_and_does_not - should panic ... FAILED
test alone::and_prints ... what it printed
ok
test alone::and_fails ... what it printed
FAILED
test alone::and_is_cut_off ... what it printed
     Running unittests src\lib.rs (target-next\debug\deps\made_up-fedcba9876543210.exe)

running 2 tests
test plain::fails ... ok
test left::out ... ok
"""

# A test that failed in one program and passed in another has failed. One that a step
# left out and another ran has passed. One that began and never ended was not seen at all.
MADE_UP_READS = {
    "plain::passes": "ok",
    "plain::fails": "FAILED",
    "left::out": "ok",
    "left::out_and_says_why": "ignored",
    "meant::to_panic": "ok",
    "meant::to_panic_and_does_not": "FAILED",
    "alone::and_prints": "ok",
    "alone::and_fails": "FAILED",
}


def misread():
    """What the reader makes of MADE_UP that it should not: nothing, when it reads well."""
    with tempfile.TemporaryDirectory() as folder:
        (Path(folder) / "made-up.txt").write_text(MADE_UP, encoding="utf-8")
        seen = {name: how for (program, name), how in seen_in(folder).items() if program == "made_up"}
    wrong = []
    for name, how in MADE_UP_READS.items():
        if seen.get(name) != how:
            wrong.append(f"{name} is read as {seen.get(name)!r}, and the harness says {how!r}")
    for name, how in seen.items():
        if name not in MADE_UP_READS:
            wrong.append(f"{name} is read as {how!r}, and the harness never said how it ended")
    return wrong


def ledger(tests, ignored):
    """docs/TESTS.md, from the tests there are."""
    by_program = {}
    for program, name in tests:
        by_program.setdefault(program, []).append(name)
    total = len(tests)
    lines = [
        "# What is tested",
        "",
        "This file is written by `python tools/tests_ledger.py`, from the tests cargo lists.",
        "Do not edit it by hand: add the test, run the tool, and commit both. The check fails",
        "when this list is not the tests as they stand, and when one of them was not run.",
        "",
        f"There are **{total} tests** in {len(by_program)} programs of tests. "
        f"{sum(1 for test in tests if test in ignored)} of them are marked `#[ignore]` because they take minutes "
        "or open a window: the check runs those by name, in steps of their own.",
        "",
        NOTES.strip(),
        "",
        "## Never run by the check",
        "",
    ]
    for (program, name), why in NEVER_RUN.items():
        lines.append(f"- `{name}` ({PROGRAMS.get(program, (program, ''))[0]}): {why}")
    lines += ["", "## Every test, by where it is", ""]
    for program, names in by_program.items():
        crate, what = PROGRAMS.get(program, (program, ""))
        lines += [f"### {crate}: {what}", "", f"{len(names)} tests.", ""]
        by_module = {}
        for name in names:
            module, _, test = name.rpartition("::")
            module = module.removesuffix("::tests").removesuffix("tests") or "(the file itself)"
            by_module.setdefault(module.rstrip(":"), []).append((test, name))
        for module, entries in by_module.items():
            lines.append(f"**{module}**")
            lines.append("")
            for test, name in entries:
                step = step_of(program, name, (program, name) in ignored)
                mark = "never run: see above" if (program, name) in NEVER_RUN else step
                lines.append(f"- {test.replace('_', ' ')} · _{mark}_")
            lines.append("")
    return "\n".join(lines).rstrip("\n") + "\n"


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", metavar="LOGS")
    parser.add_argument("--target-dir", default="target-next")
    asked = parser.parse_args()
    if asked.check:
        wrong = misread()
        if wrong:
            print("the reader of what the steps printed does not read the harness as it writes:")
            for line in wrong:
                print(f"  {line}")
            raise SystemExit(1)
    tests = listed(asked.target_dir, only_ignored=False)
    ignored = set(listed(asked.target_dir, only_ignored=True))
    if len(tests) < 300:
        raise SystemExit(f"only {len(tests)} tests were listed: something is wrong with the listing")
    text = ledger(tests, ignored)
    if not asked.check:
        LEDGER.write_text(text, encoding="utf-8", newline="\n")
        print(f"{len(tests)} tests, {len(ignored)} of them marked #[ignore]: {LEDGER}")
        return
    wrong = []
    for key in NEVER_RUN:
        if key not in tests:
            wrong.append(f"{key[1]} is in the list of tests that are never run, and is no longer a test")
    seen = seen_in(asked.check)
    for key in tests:
        if key in NEVER_RUN:
            continue
        how = seen.get(key)
        if how != "ok":
            said = {None: "was not run by any step", "ignored": "was left out as #[ignore] by every step that came to it", "FAILED": "failed"}[how]
            wrong.append(f"{key[1]} ({PROGRAMS.get(key[0], (key[0], ''))[0]}) {said}")
    there = LEDGER.read_text(encoding="utf-8") if LEDGER.exists() else ""
    if there.replace("\r\n", "\n") != text:
        wrong.append("docs/TESTS.md is not the list of tests as they stand: run python tools/tests_ledger.py, and commit it")
    ran = sum(1 for key in tests if seen.get(key) == "ok")
    if wrong:
        print(f"{len(wrong)} thing(s) slipped out:")
        for line in wrong:
            print(f"  {line}")
        print(f"{ran} of {len(tests)} tests were seen to pass")
        raise SystemExit(1)
    never = "1 that is never run, with its reason" if len(NEVER_RUN) == 1 else f"{len(NEVER_RUN)} that are never run, each with its reason"
    print(f"every test was run and passed: {ran} of {len(tests)}, and {never}")


if __name__ == "__main__":
    main()
