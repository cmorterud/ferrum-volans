"""Seawall: a harbor wall with a gun. Square, broad and plain, with a rifle nearly as long as it is tall in one hand and a shield
like a gill cover on the other arm.

Gray-green plates that are bolted on rather than fitted, a helm like a parapet with one slit under it, stacks behind the
shoulders. Nothing about it is thin.

The pieces are called by their items in crates/mech-sim/src/parts.rs. Its joints are where the standard mech has them. The
shield, `bulwark`, hangs from the left forearm.
"""

import math
import random

from mathutils import Vector

import mech
from ammonite import both
from cannons import bore, oct8
from kit import Part, V, basis, mirrored
from marlin import rivets, slots
from plates import end_grip, hand as plated_hand, hollow, shell, smooth, tasset

ARM = V(4.05, -0.1, 13.0)
GRASP = 1.2
PALM = Vector(mech.WRIST) + V(0, 0, -0.18)
GRIP = hollow(PALM, GRASP)      # what its right fist closes round. The gun turns about it
# Where the engines hang, and the way they blow.
SIDE = V(1.3, -2.55, 12.6)
NOZZLE = V(0.12, -0.35, -1).normalized()
# The middle of the shield as it hangs, outside the forearm.
SHIELD = V(5.75, 0.25, 8.3)
HELM = dict(tech=0, lip=0.04)


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    shell(p, (0, 0, 7.4), (0, 0, 9.6), [(0, 0.8, 0.55, 0.65, 0.12), (0.4, 1.95, 0.9, 0.95, 0.18), (0.75, 2.8, 1.02, 1.05, 0.12), (1, 2.3, 0.85, 0.9, 0.08)], "dark")
    shell(p, (0, 0.95, 6.9), (0, 1.08, 9.55), [(0, 0.5, 0.12, 0.2, 0.05), (0.4, 1.15, 0.24, 0.3, 0.16), (0.85, 1.3, 0.26, 0.3, 0.16), (1, 1.0, 0.12, 0.3, 0.08)], "armor", rim="accent")
    for z in (8.9, 8.2):
        for s in (0.34, -0.34):
            p.bolt((s, 1.42, z), (0, 1, 0), 0.09)
    for k in range(4):
        z = 9.4 + 0.19 * k
        p.lathe((0, 0, z), (0, 0, z + 0.17), [(0, 0.98), (0.04, 1.16), (0.13, 1.16), (0.17, 0.98)], "steel" if k == 1 else "frame", 26)
    p.pipe([(-1.2, -0.75, 8.2), (-0.7, -1.15, 8.7), (0.7, -1.15, 8.7), (1.2, -0.75, 8.2)], 0.12, "recess", ribs=1)

    def side(_):
        p.joint((0.85, 0, 8.7), (1.7, 0, 8.7), 0.8)
        p.piston((0.65, 0.85, 9.1), (1.45, 0.75, 7.9), 0.11)
    both(p, side)


def skirt_side(p):
    """One great plate over the hip, with a second one bolted on."""
    p.box((1.95, 0, 9.3), (0.5, 1.1, 0.34), "steel", 0.05)
    tasset(p, (1.75, 0.05, 9.75), (3.0, 0.15, 6.4), 1.6, 2.0, "armor", (1, 0.15, 0.3), rim="accent", thick=0.2, point=0.06)
    shell(p, (2.2, 0.05, 9.15), (2.95, 0.12, 7.2), [(0, 0.9, 0.16, 0.1, 0.03), (0.5, 1.25, 0.2, 0.1, 0.05), (1, 1.1, 0.14, 0.1, 0.03)], "armor", up=(1, 0.15, 0.3), tech=0)
    for y in (-0.42, 0.5):
        p.bolt((2.78, y, 8.3), (1, 0.1, 0.35), 0.1)


def skirt_rear(p):
    p.box((1.05, -0.95, 9.35), (0.8, 0.35, 0.3), "steel", 0.05)
    tasset(p, (1.1, -0.95, 9.6), (1.65, -1.6, 6.6), 1.2, 1.5, "dark", (0.35, -1, 0.15), rim="accent", thick=0.16, point=0.06)


def thigh(p):
    hip, knee = Vector(mech.HIP), Vector(mech.KNEE)
    p.joint((0.95, 0, 8.7), (2.35, 0, 8.7), 0.84)
    p.cyl(hip, knee, 0.48, "frame", 14)
    shell(p, hip.lerp(knee, 0.05), hip.lerp(knee, 0.86), [(0, 1.65, 0.98, 0.9, 0.05), (0.32, 2.0, 1.12, 0.95, 0.12), (0.75, 1.65, 0.92, 0.78, 0.1), (1, 1.4, 0.76, 0.62, 0.05)], "dark", cuts=(0.7,))
    shell(p, hip.lerp(knee, 0.2) + V(0.1, 0.98, 0), hip.lerp(knee, 0.74) + V(0.04, 0.88, 0), [(0, 0.95, 0.12, 0.25, 0.05), (0.5, 1.25, 0.16, 0.3, 0.08), (1, 0.95, 0.1, 0.25, 0.05)], "armor", tech=0, rim="accent")
    p.joint(knee - V(0.84, 0, 0), knee + V(0.84, 0, 0), 0.7)
    for s in (0.36, -0.36):
        p.piston(knee + V(s, -0.8, 1.6), knee + V(s, -0.7, 0.2), 0.13)


def shin(p):
    knee, ankle = Vector(mech.KNEE), Vector(mech.ANKLE)
    a, b = ankle.lerp(knee, 0.04), ankle.lerp(knee, 0.93)
    n = lambda t: a.lerp(b, t)
    # The greave, as broad at the foot as at the calf.
    shell(p, a, b, [(0, 1.78, 0.9, 0.98, 0.12, 0.05), (0.2, 1.5, 0.74, 0.84, 0.14, 0.05), (0.62, 2.1, 0.92, 1.34, 0.18, 0.1), (0.85, 2.0, 0.92, 1.16, 0.18, 0.08), (1, 1.5, 0.72, 0.72, 0.12, 0)], "armor", cuts=(0.2,))
    shell(p, n(0.14) + V(0, 0.84, 0), n(0.8) + V(0, 1.02, 0), [(0, 0.75, 0.18, 0.2, 0.05), (0.6, 1.15, 0.24, 0.3, 0.1), (1, 0.8, 0.12, 0.3, 0.06)], "armor", tech=0, rim="accent")
    # A second plate on the outside of the calf, and vents under it.
    shell(p, n(0.26) + V(0.86, -0.3, 0), n(0.98) + V(1.06, -0.4, 0), [(0, 0.7, 0.14, 0.2, 0.04), (0.45, 1.4, 0.2, 0.2, 0.06), (0.8, 1.3, 0.2, 0.2, 0.06), (1, 0.7, 0.1, 0.15, 0.02)], "dark", up=(1, -0.2, 0), tech=0.3)
    for k in range(4):
        q = n(0.52 + 0.08 * k) + V(0, -1.38, 0)
        p.beam(q - V(0.5, 0, 0), q + V(0.5, 0, 0), 0.08, 0.3, "burnt", 0.02, up=(0, -0.4, 1))
    for s in (0.4, -0.4):
        p.nozzle(n(0.4) + V(s, -1.18, 0), (0, -0.45, -1), 0.3, 0.7, 8)
    # The knee: a square block of a plate.
    q = knee + V(0, 0.72, 0)
    shell(p, q + V(0, 0.02, -1.15), q + V(0, -0.1, 1.1), [(0, 0.8, 0.26, 0.2, 0.05), (0.35, 1.5, 0.42, 0.35, 0.1), (0.7, 1.55, 0.42, 0.35, 0.1), (1, 1.05, 0.14, 0.25, 0.04)], "bone", tech=0)
    for x in (0.5, -0.5):
        for z in (-0.35, 0.45):
            p.bolt(q + V(x, 0.42, z), (0, 1, 0), 0.09)
    for s in (1, -1):
        p.cyl(knee + V(s * 0.8, 0, 0), knee + V(s * 1.06, 0, 0), 0.5, "armor", 20)
        p.cyl(knee + V(s * 1.0, 0, 0), knee + V(s * 1.13, 0, 0), 0.28, "steel", 16)
    p.mark((6, -0.35, 3.3), (-1, 0, 0), (0, 0, 1), 0.7, 0.5, "number")


def foot(p):
    p.joint((1.35, -0.12, 1.15), (2.61, -0.12, 1.15), 0.54)
    shell(p, (1.98, -1.4, 0.45), (1.98, 1.42, 0.4), [(0, 1.25, 0.38, 0.4, 0, 0, 0.16), (0.5, 1.5, 0.48, 0.34, 0.04, 0, 0.2), (1, 1.75, 0.36, 0.34, 0.04, 0, 0.18)], "dark", up=(0, 0, 1))
    shell(p, (1.98, 0.2, 1.34), (1.98, 1.55, 0.78), [(0, 1.35, 0.28, 0.45, 0.06, 0, 0.16), (0.6, 1.75, 0.26, 0.42, 0.08, 0, 0.2), (1, 1.8, 0.2, 0.34, 0.06, 0, 0.18)], "armor", up=(0, 0.35, 1), tech=0)
    shell(p, (1.98, -1.15, 0.36), (1.98, -0.85, 1.75), [(0, 1.3, 0.36, 0.36, 0, 0.05, 0.16), (0.5, 1.15, 0.32, 0.42, 0, 0.1, 0.15), (1, 0.75, 0.18, 0.24, 0, 0.05, 0.1)], "armor")


def toe(p):
    """Broad and square at the end, with a bar across it."""
    p.joint((1.3, 1.32, 0.42), (2.66, 1.32, 0.42), 0.26)
    shell(p, (1.98, 1.36, 0.38), (1.98, 3.0, 0.26), [(0, 1.75, 0.44, 0.34, 0.05, 0, 0.18), (0.5, 1.75, 0.4, 0.26, 0.05, 0, 0.18), (0.9, 1.6, 0.28, 0.22, 0.03, 0, 0.14), (1, 1.4, 0.16, 0.18, 0.02, 0, 0.1)], "armor", up=(0, 0, 1), tech=0)
    p.beam((1.2, 2.45, 0.66), (2.76, 2.45, 0.66), 0.3, 0.14, "accent", 0.03, up=(0, 0.2, 1))
    for s in (0.5, -0.5):
        p.bolt((1.98 + s, 2.45, 0.73), (0, 0.2, 1), 0.08)


# Body ------------------------------------------------------------------------------------------
def torso(p):
    for k in range(5):
        z, r = 9.8 + 0.2 * k, 0.98 - 0.08 * math.sin(math.pi * (k + 0.5) / 5)
        with p.at(scale=(1.15, 0.88, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.17), [(0, r * 0.86, "recess"), (0.04, r), (0.13, r), (0.17, r * 0.86, "recess")], "steel" if k % 3 == 1 else "frame", 26)
    # A block of a chest: a dark one, and a green one in front of it with a band across.
    shell(p, (0, 0, 10.35), (0, -0.1, 14.35), [(0, 2.4, 1.0, 1.0, 0, 0, 0.2), (0.35, 3.6, 1.35, 1.35, 0, 0, 0.25), (0.8, 4.6, 1.4, 1.6, 0, 0, 0.25), (1, 3.5, 0.85, 1.15, 0, 0, 0.2)], "dark")
    shell(p, (0, 0.62, 10.35), (0, 0.52, 14.2), [(0, 2.0, 0.7, 0.4, 0, 0, 0.12), (0.35, 3.15, 1.05, 0.5, 0, 0, 0.15), (0.78, 4.1, 1.1, 0.6, 0, 0, 0.15), (1, 3.2, 0.6, 0.6, 0, 0, 0.12)], "armor", cuts=(0.36,), bands=((0.66, 0.76, "accent"),))
    p.box((0, 1.66, 11.0), (1.5, 0.5, 0.86), "dark", 0.08)
    p.louvre([V(-0.6, 1.93, 10.72), V(0.6, 1.93, 10.72), V(0.6, 1.93, 11.32), V(-0.6, 1.93, 11.32)], "steel", 4, 0.12)
    p.cyl((0, 0, 13.7), (0, 0.1, 14.7), 0.52, "frame", 16)
    shell(p, (0, -0.1, 13.95), (0, -0.05, 14.6), [(0, 2.0, 1.1, 0.95, 0, 0, 0.3), (1, 1.5, 0.95, 0.8, 0, 0, 0.3)], "dark", tech=0)
    # The back: a slab that the engines are bolted to.
    shell(p, (0, -1.75, 10.4), (0, -1.65, 14.2), [(0, 2.0, 0.7, 0.6), (0.5, 3.4, 0.8, 0.75), (1, 2.4, 0.7, 0.5)], "dark", rim="accent")

    def side(s):
        p.louvre([V(0.35, 1.72, 11.9), V(1.15, 1.56, 11.9), V(1.4, 1.7, 12.72), V(0.4, 1.88, 12.72)], "dark", 4, 0.12)
        p.joint((1.4, -0.1, 13.0), (2.8, -0.1, 13.0), 0.9)
        p.pipe([(0.9, 1.25, 10.5), (1.7, 1.62, 10.9), (2.25, 1.35, 11.85), (2.4, 0.9, 12.6)], 0.17, "recess", ribs=1)
        p.piston((0.9, 0.9, 10.2), (1.8, 0.75, 11.7), 0.14)
        p.pipe([(1.0, -0.55, 9.9), (1.5, -0.85, 10.6), (1.8, -1.0, 11.6)], 0.14, "recess", ribs=1)
        # Two stacks behind each shoulder.
        for i in range(2):
            top = 1.6 - 0.35 * i
            p.lathe((1.75 + 0.72 * i, -1.65, 13.5), (1.75 + 0.72 * i, -1.8, 15.4), [(0, 0.3), (top - 0.1, 0.3), (top - 0.08, 0.4, "steel"), (top + 0.5, 0.4, "steel"), (top + 0.52, 0.29, "recess"), (top + 0.15, 0.25, "recess"), (top + 0.14, 0.02, "recess")], "burnt", 14)
        for k in range(3):
            p.bolt((0.6 + 0.55 * k, 1.66 - 0.06 * k, 13.35), (0.05 * k, 1, 0.1), 0.1)
        for z in (11.2, 12.2, 13.2):
            p.bolt((0.55, -2.42, z), (0, -1, 0), 0.12)
    both(p, side)
    p.mark((-1.1, 6, 11.4), (0.1, -1, 0), (0, 0, 1), 0.75, 0.52, "number")
    p.mark((1.3, 6, 13.6), (-0.1, -1, 0), (0, 0, 1), 0.7, 0.24, "small")


def head(p):
    """A helm like a gun port in a wall: one slit, under a brow that stands out all round."""
    with p.at((0, 0.12, 14.45)):
        p.lathe((0, 0, -0.3), (0, 0, 0.2), [(0, 0.46, "recess"), (0.15, 0.54, "frame"), (0.35, 0.46, "recess"), (0.5, 0.5)], "frame", 18)
        shell(p, (0, 0, 0), (0, 0, 0.8), [(0, 0.95, 0.65, 0.65, 0.12), (1, 1.25, 0.85, 0.8, 0.16)], "armor", **HELM)
        shell(p, (0, 0, 0.74), (0, 0, 1.12), [(0, 1.1, 0.66, 0.7, 0.12), (1, 1.1, 0.66, 0.7, 0.12)], "recess", **HELM)
        shell(p, (0, 0.02, 0.98), (0, -0.15, 1.8), [(0, 1.45, 1.02, 0.95, 0.12), (0.45, 1.4, 0.87, 0.95, 0.08), (1, 0.95, 0.42, 0.7)], "bone", **HELM)
        # The slit runs round the front.
        for i in range(6):
            a, b = -1 + i / 3, -1 + (i + 1) / 3
            p.beam((a * 0.49, 0.8 - 0.18 * a * a, 0.89), (b * 0.49, 0.8 - 0.18 * b * b, 0.89), 0.09, 0.12, "sensor", 0.01, up=(0, 1, 0))
        for s in (1, -1):
            p.cyl((s * 0.58, -0.15, 0.55), (s * 0.78, -0.15, 0.55), 0.24, "steel", 16)
            p.pipe([(s * 0.25, -0.5, 0.6), (s * 0.4, -0.72, 0.2), (s * 0.3, -0.45, -0.25)], 0.07, "recess", ribs=1)
            p.bolt((s * 0.42, 0.72, 1.3), (s * 0.2, 1, 0.3), 0.06)
        p.cyl((-0.5, -0.5, 1.4), (-0.5, -0.6, 2.7), 0.035, "steel", 6)


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    """Square: a cap with a second plate hung from its end."""
    p.joint((2.2, -0.1, 13.0), (4.6, -0.1, 13.0), 0.78)
    shell(p, (2.35, -0.1, 14.75), (5.35, -0.1, 13.8), [(0, 2.3, 0.45, 0.8), (0.4, 3.0, 0.65, 1.1, 0.05), (1, 2.7, 0.4, 1.4)], "armor", up=(0.3, 0, 1), rim="accent")
    shell(p, (5.1, -0.1, 11.6), (5.1, -0.1, 13.85), [(0, 1.8, 0.4, 0.4, 0.1), (1, 2.5, 0.45, 0.5, 0.1)], "armor", up=(1, 0, 0), rim="accent")
    for i in range(3):
        for y in (0.75, -0.95):
            p.bolt((3.0 + 0.7 * i, y, 15.02 - 0.24 * i), (0.3, 0.1, 1), 0.14)
    p.pipe([(2.3, -0.85, 13.5), (3.1, -1.25, 13.5), (3.8, -0.9, 12.9)], 0.13, "recess", ribs=1)
    p.mark((9, -0.1, 12.8), (-1, 0, 0), (0, 0, 1), 1.1, 0.75, "number")


def upper_arm(p):
    elbow = Vector(mech.ELBOW)
    p.cyl(ARM, elbow, 0.45, "frame", 14)
    shell(p, ARM.lerp(elbow, 0.06), ARM.lerp(elbow, 0.82), [(0, 1.35, 0.75, 0.75), (0.4, 1.55, 0.86, 0.84), (1, 1.25, 0.7, 0.7)], "dark", up=(1, 0.3, 0), cuts=(0.62,))
    p.joint(elbow - V(0, 0.82, 0), elbow + V(0, 0.82, 0), 0.66)
    p.piston(elbow + V(-0.6, 0.1, 0.2), elbow + V(-0.75, 0.1, 1.9), 0.13)


def forearm(p):
    elbow, wrist = Vector(mech.ELBOW), Vector(mech.WRIST)
    n = lambda t: elbow.lerp(wrist, t)
    p.cyl(elbow, wrist, 0.38, "frame", 14)
    shell(p, n(0.05), n(0.97), [(0, 1.3, 0.75, 0.65, 0.05), (0.3, 1.8, 0.96, 0.84, 0.12), (0.8, 1.45, 0.78, 0.72, 0.1), (1, 1.62, 0.86, 0.8, 0.08)], "armor", up=(1, 0.15, 0), cuts=(0.8,), rim="accent")
    shell(p, n(0.12) + V(0.86, 0.05, 0), n(0.7) + V(0.92, 0.05, 0), [(0, 0.9, 0.14, 0.25, 0.04), (0.5, 1.2, 0.18, 0.25, 0.06), (1, 0.95, 0.12, 0.25, 0.04)], "dark", up=(1, 0.1, 0), tech=0)
    for s in (1, -1):
        p.cyl(elbow + V(0, s * 0.78, 0), elbow + V(0, s * 0.98, 0), 0.46, "armor", 20)
        p.cyl(elbow + V(0, s * 0.94, 0), elbow + V(0, s * 1.05, 0), 0.24, "steel", 14)
    p.lathe(n(0.9), n(1.05), [(0, 0.55, "dark"), (0.1, 0.62, "steel"), (0.3, 0.62, "steel"), (0.38, 0.5, "recess")], "steel", 22)


def hand(p):
    plated_hand(p, PALM, (0.03, 0.1, -1), (-1, 0.0, 0), GRASP, 74, back="armor", thumb=-1)


# Engines ---------------------------------------------------------------------------------------
def engine(p):
    """Two plain drums with a petal nozzle each."""
    at, long, r = SIDE - NOZZLE * 2.0, 4.0, 0.95
    p.beam(at + V(-0.3, 1.0, -0.6), at + V(0, 0.1, -0.9), 0.9, 0.7, "frame", 0.1)
    p.beam(at + V(-0.3, 0.9, -2.0), at + V(0, -0.35, -2.3), 0.8, 0.5, "frame", 0.1)
    p.lathe(at, at + NOZZLE, [(0, r * 0.5, "recess"), (0.02, r * 0.78, "steel"), (0.18, r * 0.92, "armor"), (long * 0.3, r * 1.08, "armor"), (long * 0.32, r * 1.14, "accent"), (long * 0.4, r * 1.14, "accent"), (long * 0.42, r * 1.05, "armor"), (long * 0.72, r * 0.95, "armor"), (long * 0.74, r * 0.8, "frame"), (long * 0.8, r * 0.8, "frame")], "armor", 26)
    p.nozzle(at + NOZZLE * long * 0.78, NOZZLE, r * 0.98, long * 0.36, 12)
    p.lathe(at + NOZZLE * long * 0.84, at + NOZZLE * long, [(0, r * 0.62), (0.06, r * 0.6), (0.08, 0.02)], "heat", 20)
    p.pipe([at + V(-0.2, 0.7, -0.4), at + V(0.1, 0.5, 0.35), at + V(0, 0, 0.05)], 0.13, "recess", ribs=1)
    p.mark((at.x, at.y - 6, at.z - 1.9), (0, 1, 0), (0, 0, 1), 0.7, 0.5, "number")


# What it carries -------------------------------------------------------------------------------
def gun(p):
    """The rifle. All of it is ahead of the fist, so that no arm has to go through it: a deep receiver, three cells slung under
    that, and a long barrel in sleeves with a spar over it, held off by three clamps."""
    axis, back, front, end = 0.62, 1.75, 6.9, 15.4
    up = (0, 0, 1)
    with p.at(GRIP):
        end_grip(p, (0, 0, 0), GRASP, back, -0.35, 1.25)
        with p.at((0, 0, axis)):
            receiver(p, back, front)
            # What the charge winds up in: rings with a little light between them, behind a cage of bars.
            p.cyl((0, front - 0.4, 0), (0, front + 1.9, 0), 0.62, "recess", 20)
            for i in range(4):
                y = front + 0.02 + i * 0.4
                p.lathe((0, y, 0), (0, y + 1, 0), [(0, 0.66, "glow"), (0.09, 0.66, "glow"), (0.1, 0.8, "steel"), (0.14, 0.84, "dark"), (0.32, 0.84, "dark"), (0.36, 0.8, "steel"), (0.37, 0.66, "steel")], "dark", 26)
            for x in (0.62, -0.62):
                for z in (0.66, -0.66):
                    p.beam((x, front - 0.5, z), (x, front + 1.9, z), 0.36, 0.36, "armor", 0.08, up=up)
            barrel(p, front + 1.65, end)
            spar(p, back + 0.5, front + 5.4)
        p.mark((6, 4.4, axis + 0.28), (-1, 0, 0), up, 1.5, 0.4, "code")
        p.mark((-6, 4.4, axis + 0.28), (1, 0, 0), up, 1.5, 0.4, "code")
        p.mark((6, front + 3.3, axis), (-1, 0, 0), up, 0.9, 0.6, "number")
        p.mark((-6, front + 3.3, axis), (1, 0, 0), up, 0.9, 0.6, "number")


def receiver(p, back, front):
    """Deeper than wide, stepped down toward the hand and toward the barrel."""
    up = (0, 0, 1)
    shell(p, (0, back, 0), (0, front, 0), [(0, 1.35, 0.72, 0.95, 0, 0, 0.3), (0.13, 1.85, 1.02, 1.2, 0, 0, 0.42), (0.42, 2.05, 1.16, 1.24, 0, 0, 0.46), (0.8, 2.0, 1.1, 1.12, 0, 0, 0.44), (1, 1.75, 0.92, 0.94, 0, 0, 0.38)], "armor", up=up, cuts=(0.3, 0.72), rim="accent", tech=0)
    p.beam((0, back + 0.05, 0.1), (0, back - 0.22, 0.1), 1.0, 1.1, "dark", 0.12, up=up)
    for s in (1, -1):
        # A slab bolted to each flank, a pale plate in it, and gills behind that.
        shell(p, (s * 0.98, back + 1.75, -0.1), (s * 1.02, back + 3.85, -0.1), [(0, 1.25, 0.12, 0.2, 0, 0, 0.16), (0.5, 1.45, 0.15, 0.2, 0, 0, 0.16), (1, 1.25, 0.12, 0.2, 0, 0, 0.16)], "dark", up=(s, 0, 0), tech=0)
        p.beam((s * 1.12, back + 2.05, -0.38), (s * 1.12, back + 3.55, -0.38), 0.5, 0.12, "bone", 0.04, up=(s, 0, 0))
        for y in (back + 1.95, back + 3.65):
            for z in (0.36, -0.55):
                p.bolt((s * 1.14, y, z), (s, 0, 0), 0.08)
        slots(p, (s * 0.92, back + 0.75, -0.05), (s * 0.96, back + 1.5, -0.05), 4, 1.1, (s * 0.4, -0.6, 0), (0, 0, 1), "steel", 0.22)
        rivets(p, (s * 1.0, back + 4.1, 0.55), (s * 0.95, front - 0.3, 0.5), 3, (s, 0, 0.2), 0.06)
        # Hoses from the cells into the coil.
        p.pipe([(s * 0.5, back + 3.9, -1.75), (s * 0.95, back + 4.5, -1.5), (s * 1.02, back + 5.1, -0.75), (s * 0.7, front + 0.5, -0.55)], 0.12, "recess", ribs=1)
    # Three cells, slung under it side by side.
    for x, z in ((0, -1.86), (0.62, -1.52), (-0.62, -1.52)):
        p.lathe((x, back + 1.35, z), (x, back + 5, z), [(0, 0.24, "steel"), (0.1, 0.36, "steel"), (0.3, 0.42, "armor"), (0.95, 0.42, "armor"), (1.0, 0.35, "recess"), (1.05, 0.34, "glow"), (1.15, 0.34, "glow"), (1.2, 0.35, "recess"), (1.25, 0.42, "accent"), (1.6, 0.42, "accent"), (1.62, 0.42, "armor"), (2.3, 0.4, "armor"), (2.5, 0.3, "steel"), (2.65, 0.2, "steel")], "armor", 18)
    for y in (back + 1.75, back + 3.15):
        p.beam((0, y, -0.9), (0, y, -1.75), 1.5, 0.22, "dark", 0.05, up=(0, 1, 0))


def barrel(p, start, end):
    """Sleeves from the coil to the end, each a little slimmer than the one behind it, and a blunt block with the bore in it."""
    with p.at((0, start, 0), base=basis(V(0, 1, 0), (0, 0, 1))):
        long = end - start
        def sleeve(a, b, w, h, mat, cut=0.3):
            p.loft([oct8(w * 0.92, h * 0.92, a, cut), oct8(w, h, a + 0.1, cut), oct8(w, h, b - 0.1, cut), oct8(w * 0.92, h * 0.92, b, cut)], mat, tint=0.5)
        p.loft([oct8(0.66, 0.66, 0), oct8(0.64, 0.64, long - 1.2)], "recess")
        sleeve(0, 0.42, 0.98, 1.0, "accent")
        sleeve(0.5, 2.7, 0.92, 0.95, "armor")
        sleeve(2.78, 3.05, 0.94, 0.97, "dark")
        sleeve(3.13, 5.0, 0.82, 0.86, "armor")
        # Fins that stand off the bare barrel, where the last sleeve has ended.
        for i in range(4):
            sleeve(5.1 + i * 0.2, 5.22 + i * 0.2, 0.8, 0.84, "dark")
        for s in (1, -1):
            p.box((s * 0.93, 0, 1.6), (0.12, 0.9, 1.6), "dark", 0.04)
            p.box((s * 0.83, 0, 4.05), (0.1, 0.7, 1.3), "dark", 0.04)
            for z in (0.98, 2.22):
                p.bolt((s * 0.99, 0.26, z), (s, 0, 0), 0.09)
                p.bolt((s * 0.99, -0.26, z), (s, 0, 0), 0.09)
        # A keel under it, which ends in a hook.
        p.box((0, -1.0, 1.9), (0.42, 0.26, 3.7), "dark", 0.07)
        p.box((0, -0.92, 4.1), (0.34, 0.24, 1.0), "steel", 0.06)
        bore(p, 5.92, 0.86, 0.9, long - 5.92, 0.42, 1.0)


def spar(p, start, end):
    """One long bar over all of it, which carries the barrel, with daylight between the two."""
    high = 1.62
    p.beam((0, start, high), (0, end, high - 0.12), 0.46, 0.36, "dark", 0.08, up=(0, 0, 1))
    p.beam((0, start + 0.3, high + 0.2), (0, end - 1.6, high + 0.1), 0.24, 0.12, "steel", 0.03, up=(0, 0, 1))
    for y, w in ((start + 0.35, 1.0), (start + 3.2, 1.0), (start + 6.1, 1.1), (end - 0.3, 1.0)):
        p.beam((0, y, 0.7), (0, y, high + 0.1), w * 0.62, 0.42, "armor", 0.07, up=(0, 1, 0))
        for s in (1, -1):
            p.bolt((s * w * 0.31, y, 1.28), (s, 0, 0), 0.09)
    # The sight, in a hood on the bar.
    p.beam((0, start + 0.95, high + 0.45), (0, start + 2.55, high + 0.42), 0.62, 0.5, "dark", 0.08, up=(0, 0, 1))
    p.cyl((0, start + 2.45, high + 0.43), (0, start + 2.64, high + 0.43), 0.17, "sensor", 16)
    p.cyl((0, start + 0.9, high + 0.45), (0, start + 0.72, high + 0.45), 0.15, "recess", 14)


def edge(low, high, inner, outer, z):
    """How far a shield like a gill cover reaches to its two sides, at a height."""
    t = (z - low) / (high - low)
    return -smooth(*zip(*inner), t), smooth(*zip(*outer), t)


def bulwark(p):
    """Straight in front, round behind, in three plates with ribs bolted across. It faces +x, and its upper end leans
    far ahead: crates/mech-art/src/mech.rs hangs it upright, and it is up once the forearm lies across the chest."""
    low, high, bow, n = -6.0, 5.3, 0.9, 14
    inner = ((0, 1.3), (0.1, 1.95), (0.9, 2.1), (1, 1.85))
    outer = ((0, 0.85), (0.12, 1.95), (0.35, 2.6), (0.7, 2.75), (0.9, 2.2), (1, 1.25))
    wide, long = 2.75, high - low
    face = lambda x, z: -bow * (x / wide) ** 2 - bow * 0.5 * ((z - (high + low) / 2) / (long / 2)) ** 2
    with p.at(SHIELD, (-75, 0, 0)), p.at((0, 0, 0), (0, 0, -90)):
        for inset, back, front, paint, z0, z1 in (
            (0, -0.4, 0.05, "accent", low, high),
            (0.28, 0, 0.3, "armor", low + 0.35, low + long * 0.34),
            (0.28, 0, 0.38, "armor", low + long * 0.355, low + long * 0.655),
            (0.28, 0, 0.3, "armor", low + long * 0.67, high - 0.35),
            (0.95, 0.2, 0.58, "bone", low + long * 0.40, low + long * 0.61),
        ):
            rows = []
            for i in range(n + 1):
                z = z0 + (z1 - z0) * i / n
                x0, x1 = edge(low, high, inner, outer, z)
                xs = [x0 + inset + (x1 - x0 - 2 * inset) * q for q in (0, 0.18, 0.5, 0.82, 1)]
                rows.append([V(x, front + face(x, z), z) for x in xs] + [V(x, back + face(x, z), z) for x in reversed(xs)])
            p.loft(rows, paint, tint=0.5)
        for t in (0.2, 0.36, 0.52, 0.68, 0.84):
            z, z1 = low + long * t, low + long * (t + (t - 0.52) * 0.14)
            x0, x1 = edge(low, high, inner, outer, z)[0] + 0.3, edge(low, high, inner, outer, z1)[1] - 0.3
            def at(q):
                x, up = x0 + (x1 - x0) * q, z + (z1 - z) * q
                return V(x, 0.56 + face(x, up), up)
            for q in range(5):
                p.beam(at(q / 5), at((q + 1) / 5), 0.18, 0.26, "dark", 0.03, up=(0, 0, 1))
            for q in (0.03, 0.5, 0.97):
                p.bolt(at(q) + V(0, 0.1, 0), (0, 1, 0), 0.22)
        # The slot to look through, and what holds it to the arm.
        p.box((0.1, 0.32, 3.2), (1.6, 0.3, 0.34), "recess", 0.05)
        p.box((0, -0.7, 0.3), (1.4, 0.8, 3.0), "dark", 0.12)
        for z in (-0.7, 1.2):
            p.beam((0, -0.6, z), (0, -1.7, z), 0.6, 0.5, "frame", 0.08, up=(0, 0, 1))
    with p.at(SHIELD, (-75, 0, 0)):
        p.mark((6.25, -0.85, 2.4), (-1, 0, 0), (0, 0, 1), 1.5, 1.0, "number")


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "seawall_legs": [(skirt_side, (1.95, 0, 9.4), "pelvis"), (skirt_rear, (1.1, -1.0, 9.4), "pelvis"),
                     (thigh, mech.HIP, "pelvis"), (shin, mech.KNEE, "thigh"), (foot, mech.ANKLE, "shin"), (toe, mech.TOE, "foot")],
    "seawall_arms": [(shoulder, mech.SHOULDER, "torso"), (upper_arm, ARM, "shoulder"), (forearm, mech.ELBOW, "upper_arm"), (hand, mech.WRIST, "forearm")],
    "seawall_engines": [(engine, SIDE, "torso")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part)
        part.finish()
        parts.append(part)

    one("seawall_legs/pelvis", (0, 0, 9.0), None, pelvis)
    one("seawall_torso/torso", (0, 0, 9.9), "pelvis", torso)
    one("seawall_head/head", (0, 0.15, 14.4), "torso", head)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                if parent in own:
                    above = f"{item}/{parent}_{letter}"
                else:
                    above = "seawall_legs/pelvis" if parent == "pelvis" else "torso"
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
    parts.append(mirrored(gun, "seawall_gun/gun_R", GRIP, "hand_R", 1))
    parts.append(mirrored(bulwark, "seawall_gun/bulwark_L", SHIELD, "forearm_L", -1))
    return parts
