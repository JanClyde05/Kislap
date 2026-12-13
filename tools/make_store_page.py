"""Makes the page an update of Kislap is sent to the Microsoft Store from.

    python tools/make_store_page.py
    python tools/make_store_page.py --sent

The words of the listing, the notes for those who certify it and the reason for
`runFullTrust` are in store/LISTING.md, each in a block of its own under its name. Sending
an update means choosing one file and pasting one text; sending Kislap in for the first
time means pasting a dozen texts into as many boxes of Partner Center, and choosing a dozen
files. This writes store/upload/update.html: the four steps of an update first, then
everything, in the order Partner Center has it, and every text and every path with a
button that copies it. The page is made from store/LISTING.md and holds nothing of its own,
so there is one place to change a word.

What the Store has is not always the version before this one, for versions are packed and
passed over. store/SENT.md keeps the listing as it was last sent in, box by box, and the
page is held against it: step 3 names every box that is no longer as the Store has it, with
its text, and every picture that was taken again. With --sent nothing is made: the listing
as it stands is kept in store/SENT.md, which is done on the day an update is sent in.

The package it names is the one of the version in Cargo.toml, which must be in
store/upload already: tools/make_msix.py puts it there, and store/update.ps1 does both.

It needs nothing but Python. The page works from the disk, with no network.
"""

import hashlib
import html
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
STORE = ROOT / "store" / "LISTING.md"
PICTURES = ROOT / "store" / "pictures"
UPLOAD = ROOT / "store" / "upload"
OUT = UPLOAD / "update.html"
SENT = ROOT / "store" / "SENT.md"

# A name in bold, whatever stands after it on its line, and the block under it.
BLOCK = re.compile(r"\*\*([^*\n]+)\*\*[^\n]*\n(?:[^\n`]*\n)*?\n?```\n(.*?)\n```", re.S)
# A row of the table of screenshots: the file, and what is written under it.
SHOT = re.compile(r"^\| `([^`]+\.png)` \| (.+?) \|$", re.M)
VERSION = re.compile(r'^version\s*=\s*"(\d+)\.(\d+)\.(\d+)"', re.M)
ADDRESS = re.compile(r"^- (Privacy policy URL|Website|Support contact)[^`]*`([^`]+)`", re.M | re.S)
# What says, in store/SENT.md, which version its listing was sent in with.
SENT_WITH = re.compile(r"sent in with version (\d+\.\d+\.\d+)")
WHATS_NEW = "What's new in this version"
# The logos of the listing: pictures beside the screenshots, with no row in the table of those.
LOGOS = ("tile-300.png", "poster-720x1080.png", "box-1080.png")
# The trailer of the listing, which tools/make_trailer.py makes, and the two pictures that go with it.
TRAILER = UPLOAD / "Kislap-trailer.mp4"
TRAILER_CARD = "trailer-1920x1080.png"
HERO = "hero-1920x1080.png"
# What is said of a file the Store does not have yet, by the kind of box it goes into.
NEW_FILE = {
    "Trailer": "is new. Further down the page of the listing, under <b>Trailers</b>, add this file",
    "Trailer thumbnail": "is the picture the Store shows before the trailer plays: it is asked for beside the trailer",
    "Super hero art": "is new, and the trailer needs it: the Store puts a trailer at the head of a listing only when "
    "the listing has <b>16:9 Super hero art</b>, which is asked for among its images",
}
# The boxes that are not on the page of the listing, and the section of Partner Center each is in.
ELSEWHERE = {
    "Privacy policy URL": "Properties",
    "Website": "Properties",
    "Support contact": "Properties",
    "Notes for certification": "Submission options",
    "Why the package asks for `runFullTrust`": "Submission options",
}
# The boxes that are a box for every line, and what a line of them is.
LINES = {"Product features": "feature", "Keywords": "keyword"}
# How many letters a box takes, where Partner Center says so.
MOST = {"Description": 10000, "Short description": 1000, "Product features": 200, "Trailer title": 255}

STYLE = """
body { margin: 0; background: #09090b; color: #e4e4e7; font: 15px/1.55 "Segoe UI", system-ui, sans-serif; }
main { max-width: 880px; margin: 0 auto; padding: 28px 22px 80px; }
h1 { font-size: 28px; margin: 0 0 4px; color: #fff; }
h2 { font-size: 19px; margin: 38px 0 6px; padding-top: 18px; border-top: 1px solid #27272a; color: #fbbf24; }
h3 { font-size: 15px; margin: 20px 0 6px; color: #fff; }
p, li { color: #d4d4d8; }
.lead { color: #a1a1aa; margin: 0 0 18px; }
.field { margin: 10px 0 16px; border: 1px solid #27272a; border-radius: 10px; background: #18181b; }
.head { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 8px 12px; border-bottom: 1px solid #27272a; }
.name { font-weight: 600; color: #fff; }
.count { color: #71717a; font-size: 12.5px; margin-left: 8px; font-weight: 400; }
pre { margin: 0; padding: 12px; white-space: pre-wrap; word-break: break-word; font: 13.5px/1.5 Consolas, "Cascadia Mono", monospace; color: #e4e4e7; }
button { border: 0; border-radius: 999px; padding: 6px 16px; background: #fbbf24; color: #18181b; font: 600 13px "Segoe UI", sans-serif; cursor: pointer; white-space: nowrap; }
button.done { background: #34d399; }
.choose { border-left: 3px solid #fbbf24; padding: 2px 0 2px 14px; margin: 10px 0; }
.choose b { color: #fff; }
.step { display: inline-block; width: 26px; height: 26px; line-height: 26px; margin-right: 8px; border-radius: 50%; background: #fbbf24; color: #18181b; font-weight: 700; text-align: center; }
details { margin-top: 44px; border-top: 1px solid #27272a; padding-top: 14px; }
summary { cursor: pointer; font-size: 19px; color: #fbbf24; font-weight: 600; }
.note { color: #a1a1aa; font-size: 13.5px; }
a { color: #fbbf24; }
"""

SCRIPT = """
function copyFrom(button) {
  var text = button.closest('.field').querySelector('pre').innerText;
  var done = function () {
    var said = button.innerText;
    button.innerText = 'Copied';
    button.classList.add('done');
    setTimeout(function () { button.innerText = said; button.classList.remove('done'); }, 1400);
  };
  var byHand = function () {
    var box = document.createElement('textarea');
    box.value = text;
    document.body.appendChild(box);
    box.select();
    document.execCommand('copy');
    document.body.removeChild(box);
    done();
  };
  if (navigator.clipboard && window.isSecureContext) {
    navigator.clipboard.writeText(text).then(done, byHand);
  } else {
    byHand();
  }
}
"""


def field(name, text, most=None):
    """A text to paste, under its name, with the button that copies it."""
    count = f"{len(text)} of {most} letters" if most else ""
    return (
        '<div class="field"><div class="head">'
        f'<span class="name">{html.escape(name)}<span class="count">{count}</span></span>'
        '<button onclick="copyFrom(this)">Copy</button></div>'
        f"<pre>{html.escape(text)}</pre></div>"
    )


def choose(*lines):
    """What to choose or tick in a section, a line for each thing."""
    return '<div class="choose">' + "".join(f"<p>{line}</p>" for line in lines) + "</div>"


def versions():
    """The version of Kislap, as Cargo.toml has it, and the version of its package."""
    found = VERSION.search((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    if not found:
        raise SystemExit("Cargo.toml does not say the version of Kislap")
    major, minor, patch = (int(number) for number in found.groups())
    return f"{major}.{minor}.{patch}", f"{major + 1}.{minor}.{patch}.0"


def print_of(picture):
    """A picture by a print of its file: two files with the same print are the same picture."""
    return hashlib.sha256(picture.read_bytes()).hexdigest()[:16] if picture.exists() else "not there"


def boxes(text):
    """Everything of a listing that is typed, pasted or added, under the name of its box."""
    found = {name.strip(): body for name, body in BLOCK.findall(text)}
    found.update(dict(ADDRESS.findall(text)))
    for name, caption in SHOT.findall(text):
        found[f"Screenshot {name}"] = print_of(PICTURES / name)
        found[f"Caption of {name}"] = caption
    for name in LOGOS:
        found[f"Logo {name}"] = print_of(PICTURES / name)
    if "Trailer title" in found:
        # The title is typed where the trailer is added, so it stands beside it.
        title = found.pop("Trailer title")
        found[f"Trailer {TRAILER.name}"] = print_of(TRAILER)
        found[f"Trailer thumbnail {TRAILER_CARD}"] = print_of(PICTURES / TRAILER_CARD)
        found["Trailer title"] = title
        found[f"Super hero art {HERO}"] = print_of(PICTURES / HERO)
    return found


def file_of(name):
    """The file a box takes, where it takes a file and no words: a picture, or the trailer."""
    kind, _, file = name.rpartition(" ")
    if "." not in file:
        # The title of the trailer is words, though its name begins as that of the film does.
        return None
    if kind in ("Screenshot", "Logo", "Trailer thumbnail", "Super hero art"):
        return PICTURES / file
    return UPLOAD / file if kind == "Trailer" else None


def sent():
    """The version the listing was last sent in with, and that listing box by box: (None, {}) if none is kept."""
    if not SENT.exists():
        return None, {}
    text = SENT.read_text(encoding="utf-8")
    named = SENT_WITH.search(text)
    if not named:
        raise SystemExit("store/SENT.md does not say the version its listing was sent in with: --sent writes it anew")
    return named.group(1), {name.strip(): body for name, body in BLOCK.findall(text)}


def sent_paper(version, now, note=""):
    """The paper that keeps a listing as it was sent in, every box under its name."""
    head = [
        "# What the Store has of Kislap: its listing as it was last sent in",
        "",
        f"The listing as it was sent in with version {version}, box by box: the words of each box, and",
        "for each picture the head of the SHA-256 of its file, by which a picture that was taken again",
        "is told from one that was not. `python tools\\make_store_page.py --sent` writes this file out",
        "of `store/LISTING.md` on the day an update is sent in, and nobody writes in it by hand. The",
        "page of the next update, `store/upload/update.html`, is held against it and names every box",
        "that is no longer as the Store has it.",
        "",
    ]
    if note:
        head += [note, ""]
    return "\n".join(head + [f"**{name}**\n\n```\n{value}\n```\n" for name, value in now.items()])


def keep_sent():
    """Keeps the listing as it stands as the one that was sent in: the next update is held against it."""
    now = boxes(STORE.read_text(encoding="utf-8"))
    named = re.match(r"Version (\d+\.\d+\.\d+)\.", now.get(WHATS_NEW, ""))
    if not named:
        raise SystemExit(f'"{WHATS_NEW}" in store/LISTING.md does not begin with "Version" and a number')
    SENT.write_text(sent_paper(named.group(1), now), encoding="utf-8", newline="\n")
    if sent() != (named.group(1), now):
        raise SystemExit("store/SENT.md does not read back as it was written: a box holds what ends a block")
    print(SENT)
    return 0


def box_again(name, text, before):
    """What is done with one box that is no longer as it was sent in: what to do, and what to paste or add."""
    bold = f"<b>{html.escape(name)}</b>"
    if text is None:
        return [choose(f"{bold} is no longer part of the listing: take it out, or empty its box.")]
    where = file_of(name)
    if where:
        said = (
            "was made again: take the old one out and add this file in its place"
            if before
            else NEW_FILE.get(name.rpartition(" ")[0], "is new: add this file, in the place it has further down this page")
        )
        return [choose(f"{bold} {said}."), field(name, str(where))]
    if name == "Product name":
        # Not a box to type in: a list of the names that are reserved for the product.
        return [choose(f'{bold}: it is a list of the names that are reserved for Kislap. Choose "{html.escape(text)}" in it.')]
    if name in LINES and before is not None:
        out = [line for line in before.splitlines() if line not in text.splitlines()]
        come = [line for line in text.splitlines() if line not in before.splitlines()]
        parts = []
        for place, line in enumerate(come):
            if place < len(out):
                said = f'{bold}: find the box that reads "{html.escape(out[place])}", and paste this over it.'
            else:
                said = f"{bold}: put this into the next empty box."
            parts += [choose(said), field(f"New {LINES[name]}", line, MOST.get(name))]
        parts += [choose(f'{bold}: empty the box that reads "{html.escape(line)}".') for line in out[len(come):]]
        return parts or [
            choose(f"{bold} has the same lines in another order: they are further down this page, as they are to stand.")
        ]
    most = 200 if name.startswith("Caption of ") else MOST.get(name)
    said = "click in the box, press Ctrl+A, and paste this over what is there" if before is not None else "it is new: paste this into its box"
    return [choose(f"{bold}: {said}."), field(name, text, most)]


def again(now, was):
    """What is done with every box that is no longer as it was sent in: the parts for the page of the listing,
    and those for the other sections of Partner Center under the names of the sections."""
    here, elsewhere = [], {}
    for name in [*now, *(name for name in was if name not in now)]:
        if name == WHATS_NEW or now.get(name) == was.get(name):
            continue
        parts = elsewhere.setdefault(ELSEWHERE[name], []) if name in ELSEWHERE else here
        parts += box_again(name, now.get(name), was.get(name))
    return here, elsewhere


def rest_of_listing(sent_version, here, elsewhere):
    """What step 3 says after the words of what is new: every other box that is no longer as the Store has it."""
    if sent_version is None:
        return [
            choose(
                "Nothing else on that page needs a change, unless the description, a feature or a screenshot has "
                "changed since the last time: then they are further down this page, each with its button. This page "
                "cannot tell, for store\\SENT.md, which keeps the listing as it was last sent in, is not there.",
                "Click <b>Save</b>.",
            )
        ]
    if here:
        parts = [
            choose(
                f"The Store has the listing as it was sent in with version {sent_version}. This, on the same page, "
                "is no longer as it was then, and is put right now. A box that already reads as its new text is left "
                "as it is."
            ),
            *here,
        ]
    else:
        parts = [choose(f"Nothing else on that page needs a change: it is as it was sent in with version {sent_version}.")]
    parts.append(choose("Click <b>Save</b>."))
    for section, there in elsewhere.items():
        parts += [choose(f"One more section is no longer as it was sent in. Click <b>{section}</b>."), *there]
        parts.append(choose("Click <b>Save</b>."))
    return parts


def tried():
    """Holds the comparison against a listing that was made up, in which six things were changed. Every one has to
    be named in its place, and a listing that is as it was sent in has to give nothing. What is wrong comes back."""
    was = {
        "Description": "The words before.",
        WHATS_NEW: "Version 0.0.1. Before.",
        "Product features": "One\nTwo\nThree",
        "Website": "https://before.example",
        "Screenshot 01-home.png": "0000",
        "Caption of 09-gone.png": "A picture that is gone",
    }
    now = {
        "Description": "The words now.",
        WHATS_NEW: "Version 0.0.2. Now.",
        "Product features": "One\nTwo, changed\nThree\nFour",
        "Website": "https://now.example",
        "Screenshot 01-home.png": "1111",
        "Trailer film.mp4": "2222",
        "Trailer title": "The title of a film",
    }
    here, elsewhere = again(now, was)
    listing, properties = "".join(here), "".join(elsewhere.get("Properties", []))
    wrong = [
        f"a change is not named on the page of the listing: {wanted}"
        for wanted in ("The words now.", 'reads "Two"', "Two, changed", "Four", "01-home.png", "09-gone.png")
        if wanted not in listing
    ]
    if "https://now.example" not in properties or "https://now.example" in listing:
        wrong.append("a changed address is not named under Properties, where it is typed")
    if "film.mp4" not in listing or "<b>Trailer title</b>: it is new: paste this into its box" not in listing:
        wrong.append("a trailer and its title are not told apart: one is a file to add, the other words to paste")
    if "0.0.2" in listing + properties:
        wrong.append("what is new is named a second time")
    if again(was, was) != ([], {}):
        wrong.append("a listing that is as it was sent in is said to have changed")
    return wrong


def trailer_fields(blocks):
    """What the listing has of a trailer, for the page of everything: nothing, where it has none."""
    if "Trailer title" not in blocks:
        return []
    return [
        "<h3>Trailer, and the art it needs</h3>",
        choose("Under <b>Trailers</b>, add the film. It asks for its thumbnail and its title with it."),
        field("Trailer", str(TRAILER)),
        field("Its thumbnail, 1920 by 1080", str(PICTURES / TRAILER_CARD)),
        field("Its title", blocks["Trailer title"], 255),
        choose(
            "Among the images of the listing, as <b>16:9 Super hero art</b>: without it the Store does not put the "
            "trailer at the head of the listing."
        ),
        field("16:9 Super hero art, 1920 by 1080", str(PICTURES / HERO)),
    ]


def update(version, package_file, blocks, rest):
    """The four steps of an update, each with what it needs behind a button."""
    return [
        f"<h1>Kislap {version}: updating it in the Microsoft Store</h1>",
        '<p class="lead">Four steps, about ten minutes, most of them the upload. Press Copy, click the box in '
        "Partner Center, press Ctrl+V. A path is pasted into the File name box of the window that asks for a file. "
        "The words on Partner Center's buttons may differ a little from the ones here.</p>",

        "<h2>Before the first step: is the Store ready for it?</h2>",
        choose(
            'Open <a href="https://partner.microsoft.com/dashboard/apps-and-games/overview">Partner Center, Apps and games</a> '
            "and click <b>Kislap</b>.",
            "If the last submission still says <b>In certification</b>, the Store takes nothing new: wait for the e-mail "
            "that says it is published. One submission at a time is all it has.",
            "A submission that is still being certified can also be taken back: the card that shows its "
            "certification has three dots, and <b>Cancel certification</b> is under them. It is then open again, and "
            "this version goes into it in place of the one that waited: go on at step 2. If Kislap was never in the "
            "Store, empty the box <b>What's new in this version</b> at step 3 and paste nothing into it, for nobody "
            "has a version before this one.",
            "When it says <b>In the Store</b>, go on.",
        ),

        '<h2><span class="step">1</span>Start the update</h2>',
        choose(
            "On the page of Kislap (Application overview), under <b>Product release</b>, click <b>Start update</b>. "
            "The new submission begins as a copy of the last one: everything that was typed is still there.",
        ),

        '<h2><span class="step">2</span>Put the new package in</h2>',
        choose(
            "Click <b>Packages</b>.",
            "Click <b>browse your files</b> (or drag the file in) and give it this file. It is "
            f"{package_file.stat().st_size / 1e6:.0f} MB: the upload takes some minutes.",
        ),
        field("The package", str(package_file)),
        choose(
            "Wait until it says the package was validated.",
            "The package that was there before may stay or go: at the end of its line are three dots, and <b>Remove</b> "
            "is under them. The Store gives everybody the newest either way.",
            "Click <b>Save</b>.",
        ),

        '<h2><span class="step">3</span>Say what is new</h2>',
        choose(
            "Click <b>Store listings</b>, then <b>English (United States)</b>.",
            "Find the box <b>What's new in this version</b>. Click in it, press Ctrl+A to mark what is there, and paste "
            "this over it.",
        ),
        field("What's new in this version", blocks["What's new in this version"], 1500),
        *rest,

        '<h2><span class="step">4</span>Send it</h2>',
        choose(
            "Back on the overview every section says <b>Complete</b>. Click <b>Submit for certification</b> "
            "(it may say <b>Submit to the Store</b>).",
            "Certification takes up to three working days, and an update is usually quicker than the first time. "
            "Partner Center writes an e-mail when it is published, or when something has to be changed: then send on "
            "what it says, for it names the rule and what was seen.",
            "Afterwards, write the day into the table at the head of store\\README.md and run "
            "<b>python tools\\make_store_page.py --sent</b>: it keeps the listing as it was sent in, and the next "
            "update is held against it.",
        ),
    ]


def page():
    text = STORE.read_text(encoding="utf-8")
    blocks = {name.strip(): body for name, body in BLOCK.findall(text)}
    shots = SHOT.findall(text)
    addresses = dict(ADDRESS.findall(text))
    wanted = [
        "Product name", "Short description", "Description", "What's new in this version", "Product features",
        "Keywords", "Copyright and trademark info", "Additional license terms", "Developed by",
        "Why the package asks for `runFullTrust`", "Notes for certification",
    ]
    missing = [name for name in wanted if name not in blocks]
    missing += [name for name in ("Privacy policy URL", "Website", "Support contact") if name not in addresses]
    if missing or not shots:
        raise SystemExit(f"store/LISTING.md has no block for: {', '.join(missing) or 'the screenshots'}")
    version, packed = versions()
    if f"Version {version}." not in blocks["What's new in this version"]:
        raise SystemExit(
            f'"What\'s new in this version" in store/LISTING.md does not begin with "Version {version}.": '
            "it is still the text of the version before"
        )
    package_file = UPLOAD / f"Kislap-{packed}.msix"
    if "Trailer title" in blocks:
        for needed in (TRAILER, PICTURES / TRAILER_CARD, PICTURES / HERO):
            if not needed.exists():
                raise SystemExit(f"{needed} is not there: tools/make_trailer.py makes it")
    if not package_file.exists():
        raise SystemExit(f"{package_file} is not there: make it first (tools/make_msix.py, or store/update.ps1)")
    for name, _ in shots:
        if not (PICTURES / name).exists():
            raise SystemExit(f"{PICTURES / name} is not there: tools/make_store_pictures.py takes it")

    faults = tried()
    if faults:
        raise SystemExit("the page cannot tell what has changed since the listing was sent in: " + "; ".join(faults))
    sent_version, was = sent()
    here, elsewhere = again(boxes(text), was) if sent_version else ([], {})
    parts = update(version, package_file, blocks, rest_of_listing(sent_version, here, elsewhere))
    parts += [
        "<details><summary>Everything, as it is sent in the first time</summary>",
        '<p class="lead">All that Partner Center asks for, in the order it asks. An update needs none of it but what '
        "has changed.</p>",

        "<h2>0. Where to begin</h2>",
        choose(
            'Open <a href="https://partner.microsoft.com/dashboard/apps-and-games/overview">Partner Center, Apps and games</a> '
            "and click <b>Kislap</b>.",
            "Click <b>Start your submission</b> (or <b>Start submission</b>). A list of sections appears: each is done "
            "below, and each has a <b>Save</b> button at its foot.",
        ),

        "<h2>1. Pricing and availability</h2>",
        choose(
            "<b>Markets</b>: leave all of them ticked.",
            "<b>Audience / Visibility</b>: Public audience. Make this product available and discoverable in the Store.",
            "<b>Schedule</b>: release as soon as possible. No end date.",
            "<b>Pricing</b>: <b>Free</b>. <b>Free trial</b>: none. No sale.",
            "Save.",
        ),

        "<h2>2. Properties</h2>",
        choose(
            "<b>Category</b>: Education. Subcategory, if it asks: Instructional tools.",
            "<b>Does this product access, collect or transmit personal information?</b> Yes. (A member types an e-mail "
            "address or an ID number to sign in, and that is sent to the club's list.)",
        ),
        field("Privacy policy URL", addresses["Privacy policy URL"]),
        field("Website", addresses["Website"]),
        field("Support contact info", addresses["Support contact"]),
        choose(
            "<b>System requirements</b>: tick <b>Keyboard</b> and <b>Mouse</b> in both columns (Minimum and Recommended). "
            "<b>Memory</b>: 4 GB minimum, 8 GB recommended. <b>DirectX</b>: leave Minimum empty, Recommended 12. "
            "Leave the rest empty.",
            "<b>Product declarations</b>: leave them as they come. Do <b>not</b> tick &quot;tested to meet accessibility "
            "guidelines&quot;, and do not tick anything about purchases or drivers.",
            "Save.",
        ),

        "<h2>3. Age ratings</h2>",
        choose(
            "Kind of product: <b>Reference, News, or Educational</b> (if that is not offered: all other app types).",
            "Answer <b>No</b> to every question: no violence, no bad language, nothing about drugs or gambling, users do "
            "not talk to each other or share anything, it does not share where the user is, nothing is bought in it, "
            "and it is not a web browser.",
            "Save, and then confirm the ratings it shows. They come out as suitable for everybody.",
        ),

        "<h2>4. Packages</h2>",
        choose(
            "Click <b>browse your files</b> (or drag the file in) and give it this file. It is "
            f"{package_file.stat().st_size / 1e6:.0f} MB: the upload takes some minutes.",
        ),
        field("The package", str(package_file)),
        choose(
            "Wait until it says the package was validated. <b>Device family</b>: Windows 10/11 Desktop stays ticked.",
            "If it complains about the name or the publisher, stop and say what it says: nothing else on this page "
            "will mend that.",
            "Save.",
        ),

        "<h2>5. Store listing: English (United States)</h2>",
        choose("If it asks for a language first, add <b>English (United States)</b>, then open it."),
        field("Product name", blocks["Product name"]),
        field("Description", blocks["Description"], 10000),
        field("What's new in this version", blocks["What's new in this version"], 1500),
        "<h3>Product features: one box for each line</h3>",
    ]
    for number, feature in enumerate(blocks["Product features"].splitlines(), 1):
        parts.append(field(f"Feature {number}", feature, 200))
    parts.append("<h3>Screenshots (Desktop): add them in this order, each with its caption</h3>")
    for name, caption in shots:
        parts.append(field(f"Screenshot {name}", str(PICTURES / name)))
        parts.append(field(f"Caption of {name}", caption, 200))
    parts += [
        "<h3>Store logos (they are optional, and make the page look finished)</h3>",
        field("1:1 app tile icon, 300 by 300", str(PICTURES / "tile-300.png")),
        field("2:3 poster art, 720 by 1080", str(PICTURES / "poster-720x1080.png")),
        field("1:1 box art, 1080 by 1080", str(PICTURES / "box-1080.png")),
        *trailer_fields(blocks),
        "<h3>Further down the same page</h3>",
        field("Short description", blocks["Short description"], 1000),
        "<h3>Search terms (keywords): one box for each line</h3>",
    ]
    for number, keyword in enumerate(blocks["Keywords"].splitlines(), 1):
        parts.append(field(f"Search term {number}", keyword, 30))
    parts += [
        field("Copyright and trademark info", blocks["Copyright and trademark info"]),
        field("Additional license terms", blocks["Additional license terms"]),
        field("Developed by", blocks["Developed by"]),
        choose("Leave everything else on this page empty (short title, voice title, and trailers where none is given above). Save."),

        "<h2>6. Submission options</h2>",
        choose("<b>Publishing hold options</b>: publish this submission as soon as it passes certification."),
        field("Notes for certification", blocks["Notes for certification"]),
        choose(
            "Under <b>Restricted capabilities</b> it asks why the package needs <b>runFullTrust</b>. "
            "(The box is only there after the package has been uploaded.)"
        ),
        field("Why runFullTrust is needed", blocks["Why the package asks for `runFullTrust`"]),
        choose("Save."),

        "<h2>7. Send it</h2>",
        choose(
            "Back on the overview every section says <b>Complete</b>. Click <b>Submit to the Store</b> (or <b>Submit for "
            "certification</b>).",
            "Certification takes up to three working days. Partner Center writes an e-mail when it has passed or when "
            "something has to be changed. If it comes back, send what it says: it names the rule and what was seen.",
        ),
        "</details>",
        '<p class="note">Made by tools/make_store_page.py from store/LISTING.md. Change a word there, and make this page again.</p>',
    ]
    return (
        '<!doctype html><html lang="en"><head><meta charset="utf-8">'
        f"<title>Kislap {version}: updating it in the Microsoft Store</title>"
        f"<style>{STYLE}</style></head><body><main>" + "\n".join(parts) + f"</main><script>{SCRIPT}</script></body></html>\n"
    )


def main():
    if sys.argv[1:] == ["--sent"]:
        return keep_sent()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(page(), encoding="utf-8", newline="\n")
    print(OUT)
    return 0


if __name__ == "__main__":
    sys.exit(main())
