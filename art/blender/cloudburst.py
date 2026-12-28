"""Cloudburst: both of its arms are gatling guns, and a rack of missiles stands on each shoulder. It doesn't aim, it rains.

Sand-colored armor, few parts and all of them thick: a barrel of a chest split down the middle, a helm with three upright
slots, two drums of rounds across its back and a belt from each to the gun on that side.

The pieces are called by their items in crates/mech-sim/src/parts.rs. `cloudburst_gun` is all it shoots with: both guns, the
belts that feed them, and the racks. A gun is worn over the forearm like a sleeve, with the hand on a grip inside, so that it
can be left on the hips when the hand has to hold a blade. How arms and belts follow it is in
crates/mech-art/src/sleeves.rs, which has some of these numbers too.
"""

import math
import random

from mathutils import Vector

import mech
from ammonite import both
from kit import Part, V, basis, mirrored
from plates import hand as plated_hand, shell, tasset

ARM = V(4.3, -0.1, 12.9)
ELBOW = V(4.75, -0.1, 10.1)
WRIST = V(4.8, 0.0, 7.4)
# From here on a gun is measured along its barrels, ahead of the wrist.
BARRELS = 0.55
MUZZLE = 7.1
ROUND = 0.76        # how far each barrel is from the middle
# Where a belt leaves the drum on the back, and where it runs into a gun, from the wrist.
OUTLET = V(2.95, -2.75, 10.9)
INLET = V(-0.5, -4.75, -0.6)
LINKS = 5
LINK = 1.0
RACK = V(3.3, -0.75, 14.3)
ENGINE = V(1.25, -2.75, 14.6)
PETALS = 6


def rivets(p, a, b, n, up, r=0.045):
    """A row of small bolts from a to b."""
    for k in range(n):
        p.bolt(Vector(a).lerp(Vector(b), (k + 0.5) / n), up, r)


def around(n, r, turn=0.0):
    """n places on a circle in a plane that looks along z: the place, and the way out."""
    for i in range(n):
        t = 2 * math.pi * (i + turn) / n
        out = V(math.cos(t), math.sin(t), 0)
        yield out * r, out


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    shell(p, (0, 0, 7.35), (0, 0, 9.5), [(0, 0.9, 0.55, 0.65, 0.12), (0.4, 2.0, 0.92, 0.95, 0.18), (0.75, 2.75, 1.02, 1.05, 0.14), (1, 2.2, 0.85, 0.9, 0.1)], "dark")
    # The long plate in front, with two lamps on it.
    shell(p, (0, 0.95, 6.75), (0, 1.12, 9.55), [(0, 0.3, 0.14, 0.2, 0.06), (0.4, 0.95, 0.24, 0.32, 0.18), (0.8, 1.25, 0.28, 0.32, 0.22), (1, 0.95, 0.12, 0.32, 0.1)], "armor", rim="accent", cuts=(0.55,), tech=0)
    for s in (1, -1):
        p.box((s * 0.24, 1.5, 8.85), (0.26, 0.12, 0.24), "dark", 0.03)
        p.box((s * 0.24, 1.56, 8.85), (0.15, 0.06, 0.12), "sensor", 0.01)
    rivets(p, (-0.32, 1.42, 9.3), (0.32, 1.42, 9.3), 4, (0, 1, 0.1), 0.05)
    shell(p, (0, -0.95, 7.3), (0, -1.05, 9.45), [(0, 0.7, 0.25, 0.25, 0, 0.05), (0.5, 1.35, 0.3, 0.42, 0, 0.12), (1, 1.1, 0.25, 0.25, 0, 0.05)], "armor", rim="accent")
    for k in range(4):
        z = 9.35 + 0.19 * k
        p.lathe((0, 0, z), (0, 0, z + 0.17), [(0, 1.0), (0.04, 1.2), (0.13, 1.2), (0.17, 1.0)], "steel" if k == 1 else "frame", 26)

    def side(_):
        p.joint((0.85, 0, 8.7), (1.75, 0, 8.7), 0.82)
        p.pipe([(0.7, -0.85, 9.3), (1.35, -1.12, 8.95), (1.55, -0.7, 8.1)], 0.11, "recess", ribs=1)
        p.pipe([(0.62, 0.85, 9.35), (1.2, 1.0, 9.1), (1.5, 0.62, 8.4)], 0.08, "steel", ribs=1)
        p.piston((0.62, 0.8, 8.0), (1.5, 0.75, 7.6), 0.1)
        p.box((1.4, 0, 9.42), (0.9, 1.35, 0.36), "frame", 0.08)
    both(p, side)


def skirt_front(p):
    p.box((1.05, 1.0, 9.4), (0.75, 0.35, 0.3), "steel", 0.05)
    shell(p, (1.15, 1.18, 9.6), (1.55, 1.55, 7.2), [(0, 0.95, 0.16, 0.16, 0.05, 0, 0.1), (0.55, 1.3, 0.2, 0.18, 0.12, 0, 0.12), (1, 0.95, 0.12, 0.14, 0.06, 0, 0.1)], "armor", up=(0.25, 1, 0.1), rim="accent", tech=0)
    p.louvre([V(1.0, 1.55, 8.55), V(1.65, 1.52, 8.55), V(1.72, 1.66, 7.85), V(1.08, 1.7, 7.85)][::-1], "dark", 4, 0.1)
    rivets(p, (0.85, 1.42, 9.2), (1.6, 1.36, 9.2), 5, (0.25, 1, 0.1))


def skirt_side(p):
    p.box((2.35, 0, 9.35), (0.35, 1.1, 0.3), "steel", 0.05)
    shell(p, (2.2, 0.05, 9.85), (3.15, 0.1, 6.95), [(0, 1.55, 0.2, 0.2, 0.04, 0, 0.14), (0.12, 1.85, 0.24, 0.2, 0.08, 0, 0.16), (0.7, 2.2, 0.26, 0.2, 0.12, 0, 0.18), (1, 1.75, 0.14, 0.16, 0.06, 0, 0.14)], "armor", up=(1, 0, 0.33), rim="accent", cuts=(0.62,), tech=0.3)
    # Two cells of rounds hang on it.
    for y in (-0.42, 0.42):
        p.box((3.12, y + 0.06, 8.05), (0.42, 0.62, 0.95), "dark", 0.07, rot=(0, -18, 0))
        p.box((3.3, y + 0.06, 8.4), (0.4, 0.66, 0.16), "steel", 0.03, rot=(0, -18, 0))
    p.mark((6, 0.1, 7.35), (-1, 0, 0), (0, 0, 1), 0.95, 0.24, "small")


def skirt_rear(p):
    p.box((1.05, -1.0, 9.35), (0.75, 0.35, 0.3), "steel", 0.05)
    shell(p, (1.2, -1.1, 9.55), (1.6, -1.7, 7.0), [(0, 1.05, 0.16, 0.16, 0.05, 0, 0.1), (0.6, 1.5, 0.2, 0.18, 0.1, 0, 0.12), (1, 1.15, 0.12, 0.14, 0.05, 0, 0.1)], "armor", up=(0.3, -1, 0.15), rim="accent", tech=0.4)
    p.nozzle((1.5, -1.42, 7.2), (0, -0.35, -1), 0.32, 0.65, 6)


def thigh(p):
    hip, knee = Vector(mech.HIP), Vector(mech.KNEE)
    p.joint((1.0, 0, 8.7), (2.4, 0, 8.7), 0.84)
    p.cyl(hip, knee, 0.5, "frame", 14)
    n = lambda t: hip.lerp(knee, t)
    shell(p, n(0.05), n(0.86), [(0, 1.7, 1.0, 0.9, 0.06), (0.32, 2.1, 1.16, 0.98, 0.14), (0.75, 1.75, 0.98, 0.78, 0.12), (1, 1.4, 0.76, 0.6, 0.06)], "dark", cuts=(0.7,), tech=0.7)
    # A plate over the front and one over the outside, held off the frame by their bolts.
    shell(p, n(0.16) + V(0.05, 1.05, 0), n(0.62) + V(0, 1.02, 0), [(0, 0.9, 0.16, 0.2, 0.08), (0.5, 1.35, 0.22, 0.2, 0.16), (1, 1.05, 0.12, 0.2, 0.08)], "armor", tech=0, rim="accent")
    shell(p, n(0.18) + V(0.98, 0, 0), n(0.7) + V(0.88, 0, 0), [(0, 1.1, 0.14, 0.2, 0.04), (0.5, 1.45, 0.18, 0.2, 0.06), (1, 1.05, 0.1, 0.2, 0.03)], "armor", up=(1, 0, 0), tech=0)
    rivets(p, n(0.24) + V(1.16, -0.45, 0), n(0.24) + V(1.16, 0.45, 0), 4, (1, 0, 0), 0.055)
    rivets(p, n(0.62) + V(1.06, -0.38, 0), n(0.62) + V(1.06, 0.38, 0), 4, (1, 0, 0), 0.055)
    p.joint(knee - V(0.84, 0, 0), knee + V(0.84, 0, 0), 0.7)
    for s in (0.38, -0.38):
        p.piston(knee + V(s, -0.8, 1.7), knee + V(s, -0.7, 0.2), 0.14)
    p.pipe([n(0.1) + V(-0.75, -0.6, 0), n(0.45) + V(-0.95, -0.55, 0), n(0.85) + V(-0.7, -0.6, 0)], 0.1, "recess", ribs=1)


def shin(p):
    knee, ankle = Vector(mech.KNEE), Vector(mech.ANKLE)
    a, b = ankle.lerp(knee, 0.03), ankle.lerp(knee, 0.93)
    n = lambda t: a.lerp(b, t)
    shell(p, a, b, [(0, 1.7, 0.86, 0.95, 0.2, 0.05), (0.2, 1.38, 0.7, 0.8, 0.22, 0.05), (0.6, 1.95, 0.92, 1.3, 0.32, 0.12), (0.85, 1.85, 0.92, 1.12, 0.3, 0.1), (1, 1.45, 0.72, 0.74, 0.2, 0)], "armor", cuts=(0.2,), tech=0.7)
    # The greave, in two plates, and the outside of the calf.
    shell(p, n(0.12) + V(0, 0.84, 0), n(0.5) + V(0, 1.12, 0), [(0, 0.8, 0.2, 0.26, 0.12), (1, 1.1, 0.2, 0.3, 0.18)], "armor", tech=0, rim="accent")
    shell(p, n(0.52) + V(0, 1.12, 0), n(0.83) + V(0, 1.12, 0), [(0, 1.1, 0.2, 0.3, 0.18), (1, 0.85, 0.12, 0.3, 0.12)], "armor", tech=0)
    shell(p, n(0.3) + V(0.82, -0.35, 0), n(0.94) + V(1.02, -0.4, 0), [(0, 0.8, 0.14, 0.2, 0.05), (0.45, 1.45, 0.2, 0.2, 0.1), (1, 0.85, 0.1, 0.18, 0.04)], "dark", up=(1, -0.2, 0), tech=0.4, rim="accent")
    rivets(p, n(0.4) + V(0.97, 0.05, 0), n(0.85) + V(1.17, 0.05, 0), 6, (1, 0, 0), 0.05)
    for k in range(4):
        q = n(0.62 + 0.075 * k) + V(0, -1.4 + 0.02 * k, 0)
        p.beam(q - V(0.5, 0, 0), q + V(0.5, 0, 0), 0.09, 0.3, "burnt", 0.02, up=(0, -0.4, 1))
    for s in (0.4, -0.4):
        p.nozzle(n(0.42) + V(s, -1.2, 0), (0, -0.45, -1), 0.3, 0.7, 6)
        p.piston(n(0.08) + V(s * 1.8, -0.72, 0), n(0.36) + V(s * 2.0, -0.95, 0), 0.09)
    # The knee: a dark plate that stands high over the joint, with a hub on either side.
    q = knee + V(0, 0.8, 0)
    shell(p, q + V(0, -0.02, -1.35), q + V(0, -0.2, 1.3), [(0, 0.5, 0.2, 0.2, 0.1), (0.4, 1.35, 0.4, 0.35, 0.28), (0.62, 1.4, 0.4, 0.35, 0.3), (1, 0.6, 0.08, 0.22, 0.06)], "accent", rim="bone", tech=0)
    for s in (1, -1):
        p.cyl(knee + V(s * 0.8, 0, 0), knee + V(s * 1.04, 0, 0), 0.56, "armor", 22)
        p.cyl(knee + V(s * 1.0, 0, 0), knee + V(s * 1.12, 0, 0), 0.34, "steel", 18)
        for at, _ in around(6, 0.44):
            p.bolt(knee + V(s * 1.05, at.x, at.y), (s, 0, 0), 0.05)
    p.mark((6, -0.35, 3.7), (-1, 0, 0), (0, 0, 1), 0.85, 0.62, "number")


def foot(p):
    p.joint((1.34, -0.12, 1.15), (2.62, -0.12, 1.15), 0.56)
    shell(p, (1.98, -1.45, 0.44), (1.98, 1.42, 0.38), [(0, 1.15, 0.36, 0.4, 0, 0, 0.16), (0.5, 1.4, 0.46, 0.34, 0.04, 0, 0.2), (1, 1.7, 0.34, 0.34, 0.04, 0, 0.18)], "dark", up=(0, 0, 1))
    shell(p, (1.98, 0.25, 1.36), (1.98, 1.62, 0.76), [(0, 1.3, 0.28, 0.45, 0.12, 0, 0.16), (0.6, 1.7, 0.26, 0.42, 0.14, 0, 0.2), (1, 1.72, 0.2, 0.34, 0.1, 0, 0.18)], "armor", up=(0, 0.35, 1), rim="accent", tech=0)
    shell(p, (1.98, -1.2, 0.35), (1.98, -0.85, 1.8), [(0, 1.2, 0.34, 0.36, 0, 0.05, 0.16), (0.5, 1.1, 0.3, 0.42, 0, 0.1, 0.15), (1, 0.7, 0.16, 0.24, 0, 0.05, 0.1)], "armor", tech=0.3)
    # Plates over both ankles, open at the bottom.
    for s in (1, -1):
        shell(p, (1.98 + s * 0.78, -0.15, 0.5), (1.98 + s * 0.72, -0.12, 1.8), [(0, 1.3, 0.12, 0.14, 0.02), (0.6, 1.1, 0.14, 0.14, 0.05), (1, 0.6, 0.08, 0.12, 0.02)], "armor", up=(s, 0, 0.05), tech=0)
        p.piston((1.98 + s * 0.45, 0.62, 1.0), (1.98 + s * 0.42, 0.3, 1.8), 0.08)


def toe(p):
    p.joint((1.3, 1.32, 0.42), (2.66, 1.32, 0.42), 0.27)
    for s in (0.44, -0.44):
        shell(p, (1.98 + s, 1.4, 0.36), (1.98 + s * 0.9, 3.0, 0.22), [(0, 0.82, 0.42, 0.34, 0.06, 0, 0.14), (0.5, 0.8, 0.36, 0.24, 0.06, 0, 0.14), (0.88, 0.7, 0.22, 0.2, 0.04, 0, 0.1), (1, 0.55, 0.1, 0.15, 0.02, 0, 0.06)], "armor", up=(0, 0, 1), tech=0, rim="accent")
        p.box((1.98 + s, 1.95, 0.76), (0.34, 0.5, 0.1), "dark", 0.03)


# Body ------------------------------------------------------------------------------------------
def torso(p):
    for k in range(6):
        z, r = 9.75 + 0.2 * k, 1.02 - 0.08 * math.sin(math.pi * (k + 0.5) / 6)
        with p.at(scale=(1.15, 0.88, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.17), [(0, r * 0.86, "recess"), (0.04, r), (0.13, r), (0.17, r * 0.86, "recess")], "steel" if k % 3 == 1 else "frame", 28)
    shell(p, (0, 0, 10.4), (0, -0.1, 14.2), [(0, 2.1, 1.0, 1.0), (0.35, 3.4, 1.35, 1.35, 0.1), (0.8, 4.1, 1.32, 1.6, 0.12), (1, 2.9, 0.75, 1.15)], "dark")
    # Down the middle, between the two halves of the breastplate: the works.
    for k in range(7):
        z = 11.15 + 0.36 * k
        w = 0.66 - 0.02 * abs(k - 3)
        p.beam((-w / 2, 1.28 + 0.1 * math.sin(k / 6 * math.pi), z), (w / 2, 1.28 + 0.1 * math.sin(k / 6 * math.pi), z), 0.2, 0.34, "frame" if k % 2 else "dark", 0.04, up=(0, 0, 1))
    p.box((0, 1.52, 12.9), (0.44, 0.2, 0.7), "steel", 0.05)
    p.box((0, 1.64, 12.9), (0.2, 0.06, 0.46), "sensor", 0.02)

    def side(s):
        a, b = V(0.98, 0.72, 10.75), V(1.12, 0.5, 14.05)
        shell(p, a, b, [(0, 1.05, 0.56, 0.4, 0.02), (0.42, 1.7, 0.86, 0.5, 0.06), (0.8, 1.9, 0.8, 0.5, 0.06), (1, 1.4, 0.34, 0.5, 0.02)], "armor", up=(0.32, 1, 0), cuts=(0.42,), rim="accent", tech=0.8)
        # A second, smaller plate high on the breast, and a grille under it.
        shell(p, (1.35, 1.22, 12.75), (1.4, 0.95, 13.75), [(0, 1.15, 0.16, 0.24, 0.05), (0.6, 1.2, 0.16, 0.24, 0.05), (1, 0.9, 0.08, 0.24, 0.03)], "armor", up=(0.34, 1, 0.2), tech=0, rim="bone")
        rivets(p, (0.9, 1.52, 12.92), (1.75, 1.22, 12.92), 6, (0.34, 1, 0.1), 0.05)
        p.louvre([V(0.72, 1.44, 11.2), V(1.4, 1.22, 11.2), V(1.55, 1.44, 11.95), V(0.76, 1.68, 11.95)], "dark", 5, 0.12)
        p.joint((1.4, -0.1, 13.0), (2.75, -0.1, 13.0), 0.92)
        # A collar round the neck.
        shell(p, (0.7, 0.35, 14.0), (0.95, 0.2, 14.75), [(0, 0.95, 0.7, 0.8, 0.04), (1, 0.42, 0.6, 0.7, 0.03)], "armor", up=(0.45, 1, 0), rim="accent", tech=0)
        for k in range(4):
            z = 11.35 + 0.34 * k
            p.beam((1.85 + 0.1 * k, 0.72, z), (2.02 + 0.1 * k, 0.05, z + 0.04), 0.09, 0.2, "dark", 0.02, up=(0, 0, 1))
        p.piston((0.85, 0.95, 10.3), (1.75, 0.8, 11.5), 0.14)
        p.pipe([(1.05, -0.5, 9.9), (1.5, -0.75, 10.7), (1.8, -0.9, 11.6)], 0.14, "recess", ribs=1)
        p.pipe([(0.6, 1.25, 10.4), (0.5, 1.55, 11.0), (0.36, 1.45, 11.6)], 0.09, "steel", ribs=1)
        # Where the rack stands.
        p.beam((2.3, -0.75, 13.3), (3.1, -0.75, 14.2), 1.0, 1.1, "frame", 0.12)
        p.cyl((2.5, -0.75, 14.15), (3.9, -0.75, 14.15), 0.42, "steel", 20)
        # The drum of rounds: turned steel between two wide bands, with a hatch in its lid.
        x0, x1 = 0.12, 2.6
        p.lathe((x0, -2.75, 11.35), (x1, -2.75, 11.35),
                [(0, 1.15, "dark"), (0.06, 1.42, "armor"), (0.5, 1.46, "armor"), (0.52, 1.54, "accent"), (0.8, 1.54, "accent"), (0.82, 1.42, "dark"), (1.24, 1.42, "dark"), (1.26, 1.5, "armor"),
                 (2.05, 1.5, "armor"), (2.07, 1.56, "accent"), (2.3, 1.56, "accent"), (2.32, 1.4, "armor"), (2.44, 1.3, "armor"), (2.46, 0.95, "steel"), (2.4, 0.9, "recess"), (2.4, 0.5, "recess"), (2.52, 0.46, "steel"), (2.54, 0.1, "steel")], "armor", 36)
        for at, out in around(14, 1.43):
            q = V(x0 + 1.03, -2.75, 11.35) + V(0, at.x, at.y)
            p.beam(q - V(0.17, 0, 0), q + V(0.17, 0, 0), 0.2, 0.1, "steel", 0.03, up=V(0, out.x, out.y))
        for at, out in around(12, 1.12):
            p.bolt(V(x1 - 0.02, -2.75 + at.x, 11.35 + at.y), (1, 0, 0), 0.06)
        for at, out in around(8, 1.5, 0.5):
            p.bolt(V(x0 + 1.6, -2.75, 11.35) + V(0, at.x, at.y), V(0, out.x, out.y), 0.05)
        # The way out for the belt.
        p.box((2.72, -2.75, 10.9), (0.5, 0.95, 0.75), "dark", 0.08)
        p.box((2.94, -2.75, 10.9), (0.12, 0.78, 0.56), "steel", 0.04)
        p.beam((0.9, -1.2, 12.9), (1.25, -2.4, 13.6), 0.9, 0.75, "frame", 0.1)
    both(p, side)
    p.box((0, -1.85, 11.4), (2.6, 1.3, 1.9), "dark", 0.15)
    p.box((0, -2.75, 11.35), (0.2, 3.2, 3.2), "frame", 0.5)
    shell(p, (0, -1.45, 12.5), (0, -1.35, 14.4), [(0, 1.9, 0.5, 0.45, 0, 0.05), (0.5, 2.6, 0.5, 0.5, 0, 0.12), (1, 1.6, 0.4, 0.3, 0, 0.05)], "armor", rim="accent", tech=0.8)
    p.cyl((0, 0.2, 13.6), (0, 0.35, 14.5), 0.55, "frame", 18)
    for s in (1, -1):
        p.pipe([(s * 0.4, 0.55, 13.9), (s * 0.58, 0.72, 14.2), (s * 0.35, 0.5, 14.6)], 0.09, "recess", ribs=1)
    p.mark((-1.35, 6, 13.2), (0.0, -1, 0), (0, 0, 1), 0.6, 0.42, "number")
    p.mark((1.2, -8, 11.3), (0, 1, 0), (0, 0, 1), 0.95, 0.24, "small")


def head(p):
    """A low, blunt helm. Three upright slots, and a light deep in each."""
    k = dict(tech=0, lip=0.04)
    with p.at((0, 0.35, 14.45)):
        p.lathe((0, 0, -0.3), (0, 0, 0.2), [(0, 0.5, "recess"), (0.2, 0.62, "frame"), (0.38, 0.5, "recess"), (0.5, 0.55)], "frame", 20)
        shell(p, (0, 0, 0.0), (0, -0.1, 1.35), [(0, 0.98, 0.6, 0.62, 0.04), (0.35, 1.4, 0.8, 0.82, 0.05), (0.75, 1.36, 0.68, 0.82, 0.05), (1, 0.98, 0.36, 0.62, 0.02)], "armor", **k)
        # The mask: a frame with three slots, set into the front.
        p.box((0, 0.78, 0.58), (1.06, 0.22, 0.66), "dark", 0.05)
        p.box((0, 0.86, 0.58), (0.9, 0.12, 0.52), "recess", 0.02)
        for x in (-0.28, 0, 0.28):
            p.box((x, 0.9, 0.58), (0.1, 0.08, 0.42), "sensor", 0.01)
        for x in (-0.42, -0.14, 0.14, 0.42):
            p.box((x, 0.93, 0.58), (0.09, 0.12, 0.56), "steel", 0.02)
        # A brow over it and a jaw under it.
        shell(p, (0, 0.98, 0.98), (0, -0.95, 1.36), [(0, 0.8, 0.1, 0.1, 0.02), (0.2, 1.24, 0.2, 0.2, 0.03), (0.7, 1.26, 0.22, 0.4, 0.04), (1, 0.8, 0.1, 0.3, 0.01)], "armor", up=(0, 0.2, 1), inside="armor", deep=0.0, rim="accent", **k)
        shell(p, (0, 0.38, -0.12), (0, 0.42, 0.3), [(0, 0.7, 0.3, 0.3, 0.04), (1, 1.12, 0.42, 0.3, 0.05)], "accent", inside="accent", deep=0.0, **k)
        for i in range(3):
            p.box(((i - 1) * 0.2, 0.82, 0.12), (0.1, 0.08, 0.14), "recess", 0.01)
        for s in (1, -1):
            p.cyl((s * 0.62, 0.05, 0.6), (s * 0.84, 0.05, 0.6), 0.3, "steel", 18)
            p.cyl((s * 0.8, 0.05, 0.6), (s * 0.88, 0.05, 0.6), 0.18, "dark", 14)
            p.pipe([(s * 0.3, -0.62, 0.8), (s * 0.5, -0.85, 0.3), (s * 0.4, -0.6, -0.25)], 0.07, "recess", ribs=1)
        # Two short masts behind the left ear.
        p.cyl((-0.66, -0.45, 0.9), (-0.7, -0.55, 2.0), 0.035, "steel", 8)
        p.cyl((-0.66, -0.25, 0.9), (-0.7, -0.3, 1.55), 0.03, "steel", 8)


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    p.joint((2.35, -0.1, 13.0), (4.75, -0.1, 12.95), 0.84)
    a, b = V(2.75, -0.1, 14.05), V(5.3, -0.1, 12.35)
    up = V(0.55, 0, 0.83)
    shell(p, a, b, [(0, 2.0, 0.4, 0.55, 0.04), (0.45, 2.55, 0.55, 0.6, 0.08), (0.9, 2.3, 0.36, 0.5, 0.06), (1, 2.0, 0.22, 0.4, 0.03)], "armor", up=up, rim="accent", cuts=(0.52,), tech=0.7)
    # A second plate hangs under the edge of the first.
    shell(p, V(5.05, -0.1, 12.75), V(5.55, -0.1, 11.3), [(0, 1.9, 0.2, 0.22, 0.03), (0.6, 2.05, 0.22, 0.22, 0.06), (1, 1.55, 0.12, 0.16, 0.03)], "dark", up=(1, 0, 0.35), rim="accent", tech=0.3)
    for y in (-0.95, 0.75):
        rivets(p, a.lerp(b, 0.12) + V(0, y, 0) + up * 0.5, a.lerp(b, 0.42) + V(0, y, 0) + up * 0.56, 3, up, 0.06)
    p.pipe([(2.4, -0.85, 13.4), (3.2, -1.3, 13.3), (4.0, -0.85, 12.8)], 0.13, "recess", ribs=1)
    p.mark((4.4, 8, 12.95), (0, -1, 0), (0, 0, 1), 0.7, 0.4, "number")


def upper_arm(p):
    p.cyl(ARM, ELBOW, 0.5, "frame", 14)
    at = lambda t: ARM.lerp(ELBOW, t)
    shell(p, at(0.06), at(0.78), [(0, 1.4, 0.78, 0.75), (0.45, 1.6, 0.86, 0.82), (1, 1.25, 0.68, 0.64)], "dark", up=(1, 0.3, 0), cuts=(0.62,), tech=0.7)
    shell(p, at(0.22) + V(0.76, 0.05, 0), at(0.74) + V(0.68, 0.05, 0), [(0, 0.95, 0.14, 0.22, 0.05), (0.6, 1.05, 0.16, 0.22, 0.08), (1, 0.7, 0.1, 0.22, 0.04)], "armor", up=(1, 0.1, 0), tech=0, rim="accent")
    p.joint(ELBOW - V(0.78, 0, 0), ELBOW + V(0.78, 0, 0), 0.68)
    p.piston(ELBOW + V(-0.2, 0.6, 0.25), at(0.25) + V(-0.2, 0.72, 0), 0.14)
    p.piston(ELBOW + V(0.25, 0.6, 0.25), at(0.25) + V(0.25, 0.72, 0), 0.14)


def forearm(p):
    """Slim, because a gun goes over it: all frame, with rails that the gun slides onto."""
    along = lambda t: ELBOW.lerp(WRIST, t)
    p.cyl(ELBOW, WRIST, 0.42, "frame", 14)
    shell(p, along(0.12), along(0.94), [(0, 1.05, 0.55, 0.52, 0.03), (0.3, 1.3, 0.66, 0.62, 0.05), (1, 1.1, 0.56, 0.54, 0.04)], "dark", up=(1, 0.1, 0), cuts=(0.5,), tech=0)
    for s in (1, -1):
        p.beam(along(0.18) + V(s * 0.68, 0, 0), along(0.96) + V(s * 0.62, 0, 0), 0.3, 0.16, "steel", 0.04, up=(s, 0, 0))
        p.beam(along(0.2) + V(0, s * 0.66, 0), along(0.9) + V(0, s * 0.62, 0), 0.34, 0.14, "armor", 0.04, up=(0, s, 0))
        p.cyl(ELBOW + V(s * 0.7, 0, 0), ELBOW + V(s * 0.96, 0, 0), 0.46, "armor", 20)
        p.cyl(ELBOW + V(s * 0.92, 0, 0), ELBOW + V(s * 1.02, 0, 0), 0.24, "steel", 14)
    p.lathe(along(0.9), along(1.04), [(0, 0.5, "dark"), (0.08, 0.6, "steel"), (0.28, 0.6, "steel"), (0.36, 0.48, "recess")], "steel", 20)


def hand(p):
    plated_hand(p, WRIST + V(0, 0, -0.15), (0.0, 0.1, -1), (-1, 0.0, 0), 1.0, 68, back="armor", thumb=-1)


# The guns --------------------------------------------------------------------------------------
def gun(p):
    """The housing, from behind the elbow to the root of the barrels. It is drawn as it is worn with the arm bent."""
    with p.at(WRIST, base=basis((0, 1, 0), (0, 0, 1))):   # here z runs along the barrels and y is up
        # Behind the elbow: the feed, which pulls the belt in.
        p.lathe((0, -0.12, -4.75), (0, -0.12, -3.35), [(0, 0.7, "dark"), (0.05, 1.05, "dark"), (0.3, 1.32, "armor"), (0.42, 1.38, "armor"), (0.44, 1.46, "accent"), (0.72, 1.46, "accent"), (0.74, 1.36, "armor"), (1.2, 1.34, "armor"), (1.3, 1.2, "dark"), (1.4, 0.8, "recess")], "armor", 36)
        p.lathe((0, -0.12, -4.95), (0, -0.12, -4.7), [(0, 0.3, "steel"), (0.02, 0.5, "steel"), (0.1, 0.62, "steel"), (0.25, 0.66, "dark")], "steel", 24)
        for at, _ in around(10, 0.88):
            p.bolt(at + V(0, -0.12, -4.72), (0, 0, -1), 0.07)
        p.box((-INLET.x, INLET.z, -4.6), (1.05, 0.72, 0.7), "dark", 0.08)
        p.box((-INLET.x, INLET.z, -4.96), (0.98, 0.6, 0.12), "steel", 0.04)
        # Two cheeks past the elbow, which carry all of it.
        for s in (1, -1):
            shell(p, (s * 1.12, -0.22, -3.7), (s * 1.16, -0.18, -1.9), [(0, 1.5, 0.2, 0.2, 0.05), (0.5, 1.15, 0.24, 0.2, 0.06), (1, 1.6, 0.2, 0.2, 0.05)], "armor", up=(s, 0, 0), tech=0, rim="accent")
            p.cyl((s * 1.2, -0.1, -2.72), (s * 1.5, -0.1, -2.72), 0.44, "steel", 20)
            p.cyl((s * 1.46, -0.1, -2.72), (s * 1.56, -0.1, -2.72), 0.26, "dark", 16)
        p.beam((0, -1.15, -3.6), (0, -1.12, -1.9), 1.2, 0.34, "dark", 0.08, up=(0, 1, 0))
        # The motor housing: a drum as thick as its chest is deep.
        p.lathe((0, 0, -2.1), (0, 0, 0.6), [(0, 0.85, "recess"), (0.02, 1.2, "dark"), (0.16, 1.4, "armor"), (0.9, 1.52, "armor"), (0.92, 1.44, "recess"), (0.98, 1.44, "recess"), (1.0, 1.52, "armor"), (1.6, 1.5, "armor"), (1.62, 1.6, "accent"), (1.95, 1.6, "accent"),
                                           (1.97, 1.44, "dark"), (2.1, 1.4, "steel"), (2.45, 1.32, "steel"), (2.5, 1.22, "steel"), (2.5, 1.02, "recess"), (2.3, 1.0, "recess"), (2.3, 0.3, "recess")], "armor", 40)
        # Plates over it, a hatch, slots that let the heat out.
        for i, (at, out) in enumerate(around(6, 1.5, 0.5)):
            q = at + V(0, 0, -1.02)
            if i in (1, 4):
                continue
            p.beam(q + V(0, 0, -0.72), q + V(0, 0, -0.06), 0.95, 0.14, "armor", 0.04, up=out)
            p.beam(q + V(0, 0, 0.14), q + V(0, 0, 0.5), 0.95, 0.14, "armor", 0.04, up=out)
            for d in (-0.62, -0.16):
                for w in (0.36, -0.36):
                    p.bolt(q + out * 0.07 + V(0, 0, d) + V(-out.y, out.x, 0) * w, out, 0.05)
        for i in range(12):
            t = 2 * math.pi * (i + 0.5) / 12
            out = V(math.cos(t), math.sin(t), 0)
            p.beam(out * 1.42 + V(0, 0, 0.06), out * 1.36 + V(0, 0, 0.32), 0.16, 0.1, "recess", 0.01, up=out)
        # The motor on top, with its gear case, and the handle that a crane takes it by.
        p.lathe((0, 1.72, -1.95), (0, 1.72, -0.1), [(0, 0.25, "steel"), (0.05, 0.4, "steel"), (0.2, 0.44, "dark"), (1.3, 0.44, "dark"), (1.32, 0.5, "steel"), (1.6, 0.5, "steel"), (1.75, 0.3, "steel")], "dark", 22)
        for k in range(5):
            p.lathe((0, 1.72, -1.66 + 0.2 * k), (0, 1.72, -1.58 + 0.2 * k), [(0, 0.44, "steel"), (0.01, 0.5, "steel"), (0.07, 0.5, "steel"), (0.08, 0.44, "steel")], "steel", 22)
        p.box((0, 1.5, -0.3), (0.95, 0.7, 0.5), "armor", 0.08)
        # The chute that the empty casings leave by, and a guard under the root of the barrels.
        p.box((-1.42, 0.62, -0.95), (0.5, 0.62, 1.05), "dark", 0.06, rot=(0, 0, -24))
        p.box((-1.64, 0.72, -0.95), (0.14, 0.42, 0.8), "recess", 0.03, rot=(0, 0, -24))
        shell(p, (0, -1.3, 0.1), (0, -1.12, 2.6), [(0, 1.5, 0.3, 0.2, 0.05), (0.5, 1.2, 0.26, 0.2, 0.06), (1, 0.6, 0.12, 0.14, 0.03)], "armor", up=(0, -1, 0), tech=0, rim="accent")
        # A lamp that shows it is live.
        for s in (1, -1):
            p.box((s * 1.56, -0.32, -0.32), (0.1, 0.16, 0.42), "sensor", 0.02)
        p.pipe([(-0.7, 1.3, -1.9), (-1.05, 1.4, -1.2), (-1.0, 1.3, -0.4)], 0.09, "recess", ribs=1)
        p.pipe([(-0.5, 1.45, -1.9), (-0.8, 1.6, -1.1), (-0.72, 1.45, -0.2)], 0.07, "steel", ribs=1)
        p.mark((8, -0.0, -1.42), (-1, 0, 0), (0, 0, 1), 0.7, 0.5, "danger")
        p.mark((-8, -0.0, -1.42), (1, 0, 0), (0, 0, 1), 0.7, 0.5, "number")


def barrels(p):
    """Six of them, held by three rings, with a flute down the outside of each, and slits at its end, which gets no wider."""
    with p.at(WRIST, base=basis((0, 1, 0), (0, 0, 1))):
        p.lathe((0, 0, 0.32), (0, 0, 6.3), [(0, 0.98, "frame"), (0.3, 0.98, "frame"), (0.34, 1.06, "dark"), (0.62, 1.06, "dark"), (0.66, 0.42, "frame"), (5.6, 0.36, "frame"), (5.8, 0.24, "dark"), (5.98, 0.05, "dark")], "frame", 30)
        for at, _ in around(18, 1.06):
            p.box(at + V(0, 0, 0.8), (0.12, 0.12, 0.2), "frame", 0.02)
        for at, out in around(6, ROUND):
            p.lathe(at + V(0, 0, BARRELS), at + V(0, 0, MUZZLE),
                    [(0, 0.32, "frame"), (0.9, 0.32, "frame"), (0.95, 0.27, "frame"), (4.4, 0.26, "frame"), (4.42, 0.265, "heat"), (6.4, 0.26, "heat"), (6.55, 0.22, "heat"), (6.55, 0.13, "recess"), (6.1, 0.12, "recess"), (6.1, 0.02, "recess")], "frame", 14)
            p.beam(at + out * 0.27 + V(0, 0, 1.6), at + out * 0.25 + V(0, 0, 5.7), 0.12, 0.08, "dark", 0.02, up=out)
            for k in range(3):
                q = at + V(0, 0, 6.3 + 0.2 * k)
                p.beam(q + out * 0.23 - V(-out.y, out.x, 0) * 0.13, q + out * 0.23 + V(-out.y, out.x, 0) * 0.13, 0.09, 0.1, "recess", 0.01, up=out)
        for z, r, m in ((2.35, 1.16, "dark"), (4.25, 1.13, "dark"), (5.92, 1.16, "accent")):
            p.lathe((0, 0, z), (0, 0, z + 0.36), [(0, 0.4, m), (0.01, r - 0.05, m), (0.06, r, m), (0.3, r, m), (0.35, r - 0.05, m), (0.36, 0.4, m)], m, 30)
            for at, out in around(6, r, 0.5):
                p.box(at + V(0, 0, z + 0.18), (0.24, 0.24, 0.26), "frame", 0.04)
                p.bolt(at * 0.86 + V(0, 0, z + 0.36), (0, 0, 1), 0.07)


def link(p):
    """A piece of a belt, from its pivot to LINK further along z: three pairs of links, and the hinges between them."""
    n = 4
    for k in range(n):
        z = LINK * (k + 0.5) / n
        with p.at((0, 0, z)):
            p.box((0, 0, 0), (0.94, 0.4, LINK / n * 0.72), "accent" if k % 2 else "dark", 0.06)
            for s in (1, -1):
                p.box((s * 0.42, 0, 0), (0.18, 0.5, LINK / n * 0.86), "steel", 0.04)
            p.box((0, 0, 0), (0.42, 0.5, LINK / n * 0.42), "bone", 0.03)
    p.box((0, 0, LINK / 2), (0.62, 0.3, LINK * 1.04), "recess", 0.03)


# The racks -------------------------------------------------------------------------------------
WIDE, HIGH, PITCH, DEEP = 4, 6, 0.66, 3.5
LEAN = (6, 10, 0)


def tubes():
    for i in range(WIDE):
        for j in range(HIGH):
            yield (i - (WIDE - 1) / 2) * PITCH, (j - (HIGH - 1) / 2) * PITCH


def in_the_rack(p):
    """z runs out through the mouths of the tubes, y is up along them."""
    q = p.at(RACK, LEAN)
    r = p.at((0.1, 2.0, 2.35), base=basis((0, 1, 0.1), (0, 0, 1)))

    class _In:
        def __enter__(self):
            q.__enter__()
            r.__enter__()

        def __exit__(self, *_):
            r.__exit__()
            q.__exit__()
    return _In()


def rack(p):
    p.cyl(RACK - V(0.75, 0, 0), RACK + V(0.75, 0, 0), 0.5, "frame", 20)
    with p.at(RACK, LEAN):
        p.beam((0, 0, 0.1), (0.05, 0.3, 0.75), 1.3, 1.5, "frame", 0.12)
        for s in (1, -1):
            p.piston((s * 0.8, -0.55, 0.15), (s * 0.9, -1.0, 1.5), 0.12)
    w, h = WIDE * PITCH + 0.36, HIGH * PITCH + 0.36
    with in_the_rack(p):
        # The box, with its walls standing a little past the mouths.
        p.box((0, 0, -DEEP / 2 - 0.1), (w, h, DEEP - 0.2), "armor", 0.1)
        t = 0.16
        for s in (1, -1):
            p.box((s * (w / 2 - t / 2 + 0.03), 0, -DEEP / 2 + 0.06), (t + 0.06, h + 0.06, DEEP + 0.02), "armor", 0.05)
            p.box((0, s * (h / 2 - t / 2 + 0.03), -DEEP / 2 + 0.06), (w + 0.06, t + 0.06, DEEP + 0.02), "armor", 0.05)
        for z in (-0.55, -DEEP * 0.62):
            p.box((0, 0, z), (w + 0.2, h + 0.2, 0.32), "accent", 0.06)
        for s in (1, -1):
            # Its sides: two plates, a grille, a row of bolts.
            for y0, y1 in ((-0.44, -0.04), (0.02, 0.44)):
                x = s * (w / 2 + 0.06)
                p.plate([V(x, y0 * h, -1.95), V(x, y1 * h, -1.95), V(x, y1 * h, -0.82), V(x, y0 * h, -0.82)][::s], "armor", 0.09, 0.05, 0.03, n=V(s, 0, 0))
            for y in (-1.5, -0.5, 0.5, 1.5):
                p.bolt((s * (w / 2 + 0.1), y, -0.55), (s, 0, 0), 0.07)
                p.bolt((s * (w / 2 + 0.1), y, -DEEP * 0.62), (s, 0, 0), 0.07)
            p.louvre([V(s * (w / 2 + 0.05), -1.3, -3.2), V(s * (w / 2 + 0.05), 1.3, -3.2), V(s * (w / 2 + 0.05), 1.3, -2.5), V(s * (w / 2 + 0.05), -1.3, -2.5)][::s], "dark", 5, 0.12)
        # The back, where the fire of a launch goes out.
        for i in range(WIDE):
            for j in range(3):
                x, y = (i - (WIDE - 1) / 2) * PITCH, (j - 1) * PITCH * 1.9
                p.lathe((x, y, -DEEP + 0.05), (x, y, -DEEP - 0.3), [(0, 0.3, "dark"), (0.24, 0.3, "burnt"), (0.33, 0.27, "burnt"), (0.33, 0.2, "recess"), (0.12, 0.17, "recess"), (0.12, 0.01, "recess")], "dark", 14)
        p.box((0, h / 2 + 0.08, -1.45), (1.3, 0.2, 0.9), "dark", 0.05)
        p.box((0, h / 2 + 0.2, -1.45), (0.7, 0.16, 0.24), "steel", 0.04)
        # The mouths.
        p.box((0, 0, -0.16), (w - 0.2, h - 0.2, 0.14), "dark", 0.02)
        for x, y in tubes():
            p.lathe((x, y, -0.12), (x, y, 1), [(0, 0.31, "frame"), (0.2, 0.31, "frame"), (0.23, 0.28, "steel"), (0.23, 0.245, "recess"), (0.03, 0.24, "recess"), (0.03, 0.01, "recess")], "frame", 12)
        p.mark((9, 1.2, -1.4), (-1, 0, 0), (0, 1, 0), 0.8, 0.6, "number")
        p.mark((9, -1.0, -1.4), (-1, 0, 0), (0, 1, 0), 0.8, 0.36, "danger")
        p.mark((-9, 1.2, -1.4), (1, 0, 0), (0, 1, 0), 0.8, 0.6, "number")


def salvo(p):
    """What is in the tubes: the noses of all its missiles. They sink back as it fires, and come forward again."""
    with in_the_rack(p):
        for x, y in tubes():
            p.lathe((x, y, -0.09), (x, y, 1), [(0, 0.21, "bone"), (0.16, 0.21, "bone"), (0.17, 0.205, "accent"), (0.21, 0.205, "accent"), (0.36, 0.16, "bone"), (0.47, 0.08, "bone"), (0.5, 0.02, "sensor")], "bone", 10)


# Engines ---------------------------------------------------------------------------------------
def engine(p):
    """Two stout ones, high on the back above the drums, with a banded barrel and a wide ring of petals."""
    at = ENGINE
    p.beam(at + V(-0.35, 1.0, -0.5), at + V(0, 0.2, -0.4), 1.0, 1.1, "frame", 0.12)
    p.cyl(at + V(-1.05, 0, -0.35), at + V(1.05, 0, -0.35), 0.36, "steel", 18)
    top = at + V(0, 0, 0.95)
    p.lathe(top, top - V(0, 0, 1), [(0, 0.3, "recess"), (-0.1, 0.62, "recess"), (-0.16, 0.7, "steel"), (0.0, 0.84, "steel"), (0.3, 0.94, "armor"), (0.95, 1.02, "armor"), (0.97, 1.1, "accent"), (1.35, 1.1, "accent"), (1.37, 1.0, "recess"), (1.5, 1.0, "recess"),
                                    (1.52, 1.04, "armor"), (2.2, 0.96, "armor"), (2.22, 0.86, "frame"), (2.55, 0.84, "frame"), (2.6, 0.92, "steel"), (2.8, 0.92, "steel"), (2.8, 0.74, "burnt"), (2.5, 0.6, "burnt"), (2.45, 0.42, "heat"), (2.43, 0.02, "heat")], "armor", 32)
    for i, (q, out) in enumerate(around(8, 1.02, 0.5)):
        z = top - V(0, 0, 0.62)
        p.beam(z + q + V(0, 0, 0.24), z + q - V(0, 0, 0.24), 0.42, 0.12, "armor" if i % 2 else "dark", 0.03, up=out)
        p.bolt(top + q * 1.09 - V(0, 0, 1.16), out, 0.06)
        p.beam(top + q * 0.84 - V(0, 0, 2.24), top + q * 0.84 - V(0, 0, 2.56), 0.14, 0.12, "steel", 0.02, up=out)
    for i in range(5):
        t = math.pi * (i - 2) / 7
        p.beam(top + V(-0.6 * math.cos(t), math.sin(t) * 0.62, 0.08), top + V(0.6 * math.cos(t), math.sin(t) * 0.62, 0.08), 0.06, 0.2, "steel", 0.02, up=(0, 0, 1))
    p.pipe([at + V(0.5, 0.95, -0.9), at + V(0.95, 0.6, -0.3), at + V(0.85, 0.35, 0.3)], 0.12, "recess", ribs=1)
    p.pipe([at + V(-0.5, 0.95, -0.9), at + V(-0.95, 0.6, -0.5), at + V(-0.85, 0.35, 0.1)], 0.1, "steel", ribs=1)


HINGE = 0.9        # how far the petals are from the middle of an engine
LIP = 1.78         # and how far below its joint they begin


def petal(p, i):
    t = 2 * math.pi * (i + 0.5) / PETALS
    out, along = V(math.cos(t), math.sin(t), 0), V(-math.sin(t), math.cos(t), 0)
    at = ENGINE + out * HINGE - V(0, 0, LIP)
    w = 2 * HINGE * math.tan(math.pi / PETALS)
    shell(p, at + V(0, 0, 0.08), at + out * 0.14 - V(0, 0, 1.15), [(0, w * 0.9, 0.09, 0.07, 0.05, 0, 0.05), (0.5, w * 1.04, 0.09, 0.07, 0.06, 0, 0.05), (1, w * 0.98, 0.05, 0.05, 0.03, 0, 0.04)], "burnt", up=out, tech=0, lip=0.03, steps=2)
    p.beam(at + out * 0.13 - V(0, 0, 0.05), at + out * 0.22 - V(0, 0, 0.8), 0.26, 0.09, "steel", 0.02, up=out)
    p.cyl(at - along * w * 0.3, at + along * w * 0.3, 0.09, "steel", 10)


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "cloudburst_legs": [(skirt_front, (1.1, 1.05, 9.4), "pelvis"), (skirt_side, (2.25, 0, 9.45), "pelvis"), (skirt_rear, (1.15, -1.0, 9.4), "pelvis"),
                        (thigh, mech.HIP, "pelvis"), (shin, mech.KNEE, "thigh"), (foot, mech.ANKLE, "shin"), (toe, mech.TOE, "foot")],
    "cloudburst_arms": [(shoulder, mech.SHOULDER, "torso"), (upper_arm, ARM, "shoulder"), (forearm, ELBOW, "upper_arm"), (hand, WRIST, "forearm")],
    "cloudburst_engines": [(engine, ENGINE, "torso")],
    "cloudburst_gun": [(gun, WRIST, "hand"), (barrels, WRIST, "gun"), (rack, RACK, "torso"), (salvo, RACK, "rack")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part)
        part.finish()
        parts.append(part)

    one("cloudburst_legs/pelvis", (0, 0, 9.0), None, pelvis)
    one("cloudburst_torso/torso", (0, 0, 9.9), "pelvis", torso)
    one("cloudburst_head/head", (0, 0.3, 14.4), "torso", head)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                if parent in own:
                    above = f"{item}/{parent}_{letter}"
                else:
                    above = {"torso": "torso", "pelvis": "pelvis", "hand": f"hand_{letter}"}[parent]
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        for i in range(PETALS):
            t = 2 * math.pi * (i + 0.5) / PETALS
            at = ENGINE + V(math.cos(t), math.sin(t), 0) * HINGE - V(0, 0, LIP)
            parts.append(mirrored(lambda p, i=i: petal(p, i), f"cloudburst_engines/petal{i}_{letter}", at, f"cloudburst_engines/engine_{letter}", side))
        for i in range(LINKS):
            # They all lie at the outlet, one on the other. The game lays them out.
            build = lambda p: _at(p, OUTLET, link)
            parts.append(mirrored(build, f"cloudburst_gun/belt{i}_{letter}", OUTLET, "torso", side))
    return parts


def _at(p, at, build):
    with p.at(at):
        build(p)


def seen_together(parts):
    """What shades what: the body, and each thing that moves about on it by itself."""
    name = lambda p: p.name.split("/")[1]
    alone = [p for p in parts if name(p).startswith("belt")]
    guns = [[p for p in parts if name(p) in (f"gun_{s}", f"barrels_{s}")] for s in "RL"]
    racks = [[p for p in parts if name(p) in (f"rack_{s}", f"salvo_{s}")] for s in "RL"]
    apart = {p.name for p in alone} | {p.name for group in guns + racks for p in group}
    return [[p for p in parts if p.name not in apart], *guns, *racks, *[[p] for p in alone]]
