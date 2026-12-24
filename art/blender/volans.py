"""Volans: a tall, still figure with fourteen spines round its back and nothing in its hands.

Bone plates over dark iron, few and large, with a thin line of oxide where they end. A breastplate like the bow of a
ship, a pale mask with one level slit under an iron crown, open hands. Shut, the spines hang round it like a coat. When
they open they stand behind it as rays, and every one of them is a gun.

The pieces are called by their items in crates/mech-sim/src/parts.rs: `entourage` is the spines and the yoke they hang
from, and the head, torso, arms, legs, engines and shoulders are `diadem`, `corselet`, `openhand`, `procession`,
`regalia` and `vestment`. Its joints are where the standard mech has them, so any of these fits on any other mech.
"""

import math
import random

from mathutils import Vector

import mech
import moving
from ammonite import both
from kit import Part, V, mirrored
from plates import blade, hand as open_hand, shell, tasset

ARM = V(4.05, -0.1, 13.0)
# The engines, close together under the yoke, and the leaves of their nozzles.
SIDE, FLAPS = V(1.0, -2.35, 12.0), 6
NOZZLE = V(0.1, -0.42, -1).normalized()
# The hub of a fan, and how large it is.
HUB, SIZE = V(1.2, -2.55, 13.2), 1.15


def rivets(p, a, b, n, up, r=0.045):
    """A row of small bolts from a to b."""
    for k in range(n):
        p.bolt(Vector(a).lerp(Vector(b), (k + 0.5) / n), up, r)


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    shell(p, (0, 0, 7.4), (0, 0, 9.5), [(0, 0.8, 0.5, 0.6, 0.12), (0.4, 1.9, 0.85, 0.9, 0.18), (0.75, 2.75, 1.0, 1.0, 0.15), (1, 2.2, 0.85, 0.85, 0.1)], "armor")
    # A keel in front, down to a point.
    shell(p, (0, 0.95, 6.3), (0, 1.1, 9.45), [(0, 0.2, 0.08, 0.2, 0.04), (0.4, 0.85, 0.2, 0.3, 0.2), (0.85, 1.05, 0.24, 0.3, 0.24), (1, 0.8, 0.1, 0.3, 0.1)], "bone", rim="accent", tech=0)
    for k in range(4):
        z = 9.35 + 0.19 * k
        p.lathe((0, 0, z), (0, 0, z + 0.17), [(0, 1.0), (0.04, 1.16), (0.13, 1.16), (0.17, 1.0)], "steel" if k == 1 else "frame", 26)

    def side(_):
        p.joint((0.85, 0, 8.7), (1.7, 0, 8.7), 0.76)
        p.pipe([(0.7, -0.85, 9.3), (1.35, -1.1, 8.9), (1.5, -0.7, 8.1)], 0.1, "recess", ribs=1)
        p.piston((0.65, 0.85, 9.1), (1.45, 0.75, 7.9), 0.1)
    both(p, side)


BANDS = ((0.6, 0.66, "accent"), (0.74, 0.77, "accent"))


def skirt_front(p):
    p.box((1.0, 0.95, 9.35), (0.7, 0.4, 0.3), "steel", 0.05)
    tasset(p, (1.0, 1.05, 9.5), (1.5, 1.7, 5.9), 0.95, 1.2, "bone", (0.35, 1, 0.1), bands=BANDS)


def skirt_side(p):
    p.box((2.2, 0, 9.3), (0.4, 1.0, 0.3), "steel", 0.05)
    tasset(p, (1.75, 0, 9.55), (2.85, -0.1, 6.2), 1.3, 1.6, "armor", (1, 0, 0.2), rim="bone", cuts=(0.42,))
    for y in (-0.45, 0.4):
        p.piston((1.75, y, 9.2), (2.15, y, 7.6), 0.09)


def skirt_rear(p):
    p.box((0.95, -1.05, 9.35), (0.7, 0.35, 0.3), "steel", 0.05)
    tasset(p, (0.95, -1.05, 9.5), (1.4, -1.95, 5.3), 1.2, 1.45, "bone", (0.25, -1, 0.1), bands=((0.62, 0.68, "accent"),), cuts=(0.36,))
    p.piston((0.95, -0.85, 9.0), (1.15, -1.2, 7.4), 0.1)


def thigh(p):
    hip, knee = Vector(mech.HIP), Vector(mech.KNEE)
    p.joint((1.0, 0, 8.7), (2.35, 0, 8.7), 0.8)
    p.cyl(hip, knee, 0.45, "frame", 14)
    shell(p, hip.lerp(knee, 0.05), hip.lerp(knee, 0.86), [(0, 1.6, 0.95, 0.85, 0.05), (0.3, 2.0, 1.1, 0.92, 0.14), (0.75, 1.55, 0.9, 0.72, 0.12), (1, 1.25, 0.7, 0.56, 0.05)], "armor", cuts=(0.3, 0.72))
    # A long inlay of bone down the outside, with cooling slots over it.
    shell(p, hip.lerp(knee, 0.16) + V(0.98, 0.1, 0), hip.lerp(knee, 0.74) + V(0.86, 0.1, 0), [(0, 0.3, 0.1, 0.2, 0.02), (0.35, 0.78, 0.13, 0.25, 0.05), (1, 0.3, 0.08, 0.2, 0.02)], "bone", up=(1, 0.1, 0), tech=0, rim="accent")
    for k in range(4):
        q = hip.lerp(knee, 0.34 + 0.07 * k) + V(0.2, 1.02 - 0.03 * k, 0)
        p.beam(q - V(0.32, 0, 0), q + V(0.32, 0, 0), 0.07, 0.16, "dark", 0.02, up=(0, 0, 1))
    p.joint(knee - V(0.75, 0, 0), knee + V(0.75, 0, 0), 0.62)
    for s in (0.32, -0.32):
        p.piston(knee + V(s, -0.72, 1.6), knee + V(s, -0.62, 0.2), 0.12)


def shin(p):
    knee, ankle = Vector(mech.KNEE), Vector(mech.ANKLE)
    a, b = ankle.lerp(knee, 0.05), ankle.lerp(knee, 0.93)
    n = lambda t: a.lerp(b, t)
    # Bone in front, over the calf in iron. A band of oxide above the ankle.
    shell(p, a, b, [(0, 1.45, 0.72, 0.85, 0.2, 0.05), (0.2, 1.22, 0.62, 0.74, 0.22, 0.05), (0.62, 1.72, 0.86, 1.2, 0.34, 0.1), (0.85, 1.68, 0.88, 1.05, 0.34, 0.08), (1, 1.4, 0.7, 0.7, 0.22, 0)], "armor", cuts=(0.2,),
          bands=((0.05, 0.12, "accent"),), sides={0: "bone", 9: "bone", 1: "bone", 8: "bone"})
    shell(p, n(0.16) + V(0, 0.76, 0), n(0.8) + V(0, 1.06, 0), [(0, 0.46, 0.16, 0.22, 0.08), (0.6, 0.98, 0.22, 0.32, 0.17), (1, 0.68, 0.1, 0.32, 0.1)], "bone", tech=0)
    shell(p, n(0.28) + V(0.7, -0.38, 0), n(1.05) + V(1.0, -0.55, 0), [(0, 0.4, 0.12, 0.2, 0.04), (0.45, 1.3, 0.17, 0.22, 0.08), (0.8, 1.15, 0.17, 0.22, 0.08), (1, 0.45, 0.08, 0.15, 0.02)], "armor", up=(1, -0.25, 0), tech=0.3, rim="bone")
    # The calf opens to the back round two small jets.
    for k in range(5):
        q = n(0.52 + 0.075 * k) + V(0, -1.22 + 0.02 * k, 0)
        p.beam(q - V(0.42, 0, 0), q + V(0.42, 0, 0), 0.08, 0.3, "burnt", 0.02, up=(0, -0.4, 1))
    p.piston(n(0.1) + V(0.55, -0.75, 0), n(0.44) + V(0.72, -0.85, 0), 0.09)
    p.piston(n(0.1) + V(-0.55, -0.75, 0), n(0.44) + V(-0.72, -0.85, 0), 0.09)
    for s in (0.34, -0.34):
        p.nozzle(n(0.42) + V(s, -1.15, 0), (0, -0.45, -1), 0.27, 0.65, 8)
    # The knee: a pointed plate that stands over the top of the greave.
    q = knee + V(0, 0.72, 0)
    shell(p, q + V(0, -0.05, -1.35), q + V(0, -0.1, 1.35), [(0, 0.36, 0.2, 0.15, 0.1), (0.4, 1.2, 0.34, 0.32, 0.28), (0.62, 1.26, 0.36, 0.32, 0.3), (1, 0.4, 0.05, 0.2, 0.05)], "bone", rim="accent", tech=0)
    for s in (1, -1):
        p.cyl(knee + V(s * 0.72, 0, 0), knee + V(s * 0.95, 0, 0), 0.42, "armor", 20)
        p.cyl(knee + V(s * 0.9, 0, 0), knee + V(s * 1.0, 0, 0), 0.24, "steel", 16)
    p.mark((6, -0.5, 3.4), (-1, 0, 0), (0, 0, 1), 0.7, 0.5, "number")


def foot(p):
    p.joint((1.42, -0.12, 1.15), (2.54, -0.12, 1.15), 0.5)
    shell(p, (1.98, -1.25, 0.44), (1.98, 1.42, 0.36), [(0, 0.85, 0.32, 0.4, 0, 0, 0.16), (0.5, 1.12, 0.42, 0.3, 0.05, 0, 0.2), (1, 1.36, 0.3, 0.3, 0.05, 0, 0.18)], "dark", up=(0, 0, 1))
    shell(p, (1.98, 0.3, 1.18), (1.98, 1.5, 0.66), [(0, 1.05, 0.24, 0.42, 0.12, 0, 0.16), (0.6, 1.4, 0.22, 0.4, 0.15, 0, 0.2), (1, 1.42, 0.16, 0.3, 0.12, 0, 0.18)], "armor", up=(0, 0.35, 1), rim="bone", tech=0)
    shell(p, (1.98, -1.0, 0.35), (1.98, -0.75, 1.6), [(0, 0.9, 0.32, 0.34, 0, 0.05, 0.16), (0.5, 0.84, 0.28, 0.4, 0, 0.12, 0.15), (1, 0.55, 0.16, 0.22, 0, 0.05, 0.1)], "armor")


def toe(p):
    p.joint((1.45, 1.32, 0.42), (2.51, 1.32, 0.42), 0.25)
    shell(p, (1.98, 1.36, 0.32), (1.98, 3.3, 0.18), [(0, 1.34, 0.36, 0.3, 0.1, 0, 0.18), (0.4, 1.16, 0.3, 0.2, 0.1, 0, 0.16), (0.85, 0.72, 0.16, 0.16, 0.06, 0, 0.1), (1, 0.28, 0.06, 0.13, 0.02, 0, 0.04)], "bone", up=(0, 0, 1), tech=0)


# Body ------------------------------------------------------------------------------------------
def torso(p):
    for k in range(6):
        z, r = 9.75 + 0.2 * k, 0.86 - 0.1 * math.sin(math.pi * (k + 0.5) / 6)
        with p.at(scale=(1.15, 0.88, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.17), [(0, r * 0.86, "recess"), (0.04, r), (0.13, r), (0.17, r * 0.86, "recess")], "steel" if k % 3 == 1 else "frame", 26)
    # A narrow ribcage, and before it a breastplate like the bow of a ship.
    shell(p, (0, 0, 10.5), (0, -0.1, 14.1), [(0, 1.7, 0.85, 0.85), (0.35, 2.9, 1.12, 1.15), (0.8, 3.75, 1.15, 1.35), (1, 2.3, 0.65, 0.95)], "armor")
    shell(p, (0, 0.58, 10.35), (0, 0.48, 14.0), [(0, 0.75, 0.48, 0.3, 0.2), (0.3, 1.85, 0.8, 0.4, 0.48), (0.68, 3.15, 1.0, 0.5, 0.8), (0.9, 2.85, 0.65, 0.5, 0.48), (1, 1.8, 0.28, 0.5, 0.16)], "bone", cuts=(0.34,), bands=((0.0, 0.1, "accent"),))
    blade(p, [(0, 1.64, 10.8), (0, 2.26, 12.4), (0, 1.86, 13.5)], [(0, 0.1, 0.1), (0.5, 0.34, 0.22), (1, 0.1, 0.1)], "accent")

    def side(s):
        # The collar, open in front.
        shell(p, (0.58, -0.2, 13.65), (1.12, -0.38, 15.2), [(0, 1.3, 0.95, 0.75), (0.7, 0.75, 0.8, 0.65), (1, 0.28, 0.45, 0.45)], "bone", up=(0.35, 1, 0), rim="accent", tech=0)
        p.joint((1.4, -0.1, 13.0), (2.7, -0.1, 13.0), 0.82)
        # Slots under the breastplate, where the ribs show.
        for k in range(4):
            z = 11.15 + 0.32 * k
            p.beam((0.95 + 0.17 * k, 0.86, z), (1.4 + 0.12 * k, 0.45, z + 0.05), 0.09, 0.2, "dark", 0.02, up=(0, 0, 1))
        rivets(p, (0.5, 1.18, 13.55), (1.05, 0.98, 13.3), 4, (0.2, 1, 0.3))
        p.piston((0.7, 0.95, 10.9), (1.9, 0.75, 12.6), 0.13)
        p.pipe([(1.0, -0.5, 9.9), (1.4, -0.75, 10.7), (1.7, -0.9, 11.6)], 0.13, "recess", ribs=1)
    both(p, side)
    p.cyl((0, 0, 13.6), (0, 0.1, 14.7), 0.46, "frame", 16)
    # What is behind it: a plate that the yoke and the engines are bolted to.
    shell(p, (0, -1.35, 10.6), (0, -1.3, 13.9), [(0, 1.2, 0.5, 0.35, 0, 0.08), (0.5, 2.6, 0.55, 0.45, 0, 0.2), (1, 1.9, 0.5, 0.3, 0, 0.08)], "armor", rim="bone")
    p.mark((-0.95, 6, 12.7), (0.1, -1, 0), (0, 0, 1), 0.6, 0.42, "number")
    p.mark((0, -6, 11.4), (0, 1, 0), (0, 0, 1), 1.1, 0.28, "name")


def head(p):
    """A pale mask with one level slit under an iron crown that rises to the back."""
    k = dict(tech=0, lip=0.04)
    with p.at((0, 0.12, 14.42)):
        p.lathe((0, 0, -0.35), (0, 0, 0.2), [(0, 0.42, "recess"), (0.2, 0.5, "frame"), (0.4, 0.42, "recess"), (0.55, 0.46)], "frame", 18)
        shell(p, (0, 0, 0.1), (0, -0.1, 1.6), [(0, 0.55, 0.4, 0.35, 0.1), (0.35, 0.92, 0.55, 0.62, 0.12), (0.8, 0.95, 0.5, 0.75, 0.1), (1, 0.7, 0.3, 0.6)], "armor", **k)
        shell(p, (0, 0.2, -0.22), (0, 0.26, 0.8), [(0, 0.42, 0.3, 0.2, 0.1), (0.4, 0.74, 0.44, 0.3, 0.17), (1, 0.98, 0.42, 0.3, 0.16)], "bone", inside="bone", deep=0.0, **k)
        for s in (1, -1):
            p.box((s * 0.2, 0.78, 0.2), (0.06, 0.1, 0.42), "recess", 0.01, rot=(0, 0, -s * 20))
        p.box((0, 0.74, 0.9), (0.8, 0.12, 0.06), "sensor", 0.02)
        p.box((0, 0.8, 0.98), (0.9, 0.2, 0.05), "dark", 0.01)
        p.box((0, 0.8, 0.82), (0.88, 0.16, 0.05), "dark", 0.01)
        for s in (1, -1):
            p.lathe((s * 0.4, 0.02, 0.62), (s * 0.64, 0.02, 0.62), [(0, 0.3, "armor"), (0.12, 0.3, "steel"), (0.18, 0.22, "dark"), (0.2, 0.12, "steel"), (0.26, 0.1, "steel")], "armor", 18)
            for i in range(3):
                p.box((s * 0.42, 0.52 - 0.05 * i, 0.02 + 0.12 * i), (0.12, 0.05, 0.05), "recess", 0.01, rot=(0, 0, -s * 42))
            p.pipe([(s * 0.2, -0.42, 0.75), (s * 0.34, -0.62, 0.3), (s * 0.3, -0.4, -0.3)], 0.06, "recess", ribs=1)
        shell(p, (0, 0.85, 1.1), (0, -1.35, 1.75), [(0, 0.5, 0.1, 0.12, 0.05), (0.18, 0.98, 0.2, 0.2, 0.08), (0.55, 1.12, 0.3, 0.45, 0.12), (1, 0.5, 0.12, 0.2, 0.04)], "armor", up=(0, 0.3, 1), inside="armor", deep=0.0, **k)
        for s in (1, -1):
            shell(p, (s * 0.5, 0.3, 0.2), (s * 0.5, -1.25, 1.2), [(0, 0.12, 0.06, 0.08), (0.35, 0.6, 0.12, 0.14), (1, 0.14, 0.05, 0.08)], "bone", up=(s, 0, 0.1), inside="bone", deep=0.0, **k)


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    p.joint((2.3, -0.1, 13.0), (4.45, -0.1, 13.0), 0.72)
    shell(p, (2.75, -0.1, 13.35), (4.75, -0.1, 13.0), [(0, 1.5, 0.45, 0.6, 0.1), (0.5, 1.9, 0.5, 0.7, 0.15), (1, 1.3, 0.3, 0.7, 0.1)], "armor", up=(0.2, 0, 1), rim="bone", tech=0)
    p.pipe([(2.4, -0.8, 13.5), (3.1, -1.15, 13.6), (3.8, -0.8, 13.2)], 0.12, "recess", ribs=1)


def upper_arm(p):
    elbow = Vector(mech.ELBOW)
    p.cyl(ARM, elbow, 0.42, "frame", 14)
    shell(p, ARM.lerp(elbow, 0.04), ARM.lerp(elbow, 0.82), [(0, 1.3, 0.72, 0.72), (0.35, 1.5, 0.82, 0.8), (1, 1.1, 0.62, 0.62)], "armor", up=(1, 0.4, 0), cuts=(0.34, 0.7))
    shell(p, ARM.lerp(elbow, 0.3) + V(0.7, 0.05, 0), ARM.lerp(elbow, 0.78) + V(0.6, 0.05, 0), [(0, 0.7, 0.14, 0.2, 0.05), (0.6, 0.62, 0.14, 0.2, 0.05), (1, 0.2, 0.08, 0.2, 0.02)], "bone", up=(1, 0.1, 0), tech=0, rim="accent")
    p.joint(elbow - V(0, 0.75, 0), elbow + V(0, 0.75, 0), 0.6)
    p.piston(elbow + V(-0.55, 0.1, 0.2), elbow + V(-0.7, 0.1, 1.9), 0.12)


def forearm(p):
    elbow, wrist = Vector(mech.ELBOW), Vector(mech.WRIST)
    p.cyl(elbow, wrist, 0.36, "frame", 14)
    shell(p, elbow.lerp(wrist, 0.04), elbow.lerp(wrist, 0.97), [(0, 1.25, 0.72, 0.6, 0.1), (0.3, 1.75, 0.94, 0.78, 0.2), (0.8, 1.32, 0.72, 0.64, 0.18), (1, 1.62, 0.86, 0.78, 0.15)], "bone", up=(1, 0.15, 0), cuts=(0.8,),
          bands=((0.87, 0.94, "accent"),), sides={3: "armor", 4: "armor", 5: "armor", 6: "armor"})
    along = lambda t: elbow.lerp(wrist, t)
    # Iron let into the inside of it, with slots, and the ram that turns the hand.
    shell(p, along(0.2) + V(0.05, 0.6, 0), along(0.8) + V(0.05, 0.5, 0), [(0, 0.3, 0.1, 0.2, 0.02), (0.3, 0.72, 0.16, 0.2, 0.06), (1, 0.36, 0.1, 0.2, 0.02)], "armor", up=(0.1, 1, 0), tech=0, rim="accent")
    for k in range(5):
        q = along(0.32 + 0.075 * k) + V(-0.72 + 0.015 * k, 0, 0)
        p.beam(q - V(0, 0.34, 0), q + V(0, 0.34, 0), 0.07, 0.16, "dark", 0.02, up=(0, 0, 1))
    for s in (1, -1):
        p.piston(along(0.72) + V(0, s * 0.55, 0), along(1.02) + V(0, s * 0.3, 0), 0.08)
    p.lathe(along(0.9), along(1.04), [(0, 0.5, "dark"), (0.1, 0.58, "steel"), (0.28, 0.58, "steel"), (0.34, 0.46, "recess")], "steel", 22)
    for s in (1, -1):
        p.cyl(elbow + V(0, s * 0.72, 0), elbow + V(0, s * 0.9, 0), 0.4, "armor", 20)
        p.cyl(elbow + V(0, s * 0.86, 0), elbow + V(0, s * 0.96, 0), 0.2, "steel", 14)
    p.mark((9, 0, 8.4), (-1, 0, 0), (0, 0, 1), 0.8, 0.22, "code")


def hand(p):
    """Open, and empty."""
    open_hand(p, Vector(mech.WRIST) + V(0, 0, -0.32), (0, 0.08, -1), (-1, 0.35, 0), 1.3, 24, back="bone")


# Shoulders -------------------------------------------------------------------------------------
def rack(p):
    """Three plates laid over each other like the covers of a gill. The missiles look out from under them, back and up."""
    p.beam((3.1, -0.5, 13.6), (3.6, -0.5, 14.4), 0.7, 0.9, "frame", 0.1)
    for i, (turn, long, wide) in enumerate(((-6, 3.75, 3.3), (10, 3.35, 3.0), (26, 2.85, 2.6))):
        a = V(1.95 + 0.14 * i, -0.1, 15.0 - 0.46 * i)
        t = math.radians(38 + turn)
        d = V(math.cos(t), 0, -math.sin(t))
        shell(p, a, a + d * long, [(0, wide * 0.75, 0.38, 0.5, 0.1), (0.5, wide, 0.46, 0.4, 0.2), (1, wide * 0.45, 0.13, 0.3, 0.1)], ("bone", "armor", "bone")[i], up=(math.sin(t), 0, math.cos(t)), rim="accent" if i == 0 else None)
        rivets(p, a + d * 0.55 + V(0, 0.5 * wide, 0) * 0.62 + V(math.sin(t), 0, math.cos(t)) * 0.44, a + d * long * 0.8 + V(0, 0.5 * wide, 0) * 0.62 + V(math.sin(t), 0, math.cos(t)) * 0.38, 7, (math.sin(t), 0.2, math.cos(t)))
    # Five tubes a side in the gap behind.
    for k in range(5):
        at = V(2.75 + 0.42 * k, -1.35 + 0.02 * k, 14.55 - 0.33 * k)
        p.lathe(at + V(0, 0.55, -0.45), at + V(0, -0.35, 0.28), [(0, 0.2, "steel"), (0.1, 0.24, "dark"), (0.85, 0.24, "dark"), (0.9, 0.27, "steel"), (1.12, 0.27, "steel"), (1.14, 0.18, "recess"), (0.95, 0.16, "recess"), (0.94, 0.1, "sensor"), (0.98, 0.02, "sensor")], "dark", 14)
    p.mark((5.2, 0.4, 20), (-0.25, 0, -1), (-1, 0, 0.6), 1.2, 1.2, "fish")
    p.mark((3.6, 8, 14.0), (0, -1, 0), (0, 0, 1), 0.9, 0.5, "number")


# Engines ---------------------------------------------------------------------------------------
def engine(p):
    """Two slim ones, close together, with a leaf of bone over each."""
    at = SIDE
    p.beam(at + V(-0.3, 1.1, 0.3), at + V(0, 0.1, 0.1), 0.9, 0.7, "frame", 0.1)
    top, low = at - NOZZLE * 1.3, at + NOZZLE * 1.7
    p.lathe(top, low, [(0, 0.4, "steel"), (0.12, 0.62, "steel"), (0.5, 0.74, "dark"), (1.5, 0.76, "dark"), (1.55, 0.68, "recess"), (1.75, 0.68, "recess"), (1.8, 0.8, "steel"), (2.1, 0.78, "steel"), (2.15, 0.66, "burnt"), (2.9, 0.72, "burnt"), (3.0, 0.68, "burnt"), (2.5, 0.54, "burnt"), (2.2, 0.32, "heat"), (2.18, 0.02)], "dark", 26)
    # The leaf, and cooling plates that look out from under it.
    shell(p, at + NOZZLE * 1.35 + V(0.1, -0.72, 0), at - NOZZLE * 1.5 + V(0, -0.55, 0), [(0, 0.5, 0.1, 0.15, 0.05), (0.4, 1.15, 0.2, 0.2, 0.12), (0.85, 1.05, 0.2, 0.2, 0.12), (1, 0.5, 0.08, 0.2, 0.04)], "bone", up=(0.15, -1, 0.1), rim="accent", tech=0)
    for k in range(5):
        q = at + NOZZLE * (0.95 - 0.42 * k) + V(0.72, -0.1, 0)
        p.beam(q, q + V(0.55, -0.12, 0.1), 0.07, 0.75, "burnt", 0.02, up=(0, 0, 1))
    p.mark((at.x, at.y - 6, at.z + 0.6), (0, 1, 0), (0, 0, 1), 0.45, 0.35, "number")


def flap_pivot(i):
    t = 2 * math.pi * (i + 0.5) / FLAPS
    x = V(1, 0, 0)
    x = (x - NOZZLE * x.dot(NOZZLE)).normalized()
    out = x * math.cos(t) + NOZZLE.cross(x) * math.sin(t)
    return SIDE + NOZZLE * 1.62 + out * 0.68, out


def flap(p, i):
    at, out = flap_pivot(i)
    shell(p, at - NOZZLE * 0.1, at + NOZZLE * 0.95 - out * 0.04, [(0, 0.66, 0.05, 0.05, 0, 0, 0.03), (0.6, 0.6, 0.05, 0.05, 0, 0, 0.03), (1, 0.32, 0.03, 0.04, 0, 0, 0.02)], "burnt", up=out, tech=0, lip=0.02, inside="burnt")


# The spines ------------------------------------------------------------------------------------
def yoke(p):
    """The yoke that both fans hang from, round the back of the neck."""
    p.pipe([(-1.5, -2.2, 13.35), (-0.8, -2.0, 13.75), (0.8, -2.0, 13.75), (1.5, -2.2, 13.35)], 0.36, "frame", 12)
    shell(p, (0, -1.95, 12.7), (0, -1.85, 14.35), [(0, 0.7, 0.3, 0.35, 0, 0.08), (0.5, 1.35, 0.32, 0.42, 0, 0.16), (1, 0.6, 0.2, 0.25, 0, 0.05)], "bone", rim="accent", tech=0)
    for s in (1, -1):
        p.pipe([(s * 0.5, -1.5, 11.8), (s * 0.95, -1.9, 12.3), (s * 1.1, -2.1, 12.9)], 0.15, "recess", ribs=1)


def hub(p):
    with p.at(HUB, scale=(SIZE,) * 3), p.at(-moving.HUB):
        moving.bearing(p)


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "procession": [(skirt_front, (1.0, 1.05, 9.4), "pelvis"), (skirt_side, (2.1, 0, 9.4), "pelvis"), (skirt_rear, (1.0, -1.1, 9.4), "pelvis"),
                   (thigh, mech.HIP, "pelvis"), (shin, mech.KNEE, "thigh"), (foot, mech.ANKLE, "shin"), (toe, mech.TOE, "foot")],
    "openhand": [(shoulder, mech.SHOULDER, "torso"), (upper_arm, ARM, "shoulder"), (forearm, mech.ELBOW, "upper_arm"), (hand, mech.WRIST, "forearm")],
    "vestment": [(rack, (3.4, -0.3, 14.2), "torso")],
    "regalia": [(engine, SIDE, "torso")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part)
        part.finish()
        parts.append(part)

    one("procession/pelvis", (0, 0, 9.0), None, pelvis)
    one("corselet/torso", (0, 0, 9.9), "pelvis", torso)
    one("diadem/head", (0, 0.15, 14.4), "torso", head)
    one("entourage/yoke", (0, -1.9, 13.4), "torso", yoke)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                if parent in own:
                    above = f"{item}/{parent}_{letter}"
                else:
                    above = "procession/pelvis" if parent == "pelvis" else "torso"
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        for i in range(FLAPS):
            parts.append(mirrored(lambda p, i=i: flap(p, i), f"regalia/petal{i}_{letter}", flap_pivot(i)[0], f"regalia/engine_{letter}", side))
        parts.append(mirrored(hub, f"entourage/hub_{letter}", HUB, "torso", side))
        for name, pivot, build in moving.fins(HUB, SIZE):
            parts.append(mirrored(build, f"entourage/{name}_{letter}", pivot, "torso", side))
    return parts
