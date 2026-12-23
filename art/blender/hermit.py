"""Hermit: a crab that moved into the gun turret of a dead battleship and took the ship's armory along.

What walks is small: a flat shell with two eyes under its brim, four long legs with their knees up, and
two thick arms. Everything over that is the ship. The turret is far too large for it, with three guns side
by side, the conning tower and its range finder on the roof, and two funnels at the back that the engines
breathe through. So there are two paints on it, and two kinds of wear.

The pieces are called by their items in crates/mech-sim/src/parts.rs: `epitaph` is the three guns, and the
head, torso, arms, legs and engines are `masthead`, `barbette`, `bosun`, `outrigger` and `stokehold`.
"""

import math

from mathutils import Vector

import mech
from ammonite import ALL, both, hull
from kit import Part, V, basis, mirrored, rect_ring
from mech import ngon
from trestle import bell, drum, knee_side, limb, ram

# By pair: hip, knee, ankle, and how far the foot is turned out, in degrees. The knees stand over the hips.
JOINTS = {
    "front": ((2.3, 2.2, 7.5), (5.2, 4.9, 9.3), (6.5, 6.2, 1.25), -44),
    "rear": ((2.3, -2.0, 7.5), (5.3, -4.6, 9.1), (6.8, -6.2, 1.25), -134),
}
# The arms hang lower than others do, under the turret's edge.
SHOULDER, UPPER, ELBOW, WRIST = V(3.6, 0.9, 10.5), V(4.75, 0.9, 10.5), V(5.05, 1.0, 7.7), V(4.95, 1.4, 5.0)
# Where the engine swings, its size next to the standard one, and its petals.
SIDE, SMALL, PETALS = V(2.0, -3.7, 10.3), 0.8, 6
# Where the three guns turn up and down, and how far apart they are. crates/mech-sim has the muzzles.
TRUNNION, APART = V(0, 2.4, 11.8), 1.9


# The crab ----------------------------------------------------------------------------------------
def pelvis(p):
    # A broad flat shell with a brim, and a belly under it.
    p.armor([rect_ring(2.0, 1.8, 2.3, -2.2, 0.7, 5.9), rect_ring(3.4, 3.2, 3.3, -3.1, 1.0, 6.7), rect_ring(3.6, 3.4, 3.4, -3.2, 1.1, 7.5)],
            "dark", 1.4, 0.08, extra=0.4, vents=((0, 4),))
    p.armor([rect_ring(4.2, 3.7, 4.3, -3.7, 1.4, 7.7), rect_ring(4.9, 4.4, 4.7, -4.0, 1.6, 8.1), rect_ring(4.1, 3.8, 3.7, -3.3, 1.4, 8.8), rect_ring(2.7, 2.7, 2.1, -2.1, 0.9, 9.15)],
            "armor", 1.7, 0.1, calm=0.85, extra=0.3, mats={(0, 0): "bone", (0, 1): "bone", (0, 7): "bone", (1, 0): "accent"})
    # Teeth along the brim in front, as such shells have.
    for x in (-1.5, -0.75, 0, 0.75, 1.5):
        p.box((x, 4.72 - abs(x) * 0.12, 8.05), (0.46, 0.7, 0.4), "bone", 0.08, taper=(0.6, 0.5))
    # The ring that the turret turns on.
    p.lathe((0, 0, 9.0), (0, 0, 9.95), [(0, 2.2, "steel"), (0.15, 2.45, "steel"), (0.3, 2.2, "recess"), (0.45, 2.3, "frame"), (0.62, 2.05, "recess"), (0.75, 2.0, "steel"), (0.95, 1.7)], "frame", 40)
    for i in range(18):
        t = math.radians(i * 20)
        p.bolt((2.32 * math.cos(t), 2.32 * math.sin(t), 9.16), (0, 0, 1), 0.08)
    # The mouth under the brim: plates that close from both sides, and light behind them.
    hull(p, (0, 3.1, 5.9), (0, 3.7, 7.6), [(0, 1.1, 0.4, 0.8, 0.2), (0.5, 2.0, 0.8, 0.8, 0.4), (1, 2.2, 0.6, 0.8, 0.4)], "dark", size=0.9)

    def side(_):
        hull(p, (0.42, 3.75, 5.75), (0.62, 4.3, 7.45), [(0, 0.45, 0.22, 0.2, 0.08), (0.5, 0.85, 0.3, 0.2, 0.14), (1, 0.7, 0.2, 0.2, 0.1)], "bone", size=1.3, extra=0.1)
        # Eyes on stalks.
        p.pipe([(0.95, 3.9, 7.6), (1.15, 4.9, 7.35), (1.3, 5.5, 7.6)], 0.2, "frame", ribs=1)
        p.lathe((1.3, 5.2, 7.75), (1.42, 6.05, 7.72), [(0, 0.3, "dark"), (0.12, 0.44, "armor"), (0.55, 0.47, "steel"), (0.68, 0.42, "steel"), (0.62, 0.34, "sensor"), (0.72, 0.26, "sensor"), (0.76, 0.02)], "dark", 22)
        p.box((1.36, 5.62, 8.22), (0.72, 0.9, 0.12), "accent", 0.04, rot=(-6, 0, 0))
        # Feelers.
        p.pipe([(0.4, 4.3, 7.3), (0.6, 5.8, 7.0), (0.75, 7.0, 7.5)], 0.06, "steel", 6, steps=4)
        for pair in JOINTS.values():
            x, y, z = pair[0]
            f = 1 if y > 0 else -1
            p.beam((1.0, y * 0.8, 7.2), (x - 0.2, y, z), 1.3, 1.3, "frame", 0.15)
            ram(p, (0.9, y * 0.7, 6.4), (x + 0.5, y + f * 0.6, z - 0.35), 0.18)
        p.lathe((1.4, 1.3, 6.35), (1.4, -1.6, 6.35), [(0, 0.1), (0.15, 0.34, "accent"), (0.6, 0.42, "armor"), (2.3, 0.42, "dark"), (2.75, 0.34, "dark"), (2.9, 0.1)], "armor", 18)
    both(p, side)
    for y in (0.95, -1.1):
        bell(p, (0, y, 6.05), (0, -0.12, -1), 0.62, 0.85)
    p.mark((0, 6, 8.35), (0, -1, -0.4), (0, 0, 1), 1.0, 0.26, "stripes")
    p.mark((0.8, 3.0, 12), (0, 0, -1), (0, 1, 0), 0.7, 0.35, "nostep")


def thigh(p, pair):
    hip, knee, ankle, _ = JOINTS[pair]
    long = (Vector(knee) - Vector(hip)).length
    with limb(p, hip, knee, knee_side(hip, knee, ankle)):
        drum(p, 1.0, 0, 0.92)
        p.beam((0, 0, -0.3), (0, 0, -long + 0.2), 1.0, 1.0, "frame", 0.12)
        # Thick in the middle, like the meat of a claw.
        p.armor([rect_ring(1.5, 1.4, 0.85, -0.7, 0.35, -long + 0.55), rect_ring(2.15, 1.9, 1.25, -0.95, 0.5, -long + 1.3),
                 rect_ring(2.3, 2.0, 1.4, -1.0, 0.55, -1.9), rect_ring(1.6, 1.5, 0.95, -0.75, 0.35, -0.75)],
                "armor", 1.8, 0.1, calm=0.85, extra=0.25, mats={(1, 0): "accent", (0, 0): "bone"}, vents=((1, 4),))
        # A ridge of short spikes along the top.
        for i in range(4):
            z = -1.2 - i * (long - 2.0) / 3
            p.box((0, 1.42 - 0.06 * i, z), (0.34, 0.7, 0.5), "bone", 0.06, taper=(0.5, 0.6))
        for x in (-0.55, 0.55):
            ram(p, (x, -0.95, -0.6), (x * 0.9, -0.95, -long + 0.35), 0.2)
        p.pipe([(1.0, -0.2, -0.7), (1.35, -0.3, -1.9), (1.05, -0.2, -long + 0.4)], 0.13, "recess", ribs=1)
        drum(p, 1.18, -long, 0.85)


def shin(p, pair):
    hip, knee, ankle, _ = JOINTS[pair]
    long = (Vector(ankle) - Vector(knee)).length
    with limb(p, knee, ankle, knee_side(hip, knee, ankle)):
        # One long pike of plate, bent round the frame, that thins toward the foot.
        p.beam((0, 0, 0), (0, 0, -long + 0.2), 0.7, 0.7, "frame", 0.1)
        rings = [(0.62, 0.55, 0.42, -0.42, 0.18, 0.4), (0.95, 0.85, 0.62, -0.58, 0.26, 1.7), (1.35, 1.2, 0.95, -0.72, 0.36, 3.6), (1.75, 1.5, 1.25, -0.85, 0.46, 5.6), (1.9, 1.6, 1.35, -0.9, 0.5, 6.9)]
        rings = [rect_ring(a, b, f, r, c, -long + z * long / 8.3) for a, b, f, r, c, z in rings]
        p.armor(rings[:3], "dark", 1.7, 0.08, calm=0.85, extra=0.2, mats={(1, 0): "bone", (1, 1): "bone", (1, 7): "bone"})
        p.armor(rings[2:], "armor", 1.8, 0.1, calm=0.85, extra=0.25, mats={(1, 0): "accent"}, vents=((0, 3), (0, 5)))
        # The knee stands up past the joint in a prow.
        p.armor([rect_ring(1.1, 1.6, 1.85, 0.75, 0.24, -1.9), rect_ring(1.8, 2.0, 1.95, 0.75, 0.34, -0.7), rect_ring(1.6, 1.8, 1.7, 0.7, 0.3, 0.45), rect_ring(0.6, 0.8, 1.2, 0.6, 0.14, 1.75)],
                "bone", 1.9, 0.1, calm=0.95, extra=0.1, mats={(2, 0): "accent"})
        for s in (1, -1):
            p.box((s * 1.0, 0, -0.1), (0.42, 1.2, 1.3), "dark", 0.12)
            ram(p, (s * 0.55, -0.95, -0.5), (s * 0.36, -0.55, -long * 0.6), 0.16)
        # A jet behind the knee, blowing down along the leg.
        p.box((0, -1.0, -0.9), (1.3, 0.8, 1.0), "frame", 0.14)
        bell(p, (0, -1.3, -1.35), (0, -0.2, -1), 0.52, 1.2)
        p.mark((0, 5, -long * 0.42), (0, -1, 0), (0, 0, 1), 0.8, 0.5, "number")


def foot(p, pair):
    """Round pads would do for a ship's deck. Four spread claws hold on to anything."""
    ankle, turn = JOINTS[pair][2:]
    with p.at((ankle[0], ankle[1], 0), (0, 0, turn)):
        drum(p, 0.62, ankle[2], 0.52, 0)
        for s in (1, -1):
            p.box((s * 0.5, 0, 0.9), (0.26, 0.9, 0.9), "frame", 0.08)
        p.armor([ngon(1.35, 0.12, 8), ngon(1.35, 0.5, 8), ngon(0.9, 0.95, 8)], "dark", 1.4, 0.07, calm=0.9, extra=0.2)
        for a, far in ((0, 2.9), (55, 2.6), (-55, 2.6), (180, 2.2)):
            with p.at(rot=(0, 0, a)):
                p.armor([rect_ring(0.3, 0.9, far, 0.8, 0.1, 0.05), rect_ring(0.34, 0.95, far - 0.1, 0.8, 0.12, 0.42), rect_ring(0.3, 0.75, far - 1.0, 0.6, 0.1, 1.05)],
                        "armor", 1.6, 0.07, calm=0.95, extra=0.15, mats={(0, 0): "bone"})
                p.beam((0, 0.6, 1.1), (0, far - 0.7, 0.72), 0.3, 0.2, "accent" if a == 0 else "steel", 0.05)


# Arms --------------------------------------------------------------------------------------------
def shoulder(p):
    p.beam((1.5, 0.7, 10.5), SHOULDER, 1.2, 1.1, "frame", 0.14)
    p.joint(SHOULDER - V(0.3, 0, 0), SHOULDER + V(1.0, 0, 0), 0.95)
    # A casemate, flat on top for whatever stands on it.
    p.armor([rect_ring(1.9, 1.9, 2.3, -0.6, 0.4, 9.7, 5.05), rect_ring(2.5, 2.5, 2.7, -1.0, 0.55, 10.4, 5.1), rect_ring(2.5, 2.5, 2.6, -1.0, 0.55, 11.5, 5.05), rect_ring(1.9, 1.9, 2.1, -0.7, 0.4, 12.0, 4.95)],
            "armor", 1.8, 0.1, calm=0.85, extra=0.25, mats={(0, i): "dark" for i in ALL} | {(1, 0): "bone", (1, 6): "accent"})
    for y in (-0.4, 0.85, 2.1):
        p.bolt((6.33, y, 11.2), (1, 0, 0), 0.12)
    p.mark((9, 0.85, 10.95), (-1, 0, 0), (0, 0, 1), 1.4, 0.95, "number")


def upper_arm(p):
    p.cyl(UPPER, ELBOW, 0.6, "frame", 18)
    hull(p, ELBOW, UPPER, [(0.14, 1.25, 0.75, 0.75, 0.3), (0.36, 1.6, 1.0, 0.95, 0.42), (0.72, 1.3, 0.8, 0.8, 0.35)], "dark", size=1.4)
    p.joint(ELBOW - V(0.85, 0, 0), ELBOW + V(0.85, 0, 0), 0.8)


def forearm(p):
    p.cyl(WRIST + V(0, 0, -0.1), ELBOW, 0.55, "frame", 18)
    hull(p, WRIST, ELBOW, [(0.04, 1.7, 1.05, 1.0, 0.4), (0.3, 2.35, 1.5, 1.3, 0.62), (0.62, 2.3, 1.45, 1.3, 0.6), (0.95, 1.4, 0.85, 0.85, 0.36)], "armor", size=1.8,
         mats={(0, i): "accent" for i in ALL}, vents=((1, 4),))
    # A ridge of spikes down the outer side.
    for i in range(4):
        at = WRIST.lerp(ELBOW, 0.2 + i * 0.2) + V(1.15, 0, 0)
        p.box(at, (0.6, 0.5, 0.36), "bone", 0.06, taper=(0.7, 0.6))
    p.piston(WRIST + V(0, 1.2, 0.5), ELBOW + V(0, 0.95, -0.3), 0.15)
    p.mark((9, 1.2, 6.2), (-1, 0, 0), (0, 0, 1), 1.0, 0.24, "code")


def hand(p):
    with p.at(WRIST, scale=(1.35, 1.35, 1.2)):
        with p.at(-Vector(mech.WRIST)):
            mech.hand(p)


# The ship ----------------------------------------------------------------------------------------
def torso(p):
    """The gunhouse. Its front wall leans back and is the thickest plate there is."""
    p.lathe((0, 0, 9.6), (0, 0, 10.4), [(0, 1.7, "steel"), (0.1, 2.3, "steel"), (0.35, 2.4, "recess"), (0.5, 2.6, "bone"), (0.8, 2.6)], "steel", 40)
    house = [rect_ring(5.3, 5.6, 3.1, -2.1, 1.2, 10.3), rect_ring(6.0, 6.6, 3.9, -2.4, 1.5, 11.0), rect_ring(5.8, 6.4, 3.5, -2.4, 1.5, 12.7), rect_ring(4.9, 5.7, 2.1, -2.1, 1.3, 13.9)]
    p.armor(house, "armor", 2.5, 0.13, calm=0.75, extra=0.3, mats={(0, i): "dark" for i in ALL} | {(1, 1): "bone", (1, 7): "bone", (2, 0): "bone"}, vents=((1, 3), (1, 5)))
    # A belt of thicker plate, riveted on.
    p.armor([rect_ring(6.16, 6.76, 4.0, -2.5, 1.54, 11.05), rect_ring(6.12, 6.72, 3.92, -2.5, 1.54, 11.45)], "accent", 2.2, 0.09, calm=1.0, extra=0.0, skip=(0,))
    # The bustle at the back, where the shells come up.
    p.armor([rect_ring(1.1, 1.0, -2.0, -4.4, 0.25, 10.6), rect_ring(1.5, 1.3, -2.0, -5.0, 0.35, 11.4), rect_ring(1.5, 1.3, -2.0, -4.9, 0.35, 13.0), rect_ring(1.1, 1.0, -1.8, -4.2, 0.25, 13.7)],
            "dark", 1.8, 0.1, calm=0.8, extra=0.3, mats={(1, 4): "accent"})
    p.box((0, -4.95, 12.2), (0.85, 0.2, 1.1), "steel", 0.05)
    for z in (11.85, 12.55):
        p.bolt((0, -5.06, z), (0, -1, 0), 0.1)

    def side(s):
        # Hoods for the aimers' sights, a ladder, vents like mushrooms, a rail to hold on to.
        p.box((2.05, 2.2, 13.5), (0.8, 1.2, 0.6), "dark", 0.12)
        p.box((2.05, 2.86, 13.52), (0.5, 0.08, 0.2), "sensor", 0.02)
        p.lathe((1.6, -1.2, 13.8), (1.6, -1.2, 14.6), [(0, 0.24, "steel"), (0.45, 0.24, "steel"), (0.46, 0.44, "armor"), (0.66, 0.4, "armor"), (0.8, 0.1)], "steel", 18)
        for i in range(5):
            p.beam((3.28, -1.15, 11.3 + i * 0.3), (3.28, -0.65, 11.3 + i * 0.3), 0.07, 0.07, "steel", 0.01)
        rail = [(2.9, 1.6, 13.1), (3.02, 0.5, 13.45), (2.95, -0.8, 13.55), (2.6, -1.9, 13.5)]
        for a, b in zip(rail, rail[1:]):
            p.cyl(a, b, 0.04, "steel", 6, ch=0)
        for x, y, z in rail:
            p.cyl((x, y, z), (x - 0.1, y, z - 0.45), 0.04, "steel", 6, ch=0)
        # A small gun in each cheek of the turret.
        p.lathe((2.75, 2.3, 12.0), (3.05, 4.0, 12.0), [(0, 0.5, "dark"), (0.5, 0.52, "steel"), (0.7, 0.4, "recess"), (0.75, 0.2, "steel"), (1.72, 0.16, "steel"), (1.72, 0.1, "recess"), (1.4, 0.08)], "dark", 18)
        p.pipe([(1.0, -2.2, 13.2), (1.5, -2.8, 12.6), (1.2, -2.5, 11.4)], 0.14, "recess", ribs=1)
    both(p, side)
    # Old wounds, patched with whatever there was.
    for x, y, z, turn, mat in ((-1.3, 0.2, 13.98, 12, "bone"), (0.9, -1.0, 13.98, -20, "steel"), (1.3, 0.9, 13.95, 8, "dark")):
        p.box((x, y, z), (1.1, 0.8, 0.1), mat, 0.03, rot=(0, 0, turn))
        for i in (-1, 1):
            for j in (-1, 1):
                p.bolt((x + i * 0.4, y + j * 0.28, z + 0.05), (0, 0, 1), 0.05)
    p.lathe((0, 0.15, 13.7), (0, 0.15, 14.35), [(0, 1.35, "dark"), (0.25, 1.4, "steel"), (0.4, 1.2, "recess"), (0.6, 1.1)], "dark", 28)
    p.mark((9, 0.3, 12.1), (-1, 0, 0.05), (0, 0, 1), 2.0, 0.5, "name")
    p.mark((-9, 0.3, 12.1), (1, 0, 0.05), (0, 0, 1), 2.0, 0.5, "name")
    # On the slope of the roof, over the guns.
    p.mark((0, 6.05, 17.1), (0, -0.65, -0.76), (0, 0, 1), 1.2, 0.9, "number")


def head(p):
    """The conning tower: a slit all round, a range finder with an eye at each end, and a mast."""
    p.lathe((0, 0.15, 14.1), (0, 0.15, 14.8), [(0, 0.9, "recess"), (0.3, 1.05, "frame"), (0.6, 0.95)], "frame", 24)
    p.armor([rect_ring(1.7, 1.9, 1.15, -1.1, 0.5, 14.6), rect_ring(2.0, 2.1, 1.35, -1.2, 0.6, 15.0), rect_ring(1.95, 2.05, 1.3, -1.2, 0.6, 15.45)], "armor", 1.6, 0.09, calm=0.85, extra=0.2)
    p.armor([rect_ring(1.75, 1.85, 1.12, -1.05, 0.5, 15.45), rect_ring(1.75, 1.85, 1.12, -1.05, 0.5, 15.7)], "recess", 1.6, 0.02, extra=0.0)
    p.box((0, 1.16, 15.58), (1.0, 0.12, 0.17), "sensor", 0.03)
    for s in (1, -1):
        p.box((s * 0.98, 0.5, 15.58), (0.08, 0.7, 0.15), "sensor", 0.02)
    p.armor([rect_ring(2.25, 2.15, 1.6, -1.2, 0.65, 15.72), rect_ring(2.1, 2.05, 1.4, -1.2, 0.6, 16.0), rect_ring(1.2, 1.3, 0.55, -0.9, 0.4, 16.5), rect_ring(1.1, 1.2, 0.45, -0.85, 0.35, 17.0)],
            "bone", 1.5, 0.08, calm=0.9, extra=0.15, mats={(1, i): "armor" for i in ALL} | {(0, 0): "accent"})
    # The range finder, as long as the turret is wide.
    p.lathe((-3.7, -0.1, 17.35), (3.7, -0.1, 17.35), [(0, 0.4, "steel"), (0.08, 0.62, "bone"), (1.0, 0.62, "steel"), (1.1, 0.4, "dark"), (2.7, 0.44, "steel"), (2.8, 0.62, "accent"),
            (4.6, 0.62, "steel"), (4.7, 0.44, "dark"), (6.3, 0.4, "steel"), (6.4, 0.62, "bone"), (7.3, 0.62, "steel"), (7.4, 0.4)], "dark", 22)
    for s in (1, -1):
        p.lathe((s * 3.18, 0.3, 17.35), (s * 3.18, 0.72, 17.35), [(0, 0.42, "steel"), (0.3, 0.44, "steel"), (0.25, 0.32, "sensor"), (0.36, 0.2, "sensor"), (0.4, 0.02)], "steel", 20)
        p.beam((s * 0.5, -0.3, 16.9), (s * 1.9, -0.1, 17.1), 0.14, 0.14, "steel", 0.03)
    # The mast, with yards and what is left of its rigging.
    top = V(0, -1.55, 21.2)
    p.beam((0, -0.75, 16.6), top, 0.3, 0.3, "steel", 0.04, taper=(0.35, 0.35))
    for s in (1, -1):
        p.cyl((s * 0.7, -0.6, 16.7), (0, -1.15, 19.0), 0.06, "steel", 8, ch=0)
    for z, w, y in ((18.7, 1.7, -1.1), (19.9, 1.1, -1.33)):
        p.beam((-w, y, z), (w, y, z), 0.13, 0.13, "steel", 0.02)
        for s in (1, -1):
            p.cyl((s * w, y, z), (s * w, y, z + 0.4), 0.05, "accent", 8, ch=0)
    p.box((0, -1.05, 18.3), (0.7, 0.6, 0.35), "dark", 0.06)
    p.box((0, -1.6, 21.25), (0.16, 0.16, 0.2), "sensor", 0.02)
    # A dish that still turns its face to the sea.
    p.lathe((0.0, -0.9, 18.45), (0.0, -0.45, 18.55), [(0, 0.1, "steel"), (0.1, 0.42, "steel"), (0.32, 0.6, "bone"), (0.36, 0.56, "recess"), (0.2, 0.1)], "steel", 20)


# The engines ---------------------------------------------------------------------------------------
def standard(p):
    return p.at(SIDE, scale=(SMALL,) * 3)


def engine(p):
    """A furnace on its side of the bustle: it breathes in through the funnel over it and blows out below."""
    p.beam((1.0, -1.7, 11.4), SIDE + V(0, 0, 0.6), 1.1, 1.0, "frame", 0.14)
    with standard(p):
        p.lathe((0, 0, 2.9), (0, 0, -4.0), [(0, 1.1, "steel"), (0.15, 1.5, "armor"), (0.9, 1.72, "armor"), (2.6, 1.78, "steel"), (2.7, 1.6, "recess"), (2.95, 1.6, "recess"), (3.0, 1.78, "accent"),
                (3.6, 1.74, "steel"), (3.7, 1.5, "dark"), (5.2, 1.3, "steel"), (5.35, 1.42, "steel"), (5.6, 1.3, "burnt"), (6.6, 1.12, "burnt"), (6.85, 1.02, "burnt"), (6.2, 0.75, "burnt"), (6.0, 0.4, "heat")], "frame", 32)
        for i in range(10):
            t = math.radians(i * 36)
            p.beam((1.62 * math.cos(t), 1.62 * math.sin(t), -0.9), (1.45 * math.cos(t), 1.45 * math.sin(t), -2.3), 0.2, 0.16, "steel", 0.03, up=(math.cos(t), math.sin(t), 0))
        for turn in (-70, 0, 70, 180):
            with p.at(rot=(0, 0, turn)):
                p.piston((1.72, 0, -1.2), (1.4, 0, -3.1), 0.1)
        p.lathe((0, 0, -3.3), (0, 0, -4.6), [(0, 0.5, "heat"), (0.25, 0.45, "burnt"), (0.8, 0.34, "burnt"), (1.3, 0.05)], "burnt", 20)
    # The funnel, raked back, with a cap, bands in the ship's colors and a steam pipe up its side.
    foot, top = SIDE + V(0.1, -0.1, 1.9), SIDE + V(0.75, -2.2, 7.4)
    way = (top - foot).normalized()
    p.lathe(foot, top, [(0, 1.25, "dark"), (0.5, 1.2, "armor"), (2.9, 1.14, "accent"), (3.9, 1.12, "armor"), (4.6, 1.1, "steel"), (4.7, 1.3, "steel"), (5.0, 1.32, "dark"), (5.7, 1.24, "dark"),
            (5.85, 1.18, "recess"), (5.8, 1.0, "recess"), (4.2, 0.9, "recess"), (4.1, 0.05, "recess")], "armor", 30)
    for k in (1.2, 2.1):
        p.lathe(foot + way * k, foot + way * (k + 0.12), [(0, 1.18), (0.03, 1.27), (0.09, 1.27), (0.12, 1.18)], "steel", 28)
    # The company's sign, where a ship wears it.
    p.mark(foot + way * 3.4 + V(4, -3, 0), (-0.8, 0.6, 0), way, 0.9, 0.9, "fish")
    side = basis(way)
    for turn in (20, 150, 265):
        t = math.radians(turn)
        out = side @ V(math.cos(t), math.sin(t), 0)
        p.cyl(foot + way * 0.6 + out * 1.36, foot + way * 5.2 + out * 1.36, 0.13, "steel", 10)
        p.lathe(foot + way * 5.2 + out * 1.36, foot + way * 5.6 + out * 1.36, [(0, 0.13), (0.1, 0.2, "bone"), (0.4, 0.2)], "bone", 10)
    for turn in (0, 90, 180, 270):  # the cage over its mouth
        out = side @ V(math.cos(math.radians(turn)), math.sin(math.radians(turn)), 0)
        p.beam(foot + way * 5.78 + out * 1.05, foot + way * 6.1, 0.09, 0.09, "steel", 0.02)
    p.mark(foot + way * 1.7 + V(6, 0, 0), (-1, 0, 0), way, 1.1, 0.6, "danger")


def fan(p):
    with standard(p):
        p.lathe((0, 0, 2.8), (0, 0, 3.3), [(0, 0.4), (0.3, 0.42, "steel"), (0.5, 0.1)], "steel", 16)
        for i in range(10):
            with p.at(rot=(0, 0, i * 36)):
                p.box((0.68, 0, 3.0), (0.62, 0.3, 0.06), "steel", 0.02, rot=(28, 0, 0))


def petal_pivot(i):
    turn = 2 * math.pi * (i + 0.5) / PETALS
    return SIDE + V(math.cos(turn), math.sin(turn), 0) * 1.12 * SMALL + V(0, 0, -3.75) * SMALL, turn


def petal(p, i):
    _, turn = petal_pivot(i)
    half = math.pi / PETALS
    with standard(p), p.at(rot=(0, 0, math.degrees(turn))):
        def rim(r, share, z):
            return V(r * math.cos(half * share), r * math.sin(half * share), z)
        for a, b in ((-0.93, -0.03), (0.03, 0.93)):
            for z0, z1, r0, r1, mat, thick in ((-3.8, -4.6, 1.14, 1.26, "steel", 0.1), (-4.65, -5.4, 1.26, 1.12, "burnt", 0.08)):
                poly = [rim(r0, a, z0), rim(r0, b, z0), rim(r1, b * 0.97, z1), rim(r1, a * 0.97, z1)]
                n = (poly[1] - poly[0]).cross(poly[2] - poly[0]).normalized()
                if n.x < 0:
                    poly.reverse()
                    n = -n
                p.plate(poly, mat, thick, 0, 0.025)
                p.plate([q - n * 0.03 for q in reversed(poly)], "burnt", 0.02, 0.01, 0.01, sink=0.04)


# The guns ------------------------------------------------------------------------------------------
def cradle(p):
    """What the three barrels slide in. It points along +y from the trunnions."""
    p.lathe((-2.9, 0, 0), (2.9, 0, 0), [(0, 0.5, "steel"), (0.1, 0.85, "steel"), (0.4, 0.95, "dark"), (5.4, 0.95, "steel"), (5.7, 0.85, "steel"), (5.8, 0.5)], "dark", 26)
    p.armor([rect_ring(5.2, 5.4, 1.9, -0.5, 0.4, -1.05), rect_ring(5.9, 5.9, 2.3, -0.7, 0.6, -0.5), rect_ring(5.9, 5.9, 2.3, -0.7, 0.6, 0.5), rect_ring(5.2, 5.4, 1.9, -0.5, 0.4, 1.05)],
            "dark", 1.8, 0.1, calm=0.85, extra=0.25)
    for k in (-1, 0, 1):
        x = k * APART
        # A blister of armor round the root of each.
        p.lathe((x, 1.9, 0), (x, 3.7, 0), [(0, 1.0, "bone"), (0.5, 1.02, "bone"), (1.1, 0.92, "steel"), (1.2, 0.86, "recess"), (1.8, 0.84)], "bone", 26)
        for i in range(8):
            t = math.radians(i * 45 + 22)
            p.bolt((x + 0.95 * math.cos(t), 2.5, 0.95 * math.sin(t)), (math.cos(t), 0, math.sin(t)), 0.08)
        for s in (1, -1):
            p.piston((x + s * 0.5, 1.8, 0.95), (x + s * 0.42, 4.6, 0.72), 0.13)
    p.mark((0, 1.2, 6), (0, 0, -1), (0, 1, 0), 1.4, 0.36, "stripes")


def barrel(p, k):
    """One of the ship's guns: thick, stepped, and burnt black at the end. The middle one is longest."""
    x, more = k * APART, 0.5 if k == 0 else 0.0
    end = 11.0 + more
    p.lathe((x, 2.2, 0), (x, end, 0), [(0, 0.7, "steel"), (0.3, 0.8, "steel"), (2.6, 0.76, "steel"), (2.7, 0.84, "accent"), (3.3, 0.84, "steel"), (3.4, 0.7, "armor"), (5.6, 0.62, "steel"),
            (5.7, 0.68, "steel"), (5.9, 0.68, "dark"), (6.0, 0.56, "dark"), (7.3 + more, 0.52, "dark"), (7.4 + more, 0.72, "burnt"), (8.6 + more, 0.76, "burnt"), (8.8 + more, 0.7, "burnt"),
            (8.8 + more, 0.44, "recess"), (6.4, 0.4, "recess"), (6.4, 0.02, "recess")], "dark", 30)
    # Slots in the muzzle brake.
    for i in range(6):
        t = math.radians(i * 60)
        for y in (end - 0.95, end - 0.5):
            p.beam((x + 0.7 * math.cos(t), y, 0.7 * math.sin(t)), (x + 0.7 * math.cos(t), y + 0.26, 0.7 * math.sin(t)), 0.3, 0.16, "recess", 0.02, up=(math.cos(t), 0, math.sin(t)))
    # One ring for everything it ever sank.
    for i in range(3 + k):
        y = 6.0 + i * 0.34
        p.lathe((x, y, 0), (x, y + 0.16, 0), [(0, 0.6), (0.02, 0.7), (0.14, 0.7), (0.16, 0.6)], "bone", 24)


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "bosun": [(shoulder, SHOULDER, "torso"), (upper_arm, UPPER, "shoulder"), (forearm, ELBOW, "upper_arm"), (hand, WRIST, "forearm")],
    "stokehold": [(engine, SIDE, "torso"), (fan, SIDE, "engine")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build, *more):
        part = Part(name, pivot, parent)
        build(part, *more)
        part.finish()
        parts.append(part)

    one("outrigger/pelvis", (0, 0, 9.0), None, pelvis)
    one("barbette/torso", (0, 0, 9.9), "pelvis", torso)
    one("masthead/head", (0, 0.15, 14.65), "torso", head)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                above = f"{item}/{parent}_{letter}" if parent in own else parent
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        for i in range(PETALS):
            parts.append(mirrored(lambda p, i=i: petal(p, i), f"stokehold/petal{i}_{letter}", petal_pivot(i)[0], f"stokehold/engine_{letter}", side))
        for pair, (hip, knee, ankle, _) in JOINTS.items():
            above = "outrigger/pelvis"
            for build, pivot in ((thigh, hip), (shin, knee), (foot, ankle)):
                name = f"outrigger/{build.__name__}_{pair}_{letter}"
                parts.append(mirrored(lambda p, build=build, pair=pair: build(p, pair), name, pivot, above, side))
                above = name
    gun = Part("epitaph/great", TRUNNION, "torso")
    with gun.at(TRUNNION):
        cradle(gun)
    gun.finish()
    parts.append(gun)
    for k in range(3):
        part = Part(f"epitaph/bore{k}", TRUNNION + V((k - 1) * APART, 2.2, 0), "epitaph/great")
        with part.at(TRUNNION):
            barrel(part, k - 1)
        part.finish()
        parts.append(part)
    return parts
