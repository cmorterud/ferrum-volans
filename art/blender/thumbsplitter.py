"""Thumbsplitter: a boxer in the shell of a mantis shrimp, with a hammer on a spring over each fist.

It is hunched under plates that lie over one another from its neck to its tail, looks out from under them
with eyes on stalks, and has nothing to say to anybody further off than it can jump. The hammers are half as
long as its arms. A spring as thick as a leg is drawn back beside each, and that is all of its secret.

The pieces are called by their items in crates/mech-sim/src/parts.rs: `haymaker` is the pair of hammers with a
stub gun on each, and the head, torso, arms, legs and engines are `gimlet`, `hogback`, `pugilist`, `hobnail` and
`catapult`. The joints are where the standard mech has them, so any of these fits on any other mech.
"""

import math

from mathutils import Vector

import mech
from ammonite import ALL, both, hull
from kit import Part, V, mirrored, rect_ring
from mech import ngon

# The engine: where it hangs, how large it is next to the standard one, and how far its four flaps are out.
SIDE, SMALL, FLAPS = V(2.95, -3.35, 12.6), 0.86, ((1.02, 0.0), (0.0, 1.32), (-1.02, 0.0), (0.0, -1.32))
# The tail: where each piece hinges on the one before, and half its width and its height there.
TAIL = [(V(0, -1.35, 9.0), 1.6, 1.25), (V(0, -3.7, 8.6), 1.6, 1.2), (V(0, -5.9, 7.8), 1.42, 1.02), (V(0, -7.9, 6.7), 1.15, 0.8)]
# Where the fan hinges.
TIP = V(0, -9.6, 5.5)
# The middle of a hammer's head when the arm hangs down.
HEAD = V(4.1, 0.05, 4.3)


def shell(p, a, b, wide, high, mat, edge, up=(0, 0, 1), flat=0.45, size=1.9):
    """A plate bent over the line from a to b, with a lip along the edge at b, which lies over the next."""
    hull(p, a, b, [(0, wide * 0.94, high * 0.86, high * flat, high * 0.62), (0.8, wide, high, high * flat, high * 0.66)], mat, up=up, size=size, h=0.09, calm=0.85, extra=0.25)
    hull(p, a, b, [(0.81, wide * 1.03, high * 1.06, high * flat, high * 0.68), (1.0, wide * 1.05, high * 1.1, high * flat, high * 0.7)], edge, up=up, size=2.4, h=0.05, calm=1.0, extra=0.0)


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    p.armor([rect_ring(1.6, 1.6, 0.9, -1.0, 0.3, 7.4), rect_ring(2.5, 2.5, 1.35, -1.3, 0.45, 8.3), rect_ring(2.8, 2.8, 1.35, -1.4, 0.45, 9.3)], "dark", 1.2, 0.07)
    # A cup in front, as boxers wear, and the root of the tail behind.
    hull(p, (0, 1.0, 6.6), (0, 1.3, 9.4), [(0, 0.8, 0.3, 0.5, 0.15), (0.35, 1.7, 0.75, 0.6, 0.4), (0.75, 1.9, 0.6, 0.6, 0.4), (1, 1.5, 0.35, 0.6, 0.25)], "armor", mats={(1, i): "bone" for i in (0, 1, 7)})
    p.box((0, 1.98, 8.05), (0.5, 0.1, 0.13), "sensor", 0.02)
    p.joint((-1.2, -1.35, 9.0), (1.2, -1.35, 9.0), 0.72)

    def side(_):
        p.joint((0.9, 0, 8.7), (1.75, 0, 8.7), 0.85)
        p.pipe([(0.7, -1.1, 9.4), (1.35, -1.5, 9.0), (1.5, -0.9, 8.1)], 0.12, "recess", ribs=1)
        p.piston((0.7, 0.95, 9.3), (1.5, 0.85, 7.9), 0.14)
    both(p, side)
    for i in range(3):
        z = 9.2 + i * 0.24
        p.lathe((0, 0, z), (0, 0, z + 0.22), [(0, 1.15), (0.05, 1.4), (0.17, 1.4), (0.22, 1.15)], "frame" if i % 2 else "steel", 28)


def tail(p, i):
    """One ring of it, with the edge of its shell over the next."""
    at, wide, high = TAIL[i]
    end = TAIL[i + 1][0] if i + 1 < len(TAIL) else TIP
    way = (end - at).normalized()
    p.beam(at, end, wide * 0.9, high * 0.8, "frame", 0.12)
    shell(p, at - way * 0.25, end + way * 0.45, wide * 2, high * 1.05, "accent" if i == 1 else "armor", "bone" if i % 2 else "dark")
    # Ribs under it.
    for t in (0.25, 0.6, 0.95):
        q = at.lerp(end, t)
        p.beam(q + V(-wide * 0.8, 0, -high * 0.42), q + V(wide * 0.8, 0, -high * 0.42), 0.26, 0.2, "steel", 0.04)
    for s in (1, -1):
        p.piston(at + V(s * wide * 0.62, 0, -high * 0.3), end + V(s * wide * 0.55, 0, -high * 0.3), 0.1)
        # A spine at each side, pointing back.
        q = end + V(s * wide * 0.95, 0, 0.05)
        hull(p, q - way * 0.6, q + way * 0.75 + V(s * 0.3, 0, 0), [(0, 0.34, 0.2, 0.16, 0.08), (0.5, 0.26, 0.15, 0.12, 0.06), (1, 0.07, 0.04, 0.04, 0.02)], "bone", up=(0, 0, 1), size=1.5, extra=0.0)
    p.joint(end - V(wide * 0.7, 0, 0), end + V(wide * 0.7, 0, 0), high * 0.5)


def fluke(p):
    """The fan at its end: five paddles over one another. It steers with them, and leans on them to hit."""
    at = TIP
    for k, (turn, long, mat) in enumerate(((0, 3.3, "accent"), (31, 3.5, "armor"), (-31, 3.5, "armor"), (64, 3.0, "bone"), (-64, 3.0, "bone"))):
        with p.at(at - V(0, 0, 0.07 * k), (24, 0, turn)):
            def ring(y, wide, z, thick):
                return [V(wide / 2, y, z - thick), V(wide / 2, y, z), V(-wide / 2, y, z), V(-wide / 2, y, z - thick)]
            p.armor([ring(-0.1, 0.7, 0, 0.26), ring(-long * 0.62, 2.15, 0.08, 0.26), ring(-long * 0.9, 1.95, 0.02, 0.22)], mat, 1.8, 0.06, calm=1.0, extra=0.1)
            p.armor([ring(-long * 0.91, 1.93, 0.03, 0.22), ring(-long, 1.35, -0.02, 0.14)], "burnt", 1.8, 0.03, calm=1.0, extra=0.0)
            p.beam((0, -0.2, 0.12), (0, -long * 0.85, 0.16), 0.22, 0.16, "steel", 0.05, taper=(0.5, 0.6))
    p.lathe(at + V(0, 0, -0.45), at + V(0, 0, 0.35), [(0, 0.4, "steel"), (0.1, 0.62, "steel"), (0.7, 0.62, "steel"), (0.8, 0.4)], "steel", 20)


def skirt_side(p):
    p.box((2.45, 0, 9.3), (0.4, 1.3, 0.36), "steel", 0.06)
    # Three narrow plates, each under the one above.
    for i, mat in enumerate(("armor", "accent", "armor")):
        z = 9.35 - i * 0.78
        hull(p, (2.75 + i * 0.16, 0, z), (2.95 + i * 0.16, 0, z - 1.05), [(0, 2.0 + i * 0.1, 0.12, 0.2, 0.08), (0.8, 2.3 + i * 0.1, 0.26, 0.16, 0.12), (1, 2.1 + i * 0.1, 0.2, 0.16, 0.1)],
             mat, up=(1, 0, 0), size=2.4, extra=0.0, calm=1.0)
    p.mark((6, 0, 8.05), (-1, 0, 0), (0, 0, 1), 0.9, 0.22, "code")


def skirt_front(p):
    p.box((1.15, 1.3, 9.35), (0.8, 0.35, 0.35), "steel", 0.06)
    for i, mat in enumerate(("armor", "armor")):
        z = 9.35 - i * 0.8
        hull(p, (1.42 + i * 0.14, 1.45 + i * 0.12, z), (1.5 + i * 0.14, 1.72 + i * 0.12, z - 1.1), [(0, 1.0, 0.1, 0.14, 0.06), (0.8, 1.2, 0.2, 0.12, 0.08), (1, 1.05, 0.14, 0.12, 0.06)],
             mat, size=2.0, extra=0.0, calm=1.0)


def thigh(p):
    hip, knee = Vector(mech.HIP), Vector(mech.KNEE)
    p.joint((1.0, 0, 8.7), (2.8, 0, 8.7), 1.05)
    hull(p, knee, hip, [(0.06, 1.8, 1.0, 0.95, 0.4, 0.1), (0.3, 2.35, 1.45, 1.35, 0.6, 0.2), (0.7, 2.45, 1.5, 1.5, 0.65, 0.25), (0.96, 1.6, 0.9, 1.0, 0.42, 0.12)],
         "dark", size=1.6, mats={(1, i): "armor" for i in (0, 1, 6, 7)} | {(2, i): "armor" for i in (0, 7)})
    # Straps of muscle down the back.
    for x in (1.2, 1.85, 2.5):
        p.piston((x, -1.35, 5.35), (x, -1.45, 8.1), 0.19)
    hull(p, (1.95, 1.35, 5.9), (1.9, 1.45, 8.0), [(0, 1.1, 0.25, 0.3, 0.2), (0.5, 1.5, 0.35, 0.3, 0.25), (1, 1.0, 0.2, 0.3, 0.16)], "accent", size=2.2, extra=0.1)


def shin(p):
    knee, ankle = Vector(mech.KNEE), Vector(mech.ANKLE)
    p.joint((0.9, 0.15, 5.0), (3.05, 0.15, 5.0), 0.95)
    hull(p, ankle, knee, [(-0.05, 1.8, 1.0, 0.95, 0.4, 0.1), (0.25, 2.2, 1.2, 1.5, 0.55, 0.16), (0.68, 2.3, 1.15, 1.75, 0.6, 0.18), (0.92, 1.6, 0.85, 1.0, 0.4, 0.1)],
         "dark", size=1.6, vents=((1, 3), (1, 5)))
    # The greave: a shell that stands out over the instep, with a ridge.
    hull(p, (2.0, 0.95, 1.25), (1.95, 1.05, 5.0), [(0, 2.3, 0.95, 0.5, 0.6), (0.12, 2.5, 1.0, 0.5, 0.65), (0.6, 2.1, 0.7, 0.45, 0.5), (1, 1.4, 0.4, 0.4, 0.3)], "armor", size=1.9,
         mats={(0, i): "bone" for i in ALL})
    hull(p, (2.02, 1.85, 1.7), (1.95, 1.55, 4.7), [(0, 0.36, 0.2, 0.3, 0.1), (0.5, 0.42, 0.32, 0.3, 0.12), (1, 0.24, 0.14, 0.3, 0.06)], "bone", size=2.0, extra=0.0)
    # The knee: a cap like a fist.
    p.lathe((1.95, 0.75, 5.1), (1.95, 1.85, 5.2), [(0, 1.0, "accent"), (0.4, 1.0, "accent"), (0.75, 0.78, "steel"), (0.85, 0.6, "burnt"), (1.05, 0.2)], "accent", 12)
    for x in (1.4, 2.6):
        p.nozzle((x, -1.75, 2.7), (0, -0.4, -1), 0.36, 0.8, 8)
        p.box((x, -1.55, 3.05), (0.7, 0.7, 0.6), "dark", 0.1)
    p.pipe([(3.1, -0.9, 4.6), (3.4, -1.1, 3.6), (3.2, -1.2, 2.4)], 0.12, "recess", ribs=1)
    p.mark((6, 0.0, 3.2), (-1, 0, 0), (0, 0, 1), 0.9, 0.6, "number")


def foot(p):
    p.joint((1.15, -0.12, 1.15), (2.95, -0.12, 1.15), 0.68)
    p.armor([rect_ring(2.5, 2.1, 1.5, -1.75, 0.55, 0.12, 2.05), rect_ring(2.6, 2.2, 1.5, -1.8, 0.6, 0.6, 2.05), rect_ring(1.7, 1.5, 0.9, -1.1, 0.4, 1.3, 2.05)], "armor", 1.6, 0.08, caps=("recess", "dark"))
    # A spur at the heel, and hobnails.
    hull(p, (2.05, -1.5, 0.75), (2.05, -2.9, 0.3), [(0, 0.8, 0.4, 0.4, 0.15), (0.5, 0.6, 0.3, 0.3, 0.12), (1, 0.2, 0.12, 0.1, 0.05)], "bone", up=(0, 0, 1), size=1.5, extra=0.0)
    for x in (1.2, 2.05, 2.9):
        for y in (-1.2, 0.0, 1.1):
            p.lathe((x, y, 0.2), (x, y, -0.02), [(0, 0.26, "steel"), (0.12, 0.24, "steel"), (0.22, 0.1)], "steel", 10)


def toe(p):
    p.joint((1.1, 1.32, 0.42), (3.0, 1.32, 0.42), 0.42)
    # Two broad ones, apart.
    for x, turn in ((1.4, 11), (2.7, -11)):
        with p.at((x, 1.4, 0), (0, 0, turn)):
            p.armor([rect_ring(0.95, 1.05, 1.95, -0.1, 0.25, 0.03), rect_ring(0.95, 1.05, 1.8, -0.1, 0.25, 0.5), rect_ring(0.6, 0.75, 0.8, -0.1, 0.18, 1.02)], "armor", 1.6, 0.08, calm=1.0, extra=0.1)
            hull(p, (0, 1.55, 0.42), (0, 2.6, 0.12), [(0, 0.7, 0.3, 0.3, 0.12), (0.55, 0.5, 0.2, 0.14, 0.08), (1, 0.16, 0.06, 0.05, 0.03)], "bone", up=(0, 0, 1), size=1.4, extra=0.0)


# Body ------------------------------------------------------------------------------------------
def torso(p):
    p.lathe((0, 0, 9.5), (0, 0, 10.2), [(0, 1.3, "steel"), (0.15, 1.45, "recess"), (0.3, 1.35, "frame"), (0.45, 1.5, "recess"), (0.7, 1.4)], "frame", 28)
    # A barrel of a chest, made of bands that slide over one another when it ducks.
    p.armor([rect_ring(2.8, 2.7, 1.6, -1.4, 0.6, 9.95), rect_ring(3.7, 3.4, 2.1, -1.6, 0.9, 10.8), rect_ring(4.3, 3.9, 2.4, -1.75, 1.0, 12.0), rect_ring(4.2, 3.9, 2.0, -1.7, 1.0, 13.3), rect_ring(3.0, 3.2, 1.3, -1.5, 0.8, 13.9)],
            "dark", 1.6, 0.08, calm=0.8, extra=0.3, vents=((1, 2), (1, 6)))
    for i, (z, wide, front, mat) in enumerate(((10.05, 3.2, 1.95, "armor"), (10.75, 3.8, 2.35, "armor"), (11.5, 4.3, 2.7, "bone"))):
        # Each hangs over the one below.
        rings = [rect_ring(wide * 0.98, wide * 0.8, front + 0.12, 0.2, 0.95, z), rect_ring(wide, wide * 0.84, front + 0.18, 0.2, 0.98, z + 0.12), rect_ring(wide * 1.0, wide * 0.84, front - 0.12, 0.2, 0.95, z + 0.92)]
        p.armor(rings, mat, 2.2, 0.09, calm=0.95, extra=0.1, skip=(), mats={(0, k): "steel" for k in ALL})
    # One broad breastplate with a keel, like the prow of a tug, and light under its edge.
    p.armor([rect_ring(2.6, 3.4, 2.75, 0.6, 0.9, 12.05), rect_ring(3.5, 4.5, 3.15, 0.5, 1.3, 12.5), rect_ring(3.3, 4.5, 2.7, 0.4, 1.3, 13.4), rect_ring(2.3, 3.6, 1.6, 0.2, 0.9, 14.05)], "accent", 2.4, 0.1, calm=0.95, extra=0.15,
            mats={(0, i): "steel" for i in ALL} | {(1, 0): "armor", (2, 0): "armor"})
    hull(p, (0, 3.0, 12.15), (0, 1.9, 14.0), [(0, 0.3, 0.12, 0.3, 0.05), (0.35, 0.46, 0.42, 0.3, 0.12), (1, 0.24, 0.1, 0.3, 0.05)], "bone", size=2.2, extra=0.0)
    for x in (-0.95, 0, 0.95):
        p.box((x, 2.62 - abs(x) * 0.12, 11.98), (0.55, 0.2, 0.14), "sensor", 0.03)

    def side(_):
        p.pipe([(1.7, 1.2, 13.6), (2.3, 0.9, 13.2), (2.2, 1.3, 12.2)], 0.14, "recess", ribs=1)
        p.piston((1.85, 1.35, 10.3), (1.2, 1.1, 9.8), 0.16)
        # Gills at the flank.
        for i in range(4):
            p.box((2.12 - i * 0.05, 0.1 - i * 0.02, 11.9 - i * 0.36), (0.2, 1.5, 0.14), "steel" if i % 2 else "accent", 0.03, rot=(0, 24, 0))
    both(p, side)
    # The back: five shells from the neck down, wide over the shoulders and narrow where engines hang.
    line = [V(0, 0.45, 14.75), V(0, -1.05, 14.95), V(0, -2.4, 14.1), V(0, -3.05, 12.75), V(0, -3.1, 11.35), V(0, -2.6, 10.1)]
    for i, (wide, high, mat) in reversed(list(enumerate(((5.0, 1.5, "armor"), (4.9, 1.6, "armor"), (3.0, 1.35, "accent"), (2.5, 1.0, "armor"), (2.3, 0.8, "armor"))))):
        a, b = line[i], line[i + 1]
        way = (b - a).normalized()
        out = V(0, -way.z, way.y) if i < 4 else V(0, -1, 0)
        out = out if out.z > 0 or i > 2 else -out
        if i >= 3:
            out = V(0, -1, 0.1)
        # The first leaves room for the head.
        start = a - way * (0.3 if i else -0.55)
        shell(p, start, b + way * 0.35, wide, high, mat, "bone" if i % 2 == 0 else "dark", up=out, flat=0.55)
        # A blade along the ridge, for each.
        q = b + out.normalized() * high * 1.02
        hull(p, q - way * 1.0, q + way * 0.55 + out.normalized() * 0.35, [(0, 0.24, 0.12, 0.2, 0.05), (0.7, 0.3, 0.42, 0.2, 0.08), (1, 0.12, 0.2, 0.05, 0.03)], "bone", up=out, size=1.6, extra=0.0)
    p.beam((0, -1.0, 10.2), (0, -1.9, 13.9), 1.7, 1.3, "frame", 0.15)
    # The collar that the head sits in.
    p.lathe((0, 0.2, 13.75), (0, 0.15, 14.35), [(0, 1.35, "dark"), (0.2, 1.4, "steel"), (0.35, 1.2, "recess"), (0.55, 1.0)], "dark", 28)
    p.mark((-0.95, 6, 12.95), (0, -1, 0), (0, 0, 1), 0.9, 0.66, "number")
    p.mark((0.98, 6, 12.95), (0, -1, 0), (0, 0, 1), 1.1, 0.28, "name")
    p.mark((0, 6, 11.5), (0, -1, 0), (0, 0, 1), 1.2, 0.3, "stripes")


def head(p):
    """A flat wedge with a beak, made to be led with. The eyes are out on stalks, where nothing gets in their way."""
    p.lathe((0, 0.15, 13.9), (0, 0.2, 14.7), [(0, 0.85, "recess"), (0.3, 0.98, "frame"), (0.5, 0.88)], "frame", 24)
    hull(p, (0, -0.75, 15.0), (0, 3.0, 14.75), [(0, 1.7, 0.6, 0.45, 0.3), (0.3, 2.35, 0.85, 0.6, 0.45), (0.62, 1.9, 0.65, 0.55, 0.38), (0.86, 1.0, 0.34, 0.36, 0.2), (1, 0.34, 0.1, 0.16, 0.06)], "armor", up=(0, 0, 1), size=1.6, h=0.07,
         mats={(1, 0): "bone", (1, 1): "accent", (1, 7): "accent", (2, 0): "bone", (3, 0): "bone", (3, 1): "bone", (3, 7): "bone"})
    # The jaw, with a dark mouth over it.
    hull(p, (0, 0.6, 14.35), (0, 2.45, 14.3), [(0, 1.3, 0.2, 0.3, 0.2), (0.6, 1.1, 0.16, 0.26, 0.18), (1, 0.5, 0.08, 0.14, 0.08)], "dark", up=(0, 0, 1), size=1.4)
    # A crest that runs back over the neck.
    hull(p, (0, 1.3, 15.5), (0, -1.1, 16.15), [(0, 0.2, 0.1, 0.2, 0.05), (0.6, 0.34, 0.4, 0.3, 0.1), (1, 0.14, 0.1, 0.2, 0.04)], "accent", up=(0, 0, 1), size=1.5, extra=0.0)

    def side(_):
        root, end = V(0.75, 0.95, 15.4), V(1.75, 1.45, 16.0)
        p.lathe(root, root + (end - root) * 0.5, [(0, 0.34, "frame"), (0.2, 0.36, "steel"), (0.35, 0.28, "recess"), (0.55, 0.3)], "frame", 16)
        p.cyl(root, end, 0.2, "steel", 14)
        # The eye lies across: two domes with a band of small ones between them.
        p.lathe(end + V(-0.12, -0.62, 0.05), end + V(0.12, 0.95, 0.12), [(0, 0.3, "dark"), (0.2, 0.46, "armor"), (0.75, 0.5, "steel"), (0.8, 0.44, "recess"), (0.9, 0.44, "steel"), (0.95, 0.5, "steel"), (1.1, 0.48, "sensor"), (1.35, 0.4, "sensor"), (1.55, 0.16, "sensor"), (1.6, 0.02)], "steel", 24)
        # A lid of armor over it.
        hull(p, end + V(0, -0.7, 0.42), end + V(0, 0.95, 0.5), [(0, 0.7, 0.14, 0.1, 0.12), (0.6, 1.0, 0.2, 0.1, 0.16), (1, 0.6, 0.1, 0.08, 0.1)], "accent", up=(0, 0, 1), size=1.6, extra=0.0)
        # Paddles at the cheeks, laid back, that it feels blows coming with.
        a, b = V(1.0, 0.5, 14.75), V(2.45, -0.9, 15.35)
        hull(p, a, b, [(0, 0.3, 0.1, 0.1, 0.05), (0.55, 0.85, 0.12, 0.1, 0.08), (1, 0.4, 0.06, 0.06, 0.04)], "bone", up=(0.3, 0.2, 1), size=1.8, extra=0.0)
        p.cyl((0.85, 1.9, 14.75), (1.7, 3.3, 15.9), 0.05, "steel", 8, ch=0)
        p.cyl((1.7, 3.3, 15.9), (2.5, 3.6, 17.4), 0.035, "accent", 8, ch=0)
    both(p, side)


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    p.joint((2.3, -0.1, 13.0), (3.6, -0.1, 13.0), 1.05)
    # Three shells over one another, from the neck out.
    for i, mat in reversed(list(enumerate(("armor", "accent", "armor")))):
        a = V(2.75 + i * 0.95, -0.1, 14.75 - i * 0.55 - i * i * 0.28)
        b = a + V(1.35 - i * 0.36, 0, -0.55 - i * 0.62)
        way = (b - a).normalized()
        wide, high = 3.5 - i * 0.1, 0.72
        shell(p, a, b, wide, high, mat, "bone" if i == 2 else "dark", up=(way.z * -1, 0, way.x), flat=0.7, size=2.2)
    hull(p, (4.05, -0.1, 11.9), (4.05, -0.1, 14.2), [(0, 1.7, 1.1, 1.1, 0.5), (0.5, 2.0, 1.3, 1.3, 0.6), (1, 1.5, 0.95, 0.95, 0.45)], "dark", size=1.5)
    # Both square onto the outer shell, one behind the other.
    p.mark((8.75, 0.72, 13.45), (-0.94, 0, -0.33), (-0.33, 0, 0.94), 1.05, 0.77, "number")
    p.mark((8.75, -0.8, 13.45), (-0.94, 0, -0.33), (-0.33, 0, 0.94), 0.95, 0.95, "fish")


def upper_arm(p):
    p.cyl((4.05, -0.1, 11.0), (4.05, -0.1, 13.0), 0.68, "frame", 20)
    hull(p, mech.ELBOW, (4.05, -0.1, 13.0), [(0.12, 1.35, 0.85, 0.85, 0.35), (0.32, 1.85, 1.2, 1.15, 0.5), (0.62, 1.6, 0.95, 0.95, 0.42)], "armor", size=1.6, mats={(0, i): "dark" for i in ALL})
    p.joint((3.05, -0.1, 9.75), (5.05, -0.1, 9.75), 0.86)
    for y in (0.95, -0.95):
        p.piston((4.05, y, 10.05), (4.05, y, 11.9), 0.16)


def forearm(p):
    wrist, elbow = Vector(mech.WRIST), Vector(mech.ELBOW)
    p.cyl((4.08, 0.0, 6.6), (4.07, -0.05, 9.4), 0.58, "frame", 18)
    hull(p, wrist, elbow, [(0.05, 1.5, 0.9, 0.85, 0.38), (0.3, 1.8, 1.1, 1.05, 0.48), (0.7, 1.9, 1.15, 1.15, 0.5), (0.96, 1.4, 0.85, 0.85, 0.38)], "dark", size=1.6, mats={(1, i): "armor" for i in ALL})
    # A spur behind the elbow, for whoever comes from there.
    hull(p, (4.07, -0.8, 9.4), (4.07, -1.6, 11.4), [(0, 0.8, 0.4, 0.4, 0.18), (0.5, 0.55, 0.28, 0.28, 0.12), (1, 0.1, 0.05, 0.05, 0.02)], "bone", up=(0, -1, 0), size=1.7, extra=0.0)
    p.mark((8, 0.0, 7.45), (-1, 0, 0), (0, 0, 1), 0.9, 0.22, "code")


def hand(p):
    w = Vector(mech.WRIST)
    with p.at(w, scale=(1.25, 1.25, 1.12)):
        with p.at(-w):
            mech.hand(p)


# The hammers -------------------------------------------------------------------------------------
def frame(p):
    """What is strapped to the forearm: two clamps, the rails, the tube the spring sits in, and the stub gun."""
    for z in (9.05, 7.55):
        p.armor([rect_ring(2.7, 2.7, 1.5, -1.5, 0.8, z - 0.24, 4.1), rect_ring(2.7, 2.7, 1.5, -1.5, 0.8, z + 0.24, 4.1)], "steel", 2.4, 0.06, calm=1.0, extra=0.0)
        for x, y in ((1.36, 0), (-1.36, 0), (0, 1.52), (0, -1.52)):
            p.bolt((4.1 + x, y, z), (x, y, 0), 0.13)
    # The spring's housing on the outer side.
    p.lathe((5.85, 0, 10.3), (5.85, 0, 7.2), [(0, 0.4, "steel"), (0.1, 0.7, "bone"), (0.5, 0.78, "bone"), (0.6, 0.72, "armor"), (2.5, 0.72, "steel"), (2.6, 0.8, "steel"), (3.0, 0.8, "steel"), (3.1, 0.6, "recess"), (2.8, 0.5)], "armor", 26)
    for z in (9.05, 7.55):
        p.box((5.35, 0, z), (0.6, 1.0, 0.44), "dark", 0.08)
    hull(p, (6.5, 0, 9.9), (6.5, 0, 7.7), [(0, 0.7, 0.1, 0.12, 0.08), (0.5, 0.9, 0.16, 0.12, 0.1), (1, 0.7, 0.1, 0.12, 0.08)], "accent", up=(1, 0, 0), size=2.2, extra=0.0)
    # The rails that the head slides on.
    for x, y in ((3.05, 0.95), (3.05, -0.95), (5.0, 1.05), (5.0, -1.05)):
        p.cyl((x, y, 9.3), (x, y, 5.6), 0.15, "chrome", 12)
    # The stub gun, over the knuckles once the arm is up.
    with p.at((4.1, 2.05, 0)):
        p.armor([rect_ring(1.5, 1.5, 0.75, -0.6, 0.3, 6.9), rect_ring(1.7, 1.7, 0.85, -0.6, 0.35, 7.6), rect_ring(1.5, 1.5, 0.75, -0.6, 0.3, 9.4)], "armor", 1.7, 0.08, calm=0.9, extra=0.2, mats={(0, i): "dark" for i in ALL})
        for x in (-0.36, 0.36):
            p.lathe((x, 0.1, 7.1), (x, 0.1, 5.2), [(0, 0.3, "steel"), (0.2, 0.36, "dark"), (1.3, 0.32, "burnt"), (1.35, 0.4, "burnt"), (1.9, 0.38, "burnt"), (1.9, 0.26, "recess"), (0.8, 0.22, "recess"), (0.8, 0.02)], "dark", 18)


def maul(p):
    """The head of the hammer, with the spring that drives it. It slides down the arm, over the fist and past it."""
    x, y, z = HEAD
    # A thick collar that takes the fist in, then the head, faceted like a cut stone.
    p.lathe((x, y, z + 2.3), (x, y, z - 1.9), [(0, 1.15, "recess"), (0.05, 1.55, "steel"), (0.35, 1.62, "dark"), (1.1, 1.62, "dark"), (1.2, 1.5, "recess"), (1.4, 1.5, "bone"), (1.6, 2.05, "bone"), (2.5, 2.12, "steel"), (2.65, 1.98, "accent"),
            (3.15, 1.98, "steel"), (3.3, 2.05, "steel"), (3.5, 1.9, "burnt"), (4.0, 1.35, "burnt"), (4.2, 0.7, "burnt"), (4.2, 0.02)], "dark", 12)
    # What it hits with: a boss in a ring, worn bright.
    p.lathe((x, y, z - 1.7), (x, y, z - 2.45), [(0, 1.15, "dark"), (0.15, 1.2, "dark"), (0.25, 1.0, "recess"), (0.26, 0.85, "steel"), (0.6, 0.8, "steel"), (0.75, 0.55, "steel"), (0.75, 0.02)], "steel", 12)
    for i in range(12):
        t = math.radians(i * 30 + 15)
        out = V(math.cos(t), math.sin(t), 0)
        p.bolt(V(x, y, z - 0.6) + out * 1.96, out, 0.12)
        # Teeth round the edge of the face.
        if i % 2:
            p.beam(V(x, y, z - 1.0) + out * 1.75, V(x, y, z - 1.95) + out * 1.25, 0.5, 0.3, "steel", 0.06, up=out)
    # Heat vents in the collar.
    for i in range(6):
        t = math.radians(i * 60 + 30)
        out = V(math.cos(t), math.sin(t), 0)
        p.beam(V(x, y, z + 1.85) + out * 1.6, V(x, y, z + 1.3) + out * 1.6, 0.42, 0.12, "heat", 0.02, up=out)
    # The spring, from the arm that holds it up into its housing.
    p.beam((x + 1.2, 0, z + 1.0), (6.0, 0, z + 1.0), 1.3, 0.9, "steel", 0.15)
    p.cyl((5.85, 0, z + 0.9), (5.85, 0, 9.4), 0.24, "chrome", 14)
    turns, r = 7, 0.5
    points = [V(5.85 + r * math.cos(t), r * math.sin(t), z + 1.4 + (t / (2 * math.pi)) * 0.5) for t in [2 * math.pi * k / 10 for k in range(turns * 10 + 1)]]
    for a, b in zip(points, points[1:]):
        p.cyl(a, b, 0.13, "steel", 7, ch=0)


# Engines ---------------------------------------------------------------------------------------
def standard(p):
    """The place in which the standard engine is at home, on this one's."""
    return p.at(SIDE, scale=(SMALL,) * 3)


def engine(p):
    """A square duct with a wedge for a mouth: it only knows straight ahead."""
    p.beam(SIDE + V(-1.6, 1.3, -0.4), SIDE + V(0, 0, 0.1), 1.2, 1.0, "frame", 0.14)
    with standard(p):
        def ring(wide, deep, z, corner=0.35, y=0.0):
            return rect_ring(wide, wide, y + deep, y - deep, corner, z)
        # The mouth is cut off aslant.
        p.armor([ring(2.1, 1.3, 2.3), ring(2.3, 1.45, 0.6), ring(2.2, 1.4, -2.3), ring(1.7, 1.05, -3.6)], "armor", 1.9, 0.1, calm=0.85, extra=0.25,
                mats={(1, i): "accent" for i in (3, 4, 5)}, vents=((1, 2), (1, 6)))
        for s in (1, -1):
            p.armor([[V(s * 1.05 - 0.12, 1.25, 2.2), V(s * 1.05 + 0.12, 1.25, 2.2), V(s * 1.05 + 0.12, -1.25, 2.2), V(s * 1.05 - 0.12, -1.25, 2.2)][::-1],
                     [V(s * 0.95 - 0.1, 0.5, 4.3), V(s * 0.95 + 0.1, 0.5, 4.3), V(s * 0.95 + 0.1, -1.3, 4.6), V(s * 0.95 - 0.1, -1.3, 4.6)][::-1]], "armor", 1.8, 0.05, calm=1.0, extra=0.0)
        hull(p, (0, -1.25, 2.1), (0, -1.35, 4.9), [(0, 2.1, 0.12, 0.16, 0.08), (0.8, 1.9, 0.1, 0.16, 0.08), (1, 1.5, 0.05, 0.08, 0.04)], "bone", up=(0, -1, 0), size=2.2, extra=0.0)
        # A ramp inside, slats, and the dark.
        p.armor([ring(1.8, 1.05, 2.25, 0.2), ring(1.7, 0.95, 2.5, 0.2)], "recess", 1.8, 0.02, extra=0.0)
        for i in range(5):
            p.box((0, -0.8 + i * 0.4, 2.75), (1.8, 0.1, 0.7), "steel", 0.02, rot=(18, 0, 0))
        # Hoops and rams.
        for z in (0.55, -2.25):
            p.armor([ring(2.42, 1.55, z - 0.16, 0.4), ring(2.42, 1.55, z + 0.16, 0.4)], "steel", 2.4, 0.05, calm=1.0, extra=0.0)
        for x in (-0.7, 0.7):
            p.piston((x, -1.55, -0.4), (x, -1.25, -3.4), 0.13)
        # The bell, square too.
        p.armor([ring(1.75, 1.1, -3.6, 0.3), ring(2.0, 1.3, -4.1, 0.35), ring(1.85, 1.15, -4.7, 0.3)], "steel", 1.6, 0.05, extra=0.1, caps=("recess", "recess"))
        p.armor([ring(1.5, 0.85, -4.71, 0.25), ring(1.45, 0.8, -4.8, 0.25)], "heat", 1.8, 0.01, extra=0.0)
        p.mark((5, 0, -1.0), (-1, 0, 0), (0, 0, 1), 0.9, 0.46, "hot")
        p.mark((0, -5, 1.6), (0, 1, 0), (0, 0, 1), 1.3, 0.34, "stripes")


def fan(p):
    with standard(p):
        p.lathe((0, 0, 2.0), (0, 0, 2.5), [(0, 0.3), (0.25, 0.32, "steel"), (0.5, 0.08)], "steel", 14)
        for i in range(8):
            with p.at(rot=(0, 0, i * 45)):
                p.box((0.5, 0, 2.2), (0.55, 0.26, 0.05), "steel", 0.02, rot=(28, 0, 0))


def flap_pivot(i):
    x, y = FLAPS[i]
    return SIDE + V(x, y, -4.55) * SMALL


def flap(p, i):
    """One of the four walls of the exhaust, each a thick plate with ribs."""
    x, y = FLAPS[i]
    wide = 1.9 if x == 0 else 2.35
    with standard(p), p.at((x, y, -4.55), (0, 0, math.degrees(math.atan2(y, x)))):
        def ring(z, w, off, thick):
            return [V(off - thick, -w / 2, z), V(off, -w / 2, z), V(off, w / 2, z), V(off - thick, w / 2, z)]
        p.armor([ring(0.1, wide, 0.12, 0.2), ring(-0.9, wide, 0.22, 0.18)][::-1], "steel", 1.6, 0.05, calm=1.0, extra=0.0)
        p.armor([ring(-0.93, wide * 0.98, 0.2, 0.16), ring(-2.0, wide * 0.8, 0.02, 0.1)][::-1], "burnt", 1.6, 0.05, calm=1.0, extra=0.0)
        for k in (-0.3, 0.3):
            p.beam((0.28, k * wide, 0.0), (0.12, k * wide * 0.9, -1.8), 0.14, 0.14, "dark", 0.03)


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "pugilist": [(shoulder, mech.SHOULDER, "torso"), (upper_arm, (4.05, -0.1, 13.0), "shoulder"), (forearm, mech.ELBOW, "upper_arm"), (hand, mech.WRIST, "forearm")],
    "hobnail": [(skirt_front, (1.0, 1.3, 9.4), "pelvis"), (skirt_side, (2.45, 0, 9.4), "pelvis"),
                (thigh, mech.HIP, "pelvis"), (shin, mech.KNEE, "thigh"), (foot, mech.ANKLE, "shin"), (toe, mech.TOE, "foot")],
    "catapult": [(engine, SIDE, "torso"), (fan, SIDE, "engine")],
    "haymaker": [(frame, mech.ELBOW, "forearm"), (maul, HEAD, "frame")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build, *more):
        part = Part(name, pivot, parent)
        build(part, *more)
        part.finish()
        parts.append(part)

    one("hobnail/pelvis", (0, 0, 9.0), None, pelvis)
    above = "hobnail/pelvis"
    for i, (at, _, _) in enumerate(TAIL):
        one(f"hobnail/tail{i}", at, above, tail, i)
        above = f"hobnail/tail{i}"
    one("hobnail/fluke", TIP, above, fluke)
    one("hogback/torso", (0, 0, 9.9), "pelvis", torso)
    one("gimlet/head", (0, 0.15, 14.65), "torso", head)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                if parent in own:
                    above = f"{item}/{parent}_{letter}"
                elif parent == "pelvis":
                    above = "hobnail/pelvis"
                else:
                    above = "torso" if parent == "torso" else f"{parent}_{letter}"
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        for i in range(len(FLAPS)):
            parts.append(mirrored(lambda p, i=i: flap(p, i), f"catapult/petal{i}_{letter}", flap_pivot(i), f"catapult/engine_{letter}", side))
    return parts
