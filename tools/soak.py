"""
The tests, many times over, on a computer that is busy in more than one way.

    python tools/soak.py                       the solver's tests, 100 times
    python tools/soak.py --package kislap-avr  another crate's
    python tools/soak.py --rounds 20 --alone   fewer rounds, and every test once by itself
    python tools/soak.py --package kislap-avr --ignored
                                               and the tests the usual run leaves out

A test that fails one time in a hundred passes the regular check ninety-nine times in a
hundred, and is then taken for a test that passes. The regular check runs every test once,
two to a processor. This runs the tests of one crate over and over, each round on a
computer that is busy in another way:

- with nothing else going on, with every processor taken by something else, and with
  twice as many things going on as there are processors;
- with one test at a time, with as many as there are processors, and with four times as
  many.

That is nine kinds of round, taken in turn. A test that waits for the clock of the
computer where it should wait for the clock of the circuit fails when the computer is slow;
two tests that share something they should not fail when they run side by side; and
`--alone` runs every test once in a process of its own, which is where a test fails that
only passes because another one ran before it.

It builds nothing itself beyond what `cargo test --no-run` builds, shows no window (the
test programs are started without one), and ends with 1 when any round failed. It says
nothing while all is well, which for a crate is an hour: with `--out FOLDER` it writes
there after every round how far it is and which tests have failed so far, and what a
failing round said. A run that is stopped half way has said what it found.

A test marked `#[ignore]` is left out, as the usual run leaves it out. `--ignored` takes
those in as well: that is how a measure by the clock, which has a step of the check to
itself because a busy computer fails it, is shown to hold on a busy computer after all.

What it can say when nothing failed is a bound and not a proof: after n rounds without a
failure, a test that fails more often than 3 times in n rounds would have been seen with
95 chances in 100 (the rule of three: Hanley and Lippman-Hand, "If nothing goes wrong, is
everything all right?", JAMA 249, 1983). A hundred rounds say: rarer than 3 in 100.
"""

import argparse
import json
import os
import pathlib
import re
import subprocess
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent
NO_WINDOW = 0x08000000 if os.name == "nt" else 0
FAILED = re.compile(r"^test (\S+) \.\.\. FAILED", re.M)
SUMMARY = re.compile(r"^test result: (\w+)\. (\d+) passed; (\d+) failed", re.M)


def test_programs(package, target_dir):
    """The test programs of a crate, built if they are not, and where they stand."""
    command = ["cargo", "test", "--release", "-p", package, "--target-dir", str(target_dir), "--no-run", "--message-format", "json"]
    built = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, creationflags=NO_WINDOW)
    if built.returncode != 0:
        sys.exit("the tests of " + package + " do not build:\n" + built.stderr[-2000:])
    programs = []
    for line in built.stdout.splitlines():
        try:
            message = json.loads(line)
        except ValueError:
            continue
        if message.get("reason") == "compiler-artifact" and message.get("profile", {}).get("test") and message.get("executable"):
            programs.append(pathlib.Path(message["executable"]))
    return programs


def names_of(program):
    """Every test a program has that is not left out."""
    listed = subprocess.run([str(program), "--list", "--format", "terse"], capture_output=True, text=True, creationflags=NO_WINDOW)
    return [line[: -len(": test")] for line in listed.stdout.splitlines() if line.endswith(": test")]


class Busy:
    """So many processes that do nothing but take a processor each, for as long as it is entered."""

    def __init__(self, count):
        self.count = count
        self.running = []

    def __enter__(self):
        for _ in range(self.count):
            self.running.append(subprocess.Popen([sys.executable, "-c", "while True: pass"], creationflags=NO_WINDOW))
        return self

    def __exit__(self, *_):
        for process in self.running:
            process.kill()
        for process in self.running:
            process.wait()
        self.running = []


def once(program, arguments, limit):
    """One run of a test program: whether it passed, which tests failed, how long, and what it said."""
    began = time.monotonic()
    try:
        run = subprocess.run([str(program)] + arguments, capture_output=True, text=True, timeout=limit, creationflags=NO_WINDOW, cwd=ROOT)
    except subprocess.TimeoutExpired as late:
        said = (late.stdout or b"").decode("utf-8", "replace") if isinstance(late.stdout, bytes) else (late.stdout or "")
        return False, ["(did not end in %d s)" % limit], time.monotonic() - began, said
    said = run.stdout + run.stderr
    failed = FAILED.findall(said)
    passed = run.returncode == 0 and not failed
    if not passed and not failed:
        failed = ["(ended with %d and named no test)" % run.returncode]
    return passed, failed, time.monotonic() - began, said


def kinds(processors):
    """The nine kinds of round: how many other things go on, and how many tests at a time."""
    return [(others, together) for others in (0, processors, 2 * processors) for together in (1, processors, 4 * processors)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--package", default="kislap-sim", help="the crate whose tests are run (kislap-sim)")
    parser.add_argument("--rounds", type=int, default=100, help="how many times (100)")
    parser.add_argument("--target-dir", default=str(ROOT / "target-next"), help="where cargo builds (target-next)")
    parser.add_argument("--alone", action="store_true", help="also every test once in a process of its own")
    parser.add_argument("--limit", type=int, default=900, help="seconds one round may take (900)")
    parser.add_argument("--filter", default=None, help="only the tests whose names have this in them")
    parser.add_argument("--ignored", action="store_true", help="also the tests the usual run leaves out (#[ignore])")
    parser.add_argument("--out", default=None, help="a folder for what failing rounds said")
    asked = parser.parse_args()

    processors = os.cpu_count() or 2
    programs = test_programs(asked.package, pathlib.Path(asked.target_dir))
    programs = [program for program in programs if names_of(program)]
    if not programs:
        sys.exit("no test program of " + asked.package + " has a test")
    out = pathlib.Path(asked.out) if asked.out else None
    if out:
        out.mkdir(parents=True, exist_ok=True)

    tests = sum(len(names_of(program)) for program in programs)
    print("%s: %d tests in %d program(s), %d rounds on %d processors" % (asked.package, tests, len(programs), asked.rounds, processors), flush=True)
    failures = {}
    bad_rounds = 0
    took = {}
    order = kinds(processors)
    left_out = ["--include-ignored"] if asked.ignored else []
    for round_number in range(asked.rounds):
        others, together = order[round_number % len(order)]
        with Busy(others):
            for program in programs:
                arguments = ["--test-threads", str(together)] + left_out + ([asked.filter] if asked.filter else [])
                passed, failed, seconds, said = once(program, arguments, asked.limit)
                took.setdefault((others, together), []).append(seconds)
                if not passed:
                    bad_rounds += 1
                    for name in failed:
                        failures.setdefault(name, []).append((round_number + 1, others, together))
                    print("round %d (%d others, %d at a time): FAILED %s" % (round_number + 1, others, together, ", ".join(failed)), flush=True)
                    if out:
                        (out / ("soak-%s-round-%03d.txt" % (asked.package, round_number + 1))).write_text(said, encoding="utf-8")
        if out:
            how_far = "%s: %d of %d rounds run, %d of them with a failure\n" % (asked.package, round_number + 1, asked.rounds, bad_rounds)
            for name, when in sorted(failures.items(), key=lambda item: -len(item[1])):
                how_far += "  %s: failed in %d of them\n" % (name, len(when))
            (out / ("soak-%s-progress.txt" % asked.package)).write_text(how_far, encoding="utf-8")
    alone_failed = []
    if asked.alone:
        for program in programs:
            for name in names_of(program):
                if asked.filter and asked.filter not in name:
                    continue
                passed, _, _, said = once(program, ["--exact", name, "--test-threads", "1"] + left_out, asked.limit)
                if not passed:
                    alone_failed.append(name)
                    print("by itself: FAILED " + name)
                    if out:
                        (out / ("soak-%s-alone-%s.txt" % (asked.package, re.sub(r"\W+", "_", name)[-80:]))).write_text(said, encoding="utf-8")

    print()
    print("| other things going on | tests at a time | rounds | quickest, s | slowest, s |")
    print("|---:|---:|---:|---:|---:|")
    for (others, together), seconds in sorted(took.items()):
        print("| %d | %d | %d | %.1f | %.1f |" % (others, together, len(seconds), min(seconds), max(seconds)))
    print()
    if failures:
        print("Tests that failed, and in how many rounds:")
        for name, when in sorted(failures.items(), key=lambda item: -len(item[1])):
            print("  %s: %d of %d (first in round %d, with %d others and %d at a time)" % (name, len(when), asked.rounds, when[0][0], when[0][1], when[0][2]))
    if asked.alone:
        print("By itself: %d of the tests failed%s" % (len(alone_failed), ": " + ", ".join(alone_failed) if alone_failed else "."))
    if not failures and not alone_failed:
        print("soak: %d rounds of %d tests, none failed. A test that fails more often than 3 times in %d rounds would have been seen with 95 chances in 100." % (asked.rounds, tests, asked.rounds))
        return 0
    print("soak: %d of %d rounds failed." % (bad_rounds, asked.rounds))
    return 1


if __name__ == "__main__":
    sys.exit(main())
