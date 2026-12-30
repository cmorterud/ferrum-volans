#!/usr/bin/env python3
"""Says what broke since the night before, from what play.py and cost.py left, and keeps tonight for tomorrow.

    python3 scripts/nightly/report.py --tonight DIR --last DIR --out DIR --commit SHA [--costs DIR] [--elsewhere DIR]
                                      [--wild FILE]
                                      [--missing-from FILE] [--link URL]

DIR/tonight has one folder for each fight. --last is what this left the night before, if there was one. In --out it leaves
`page/README.md` with the few pictures that it shows, and `keep/`, which is the next night's --last. --missing-from has the names of GitHub's jobs that failed. It ends with 1 if something broke.

Broken is what no change can have meant: a crash, a fight that never ends, an error in the log, a picture that is suddenly empty, a frame
that costs the processor clearly more. A picture that only looks different is shown next to the old one, and is what the
next night is compared with. So whoever meant the change has nothing to do.
"""

import argparse
import datetime
import json
import math
import os
import pathlib
import re
import shutil
import subprocess
import sys

import numpy
from PIL import Image

# Pictures are compared in blocks of so many pixels, because a graphics driver may round single ones another way on another processor.
BLOCK = 12
# How far a block's color has to be off, of 255, and which share of the blocks, for a picture to look different.
OFF = 14
SHARE = 0.003
# Two pictures are of the same moment if the camera and all mechs are within this many meters of where they were.
NEAR = 0.5
# A picture is empty if so little is left of the detail it had.
EMPTY = 0.1
# How much more a frame has to cost, and in every round at least. The driver that draws nothing keeps the processor busy itself, with
# about 30 of the 55 ms that all threads take for a frame, so 5 of a hundred are about 3 ms of the game's own.
SLOWER, AT_LEAST = 1.05, 1.02
# The same for the average of all fights together, in which chance evens out.
ALL_SLOWER = 1.03
# What the wild player says that needn't be a mistake of the game.
MAY_BE_FINE = ("it never ends", "can't get away")
# The most pairs of pictures that the page shows.
PAIRS = 24


def picture(path):
    return numpy.asarray(Image.open(path).convert("RGB"), dtype=numpy.float32)


def blocks(pixels):
    high, wide = (side // BLOCK * BLOCK for side in pixels.shape[:2])
    return pixels[:high, :wide].reshape(high // BLOCK, BLOCK, wide // BLOCK, BLOCK, 3).mean(axis=(1, 3))


def difference(one, other):
    """The share of the blocks that look different."""
    if one.shape != other.shape:
        return 1.0
    return float((numpy.abs(blocks(one) - blocks(other)).max(axis=2) > OFF).mean())


def detail(pixels):
    """How much there is to see: next to nothing for a screen of one color, whatever that is."""
    return float(blocks(pixels).std(axis=(0, 1)).mean())


def same_moment(one, other):
    """Whether both were taken from the same spot with the mechs in the same places. A tour has none and always is."""
    if not one or not other:
        return not one and not other
    numbers = [[float(n) for n in view["view"].replace("camera ", "").replace(" mechs ", ";").replace(",", ";").split(";") if n] for view in (one, other)]
    if len(numbers[0]) != len(numbers[1]):
        return False
    # The way that the camera looks is the fourth to the sixth: a hundredth of that is half a degree.
    return all(abs(a - b) <= (0.01 if 3 <= at < 6 else NEAR) for at, (a, b) in enumerate(zip(*numbers)))


def runs(folder):
    return {path.parent.name: json.loads(path.read_text()) for path in sorted(folder.glob("*/run.json"))} if folder else {}


def crashed(run):
    if run["panic"]:
        return f"crashed: `{run['panic']}`"
    if run["stuck"]:
        return "never came to its end and was stopped after an hour"
    if run["exit"] != 0:
        return f"ended with exit code {run['exit']}"
    return None


def broken_in(run):
    """What is wrong with a run by itself, as a kind and a sentence."""
    if why := crashed(run):
        yield "crash", why
    elif not run["pictures"] and run["options"].count("--shots") + run["options"].count("--tour"):
        yield "nothing", "took no pictures"
    elif run["loaded"] is None:
        yield "nothing", "never began to draw"
    if (run["ended"] or "").startswith("not over"):
        yield "stuck", f"is never over: {run['ended']}"
    if len(run["tries"]) > 1 and run["ended"].startswith("lost"):
        yield "lost", f"was lost in {len(run['tries'])} of {len(run['tries'])} tries: {run['ended']}"
    for line in run["errors"]:
        yield f"error {line}", f"logged an error: `{line}`"


def slower(cost):
    """How a frame costs more than before, if that is beyond doubt."""
    if "before" not in cost:
        return None
    most = None
    for what, says in (("ms", "takes the processor {} longer to draw a frame"), ("busy", "gives the processor {} more to do for each frame")):
        each = sorted(now / before for now, before in zip(cost["now"][what], cost["before"][what]))
        if len(each) > 1 and (middle := each[len(each) // 2]) > SLOWER and each[0] > AT_LEAST and middle > (most or (0,))[0]:
            most = middle, says.format(f"{middle * 100 - 100:.0f}%")
    return most and most[1]


def together(costs, what):
    """How much more a frame costs on the average of all fights that were timed in both builds."""
    each = [sum(cost["now"][what]) / sum(cost["before"][what]) for cost in costs.values() if "before" in cost and cost["before"][what] and cost["now"][what]]
    return math.exp(sum(map(math.log, each)) / len(each)) if each else None


def counted(number, what):
    return f"{number} {what}{'' if number == 1 else 's'}"


def spoken(name):
    return name.replace("-", " ")


class Report:
    def __init__(self, args):
        self.args, self.broken, self.notes, self.changed = args, [], [], []
        self.tonight, self.last = runs(args.tonight), runs(args.last)
        self.before = json.loads((args.last / "state.json").read_text()) if args.last and (args.last / "state.json").exists() else {}
        self.compared, self.elsewhen, self.shown, self.fights = 0, 0, [], None
        self.page, self.keep = args.out / "page", args.out / "keep"
        for folder in (self.page / "pictures", self.keep):
            folder.mkdir(parents=True, exist_ok=True)

    def breaks(self, name, kind, what, at=None):
        self.broken.append({"name": name, "key": f"{name} {kind}", "what": what, "at": at})

    def look(self, name):
        """Compares the pictures of one run with the last ones, and keeps those that are to be compared with next."""
        run, last = self.tonight[name], self.last.get(name)
        here, there, keep = self.args.tonight / name, self.args.last and self.args.last / name, self.keep / name
        keep.mkdir(exist_ok=True)
        most, empty = None, []
        for shot, view in run["pictures"].items():
            new, old = here / f"{shot}.jpg", there / f"{shot}.jpg" if last and shot in last["pictures"] else None
            use = new
            if old and old.exists():
                pixels, others = picture(new), picture(old)
                if detail(others) > 4 and detail(pixels) < EMPTY * detail(others):
                    empty.append((shot, old, new))
                    # Or an empty picture would be right tomorrow.
                    use = old
                elif same_moment(view, last["pictures"][shot]):
                    self.compared += 1
                    off = difference(pixels, others)
                    if off > SHARE:
                        most = max(most or (0,), (off, shot, old, new), key=lambda one: one[0])
                        self.changed.append(f"{name}/{shot}")
                    else:
                        # The old one stays, so that many small steps don't go unseen.
                        use = old
                else:
                    self.elsewhen += 1
            shutil.copyfile(use, keep / f"{shot}.jpg")
        if empty:
            shot, old, new = empty[0]
            self.breaks(name, "empty", f"shows nothing in {counted(len(empty), 'picture')}, first at `{shot}`", (old, new))
        if most:
            self.shown.append((*most, name))
        if not run["pictures"] and last:
            # What a crash took is compared again once it is mended.
            for shot in last["pictures"]:
                shutil.copyfile(there / f"{shot}.jpg", keep / f"{shot}.jpg")
            run = {**run, "pictures": last["pictures"]}
        (keep / "run.json").write_text(json.dumps(run, indent=1))

    def judge(self):
        for name in self.args.missing:
            self.breaks(name, "job", "did not get to its end on GitHub's machine, so what it was to check is unknown")
        for name, run in self.tonight.items():
            last = self.last.get(name)
            for kind, what in broken_in(run):
                self.breaks(name, kind, what)
            self.look(name)
            self.note(name, run, last)
        for name in sorted(self.last.keys() - self.tonight.keys()):
            if self.args.missing:
                shutil.copytree(self.args.last / name, self.keep / name)
            else:
                self.notes.append(f"{spoken(name)} is not there any more")
        for system in sorted(self.args.elsewhere.iterdir()) if self.args.elsewhere else []:
            for name, run in runs(system).items():
                called = f"{name} on {system.name}"
                for kind, what in broken_in(run):
                    self.breaks(called, kind, what)
                for shot in run["pictures"]:
                    if detail(picture(system / name / f"{shot}.jpg")) < 2:
                        self.breaks(called, f"empty {shot}", f"shows nothing at `{shot}`")
        self.costs = {}
        for path in sorted(self.args.costs.glob("**/*.json")) if self.args.costs else []:
            self.costs |= json.loads(path.read_text())
        for name, cost in self.costs.items():
            if "failed" in cost:
                self.breaks(name, "cost", "could not be timed: `" + cost["failed"].strip().splitlines()[-1][:200] + "`")
            elif what := slower(cost):
                self.breaks(name, "slower", what)
        self.all = {what: together(self.costs, what) for what in ("ms", "busy")}
        if len(self.costs) >= 10 and (most := max(by or 1 for by in self.all.values())) > ALL_SLOWER:
            self.breaks("all fights together", "slower", f"cost the processor {most * 100 - 100:.0f}% more for each frame")

        if self.args.wild:
            self.wild(self.args.wild.read_text(errors="replace"))

    def wild(self, log):
        """What came of pressing any button at any moment: crates/mech-sim/tests/rules/wild.rs. Other fights each night, so what it finds can be old."""
        self.fights = re.search(r"about (\d+) fights played", log)
        if not self.fights:
            self.breaks("wild play", "job", "did not get to its end")
        # Several play side by side, so with more than one crash it can't be told here which is whose.
        panics = re.findall(r"panicked at (?!\S*wild\.rs)[^\n]*\n([^\n]+)", log)
        for number, what in sorted(set(re.findall(r"^(FIRST=\d+ COUNT=1): (.*)", log, re.MULTILINE))):
            if panics:
                what = what.replace("see above", " or ".join(sorted(set(panics))))
            if any(may_be_fine in what for may_be_fine in MAY_BE_FINE):
                self.notes.append(f"wild play, to be looked at, as it may be the script's own fault: {what[:300]} (`{number}`)")
            else:
                self.breaks("wild play", number, f"found this: {what[:300]} (`{number}`)")

    def note(self, name, run, last):
        if len(run["tries"]) > 1 and not run["ended"].startswith("lost"):
            self.notes.append(f"{spoken(name)}: the script lost at first, and won in another way ({', '.join(run['tries'])})")
        for kind, says in (("warnings", "warns"), ("late", "gets ready only once it is on the screen, so it may show up late")):
            for line in set(run[kind]) - set(last[kind] if last else run[kind]):
                self.notes.append(f"{spoken(name)} {says}: `{line}`")
        if run["crash_before"] and not crashed(run):
            self.notes.append(f"{spoken(name)} broke off once and not when it was played again: `{run['crash_before']}`")
        if last and last["memory"] and run["memory"] > 1.25 * last["memory"]:
            self.notes.append(f"{spoken(name)} takes {run['memory'] / 1000:.1f} GB of memory, and took {last['memory'] / 1000:.1f}")
        won = [re.match(r"won at tick (\d+)", (one and one["ended"]) or "") for one in (run, last)]
        if all(won):
            now, before = (int(tick[1]) / 60 for tick in won)
            if abs(math.log(now / before)) > 0.3:
                self.notes.append(f"{spoken(name)} takes the script {now:.0f} s, and took {before:.0f}")

    def pair(self, old, new, title):
        """Both pictures on the page, under each other's name."""
        names = []
        for which, path in (("before", old), ("tonight", new)):
            to = f"pictures/{title}-{which}.jpg".replace("/", "-").replace("pictures-", "pictures/", 1)
            Image.open(path).save(self.page / to, quality=85)
            names.append(f"![{which}]({to})")
        return f"| {' | '.join(names)} |"

    def write(self):
        today = datetime.datetime.now(datetime.timezone.utc).date().isoformat()
        known = self.before.get("broken", {})
        since = {each["key"]: known.get(each["key"], today) for each in self.broken}
        fresh = [each for each in self.broken if each["key"] not in known]
        count = len({each["name"] for each in self.broken})
        lines = [f"# Nightly check: {f'{counted(count, 'thing')} broke' if count else 'nothing broke'}", ""]
        shots = sum(len(run["pictures"]) for run in self.tonight.values())
        commit, before = self.args.commit, self.before.get("commit")
        lines.append(
            f"{today}, {os.environ.get('GITHUB_REF_NAME', 'main')} at {commit[:7]}{f', compared with {before[:7]} of {self.before["date"]}' if before else ', the first night'}. "
            f"{counted(len(self.tonight), 'fight')} and tours of the menu were played by script, with {counted(shots, 'picture')}."
        )
        if self.fights:
            lines.append(f"Somebody who presses anything at any moment played {self.fights[1]} more without drawing them.")
        if self.args.link:
            lines.append(f"The logs and all pictures are with [the run]({self.args.link}).")
        if self.broken:
            lines += ["", "## Broke", ""]
            for each in sorted(self.broken, key=lambda each: (each not in fresh, each["name"])):
                old = "" if each in fresh else f" (since {since[each['key']]})"
                lines.append(f"- **{spoken(each['name'])}** {each['what']}{old}")
            for each in [each for each in self.broken if each["at"]][:PAIRS]:
                lines += ["", f"{spoken(each['name'])}:", "", "| before | tonight |", "|---|---|", self.pair(*each["at"], each["key"].replace(" ", "-"))]
        if self.changed:
            fights = len({one.split("/")[0] for one in self.changed})
            lines += ["", f"## Looks different: {counted(len(self.changed), 'picture')} of {fights} of the fights and tours", ""]
            lines.append("If that was meant, there is nothing to do: tomorrow is compared with tonight. The one that changed the most of each:")
            for off, shot, old, new, name in sorted(self.shown, key=lambda one: -one[0])[:PAIRS]:
                lines += ["", f"**{spoken(name)}**, `{shot}`, {off * 100:.0f}% of the picture:", "", "| before | tonight |", "|---|---|"]
                lines.append(self.pair(old, new, f"{name}-{shot}"))
            lines += ["", "<details><summary>All of them</summary>", "", *(f"- `{one}`" for one in self.changed), "", "</details>"]
        if self.notes:
            lines += ["", "## Worth knowing", "", *(f"- {note}" for note in self.notes)]
        if self.compared or self.elsewhen:
            lines += ["", f"{self.compared} pictures show the same moment as before and were compared. In {self.elsewhen} others the fight had gone another way, so those were only checked for being empty."]
        if before and (merged := subprocess.run(["git", "log", "--format=- %s", f"{before}..{commit}"], capture_output=True, text=True).stdout.strip()):
            lines += ["", "## Merged since", "", merged.replace("@", "@\u200b")]
        if self.costs:
            lines += ["", "<details><summary>What a frame costs the processor</summary>", ""]
            lines += ["Both builds on the same machine in turns, nothing drawn. The machines differ from night to night, so only the change counts.", ""]
            if self.all["ms"]:
                busy = f", and all threads {self.all['busy'] * 100 - 100:+.1f}%" if self.all["busy"] else ""
                lines += [f"All of them together: a frame takes {self.all['ms'] * 100 - 100:+.1f}%{busy}.", ""]
            lines += ["| | before, ms | tonight, ms | change | all threads, change | things drawn |", "|---|---:|---:|---:|---:|---:|"]
            for name, cost in sorted(self.costs.items()):
                if "failed" in cost:
                    continue
                now, old = (sum(cost[which]["ms"]) / len(cost[which]["ms"]) if which in cost else None for which in ("now", "before"))
                busy = "-"
                if old and cost["before"]["busy"]:
                    busy = f"{sum(cost['now']['busy']) / sum(cost['before']['busy']) * 100 - 100:+.0f}%"
                draws = f"{cost['now']['draws']:.0f}" + (f" (was {cost['before']['draws']:.0f})" if old else "")
                lines.append(f"| {spoken(name)} | {f'{old:.1f}' if old else '-'} | {now:.1f} | {f'{now / old * 100 - 100:+.0f}%' if old else '-'} | {busy} | {draws} |")
            lines += ["", "</details>"]
        lines += ["", "<details><summary>Everything that was played</summary>", "", "| | how it ended | pictures | took | memory |", "|---|---|---:|---:|---:|"]
        for name, run in self.tonight.items():
            lines.append(f"| {spoken(name)} | {crashed(run) or run['ended'] or 'played to its end'} | {len(run['pictures'])} | {run['seconds']} s | {run['memory'] / 1000:.1f} GB |".replace("\n", " "))
        lines += ["", "</details>", "", "How this works: `.github/workflows/nightly.yml` and `scripts/nightly`."]
        (self.page / "README.md").write_text("\n".join(lines) + "\n")
        (self.keep / "state.json").write_text(json.dumps({"commit": commit, "date": today, "broken": since}, indent=1))
        print("\n".join(lines))


def main():
    args = argparse.ArgumentParser()
    folder = lambda text: pathlib.Path(text) if text and pathlib.Path(text).is_dir() else None
    args.add_argument("--tonight", type=pathlib.Path, required=True)
    args.add_argument("--out", type=pathlib.Path, required=True)
    args.add_argument("--commit", required=True)
    for name in ("--last", "--costs", "--elsewhere"):
        args.add_argument(name, type=folder)
    args.add_argument("--wild", type=lambda text: pathlib.Path(text) if pathlib.Path(text).is_file() else None)
    args.add_argument("--missing-from", type=pathlib.Path)
    args.add_argument("--link")
    args = args.parse_args()
    args.missing = args.missing_from.read_text().split() if args.missing_from else []
    report = Report(args)
    report.judge()
    report.write()
    sys.exit(1 if report.broken else 0)


if __name__ == "__main__":
    main()
