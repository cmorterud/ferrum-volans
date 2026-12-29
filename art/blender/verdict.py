"""Verdict: tall, narrow and black, in a long coat of thin plates, with a rifle longer than itself in one hand and the
other hand behind its back.

Glossy black over gunmetal, every plate edged in worn silver. Its helm is two upright shells that don't quite meet, and in
the gap between them stands one line of light. Six leaves lie round its neck like a collar that is turned down. They
stand up round its head before it fires. A mantle of three long plates hangs from the shoulder that it turns away.

The pieces are called by their items in crates/mech-sim/src/parts.rs: `foregone` is the rifle, and the head, torso, arms,
legs, engines and shoulders are `blackcap`, `tribunal`, `bailiff`, `gown`, `adjournment` and `mantle`. Its shoulders are as
high as the standard mech's, so its parts fit on any other. Its legs reach further down, and stand it up that much taller.
How it holds the rifle is in crates/mech-art/src/holds.rs, which has GRIP, FIST and CARRIED too.
"""

import math
import random

from mathutils import Vector

from ammonite import both
from kit import Part, V, basis, mirrored
from marlin import drum, jet, rivets, slots
from plates import blade, hand as plated_hand, shell, tasset

# The ground is this far under where the standard mech has it.
DEEP = -1.9
HIP, KNEE, ANKLE, TOE = V(1.15, 0, 8.7), V(1.32, 0.15, 3.85), V(1.48, -0.12, DEEP + 1.15), V(1.48, 1.32, DEEP + 0.42)
SHOULDER, ARM, ELBOW, WRIST = V(1.7, -0.1, 13.05), V(3.15, -0.1, 13.0), V(3.3, -0.1, 9.75), V(3.35, 0.05, 6.6)
# Where the engines hang, and the way they blow.
SIDE = V(0.78, -1.75, 11.9)
NOZZLE = V(0.07, -0.4, -1).normalized()
# The rifle: its pivot is on the line of its bore, over the fist that aims it. FIST is where that closes, from there, and
# CARRIED how far along the barrel the hand is that rests on it.
GRIP = V(3.2, 5.4, 13.45)
FIST = V(0, 0, -1.2)
CARRIED = 5.5
BUTT, BODY, END = -3.9, 3.6, 17.9
# The leaves of the collar: how far round from ahead, and how tall.
LEAVES = ((42, 1.7), (88, 2.35), (134, 3.0))


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    shell(p, (0, 0, 7.6), (0, 0, 9.6), [(0, 0.5, 0.4, 0.5, 0.1), (0.4, 1.3, 0.68, 0.72, 0.16), (0.75, 1.85, 0.8, 0.82, 0.14), (1, 1.55, 0.7, 0.7, 0.1)], "dark")
    # One long tongue in front, down between the thighs, with a line of silver laid down it.
    shell(p, (0, 0.86, 5.2), (0, 0.9, 9.75), [(0, 0.1, 0.05, 0.14, 0.03), (0.3, 0.5, 0.13, 0.2, 0.12), (0.75, 0.78, 0.18, 0.26, 0.18), (1, 0.6, 0.1, 0.26, 0.1)], "armor", rim="bone", cuts=(0.38, 0.7), tech=0)
    blade(p, [(0, 1.1, 6.0), (0, 1.27, 7.9), (0, 1.18, 9.4)], [(0, 0.04, 0.05), (0.5, 0.1, 0.09), (1, 0.05, 0.05)], "bone")
    # The belt that the coat hangs from.
    for k in range(3):
        z = 9.42 + 0.2 * k
        with p.at(scale=(1.25, 0.95, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.18), [(0, 0.78, "recess"), (0.03, 0.96), (0.15, 0.96), (0.18, 0.78, "recess")], "bone" if k == 1 else "frame", 28)
    p.box((0, 1.02, 9.71), (0.52, 0.2, 0.46), "steel", 0.05)
    p.box((0, 1.12, 9.71), (0.08, 0.06, 0.32), "sensor", 0.01)

    def side(_):
        drum(p, (0.5, 0, 8.7), (1.2, 0, 8.7), 0.6)
        p.pipe([(0.45, -0.66, 9.35), (0.9, -0.84, 9.0), (1.0, -0.55, 8.2)], 0.075, "recess", ribs=1)
        p.piston((0.46, 0.64, 9.2), (1.0, 0.58, 8.0), 0.08)
        rivets(p, (0.24, 1.08, 7.4), (0.3, 1.14, 9.1), 6, (0.35, 1, 0), 0.03)
    both(p, side)


def coat(p, at, tip, wide, up, cuts=(0.3, 0.62), slot=True):
    """One of its plates: thin and long, hinged at the belt, split across so that it bends, and cut to a point."""
    at, tip, up = Vector(at), Vector(tip), Vector(up).normalized()
    d = (tip - at)
    along = d.normalized().cross(up).normalized()
    p.beam(at - along * wide * 0.32 + V(0, 0, 0.02), at + along * wide * 0.32 + V(0, 0, 0.02), 0.24, 0.24, "steel", 0.05, up=up)
    p.cyl(at - along * wide * 0.4, at + along * wide * 0.4, 0.1, "frame", 12)
    tasset(p, at, tip, wide * 0.74, wide, "armor", up, rim="bone", thick=0.085, cuts=cuts, point=0.26)
    # A keel down its middle, so that light runs along it.
    q = lambda t, out=0.1: at + d * t + up * out
    blade(p, [q(0.1), q(0.5, 0.12), q(0.86)], [(0, 0.05, 0.04), (0.5, 0.12, 0.07), (1, 0.03, 0.04)], "bone" if slot else "accent", up=up)
    if slot:
        slots(p, q(0.4) + along * wide * 0.25, q(0.55) + along * wide * 0.27, 6, wide * 0.22, up + V(0, 0, 0.8), along, "recess", 0.05)
    for s in (1, -1):
        rivets(p, q(0.06, 0.09) + along * s * wide * 0.26, q(0.24, 0.09) + along * s * wide * 0.33, 4, up, 0.028)


def skirt_front(p):
    coat(p, (0.98, 0.72, 9.75), (1.62, 1.62, 3.1), 0.84, (0.55, 1, 0.12))
    p.mark((1.7, 6, 7.4), (0, -1, 0), (0, 0, 1), 0.36, 0.2, "small")


def skirt_side(p):
    coat(p, (1.42, 0.1, 9.75), (2.42, 0.1, 1.9), 1.05, (1, 0.12, 0.14), cuts=(0.28, 0.56, 0.8))
    p.piston((1.3, -0.22, 9.4), (1.6, -0.25, 7.8), 0.06)


def skirt_rear(p):
    coat(p, (1.05, -0.72, 9.75), (1.95, -1.75, 1.2), 1.05, (0.75, -1, 0.14), cuts=(0.28, 0.56, 0.8))
    p.piston((0.95, -0.6, 9.4), (1.2, -0.95, 7.8), 0.06)


def train(p):
    """The two longest hang behind, side by side."""
    for s in (1, -1):
        coat(p, (s * 0.42, -0.92, 9.75), (s * 0.66, -2.35, 0.55), 0.94, (s * 0.18, -1, 0.14), cuts=(0.25, 0.5, 0.76), slot=False)


def thigh(p):
    n = lambda t: HIP.lerp(KNEE, t)
    p.joint((0.65, 0, 8.7), (1.7, 0, 8.7), 0.62)
    p.cyl(HIP, KNEE, 0.34, "frame", 14)
    shell(p, n(0.05), n(0.88), [(0, 1.15, 0.7, 0.64, 0.05), (0.3, 1.38, 0.8, 0.7, 0.12), (0.75, 1.06, 0.62, 0.52, 0.1), (1, 0.88, 0.5, 0.42, 0.05)], "dark", cuts=(0.34, 0.7))
    shell(p, n(0.1) + V(0.04, 0.68, 0), n(0.8) + V(0.02, 0.58, 0), [(0, 0.44, 0.09, 0.2, 0.06), (0.4, 0.86, 0.13, 0.24, 0.13), (1, 0.34, 0.07, 0.2, 0.05)], "armor", rim="bone", tech=0, cuts=(0.55,))
    shell(p, n(0.24) + V(0.66, -0.05, 0), n(0.82) + V(0.5, -0.05, 0), [(0, 0.36, 0.08, 0.18, 0.03), (0.35, 0.64, 0.1, 0.18, 0.05), (1, 0.24, 0.05, 0.18, 0.02)], "armor", up=(1, -0.05, 0), tech=0)
    for x in (-0.2, 0.04):
        p.pipe([n(0.1) + V(x, -0.68, 0), n(0.4) + V(x * 1.2, -0.82, 0), n(0.72) + V(x, -0.62, 0), n(0.9) + V(x, -0.4, 0)], 0.065, "recess", ribs=1)
    p.joint(KNEE - V(0.56, 0, 0), KNEE + V(0.56, 0, 0), 0.47)
    for s in (0.24, -0.24):
        p.piston(KNEE + V(s, -0.55, 1.7), KNEE + V(s, -0.47, 0.2), 0.09)


def shin(p):
    a, b = ANKLE.lerp(KNEE, 0.04), ANKLE.lerp(KNEE, 0.94)
    n = lambda t: a.lerp(b, t)
    shell(p, a, b, [(0, 1.02, 0.5, 0.6, 0.18, 0.05), (0.2, 0.8, 0.4, 0.5, 0.2, 0.05), (0.62, 1.18, 0.6, 0.9, 0.3, 0.1), (0.85, 1.2, 0.64, 0.78, 0.3, 0.08), (1, 1.0, 0.52, 0.52, 0.18, 0)], "armor", cuts=(0.2, 0.52))
    # A greave over the front, one plate from the knee to the foot, with a keel like a knife.
    shell(p, n(0.06) + V(0, 0.5, 0), n(0.93) + V(0, 0.62, 0), [(0, 0.46, 0.14, 0.2, 0.14), (0.3, 0.6, 0.16, 0.24, 0.2), (0.75, 0.84, 0.2, 0.28, 0.28), (1, 0.5, 0.1, 0.24, 0.12)], "armor", rim="bone", tech=0, cuts=(0.62,))
    blade(p, [n(0.1) + V(0, 0.8, 0), n(0.5) + V(0, 1.0, 0), n(0.88) + V(0, 0.98, 0)], [(0, 0.05, 0.05), (0.5, 0.09, 0.1), (1, 0.05, 0.05)], "bone")
    # The calf opens to the back round two small jets.
    slots(p, n(0.5) + V(0, -0.9, 0), n(0.8) + V(0, -0.86, 0), 7, 0.58, (0, -0.4, 1), (1, 0, 0))
    for s in (0.24, -0.24):
        jet(p, n(0.42) + V(s, -0.84, 0), (0, -0.45, -1), 0.2, 0.54)
        p.piston(n(0.07) + V(s * 1.6, -0.55, 0), n(0.4) + V(s * 1.9, -0.66, 0), 0.06)
    # The knee stands up in a tall narrow point.
    q = KNEE + V(0, 0.5, 0)
    shell(p, q + V(0, 0, -0.9), q + V(0, -0.02, 1.7), [(0, 0.3, 0.1, 0.2, 0.08), (0.36, 0.86, 0.28, 0.28, 0.22), (0.55, 0.8, 0.28, 0.28, 0.24), (1, 0.1, 0.04, 0.16, 0.04)], "armor", tech=0, rim="bone")
    for s in (1, -1):
        p.cyl(KNEE + V(s * 0.54, 0, 0), KNEE + V(s * 0.72, 0, 0), 0.33, "armor", 20)
        p.cyl(KNEE + V(s * 0.68, 0, 0), KNEE + V(s * 0.77, 0, 0), 0.18, "steel", 16)
    p.mark((6, -0.35, 1.2), (-1, 0, 0), (0, 0, 1), 0.46, 0.34, "number")


def foot(p):
    x, g = ANKLE.x, DEEP
    p.joint((x - 0.44, -0.12, g + 1.15), (x + 0.44, -0.12, g + 1.15), 0.4)
    shell(p, (x, -1.1, g + 0.44), (x, 1.42, g + 0.36), [(0, 0.6, 0.26, 0.4, 0, 0, 0.14), (0.5, 0.8, 0.36, 0.28, 0.05, 0, 0.18), (1, 0.98, 0.26, 0.3, 0.05, 0, 0.16)], "dark", up=(0, 0, 1))
    shell(p, (x, 0.2, g + 1.16), (x, 1.54, g + 0.6), [(0, 0.72, 0.2, 0.4, 0.14, 0, 0.14), (0.6, 1.0, 0.19, 0.38, 0.17, 0, 0.18), (1, 1.02, 0.14, 0.28, 0.13, 0, 0.16)], "armor", up=(0, 0.35, 1), rim="bone", tech=0)
    # A heel like a block, high and narrow.
    shell(p, (x, -0.95, g + 0.05), (x, -0.62, g + 1.6), [(0, 0.46, 0.3, 0.32, 0, 0.05, 0.1), (0.5, 0.56, 0.24, 0.3, 0, 0.1, 0.12), (1, 0.34, 0.12, 0.18, 0, 0.05, 0.08)], "armor", tech=0, rim="bone")
    for s in (0.3, -0.3):
        p.piston((x + s, 0.32, g + 1.0), (x + s, -0.1, g + 1.75), 0.055)


def toe(p):
    x, g = TOE.x, DEEP
    drum(p, (x - 0.42, 1.32, g + 0.42), (x + 0.42, 1.32, g + 0.42), 0.23)
    shell(p, (x, 1.36, g + 0.32), (x, 3.75, g + 0.14), [(0, 0.98, 0.32, 0.3, 0.1, 0, 0.16), (0.35, 0.84, 0.28, 0.2, 0.12, 0, 0.14), (0.8, 0.44, 0.15, 0.13, 0.07, 0, 0.07), (1, 0.1, 0.05, 0.1, 0.02, 0, 0.03)], "armor", up=(0, 0, 1), tech=0, cuts=(0.42,))
    blade(p, [(x, 1.7, g + 0.73), (x, 2.6, g + 0.6), (x, 3.6, g + 0.28)], [(0, 0.08, 0.07), (0.4, 0.1, 0.08), (1, 0.04, 0.05)], "bone", up=(0, 0, 1))


# Body ------------------------------------------------------------------------------------------
def torso(p):
    for k in range(6):
        z, r = 9.85 + 0.19 * k, 0.74 - 0.11 * math.sin(math.pi * (k + 0.5) / 6)
        with p.at(scale=(1.14, 0.9, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.16), [(0, r * 0.84, "recess"), (0.03, r), (0.13, r), (0.16, r * 0.84, "recess")], "steel" if k % 3 == 1 else "frame", 24)
    shell(p, (0, 0, 10.75), (0, -0.1, 14.0), [(0, 1.15, 0.6, 0.6), (0.35, 2.0, 0.8, 0.86), (0.8, 2.85, 0.84, 1.02), (1, 1.6, 0.46, 0.72)], "dark")
    # Laid over it, a breastplate in two halves whose edges meet in a keel.
    shell(p, (0, 0.42, 10.7), (0, 0.36, 13.75), [(0, 0.9, 0.42, 0.3, 0.12), (0.35, 1.6, 0.62, 0.36, 0.28), (0.78, 2.3, 0.62, 0.4, 0.34), (1, 1.4, 0.24, 0.4, 0.12)], "armor", cuts=(0.34, 0.66), rim="bone", tech=0)
    blade(p, [(0, 1.1, 10.9), (0, 1.42, 12.6), (0, 1.0, 13.7)], [(0, 0.05, 0.06), (0.5, 0.12, 0.12), (1, 0.05, 0.06)], "bone")

    def side(_):
        # Long thin plates that lie down its flanks like a waistcoat, each let in under the one before it.
        for i, (x0, x1, t) in enumerate(((0.55, 0.92, 0.5), (0.86, 1.3, 0.95))):
            shell(p, (x0, 0.62 - 0.38 * i, 10.75 + 0.2 * i), (x1, 0.62 - 0.44 * i, 13.55 - 0.05 * i), [(0, 0.24, 0.1, 0.2, 0.02), (0.5, 0.56, 0.2, 0.26, 0.05), (1, 0.44, 0.1, 0.24, 0.03)], "armor", up=(t, 1 - 0.4 * i, 0), rim="bone", tech=0)
        slots(p, (0.92, -0.1, 11.2), (1.24, -0.1, 12.5), 7, 0.8, (0.4, 0, 1), (0, 1, 0), "dark", 0.2)
        drum(p, (0.95, -0.1, 13.05), (1.9, -0.1, 13.05), 0.56)
        # The yoke over the shoulder, on which the collar lies when it is down.
        shell(p, (0.3, -0.12, 13.95), (1.9, -0.12, 13.72), [(0, 1.5, 0.12, 0.3, 0.04), (0.5, 1.6, 0.16, 0.3, 0.08), (1, 1.1, 0.08, 0.24, 0.04)], "armor", up=(0.15, 0, 1), rim="bone", tech=0)
        p.piston((0.48, 0.56, 9.95), (0.86, 0.58, 11.2), 0.08)
        p.pipe([(0.64, -0.3, 9.7), (0.84, -0.4, 10.4), (0.78, -0.5, 11.1)], 0.085, "recess", ribs=1)
        rivets(p, (0.34, 1.02, 11.2), (0.62, 1.05, 13.0), 7, (0.4, 1, 0), 0.028)
        p.beam((0.4, -0.85, 12.6), (0.76, -1.6, 12.4), 0.46, 0.5, "frame", 0.07)
    both(p, side)
    # The back: three long scales.
    for k, (z0, z1, w) in enumerate(((10.5, 11.9, 0.95), (11.5, 12.9, 1.35), (12.55, 14.0, 1.25))):
        shell(p, (0, -0.9 - 0.04 * k, z0), (0, -0.96 - 0.05 * k, z1), [(0, w * 0.5, 0.3, 0.12, 0, 0.05), (0.5, w, 0.3, 0.2, 0, 0.13), (1, w * 0.75, 0.3, 0.12, 0, 0.05)], "armor", rim="bone" if k == 2 else None, tech=0)
    # The neck, long, in rings, inside the ring that the collar stands on.
    p.cyl((0, 0, 13.7), (0, 0.1, 14.65), 0.32, "frame", 16)
    for k in range(3):
        p.cyl((0, 0.02 + 0.03 * k, 14.05 + 0.17 * k), (0, 0.03 + 0.03 * k, 14.15 + 0.17 * k), 0.4, "steel" if k == 1 else "recess", 18)
    p.lathe((0, -0.05, 13.85), (0, -0.05, 14.12), [(0, 0.9, "dark"), (0.06, 1.02, "bone"), (0.2, 1.02, "bone"), (0.27, 0.9, "dark"), (0.2, 0.7, "recess"), (0.0, 0.62, "recess")], "bone", 28)
    p.mark((-0.95, 6, 12.55), (0.1, -1, 0), (0, 0, 1), 0.44, 0.32, "number")
    p.mark((0, -6, 12.3), (0, 1, 0), (0, 0, 1), 0.8, 0.2, "name")


def leaf_pivot(i):
    t = math.radians(LEAVES[i][0])
    return V(math.sin(t) * 0.98, math.cos(t) * 0.98 - 0.05, 14.0)


def leaf(p, i):
    """A leaf of the collar as it stands up: a tall plate, a little hollow, that ends in a point."""
    t, tall = math.radians(LEAVES[i][0]), LEAVES[i][1]
    out = V(math.sin(t), math.cos(t), 0)
    side = V(math.cos(t), -math.sin(t), 0)
    at = leaf_pivot(i)
    p.cyl(at - side * 0.36, at + side * 0.36, 0.11, "steel", 12)
    q = lambda h, o: at + V(0, 0, h) + out * o
    shell(p, q(0.04, 0.02), q(tall, 0.34), [(0, 0.74, 0.07, 0.07, 0.02, 0, 0.05), (0.45, 1.0, 0.08, 0.06, 0.05, 0, 0.05), (0.8, 0.7, 0.06, 0.05, 0.04, 0, 0.04), (1, 0.08, 0.03, 0.03, 0.01, 0, 0.01)], "armor", up=out, rim="bone", tech=0, lip=0.03, bend=0.12)
    blade(p, [q(0.2, 0.16), q(tall * 0.5, 0.36), q(tall * 0.92, 0.4)], [(0, 0.04, 0.05), (0.4, 0.09, 0.07), (1, 0.03, 0.03)], "bone", up=out)
    # Inside, where one only sees it once it stands, three slots that glow.
    for k in range(3):
        c = q(tall * (0.3 + 0.16 * k), 0.02 + 0.05 * k)
        p.beam(c - side * (0.2 - 0.03 * k), c + side * (0.2 - 0.03 * k), 0.05, 0.05, "sensor", 0.01, up=out)


def head(p):
    """Two tall shells side by side, open by the width of a hand, and one upright line of light in between."""
    k = dict(tech=0, lip=0.03)
    with p.at((0, 0.1, 14.4)):
        p.lathe((0, 0, -0.3), (0, 0, 0.12), [(0, 0.3, "recess"), (0.14, 0.36, "frame"), (0.3, 0.3, "recess"), (0.42, 0.32)], "frame", 18)
        shell(p, (0, 0, 0.0), (0, -0.1, 2.35), [(0, 0.38, 0.34, 0.32, 0.03), (0.3, 0.58, 0.42, 0.46, 0.05), (0.7, 0.62, 0.4, 0.56, 0.05), (0.92, 0.46, 0.24, 0.44, 0.03), (1, 0.28, 0.1, 0.26)], "dark", **k)
        # The light, deep between the two.
        p.box((0, 0.5, 1.05), (0.075, 0.1, 1.3), "sensor", 0.02)
        for z in (0.7, 1.12, 1.54):
            p.box((0, 0.56, z), (0.12, 0.08, 0.035), "recess", 0.008)
        for s in (1, -1):
            shell(p, (s * 0.3, 0.16, -0.3), (s * 0.27, 0.06, 2.6), [(0, 0.12, 0.3, 0.16, 0.03), (0.2, 0.4, 0.46, 0.32, 0.05), (0.5, 0.52, 0.56, 0.46, 0.06), (0.8, 0.46, 0.42, 0.5, 0.04), (1, 0.08, 0.06, 0.16, 0.01)], "armor", up=(s * 0.22, 1, 0), rim="bone", inside="armor", deep=0.0, cuts=(0.3,), **k)
            blade(p, [(s * 0.17, 0.78, 0.0), (s * 0.13, 0.86, 1.1), (s * 0.12, 0.55, 2.15)], [(0, 0.05, 0.05), (0.5, 0.09, 0.08), (1, 0.03, 0.04)], "bone", up=(s * 0.2, 1, 0))
            # An ear that hears one thing at a time, and gills behind it.
            p.lathe((s * 0.44, -0.08, 0.95), (s * 0.66, -0.08, 0.95), [(0, 0.19, "armor"), (0.1, 0.19, "steel"), (0.14, 0.13, "dark"), (0.16, 0.07, "steel"), (0.22, 0.05, "steel")], "armor", 18)
            for i in range(4):
                p.box((s * (0.47 - 0.015 * i), -0.36 + 0.02 * i, 0.55 + 0.16 * i), (0.06, 0.22, 0.05), "recess", 0.01)
            p.pipe([(s * 0.16, -0.36, 0.6), (s * 0.24, -0.5, 0.2), (s * 0.2, -0.3, -0.25)], 0.045, "recess", ribs=1)
        # A fin down the back of both.
        blade(p, [(0, -0.5, 0.5), (0, -0.72, 1.5), (0, -0.4, 2.5)], [(0, 0.05, 0.1), (0.5, 0.08, 0.26), (1, 0.03, 0.06)], "armor", up=(0, -1, 0))


# Arms ------------------------------------------------------------------------------------------
SLIM = (((3.95, 0.26, 12.1), (0.8, 0, -0.6)), ((3.95, -0.46, 12.1), (0.8, 0, -0.6)), ((2.75, 0.86, 12.72), (0.15, 0.95, -0.3)))


def shoulder(p):
    drum(p, (1.7, -0.1, 13.05), (3.35, -0.1, 13.0), 0.46)
    shell(p, (1.75, -0.1, 13.85), (3.95, -0.1, 11.7), [(0, 0.9, 0.16, 0.28, 0.04), (0.35, 1.46, 0.28, 0.32, 0.13), (0.62, 1.44, 0.28, 0.32, 0.16), (1, 0.22, 0.05, 0.14, 0.02)], "armor", up=(0.8, 0, 1), rim="bone", cuts=(0.5,), tech=0)
    blade(p, [(2.0, -0.1, 13.95), (3.0, -0.1, 13.3), (3.85, -0.1, 11.95)], [(0, 0.05, 0.06), (0.45, 0.13, 0.09), (1, 0.03, 0.04)], "bone", up=(0.8, 0, 1))
    for s in (1, -1):
        rivets(p, (2.4, -0.1 + s * 0.52, 13.42), (3.2, -0.1 + s * 0.5, 12.6), 5, (0.7, 0, 1), 0.028)
        p.piston((2.1, -0.1 + s * 0.42, 13.05), (3.0, -0.1 + s * 0.38, 12.5), 0.055)
    # The thrusters that every mech has there, as small as they come. As in crates/mech-art/src/puffers.rs.
    for at, way in SLIM:
        jet(p, V(*at) - V(*way).normalized() * 0.34, way, 0.15, 0.4)


def upper_arm(p):
    n = lambda t: ARM.lerp(ELBOW, t)
    p.cyl(ARM, ELBOW, 0.3, "frame", 14)
    shell(p, n(0.05), n(0.84), [(0, 0.86, 0.48, 0.48), (0.35, 0.98, 0.54, 0.52), (1, 0.74, 0.42, 0.42)], "dark", up=(1, 0.4, 0), cuts=(0.36, 0.7))
    shell(p, n(0.3) + V(0.46, 0.05, 0), n(0.84) + V(0.38, 0.05, 0), [(0, 0.44, 0.08, 0.16, 0.04), (0.5, 0.52, 0.1, 0.16, 0.06), (1, 0.12, 0.05, 0.14, 0.02)], "armor", up=(1, 0.1, 0), tech=0, rim="bone")
    p.joint(ELBOW - V(0, 0.5, 0), ELBOW + V(0, 0.5, 0), 0.42)
    p.piston(ELBOW + V(-0.4, 0.08, 0.15), ELBOW + V(-0.48, 0.08, 1.7), 0.08)
    p.pipe([n(0.1) + V(-0.36, -0.34, 0), n(0.5) + V(-0.46, -0.4, 0), n(0.92) + V(-0.33, -0.4, 0)], 0.05, "recess", ribs=1)


def forearm(p):
    n = lambda t: ELBOW.lerp(WRIST, t)
    p.cyl(ELBOW, WRIST, 0.27, "frame", 14)
    shell(p, n(0.05), n(0.97), [(0, 0.8, 0.46, 0.4, 0.1), (0.3, 1.08, 0.58, 0.5, 0.18), (0.8, 0.84, 0.46, 0.42, 0.16), (1, 1.02, 0.54, 0.48, 0.13)], "armor", up=(1, 0.15, 0), cuts=(0.42, 0.8), bands=((0.87, 0.93, "bone"),))
    # A long cuff-plate outside, to a point past the elbow.
    shell(p, n(0.82) + V(0.5, 0, 0), n(-0.24) + V(0.66, -0.05, 0), [(0, 0.3, 0.07, 0.2, 0.05), (0.4, 0.56, 0.11, 0.2, 0.1), (0.7, 0.48, 0.1, 0.18, 0.09), (1, 0.06, 0.03, 0.08, 0.01)], "armor", up=(1, 0.1, 0), tech=0, rim="bone")
    slots(p, n(0.3) + V(-0.5, 0, 0), n(0.62) + V(-0.42, 0, 0), 6, 0.44, (-0.4, 0, 1), (0, 1, 0), "dark", 0.12)
    for s in (1, -1):
        p.piston(n(0.72) + V(0, s * 0.4, 0), n(1.0) + V(0, s * 0.22, 0), 0.055)
        p.cyl(ELBOW + V(0, s * 0.48, 0), ELBOW + V(0, s * 0.62, 0), 0.28, "armor", 20)
        p.cyl(ELBOW + V(0, s * 0.59, 0), ELBOW + V(0, s * 0.67, 0), 0.14, "steel", 14)
    p.lathe(n(0.9), n(1.04), [(0, 0.36, "dark"), (0.1, 0.42, "steel"), (0.28, 0.42, "steel"), (0.34, 0.33, "recess")], "steel", 22)


def hand(p):
    """A fist, with room in it for a handle that stands up through it."""
    plated_hand(p, WRIST + V(0, 0, -0.2), (0.03, 0.12, -1), (-1, 0.0, 0), 0.94, 66, back="armor", thumb=-1)


# Shoulders -------------------------------------------------------------------------------------
def cap(p):
    """On the side with the rifle there is only a low cap that nothing catches on."""
    shell(p, (1.35, -0.1, 14.3), (3.2, -0.1, 13.55), [(0, 0.7, 0.1, 0.2, 0.03), (0.5, 1.15, 0.16, 0.24, 0.08), (1, 0.4, 0.05, 0.16, 0.03)], "armor", up=(0.4, 0, 1), rim="bone", tech=0)
    p.beam((1.9, -0.1, 13.5), (2.1, -0.1, 14.0), 0.4, 0.5, "frame", 0.06)
    rivets(p, (1.7, 0.3, 14.3), (2.7, 0.3, 13.95), 5, (0.4, 0, 1), 0.03)


def drape(p):
    """The mantle: a yoke over the shoulder, and three long plates from it, the last down to its knee."""
    p.beam((1.9, -0.1, 13.4), (2.3, -0.1, 14.2), 0.6, 0.9, "frame", 0.08)
    shell(p, (1.2, -0.1, 14.55), (4.35, -0.1, 13.2), [(0, 0.95, 0.14, 0.26, 0.04), (0.4, 1.9, 0.26, 0.32, 0.12), (0.8, 2.2, 0.26, 0.36, 0.14), (1, 1.9, 0.12, 0.3, 0.06)], "armor", up=(0.42, 0, 1), rim="bone", cuts=(0.46,), tech=0)
    for s in (1, -1):
        rivets(p, (1.9, -0.1 + s * 0.6, 14.45), (3.7, -0.1 + s * 0.8, 13.72), 7, (0.42, 0, 1), 0.035)
    p.cyl((4.3, -1.25, 13.15), (4.3, 1.05, 13.15), 0.13, "steel", 14)
    for y0, y1, z0, z1, x1, w in ((0.62, 1.2, 13.3, 8.2, 4.7, 1.0), (-0.1, 0.0, 13.36, 6.5, 4.85, 1.15), (-0.82, -1.3, 13.3, 5.0, 4.75, 1.1)):
        at, tip = V(4.22, y0, z0), V(x1, y1, z1)
        up = V(1, 0.22 * (y0 + 0.1), 0.2)
        shell(p, at, tip, [(0, w * 0.8, 0.08, 0.08, 0.03, 0, 0.05), (0.1, w * 0.95, 0.09, 0.09, 0.06, 0, 0.06), (0.62, w * 1.12, 0.09, 0.09, 0.1, 0, 0.06), (0.84, w * 0.95, 0.08, 0.08, 0.1, 0, 0.05), (1, 0.08, 0.04, 0.04, 0.02, 0, 0.02)],
              "armor", up=up, rim="bone", tech=0, cuts=(0.3, 0.6), bend=0.26, lip=0.03)
        d = tip - at
        q = lambda t, o: at + d * t + up.normalized() * o
        blade(p, [q(0.1, 0.24), q(0.5, 0.56), q(0.9, 0.2)], [(0, 0.05, 0.05), (0.5, 0.11, 0.08), (1, 0.03, 0.04)], "bone", up=up)


# Engines ---------------------------------------------------------------------------------------
def engine(p):
    """Two slim ones, close together under the shoulder blades, that show as little as they can."""
    at = SIDE
    top, low = at - NOZZLE * 1.3, at + NOZZLE * 1.9
    p.beam(at + V(-0.1, 0.8, 0.5), at + V(0, 0.1, 0.3), 0.5, 0.6, "frame", 0.08)
    p.lathe(top, low, [(0, 0.1, "steel"), (0.05, 0.26, "steel"), (0.25, 0.38, "bone"), (0.5, 0.48, "armor"), (1.15, 0.54, "armor"), (1.2, 0.47, "recess"), (1.34, 0.47, "recess"), (1.39, 0.55, "bone"), (1.58, 0.55, "bone"), (1.63, 0.52, "armor"),
                       (2.35, 0.47, "armor"), (2.4, 0.42, "steel"), (2.6, 0.42, "steel"), (2.65, 0.39, "burnt"), (3.15, 0.46, "burnt"), (3.2, 0.42, "burnt"), (2.95, 0.33, "burnt"), (2.7, 0.2, "heat"), (2.68, 0.02)], "armor", 26)
    B = basis(NOZZLE)
    for i in range(8):
        t = 2 * math.pi * (i + 0.5) / 8
        out = B @ V(math.cos(t), math.sin(t), 0)
        p.beam(top + NOZZLE * 0.6 + out * 0.5, top + NOZZLE * 1.02 + out * 0.54, 0.11, 0.05, "recess", 0.01, up=out)
        p.cyl(top + NOZZLE * 2.3 + out * 0.47, top + NOZZLE * 2.75 + out * 0.43, 0.04, "steel", 8)
    shell(p, at + NOZZLE * 1.1 + V(0.03, -0.44, 0), at - NOZZLE * 1.5 + V(0, -0.32, 0), [(0, 0.12, 0.05, 0.12, 0.02), (0.4, 0.64, 0.12, 0.16, 0.1), (0.8, 0.58, 0.12, 0.16, 0.1), (1, 0.12, 0.04, 0.12, 0.02)], "armor", up=(0.1, -1, 0.1), rim="bone", tech=0, cuts=(0.5,))
    p.pipe([at + V(-0.1, 0.55, 0.8), at + V(-0.06, 0.3, 1.3), top + V(0, 0.18, -0.12)], 0.07, "recess", ribs=1)


# The rifle -------------------------------------------------------------------------------------
def rifle(p):
    """As long as its owner is tall and then some: a slim body with a skeleton of a stock, a thick barrel in dark sleeves that
    get no wider toward the end, and a bore as small as it can be."""
    with p.at(GRIP):
        up = (0, 0, 1)
        L = BODY - BUTT
        shell(p, (0, BUTT + 1.9, 0), (0, BODY, 0), [(0, 0.3, 0.3, 0.26, 0.02), (0.12, 0.5, 0.42, 0.42, 0.04), (0.35, 0.68, 0.5, 0.56, 0.06), (0.62, 0.74, 0.54, 0.52, 0.07), (0.86, 0.66, 0.46, 0.44, 0.06), (1, 0.56, 0.36, 0.36, 0.03)],
              "armor", up=up, cuts=(0.3, 0.55, 0.8), rim="bone", tech=0.6)
        # The stock: two bars with nothing between them, and a shoe.
        for z, z1 in ((0.2, 0.3), (-0.3, -0.72)):
            p.beam((0, BUTT + 2.2, z), (0, BUTT + 0.1, z1), 0.26, 0.24, "dark", 0.05, up=up)
        shell(p, (0, BUTT, -0.98), (0, BUTT + 0.05, 0.5), [(0, 0.34, 0.12, 0.22, 0.02), (0.5, 0.4, 0.15, 0.24, 0.03), (1, 0.32, 0.1, 0.2, 0.02)], "bone", up=(0, -1, 0), tech=0)
        shell(p, (0, BUTT + 0.4, 0.42), (0, BUTT + 2.3, 0.4), [(0, 0.24, 0.05, 0.14, 0.02), (0.5, 0.34, 0.08, 0.14, 0.03), (1, 0.24, 0.05, 0.14, 0.02)], "armor", up=up, tech=0)
        for s in (1, -1):
            shell(p, (s * 0.3, -1.4, 0.1), (s * 0.31, 3.1, 0.06), [(0, 0.08, 0.04, 0.12, 0.02), (0.2, 0.42, 0.08, 0.14, 0.03), (0.8, 0.36, 0.08, 0.14, 0.03), (1, 0.08, 0.04, 0.12, 0.02)], "armor", up=(s, 0, 0.05), tech=0, rim="bone")
            rivets(p, (s * 0.34, -1.2, -0.32), (s * 0.3, 3.0, -0.28), 11, (s, 0, -0.5), 0.028)
            slots(p, (s * 0.39, 0.2, 0.08), (s * 0.39, 1.6, 0.08), 8, 0.26, (s, 0, 0), (0, 0, 1), "recess", 0.05)
        # What feeds it: one drawer, for one round at a time.
        shell(p, (0, 0.55, -0.98), (0, 1.75, -0.96), [(0, 0.34, 0.5, 0.16, 0.02), (0.5, 0.38, 0.52, 0.18, 0.03), (1, 0.34, 0.5, 0.16, 0.02)], "dark", up=up, tech=0, rim="steel")
        # The grip stands up through the fist, with a guard before the knuckles.
        p.beam((0, 0.1, -0.4), (0, -0.14, -1.95), 0.3, 0.4, "dark", 0.07, up=(0, 1, 0))
        for k in range(6):
            p.box((0, 0.03 - 0.027 * k, -0.86 - 0.17 * k), (0.35, 0.44, 0.07), "recess", 0.02)
        p.box((0, -0.15, -2.0), (0.38, 0.52, 0.14), "steel", 0.05)
        p.pipe([(0, 0.3, -0.5), (0, 0.8, -0.8), (0, 0.76, -1.5), (0, 0.12, -1.98)], 0.055, "steel")
        # The sight: long, thin and the only lens it needs.
        p.lathe((0, -1.0, 0.98), (0, 3.4, 0.98), [(0, 0.17, "recess"), (0.02, 0.22, "steel"), (0.3, 0.22, "dark"), (1.0, 0.15, "dark"), (2.9, 0.15, "dark"), (3.4, 0.24, "dark"), (4.3, 0.24, "steel"), (4.36, 0.21, "recess"), (4.3, 0.17, "sensor"), (4.38, 0.02, "sensor")], "dark", 20)
        for y in (0.35, 1.7):
            p.beam((0, y, 0.45), (0, y, 0.84), 0.2, 0.26, "steel", 0.04, up=(0, 1, 0))
            p.cyl((0, y - 0.11, 0.98), (0, y + 0.11, 0.98), 0.2, "steel", 18)
        # The barrel. Each sleeve is a little slimmer than the one behind it. Between the first two there is room for a hand.
        c = CARRIED
        p.lathe((0, 3.5, 0), (0, END, 0), [(0, 0.34, "dark"), (0.05, 0.47, "bone"), (0.35, 0.47, "bone"), (0.4, 0.45, "dark"), (c - 4.05, 0.45, "dark"), (c - 4.0, 0.36, "steel"), (c - 3.9, 0.22, "recess"), (c - 3.1, 0.22, "recess"), (c - 3.0, 0.36, "steel"),
                                           (c - 2.95, 0.44, "dark"), (6.6, 0.43, "dark"), (6.65, 0.46, "bone"), (6.85, 0.46, "bone"), (6.9, 0.32, "recess"), (7.05, 0.32, "recess"), (7.1, 0.41, "dark"), (10.2, 0.39, "dark"), (10.25, 0.3, "recess"), (10.4, 0.3, "recess"),
                                           (10.45, 0.38, "dark"), (12.4, 0.365, "dark"), (12.45, 0.3, "recess"), (12.6, 0.3, "recess"), (12.65, 0.36, "steel"), (14.4, 0.35, "steel")], "dark", 24)
        for k in range(5):
            y = c - 0.32 + 0.16 * k
            p.cyl((0, y - 0.045, 0), (0, y + 0.045, 0), 0.25, "dark", 16)
        # A rib along the top of it all the way, and a heat shield with holes over the thickest part.
        shell(p, (0, 6.6, 0.4), (0, END - 1.0, 0.33), [(0, 0.2, 0.1, 0.16, 0.02), (0.1, 0.26, 0.14, 0.16, 0.03), (0.9, 0.18, 0.1, 0.14, 0.02), (1, 0.08, 0.04, 0.12, 0.01)], "armor", up=up, tech=0, cuts=(0.33, 0.66))
        for s in (1, -1):
            for k in range(9):
                y = 7.2 + 0.32 * k
                p.beam((s * 0.42, y - 0.09, -0.02), (s * 0.42, y + 0.09, -0.02), 0.15, 0.05, "recess", 0.01, up=(s, 0, 0))
            p.beam((s * 0.36, 10.8, -0.14), (s * 0.34, 15.8, -0.12), 0.1, 0.09, "bone", 0.02, up=(s, 0, -0.4))
        # The end is a plain block, no wider than the barrel, with a collar round a small dark hole. Far down in that it glows.
        p.lathe((0, END - 1.7, 0), (0, END + 0.1, 0), [(0, 0.34, "dark"), (0.03, 0.37, "dark"), (0.62, 0.37, "dark"), (0.66, 0.3, "recess"), (0.78, 0.3, "recess"), (0.82, 0.37, "dark"), (1.6, 0.36, "dark"), (1.76, 0.28, "dark"), (1.8, 0.21, "steel"), (1.8, 0.14, "recess"),
                                                      (1.0, 0.12, "recess"), (0.98, 0.08, "glow"), (1.0, 0.01, "glow")], "dark", 24)
        p.mark((4, -0.4, 0.06), (-1, 0, 0), (0, 0, 1), 0.8, 0.2, "name")
        p.mark((-4, -0.4, 0.06), (1, 0, 0), (0, 0, 1), 0.8, 0.2, "name")


def bolt(p):
    """What throws the empty case out, on the outer flank: a block with a lever."""
    with p.at(GRIP):
        p.box((0.36, -0.75, 0.2), (0.2, 0.95, 0.3), "steel", 0.05)
        p.cyl((0.4, -1.05, 0.2), (0.78, -1.25, 0.12), 0.07, "steel", 12)
        p.lathe((0.74, -1.24, 0.13), (0.95, -1.34, 0.09), [(0, 0.08), (0.05, 0.13), (0.18, 0.13), (0.23, 0.07)], "steel", 14)
        for k in range(3):
            p.box((0.47, -0.45 - 0.2 * k, 0.2), (0.03, 0.08, 0.2), "recess", 0.01)


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "gown": [(skirt_front, (0.98, 0.72, 9.75), "pelvis"), (skirt_side, (1.42, 0.1, 9.75), "pelvis"), (skirt_rear, (1.05, -0.72, 9.75), "pelvis"),
             (thigh, HIP, "pelvis"), (shin, KNEE, "thigh"), (foot, ANKLE, "shin"), (toe, TOE, "foot")],
    "bailiff": [(shoulder, SHOULDER, "torso"), (upper_arm, ARM, "shoulder"), (forearm, ELBOW, "upper_arm"), (hand, WRIST, "forearm")],
    "adjournment": [(engine, SIDE, "torso")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part)
        part.finish()
        parts.append(part)

    one("gown/pelvis", (0, 0, 9.0), None, pelvis)
    one("gown/train", (0, -0.92, 9.75), "gown/pelvis", train)
    one("tribunal/torso", (0, 0, 9.9), "pelvis", torso)
    one("blackcap/head", (0, 0.15, 14.4), "torso", head)
    one("foregone/great", GRIP, "torso", rifle)
    one("foregone/bolt", GRIP, "foregone/great", bolt)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                if parent in own:
                    above = f"{item}/{parent}_{letter}"
                else:
                    above = "gown/pelvis" if parent == "pelvis" else "torso"
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        for i in range(len(LEAVES)):
            parts.append(mirrored(lambda p, i=i: leaf(p, i), f"tribunal/collar{i}_{letter}", leaf_pivot(i), "tribunal/torso", side))
        parts.append(mirrored(cap if side == 1 else drape, f"mantle/rack_{letter}", (2.6, -0.1, 13.9), "torso", side))
    return parts
