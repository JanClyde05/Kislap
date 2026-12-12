"""A second opinion on the circuits the tests ran: ngspice, on what Kislap wrote down.

    python tools/second_opinion.py FOLDER            holds every circuit in FOLDER against ngspice
    python tools/second_opinion.py FOLDER --keep D   and keeps what ngspice was given, and what it
                                                     said, in D
    python tools/second_opinion.py FOLDER --all      lists every circuit, not the summary alone
    python tools/second_opinion.py --where           says where ngspice is looked for
    python tools/second_opinion.py FOLDER --least N  and fails when fewer than N circuits could be
                                                     held: the regular check asks for 2000

Every bench that a test of the application lets go of is written into FOLDER when the variable
KISLAP_SECOND names it (crates/kislap-app/src/second.rs), the way SPICE reads a circuit
(crates/kislap-sim/src/spice.rs), with what every wire of it stood at. This has ngspice solve
each of them, a program other people wrote, and holds the two against each other.

- A circuit that had come to rest is held as it stands: every capacitance is a source of the
  voltage it had, every coil a source of the current it carried. It is asked of ngspice in two
  ways, and both have to agree.
  Held there: every wire is tied to where Kislap has it, and ngspice says what flows through
  each tie. That is what its own equations lack at that wire, at Kislap's answer, and it has
  to be next to nothing beside the largest current at that wire.
  By itself: ngspice solves the circuit from nothing, and has to come to rest where Kislap did.
- A circuit that still moved, that nothing had touched since it began and that the solver ran
  alone, is run by ngspice from nothing for as long as it ran in Kislap, twice: once as
  carefully as Kislap runs it and once far more carefully. Where the two runs of ngspice are
  apart themselves, the circuit swings by its own clock and no moment of it can be compared.
  Where they agree, Kislap has to stand where they stand at that moment.
- The check is tried itself: in every tenth circuit at rest one wire is moved by a millivolt
  and a thousandth, and the check has to say that it differs: left to itself every time, and
  held there nine times in ten (a wire that hangs on nothing but its leak carries no current
  that says where it stands). A check that cannot fail is none.

What cannot be written for SPICE (an op-amp, a regulator, an optocoupler: models of Kislap
alone) is counted and said. ngspice itself is not part of Kislap and is not kept with it:
tools/local.json may say where it is ("ngspice"), and otherwise it is looked for in
target-next/tools/ngspice and on the path. Without it the check says so and does not pass.

What the two programs are told alike, and what is known to be unlike in them, stands at the
figures below, each with how it was found.
"""

import argparse
import json
import math
import re
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

# kT/q in Kislap (crates/kislap-sim/src/device.rs, VT).
VT = 0.025852
# The temperature at which ngspice has the same: by the constants it is built with, 300 K
# gives 25.851991 mV, and that seventh figure showed as a hundred-thousandth of every
# junction current.
CELSIUS = VT / (1.38064852e-23 / 1.6021766208e-19) - 273.15
# What both programs are told alike: that temperature, and the leak across a junction. The
# leak of every wire to ground, which Kislap has and SPICE has not, is written into the
# circuit as a part (RLEAK).
ALIKE = f"gmin=1e-12 temp={CELSIUS:.7f} tnom={CELSIUS:.7f} itl1=1000 itl2=500 itl4=100"
# How closely ngspice is to settle on an answer in time: as closely as it can, and where
# that stops it, no closer than it settles by itself, and then by the other way of stepping.
CLOSELY = (
    "abstol=1e-13 vntol=1e-9",
    "abstol=1e-12 vntol=1e-6",
    "abstol=1e-12 vntol=1e-6 method=gear",
)
# And at rest.
AT_REST = "abstol=1e-13 vntol=1e-9 reltol=1e-6"
HELD = "abstol=1e-15 vntol=1e-12 reltol=1e-9"

# Held there: the resistance of a tie. First a milliohm at every wire. Then, at a wire that
# little holds, this share of what holds it: the less a tie lets through, the finer the
# current in it can be read, and a wire with gigaohms on it is read to attoamperes.
HOLD_OHMS = 1e-3
HOLD_PART = 1e-3
# What may be lacking at a wire: this share of the largest current any part carries there,
EPSILON = 2.220446049250313e-16
HOLD_SHARE = 1e-5
# what the arithmetic cannot tell from nothing (so many last places of the wire's voltage,
# through the tie), what ngspice lets through a junction the wrong way round beside what
# Shockley's equation lets through (see `beside_shockley`), and what so many leaks carry at
# the largest voltage in the circuit. The two programs do not put their leaks in the same
# places: Kislap leaks a picosiemens across the two ends of a transistor, ngspice across
# each of its junctions, and a source with nothing on it gives no leak here and five
# picoamperes there. Below that nothing is said by either.
HOLD_PLACES = 64.0
LEAK = 1e-12
HOLD_LEAKS = 8.0

# By itself: a wire may be this far from where ngspice has it, in volts and as a share of
# where it stands.
REST_VOLTS = 1e-4
REST_SHARE = 1e-4

# The check tried: a wire is moved by this much, and every how many circuits one is.
SELF_VOLTS = 1e-3
SELF_SHARE = 1e-3
SELF_EVERY = 10
SELF_FOUND = 0.9

# In time: a wire may be this far from where ngspice has it at that moment, as a share of
# the largest swing in the circuit, and in volts.
TIME_SHARE = 1e-2
TIME_VOLTS = 1e-3
# Two runs of ngspice that are further apart than this share of what is allowed say that
# the circuit keeps its own time.
OWN_TIME = 0.25
# A run of more steps than this is not asked of ngspice.
MOST_STEPS = 3e6

FIGURE = r"[-+]?\d+\.?\d*(?:[eE][-+]?\d+)?"


def where():
    """Where ngspice is: what tools/local.json says, the copy in target-next, or the path."""
    places = []
    local = ROOT / "tools" / "local.json"
    if local.exists():
        try:
            said = json.loads(local.read_text(encoding="utf-8")).get("ngspice")
            if said:
                places.append(Path(said))
        except ValueError:
            pass
    places.append(ROOT / "target-next" / "tools" / "ngspice" / "Spice64" / "bin" / "ngspice_con.exe")
    for name in ("ngspice_con", "ngspice"):
        found = shutil.which(name)
        if found:
            places.append(Path(found))
    return places


def read_bundle(path):
    """One circuit as the tests wrote it down."""
    bundle = {"file": path.name, "volts": {}, "whole": [], "held": []}
    section = None
    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        if line in ("*whole", "*held"):
            section = line[1:]
        elif section:
            bundle[section].append(line)
        elif line.startswith("* v "):
            _, _, name, value = line.split()
            bundle["volts"][name] = float(value)
        elif line.startswith("* "):
            key, _, value = line[2:].partition(" ")
            bundle[key] = value
    bundle["time"] = float(bundle.get("time", "0"))
    bundle["quickest"] = float(bundle.get("quickest", "0"))
    return bundle


def asked(program, folder, name, rows):
    """Gives ngspice a circuit and what to do with it, and gives back what it printed."""
    deck = folder / f"{name}.cir"
    deck.write_text("\n".join(rows) + "\n", encoding="ascii", errors="replace", newline="\n")
    flags = 0x08000000 if sys.platform == "win32" else 0
    try:
        done = subprocess.run(
            [str(program), "-b", deck.name], cwd=folder, capture_output=True, text=True,
            encoding="utf-8", errors="replace", timeout=600, creationflags=flags,
        )
    except subprocess.TimeoutExpired:
        return None
    (folder / f"{name}.out").write_text(done.stdout + "\n--- stderr ---\n" + done.stderr, encoding="utf-8", newline="\n")
    return done.stdout


def figures(printed):
    """Every `name = figure` that ngspice printed."""
    found = {}
    for line in printed.splitlines():
        said = re.match(rf"^\s*([@A-Za-z0-9_#.\[\]()]+)\s*=\s*({FIGURE})", line)
        if said:
            found[said.group(1).lower()] = float(said.group(2))
    return found


def joined(rows):
    """The wires of Kislap that something in these lines is joined to: a wire that nothing
    is on is no wire for SPICE."""
    named = set()
    for row in rows:
        if not row.startswith((".", "*")):
            named.update(re.findall(r"\bn\d+\b", row))
    return named


def wires_of(bundle):
    """Where Kislap has every wire of a circuit that is held."""
    there = joined(bundle["held"])
    return {wire: value for wire, value in bundle["volts"].items() if wire in there}


def ends(row):
    """The name of a part, and the wires its ends are on, in the order SPICE names them."""
    words = row.split()
    count = {"q": 3, "m": 4}.get(words[0][0].lower(), 2)
    return words[0].lower(), words[1:1 + count]


def parts(rows):
    return [row for row in rows if row and row[0] not in ".*"]


def carried(rows, found):
    """The largest current any part carries at each wire, as ngspice has it. None where it
    did not say what flows in a part."""
    largest = {}
    for row in parts(rows):
        name, wires = ends(row)
        letter = name[0]
        if letter == "q":
            amps = [found.get(f"@{name}[{end}]") for end in ("ic", "ib", "ie")]
        elif letter == "m":
            amps = [found.get(f"@{name}[{end}]") for end in ("id", "ig", "is", "ib")]
        elif letter in "ve":
            amps = [found.get(f"{name}#branch")] * 2
        elif letter == "d":
            amps = [found.get(f"@{name}[id]")] * 2
        elif letter == "i":
            words = row.split()
            amps = [float(words[4]) if len(words) > 4 and words[3].upper() == "DC" else None] * 2
        else:
            amps = [found.get(f"@{name}[i]")] * 2
        for wire, flowing in zip(wires, amps):
            if flowing is None:
                return None
            largest[wire] = max(largest.get(wire, 0.0), abs(flowing))
    return largest


def let_through(rows):
    """What the resistors on each wire let through, in siemens. A wire that a source of
    voltage ends on is held by it as hard as can be."""
    lets = {}
    for row in parts(rows):
        name, wires = ends(row)
        if name[0] == "r":
            ohms = float(row.split()[3])
            for wire in wires:
                lets[wire] = lets.get(wire, 0.0) + 1.0 / max(ohms, 1e-30)
        elif name[0] in "ve":
            for wire in wires:
                lets[wire] = math.inf
    return lets


def beside_shockley(rows, volts):
    """What ngspice lets through a junction that is the wrong way round, beside what the
    equation of Shockley lets through, at each wire the junction is on.

    Below -3 n kT/q SPICE has, since Berkeley, I = -IS (1 + (3 n kT/q / (e v))^3) in place
    of I = IS (exp(v / (n kT/q)) - 1). Kislap has the equation. At 0.69 V the wrong way round
    the two are 0.056 % of IS apart, which showed as 27 microvolts on ten megohms."""
    said = {}
    for row in rows:
        model = re.match(r"\.model (\S+) (\w+)\((.*)\)", row)
        if model:
            given = dict(pair.split("=") for pair in model.group(3).split())
            said[model.group(1).lower()] = (model.group(2).upper(), float(given.get("IS", 0.0)), float(given.get("N", 1.0)))
    beside = {}

    def across(high, low):
        return volts.get(high.lower(), 0.0) - volts.get(low.lower(), 0.0)

    for row in parts(rows):
        name, wires = ends(row)
        words = row.split()
        if name[0] == "d":
            _, current, steep = said[words[3].lower()]
            junctions = [(across(wires[0], wires[1]), current, steep)]
        elif name[0] == "q":
            kind, current, _ = said[words[4].lower()]
            way = -1.0 if kind == "PNP" else 1.0
            # Either junction of a transistor shows at all three of its wires, and by no
            # more than twice its saturation current.
            junctions = [(way * across(wires[1], wires[2]), 2.0 * current, 1.0), (way * across(wires[1], wires[0]), 2.0 * current, 1.0)]
        else:
            continue
        for volts_across, current, steep in junctions:
            if volts_across < -3.0 * steep * VT:
                more = current * (3.0 * steep * VT / (math.e * abs(volts_across))) ** 3
                for wire in wires:
                    beside[wire] = beside.get(wire, 0.0) + more
    return beside


def held_there(program, folder, name, bundle, volts):
    """Every wire tied to where Kislap has it: what ngspice's own equations lack there."""
    # A capacitance that is held is a source between two wires, and both are tied already.
    kept = [row for row in bundle["held"] if not row.upper().startswith("VC")]
    lets = let_through(kept)
    ohms = {wire: HOLD_OHMS for wire in volts}
    solved = None
    why = "ngspice did not solve it held where Kislap has it"
    for turn in ("there", "there-finer"):
        rows = ["* held where Kislap has it: " + bundle.get("test", name), *kept]
        for number, (wire, value) in enumerate(volts.items()):
            rows.append(f"VHOLD{number} hold{number} 0 DC {value!r}")
            rows.append(f"RHOLD{number} hold{number} {wire} {ohms[wire]!r}")
        # As closely as ngspice can be asked to settle, and where it does not settle at
        # that, as closely as it is asked when it is left to itself.
        found = None
        for closely in (HELD, AT_REST):
            asking = [*rows, f".options {ALIKE} {closely} savecurrents", ".control", "set numdgt=12", "op", "print all", ".endc", ".end"]
            printed = asked(program, folder, f"{name}-{turn}", asking)
            said = figures(printed or "")
            if all(f"vhold{number}#branch" in said for number in range(len(volts))):
                found = said
                break
        largest = carried(kept, found) if found is not None else None
        if largest is None:
            if found is not None:
                why = "ngspice did not say what flows in every part"
            # With the ties soft, ngspice loses some circuits that it solves with them hard:
            # what it said with them hard then stands.
            break
        solved = (found, largest, dict(ohms))
        # The second time each tie is as soft as its wire allows: a thousandth of what
        # holds the wire, by its resistors and by the junctions that carry its current.
        for wire in volts:
            holds = lets.get(wire, 0.0) + largest.get(wire, 0.0) / VT
            ohms[wire] = max(HOLD_OHMS, HOLD_PART / max(holds, 1e-30))
    if solved is None:
        return {"kind": "unsolved", "why": why}
    found, largest, ohms = solved
    beside = beside_shockley(kept, found)
    leaks = HOLD_LEAKS * LEAK * max([1.0, *(abs(value) for value in volts.values())])
    worst = {"over": 0.0}
    share = 0.0
    for number, wire in enumerate(volts):
        lacking = abs(found[f"vhold{number}#branch"])
        flows = largest.get(wire, 0.0)
        unseen = HOLD_PLACES * EPSILON * max(abs(volts[wire]), 1.0) / ohms[wire] + beside.get(wire, 0.0) + leaks
        if flows > 0.0:
            share = max(share, max(lacking - unseen, 0.0) / flows)
        over = lacking / (HOLD_SHARE * flows + unseen) if lacking > 0.0 else 0.0
        if over > worst["over"]:
            worst = {"over": over, "what": f"{wire}: held where Kislap has it ({volts[wire]:.9g} V), ngspice's equations lack {lacking:.3g} A there, beside {flows:.3g} A"}
    return {"kind": "agree" if worst["over"] <= 1.0 else "differ", "over": worst["over"], "what": worst.get("what", ""), "lack": share}


def by_itself(program, folder, name, bundle, volts):
    """The circuit as it is held, left to ngspice: where it comes to rest by itself."""
    rows = ["* " + bundle.get("test", name), *bundle["held"], f".options {ALIKE} {AT_REST}"]
    rows += [".control", "set numdgt=12", "op", "print all", ".endc", ".end"]
    printed = asked(program, folder, name + "-itself", rows)
    if printed is None:
        return {"kind": "unsolved", "why": "ngspice did not come back"}
    found = figures(printed)
    if not all(wire in found for wire in volts):
        return {"kind": "unsolved", "why": "ngspice did not solve it by itself"}
    worst = {"over": 0.0}
    apart = 0.0
    for wire, mine in volts.items():
        theirs = found[wire]
        apart = max(apart, abs(mine - theirs))
        over = abs(mine - theirs) / (REST_VOLTS + REST_SHARE * max(abs(mine), abs(theirs)))
        if over > worst["over"]:
            worst = {"over": over, "what": f"{wire}: Kislap {mine:.9g} V, ngspice by itself {theirs:.9g} V"}
    return {"kind": "agree" if worst["over"] <= 1.0 else "differ", "over": worst["over"], "what": worst.get("what", ""), "apart": apart}


def at_rest(program, folder, name, bundle):
    """A circuit at rest, held as it stands, asked of ngspice both ways."""
    volts = wires_of(bundle)
    if not volts:
        return {"kind": "unsolved", "why": "no wire of it has a part on it"}
    there = held_there(program, folder, name, bundle, volts)
    if there["kind"] == "unsolved":
        return there
    itself = by_itself(program, folder, name, bundle, volts)
    if itself["kind"] == "unsolved":
        return itself
    worse = there if there["over"] >= itself["over"] else itself
    return {
        "kind": "agree" if there["kind"] == itself["kind"] == "agree" else "differ",
        "over": worse["over"], "what": worse["what"], "apart": itself["apart"], "lack": there["lack"],
        "there": there["over"], "itself": itself["over"],
    }


def tried(program, folder, path, turn):
    """The check itself: one wire of a circuit at rest is moved, and both ways are asked."""
    bundle = read_bundle(path)
    volts = wires_of(bundle)
    wire = sorted(volts)[turn % len(volts)]
    by = (SELF_VOLTS + SELF_SHARE * abs(volts[wire])) * (1.0 if turn % 2 else -1.0)
    volts[wire] += by
    there = held_there(program, folder, path.stem + "-moved", bundle, volts)
    itself = by_itself(program, folder, path.stem + "-moved", bundle, volts)
    return {"file": path.name, "wire": wire, "by": by, "there": there["kind"] == "differ", "itself": itself["kind"] == "differ"}


def in_time(program, folder, name, bundle):
    """A circuit that still moved, run by ngspice from nothing to the moment Kislap stopped at."""
    length = bundle["time"]
    step = length / 2000.0
    if bundle["quickest"] > 0.0:
        step = min(step, 1.0 / (200.0 * bundle["quickest"]))
    if length / step > MOST_STEPS:
        return {"kind": "long", "why": "too many steps for a second opinion"}
    nodes = [node for node in bundle["volts"] if node in joined(bundle["whole"])]
    if not nodes:
        return {"kind": "unsolved", "why": "no wire of it has a part on it"}
    runs = []
    for label, reltol, finer in (("as", "1e-4", 1.0), ("finer", "1e-6", 4.0)):
        found = None
        for closely in CLOSELY:
            rows = ["* " + bundle.get("test", name), *bundle["whole"]]
            rows.append(f".options {ALIKE} reltol={reltol} chgtol=1e-16 trtol=1 {closely}")
            # It is run a hair past the moment, so that the moment is inside the run.
            rows += [".control", "set numdgt=12", f"tran {step / finer!r} {length * (1.0 + 1e-6)!r} 0 {step / finer!r} uic"]
            for number, node in enumerate(nodes):
                rows.append(f"meas tran at{number} find v({node}) at={length!r}")
                rows.append(f"meas tran hi{number} max v({node})")
                rows.append(f"meas tran lo{number} min v({node})")
            for begin in range(0, len(nodes), 6):
                rows.append("print " + " ".join(f"at{number} hi{number} lo{number}" for number in range(begin, min(begin + 6, len(nodes)))))
            rows += [".endc", ".end"]
            printed = asked(program, folder, f"{name}-{label}", rows)
            if printed is None:
                return {"kind": "unsolved", "why": "ngspice did not come back"}
            found = figures(printed)
            if all(f"at{number}" in found for number in range(len(nodes))):
                break
            found = None
        if found is None:
            return {"kind": "unsolved", "why": "ngspice did not run it to its end"}
        runs.append(found)
    easy, fine = runs
    swing = max([fine[f"hi{number}"] - fine[f"lo{number}"] for number in range(len(nodes))] or [0.0])
    allowed = TIME_VOLTS + TIME_SHARE * swing
    own = max(abs(easy[f"at{number}"] - fine[f"at{number}"]) for number in range(len(nodes))) / allowed
    worst = {"over": 0.0}
    for number, node in enumerate(nodes):
        mine, theirs = bundle["volts"][node], fine[f"at{number}"]
        over = abs(mine - theirs) / allowed
        if over > worst["over"]:
            worst = {"over": over, "what": f"{node}: Kislap {mine:.6g} V, ngspice {theirs:.6g} V, of a swing of {swing:.4g} V"}
    if own > OWN_TIME:
        return {"kind": "own", "why": "it keeps its own time: two runs of ngspice are apart themselves", "over": worst["over"], "own": own}
    return {"kind": "agree" if worst["over"] <= 1.0 else "differ", "over": worst["over"], "what": worst.get("what", ""), "own": own}


def judged(program, folder, path):
    bundle = read_bundle(path)
    name = path.stem
    if "none" in bundle:
        return bundle, {"check": "none", "kind": "none", "why": bundle["none"]}
    if bundle.get("rest") == "yes":
        return bundle, {"check": "rest", **at_rest(program, folder, name, bundle)}
    if bundle.get("touched") == "yes" or bundle.get("changed") == "yes":
        return bundle, {"check": "time", "kind": "left", "why": "a hand was on it while it ran"}
    if bundle.get("alone") != "yes":
        return bundle, {"check": "time", "kind": "left", "why": "something beside the solver worked in it"}
    return bundle, {"check": "time", **in_time(program, folder, name, bundle)}


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("folder", nargs="?", help="where the tests wrote their circuits down")
    parser.add_argument("--keep", help="keep what ngspice was given and what it said in this folder")
    parser.add_argument("--all", action="store_true", help="list every circuit")
    parser.add_argument("--where", action="store_true", help="say where ngspice is looked for")
    parser.add_argument("--least", type=int, default=0, help="end with 1 when fewer circuits than this were held against ngspice")
    arguments = parser.parse_args()

    places = where()
    program = next((place for place in places if place.exists()), None)
    if arguments.where:
        for place in places:
            print(("there:  " if place.exists() else "absent: ") + str(place))
        return
    if program is None:
        print("ngspice is not on this computer: no second opinion was asked for.")
        print("It is looked for at: " + ", ".join(str(place) for place in places))
        sys.exit(3)
    if not arguments.folder:
        parser.error("the folder the tests wrote their circuits into is needed")
    bundles = sorted(Path(arguments.folder).glob("*.txt"))
    if not bundles:
        sys.exit(f"no circuit was written into {arguments.folder}: were the tests run with KISLAP_SECOND set?")
    work = Path(arguments.keep) if arguments.keep else Path(arguments.folder) / "asked"
    work.mkdir(parents=True, exist_ok=True)

    with ThreadPoolExecutor(max_workers=6) as pool:
        results = list(pool.map(lambda path: judged(program, work, path), bundles))
        # The check tried: every so many of the circuits at rest that agree, with one wire moved.
        rested = [path for path, (_, result) in zip(bundles, results) if result["check"] == "rest" and result["kind"] == "agree"]
        sample = rested[::SELF_EVERY]
        trials = list(pool.map(lambda item: tried(program, work, item[1], item[0]), enumerate(sample)))
    if not arguments.keep:
        shutil.rmtree(work, ignore_errors=True)

    def count(check, kind):
        return sum(1 for _, result in results if result["check"] == check and result["kind"] == kind)

    reasons = {}
    for _, result in results:
        if result["kind"] in ("none", "left", "long", "unsolved", "own"):
            key = (result["check"], result["why"])
            reasons[key] = reasons.get(key, 0) + 1
    print(f"{len(results)} circuits were written down by the tests.")
    for check, title in (("rest", "At rest, held as they stand"), ("time", "In time, run from nothing")):
        agree, differ = count(check, "agree"), count(check, "differ")
        overs = sorted((result["over"] for _, result in results if result["check"] == check and result["kind"] == "agree"), reverse=True)
        closest = f"; the one furthest apart uses {overs[0]:.2f} of what is allowed" if overs else ""
        print(f"{title}: {agree + differ} held against ngspice, {agree} agree, {differ} differ{closest}.")
        if check == "rest" and agree + differ:
            both = [result for _, result in results if result["check"] == "rest" and result["kind"] in ("agree", "differ")]
            lack = max(result["lack"] for result in both)
            apart = max(result["apart"] for result in both)
            print(f"  Held where Kislap has them, ngspice's own equations lack {lack:.1e} of the largest current at a wire at the most.")
            print(f"  Left to itself, ngspice comes to rest {apart:.1e} V from where Kislap did at the most.")
    for (check, why), number in sorted(reasons.items(), key=lambda item: -item[1]):
        left = {"none": "not written for SPICE, it has", "rest": "at rest and not held:", "time": "in time and not held:"}[check]
        print(f"  {number:5d} {left} {why}")
    by_balance = sum(1 for trial in trials if trial["there"])
    by_distance = sum(1 for trial in trials if trial["itself"])
    # Left to itself the wire that was moved has to be found every time. Held there it is
    # not found where the wire hangs on nothing but its leak: no current says where such a
    # wire stands, which is what the second way of asking is for. Nine in ten it has to find.
    missed = [trial for trial in trials if not trial["itself"]]
    blind = by_balance < SELF_FOUND * len(trials)
    if trials:
        print(
            f"The check itself, tried on {len(trials)} of them with one wire moved by a millivolt and a thousandth: "
            f"held there it is found in {by_balance}, left to itself in {by_distance}."
        )
    for trial in missed[:20]:
        print(f"NOT FOUND (left to itself): {trial['file']}: {trial['wire']} moved by {trial['by']:.3g} V")
    if blind:
        print(f"NOT FOUND (held there) in more than one in ten: {len(trials) - by_balance} of {len(trials)}")
    differing = [(bundle, result) for bundle, result in results if result["kind"] == "differ"]
    for bundle, result in sorted(differing, key=lambda item: -item[1]["over"])[:40]:
        print(f"DIFFERS ({result['check']}, {result['over']:.1f} times what is allowed): {bundle['file']}: {result['what']}")
    if arguments.all:
        for bundle, result in results:
            print(
                f"{bundle['file']} | {result['check']} | {result['kind']} | {result.get('over', 0):.3f} | {result.get('own', 0):.3f} | "
                f"{result.get('what', result.get('why', ''))} | {result.get('apart', 0):.3e} | {result.get('lack', 0):.3e} | "
                f"{result.get('there', 0):.3f}"
            )
    held = sum(count(check, kind) for check in ("rest", "time") for kind in ("agree", "differ"))
    unwritten = count("none", "none")
    verdict = "all agree" if not differing else f"{len(differing)} differ"
    if missed or blind:
        verdict += ", and the check does not find a wire that was moved"
    # A check that has quietly stopped holding circuits looks, from outside, like one that
    # finds nothing: whoever knows how many there should be says so, and fewer is a failure.
    short = held < arguments.least
    if short:
        verdict += f", and that is fewer than the {arguments.least} there should be"
    print(
        f"{held} circuits held against ngspice, {verdict}: {count('rest', 'agree') + count('rest', 'differ')} at rest and "
        f"{count('time', 'agree') + count('time', 'differ')} in time; {unwritten} have a part SPICE has no word for, "
        f"{len(results) - held - unwritten} could not be held"
    )
    if differing or missed or blind or short or held == 0:
        sys.exit(1)


if __name__ == "__main__":
    main()
