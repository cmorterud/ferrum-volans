"""Skipjack: a runner, built round two engines as long as its legs, and always leaning into its next step.

Blue-gray plates over a dark frame, a pale breastplate, long pale knees, a helm swept straight back with a slit down either
side that meets in front. It has one long rifle that fires a shell for each pull of the trigger, and a small shield that is
strapped to its left forearm.

The pieces are called by their items in crates/mech-sim/src/parts.rs. `skipjack_gun` is the rifle, its bolt, which slides back
at every shot, and `bulwark`, the shield. How that is brought up in front of the chest is in crates/mech-art/src/raised.rs.
"""

import math
import random

from mathutils import Vector

import mech
from ammonite import both
from arsenal import GRIP
from cloudburst import around, rivets
from kit import Part, V, basis, mirrored
from plates import hand as plated_hand, shell, tasset

ARM = V(4.15, -0.1, 12.95)
ELBOW = V(4.3, -0.1, 9.95)
WRIST = V(4.1, 0.05, 6.95)
ENGINE = V(1.62, -2.55, 14.1)
PETALS = 8
HINGE = 0.94       # how far the petals are from the middle of an engine
LIP = 4.35         # and how far below its joint they begin
BORE = 1.35        # how far above the fist the rifle's barrel lies
BOLT = V(0.62, -0.55, BORE + 0.18)
STRAP = V(4.95, 0.05, 8.3)    # the middle of the shield, on the right. With the arm down its upper end looks ahead


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    shell(p, (0, 0, 7.4), (0, 0, 9.55), [(0, 0.8, 0.5, 0.6, 0.15), (0.4, 1.85, 0.9, 0.9, 0.2), (0.75, 2.6, 1.0, 1.0, 0.15), (1, 2.1, 0.82, 0.85, 0.1)], "dark")
    shell(p, (0, 0.92, 6.7), (0, 1.08, 9.6), [(0, 0.26, 0.12, 0.2, 0.06), (0.45, 0.92, 0.24, 0.32, 0.22), (0.85, 1.12, 0.26, 0.32, 0.24), (1, 0.85, 0.12, 0.32, 0.1)], "bone", rim="accent", cuts=(0.52,), tech=0)
    p.box((0, 1.5, 9.05), (0.34, 0.12, 0.3), "dark", 0.03)
    p.box((0, 1.57, 9.05), (0.2, 0.05, 0.12), "sensor", 0.01)
    shell(p, (0, -0.95, 7.35), (0, -1.0, 9.45), [(0, 0.6, 0.25, 0.25, 0, 0.05), (0.5, 1.2, 0.3, 0.4, 0, 0.12), (1, 1.0, 0.25, 0.25, 0, 0.05)], "armor", rim="accent", tech=0.3)
    for k in range(4):
        z = 9.4 + 0.18 * k
        p.lathe((0, 0, z), (0, 0, z + 0.16), [(0, 0.95), (0.04, 1.12), (0.12, 1.12), (0.16, 0.95)], "steel" if k == 1 else "frame", 26)

    def side(_):
        p.joint((0.85, 0, 8.7), (1.75, 0, 8.7), 0.8)
        p.pipe([(0.7, -0.85, 9.3), (1.35, -1.1, 8.95), (1.5, -0.7, 8.1)], 0.1, "recess", ribs=1)
        p.pipe([(0.62, 0.85, 9.35), (1.15, 1.0, 9.1), (1.45, 0.62, 8.4)], 0.07, "steel", ribs=1)
        p.piston((0.6, 0.78, 8.0), (1.45, 0.72, 7.6), 0.09)
        p.box((1.35, 0, 9.42), (0.8, 1.25, 0.32), "frame", 0.08)
    both(p, side)


def skirt_front(p):
    p.box((1.05, 1.0, 9.4), (0.7, 0.32, 0.28), "steel", 0.05)
    tasset(p, (1.1, 1.12, 9.6), (1.55, 1.5, 7.35), 0.95, 1.1, "armor", (0.25, 1, 0.1), rim="accent", thick=0.18, cuts=(0.45,), point=0.25)
    rivets(p, (0.82, 1.36, 9.25), (1.5, 1.3, 9.25), 4, (0.25, 1, 0.1))


def skirt_side(p):
    p.box((2.3, 0, 9.35), (0.32, 1.0, 0.28), "steel", 0.05)
    tasset(p, (2.15, -0.05, 9.85), (3.05, -0.35, 6.7), 1.6, 1.85, "armor", (1, 0, 0.3), rim="accent", thick=0.2, cuts=(0.55,), point=0.3)
    tasset(p, (2.42, -0.05, 9.6), (3.0, -0.2, 7.7), 0.8, 0.95, "dark", (1, 0, 0.3), thick=0.14, point=0.3)
    p.mark((6, 0.35, 8.3), (-1, 0, 0), (0, 0, 1), 0.7, 0.2, "small")


def skirt_rear(p):
    p.box((1.05, -1.0, 9.35), (0.7, 0.32, 0.28), "steel", 0.05)
    tasset(p, (1.15, -1.08, 9.55), (1.65, -1.75, 6.9), 1.0, 1.3, "armor", (0.3, -1, 0.15), rim="accent", thick=0.18, cuts=(0.5,), point=0.3)
    p.nozzle((1.45, -1.36, 7.6), (0, -0.4, -1), 0.28, 0.6, 6)


def thigh(p):
    hip, knee = Vector(mech.HIP), Vector(mech.KNEE)
    p.joint((1.0, 0, 8.7), (2.42, 0, 8.7), 0.84)
    p.cyl(hip, knee, 0.48, "frame", 14)
    n = lambda t: hip.lerp(knee, t)
    shell(p, n(0.05), n(0.88), [(0, 1.68, 1.0, 0.9, 0.06), (0.3, 2.05, 1.16, 0.96, 0.16), (0.75, 1.62, 0.94, 0.74, 0.14), (1, 1.32, 0.74, 0.58, 0.06)], "dark", cuts=(0.72,), tech=0.7)
    # One long plate over the front and one over the outside.
    shell(p, n(0.1) + V(0.05, 1.04, 0), n(0.66) + V(0, 0.94, 0), [(0, 0.7, 0.14, 0.2, 0.08), (0.35, 1.2, 0.2, 0.2, 0.18), (1, 0.7, 0.1, 0.2, 0.08)], "armor", tech=0, rim="accent")
    shell(p, n(0.16) + V(0.96, -0.05, 0), n(0.72) + V(0.84, -0.05, 0), [(0, 0.8, 0.12, 0.2, 0.04), (0.4, 1.35, 0.18, 0.2, 0.08), (1, 0.75, 0.1, 0.2, 0.03)], "armor", up=(1, 0, 0), tech=0)
    rivets(p, n(0.3) + V(1.13, -0.4, 0), n(0.3) + V(1.13, 0.3, 0), 3, (1, 0, 0), 0.055)
    p.joint(knee - V(0.82, 0, 0), knee + V(0.82, 0, 0), 0.7)
    for s in (0.36, -0.36):
        p.piston(knee + V(s, -0.78, 1.7), knee + V(s, -0.7, 0.2), 0.13)
    p.pipe([n(0.1) + V(-0.75, -0.6, 0), n(0.45) + V(-0.95, -0.55, 0), n(0.85) + V(-0.7, -0.6, 0)], 0.1, "recess", ribs=1)


def shin(p):
    knee, ankle = Vector(mech.KNEE), Vector(mech.ANKLE)
    a, b = ankle.lerp(knee, 0.05), ankle.lerp(knee, 0.93)
    n = lambda t: a.lerp(b, t)
    shell(p, a, b, [(0, 1.42, 0.72, 0.84, 0.2, 0.05), (0.2, 1.2, 0.62, 0.74, 0.22, 0.05), (0.62, 1.9, 0.86, 1.32, 0.34, 0.12), (0.85, 1.8, 0.88, 1.12, 0.32, 0.1), (1, 1.4, 0.7, 0.72, 0.2, 0)], "armor", cuts=(0.2,), tech=0.7)
    # The cuff over the ankle, a keel down the front, a fin on the outside of the calf.
    shell(p, n(-0.03), n(0.15), [(0, 1.66, 0.84, 0.96, 0.18, 0.05), (1, 1.42, 0.74, 0.84, 0.2, 0.05)], "dark", tech=0, rim="accent")
    shell(p, n(0.2) + V(0, 0.74, 0), n(0.8) + V(0, 1.06, 0), [(0, 0.48, 0.18, 0.24, 0.12), (0.6, 1.0, 0.24, 0.32, 0.22), (1, 0.7, 0.12, 0.32, 0.12)], "armor", tech=0)
    shell(p, n(0.28) + V(0.74, -0.42, 0), n(1.04) + V(1.04, -0.62, 0), [(0, 0.4, 0.12, 0.2, 0.04), (0.45, 1.35, 0.18, 0.2, 0.1), (0.8, 1.2, 0.18, 0.2, 0.1), (1, 0.45, 0.08, 0.16, 0.02)], "dark", up=(1, -0.25, 0), tech=0.3, rim="accent")
    rivets(p, n(0.42) + V(0.99, -0.1, 0), n(0.8) + V(1.14, -0.15, 0), 5, (1, -0.2, 0), 0.05)
    for s in (0.4, -0.4):
        p.nozzle(n(0.45) + V(s, -1.22, 0), (0, -0.5, -1), 0.3, 0.75, 8)
        p.piston(n(0.1) + V(s * 1.6, -0.62, 0), n(0.38) + V(s * 1.8, -0.9, 0), 0.08)
    for k in range(3):
        q = n(0.68 + 0.075 * k) + V(0, -1.42 + 0.03 * k, 0)
        p.beam(q - V(0.42, 0, 0), q + V(0.42, 0, 0), 0.08, 0.26, "burnt", 0.02, up=(0, -0.4, 1))
    # The knee: a long pale plate, pointed at both ends, with a hub on either side.
    q = knee + V(0, 0.82, 0)
    shell(p, q + V(0, -0.02, -1.75), q + V(0, -0.22, 1.5), [(0, 0.34, 0.2, 0.2, 0.1), (0.4, 1.2, 0.36, 0.35, 0.3), (0.62, 1.26, 0.38, 0.35, 0.32), (1, 0.42, 0.06, 0.22, 0.05)], "bone", cuts=(0.52,), tech=0)
    for s in (1, -1):
        p.lathe(knee + V(s * 0.78, 0, 0), knee + V(s, 0, 0), [(0, 0.62, "steel"), (0.18, 0.66, "steel"), (0.26, 0.6, "steel"), (0.27, 0.44, "recess"), (0.24, 0.42, "recess"), (0.24, 0.4, "armor"), (0.32, 0.34, "armor"), (0.33, 0.05, "armor")], "steel", 26)
    p.mark((6, -0.3, 3.75), (-1, 0, 0), (0, 0, 1), 0.7, 0.52, "number")


def foot(p):
    p.joint((1.36, -0.12, 1.15), (2.6, -0.12, 1.15), 0.54)
    shell(p, (1.98, -1.35, 0.42), (1.98, 1.4, 0.38), [(0, 0.9, 0.36, 0.38, 0, 0, 0.16), (0.5, 1.25, 0.44, 0.34, 0.04, 0, 0.2), (1, 1.45, 0.34, 0.34, 0.04, 0, 0.18)], "dark", up=(0, 0, 1))
    shell(p, (1.98, 0.2, 1.42), (1.98, 1.6, 0.76), [(0, 1.1, 0.28, 0.45, 0.16, 0, 0.16), (0.6, 1.46, 0.26, 0.42, 0.18, 0, 0.2), (1, 1.46, 0.2, 0.34, 0.12, 0, 0.18)], "armor", up=(0, 0.4, 1), rim="accent", tech=0)
    shell(p, (1.98, -1.3, 0.35), (1.98, -0.9, 1.95), [(0, 0.95, 0.34, 0.36, 0, 0.1, 0.16), (0.5, 0.9, 0.3, 0.42, 0, 0.16, 0.15), (1, 0.4, 0.14, 0.2, 0, 0.08, 0.08)], "armor", tech=0)
    for s in (1, -1):
        p.lathe((1.98 + s * 0.6, -0.12, 1.15), (1.98 + s, -0.12, 1.15), [(0, 0.5, "steel"), (0.16, 0.52, "steel"), (0.22, 0.46, "steel"), (0.23, 0.34, "recess"), (0.21, 0.3, "armor"), (0.26, 0.05, "armor")], "steel", 24)
        p.piston((1.98 + s * 0.42, 0.62, 1.0), (1.98 + s * 0.4, 0.3, 1.8), 0.08)


def toe(p):
    p.joint((1.36, 1.32, 0.42), (2.6, 1.32, 0.42), 0.27)
    shell(p, (1.98, 1.38, 0.38), (1.98, 3.25, 0.2), [(0, 1.42, 0.46, 0.34, 0.12, 0, 0.16), (0.5, 1.22, 0.36, 0.24, 0.12, 0, 0.16), (0.9, 0.66, 0.2, 0.18, 0.06, 0, 0.1), (1, 0.4, 0.1, 0.14, 0.02, 0, 0.06)], "armor", up=(0, 0, 1), cuts=(0.45,), tech=0)
    p.beam((1.98, 1.7, 0.86), (1.98, 2.6, 0.62), 0.34, 0.1, "accent", 0.03, up=(0, 0.2, 1))


# Body ------------------------------------------------------------------------------------------
def torso(p):
    for k in range(6):
        z, r = 9.75 + 0.2 * k, 0.98 - 0.12 * math.sin(math.pi * (k + 0.5) / 6)
        with p.at(scale=(1.15, 0.88, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.17), [(0, r * 0.86, "recess"), (0.04, r), (0.13, r), (0.17, r * 0.86, "recess")], "steel" if k % 3 == 1 else "frame", 28)
    shell(p, (0, 0, 10.5), (0, -0.1, 14.15), [(0, 1.95, 0.95, 0.95), (0.35, 3.1, 1.25, 1.3, 0.1), (0.8, 3.95, 1.25, 1.55, 0.12), (1, 2.6, 0.7, 1.1)], "dark")
    # The breastplate: one pale keel, from the throat to the belt.
    shell(p, (0, 0.5, 10.55), (0, 0.32, 13.95), [(0, 1.15, 0.62, 0.3, 0.2), (0.4, 2.35, 1.12, 0.4, 0.55), (0.75, 3.4, 1.3, 0.5, 0.7), (1, 2.15, 0.5, 0.5, 0.1)], "bone", cuts=(0.4,), tech=0)
    for i in range(3):
        z = 11.25 + 0.26 * i
        for s in (1, -1):
            p.beam((s * 0.2, 1.98 + 0.05 * i, z), (s * (0.78 + 0.08 * i), 1.56 + 0.05 * i, z + 0.05), 0.09, 0.14, "accent", 0.02, up=(0, 0, 1))
    p.box((0, 2.2, 12.62), (0.36, 0.2, 0.62), "dark", 0.05, rot=(-4, 0, 0))
    p.box((0, 2.31, 12.62), (0.16, 0.06, 0.4), "sensor", 0.02, rot=(-4, 0, 0))

    def side(s):
        # A plate over each flank of it, an intake below that, the collar.
        shell(p, (1.3, 0.98, 12.45), (1.32, 0.72, 13.95), [(0, 0.95, 0.2, 0.3, 0.05), (0.5, 1.45, 0.26, 0.3, 0.08), (1, 0.9, 0.12, 0.3, 0.03)], "armor", up=(0.5, 1, 0.15), tech=0, rim="accent")
        rivets(p, (1.02, 1.46, 12.75), (1.75, 1.1, 12.75), 4, (0.5, 1, 0), 0.05)
        p.louvre([V(1.12, 1.24, 11.35), V(1.62, 0.92, 11.35), V(1.86, 1.0, 12.1), V(1.28, 1.42, 12.1)], "dark", 5, 0.12)
        p.joint((1.4, -0.1, 13.0), (2.75, -0.1, 13.0), 0.86)
        shell(p, (0.6, 0.35, 13.85), (0.85, 0.15, 14.65), [(0, 0.8, 0.55, 0.7, 0.05), (1, 0.34, 0.42, 0.55, 0.03)], "armor", up=(0.5, 1, 0), rim="accent", tech=0)
        for k in range(4):
            z = 11.2 + 0.32 * k
            p.beam((1.62 + 0.1 * k, 0.7, z), (1.8 + 0.1 * k, 0.0, z + 0.04), 0.09, 0.2, "dark", 0.02, up=(0, 0, 1))
        p.piston((0.8, 0.95, 10.3), (1.6, 0.8, 11.4), 0.13)
        p.pipe([(1.0, -0.5, 9.9), (1.42, -0.75, 10.7), (1.7, -0.9, 11.6)], 0.13, "recess", ribs=1)
        # What the engine hangs from, and what feeds it.
        p.beam((0.95, -1.1, 13.4), (1.4, -1.9, 13.95), 1.05, 1.1, "frame", 0.12)
        p.cyl((0.6, -2.35, 14.05), (1.05, -2.35, 14.05), 0.62, "steel", 22)
        p.pipe([(0.7, -1.5, 12.0), (1.15, -2.1, 12.3), (1.2, -2.0, 13.2)], 0.17, "recess", ribs=1)
        p.pipe([(1.05, -1.4, 11.7), (1.6, -1.9, 12.1), (1.62, -1.75, 13.1)], 0.12, "steel", ribs=1)
    both(p, side)
    shell(p, (0, -1.1, 10.9), (0, -1.15, 14.3), [(0, 1.5, 0.5, 0.6), (0.5, 2.4, 0.5, 0.85), (1, 1.5, 0.4, 0.6)], "dark", tech=0.8)
    shell(p, (0, -1.95, 11.3), (0, -1.75, 14.0), [(0, 0.5, 0.3, 0.2, 0, 0.08), (0.5, 0.95, 0.3, 0.32, 0, 0.16), (1, 0.6, 0.3, 0.2, 0, 0.06)], "armor", rim="accent", tech=0)
    p.cyl((0, 0.2, 13.5), (0, 0.32, 14.5), 0.48, "frame", 18)
    for s in (1, -1):
        p.pipe([(s * 0.36, 0.5, 13.8), (s * 0.52, 0.66, 14.15), (s * 0.3, 0.45, 14.6)], 0.08, "recess", ribs=1)
    p.mark((-1.15, 6, 12.55), (0.0, -1, 0), (0, 0, 1), 0.62, 0.44, "number")
    p.mark((0.85, 6, 13.35), (0.0, -1, 0), (0, 0, 1), 0.5, 0.14, "small")


def head(p):
    """A pointed helm that is swept straight back, over a pale mask. A slit runs down either side, and they meet in front."""
    k = dict(tech=0, lip=0.04)
    with p.at((0, 0.3, 14.45)):
        p.lathe((0, 0, -0.3), (0, 0, 0.2), [(0, 0.44, "recess"), (0.2, 0.54, "frame"), (0.38, 0.44, "recess"), (0.5, 0.48)], "frame", 20)
        with p.at((0, 0.12, 0.05), scale=(1.42, 1.3, 1.3)):
            # The mask: a wedge, with its seams, a vent on each cheek and a dark band where the eyes are.
            shell(p, (0, 0, 0), (0, -0.05, 0.62), [(0, 0.42, 0.48, 0.35, 0.16), (0.6, 0.72, 0.64, 0.55, 0.26), (1, 0.8, 0.68, 0.62, 0.26)], "bone", **k)
            shell(p, (0, -0.03, 0.6), (0, -0.05, 0.92), [(0, 0.7, 0.6, 0.6, 0.2), (1, 0.7, 0.58, 0.6, 0.2)], "recess", **k)
            shell(p, (0, 0.2, -0.05), (0, 0.24, 0.2), [(0, 0.3, 0.34, 0.2, 0.14), (1, 0.44, 0.38, 0.2, 0.16)], "dark", inside="dark", deep=0.0, **k)
            # The helm itself, in two plates, with a keel along the top that ends in a point far behind.
            shell(p, (0, 1.14, 0.84), (0, -1.95, 1.62), [(0, 0.16, 0.08, 0.1, 0.03), (0.22, 0.82, 0.22, 0.14, 0.12), (0.55, 1.0, 0.34, 0.36, 0.16), (0.8, 0.66, 0.24, 0.3, 0.12), (1, 0.14, 0.05, 0.1)], "armor", up=(0, 0.3, 1), inside="armor", deep=0, cuts=(0.62,), **k)
            shell(p, (0, 0.55, 1.2), (0, -1.75, 1.78), [(0, 0.1, 0.05, 0.1), (0.4, 0.26, 0.14, 0.2, 0.06), (1, 0.06, 0.03, 0.05)], "accent", up=(0, 0.3, 1), inside="accent", deep=0, **k)
            for s in (1, -1):
                p.beam((s * 0.02, 0.86, 0.72), (s * 0.4, 0.42, 0.83), 0.085, 0.12, "sensor", 0.01, up=(0, 0, 1))
                for i in range(3):
                    p.beam((s * (0.3 + 0.05 * i), 0.42 - 0.11 * i, 0.3), (s * (0.36 + 0.03 * i), 0.4 - 0.11 * i, 0.48), 0.05, 0.05, "recess", 0.01)
                p.cyl((s * 0.36, -0.14, 0.62), (s * 0.54, -0.14, 0.62), 0.2, "steel", 18)
                p.cyl((s * 0.5, -0.14, 0.62), (s * 0.57, -0.14, 0.62), 0.12, "dark", 14)
                # A fin behind each ear, swept the same way.
                shell(p, (s * 0.52, -0.1, 0.72), (s * 0.66, -1.25, 1.22), [(0, 0.3, 0.05, 0.05), (0.4, 0.28, 0.05, 0.05), (1, 0.05, 0.02, 0.02)], "accent", up=(s, 0.1, 0), inside="accent", deep=0, **k)
                p.pipe([(s * 0.25, -0.5, 0.6), (s * 0.36, -0.62, 0.2), (s * 0.3, -0.4, -0.2)], 0.055, "recess", ribs=1)


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    p.joint((2.35, -0.1, 13.0), (4.55, -0.1, 12.95), 0.78)
    # A long hood, pulled back like the brow of a runner's cap.
    a, b = V(2.75, 0.35, 14.1), V(4.95, -0.95, 12.1)
    up = V(0.6, 0.3, 0.9)
    shell(p, a, b, [(0, 1.55, 0.36, 0.5, 0.1), (0.5, 2.45, 0.56, 0.52, 0.16), (0.85, 1.7, 0.36, 0.42, 0.1), (1, 0.85, 0.12, 0.3)], "armor", up=up, rim="accent", cuts=(0.55,), tech=0.6, inside="dark", deep=0.06)
    shell(p, V(4.35, 0.1, 13.3), V(4.98, -0.05, 11.45), [(0, 1.4, 0.16, 0.2, 0.04), (0.5, 1.75, 0.2, 0.2, 0.08), (1, 0.7, 0.1, 0.16, 0.03)], "dark", up=(1, 0.05, 0.3), rim="accent", tech=0)
    p.pipe([(2.4, -0.8, 13.4), (3.1, -1.2, 13.2), (3.9, -0.8, 12.75)], 0.12, "recess", ribs=1)
    p.mark((7, 0.1, 12.55), (-1, 0, 0), (0, 0, 1), 0.72, 0.4, "number")


def upper_arm(p):
    p.cyl(ARM, ELBOW, 0.46, "frame", 14)
    at = lambda t: ARM.lerp(ELBOW, t)
    shell(p, at(0.08), at(0.82), [(0, 1.28, 0.72, 0.7), (0.4, 1.5, 0.82, 0.78, 0.06), (1, 1.12, 0.62, 0.6)], "dark", up=(1, 0.3, 0), cuts=(0.68,), tech=0.7)
    shell(p, at(0.24) + V(0.7, 0.12, 0), at(0.76) + V(0.62, 0.12, 0), [(0, 0.7, 0.12, 0.2, 0.05), (0.5, 0.98, 0.16, 0.2, 0.1), (1, 0.55, 0.08, 0.2, 0.04)], "armor", up=(1, 0.2, 0), tech=0, rim="accent")
    p.joint(ELBOW - V(0.72, 0, 0), ELBOW + V(0.72, 0, 0), 0.62)
    for x in (-0.22, 0.22):
        p.piston(ELBOW + V(x, 0.55, 0.25), at(0.28) + V(x, 0.68, 0), 0.12)


def forearm(p):
    at = lambda t: ELBOW.lerp(WRIST, t)
    p.cyl(ELBOW, WRIST, 0.4, "frame", 14)
    shell(p, at(0.08), at(0.95), [(0, 1.25, 0.66, 0.6, 0.08), (0.3, 1.72, 0.86, 0.76, 0.18), (0.8, 1.3, 0.68, 0.62, 0.15), (1, 1.44, 0.74, 0.68, 0.13)], "armor", up=(1, 0.35, 0), cuts=(0.8,), rim="accent", tech=0.6)
    shell(p, at(0.02) + V(0.82, 0.24, 0), at(0.66) + V(0.76, 0.24, 0), [(0, 0.42, 0.1, 0.2, 0.03), (0.4, 0.96, 0.2, 0.22, 0.12), (1, 0.5, 0.08, 0.2, 0.05)], "dark", up=(1, 0.35, 0), tech=0)
    for s in (1, -1):
        p.lathe(ELBOW + V(s * 0.6, 0, 0), ELBOW + V(s, 0, 0), [(0, 0.5, "steel"), (0.16, 0.52, "steel"), (0.24, 0.46, "steel"), (0.25, 0.32, "recess"), (0.23, 0.28, "armor"), (0.3, 0.05, "armor")], "steel", 24)
    p.pipe([at(0.1) + V(-0.55, -0.5, 0), at(0.45) + V(-0.8, -0.5, 0), at(0.9) + V(-0.55, -0.45, 0)], 0.09, "recess", ribs=1)


def hand(p):
    plated_hand(p, WRIST + V(0, 0, -0.1), (0.0, 0.12, -1), (-1, 0.1, 0), 1.0, 72, back="armor", thumb=-1)


# The rifle -------------------------------------------------------------------------------------
def oct8(w, h, y, c=0.3, z=0.0):
    k = min(w, h) * c
    return [V(x, y, q + z) for x, q in ((w - k, h), (w, h - k), (w, -h + k), (w - k, -h), (-w + k, -h), (-w, -h + k), (-w, h - k), (-w + k, h))]


def gun(p):
    """One thick barrel in a long housing. The brake at its end is a plain cylinder, no wider at the mouth than behind."""
    with p.at(GRIP):
        p.box((-0.28, 0.3, -0.22), (0.3, 0.4, 1.6), "recess", 0.05)
        p.beam((0, -0.45, 0.55), (0, 0.85, 0.55), 0.6, 0.3, "dark", 0.06, up=(0, 0, 1))
        with p.at((0, 0, BORE)):
            # The housing: a dark core and long plates over it that taper to both ends.
            p.loft([oct8(0.42, 0.5, -4.1, z=-0.12), oct8(0.62, 0.7, -3.2, z=-0.05), oct8(0.66, 0.74, 2.6), oct8(0.52, 0.56, 3.9)], "dark", tint=0.5)
            for s in (1, -1):
                for y0, y1, w0, w1, m in ((-3.9, -1.35, 0.72, 0.94, "armor"), (0.55, 3.55, 0.98, 0.72, "armor")):
                    shell(p, (s * 0.62, y0, 0.0), (s * 0.66, y1, 0.02), [(0, w0, 0.14, 0.2, 0.05), (0.5, 1.06, 0.2, 0.2, 0.1), (1, w1, 0.12, 0.2, 0.05)], m, up=(s, 0, 0.05), tech=0, rim="accent")
                rivets(p, (s * 0.85, 0.95, -0.28), (s * 0.85, 3.1, -0.24), 7, (s, 0, 0), 0.045)
                rivets(p, (s * 0.84, -3.5, -0.24), (s * 0.84, -1.7, -0.28), 5, (s, 0, 0), 0.045)
                p.louvre([V(s * 0.68, -1.15, -0.5), V(s * 0.68, 0.35, -0.5), V(s * 0.68, 0.35, -0.12), V(s * 0.68, -1.15, -0.12)][::s], "dark", 7, 0.1)
            shell(p, (0, -4.0, 0.55), (0, 3.7, 0.52), [(0, 0.5, 0.12, 0.2, 0.04), (0.2, 0.85, 0.24, 0.2, 0.08), (0.8, 0.85, 0.24, 0.2, 0.08), (1, 0.5, 0.1, 0.2, 0.04)], "armor", up=(0, 0, 1), cuts=(0.36, 0.62), tech=0)
            # The butt, and the recoil works under the barrel.
            p.box((0, -4.25, -0.2), (0.8, 0.45, 1.25), "frame", 0.1)
            p.box((0, -4.5, -0.2), (0.7, 0.16, 1.1), "recess", 0.05)
            for s in (1, -1):
                p.piston((s * 0.3, 1.2, -0.78), (s * 0.3, 4.6, -0.62), 0.13, 0.6)
            p.box((0, 4.55, -0.5), (0.95, 0.42, 0.5), "frame", 0.08)
            p.beam((0, 1.6, -0.86), (0, 3.3, -0.8), 0.86, 0.3, "dark", 0.08, up=(0, 0, 1))
            # The barrel, stepping down, then the brake.
            p.lathe((0, 3.6, 0), (0, 9.4, 0), [(0, 0.62, "accent"), (0.32, 0.62, "accent"), (0.34, 0.54, "frame"), (0.95, 0.52, "frame"), (1.0, 0.44, "steel"), (3.05, 0.4, "steel"), (3.08, 0.5, "dark"), (3.2, 0.57, "dark"), (5.35, 0.57, "dark"), (5.5, 0.5, "dark"), (5.52, 0.25, "recess"), (4.9, 0.2, "recess"), (4.9, 0.01, "recess")], "steel", 32)
            for i in range(3):
                y = 7.25 + 0.55 * i
                for s in (1, -1):
                    p.box((s * 0.5, y, 0.02), (0.22, 0.24, 0.42), "recess", 0.05)
                p.box((0, y, 0.5), (0.4, 0.24, 0.2), "recess", 0.05)
            for y in (6.9, 8.75):
                p.lathe((0, y, 0), (0, y + 0.16, 0), [(0, 0.55, "frame"), (0.02, 0.61, "frame"), (0.14, 0.61, "frame"), (0.16, 0.55, "frame")], "frame", 32)
            for i in range(6):
                t = 2 * math.pi * (i + 0.5) / 6
                c = V(math.cos(t), 0, math.sin(t)) * 0.4
                p.beam(c + V(0, 4.75, 0), c * 0.96 + V(0, 6.4, 0), 0.1, 0.1, "dark", 0.02, up=c)
            # The sight, on two posts.
            p.lathe((0, -1.6, 1.12), (0, 1.35, 1.12), [(0, 0.12, "recess"), (0.02, 0.24, "dark"), (0.5, 0.26, "dark"), (0.55, 0.19, "frame"), (1.9, 0.19, "frame"), (1.95, 0.29, "dark"), (2.85, 0.29, "dark"), (2.95, 0.25, "dark"), (2.93, 0.21, "recess"), (2.8, 0.2, "sensor"), (2.8, 0.01, "sensor")], "dark", 20)
            for y in (-1.0, 0.45):
                p.box((0, y, 0.86), (0.26, 0.32, 0.36), "steel", 0.05)
            p.cyl((0, -0.3, 1.2), (0, -0.3, 1.44), 0.12, "steel", 14)
            # The magazine: a pale box that leans forward, with a window in either side, and the way the empty cases take.
            with p.at((0, 1.75, -0.55), (14, 0, 0)):
                p.box((0, 0, -0.12), (0.92, 1.5, 0.4), "frame", 0.07)
                p.box((0, 0, -1.3), (0.78, 1.28, 2.2), "bone", 0.12)
                p.box((0, 0, -2.42), (0.86, 1.36, 0.24), "dark", 0.06)
                p.box((0, 0, -0.5), (0.86, 1.36, 0.16), "accent", 0.04)
                for s in (1, -1):
                    p.box((s * 0.38, 0.1, -1.4), (0.08, 0.5, 1.2), "recess", 0.03)
                    for k in range(4):
                        p.box((s * 0.42, 0.1, -0.98 - 0.28 * k), (0.06, 0.42, 0.16), "sensor", 0.02)
            p.box((0.64, -0.5, 0.18), (0.16, 1.7, 0.42), "recess", 0.03)
            p.mark((6, 1.9, 0.06), (-1, 0, 0), (0, 0, 1), 1.5, 0.36, "code")
            p.mark((6, -2.6, 0.06), (-1, 0, 0), (0, 0, 1), 0.7, 0.5, "danger")


def bolt(p):
    """Slides back at a shot and forward again with the next shell."""
    with p.at(GRIP):
        at = BOLT
        p.box(at, (0.24, 1.0, 0.34), "steel", 0.05)
        p.box(at + V(0.02, 0.42, 0), (0.26, 0.14, 0.38), "sensor", 0.02)
        for k in range(4):
            p.box(at + V(0.13, -0.36 + 0.14 * k, 0), (0.05, 0.06, 0.3), "dark", 0.01)
        p.cyl(at + V(0.1, -0.2, 0), at + V(0.55, -0.24, 0.06), 0.08, "steel", 12)
        p.cyl(at + V(0.5, -0.24, 0.05), at + V(0.72, -0.26, 0.09), 0.13, "dark", 14)


# The shield ------------------------------------------------------------------------------------
HIGH, LOW, HALF = 2.65, -2.75, 1.72
OUTLINE = [(-0.95, HIGH), (0.95, HIGH), (HALF, 1.35), (HALF * 0.98, -1.05), (0.88, LOW), (-0.88, LOW), (-HALF * 0.98, -1.05), (-HALF, 1.35)]


def slab(p, inset, x0, x1, mat, bow=0.42, z0=LOW, z1=HIGH):
    """A layer of the shield: its outline drawn in by `inset`, from x0 to x1 outward, bent round the arm."""
    f = lambda y, z: -bow * (y / HALF) ** 2 - bow * 0.5 * (z / HIGH) ** 2

    def half(z):
        pts = [(HIGH, 0.95), (1.35, HALF), (-1.05, HALF * 0.98), (LOW, 0.88)]
        for (za, wa), (zb, wb) in zip(pts, pts[1:]):
            if zb <= z <= za:
                return wa + (wb - wa) * (za - z) / (za - zb)
        return pts[0][1] if z > HIGH else pts[-1][1]
    lo, hi = max(z0, LOW + inset), min(z1, HIGH - inset)
    stops = sorted({lo, hi} | {z for z in (1.35, -1.05) if lo < z < hi} | {lo + (hi - lo) * i / 6 for i in range(7)})
    rows = []
    for z in stops:
        w = half(z) - inset * 1.08
        ys = [w * q for q in (-1, -0.6, 0, 0.6, 1)]
        c = 0.05
        front = [V(x1 + f(y, z) - (c if abs(y) == w else 0), y, z) for y in ys]
        rows.append(front + [V(x0 + f(y, z), y, z) for y in reversed(ys)])
    p.loft(rows, mat, tint=0.5)


def bulwark(p):
    """Eight sides, a yellow rim, two gray plates with a seam across, and a pale one bolted over the middle."""
    with p.at(STRAP, (-75, 0, 0)):
        slab(p, 0.0, 0.0, 0.26, "accent")
        slab(p, 0.12, -0.12, 0.05, "dark")
        slab(p, 0.24, 0.2, 0.46, "armor", z0=0.12)
        slab(p, 0.24, 0.2, 0.46, "armor", z1=0.02)
        slab(p, 0.62, 0.3, 0.58, "accent")
        slab(p, 0.7, 0.4, 0.68, "bone", z0=-0.55)
        slab(p, 0.7, 0.4, 0.68, "bone", z1=-0.65)
        # The boss in the middle, and a lamp that shows what the shield can still take.
        p.lathe((0.6, 0, 0.55), (0.95, 0, 0.55), [(0, 0.5, "dark"), (0.12, 0.5, "dark"), (0.16, 0.42, "steel"), (0.26, 0.38, "steel"), (0.28, 0.26, "recess"), (0.24, 0.24, "recess"), (0.24, 0.2, "sensor"), (0.27, 0.02, "sensor")], "dark", 24)
        for z in (1.6, -1.75):
            for y in (-0.55, 0.55):
                p.bolt((0.6, y, z), (1, 0, 0), 0.08)
        for y, z in ((1.28, 1.2), (1.3, 0.35), (1.28, -0.95), (0.8, 2.12), (0.72, -2.2)):
            for s in (1, -1):
                p.bolt((0.27, s * y, z), (1, 0, 0), 0.075)
        # Behind it: ribs, the frame that holds it to the arm, and its hinge.
        for z in (1.5, 0.0, -1.5):
            p.beam((-0.2, -1.15, z), (-0.2, 1.15, z), 0.22, 0.24, "frame", 0.05, up=(1, 0, 0))
        for y in (-0.42, 0.42):
            p.beam((-0.26, y, 1.6), (-0.26, y, -1.6), 0.2, 0.22, "steel", 0.04, up=(1, 0, 0))
        p.box((-0.32, 0, 0.1), (0.42, 0.7, 1.5), "dark", 0.08)
        p.mark((8, 0, -1.35), (-1, 0, 0), (0, 0, 1), 0.95, 0.7, "number")


# The engines -----------------------------------------------------------------------------------
def engine(p):
    """As long as its legs: an intake at the shoulder, a long banded barrel, and a ring of copper petals far behind."""
    at = ENGINE
    top = at + V(0, 0, 2.15)
    p.joint(at + V(-0.6, 0.1, 0), at + V(-1.0, 0.1, 0), 0.62)
    p.lathe(top, top - V(0, 0, 1),
            [(0, 0.2, "recess"), (0.1, 0.72, "recess"), (-0.12, 0.8, "steel"), (-0.16, 0.88, "steel"), (0.0, 0.97, "steel"), (0.16, 1.02, "armor"), (1.15, 1.18, "armor"), (1.17, 1.1, "recess"), (1.25, 1.1, "recess"), (1.27, 1.2, "armor"), (2.0, 1.22, "armor"),
             (2.02, 1.3, "accent"), (2.62, 1.3, "accent"), (2.64, 1.16, "recess"), (2.78, 1.16, "recess"), (2.8, 1.2, "armor"), (4.9, 1.06, "armor"), (4.92, 0.96, "recess"), (5.02, 0.92, "frame"), (5.5, 0.9, "frame"), (5.52, 1.0, "steel"),
             (5.72, 1.0, "steel"), (5.74, 0.9, "recess"), (5.9, 0.9, "steel"), (6.42, 0.98, "steel"), (6.5, 0.94, "burnt"), (6.5, 0.76, "burnt"), (6.1, 0.62, "burnt"), (6.0, 0.4, "heat"), (5.98, 0.02, "heat")], "armor", 36)
    # Long plates laid along the barrel, slots that glow between them, clamps over the ring.
    for i, (q, out) in enumerate(around(8, 1.13, 0.5)):
        z = top - V(0, 0, 3.85)
        if i % 2:
            p.beam(z + q + V(0, 0, 0.9), z + q * 0.95 - V(0, 0, 0.85), 0.62, 0.12, "armor", 0.04, up=out)
            p.bolt(z + q * 1.06 + V(0, 0, 0.7), out, 0.05)
            p.bolt(z + q * 1.03 - V(0, 0, 0.66), out, 0.05)
        else:
            p.beam(z + q * 0.99 + V(0, 0, 0.55), z + q * 0.95 - V(0, 0, 0.55), 0.34, 0.08, "recess", 0.02, up=out)
            for k in range(4):
                p.beam(z + q * 1.02 + V(0, 0, 0.42 - 0.27 * k), z + q * 1.02 + V(0, 0, 0.3 - 0.27 * k), 0.26, 0.05, "heat", 0.01, up=out)
        p.beam(top + out * 1.29 - V(0, 0, 2.12), top + out * 1.29 - V(0, 0, 2.52), 0.3, 0.12, "dark", 0.03, up=out)
        p.beam(top + out * 1.06 - V(0, 0, 0.3), top + out * 1.17 - V(0, 0, 0.98), 0.4, 0.09, "armor" if i % 2 else "dark", 0.03, up=out)
        p.piston(top + out * 0.98 - V(0, 0, 5.05), top + out * 1.02 - V(0, 0, 6.4), 0.055)
    # A fairing down the outside, which gives it its line, and a keel behind.
    shell(p, at + V(1.18, -0.1, 1.9), at + V(1.02, -0.15, -3.1), [(0, 0.3, 0.12, 0.2, 0.03), (0.3, 1.0, 0.32, 0.3, 0.12), (0.7, 0.8, 0.28, 0.3, 0.12), (1, 0.16, 0.06, 0.2)], "armor", up=(1, 0, 0), cuts=(0.4,), tech=0, bands=((0.4, 0.5, "accent"),))
    shell(p, at + V(0.1, -1.18, 1.5), at + V(0.1, -1.0, -2.6), [(0, 0.2, 0.1, 0.2, 0.03), (0.35, 0.66, 0.34, 0.3, 0.12), (1, 0.12, 0.06, 0.2)], "dark", up=(0, -1, 0), tech=0)
    for i in range(5):
        t = 2 * math.pi * i / 5 + 0.3
        p.beam(top + V(0.16 * math.cos(t), 0.16 * math.sin(t), 0.02), top + V(0.8 * math.cos(t), 0.8 * math.sin(t), 0.02), 0.07, 0.24, "steel", 0.02, up=(0, 0, 1))
    p.mark(at + V(8, -0.1, -0.9), (-1, 0, 0), (0, 0, 1), 0.7, 0.36, "danger")
    p.mark(at + V(-0.42, -8, 0.95), (0, 1, 0), (0, 0, 1), 0.62, 0.44, "number")


def petal(p, i):
    t = 2 * math.pi * (i + 0.5) / PETALS
    out, along = V(math.cos(t), math.sin(t), 0), V(-math.sin(t), math.cos(t), 0)
    at = ENGINE + out * HINGE - V(0, 0, LIP)
    w = 2 * HINGE * math.tan(math.pi / PETALS)
    shell(p, at + V(0, 0, 0.06), at + out * 0.2 - V(0, 0, 0.72), [(0, w * 0.92, 0.09, 0.07, 0.05, 0, 0.05), (1, w * 1.1, 0.08, 0.06, 0.06, 0, 0.05)], "steel", up=out, tech=0, lip=0.03, steps=2)
    shell(p, at + out * 0.2 - V(0, 0, 0.74), at + out * 0.1 - V(0, 0, 1.75), [(0, w * 1.1, 0.08, 0.06, 0.06, 0, 0.05), (0.5, w * 1.04, 0.08, 0.06, 0.06, 0, 0.05), (1, w * 0.84, 0.05, 0.05, 0.03, 0, 0.04)], "burnt", up=out, tech=0, lip=0.03, steps=2)
    p.beam(at + out * 0.13 - V(0, 0, 0.02), at + out * 0.28 - V(0, 0, 0.95), 0.18, 0.09, "dark", 0.02, up=out)
    p.cyl(at - along * w * 0.3, at + along * w * 0.3, 0.09, "steel", 10)


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "skipjack_legs": [(skirt_front, (1.1, 1.05, 9.4), "pelvis"), (skirt_side, (2.2, 0, 9.45), "pelvis"), (skirt_rear, (1.15, -1.0, 9.4), "pelvis"),
                      (thigh, mech.HIP, "pelvis"), (shin, mech.KNEE, "thigh"), (foot, mech.ANKLE, "shin"), (toe, mech.TOE, "foot")],
    "skipjack_arms": [(shoulder, mech.SHOULDER, "torso"), (upper_arm, ARM, "shoulder"), (forearm, ELBOW, "upper_arm"), (hand, WRIST, "forearm")],
    "skipjack_engines": [(engine, ENGINE, "torso")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part)
        part.finish()
        parts.append(part)

    one("skipjack_legs/pelvis", (0, 0, 9.0), None, pelvis)
    one("skipjack_torso/torso", (0, 0, 9.9), "pelvis", torso)
    one("skipjack_head/head", (0, 0.3, 14.4), "torso", head)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                above = f"{item}/{parent}_{letter}" if parent in own else parent
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        for i in range(PETALS):
            t = 2 * math.pi * (i + 0.5) / PETALS
            at = ENGINE + V(math.cos(t), math.sin(t), 0) * HINGE - V(0, 0, LIP)
            parts.append(mirrored(lambda p, i=i: petal(p, i), f"skipjack_engines/petal{i}_{letter}", at, f"skipjack_engines/engine_{letter}", side))
    parts.append(mirrored(gun, "skipjack_gun/gun_R", GRIP, "hand_R", 1))
    parts.append(mirrored(bolt, "skipjack_gun/bolt_R", V(*GRIP) + BOLT, "skipjack_gun/gun_R", 1))
    parts.append(mirrored(bulwark, "skipjack_gun/bulwark_L", STRAP, "forearm_L", -1))
    return parts


def seen_together(parts):
    """What shades what: the body, the rifle, and the shield."""
    name = lambda p: p.name.split("/")[1]
    rifle = [p for p in parts if name(p) in ("gun_R", "bolt_R")]
    shield = [p for p in parts if name(p) == "bulwark_L"]
    apart = {p.name for p in rifle + shield}
    return [[p for p in parts if p.name not in apart], rifle, shield]
