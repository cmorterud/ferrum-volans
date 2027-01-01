"""Puts a finished program into the one file that a friend gets.

    python3 tools/builds/package.py linux|macos|windows PROGRAM OUT

PROGRAM is what `cargo build --release -p mech-app --features packaged` made. In OUT it leaves:

- Linux: `ferrum-volans-linux.tar.gz`
- macOS: `ferrum-volans-mac.zip`, with an app in it that is signed by nobody in particular. Without any signature a
  Mac with an Apple chip starts nothing at all. Only on a Mac.
- Windows: `ferrum-volans-windows.zip`

and next to it the folder that is packed in it, `unpacked`. How to start it, the game's license and those of all that
is built into it go along. No file may say who made the game: that is looked at last, and ends it with a failure.
"""

import json
import os
import plistlib
import re
import shutil
import subprocess
import sys
import tarfile
import zipfile
from pathlib import Path

NAME = "ferrum volans"
FILE = "ferrum-volans"
OLDEST_MAC = "13.0"
HERE = Path(__file__).resolve().parent
REPOSITORY = HERE.parent.parent
TARGETS = {
    "linux": "x86_64-unknown-linux-gnu",
    "macos": "aarch64-apple-darwin",
    "windows": "x86_64-pc-windows-msvc",
}

START = {
    "windows": """Unpack the whole zip file first, and then start "ferrum volans.exe".

Windows may say "Windows protected your PC", because nobody has paid for a certificate for this game.
Click "More info" and then "Run anyway".

It needs Windows 10 or later and a graphics card with DirectX 12 or Vulkan.""",
    "macos": f"""Unpack the zip file, move "ferrum volans" to your Applications folder and start it.

The first time, your Mac says that it can't check the app, because it isn't registered with Apple. Close that window, open
System Settings, Privacy & Security, scroll down and click "Open Anyway" next to "ferrum volans".

If there is no such button, or the Mac wants to put the app into the trash, open Terminal and paste this line. It takes the
mark "comes from the internet" off this one app, and changes nothing else:

    xattr -dr com.apple.quarantine "/Applications/ferrum volans.app"

It needs a Mac with an Apple chip (M1 or later) and macOS {OLDEST_MAC} or later.""",
    "linux": """Unpack the archive and start "ferrum-volans" in it, with a double click or in a terminal.

It needs a graphics card with Vulkan, and a system from 2022 or later (glibc 2.35).""",
}

NETWORK = {
    "windows": """If Windows asks whether the game may take connections, pick "Allow".""",
    "macos": """In the same house, your Mac may ask whether the game may find devices on your local network: pick "Allow". If it was
refused, turn it on in System Settings, Privacy & Security, Local Network.""",
    "linux": """If a firewall is on, whoever hosts has to let UDP port 41150 through.""",
}

KEEPS = {
    "windows": "%LOCALAPPDATA%\\ferrum volans  (paste that into the address bar of the Explorer)",
    "macos": "~/Library/Application Support/ferrum volans  (in the Finder: Go, Go to Folder)",
    "linux": "~/.local/share/ferrum volans",
}


def readme(system, version):
    return f"""{NAME.upper()}  {version}

A test build. The game isn't finished.


HOW TO START

{START[system]}


HOW TO PLAY

First flight, at the top of the menu, teaches the moves in about three minutes. Mouse and keyboard or a gamepad both work.
Settings has a page that shows every key and changes it.

If it runs badly, pick a lower choice under Settings, Graphics.


HOW TO PLAY A FRIEND

Both of you need the same build: Online in the menu shows which one this is. One of you picks Online, then Host, and sends the
address that it shows to the other one, who picks Online, then Join, and types it in. Under Fight the host picks whether that is a
duel or a battle with both of you on the same side.

In the same house that is all. Over the internet both of you need Tailscale (tailscale.com), which is free for two people, or
whoever hosts opens UDP port 41150 in their router.

{NETWORK[system]}


IF IT CRASHES

The game writes a report and shows you where it is. It is a text file, crash-DATE.txt. Nothing is sent anywhere by itself. If you
want to help, send that file to whoever gave you the game, with a line about what you were doing. User names are taken out of it.


WHERE IT KEEPS THINGS

Settings, mechs you build, logs and crash reports are in this folder. Delete it, and the game starts as new:

    {KEEPS[system]}


LICENSE

This is free software under the GNU General Public License, version 3: see LICENSE.txt. It comes with no warranty. Ask whoever
gave it to you for its source code. What others wrote and is built into it is in THIRD-PARTY.txt.
"""


def third_parties(system):
    """What the libraries' licenses want to be passed on: their own words."""
    command = ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", TARGETS[system]]
    everything = json.loads(subprocess.check_output(command, cwd=REPOSITORY))
    packages = {package["id"]: package for package in everything["packages"]}
    nodes = {node["id"]: node for node in everything["resolve"]["nodes"]}
    ours = set(everything["workspace_members"])
    # What the program is made of, and not what only builds or tests it.
    reached, left = set(), [name for name in ours if packages[name]["name"] == "mech-app"]
    while left:
        now = left.pop()
        if now in reached:
            continue
        reached.add(now)
        for dependency in nodes[now]["deps"]:
            if any(kind["kind"] is None for kind in dependency["dep_kinds"]):
                left.append(dependency["pkg"])
    texts = {}
    without = []
    for name in sorted(reached - ours, key=lambda name: packages[name]["name"]):
        package = packages[name]
        folder = Path(package["manifest_path"]).parent
        found = sorted(
            file for file in folder.iterdir()
            if file.is_file() and re.match(r"(licen[sc]e|copying|notice|unlicense|copyright)", file.name, re.IGNORECASE)
        )
        label = f"{package['name']} {package['version']} ({package['license']})"
        if not found:
            without.append(f"{label}, by {', '.join(package['authors']) or 'its authors'}, {package['repository'] or ''}")
        for file in found:
            text = file.read_text(encoding="utf-8", errors="replace").strip()
            texts.setdefault(text, []).append(label)
    fonts = REPOSITORY / "crates/mech-app/assets/fonts"
    for file in sorted(fonts.glob("OFL-*.txt")):
        texts.setdefault(file.read_text(encoding="utf-8").strip(), []).append(f"the letters {file.stem.removeprefix('OFL-')}")
    line = "=" * 100
    parts = [f"What others wrote and is built into {NAME}, with the license of each."]
    if without:
        parts.append("These come without a file for their license:\n\n" + "\n".join(without))
    for text, labels in sorted(texts.items(), key=lambda entry: entry[1][0].lower()):
        parts.append(f"{line}\n" + "\n".join(dict.fromkeys(labels)) + f"\n{line}\n\n{text}")
    return "\n\n\n".join(parts) + "\n"


def write(file, text, system):
    # Notepad and others on Windows want its own line ends.
    file.write_text(text, encoding="utf-8", newline="\r\n" if system == "windows" else "\n")


def papers(folder, system, version):
    write(folder / "README.txt", readme(system, version), system)
    write(folder / "LICENSE.txt", (REPOSITORY / "LICENSE").read_text(encoding="utf-8"), system)
    write(folder / "THIRD-PARTY.txt", third_parties(system), system)


def app(folder, program, version):
    """A folder that a Mac shows as one app."""
    contents = folder / f"{NAME}.app" / "Contents"
    (contents / "MacOS").mkdir(parents=True)
    (contents / "Resources").mkdir()
    shutil.copy2(program, contents / "MacOS" / FILE)
    pictures = folder / "icon.iconset"
    pictures.mkdir()
    for side in (16, 32, 128, 256, 512):
        for scale in (1, 2):
            to = pictures / f"icon_{side}x{side}{'@2x' if scale == 2 else ''}.png"
            size = str(side * scale)
            subprocess.run(["sips", "-z", size, size, HERE / "icon.png", "--out", to], check=True, stdout=subprocess.DEVNULL)
    subprocess.run(["iconutil", "-c", "icns", pictures, "-o", contents / "Resources" / "icon.icns"], check=True)
    shutil.rmtree(pictures)
    about = {
        "CFBundleName": NAME,
        "CFBundleDisplayName": NAME,
        "CFBundleIdentifier": "org.ferrum-volans.game",
        "CFBundleExecutable": FILE,
        "CFBundleIconFile": "icon",
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": version,
        "CFBundleVersion": version,
        "LSMinimumSystemVersion": OLDEST_MAC,
        "LSApplicationCategoryType": "public.app-category.action-games",
        "NSHighResolutionCapable": True,
        "NSLocalNetworkUsageDescription": "For a duel with somebody in the same house.",
        "NSSupportsAutomaticGraphicsSwitching": False,
    }
    with open(contents / "Info.plist", "wb") as file:
        plistlib.dump(about, file)
    subprocess.run(["codesign", "--force", "--sign", "-", contents.parent], check=True)
    subprocess.run(["codesign", "--verify", "--strict", "--verbose=2", contents.parent], check=True)


def named(folder):
    """Files that say who made the game."""
    wrong = []
    who = b"morterud"
    for file in folder.rglob("*"):
        if not file.is_file():
            continue
        last = b""
        with open(file, "rb") as bytes_of:
            while part := bytes_of.read(1 << 24):
                if who in (last + part).lower():
                    wrong.append(str(file.relative_to(folder)))
                    break
                last = part[-len(who):]
    return wrong


def by_nobody(file):
    """An archive says who packed it, too."""
    file.uid = file.gid = 0
    file.uname = file.gname = ""
    return file


def main():
    if len(sys.argv) != 4 or sys.argv[1] not in TARGETS:
        sys.exit(__doc__)
    system, program, out = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    version = re.search(r'^version = "(.+)"', (REPOSITORY / "Cargo.toml").read_text(encoding="utf-8"), re.MULTILINE)[1]
    commit = os.environ.get("FERRUM_COMMIT")
    called = f"{version} ({commit})" if commit else version
    unpacked = out / "unpacked"
    if unpacked.exists():
        sys.exit(f"{unpacked} is there already")
    folder = unpacked / NAME
    folder.mkdir(parents=True)
    papers(folder, system, called)
    if system == "macos":
        app(folder, program, version)
    else:
        to = folder / (f"{NAME}.exe" if system == "windows" else FILE)
        shutil.copy2(program, to)
        to.chmod(0o755)
    if wrong := named(unpacked):
        sys.exit(f"These say who made the game: {', '.join(wrong)}")
    if system == "linux":
        with tarfile.open(out / f"{FILE}-linux.tar.gz", "w:gz", compresslevel=6) as archive:
            archive.add(folder, NAME, filter=by_nobody)
    elif system == "macos":
        # Python's own zip files lose what makes an app one.
        subprocess.run(["ditto", "-c", "-k", "--keepParent", folder, out / f"{FILE}-mac.zip"], check=True)
    else:
        with zipfile.ZipFile(out / f"{FILE}-windows.zip", "w", zipfile.ZIP_DEFLATED, compresslevel=6) as archive:
            for file in sorted(folder.rglob("*")):
                archive.write(file, file.relative_to(unpacked))
    for file in sorted(out.glob(f"{FILE}-*")):
        print(f"{file.name}: {file.stat().st_size / 1e6:.0f} MB")


main()
