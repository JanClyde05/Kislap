r"""A real browser opens the page of a board, and the two speak over a WebSocket.

Kislap is run with the circuit "ESP32: a page that works the circuit live" and its servers
are opened to this computer. Edge or Chrome is then run without a window and driven through
its debugging port: it loads the page the board serves, the page opens its WebSocket to the
board, the slider of the page is moved, and the BOOT button of the board is held and let
go. What the page shows and what the board does are checked at each step.

This is the check that the things a student makes for a browser work in a browser: a page
with its own script, at the address the board has on this computer, with the board's other
server one port above it.

    python tools/browser_check.py [--program PATH\kislap.exe]

The circuit is one of the Arcade Club, so the Kislap that is tried has to be one that was
built for the tests (`--features club-test`): it is signed in with `--member`, without the
club's list being asked. `tools\check.ps1` builds it so.

Ends with 0 when all is well, with 1 when something is not, and with 2 when there is no
browser or no program to try it with.
"""

import argparse
import base64
import json
import os
import shutil
import socket
import struct
import subprocess
import sys
import tempfile
import time
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BROWSERS = [
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
]
SCRIPT = """wait 3.5
select U1
set U1=open
wait 1.0
dump open.json
wait 14
dump slid.json
set U1=boot:down
wait 1.0
dump down.json
wait 5
set U1=boot:up
wait 1.0
dump up.json
wait 4
quit
"""
READ_PAGE = """JSON.stringify({
  state: document.getElementById('state').textContent,
  led: document.getElementById('ledSays').textContent,
  knob: document.getElementById('knobSays').textContent,
  boot: document.getElementById('boot').className,
  count: document.getElementById('count').textContent,
  last: document.getElementById('last').textContent
})"""


class Line:
    """A WebSocket client, just large enough to speak to the debugging port of a browser."""

    def __init__(self, url):
        host_port, _, path = url[len("ws://"):].partition("/")
        host, _, port = host_port.partition(":")
        self.sock = socket.create_connection((host, int(port)), timeout=10)
        key = base64.b64encode(os.urandom(16)).decode()
        request = (
            f"GET /{path} HTTP/1.1\r\nHost: {host_port}\r\nUpgrade: websocket\r\n"
            f"Connection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
        )
        self.sock.sendall(request.encode())
        head = b""
        while b"\r\n\r\n" not in head:
            head += self.sock.recv(4096)
        if b" 101 " not in head.split(b"\r\n")[0]:
            raise ConnectionError(head[:200])
        self.rest = head.split(b"\r\n\r\n", 1)[1]

    def send(self, text):
        data = text.encode()
        mask = os.urandom(4)
        head = bytes([0x81])
        if len(data) < 126:
            head += bytes([0x80 | len(data)])
        elif len(data) < 65536:
            head += bytes([0x80 | 126]) + struct.pack(">H", len(data))
        else:
            head += bytes([0x80 | 127]) + struct.pack(">Q", len(data))
        self.sock.sendall(head + mask + bytes(byte ^ mask[index % 4] for index, byte in enumerate(data)))

    def take(self, count):
        while len(self.rest) < count:
            more = self.sock.recv(65536)
            if not more:
                raise ConnectionError("the browser closed its debugging port")
            self.rest += more
        taken, self.rest = self.rest[:count], self.rest[count:]
        return taken

    def receive(self):
        while True:
            first, second = self.take(2)
            length = second & 0x7F
            if length == 126:
                length = struct.unpack(">H", self.take(2))[0]
            elif length == 127:
                length = struct.unpack(">Q", self.take(8))[0]
            payload = self.take(length)
            if first & 0x0F == 1:
                return payload.decode("utf-8", "replace")


class Browser:
    """Edge or Chrome without a window, with one page open."""

    def __init__(self, program, address, profile, port=9333):
        self.process = subprocess.Popen(
            [
                program,
                "--headless=new",
                "--disable-gpu",
                "--no-first-run",
                f"--user-data-dir={profile}",
                f"--remote-debugging-port={port}",
                "--remote-allow-origins=*",
                "--window-size=520,700",
                address,
            ],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        self.number = 0
        self.line = None
        deadline = time.time() + 25
        while time.time() < deadline and self.line is None:
            try:
                with urllib.request.urlopen(f"http://127.0.0.1:{port}/json", timeout=2) as answer:
                    pages = json.loads(answer.read().decode())
                page = next(page for page in pages if page.get("type") == "page")
                self.line = Line(page["webSocketDebuggerUrl"])
            except Exception:
                time.sleep(0.5)
        if self.line is None:
            raise RuntimeError("the browser did not open its debugging port")

    def call(self, method, **params):
        self.number += 1
        self.line.send(json.dumps({"id": self.number, "method": method, "params": params}))
        while True:
            answer = json.loads(self.line.receive())
            if answer.get("id") == self.number:
                return answer.get("result", answer)

    def evaluate(self, expression):
        result = self.call("Runtime.evaluate", expression=expression, returnByValue=True)
        return result.get("result", {}).get("value")

    def page(self):
        text = self.evaluate(READ_PAGE)
        return json.loads(text) if text else {}

    def picture(self, path):
        result = self.call("Page.captureScreenshot", format="png")
        Path(path).write_bytes(base64.b64decode(result["data"]))

    def close(self):
        try:
            self.call("Browser.close")
        except Exception:
            pass
        try:
            self.process.wait(timeout=10)
        except Exception:
            self.process.kill()


def wait_for(path, seconds):
    deadline = time.time() + seconds
    while not path.exists() and time.time() < deadline:
        time.sleep(0.25)
    time.sleep(0.3)
    return path.exists()


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--program", help="kislap.exe to try; the newest build when not said")
    parser.add_argument("--picture", help="save a picture of the page here, with the button held")
    args = parser.parse_args()

    candidates = [ROOT / "target-next" / "release" / "kislap.exe", ROOT / "target" / "release" / "kislap.exe"]
    program = Path(args.program) if args.program else max((path for path in candidates if path.exists()), key=lambda path: path.stat().st_mtime, default=None)
    browser_program = next((path for path in BROWSERS if Path(path).exists()), None)
    if program is None or not program.exists():
        print("There is no kislap.exe to try: build it first.")
        return 2
    if browser_program is None:
        print("Neither Edge nor Chrome is on this computer: the page cannot be tried in a browser.")
        return 2

    said = subprocess.run([str(program), "--version"], capture_output=True, text=True, timeout=30).stdout
    if "built for the tests" not in said:
        print("This Kislap is one to hand out: it does not take --member, and the circuit of this check is one of the Arcade Club.")
        print("Build one for the tests first: cargo build --release -p kislap-app --features club-test --target-dir target-next")
        return 1

    work = Path(tempfile.mkdtemp(prefix="kislap-browser-"))
    (work / "check.script").write_text(SCRIPT, encoding="utf-8")
    kislap = subprocess.Popen(
        [str(program), "--windowed", "--member", "--example", "esp-socket", "--script", "check.script"],
        cwd=str(work),
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    wrong = []
    browser = None

    def check(what, fine, seen):
        print(("  ok    " if fine else "  WRONG ") + what + ("" if fine else f": {seen}"))
        if not fine:
            wrong.append(what)

    try:
        if not wait_for(work / "open.json", 30):
            print("Kislap did not open the servers of the board.")
            return 1
        servers = json.loads((work / "open.json").read_text(encoding="utf-8"))["esps"][0]["servers"]
        doors = {port: door for port, door in servers}
        check("the page and its WebSocket are open at one address of this computer", bool(doors.get(80)) and bool(doors.get(81)) and doors[80].rsplit(":", 1)[0] == doors[81].rsplit(":", 1)[0], servers)
        check("the WebSocket has kept its port, 81", str(doors.get(81, "")).endswith(":81"), servers)
        host, _, port = doors[80].rpartition(":")
        address = f"http://{host}/" if port == "80" else f"http://{host}:{port}/"
        browser = Browser(browser_program, address, work / "profile")
        time.sleep(2.5)
        page = browser.page()
        check("the page is on the line with the board", page.get("state") == "On the line with the board", page)
        check("the board told it how things stand", page.get("count") == "3" and page.get("led") == "0" and page.get("knob") in ("40", "60"), page)

        browser.evaluate("var s = document.getElementById('led'); s.value = 200; s.oninput(); 'moved'")
        time.sleep(1.2)
        page = browser.page()
        check("the slider of the page reaches the board, which says so to the page", page.get("last") == "led 200" and page.get("led") == "200", page)
        if wait_for(work / "slid.json", 25):
            board = json.loads((work / "slid.json").read_text(encoding="utf-8"))["esps"][0]
            check("the pin of the LED is pulsed", board["drives"][2] == 5 and "says: led 200" in board["serial"], board["serial"][-80:])
        else:
            check("Kislap wrote down what the board did", False, "no slid.json")

        if wait_for(work / "down.json", 12):
            time.sleep(0.5)
            page = browser.page()
            check("BOOT held on the board shows on the page", page.get("boot") == "dot on" and page.get("last") == "boot 1", page)
            if args.picture:
                browser.picture(args.picture)
        if wait_for(work / "up.json", 15):
            time.sleep(0.5)
            page = browser.page()
            check("BOOT let go shows on the page", page.get("boot") == "dot" and page.get("last") == "boot 0", page)
    except Exception as error:
        check("the browser and Kislap could be driven", False, error)
    finally:
        if browser is not None:
            browser.close()
        try:
            kislap.wait(timeout=25)
        except Exception:
            kislap.kill()
        shutil.rmtree(work, ignore_errors=True)

    print("A real browser and a board on a WebSocket: " + ("all is well." if not wrong else f"{len(wrong)} thing(s) wrong."))
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
