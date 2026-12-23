"""Legs that come in fours, by their id in crates/mech-sim/src/parts.rs.

`trestle` stands the way a railway bridge does: a long keel under the waist, a hip at each corner
of it, and shins that are open trusses behind one plate of armor. The knees stay below the hips
and the feet stand wide, so it reads as a draft animal rather than as an insect.

The pieces are modelled standing at rest. crates/mech-art/src/four.rs works out from their joints
how long each half of a leg is and which way its knee points, so moving a joint here is enough.
"""

import math

from mathutils import Matrix, Vector

import mech
from kit import Part, V, basis, center_of, mirrored, normal_of, rect_ring
from mech import ngon

# By pair: hip, knee, ankle, and how far the foot is turned out, in degrees.
JOINTS = {
    "front": ((2.05, 1.85, 7.8), (4.75, 3.75, 6.2), (4.95, 5.0, 1.25), -34),
    "rear": ((2.1, -1.8, 7.8), (4.8, -3.75, 6.2), (5.15, -5.3, 1.25), -146),
}


def limb(p, a, b, out):
    """Inside, the limb hangs from the origin straight down, with its armored face to +y."""
    z = (Vector(a) - Vector(b)).normalized()
    y = (Vector(out) - z * Vector(out).dot(z)).normalized()
    return p.at(a, base=Matrix((y.cross(z), y, z)).transposed())


def knee_side(hip, knee, ankle):
    """The way the knee stands out from the line between hip and ankle."""
    hip, knee, ankle = map(Vector, (hip, knee, ankle))
    line = (ankle - hip).normalized()
    return (knee - hip) - line * (knee - hip).dot(line)


# There are four of everything here, so these are plainer than the same things in kit.py.
def bell(p, at, way, r, long):
    """An engine bell with eight petals."""
    at, way = Vector(at), Vector(way).normalized()
    p.lathe(at, at + way, [(0, r * 0.6, "frame"), (long * 0.2, r * 0.76, "steel"), (long * 0.26, r * 0.84, "steel"),
                           (long * 0.34, r * 0.76, "burnt"), (long * 0.96, r * 0.97, "burnt"), (long, r * 0.94, "burnt"),
                           (long * 0.55, r * 0.7, "burnt"), (long * 0.3, r * 0.3, "heat")], "burnt", 20)
    side = basis(way)
    for i in range(8):
        t, half = math.radians(i * 45), math.radians(19)

        def rim(r, t, z):
            return at + side @ V(r * math.cos(t), r * math.sin(t), z)
        petal = [rim(r * 0.8, t - half, long * 0.36), rim(r * 0.8, t + half, long * 0.36), rim(r * 0.99, t + half, long * 0.95),
                 rim(r * 0.99, t - half, long * 0.95)]
        out = center_of(petal) - (at + way * long * 0.65)
        p.plate(petal if normal_of(petal).dot(out) > 0 else petal[::-1], "steel" if i % 2 else "burnt", 0.05, 0, 0.015)


def drum(p, half, z, r, bolts=5):
    """A bearing across the limb, bolted at both ends."""
    l = 2 * half
    p.lathe((-half, 0, z), (half, 0, z), [(0, r * 0.5, "recess"), (0, r * 0.66, "steel"), (0.02, r * 0.92, "steel"), (0.12, r, "frame"),
            (l * 0.36, r, "recess"), (l * 0.38, r * 0.92, "recess"), (l * 0.62, r * 0.92, "recess"), (l * 0.64, r, "frame"),
            (l - 0.12, r, "steel"), (l - 0.02, r * 0.92, "steel"), (l, r * 0.66, "recess"), (l, r * 0.5, "steel")], "frame", 20)
    for s in (1, -1):
        for i in range(bolts):
            t = i * 2 * math.pi / bolts
            p.cyl((s * half, r * 0.79 * math.cos(t), z + r * 0.79 * math.sin(t)),
                  (s * (half + 0.04), r * 0.79 * math.cos(t), z + r * 0.79 * math.sin(t)), r * 0.07, "steel", 6, ch=0)


def ram(p, a, b, r, split=0.55):
    """A hydraulic cylinder and its bright rod."""
    a, b = Vector(a), Vector(b)
    m = a.lerp(b, split)
    p.cyl(a, m, r, "frame", 10)
    p.lathe(m, m + (b - a).normalized() * r, [(0, r * 1.2), (r, r * 1.2)], "steel", 10)
    p.lathe(m, b, [(0, r * 0.55), ((b - m).length, r * 0.55)], "chrome", 8)


def pelvis():
    p = Part("trestle/pelvis", (0, 0, 9.0))
    # The keel, with the ring that the waist turns in on top.
    p.armor([rect_ring(1.5, 1.2, 2.5, -2.7, 0.4, 6.75), rect_ring(2.5, 1.7, 3.0, -3.0, 0.7, 7.45),
             rect_ring(2.6, 1.8, 2.9, -3.0, 0.7, 8.4), rect_ring(2.1, 1.7, 1.7, -1.8, 0.5, 9.3)],
            "dark", 1.4, 0.08, extra=0.4, vents=((1, 4),))
    p.lathe((0, 0, 9.2), (0, 0, 9.95), [(0, 1.35, "steel"), (0.12, 1.42, "steel"), (0.2, 1.2, "recess"), (0.32, 1.28, "frame"),
            (0.42, 1.0, "recess"), (0.52, 0.98, "frame"), (0.75, 0.82)], "frame", 32)
    for i in range(12):
        t = math.radians(i * 30 + 15)
        p.bolt((1.31 * math.cos(t), 1.31 * math.sin(t), 9.32), (0, 0, 1), 0.07)
    # The bow: what shows under the chest from in front.
    p.armor([rect_ring(0.7, 1.7, 3.5, 2.3, 0.2, 6.7), rect_ring(1.15, 2.2, 4.15, 2.3, 0.3, 7.4),
             rect_ring(1.1, 2.2, 4.0, 2.2, 0.3, 8.15), rect_ring(0.6, 1.6, 2.9, 1.6, 0.2, 9.15)],
            "armor", 1.6, 0.09, calm=0.9, extra=0.15, mats={(1, 0): "accent", (1, 1): "bone", (1, 7): "bone", (0, 0): "dark"})
    p.box((0, 4.16, 7.78), (0.7, 0.14, 0.34), "recess", 0.04)
    for x in (-0.18, 0.18):
        p.box((x, 4.22, 7.78), (0.22, 0.08, 0.16), "sensor", 0.02)
    p.box((0, 3.6, 6.95), (0.5, 0.5, 0.3), "steel", 0.06)
    # The stern, under and between the engines.
    p.armor([rect_ring(1.2, 0.8, -2.6, -3.5, 0.15, 6.9), rect_ring(1.5, 1.0, -2.6, -3.9, 0.2, 7.6),
             rect_ring(1.3, 0.8, -2.5, -3.5, 0.18, 8.5)], "armor", 1.5, 0.08, calm=0.8, mats={(1, 4): "accent"})
    # Lift jets and what feeds them, slung under the keel.
    for y in (0.95, -1.1):
        bell(p, (0, y, 6.85), (0, -0.12, -1), 0.6, 0.85)
    for s in (1, -1):
        p.lathe((s * 0.95, 1.6, 6.95), (s * 0.95, -1.9, 6.95), [(0, 0.1), (0.15, 0.3, "accent"), (0.5, 0.36, "armor"), (1.6, 0.36, "steel"),
                (1.7, 0.4, "steel"), (1.85, 0.4, "armor"), (3.0, 0.36, "dark"), (3.35, 0.3, "dark"), (3.5, 0.1)], "armor", 18)
        p.pipe([(s * 0.5, 2.0, 6.9), (s * 0.95, 1.9, 6.7), (s * 1.0, 1.2, 6.62), (s * 0.6, 0.6, 6.7)], 0.1, "recess", ribs=1)
        for pair in JOINTS.values():
            x, y, z = pair[0]
            f = 1 if y > 0 else -1
            # A bracket out to each hip, and a hood of armor over it.
            p.beam((s * 0.7, y * 0.8, 8.0), (s * (x - 0.35), y, z), 1.15, 1.25, "frame", 0.14)
            p.box((s * (x - 0.45), y * 0.97, z + 0.72), (1.5, 1.5, 0.4), "dark", 0.1)
            with p.at((s * (x - 0.1), y + f * 0.1, 0), scale=(s, f, 1)):
                p.armor([rect_ring(1.7, 1.9, 0.85, -0.95, 0.3, 8.55), rect_ring(1.8, 1.9, 0.95, -0.95, 0.35, 8.95),
                         rect_ring(1.1, 1.3, 0.35, -0.75, 0.25, 9.4)], "armor", 1.5, 0.08, calm=0.9, extra=0.3,
                        mats={(0, 0): "accent", (0, 7): "accent"})
            ram(p, (s * 0.7, y * 0.5, 7.2), (s * (x - 0.3), y * 0.8, z - 0.45), 0.16)
        p.greebles([V(s * 1.18, 0.9, 7.6), V(s * 1.05, -0.9, 7.6), V(s * 1.05, -0.9, 8.4), V(s * 1.18, 0.9, 8.4)][::s], 9, hmax=0.25, smax=0.45)
    p.mark((0.8, 2.0, 12), (0, 0, -1), (0, 1, 0), 0.7, 0.35, "nostep")
    p.finish()
    return p


def skirt_side(p):
    """A plate down each flank, hung between the legs. It is the one piece that swings."""
    p.box((2.0, 0, 9.15), (0.5, 1.5, 0.34), "steel", 0.06)
    p.armor([rect_ring(0.3, 0.3, 0.55, -0.6, 0.08, 6.15, 2.85), rect_ring(0.42, 0.42, 0.95, -1.0, 0.12, 7.4, 2.75),
             rect_ring(0.42, 0.42, 0.95, -1.0, 0.12, 8.5, 2.5), rect_ring(0.3, 0.3, 0.7, -0.75, 0.1, 9.2, 2.2)],
            "armor", 1.7, 0.08, calm=0.8, mats={(1, 6): "accent", (0, 6): "bone"})
    p.mark((6, 0, 8.0), (-1, 0, 0), (0, 0, 1), 1.0, 0.74, "number")
    p.mark((6, 0, 6.85), (-1, 0, 0), (0, 0, 1), 0.7, 0.18, "small")


def thigh(p, pair):
    hip, knee, ankle, _ = JOINTS[pair]
    long = (Vector(knee) - Vector(hip)).length
    with limb(p, hip, knee, knee_side(hip, knee, ankle)):
        drum(p, 0.95, 0, 0.88)
        p.beam((0, 0, -0.3), (0, 0, -long + 0.2), 1.0, 1.0, "frame", 0.12)
        p.armor([rect_ring(1.4, 1.3, 0.85, -0.6, 0.3, -long + 0.62), rect_ring(1.95, 1.7, 1.15, -0.8, 0.42, -long + 1.5),
                 rect_ring(1.95, 1.7, 1.15, -0.85, 0.42, -1.35), rect_ring(1.4, 1.3, 0.85, -0.65, 0.3, -0.72)],
                "armor", 1.8, 0.09, calm=0.85, mats={(0, i): "dark" for i in range(8)}, vents=((1, 4),))
        # A second plate stands off the top on studs, banded like the rest of the machine.
        for z in (-1.3, -long + 1.35):
            p.cyl((0, 1.0, z), (0, 1.5, z), 0.2, "steel", 12)
        p.armor([rect_ring(0.9, 1.1, 1.62, 1.36, 0.1, -long + 0.85), rect_ring(1.35, 1.5, 1.78, 1.4, 0.13, -long + 1.75),
                 rect_ring(1.35, 1.5, 1.76, 1.4, 0.13, -1.3), rect_ring(0.9, 1.1, 1.55, 1.32, 0.1, -0.55)],
                "bone", 1.9, 0.08, calm=0.95, extra=0.12, mats={(1, i): "accent" for i in (0, 1, 7)})
        for x in (-0.48, 0.48):
            ram(p, (x, -0.88, -0.6), (x * 0.9, -0.82, -long + 0.35), 0.19)
        p.pipe([(0.85, -0.3, -0.7), (1.12, -0.35, -1.7), (0.95, -0.3, -long + 0.4)], 0.12, "recess", ribs=1)
        p.pipe([(-0.85, -0.3, -0.7), (-1.1, -0.3, -1.6), (-0.95, -0.3, -long + 0.4)], 0.09, "accent")
        drum(p, 1.12, -long, 0.78)


def shin(p, pair):
    hip, knee, ankle, _ = JOINTS[pair]
    long = (Vector(ankle) - Vector(knee)).length
    with limb(p, knee, ankle, knee_side(hip, knee, ankle)):
        # The truss: two chords that come together at the ankle, and crossed bars between them.
        def chord(s, z):
            k = (-0.35 - z) / (long - 0.75)
            return s * (0.98 + (0.4 - 0.98) * k)
        lo = -long + 0.4
        for s in (1, -1):
            for y in (0.34, -0.34):
                p.beam((chord(s, -0.35), y, -0.35), (chord(s, lo), y * 0.8, lo), 0.3, 0.24, "armor", 0.05, up=(0, 1, 0))
            p.box((s * 0.98, 0, -0.1), (0.46, 1.15, 1.2), "dark", 0.12)
        stations = [-0.65, -1.85, -2.95, lo]
        for i, (a, b) in enumerate(zip(stations, stations[1:])):
            turn = 1 if i % 2 else -1
            for y in (0.32, -0.32):
                p.beam((chord(turn, a), y, a), (chord(-turn, b), y, b), 0.14, 0.17, "steel", 0.025)
            for s in (1, -1):
                p.beam((chord(s, a), 0.34 * turn, a), (chord(s, b), -0.34 * turn, b), 0.17, 0.14, "steel", 0.025)
                p.box((chord(s, b), 0, b), (0.38, 1.0, 0.3), "accent" if i == 1 else "dark", 0.05)
            p.box((0, 0, b), (2 * abs(chord(1, b)), 0.8, 0.16), "dark", 0.04)
        # The ram inside it that takes the weight.
        ram(p, (0, 0, -0.55), (0, 0, lo + 0.1), 0.26, 0.5)
        # One plate of armor in front, stood off so that daylight shows behind it.
        p.armor([rect_ring(0.7, 0.8, 0.98, 0.66, 0.1, lo + 0.35), rect_ring(1.15, 1.35, 1.2, 0.7, 0.16, -2.9),
                 rect_ring(1.35, 1.6, 1.3, 0.74, 0.18, -1.55)], "armor", 1.7, 0.08, calm=0.9, mats={(0, i): "dark" for i in range(8)})
        # The knee: a prow that runs up past the joint.
        p.armor([rect_ring(0.8, 1.3, 1.5, 0.72, 0.18, -1.7), rect_ring(1.45, 1.8, 1.72, 0.72, 0.28, -0.6),
                 rect_ring(1.4, 1.7, 1.55, 0.7, 0.26, 0.35), rect_ring(0.55, 0.8, 1.12, 0.66, 0.12, 1.35)],
                "bone", 1.9, 0.09, calm=0.95, extra=0.1, mats={(1, i): "accent" for i in (0, 1, 7)})
        # A thruster behind the knee, blowing down along the leg.
        p.box((0, -0.78, -0.75), (1.3, 0.8, 0.95), "frame", 0.14)
        p.armor([rect_ring(1.1, 0.7, -0.75, -1.3, 0.14, -1.35), rect_ring(1.45, 1.0, -0.7, -1.6, 0.2, -0.7),
                 rect_ring(1.0, 0.7, -0.6, -1.15, 0.14, 0.1)], "dark", 1.5, 0.07, calm=0.85)
        bell(p, (0, -1.0, -1.25), (0, -0.2, -1), 0.5, 1.2)
        for x in (-0.5, 0.5):
            p.pipe([(x, -0.75, -0.3), (x * 1.5, -0.95, -0.9), (x * 1.2, -0.55, -1.9), (x * 0.7, -0.4, -2.9)], 0.09, "recess", 6, ribs=1, steps=4)
        p.lathe((0, 0, lo + 0.05), (0, 0, -long + 0.05), [(0, 0.52), (0.06, 0.62), (0.2, 0.62), (0.26, 0.5, "recess"), (0.35, 0.5)], "steel", 20)
        p.mark((0, 5, -2.15), (0, -1, 0), (0, 0, 1), 0.9, 0.23, "stripes")
        p.mark((0, 5, 0.0), (0, -1, 0), (0, 0, 1), 0.6, 0.3, "danger")


def foot(p, pair):
    """A bearing shoe: a round pad, three blunt claws out and a spade behind."""
    ankle, turn = JOINTS[pair][2:]
    with p.at((ankle[0], ankle[1], 0), (0, 0, turn)):
        drum(p, 0.62, ankle[2], 0.5, 0)
        for s in (1, -1):
            p.box((s * 0.5, 0, 0.9), (0.26, 0.9, 0.9), "frame", 0.08)
        p.armor([ngon(1.42, 0.12, 8), ngon(1.42, 0.45, 8), ngon(0.95, 0.88, 8)], "dark", 1.4, 0.07, calm=0.9, extra=0.2)
        p.lathe((0, 0, 0.02), (0, 0, 0.2), [(0, 1.15), (0.04, 1.25), (0.18, 1.25)], "recess", 24)
        for a, far in ((0, 2.5), (58, 2.25), (-58, 2.25)):
            with p.at(rot=(0, 0, a)):
                p.armor([rect_ring(0.6, 0.95, far, 0.95, 0.16, 0.06), rect_ring(0.58, 0.95, far - 0.05, 0.95, 0.16, 0.5),
                         rect_ring(0.42, 0.75, far - 0.85, 0.7, 0.12, 1.02)], "armor", 1.6, 0.07, calm=0.95, extra=0.15,
                        mats={(0, 0): "dark", (1, 0): "accent" if a == 0 else "armor"})
                p.box((0, 1.7, 0.07), (0.55, 1.1, 0.13), "recess", 0.04)
        p.armor([rect_ring(0.9, 0.5, -0.95, -2.1, 0.12, 0.05), rect_ring(0.9, 0.5, -0.9, -2.0, 0.12, 0.42),
                 rect_ring(0.6, 0.4, -0.7, -1.3, 0.1, 0.95)], "bone", 1.5, 0.06, calm=0.95, extra=0.1)
        for s in (1, -1):
            ram(p, (s * 0.55, -1.2, 0.75), (s * 0.42, -0.35, 1.45), 0.13)
            ram(p, (s * 0.6, 1.1, 0.8), (s * 0.42, 0.35, 1.45), 0.13)


def build_parts():
    parts = [pelvis()]
    for side, letter in ((1, "R"), (-1, "L")):
        parts.append(mirrored(skirt_side, f"trestle/skirt_side_{letter}", (2.0, 0, 9.2), "trestle/pelvis", side))
        for pair, (hip, knee, ankle, _) in JOINTS.items():
            above = "trestle/pelvis"
            for build, pivot in ((thigh, hip), (shin, knee), (foot, ankle)):
                name = f"trestle/{build.__name__}_{pair}_{letter}"
                parts.append(mirrored(lambda p, build=build, pair=pair: build(p, pair), name, pivot, above, side))
                above = name
    return parts
