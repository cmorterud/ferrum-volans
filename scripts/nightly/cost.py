#!/usr/bin/env python3
"""Times what a frame costs the processor in every arena, mission and battle, in two builds that take turns.

    python3 scripts/nightly/cost.py <program> <the program before, or none> <out file> [--part 1/3] [--only NAME[,NAME...]] [--seconds 40]

It draws nothing and needs no graphics card: scripts/processor_time.sh does the timing and says what that can't tell. The
machines are shared with others, so a time by itself means little. That is why both builds run on the same machine in turns, and why a
fight that looks slower is timed again, twice as often, before report.py is told.
"""

import argparse
import json
import os
import pathlib
import subprocess
import tempfile

from play import asked, fits, shares

TIMER = pathlib.Path(__file__).resolve().parent.parent / "processor_time.sh"
# By how much a fight has to look slower to be timed again.
LOOKS_SLOWER = 1.04


def timed(builds, options, seconds, rounds):
    """For each build the usual frame of each round in ms, what all threads together did for one, and how many things it draws."""
    with tempfile.TemporaryDirectory() as folder:
        done = subprocess.run(
            [str(TIMER), *builds, "--", str(seconds), *options],
            capture_output=True,
            text=True,
            env={**os.environ, "ROUNDS": str(rounds), "OUT": folder},
        )
    rows = [line.split() for line in done.stdout.splitlines() if line[:1].isdigit()]
    if done.returncode or len(rows) != len(builds) * rounds:
        raise RuntimeError((done.stdout + done.stderr)[-1500:])
    of = lambda build, column: [float(row[column]) for row in rows if row[0] == str(build + 1)]
    # A game from before the option that tells it says "-".
    told = all(row[7] != "-" for row in rows)
    return [{"ms": of(build, 3), "busy": of(build, 7) if told else [], "draws": of(build, 6)[0]} for build in range(len(builds))]


def in_turns(builds, options, seconds):
    """Both builds in turns, and again if tonight's looks slower. Without the one before if only that can't play the fight, as
    with a mission that is new tonight."""
    try:
        times = timed(builds, options, seconds, 1)
        if len(builds) == 2 and looks_slower(*times):
            for one, more in zip(times, timed(builds, options, seconds, 3)):
                one["ms"] += more["ms"]
                one["busy"] += more["busy"]
        return times
    except RuntimeError:
        if len(builds) == 1:
            raise
        return timed(builds[:1], options, seconds, 1)


def looks_slower(now, before):
    return any(one > LOOKS_SLOWER * other for what in ("ms", "busy") for one, other in zip(now[what], before[what]))


def main():
    args = argparse.ArgumentParser()
    args.add_argument("program")
    args.add_argument("before")
    args.add_argument("out")
    args.add_argument("--part", default="1/1")
    args.add_argument("--only")
    args.add_argument("--seconds", type=int, default=40)
    args = args.parse_args()
    builds = [args.program] + ([args.before] if pathlib.Path(args.before).is_file() else [])
    arenas = asked(args.program, "--arena")
    fights = {f"mission-{name}": ["--mission", name] for name in asked(args.program, "--mission")}
    fights |= {f"arena-{name}": ["--arena", name] for name in arenas}
    fights |= {f"battle-{name}": ["--arena", name, "--battle"] for name in arenas if fits(args.program, ["--arena", name, "--battle"])}
    part, parts = map(int, args.part.split("/"))
    share = shares([{"name": name, "weight": 1} for name in fights], parts)[part - 1]
    result = {}
    for name in sorted(run["name"] for run in share if not args.only or run["name"] in args.only.split(",")):
        try:
            times = in_turns(builds, fights[name], args.seconds)
        except RuntimeError as why:
            result[name] = {"failed": str(why)}
            print(f"{name}: could not be timed\n{why}", flush=True)
            continue
        result[name] = {"now": times[0]} | ({"before": times[1]} if len(times) == 2 else {})
        told = " and ".join(f"{each['ms']} ms, {each['busy']} of all threads, {each['draws']:.0f} draws" for each in times)
        print(f"{name}: {told} before" if len(times) == 2 else f"{name}: {told}", flush=True)
    pathlib.Path(args.out).write_text(json.dumps(result, indent=1))


if __name__ == "__main__":
    main()
