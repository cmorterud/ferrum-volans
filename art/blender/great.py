"""Weapons that take both hands, by their ids in crates/mech-sim/src/parts.rs.

`great` is the gun itself, built round its bore: that runs along +y through the origin, and is at AXIS
on the mech. Each fist closes round a post beside it, at GRIPS. The joints are in
crates/mech-art/src/mech.rs, which has the same numbers.
"""

import math

from kit import Part, V, rect_ring
from mech import quad

# Where the bore runs past the mech, and where the fists are from there: right, then left.
AXIS = (2.5, 1.7, 9.3)
GRIPS = ((1.55, 0.35, -0.45), (-1.5, 3.1, -0.35))
# The jaws open from here.
HINGE = 5.3


def post(p, at, side):
    """A handle that stands on an arm from under the gun, so that a fist comes down over it."""
    x, y, z = at
    p.cyl((x, y, z - 0.62), (x, y, z + 0.5), 0.17, "recess", 14)
    for i in range(4):
        p.cyl((x, y, z - 0.4 + i * 0.22), (x, y, z - 0.32 + i * 0.22), 0.2, "steel", 14)
    p.box((x, y, z - 0.72), (0.56, 0.7, 0.26), "frame", 0.06)
    p.beam((x, y, z - 0.74), (side * 0.5, y - 0.1, -0.95), 0.6, 0.3, "frame", 0.07)
    # A guard in front of the knuckles.
    p.beam((x, y + 0.3, z - 0.72), (x + side * 0.05, y + 0.98, z - 0.35), 0.62, 0.14, "dark", 0.04)
    p.beam((x + side * 0.05, y + 0.96, z - 0.42), (x + side * 0.05, y + 0.98, z + 0.45), 0.66, 0.14, "armor", 0.04)


def solstice(p):
    """A furnace with a barrel on it: the light is made at the back, squeezed in the middle by glowing
    rings, and let out between two jaws that open."""
    # The furnace, armored like the mech that carries it.
    p.armor([rect_ring(1.1, 1.0, 2.5, -0.5, 0.25, -1.2), rect_ring(1.95, 1.8, 3.0, -1.0, 0.5, -0.55),
             rect_ring(1.95, 1.8, 3.0, -1.0, 0.5, 0.5), rect_ring(1.15, 1.0, 2.6, -0.6, 0.28, 1.2)],
            "dark", 1.4, 0.08, mats={(0, 2): "armor", (0, 6): "armor", (1, 2): "armor", (1, 6): "armor", (2, 2): "bone",
                                     (2, 6): "bone", (2, 0): "accent"})
    p.box((0, 1.0, 1.24), (0.66, 2.7, 0.2), "accent", 0.06)
    # Two cells burn beside it, behind bars.
    for s in (1, -1):
        for z in (0.36, -0.3):
            p.lathe((s * 0.92, -0.9, z), (s * 0.92, -2.25, z),
                    [(0, 0.26, "steel"), (0.08, 0.34, "steel"), (0.22, 0.34, "dark"), (0.3, 0.27, "sensor"), (0.72, 0.27, "steel"),
                     (0.8, 0.34, "dark"), (1.1, 0.34, "steel"), (1.26, 0.26, "steel"), (1.35, 0.1)], "dark", 16)
    p.lathe((0, -0.8, 0), (0, -2.0, 0), [(0, 0.5), (0.1, 0.78, "dark"), (0.5, 0.78, "accent"), (0.62, 0.7, "steel"), (0.9, 0.66, "burnt"),
            (1.2, 0.5, "recess"), (1.0, 0.1)], "dark", 24)
    # The rings that squeeze it. They light up as it charges.
    p.lathe((0, 2.8, 0), (0, 5.6, 0), [(0, 0.85), (0.1, 0.98), (0.45, 0.98, "recess"), (0.5, 0.74, "heat"), (0.78, 0.74, "recess"),
            (0.83, 1.06, "armor"), (1.2, 1.06, "recess"), (1.25, 0.74, "heat"), (1.53, 0.74, "recess"), (1.58, 1.06, "armor"),
            (1.95, 1.06, "recess"), (2.0, 0.74, "heat"), (2.28, 0.74, "recess"), (2.33, 1.0, "dark"), (2.7, 0.94, "dark"), (2.8, 0.7)],
            "steel", 30)
    for i in range(12):
        t = math.radians(i * 30 + 15)
        out = V(math.cos(t), 0, math.sin(t))
        p.beam(out * 1.0 + V(0, 3.2, 0), out * 1.02 + V(0, 5.3, 0), 0.13, 0.14, "frame", 0.02, up=out)
    # The barrel, and the lens at the end of it.
    p.lathe((0, 5.4, 0), (0, 10.9, 0), [(0, 0.72), (0.2, 0.72, "dark"), (0.5, 0.56, "steel"), (4.5, 0.5, "steel"), (4.6, 0.68, "dark"),
            (4.75, 0.82, "bone"), (5.2, 0.86, "accent"), (5.35, 0.86, "steel"), (5.5, 0.8, "recess"), (5.5, 0.62, "recess"),
            (4.9, 0.5, "heat"), (4.8, 0.05, "heat")], "steel", 28)
    for i in range(9):
        y = 6.1 + i * 0.42
        p.lathe((0, y, 0), (0, y + 0.2, 0), [(0, 0.5), (0.04, 0.64), (0.16, 0.64), (0.2, 0.5)], "heat" if i % 3 == 1 else "dark", 20)
    # Rams that push the jaws apart.
    for s in (1, -1):
        for up in (1, -1):
            p.piston((s * 0.62, 5.0, up * 0.55), (s * 0.42, 7.4, up * 0.72), 0.12, 0.6)
        # Cooling fins like gills along each flank.
        for i in range(7):
            p.box((s * 1.02, 0.2 + i * 0.34, 0.02), (0.22, 0.1, 0.86), "steel", 0.02, rot=(0, 0, s * 18))
        p.pipe([(s * 0.55, -1.0, -0.9), (s * 1.0, 0.6, -1.12), (s * 0.95, 2.4, -1.05), (s * 0.6, 3.6, -0.95)], 0.13, "recess", ribs=1)
    p.pipe([(0.3, -1.0, 1.0), (0.78, 0.6, 1.28), (0.72, 2.6, 1.18), (0.4, 3.7, 1.0)], 0.1, "accent")
    p.pipe([(-0.3, -1.0, 1.0), (-0.78, 0.6, 1.28), (-0.72, 2.6, 1.18), (-0.4, 3.7, 1.0)], 0.1, "recess", ribs=1)
    # A sight as big as a car.
    p.box((-0.52, 1.7, 1.52), (0.5, 1.7, 0.5), "dark", 0.09)
    p.cyl((-0.52, 2.5, 1.52), (-0.52, 2.72, 1.52), 0.2, "sensor", 16)
    p.box((-0.52, 0.9, 1.52), (0.58, 0.3, 0.58), "armor", 0.06)
    for at, side in zip(GRIPS, (1, -1)):
        post(p, at, side)
    p.greebles(quad((0.4, 2.5, -1.22), (0.4, -0.4, -1.22), (-0.4, -0.4, -1.22), (-0.4, 2.5, -1.22)), 9, hmax=0.14, smax=0.5)
    p.mark((4, 1.9, 0.78), (-1, 0, 0), (0, 0, 1), 1.5, 0.36, "name")
    p.mark((-4, 1.9, 0.78), (1, 0, 0), (0, 0, 1), 1.5, 0.36, "code")
    p.mark((0, 0.3, 6), (0, 0, -1), (0, 1, 0), 0.8, 0.24, "stripes")


def jaw(p, turn):
    """Half of the barrel's armor: a long prow with a burning seam on its inner side."""
    with p.at(rot=(0, turn, 0)):
        for wide, y0, y1, z0, z1, mat in ((1.7, HINGE - 0.1, 8.2, 0.78, 1.26, "armor"), (1.36, 8.28, 10.6, 0.8, 1.2, "dark"),
                                          (1.05, 10.68, 12.7, 0.82, 1.12, "bone")):
            half, step = wide / 2, 0.04
            # A roof with two sloping sides, so that the pair of them makes a six-sided barrel.
            for s in (1, -1):
                p.beam((s * half * 0.86, y0, z0 - 0.12), (s * (half * 0.86 - step), y1, z0 - 0.12), 0.24, 0.5, mat, 0.05,
                       up=V(s * 0.75, 0, 0.66))
            p.beam((0, y0, z1 - 0.12), (0, y1, z1 - 0.18), wide * 0.72, 0.3, mat, 0.07)
            p.beam((0, y0 + 0.1, z0), (0, y1 - 0.1, z0), wide * 0.8, 0.24, "recess", 0.04)
        p.beam((0, HINGE + 0.4, 0.68), (0, 12.3, 0.68), 0.16, 0.1, "heat", 0.01)
        p.box((0, 9.4, 1.24), (0.5, 1.5, 0.14), "accent", 0.04)
        p.joint((-0.6, HINGE, 0.95), (0.6, HINGE, 0.95), 0.26)
        for i in range(5):
            p.box((0, 6.0 + i * 0.36, 1.32), (0.8, 0.12, 0.14), "steel", 0.02)
        p.box((0, 12.62, 0.92), (0.8, 0.36, 0.5), "dark", 0.06)


def build_parts():
    gun = Part("solstice/great", AXIS, "torso")
    with gun.at(AXIS):
        solstice(gun)
    parts = [gun]
    for i, turn in enumerate((0, 180)):
        side = 1 if turn == 0 else -1
        part = Part(f"solstice/jaw{i}", (AXIS[0], AXIS[1] + HINGE, AXIS[2] + 0.95 * side), "solstice/great")
        with part.at(AXIS):
            jaw(part, turn)
        parts.append(part)
    for part in parts:
        part.finish()
    return parts
