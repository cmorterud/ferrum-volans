"""Marshal: slim, upright and deep green with brass along every edge, for whoever believes in order above all. It carries a
lance that is longer than itself. On its back are two standards of stiff leaves, folded down to its heels, and when it has
something to order they swing out and up over its shoulders with their lamps lit.

Its legs are under a long coat that is cut away in front, and there are fringes on its shoulders. Its helm is shut but for one
slot across and one down.

The pieces are called by their items in crates/mech-sim/src/parts.rs: `precedence` is the lance (its piece is called `pike`, as the default mech has a piece called `lance`), `ensigns` the standards,
and the head, torso, arms, legs and engines are `armet`, `tabard`, `epaulets`, `parade` and `cortege`. How the lance is held,
and how the standards (`mast`) go up, is in crates/mech-art/src/lance.rs.
"""

import math
import random

from mathutils import Vector

from ammonite import both
from kit import Part, V, basis, mirrored
from marlin import drum, jet, rivets, slots
from plates import blade, hand as plated_hand, shell, tasset

# The ground is this far under where the standard mech has it.
DEEP = -1.3
HIP, KNEE, ANKLE, TOE = V(1.1, 0, 8.8), V(1.3, 0.2, 4.25), V(1.45, -0.12, DEEP + 1.15), V(1.45, 1.3, DEEP + 0.42)
SHOULDER, ARM, ELBOW, WRIST = V(1.8, -0.1, 13.1), V(3.2, -0.1, 13.05), V(3.5, -0.15, 9.85), V(3.62, 0.05, 6.85)
FIST = WRIST + V(0, 0.02, -1.02)
# Where the engines hang, and the way they blow.
SIDE = V(0.72, -1.55, 11.9)
NOZZLE = V(0.06, -0.4, -1).normalized()
# Where a standard is hinged, the way its mast lies while it is folded, and how long that is.
MAST = V(1.62, -2.35, 13.7)
FOLDED = V(0.09, -0.04, -1).normalized()
LONG = 11.4
RIM = "accent"


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    shell(p, (0, 0, 7.8), (0, 0, 9.7), [(0, 0.5, 0.4, 0.46, 0.1), (0.4, 1.3, 0.66, 0.7, 0.16), (0.75, 1.85, 0.78, 0.8, 0.14), (1, 1.55, 0.68, 0.68, 0.1)], "dark")
    # A belt, and the buckle of it.
    shell(p, (0, 0, 9.35), (0, 0, 9.85), [(0, 1.9, 0.86, 0.86, 0.2), (0.5, 2.0, 0.92, 0.92, 0.2), (1, 1.9, 0.86, 0.86, 0.2)], "armor", rim=RIM, tech=0, lip=0.05)
    p.box((0, 0.95, 9.6), (0.62, 0.14, 0.52), "accent", 0.05)
    p.box((0, 1.03, 9.6), (0.3, 0.06, 0.22), "recess", 0.02)

    def side(_):
        drum(p, (0.5, 0, 8.8), (1.15, 0, 8.8), 0.58)
        p.pipe([(0.45, -0.62, 9.35), (0.9, -0.82, 9.0), (1.0, -0.55, 8.3)], 0.075, "recess", ribs=1)
        p.piston((0.46, 0.6, 9.2), (0.96, 0.55, 8.1), 0.08)
    both(p, side)


def tail(p, at, tip, w0, w1, up, cut):
    """One plate of the coat, with brass along its edge."""
    at, tip, up = Vector(at), Vector(tip), Vector(up).normalized()
    along = (tip - at).normalized().cross(up).normalized()
    p.cyl(at - along * w0 * 0.42, at + along * w0 * 0.42, 0.12, "frame", 12)
    tasset(p, at, tip, w0, w1, "armor", up, rim=RIM, thick=0.11, cuts=cut, point=0.08, bend=0.12)
    d = tip - at
    q = lambda t, s, o=0.13: at + d * t + along * s * w1 + up * o
    p.beam(q(0.16, 0), q(0.72, 0), 0.1, 0.06, "dark", 0.02, up=up)
    rivets(p, q(0.07, 0.24, 0.15), q(0.07, -0.24, 0.15), 3, up, 0.05)


def skirt_front(p):
    tail(p, (1.2, 0.66, 9.6), (1.85, 1.0, 6.3), 0.8, 1.0, (0.62, 1, 0.1), (0.5,))
    p.mark((1.7, 6, 8.2), (0, -1, 0), (0, 0, 1), 0.4, 0.24, "small")


def skirt_side(p):
    tail(p, (1.55, -0.1, 9.65), (2.45, -0.25, 4.0), 1.1, 1.5, (1, 0.02, 0.15), (0.35, 0.68))


def skirt_rear(p):
    tail(p, (0.72, -0.82, 9.65), (1.15, -1.75, 2.0), 1.2, 1.7, (0.32, -1, 0.12), (0.28, 0.6))
    p.piston((0.8, -0.6, 9.3), (0.98, -1.0, 7.8), 0.065)


def thigh(p):
    n = lambda t: HIP.lerp(KNEE, t)
    p.joint((0.6, 0, 8.8), (1.7, 0, 8.8), 0.6)
    p.cyl(HIP, KNEE, 0.34, "frame", 14)
    shell(p, n(0.05), n(0.88), [(0, 1.05, 0.66, 0.6, 0.05), (0.3, 1.32, 0.78, 0.68, 0.12), (0.75, 1.08, 0.64, 0.52, 0.1), (1, 0.88, 0.5, 0.42, 0.05)], "dark", cuts=(0.4,))
    shell(p, n(0.1) + V(0.02, 0.66, 0), n(0.86) + V(0.0, 0.58, 0), [(0, 0.6, 0.1, 0.2, 0.06), (0.4, 0.92, 0.16, 0.24, 0.16), (0.85, 0.72, 0.11, 0.22, 0.1), (1, 0.34, 0.06, 0.2, 0.04)], "armor", rim=RIM, tech=0, lip=0.05)
    slots(p, n(0.3) + V(0, -0.78, 0), n(0.6) + V(0, -0.68, 0), 5, 0.52, (0, -0.5, 1), (1, 0, 0), "burnt", 0.12)
    p.joint(KNEE - V(0.54, 0, 0), KNEE + V(0.54, 0, 0), 0.46)
    for s in (0.24, -0.24):
        p.piston(KNEE + V(s, -0.54, 1.6), KNEE + V(s, -0.46, 0.2), 0.09)


def shin(p):
    """A tall boot: one long smooth greave with a brass top."""
    a, b = ANKLE.lerp(KNEE, 0.04), ANKLE.lerp(KNEE, 0.94)
    n = lambda t: a.lerp(b, t)
    shell(p, a, b, [(0, 0.96, 0.48, 0.58, 0.12, 0.05), (0.2, 0.84, 0.42, 0.5, 0.14, 0.05), (0.62, 1.2, 0.62, 0.92, 0.22, 0.1), (0.85, 1.2, 0.64, 0.78, 0.22, 0.08), (1, 1.0, 0.52, 0.52, 0.14, 0)], "dark", cuts=(0.24, 0.56))
    shell(p, n(0.05) + V(0, 0.54, 0), n(0.97) + V(0, 0.56, 0), [(0, 0.66, 0.1, 0.3, 0.06, 0, 0.08), (0.3, 0.72, 0.16, 0.34, 0.16, 0, 0.1), (0.75, 1.02, 0.22, 0.4, 0.24, 0, 0.12), (1, 0.84, 0.16, 0.3, 0.14, 0, 0.1)], "armor", up=(0, 1, 0), rim=RIM, tech=0, lip=0.06, cuts=(0.32,))
    for s in (1, -1):
        shell(p, n(0.3) + V(s * 0.5, -0.3, 0), n(0.9) + V(s * 0.58, -0.34, 0), [(0, 0.4, 0.07, 0.16, 0.03), (0.6, 0.8, 0.11, 0.18, 0.06), (1, 0.6, 0.07, 0.16, 0.03)], "armor", up=(s, -0.15, 0), tech=0)
        jet(p, n(0.42) + V(s * 0.24, -0.86, 0), (0, -0.45, -1), 0.2, 0.54)
    slots(p, n(0.5) + V(0, -0.93, 0), n(0.8) + V(0, -0.88, 0), 5, 0.56, (0, -0.4, 1), (1, 0, 0))
    # The knee: a plain shield of brass.
    q = KNEE + V(0, 0.55, 0)
    shell(p, q + V(0, 0.0, -0.7), q + V(0, 0.0, 0.95), [(0, 0.14, 0.08, 0.2, 0.04), (0.45, 0.8, 0.26, 0.28, 0.16), (0.8, 0.86, 0.26, 0.28, 0.16), (1, 0.7, 0.14, 0.2, 0.08)], "accent", tech=0, lip=0.04)
    for s in (1, -1):
        p.cyl(KNEE + V(s * 0.52, 0, 0), KNEE + V(s * 0.7, 0, 0), 0.34, "armor", 20)
        p.cyl(KNEE + V(s * 0.66, 0, 0), KNEE + V(s * 0.76, 0, 0), 0.18, "accent", 16)
    p.mark((6, -0.36, 2.4), (-1, 0, 0), (0, 0, 1), 0.46, 0.33, "number")


def foot(p):
    x, g = ANKLE.x, DEEP
    p.joint((x - 0.42, -0.12, g + 1.15), (x + 0.42, -0.12, g + 1.15), 0.4)
    shell(p, (x, -1.1, g + 0.44), (x, 1.4, g + 0.36), [(0, 0.6, 0.26, 0.42, 0, 0, 0.14), (0.5, 0.82, 0.36, 0.3, 0.05, 0, 0.18), (1, 0.94, 0.28, 0.32, 0.05, 0, 0.16)], "dark", up=(0, 0, 1))
    shell(p, (x, 0.12, g + 1.24), (x, 1.5, g + 0.62), [(0, 0.76, 0.2, 0.42, 0.1, 0, 0.14), (0.6, 1.0, 0.2, 0.38, 0.14, 0, 0.18), (1, 0.98, 0.14, 0.28, 0.1, 0, 0.16)], "armor", up=(0, 0.35, 1), rim=RIM, tech=0, lip=0.05)
    shell(p, (x, -0.95, g + 0.05), (x, -0.62, g + 1.6), [(0, 0.5, 0.28, 0.32, 0, 0.05, 0.1), (0.5, 0.56, 0.24, 0.3, 0, 0.1, 0.12), (1, 0.36, 0.12, 0.18, 0, 0.05, 0.08)], "armor", tech=0)


def toe(p):
    """A narrow cap, drawn to a point."""
    x, g = TOE.x, DEEP
    drum(p, (x - 0.42, 1.3, g + 0.42), (x + 0.42, 1.3, g + 0.42), 0.23)
    shell(p, (x, 1.32, g + 0.36), (x, 3.0, g + 0.16), [(0, 0.94, 0.36, 0.32, 0.06, 0, 0.14), (0.45, 0.94, 0.32, 0.26, 0.1, 0, 0.16), (0.85, 0.6, 0.2, 0.14, 0.08, 0, 0.12), (1, 0.24, 0.1, 0.1, 0.03, 0, 0.06)], "armor", up=(0, 0, 1), rim=RIM, tech=0, lip=0.05)


# Body ------------------------------------------------------------------------------------------
def torso(p):
    """A buttoned coat of plates: two breasts, a strip of brass down the middle, and a collar that stands."""
    for k in range(6):
        z, r = 9.9 + 0.2 * k, 0.74 - 0.1 * math.sin(math.pi * (k + 0.5) / 6)
        with p.at(scale=(1.12, 0.9, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.17), [(0, r * 0.84, "recess"), (0.03, r), (0.14, r), (0.17, r * 0.84, "recess")], "steel" if k % 3 == 1 else "frame", 24)
    shell(p, (0, 0, 10.7), (0, -0.08, 14.05), [(0, 1.3, 0.66, 0.66), (0.35, 2.2, 0.92, 0.95), (0.8, 2.9, 0.98, 1.1), (1, 1.8, 0.56, 0.76)], "dark")
    for s in (1, -1):
        shell(p, (s * 0.5, 0.46, 10.75), (s * 0.7, 0.42, 13.95), [(0, 0.72, 0.4, 0.3), (0.4, 1.24, 0.72, 0.4, 0.06), (0.75, 1.5, 0.8, 0.4, 0.1), (1, 1.0, 0.34, 0.36)], "armor", up=(s * 0.42, 1, 0), rim=RIM, lip=0.06, cuts=(0.45,))
        # Along the ribs, and behind the arm.
        shell(p, (s * 1.02, -0.2, 10.95), (s * 1.42, -0.25, 12.9), [(0, 0.7, 0.2, 0.3, 0.04), (0.6, 1.2, 0.26, 0.3, 0.08), (1, 1.0, 0.16, 0.3, 0.05)], "armor", up=(s, -0.1, 0.0), tech=0)
        # The collar.
        shell(p, (s * 0.62, -0.05, 13.75), (s * 0.94, -0.1, 15.3), [(0, 0.95, 0.6, 0.75, 0.05), (0.6, 0.6, 0.6, 0.8, 0.04), (1, 0.16, 0.6, 0.85)], "armor", up=(0, 1, 0), rim=RIM, tech=0, lip=0.05)
    shell(p, (0, 0.98, 10.9), (0, 0.78, 13.6), [(0, 0.24, 0.26, 0.3, 0.05), (0.6, 0.42, 0.46, 0.3, 0.1), (1, 0.34, 0.18, 0.3)], "accent", tech=0)
    for k in range(5):
        z = 11.25 + 0.46 * k
        p.cyl((0, 1.3, z), (0, 1.5 + 0.05 * math.sin(k), z), 0.11, "steel", 14)
    # The cell sits low in the back, under what holds the engines and the masts.
    shell(p, (0, -1.15, 10.9), (0, -1.2, 13.9), [(0, 1.0, 0.5, 0.45), (0.5, 2.1, 0.55, 0.55), (1, 1.6, 0.45, 0.4)], "armor", rim=RIM, tech=0, lip=0.06)

    def side(_):
        drum(p, (1.0, -0.1, 13.1), (2.0, -0.1, 13.1), 0.58)
        p.piston((0.46, 0.55, 10.0), (0.82, 0.62, 11.2), 0.085)
        p.pipe([(0.6, -0.32, 9.8), (0.82, -0.5, 10.4), (0.78, -0.7, 11.2)], 0.09, "recess", ribs=1)
        p.beam((0.6, -1.4, 13.3), (1.25, -1.75, 13.55), 0.5, 0.42, "frame", 0.07)
        slots(p, (0.52, -1.74, 12.9), (0.46, -1.72, 12.1), 4, 0.5, (0, -1, 0.3), (1, 0, 0))
    both(p, side)
    p.cyl((0, 0, 14.0), (0, 0.1, 14.85), 0.32, "frame", 16)
    for k in range(4):
        p.cyl((0, 0.02 + 0.03 * k, 14.3 + 0.14 * k), (0, 0.03 + 0.03 * k, 14.38 + 0.14 * k), 0.39, "steel" if k % 2 else "recess", 18)
    p.mark((0.75, 6, 12.7), (0, -1, 0), (0, 0, 1), 0.66, 0.66, "fish")


def head(p):
    """A shut helm. There is a slot across it and one down, and a low comb runs from the brow to the neck."""
    k = dict(tech=0, lip=0.04)
    with p.at((0, 0.14, 14.75), rot=(-3, 0, 0)):
        p.lathe((0, 0, -0.3), (0, 0, 0.14), [(0, 0.3, "recess"), (0.14, 0.36, "frame"), (0.3, 0.3, "recess"), (0.44, 0.34)], "frame", 18)
        with p.at(scale=(1.02, 1.02, 1.02)):
            shell(p, (0, 0, 0), (0, -0.1, 1.8), [(0, 0.55, 0.42, 0.4, 0.08), (0.35, 0.9, 0.55, 0.6, 0.12), (0.7, 0.98, 0.52, 0.7, 0.08), (1, 0.5, 0.15, 0.4)], "dark", **k)
            for s in (1, -1):
                shell(p, (s * 0.3, 0.2, -0.12), (s * 0.45, 0.0, 1.0), [(0, 0.25, 0.3, 0.2), (0.6, 0.44, 0.35, 0.3), (1, 0.42, 0.3, 0.3)], "armor", up=(s * 0.7, 1, 0), rim=RIM, **k)
                p.cyl((s * 0.48, -0.12, 0.95), (s * 0.62, -0.12, 0.95), 0.2, "accent", 18)
                p.cyl((s * 0.6, -0.12, 0.95), (s * 0.66, -0.12, 0.95), 0.1, "recess", 14)
                # The slots are cut deep, and the light is well behind the edge.
                p.box((s * 0.185, 0.6, 1.0), (0.26, 0.1, 0.075), "sensor", 0.015, rot=(0, 0, -s * 16))
                for j in range(3):
                    p.cyl((s * (0.24 + 0.09 * j), 0.62 - 0.05 * j, 0.42), (s * (0.25 + 0.09 * j), 0.69 - 0.05 * j, 0.42), 0.028, "recess", 8)
            p.box((0, 0.62, 0.64), (0.06, 0.1, 0.62), "sensor", 0.015)
            shell(p, (0, 0.02, 1.12), (0, -0.25, 1.95), [(0, 1.12, 0.78, 0.72, 0.2), (0.25, 1.06, 0.64, 0.72, 0.14), (0.8, 0.9, 0.4, 0.7, 0.05), (1, 0.7, 0.25, 0.55)], "armor", rim=RIM, **k)
            shell(p, (0, -0.52, 0.15), (0, -0.62, 1.2), [(0, 0.8, 0.1, 0.2, 0.05), (0.6, 0.95, 0.14, 0.2, 0.08), (1, 0.9, 0.1, 0.2, 0.05)], "armor", up=(0, -1, 0.1), rim=RIM, **k)
            blade(p, [(0, 0.62, 1.72), (0, 0.1, 2.06), (0, -0.75, 2.0), (0, -1.25, 1.35)], [(0, 0.1, 0.12), (0.4, 0.34, 0.2), (0.75, 0.3, 0.18), (1, 0.08, 0.1)], "accent", up=(1, 0, 0))


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    """A flat plate, and a fringe of short stiff ones from its edge."""
    p.joint((1.7, -0.1, 13.05), (3.6, -0.1, 13.05), 0.58)
    shell(p, (1.55, -0.1, 14.05), (3.85, -0.1, 13.75), [(0, 1.5, 0.2, 0.32, 0.05), (0.5, 2.15, 0.3, 0.34, 0.08), (0.85, 2.1, 0.24, 0.32, 0.08), (1, 1.7, 0.14, 0.26, 0.05)], "armor", up=(0.14, 0, 1), rim=RIM, tech=0, lip=0.07)
    shell(p, (2.0, -0.1, 14.36), (3.3, -0.1, 14.2), [(0, 0.5, 0.08, 0.16, 0.03), (0.5, 0.86, 0.12, 0.16, 0.05), (1, 0.5, 0.06, 0.16, 0.03)], "accent", up=(0.14, 0, 1), tech=0, lip=0.04)
    for i in range(6):
        y = (i - 2.5) * 0.36
        x = 3.72 - abs(y) * 0.16
        tasset(p, (x, y - 0.1, 13.72), (x + 0.34, y * 1.06 - 0.1, 12.0 + 0.12 * abs(i - 2.5)), 0.33, 0.35, "armor" if i % 2 else "dark", (1, y * 0.12, 0.2), rim=RIM, thick=0.09)
    p.cyl((3.72, -1.05, 13.72), (3.72, 0.85, 13.72), 0.12, "accent", 14)
    p.pipe([(1.8, -0.62, 13.4), (2.5, -0.9, 13.5), (3.1, -0.62, 13.2)], 0.09, "recess", ribs=1)
    jet(p, (3.25, -0.72, 13.2), (0.1, -1, -0.3), 0.2, 0.5)


def upper_arm(p):
    p.cyl(ARM, ELBOW, 0.36, "frame", 14)
    n = lambda t: ARM.lerp(ELBOW, t)
    shell(p, n(0.06), n(0.84), [(0, 0.92, 0.54, 0.54), (0.4, 1.06, 0.62, 0.6), (1, 0.88, 0.52, 0.52)], "dark", up=(1, 0.4, 0), cuts=(0.5,))
    shell(p, n(0.4) + V(0.5, 0.05, 0), n(0.88) + V(0.48, 0.05, 0), [(0, 0.5, 0.12, 0.2, 0.05), (0.6, 0.78, 0.14, 0.2, 0.08), (1, 0.6, 0.08, 0.2, 0.04)], "armor", up=(1, 0.1, 0), rim=RIM, tech=0, lip=0.05)
    p.joint(ELBOW - V(0, 0.6, 0), ELBOW + V(0, 0.6, 0), 0.48)
    p.piston(ELBOW + V(-0.45, 0.1, 0.2), ELBOW + V(-0.55, 0.1, 1.7), 0.1)


def forearm(p):
    """The cuff of a glove, wide at the elbow."""
    n = lambda t: ELBOW.lerp(WRIST, t)
    p.cyl(n(0), n(1), 0.32, "frame", 14)
    shell(p, n(0.0), n(0.98), [(0, 0.86, 0.5, 0.5), (0.2, 1.1, 0.62, 0.6), (0.6, 0.86, 0.5, 0.48), (1, 0.68, 0.4, 0.4)], "dark", up=(1, 0.15, 0), cuts=(0.5,))
    shell(p, n(-0.1) + V(0.36, 0, 0), n(0.9) + V(0.24, 0, 0), [(0, 1.16, 0.3, 0.3, 0.14, 0, 0.1), (0.25, 1.24, 0.34, 0.34, 0.18, 0, 0.12), (0.7, 0.92, 0.26, 0.3, 0.12, 0, 0.1), (1, 0.72, 0.18, 0.26, 0.08, 0, 0.08)], "armor", up=(1, 0.1, 0), rim=RIM, tech=0, lip=0.06, cuts=(0.4,))
    p.beam(n(0.18) + V(0.72, 0.05, 0), n(0.72) + V(0.52, 0.05, 0), 0.12, 0.08, "accent", 0.02, up=(1, 0, 0))
    p.lathe(n(0.9), n(1.04), [(0, 0.42, "dark"), (0.06, 0.5, "accent"), (0.26, 0.5, "accent"), (0.36, 0.4, "recess")], "accent", 22)
    for s in (1, -1):
        drum(p, ELBOW + V(0, s * 0.56, 0), ELBOW + V(0, s * 0.76, 0), 0.36)


def hand(p):
    plated_hand(p, WRIST + V(0, 0, -0.16), (0.0, 0.05, -1), (-1, 0.0, 0), 0.98, 82, back="accent", thumb=-1)


# On its back -----------------------------------------------------------------------------------
def rack(p):
    """What the standards turn on, and the drums that wind them up."""
    p.beam((1.0, -1.7, 13.6), MAST + V(0, 0.35, 0), 0.62, 0.5, "frame", 0.08)
    drum(p, MAST + V(0, 0.52, 0), MAST + V(0, 0.1, 0), 0.6)
    p.cyl(MAST + V(0, 0.12, 0), MAST + V(0, -0.45, 0), 0.24, "steel", 16)
    shell(p, MAST + V(-0.1, 0.42, -0.75), MAST + V(-0.05, 0.42, 0.8), [(0, 0.5, 0.2, 0.2, 0.04), (0.5, 1.15, 0.26, 0.26, 0.06), (1, 0.6, 0.18, 0.2, 0.04)], "armor", up=(0, 1, 0), rim=RIM, tech=0, lip=0.05)
    # Where the shells go up from.
    for i in range(3):
        a = V(1.12 + 0.36 * i, -1.35, 14.0)
        p.lathe(a, a + V(0.02, -0.12, 0.62), [(0, 0.15, "dark"), (0.5, 0.15, "dark"), (0.52, 0.17, "accent"), (0.62, 0.17, "accent"), (0.62, 0.12, "recess"), (0.3, 0.11, "recess"), (0.28, 0.01, "recess")], "dark", 14)


def mast(p):
    """A standard, folded: the mast lies down along the back, and its banner of three stiff leaves is on the outside."""
    d = FOLDED
    out = V(1, 0, 0) - d * d.x
    out.normalize()
    back = d.cross(out).normalized()
    if back.y > 0:
        back = -back
    at = lambda t, s=0.0, o=0.0: MAST + V(0, -0.28, 0) + d * t + out * s + back * o
    drum(p, MAST + V(0, -0.02, 0), MAST + V(0, -0.5, 0), 0.4)
    p.lathe(at(0), at(LONG), [(0, 0.26, "dark"), (1.9, 0.23, "dark"), (1.92, 0.3, "accent"), (2.25, 0.3, "accent"), (2.27, 0.17, "steel"), (8.6, 0.13, "steel"), (8.62, 0.2, "accent"), (8.95, 0.2, "accent"), (8.97, 0.1, "steel"), (LONG, 0.015, "steel")], "steel", 14)
    p.beam(at(8.5, -0.3), at(8.5, 1.9), 0.18, 0.18, "accent", 0.04, up=back)
    p.beam(at(2.45, -0.2), at(2.45, 1.2), 0.13, 0.13, "accent", 0.03, up=back)
    for j, (t0, t1) in enumerate(((8.36, 6.45), (6.34, 4.43), (4.32, 2.5))):
        w = 1.66 - 0.05 * j
        low = t1 + (0.75 if j == 2 else 0)
        rim = [at(t0, 0.24), at(t0, 0.24 + w), at(low, 0.2 + w), at(t1, 0.24)]
        c = sum(rim, V(0, 0, 0)) / 4
        # Both sides are the same, since everybody is to see it.
        for s in (1, -1):
            face = rim if (rim[1] - rim[0]).cross(rim[2] - rim[1]).dot(back * s) > 0 else rim[::-1]
            p.plate(face, "accent", 0.07, 0, 0.02, n=back * s, sink=0)
            p.plate([v + (c - v).normalized() * 0.14 + back * s * 0.06 for v in face], "armor", 0.05, 0, 0.02, n=back * s, sink=0)
            for i in range(3):
                z = at(t0 - 0.5 - 0.44 * i, 0.24 + w * 0.5, s * 0.13)
                left, right = (0.52, 0.52) if (i + j) % 3 else (0.52, 0.16)
                p.beam(z - out * left, z + out * right, 0.17, 0.05, "recess", 0.01, up=back)
                p.beam(z - out * (left - 0.03), z + out * (right - 0.03), 0.11, 0.07, "heat", 0.01, up=back)
        p.beam(at(t0, 0.1), at(t0, 0.5), 0.16, 0.2, "steel", 0.03, up=back)


def engine(p):
    """Slim and plain, one on each side of the spine, with a brass lip."""
    at = SIDE
    top, low = at - NOZZLE * 1.9, at + NOZZLE * 1.9
    p.beam(at + V(-0.1, 0.55, 0.4), at + V(0, 0.05, 0.3), 0.6, 0.55, "frame", 0.08)
    p.lathe(top, low, [(0, 0.12, "steel"), (0.12, 0.3, "armor"), (0.6, 0.48, "armor"), (1.6, 0.55, "armor"), (1.64, 0.47, "recess"), (1.82, 0.47, "recess"), (1.86, 0.55, "armor"), (2.5, 0.52, "armor"),
                       (2.54, 0.58, "accent"), (2.74, 0.58, "accent"), (2.78, 0.5, "steel"), (3.3, 0.6, "steel"), (3.7, 0.7, "steel"), (3.7, 0.62, "burnt"), (3.3, 0.5, "burnt"), (3.0, 0.36, "burnt"), (2.95, 0.22, "heat"), (2.93, 0.02)], "armor", 28)
    B = basis(NOZZLE)
    for i in range(8):
        t = 2 * math.pi * i / 8
        out = B @ V(math.cos(t), math.sin(t), 0)
        p.beam(top + NOZZLE * 2.85 + out * 0.56, top + NOZZLE * 3.55 + out * 0.68, 0.08, 0.07, "frame", 0.02, up=out)
    p.pipe([at + V(-0.1, 0.5, 0.8), at + V(0.05, 0.3, 1.5), top + V(0, 0.15, -0.1)], 0.09, "recess", ribs=1)


# The lance -------------------------------------------------------------------------------------
def lance(p):
    """Held in the middle with the point ahead: a plain dark shaft, a guard, a stiff pennon and a long narrow head."""
    q = lambda y, x=0.0, z=0.0: FIST + V(x, y, z)
    p.lathe(q(-11.6), q(8.2), [(0, 0.03, "steel"), (0.9, 0.22, "steel"), (0.95, 0.31, "accent"), (1.3, 0.31, "accent"), (1.34, 0.17), (4.6, 0.17), (4.62, 0.24, "accent"), (4.9, 0.24, "accent"), (4.92, 0.17)]
            + [(5.2 + 0.24 * i, 0.17 + 0.02 * (i % 2)) for i in range(56)]
            + [(18.7, 0.17), (18.72, 0.3, "accent"), (19.1, 0.3, "accent"), (19.14, 0.22, "steel"), (19.8, 0.24, "steel")], "dark", 14)
    # The guard: a shallow cup, closed toward the hand.
    p.lathe(q(1.25), q(2.15), [(0, 0.2, "dark"), (0.06, 0.62, "accent"), (0.16, 0.7, "accent"), (0.55, 0.52, "armor"), (0.9, 0.2, "armor")], "accent", 26)
    for s in (1, -1):
        blade(p, [q(7.55, 0, 0), q(7.95, 0, s * 0.55), q(8.7, 0, s * 0.95)], [(0, 0.3, 0.2), (0.5, 0.26, 0.16), (1, 0.05, 0.05)], "accent", up=(1, 0, 0))
    blade(p, [q(8.0), q(10.0), q(12.6)], [(0, 0.44, 0.34), (0.16, 0.95, 0.32), (0.3, 0.86, 0.28), (0.75, 0.44, 0.2), (1, 0.02, 0.02)], "steel", up=(1, 0, 0), steps=12)
    for s in (1, -1):
        p.beam(q(8.5, s * 0.15), q(11.5, s * 0.1), 0.12, 0.05, "recess", 0.01, up=(1, 0, 0))
        p.beam(q(8.6, s * 0.165), q(11.4, s * 0.11), 0.055, 0.05, "heat", 0.01, up=(1, 0, 0))
    # A pennon that no wind has ever moved.
    tasset(p, q(7.0, 0, -0.3), q(2.9, 0, -0.62), 0.6, 0.92, "accent", (1, 0, 0), thick=0.06, point=0.2)
    p.cyl(q(6.9, 0, 0), q(6.9, 0, -0.75), 0.07, "steel", 10)
    p.cyl(q(3.3, 0, 0), q(3.3, 0, -0.6), 0.07, "steel", 10)


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "parade": [(skirt_front, (1.2, 0.66, 9.6), "pelvis"), (skirt_side, (1.55, -0.1, 9.65), "pelvis"), (skirt_rear, (0.72, -0.82, 9.65), "pelvis"),
               (thigh, HIP, "pelvis"), (shin, KNEE, "thigh"), (foot, ANKLE, "shin"), (toe, TOE, "foot")],
    "epaulets": [(shoulder, SHOULDER, "torso"), (upper_arm, ARM, "shoulder"), (forearm, ELBOW, "upper_arm"), (hand, WRIST, "forearm")],
    "ensigns": [(rack, (1.4, -1.8, 13.6), "torso"), (mast, MAST, "rack")],
    "cortege": [(engine, SIDE, "torso")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part)
        part.finish()
        parts.append(part)

    one("parade/pelvis", (0, 0, 9.0), None, pelvis)
    one("tabard/torso", (0, 0, 9.95), "pelvis", torso)
    one("armet/head", (0, 0.15, 14.7), "torso", head)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                if parent in own:
                    above = f"{item}/{parent}_{letter}"
                else:
                    above = "parade/pelvis" if parent == "pelvis" else "torso"
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
    parts.append(mirrored(lance, "precedence/pike_R", FIST, "hand_R", 1))
    return parts
