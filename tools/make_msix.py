r"""Makes the package of Kislap for the Microsoft Store: an MSIX.

The Store signs an MSIX itself, so no certificate is bought and Windows does not warn
whoever installs it. What the package says about itself must be, to the letter, what
Partner Center shows for the product under "Product identity". For Kislap that is:

    Package/Identity/Name                    JanClydeJC.Kislap
    Package/Identity/Publisher               CN=F7C8CE3C-64FB-4130-8632-68FAB51710D9
    Package/Properties/PublisherDisplayName  Jan Clyde "JC"

They are what this script writes unless it is told otherwise. Build the Kislap that is to
be handed out first, then:

    cargo build --profile ship -p kislap-app --target-dir target-next
    python tools/make_msix.py --program target-next/ship/kislap.exe

(store\update.ps1 does both, and makes the page an update is sent from.) It writes
store\upload\Kislap-1.1.15.0.msix for Kislap 0.1.15, and moves a package of an earlier
version that lies there to dist\old: what is in store\upload is what goes to the Store.
Two things about its version:

- The version of a package has four numbers, and the Store keeps the last for itself.
- The Store takes no package whose version begins with 0. Kislap's does (0.1.15), so the
  first number of the package is one more than Kislap's: Kislap 0.1.15 is the package
  1.1.15.0, and Kislap 1.0.0 will be 2.0.0.0. What Kislap says of itself, in its window and
  in the Store's listing, stays 0.1.15.

The program is asked for its version (kislap.exe --version). One that was built for the
tests (--features club-test) is not packed: it is signed in to the Arcade Club by an option
of its command line.

Beside the program the package carries Kislap's own licence (LICENSE.txt) and the notices
of what it is built on (THIRD-PARTY-NOTICES.txt, which tools\make_notices.py writes from
the crates as cargo has them): their licences ask that these go with every copy.

It needs makeappx.exe of the Windows SDK, and cargo. The logos in the sizes a package
carries are in assets\logo\store, made of assets\logo\kislap-icon.png; `--logos` makes
them again (that needs Pillow).

What to do with the package in Partner Center is in store\README.md.
"""

import argparse
import re
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path
from xml.etree import ElementTree
from xml.sax.saxutils import escape

from make_notices import notices

ROOT = Path(__file__).resolve().parent.parent

# What Partner Center shows for Kislap under "Product identity".
NAME = "JanClydeJC.Kislap"
PUBLISHER = "CN=F7C8CE3C-64FB-4130-8632-68FAB51710D9"
PUBLISHER_NAME = 'Jan Clyde "JC"'

MANIFEST = """<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
         xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
         xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
         IgnorableNamespaces="uap rescap">
  <Identity Name="{name}" Publisher="{publisher}" Version="{version}" ProcessorArchitecture="x64" />
  <Properties>
    <DisplayName>Kislap</DisplayName>
    <PublisherDisplayName>{publisher_name}</PublisherDisplayName>
    <Logo>Assets\\StoreLogo.png</Logo>
  </Properties>
  <Dependencies>
    <TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.17763.0" MaxVersionTested="10.0.26100.0" />
  </Dependencies>
  <Resources>
    <Resource Language="en-us" />
  </Resources>
  <Applications>
    <Application Id="Kislap" Executable="kislap.exe" EntryPoint="Windows.FullTrustApplication">
      <uap:VisualElements DisplayName="Kislap" Description="Kislap, a live circuit lab" BackgroundColor="#09090B"
                          Square150x150Logo="Assets\\Square150x150Logo.png" Square44x44Logo="Assets\\Square44x44Logo.png">
        <uap:DefaultTile Wide310x150Logo="Assets\\Wide310x150Logo.png" />
      </uap:VisualElements>
      <Extensions>
        <uap:Extension Category="windows.fileTypeAssociation">
          <uap:FileTypeAssociation Name="kislap">
            <uap:DisplayName>Kislap circuit</uap:DisplayName>
            <uap:SupportedFileTypes>
              <uap:FileType>.kislap</uap:FileType>
            </uap:SupportedFileTypes>
          </uap:FileTypeAssociation>
        </uap:Extension>
      </Extensions>
    </Application>
  </Applications>
  <Capabilities>
    <Capability Name="internetClient" />
    <Capability Name="privateNetworkClientServer" />
    <rescap:Capability Name="runFullTrust" />
  </Capabilities>
</Package>
"""

# The pictures a package carries: the name of each, across and down.
LOGOS = [("StoreLogo.png", 50, 50), ("Square44x44Logo.png", 44, 44), ("Square150x150Logo.png", 150, 150), ("Wide310x150Logo.png", 310, 150)]
NIGHT = (9, 9, 11, 255)
FOUNDATION = "{http://schemas.microsoft.com/appx/manifest/foundation/windows10}"


def makeappx():
    kits = Path(r"C:\Program Files (x86)\Windows Kits\10\bin")
    found = sorted(kits.glob("*/x64/makeappx.exe")) if kits.exists() else []
    return found[-1] if found else None


def said_version(program):
    """What the program says its version is. It has no console, so it writes to a file."""
    with tempfile.TemporaryDirectory() as folder:
        said = Path(folder) / "said.txt"
        with open(said, "w", encoding="utf-8") as out:
            subprocess.run([str(program), "--version"], stdout=out, timeout=30, check=False)
        return said.read_text(encoding="utf-8").strip()


def package_version(version):
    """The version of the package for a version of Kislap: "0.1.5" gives "1.1.5.0"."""
    major, minor, patch = (int(number) for number in version.split("."))
    return f"{major + 1}.{minor}.{patch}.0"


def manifest_of(name, publisher, publisher_name, version):
    """The manifest, with what is put into it made safe to stand in XML."""
    in_quotes = {'"': "&quot;"}
    return MANIFEST.format(
        name=escape(name, in_quotes),
        publisher=escape(publisher, in_quotes),
        publisher_name=escape(publisher_name),
        version=version,
    )


def read_back(package):
    """What a package says of itself: its name, its publisher, its version and who publishes it."""
    with zipfile.ZipFile(package) as packed:
        root = ElementTree.fromstring(packed.read("AppxManifest.xml"))
        files = set(packed.namelist())
    identity = root.find(f"{FOUNDATION}Identity")
    shown = root.find(f"{FOUNDATION}Properties/{FOUNDATION}PublisherDisplayName")
    return identity.get("Name"), identity.get("Publisher"), identity.get("Version"), shown.text, files


def logos(folder):
    """Makes the logos of a package again, from the icon. Needs Pillow."""
    from PIL import Image

    icon = Image.open(ROOT / "assets" / "logo" / "kislap-icon.png").convert("RGBA")
    for name, across, down in LOGOS:
        picture = Image.new("RGBA", (across, down), NIGHT)
        side = int(min(across, down) * 0.8)
        mark = icon.resize((side, side), Image.LANCZOS)
        picture.alpha_composite(mark, ((across - side) // 2, (down - side) // 2))
        picture.save(folder / name)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--logos", action="store_true", help="make the logos in assets/logo/store again, and end")
    parser.add_argument("--name", default=NAME, help="Package/Identity/Name of Partner Center")
    parser.add_argument("--publisher", default=PUBLISHER, help='Package/Identity/Publisher: "CN=..."')
    parser.add_argument("--publisher-name", default=PUBLISHER_NAME, help="PublisherDisplayName")
    parser.add_argument("--program", default=str(ROOT / "target" / "release" / "kislap.exe"))
    parser.add_argument("--out", default=str(ROOT / "store" / "upload"))
    parser.add_argument("--layout", help="keep the folder the package is made of here, to try it without packing")
    args = parser.parse_args()
    store = ROOT / "assets" / "logo" / "store"
    if args.logos:
        store.mkdir(parents=True, exist_ok=True)
        logos(store)
        print(f"The logos of the package are in {store}")
        return 0

    program = Path(args.program)
    packer = makeappx()
    if not program.exists():
        print(f"{program} is not there: build it first.")
        return 2
    if packer is None:
        print("makeappx.exe was not found: it comes with the Windows SDK.")
        return 2
    said = said_version(program)
    if not re.fullmatch(r"\d+\.\d+\.\d+", said):
        print(f'{program} says "{said}": it is not a Kislap to hand out. Build it without --features club-test.')
        return 1
    version = package_version(said)

    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    package = out / f"Kislap-{version}.msix"
    # What lies in the folder is what goes to the Store: a package of another version
    # is put with the old ones, where it is kept and in nobody's way.
    old = ROOT / "dist" / "old"
    for other in sorted(out.glob("Kislap-*.msix")):
        if other != package:
            old.mkdir(parents=True, exist_ok=True)
            shutil.move(str(other), str(old / other.name))
            print(f"{other.name} is of another version: it is in {old} now.")
    with tempfile.TemporaryDirectory() as folder:
        layout = Path(args.layout) if args.layout else Path(folder)
        if args.layout:
            shutil.rmtree(layout, ignore_errors=True)
            layout.mkdir(parents=True)
        shutil.copytree(store, layout / "Assets")
        shutil.copy2(program, layout / "kislap.exe")
        # Kislap's licence, and the notices of what it is built on, go with every copy.
        shutil.copy2(ROOT / "LICENSE", layout / "LICENSE.txt")
        words, crates, texts, _ = notices()
        (layout / "THIRD-PARTY-NOTICES.txt").write_text(words, encoding="utf-8")
        (layout / "AppxManifest.xml").write_text(manifest_of(args.name, args.publisher, args.publisher_name, version), encoding="utf-8")
        done = subprocess.run([str(packer), "pack", "/o", "/d", str(layout), "/p", str(package)], capture_output=True, text=True)
        if done.returncode != 0:
            print(done.stdout[-1500:], done.stderr[-500:])
            return 1

    # What was packed is read again: it says what it was told to say.
    name, publisher, packed_version, shown, files = read_back(package)
    wanted = (args.name, args.publisher, version, args.publisher_name)
    if (name, publisher, packed_version, shown) != wanted:
        print(f"The package says {(name, publisher, packed_version, shown)}, and not {wanted}.")
        return 1
    missing = [needed for needed in ["kislap.exe", "AppxManifest.xml", "LICENSE.txt", "THIRD-PARTY-NOTICES.txt"] + [f"Assets/{logo}" for logo, _, _ in LOGOS] if needed not in files]
    if missing:
        print(f"The package lacks {missing}.")
        return 1
    print(f"{package}  ({package.stat().st_size / 1e6:.1f} MB)")
    print(f"Kislap {said} as the package {version}: {name}, {publisher}, published by {shown}")
    print(f"With its licence, and the notices of the {crates} crates it is built on ({texts} licence texts).")
    print("Not signed: the Store signs it. What to do with it in Partner Center is in store\\README.md.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
