"""Vigil: as broad as a gatehouse, pale stone gray edged in dark blue, with a small head that looks over a high gorget. On
each forearm hangs one leaf of a gate, nearly as tall as itself. It closes the two in front of it, and then there is one
great shield with a seam down the middle. The seam opens for the gun that sits low in its chest, and only for that.

The pieces are called by their items in crates/mech-sim/src/parts.rs: `lychgate` is the gun and the two leaves, and the
head, torso, arms, legs, engines and shoulders are `sallet`, `gatehouse`, `wardens`, `footings`, `curfew` and `vespers`.
Its joints are where the standard mech has them, so any of these fits on any other mech. The leaves are made the way they
stand when they are shut. Where they are otherwise is in crates/mech-art/src/gate.rs, which has LEAF, GRIP and OUT too.
"""

import math
import random

from mathutils import Vector

import mech
from ammonite import both
from kit import Part, V, basis, mirrored
from marlin import drum, jet, rivets, slots
from plates import blade, hand as plated_hand, shell, tasset

ARM = V(4.05, -0.1, 13.0)
# The gun: its pivot is on the line of its bore. The barrel slides out this far through the seam.
GUN = V(0, 0.6, 11.55)
OUT = 4.3
# The right leaf: its pivot, on the line of its middle bolt. The seam is at x = 0.
LEAF = V(1.75, 4.55, 9.2)
# The bar on its back that the fist closes round, from there.
GRIP = V(0.25, -1.15, 1.1)
WIDE, FOOT, TOP = 4.25, -7.1, 5.9
# Where the engines hang, and the way they blow.
SIDE = V(1.25, -1.95, 11.3)
NOZZLE = V(0.1, -0.45, -1).normalized()


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    shell(p, (0, 0, 7.4), (0, 0, 9.55), [(0, 1.1, 0.6, 0.7, 0.1), (0.4, 2.3, 0.95, 1.0, 0.15), (0.75, 3.0, 1.05, 1.1, 0.12), (1, 2.5, 0.9, 0.95, 0.08)], "dark")
    for k in range(3):
        z = 9.4 + 0.24 * k
        with p.at(scale=(1.25, 0.95, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.22), [(0, 1.0, "recess"), (0.04, 1.2), (0.18, 1.2), (0.22, 1.0, "recess")], "steel" if k == 1 else "frame", 28)
    # A broad plate hangs in front and one behind, cut straight like the end of a beam.
    shell(p, (0, 1.32, 6.3), (0, 1.28, 9.75), [(0, 1.0, 0.14, 0.3, 0.08), (0.25, 1.5, 0.2, 0.36, 0.14), (0.8, 1.75, 0.22, 0.4, 0.16), (1, 1.4, 0.14, 0.4, 0.1)], "armor", rim="accent", cuts=(0.46,), tech=0)
    rivets(p, (-0.55, 1.6, 9.35), (0.55, 1.6, 9.35), 5, (0, 1, 0), 0.05)
    shell(p, (0, -1.25, 5.9), (0, -1.25, 9.7), [(0, 1.3, 0.36, 0.16, 0, 0.1), (0.4, 1.7, 0.36, 0.2, 0, 0.12), (1, 1.5, 0.4, 0.16, 0, 0.08)], "armor", rim="accent", cuts=(0.5,), tech=0)
    slots(p, (0, -1.5, 8.2), (0, -1.5, 9.1), 5, 0.9, (0, -1, 0.1), (1, 0, 0), "recess", 0.08)

    def side(_):
        drum(p, (0.8, 0, 8.7), (1.7, 0, 8.7), 0.8)
        p.pipe([(0.75, -0.9, 9.3), (1.4, -1.15, 8.9), (1.5, -0.7, 8.1)], 0.1, "recess", ribs=1)
        p.piston((0.7, 0.9, 9.2), (1.5, 0.8, 7.9), 0.11)
    both(p, side)


def plate(p, at, tip, w0, w1, up, cut=0.5):
    """One of the short plates round the hips: two layers, bolted along the foot."""
    at, tip, up = Vector(at), Vector(tip), Vector(up).normalized()
    along = (tip - at).normalized().cross(up).normalized()
    tasset(p, at, tip, w0, w1, "armor", up, rim="accent", thick=0.2, point=0.06, cuts=(cut,))
    q = lambda t: at.lerp(tip, t)
    shell(p, q(0.1) + up * 0.2, q(cut - 0.05) + up * 0.2, [(0, w0 * 0.5, 0.06, 0.1, 0.03), (0.3, w0 * 0.66, 0.09, 0.1, 0.06), (1, w1 * 0.62, 0.07, 0.1, 0.05)], "armor", up=up, tech=0)
    rivets(p, q(0.86) + up * 0.24 - along * w1 * 0.38, q(0.86) + up * 0.24 + along * w1 * 0.38, 6, up, 0.045)
    p.cyl(at - along * w0 * 0.42, at + along * w0 * 0.42, 0.15, "steel", 14)


def skirt_front(p):
    plate(p, (1.42, 1.15, 9.6), (2.15, 1.9, 5.7), 1.25, 1.75, (0.35, 1, 0.12))


def skirt_side(p):
    plate(p, (2.05, 0, 9.6), (3.5, 0, 5.9), 1.6, 2.1, (1, 0, 0.35), 0.46)
    for y in (-0.5, 0.45):
        p.piston((1.9, y, 9.3), (2.4, y, 7.8), 0.1)
    p.mark((7, 0, 7.4), (-1, 0, 0), (0, 0, 1), 0.8, 0.5, "number")


def skirt_rear(p):
    plate(p, (1.35, -1.05, 9.6), (2.2, -1.95, 5.4), 1.3, 1.7, (0.4, -1, 0.12))


def thigh(p):
    hip, knee = Vector(mech.HIP), Vector(mech.KNEE)
    n = lambda t: hip.lerp(knee, t)
    p.joint((1.0, 0, 8.7), (2.4, 0, 8.7), 0.84)
    p.cyl(hip, knee, 0.5, "frame", 14)
    shell(p, n(0.05), n(0.88), [(0, 1.7, 0.95, 0.9, 0.05), (0.35, 2.05, 1.12, 1.05, 0.1), (0.78, 1.85, 1.0, 0.85, 0.1), (1, 1.5, 0.8, 0.65, 0.05)], "dark", cuts=(0.42,))
    shell(p, n(0.22) + V(0.05, 0.98, 0), n(0.82) + V(0, 0.9, 0), [(0, 1.0, 0.14, 0.25, 0.06), (0.5, 1.4, 0.2, 0.3, 0.12), (1, 1.05, 0.12, 0.25, 0.06)], "armor", tech=0, rim="accent")
    shell(p, n(0.28) + V(0.98, 0, 0), n(0.84) + V(0.9, 0, 0), [(0, 0.8, 0.12, 0.2, 0.04), (0.5, 1.15, 0.16, 0.2, 0.08), (1, 0.8, 0.1, 0.2, 0.04)], "armor", up=(1, 0, 0), tech=0)
    drum(p, knee - V(0.85, 0, 0), knee + V(0.85, 0, 0), 0.72)
    for s in (0.38, -0.38):
        p.piston(knee + V(s, -0.85, 1.6), knee + V(s, -0.72, 0.2), 0.14)


def shin(p):
    """A pillar: broad at the foot, with a buttress down each side."""
    knee, ankle = Vector(mech.KNEE), Vector(mech.ANKLE)
    a, b = ankle.lerp(knee, 0.02), ankle.lerp(knee, 0.93)
    n = lambda t: a.lerp(b, t)
    shell(p, a, b, [(0, 2.15, 1.1, 1.15, 0.12, 0.05), (0.22, 1.85, 0.95, 1.05, 0.15, 0.05), (0.62, 2.1, 1.05, 1.3, 0.22, 0.1), (0.87, 1.95, 1.0, 1.15, 0.22, 0.08), (1, 1.55, 0.78, 0.8, 0.15, 0)], "armor", cuts=(0.2, 0.66), bands=((0.02, 0.1, "accent"),))
    shell(p, n(0.12) + V(0, 1.12, 0), n(0.8) + V(0, 1.18, 0), [(0, 1.15, 0.16, 0.3, 0.08), (0.6, 1.4, 0.22, 0.3, 0.16), (1, 1.05, 0.12, 0.3, 0.08)], "armor", tech=0, rim="accent")
    for t in (0.2, 0.7):
        rivets(p, n(t) + V(-0.42, 1.36, 0), n(t) + V(0.42, 1.36, 0), 4, (0, 1, 0), 0.05)
    for s in (1, -1):
        shell(p, n(0.0) + V(s * 1.05, -0.1, 0), n(0.72) + V(s * 0.98, -0.1, 0), [(0, 1.1, 0.3, 0.3, 0.02), (0.5, 0.85, 0.2, 0.3, 0.04), (1, 0.5, 0.06, 0.25, 0.02)], "armor", up=(s, 0, 0.1), tech=0, rim="accent")
        drum(p, knee + V(s * 0.8, 0, 0), knee + V(s * 1.08, 0, 0), 0.5)
    slots(p, n(0.5) + V(0, -1.32, 0), n(0.82) + V(0, -1.25, 0), 6, 0.95, (0, -0.4, 1), (1, 0, 0))
    for s in (0.42, -0.42):
        jet(p, n(0.4) + V(s, -1.2, 0), (0, -0.45, -1), 0.3, 0.7)
        p.piston(n(0.08) + V(s * 1.9, -0.95, 0), n(0.4) + V(s * 2.0, -1.0, 0), 0.09)
    # The knee is a broad square block.
    q = knee + V(0, 0.8, 0)
    shell(p, q + V(0, -0.05, -0.85), q + V(0, -0.1, 1.15), [(0, 1.0, 0.25, 0.2, 0.06), (0.35, 1.7, 0.44, 0.35, 0.12), (0.75, 1.7, 0.42, 0.35, 0.12), (1, 1.2, 0.14, 0.25, 0.04)], "accent", rim="armor", tech=0)
    p.mark((7, -0.1, 3.4), (-1, 0, 0), (0, 0, 1), 0.75, 0.5, "small")


def foot(p):
    p.joint((1.3, -0.12, 1.15), (2.66, -0.12, 1.15), 0.56)
    shell(p, (1.98, -1.5, 0.46), (1.98, 1.42, 0.4), [(0, 1.3, 0.38, 0.42, 0, 0, 0.16), (0.5, 1.6, 0.48, 0.36, 0.04, 0, 0.2), (1, 1.85, 0.36, 0.36, 0.04, 0, 0.18)], "dark", up=(0, 0, 1))
    shell(p, (1.98, 0.15, 1.42), (1.98, 1.55, 0.8), [(0, 1.45, 0.3, 0.5, 0.08, 0, 0.16), (0.6, 1.9, 0.28, 0.46, 0.1, 0, 0.2), (1, 1.95, 0.2, 0.36, 0.08, 0, 0.18)], "armor", up=(0, 0.35, 1), rim="accent", tech=0)
    shell(p, (1.98, -1.25, 0.35), (1.98, -0.9, 1.85), [(0, 1.35, 0.36, 0.4, 0, 0.05, 0.16), (0.5, 1.25, 0.32, 0.46, 0, 0.1, 0.15), (1, 0.8, 0.18, 0.26, 0, 0.05, 0.1)], "armor", tech=0, rim="accent")


def toe(p):
    """Cut off square, like a doorstep."""
    p.joint((1.28, 1.32, 0.42), (2.68, 1.32, 0.42), 0.26)
    shell(p, (1.98, 1.36, 0.38), (1.98, 2.95, 0.26), [(0, 1.88, 0.46, 0.36, 0.05, 0, 0.18), (0.5, 1.85, 0.42, 0.28, 0.05, 0, 0.18), (0.9, 1.7, 0.3, 0.24, 0.04, 0, 0.14), (1, 1.5, 0.18, 0.18, 0.02, 0, 0.08)], "armor", up=(0, 0, 1), tech=0, rim="accent")
    for x in (-0.5, 0, 0.5):
        p.beam((1.98 + x, 1.65, 0.84), (1.98 + x, 2.55, 0.68), 0.12, 0.08, "recess", 0.01, up=(0, 0, 1))


# Body ------------------------------------------------------------------------------------------
def torso(p):
    for k in range(5):
        z, r = 9.85 + 0.21 * k, 1.05 - 0.06 * math.sin(math.pi * (k + 0.5) / 5)
        with p.at(scale=(1.25, 0.95, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.18), [(0, r * 0.86, "recess"), (0.04, r), (0.14, r), (0.18, r * 0.86, "recess")], "steel" if k % 3 == 1 else "frame", 28)
    # The frame, dark, with a deep chamber through the middle where the gun sits.
    shell(p, (0, -0.25, 10.4), (0, -0.25, 14.4), [(0, 2.6, 0.95, 1.1), (0.3, 4.0, 1.2, 1.4, 0.05), (0.75, 4.9, 1.2, 1.6, 0.08), (1, 3.2, 0.7, 1.2)], "dark")
    # The breast: one slab over the top, and a jamb on either side of the gun.
    shell(p, (0, 0.62, 12.45), (0, 0.45, 14.35), [(0, 3.7, 1.02, 0.5, 0.2, 0, 0.3), (0.45, 4.5, 1.05, 0.55, 0.26, 0, 0.35), (1, 3.1, 0.45, 0.55, 0.1, 0, 0.2)], "armor", rim="accent", bands=((0.6, 0.78, "accent"),), tech=0)
    rivets(p, (-1.5, 1.72, 12.85), (1.5, 1.72, 12.85), 11, (0, 1, 0.1), 0.05)
    # What the gun looks out of: a heavy square ring.
    c = Vector(GUN)
    for z, w in ((1.02, 2.5), (-1.02, 2.3)):
        p.beam(c + V(-w / 2, 0.95, z), c + V(w / 2, 0.95, z), 0.42, 0.9, "steel", 0.1, up=(0, 1, 0))
    p.lathe(c + V(0, 0.3, 0), c + V(0, 1.2, 0), [(0, 1.18, "dark"), (0.05, 1.2, "dark"), (0.62, 1.2, "steel"), (0.78, 1.08, "steel"), (0.8, 0.94, "recess"), (0.1, 0.9, "recess")], "dark", 32)
    for i in range(12):
        t = 2 * math.pi * (i + 0.5) / 12
        p.bolt(c + V(1.12 * math.cos(t), 1.03, 1.12 * math.sin(t)), (0, 1, 0), 0.055)
    # The belly under it.
    shell(p, (0, 0.72, 9.95), (0, 0.8, 10.75), [(0, 1.6, 0.55, 0.4, 0.06), (0.6, 2.5, 0.72, 0.4, 0.1), (1, 2.7, 0.62, 0.4, 0.08)], "armor", tech=0, rim="accent")

    def side(_):
        # The jamb: tall, square and thick.
        shell(p, (1.62, 0.6, 10.55), (1.95, 0.62, 12.7), [(0, 1.0, 0.72, 0.6, 0.05, 0, 0.14), (0.4, 1.35, 0.95, 0.6, 0.08, 0, 0.18), (1, 1.5, 0.98, 0.6, 0.08, 0, 0.18)], "armor", rim="accent", up=(0.3, 1, 0))
        shell(p, (2.35, -0.2, 11.0), (2.75, -0.3, 13.1), [(0, 1.3, 0.2, 0.4, 0.05), (0.5, 1.9, 0.26, 0.4, 0.08), (1, 1.7, 0.2, 0.4, 0.05)], "armor", up=(1, 0.05, -0.1), tech=0)
        slots(p, (2.62, -0.2, 11.5), (2.85, -0.25, 12.6), 6, 1.0, (0, 0, 1), (0, 1, 0), "recess", 0.1)
        drum(p, (1.6, -0.1, 13.0), (2.75, -0.1, 13.0), 0.95)
        # Half of the gorget: a wall that the head looks over.
        shell(p, (0.74, 0.74, 13.95), (0.98, 1.02, 15.08), [(0, 1.5, 0.3, 0.45, 0.02, 0, 0.12), (0.6, 1.5, 0.22, 0.35, 0.04, 0, 0.12), (1, 1.4, 0.14, 0.25, 0.02, 0, 0.1)], "armor", up=(0.42, 1, 0), rim="accent", tech=0)
        shell(p, (1.6, -0.35, 14.0), (1.9, -0.42, 15.4), [(0, 1.7, 0.3, 0.4, 0.02, 0, 0.12), (0.6, 1.6, 0.22, 0.3, 0.04, 0, 0.12), (1, 1.4, 0.14, 0.2, 0.02, 0, 0.1)], "armor", up=(1, 0.05, 0), rim="accent", tech=0)
        rivets(p, (0.42, 1.2, 14.72), (1.36, 0.88, 14.72), 5, (0.4, 1, 0), 0.04)
        p.piston((1.0, 0.95, 10.0), (1.7, 0.95, 11.2), 0.14)
        p.pipe([(1.15, -0.6, 9.95), (1.65, -0.95, 10.7), (1.95, -1.1, 11.7)], 0.14, "recess", ribs=1)
        # The back: two tall ribs, like the piers of a wall, with the engines hung between them.
        shell(p, (1.95, -1.35, 10.6), (1.85, -1.55, 14.5), [(0, 0.8, 0.4, 0.4, 0, 0.04), (0.5, 1.05, 0.4, 0.62, 0, 0.08), (1, 0.7, 0.4, 0.3, 0, 0.04)], "armor", rim="accent", cuts=(0.4,), tech=0)
    both(p, side)
    p.cyl((0, 0, 13.8), (0, 0.1, 14.7), 0.52, "frame", 16)
    for s in (1, -1):
        p.pipe([(s * 0.38, 0.38, 13.9), (s * 0.55, 0.52, 14.3), (s * 0.32, 0.26, 14.7)], 0.09, "recess", ribs=1)
    shell(p, (0, -1.55, 10.7), (0, -1.6, 14.3), [(0, 1.6, 0.5, 0.35, 0, 0.05), (0.5, 2.6, 0.55, 0.5, 0, 0.1), (1, 2.0, 0.5, 0.3, 0, 0.05)], "dark")
    shell(p, (0, -1.1, 13.9), (0, -1.2, 15.5), [(0, 2.2, 0.3, 0.35, 0, 0.05), (0.6, 2.0, 0.22, 0.26, 0, 0.06), (1, 1.5, 0.14, 0.16, 0, 0.03)], "armor", rim="accent", tech=0)
    slots(p, (0, -1.98, 12.2), (0, -1.95, 13.7), 8, 1.5, (0, -0.4, 1), (1, 0, 0), "recess", 0.14)
    p.mark((1.95, 6, 11.6), (0, -1, 0), (0, 0, 1), 0.7, 0.46, "small")


def head(p):
    """Small and round-shouldered, a rounded cap down over one level line of light."""
    k = dict(tech=0, lip=0.04)
    with p.at((0, 0.14, 14.5), scale=(1.12, 1.12, 1.12)):
        p.lathe((0, 0, -0.35), (0, 0, 0.25), [(0, 0.46, "recess"), (0.2, 0.54, "frame"), (0.4, 0.46, "recess"), (0.6, 0.5)], "frame", 18)
        shell(p, (0, 0.02, 0.1), (0, -0.05, 1.55), [(0, 0.8, 0.55, 0.5, 0.12), (0.5, 1.12, 0.66, 0.72, 0.16), (0.8, 1.12, 0.62, 0.72, 0.14), (1, 0.8, 0.4, 0.5, 0.08)], "dark", **k)
        # The jaw: a plain wedge, open down the middle for air.
        for s in (1, -1):
            shell(p, (s * 0.27, 0.42, 0.0), (s * 0.33, 0.44, 0.92), [(0, 0.4, 0.28, 0.2, 0.03), (0.6, 0.56, 0.38, 0.25, 0.05), (1, 0.6, 0.34, 0.25, 0.04)], "armor", up=(s * 0.55, 1, 0), inside="armor", deep=0.0, **k)
            for j in range(3):
                p.beam((s * 0.3, 0.86, 0.22 + 0.16 * j), (s * 0.55, 0.7, 0.24 + 0.16 * j), 0.05, 0.06, "recess", 0.01, up=(s * 0.5, 1, 0))
        p.box((0, 0.76, 1.06), (1.1, 0.14, 0.085), "sensor", 0.02)
        p.box((0, 0.8, 1.17), (1.18, 0.2, 0.07), "dark", 0.01)
        p.box((0, 0.8, 0.95), (1.18, 0.18, 0.07), "dark", 0.01)
        # The cap, in three plates over a rounded crown, with a low ridge along it.
        shell(p, (0, -0.02, 1.14), (0, -0.1, 2.02), [(0, 1.52, 0.96, 0.98, 0.1, 0.05, 0.42), (0.35, 1.46, 0.9, 0.94, 0.1, 0.05, 0.42), (0.75, 1.14, 0.66, 0.74, 0.06, 0.03, 0.34), (1, 0.6, 0.3, 0.4, 0.03, 0.02, 0.18)], "armor", bands=((0.0, 0.17, "accent"),), inside="armor", deep=0.0, **k)
        blade(p, [(0, 0.78, 1.55), (0, 0.1, 2.12), (0, -0.85, 1.7)], [(0, 0.1, 0.06), (0.5, 0.2, 0.1), (1, 0.1, 0.06)], "accent", up=(0, 0, 1))
        for s in (1, -1):
            shell(p, (s * 0.66, -0.2, 0.2), (s * 0.7, -0.25, 1.2), [(0, 0.6, 0.08, 0.14), (0.5, 0.9, 0.12, 0.16), (1, 0.85, 0.08, 0.12)], "armor", up=(s, 0, 0.05), inside="armor", deep=0.0, **k)
            p.cyl((s * 0.72, 0.18, 1.0), (s * 0.88, 0.18, 1.0), 0.16, "steel", 16)


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    """Under the great plates there is a second, and a joint as thick as a thigh."""
    p.joint((2.4, -0.1, 13.0), (4.75, -0.1, 13.0), 0.86)
    shell(p, (2.7, -0.1, 13.75), (5.15, -0.1, 13.1), [(0, 2.0, 0.4, 0.7, 0.06), (0.5, 2.5, 0.48, 0.8, 0.08), (1, 2.1, 0.3, 0.9, 0.05)], "dark", up=(0.25, 0, 1), tech=0)
    p.pipe([(2.5, -0.95, 13.6), (3.2, -1.3, 13.7), (4.0, -0.95, 13.3)], 0.13, "recess", ribs=1)
    # One of the plates stays when there is nothing on the shoulder.
    shell(p, (3.1, -0.1, 14.1), (5.25, -0.1, 13.35), [(0, 2.0, 0.22, 0.4, 0.05), (0.5, 2.6, 0.3, 0.4, 0.1), (1, 2.3, 0.16, 0.4, 0.05)], "armor", up=(0.33, 0, 1), tech=0, rim="accent")


    for q, way in THRUSTERS:
        p.beam(V(*q) - V(*way).normalized() * 0.5, V(*q), 0.7, 0.7, "dark", 0.08)
        jet(p, V(*q) - V(*way).normalized() * 0.1, way, 0.27, 0.45)


# Where they are and the way they blow: crates/mech-art/src/puffers.rs has them too.
THRUSTERS = (((5.2, 0.75, 12.55), (0.8, 0, -0.6)), ((5.2, -0.95, 12.55), (0.8, 0, -0.6)), ((3.3, -1.45, 12.75), (0.1, -0.95, -0.3)))


def upper_arm(p):
    elbow = Vector(mech.ELBOW)
    n = lambda t: ARM.lerp(elbow, t)
    p.cyl(ARM, elbow, 0.48, "frame", 14)
    shell(p, n(0.04), n(0.84), [(0, 1.5, 0.85, 0.85), (0.4, 1.8, 0.98, 0.95), (1, 1.5, 0.82, 0.8)], "dark", up=(1, 0.4, 0), cuts=(0.6,))
    shell(p, n(0.2) + V(0.86, 0.0, 0), n(0.84) + V(0.8, 0.0, 0), [(0, 1.2, 0.2, 0.3, 0.05), (0.5, 1.6, 0.26, 0.3, 0.1), (1, 1.2, 0.16, 0.3, 0.05)], "armor", up=(1, 0.05, 0), tech=0, rim="accent")
    drum(p, elbow - V(0, 0.9, 0), elbow + V(0, 0.9, 0), 0.72)
    p.piston(elbow + V(-0.68, 0.1, 0.2), elbow + V(-0.82, 0.1, 1.9), 0.14)


def forearm(p):
    """A post, with two heavy straps on the outside that the leaf hangs from."""
    elbow, wrist = Vector(mech.ELBOW), Vector(mech.WRIST)
    n = lambda t: elbow.lerp(wrist, t)
    p.cyl(elbow, wrist, 0.4, "frame", 14)
    shell(p, n(0.04), n(0.98), [(0, 1.5, 0.85, 0.75, 0.05), (0.3, 1.95, 1.05, 0.95, 0.1), (0.8, 1.85, 1.0, 0.9, 0.1), (1, 2.0, 1.02, 0.98, 0.08)], "armor", up=(1, 0.15, 0), cuts=(0.5,), rim="accent")
    for t in (0.26, 0.74):
        q = n(t)
        for s in (1, -1):
            p.beam(q + V(1.14, s * 0.5, 0), q + V(0.3, s * 1.08, 0), 0.42, 0.14, "accent", 0.03, up=(0.6, s, 0))
            p.beam(q + V(0.36, s * 1.08, 0), q + V(-0.6, s * 0.92, 0), 0.42, 0.14, "accent", 0.03, up=(0, s, 0))
        p.box(q + V(1.24, 0, 0), (0.3, 1.0, 0.5), "steel", 0.07)
        for y in (-0.3, 0.3):
            p.bolt(q + V(1.4, y, 0), (1, 0, 0), 0.08)
    slots(p, n(0.36) + V(-0.98, 0, 0), n(0.62) + V(-0.98, 0, 0), 5, 0.8, (-1, 0, 0.3), (0, 1, 0), "recess", 0.1)
    p.lathe(n(0.9), n(1.05), [(0, 0.58, "dark"), (0.1, 0.66, "steel"), (0.3, 0.66, "steel"), (0.38, 0.52, "recess")], "steel", 22)
    for s in (1, -1):
        drum(p, elbow + V(0, s * 0.82, 0), elbow + V(0, s * 1.06, 0), 0.5)


def hand(p):
    wrist = Vector(mech.WRIST)
    plated_hand(p, wrist + V(0, 0, -0.18), (0.0, 0.05, -1), (-1, 0.0, 0), 1.2, 78, back="armor", thumb=-1)
    shell(p, wrist + V(0.5, 0.05, -0.4), wrist + V(0.55, 0.1, -1.5), [(0, 0.95, 0.12, 0.2, 0.04), (0.6, 1.3, 0.2, 0.2, 0.06), (1, 1.2, 0.16, 0.2, 0.04)], "armor", up=(1, 0, 0), tech=0, rim="accent")


# Shoulders -------------------------------------------------------------------------------------
def rack(p):
    """The great plates over the shoulder: a roof with two eaves. Under the back of it stand two bells of mortars."""
    p.beam((3.2, -0.4, 13.7), (3.5, -0.4, 14.7), 0.8, 1.0, "frame", 0.1)
    t = math.radians(26)
    d, up = V(math.cos(t), 0, -math.sin(t)), V(math.sin(t), 0, math.cos(t))
    a = V(1.95, -0.1, 15.55)
    shell(p, a, a + d * 4.1, [(0, 2.7, 0.3, 0.55, 0.06, 0, 0.16), (0.3, 3.5, 0.55, 0.6, 0.12, 0, 0.24), (0.75, 3.7, 0.5, 0.65, 0.12, 0, 0.26), (1, 3.2, 0.2, 0.7, 0.05, 0, 0.18)], "armor", up=up, rim="accent", cuts=(0.42,), tech=0)
    for s in (1, -1):
        rivets(p, a + d * 1.95 + V(0, s * 1.5, 0) + up * 0.42, a + d * 3.7 + V(0, s * 1.45, 0) + up * 0.3, 6, up, 0.055)
    # The outer wall of it.
    b = a + d * 3.75 + V(0.1, 0, 0.1)
    shell(p, b, b + V(0.32, 0, -2.5), [(0, 2.7, 0.2, 0.5, 0.05, 0, 0.16), (0.4, 3.3, 0.36, 0.45, 0.1, 0, 0.2), (0.85, 2.9, 0.3, 0.4, 0.08, 0, 0.2), (1, 2.3, 0.14, 0.3, 0.04, 0, 0.14)], "armor", up=(1, 0, 0.12), rim="accent", cuts=(0.62,), tech=0)
    rivets(p, b + V(0.6, -1.1, -1.85), b + V(0.6, 1.1, -1.85), 7, (1, 0, 0.1), 0.05)
    for k in range(2):
        at = V(2.75 + 1.0 * k, -1.85, 14.35 - 0.42 * k)
        p.lathe(at + V(0, 0.55, -0.95), at + V(0, -0.3, 0.95), [(0, 0.3, "steel"), (0.12, 0.44, "dark"), (1.5, 0.44, "dark"), (1.55, 0.5, "steel"), (2.05, 0.5, "steel"), (2.1, 0.32, "recess"), (1.7, 0.28, "recess"), (1.68, 0.02, "recess")], "dark", 20)
        p.beam(at + V(0, 0.4, -0.3), at + V(0.1, 1.2, -0.2), 0.4, 0.3, "frame", 0.05)
    p.mark((9, -0.1, 12.9), (-1, 0, 0), (0, 0, 1), 1.5, 0.9, "number")


# Engines ---------------------------------------------------------------------------------------
def engine(p):
    """Two short, wide ones, each in a square block like a chimney."""
    at = SIDE
    p.beam(at + V(-0.3, 0.9, 0.6), at + V(0, 0.1, 0.4), 1.1, 0.9, "frame", 0.12)
    top, low = at - NOZZLE * 1.5, at + NOZZLE * 1.7
    shell(p, top, top.lerp(low, 0.62), [(0, 1.5, 0.7, 0.75, 0.03, 0.03, 0.2), (0.3, 1.9, 0.9, 0.95, 0.04, 0.04, 0.26), (1, 1.85, 0.88, 0.92, 0.04, 0.04, 0.26)], "armor", rim="accent", cuts=(0.4,), up=(0, 1, 0))
    p.lathe(top.lerp(low, 0.55), low, [(0, 0.7, "dark"), (0.1, 0.84, "steel"), (0.35, 0.86, "steel"), (0.4, 0.8, "burnt"), (0.8, 0.9, "burnt"), (1.25, 1.04, "burnt"), (1.36, 1.03, "steel"), (1.32, 0.94, "burnt"), (0.9, 0.76, "burnt"), (0.5, 0.5, "burnt"), (0.45, 0.32, "heat"), (0.43, 0.02)], "steel", 30)
    B = basis(NOZZLE)
    for i in range(12):
        t = 2 * math.pi * i / 12
        out = B @ V(math.cos(t), math.sin(t), 0)
        q = top.lerp(low, 0.86) + out * 0.93
        p.beam(q - NOZZLE * 0.2, q + NOZZLE * 0.24, 0.12, 0.08, "steel", 0.02, up=out)
    slots(p, top.lerp(low, 0.3) + V(0, -1.0, 0), top.lerp(low, 0.52) + V(0, -0.98, 0), 4, 1.0, (0, -0.5, 1), (1, 0, 0), "recess", 0.1)
    p.pipe([at + V(-0.3, 0.8, 1.0), at + V(0.05, 0.3, 1.9), top + V(0, 0.1, 0.1)], 0.14, "recess", ribs=1)


# The gun and the gate --------------------------------------------------------------------------
def cannon(p):
    """The ball that the barrel is held in, which fills the ring in its chest."""
    with p.at(GUN):
        p.lathe((0, -0.6, 0), (0, 1.05, 0), [(0, 0.6, "dark"), (0.2, 0.84, "dark"), (0.9, 0.9, "steel"), (1.3, 0.86, "armor"), (1.55, 0.8, "armor"), (1.65, 0.76, "accent"), (1.65, 0.66, "recess"), (0.9, 0.64, "recess")], "dark", 32)


def barrel(p):
    """Thick, in sleeves that get slimmer towards the end, with a small dark bore."""
    with p.at(GUN):
        end = 2.15
        p.lathe((0, end - 5.2, 0), (0, end, 0), [(0, 0.3, "dark"), (0.05, 0.5, "steel"), (0.3, 0.5, "steel"), (0.35, 0.56, "dark"), (1.9, 0.56, "dark"), (1.95, 0.6, "steel"), (2.15, 0.6, "steel"), (2.2, 0.45, "recess"), (2.36, 0.45, "recess"),
                                                (2.4, 0.57, "dark"), (3.5, 0.56, "dark"), (3.54, 0.44, "recess"), (3.7, 0.44, "recess"), (3.74, 0.54, "steel"), (4.95, 0.52, "steel"), (5.12, 0.42, "steel"), (5.2, 0.33, "dark"),
                                                (5.2, 0.24, "recess"), (4.2, 0.2, "recess"), (4.18, 0.14, "glow"), (4.2, 0.01, "glow")], "dark", 30)
        for i in range(4):
            t = math.pi / 4 + math.pi / 2 * i
            out = V(math.cos(t), 0, math.sin(t))
            p.beam(out * 0.56 + V(0, end - 2.75, 0), out * 0.55 + V(0, end - 1.75, 0), 0.3, 0.1, "armor", 0.03, up=out)
            for y in (0.5, 0.8):
                p.beam(out * 0.52 + V(0, end - y - 0.1, 0), out * 0.52 + V(0, end - y + 0.06, 0), 0.24, 0.05, "recess", 0.01, up=out)


def leaf(p, emblem):
    """One leaf of the gate. From the seam it bends back a little to the outside, so that shut it is a shallow prow."""
    def edge(z):
        """How far out it reaches at this height: a slanted shoulder on top, and drawn in towards the foot."""
        up = min(WIDE, 1.55 + (TOP - z) * 1.25)
        t = max(0.0, min(1.0, (z - FOOT) / 6.2))
        return min(up, 1.05 + (WIDE - 1.05) * (1 - (1 - t) ** 1.7))
    bow = lambda x: 0.95 * (max(0.0, x - 0.55) / WIDE) ** 1.5

    def layer(ins, y0, y1, mat, z0, z1, x0=0.0, tint=0.5):
        zs = sorted({z0, z1, *[z for z in (FOOT + 0.5 * k for k in range(27)) if z0 + 0.1 < z < z1 - 0.1], *[z for z in (TOP - (WIDE - 1.55) / 1.25,) if z0 + 0.1 < z < z1 - 0.1]})
        rows = []
        for z in zs:
            lo, hi = x0 + ins, max(x0 + ins + 0.2, edge(z) - ins)
            xs = [lo + (hi - lo) * q for q in (0, 0.2, 0.42, 0.64, 0.84, 1)]
            c = 0.07
            front = [V(x + (c if i == 0 else -c if i == 5 else 0), y1 - bow(x), z) for i, x in enumerate(xs)]
            rows.append([V(lo, y1 - bow(lo) - c, z)] + front + [V(hi, y1 - bow(hi) - c, z)] + [V(x, y0 - bow(x), z) for x in reversed(xs)])
        p.loft(rows, mat, tint=tint)

    with p.at(V(0, LEAF.y, LEAF.z)):
        # A blue sheet with slabs of gray on it, one over the other.
        layer(0.0, -0.4, 0.0, "accent", FOOT, TOP)
        split = -2.1
        layer(0.26, -0.1, 0.24, "armor", split + 0.16, TOP - 0.26, 0.42)
        layer(0.26, -0.1, 0.24, "armor", FOOT + 0.4, split - 0.16, 0.42)
        layer(0.75, 0.0, 0.42, "armor", split + 0.7, TOP - 1.2, 0.95)
        layer(0.62, 0.0, 0.4, "armor", FOOT + 1.9, split - 0.6, 0.85)
        # The meeting edge is a solid jamb, and three bolts go through it.
        p.box((0.26, -0.05, (FOOT + TOP) / 2 - 0.05), (0.5, 0.9, TOP - FOOT - 0.12), "accent", 0.1)
        for k in range(15):
            z = FOOT + 0.7 + 0.84 * k
            if min(abs(z - q) for q in (-5.0, -0.6, 4.0)) > 0.7:
                p.bolt((0.26, 0.4, z), (0, 1, 0), 0.07)
        for z in (-5.0, -0.6, 4.0):
            p.box((0.62, 0.32, z), (1.25, 0.5, 1.0), "dark", 0.1)
            p.box((0.62, 0.52, z), (0.95, 0.24, 0.62), "steel", 0.06)
            p.cyl((0.02, 0.42, z), (1.62, 0.42, z), 0.21, "steel", 16)
            p.cyl((1.4, 0.42, z), (1.55, 0.42, z), 0.27, "dark", 16)
            for s in (1, -1):
                p.bolt((0.95, 0.58, z + s * 0.38), (0, 1, 0), 0.07)
        # Rivets along the outside.
        for k in range(20):
            z = FOOT + 0.9 + 0.62 * k
            x = edge(z) - 0.14
            if z < TOP - 0.3:
                p.bolt((x, 0.02 - bow(x), z), (0.2, 1, 0), 0.05)
        # The back of it: ribs, a spine, and what holds it to the arm.
        for z in (-4.4, -2.2, 0.2, 2.4, 4.2):
            w = edge(z) - 0.5
            pts = [V(0.5 + (w - 0.5) * q, -0.46 - bow(0.5 + (w - 0.5) * q), z) for q in (0, 0.5, 1)]
            for a, b in zip(pts, pts[1:]):
                p.beam(a, b, 0.24, 0.26, "frame", 0.04, up=(0, 1, 0))
        p.beam((1.95, -0.72, -5.2), (2.0, -0.72, 4.9), 0.5, 0.34, "dark", 0.06, up=(0, 1, 0))
        g = V(LEAF.x, 0, 0) + GRIP
        for s in (1, -1):
            p.beam((g.x, -0.6, g.z + s * 0.85), (g.x, g.y, g.z + s * 0.8), 0.26, 0.26, "steel", 0.04, up=(0, 0, 1))
        p.cyl(g - V(0, 0, 0.85), g + V(0, 0, 0.85), 0.16, "dark", 14)
        for z in (-1.7, -0.4):
            p.box((LEAF.x + 0.1, -0.95, z), (1.2, 0.5, 0.42), "steel", 0.07)
        if emblem:
            p.mark((2.75, 5, 2.55), (0, -1, 0), (0, 0, 1), 1.15, 1.15, "fish")
        p.mark((1.6, 5, -3.7), (0, -1, 0), (0, 0, 1), 0.9, 0.55, "number")


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "footings": [(skirt_front, (1.42, 1.15, 9.6), "pelvis"), (skirt_side, (2.05, 0, 9.6), "pelvis"), (skirt_rear, (1.35, -1.05, 9.6), "pelvis"),
                 (thigh, mech.HIP, "pelvis"), (shin, mech.KNEE, "thigh"), (foot, mech.ANKLE, "shin"), (toe, mech.TOE, "foot")],
    "wardens": [(shoulder, mech.SHOULDER, "torso"), (upper_arm, ARM, "shoulder"), (forearm, mech.ELBOW, "upper_arm"), (hand, mech.WRIST, "forearm")],
    "vespers": [(rack, (3.4, -0.3, 14.2), "torso")],
    "curfew": [(engine, SIDE, "torso")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part)
        part.finish()
        parts.append(part)

    one("footings/pelvis", (0, 0, 9.0), None, pelvis)
    one("gatehouse/torso", (0, 0, 9.9), "pelvis", torso)
    one("sallet/head", (0, 0.15, 14.4), "torso", head)
    one("lychgate/great", GUN, "torso", cannon)
    one("lychgate/bore1", GUN, "lychgate/great", barrel)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                if parent in own:
                    above = f"{item}/{parent}_{letter}"
                else:
                    above = "footings/pelvis" if parent == "pelvis" else "torso"
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        parts.append(mirrored(lambda p, e=letter == "L": leaf(p, e), f"lychgate/postern_{letter}", LEAF, "forearm_" + letter, side))
    return parts
