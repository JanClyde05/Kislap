"""Puts the installer on GitHub, where the button of the website asks for it.

    python tools/publish_installer.py          says what it would do, and does nothing
    python tools/publish_installer.py --go     makes the release, and sends the installer

The installer (dist/setup/Kislap-Setup.exe, from tools/make_setup.ps1) is about 170 MB.
Netlify, which serves the website, counts every megabyte it sends against the month, and a
few dozen downloads of the installer would use the month up. A file of a release on GitHub
is sent by GitHub, without a count. So the button of the website asks for

    https://github.com/JanClyde05/Kislap/releases/latest/download/Kislap-Setup.exe

and GitHub answers with the file of the newest release. A new version reaches whoever
presses the button by being released here; the page itself then only needs its numbers
again (tools/make_site.ps1, and a deploy).

What it does, in this order: it makes a release for the version in Cargo.toml (0.1.20 gets
the tag v0.1.20) that nobody can see yet, sends the installer to it, and only then shows
it, so that nobody is ever sent to a release that has no file. Then it asks for the file by
the address of the button, and compares its size. The words of the release are what is new,
as store/LISTING.md has it for the Store, with how to install it and the SHA-256 of the
file.

    --commit HASH    what the tag points at: the commit the program was built from.
                     Without it, the newest commit. It has to be on GitHub already.

It asks git for the password that git itself uses for github.com, and shows it to nobody.
A version that is released already is left alone: what people have downloaded is not
changed afterwards. Raise the version instead.
"""

import hashlib
import http.client
import json
import os
import re
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SETUP = ROOT / "dist" / "setup" / "Kislap-Setup.exe"
LISTING = ROOT / "store" / "LISTING.md"
API = "https://api.github.com"
STORE = "https://apps.microsoft.com/detail/9N120L3790ZJ"
WHO_ASKS = "kislap-tools"


def git(*words):
    return subprocess.run(["git", *words], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()


def option(name):
    """What follows an option on the command line, or nothing."""
    if name in sys.argv and sys.argv.index(name) + 1 < len(sys.argv):
        return sys.argv[sys.argv.index(name) + 1]
    return None


def sha256(path):
    digest = hashlib.sha256()
    with open(path, "rb") as file:
        for block in iter(lambda: file.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def installer_version():
    """The version the installer says it is of, or nothing where that cannot be asked."""
    asked = subprocess.run(
        ["powershell", "-NoProfile", "-Command", f"(Get-Item -LiteralPath '{SETUP}').VersionInfo.FileVersion"],
        capture_output=True,
        text=True,
    )
    return asked.stdout.strip() or None


def password_of_git():
    """The password git uses for github.com. It is asked for without a window, and never printed."""
    quiet = dict(os.environ, GIT_TERMINAL_PROMPT="0", GCM_INTERACTIVE="never")
    answer = subprocess.run(
        ["git", "credential", "fill"],
        input="protocol=https\nhost=github.com\n\n",
        capture_output=True,
        text=True,
        cwd=ROOT,
        env=quiet,
        timeout=90,
    )
    for line in answer.stdout.splitlines():
        if line.startswith("password="):
            return line[len("password="):]
    raise SystemExit("git has no password for github.com. Push once, so that it asks for one, and run this again.")


def ask(method, address, password, body=None):
    """One question to GitHub, and its answer: the number of the answer, and what it said."""
    request = urllib.request.Request(address, method=method)
    request.add_header("Accept", "application/vnd.github+json")
    request.add_header("X-GitHub-Api-Version", "2022-11-28")
    request.add_header("User-Agent", WHO_ASKS)
    request.add_header("Authorization", f"Bearer {password}")
    data = None
    if body is not None:
        data = json.dumps(body).encode("utf-8")
        request.add_header("Content-Type", "application/json")
    try:
        with urllib.request.urlopen(request, data=data, timeout=90) as answer:
            text = answer.read().decode("utf-8")
            return answer.status, (json.loads(text) if text else {})
    except urllib.error.HTTPError as problem:
        text = problem.read().decode("utf-8", "replace")
        try:
            return problem.code, json.loads(text)
        except ValueError:
            return problem.code, {"message": text[:300]}


class Counted:
    """The file as it is sent, saying how far it is."""

    def __init__(self, path):
        self.file = open(path, "rb")
        self.size = path.stat().st_size
        self.sent = 0
        self.said = -1

    def read(self, amount=-1):
        block = self.file.read(amount)
        self.sent += len(block)
        step = self.sent * 20 // self.size
        if step != self.said:
            self.said = step
            print(f"  sent {self.sent / 1e6:4.0f} of {self.size / 1e6:.0f} MB", flush=True)
        return block


def send(release, password, path):
    """Sends the file to the release, and gives back what GitHub says it now has."""
    address = urllib.parse.urlsplit(release["upload_url"].split("{")[0] + "?name=" + urllib.parse.quote(path.name))
    line = http.client.HTTPSConnection(address.netloc, timeout=600, blocksize=1 << 20)
    body = Counted(path)
    line.request(
        "POST",
        f"{address.path}?{address.query}",
        body=body,
        headers={
            "Accept": "application/vnd.github+json",
            "Authorization": f"Bearer {password}",
            "Content-Type": "application/octet-stream",
            "Content-Length": str(body.size),
            "User-Agent": WHO_ASKS,
        },
    )
    answer = line.getresponse()
    text = answer.read().decode("utf-8", "replace")
    line.close()
    body.file.close()
    try:
        said = json.loads(text)
    except ValueError:
        said = {"message": text[:300]}
    if answer.status != 201:
        raise SystemExit(f"GitHub did not take the file ({answer.status}): {said.get('message')}")
    return said


def served(repository, name):
    """The size of the file that the button of the website is given."""
    request = urllib.request.Request(f"https://github.com/{repository}/releases/latest/download/{name}", method="HEAD")
    request.add_header("User-Agent", WHO_ASKS)
    with urllib.request.urlopen(request, timeout=90) as answer:
        return int(answer.headers.get("Content-Length") or 0)


def notes(digest, size):
    """The words of the release."""
    listing = LISTING.read_text(encoding="utf-8")
    found = re.search(r"\*\*What's new in this version\*\*\s+```\n(.*?)\n```", listing, re.DOTALL)
    if not found:
        raise SystemExit("store/LISTING.md no longer has what is new where it did")
    new = " ".join(found.group(1).split())
    return "\n".join([
        "Kislap is a free, live circuit lab for students of electronics. It runs on Windows 10 and 11, 64-bit.",
        "",
        "## To install it",
        "",
        f"Download **{SETUP.name}** below and open it. It needs no administrator and no account.",
        "",
        'Windows may say "Windows protected your PC". The installer is not signed by a publisher that Windows knows '
        "yet, and Windows says this about every such program: click **More info**, then **Run anyway**.",
        "",
        f"The same Kislap is in the [Microsoft Store]({STORE}), where Windows installs it and brings each new version "
        "by itself. A new version is there a few days after it is here, because Microsoft looks at each one first.",
        "",
        "## What is new",
        "",
        "In the words of its listing in the Store:",
        "",
        f"> {new}",
        "",
        "## To be sure of the file",
        "",
        f"- {SETUP.name} is {size:,} bytes.",
        f"- Its SHA-256 is `{digest}`. PowerShell gives it with `Get-FileHash {SETUP.name}`.",
        "",
        "Kislap is free under the PolyForm Noncommercial License 1.0.0. It may not be sold.",
        "",
    ])


def main():
    version = re.search(r'^version\s*=\s*"([^"]+)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8"), re.MULTILINE).group(1)
    tag = f"v{version}"
    found = re.search(r"github\.com[:/]([^/]+/[^/]+?)(?:\.git)?$", git("remote", "get-url", "origin"))
    if not found:
        raise SystemExit("the origin of this repository is not on github.com")
    repository = found.group(1)
    if not SETUP.exists():
        raise SystemExit(f"{SETUP} is not there: tools\\make_setup.ps1 makes it")
    made_for = installer_version()
    if made_for and made_for != f"{version}.0":
        raise SystemExit(f"{SETUP.name} is of version {made_for}, and Cargo.toml says {version}: make the installer again")
    commit = git("rev-parse", option("--commit") or "HEAD")
    if "origin/" not in git("branch", "-r", "--contains", commit):
        raise SystemExit(f"the commit {commit[:7]} is not on GitHub yet: push it first")
    size = SETUP.stat().st_size
    digest = sha256(SETUP)
    words = notes(digest, size)
    print(f"{repository}: the release {tag}, at the commit {commit[:7]}")
    print(f"{SETUP.name}: {size:,} bytes, SHA-256 {digest}")
    if "--go" not in sys.argv:
        print()
        print(words)
        print("Nothing was done. With --go it is.")
        return

    password = password_of_git()
    status, releases = ask("GET", f"{API}/repos/{repository}/releases?per_page=100", password)
    if status != 200:
        raise SystemExit(f"GitHub did not give its releases ({status}): {releases.get('message')}")
    release = next((each for each in releases if each["tag_name"] == tag), None)
    if release and not release["draft"]:
        raise SystemExit(f"{tag} is released already, and is left as it is: raise the version")
    described = {"tag_name": tag, "target_commitish": commit, "name": f"Kislap {version}", "body": words, "draft": True}
    if release is None:
        status, release = ask("POST", f"{API}/repos/{repository}/releases", password, described)
        if status != 201:
            raise SystemExit(f"GitHub did not make the release ({status}): {release.get('message')}")
        print("the release is made, and nobody sees it yet", flush=True)
    else:
        # A release from a run that was stopped: its words are written again, and what it has
        # of the file is taken away, for GitHub takes no second file of the same name.
        ask("PATCH", release["url"], password, described)
        for part in release.get("assets", []):
            if part["name"] == SETUP.name:
                ask("DELETE", part["url"], password)
        print("a release that was begun before is taken up again", flush=True)

    part = send(release, password, SETUP)
    if part.get("size") != size:
        raise SystemExit(f"GitHub has {part.get('size')} bytes of the file, and it is {size}: run this again")
    status, shown = ask("PATCH", release["url"], password, {"draft": False, "make_latest": "true"})
    if status != 200:
        raise SystemExit(f"GitHub did not show the release ({status}): {shown.get('message')}")
    print(f"released: {shown['html_url']}", flush=True)

    # GitHub takes a moment to know which release is the newest.
    given = 0
    for _ in range(10):
        try:
            given = served(repository, SETUP.name)
        except urllib.error.URLError:
            given = 0
        if given == size:
            break
        time.sleep(4)
    if given != size:
        raise SystemExit(f"the address of the button gives {given} bytes, and the file is {size}: look at the release")
    print(f"the button of the website is given the file: {given:,} bytes")


if __name__ == "__main__":
    main()
