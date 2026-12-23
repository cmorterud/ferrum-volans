"""Wrecklight: a hunter in a torn oilskin, with a lamp on a boom like the light that wreckers hung out to bring ships onto
the rocks, or that some fish carry before their teeth.

It is thin, stooped and too long in the arms, and nobody sees much of it: a broad hat, a coat in rags, and the lamp. The
lamp leaves its hook and hangs in the air wherever it is sent, and whoever looks for the hunter finds that instead. Then
the harpoon comes out from under the coat.

The pieces are called by their items in crates/mech-sim/src/parts.rs: `gaffer` is the harpoon gun with its reel and the
boat gun for the other hand, and the head, torso, arms, legs, engines and shoulders are `souwester`, `keelson`,
`longshore`, `wader`, `snuffer` and `falselight`. All joints are where the standard mech has them, so any of these fits on
any other mech.
"""

import math
import random

from mathutils import Vector

import mech
from ammonite import ALL, both, hull
from kit import Part, V, mirrored, rect_ring
from mech import ngon

# The engines, and how many leaves each has at its mouth.
SIDE, FLAPS = V(1.75, -2.45, 12.6), 3
# What a fist closes round.
GRIP = Vector(mech.WRIST) + V(0, 0.45, -0.7)
# Where the boom stands, built on the right side and mirrored to the left, and where the lamp hangs from it.
FOOT, HOOK = V(1.15, -1.75, 12.9), V(4.7, 4.3, 19.15)
# The front of the harpoon gun, along +y from the grip.
SEAT = 3.6


def rags(p, rng, a, b, drop, out, mat, strips, wide=1.12, lean=(0, 0, 0)):
    """A sheet of stiff oilskin from a to b, in strips that end where they were torn."""
    a, b, lean, out = Vector(a), Vector(b), Vector(lean), Vector(out).normalized()
    step = (b - a) / strips
    for i in range(strips):
        top = a + step * (i + 0.5) + out * (0.05 if i % 2 else 0.0)
        long = drop * rng.uniform(0.66, 1.0)
        low = top - V(0, 0, long) + lean * long + out * rng.uniform(0.0, 0.12) * long
        mid = top.lerp(low, 0.55) + out * 0.05 * long
        w = step.length * wide
        kind = "dark" if rng.random() < 0.16 else mat
        p.beam(mid, top, w, 0.12, kind, 0.03, up=out)
        # The lower half is narrower, and may be split.
        if rng.random() < 0.4:
            for s in (-0.27, 0.27):
                p.beam(low + step * s + V(0, 0, rng.uniform(0, 0.25) * long), mid + step * s, w * 0.42, 0.1, kind, 0.02, up=out, taper=(0.7, 1))
        else:
            p.beam(low, mid, w * rng.uniform(0.6, 0.95), 0.1, kind, 0.02, up=out, taper=(rng.uniform(0.4, 0.9), 1))


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    p.armor([rect_ring(1.2, 1.1, 0.75, -0.8, 0.26, 7.6), rect_ring(2.0, 1.9, 1.05, -1.1, 0.4, 8.4), rect_ring(1.9, 1.8, 1.0, -1.05, 0.36, 9.2)], "dark", 1.1, 0.07)
    # A belt with hooks and lines on it.
    p.armor([rect_ring(2.35, 2.25, 1.25, -1.3, 0.45, 9.0), rect_ring(2.35, 2.25, 1.25, -1.3, 0.45, 9.38)], "bone", 2.0, 0.05, calm=1.0, extra=0.0)
    p.box((0, 1.34, 9.18), (0.7, 0.16, 0.62), "steel", 0.06)
    p.box((0, 1.44, 9.18), (0.4, 0.06, 0.32), "recess", 0.03)
    p.pipe([(-0.9, 1.35, 9.0), (-0.5, 1.55, 8.1), (0.3, 1.5, 7.8), (0.95, 1.35, 9.0)], 0.09, "accent", 8, ribs=0)
    hull(p, (0, 0.8, 7.0), (0, 1.0, 8.8), [(0, 0.3, 0.16, 0.3, 0.08), (0.5, 0.95, 0.4, 0.45, 0.22), (1, 1.1, 0.3, 0.45, 0.22)], "armor", size=1.5)

    def side(_):
        p.joint((0.7, 0, 8.7), (1.6, 0, 8.7), 0.66)
        p.piston((0.55, 0.8, 9.0), (1.3, 0.8, 7.7), 0.11)
        p.pipe([(0.55, -0.95, 9.1), (1.15, -1.25, 8.7), (1.3, -0.75, 7.9)], 0.1, "recess", ribs=1)
    both(p, side)


def skirt_front(p):
    p.box((0.95, 1.2, 9.2), (0.9, 0.24, 0.26), "steel", 0.05)
    rags(p, random.Random(11), (0.5, 1.4, 9.2), (1.6, 1.25, 9.2), 3.4, (0.1, 1, 0.1), "accent", 2, lean=(0.08, 0.14, 0))


def skirt_side(p):
    p.box((2.05, 0, 9.2), (0.24, 1.7, 0.26), "steel", 0.05)
    rags(p, random.Random(7), (2.2, 1.0, 9.2), (2.2, -1.1, 9.2), 5.2, (1, 0, 0.1), "accent", 3, lean=(0.2, -0.06, 0))


def skirt_rear(p):
    p.box((0.95, -1.2, 9.2), (1.3, 0.24, 0.26), "steel", 0.05)
    rags(p, random.Random(23), (0.15, -1.4, 9.2), (1.95, -1.25, 9.2), 6.4, (0.1, -1, 0.1), "accent", 3, lean=(0.06, -0.24, 0))


def thigh(p):
    hip, knee = Vector(mech.HIP), Vector(mech.KNEE)
    p.joint((1.1, 0, 8.7), (2.3, 0, 8.7), 0.72)
    p.cyl(knee, hip, 0.4, "frame", 16)
    # Lean, with everything on the outside, and a knee that is carried far forward.
    hull(p, knee + V(0, 0.75, 0.25), hip + V(0, 0.15, -0.3), [(0, 0.8, 0.45, 0.4, 0.18), (0.45, 1.25, 0.65, 0.6, 0.3), (0.85, 1.3, 0.7, 0.7, 0.3), (1, 0.9, 0.5, 0.5, 0.2)], "armor", size=1.6, mats={(0, i): "bone" for i in (0, 1, 7)}, vents=((1, 2), (1, 6)))
    for x in (1.4, 2.15):
        p.piston((x, -0.75, 7.7), (x + 0.1, -0.35, 5.2), 0.15)
    p.joint((1.2, 0.15, 5.0), (2.5, 0.15, 5.0), 0.56)
    p.pipe([(2.35, 0.2, 7.9), (2.6, -0.4, 6.8), (2.45, -0.2, 5.5)], 0.11, "recess", ribs=1)


HOCK = V(1.95, -1.85, 3.55)


def shin(p):
    """Back to the hock and forward again to the ankle, like a wading bird's."""
    knee, ankle = Vector(mech.KNEE), Vector(mech.ANKLE)
    hull(p, HOCK, knee + V(0, 0.2, 0.05), [(0, 0.7, 0.42, 0.42, 0.16), (0.45, 1.05, 0.6, 0.62, 0.26), (0.85, 1.2, 0.72, 0.6, 0.3), (1, 0.8, 0.5, 0.4, 0.2)], "dark", up=(0, 0.5, 1), size=1.4, mats={(1, i): "armor" for i in (0, 1, 7)})
    hull(p, knee + V(0, 0.55, -0.55), knee + V(0, 0.75, 0.75), [(0, 0.8, 0.3, 0.3, 0.16), (0.5, 1.15, 0.5, 0.3, 0.26), (1, 0.7, 0.25, 0.3, 0.16)], "bone", size=1.8)
    p.joint(HOCK - V(0.55, 0, 0), HOCK + V(0.55, 0, 0), 0.5)
    hull(p, ankle + V(0, 0, 0.1), HOCK, [(0, 0.66, 0.36, 0.36, 0.14), (0.35, 0.8, 0.44, 0.42, 0.18), (0.8, 0.95, 0.52, 0.5, 0.22), (1, 0.7, 0.4, 0.4, 0.16)], "armor", size=1.5)
    # The tendon that does the work.
    p.piston(HOCK + V(0, -0.5, 0.35), knee + V(0, -0.85, 0.35), 0.17)
    p.piston(ankle + V(0, 0.42, 0.35), HOCK + V(0, 0.95, 0.55), 0.13)
    hull(p, HOCK + V(0, -0.35, -0.3), HOCK + V(0, -0.95, 1.0), [(0, 0.6, 0.3, 0.3, 0.12), (0.5, 0.46, 0.24, 0.24, 0.1), (1, 0.08, 0.05, 0.05, 0.02)], "bone", size=1.7, extra=0.0)
    p.nozzle((1.95, -1.1, 2.0), (0, -0.7, -0.8), 0.34, 0.75, 8)
    p.mark((6, -1.0, 4.2), (-1, 0, 0), (0, 0, 1), 0.55, 0.4, "number")


def claw(p, a, b, wide):
    """A toe with a nail on it."""
    a, b = Vector(a), Vector(b)
    hull(p, a, b, [(0, wide, 0.3, 0.3, 0.12), (0.5, wide * 0.85, 0.24, 0.24, 0.1), (0.8, wide * 0.65, 0.17, 0.17, 0.07)], "armor", up=(0, 0, 1), size=1.6, h=0.05, extra=0.0)
    p.beam(a.lerp(b, 0.76), b - V(0, 0, 0.06), wide * 0.42, 0.24, "bone", 0.04, taper=(1, 1))
    p.lathe(b - (b - a).normalized() * 0.2, b + (b - a).normalized() * 0.55 - V(0, 0, 0.1), [(0, 0.15, "bone"), (0.7, 0.02)], "bone", 8)


def foot(p):
    x, y, z = mech.ANKLE
    p.joint((x - 0.5, y, z), (x + 0.5, y, z), 0.45)
    hull(p, (x, y - 0.25, 0.4), (x, y + 1.45, 0.42), [(0, 0.8, 0.45, 0.35, 0.18), (0.5, 1.15, 0.5, 0.36, 0.22), (1, 1.1, 0.32, 0.34, 0.16)], "dark", up=(0, 0, 1), size=1.4)
    # One toe back and one to each side.
    claw(p, (x, y - 0.3, 0.38), (x, y - 2.1, 0.2), 0.62)
    for s in (1, -1):
        claw(p, (x + s * 0.35, 1.0, 0.38), (x + s * 1.35, 2.95, 0.2), 0.62)
    p.piston((x, y + 0.3, 1.2), (x, y + 1.25, 0.75), 0.12)


def toe(p):
    x, y, z = mech.TOE
    p.joint((x - 0.4, y, z), (x + 0.4, y, z), 0.24)
    claw(p, (x, y, 0.36), (x, y + 2.35, 0.2), 0.72)


# Body ------------------------------------------------------------------------------------------
def torso(p):
    """A keel for a spine, ribs round it, and not much between them."""
    p.lathe((0, 0, 9.5), (0, 0.1, 11.2), [(0, 0.6, "steel"), (0.25, 0.8, "recess"), (0.5, 0.62, "frame"), (0.75, 0.8, "recess"), (1.0, 0.62, "frame"), (1.25, 0.8, "recess"), (1.7, 0.7)], "frame", 22)
    p.armor([rect_ring(1.1, 1.0, 0.8, -0.8, 0.3, 10.7), rect_ring(1.9, 1.8, 1.15, -1.05, 0.45, 11.7), rect_ring(2.4, 2.3, 1.35, -1.2, 0.55, 12.9), rect_ring(1.9, 1.8, 1.1, -1.1, 0.45, 13.75), rect_ring(1.2, 1.1, 0.75, -0.8, 0.3, 14.15)], "dark", 1.2, 0.07, extra=0.35)
    # The keel, down the front.
    hull(p, (0, 0.95, 9.9), (0, 1.45, 13.8), [(0, 0.3, 0.3, 0.3, 0.08), (0.4, 0.7, 0.62, 0.4, 0.2), (0.8, 0.9, 0.5, 0.4, 0.24), (1, 0.6, 0.2, 0.4, 0.16)], "bone", size=1.7)
    # A coal behind it that glows between the ribs.
    p.box((0, 1.2, 12.2), (1.9, 0.5, 1.7), "sensor", 0.1)
    for k in range(5):
        z = 11.1 + k * 0.62
        wide = 1.25 + 0.42 * math.sin(math.radians(35 + k * 30))
        for s in (1, -1):
            p.pipe([(s * 0.3, 1.72 - abs(k - 3) * 0.05, z + 0.25), (s * wide * 0.72, 1.72 - abs(k - 3) * 0.06, z + 0.05), (s * wide, 0.9, z - 0.15), (s * wide * 0.98, -0.6, z + 0.1)], 0.17 if k % 2 else 0.2, "armor" if k % 2 else "bone", 8, steps=5)
    # Vertebrae, down the back, where it stoops.
    for k in range(7):
        z = 10.0 + k * 0.6
        y = -1.15 - 0.35 * math.sin(math.radians(k * 26))
        p.box((0, y, z), (0.62, 0.62, 0.4), "bone" if k % 2 else "steel", 0.08, rot=(-10 + k * 5, 0, 0))
        p.beam((0, y - 0.25, z + 0.05), (0, y - 0.7, z - 0.18), 0.2, 0.28, "bone", 0.04, taper=(0.5, 0.5))
    # The collar of the coat, turned up, open in front.
    rng = random.Random(3)
    for k in range(9):
        t = math.radians(-50 + 280 * (k + 0.5) / 9 + 180 + 40)
        out = V(math.cos(t), math.sin(t), 0)
        if out.y > 0.55:
            continue
        base = V(0, 0, 13.75) + V(out.x * 1.45, out.y * 1.15, 0)
        hull(p, base, base + out * 0.6 + V(0, 0, rng.uniform(1.3, 1.75)), [(0, 0.86, 0.07, 0.07, 0.03), (0.6, 1.0, 0.08, 0.08, 0.03), (1, 0.74, 0.05, 0.05, 0.02)], "accent", up=(out.x, out.y, 0.2), size=2.0, h=0.03, extra=0.0, calm=1.0)

    def side(s):
        p.joint((0.9, -0.1, 13.0), (2.5, -0.1, 13.0), 0.72)
        p.beam((0.5, -1.0, 13.1), (2.1, -0.75, 13.4), 0.5, 0.55, "frame", 0.1)
        p.piston((0.45, -1.35, 11.4), (2.0, -0.9, 13.1), 0.15)
        p.pipe([(0.7, 1.1, 13.5), (1.5, 1.35, 12.9), (1.9, 0.8, 12.4)], 0.12, "recess", ribs=1)
    both(p, side)
    p.mark((0.9, 6, 13.35), (0, -1, 0), (0, 0, 1), 0.5, 0.35, "number")
    p.mark((0, -6, 13.2), (0, 1, 0), (0, 0, 1), 0.9, 0.24, "name")


def head(p):
    """A long face under a sou'wester, with one good eye and one small one."""
    p.lathe((0, 0.1, 13.95), (0, 0.35, 14.6), [(0, 0.5, "recess"), (0.3, 0.6, "frame"), (0.5, 0.5, "recess"), (0.68, 0.56)], "frame", 18)
    hull(p, (0, 0.55, 14.2), (0, 0.35, 15.75), [(0, 0.55, 0.5, 0.45, 0.16), (0.35, 0.85, 0.85, 0.7, 0.28), (0.75, 1.1, 0.8, 0.85, 0.34), (1, 1.0, 0.6, 0.75, 0.3)], "dark", size=1.1, h=0.06, mats={(0, 0): "bone", (0, 1): "bone", (0, 7): "bone"})
    # What it breathes through: three pipes that run down into the collar.
    for x in (-0.3, 0, 0.3):
        p.pipe([(x, 1.3, 14.75), (x * 1.2, 1.55, 14.35), (x * 1.6, 1.2, 13.8)], 0.11, "steel", 8, ribs=1)
    for x, r in ((0.3, 0.27), (-0.36, 0.15)):
        p.lathe((x, 1.0, 15.18), (x, 1.36, 15.16), [(0, r * 1.2, "steel"), (0.24, r * 1.25, "steel"), (0.26, r * 0.95, "recess"), (0.3, r * 0.85, "sensor"), (0.38, r * 0.3, "sensor")], "steel", 18)
    # The hat: a crown, and a brim that is short in front and long behind.
    with p.at((0, 0.2, 15.62), (-9, 0, 0)):
        brim = lambda k, z: [V(q.x, q.y * (1.0 if q.y > 0 else 1.32), z - (0.0 if q.y > 0 else 0.16 * q.y * q.y / 4) - 0.05 * q.x * q.x / 4) for q in ngon(k, 0, 14)]
        p.armor([brim(2.15, 0.0), brim(2.2, 0.12), brim(1.2, 0.42), brim(1.12, 0.95), brim(0.6, 1.3)], "accent", 1.6, 0.05, calm=0.95, extra=0.1)
        p.lathe((0, 0, 0.42), (0, 0, 0.62), [(0, 1.16, "dark"), (0.03, 1.27, "dark"), (0.17, 1.24, "dark"), (0.2, 1.1)], "dark", 26, closed=False)
        p.lathe((0, 0, 1.25), (0, 0, 1.55), [(0, 0.3, "steel"), (0.12, 0.3, "steel"), (0.3, 0.1)], "steel", 14)
        p.mark((0, 0, 6), (0, 0.1, -1), (0, 1, 0), 0.7, 0.7, "fish")


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    x, y, z = mech.SHOULDER
    p.joint((2.2, y, z), (4.4, y, z), 0.72)
    hull(p, (3.95, y, 11.9), (3.75, y, 14.0), [(0, 1.0, 0.7, 0.7, 0.26), (0.5, 1.5, 1.0, 1.0, 0.42), (1, 1.1, 0.75, 0.75, 0.3)], "dark", size=1.4)
    # The cape of the coat lies over it, in two layers.
    rng = random.Random(5)
    hull(p, (2.5, y, 14.65), (5.0, y, 13.55), [(0, 2.0, 0.1, 0.2, 0.08), (0.4, 2.9, 0.26, 0.3, 0.16), (0.85, 3.2, 0.24, 0.3, 0.16), (1, 3.1, 0.1, 0.25, 0.1)], "accent", up=(0.4, 0, 1), size=2.2, h=0.07, extra=0.0, calm=1.0)
    rags(p, rng, (4.95, 1.45, 13.7), (4.95, -1.65, 13.7), 1.9, (1, 0, 0.25), "accent", 4, lean=(0.28, 0, 0))
    rags(p, rng, (2.9, 1.5, 14.35), (4.8, 1.5, 13.75), 1.4, (0.1, 1, 0.2), "accent", 2, lean=(0.05, 0.2, 0))
    rags(p, rng, (2.9, -1.7, 14.35), (4.8, -1.7, 13.75), 1.7, (0.1, -1, 0.2), "accent", 2, lean=(0.05, -0.2, 0))
    for yy in (0.8, -1.0):
        p.bolt((3.7, yy, 14.42), (0.4, 0, 1), 0.13)
    p.mark((10, -0.1, 14.4), (-0.85, 0, -0.5), (-0.5, 0, 0.85), 1.0, 0.8, "number")


def upper_arm(p):
    a, b = Vector(mech.SHOULDER) + V(1.5, 0, 0), Vector(mech.ELBOW)
    p.cyl(b, a - V(0, 0, 0.4), 0.34, "frame", 16)
    hull(p, b + V(0, 0, 0.3), a - V(0, 0, 0.5), [(0, 0.7, 0.42, 0.42, 0.16), (0.5, 1.0, 0.6, 0.6, 0.26), (1, 0.85, 0.5, 0.5, 0.2)], "armor", size=1.5, vents=((0, 2), (0, 6)))
    p.joint(b - V(0.6, 0, 0), b + V(0.6, 0, 0), 0.5)
    for y in (0.62, -0.62):
        p.piston(b + V(0.1, y, 0.2), b + V(0, y, 2.3), 0.12)


def forearm(p):
    a, b = Vector(mech.ELBOW), Vector(mech.WRIST)
    hull(p, b, a, [(0, 0.8, 0.5, 0.5, 0.2), (0.4, 1.15, 0.72, 0.7, 0.3), (0.8, 1.3, 0.8, 0.85, 0.32), (1.05, 0.8, 0.5, 0.55, 0.2)], "armor", size=1.5, mats={(0, i): "bone" for i in ALL}, vents=((1, 2), (1, 6)))
    # A spur back over the elbow, and line wound round the wrist.
    hull(p, a + V(0, -0.5, -0.8), a + V(0, -1.15, 1.6), [(0, 0.5, 0.4, 0.35, 0.12), (0.5, 0.4, 0.3, 0.3, 0.1), (1, 0.06, 0.05, 0.05, 0.02)], "bone", size=1.8, extra=0.0)
    for k in range(4):
        z = b.z + 0.18 + k * 0.17
        p.lathe((b.x, b.y, z), (b.x, b.y, z + 0.15), [(0, 0.52), (0.03, 0.64, "accent"), (0.12, 0.64, "accent"), (0.15, 0.52)], "accent", 16)
    p.mark((12, 0.2, 8.6), (-1, 0, 0), (0, 0, 1), 1.0, 0.28, "code")


def hand(p):
    mech.hand(p)
    # Nails, longer than fingers should be.
    for i in range(4):
        z = 6.42 - i * 0.215
        p.beam((3.95, 1.0, z), (3.45, 1.2 + 0.05 * i, z - 0.1), 0.13, 0.15, "bone", 0.02, taper=(0.3, 0.3))


# The harpoon gun -------------------------------------------------------------------------------
def gun(p):
    """For the right hand: a tube, a reel with more line on it than anybody has ever asked for, and a brake."""
    with p.at(GRIP):
        p.box((0, 0, 0), (0.3, 0.4, 1.4), "recess", 0.05)
        p.armor([[V(*q) for q in ((-0.55, -2.1, 0.55), (0.55, -2.1, 0.55), (0.55, 1.9, 0.55), (-0.55, 1.9, 0.55))], [V(*q) for q in ((-0.7, -2.3, 0.95), (0.7, -2.3, 0.95), (0.7, 2.1, 0.95), (-0.7, 2.1, 0.95))],
                 [V(*q) for q in ((-0.62, -2.1, 1.7), (0.62, -2.1, 1.7), (0.62, 1.8, 1.7), (-0.62, 1.8, 1.7))]], "dark", 1.3, 0.07, extra=0.3)
        # The tube, open in front, with a flare like a trumpet.
        p.lathe((0, 1.6, 1.15), (0, SEAT + 0.6, 1.15), [(0, 0.62, "steel"), (0.2, 0.7, "steel"), (0.5, 0.7, "dark"), (0.55, 0.55, "dark"), (1.7, 0.55, "steel"), (1.75, 0.68, "accent"), (2.0, 0.68, "accent"), (2.05, 0.56, "steel"), (2.6, 0.78, "bone"), (2.5, 0.6, "recess"), (1.6, 0.4, "recess")], "dark", 24)
        for a in range(4):
            t = math.radians(45 + a * 90)
            o = V(math.cos(t), 0, math.sin(t))
            p.piston(V(0, 0.9, 1.15) + o * 0.85, V(0, 3.2, 1.15) + o * 0.72, 0.1)
        # The reel, across the breech: two wheels with the line between them.
        p.lathe((-1.15, -1.1, 1.75), (1.15, -1.1, 1.75), [(0, 0.35, "steel"), (0.05, 1.3, "steel"), (0.2, 1.38, "accent"), (0.34, 1.3, "steel"), (0.36, 1.02, "recess"), (0.5, 1.08, "bone"), (0.8, 1.02, "bone"), (1.15, 1.1, "bone"), (1.5, 1.02, "bone"), (1.8, 1.08, "bone"), (1.94, 1.02, "recess"), (1.96, 1.3, "steel"), (2.1, 1.38, "accent"), (2.25, 1.3, "steel"), (2.3, 0.35)], "steel", 30)
        for s in (1, -1):
            for k in range(6):
                t = math.radians(k * 60)
                p.beam((s * 1.17, -1.1 + 0.25 * math.cos(t), 1.75 + 0.25 * math.sin(t)), (s * 1.17, -1.1 + 1.1 * math.cos(t), 1.75 + 1.1 * math.sin(t)), 0.16, 0.1, "bone", 0.02, up=(s, 0, 0))
            p.beam((s * 0.85, -1.1, 1.75), (s * 0.7, 0.8, 1.2), 0.3, 0.3, "steel", 0.05)
        # A crank, and a motor that is stronger than it.
        p.beam((1.35, -1.1, 1.75), (1.35, -0.3, 2.35), 0.14, 0.22, "steel", 0.03)
        p.cyl((1.3, -0.3, 2.35), (1.85, -0.3, 2.35), 0.13, "accent", 12)
        p.lathe((-1.2, -1.1, 1.75), (-1.95, -1.1, 1.75), [(0, 0.62, "dark"), (0.1, 0.72, "dark"), (0.55, 0.7, "steel"), (0.6, 0.5, "sensor"), (0.7, 0.46, "sensor"), (0.75, 0.2)], "dark", 22)
        # The line goes out through an eye over the tube.
        p.pipe([(0, -0.4, 2.75), (0, 1.2, 2.35), (0, 2.7, 1.98)], 0.09, "bone", 8)
        p.lathe((0, 2.6, 2.0), (0, 2.85, 1.96), [(0, 0.13, "steel"), (0.0, 0.26, "steel"), (0.25, 0.26, "steel"), (0.25, 0.13, "steel")], "steel", 16, closed=True)
        p.mark((9, 0.7, 1.2), (-1, 0, 0), (0, 0, 1), 1.0, 0.4, "danger")


def harpoon(p):
    """What it throws: a shaft as long as a truck, a head with four barbs that spring open, and fins to fly by."""
    with p.at(GRIP + V(0, SEAT, 1.15)):
        p.lathe((0, -1.8, 0), (0, 2.7, 0), [(0, 0.22, "steel"), (0.15, 0.3, "steel"), (0.5, 0.3, "accent"), (0.9, 0.3, "accent"), (0.95, 0.19, "steel"), (3.3, 0.19, "steel"), (3.35, 0.3, "bone"), (3.9, 0.34, "bone"), (4.0, 0.22, "steel"), (4.5, 0.22)], "steel", 16)
        # The head: three edges to a point.
        for a in range(3):
            with p.at(rot=(0, a * 120, 0)):
                hull(p, (0, 2.5, 0.1), (0, 4.9, 0.02), [(0, 0.12, 0.72, 0.1, 0.03), (0.18, 0.14, 0.78, 0.1, 0.04), (1, 0.03, 0.04, 0.03, 0.01)], "bone", up=(0, 0, 1), size=2.2, h=0.02, extra=0.0, calm=1.0)
        for a in range(4):
            t = math.radians(45 + a * 90)
            o = V(math.cos(t), 0, math.sin(t))
            p.beam(V(0, 2.3, 0) + o * 0.24, V(0, 1.15, 0) + o * 1.05, 0.2, 0.12, "steel", 0.02, up=o, taper=(0.35, 0.5))
        p.lathe((0, 1.75, 0), (0, 1.95, 0), [(0, 0.2), (0.02, 0.36, "sensor"), (0.18, 0.36, "sensor"), (0.2, 0.2)], "sensor", 16)


def boat_gun(p):
    """For the left: two short barrels as wide as a door, sawn off, and a stock that was cut down to fit under a coat."""
    with p.at(GRIP):
        p.box((0, 0, 0), (0.3, 0.42, 1.4), "recess", 0.05)
        hull(p, (0, -2.4, 0.55), (0, 0.5, 1.05), [(0, 0.6, 0.35, 0.5, 0.14), (0.3, 0.55, 0.3, 0.35, 0.12), (0.7, 1.0, 0.45, 0.45, 0.2), (1, 1.5, 0.6, 0.55, 0.24)], "accent", up=(0, 0, 1), size=1.7, extra=0.0)
        p.box((0, 0.55, 1.1), (1.9, 1.3, 1.15), "dark", 0.14)
        for s in (0.55, -0.55):
            p.lathe((s, 1.0, 1.15), (s, 4.3, 1.15), [(0, 0.5, "steel"), (0.2, 0.56, "steel"), (0.9, 0.54, "dark"), (1.0, 0.48, "dark"), (2.6, 0.46, "steel"), (2.65, 0.56, "bone"), (3.1, 0.58, "bone"), (3.3, 0.54, "steel"), (3.2, 0.4, "recess"), (1.8, 0.38, "recess")], "dark", 22)
            # Hammers, one for each.
            p.beam((s, 0.1, 1.6), (s, -0.45, 2.15), 0.2, 0.24, "steel", 0.04, taper=(0.7, 0.8))
        p.beam((0, 1.1, 1.68), (0, 4.1, 1.62), 0.24, 0.14, "steel", 0.03)
        p.box((0, 2.4, 0.62), (1.35, 1.7, 0.4), "accent", 0.1)
        for y in (1.9, 2.4, 2.9):
            p.box((0, y, 0.44), (1.15, 0.12, 0.12), "dark", 0.02)
        p.mark((9, 0.6, 1.15), (-1, 0, 0), (0, 0, 1), 0.7, 0.4, "number")


# The lamp --------------------------------------------------------------------------------------
def boom(p):
    """A davit that bends over the shoulder, with the wire for the lamp along it."""
    p.box(FOOT + V(-0.1, 0.15, 0), (1.0, 0.8, 1.5), "frame", 0.12)
    p.joint(FOOT + V(-0.45, -0.25, 0.5), FOOT + V(0.55, -0.25, 0.5), 0.5)
    pts = [FOOT + V(0.05, -0.3, 0.4), V(1.5, -3.0, 16.3), V(2.0, -2.5, 19.3), V(3.0, -0.4, 21.2), V(4.1, 2.4, 21.0), HOOK + V(0, 0, 0.35)]
    p.pipe(pts, 0.27, "frame", 12, ribs=0, steps=8)
    p.pipe([q + V(0.05, -0.12, 0.42) for q in pts[1:]], 0.09, "accent", 8, steps=8)
    # Clamps along it, where the pipe is known to pass.
    for k in range(1, len(pts) - 1):
        q, way = pts[k], (pts[k + 1] - pts[k - 1]).normalized()
        p.lathe(q - way * 0.2, q + way * 0.2, [(0, 0.26, "steel"), (0.04, 0.44, "steel" if k % 2 else "bone"), (0.36, 0.44, "steel" if k % 2 else "bone"), (0.4, 0.26)], "steel", 18)
    p.piston(FOOT + V(0.1, -0.5, -0.6), V(1.45, -2.75, 15.4), 0.2)
    p.lathe(HOOK + V(-0.2, 0, 0.35), HOOK + V(0.2, 0, 0.35), [(0, 0.2, "steel"), (0.02, 0.5, "steel"), (0.12, 0.36, "recess"), (0.28, 0.36, "recess"), (0.38, 0.5, "steel"), (0.4, 0.2)], "steel", 20)
    p.pipe([HOOK + V(0, 0, 0.1), HOOK + V(0, 0.22, -0.18), HOOK + V(0, 0, -0.42), HOOK + V(0, -0.22, -0.22)], 0.08, "steel", 8)
    p.box(FOOT + V(0.2, -0.75, 0.0), (0.7, 0.4, 0.6), "dark", 0.08)
    p.box(FOOT + V(0.2, -0.97, 0.05), (0.36, 0.08, 0.14), "sensor", 0.02)


def lamp(p):
    """A ship's lantern as tall as a man could stand up in twice."""
    c = HOOK - V(0, 0, 0.4)
    p.lathe(c + V(0, 0, 0.05), c - V(0, 0, 0.2), [(0, 0.08, "steel"), (0.0, 0.2, "steel"), (0.25, 0.2, "steel")], "steel", 12)
    # A cowl with a chimney, the glass, and a tank under it.
    p.lathe(c - V(0, 0, 0.1), c - V(0, 0, 3.3), [(0, 0.3, "steel"), (0.12, 0.42, "steel"), (0.3, 0.36, "recess"), (0.4, 0.55, "accent"), (0.72, 1.12, "accent"), (0.82, 1.16, "accent"), (0.86, 0.86, "steel"), (0.9, 0.7, "sensor"), (1.5, 0.8, "sensor"), (2.1, 0.7, "sensor"), (2.14, 0.9, "steel"), (2.3, 1.02, "steel"), (2.6, 0.98, "accent"), (2.9, 0.7, "accent"), (3.05, 0.4, "steel"), (3.2, 0.12)], "accent", 26)
    for a in range(8):
        t = math.radians(a * 45)
        o = V(math.cos(t), math.sin(t), 0)
        p.beam(c + o * 0.98 - V(0, 0, 0.95), c + o * 0.98 - V(0, 0, 2.3), 0.1, 0.1, "steel", 0.02, up=o)
    for z in (1.35, 1.85):
        p.lathe(c - V(0, 0, z), c - V(0, 0, z + 0.09), [(0, 0.92, "steel"), (0, 1.03, "steel"), (0.09, 1.03, "steel"), (0.09, 0.92, "steel")], "steel", 24, closed=True)
    # Small jets round the tank, that hold it up once it is off its hook.
    for a in range(4):
        t = math.radians(45 + a * 90)
        o = V(math.cos(t), math.sin(t), 0)
        p.nozzle(c + o * 0.85 - V(0, 0, 2.75), (o.x * 0.35, o.y * 0.35, -1), 0.2, 0.42, 6)
    p.mark((c.x, c.y + 6, c.z - 2.45), (0, -1, 0), (0, 0, 1), 0.5, 0.24, "hot")


def locker(p):
    """On the other side, what the line is spliced from, and two more harpoons."""
    c = V(1.5, -2.0, 13.9)
    p.box(c + V(-0.25, 0.3, -0.3), (0.9, 0.7, 1.1), "frame", 0.1)
    # A coil of line on its peg.
    for k in range(4):
        r = 0.95 - 0.05 * (k % 2)
        ring = [c + V(0.1 + 0.62 * math.cos(math.radians(a)) * r, -0.35 - k * 0.17, 0.2 + math.sin(math.radians(a)) * r) for a in range(0, 361, 30)]
        p.pipe(ring, 0.13, "bone" if k % 2 else "accent", 8, steps=2)
    p.cyl(c + V(0.1, 0.1, 0.85), c + V(0.1, -1.2, 0.95), 0.12, "steel", 10)
    for k, lean in enumerate((7, 15)):
        with p.at(c + V(0.75 + 0.3 * k, 0.15 - 0.3 * k, -0.4), (-8, lean, 0)):
            p.lathe((0, 0, -1.4), (0, 0, 3.6 - 0.5 * k), [(0, 0.12, "steel"), (0.1, 0.22, "accent"), (0.7, 0.22, "accent"), (0.75, 0.13, "steel"), (3.6 - 0.5 * k, 0.13, "steel"), (3.7 - 0.5 * k, 0.24, "bone"), (4.0 - 0.5 * k, 0.26, "bone"), (5.0 - 0.5 * k, 0.02)], "steel", 12)
            for a in range(3):
                with p.at(rot=(0, 0, a * 120)):
                    p.beam((0.1, 0, 2.3 - 0.5 * k), (0.42, 0, 1.75 - 0.5 * k), 0.06, 0.14, "steel", 0.01)
    p.box(c + V(0.75, 0.05, -0.2), (0.95, 0.5, 0.3), "dark", 0.06)


# Engines ---------------------------------------------------------------------------------------
def engine(p):
    """Narrow, with a hood over the mouth like the cap that puts out a candle, so that little shows of its fire."""
    x, y, z = SIDE
    p.beam(SIDE + V(-1.1, 1.2, 0.1), SIDE + V(-0.2, 0.2, 0), 0.7, 0.8, "frame", 0.12)
    p.lathe((x, y, z + 1.7), (x, y, z - 3.5), [(0, 0.6, "steel"), (0.1, 0.8, "steel"), (0.4, 0.86, "bone"), (0.7, 0.8, "bone"), (0.75, 0.66, "recess"), (1.0, 0.68, "recess"), (1.05, 0.82, "steel"), (1.2, 0.84, "dark"), (3.2, 0.82, "dark"), (3.25, 0.7, "recess"),
            (3.6, 0.68, "steel"), (4.0, 0.78, "steel"), (4.1, 0.68, "burnt"), (5.0, 0.8, "burnt"), (5.2, 0.78, "burnt"), (4.6, 0.6, "burnt"), (4.3, 0.36, "heat"), (4.28, 0.02)], "dark", 26)
    ring = lambda k, h: [V(x, y, 0) + q for q in ngon(k, z + h, 9)]
    # Three hoods, one over the other, burnt at the hems.
    for h, r, mat in ((-0.2, 0.9, "armor"), (-1.35, 1.02, "armor"), (-2.45, 1.12, "burnt")):
        p.armor([ring(r * 1.12, h - 0.75), ring(r * 1.14, h - 0.6), ring(r * 0.86, h + 0.5)], mat, 1.7, 0.06, calm=1.0, extra=0.0)
    p.pipe([(x - 0.75, y + 0.4, z + 1.1), (x - 1.0, y + 0.2, z - 0.4), (x - 0.85, y + 0.3, z - 1.7)], 0.12, "recess", ribs=1)
    p.pipe([(x + 0.8, y - 0.3, z + 1.0), (x + 1.2, y - 0.4, z + 0.1), (x + 1.1, y - 0.3, z - 1.2)], 0.1, "steel", ribs=0)
    p.mark((x, y - 6, z - 0.1), (0, 1, 0), (0, 0, 1), 0.6, 0.4, "number")


def fan(p):
    x, y, z = SIDE
    p.lathe((x, y, z + 1.4), (x, y, z + 1.95), [(0, 0.2), (0.3, 0.22, "steel"), (0.55, 0.05)], "steel", 14)
    for i in range(7):
        with p.at((x, y, z + 1.55), (0, 0, i * 360 / 7)):
            p.box((0.36, 0, 0), (0.5, 0.2, 0.04), "steel", 0.015, rot=(32, 0, 0))


def flap_pivot(i):
    t = 2 * math.pi * (i + 0.5) / FLAPS
    return SIDE + V(0.7 * math.cos(t), 0.7 * math.sin(t), -3.15)


def flap(p, i):
    for lean in (-0.25, 0.25):
        t = 2 * math.pi * (i + 0.5 + lean) / FLAPS
        out = V(math.cos(t), math.sin(t), 0)
        at = SIDE + out * 0.72 + V(0, 0, -3.15)
        hull(p, at + out * 0.04 + V(0, 0, -1.1), at + V(0, 0, 0.12), [(0, 0.3, 0.04, 0.05, 0.02), (0.45, 0.62, 0.08, 0.08, 0.03), (1, 0.7, 0.1, 0.1, 0.03)], "burnt", up=out, size=1.6, h=0.03, calm=1.0, extra=0.0)
        p.beam(at + out * 0.12 + V(0, 0, 0.05), at + out * 0.1 + V(0, 0, -0.85), 0.11, 0.1, "steel", 0.03, up=out)


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "wader": [(skirt_front, (0.95, 1.2, 9.3), "pelvis"), (skirt_side, (2.05, 0, 9.3), "pelvis"), (skirt_rear, (0.95, -1.2, 9.3), "pelvis"),
              (thigh, mech.HIP, "pelvis"), (shin, mech.KNEE, "thigh"), (foot, mech.ANKLE, "shin"), (toe, mech.TOE, "foot")],
    "longshore": [(shoulder, mech.SHOULDER, "torso"), (upper_arm, mech.SHOULDER, "shoulder"), (forearm, mech.ELBOW, "upper_arm"), (hand, mech.WRIST, "forearm")],
    "snuffer": [(engine, SIDE, "torso"), (fan, SIDE, "engine")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part)
        part.finish()
        parts.append(part)

    one("wader/pelvis", (0, 0, 9.0), None, pelvis)
    one("keelson/torso", (0, 0, 9.9), "pelvis", torso)
    one("souwester/head", (0, 0.15, 14.65), "torso", head)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                if parent in own:
                    above = f"{item}/{parent}_{letter}"
                else:
                    above = "wader/pelvis" if parent == "pelvis" else "torso"
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        for i in range(FLAPS):
            parts.append(mirrored(lambda p, i=i: flap(p, i), f"snuffer/petal{i}_{letter}", flap_pivot(i), f"snuffer/engine_{letter}", side))
    parts.append(mirrored(locker, "falselight/rack_R", (1.5, -1.7, 13.6), "torso", 1))
    parts.append(mirrored(boom, "falselight/rack_L", FOOT, "torso", -1))
    parts.append(mirrored(lamp, "falselight/lamp_L", HOOK, "falselight/rack_L", -1))
    parts.append(mirrored(gun, "gaffer/gun_R", GRIP, "hand_R", 1))
    parts.append(mirrored(harpoon, "gaffer/harpoon_R", GRIP + V(0, SEAT, 1.15), "gaffer/gun_R", 1))
    parts.append(mirrored(boat_gun, "gaffer/gun_L", GRIP, "hand_L", -1))
    return parts
