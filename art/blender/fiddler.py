"""Fiddler: a duelist that is all sword arm, like the crab that carries one claw as large as itself.

Everything about it is there for the right arm: a sleeve as thick as its body with engines at the elbow, a cup of
plates round the fist, and a blade as long as the mech is tall. There is no left arm to balance that. An engine
hangs there instead, which drives it round its own sword, and which it can point at people.

The pieces are called by their items in crates/mech-sim/src/parts.rs: `estoc` is the blade with its guard and what the
left engine spits, and the head, torso, arms, legs, engines and shoulders are `lorgnette`, `doublet`, `braggart`,
`fleche`, `coattails` and `quiver`. The right arm is longer than that of other mechs. All other joints are where the
standard mech has them, so any of these fits on any other mech.
"""

import math
import random

from mathutils import Vector

import mech
from ammonite import ALL, both, hull
from kit import Part, V, mirrored, rect_ring
from mech import ngon

# The right arm.
ARM, BEND, FIST = V(4.55, -0.1, 13.0), V(5.05, -0.1, 9.1), V(5.15, 0.05, 5.3)
# What it closes round, next to its wrist, as with every other gun.
GRIP = FIST + V(0, 0.45, -0.7)
# The left one, on the right side as it is built: its hub, and how large the engine is that hangs from it.
HUB, NACELLE = V(4.2, -0.1, 12.6), 1.42
# The engines on its back, and the tails that hang from them.
SIDE, FLAPS = V(1.95, -2.75, 13.0), 6


def scale(p, a, b, wide, deep, mat, edge):
    """A plate of the shoulder, bent over the arm from front to back, with a lip on its lower edge."""
    a, b = Vector(a), Vector(b)
    way = (b - a).normalized()
    up = (-way.z, 0, way.x)
    hull(p, a, b, [(0, wide * 0.72, deep * 0.5, deep * 0.4, deep * 0.3), (0.35, wide * 0.95, deep, deep * 0.45, deep * 0.55), (0.86, wide, deep * 1.05, deep * 0.45, deep * 0.55)], mat, up=up, size=2.3, h=0.1, calm=0.9, extra=0.2)
    hull(p, a, b, [(0.87, wide * 1.04, deep * 1.14, deep * 0.45, deep * 0.6), (1.0, wide * 1.02, deep * 1.02, deep * 0.45, deep * 0.55)], edge, up=up, size=2.6, h=0.06, calm=1.0, extra=0.0)


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    p.armor([rect_ring(1.3, 1.2, 0.8, -0.8, 0.28, 7.5), rect_ring(2.2, 2.1, 1.2, -1.2, 0.45, 8.4), rect_ring(2.4, 2.3, 1.15, -1.2, 0.42, 9.3)], "dark", 1.2, 0.07)
    # A sash with a buckle that glows.
    p.armor([rect_ring(2.75, 2.65, 1.4, -1.4, 0.5, 9.0), rect_ring(2.75, 2.65, 1.4, -1.4, 0.5, 9.45)], "accent", 2.2, 0.06, calm=1.0, extra=0.0)
    p.lathe((0, 1.4, 9.22), (0, 1.62, 9.22), [(0, 0.42, "bone"), (0.12, 0.44, "bone"), (0.14, 0.3, "recess"), (0.18, 0.26, "sensor"), (0.22, 0.08, "sensor")], "bone", 22)
    hull(p, (0, 1.0, 6.9), (0, 1.2, 8.9), [(0, 0.4, 0.2, 0.35, 0.1), (0.5, 1.2, 0.45, 0.5, 0.28), (1, 1.4, 0.3, 0.5, 0.28)], "armor", size=1.6)
    for i in range(3):
        z = 9.45 + i * 0.22
        p.lathe((0, 0, z), (0, 0, z + 0.2), [(0, 0.95), (0.05, 1.15), (0.15, 1.15), (0.2, 0.95)], "frame" if i % 2 else "steel", 26)

    def side(_):
        p.joint((0.8, 0, 8.7), (1.7, 0, 8.7), 0.78)
        p.piston((0.6, 0.85, 9.0), (1.4, 0.8, 7.8), 0.12)
        p.pipe([(0.6, -1.0, 9.2), (1.25, -1.35, 8.8), (1.4, -0.8, 8.0)], 0.11, "recess", ribs=1)
    both(p, side)


def tasset(p, top, bottom, wide, out, mat, edge):
    """A long plate of a skirt, cut like a leaf."""
    top, bottom, out = Vector(top), Vector(bottom), Vector(out)
    hull(p, bottom, top, [(0, 0.25, 0.07, 0.08, 0.04), (0.25, wide * 0.8, 0.17, 0.12, 0.09), (0.75, wide, 0.22, 0.12, 0.1), (1, wide * 0.8, 0.14, 0.12, 0.07)], mat, up=out, size=2.0, h=0.07, calm=1.0, extra=0.0)
    out.normalize()
    p.beam(bottom.lerp(top, 0.1) + out * 0.2, bottom.lerp(top, 0.95) + out * 0.24, 0.16, 0.12, edge, 0.04, up=out)


def skirt_front(p):
    p.box((1.05, 1.2, 9.3), (0.8, 0.35, 0.34), "steel", 0.06)
    tasset(p, (1.1, 1.35, 9.35), (1.55, 1.95, 6.5), 1.35, (0.15, 1, 0.15), "armor", "bone")


def skirt_side(p):
    p.box((2.2, 0, 9.3), (0.4, 1.3, 0.34), "steel", 0.06)
    for y, low, mat in ((0.65, 7.0, "accent"), (-0.6, 6.3, "armor")):
        tasset(p, (2.3, y, 9.4), (3.0, y * 1.35, low), 1.3, (1, 0, 0.2), mat, "bone")


def skirt_rear(p):
    p.box((1.0, -1.25, 9.3), (0.75, 0.35, 0.34), "steel", 0.06)
    tasset(p, (1.05, -1.35, 9.35), (1.5, -2.2, 6.0), 1.25, (0.1, -1, 0.2), "dark", "accent")


def thigh(p):
    hip, knee = Vector(mech.HIP), Vector(mech.KNEE)
    p.joint((1.0, 0, 8.7), (2.45, 0, 8.7), 0.85)
    # Slashed breeches: wide at the top, with something brighter in the slits.
    hull(p, knee, hip, [(0.08, 1.15, 0.72, 0.7, 0.3), (0.3, 1.6, 1.0, 0.95, 0.42), (0.7, 2.15, 1.3, 1.3, 0.58), (0.95, 1.5, 0.9, 0.95, 0.4)], "armor", size=1.6,
         mats={(1, 1): "accent", (1, 7): "accent", (2, 1): "accent", (2, 7): "accent", (0, 0): "dark", (0, 4): "dark"}, vents=((1, 2), (1, 6)))
    p.joint((1.15, 0.15, 5.0), (2.55, 0.15, 5.0), 0.66)
    for x in (1.45, 2.2):
        p.piston((x, -0.95, 7.1), (x + 0.08, -0.7, 5.3), 0.13)


def shin(p):
    knee, ankle = Vector(mech.KNEE), Vector(mech.ANKLE)
    hull(p, ankle, knee, [(0.0, 0.9, 0.55, 0.55, 0.24), (0.3, 1.25, 0.75, 0.95, 0.35), (0.68, 1.65, 0.95, 1.4, 0.45), (0.94, 1.15, 0.7, 0.75, 0.3)], "dark", size=1.5, mats={(1, i): "armor" for i in (2, 3, 5, 6)})
    # The greave, with the top of the boot turned down over it.
    hull(p, (1.98, 0.5, 1.5), (1.88, 0.75, 4.7), [(0, 0.7, 0.35, 0.35, 0.18), (0.4, 1.2, 0.6, 0.45, 0.35), (1, 1.45, 0.62, 0.45, 0.4)], "armor", size=2.0)
    hull(p, (1.9, 0.2, 4.35), (1.86, 0.3, 5.35), [(0, 1.7, 1.15, 0.9, 0.5), (0.55, 2.05, 1.4, 1.1, 0.6), (1, 2.15, 1.5, 1.1, 0.62)], "accent", size=2.2, h=0.07, extra=0.0, calm=1.0, caps=("dark", "recess"))
    # The knee: a boss with a spike on it.
    p.lathe((1.86, 1.3, 5.2), (1.86, 2.5, 5.45), [(0, 0.5, "steel"), (0.1, 0.62, "bone"), (0.4, 0.55, "bone"), (0.45, 0.36, "steel"), (1.2, 0.04)], "bone", 14)
    p.nozzle((1.95, -1.25, 3.1), (0, -0.4, -1), 0.44, 1.0, 9)
    p.box((1.93, -1.05, 3.5), (0.9, 0.75, 0.7), "dark", 0.1)
    # Rowels for spurs.
    p.beam((1.98, -0.4, 1.5), (1.98, -1.5, 1.75), 0.26, 0.2, "steel", 0.05)
    p.lathe((1.88, -1.6, 1.78), (2.08, -1.6, 1.78), [(0, 0.2), (0.04, 0.3), (0.16, 0.3), (0.2, 0.2)], "steel", 14)
    for k in range(8):
        t = math.radians(k * 45)
        o = V(0, math.cos(t), math.sin(t))
        p.beam(V(1.98, -1.6, 1.78) + o * 0.24, V(1.98, -1.6, 1.78) + o * 0.62, 0.13, 0.1, "bone", 0.02, taper=(0.3, 0.3))
    p.mark((6, 0.0, 3.6), (-1, 0, 0), (0, 0, 1), 0.7, 0.5, "number")


def foot(p):
    p.joint((1.45, -0.12, 1.15), (2.51, -0.12, 1.15), 0.52)
    # Long and narrow, up on the ball, with a heel like a chisel.
    hull(p, (1.98, -0.35, 0.5), (1.98, 1.35, 0.42), [(0, 1.0, 0.45, 0.42, 0.2), (0.5, 1.25, 0.5, 0.4, 0.24), (1, 1.2, 0.28, 0.36, 0.16)], "armor", up=(0, 0, 1), size=1.5)
    p.beam((1.98, -0.5, 1.0), (1.98, -1.05, 0.06), 0.75, 0.42, "bone", 0.08, taper=(0.8, 0.6))
    p.box((1.98, 0.6, 0.06), (1.1, 1.5, 0.12), "frame", 0.04)


def toe(p):
    p.joint((1.5, 1.32, 0.42), (2.46, 1.32, 0.42), 0.26)
    hull(p, (1.98, 1.35, 0.36), (1.98, 3.0, 0.2), [(0, 1.2, 0.3, 0.32, 0.16), (0.5, 1.05, 0.26, 0.2, 0.14), (1, 0.3, 0.1, 0.12, 0.06)], "bone", up=(0, 0, 1), size=1.6, mats={(0, i): "accent" for i in ALL})


# Body ------------------------------------------------------------------------------------------
def torso(p):
    p.lathe((0, 0, 9.6), (0, 0, 10.8), [(0, 0.8, "steel"), (0.2, 1.0, "recess"), (0.4, 0.85, "frame"), (0.6, 1.0, "recess"), (0.8, 0.85, "frame"), (1.0, 1.0, "recess"), (1.2, 0.95)], "frame", 26)
    # Narrow, and turned aside behind the sword, as fencers stand.
    with p.at((0, 0, 0), (0, 0, 20)):
        p.armor([rect_ring(1.8, 1.7, 1.05, -1.05, 0.42, 10.5), rect_ring(2.6, 2.5, 1.55, -1.35, 0.6, 11.4), rect_ring(3.2, 2.8, 1.75, -1.45, 0.7, 12.7), rect_ring(2.6, 2.3, 1.3, -1.25, 0.6, 13.6), rect_ring(1.7, 1.6, 0.85, -0.95, 0.42, 14.05)],
                "dark", 1.4, 0.08, calm=0.8, extra=0.3, mats={(1, i): "armor" for i in (2, 6)} | {(2, i): "armor" for i in (2, 6)}, vents=((1, 4), (2, 4)))
        # The front of the coat: a keel with a row of buttons, each of them lit.
        hull(p, (0, 1.05, 10.3), (0, 1.35, 13.7), [(0, 0.7, 0.4, 0.4, 0.18), (0.4, 1.35, 0.72, 0.45, 0.42), (0.75, 1.5, 0.7, 0.45, 0.42), (1, 0.8, 0.2, 0.45, 0.2)], "armor", size=1.8, mats={(1, 0): "bone", (2, 0): "bone", (0, 0): "accent"})
        for k in range(4):
            z = 11.15 + k * 0.62
            y = 1.35 + 0.72 + (0.02 if k in (1, 2) else -0.1)
            for s in (1, -1):
                p.lathe((s * 0.3, y - 0.2, z), (s * 0.34, y + 0.14, z), [(0, 0.15, "steel"), (0.2, 0.16, "steel"), (0.24, 0.11, "sensor"), (0.32, 0.04, "sensor")], "steel", 12)
        for s in (1, -1):
            # Lapels, turned out.
            hull(p, (s * 0.95, 1.5, 11.2), (s * 1.35, 1.35, 13.75), [(0, 0.2, 0.12, 0.2, 0.06), (0.6, 1.15, 0.3, 0.25, 0.14), (1, 0.75, 0.14, 0.2, 0.08)], "accent", up=(s * 0.45, 1, 0.1), size=2.2, extra=0.0, calm=1.0)
            p.pipe([(s * 0.9, -1.2, 13.4), (s * 1.5, -1.6, 12.5), (s * 1.1, -1.3, 11.0)], 0.13, "recess", ribs=1)
    # A ruff round the neck: plates that stand up and out like a dish.
    for k in range(11):
        t = math.radians(-60 + k * 30)
        out = V(math.cos(t), math.sin(t), 0)
        base = V(0, 0.05, 14.0) + out * 0.95
        hull(p, base, base + out * 0.75 + V(0, 0, 0.62), [(0, 0.42, 0.06, 0.08, 0.03), (0.6, 0.72, 0.1, 0.08, 0.04), (1, 0.8, 0.06, 0.06, 0.03)], "bone" if k % 2 else "steel", up=(-out.x * 0.6, -out.y * 0.6, 1), size=1.6, h=0.03, extra=0.0, calm=1.0)
    # A yoke that carries the sword arm, heavier than the other side's, and what drives it.
    p.joint((1.0, -0.1, 13.0), (2.7, -0.1, 13.0), 1.05)
    p.joint((-1.0, -0.1, 12.9), (-2.7, -0.1, 12.9), 0.82)
    p.beam((0.6, -1.25, 13.2), (2.4, -1.15, 13.6), 0.7, 0.8, "frame", 0.12)
    p.piston((0.5, -1.7, 11.3), (2.35, -1.3, 13.3), 0.2)
    p.piston((0.6, 1.15, 11.6), (2.35, 0.95, 12.7), 0.16)
    p.mark((-1.0, 6, 11.9), (0.1, -1, 0), (0, 0, 1), 0.55, 0.4, "number")
    p.mark((0, -6, 12.0), (0, 1, 0), (0, 0, 1), 1.2, 0.3, "name")


def head(p):
    """A narrow face with two eyes on stalks, one longer than the other, which look over whatever it holds up."""
    p.lathe((0, 0.1, 13.95), (0, 0.15, 14.6), [(0, 0.6, "recess"), (0.3, 0.7, "frame"), (0.5, 0.6, "recess"), (0.65, 0.66)], "frame", 20)
    hull(p, (0, 0.15, 14.45), (0, 0.0, 15.75), [(0, 0.85, 0.75, 0.6, 0.26), (0.4, 1.2, 1.15, 0.85, 0.4), (0.8, 1.05, 0.8, 0.85, 0.36), (1, 0.7, 0.4, 0.6, 0.22)], "bone", size=1.2, h=0.06, mats={(1, i): "armor" for i in (2, 3, 4, 5, 6)})
    # A visor like a fencer's mask: bars over one wide lens.
    p.box((0, 1.12, 15.02), (0.86, 0.24, 0.4), "sensor", 0.06)
    for k in range(5):
        x = (k - 2) * 0.21
        p.beam((x, 1.34, 14.62), (x * 0.9, 1.22, 15.42), 0.06, 0.07, "steel", 0.015)
    # A crest that sweeps back.
    hull(p, (0, 0.55, 15.65), (0, -1.75, 16.35), [(0, 0.12, 0.12, 0.2, 0.04), (0.35, 0.2, 0.42, 0.3, 0.06), (1, 0.08, 0.05, 0.1, 0.02)], "accent", up=(0, 0.3, 1), size=2.0, extra=0.0, calm=1.0)
    for s, top in ((1, 17.35), (-1, 16.55)):
        a, b = V(s * 0.62, 0.05, 15.2), V(s * 0.92, 0.0, top)
        p.joint(a - V(0.16, 0, 0), a + V(0.16, 0, 0), 0.24)
        p.beam(a, b, 0.24, 0.3, "dark", 0.06)
        p.beam(a.lerp(b, 0.3) + V(0, 0.2, 0), a.lerp(b, 0.85) + V(0, 0.2, 0), 0.1, 0.1, "steel", 0.02)
        p.box(b + V(0, 0.05, 0.22), (0.46, 0.72, 0.52), "accent", 0.1)
        p.lathe(b + V(0, 0.36, 0.22), b + V(0, 0.62, 0.22), [(0, 0.24, "steel"), (0.18, 0.23, "steel"), (0.19, 0.17, "recess"), (0.21, 0.15, "sensor"), (0.26, 0.05, "sensor")], "steel", 16)


# The sword arm ---------------------------------------------------------------------------------
def pauldron(p):
    p.joint((2.3, -0.1, 13.0), (4.0, -0.1, 13.0), 1.1)
    hull(p, ARM - V(0, 0, 1.0), ARM + V(0, 0, 1.3), [(0, 1.8, 1.2, 1.2, 0.5), (0.5, 2.2, 1.45, 1.45, 0.65), (1, 1.6, 1.0, 1.0, 0.45)], "dark", size=1.6)
    # Three scales from the neck out, each over the next, as wide as the chest is.
    scale(p, (5.35, -0.1, 13.75), (7.0, -0.1, 10.9), 3.7, 0.75, "armor", "bone")
    scale(p, (4.2, -0.1, 15.0), (6.9, -0.1, 12.7), 4.3, 0.95, "accent", "dark")
    scale(p, (2.55, -0.1, 15.6), (5.75, -0.1, 14.75), 4.0, 1.0, "armor", "bone")
    # Bolts that hold them, and a spur on the topmost.
    for y in (1.35, -1.55):
        for x, z in ((4.3, 16.25), (5.55, 15.3)):
            p.bolt((x, y, z), (0.35, 0, 1), 0.17)
    hull(p, (3.6, -0.1, 16.35), (3.2, -0.5, 18.0), [(0, 0.5, 0.75, 0.75, 0.2), (0.5, 0.34, 0.5, 0.5, 0.14), (1, 0.06, 0.1, 0.1, 0.03)], "bone", size=1.7, extra=0.0)
    p.mark((10, 0.5, 13.3), (-0.8, 0, -0.55), (-0.55, 0, 0.8), 1.7, 1.25, "number")
    p.mark((10, -1.3, 13.3), (-0.8, 0, -0.55), (-0.55, 0, 0.8), 1.25, 1.25, "fish")
    # Two thrusters look out under the lowest.
    for y in (0.75, -0.95):
        p.nozzle((6.1, y, 11.2), (0.85, 0, -0.6), 0.42, 0.8, 10)


def upper_arm(p):
    p.cyl(BEND + V(0, 0, 1.2), ARM, 0.75, "frame", 20)
    hull(p, BEND, ARM, [(0.2, 1.7, 1.05, 1.05, 0.42), (0.45, 2.2, 1.35, 1.35, 0.58), (0.8, 1.9, 1.15, 1.15, 0.5)], "dark", size=1.7, mats={(1, i): "armor" for i in (0, 1, 7)})
    p.joint(BEND - V(1.15, 0, 0), BEND + V(1.15, 0, 0), 1.0)
    for y in (1.1, -1.1):
        p.piston(BEND + V(0, y, 0.4), BEND + V(-0.2, y, 2.8), 0.2)
    p.pipe([ARM + V(-0.8, -0.9, -0.6), BEND + V(-1.3, -1.3, 1.9), BEND + V(-0.7, -1.0, 0.3)], 0.16, "recess", ribs=1)


def forearm(p):
    """The claw: a sleeve as thick as the chest, with a turbine in it and two engines at the elbow that swing it."""
    p.cyl(FIST + V(0, 0, -0.1), BEND, 0.7, "frame", 18)
    hull(p, FIST + V(0.1, -0.15, 0), BEND + V(0.1, -0.15, 0), [(0.1, 2.1, 1.25, 1.25, 0.5), (0.3, 2.9, 1.65, 1.8, 0.75), (0.72, 3.3, 1.9, 2.1, 0.85), (1.02, 2.5, 1.45, 1.6, 0.65)], "accent", size=2.3, h=0.11, calm=0.85,
         mats={(1, 0): "bone", (1, 4): "dark"} | {(0, i): "dark" for i in ALL} | {(2, i): "armor" for i in ALL}, vents=((1, 2), (1, 6)))
    # A rib along the outside, like the ridge of a claw, with a knuckle on it.
    hull(p, FIST + V(1.75, -0.1, 0.55), BEND + V(1.7, -0.1, 0.9), [(0, 0.4, 0.12, 0.3, 0.08), (0.35, 0.95, 0.45, 0.4, 0.2), (0.8, 1.1, 0.5, 0.4, 0.24), (1, 0.4, 0.15, 0.3, 0.08)], "bone", up=(1, 0, 0), size=2.1, extra=0.0, calm=1.0)
    for s in (0.62, -0.62):
        at = BEND + V(s, -1.55, 0.35)
        p.cyl(at + V(0, 0.5, -0.4), at + V(0, -0.15, 0.1), 0.55, "dark", 18)
        p.nozzle(at, (0, -1, 0.35), 0.62, 1.35, 11)
    # Coils round the wrist, where it all goes through into the blade.
    for k in range(3):
        z = FIST.z + 0.05 + k * 0.24
        p.lathe((FIST.x, 0, z), (FIST.x, 0, z + 0.2), [(0, 0.95, "steel"), (0.04, 1.12, "steel"), (0.08, 1.12, "sensor" if k == 1 else "steel"), (0.16, 1.1, "steel"), (0.2, 0.95)], "steel", 24)
    p.mark((12, 0.3, 7.9), (-1, 0, 0), (0, 0, 1), 1.6, 0.4, "code")
    p.mark((5.2, -9, 7.4), (0, 1, 0), (0, 0, 1), 1.4, 0.7, "danger")


def hand(p):
    w = Vector(mech.WRIST)
    with p.at(FIST, scale=(1.35, 1.0, 1.1)):
        with p.at(-w):
            mech.hand(p)


def guard(p):
    """What the fist holds: a cup of plates round the root of a blade as long as a mech is tall. The blade is
    steel, open down the middle, and its edges burn once there is something to cut."""
    with p.at(GRIP):
        p.box((0, 0, 0), (0.3, 0.4, 1.5), "recess", 0.05)
        # The cup: seven petals that open forward, over a dish.
        p.lathe((0, 0.35, 0), (0, 1.75, 0), [(0, 0.55, "steel"), (0.1, 1.25, "dark"), (0.55, 1.75, "dark"), (0.62, 1.85, "steel"), (0.78, 1.85, "steel"), (0.8, 1.6, "recess"), (0.45, 1.1, "recess"), (0.45, 0.55, "recess"), (0.6, 0.55, "steel"), (1.4, 0.42)], "dark", 28)
        for i in range(7):
            with p.at(rot=(0, i * 360 / 7 + 13, 0)):
                p.armor([[V(-0.72, 0.4, 1.35), V(0.72, 0.4, 1.35), V(0.72, 0.4, 1.68), V(-0.72, 0.4, 1.68)], [V(-0.98, 1.3, 1.95), V(0.98, 1.3, 1.95), V(0.98, 1.2, 2.3), V(-0.98, 1.2, 2.3)],
                         [V(-0.62, 2.75, 2.2), V(0.62, 2.75, 2.2), V(0.62, 2.7, 2.42), V(-0.62, 2.7, 2.42)], [V(-0.1, 3.6, 1.95), V(0.1, 3.6, 1.95), V(0.1, 3.6, 2.08), V(-0.1, 3.6, 2.08)]],
                        "bone" if i % 2 else "accent", 1.9, 0.06, calm=1.0, extra=0.0)
                p.beam((0, 0.6, 1.2), (0, 2.3, 2.05), 0.2, 0.18, "steel", 0.04)
        # A bow that runs back over the knuckles.
        p.pipe([(0, 1.1, -1.75), (0, 0.2, -2.25), (0, -1.0, -2.0), (0, -1.45, -1.05)], 0.17, "bone", 10)
        p.lathe((0, -1.5, -0.95), (0, -1.9, -0.7), [(0, 0.18, "steel"), (0.1, 0.3, "bone"), (0.35, 0.28, "bone"), (0.47, 0.1)], "bone", 14)
        # The root: rings with cells between them.
        p.lathe((0, 1.0, 0), (0, 4.4, 0), [(0, 0.62, "steel"), (0.3, 0.78, "dark"), (0.9, 0.78, "steel"), (0.95, 0.6, "sensor"), (1.25, 0.6, "sensor"), (1.3, 0.76, "steel"), (1.5, 0.76, "dark"), (2.1, 0.7, "steel"), (2.15, 0.54, "sensor"), (2.4, 0.54, "sensor"), (2.45, 0.66, "steel"), (3.2, 0.5, "steel"), (3.4, 0.3)], "dark", 22)
        # The blade: two spines with a slot between them that meet in a point.
        long = 14.6
        for s in (1, -1):
            hull(p, (0, 3.7, s * 0.42), (0, long - 2.4, s * 0.27), [(0, 0.34, 0.24, 0.24, 0.07), (0.1, 0.3, 0.26, 0.2, 0.07), (0.6, 0.25, 0.2, 0.16, 0.06), (1, 0.19, 0.15, 0.13, 0.05)], "steel", up=(0, 0, s), size=2.4, h=0.03, extra=0.0, calm=1.0, mats={(1, 2): "dark", (1, 6): "dark"})
            p.beam((0, 4.6, s * 0.7), (0, long - 2.5, s * 0.44), 0.09, 0.09, "heat", 0.01)
        hull(p, (0, long - 2.6, 0), (0, long, 0), [(0, 0.2, 0.42, 0.42, 0.05), (0.35, 0.17, 0.34, 0.34, 0.05), (1, 0.03, 0.03, 0.03, 0.01)], "steel", up=(0, 0, 1), size=2.4, h=0.02, extra=0.0, calm=1.0)
        for k in range(6):
            y = 5.2 + k * 1.15
            p.box((0, y, 0), (0.17, 0.2, 0.66), "bone" if k % 2 else "steel", 0.03)
        p.beam((0, 4.3, 0), (0, long - 2.6, 0), 0.07, 0.12, "sensor", 0.01)


# The other arm, which is an engine --------------------------------------------------------------
def hub(p):
    """The ring that it turns in, on a stub of a shoulder."""
    p.joint((2.3, -0.1, 12.9), (3.3, -0.1, 12.9), 0.85)
    p.lathe((2.95, -0.1, 12.75), (3.55, -0.1, 12.75), [(0, 0.9, "steel"), (0.05, 1.25, "steel"), (0.2, 1.32, "accent"), (0.45, 1.32, "steel"), (0.6, 1.0)], "steel", 28)
    hull(p, (3.0, -0.1, 14.35), (3.95, -0.1, 14.0), [(0, 2.0, 0.24, 0.4, 0.14), (0.7, 2.4, 0.4, 0.35, 0.2), (1, 2.2, 0.2, 0.3, 0.12)], "armor", up=(0.3, 0, 1), size=2.0, mats={(1, i): "bone" for i in ALL})
    p.pipe([(2.3, -1.0, 13.6), (3.2, -1.5, 13.9), (3.9, -1.3, 13.2)], 0.17, "recess", ribs=1)


def strut(p):
    """Two short beams on the inner side, that hold the engine by its waist."""
    for y in (0.75, -0.95):
        p.beam((3.25, y, 12.6), (3.3, y, 9.9), 0.42, 0.5, "steel", 0.09)
    p.joint((2.95, -0.1, 9.75), (3.55, -0.1, 9.75), 0.7)
    p.piston((3.2, -0.1, 12.2), (3.25, -0.1, 10.3), 0.18)


# Along its own axis, down from the middle of the arm.
CORE = V(5.05, -0.1, 0)


def nacelle(p):
    """Intake at the top, fire at the bottom, and as large as the chest."""
    x, y, r = CORE.x, CORE.y, NACELLE
    p.joint((3.1, -0.1, 9.75), (4.0, -0.1, 9.75), 0.62)
    p.lathe((x, y, 11.2), (x, y, 6.6), [(0, r * 0.7, "recess"), (0.6, r * 0.8, "frame"), (1.6, r * 0.82, "recess"), (2.6, r * 0.75, "steel"), (3.4, r * 0.8, "burnt"), (4.6, r * 0.72)], "frame", 30)
    p.lathe((x, y, 10.6), (x, y, 12.6), [(0, r * 0.95, "steel"), (0.4, r * 1.1, "bone"), (1.3, r * 1.16, "bone"), (1.8, r * 1.1, "steel"), (1.98, r, "steel"), (1.8, r * 0.92, "steel"), (1.2, r * 0.86, "recess"), (0.7, r * 0.84, "recess"), (0.68, 0.2, "recess"), (0, 0.2)], "steel", 40, closed=True)
    p.lathe((x, y, 11.3), (x, y, 12.15), [(0, 0.42, "steel"), (0.4, 0.4, "accent"), (0.85, 0.05)], "steel", 16)
    for k in range(11):
        with p.at((x, y, 11.75), (0, 0, k * 360 / 11)):
            p.box((r * 0.55, 0, 0), (r * 0.62, 0.34, 0.05), "steel", 0.02, rot=(34, 0, 0))
    ring = lambda k, z: [V(x, y, 0) + q for q in ngon(r * k, z, 14)]
    p.armor([ring(1.0, 8.2), ring(1.14, 8.9), ring(1.16, 9.9), ring(1.04, 10.7)], "armor", 1.6, 0.09, calm=0.85, extra=0.25, mats={(1, i): "accent" for i in range(14)}, vents=((1, 1), (1, 5), (1, 9)))
    # Waist, with what feeds it.
    for k in range(9):
        t = 2 * math.pi * k / 9
        o = V(math.cos(t), math.sin(t), 0)
        a = V(x, y, 0) + o * r * 0.9
        if k % 3:
            p.pipe([a + V(0, 0, 8.3), a + o * 0.12 + V(0, 0, 7.8), a + V(0, 0, 7.2)], 0.09, "steel" if k % 2 else "recess", ribs=k % 2)
        else:
            p.piston(a + V(0, 0, 8.3), a + V(0, 0, 7.1), 0.11)
        p.box(V(x, y, 7.75) + V(math.cos(t + 0.35), math.sin(t + 0.35), 0) * r * 0.8, (0.06, 0.18, 0.75), "heat", 0.01, rot=(0, 0, math.degrees(t + 0.35)))
    p.armor([ring(0.9, 6.7), ring(1.0, 7.3)], "dark", 1.8, 0.06, calm=1.0, extra=0.0)
    # A fin on the outside, as long as the arm would be.
    hull(p, (x + r * 1.15, y, 6.4), (x + r * 1.0, y, 12.9), [(0, 0.5, 0.2, 0.3, 0.1), (0.25, 1.3, 0.55, 0.4, 0.25), (0.7, 1.0, 0.45, 0.4, 0.2), (1, 0.2, 0.05, 0.3, 0.04)], "armor", up=(1, 0, 0), size=2.1, mats={(0, i): "accent" for i in ALL})
    p.mark((10, 0.0, 9.6), (-1, 0, 0), (0, 0, 1), 0.9, 0.65, "number")
    p.mark((5.05, 9, 9.4), (0, -1, 0), (0, 0, 1), 1.2, 0.6, "danger")


def mouth(p):
    """Its nozzle, which is where a hand would be."""
    x, y, r = CORE.x, CORE.y, NACELLE
    p.lathe((x, y, 7.0), (x, y, 5.4), [(0, r * 0.75, "frame"), (0.1, r * 0.92, "steel"), (0.35, r * 0.92, "steel"), (0.4, r * 0.8, "burnt"), (1.0, r * 0.88, "burnt"), (1.6, r * 0.8, "burnt"), (1.55, r * 0.7, "burnt"), (0.9, r * 0.6, "burnt"), (0.7, r * 0.45, "heat"), (0.69, 0.02)], "burnt", 32)
    for k in range(10):
        t = 2 * math.pi * (k + 0.5) / 10
        o = V(math.cos(t), math.sin(t), 0)
        c = V(x, y, 0) + o * r * 0.92
        hull(p, c - o * 0.12 + V(0, 0, 5.05), c + V(0, 0, 6.6), [(0, 0.5, 0.06, 0.06, 0.03), (0.5, 0.72, 0.1, 0.08, 0.04), (1, 0.78, 0.1, 0.08, 0.04)], "steel" if k % 2 else "burnt", up=o, size=1.8, h=0.03, extra=0.0, calm=1.0)


def spout(p):
    """What makes a gun of it: six lances round the nozzle, and a ring that ties what they throw together."""
    x, y, r = CORE.x, CORE.y, NACELLE
    for k in range(6):
        t = 2 * math.pi * k / 6
        o = V(math.cos(t), math.sin(t), 0)
        c = V(x, y, 0) + o * r * 1.2
        p.beam(c + V(0, 0, 7.6), c + V(0, 0, 5.6), 0.36, 0.34, "dark", 0.07, up=o)
        p.lathe(c + V(0, 0, 5.7), c + V(0, 0, 4.5), [(0, 0.14, "steel"), (0.1, 0.2, "steel"), (0.4, 0.18, "sensor"), (0.7, 0.16, "steel"), (1.0, 0.18, "steel"), (1.2, 0.08)], "steel", 12)
    p.lathe((x, y, 5.95), (x, y, 5.6), [(0, r * 1.02, "steel"), (0.03, r * 1.18, "bone"), (0.32, r * 1.18, "bone"), (0.35, r * 1.02, "steel"), (0.18, r * 0.98)], "bone", 32, closed=True)


# Engines ---------------------------------------------------------------------------------------
def engine(p):
    """Two slim ones on its back, close together, each with a tail of plates behind it like the skirt of a coat."""
    x, y, z = SIDE
    p.beam(SIDE + V(-1.2, 1.2, -0.2), SIDE + V(-0.2, 0.2, 0), 0.8, 0.8, "frame", 0.12)
    p.lathe((x, y, z + 2.3), (x, y, z - 3.3), [(0, 0.72, "steel"), (0.1, 0.88, "bone"), (0.6, 0.94, "bone"), (0.65, 0.8, "recess"), (0.9, 0.82, "recess"), (0.95, 0.98, "steel"), (1.1, 1.0, "steel"), (1.15, 0.9, "dark"), (3.8, 0.88, "dark"), (3.85, 0.78, "recess"),
            (4.2, 0.74, "steel"), (4.6, 0.86, "steel"), (4.7, 0.72, "burnt"), (5.4, 0.8, "burnt"), (5.6, 0.76, "burnt"), (5.0, 0.6, "burnt"), (4.7, 0.36, "heat"), (4.68, 0.02)], "dark", 28)
    ring = lambda k, h: [V(x, y, 0) + q for q in ngon(k, z + h, 10)]
    p.armor([ring(0.86, -1.4), ring(1.02, -0.8), ring(1.02, 0.4), ring(0.9, 1.0)], "armor", 1.5, 0.07, calm=0.9, extra=0.2, mats={(1, i): "accent" for i in range(10)}, vents=((1, 3), (1, 7)))
    # The tails: two long leaves each, one over the other.
    for dx, long, mat, edge in ((0.75, 7.4, "armor", "bone"), (-0.35, 6.3, "accent", "bone")):
        a = V(x + dx, y - 0.95, z - 0.9)
        b = V(x + dx * 1.7, y - 2.3, z - long)
        p.joint(a + V(-0.4, 0.05, 0), a + V(0.4, 0.05, 0), 0.24)
        tasset(p, a, b, 1.35, (0.1, -1, 0.15), mat, edge)
    p.mark((x, y - 6, z + 0.1), (0, 1, 0), (0, 0, 1), 0.7, 0.5, "number")


def fan(p):
    x, y, z = SIDE
    p.lathe((x, y, z + 2.0), (x, y, z + 2.6), [(0, 0.22), (0.3, 0.24, "steel"), (0.6, 0.05)], "steel", 14)
    for i in range(8):
        with p.at((x, y, z + 2.15), (0, 0, i * 45)):
            p.box((0.42, 0, 0), (0.58, 0.22, 0.04), "steel", 0.015, rot=(32, 0, 0))


def flap_pivot(i):
    t = 2 * math.pi * (i + 0.5) / FLAPS
    return SIDE + V(0.74 * math.cos(t), 0.74 * math.sin(t), -3.2)


def flap(p, i):
    t = 2 * math.pi * (i + 0.5) / FLAPS
    out, at = V(math.cos(t), math.sin(t), 0), flap_pivot(i)
    hull(p, at + out * 0.05 + V(0, 0, -1.2), at + V(0, 0, 0.12), [(0, 0.34, 0.04, 0.05, 0.02), (0.45, 0.68, 0.08, 0.08, 0.03), (1, 0.74, 0.1, 0.1, 0.03)], "burnt", up=out, size=1.6, h=0.03, calm=1.0, extra=0.0)
    p.beam(at + out * 0.12 + V(0, 0, 0.05), at + out * 0.1 + V(0, 0, -0.95), 0.11, 0.1, "steel", 0.03, up=out)


# The quiver ------------------------------------------------------------------------------------
QUIVER = V(0.62, -1.75, 13.9)


def rack(p):
    """Three javelins on its back, that stand up behind the head and lean out like a fan."""
    p.beam((0.3, -1.3, 12.6), (0.55, -1.75, 13.9), 0.6, 0.7, "frame", 0.1)
    for k, lean in enumerate((5, 19, 33)):
        with p.at(QUIVER + V(k * 0.32, -0.12 * k, -k * 0.12), (-9, lean, 0)):
            p.lathe((0, 0, -1.7), (0, 0, 1.5), [(0, 0.2, "steel"), (0.1, 0.34, "dark"), (0.5, 0.36, "dark"), (0.55, 0.32, "armor"), (2.5, 0.32, "armor"), (2.55, 0.4, "bone"), (3.0, 0.4, "bone"), (3.2, 0.3, "steel"), (3.1, 0.24, "recess"), (2.4, 0.22)], "armor", 16)
            # The javelin: a shaft with fins, and a head like a leaf.
            p.lathe((0, 0, 0.9), (0, 0, 3.6), [(0, 0.17, "steel"), (0.9, 0.18, "steel"), (0.95, 0.23, "accent"), (1.3, 0.23, "accent"), (1.35, 0.17, "steel"), (1.9, 0.24, "bone"), (2.2, 0.2, "bone"), (2.7, 0.02)], "steel", 12)
            for a in range(3):
                with p.at(rot=(0, 0, a * 120)):
                    p.beam((0.16, 0, 1.7), (0.42, 0, 1.25), 0.05, 0.3, "accent", 0.01)
    p.box((0.75, -2.15, 13.0), (0.9, 0.35, 0.5), "dark", 0.08)
    p.box((0.75, -2.35, 13.05), (0.5, 0.08, 0.14), "sensor", 0.02)


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "fleche": [(skirt_front, (1.0, 1.2, 9.4), "pelvis"), (skirt_side, (2.2, 0, 9.4), "pelvis"), (skirt_rear, (1.0, -1.25, 9.4), "pelvis"),
               (thigh, mech.HIP, "pelvis"), (shin, mech.KNEE, "thigh"), (foot, mech.ANKLE, "shin"), (toe, mech.TOE, "foot")],
    "coattails": [(engine, SIDE, "torso"), (fan, SIDE, "engine")],
    "quiver": [(rack, QUIVER, "torso")],
}
# Its arms are nothing like each other.
RIGHT = [("shoulder", pauldron, mech.SHOULDER, "torso"), ("upper_arm", upper_arm, ARM, "shoulder"), ("forearm", forearm, BEND, "upper_arm"), ("hand", hand, FIST, "forearm")]
LEFT = [("shoulder", hub, mech.SHOULDER, "torso"), ("upper_arm", strut, (4.05, -0.1, 13.0), "shoulder"), ("forearm", nacelle, mech.ELBOW, "upper_arm"), ("hand", mouth, mech.WRIST, "forearm")]


def build_parts():
    parts = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part)
        part.finish()
        parts.append(part)

    one("fleche/pelvis", (0, 0, 9.0), None, pelvis)
    one("doublet/torso", (0, 0, 9.9), "pelvis", torso)
    one("lorgnette/head", (0, 0.15, 14.65), "torso", head)
    for side, letter, arm in ((1, "R", RIGHT), (-1, "L", LEFT)):
        for name, build, pivot, parent in arm:
            above = parent if parent == "torso" else f"braggart/{parent}_{letter}"
            parts.append(mirrored(build, f"braggart/{name}_{letter}", pivot, above, side))
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                if parent in own:
                    above = f"{item}/{parent}_{letter}"
                else:
                    above = "fleche/pelvis" if parent == "pelvis" else "torso"
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        for i in range(FLAPS):
            parts.append(mirrored(lambda p, i=i: flap(p, i), f"coattails/petal{i}_{letter}", flap_pivot(i), f"coattails/engine_{letter}", side))
    parts.append(mirrored(guard, "estoc/guard_R", GRIP, "hand_R", 1))
    parts.append(mirrored(spout, "estoc/spout_L", mech.WRIST, "hand_L", -1))
    return parts
