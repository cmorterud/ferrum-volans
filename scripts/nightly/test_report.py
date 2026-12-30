#!/usr/bin/env python3
"""Two made-up nights, what report.py has to say about the second, and how publish.sh puts that on its branch:

    python3 scripts/nightly/test_report.py
"""

import json
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

import numpy
from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
VIEW = "camera 1.0,2.0,3.0,0.000,0.000,1.000 mechs 1.0,0.0,1.0;9.0,0.0,9.0"


def scene(seed=1, spot=None):
    """A picture with something to see, and maybe a square of another color in it."""
    pixels = numpy.random.default_rng(seed).integers(40, 200, (17, 30, 3), dtype=numpy.uint8).repeat(16, 0).repeat(16, 1)[:270]
    if spot:
        pixels[: spot[0], : spot[1]] = (255, 0, 255)
    return pixels


class Night:
    def __init__(self, folder):
        self.folder = folder
        folder.mkdir()

    def run(self, name, picture, **other):
        (self.folder / name).mkdir()
        run = {"name": name, "options": ["--shots", "."], "exit": 0, "stuck": False, "seconds": 5, "ended": "won at tick 6000", "tries": ["won at tick 6000"]}
        run |= {"errors": [], "warnings": [], "late": [], "panic": None, "loaded": 9.0, "crash_before": None, "memory": 3000, "pictures": {}}
        if picture is not None:
            run["pictures"] = {"goal-01-00000": {"tick": 1, "view": other.pop("view", VIEW)}}
            Image.fromarray(picture).save(self.folder / name / "goal-01-00000.jpg", quality=92)
        (self.folder / name / "run.json").write_text(json.dumps(run | other))


class Reports(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.at = pathlib.Path(self.temp.name)
        self.nth = 0
        self.first, self.second = Night(self.at / "first"), Night(self.at / "second")

    def report(self, tonight, last, *more):
        """Whether it is red, and the page."""
        self.nth += 1
        out = self.at / f"out-{self.nth}"
        last = ["--last", str(last)] if last else []
        done = subprocess.run(
            [sys.executable, HERE / "report.py", "--tonight", tonight, "--out", out, "--commit", "c0ffee0123", *last, *more], capture_output=True, text=True
        )
        self.assertIn(done.returncode, (0, 1), done.stderr)
        self.assertEqual(done.stderr, "")
        return done.returncode == 1, (out / "page/README.md").read_text(), out / "keep"

    def nights(self, *more):
        red, _, keep = self.report(self.first.folder, None)
        self.assertFalse(red)
        return self.report(self.second.folder, keep, *more)

    def test_the_same_twice_is_nothing_to_speak_of(self):
        for night in (self.first, self.second):
            night.run("mission-landfall", scene())
        red, page, _ = self.nights()
        self.assertFalse(red)
        self.assertIn("nothing broke", page)
        self.assertNotIn("Looks different", page)

    def test_another_look_is_shown_and_is_not_red_and_is_what_comes_next(self):
        self.first.run("mission-landfall", scene())
        self.second.run("mission-landfall", scene(spot=(100, 100)))
        red, page, keep = self.nights()
        self.assertFalse(red)
        self.assertIn("Looks different: 1 picture of 1", page)
        self.assertIn("mission-landfall-goal-01-00000-tonight.jpg", page)
        red, page, _ = self.report(self.second.folder, keep)
        self.assertNotIn("Looks different", page)

    def test_another_moment_is_not_compared(self):
        self.first.run("mission-landfall", scene())
        self.second.run("mission-landfall", scene(2), view=VIEW.replace("9.0", "50.0"))
        red, page, _ = self.nights()
        self.assertFalse(red)
        self.assertNotIn("Looks different", page)

    def test_an_empty_picture_is_red_every_night_until_it_is_mended(self):
        self.first.run("mission-landfall", scene())
        self.second.run("mission-landfall", scene() * 0, view=VIEW.replace("9.0", "50.0"))
        for keep in (None, None):
            red, page, keep = self.nights() if keep is None else self.report(self.second.folder, keep)
            self.assertTrue(red)
            self.assertIn("shows nothing", page)

    def test_a_crash_is_red_and_keeps_the_old_pictures(self):
        self.first.run("mission-landfall", scene())
        self.second.run("mission-landfall", None, exit=101, panic="panicked at bot.rs:1: attempt to multiply with overflow", ended=None, tries=[None])
        red, page, keep = self.nights()
        self.assertTrue(red)
        self.assertIn("1 thing broke", page)
        self.assertIn("multiply with overflow", page)
        self.assertTrue((keep / "mission-landfall/goal-01-00000.jpg").exists())
        red, page, _ = self.report(self.second.folder, keep)
        self.assertIn("(since ", page)

    def test_a_mission_that_never_ends_or_cannot_be_won_is_red(self):
        for night, first, second in ((self.first, "won at tick 6000", "won at tick 6000"), (self.second, "not over, at goal 2 of 5 since tick 90", "lost at tick 9, at goal 1 of 5")):
            night.run("mission-landfall", scene(), ended=first, tries=[first])
            night.run("mission-umbra", scene(), ended=second, tries=[second] * (1 if second.startswith("won") else 3))
        red, page, _ = self.nights()
        self.assertTrue(red)
        self.assertIn("is never over", page)
        self.assertIn("was lost in 3 of 3 tries", page)

    def test_only_what_is_slower_every_time_is_red(self):
        for night in (self.first, self.second):
            night.run("mission-landfall", scene())
        costs = self.at / "costs"
        costs.mkdir()
        cost = lambda now, before: {"now": {"ms": now, "busy": [], "draws": 9}, "before": {"ms": before, "busy": [], "draws": 9}}
        times = {"arena-drum": cost([12, 12, 12, 12], [10, 10, 10, 10]), "arena-forge": cost([12, 10, 10, 12], [10, 10, 10, 10]), "arena-drift": cost([10], [10])}
        (costs / "1.json").write_text(json.dumps(times))
        red, page, _ = self.nights("--costs", costs)
        self.assertTrue(red)
        self.assertIn("**arena drum** takes the processor 20% longer", page)
        self.assertIn("1 thing broke", page)
        # A little in every fight is as good as much in one.
        (costs / "1.json").write_text(json.dumps({f"arena-{n}": cost([10.4], [10]) for n in range(20)}))
        red, page, _ = self.report(self.second.folder, None, "--costs", costs)
        self.assertTrue(red)
        self.assertIn("**all fights together** cost the processor 4% more", page)

    def test_what_the_wild_player_finds(self):
        for night in (self.first, self.second):
            night.run("mission-landfall", scene())
        log = self.at / "wild.txt"
        log.write_text("FIRST=7 COUNT=1: it never ends: goal 1, at tick 9 of umbra\nabout 90 fights played\n")
        red, page, _ = self.nights("--wild", log)
        self.assertFalse(red)
        self.assertIn("it never ends", page)
        log.write_text(
            "thread '<unnamed>' (7) panicked at /fixed/src/arith.rs:572:1:\nattempt to multiply with overflow\n"
            "FIRST=7 COUNT=1: it crashed: see above, at tick 9 of umbra\nabout 90 fights played\n"
            "thread 'nothing_breaks' (6) panicked at crates/mech-sim/tests/rules/wild.rs:467:5:\n1 things were wrong.\n"
        )
        red, page, _ = self.report(self.second.folder, None, "--wild", log)
        self.assertTrue(red)
        self.assertIn("it crashed: attempt to multiply with overflow, at tick 9", page)
        log.write_text("error: could not compile\n")
        self.assertTrue(self.report(self.second.folder, None, "--wild", log)[0])

    def test_a_job_that_failed_is_red_and_loses_no_picture(self):
        self.first.run("mission-landfall", scene())
        self.second.run("mission-umbra", scene())
        (self.at / "missing.txt").write_text("play\n")
        red, page, keep = self.nights("--missing-from", self.at / "missing.txt")
        self.assertTrue(red)
        self.assertTrue((keep / "mission-landfall/goal-01-00000.jpg").exists())

    def test_a_page_with_pictures_gets_to_its_branch(self):
        """From a copy that has only scripts/nightly checked out, as in the workflow."""
        there, here = self.at / "there.git", self.at / "here"
        git = lambda *args: subprocess.run(["git", *args], check=True, capture_output=True, text=True).stdout
        git("init", "--bare", str(there))
        git("init", str(here))
        for name in ("scripts/nightly/a", "crates/b", "out/page/README.md", "out/page/pictures/c.jpg"):
            (here / name).parent.mkdir(parents=True, exist_ok=True)
            (here / name).write_text(name)
        git("-C", str(here), "add", "scripts", "crates")
        git("-C", str(here), "-c", "user.name=a", "-c", "user.email=a@b", "commit", "-m", "a")
        git("-C", str(here), "remote", "add", "origin", str(there))
        git("-C", str(here), "sparse-checkout", "set", "scripts/nightly")
        told = self.at / "told"
        env = os.environ | {"RUNNER_TEMP": str(self.at), "GITHUB_SHA": "1234567890", "GITHUB_OUTPUT": str(told)}
        subprocess.run([str(HERE / "publish.sh"), "out/page"], cwd=here, env=env, check=True, capture_output=True)
        self.assertEqual(git("-C", str(there), "ls-tree", "-r", "--name-only", "nightly").split(), ["README.md", "pictures/c.jpg"])
        self.assertIn(git("-C", str(there), "rev-parse", "nightly").strip(), told.read_text())


if __name__ == "__main__":
    unittest.main()
