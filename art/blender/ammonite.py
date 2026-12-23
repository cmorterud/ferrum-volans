"""Ammonite: a mech that carries one colossal beam wound up in the coil on its back.

The shape is the fossil's: chambers in a spiral, each a little larger than the one before, and light
in the gaps between them. The spiral ends over the right shoulder as the cannon that lets it all go.
Everything else stands the way something must that carries such a thing: legs like the piers of a
bridge, a round hull of a body, and engines low on its sides where the coil leaves them room.

The pieces are called by their items in crates/mech-sim/src/parts.rs: `volute` is the coil and its
cannon, and the head, torso, arms, legs and engines are `anchorite`, `whorl`, `stevedore`, `pedestal` and
`bellows`. The joints are where the standard mech has them, so any of these fits on any other mech.
"""

import math

from mathutils import Vector

import mech
from kit import Part, V, basis, mirrored, rect_ring
from mech import ngon

ALL = range(8)
# Where the cannon turns, over the right shoulder, and the middle of the coil.
BREECH = V(3.2, -1.2, 18.6)
COIL = V(0, -4.0, 13.9)
# The coil: its radius at the mouth, how fast it closes in, and how many chambers a turn has.
MOUTH, CLOSING, TURNS, ROUND = 5.1, 0.36, 2.3, 14
# The pieces that light up one after another as it is wound.
LIGHTS = 8
# Where the hand holds the cannon, from its breech. crates/mech-art/src/mech.rs has the same.
GRIP = V(0.5, 4.6, -2.7)
# The engine: where it hangs, how large it is next to the standard one, and its leaves.
SIDE, SMALL, LEAVES = V(2.35, -2.9, 9.2), 0.92, 5


def hull(p, a, b, rings, mat="armor", up=(0, 1, 0), size=1.6, h=0.08, **more):
    """Armor round the line from a to b. Each ring: how far along, width, front, back, corner, and how
    far it stands off the line to the outer side."""
    a, b = Vector(a), Vector(b)
    long = (b - a).length
    with p.at(a, base=basis(b - a, up)):
        rings = [rect_ring(wide, wide, front, -back, corner, along * long, *off) for along, wide, front, back, corner, *off in rings]
        p.armor(rings, mat, size, h, **{"calm": 0.8, "extra": 0.25, **more})


def both(p, build):
    for s in (1, -1):
        with p.at(scale=(s, 1, 1)):
            build(s)


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    p.armor([rect_ring(1.7, 1.6, 0.95, -1.0, 0.3, 7.5), rect_ring(2.5, 2.4, 1.3, -1.3, 0.45, 8.3), rect_ring(2.7, 2.6, 1.3, -1.3, 0.45, 9.3)],
            "dark", 1.2, 0.07)
    # A keel in front and one behind, like the cutwaters of a pier.
    hull(p, (0, 1.0, 6.7), (0, 1.25, 9.4), [(0, 0.7, 0.25, 0.5, 0.12), (0.45, 1.5, 0.5, 0.6, 0.3), (1, 1.3, 0.35, 0.6, 0.25)],
         "armor", mats={(0, i): "accent" for i in ALL})
    hull(p, (0, -1.0, 7.1), (0, -1.2, 9.3), [(0, 0.8, 0.5, 0.25, 0.12), (0.5, 1.5, 0.6, 0.45, 0.3), (1, 1.4, 0.6, 0.3, 0.25)], "dark")
    p.box((0, 1.78, 8.2), (0.5, 0.1, 0.3), "dark", 0.03)
    p.box((0, 1.83, 8.2), (0.34, 0.06, 0.14), "sensor", 0.02)

    def side(_):
        p.joint((0.9, 0, 8.7), (1.75, 0, 8.7), 0.85)
        p.pipe([(0.8, -0.9, 9.4), (1.45, -1.2, 9.0), (1.6, -0.8, 8.2)], 0.12, "recess", ribs=1)
        p.piston((0.7, 0.95, 9.3), (1.5, 0.85, 7.9), 0.13)
    both(p, side)
    for i in range(3):
        z = 9.2 + i * 0.24
        p.lathe((0, 0, z), (0, 0, z + 0.22), [(0, 1.15), (0.05, 1.38), (0.17, 1.38), (0.22, 1.15)], "frame" if i % 2 else "steel", 28)


def skirt_front(p):
    p.box((1.05, 1.3, 9.35), (0.85, 0.35, 0.35), "steel", 0.06)
    p.armor([rect_ring(1.0, 0.9, 1.85, 1.5, 0.14, 7.0, 1.55), rect_ring(1.5, 1.4, 2.0, 1.45, 0.2, 7.9, 1.5), rect_ring(1.1, 1.05, 1.7, 1.3, 0.14, 9.4, 1.2)],
            "armor", 1.7, 0.09, calm=0.9, extra=0.15, mats={(0, i): "bone" for i in ALL})


def skirt_side(p):
    p.box((2.45, 0, 9.3), (0.4, 1.2, 0.36), "steel", 0.06)
    p.armor([rect_ring(0.4, 0.4, 1.0, -1.1, 0.12, 6.7, 3.25), rect_ring(0.75, 0.75, 1.5, -1.5, 0.22, 7.7, 3.1), rect_ring(0.6, 0.6, 1.15, -1.15, 0.18, 9.5, 2.55)],
            "armor", 1.8, 0.1, calm=0.9, extra=0.15, mats={(0, i): "accent" for i in ALL})
    p.mark((6, 0, 8.4), (-1, 0, 0), (0, 0, 1), 1.0, 0.24, "code")


def skirt_rear(p):
    p.box((1.05, -1.3, 9.3), (0.8, 0.35, 0.35), "steel", 0.06)
    p.armor([rect_ring(0.9, 1.0, -1.5, -1.85, 0.14, 7.2, 1.35), rect_ring(1.2, 1.3, -1.4, -1.95, 0.18, 8.1, 1.3), rect_ring(1.0, 1.0, -1.25, -1.6, 0.14, 9.3, 1.15)],
            "dark", 1.6, 0.08, calm=0.9, extra=0.15)


def thigh(p):
    hip, knee = Vector(mech.HIP), Vector(mech.KNEE)
    p.joint((1.0, 0, 8.7), (2.75, 0, 8.7), 0.98)
    hull(p, knee, hip, [(0.08, 1.7, 0.95, 0.95, 0.35, 0.1), (0.32, 2.2, 1.25, 1.2, 0.5, 0.18), (0.75, 2.1, 1.15, 1.2, 0.5, 0.2), (0.95, 1.5, 0.85, 0.9, 0.4, 0.1)],
         "dark", mats={(1, 0): "armor", (1, 1): "armor", (1, 7): "armor"})
    # Straps round it, like the hoops of a barrel.
    for t in (0.38, 0.62):
        at = knee.lerp(hip, t)
        p.armor([rect_ring(2.45, 2.45, at.y + 1.38, at.y - 1.34, 0.55, at.z - 0.16, at.x + 0.18), rect_ring(2.45, 2.45, at.y + 1.38, at.y - 1.34, 0.55, at.z + 0.16, at.x + 0.18)],
                "steel", 2.4, 0.05, calm=1.0, extra=0.0)
    for x in (1.35, 2.5):
        p.piston((x, -1.2, 5.3), (x, -1.15, 7.9), 0.16)


def shin(p):
    knee, ankle = Vector(mech.KNEE), Vector(mech.ANKLE)
    p.joint((0.95, 0.15, 5.0), (3.0, 0.15, 5.0), 0.92)
    # A pier: it widens downward, course by course.
    hull(p, ankle, knee, [(-0.12, 3.1, 1.85, 1.85, 0.8, 0.3), (0.1, 3.15, 1.8, 1.85, 0.8, 0.3), (0.16, 2.8, 1.6, 1.7, 0.72, 0.26)], "accent", size=1.9, caps=("recess", "dark"))
    hull(p, ankle, knee, [(0.17, 2.75, 1.55, 1.65, 0.7, 0.26), (0.42, 2.45, 1.35, 1.5, 0.62, 0.22), (0.47, 2.2, 1.2, 1.35, 0.55, 0.2)], "armor", size=1.8,
         vents=((0, 3), (0, 5)))
    hull(p, ankle, knee, [(0.48, 2.2, 1.2, 1.35, 0.55, 0.2), (0.74, 2.0, 1.05, 1.25, 0.5, 0.16), (0.9, 1.6, 0.85, 0.95, 0.4, 0.1)], "dark", size=1.5)
    # The breaker plate down the front, and the shield over the knee.
    hull(p, (2.2, 1.6, 1.7), (2.05, 1.25, 4.3), [(0, 1.3, 0.35, 0.4, 0.3), (0.4, 1.5, 0.45, 0.4, 0.35), (1, 1.1, 0.3, 0.4, 0.25)], "bone", size=2.2, extra=0.1)
    hull(p, (2.0, 1.15, 3.95), (1.95, 1.2, 6.15), [(0, 1.1, 0.4, 0.4, 0.25), (0.5, 1.9, 0.65, 0.45, 0.4), (1, 1.0, 0.3, 0.4, 0.25)], "armor", size=2.0, extra=0.15,
         mats={(1, i): "accent" for i in (0, 1, 7)})
    p.lathe((2.0, 1.6, 5.05), (2.0, 2.0, 5.05), [(0, 0.5, "steel"), (0.15, 0.5, "steel"), (0.3, 0.42, "dark"), (0.38, 0.1)], "steel", 20)
    # Jets in the calf.
    for x in (1.55, 2.75):
        p.nozzle((x, -1.85, 2.9), (0, -0.35, -1), 0.36, 0.8, 8)
        p.box((x, -1.7, 3.2), (0.7, 0.6, 0.6), "dark", 0.1)
    p.pipe([(3.1, -0.9, 4.6), (3.45, -1.1, 3.6), (3.4, -1.3, 2.6)], 0.12, "recess", ribs=1)
    p.mark((6, 0.1, 2.4), (-1, 0, 0), (0, 0, 1), 0.9, 0.6, "number")


def foot(p):
    p.joint((1.2, -0.12, 1.15), (2.9, -0.12, 1.15), 0.62)
    p.armor([ngon(1.75, 0.0, 12, cx=2.2, cy=-0.1), ngon(1.85, 0.14, 12, cx=2.2, cy=-0.1), ngon(1.85, 0.5, 12, cx=2.2, cy=-0.1), ngon(1.3, 0.95, 12, cx=2.2, cy=-0.1)],
            "dark", 1.4, 0.07, caps=("recess", "dark"))
    # Blocks of armor round the heel.
    for turn in (150, 180, 210, 235, 125):
        t = math.radians(turn + 90)
        p.box((2.2 + 1.86 * math.cos(t), -0.1 + 1.86 * math.sin(t), 0.38), (0.8, 0.7, 0.7), "armor", 0.14, taper=(0.8, 0.7), rot=(0, 0, turn))


def toe(p):
    p.joint((1.35, 1.32, 0.42), (2.95, 1.32, 0.42), 0.4)
    for x, turn in ((1.35, 14), (2.2, 0), (3.05, -14)):
        with p.at((x, 1.4, 0), (0, 0, turn)):
            p.armor([rect_ring(0.74, 0.74, 1.35, -0.1, 0.18, 0.02), rect_ring(0.74, 0.74, 1.25, -0.1, 0.18, 0.45), rect_ring(0.5, 0.6, 0.6, -0.1, 0.14, 0.85)],
                    "bone" if x == 2.2 else "armor", 1.4, 0.07, calm=1.0, extra=0.1)


# Body ------------------------------------------------------------------------------------------
def torso(p):
    p.lathe((0, 0, 9.5), (0, 0, 10.2), [(0, 1.3, "steel"), (0.15, 1.45, "recess"), (0.3, 1.35, "frame"), (0.45, 1.5, "recess"), (0.7, 1.4)], "frame", 28)
    # A boiler of a body: round, and made in courses.
    rings = [rect_ring(3.0, 2.8, 1.5, -1.4, 0.7, 9.9), rect_ring(4.3, 3.7, 2.2, -1.75, 1.05, 10.8), rect_ring(4.9, 4.2, 2.45, -1.85, 1.2, 11.9),
             rect_ring(4.6, 4.1, 2.1, -1.8, 1.15, 13.0), rect_ring(3.5, 3.3, 1.2, -1.6, 0.85, 13.9)]
    p.armor(rings, "armor", 1.8, 0.1, calm=0.85, extra=0.25, mats={(0, i): "dark" for i in ALL} | {(1, 0): "bone", (1, 1): "bone", (1, 7): "bone"},
            vents=((1, 2), (1, 6), (3, 0)))
    # Hoops where the courses meet.
    for (wide, back, front, rear, corner, z) in ((4.45, 3.85, 2.3, -1.85, 1.08, 10.8), (5.05, 4.35, 2.55, -1.95, 1.22, 11.9), (4.75, 4.25, 2.2, -1.9, 1.17, 13.0)):
        p.armor([rect_ring(wide, back, front, rear, corner, z - 0.11), rect_ring(wide, back, front, rear, corner, z + 0.11)], "steel", 2.6, 0.05, calm=1.0, extra=0.0)
    # The furnace door in the chest: a ring of light behind a wheel.
    y = 2.35
    p.lathe((0, y - 0.6, 11.4), (0, y + 0.55, 11.4), [(0, 1.15, "dark"), (0.75, 1.2, "accent"), (1.0, 1.12, "steel"), (1.1, 0.95, "steel"), (0.85, 0.82, "sensor"),
            (0.87, 0.5, "dark"), (1.05, 0.44, "steel"), (1.12, 0.1)], "dark", 32)
    for i in range(6):
        t = math.radians(i * 60 + 30)
        out = V(math.cos(t), 0, math.sin(t))
        p.beam(V(0, y + 0.42, 11.4) + out * 0.35, V(0, y + 0.42, 11.4) + out * 1.0, 0.16, 0.16, "steel", 0.03)
        p.bolt(V(0, y + 0.38, 11.4) + V(math.cos(t + 0.5), 0, math.sin(t + 0.5)) * 1.08, (0, 1, 0), 0.07)

    def side(_):
        # The yoke that carries the coil: from the breast over the shoulder to the back.
        p.beam((1.35, 1.25, 13.45), (1.5, -1.9, 14.35), 0.75, 0.6, "dark", 0.12)
        p.beam((1.5, -1.7, 14.4), (1.35, -2.0, 10.4), 0.7, 0.6, "frame", 0.1)
        hull(p, (1.42, 0.9, 13.85), (1.5, -1.5, 14.6), [(0, 0.95, 0.16, 0.2, 0.1), (1, 0.95, 0.16, 0.2, 0.1)], "bone", up=(0, 0, 1), size=1.6, extra=0.1)
        p.piston((2.1, 1.7, 10.6), (1.2, 1.15, 9.9), 0.16)
        # A bin of plate on each flank, where the arm can't rub.
        p.pipe([(1.9, 1.6, 12.9), (2.35, 1.5, 12.2), (2.2, 1.7, 11.2)], 0.12, "recess", ribs=1)
        for z in (10.6, 13.1):
            p.pipe([(1.0, -1.7, z), (1.9, -2.2, z - 0.2), (2.0, -1.9, z - 0.9)], 0.13, "accent")
    both(p, side)
    # The collar that the hood sits in.
    p.lathe((0, 0.1, 13.8), (0, 0.15, 14.35), [(0, 1.45, "dark"), (0.2, 1.5, "steel"), (0.35, 1.3, "recess"), (0.55, 1.0)], "dark", 28)
    p.mark((1.25, 6, 12.45), (0, -1, 0), (0, 0, 1), 0.9, 0.62, "number")
    p.mark((-1.3, 6, 12.4), (0, -1, 0), (0, 0, 1), 1.1, 0.26, "name")
    p.mark((0, 6, 10.35), (0, -1, 0), (0, 0, 1), 0.9, 0.24, "stripes")


def head(p):
    """A diver's hood with one slit, and small: it has little to look at but what it will burn."""
    p.lathe((0, 0.15, 13.9), (0, 0.2, 14.7), [(0, 0.85, "recess"), (0.3, 0.95, "frame"), (0.5, 0.85)], "frame", 24)
    low, high = (0, 0.35, 14.2), (0, 0.1, 16.15)
    hull(p, low, high, [(0, 1.3, 0.75, 0.8, 0.3), (0.3, 1.65, 0.98, 0.95, 0.38), (0.36, 1.6, 0.92, 0.95, 0.38)], "bone", size=1.3, h=0.06)
    p.armor([rect_ring(1.45, 1.55, 1.05, -0.65, 0.34, 14.88), rect_ring(1.45, 1.55, 1.03, -0.65, 0.34, 15.22)], "recess", 1.6, 0.02, extra=0.0)
    hull(p, low, high, [(0.52, 1.8, 1.25, 0.95, 0.4), (0.66, 1.75, 1.15, 0.95, 0.42), (0.9, 1.3, 0.75, 0.85, 0.36), (1.0, 0.8, 0.4, 0.6, 0.22)], "armor", size=1.3, h=0.06,
         mats={(0, i): "accent" for i in ALL})
    p.box((0, 1.05, 15.05), (1.15, 0.14, 0.17), "sensor", 0.03)
    for x in (-0.3, 0.3):
        p.box((x, 1.12, 15.05), (0.07, 0.12, 0.34), "dark", 0.02)
    # A ridge over the crown, and valves at the cheeks.
    hull(p, (0, 0.95, 15.75), (0, -0.75, 16.0), [(0, 0.24, 0.14, 0.2, 0.06), (0.5, 0.32, 0.34, 0.2, 0.08), (1, 0.24, 0.16, 0.2, 0.06)], "bone", up=(0, 0, 1), size=1.4)

    def side(_):
        p.lathe((0.7, 0.2, 14.75), (1.08, 0.2, 14.75), [(0, 0.38), (0.15, 0.42, "dark"), (0.28, 0.36, "steel"), (0.36, 0.12)], "steel", 18)
        p.pipe([(0.95, 0.15, 14.6), (1.1, -0.3, 14.35), (0.9, -0.8, 14.1)], 0.09, "recess", ribs=1)
    both(p, side)


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    p.joint((2.3, -0.1, 13.0), (3.6, -0.1, 13.0), 1.0)
    # A bollard: courses that close in toward the top.
    hull(p, (4.1, -0.1, 11.6), (4.05, -0.1, 14.7), [(0, 2.2, 1.45, 1.45, 0.65), (0.24, 2.7, 1.75, 1.75, 0.8), (0.3, 2.55, 1.65, 1.65, 0.75)], "accent", size=1.8)
    hull(p, (4.1, -0.1, 11.6), (4.05, -0.1, 14.7), [(0.31, 2.55, 1.65, 1.65, 0.75), (0.68, 2.35, 1.5, 1.5, 0.7), (0.74, 2.15, 1.35, 1.35, 0.62)], "armor", size=2.0,
         vents=((0, 4),))
    hull(p, (4.1, -0.1, 11.6), (4.05, -0.1, 14.7), [(0.75, 2.15, 1.35, 1.35, 0.62), (0.94, 1.7, 1.0, 1.0, 0.48), (1.0, 1.2, 0.7, 0.7, 0.35)], "bone", size=1.7)
    p.mark((8, 0, 13.05), (-1, 0, 0), (0, 0, 1), 1.5, 1.0, "number")
    p.mark((4.1, 5, 13.0), (0, -1, 0), (0, 0, 1), 1.1, 0.26, "stripes")


def upper_arm(p):
    p.cyl((4.05, -0.1, 11.0), (4.05, -0.1, 13.0), 0.62, "frame", 20)
    hull(p, mech.ELBOW, (4.05, -0.1, 13.0), [(0.12, 1.2, 0.75, 0.75, 0.3), (0.3, 1.6, 0.95, 0.95, 0.42), (0.6, 1.35, 0.8, 0.8, 0.35)], "dark", size=1.4)
    p.joint((3.2, -0.1, 9.75), (4.9, -0.1, 9.75), 0.78)
    p.piston((4.05, 0.85, 10.1), (4.05, 0.8, 11.7), 0.15)


def forearm(p):
    wrist, elbow = Vector(mech.WRIST), Vector(mech.ELBOW)
    p.cyl((4.08, 0.0, 6.6), (4.07, -0.05, 9.4), 0.55, "frame", 18)
    # Longshoreman's gauntlets, heaviest just above the wrist.
    hull(p, wrist, elbow, [(0.08, 1.7, 1.05, 1.0, 0.42), (0.16, 2.25, 1.35, 1.3, 0.6), (0.24, 2.15, 1.3, 1.25, 0.58)], "accent", size=1.8)
    hull(p, wrist, elbow, [(0.25, 2.15, 1.3, 1.25, 0.58), (0.66, 2.0, 1.15, 1.2, 0.52), (0.95, 1.35, 0.8, 0.8, 0.36)], "armor", size=1.8, vents=((0, 4),))
    hull(p, (4.95, 0.05, 7.4), (4.95, -0.05, 10.3), [(0, 0.5, 0.7, 0.7, 0.18), (0.45, 0.7, 1.0, 1.0, 0.25), (1, 0.4, 0.5, 0.5, 0.14)], "bone", size=2.2, extra=0.15)
    for y in (-0.55, 0.6):
        p.piston((4.05, y * 1.2, 7.0), (4.05, y, 9.2), 0.13)
    p.mark((8, 0.0, 8.6), (-1, 0, 0), (0, 0, 1), 1.2, 0.29, "code")


def hand(p):
    w = Vector(mech.WRIST)
    with p.at(w, scale=(1.32, 1.32, 1.18)):
        with p.at(-w):
            mech.hand(p)


# Engines ---------------------------------------------------------------------------------------
def standard(p):
    """The place in which the standard engine is at home, on this one's."""
    return p.at(SIDE, scale=(SMALL,) * 3)


def engine(p):
    """A bellows: a short fat drum in folds, between two hoops, with a wide mouth."""
    p.beam(SIDE + V(-0.9, 0.9, 0.4), SIDE + V(0, 0, 0.3), 1.1, 1.0, "frame", 0.14)
    with standard(p):
        p.lathe((0, 0, 3.1), (0, 0, -4.8), [(0, 1.05, "steel"), (0.1, 1.3, "bone"), (0.5, 1.55, "accent"), (1.0, 1.6, "steel"), (1.1, 1.3, "recess"),
                (4.9, 1.3, "recess"), (5.0, 1.6, "accent"), (5.7, 1.6, "steel"), (5.85, 1.35, "recess"), (6.4, 1.2, "steel"), (6.7, 1.28, "steel"), (6.8, 1.1, "burnt"),
                (7.9, 1.1, "burnt"), (7.85, 0.98, "burnt"), (7.0, 0.75, "burnt"), (6.8, 0.5, "heat")], "frame", 32)
        # Folds, which are what it is called after.
        for i in range(6):
            z = 1.85 - i * 0.62
            p.lathe((0, 0, z), (0, 0, z - 0.56), [(0, 1.32), (0.2, 1.66), (0.36, 1.66), (0.56, 1.32)], "dark" if i % 2 else "armor", 28)
        # The mouth that breathes in: bars over a dark throat.
        p.lathe((0, 0, 2.6), (0, 0, 3.35), [(0, 0.98, "recess"), (0.3, 0.98, "recess"), (0.31, 0.4, "steel"), (0.6, 0.3, "steel"), (0.75, 0.05)], "steel", 24)
        for i in range(8):
            t = math.radians(i * 45)
            p.beam((0.35 * math.cos(t), 0.35 * math.sin(t), 3.05), (1.2 * math.cos(t), 1.2 * math.sin(t), 3.05), 0.1, 0.2, "dark", 0.02, up=(0, 0, 1))
        # Straps from hoop to hoop, one with the number on it.
        for turn in (-35, 25, 200, 270):
            with p.at(rot=(0, 0, turn)):
                p.armor([rect_ring(0.12, 0.12, 0.42, -0.42, 0.05, -2.4, 1.72), rect_ring(0.14, 0.14, 0.5, -0.5, 0.05, 2.0, 1.72)], "bone" if turn == 25 else "armor", 2.4, 0.05,
                        calm=1.0, extra=0.1)
                p.piston((1.62, 0, -2.6), (1.4, 0, -4.1), 0.09)
        p.lathe((0, 0, -3.9), (0, 0, -5.3), [(0, 0.5, "heat"), (0.25, 0.45, "burnt"), (0.8, 0.34, "burnt"), (1.4, 0.05)], "burnt", 20)
        p.mark((5, 0, -2.1), (-1, 0, 0), (0, 0, 1), 0.7, 0.36, "hot")


def fan(p):
    with standard(p):
        p.lathe((0, 0, 2.3), (0, 0, 2.9), [(0, 0.4), (0.3, 0.42, "steel"), (0.6, 0.1)], "steel", 16)
        for i in range(12):
            with p.at(rot=(0, 0, i * 30)):
                p.box((0.68, 0, 2.6), (0.62, 0.3, 0.06), "steel", 0.02, rot=(28, 0, 0))


def leaf_pivot(i):
    turn = 2 * math.pi * (i + 0.5) / LEAVES
    return SIDE + V(math.cos(turn), math.sin(turn), 0) * 1.12 * SMALL + V(0, 0, -4.55) * SMALL, turn


def leaf(p, i):
    """One of the few broad leaves of the exhaust."""
    _, turn = leaf_pivot(i)
    half = math.pi / LEAVES
    with standard(p), p.at(rot=(0, 0, math.degrees(turn))):
        def rim(r, share, z):
            return V(r * math.cos(half * share), r * math.sin(half * share), z)
        # It is bent round the bell in three.
        for a, b in ((-0.95, -0.34), (-0.32, 0.32), (0.34, 0.95)):
            for z0, z1, r0, r1, mat, thick in ((-4.62, -5.45, 1.14, 1.3, "steel", 0.1), (-5.5, -6.3, 1.3, 1.18, "burnt", 0.08)):
                poly = [rim(r0, a, z0), rim(r0, b, z0), rim(r1, b * 0.97, z1), rim(r1, a * 0.97, z1)]
                n = (poly[1] - poly[0]).cross(poly[2] - poly[0]).normalized()
                if n.x < 0:
                    poly.reverse()
                    n = -n
                p.plate(poly, mat, thick, 0, 0.025)
                p.plate([q - n * 0.03 for q in reversed(poly)], "burnt", 0.02, 0.01, 0.01, sink=0.04)
        p.beam((1.22, 0, -4.7), (1.42, 0, -5.5), 0.3, 0.12, "dark", 0.03)


# The coil and its cannon -----------------------------------------------------------------------
def along_coil(t):
    """The middle of the tube t turns in from the mouth, the way out from the coil's middle there, and
    half its width."""
    r = MOUTH * math.exp(-CLOSING * t)
    a = math.radians(38) - 2 * math.pi * t
    out = V(math.cos(a), 0, math.sin(a))
    return COIL + out * r, out, r * 0.27


CHAMBERS = int(TURNS * ROUND)


def tube(at, out, w, k=0.42):
    return [at + out * (w * a) + V(0, w * b * 1.25, 0) for a, b in ((1, k), (1, -k), (k, -1), (-k, -1), (-1, -k), (-1, k), (-k, 1), (k, 1))]


def coil(p):
    for i in range(CHAMBERS):
        paint = "accent" if i % 4 == 0 else "bone" if i % 4 == 2 else "armor"
        ends = [along_coil((i + share) / ROUND) for share in (0.0, 0.08, 0.76, 0.84)]
        rings = [tube(at, out, w * k) for (at, out, w), k in zip(ends, (0.86, 1.0, 1.04, 0.88))]
        p.armor(rings, paint, 1.8, 0.07, calm=0.95, extra=0.18 if i < 18 else 0.0)
        # A rib down its back.
        (a, out, w), (b, out2, w2) = ends[1], ends[2]
        p.beam(a + out * w * 1.05, b + out2 * w2 * 1.09, w * 0.5, 0.16, "steel" if i % 2 else "dark", 0.03, up=out)
        # The neck to the next one, which the light sits round.
        (a, _, w), (b, _, _) = along_coil((i + 0.8) / ROUND), along_coil((i + 1.04) / ROUND)
        p.cyl(a, b, w * 0.62, "recess", 14)
    # The hub, and the spokes that hang it all from the back.
    p.lathe(COIL + V(0, -0.95, 0), COIL + V(0, 1.9, 0), [(0, 0.5, "steel"), (0.1, 0.95, "steel"), (0.3, 1.1, "dark"), (0.62, 1.1, "recess"), (0.64, 0.9, "recess"),
            (0.9, 0.9, "recess"), (0.92, 1.1, "dark"), (2.6, 1.25, "steel"), (2.85, 1.0)], "dark", 28)
    for i in range(6):
        t = math.radians(i * 60 + 10)
        way = V(math.cos(t), 0, math.sin(t))
        p.beam(COIL + V(0, 1.1, 0), COIL + V(0, 1.1, 0) + way * 3.9, 0.42, 0.34, "frame", 0.06, up=(0, 1, 0))
        p.piston(COIL + V(0, 1.4, 0) + way * 1.0, COIL + V(0, 0.95, 0) + way * 3.4, 0.11)
    for s in (1, -1):
        p.beam(COIL + V(s * 0.9, 1.5, 0.3), V(s * 1.5, -1.75, 14.1), 0.8, 0.8, "frame", 0.12)
        p.beam(COIL + V(s * 0.9, 1.5, -1.2), V(s * 1.4, -1.8, 11.3), 0.7, 0.7, "frame", 0.12)
    # From the mouth up and round to the breech.
    mouth, out, _ = along_coil(0)
    way = V(-out.z, 0, out.x)
    turns = [mouth, mouth + way * 1.35 + V(0.0, 0.25, 0), BREECH + V(0.05, -1.75, 0.45), BREECH + V(0, -0.45, 0.05)]
    for i, paint in enumerate(("bone", "armor", "accent")):
        a, b = turns[i], turns[i + 1]
        hull(p, a, b, [(0.04, 2.2, 1.3, 1.3, 0.75), (0.14, 2.6, 1.5, 1.5, 0.88), (0.78, 2.6, 1.5, 1.5, 0.88), (0.88, 2.2, 1.3, 1.3, 0.75)], paint,
             up=(1, 0, 0) if i else (0, 1, 0), size=2.2, calm=0.95, extra=0.12)
        p.cyl(a.lerp(b, 0.8), b.lerp(a, -0.1), 0.92, "recess", 18)
    # What bears the cannon: a fork from the yoke, and the ball that it turns in.
    p.beam((1.9, -1.4, 14.2), BREECH + V(-0.2, -0.1, -1.5), 0.95, 1.1, "frame", 0.14)
    p.piston((1.7, 0.2, 14.0), BREECH + V(-0.3, 0.5, -1.45), 0.2)
    p.lathe(BREECH + V(0, 0, -1.9), BREECH + V(0, 0, -1.2), [(0, 0.8, "steel"), (0.2, 1.05, "steel"), (0.4, 0.95, "recess"), (0.7, 0.7)], "steel", 24)
    p.mark(COIL + V(0.1, -5, 0), (0, 1, 0), (0, 0, 1), 1.1, 0.72, "danger")


def light(p, k):
    """The gaps between a few of the chambers, from the innermost out."""
    for i in range(CHAMBERS):
        if (CHAMBERS - 1 - i) * LIGHTS // CHAMBERS != k:
            continue
        (a, out, w), (b, _, _) = along_coil((i + 0.865) / ROUND), along_coil((i + 0.975) / ROUND)
        p.cyl(a, b, w * 0.93, "heat", 16)
    if k == 0:
        p.lathe(COIL + V(0, -0.33, 0), COIL + V(0, -0.03, 0), [(0, 1.0), (0.05, 1.04), (0.25, 1.04), (0.3, 1.0)], "heat", 28)
        for i in range(6):
            t = math.radians(i * 60 + 40)
            p.cyl(COIL + V(0.68 * math.cos(t), -1.0, 0.68 * math.sin(t)), COIL + V(0.68 * math.cos(t), -0.8, 0.68 * math.sin(t)), 0.14, "heat", 10)


def cannon(p):
    """It points along +y from its breech, a horn that widens to a muzzle with four jaws."""
    p.lathe((0, -1.0, 0), (0, 0.8, 0), [(0, 0.55, "steel"), (0.12, 1.0, "steel"), (0.5, 1.28, "dark"), (1.1, 1.3, "steel"), (1.3, 1.1, "recess"), (1.8, 1.1)], "dark", 28)
    hull(p, (0, 0.3, 0), (0, 4.4, 0), [(0, 2.2, 1.25, 1.25, 0.7), (0.1, 2.9, 1.6, 1.6, 0.9), (0.36, 3.0, 1.65, 1.65, 0.92), (0.4, 2.7, 1.5, 1.5, 0.85)], "accent", up=(0, 0, 1), size=2.0)
    hull(p, (0, 0.3, 0), (0, 4.4, 0), [(0.41, 2.75, 1.5, 1.5, 0.85), (0.47, 3.1, 1.7, 1.7, 0.95), (0.86, 3.0, 1.65, 1.65, 0.92), (1, 2.3, 1.3, 1.3, 0.7)], "armor", up=(0, 0, 1), size=2.2,
         vents=((1, 2), (1, 6)), mats={(1, 0): "bone", (1, 1): "bone", (1, 7): "bone"})
    # Rings that squeeze the beam, lit between.
    p.lathe((0, 4.2, 0), (0, 9.7, 0), [(0, 1.0, "steel"), (0.15, 1.25, "steel"), (0.35, 1.25, "recess"), (0.4, 0.92, "heat"), (0.75, 0.92, "recess"), (0.8, 1.3, "dark"),
            (1.2, 1.3, "recess"), (1.25, 0.92, "heat"), (1.6, 0.92, "recess"), (1.65, 1.3, "dark"), (2.05, 1.25, "steel"), (2.4, 1.0, "steel"), (4.5, 0.92, "dark"),
            (4.6, 1.08, "bone"), (5.2, 1.1, "steel"), (5.45, 1.04, "recess"), (5.4, 0.8, "recess"), (3.6, 0.62, "heat"), (3.5, 0.05, "heat")], "steel", 32)
    for i in range(12):
        t = math.radians(i * 30 + 15)
        out = V(math.cos(t), 0, math.sin(t))
        p.beam(out * 1.16 + V(0, 4.5, 0), out * 1.16 + V(0, 6.1, 0), 0.16, 0.16, "frame", 0.03, up=out)
    # The grip, on an arm of its own. The right hand steadies it there.
    top = V(0.35, 3.6, -1.4)
    p.beam(top, GRIP + V(-0.05, -0.2, 0.75), 0.62, 0.7, "frame", 0.1)
    p.beam(GRIP + V(-0.05, -0.35, 0.8), GRIP + V(0, 0.3, 0.65), 0.6, 0.3, "steel", 0.06)
    p.cyl(GRIP + V(0, 0, -0.8), GRIP + V(0, 0, 0.7), 0.19, "dark", 14)
    p.cyl(GRIP + V(0, 0, -0.95), GRIP + V(0, 0, -0.78), 0.32, "steel", 14)
    p.piston((0.2, 1.4, -1.5), GRIP + V(-0.1, -0.25, 1.0), 0.13)
    # A sight on the inner side, where the head can use it.
    p.box((-1.75, 2.9, 0.2), (0.5, 1.9, 0.6), "dark", 0.1)
    p.cyl((-1.75, 3.8, 0.2), (-1.75, 4.05, 0.2), 0.24, "sensor", 16)
    p.beam((-1.2, 2.6, 0.2), (-1.75, 2.6, 0.2), 0.4, 0.4, "frame", 0.06)
    for s in (1, -1):
        p.pipe([(s * 0.9, 0.6, -1.35), (s * 1.25, 2.4, -1.75), (s * 1.0, 4.4, -1.3), (s * 0.8, 5.0, -0.95)], 0.15, "recess", ribs=1)
    p.mark((5, 2.95, 0.0), (-1, 0, 0), (0, 0, 1), 1.6, 0.4, "name")
    p.mark((-5, 1.1, 0.0), (1, 0, 0), (0, 0, 1), 1.2, 0.3, "code")
    p.mark((0, 1.2, 6), (0, 0, -1), (0, 1, 0), 0.9, 0.6, "danger")


# How far along the cannon its jaws hinge, and how far out.
HINGE = (5.9, 1.25)


def jaw(p, k):
    """A quarter of the horn round the muzzle, with a burning seam inside. They lie at 45 degrees."""
    with p.at(rot=(0, 90 * k + 45, 0)):
        def ring(y, wide, low, high, inner):
            return [V(-inner / 2, y, low), V(inner / 2, y, low), V(wide / 2, y, (low + high) / 2), V(wide * 0.36, y, high), V(-wide * 0.36, y, high), V(-wide / 2, y, (low + high) / 2)]
        rings = [ring(6.0, 1.5, 1.14, 1.55, 1.2), ring(7.4, 1.95, 1.25, 1.95, 1.5), ring(8.2, 1.95, 1.25, 1.98, 1.5)]
        p.armor(rings, "armor", 2.0, 0.08, calm=1.0, extra=0.15)
        p.armor([ring(8.25, 1.9, 1.25, 1.9, 1.5), ring(8.7, 1.8, 1.22, 1.82, 1.4)], "accent", 2.0, 0.08, calm=1.0, extra=0.0)
        p.armor([ring(8.75, 1.78, 1.2, 1.8, 1.4), ring(10.2, 1.5, 1.12, 1.6, 1.15), ring(11.6, 0.8, 1.02, 1.3, 0.6)], "bone", 2.2, 0.08, calm=1.0, extra=0.1)
        p.beam((0, 6.4, 1.14), (0, 11.2, 1.0), 0.3, 0.1, "heat", 0.02)
        p.joint((-0.7, *HINGE), (0.7, *HINGE), 0.3)
        p.piston((0, 5.0, 1.32), (0, 7.2, 2.0), 0.13)


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "stevedore": [(shoulder, mech.SHOULDER, "torso"), (upper_arm, (4.05, -0.1, 13.0), "shoulder"), (forearm, mech.ELBOW, "upper_arm"), (hand, mech.WRIST, "forearm")],
    "pedestal": [(skirt_front, (1.0, 1.3, 9.4), "pelvis"), (skirt_side, (2.45, 0, 9.4), "pelvis"), (skirt_rear, (1.0, -1.3, 9.35), "pelvis"),
                 (thigh, mech.HIP, "pelvis"), (shin, mech.KNEE, "thigh"), (foot, mech.ANKLE, "shin"), (toe, mech.TOE, "foot")],
    "bellows": [(engine, SIDE, "torso"), (fan, SIDE, "engine")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build, *more):
        part = Part(name, pivot, parent)
        build(part, *more)
        part.finish()
        parts.append(part)

    one("pedestal/pelvis", (0, 0, 9.0), None, pelvis)
    one("whorl/torso", (0, 0, 9.9), "pelvis", torso)
    one("anchorite/head", (0, 0.15, 14.65), "torso", head)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                above = parent if parent == "torso" else f"{item}/{parent}_{letter}" if parent in own else f"{item}/{parent}"
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        for i in range(LEAVES):
            parts.append(mirrored(lambda p, i=i: leaf(p, i), f"bellows/petal{i}_{letter}", leaf_pivot(i)[0], f"bellows/engine_{letter}", side))
    one("volute/coil", COIL, "torso", coil)
    for k in range(LIGHTS):
        one(f"volute/light{k}", COIL, "volute/coil", light, k)
    gun = Part("volute/great", BREECH, "torso")
    with gun.at(BREECH):
        cannon(gun)
    gun.finish()
    parts.append(gun)
    for k in range(4):
        # Turned about +y by 45 degrees and so on, +z goes toward +x.
        t = math.radians(90 * k + 45)
        part = Part(f"volute/jaw{k}", BREECH + V(HINGE[1] * math.sin(t), HINGE[0], HINGE[1] * math.cos(t)), "volute/great")
        with part.at(BREECH):
            jaw(part, k)
        parts.append(part)
    return parts
