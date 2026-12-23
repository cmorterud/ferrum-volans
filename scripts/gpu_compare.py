#!/usr/bin/env python3
"""Compares the frame times scripts/gpu_profile.sh took of two builds, as a Markdown table.

    python3 scripts/gpu_compare.py <dir with main-1/, main-2/, branch-1/, branch-2/>
"""

import csv
import pathlib
import re
import sys

ROWS = [("p50, ms", "p50_ms"), ("**p99, ms**", "p99_ms"), ("slowest, ms", "max_ms"), ("average fps", "average_fps")]


def whole_run(path):
    """The last "run" line of a frame-times.csv: the whole of one timed run."""
    with open(path, newline="") as file:
        runs = [row for row in csv.DictReader(file) if row["part"] == "run"]
    if not runs:
        raise SystemExit(f"no whole run in {path}")
    return runs[-1]


def rounds(folder, build):
    return [whole_run(path) for path in sorted(folder.glob(f"{build}-[0-9]/logs/frame-times.csv"))]


def values(runs, column):
    return [float(run[column]) for run in runs]


def average(numbers):
    return sum(numbers) / len(numbers)


def arenas(folder, branch):
    """The branch's other arenas next to its first one."""
    names = sorted({path.name.removeprefix("arena-")[:-2] for path in folder.glob("arena-*-[0-9]")})
    others = {name: runs for name in names if (runs := rounds(folder, f"arena-{name}"))}
    if not others:
        return []
    lines = ["", "The branch in other fights: arenas, mechs, battles and missions:", ""]
    lines += [f"| | first arena | {' | '.join(others)} |", "|---|---:|" + "---:|" * len(others)]
    for label, column in ROWS:
        cells = [f"{average(values(runs, column)):.2f}" for runs in [branch, *others.values()]]
        lines.append(f"| {label} | {' | '.join(cells)} |")
    lines += ["", "Their slowest frames, and where in the run they were (60 ticks are a second):", ""]
    lines += [f"- {name}: {slowest}" for name in others for slowest in slowest_frames(folder / f"arena-{name}-1" / "log.txt")]
    return lines


def slowest_frames(path):
    """What the game says of its slowest frames at the end of a run, if it does."""
    log = path.read_text(errors="replace") if path.exists() else ""
    return re.findall(r"slowest frames: (.*)", log)[-1:]


def report(folder):
    main, branch = rounds(folder, "main"), rounds(folder, "branch")
    if not branch:
        raise SystemExit(f"no frame times in {folder}/branch-*/logs")
    first = branch[0]
    lines = ["## GPU profile (NVIDIA T4)", ""]
    lines.append(
        f"The scripted run at {first['width']}x{first['height']}, {float(first['seconds']):.0f} seconds timed, the average of "
        f"{len(branch)} runs. A T4 is not a player's card, so read the change, not the total. How the game feels, and "
        "whether it is fast enough, is judged on a real desktop."
    )
    lines += ["", "| | main | branch | change | same build, two runs |", "|---|---:|---:|---:|---:|"]
    for label, column in ROWS:
        after = average(values(branch, column))
        before = average(values(main, column)) if main else None
        change = f"{after - before:+.2f} ({(after / before - 1) * 100:+.0f}%)" if before else "-"
        apart = max(max(numbers) - min(numbers) for runs in (main, branch) if (numbers := values(runs, column)))
        lines.append(f"| {label} | {'-' if before is None else f'{before:.2f}'} | {after:.2f} | {change} | {apart:.2f} |")
    lines += ["", "The last column is how far apart two runs of the same build were: a change smaller than that says nothing."]
    lines += arenas(folder, branch)
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    print(report(pathlib.Path(sys.argv[1])), end="")
