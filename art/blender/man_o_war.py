"""Man-o'-War: a storm in a bell. It hangs in the air under a dome twelve metres wide, and has never set foot on anything.

A slim body hangs from the dome on a mast, with its arms held out, and its legs are blades that only trail along.
Round the rim, a dozen cables reach down almost to the ground. Whatever they come near, they strike.

The pieces are called by their items in crates/mech-sim/src/parts.rs: `medusa` is the hoop with the cables, for both
hands, and the head, torso, arms, legs, engines and shoulders are `ocelli`, `canopy`, `palps`, `pendant`, `siphon` and
`brood`. The joints
are where the standard mech has them, so any of these fits on any other mech: the dome is high enough for any
head, and the hoop goes round any shoulders.
"""

import math
import random

from mathutils import Vector

import mech
from ammonite import ALL, both, hull
from kit import Part, V, mirrored, rect_ring
from mech import ngon

# The middle of the rim of the dome, how many gores it is made of, and its outline: how far out, and how high.
RIM, GORES = V(0, -0.75, 15.7), 20
OUTLINE = [(6.35, 15.7), (6.5, 16.3), (6.15, 17.2), (5.25, 18.15), (3.8, 18.95), (2.1, 19.4), (0.95, 19.5)]
DEEP = 0.93  # next to its width
# The hoop that the cables hang from.
HOOP, WIDE = V(0, -0.75, 15.05), (6.0, 5.55)
# Where they hang, in degrees from its right side, and how long they are. None hangs in front of its eyes.
CABLES = [(20, 9.2), (54, 7.0), (126, 7.6), (160, 9.8), (192, 8.2), (221, 10.4), (252, 8.9), (288, 9.6), (319, 11.0), (348, 7.8)]
# The short ones bend only where they hang: each is one piece, so that the whole mech stays within sixty.
SHORT = (1, 2, 4, 9)
# The engine: where it hangs, and how large it is next to the standard one.
SIDE, FLAPS = V(2.45, -2.7, 12.9), 3


def outward(turn):
    return V(math.cos(turn), DEEP * math.sin(turn), 0)


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    p.armor([rect_ring(0.9, 0.9, 0.7, -0.8, 0.25, 7.0), rect_ring(1.9, 1.8, 1.05, -1.1, 0.4, 8.2), rect_ring(2.1, 2.0, 1.0, -1.1, 0.4, 9.2)], "dark", 1.1, 0.07)
    for i in range(3):
        z = 9.15 + i * 0.26
        p.lathe((0, 0, z), (0, 0, z + 0.24), [(0, 0.9), (0.05, 1.08), (0.19, 1.08), (0.24, 0.9)], "frame" if i % 2 else "steel", 26)

    def side(_):
        p.joint((0.75, 0, 8.7), (1.65, 0, 8.7), 0.72)
        p.pipe([(0.5, -1.0, 9.2), (1.15, -1.25, 8.8), (1.35, -0.7, 8.1)], 0.1, "recess", ribs=1)
        p.piston((0.55, 0.85, 9.1), (1.35, 0.72, 7.9), 0.11)
    both(p, side)


def keel(p):
    """It hangs between the legs and runs down to a point."""
    hull(p, (0, 0.35, 5.4), (0, 0.95, 9.4), [(0, 0.12, 0.08, 0.08, 0.03), (0.35, 0.75, 0.42, 0.4, 0.2), (0.7, 1.35, 0.6, 0.6, 0.32), (1, 1.05, 0.35, 0.5, 0.2)], "bone", size=1.7, mats={(1, 1): "accent", (1, 7): "accent", (2, 1): "accent", (2, 7): "accent"})
    p.box((0, 1.66, 8.35), (0.16, 0.12, 0.7), "sensor", 0.03)


def ribbon(p, top, bottom, wide, mat, edge, out):
    """A lappet: a long plate that narrows to a point, with a rib down its middle."""
    top, bottom = Vector(top), Vector(bottom)
    hull(p, bottom, top, [(0, 0.16, 0.05, 0.05, 0.02), (0.3, wide * 0.72, 0.13, 0.1, 0.05), (0.8, wide, 0.16, 0.1, 0.06), (1, wide * 0.9, 0.12, 0.1, 0.05)], mat, up=out, size=2.2, h=0.06, calm=1.0, extra=0.0)
    out = Vector(out).normalized()
    p.beam(bottom.lerp(top, 0.12) + out * 0.16, top + out * 0.2, 0.14, 0.12, edge, 0.04, up=out)


def skirt_front(p):
    p.box((0.95, 1.05, 9.35), (0.7, 0.3, 0.3), "steel", 0.05)
    ribbon(p, (1.0, 1.2, 9.4), (1.35, 1.95, 6.3), 1.15, "accent", "bone", (0.1, 1, 0.2))


def skirt_side(p):
    p.box((2.0, 0, 9.3), (0.4, 1.4, 0.32), "steel", 0.05)
    for y, low, mat in ((0.62, 6.5, "armor"), (-0.62, 5.8, "accent")):
        ribbon(p, (2.15, y, 9.4), (3.05, y * 1.5, low), 1.2, mat, "bone", (1, 0, 0.2))


def thigh(p):
    hip, knee = Vector(mech.HIP), Vector(mech.KNEE)
    p.joint((1.0, 0, 8.7), (2.35, 0, 8.7), 0.82)
    hull(p, knee, hip, [(0.05, 1.05, 0.7, 0.65, 0.28), (0.35, 1.6, 1.0, 0.95, 0.42), (0.72, 1.75, 1.1, 1.05, 0.46), (0.97, 1.15, 0.7, 0.75, 0.3)], "dark", size=1.4,
         mats={(1, i): "armor" for i in (0, 1, 7)} | {(2, i): "armor" for i in (0, 1, 7)}, vents=((1, 2), (1, 6)))
    # Fins down the outer side, for the heat.
    for i in range(5):
        z = 6.1 + i * 0.42
        p.box((2.68 - abs(i - 2) * 0.04, -0.15, z), (0.34, 1.05, 0.1), "bone" if i % 2 else "steel", 0.03, rot=(0, -20, 0))
    p.pipe([(1.1, -0.75, 8.2), (1.0, -1.15, 6.9), (1.3, -0.75, 5.5)], 0.13, "recess", ribs=1)


def shin(p):
    knee, ankle = Vector(mech.KNEE), Vector(mech.ANKLE)
    p.joint((1.15, 0.15, 5.0), (2.55, 0.15, 5.0), 0.66)
    hull(p, ankle, knee, [(-0.02, 0.75, 0.5, 0.5, 0.2), (0.35, 1.25, 0.75, 0.95, 0.35), (0.72, 1.55, 0.85, 1.25, 0.42), (0.94, 1.0, 0.6, 0.65, 0.26)], "dark", size=1.4)
    # A greave as long as the leg, drawn out to an edge in front.
    hull(p, (1.98, 0.62, 0.7), (1.86, 0.85, 5.35), [(0, 0.5, 0.35, 0.3, 0.16), (0.3, 1.15, 0.7, 0.4, 0.42), (0.75, 1.4, 0.72, 0.42, 0.5), (1, 0.6, 0.42, 0.3, 0.2)], "armor", size=1.9, mats={(0, i): "accent" for i in ALL} | {(2, 0): "bone"})
    p.beam((1.98, 1.1, 1.2), (1.86, 1.65, 4.9), 0.18, 0.2, "bone", 0.05, up=(0, 1, 0))
    p.nozzle((1.92, -1.05, 3.1), (0, -0.35, -1), 0.42, 0.95, 8)
    p.box((1.9, -0.9, 3.5), (0.85, 0.75, 0.7), "dark", 0.1)
    p.mark((6, 0.35, 3.7), (-1, 0, 0), (0, 0, 1), 0.7, 0.46, "number")


def foot(p):
    """No foot at all: a blade that points where the leg does."""
    p.joint((1.5, -0.12, 1.15), (2.46, -0.12, 1.15), 0.5)
    hull(p, (1.98, 0.35, -1.9), (1.98, -0.05, 1.35), [(0, 0.1, 0.06, 0.08, 0.02), (0.35, 0.46, 0.35, 0.5, 0.14), (0.75, 0.85, 0.55, 0.8, 0.26), (1, 0.55, 0.35, 0.5, 0.16)], "bone", size=1.6, calm=1.0, extra=0.0, mats={(0, i): "steel" for i in ALL})
    p.box((1.98, 0.42, 0.2), (0.12, 0.3, 0.9), "sensor", 0.03, rot=(-7, 0, 0))


def toe(p):
    p.joint((1.7, 1.32, 0.42), (2.26, 1.32, 0.42), 0.2)
    # A spur that stands off the blade.
    hull(p, (1.98, 1.25, -0.7), (1.98, 0.75, 0.7), [(0, 0.08, 0.05, 0.05, 0.02), (0.5, 0.3, 0.16, 0.2, 0.07), (1, 0.36, 0.2, 0.24, 0.08)], "accent", size=1.4, extra=0.0)


# Body ------------------------------------------------------------------------------------------
def torso(p):
    p.lathe((0, 0, 9.5), (0, 0, 10.6), [(0, 0.8, "steel"), (0.15, 0.95, "recess"), (0.35, 0.82, "frame"), (0.55, 0.98, "recess"), (0.75, 0.84, "frame"), (0.95, 1.0, "recess"), (1.1, 0.95)], "frame", 26)
    # Narrow at the waist, and a chest like a lantern: ribs over something that glows.
    p.armor([rect_ring(1.9, 1.8, 1.1, -1.1, 0.45, 10.4), rect_ring(3.0, 2.8, 1.65, -1.5, 0.75, 11.5), rect_ring(3.5, 3.3, 1.75, -1.6, 0.85, 12.6), rect_ring(2.9, 2.9, 1.35, -1.5, 0.75, 13.6), rect_ring(1.8, 1.9, 0.8, -1.1, 0.45, 14.1)],
            "dark", 1.3, 0.08, calm=0.8, extra=0.3, mats={(2, 0): "recess", (1, 0): "recess"}, vents=((2, 2), (2, 6)))
    p.lathe((0, 1.0, 12.35), (0, 2.02, 12.35), [(0, 0.95, "steel"), (0.5, 1.05, "steel"), (0.75, 0.98, "recess"), (0.8, 0.82, "sensor"), (1.0, 0.6, "sensor"), (1.1, 0.2)], "steel", 32)
    for k in range(6):
        t = math.radians(k * 60 + 30)
        way = V(math.cos(t), 0, math.sin(t))
        a = V(0, 2.0, 12.35) + way * 1.08
        p.beam(a - V(0, 0.35, 0), V(0, 2.22, 12.35) + way * 0.3, 0.16, 0.14, "bone", 0.04)
    p.lathe((0, 2.1, 12.35), (0, 2.34, 12.35), [(0, 0.34, "bone"), (0.12, 0.36, "bone"), (0.24, 0.16)], "bone", 14)
    # Breastplates left and right of it, like gills.
    def side(_):
        for i, mat in enumerate(("armor", "accent", "armor")):
            hull(p, (1.42 - i * 0.12, 1.35 - i * 0.16, 11.1 + i * 0.78), (1.72 - i * 0.16, 1.3 - i * 0.12, 12.1 + i * 0.75), [(0, 0.7, 0.32, 0.3, 0.12), (0.7, 0.98, 0.42, 0.3, 0.18), (1, 0.7, 0.24, 0.3, 0.1)], mat, up=(0.45, 1, 0), size=2.0, h=0.07, extra=0.0, calm=1.0)
        p.pipe([(1.1, -1.2, 13.4), (1.7, -1.4, 12.6), (1.4, -1.25, 11.2)], 0.14, "recess", ribs=1)
        p.pipe([(0.9, -1.35, 13.6), (1.3, -1.7, 12.4), (1.0, -1.4, 10.9)], 0.1, "steel", ribs=1)
        # Stays from the chest up to the rim, two on each side.
        for y, far in ((0.5, 40), (-1.3, -38)):
            end = RIM + outward(math.radians(far)) * 5.3 + V(0, 0, 0.35)
            a = V(1.3, y * 0.6, 13.75)
            p.beam(a, end, 0.2, 0.32, "steel", 0.06, up=(0, 0, 1))
            p.joint(a - V(0, 0.22, 0), a + V(0, 0.22, 0), 0.28)
            p.box(end, (0.5, 0.5, 0.35), "dark", 0.08)
    both(p, side)
    # The mast, behind the head, that all of it hangs from.
    p.beam((0, -1.25, 10.8), (0, -1.45, 14.6), 1.1, 0.8, "frame", 0.14)
    p.lathe((0, -1.5, 14.0), (0, -0.75, 18.9), [(0, 0.62, "steel"), (0.3, 0.7, "bone"), (0.7, 0.7, "bone"), (0.8, 0.46, "recess"), (2.2, 0.46, "steel"), (2.3, 0.58, "dark"), (2.7, 0.58, "dark"), (2.8, 0.44, "recess"), (4.6, 0.5, "steel")], "steel", 22)
    for k in range(4):
        p.lathe((0, -1.5 + 0.153 * k * 0.4 + 0.13, 14.95 + k * 0.32), (0, -1.5 + 0.153 * k * 0.4 + 0.17, 15.12 + k * 0.32), [(0, 0.5), (0.05, 0.56), (0.12, 0.56), (0.17, 0.5)], "recess", 20)
    p.lathe((0, 0.05, 13.8), (0, 0.12, 14.3), [(0, 1.0, "dark"), (0.2, 1.05, "steel"), (0.35, 0.9, "recess"), (0.5, 0.75)], "dark", 26)
    p.mark((-1.35, 6, 13.05), (0, -1, 0), (0, 0, 1), 0.7, 0.5, "number")
    p.mark((0, -6, 12.3), (0, 1, 0), (0, 0, 1), 1.0, 0.3, "stripes")


def bell(p):
    """The dome: gores between ribs, with a frill at the rim, lift fans under it and a sail on top. It closes a little and
    opens again, over and over, which is how it goes about."""
    def ring(k):
        r, z = OUTLINE[k]
        return [RIM.xy.to_3d() + outward(2 * math.pi * (i + 0.5) / GORES) * r + V(0, 0, z) for i in range(GORES)]
    painted = {}
    for j in range(len(OUTLINE) - 1):
        for i in range(GORES):
            painted[(j, i)] = "accent" if j == 0 else "dark" if j == 3 or i % 5 == 2 and j < 5 else "armor"
    p.armor([ring(k) for k in range(len(OUTLINE))], "armor", 1.7, 0.1, calm=0.75, extra=0.3, mats=painted, caps=("recess", "armor"))
    middle = V(0, RIM.y, 0)
    for i in range(GORES):
        t = 2 * math.pi * i / GORES
        out = outward(t)
        big = i % 5 == 0
        mat = "bone" if big else "steel"
        points = [middle + out * (r * (1.0 if k else 1.01) + 0.08) + V(0, 0, z + 0.05) for k, (r, z) in enumerate(OUTLINE[:-1])]
        for a, b in zip(points, points[1:]):
            p.beam(a, b, 0.42 if big else 0.26, 0.4 if big else 0.28, mat, 0.07, up=out)
        # The knuckle where a rib meets the rim, and a lappet between each two.
        p.lathe(points[0] - out * 0.35 + V(0, 0, -0.1), points[0] + out * 0.3 + V(0, 0, -0.1), [(0, 0.2, "steel"), (0.15, 0.34, "steel"), (0.45, 0.34, "steel"), (0.65, 0.12)], "steel", 12)
        t += math.pi / GORES
        out = outward(t)
        # It looks out between those in front.
        if i in (4, 5):
            continue
        low = 14.5 if i in (3, 6) else 13.0 if i % 2 else 13.7
        ribbon(p, middle + out * 6.42 + V(0, 0, 16.0), middle + out * 7.0 + V(0, 0, low), 1.55, "armor" if i % 2 else "accent", "bone" if i % 2 else "steel", out + V(0, 0, 0.15))
    # Under the rim: a band of light, a gutter round it, and four fans that hold it all up.
    for r0, r1, z, mat in ((5.95, 5.6, 15.62, "steel"), (5.5, 5.2, 15.58, "sensor"), (5.1, 4.7, 15.62, "steel")):
        def band(r, z):
            return [middle + outward(2 * math.pi * k / 40) * r + V(0, 0, z) for k in range(40)]
        rings = [band(r0, z + 0.12), band(r0, z - 0.08), band(r1, z - 0.08), band(r1, z + 0.12)]
        p.loft(rings, mat, caps=False)
    for turn in (45, 135, 225, 315):
        c = middle + outward(math.radians(turn)) * 3.2 + V(0, 0, 0)
        p.lathe(c + V(0, 0, 16.0), c + V(0, 0, 15.2), [(0, 1.0, "steel"), (0.1, 1.28, "dark"), (0.55, 1.34, "dark"), (0.6, 1.4, "bone"), (0.75, 1.4, "bone"), (0.8, 1.2, "burnt"), (0.5, 1.1, "recess"), (0.3, 0.9, "recess"), (0.3, 0.02)], "dark", 28)
        for k in range(7):
            with p.at(c + V(0, 0, 15.42), (0, 0, k * 360 / 7)):
                p.box((0.62, 0, 0), (0.95, 0.3, 0.05), "steel", 0.02, rot=(30, 0, 0))
        p.lathe(c + V(0, 0, 15.65), c + V(0, 0, 15.15), [(0, 0.3, "steel"), (0.3, 0.3, "steel"), (0.5, 0.08)], "steel", 12)
    # The sail: spines with plates between them, higher in the middle.
    p.lathe((0, RIM.y, 19.3), (0, RIM.y, 19.85), [(0, 1.25, "steel"), (0.15, 1.3, "bone"), (0.4, 1.1, "bone"), (0.55, 0.7)], "bone", 24)
    for i in range(7):
        y = RIM.y + 2.7 - i * 0.95
        high = 0.5 + 2.5 * math.sin(math.pi * (i + 0.9) / 7.6)
        foot_z = 19.55 - 0.105 * (y - RIM.y) ** 2 * (1.0 if abs(y - RIM.y) < 1.2 else 1.05)
        def slice_(z, y0, y1, w):
            return [V(w, y0, z), V(-w, y0, z), V(-w, y1, z), V(w, y1, z)]
        p.armor([slice_(foot_z - 0.35, y + 0.42, y - 0.42, 0.17), slice_(foot_z + high * 0.6, y + 0.22, y - 0.5, 0.13), slice_(foot_z + high, y - 0.15, y - 0.62, 0.07)], "accent" if i % 2 else "armor", 1.5, 0.05, calm=1.0, extra=0.0)
        p.beam((0, y + 0.46, foot_z - 0.3), (0, y - 0.12, foot_z + high * 1.08), 0.2, 0.16, "bone", 0.05)
    p.box((0, RIM.y - 0.9, 22.35), (0.18, 0.3, 0.18), "sensor", 0.04)
    p.mark((9.5, RIM.y - 0.9, 17.0), (-1, 0, -0.05), (0, 0, 1), 1.3, 0.95, "number")
    p.mark((5.5, 6.0, 21.0), (-0.62, -0.62, -0.52), (0, 0, 1), 1.5, 1.5, "fish")
    p.mark((0, 12, 17.0), (0, -1, -0.05), (0, 0, 1), 1.7, 0.43, "name")


def head(p):
    """A small face that looks out from under the dome: three eyes, and barbels at its chin."""
    p.lathe((0, 0.15, 13.95), (0, 0.2, 14.65), [(0, 0.62, "recess"), (0.3, 0.72, "frame"), (0.5, 0.62, "recess"), (0.7, 0.68)], "frame", 22)
    hull(p, (0, 0.1, 14.45), (0, 0.0, 16.2), [(0, 1.0, 0.8, 0.7, 0.3), (0.3, 1.45, 1.15, 0.95, 0.45), (0.7, 1.4, 0.95, 1.0, 0.45), (1, 0.8, 0.4, 0.7, 0.25)], "dark", size=1.1, h=0.06)
    # The mask: a long plate with a slit for a middle eye.
    hull(p, (0, 1.0, 14.2), (0, 0.7, 16.35), [(0, 0.3, 0.2, 0.3, 0.1), (0.35, 0.95, 0.42, 0.3, 0.3), (0.75, 1.15, 0.42, 0.3, 0.32), (1, 0.5, 0.14, 0.3, 0.14)], "bone", size=1.6, extra=0.0, calm=1.0)
    for x, z, r in ((0, 15.72, 0.2), (0.36, 15.28, 0.15), (-0.36, 15.28, 0.15)):
        p.lathe((x, 1.1, z), (x, 1.5 - abs(x) * 0.25, z), [(0, r * 1.7, "steel"), (0.28, r * 1.6, "steel"), (0.3, r * 1.2, "recess"), (0.34, r, "sensor"), (0.4, r * 0.3, "sensor")], "steel", 16)

    def side(_):
        hull(p, (0.72, 0.2, 14.7), (0.82, -0.3, 16.0), [(0, 0.5, 0.14, 0.12, 0.08), (0.5, 0.9, 0.2, 0.14, 0.12), (1, 0.4, 0.1, 0.1, 0.05)], "accent", up=(1, 0, 0), size=1.6, extra=0.0)
        for x, y, low in ((0.18, 1.15, 12.9), (0.46, 0.95, 13.3)):
            p.pipe([(x, y, 14.45), (x * 1.4, y + 0.35, 13.8), (x * 1.6, y + 0.1, low)], 0.05, "steel", 6, ribs=1)
            p.lathe((x * 1.6, y + 0.1, low + 0.06), (x * 1.6, y + 0.1, low - 0.14), [(0, 0.05), (0.08, 0.09, "sensor"), (0.2, 0.03)], "sensor", 8)
    both(p, side)


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    p.joint((1.5, -0.1, 13.0), (3.45, -0.1, 13.0), 0.72)
    # Two leaves that droop over the arm like a cape.
    hull(p, (2.2, -0.1, 13.85), (4.7, -0.1, 13.2), [(0, 1.4, 0.2, 0.4, 0.14), (0.5, 2.2, 0.42, 0.4, 0.2), (0.85, 2.1, 0.32, 0.4, 0.18), (1, 1.6, 0.16, 0.3, 0.1)], "armor", up=(0.2, 0, 1), size=1.9, mats={(2, i): "bone" for i in ALL})
    hull(p, (4.35, -0.1, 13.35), (5.05, -0.1, 11.7), [(0, 1.7, 0.2, 0.3, 0.1), (0.5, 1.9, 0.3, 0.24, 0.14), (1, 0.7, 0.12, 0.12, 0.06)], "accent", up=(1, 0, 0.3), size=1.9, extra=0.0, calm=1.0)
    p.box((4.0, -0.1, 12.95), (1.0, 1.1, 0.8), "frame", 0.12)
    p.mark((9, -0.1, 12.75), (-1, 0, 0), (0, 0, 1), 0.85, 0.62, "number")


def upper_arm(p):
    p.cyl((4.05, -0.1, 10.4), (4.05, -0.1, 12.9), 0.46, "frame", 18)
    hull(p, mech.ELBOW, (4.05, -0.1, 13.0), [(0.16, 0.95, 0.62, 0.6, 0.24), (0.45, 1.3, 0.85, 0.8, 0.36), (0.8, 1.05, 0.65, 0.65, 0.28)], "dark", size=1.3, mats={(1, i): "armor" for i in (0, 1, 7)})
    p.joint((3.4, -0.1, 9.75), (4.7, -0.1, 9.75), 0.56)
    p.piston((4.05, 0.66, 10.0), (4.05, 0.7, 12.1), 0.11)
    p.pipe([(4.6, -0.6, 12.4), (4.95, -0.8, 11.2), (4.6, -0.55, 10.0)], 0.1, "recess", ribs=1)


def forearm(p):
    wrist, elbow = Vector(mech.WRIST), Vector(mech.ELBOW)
    p.cyl((4.09, 0.02, 6.5), (4.06, -0.08, 9.5), 0.42, "frame", 16)
    # Slim at the elbow and wide at the wrist, like a sleeve.
    hull(p, wrist, elbow, [(-0.04, 1.75, 1.0, 1.0, 0.45), (0.12, 1.85, 1.05, 1.05, 0.48), (0.55, 1.3, 0.75, 0.8, 0.34), (0.95, 0.85, 0.55, 0.55, 0.22)], "armor", size=1.7, mats={(0, i): "bone" for i in ALL}, caps=("recess", "dark"))
    ribbon(p, (4.75, -0.75, 9.3), (5.0, -1.5, 5.4), 0.85, "accent", "bone", (0.8, -0.6, 0))
    p.lathe((4.1, 0.05, 6.68), (4.1, 0.05, 6.5), [(0, 0.8, "sensor"), (0.1, 0.8, "sensor"), (0.18, 0.62, "steel")], "sensor", 24)
    p.mark((9, 0.0, 7.6), (-1, 0, 0), (0, 0, 1), 1.0, 0.25, "code")


def hand(p):
    """Three long fingers and a thumb. It never holds a thing: it conducts."""
    w = Vector(mech.WRIST)
    p.lathe(w + V(0, 0, 0.25), w - V(0, 0, 0.75), [(0, 0.4, "steel"), (0.3, 0.46, "steel"), (0.4, 0.38, "recess"), (0.6, 0.5, "dark"), (0.95, 0.42)], "dark", 18)
    for x, y, long, bend in ((-0.32, 0.12, 1.7, 0.3), (0.0, 0.2, 1.95, 0.36), (0.32, 0.12, 1.7, 0.3), (0.0, -0.42, 1.25, -0.25)):
        a = w + V(x, y * 0.6, -0.65)
        b, c = a + V(x * 0.5, y * 1.6 + bend, -long * 0.5), a + V(x * 0.55, y * 0.9 + bend * 0.5, -long)
        p.beam(a, b, 0.26, 0.28, "bone", 0.05)
        p.beam(b, c, 0.2, 0.22, "bone", 0.05, taper=(0.5, 0.5))
        p.cyl(b - V(0.17, 0, 0), b + V(0.17, 0, 0), 0.15, "steel", 10)
        p.lathe(c + V(0, 0, 0.1), c - V(0, 0, 0.18), [(0, 0.08, "steel"), (0.1, 0.12, "sensor"), (0.28, 0.03)], "sensor", 8)


# Engines ---------------------------------------------------------------------------------------
def engine(p):
    """A bladder with a bell mouth: it swallows air at the top and spits it out below."""
    x, y, z = SIDE
    p.beam(SIDE + V(-1.6, 1.3, -0.3), SIDE + V(-0.2, 0.2, 0), 0.9, 0.9, "frame", 0.14)
    p.lathe((x, y, z + 2.0), (x, y, z - 3.1), [(0, 0.92, "steel"), (0.1, 1.08, "bone"), (0.5, 1.14, "bone"), (0.55, 1.0, "recess"), (0.8, 1.02, "recess"), (0.85, 1.2, "steel"), (1.0, 1.22, "steel"), (1.05, 1.1, "dark"), (3.5, 1.12, "dark"), (3.55, 0.98, "recess"),
            (3.9, 0.9, "steel"), (4.2, 0.95, "steel"), (4.3, 0.8, "burnt"), (4.9, 0.95, "burnt"), (5.1, 0.92, "burnt"), (4.6, 0.7, "burnt"), (4.3, 0.4, "heat"), (4.28, 0.02)], "dark", 30)
    # Eight plates round its belly.
    for i in range(8):
        t = 2 * math.pi * (i + 0.5) / 8
        out = V(math.cos(t), math.sin(t), 0)
        c = V(x, y, 0)
        hull(p, c + out * 0.98 + V(0, 0, z - 1.7), c + out * 0.98 + V(0, 0, z + 0.9), [(0, 0.5, 0.14, 0.2, 0.08), (0.3, 0.88, 0.34, 0.2, 0.14), (0.75, 0.92, 0.36, 0.2, 0.14), (1, 0.66, 0.16, 0.2, 0.08)], "armor" if i % 2 else "accent", up=out, size=1.8, h=0.07, extra=0.0, calm=1.0)
        q = c + out * 1.12
        p.pipe([q + V(0, 0, z + 1.3), q + out * 0.1 + V(0, 0, z + 0.95)], 0.07, "steel", 6)
    p.lathe((x, y, z + 1.98), (x, y, z + 1.8), [(0, 0.9, "recess"), (0.18, 0.86, "recess")], "recess", 24)
    p.mark((x, y - 6, z - 0.4), (0, 1, 0), (0, 0, 1), 0.7, 0.2, "hot")


def fan(p):
    x, y, z = SIDE
    p.lathe((x, y, z + 1.85), (x, y, z + 2.35), [(0, 0.26), (0.25, 0.28, "steel"), (0.5, 0.06)], "steel", 14)
    for i in range(9):
        with p.at((x, y, z + 2.0), (0, 0, i * 40)):
            p.box((0.52, 0, 0), (0.7, 0.24, 0.04), "steel", 0.015, rot=(32, 0, 0))


def flap_pivot(i):
    t = 2 * math.pi * (i + 0.5) / FLAPS
    return SIDE + V(0.88 * math.cos(t), 0.88 * math.sin(t), -3.0)


def flap(p, i):
    # Two leaves on one hinge.
    for lean in (-0.25, 0.25):
        leaf(p, 2 * math.pi * (i + 0.5 + lean) / FLAPS)


def leaf(p, t):
    out = V(math.cos(t), math.sin(t), 0)
    at = SIDE + out * 0.88 + V(0, 0, -3.0)
    hull(p, at + out * 0.05 + V(0, 0, -1.25), at + V(0, 0, 0.12), [(0, 0.42, 0.04, 0.05, 0.02), (0.45, 0.8, 0.08, 0.08, 0.03), (1, 0.86, 0.1, 0.1, 0.03)], "burnt", up=out, size=1.6, h=0.03, calm=1.0, extra=0.0)
    p.beam(at + out * 0.12 + V(0, 0, 0.05), at + out * 0.1 + V(0, 0, -1.0), 0.12, 0.1, "steel", 0.03, up=out)


# The cables ------------------------------------------------------------------------------------
def on_hoop(turn):
    t = math.radians(turn)
    return HOOP + V(WIDE[0] * math.cos(t), WIDE[1] * math.sin(t), 0)


def hoop(p):
    """What they hang from: a ring round the shoulders, held from behind, with a reel for each."""
    path = [on_hoop(k * 360 / 48) for k in range(48)]
    def tube(r):
        rings = []
        for k in range(49):
            c = path[k % 48]
            out = (c - HOOP).normalized()
            rings.append([c + out * r * math.cos(a) + V(0, 0, r * math.sin(a)) for a in (2 * math.pi * j / 8 for j in range(8))])
        return rings
    p.loft(tube(0.2), "steel", caps=False)
    for k in range(0, 48, 2):
        a, b = path[k], path[(k + 1) % 48]
        out = (a - HOOP).normalized()
        p.beam(a, b, 0.52, 0.5, "dark" if k % 4 else "bone", 0.08, up=out)

    def side(_):
        # Two arms from the back, and a stay to each shoulder.
        root = V(0.75, -1.9, 13.4)
        p.box(root, (0.9, 0.8, 1.3), "frame", 0.12)
        elbow = V(2.6, -4.6, 14.35)
        p.beam(root, elbow, 0.62, 0.5, "steel", 0.1)
        p.joint(elbow - V(0, 0, 0.35), elbow + V(0, 0, 0.35), 0.42)
        p.beam(elbow, on_hoop(-52), 0.5, 0.45, "steel", 0.1)
        p.piston(root + V(0.1, -0.2, 0.55), elbow + V(-0.2, 0.2, 0.45), 0.13)
        p.pipe([root + V(0.2, -0.3, -0.4), V(1.9, -3.6, 13.3), V(3.2, -5.0, 14.0), on_hoop(-60)], 0.12, "recess", ribs=1)
    both(p, side)
    for turn, _ in CABLES:
        at = on_hoop(turn)
        out = (at - HOOP).normalized()
        along = V(-out.y, out.x, 0)
        p.lathe(at - along * 0.42, at + along * 0.42, [(0, 0.3, "steel"), (0.04, 0.55, "steel"), (0.16, 0.55, "accent"), (0.18, 0.36, "recess"), (0.66, 0.36, "recess"), (0.68, 0.55, "accent"), (0.8, 0.55, "steel"), (0.84, 0.3)], "steel", 18)
        p.box(at - V(0, 0, 0.52), (0.5, 0.5, 0.3), "dark", 0.07)


def bends(i):
    """Where a cable hangs from, where it bends, and where it ends."""
    turn, long = CABLES[i]
    top = on_hoop(turn) - V(0, 0, 0.6)
    out = (top - HOOP).normalized()
    out.z = 0
    return top, top - V(0, 0, long * 0.5) + out * 0.1, top - V(0, 0, long) - out * 0.15


def cable(p, i):
    """The upper half: a hose as thick as an arm, with rings of light on it."""
    top, middle, _ = bends(i)
    way = middle - top
    p.lathe(top + V(0, 0, 0.15), top - V(0, 0, 0.35), [(0, 0.2, "steel"), (0.1, 0.32, "steel"), (0.4, 0.3, "bone"), (0.5, 0.22)], "steel", 14)
    p.pipe([top, top.lerp(middle, 0.5), middle], 0.19, "recess", 9, ribs=1, steps=9)
    for t in (0.3, 0.62):
        q = top + way * t
        p.lathe(q + V(0, 0, 0.17), q - V(0, 0, 0.17), [(0, 0.22, "steel"), (0.05, 0.3, "steel"), (0.12, 0.28, "sensor"), (0.22, 0.28, "sensor"), (0.29, 0.3, "steel"), (0.34, 0.22)], "steel", 12)
    p.joint(middle - V(0.24, 0, 0), middle + V(0.24, 0, 0), 0.28)


def tip(p, i):
    """The lower half, and the sting at its end."""
    _, middle, end = bends(i)
    p.pipe([middle, middle.lerp(end, 0.5), end], 0.15, "recess" if i % 2 else "steel", 8, ribs=1, steps=9)
    q = middle.lerp(end, 0.5)
    p.lathe(q + V(0, 0, 0.17), q - V(0, 0, 0.17), [(0, 0.18, "steel"), (0.05, 0.26, "steel"), (0.12, 0.24, "sensor"), (0.22, 0.24, "sensor"), (0.29, 0.26, "steel"), (0.34, 0.18)], "steel", 12)
    # A lamp in a cage, with barbs.
    p.lathe(end + V(0, 0, 0.35), end - V(0, 0, 1.15), [(0, 0.18, "steel"), (0.12, 0.36, "bone"), (0.45, 0.42, "bone"), (0.5, 0.32, "sensor"), (1.0, 0.27, "sensor"), (1.05, 0.36, "steel"), (1.15, 0.34, "steel"), (1.5, 0.04)], "bone", 14)
    for k in range(4):
        t = math.radians(k * 90 + 45)
        out = V(math.cos(t), math.sin(t), 0)
        p.beam(end + out * 0.4 - V(0, 0, 0.08), end + out * 0.36 - V(0, 0, 0.75), 0.1, 0.08, "steel", 0.02, up=out)
        p.beam(end + out * 0.34 - V(0, 0, 0.72), end + out * 0.72 - V(0, 0, 0.42), 0.09, 0.06, "bone", 0.02, taper=(0.4, 0.5))


def whip(p, i):
    """Both halves of a short one."""
    cable(p, i)
    tip(p, i)


# The brood -------------------------------------------------------------------------------------
# Where its three on this side wait: two below and one on top, under any dome.
RACK, NESTS = V(4.05, -0.3, 14.7), [V(3.62, -0.35, 15.1), V(4.72, -0.35, 15.1), V(4.17, -0.35, 16.02)]


def rack(p):
    """Three rings on a post, each with a small bell in it."""
    p.box((4.15, -0.3, 14.5), (1.7, 1.7, 0.3), "frame", 0.09)
    p.beam((4.17, -1.35, 14.5), (4.17, -1.5, 16.7), 0.55, 0.4, "armor", 0.07)
    p.beam((4.17, -1.62, 14.8), (4.17, -1.74, 16.4), 0.22, 0.1, "bone", 0.03)
    p.box((4.17, -1.28, 16.55), (0.2, 0.16, 0.14), "sensor", 0.03)
    for c in NESTS:
        # The socket that charges it, and the ring that holds it.
        p.lathe(c + V(0, -1.2, 0), c + V(0, -0.8, 0), [(0, 0.3, "steel"), (0.1, 0.4, "dark"), (0.28, 0.4, "steel"), (0.3, 0.3, "sensor"), (0.4, 0.24, "sensor")], "steel", 18)
        p.lathe(c + V(0, -0.42, 0), c + V(0, -0.08, 0), [(0, 0.5, "steel"), (0.04, 0.6, "steel"), (0.3, 0.6, "accent"), (0.34, 0.5, "steel"), (0.17, 0.46, "recess")], "steel", 24)
        p.beam(c + V(0, -1.05, 0), V(4.17, -1.46, c.z), 0.24, 0.2, "steel", 0.04)
        p.beam(c + V(0, -1.0, -0.34), c + V(0, -0.2, -0.56), 0.16, 0.12, "frame", 0.03)


def small(i):
    """One of the brood: a bell as large as a car that swims dome first, with one eye and four arms behind."""
    def build(p):
        c = NESTS[i]
        p.lathe(c + V(0, -0.5, 0), c + V(0, 1.0, 0), [(0, 0.34, "recess"), (0.0, 0.5, "bone"), (0.14, 0.53, "bone"), (0.18, 0.49, "accent"), (0.45, 0.48, "armor"), (0.8, 0.41, "armor"), (1.05, 0.29, "dark"), (1.2, 0.2, "steel"), (1.24, 0.15, "sensor"), (1.34, 0.05, "sensor")], "armor", 20)
        for k in range(8):
            t = math.radians(k * 45 + 22)
            o = V(math.cos(t), 0, math.sin(t))
            p.beam(c + o * 0.5 + V(0, -0.35, 0), c + o * 0.31 + V(0, 0.55, 0), 0.07, 0.08, "steel", 0.02, up=o)
        # What drives it, and what it stings with.
        p.lathe(c + V(0, -0.4, 0), c + V(0, -0.95, 0), [(0, 0.24, "steel"), (0.1, 0.28, "dark"), (0.4, 0.24, "burnt"), (0.55, 0.26, "burnt"), (0.54, 0.2, "burnt"), (0.3, 0.12, "heat"), (0.28, 0.01)], "steel", 16)
        for k in range(4):
            t = math.radians(k * 90 + 45)
            o = V(math.cos(t), 0, math.sin(t))
            a, b, e = c + o * 0.4 + V(0, -0.45, 0), c + o * 0.5 + V(0, -1.05, 0), c + o * 0.36 + V(0, -1.75, 0)
            p.pipe([a, b, e], 0.05, "recess", 6, ribs=1, steps=5)
            p.lathe(e + V(0, 0.12, 0), e - V(0, 0.2, 0), [(0, 0.06, "steel"), (0.08, 0.1, "sensor"), (0.22, 0.09, "sensor"), (0.32, 0.02, "steel")], "steel", 10)
    return build


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "palps": [(shoulder, mech.SHOULDER, "torso"), (upper_arm, (4.05, -0.1, 13.0), "shoulder"), (forearm, mech.ELBOW, "upper_arm"), (hand, mech.WRIST, "forearm")],
    "pendant": [(skirt_front, (1.0, 1.05, 9.4), "pelvis"), (skirt_side, (2.1, 0, 9.4), "pelvis"),
                (thigh, mech.HIP, "pelvis"), (shin, mech.KNEE, "thigh"), (foot, mech.ANKLE, "shin"), (toe, mech.TOE, "foot")],
    "siphon": [(engine, SIDE, "torso"), (fan, SIDE, "engine")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build, *more):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part, *more)
        part.finish()
        parts.append(part)

    one("pendant/pelvis", (0, 0, 9.0), None, pelvis)
    one("pendant/keel", (0, 0.5, 9.1), "pendant/pelvis", keel)
    one("canopy/torso", (0, 0, 9.9), "pelvis", torso)
    one("canopy/bell", RIM, "canopy/torso", bell)
    one("ocelli/head", (0, 0.15, 14.65), "torso", head)
    one("medusa/hoop", HOOP, "torso", hoop)
    for i in range(len(CABLES)):
        top, middle, _ = bends(i)
        if i in SHORT:
            one(f"medusa/whip{i}", top, "medusa/hoop", whip, i)
            continue
        one(f"medusa/cable{i}", top, "medusa/hoop", cable, i)
        one(f"medusa/sting{i}", middle, f"medusa/cable{i}", tip, i)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                if parent in own:
                    above = f"{item}/{parent}_{letter}"
                elif parent == "pelvis":
                    above = "pendant/pelvis"
                else:
                    above = "torso" if parent == "torso" else f"{parent}_{letter}"
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        parts.append(mirrored(rack, f"brood/rack_{letter}", RACK, f"shoulder_{letter}", side))
        for i in range(3):
            parts.append(mirrored(small(i), f"brood/drone{i}_{letter}", NESTS[i], f"brood/rack_{letter}", side))
        for i in range(FLAPS):
            parts.append(mirrored(lambda p, i=i: flap(p, i), f"siphon/petal{i}_{letter}", flap_pivot(i), f"siphon/engine_{letter}", side))
    return parts
