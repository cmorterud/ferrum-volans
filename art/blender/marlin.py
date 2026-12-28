"""Marlin: tall and narrow, and most of it is the gun. The rifle is longer than the mech: a slim body with a thumb of a
stock, and ahead of that two rails like the bill of the fish clamp a thick dark barrel, which ends in a brake.

Glossy navy plates over a black frame, pale edges, pale knees like spear heads, a helm with one slit of light under a long
brow. It stands a meter taller than the standard mech and is a third narrower, so its joints are its own.

The pieces are called by their items in crates/mech-sim/src/parts.rs, all of them `marlin_` and what they are. How it holds
the rifle is in crates/mech-art/src/holds.rs, which has GRIP, HOLDS and HINGE too.
"""

import math
import random

from mathutils import Vector

from ammonite import both
from kit import Part, V, basis, mirrored
from plates import blade, hand as plated_hand, shell, tasset

HIP, KNEE, ANKLE, TOE = V(1.2, 0, 10.35), V(1.38, 0.15, 5.85), V(1.55, -0.12, 1.15), V(1.55, 1.32, 0.42)
WAIST = 11.55
SHOULDER, ARM, ELBOW, WRIST = V(1.55, -0.1, 15.1), V(2.5, -0.1, 15.0), V(2.6, -0.1, 11.75), V(2.65, 0.05, 8.6)
NECK = V(0, 0.12, 16.55)
# The engines hang close together from the shoulder blades, and these are the leaves of their nozzles.
SIDE, LEAVES = V(0.92, -1.95, 14.0), 5
NOZZLE = V(0.06, -0.3, -1).normalized()
# The rifle. Its middle is where the right fist closes, it points ahead, and up is up.
GRIP = V(1.85, 1.5, 12.7)
HOLDS = (V(0.0, 0.0, -0.95), V(0.0, 3.9, -0.95))
STOCK, BODY, HINGE, RAILS, END = -4.3, 6.9, 7.3, 15.7, 16.5


def rivets(p, a, b, n, up, r=0.04):
    """A row of small bolts from a to b."""
    for k in range(n):
        p.bolt(Vector(a).lerp(Vector(b), (k + 0.5) / n), up, r)


def slots(p, a, b, n, wide, up, along, mat="burnt", deep=0.22):
    """Cooling slats from a to b, each `wide` across."""
    a, b, along = Vector(a), Vector(b), Vector(along).normalized()
    for k in range(n):
        q = a.lerp(b, (k + 0.5) / n)
        p.beam(q - along * wide / 2, q + along * wide / 2, 0.06, deep, mat, 0.015, up=up)


def drum(p, a, b, r):
    """A bearing that plates hide most of: a drum with a groove."""
    l = (Vector(b) - Vector(a)).length
    p.lathe(a, b, [(0, r * 0.5, "recess"), (0.01, r * 0.62, "steel"), (0, r * 0.9, "steel"), (0.06, r, "frame"), (l * 0.42, r, "recess"), (l * 0.44, r * 0.92, "recess"),
                   (l * 0.56, r * 0.92, "recess"), (l * 0.58, r, "frame"), (l - 0.06, r, "steel"), (l, r * 0.9, "steel"), (l - 0.01, r * 0.62, "recess"), (l, r * 0.5)], "frame", 18)


def jet(p, at, way, r, length):
    """A small bell with a hot lining."""
    at, way = Vector(at), Vector(way).normalized()
    p.lathe(at, at + way * length, [(0, r * 0.6, "frame"), (0.06, r * 0.8, "steel"), (length * 0.3, r * 0.82, "steel"), (length * 0.34, r * 0.74, "burnt"), (length * 0.7, r * 0.92, "burnt"),
                                    (length, r, "burnt"), (length * 0.97, r * 0.88, "burnt"), (length * 0.5, r * 0.6, "burnt"), (length * 0.3, r * 0.3, "heat"), (length * 0.28, 0.01)], "burnt", 18)


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    shell(p, (0, 0, 9.1), (0, 0, 11.1), [(0, 0.55, 0.42, 0.5, 0.12), (0.4, 1.35, 0.72, 0.75, 0.18), (0.75, 1.95, 0.82, 0.85, 0.15), (1, 1.6, 0.7, 0.7, 0.1)], "dark")
    # The keel in front runs down to a point between the thighs.
    shell(p, (0, 0.82, 7.3), (0, 0.95, 11.2), [(0, 0.12, 0.05, 0.16, 0.03), (0.35, 0.6, 0.16, 0.26, 0.16), (0.8, 0.86, 0.2, 0.28, 0.2), (1, 0.62, 0.1, 0.28, 0.1)], "armor", rim="bone", cuts=(0.62,), tech=0)
    blade(p, [(0, 1.2, 8.4), (0, 1.36, 9.8), (0, 1.26, 10.8)], [(0, 0.05, 0.05), (0.5, 0.14, 0.09), (1, 0.05, 0.05)], "accent")
    shell(p, (0, -0.8, 8.5), (0, -0.92, 11.1), [(0, 0.2, 0.16, 0.08, 0, 0.03), (0.5, 0.75, 0.26, 0.2, 0, 0.12), (1, 0.7, 0.26, 0.12, 0, 0.06)], "armor", rim="bone", tech=0)
    for k in range(4):
        z = 10.98 + 0.17 * k
        p.lathe((0, 0, z), (0, 0, z + 0.15), [(0, 0.66, "recess"), (0.03, 0.8), (0.12, 0.8), (0.15, 0.66, "recess")], "steel" if k == 1 else "frame", 24)

    def side(_):
        drum(p, (0.5, 0, 10.35), (1.25, 0, 10.35), 0.62)
        p.pipe([(0.5, -0.68, 10.95), (0.98, -0.85, 10.6), (1.1, -0.55, 9.85)], 0.075, "recess", ribs=1)
        p.pipe([(0.38, -0.72, 10.95), (0.82, -0.98, 10.5), (0.95, -0.7, 9.7)], 0.055, "steel")
        p.piston((0.48, 0.66, 10.8), (1.05, 0.6, 9.7), 0.08)
        rivets(p, (0.26, 1.12, 9.0), (0.34, 1.18, 10.7), 6, (0.35, 1, 0), 0.03)
        # What the hip plates hang from.
        p.box((0.98, 0, 11.0), (0.5, 1.1, 0.24), "frame", 0.05)
    both(p, side)


def skirt_front(p):
    p.box((0.75, 0.75, 10.95), (0.5, 0.3, 0.24), "steel", 0.04)
    tasset(p, (0.78, 0.8, 11.1), (1.2, 1.3, 8.0), 0.68, 0.84, "armor", (0.45, 1, 0.1), rim="bone", thick=0.1, cuts=(0.4,), point=0.3)
    p.mark((1.0, 5, 9.6), (0, -1, 0), (0, 0, 1), 0.42, 0.2, "small")


def skirt_side(p):
    """The longest of them, a blade that goes down to the knee."""
    p.box((1.45, 0, 10.95), (0.4, 0.8, 0.26), "steel", 0.05)
    drum(p, (1.45, -0.42, 10.95), (1.45, 0.42, 10.95), 0.2)
    tasset(p, (1.45, 0, 11.15), (2.22, -0.3, 6.5), 1.05, 1.2, "armor", (1, 0, 0.2), rim="bone", thick=0.11, cuts=(0.3, 0.62), point=0.32)
    # A long slot in it, with cooling plates that look out.
    d = (V(2.22, -0.3, 6.5) - V(1.45, 0, 11.15))
    at = lambda t: V(1.45, 0, 11.15) + d * t + V(0.13, 0, 0.02)
    p.beam(at(0.36), at(0.57), 0.3, 0.06, "recess", 0.01, up=(1, 0, 0.17))
    slots(p, at(0.37) + V(0.02, 0, 0), at(0.56) + V(0.02, 0, 0), 7, 0.26, (1, 0, -0.4), (0, 1, 0), deep=0.1)
    for y in (-0.3, 0.3):
        p.piston((1.4, y, 10.8), (1.72, y, 9.4), 0.07)
    rivets(p, at(0.08) + V(0.02, 0.32, 0), at(0.28) + V(0.03, 0.36, 0), 4, (1, 0, 0.17))
    rivets(p, at(0.08) + V(0.02, -0.32, 0), at(0.28) + V(0.03, -0.36, 0), 4, (1, 0, 0.17))


def skirt_rear(p):
    p.box((0.75, -0.8, 10.95), (0.5, 0.3, 0.24), "steel", 0.04)
    tasset(p, (0.78, -0.82, 11.1), (1.2, -1.6, 7.5), 0.85, 1.0, "armor", (0.3, -1, 0.1), rim="bone", thick=0.1, cuts=(0.4,), point=0.3)
    p.piston((0.72, -0.62, 10.6), (0.92, -0.95, 9.3), 0.07)


def thigh(p):
    n = lambda t: HIP.lerp(KNEE, t)
    p.joint((0.7, 0, 10.35), (1.75, 0, 10.35), 0.64)
    p.cyl(HIP, KNEE, 0.36, "frame", 14)
    shell(p, n(0.05), n(0.87), [(0, 1.2, 0.74, 0.66, 0.05), (0.3, 1.5, 0.86, 0.72, 0.12), (0.75, 1.15, 0.68, 0.54, 0.1), (1, 0.94, 0.54, 0.43, 0.05)], "dark", cuts=(0.36, 0.72))
    # One long plate over the front of it, and a narrow one outside.
    shell(p, n(0.12) + V(0.05, 0.72, 0), n(0.7) + V(0.02, 0.64, 0), [(0, 0.5, 0.1, 0.2, 0.06), (0.4, 0.96, 0.14, 0.26, 0.12), (1, 0.4, 0.08, 0.2, 0.05)], "armor", rim="bone", tech=0, cuts=(0.52,))
    shell(p, n(0.2) + V(0.72, -0.05, 0), n(0.76) + V(0.56, -0.05, 0), [(0, 0.4, 0.08, 0.2, 0.03), (0.35, 0.74, 0.1, 0.2, 0.05), (1, 0.28, 0.06, 0.2, 0.02)], "armor", up=(1, -0.05, 0), tech=0)
    slots(p, n(0.34) + V(0.84, -0.05, 0), n(0.52) + V(0.76, -0.05, 0), 6, 0.36, (0.6, 0, 1), (0, 1, 0), "dark", 0.1)
    # Hoses down the back of it.
    for x in (-0.22, 0.02):
        p.pipe([n(0.1) + V(x, -0.72, 0), n(0.4) + V(x * 1.2, -0.86, 0), n(0.72) + V(x, -0.66, 0), n(0.9) + V(x, -0.42, 0)], 0.07, "recess", ribs=1)
    p.joint(KNEE - V(0.6, 0, 0), KNEE + V(0.6, 0, 0), 0.5)
    for s in (0.26, -0.26):
        p.piston(KNEE + V(s, -0.58, 1.6), KNEE + V(s, -0.5, 0.2), 0.1)
    rivets(p, n(0.42) + V(0.3, 0.88, 0), n(0.62) + V(0.24, 0.8, 0), 4, (0.3, 1, 0), 0.03)


def shin(p):
    a, b = ANKLE.lerp(KNEE, 0.04), ANKLE.lerp(KNEE, 0.94)
    n = lambda t: a.lerp(b, t)
    # It swells high at the calf and is thin as a wrist over the foot.
    shell(p, a, b, [(0, 1.12, 0.56, 0.66, 0.16, 0.05), (0.18, 0.88, 0.45, 0.55, 0.18, 0.05), (0.62, 1.36, 0.66, 1.0, 0.28, 0.1), (0.84, 1.34, 0.7, 0.86, 0.28, 0.08), (1, 1.08, 0.55, 0.55, 0.18, 0)], "armor", cuts=(0.19, 0.5), bands=((0.05, 0.1, "bone"),))
    # A fin outside, that stands off behind.
    shell(p, n(0.26) + V(0.5, -0.4, 0), n(1.06) + V(0.8, -0.6, 0), [(0, 0.24, 0.09, 0.16, 0.03), (0.45, 1.0, 0.13, 0.18, 0.07), (0.8, 0.88, 0.13, 0.18, 0.07), (1, 0.28, 0.06, 0.12, 0.02)], "armor", up=(1, -0.28, 0), tech=0.3, rim="bone")
    # The calf opens to the back round two small jets.
    slots(p, n(0.5) + V(0, -0.98, 0), n(0.8) + V(0, -0.94, 0), 7, 0.66, (0, -0.4, 1), (1, 0, 0))
    for s in (0.27, -0.27):
        jet(p, n(0.42) + V(s, -0.92, 0), (0, -0.45, -1), 0.22, 0.56)
        p.piston(n(0.07) + V(s * 1.6, -0.6, 0), n(0.4) + V(s * 1.9, -0.72, 0), 0.07)
    # The knee, all of one piece with the guard under it: a spear head, pale, as long as the shin is wide three times over.
    q = KNEE + V(0, 0.56, 0)
    shell(p, q + V(0, -0.02, -2.5), q + V(0, -0.1, 1.45), [(0, 0.1, 0.05, 0.2, 0.05), (0.35, 0.66, 0.24, 0.3, 0.17), (0.62, 0.98, 0.32, 0.3, 0.25), (0.75, 0.94, 0.32, 0.3, 0.26), (1, 0.16, 0.04, 0.2, 0.04)], "bone", tech=0, cuts=(0.56,))
    blade(p, [q + V(0, 0.42, -1.5), q + V(0, 0.6, -0.1), q + V(0, 0.32, 0.95)], [(0, 0.05, 0.05), (0.5, 0.15, 0.09), (1, 0.05, 0.05)], "accent")
    for s in (1, -1):
        rivets(p, q + V(s * 0.3, 0.32, -0.55), q + V(s * 0.38, 0.36, 0.25), 3, (s * 0.5, 1, 0), 0.03)
        p.cyl(KNEE + V(s * 0.58, 0, 0), KNEE + V(s * 0.78, 0, 0), 0.36, "armor", 20)
        p.cyl(KNEE + V(s * 0.74, 0, 0), KNEE + V(s * 0.83, 0, 0), 0.2, "steel", 16)
    p.mark((6, -0.35, 2.9), (-1, 0, 0), (0, 0, 1), 0.5, 0.36, "number")


def foot(p):
    p.joint((1.1, -0.12, 1.15), (2.0, -0.12, 1.15), 0.42)
    shell(p, (1.55, -1.15, 0.44), (1.55, 1.42, 0.36), [(0, 0.66, 0.26, 0.4, 0, 0, 0.14), (0.5, 0.86, 0.36, 0.28, 0.05, 0, 0.18), (1, 1.05, 0.26, 0.3, 0.05, 0, 0.16)], "dark", up=(0, 0, 1))
    shell(p, (1.55, 0.25, 1.12), (1.55, 1.52, 0.62), [(0, 0.8, 0.2, 0.4, 0.12, 0, 0.14), (0.6, 1.08, 0.19, 0.38, 0.14, 0, 0.18), (1, 1.1, 0.14, 0.28, 0.11, 0, 0.16)], "armor", up=(0, 0.35, 1), rim="bone", tech=0)
    # A spur of a heel.
    shell(p, (1.55, -1.0, 0.15), (1.55, -0.66, 1.55), [(0, 0.5, 0.26, 0.4, 0, 0.12, 0.12), (0.5, 0.62, 0.24, 0.32, 0, 0.12, 0.13), (1, 0.38, 0.13, 0.18, 0, 0.05, 0.08)], "armor", tech=0, rim="bone")
    for s in (0.32, -0.32):
        p.piston((1.55 + s, 0.35, 1.0), (1.55 + s, -0.1, 1.75), 0.06)


def toe(p):
    """Long, and drawn out to a point."""
    drum(p, (1.12, 1.32, 0.42), (1.98, 1.32, 0.42), 0.23)
    shell(p, (1.55, 1.36, 0.32), (1.55, 3.55, 0.15), [(0, 1.04, 0.32, 0.3, 0.1, 0, 0.16), (0.35, 0.94, 0.28, 0.2, 0.1, 0, 0.15), (0.8, 0.56, 0.15, 0.14, 0.06, 0, 0.08), (1, 0.14, 0.05, 0.1, 0.02, 0, 0.03)], "armor", up=(0, 0, 1), tech=0, cuts=(0.42,))
    blade(p, [(1.55, 1.7, 0.72), (1.55, 2.5, 0.6), (1.55, 3.4, 0.3)], [(0, 0.12, 0.07), (0.4, 0.16, 0.08), (1, 0.05, 0.05)], "bone", up=(0, 0, 1))


# Body ------------------------------------------------------------------------------------------
def torso(p):
    # A waist like a wrist: bellows, with hoses and rams round it.
    for k in range(7):
        z, r = 11.4 + 0.19 * k, 0.72 - 0.12 * math.sin(math.pi * (k + 0.5) / 7)
        with p.at(scale=(1.12, 0.88, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.16), [(0, r * 0.84, "recess"), (0.03, r), (0.13, r), (0.16, r * 0.84, "recess")], "steel" if k % 3 == 1 else "frame", 24)
    shell(p, (0, 0, 12.4), (0, -0.1, 16.15), [(0, 1.15, 0.62, 0.62), (0.35, 2.05, 0.82, 0.88), (0.8, 2.75, 0.86, 1.05), (1, 1.6, 0.46, 0.72)], "dark")
    # Between the breastplates there is a dark spine of ribs, and one lens in it.
    for k in range(9):
        z = 12.75 + 0.33 * k
        w = 0.34 + 0.1 * math.sin(math.pi * k / 8)
        p.beam((-w / 2, 0.86 + 0.16 * math.sin(math.pi * k / 8), z), (w / 2, 0.86 + 0.16 * math.sin(math.pi * k / 8), z), 0.2, 0.26, "steel" if k % 4 == 2 else "frame", 0.04, up=(0, 0, 1))
    p.lathe((0, 0.9, 14.9), (0, 1.32, 14.95), [(0, 0.26, "steel"), (0.3, 0.26, "steel"), (0.38, 0.2, "steel"), (0.4, 0.17, "recess"), (0.3, 0.15, "sensor"), (0.32, 0.02, "sensor")], "steel", 18)

    def side(s):
        # Two long plates like folded fins, from the waist up to the collar.
        shell(p, (0.4, 0.44, 12.35), (0.64, 0.32, 15.95), [(0, 0.45, 0.3, 0.28, 0.04), (0.42, 0.98, 0.5, 0.36, 0.06), (0.75, 1.24, 0.52, 0.36, 0.06), (1, 0.7, 0.24, 0.36, 0.03)], "armor", up=(0.5, 1, 0), rim="bone", cuts=(0.36,))
        # A thinner one laid over it, high, with its edge toward the middle.
        shell(p, (0.66, 0.84, 13.3), (0.86, 0.6, 16.0), [(0, 0.1, 0.05, 0.2, 0.02), (0.5, 0.74, 0.16, 0.3, 0.05), (0.8, 0.86, 0.16, 0.3, 0.05), (1, 0.5, 0.08, 0.2, 0.03)], "armor", up=(0.55, 1, 0.1), rim="bone", tech=0, cuts=(0.62,))
        # Ribs show at the side.
        slots(p, (1.02, 0.12, 12.9), (1.32, 0.12, 14.1), 6, 0.95, (0.4, 0, 1), (0, 1, 0), "dark", 0.2)
        drum(p, (0.95, -0.1, 15.1), (1.75, -0.1, 15.1), 0.6)
        # The collar: a low wing beside the neck.
        shell(p, (0.5, -0.15, 15.75), (0.92, -0.36, 16.95), [(0, 0.86, 0.66, 0.55), (0.7, 0.46, 0.56, 0.5), (1, 0.12, 0.3, 0.32)], "armor", up=(0.35, 1, 0), rim="bone", tech=0)
        p.piston((0.5, 0.62, 11.6), (0.92, 0.62, 12.9), 0.085)
        p.pipe([(0.66, -0.3, 11.3), (0.86, -0.4, 12.0), (0.8, -0.5, 12.7)], 0.09, "recess", ribs=1)
        p.pipe([(0.45, -0.52, 11.3), (0.62, -0.68, 12.0), (0.55, -0.7, 12.8)], 0.07, "steel")
        rivets(p, (0.42, 0.98, 13.1), (0.36, 1.02, 14.9), 7, (-0.3, 1, 0), 0.03)
        # What the engines hang from.
        p.beam((0.5, -0.9, 14.9), (0.95, -1.7, 14.7), 0.5, 0.5, "frame", 0.07)
        p.piston((0.4, -1.0, 13.2), (0.85, -1.55, 13.9), 0.09)
    both(p, side)
    # Its back is one long scale after another.
    for k, (z0, z1, w) in enumerate(((12.3, 13.7, 1.0), (13.35, 14.8, 1.45), (14.45, 16.2, 1.3))):
        shell(p, (0, -0.92 - 0.04 * k, z0), (0, -0.98 - 0.06 * k, z1), [(0, w * 0.5, 0.3, 0.12, 0, 0.05), (0.5, w, 0.3, 0.22, 0, 0.14), (1, w * 0.75, 0.3, 0.12, 0, 0.05)], "armor", rim="bone" if k == 2 else None, tech=0)
    p.cyl((0, 0, 15.8), (0, 0.1, 16.7), 0.3, "frame", 16)
    for k in range(3):
        p.cyl((0, 0.03 + 0.03 * k, 16.12 + 0.17 * k), (0, 0.04 + 0.03 * k, 16.22 + 0.17 * k), 0.37, "steel" if k == 1 else "recess", 18)
    for s in (1, -1):
        p.pipe([(s * 0.24, -0.22, 15.8), (s * 0.4, -0.38, 16.3), (s * 0.22, -0.2, 16.75)], 0.055, "recess", ribs=1)
    p.mark((-0.95, 6, 14.2), (0.1, -1, 0), (0, 0, 1), 0.46, 0.32, "number")
    p.mark((0, -6, 13.95), (0, 1, 0), (0, 0, 1), 0.86, 0.2, "name")


def head(p):
    """A narrow helm under a brow that runs far out behind, and one slit of light from temple to temple."""
    k = dict(tech=0, lip=0.03)
    with p.at(NECK, scale=(0.88, 1, 1.04)):
        p.lathe((0, 0, -0.3), (0, 0, 0.12), [(0, 0.32, "recess"), (0.14, 0.38, "frame"), (0.3, 0.32, "recess"), (0.42, 0.34)], "frame", 18)
        shell(p, (0, 0.08, 0.0), (0, 0.0, 1.2), [(0, 0.42, 0.4, 0.36, 0.1), (0.5, 0.7, 0.58, 0.52, 0.2), (1, 0.78, 0.54, 0.62, 0.2)], "dark", **k)
        # The jaw comes to a point, and there are gills along it.
        shell(p, (0, 0.26, -0.16), (0, 0.32, 0.78), [(0, 0.22, 0.24, 0.16, 0.1), (0.5, 0.56, 0.36, 0.22, 0.2), (1, 0.76, 0.34, 0.26, 0.2)], "armor", inside="armor", deep=0.0, **k)
        for s in (1, -1):
            for i in range(4):
                p.box((s * (0.38 + 0.02 * i), 0.36 - 0.13 * i, 0.42 + 0.03 * i), (0.05, 0.05, 0.34), "recess", 0.01, rot=(18, 0, s * -14))
            p.beam((s * 0.1, 0.8, 0.2), (s * 0.16, 0.86, 0.6), 0.035, 0.05, "recess", 0.008, up=(0, 1, 0))
        # The slit, in six straight pieces round the front.
        for i in range(6):
            u0, u1 = -1 + i / 3, -1 + (i + 1) / 3
            a, b = V(u0 * 0.39, 0.86 - 0.26 * u0 * u0, 0.93), V(u1 * 0.39, 0.86 - 0.26 * u1 * u1, 0.93)
            p.beam(a, b, 0.07, 0.12, "sensor", 0.01, up=(0, 1, 0))
            for z in (0.075, -0.075):
                p.beam(a + V(0, 0.01, z), b + V(0, 0.01, z), 0.06, 0.16, "dark", 0.01, up=(0, 1, 0))
        # The brow and the crown in one, from over the slit back to a tip behind the neck.
        shell(p, (0, 0.92, 1.12), (0, -2.3, 1.5), [(0, 0.3, 0.07, 0.1, 0.03), (0.12, 0.8, 0.2, 0.18, 0.1), (0.38, 0.92, 0.44, 0.42, 0.18), (0.68, 0.64, 0.3, 0.3, 0.11), (1, 0.08, 0.04, 0.08)], "armor", up=(0, 0.3, 1), inside="armor", deep=0.0, cuts=(0.46,), **k)
        blade(p, [(0, 0.62, 1.55), (0, -0.25, 1.86), (0, -1.6, 1.66)], [(0, 0.05, 0.07), (0.4, 0.1, 0.16), (1, 0.03, 0.04)], "bone", up=(0, 0, 1))
        for s in (1, -1):
            # A cheek plate, and a disc at the ear.
            shell(p, (s * 0.4, 0.34, 0.24), (s * 0.44, -0.7, 1.1), [(0, 0.1, 0.05, 0.07), (0.4, 0.52, 0.09, 0.12), (1, 0.12, 0.04, 0.07)], "bone", up=(s, 0, 0.1), inside="bone", deep=0.0, **k)
            p.lathe((s * 0.36, -0.06, 0.92), (s * 0.56, -0.06, 0.92), [(0, 0.2, "armor"), (0.1, 0.2, "steel"), (0.14, 0.14, "dark"), (0.16, 0.08, "steel"), (0.2, 0.06, "steel")], "armor", 18)
            p.pipe([(s * 0.16, -0.4, 0.6), (s * 0.26, -0.52, 0.2), (s * 0.22, -0.32, -0.25)], 0.045, "recess", ribs=1)


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    """A leaf that lies over the joint, and one more under it."""
    drum(p, (1.45, -0.1, 15.1), (2.7, -0.1, 15.02), 0.48)
    shell(p, (1.25, -0.1, 16.2), (3.35, -0.1, 13.75), [(0, 1.0, 0.18, 0.3, 0.04), (0.35, 1.72, 0.32, 0.34, 0.13), (0.62, 1.7, 0.32, 0.34, 0.15), (1, 0.3, 0.06, 0.16, 0.02)], "armor", up=(0.7, 0, 1), rim="bone", cuts=(0.5,))
    shell(p, (1.7, -0.1, 15.3), (3.05, -0.1, 13.35), [(0, 1.1, 0.12, 0.2, 0.03), (0.5, 1.4, 0.16, 0.24, 0.07), (1, 0.4, 0.05, 0.14, 0.02)], "dark", up=(0.75, 0, 1), tech=0)
    blade(p, [(1.55, -0.1, 16.2), (2.55, -0.1, 15.5), (3.3, -0.1, 14.05)], [(0, 0.06, 0.06), (0.45, 0.17, 0.09), (1, 0.04, 0.05)], "bone", up=(0.7, 0, 1))
    for s in (1, -1):
        rivets(p, (1.95, -0.1 + s * 0.62, 15.72), (2.75, -0.1 + s * 0.6, 14.85), 5, (0.7, 0, 1), 0.03)
        p.piston((1.75, -0.1 + s * 0.45, 15.2), (2.6, -0.1 + s * 0.42, 14.6), 0.06)
    p.mark((4.8, -0.1, 17.6), (-0.7, 0, -1), (-1, 0, 0.8), 0.85, 0.85, "fish")


def upper_arm(p):
    n = lambda t: ARM.lerp(ELBOW, t)
    p.cyl(ARM, ELBOW, 0.32, "frame", 14)
    shell(p, n(0.05), n(0.83), [(0, 0.92, 0.52, 0.52), (0.35, 1.06, 0.58, 0.56), (1, 0.8, 0.44, 0.44)], "dark", up=(1, 0.4, 0), cuts=(0.36, 0.7))
    shell(p, n(0.28) + V(0.5, 0.05, 0), n(0.8) + V(0.42, 0.05, 0), [(0, 0.5, 0.09, 0.16, 0.04), (0.5, 0.56, 0.1, 0.16, 0.05), (1, 0.16, 0.05, 0.14, 0.02)], "armor", up=(1, 0.1, 0), tech=0, rim="bone")
    p.joint(ELBOW - V(0, 0.55, 0), ELBOW + V(0, 0.55, 0), 0.44)
    p.piston(ELBOW + V(-0.42, 0.08, 0.15), ELBOW + V(-0.52, 0.08, 1.7), 0.085)
    p.pipe([n(0.1) + V(-0.4, -0.35, 0), n(0.5) + V(-0.5, -0.42, 0), n(0.92) + V(-0.35, -0.42, 0)], 0.055, "recess", ribs=1)


def forearm(p):
    n = lambda t: ELBOW.lerp(WRIST, t)
    p.cyl(ELBOW, WRIST, 0.28, "frame", 14)
    shell(p, n(0.05), n(0.97), [(0, 0.88, 0.5, 0.42, 0.08), (0.3, 1.24, 0.66, 0.55, 0.15), (0.8, 0.92, 0.5, 0.45, 0.13), (1, 1.1, 0.58, 0.52, 0.11)], "armor", up=(1, 0.15, 0), cuts=(0.42, 0.8), bands=((0.87, 0.94, "bone"),))
    # A fin along the outside, that ends in a point past the elbow.
    shell(p, n(0.72) + V(0.52, 0, 0), n(-0.3) + V(0.74, -0.05, 0), [(0, 0.18, 0.06, 0.2, 0.03), (0.4, 0.62, 0.12, 0.22, 0.09), (0.7, 0.56, 0.11, 0.2, 0.08), (1, 0.08, 0.04, 0.08, 0.01)], "bone", up=(1, 0.1, 0), tech=0, rim="accent")
    slots(p, n(0.3) + V(-0.54, 0, 0), n(0.62) + V(-0.46, 0, 0), 6, 0.46, (-0.4, 0, 1), (0, 1, 0), "dark", 0.12)
    for s in (1, -1):
        p.piston(n(0.72) + V(0, s * 0.42, 0), n(1.0) + V(0, s * 0.24, 0), 0.06)
        p.cyl(ELBOW + V(0, s * 0.52, 0), ELBOW + V(0, s * 0.66, 0), 0.3, "armor", 20)
        p.cyl(ELBOW + V(0, s * 0.63, 0), ELBOW + V(0, s * 0.71, 0), 0.15, "steel", 14)
    p.lathe(n(0.9), n(1.04), [(0, 0.38, "dark"), (0.1, 0.44, "steel"), (0.28, 0.44, "steel"), (0.34, 0.35, "recess")], "steel", 22)
    p.mark((9, 0, 9.9), (-1, 0, 0), (0, 0, 1), 0.55, 0.15, "code")


def hand(p):
    """A fist, with room in it for a handle that stands up through it."""
    plated_hand(p, WRIST + V(0, 0, -0.2), (0.03, 0.12, -1), (-1, 0.0, 0), 0.98, 66, back="armor", thumb=-1)


# Engines ---------------------------------------------------------------------------------------
def engine(p):
    """Two slim ones side by side, long as its thighs."""
    at = SIDE
    top, low = at - NOZZLE * 1.7, at + NOZZLE * 2.2
    p.beam(at + V(-0.2, 0.75, 0.6), at + V(0, 0.1, 0.4), 0.6, 0.6, "frame", 0.08)
    p.lathe(top, low, [(0, 0.12, "steel"), (0.05, 0.3, "steel"), (0.3, 0.44, "bone"), (0.6, 0.55, "armor"), (1.35, 0.62, "armor"), (1.4, 0.54, "recess"), (1.55, 0.54, "recess"), (1.6, 0.64, "bone"), (1.85, 0.64, "bone"), (1.9, 0.6, "armor"),
                       (2.9, 0.55, "armor"), (2.95, 0.48, "steel"), (3.2, 0.48, "steel"), (3.25, 0.44, "burnt"), (3.9, 0.52, "burnt"), (3.95, 0.48, "burnt"), (3.6, 0.38, "burnt"), (3.3, 0.24, "heat"), (3.28, 0.02)], "armor", 28)
    B = basis(NOZZLE)
    for i in range(8):
        t = 2 * math.pi * (i + 0.5) / 8
        out = B @ V(math.cos(t), math.sin(t), 0)
        # Slots round the front of it that it breathes through, and pipes along the hot end.
        p.beam(top + NOZZLE * 0.7 + out * 0.57, top + NOZZLE * 1.2 + out * 0.62, 0.13, 0.05, "recess", 0.01, up=out)
        p.bolt(top + NOZZLE * 1.72 + out * 0.64, out, 0.04)
        p.cyl(top + NOZZLE * 2.85 + out * 0.54, top + NOZZLE * 3.35 + out * 0.5, 0.045, "steel", 8)
    # A leaf over the back of it, with a keel.
    shell(p, at + NOZZLE * 1.35 + V(0.05, -0.5, 0), at - NOZZLE * 1.45 + V(0, -0.36, 0), [(0, 0.16, 0.05, 0.12, 0.02), (0.4, 0.76, 0.13, 0.18, 0.09), (0.8, 0.7, 0.13, 0.18, 0.09), (1, 0.22, 0.05, 0.14, 0.02)], "armor", up=(0.1, -1, 0.1), rim="bone", tech=0, cuts=(0.5,))
    slots(p, at + NOZZLE * 0.9 + V(0.56, -0.05, 0), at - NOZZLE * 0.5 + V(0.6, -0.05, 0), 6, 0.5, (1, 0, 0.6), (0, 1, 0), deep=0.3)
    p.pipe([at + V(-0.15, 0.6, 0.9), at + V(-0.1, 0.35, 1.5), top + V(0, 0.2, -0.15)], 0.08, "recess", ribs=1)
    p.mark((at.x, at.y - 6, at.z + 0.35), (0, 1, 0), (0, 0, 1), 0.36, 0.27, "number")


def petal_pivot(i):
    t = 2 * math.pi * (i + 0.5) / LEAVES
    x = V(1, 0, 0)
    x = (x - NOZZLE * x.dot(NOZZLE)).normalized()
    out = x * math.cos(t) + NOZZLE.cross(x) * math.sin(t)
    return SIDE + NOZZLE * 2.05 + out * 0.5, out


def petal(p, i):
    at, out = petal_pivot(i)
    shell(p, at - NOZZLE * 0.1, at + NOZZLE * 0.95 - out * 0.03, [(0, 0.6, 0.045, 0.05, 0, 0, 0.03), (0.6, 0.52, 0.045, 0.05, 0, 0, 0.03), (1, 0.2, 0.03, 0.04, 0, 0, 0.02)], "burnt", up=out, tech=0, lip=0.02, inside="burnt")


# The rifle -------------------------------------------------------------------------------------
def handle(p, at, body):
    """A post under the rifle for a fist to close round, raked back, with a guard before the knuckles."""
    at = Vector(at)
    p.beam(at + V(0, 0.1, 0.42 + body), at + V(0, -0.12, -0.6), 0.3, 0.42, "dark", 0.07, up=(0, 1, 0))
    for k in range(5):
        q = at + V(0, 0.05 - 0.035 * k, 0.25 - 0.17 * k)
        p.box(q, (0.36, 0.46, 0.07), "recess", 0.02)
    p.box(at + V(0, -0.13, -0.68), (0.4, 0.56, 0.16), "steel", 0.05)
    p.pipe([at + V(0, 0.25, 0.4 + body), at + V(0, 0.78, 0.2), at + V(0, 0.72, -0.4), at + V(0, 0.15, -0.68)], 0.06, "steel")


def rifle(p):
    with p.at(GRIP):
        up = (0, 0, 1)
        L = BODY - STOCK
        # One long body, from the butt to where the rails begin. Its thumb of a stock is what one knows it by.
        shell(p, (0, STOCK, 0), (0, BODY, 0), [(0, 0.34, 0.3, 0.5, 0.02), (0.05, 0.62, 0.42, 0.78, 0.05), (0.13, 0.6, 0.36, 0.62, 0.05), (0.27, 0.46, 0.34, 0.3, 0.03), (0.4, 0.86, 0.56, 0.46, 0.06), (0.62, 0.96, 0.6, 0.5, 0.08), (0.86, 0.8, 0.48, 0.44, 0.06), (1, 0.6, 0.36, 0.36, 0.03)],
              "armor", up=up, cuts=(0.3, 0.52, 0.72, 0.9), rim="bone", tech=0.7)
        t = lambda y: (y - STOCK) / L
        # The butt: a pale shoe with a pad that gives.
        p.beam((0, STOCK - 0.1, -0.12), (0, STOCK + 0.16, -0.12), 0.5, 1.02, "bone", 0.08, up=up)
        for z in (-0.42, -0.16, 0.1):
            p.box((0, STOCK - 0.16, z), (0.42, 0.12, 0.16), "recess", 0.03)
        p.piston((0.0, STOCK + 0.6, -0.86), (0.0, -1.2, -0.42), 0.09)
        # A cheek rest over the stock.
        shell(p, (0, STOCK + 0.9, 0.5), (0, -1.0, 0.52), [(0, 0.3, 0.06, 0.16, 0.02, 0, 0.05), (0.5, 0.42, 0.1, 0.16, 0.03, 0, 0.06), (1, 0.3, 0.05, 0.16, 0.02, 0, 0.05)], "dark", up=up, tech=0)
        for s in (1, -1):
            # Pale plates let into both flanks, a line of light along each that fills as it charges, and what cools it.
            shell(p, (s * 0.42, 1.2, 0.12), (s * 0.4, 5.9, 0.08), [(0, 0.1, 0.05, 0.14, 0.02), (0.18, 0.46, 0.08, 0.16, 0.03), (0.8, 0.4, 0.08, 0.16, 0.03), (1, 0.08, 0.04, 0.14, 0.02)], "bone", up=(s, 0, 0.05), tech=0)
            p.beam((s * 0.525, 1.9, 0.12), (s * 0.505, 5.3, 0.09), 0.05, 0.12, "recess", 0.01, up=(s, 0, 0))
            p.beam((s * 0.545, 2.0, 0.12), (s * 0.525, 5.2, 0.09), 0.04, 0.055, "heat", 0.008, up=(s, 0, 0))
            slots(p, (s * 0.44, -0.4, 0.05), (s * 0.46, 1.0, 0.05), 6, 0.5, (0, -0.5, 1), (0, 0, 1), "steel", 0.16)
            rivets(p, (s * 0.38, 1.6, -0.36), (s * 0.36, 5.8, -0.33), 12, (s, 0, -0.5), 0.032)
            p.pipe([(s * 0.3, -0.7, -0.42), (s * 0.42, 0.7, -0.6), (s * 0.4, 2.2, -0.52), (s * 0.3, 3.2, -0.42)], 0.07, "recess", ribs=1)
        # The cell that feeds it, under the body ahead of the trigger.
        p.lathe((0, 0.85, -0.72), (0, 2.9, -0.72), [(0, 0.16, "steel"), (0.08, 0.26, "steel"), (0.3, 0.26, "dark"), (0.38, 0.2, "glow"), (0.62, 0.2, "glow"), (0.7, 0.27, "dark"), (1.35, 0.27, "dark"), (1.43, 0.2, "glow"), (1.67, 0.2, "glow"), (1.75, 0.27, "steel"), (1.97, 0.24, "steel"), (2.05, 0.12)], "dark", 18)
        for y in (1.05, 2.7):
            p.box((0, y, -0.55), (0.34, 0.24, 0.5), "frame", 0.04)
        # The sight: a tube as long as its forearm, on two rings.
        p.lathe((0, 0.4, 1.0), (0, 4.1, 1.0), [(0, 0.2, "recess"), (0.02, 0.25, "steel"), (0.25, 0.25, "dark"), (0.9, 0.17, "dark"), (2.5, 0.17, "dark"), (3.0, 0.27, "dark"), (3.6, 0.27, "steel"), (3.66, 0.24, "recess"), (3.6, 0.2, "sensor"), (3.68, 0.02, "sensor")], "dark", 20)
        for y in (1.5, 2.75):
            p.beam((0, y, 0.45), (0, y, 0.84), 0.24, 0.3, "steel", 0.04, up=(0, 1, 0))
            p.cyl((0, y - 0.13, 1.0), (0, y + 0.13, 1.0), 0.225, "steel", 18)
        p.box((0.24, 2.1, 1.0), (0.16, 0.2, 0.2), "steel", 0.03)
        # Where the rails hinge: a pale collar with bolts, and the works that push them apart.
        p.lathe((0, 6.55, 0), (0, 7.75, 0), [(0, 0.38, "dark"), (0.06, 0.56, "bone"), (0.4, 0.58, "bone"), (0.45, 0.44, "recess"), (0.55, 0.44, "steel"), (1.05, 0.38, "steel"), (1.2, 0.3)], "steel", 24)
        for i in range(8):
            a = math.pi * (i + 0.5) / 4
            p.bolt((0.57 * math.cos(a), 6.78, 0.57 * math.sin(a)), (math.cos(a), 0, math.sin(a)), 0.045)
        # The barrel: thick dark steel in sleeves, with coils in the gaps that light only while it charges.
        rings = [(0, 0.34), (0.3, 0.36)]
        for k in range(4):
            y = 0.6 + 1.7 * k
            rings += [(y, 0.36, "dark"), (y + 0.06, 0.4, "dark"), (y + 1.1, 0.39, "dark"), (y + 1.16, 0.3, "recess"), (y + 1.22, 0.3, "glow"), (y + 1.34, 0.3, "glow"), (y + 1.4, 0.3, "recess"), (y + 1.44, 0.36, "steel")]
        p.lathe((0, 7.6, 0), (0, END, 0), rings + [(7.5, 0.33, "steel"), (8.9, 0.31, "steel")], "steel", 20)
        # It ends in a block of a brake with ports in its flanks, no wider than what is behind it, and a small dark bore.
        for y0, y1, r in ((16.05, 16.3, 0.37), (16.36, 17.0, 0.47), (17.1, 17.3, 0.4), (17.36, 17.95, 0.45)):
            shell(p, (0, y0, 0), (0, y1, 0), [(0, r * 1.85, r * 0.92, r * 0.92, 0.0), (0.12, r * 2, r, r, 0.0), (0.88, r * 2, r, r, 0.0), (1, r * 1.8, r * 0.9, r * 0.9, 0.0)], "dark", up=up, tech=0)
        p.lathe((0, 17.9, 0), (0, 18.1, 0), [(0, 0.42, "dark"), (0.1, 0.36, "dark"), (0.16, 0.26, "dark"), (0.16, 0.19, "recess"), (-0.7, 0.17, "recess"), (-0.72, 0.1, "glow"), (-0.7, 0.01, "glow")], "dark", 20)
        for s in (1, -1):
            for y in (16.55, 16.8, 17.55, 17.78):
                p.beam((s * 0.44, y - 0.04, 0), (s * 0.44, y + 0.05, 0), 0.5, 0.09, "recess", 0.01, up=(s, 0, 0))
        handle(p, HOLDS[0], 0.25)
        handle(p, HOLDS[1], 0.25)
        p.mark((4, -1.9, 0.0), (-1, 0, 0), (0, 0, 1), 0.9, 0.22, "name")
        p.mark((-4, -1.9, 0.0), (1, 0, 0), (0, 0, 1), 0.9, 0.22, "name")
        p.mark((0, 5.5, 4), (0, 0, -1), (0, 1, 0), 0.4, 0.12, "stripes")


def rail(p, side):
    """Half of the bill: a long, thick blade that clamps the barrel, with a pale edge. It is cut off short of the muzzle."""
    with p.at(GRIP, scale=(side, 1, 1)):
        x = lambda y: 0.56 - 0.1 * (y - HINGE) / (RAILS - HINGE)
        drum(p, (0.5, HINGE, -0.28), (0.5, HINGE, 0.28), 0.19)
        shell(p, (0.56, HINGE - 0.35, 0), (0.45, RAILS, 0), [(0, 0.5, 0.13, 0.12, 0.02), (0.06, 0.9, 0.2, 0.18, 0.06), (0.45, 0.82, 0.18, 0.16, 0.06), (0.86, 0.66, 0.15, 0.14, 0.05), (1, 0.34, 0.08, 0.12, 0.02)], "armor", up=(1, 0, 0), tech=0.45, cuts=(0.24, 0.5, 0.74), sides={2: "bone", 7: "bone"})
        blade(p, [(0.76, HINGE + 0.6, 0), (0.72, 11.6, 0), (0.6, RAILS - 0.3, 0)], [(0, 0.08, 0.07), (0.3, 0.2, 0.1), (1, 0.06, 0.05)], "bone", up=(1, 0, 0))
        for y in (8.75, 11.3, 13.85):
            # The bands that keep the pair together, each half a ring.
            r = x(y) + 0.27
            for k in range(6):
                a, b = math.radians(-75 + 25 * k), math.radians(-50 + 25 * k)
                p.beam((r * math.cos(a), y, r * math.sin(a)), (r * math.cos(b), y, r * math.sin(b)), 0.5, 0.13, "bone" if y < 9 else "dark", 0.03, up=(math.cos((a + b) / 2), 0, math.sin((a + b) / 2)))
            p.bolt((r + 0.07, y, 0), (1, 0, 0), 0.05)
        p.piston((0.36, 7.0, 0.4), (x(9.8), 9.8, 0.3), 0.07)
        p.piston((0.36, 7.0, -0.4), (x(9.8), 9.8, -0.3), 0.07)


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "marlin_legs": [(skirt_front, (0.78, 0.8, 11.0), "pelvis"), (skirt_side, (1.45, 0, 10.95), "pelvis"), (skirt_rear, (0.78, -0.82, 11.0), "pelvis"),
                    (thigh, HIP, "pelvis"), (shin, KNEE, "thigh"), (foot, ANKLE, "shin"), (toe, TOE, "foot")],
    "marlin_arms": [(shoulder, SHOULDER, "torso"), (upper_arm, ARM, "shoulder"), (forearm, ELBOW, "upper_arm"), (hand, WRIST, "forearm")],
    "marlin_engines": [(engine, SIDE, "torso")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part)
        part.finish()
        parts.append(part)

    one("marlin_legs/pelvis", (0, 0, 10.65), None, pelvis)
    one("marlin_torso/torso", (0, 0, WAIST), "marlin_legs/pelvis", torso)
    one("marlin_head/head", NECK, "marlin_torso/torso", head)
    one("marlin_gun/great", GRIP, "marlin_torso/torso", rifle)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                above = f"{item}/{parent}_{letter}" if parent in own else {"pelvis": "marlin_legs/pelvis", "torso": "marlin_torso/torso"}[parent]
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        for i in range(LEAVES):
            parts.append(mirrored(lambda p, i=i: petal(p, i), f"marlin_engines/petal{i}_{letter}", petal_pivot(i)[0], f"marlin_engines/engine_{letter}", side))
        one(f"marlin_gun/rail{0 if side == 1 else 1}", GRIP + V(0.44 * side, HINGE, 0), "marlin_gun/great", lambda p, s=side: rail(p, s))
    return parts
