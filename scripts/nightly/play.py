#!/usr/bin/env python3
"""Plays everything there is in the game by script, one fight after another, and keeps what it looked like and what the game said.

    python3 scripts/nightly/play.py <program> <out dir> [--part 1/4] [--only NAME[,NAME...]] [--elsewhere] [--at-once 2] [--list]

What there is comes from the game itself, so a new mission, arena or rival is played without being named here. In
<out dir>/<name>/ it leaves the pictures, `log.txt` and `run.json`. It judges nothing: that is report.py.

--part plays one of so many shares of about the same length. --elsewhere plays only the few that Windows and macOS get, and
one of those opens a window. It needs Pillow and, on Linux without a graphics card, Mesa's drivers (mesa-vulkan-drivers).
"""

import argparse
import concurrent.futures
import json
import os
import pathlib
import re
import subprocess
import sys
import time

from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
DESIGNS = HERE.parent.parent / "designs"
# The least at which all the words of a fight fit on the screen.
SIZE = "960x540"
# A fight that takes longer than this many seconds of play is stuck.
LONGEST = 900
# What the game says of a slow machine without a graphics card, and not of itself.
OF_THE_MACHINE = ("a frame took", "force feedback loop took", "only supports software rendering")
# Ways to fly a mission that are tried when the usual one loses: a change to the balance may cost one pilot the fight.
OTHER_WAYS = [None, 2, 3]


def asked(program, option):
    """What can follow an option, which the game says when it is given something else."""
    said = subprocess.run([program, option, "?"], capture_output=True, text=True, timeout=120).stderr
    names = re.search(rf"{option} needs one of: (.*)", said)
    if not names:
        raise SystemExit(f"{program} {option} ? says: {said}")
    return [name.strip() for name in names[1].split(",")]


def fits(program, options):
    """Whether there is such a fight. It is refused before the missing folder for pictures is."""
    said = subprocess.run([program, *options, "--autotest", "1", "--only-shots"], capture_output=True, text=True, timeout=120).stderr
    return "there is no" not in said


def fight(name, options, seconds, every, weight):
    pictures = ["--only-shots", "--check", "--every", str(every)]
    return {"name": name, "options": [*options, "--autotest", str(seconds), *pictures], "size": SIZE, "weight": weight}


def everything(program):
    """Each run: its name, the options for the game, and about how many minutes it takes."""
    arenas, aces = asked(program, "--arena"), asked(program, "--ace")
    runs = [fight(f"mission-{name}", ["--mission", name], LONGEST, 600, 5) for name in asked(program, "--mission")]
    runs += [fight(f"arena-{name}", ["--arena", name], 40, 300, 1.5) for name in arenas]
    runs += [
        fight(f"battle-{name}", ["--arena", name, "--battle"], 40, 300, 2)
        for name in arenas
        if fits(program, ["--arena", name, "--battle"])
    ]
    runs += [fight(f"army-{army}", ["--battle", "--enemies", army], 40, 300, 2) for army in ("mixed", "rockets")]
    runs += [fight(f"hunt-{name}", ["--hunt", name], 60, 300, 2) for name in asked(program, "--hunt")]
    runs += [fight(f"rival-{name}", ["--ace", name, "--acts"], 40, 300, 1.5) for name in aces]
    # The first 20 seconds of a duel are a script that takes a mech through all its moves.
    runs += [fight(f"mech-{path.stem}", ["--mech", path.stem], 20, 300, 1.2) for path in sorted(DESIGNS.glob("*.toml"))]
    for name, options, seconds in [
        ("blades-only", ["--blades-only"], 40),
        ("blade", ["--blades", "--finishes", "--parry"], 40),
        ("commit", ["--commit", "--nerve"], 40),
        ("grab", ["--grab"], 40),
        ("head-on", ["--joust"], 40),
        ("lost-arms", ["--limbs"], 40),
        ("buildings-shot-down", ["--breaks"], 60),
        ("buildings-burst", ["--bursts"], 40),
        ("scenery-cut", ["--hews"], 40),
        ("towers-brought-down", ["--breaks", "--topples"], 60),
        ("towers-cut", ["--hews", "--topples"], 40),
        ("practice", ["--practice", "moves"], 30),
        ("first-flight", ["--first-flight"], 30),
    ]:
        runs.append(fight(name, options, seconds, 300, 1.5))
    for name, options, weight in [("menu", [], 10), ("campaign", ["--campaign"], 6), ("hangar", ["--hangar"], 4), ("settings", ["--settings", "--pad"], 2)]:
        # They keep more and more places in memory as they go, up to most of what one of GitHub's machines has.
        runs.append({"name": f"tour-{name}", "options": options, "size": SIZE, "tour": True, "alone": True, "weight": weight})
    return runs


def elsewhere(program):
    """Enough to see that the game starts, opens a window and draws. Everything else is the same as on Linux."""
    window = {"name": "window", "options": ["--autotest", "8", "--graphics", "low", "--mission", "freefall"], "size": None, "weight": 1}
    return [fight("arena-colony", ["--arena", "colony"], 12, 120, 1), window]


def shares(runs, parts):
    """The runs in so many shares, the longest given out first, each to whoever has least."""
    lists = [[] for _ in range(parts)]
    for run in sorted(runs, key=lambda run: (-run["weight"], run["name"])):
        min(lists, key=lambda share: sum(each["weight"] for each in share)).append(run)
    return lists


def plain(line):
    """A line of the log without its colors, its time and whatever else is different each time."""
    line = re.sub(r"\x1b\[[0-9;]*m", "", line).strip()
    line = re.sub(r"^\S*\d{4}-\d\d-\d\dT\S+\s+", "", line)
    return re.sub(r"0x[0-9a-f]+|\d+(\.\d+)?(v\d+)?", "#", line)[:300]


def read(log):
    """What the game said that matters to somebody who wasn't there."""
    log = re.sub(r"\x1b\[[0-9;]*m", "", log)
    said = {"pictures": {}, "ended": None, "errors": [], "warnings": [], "late": [], "panic": None, "loaded": None}
    for line in log.splitlines():
        if found := re.match(r"check: picture (\S+) tick (\d+) (camera .*)", line):
            said["pictures"][found[1]] = {"tick": int(found[2]), "view": found[3]}
        elif found := re.match(r"check: (won|lost|not over)(.*)", line):
            said["ended"] = found[1] + found[2]
        elif re.search(r"^\S+\s+ERROR ", line):
            said["errors"].append(plain(line))
        elif any(known in line for known in OF_THE_MACHINE):
            pass
        elif re.search(r"^\S+\s+WARN ", line):
            said["warnings"].append(plain(line))
        elif "panicked at" in line and not said["panic"]:
            after = log[log.index(line) :].splitlines()[:2]
            said["panic"] = " ".join(after)[:500]
        elif found := re.search(r"prepared in the middle of a game: (.*)", line):
            if "screenshot" not in found[1]:
                said["late"].append(plain(found[1]))
        elif found := re.search(r"ready to draw after ([\d.]+) s", line):
            said["loaded"] = float(found[1])
    for kind in ("errors", "warnings", "late"):
        said[kind] = sorted(set(said[kind]))
    return said


def wait(game, patience):
    """Its exit code, or none if it had to be stopped, and the most memory it took in MB, where the system tells."""
    most, until = 0, time.monotonic() + patience
    while game.poll() is None:
        try:
            most = int(re.search(r"VmHWM:\s+(\d+)", pathlib.Path(f"/proc/{game.pid}/status").read_text())[1]) // 1000
        except (OSError, TypeError):
            pass
        if time.monotonic() > until:
            game.kill()
            game.wait()
            return None, most
        time.sleep(0.5)
    return game.returncode, most


def play_once(program, run, folder, seed):
    folder.mkdir(parents=True, exist_ok=True)
    for old in folder.iterdir():
        old.unlink() if old.is_file() else None
    options = list(run["options"])
    if run["size"]:
        options += ["--no-window", run["size"]]
        options += ["--tour" if run.get("tour") else "--shots", "."]
    if seed is not None:
        options += ["--seed", str(seed)]
    begun = time.monotonic()
    # One hour is far more than anything takes. A mission that never ends stops itself after LONGEST seconds of play.
    with open(folder / "log.txt", "w") as log:
        game = subprocess.Popen(
            [program, *options], cwd=folder, stdout=log, stderr=subprocess.STDOUT, env={**os.environ, "RUST_LOG": "info", "RUST_BACKTRACE": "1"}
        )
        code, memory = wait(game, 3600)
    said = read((folder / "log.txt").read_text(errors="replace"))
    result = {"name": run["name"], "options": options, "exit": code, "stuck": code is None, "seconds": round(time.monotonic() - begun), "memory": memory, "seed": seed, **said}
    for picture in sorted(folder.glob("*.png")):
        # Named by the log in a fight, and by the tour itself elsewhere.
        result["pictures"].setdefault(picture.stem, {})
        try:
            Image.open(picture).convert("RGB").save(picture.with_suffix(".jpg"), quality=92)
        except OSError as why:
            result["errors"].append(f"the picture {picture.stem} can't be read: {plain(str(why))}")
        picture.unlink()
    result["pictures"] = {name: view for name, view in result["pictures"].items() if (folder / f"{name}.jpg").exists()}
    return result


def play(program, out, run):
    folder, tries = out / run["name"], []
    for seed in OTHER_WAYS if run["name"].startswith("mission-") else [None]:
        result = play_once(program, run, folder, seed)
        tries.append(result["ended"])
        if not (result["ended"] or "").startswith("lost"):
            break
    result["tries"] = tries
    result["crash_before"] = None
    if result["exit"] != 0:
        # The driver that draws on the processor falls over by itself now and then. The game's own mistakes come again, because every
        # run is the same.
        tail = "\n".join((folder / "log.txt").read_text(errors="replace").splitlines()[-25:])
        print(f"{run['name']}: exit code {result['exit']}, once more\n{tail}", flush=True)
        again = play_once(program, run, folder, result["seed"])
        before = result["panic"] or ("never ended" if result["stuck"] else f"exit code {result['exit']}")
        result = {**again, "tries": tries[:-1] + [again["ended"]], "crash_before": before}
    (folder / "run.json").write_text(json.dumps(result, indent=1))
    ended = result["ended"] or ("still there after an hour" if result["stuck"] else f"exit code {result['exit']}")
    print(f"{run['name']}: {ended}, {len(result['pictures'])} pictures, {result['seconds']} s, {result['memory']} MB", flush=True)


def main():
    args = argparse.ArgumentParser()
    args.add_argument("program")
    args.add_argument("out")
    args.add_argument("--part", default="1/1")
    args.add_argument("--only")
    args.add_argument("--elsewhere", action="store_true")
    args.add_argument("--at-once", type=int, default=2)
    args.add_argument("--list", action="store_true")
    args = args.parse_args()
    program = str(pathlib.Path(args.program).resolve())
    runs = elsewhere(program) if args.elsewhere else everything(program)
    part, parts = map(int, args.part.split("/"))
    runs = shares(runs, parts)[part - 1]
    if args.only:
        runs = [run for run in runs if run["name"] in args.only.split(",")]
    if args.list:
        print("\n".join(f"{run['weight']:5} {run['name']}: {' '.join(run['options'])}" for run in runs))
        return
    out = pathlib.Path(args.out).resolve()
    out.mkdir(parents=True, exist_ok=True)
    for run in runs:
        if run.get("alone"):
            play(program, out, run)
    with concurrent.futures.ThreadPoolExecutor(args.at_once) as pool:
        list(pool.map(lambda run: play(program, out, run), [run for run in runs if not run.get("alone")]))
    # A game that breaks is told by report.py. This only fails when nothing could be played at all.
    if runs and not list(out.glob("*/run.json")):
        sys.exit("nothing was played")


if __name__ == "__main__":
    main()
