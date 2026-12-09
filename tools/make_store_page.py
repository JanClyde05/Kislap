"""Makes the page an update of Kislap is sent to the Microsoft Store from.

    python tools/make_store_page.py

The words of the listing, the notes for those who certify it and the reason for
`runFullTrust` are in store/LISTING.md, each in a block of its own under its name. Sending
an update means choosing one file and pasting one text; sending Kislap in for the first
time means pasting a dozen texts into as many boxes of Partner Center, and choosing a dozen
files. This writes store/upload/update.html: the four steps of an update first, then
everything, in the order Partner Center has it, and every text and every path with a
button that copies it. The page is made from store/LISTING.md and holds nothing of its own,
so there is one place to change a word.

The package it names is the one of the version in Cargo.toml, which must be in
store/upload already: tools/make_msix.py puts it there, and store/update.ps1 does both.

It needs nothing but Python. The page works from the disk, with no network.
"""

import html
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
STORE = ROOT / "store" / "LISTING.md"
PICTURES = ROOT / "store" / "pictures"
UPLOAD = ROOT / "store" / "upload"
OUT = UPLOAD / "update.html"

# A name in bold, whatever stands after it on its line, and the block under it.
BLOCK = re.compile(r"\*\*([^*\n]+)\*\*[^\n]*\n(?:[^\n`]*\n)*?\n?```\n(.*?)\n```", re.S)
# A row of the table of screenshots: the file, and what is written under it.
SHOT = re.compile(r"^\| `([^`]+\.png)` \| (.+?) \|$", re.M)
VERSION = re.compile(r'^version\s*=\s*"(\d+)\.(\d+)\.(\d+)"', re.M)
ADDRESS = re.compile(r"^- (Privacy policy URL|Website|Support contact)[^`]*`([^`]+)`", re.M | re.S)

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


def update(version, package_file, blocks):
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
        choose(
            "Nothing else on that page needs a change, unless store\\README.md says that the description or the "
            "screenshots are new this time: then they are further down this page, each with its button.",
            "Click <b>Save</b>.",
        ),

        '<h2><span class="step">4</span>Send it</h2>',
        choose(
            "Back on the overview every section says <b>Complete</b>. Click <b>Submit for certification</b> "
            "(it may say <b>Submit to the Store</b>).",
            "Certification takes up to three working days, and an update is usually quicker than the first time. "
            "Partner Center writes an e-mail when it is published, or when something has to be changed: then send on "
            "what it says, for it names the rule and what was seen.",
            "Afterwards, write the day into the table at the head of store\\README.md, so that the next update knows "
            "what the Store has.",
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
    if not package_file.exists():
        raise SystemExit(f"{package_file} is not there: make it first (tools/make_msix.py, or store/update.ps1)")
    for name, _ in shots:
        if not (PICTURES / name).exists():
            raise SystemExit(f"{PICTURES / name} is not there: tools/make_store_pictures.py takes it")

    parts = update(version, package_file, blocks)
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
        choose("Leave everything else on this page empty (short title, voice title, trailers). Save."),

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
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(page(), encoding="utf-8", newline="\n")
    print(OUT)
    return 0


if __name__ == "__main__":
    sys.exit(main())
