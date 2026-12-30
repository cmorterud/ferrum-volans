"""Cinder: slim, charcoal and burnt through, a furnace that walks. Its chest and shoulders and arms are laid with six-sided
tiles, and they are shut while it is whole. The more of it is gone, the wider they stand open, and the fire shows.

Its legs are long and plain, and its coat is four plates with a scorched hem. It has a low helm that is swept back, and three
upright slots in place of a face. In each hand it has a long knife, and holds it low.

The pieces are called by their items in crates/mech-sim/src/parts.rs: `misericords` are the knives, and the head, torso,
arms, legs, engines and shoulders are `cresset`, `athanor`, `brands`, `ashwalk`, `flue` and `brazier`. The tiles of its chest
are sewn into one coat (`scale0` and so on, as those of the crucible). Those of a shoulder and a forearm hang in three rows,
each on a hinge of its own (`eave` and `tile`), which crates/mech-art/src/knives.rs has too.
"""

import math
import random

from mathutils import Matrix, Vector

from ammonite import both
from kit import Part, V, basis, mirrored, normal_of
from marlin import drum, jet, rivets, slots
from plates import blade, hand as plated_hand, shell, tasset

# The ground is this far under where the standard mech has it.
DEEP = -1.3
HIP, KNEE, ANKLE, TOE = V(1.25, 0, 8.7), V(1.42, 0.2, 4.15), V(1.6, -0.12, DEEP + 1.15), V(1.6, 1.32, DEEP + 0.42)
SHOULDER, ARM, ELBOW, WRIST = V(1.9, -0.1, 13.05), V(3.4, -0.1, 13.0), V(3.75, -0.15, 9.75), V(3.9, 0.05, 6.75)
# Where the engines hang, and the way they blow.
SIDE = V(0.8, -1.65, 11.6)
NOZZLE = V(0.1, -0.42, -1).normalized()
# The way a knife points out of a fist whose arm hangs down.
POINTS = V(0.05, 0.8, -0.6).normalized()
FIST = WRIST + V(0, 0.02, -1.02)
# The rows of tiles of a shoulder and of a forearm: where each is hinged.
EAVES = (V(2.55, -0.1, 14.75), V(3.35, -0.1, 14.3), V(4.05, -0.1, 13.55))
TILES = (0.02, 0.3, 0.58)


def tile(p, at, out, down, w, long, mat="armor"):
    """A six-sided tile that hangs from the middle of its upper edge, scorched behind."""
    out, down = Vector(out).normalized(), Vector(down).normalized()
    x = down.cross(out).normalized()
    out = x.cross(down).normalized()
    q = lambda a, o, d: Vector(at) + x * a + out * o + down * d
    poly = [q(-w * 0.42, 0, 0), q(w * 0.42, 0, 0), q(w * 0.5, 0.05, long * 0.5), q(w * 0.22, 0.09, long), q(-w * 0.22, 0.09, long), q(-w * 0.5, 0.05, long * 0.5)]
    p.loft([[v - out * 0.15 for v in poly], poly], "burnt")
    face = poly if normal_of(poly).dot(out) > 0 else poly[::-1]
    p.plate(face, mat, 0.09, 0.02, 0.04)
    c = q(0, 0, long * 0.46)
    mid = [c + (v - c) * 0.56 + out * 0.09 for v in face]
    p.plate(mid, "dark" if mat == "armor" else "armor", 0.05, 0.0, 0.03)


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    shell(p, (0, 0, 7.6), (0, 0, 9.6), [(0, 0.55, 0.42, 0.5, 0.1), (0.4, 1.45, 0.7, 0.74, 0.16), (0.75, 2.05, 0.82, 0.84, 0.14), (1, 1.7, 0.72, 0.72, 0.1)], "dark")
    shell(p, (0, 0.82, 6.5), (0, 0.86, 9.65), [(0, 0.12, 0.05, 0.14, 0.03), (0.35, 0.62, 0.14, 0.2, 0.12), (0.8, 0.95, 0.2, 0.26, 0.18), (1, 0.7, 0.1, 0.26, 0.1)], "armor", cuts=(0.45,), tech=0)
    for k in range(3):
        z = 9.42 + 0.2 * k
        with p.at(scale=(1.3, 0.95, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.18), [(0, 0.8, "recess"), (0.03, 0.98), (0.15, 0.98), (0.18, 0.8, "recess")], "steel" if k == 1 else "frame", 28)

    def side(_):
        drum(p, (0.55, 0, 8.7), (1.3, 0, 8.7), 0.62)
        p.pipe([(0.5, -0.68, 9.35), (0.98, -0.88, 9.0), (1.1, -0.6, 8.2)], 0.08, "recess", ribs=1)
        p.piston((0.5, 0.66, 9.2), (1.08, 0.6, 8.0), 0.085)
    both(p, side)


def skirt(p, at, tip, wide, up, cut):
    """A plate of the coat. Something has eaten into its hem, and the edge there is burnt."""
    at, tip, up = Vector(at), Vector(tip), Vector(up).normalized()
    d = tip - at
    along = d.normalized().cross(up).normalized()
    p.cyl(at - along * wide * 0.4, at + along * wide * 0.4, 0.13, "frame", 12)
    tasset(p, at, tip, wide * 0.76, wide, "armor", up, thick=0.11, cuts=cut, point=0.24)
    q = lambda t, s, o=0.13: at + d * t + along * s * wide + up * o
    # A second, shorter layer, bolted on.
    shell(p, q(0.06, 0), q(0.62, 0), [(0, wide * 0.5, 0.06, 0.1, 0.04, 0, 0.06), (0.6, wide * 0.66, 0.07, 0.1, 0.07, 0, 0.08), (1, wide * 0.3, 0.05, 0.1, 0.03, 0, 0.05)], "armor", up=up, tech=0, lip=0.04)
    for s in (0.24, -0.24):
        rivets(p, q(0.12, s, 0.18), q(0.36, s * 1.1, 0.2), 3, up, 0.045)
    for t, s, w in ((0.7, 0.2, 0.22), (0.78, -0.16, 0.2), (0.86, 0.04, 0.16)):
        a = q(t, s)
        p.beam(a, a + d.normalized() * 0.34, w * wide, 0.06, "burnt", 0.02, up=up)


def skirt_front(p):
    skirt(p, (1.15, 0.72, 9.75), (1.75, 1.35, 5.4), 1.05, (0.5, 1, 0.12), (0.55,))
    p.mark((1.62, 6, 7.35), (0, -1, 0), (0, 0, 1), 0.72, 0.72, "fish")


def skirt_side(p):
    skirt(p, (1.55, 0.0, 9.75), (2.45, -0.05, 4.7), 1.15, (1, 0.05, 0.16), (0.52,))


def skirt_rear(p):
    skirt(p, (0.85, -0.82, 9.75), (1.35, -1.9, 3.0), 1.35, (0.4, -1, 0.14), (0.35, 0.66))
    p.piston((0.85, -0.6, 9.4), (1.05, -1.05, 7.8), 0.07)


def thigh(p):
    n = lambda t: HIP.lerp(KNEE, t)
    p.joint((0.7, 0, 8.7), (1.85, 0, 8.7), 0.66)
    p.cyl(HIP, KNEE, 0.36, "frame", 14)
    shell(p, n(0.05), n(0.88), [(0, 1.2, 0.74, 0.66, 0.05), (0.3, 1.5, 0.86, 0.74, 0.12), (0.75, 1.2, 0.7, 0.56, 0.1), (1, 0.95, 0.54, 0.45, 0.05)], "dark", cuts=(0.4,))
    shell(p, n(0.12) + V(0.03, 0.74, 0), n(0.84) + V(0.0, 0.66, 0), [(0, 0.56, 0.1, 0.2, 0.06), (0.4, 1.02, 0.15, 0.24, 0.14), (0.85, 0.74, 0.1, 0.22, 0.08), (1, 0.3, 0.06, 0.2, 0.04)], "armor", tech=0, cuts=(0.6,))
    shell(p, n(0.2) + V(0.72, -0.05, 0), n(0.86) + V(0.58, -0.05, 0), [(0, 0.5, 0.09, 0.18, 0.03), (0.35, 0.86, 0.13, 0.18, 0.06), (1, 0.4, 0.07, 0.18, 0.02)], "armor", up=(1, -0.05, 0), tech=0)
    slots(p, n(0.3) + V(0, -0.84, 0), n(0.62) + V(0, -0.74, 0), 6, 0.6, (0, -0.5, 1), (1, 0, 0), "burnt", 0.12)
    p.joint(KNEE - V(0.6, 0, 0), KNEE + V(0.6, 0, 0), 0.5)
    for s in (0.26, -0.26):
        p.piston(KNEE + V(s, -0.58, 1.6), KNEE + V(s, -0.5, 0.2), 0.1)


def shin(p):
    a, b = ANKLE.lerp(KNEE, 0.04), ANKLE.lerp(KNEE, 0.94)
    n = lambda t: a.lerp(b, t)
    shell(p, a, b, [(0, 1.05, 0.52, 0.62, 0.12, 0.05), (0.2, 0.9, 0.44, 0.54, 0.14, 0.05), (0.62, 1.32, 0.66, 0.98, 0.22, 0.1), (0.85, 1.32, 0.7, 0.84, 0.22, 0.08), (1, 1.1, 0.56, 0.56, 0.14, 0)], "armor", cuts=(0.24, 0.56))
    # The greave is in three tiles, one over the other.
    for t0, t1, w in ((0.04, 0.42, 0.72), (0.32, 0.7, 0.9), (0.6, 0.94, 0.94)):
        shell(p, n(t1) + V(0, 0.72, 0), n(t0) + V(0, 0.7, 0), [(0, w * 0.7, 0.08, 0.2, 0.05, 0, 0.08), (0.4, w, 0.14, 0.24, 0.1, 0, 0.1), (0.8, w * 0.8, 0.16, 0.24, 0.12, 0, 0.1), (1, w * 0.3, 0.1, 0.24, 0.06, 0, 0.05)], "armor", up=(0, 1, 0), tech=0, lip=0.05)
    slots(p, n(0.5) + V(0, -0.98, 0), n(0.8) + V(0, -0.94, 0), 5, 0.66, (0, -0.4, 1), (1, 0, 0))
    for s in (0.26, -0.26):
        jet(p, n(0.42) + V(s, -0.9, 0), (0, -0.45, -1), 0.21, 0.56)
        p.piston(n(0.07) + V(s * 1.6, -0.58, 0), n(0.4) + V(s * 1.9, -0.7, 0), 0.065)
    q = KNEE + V(0, 0.55, 0)
    shell(p, q + V(0, -0.02, -0.75), q + V(0, -0.05, 1.05), [(0, 0.4, 0.12, 0.2, 0.08), (0.42, 1.02, 0.3, 0.28, 0.18), (0.66, 0.96, 0.3, 0.28, 0.18), (1, 0.4, 0.06, 0.18, 0.04)], "armor", tech=0)
    for s in (1, -1):
        p.cyl(KNEE + V(s * 0.58, 0, 0), KNEE + V(s * 0.78, 0, 0), 0.38, "armor", 20)
        p.cyl(KNEE + V(s * 0.74, 0, 0), KNEE + V(s * 0.84, 0, 0), 0.2, "steel", 16)
    p.mark((6, -0.3, 2.2), (-1, 0, 0), (0, 0, 1), 0.5, 0.36, "number")


def foot(p):
    x, g = ANKLE.x, DEEP
    p.joint((x - 0.46, -0.12, g + 1.15), (x + 0.46, -0.12, g + 1.15), 0.42)
    shell(p, (x, -1.15, g + 0.44), (x, 1.42, g + 0.36), [(0, 0.66, 0.28, 0.42, 0, 0, 0.14), (0.5, 0.9, 0.38, 0.3, 0.05, 0, 0.18), (1, 1.06, 0.28, 0.32, 0.05, 0, 0.16)], "dark", up=(0, 0, 1))
    shell(p, (x, 0.2, g + 1.18), (x, 1.54, g + 0.62), [(0, 0.8, 0.2, 0.4, 0.1, 0, 0.14), (0.6, 1.1, 0.19, 0.38, 0.13, 0, 0.18), (1, 1.12, 0.14, 0.28, 0.1, 0, 0.16)], "armor", up=(0, 0.35, 1), tech=0)
    shell(p, (x, -0.98, g + 0.05), (x, -0.66, g + 1.5), [(0, 0.56, 0.3, 0.32, 0, 0.05, 0.1), (0.5, 0.62, 0.24, 0.3, 0, 0.1, 0.12), (1, 0.4, 0.12, 0.18, 0, 0.05, 0.08)], "armor", tech=0)


def toe(p):
    """Two long toes, for whoever runs on them."""
    x, g = TOE.x, DEEP
    drum(p, (x - 0.46, 1.32, g + 0.42), (x + 0.46, 1.32, g + 0.42), 0.24)
    for s in (1, -1):
        shell(p, (x + s * 0.28, 1.36, g + 0.34), (x + s * 0.3, 2.95, g + 0.18), [(0, 0.52, 0.32, 0.3, 0.06, 0, 0.12), (0.5, 0.54, 0.27, 0.2, 0.08, 0, 0.12), (0.9, 0.46, 0.17, 0.16, 0.05, 0, 0.09), (1, 0.36, 0.1, 0.12, 0.03, 0, 0.06)], "armor", up=(0, 0, 1), tech=0, cuts=(0.5,))


# Body ------------------------------------------------------------------------------------------
# z of the hinges, half width, half depth, how far forward, how many tiles, how long.
ROWS = ((11.55, 1.5, 1.12, 0.12, 9, 1.05), (12.3, 1.95, 1.4, 0.14, 10, 1.2), (13.1, 2.15, 1.5, 0.12, 11, 1.25), (13.8, 1.8, 1.3, 0.05, 10, 1.15))


def torso(p):
    """A fire in a cage of ribs, for the tiles to lie over."""
    for k in range(6):
        z, r = 9.85 + 0.2 * k, 0.78 - 0.1 * math.sin(math.pi * (k + 0.5) / 6)
        with p.at(scale=(1.14, 0.9, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.17), [(0, r * 0.84, "recess"), (0.03, r), (0.14, r), (0.17, r * 0.84, "recess")], "steel" if k % 3 == 1 else "frame", 24)
    prof = [(10.75, 0.85, 0.7, 0.05)] + [(z - 0.35, a * 0.82, b * 0.82, y) for z, a, b, y, *_ in ROWS] + [(13.95, 1.2, 0.85, 0.0)]
    n = 22
    p.loft([[V(a * math.cos(2 * math.pi * i / n), y + b * math.sin(2 * math.pi * i / n), z) for i in range(n)] for z, a, b, y in prof], "heat")
    for i in range(len(prof) - 1):
        for t in (0.0, 0.5):
            z, a, b, y = (prof[i][j] + (prof[i + 1][j] - prof[i][j]) * t for j in range(4))
            p.pipe([(1.03 * a * math.cos(u), y + 1.03 * b * math.sin(u), z) for u in (2 * math.pi * j / 16 for j in range(17))], 0.085, "recess", 6, steps=1)
    for k in range(12):
        u = 2 * math.pi * (k + 0.5) / 12
        p.pipe([(1.06 * a * math.cos(u), y + 1.06 * b * math.sin(u), z) for z, a, b, y in prof], 0.11, "dark", 6, steps=2)
    # The breastbone, and a plate across the shoulders that the rest hangs from.
    blade(p, [(0, 0.85, 10.6), (0, 1.36, 12.0), (0, 1.5, 13.0), (0, 1.0, 14.1)], [(0, 0.2, 0.2), (0.5, 0.42, 0.26), (1, 0.3, 0.2)], "dark")
    shell(p, (0, -0.1, 13.75), (0, -0.12, 14.55), [(0, 2.6, 0.95, 1.05, 0.1), (0.5, 1.9, 0.75, 0.85, 0.08), (1, 1.05, 0.46, 0.55)], "armor", tech=0)

    def side(_):
        p.beam((0.8, -0.1, 13.35), (1.9, -0.1, 13.1), 0.8, 0.6, "dark", 0.1)
        drum(p, (1.1, -0.1, 13.05), (2.1, -0.1, 13.05), 0.62)
        p.piston((0.5, 0.58, 9.95), (0.95, 0.66, 11.2), 0.09)
        p.pipe([(0.66, -0.32, 9.7), (0.9, -0.5, 10.4), (0.85, -0.7, 11.2)], 0.095, "recess", ribs=1)
        p.beam((0.42, -1.05, 12.3), (0.78, -1.6, 12.0), 0.46, 0.5, "frame", 0.07)
    both(p, side)
    # The spine is bare.
    for k in range(6):
        z = 10.9 + 0.5 * k
        p.box((0, -1.05 - 0.55 * math.sin(math.pi * (k + 0.6) / 6.6), z), (0.5, 0.5, 0.36), "dark" if k % 2 else "steel", 0.08)
    p.cyl((0, 0, 14.3), (0, 0.1, 14.85), 0.32, "frame", 16)
    for k in range(3):
        p.cyl((0, 0.02 + 0.03 * k, 14.42 + 0.14 * k), (0, 0.03 + 0.03 * k, 14.5 + 0.14 * k), 0.4, "steel" if k == 1 else "recess", 18)


def hinges():
    """The middle of each tile's upper edge, which way it looks out, its row, how wide it is and how long."""
    for r, (z, a, b, y, n, long) in enumerate(ROWS):
        for i in range(n):
            u = 2 * math.pi * (i + (r % 2) / 2) / n + math.pi / 2
            out = V(math.cos(u) * b, math.sin(u) * a, 0).normalized()
            yield V(a * math.cos(u), y + b * math.sin(u), z), out, r, math.pi * (a + b) / n * 1.09, long


def head(p):
    """A long, low helm, swept back. The face is two plates with a gap between them, and a slot in each."""
    k = dict(tech=0, lip=0.04)
    with p.at((0, 0.16, 14.75), rot=(-4, 0, 0)):
        p.lathe((0, 0, -0.3), (0, 0, 0.16), [(0, 0.3, "recess"), (0.14, 0.37, "frame"), (0.3, 0.3, "recess"), (0.46, 0.34)], "frame", 18)
        with p.at(scale=(1.12, 1.12, 1.12)):
            shell(p, (0, 0, 0.05), (0, -0.1, 1.45), [(0, 0.45, 0.35, 0.35, 0.1), (0.35, 0.8, 0.5, 0.55, 0.16), (0.8, 0.85, 0.5, 0.7, 0.12), (1, 0.6, 0.3, 0.5, 0.0)], "dark", **k)
            for s in (1, -1):
                shell(p, (s * 0.2, 0.3, -0.35), (s * 0.3, 0.25, 1.05), [(0, 0.1, 0.2, 0.1), (0.4, 0.34, 0.36, 0.3), (1, 0.46, 0.34, 0.3)], "armor", up=(s * 0.45, 1, 0), **k)
                # The cheeks run far back.
                shell(p, (s * 0.52, 0.35, 0.35), (s * 0.42, -1.7, 1.15), [(0, 0.2, 0.08, 0.1), (0.35, 0.6, 0.1, 0.14), (1, 0.12, 0.05, 0.08)], "armor", up=(s, 0, 0.25), **k)
                p.box((s * 0.27, 0.66, 0.62), (0.055, 0.1, 0.46), "sensor", 0.01)
                p.pipe([(s * 0.2, -0.36, 0.7), (s * 0.32, -0.55, 0.3), (s * 0.24, -0.36, -0.25)], 0.055, "recess", ribs=1)
            p.box((0, 0.6, 0.45), (0.06, 0.12, 0.88), "sensor", 0.01)
            shell(p, (0, 0.8, 1.02), (0, -1.5, 1.72), [(0, 0.36, 0.08, 0.1, 0.05), (0.2, 0.86, 0.18, 0.2, 0.1), (0.55, 0.95, 0.26, 0.4, 0.14), (1, 0.3, 0.06, 0.12, 0.03)], "armor", up=(0, 0.3, 1), inside="armor", deep=0.0, **k)
            blade(p, [(0, 0.72, 1.2), (0, -0.2, 1.58), (0, -1.5, 1.8)], [(0, 0.12, 0.08), (0.45, 0.24, 0.16), (1, 0.05, 0.06)], "dark", up=(0, 0.3, 1))
            for s in (1, -1):
                blade(p, [(s * 0.08, 0.86, 1.02), (s * 0.44, 0.58, 1.1), (s * 0.56, -0.2, 1.3)], [(0, 0.12, 0.1), (0.4, 0.16, 0.12), (1, 0.05, 0.05)], "armor", up=(0, 0.3, 1))
            # What blew out of the back of it has left its marks.
            slots(p, (0, -0.95, 1.05), (0, -0.7, 0.45), 4, 0.5, (0, -1, 0.3), (1, 0, 0), "burnt", 0.12)


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    p.joint((1.8, -0.1, 13.0), (3.8, -0.1, 13.0), 0.62)
    shell(p, (2.3, -0.1, 13.35), (3.9, -0.1, 13.1), [(0, 1.3, 0.3, 0.5, 0.06), (0.5, 1.55, 0.34, 0.6, 0.1), (1, 1.2, 0.22, 0.6, 0.06)], "dark", up=(0.2, 0, 1), tech=0)
    p.pipe([(1.9, -0.66, 13.4), (2.6, -0.95, 13.5), (3.2, -0.66, 13.2)], 0.1, "recess", ribs=1)


def upper_arm(p):
    p.cyl(ARM, ELBOW, 0.4, "frame", 14)
    n = lambda t: ARM.lerp(ELBOW, t)
    shell(p, n(0.06), n(0.84), [(0, 1.05, 0.6, 0.6), (0.4, 1.22, 0.7, 0.68), (1, 1.0, 0.58, 0.58)], "dark", up=(1, 0.4, 0), cuts=(0.55,))
    shell(p, n(0.42) + V(0.6, 0.05, 0), n(0.86) + V(0.56, 0.05, 0), [(0, 0.6, 0.12, 0.2, 0.05), (0.6, 0.86, 0.14, 0.2, 0.08), (1, 0.5, 0.08, 0.2, 0.04)], "armor", up=(1, 0.1, 0), tech=0)
    p.joint(ELBOW - V(0, 0.66, 0), ELBOW + V(0, 0.66, 0), 0.52)
    p.piston(ELBOW + V(-0.5, 0.1, 0.2), ELBOW + V(-0.62, 0.1, 1.8), 0.11)


def forearm(p):
    """A pipe with a fire in it. The tiles hang outside."""
    n = lambda t: ELBOW.lerp(WRIST, t)
    shell(p, n(-0.02), n(0.16), [(0, 0.95, 0.55, 0.5), (0.6, 1.2, 0.66, 0.62), (1, 1.1, 0.62, 0.58)], "dark", up=(1, 0.15, 0), tech=0)
    p.cyl(n(0.12), n(0.86), 0.46, "heat", 18)
    for k in range(6):
        t = 0.2 + 0.125 * k
        p.lathe(n(t - 0.018), n(t + 0.018), [(0, 0.46, "recess"), (0.0, 0.55), (0.1, 0.55), (0.1, 0.46, "recess")], "dark", 18)
    for i in range(5):
        u = 2 * math.pi * (i + 0.5) / 5
        o = V(math.cos(u) * 0.54, math.sin(u) * 0.54, 0)
        p.beam(n(0.1) + o, n(0.9) + o, 0.16, 0.12, "dark", 0.03, up=o)
    # Inside of the arm, a plain plate.
    shell(p, n(0.1) + V(-0.55, 0, 0), n(0.9) + V(-0.5, 0, 0), [(0, 0.8, 0.12, 0.2, 0.04), (0.5, 1.05, 0.16, 0.2, 0.06), (1, 0.8, 0.1, 0.2, 0.04)], "armor", up=(-1, 0, 0), tech=0)
    p.lathe(n(0.88), n(1.04), [(0, 0.5, "dark"), (0.08, 0.6, "steel"), (0.3, 0.6, "steel"), (0.4, 0.46, "recess")], "steel", 22)
    for s in (1, -1):
        drum(p, ELBOW + V(0, s * 0.62, 0), ELBOW + V(0, s * 0.84, 0), 0.4)


def tile_pivot(i):
    return ELBOW.lerp(WRIST, TILES[i]) + V(0.62, 0, 0)


def tiles(p, i):
    """A row of three round the outside of a forearm."""
    down = (WRIST - ELBOW).normalized()
    r = (0.68, 0.72, 0.66)[i]
    at = ELBOW.lerp(WRIST, TILES[i])
    for k, turn in enumerate((-72, 0, 72)):
        u = math.radians(turn + (12 if i % 2 else -8))
        o = V(math.cos(u), math.sin(u), 0)
        tile(p, at + o * r, o + V(0, 0, 0.12), down + o * 0.1, 0.98, 1.3, "accent" if (i, k) == (1, 1) else "armor")
    p.cyl(tile_pivot(i) - V(0, 0.5, 0), tile_pivot(i) + V(0, 0.5, 0), 0.08, "frame", 10)


def hand(p):
    plated_hand(p, WRIST + V(0, 0, -0.16), (0.0, 0.05, -1), (-1, 0.0, 0), 1.0, 78, back="armor", thumb=-1)
    tile(p, WRIST + V(0.5, 0.05, -0.1), (1, 0, 0.1), (0.1, 0, -1), 0.95, 1.25)


# Shoulders -------------------------------------------------------------------------------------
def rack(p):
    """What glows under the tiles of a shoulder: a drum full of embers with four mouths behind."""
    a, b = V(2.35, -0.1, 14.35), V(4.2, -0.1, 12.95)
    p.cyl(a, b, 0.66, "heat", 20)
    d = (b - a).normalized()
    B = basis(d)
    for k in range(5):
        c = a.lerp(b, 0.06 + 0.22 * k)
        p.lathe(c - d * 0.07, c + d * 0.07, [(0, 0.64, "recess"), (0.0, 0.76), (0.14, 0.76), (0.14, 0.64, "recess")], "dark", 20)
    for i in range(7):
        t = 2 * math.pi * i / 7
        o = B @ V(math.cos(t), math.sin(t), 0)
        p.beam(a + o * 0.73, b + o * 0.73, 0.18, 0.12, "dark", 0.03, up=o)
    shell(p, a - d * 0.35, a + d * 0.2, [(0, 1.5, 0.7, 0.7), (0.6, 1.7, 0.8, 0.8), (1, 1.6, 0.76, 0.76)], "dark", tech=0)
    for k in range(4):
        q = a.lerp(b, 0.2 + 0.2 * k) + V(0, -0.72, 0.1)
        p.lathe(q, q + V(0, -0.62, 0.4), [(0, 0.2, "steel"), (0.1, 0.24, "dark"), (0.5, 0.24, "dark"), (0.54, 0.28, "steel"), (0.72, 0.28, "steel"), (0.74, 0.19, "recess"), (0.4, 0.17, "recess"), (0.38, 0.01, "heat")], "dark", 14)


def eave(p, i):
    """A row of tiles over a shoulder, from its front to its back."""
    at = EAVES[i]
    steep = math.radians((18, 40, 66)[i])
    down, up = V(math.cos(steep), 0, -math.sin(steep)), V(math.sin(steep), 0, math.cos(steep))
    n = (3, 4, 4)[i]
    half = (1.0, 1.32, 1.35)[i]
    for k in range(n):
        s = (k + 0.5) / n * 2 - 1
        o = (up + V(0, s * 0.62, 0)).normalized()
        # Those at the ends hang lower, round the shoulder.
        q = at + V(0, s * half * 1.12, 0) - up * (0.34 * s * s)
        tile(p, q, o, down + V(0, s * 0.16, -0.12 * s * s), half * 2.55 / n, (1.5, 1.6, 1.7)[i], "accent" if (i, k) == (1, 1) else "armor")
    p.cyl(at - V(0, half * 0.9, 0), at + V(0, half * 0.9, 0), 0.1, "frame", 10)
    p.beam(at - up * 0.1, at - up * 0.75 + down * 0.1, 0.3, 0.3, "frame", 0.05, up=(0, 1, 0))


# Engines ---------------------------------------------------------------------------------------
def engine(p):
    """A flue: one long pipe on each side of the spine, burnt blue at the end."""
    at = SIDE
    p.beam(at + V(-0.2, 0.6, 0.4), at + V(0, 0.05, 0.3), 0.7, 0.6, "frame", 0.08)
    top, low = at - NOZZLE * 2.3, at + NOZZLE * 2.0
    p.lathe(top, low, [(0, 0.24, "steel"), (0.1, 0.4, "steel"), (0.4, 0.42, "steel"), (0.44, 0.52, "armor"), (1.7, 0.58, "armor"), (1.74, 0.5, "recess"), (1.95, 0.5, "recess"), (2.0, 0.6, "armor"), (2.9, 0.6, "armor"),
                       (2.95, 0.66, "steel"), (3.15, 0.66, "steel"), (3.2, 0.58, "burnt"), (3.9, 0.74, "burnt"), (4.3, 0.84, "burnt"), (4.3, 0.75, "burnt"), (3.8, 0.6, "burnt"), (3.4, 0.42, "burnt"), (3.35, 0.26, "heat"), (3.33, 0.02)], "armor", 28)
    B = basis(NOZZLE)
    for i in range(8):
        t = 2 * math.pi * i / 8
        out = B @ V(math.cos(t), math.sin(t), 0)
        p.beam(top + NOZZLE * 0.75 + out * 0.55, top + NOZZLE * 1.4 + out * 0.57, 0.1, 0.1, "recess", 0.01, up=out)
        p.beam(top + NOZZLE * 3.35 + out * 0.63, top + NOZZLE * 4.1 + out * 0.8, 0.1, 0.08, "steel", 0.02, up=out)
    p.pipe([at + V(-0.2, 0.55, 0.8), at + V(0.1, 0.2, 1.6), top + V(0, 0.1, -0.2)], 0.1, "recess", ribs=1)


# The knives ------------------------------------------------------------------------------------
def knife(p):
    """A long straight one with a single edge, that has been in the fire up to the hilt."""
    d = POINTS
    x = V(1, 0, 0)
    edge = d.cross(x).normalized()
    if edge.z > 0:
        edge = -edge
    with p.at(FIST, base=Matrix((x, d, x.cross(d))).transposed()):
        w = 1 if x.cross(d).dot(edge) > 0 else -1
        p.lathe((0, -1.0, 0), (0, 0.75, 0), [(0, 0.12, "steel"), (0.05, 0.22, "steel"), (0.25, 0.22, "steel"), (0.3, 0.15)] + [(0.36 + 0.12 * i, 0.15 + 0.022 * (i % 2)) for i in range(10)] + [(1.6, 0.17), (1.75, 0.2)], "frame", 14)
        p.box((0, 0.82, 0.05 * w), (0.38, 0.26, 1.2), "dark", 0.07)
        p.box((0, 0.98, 0.0), (0.26, 0.14, 0.66), "steel", 0.03)

        def cut(y, back, front, thick):
            """The back is as thick as it gets, and in front it is ground to nothing."""
            half = [(back, thick * 0.7), (back + 0.05, thick), (front - 0.3, thick * 0.85), (front, 0.01)]
            return [V(a, y, z * w) for z, a in half] + [V(-a, y, z * w) for z, a in reversed(half)]
        span = [cut(1.02, -0.32, 0.36, 0.12), cut(1.5, -0.4, 0.46, 0.14), cut(4.4, -0.38, 0.55, 0.12), cut(6.0, -0.32, 0.55, 0.1), cut(7.4, 0.3, 0.42, 0.02)]
        k = len(span[0])
        faces = [(j * k + i, j * k + (i + 1) % k, (j + 1) * k + (i + 1) % k, (j + 1) * k + i) for j in range(len(span) - 1) for i in range(k)]
        ends = [tuple(range(k)), tuple(range((len(span) - 1) * k, len(span) * k))]
        p.add([q for r in span for q in r], faces + ends, ["chrome" if i in (2, 3, 4) else "steel" for _ in range(len(span) - 1) for i in range(k)] + ["steel", "steel"], 0.45)
        # A groove down it, still hot.
        for s in (1, -1):
            p.beam((s * 0.125, 1.4, -0.12 * w), (s * 0.105, 5.7, -0.08 * w), 0.04, 0.13, "recess", 0.01, up=(0, 0, 1))
            p.beam((s * 0.14, 1.5, -0.12 * w), (s * 0.12, 5.6, -0.08 * w), 0.04, 0.06, "heat", 0.01, up=(0, 0, 1))


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "ashwalk": [(skirt_front, (1.15, 0.72, 9.75), "pelvis"), (skirt_side, (1.55, 0, 9.75), "pelvis"), (skirt_rear, (0.85, -0.82, 9.75), "pelvis"),
                (thigh, HIP, "pelvis"), (shin, KNEE, "thigh"), (foot, ANKLE, "shin"), (toe, TOE, "foot")],
    "brands": [(shoulder, SHOULDER, "torso"), (upper_arm, ARM, "shoulder"), (forearm, ELBOW, "upper_arm"), (hand, WRIST, "forearm")],
    "brazier": [(rack, (2.4, -0.1, 13.9), "torso")],
    "flue": [(engine, SIDE, "torso")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part)
        part.finish()
        parts.append(part)

    one("ashwalk/pelvis", (0, 0, 9.0), None, pelvis)
    one("athanor/torso", (0, 0, 9.9), "pelvis", torso)
    one("cresset/head", (0, 0.15, 14.7), "torso", head)
    for n, (at, out, row, w, long) in enumerate(hinges()):
        mat = "accent" if row == 2 and n % 4 == 0 else "armor"
        one(f"athanor/scale{n}", at, "athanor/torso", lambda p: tile(p, at, out + V(0, 0, 0.09), V(0, 0, -1) + out * 0.09, w, long, mat))
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                if parent in own:
                    above = f"{item}/{parent}_{letter}"
                else:
                    above = "ashwalk/pelvis" if parent == "pelvis" else "torso"
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        for i in range(3):
            parts.append(mirrored(lambda p, i=i: tiles(p, i), f"brands/tile{i}_{letter}", tile_pivot(i), f"brands/forearm_{letter}", side))
            parts.append(mirrored(lambda p, i=i: eave(p, i), f"brazier/eave{i}_{letter}", EAVES[i], f"brazier/rack_{letter}", side))
        parts.append(mirrored(knife, f"misericords/knife_{letter}", WRIST, "hand_" + letter, side))
    return parts
