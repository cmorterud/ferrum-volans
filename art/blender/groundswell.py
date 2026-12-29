"""Groundswell: low, wide, and behind the heaviest gun of all. The cannon is as wide at its end as at its breech: four rails
round a core that is wound with coils, and they light one after another as it charges. All of it is ahead of the right fist,
which holds it by a grip at its very end, and the left one has a post beside it, so that no arm goes through it.

Umber plates over a dark frame, rust red bands, a turret of a head that hardly shows between the shoulders, and three charge
cells across the back as tall as that. It is two meters shorter than the standard mech and half as wide again, so its joints
are its own. Spades hang behind its heels, and it digs them in to brace.

The pieces are called by their items in crates/mech-sim/src/parts.rs, all of them `groundswell_` and what they are. How it
holds the cannon is in crates/mech-art/src/holds.rs, which has GRIP and HOLDS too.
"""

import math
import random

from mathutils import Vector

from ammonite import both
from cannons import bore, oct8
from kit import Part, V, basis, mirrored
from marlin import drum, jet, rivets, slots
from plates import end_grip, hand as plated_hand, shell, tasset

HIP, KNEE, ANKLE, TOE = V(1.75, 0, 8.35), V(2.75, 0.35, 5.05), V(3.1, -0.3, 1.65), V(3.1, 1.55, 0.6)
HEEL = V(3.1, -1.35, 1.7)
WAIST = 9.35
SHOULDER, ARM, ELBOW, WRIST = V(2.9, -0.1, 12.9), V(4.35, -0.1, 12.75), V(4.75, -0.1, 9.2), V(4.8, 0.05, 5.75)
NECK = V(0, 0.75, 13.55)
SIDE, LEAVES = V(2.95, -2.75, 12.5), 6
NOZZLE = V(0.16, -0.36, -1).normalized()
CELLS = V(0, -2.2, 12.0)
# The cannon. It turns about a place between both hands, it points ahead, and up is up. HOLDS is what the fists close round, right
# and left, POST which way the left one's grip stands, and AXIS how high over the right one the bore runs.
GRIP = V(5.1, 3.9, 9.9)
HOLDS = (V(0, -2.4, 0), V(-2.15, 1.5, 0.3))
POST = V(0.18, 0.13, 0.98).normalized()
AXIS = 0.6
GRASP = 1.45
BREECH, CORE, GATE, END = -0.3, 3.9, 10.2, 15.3
# The pieces that light up one after another as it charges.
LIGHTS = 8


def oct_(w, h, y, c=0.32):
    """An eight-sided section across the cannon."""
    return [V(x * w, y, z * h) for x, z in ((1 - c, 1), (1, 1 - c), (1, -1 + c), (1 - c, -1), (-1 + c, -1), (-1, -1 + c), (-1, 1 - c), (-1 + c, 1))]


def hoop(p, y, wide, w, h, mat, proud=0.12):
    """A flat band round it, and the bolts that close it."""
    p.loft([oct_(w - 0.06, h - 0.06, y), oct_(w + proud, h + proud, y + 0.05), oct_(w + proud, h + proud, y + wide - 0.05), oct_(w - 0.06, h - 0.06, y + wide)], mat, tint=0.5)
    for s in (1, -1):
        for z in (0.55, -0.55):
            p.bolt((s * (w + proud), y + wide / 2, z * h), (s, 0, 0), 0.08)
            p.bolt((s * 0.55 * w, y + wide / 2, (h + proud) * (1 if z > 0 else -1)), (0, 0, z), 0.08)


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    shell(p, (0, 0, 7.0), (0, 0, 9.3), [(0, 1.3, 0.8, 0.8, 0.12), (0.4, 2.7, 1.25, 1.3, 0.2), (0.75, 3.3, 1.35, 1.4, 0.15), (1, 2.7, 1.15, 1.2, 0.1)], "dark")
    # A keel in front like a ship's, and one behind.
    shell(p, (0, 1.05, 5.7), (0, 1.3, 9.2), [(0, 0.5, 0.2, 0.3, 0.06), (0.4, 1.5, 0.4, 0.4, 0.22), (0.8, 1.9, 0.45, 0.4, 0.24), (1, 1.5, 0.25, 0.4, 0.12)], "armor", rim="accent", cuts=(0.5,))
    shell(p, (0, -1.05, 6.2), (0, -1.25, 9.1), [(0, 0.7, 0.3, 0.2, 0, 0.05), (0.5, 1.8, 0.4, 0.4, 0, 0.2), (1, 1.6, 0.4, 0.25, 0, 0.1)], "armor", rim="accent")
    for k in range(3):
        z = 9.1 + 0.2 * k
        p.lathe((0, 0, z), (0, 0, z + 0.18), [(0, 1.15, "recess"), (0.03, 1.36), (0.15, 1.36), (0.18, 1.15, "recess")], "steel" if k == 1 else "frame", 28)

    def side(_):
        drum(p, (0.8, 0, 8.35), (1.95, 0, 8.35), 1.02)
        for y in (0.8, -0.8):
            p.piston((0.9, y, 9.0), (1.75, y * 0.95, 7.4), 0.14)
        p.pipe([(0.7, -1.2, 9.1), (1.5, -1.5, 8.6), (1.7, -1.05, 7.5)], 0.13, "recess", ribs=1)
        rivets(p, (0.5, 1.75, 6.8), (0.72, 1.8, 8.9), 6, (0.3, 1, 0), 0.055)
        p.box((1.55, 0, 9.05), (0.9, 1.9, 0.4), "frame", 0.08)
    both(p, side)


def skirt(p):
    """A slab over the hip, cut off short so that the cannon has room."""
    p.box((1.95, 0, 9.0), (0.7, 1.3, 0.42), "steel", 0.08)
    tasset(p, (1.95, 0, 9.35), (3.45, 0.1, 6.55), 1.9, 2.4, "armor", (1, 0.0, 0.52), rim="accent", thick=0.2, cuts=(0.45,), point=0.06)
    for s in (1, -1):
        rivets(p, (2.35, s * 0.8, 8.95), (2.75, s * 0.9, 8.2), 3, (1, 0, 0.52), 0.06)
        p.piston((1.9, s * 0.45, 8.8), (2.75, s * 0.5, 7.5), 0.11)
    slots(p, (3.05, 0, 7.75), (3.4, 0, 7.1), 4, 1.3, (0.5, 0, 1), (0, 1, 0), "dark", 0.14)
    p.mark((8, 0.0, 8.35), (-1, 0, -0.1), (0, 0, 1), 0.9, 0.6, "number")


def skirt_front(p):
    p.box((1.15, 1.2, 9.0), (0.7, 0.4, 0.36), "steel", 0.06)
    tasset(p, (1.2, 1.3, 9.25), (1.95, 2.0, 6.4), 1.15, 1.45, "armor", (0.35, 1, 0.2), rim="accent", thick=0.16, cuts=(0.45,), point=0.04)
    p.piston((1.1, 1.05, 8.7), (1.5, 1.45, 7.3), 0.1)
    rivets(p, (0.95, 1.62, 8.6), (1.2, 1.95, 7.4), 3, (0.35, 1, 0.2), 0.05)


def thigh(p):
    n = lambda t: HIP.lerp(KNEE, t)
    p.joint((0.95, 0, 8.35), (2.5, 0, 8.35), 0.98)
    p.cyl(HIP, KNEE, 0.6, "frame", 16)
    shell(p, n(0.02), n(0.88), [(0, 2.0, 1.15, 1.1, 0.08), (0.4, 2.3, 1.3, 1.2, 0.15), (1, 1.7, 0.95, 0.85, 0.08)], "dark", cuts=(0.5,))
    shell(p, n(0.08) + V(0.1, 1.1, 0), n(0.78) + V(0.05, 1.0, 0), [(0, 1.2, 0.2, 0.3, 0.08), (0.5, 1.7, 0.26, 0.36, 0.12), (1, 1.2, 0.18, 0.3, 0.06)], "armor", rim="accent")
    slots(p, n(0.25) + V(1.2, -0.1, 0), n(0.62) + V(1.05, -0.1, 0), 5, 1.1, (0.5, 0, 1), (0, 1, 0), "dark", 0.18)
    p.joint(KNEE - V(1.0, 0, 0), KNEE + V(1.0, 0, 0), 0.85)
    for s in (0.5, -0.5):
        p.piston(KNEE + V(s - 0.3, -1.05, 2.0), KNEE + V(s, -0.95, 0.1), 0.17)
    p.pipe([n(0.1) + V(-0.2, -1.2, 0), n(0.5) + V(-0.2, -1.45, 0), n(0.95) + V(-0.1, -0.95, 0)], 0.13, "recess", ribs=1)


def shin(p):
    a, b = ANKLE.lerp(KNEE, 0.02), ANKLE.lerp(KNEE, 0.92)
    n = lambda t: a.lerp(b, t)
    # Like the pier of a bridge: as wide over the foot as at the knee.
    shell(p, a + V(0, 0, 0.25), b, [(0, 2.55, 1.3, 1.45, 0.16, 0.08, 0.5), (0.2, 2.2, 1.12, 1.25, 0.2, 0.08, 0.45), (0.6, 2.5, 1.25, 1.6, 0.28, 0.12, 0.5), (0.85, 2.3, 1.15, 1.35, 0.25, 0.1, 0.45), (1, 1.8, 0.9, 0.95, 0.12, 0, 0.35)], "armor", cuts=(0.24, 0.62), bands=((0.05, 0.15, "accent"),))
    # Slabs outside and inside.
    for s, w in ((1, 1.7), (-1, 1.3)):
        shell(p, n(0.3) + V(s * 1.1, -0.15, 0), n(0.88) + V(s * 1.05, -0.1, 0), [(0, w * 0.75, 0.16, 0.3, 0.04), (0.5, w, 0.22, 0.34, 0.06), (1, w * 0.7, 0.14, 0.3, 0.04)], "armor", up=(s, 0, 0), rim="accent" if s == 1 else None, tech=0.8)
    slots(p, n(0.42) + V(0, -1.55, 0), n(0.8) + V(0, -1.45, 0), 5, 1.2, (0, -0.4, 1), (1, 0, 0), deep=0.3)
    for s in (0.5, -0.5):
        jet(p, n(0.3) + V(s, -1.5, 0), (0, -0.4, -1), 0.36, 0.8)
        p.piston(n(0.05) + V(s * 1.7, 1.05, 0), n(0.42) + V(s * 1.8, 1.2, 0), 0.1)
    # The knee: a blunt block with a guard over it.
    q = KNEE + V(0, 0.95, 0)
    shell(p, q + V(0, -0.02, -1.35), q + V(0, -0.1, 1.15), [(0, 0.9, 0.2, 0.3, 0.1), (0.4, 1.8, 0.45, 0.45, 0.25), (0.7, 1.75, 0.45, 0.45, 0.25), (1, 0.9, 0.2, 0.3, 0.08)], "armor", tech=0, cuts=(0.55,), rim="accent")
    for s in (1, -1):
        p.bolt(q + V(s * 0.55, 0.5, -0.4), (s * 0.3, 1, 0), 0.09)
        p.bolt(q + V(s * 0.55, 0.48, 0.3), (s * 0.3, 1, 0), 0.09)
        p.lathe(KNEE + V(s * 0.95, 0, 0), KNEE + V(s * 1.35, 0, 0), [(0, 0.8, "dark"), (0.1, 0.82, "armor"), (0.26, 0.78, "armor"), (0.3, 0.55, "recess"), (0.32, 0.5, "steel"), (0.4, 0.42, "steel")], "armor", 24)
    p.mark((8, -0.2, 3.35), (-1, 0, 0), (0, 0, 1), 0.8, 0.8, "stripes")


def foot(p):
    p.joint((2.2, -0.3, 1.65), (4.0, -0.3, 1.65), 0.72)
    shell(p, (3.1, -1.6, 0.65), (3.1, 1.75, 0.6), [(0, 1.9, 0.45, 0.6, 0, 0, 0.3), (0.5, 2.3, 0.6, 0.55, 0.06, 0, 0.35), (1, 2.5, 0.45, 0.5, 0.06, 0, 0.35)], "dark", up=(0, 0, 1), inside="dark", deep=0.06)
    shell(p, (3.1, 0.15, 1.6), (3.1, 1.9, 1.0), [(0, 2.0, 0.3, 0.7, 0.12, 0, 0.3), (0.6, 2.55, 0.3, 0.6, 0.15, 0, 0.35), (1, 2.6, 0.22, 0.4, 0.12, 0, 0.3)], "armor", up=(0, 0.35, 1), rim="accent")
    for s in (0.85, -0.85):
        p.piston((3.1 + s, 0.9, 1.5), (3.1 + s * 0.8, 0.3, 2.6), 0.12)
    # What the spade turns on.
    drum(p, (2.5, -1.35, 1.7), (3.7, -1.35, 1.7), 0.42)


def toe(p):
    drum(p, (2.0, 1.55, 0.6), (4.2, 1.55, 0.6), 0.4)
    for x in (-0.68, 0.68):
        shell(p, (3.1 + x, 1.6, 0.5), (3.1 + x * 1.3, 3.5, 0.32), [(0, 1.22, 0.5, 0.5, 0.08, 0, 0.22), (0.55, 1.16, 0.4, 0.32, 0.08, 0, 0.2), (1, 0.75, 0.15, 0.22, 0.03, 0, 0.1)], "armor", up=(0, 0, 1), rim="accent", tech=0, inside="armor", deep=0.04)
        rivets(p, (3.1 + x - 0.3, 2.1, 0.95), (3.1 + x + 0.3, 2.1, 0.95), 3, (0, 0.2, 1), 0.05)


def spade(p):
    """It hangs folded behind the calf's foot, and swings down and back into the ground."""
    a = HEEL
    p.beam(a, a + V(0, -0.75, 1.75), 0.8, 0.36, "steel", 0.06, up=(0, 1, 0))
    p.piston(a + V(0.55, 0.05, 0.1), a + V(0.55, -0.6, 1.4), 0.1)
    p.piston(a + V(-0.55, 0.05, 0.1), a + V(-0.55, -0.6, 1.4), 0.1)
    shell(p, a + V(0, -0.65, 1.45), a + V(0, -1.25, 3.0), [(0, 1.5, 0.2, 0.2, 0.0, 0.1), (0.7, 1.9, 0.16, 0.16, 0.0, 0.14), (1, 1.5, 0.05, 0.05, 0.0, 0.03)], "dark", rim="steel", up=(0, 1, 0), tech=0)


# Body ------------------------------------------------------------------------------------------
def torso(p):
    for k in range(5):
        z, r = 9.2 + 0.24 * k, 1.38 - 0.12 * math.sin(math.pi * (k + 0.5) / 5)
        with p.at(scale=(1.12, 0.9, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.2), [(0, r * 0.86, "recess"), (0.04, r), (0.16, r), (0.2, r * 0.86, "recess")], "steel" if k % 2 else "frame", 28)
    shell(p, (0, -0.1, 9.9), (0, -0.25, 13.9), [(0, 2.8, 1.25, 1.35, 0.05), (0.35, 4.7, 1.65, 1.9, 0.1), (0.78, 5.7, 1.65, 2.2, 0.1), (1, 4.2, 0.85, 1.7, 0.05)], "dark", cuts=(0.35,))
    # One great breastplate with a painted band, cut in three by its seams.
    shell(p, (0, 0.85, 9.95), (0, 0.6, 13.7), [(0, 1.8, 0.7, 0.5, 0.12), (0.4, 3.7, 1.15, 0.6, 0.18), (0.8, 4.9, 1.05, 0.7, 0.14), (1, 3.7, 0.45, 0.7, 0.06)], "armor", cuts=(0.4,), bands=((0.7, 0.8, "accent"),), rim="dark")

    def side(s):
        # Plates bolted over the breast, low on either side of the keel, and gills between them and the ribs.
        shell(p, (0.55, 1.75, 10.55), (0.95, 1.9, 12.35), [(0, 0.5, 0.1, 0.2, 0.02), (0.5, 1.15, 0.18, 0.3, 0.03), (1, 1.25, 0.12, 0.3, 0.02)], "armor", up=(0.35, 1, 0), rim="accent", tech=0)
        for q in ((0.6, 1.98, 11.0), (1.2, 1.9, 12.1), (0.65, 2.1, 12.1)):
            p.bolt(q, (0.35, 1, 0), 0.08)
        slots(p, (1.75, 1.3, 10.9), (2.25, 1.35, 12.3), 6, 0.75, (0.5, 0.4, 1), (0.7, -0.7, 0), "dark", 0.3)
        slots(p, (2.25, -0.2, 10.5), (2.75, -0.2, 11.9), 5, 1.6, (0.6, 0, 1), (0, 1, 0), "dark", 0.3)
        drum(p, (2.0, -0.1, 12.9), (3.2, -0.1, 12.9), 0.98)
        # A collar that the head sits down into.
        shell(p, (0.55, 0.15, 13.35), (2.0, -0.05, 14.35), [(0, 1.9, 0.5, 0.6), (0.5, 2.0, 0.45, 0.6), (1, 1.2, 0.2, 0.4)], "armor", up=(-0.5, 0, 1), rim="accent", tech=0)
        p.piston((0.95, 1.05, 9.3), (1.5, 1.25, 10.7), 0.14)
        p.pipe([(1.15, -0.7, 9.2), (1.6, -1.0, 10.0), (1.45, -1.3, 10.8)], 0.16, "recess", ribs=1)
        p.pipe([(0.8, -1.1, 9.2), (1.1, -1.45, 10.0), (0.95, -1.6, 10.8)], 0.12, "steel")
        rivets(p, (0.4, 2.15, 12.55), (2.2, 1.85, 12.65), 7, (0.2, 1, 0), 0.055)
        # What the engines hang from.
        p.beam((1.5, -1.6, 12.9), (2.9, -2.4, 13.0), 0.9, 0.9, "frame", 0.12)
        p.piston((1.3, -2.0, 11.0), (2.5, -2.5, 11.8), 0.15)
    both(p, side)
    # The frame of the cells.
    p.box((0, -1.95, 12.0), (4.6, 1.2, 2.9), "dark", 0.18)
    p.lathe((0, 0.7, 13.2), (0, 0.72, 13.62), [(0, 1.05, "recess"), (0.1, 1.15, "frame"), (0.3, 1.1, "steel"), (0.42, 0.9, "recess")], "frame", 24)
    p.mark((-1.3, 8, 12.15), (0, -1, 0), (0, 0, 1), 0.8, 0.55, "number")
    p.mark((1.35, 8, 11.95), (0, -1, 0), (0, 0, 1), 0.9, 0.24, "code")


def cells(p):
    """Three of them across the back, as tall as its head. They fill as the cannon charges."""
    for k, x in enumerate((-1.75, 0.0, 1.75)):
        low, top = V(x, -2.6, 10.1), V(x, -3.05, 15.4)
        p.lathe(low, top, [(0, 0.5, "steel"), (0.15, 0.8), (0.9, 0.82), (0.95, 0.66, "recess"), (1.0, 0.64, "glow"), (1.2, 0.64, "glow"), (1.25, 0.66, "recess"), (1.3, 0.82), (2.15, 0.82), (2.2, 0.66, "recess"), (2.25, 0.64, "glow"), (2.45, 0.64, "glow"), (2.5, 0.66, "recess"),
                           (2.55, 0.82), (3.4, 0.82), (3.45, 0.66, "recess"), (3.5, 0.64, "glow"), (3.7, 0.64, "glow"), (3.75, 0.66, "recess"), (3.8, 0.82), (4.4, 0.84, "accent"), (4.95, 0.78, "accent"), (5.2, 0.5, "steel"), (5.3, 0.3, "steel")], "armor", 22)
        way = (top - low).normalized()
        for i in range(6):
            t = 2 * math.pi * i / 6
            o = basis(way) @ V(math.cos(t), math.sin(t), 0)
            p.beam(low + way * 0.7 + o * 0.8, low + way * 4.0 + o * 0.8, 0.12, 0.14, "dark", 0.02, up=o)
            p.bolt(low + way * 4.65 + o * 0.8, o, 0.07)
        p.box((x, -2.35, 10.7), (1.1, 0.9, 0.5), "frame", 0.08)
        p.box((x, -2.45, 13.4), (1.1, 0.8, 0.4), "frame", 0.08)
    for x in (-0.87, 0.87):
        p.pipe([(x - 0.5, -3.2, 10.5), (x, -3.6, 10.2), (x + 0.5, -3.2, 10.5)], 0.13, "steel")


def head(p):
    """A low turret with a slot in it."""
    k = dict(tech=0, lip=0.05)
    with p.at(NECK):
        p.lathe((0, 0, -0.35), (0, 0, 0.1), [(0, 0.8, "recess"), (0.12, 0.95, "steel"), (0.35, 0.95, "frame"), (0.45, 0.8)], "frame", 24)
        shell(p, (0, 0.05, 0.0), (0, -0.1, 1.3), [(0, 2.0, 1.0, 1.05, 0.12), (0.5, 1.95, 0.95, 1.05, 0.14), (0.8, 1.7, 0.75, 0.95, 0.12), (1, 1.2, 0.45, 0.7, 0.05)], "armor", rim=None, **k)
        # A brow like a visor of thick plate hangs over the slot.
        shell(p, (0, 1.12, 0.78), (0, -0.7, 1.32), [(0, 1.55, 0.12, 0.2, 0.05, 0, 0.1), (0.5, 1.7, 0.18, 0.2, 0.06, 0, 0.12), (1, 1.1, 0.1, 0.2, 0.03, 0, 0.08)], "armor", up=(0, 0.3, 1), rim="accent", **k)
        p.box((0, 0.93, 0.55), (1.55, 0.3, 0.32), "recess", 0.03)
        for i in range(5):
            u = -1 + (i + 0.5) / 2.5
            p.beam((u * 0.62 - 0.125, 1.08 - 0.05 * u * u, 0.56), (u * 0.62 + 0.125, 1.08 - 0.05 * u * u, 0.56), 0.05, 0.1, "sensor", 0.01, up=(0, 1, 0))
        # The jaw of it, with a grille.
        shell(p, (0, 0.72, -0.05), (0, 0.85, 0.42), [(0, 1.1, 0.3, 0.2, 0.08), (1, 1.5, 0.3, 0.3, 0.1)], "dark", **k)
        for s in (1, -1):
            p.lathe((s * 0.85, -0.1, 0.6), (s * 1.18, -0.1, 0.6), [(0, 0.42, "dark"), (0.16, 0.42, "armor"), (0.24, 0.32, "dark"), (0.28, 0.16, "steel"), (0.33, 0.12, "steel")], "armor", 20)
            p.pipe([(s * 0.5, -0.9, 0.7), (s * 0.7, -1.25, 0.2), (s * 0.5, -0.9, -0.3)], 0.09, "recess", ribs=1)
            for x in (0.35, 0.6):
                p.bolt((s * x, 0.55, 1.28), (0, 0.3, 1), 0.06)


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    """A roof of three thick slates over the joint."""
    p.joint((2.7, -0.1, 12.9), (4.9, -0.1, 12.75), 0.92)
    shell(p, (2.3, -0.15, 14.5), (5.95, -0.15, 12.3), [(0, 2.6, 0.32, 0.6, 0.04), (0.4, 3.6, 0.5, 0.8, 0.08), (0.85, 3.5, 0.46, 0.8, 0.08), (1, 2.9, 0.26, 0.6, 0.04)], "armor", up=(0.52, 0, 1), rim="accent", cuts=(0.34, 0.68), tech=0.8, inside="armor", deep=0.05)
    shell(p, (3.5, -0.15, 13.0), (5.85, -0.15, 11.3), [(0, 2.4, 0.2, 0.4, 0.03), (0.6, 2.9, 0.26, 0.5, 0.05), (1, 2.2, 0.14, 0.4, 0.02)], "dark", up=(0.6, 0, 1), rim="steel", tech=0, inside="dark", deep=0.05)
    for s in (1, -1):
        rivets(p, (3.0, -0.15 + s * 1.25, 14.55), (5.2, -0.15 + s * 1.3, 13.25), 7, (0.52, 0, 1), 0.07)
        p.piston((3.1, -0.1 + s * 0.95, 12.9), (4.7, -0.1 + s * 0.95, 12.5), 0.12)
    p.mark((7.6, -0.15, 18.0), (-0.52, 0, -1), (-1, 0, 0.52), 1.5, 1.5, "fish")


def upper_arm(p):
    n = lambda t: ARM.lerp(ELBOW, t)
    p.cyl(ARM, ELBOW, 0.55, "frame", 16)
    shell(p, n(0.08), n(0.82), [(0, 1.55, 0.85, 0.85, 0.05), (0.4, 1.75, 0.95, 0.95, 0.08), (1, 1.4, 0.75, 0.75, 0.05)], "dark", up=(1, 0.3, 0), cuts=(0.5,))
    shell(p, n(0.26) + V(0.85, 0.0, 0), n(0.8) + V(0.72, 0.0, 0), [(0, 1.0, 0.16, 0.3, 0.05), (0.5, 1.15, 0.2, 0.3, 0.06), (1, 0.8, 0.12, 0.3, 0.03)], "armor", up=(1, 0.1, 0), rim="accent", tech=0)
    p.joint(ELBOW - V(0, 0.95, 0), ELBOW + V(0, 0.95, 0), 0.75)
    p.piston(ELBOW + V(-0.72, 0.15, 0.2), ELBOW + V(-0.85, 0.15, 2.2), 0.15)
    p.pipe([n(0.1) + V(-0.6, -0.7, 0), n(0.5) + V(-0.8, -0.8, 0), n(0.95) + V(-0.6, -0.8, 0)], 0.11, "recess", ribs=1)


def forearm(p):
    n = lambda t: ELBOW.lerp(WRIST, t)
    p.cyl(ELBOW, WRIST, 0.48, "frame", 16)
    shell(p, n(0.04), n(0.95), [(0, 1.5, 0.82, 0.75, 0.08), (0.3, 2.0, 1.1, 0.95, 0.15), (0.75, 1.75, 0.95, 0.85, 0.14), (1, 1.6, 0.85, 0.78, 0.1)], "armor", up=(1, 0.15, 0), cuts=(0.36, 0.74), bands=((0.84, 0.94, "accent"),))
    shell(p, n(0.68) + V(0.95, 0, 0), n(0.02) + V(0.95, 0, 0), [(0, 0.8, 0.14, 0.3, 0.04), (0.5, 1.3, 0.22, 0.34, 0.08), (1, 0.8, 0.12, 0.3, 0.03)], "armor", up=(1, 0.1, 0), rim="accent", tech=0)
    slots(p, n(0.3) + V(-0.92, 0, 0), n(0.62) + V(-0.82, 0, 0), 5, 0.9, (-0.4, 0, 1), (0, 1, 0), "dark", 0.2)
    for s in (1, -1):
        p.piston(n(0.7) + V(0, s * 0.8, 0), n(1.0) + V(0, s * 0.45, 0), 0.1)
        p.lathe(ELBOW + V(0, s * 0.9, 0), ELBOW + V(0, s * 1.2, 0), [(0, 0.68, "dark"), (0.08, 0.7, "armor"), (0.2, 0.66, "armor"), (0.23, 0.44, "recess"), (0.3, 0.36, "steel")], "armor", 22)
    p.lathe(n(0.9), n(1.03), [(0, 0.66, "dark"), (0.1, 0.74, "steel"), (0.32, 0.74, "steel"), (0.4, 0.6, "recess")], "steel", 24)
    p.mark((9, 0, 7.4), (-1, 0, 0), (0, 0, 1), 0.8, 0.22, "code")


def hand(p):
    plated_hand(p, WRIST + V(0, 0, -0.25), (0.03, 0.1, -1), (-1, 0.0, 0), GRASP, 66, back="armor", thumb=-1)


# Engines ---------------------------------------------------------------------------------------
def engine(p):
    """Two short, thick ones."""
    at = SIDE
    top, low = at - NOZZLE * 1.5, at + NOZZLE * 1.9
    p.beam(at + V(-0.6, 0.9, 0.5), at + V(0, 0.2, 0.3), 1.0, 1.0, "frame", 0.12)
    p.lathe(top, low, [(0, 0.3, "steel"), (0.05, 0.62, "steel"), (0.25, 0.8, "accent"), (0.55, 0.92, "accent"), (0.6, 0.86, "recess"), (0.75, 0.86, "recess"), (0.8, 0.98, "armor"), (1.9, 1.02, "armor"), (1.95, 0.9, "recess"), (2.1, 0.9, "recess"), (2.15, 0.98, "armor"),
                       (2.6, 0.92, "armor"), (2.65, 0.8, "steel"), (2.9, 0.8, "steel"), (2.95, 0.74, "burnt"), (3.4, 0.84, "burnt"), (3.44, 0.78, "burnt"), (3.1, 0.62, "burnt"), (2.8, 0.4, "heat"), (2.78, 0.02)], "armor", 30)
    B = basis(NOZZLE)
    for i in range(10):
        t = 2 * math.pi * (i + 0.5) / 10
        out = B @ V(math.cos(t), math.sin(t), 0)
        p.beam(top + NOZZLE * 0.95 + out * 1.0, top + NOZZLE * 1.7 + out * 1.04, 0.24, 0.07, "recess", 0.01, up=out)
        p.bolt(top + NOZZLE * 2.35 + out * 0.97, out, 0.07)
        p.cyl(top + NOZZLE * 2.55 + out * 0.88, top + NOZZLE * 3.0 + out * 0.82, 0.07, "steel", 8)
    shell(p, at + NOZZLE * 0.95 + V(0.1, -0.88, 0), at - NOZZLE * 1.3 + V(0, -0.66, 0), [(0, 0.9, 0.12, 0.25, 0.04), (0.5, 1.4, 0.2, 0.3, 0.08), (1, 0.9, 0.12, 0.25, 0.03)], "armor", up=(0.15, -1, 0.1), rim="accent", tech=0)
    p.pipe([at + V(-0.3, 0.95, 0.9), at + V(-0.2, 0.6, 1.6), top + V(0, 0.3, -0.2)], 0.14, "recess", ribs=1)


def petal_pivot(i):
    t = 2 * math.pi * (i + 0.5) / LEAVES
    x = V(1, 0, 0)
    x = (x - NOZZLE * x.dot(NOZZLE)).normalized()
    out = x * math.cos(t) + NOZZLE.cross(x) * math.sin(t)
    return SIDE + NOZZLE * 1.8 + out * 0.8, out


def petal(p, i):
    at, out = petal_pivot(i)
    shell(p, at - NOZZLE * 0.1, at + NOZZLE * 0.95 - out * 0.04, [(0, 0.82, 0.07, 0.08, 0, 0, 0.04), (0.6, 0.76, 0.07, 0.08, 0, 0, 0.04), (1, 0.5, 0.05, 0.06, 0, 0, 0.03)], "burnt", up=out, tech=0, lip=0.03, inside="burnt")


# The cannon ------------------------------------------------------------------------------------
def post(p):
    """What the left fist closes round: a grip that stands off the cannon's flank between two brackets."""
    at = HOLDS[1]
    low, high = at - POST * 1.22, at + POST * 1.22
    p.cyl(low, high, 0.21, "steel", 14)
    for k in range(5):
        q = at + POST * (0.3 * k - 0.6)
        p.cyl(q - POST * 0.09, q + POST * 0.09, 0.25, "recess", 14)
    for end, z in ((low, -0.72), (high, 0.62)):
        p.beam(end + V(-0.2, 0, 0), V(-1.15, end.y + 0.1, AXIS + z), 0.62, 0.26, "dark", 0.05, up=(0, 0, 1))
        p.cyl(end - V(0, 0, 0.2), end + V(0, 0, 0.2), 0.3, "steel", 16)


def cannon(p):
    up = (0, 0, 1)
    with p.at(GRIP):
        end_grip(p, HOLDS[0], GRASP, BREECH - HOLDS[0].y, -0.3, 1.45, lean=57, wide=0.5, closed=False)
        post(p)
    with p.at(GRIP + V(0, 0, AXIS)):
        # The breech, a block as deep as the mech's own thigh is thick.
        p.loft([oct_(0.85, 0.85, BREECH), oct_(1.2, 1.2, BREECH + 0.3), oct_(1.36, 1.38, BREECH + 1.0), oct_(1.36, 1.38, CORE - 0.3), oct_(1.12, 1.1, CORE)], "armor", tint=0.5)
        for y in (BREECH + 0.55, CORE - 0.95):
            hoop(p, y, 0.55, 1.36, 1.38, "accent")
        # Behind it closes like a bank vault, over the grip.
        p.lathe((0, BREECH + 0.1, 0.1), (0, BREECH - 0.3, 0.1), [(0, 0.78, "dark"), (0.1, 0.75, "steel"), (0.16, 0.62, "steel"), (0.16, 0.5, "recess"), (0.22, 0.46, "dark"), (0.36, 0.4, "dark"), (0.4, 0.14, "steel")], "dark", 24)
        for i in range(8):
            a = math.pi * (i + 0.5) / 4
            p.bolt((0.68 * math.cos(a), BREECH - 0.05, 0.1 + 0.68 * math.sin(a)), (0, -1, 0), 0.07)
        for s in (1, -1):
            # A heavy plate on each flank, with what cools it ahead of that. The left one is short, where the hand is.
            y0, y1 = (BREECH + 1.35, BREECH + 2.6)
            if s > 0:
                shell(p, (s * 1.26, y0, 0.05), (s * 1.3, y1 + 0.5, 0.05), [(0, 1.45, 0.1, 0.24, 0.0, 0, 0.08), (0.5, 1.55, 0.13, 0.24, 0.0, 0, 0.08), (1, 1.45, 0.1, 0.24, 0.0, 0, 0.08)], "dark", up=(s, 0, 0), tech=0)
                for z in (-0.5, 0.6):
                    for y in (y0 + 0.2, y1 + 0.3):
                        p.bolt((s * 1.42, y, z), (s, 0, 0), 0.07)
            slots(p, (s * 1.33, CORE - 0.25, 0), (s * 1.24, CORE - 0.02, 0), 2, 1.4, (0, -0.5, 1), (0, 0, 1), "steel", 0.2)
        slots(p, (0, BREECH + 1.4, 1.36), (0, BREECH + 2.7, 1.36), 6, 0.95, (0, -0.5, 1), (1, 0, 0), "dark", 0.22)
        # The core. What is wound round it are pieces of their own.
        p.cyl((0, CORE - 0.2, 0), (0, END - 1.2, 0), 0.73, "dark", 24)
        # Four long rails hold it from the breech to the end.
        for x in (1, -1):
            for z in (1, -1):
                o = V(x * 1.03, 0, z * 1.0)
                p.beam(o + V(0, CORE - 0.5, 0), o + V(0, GATE, 0), 0.56, 0.56, "armor", 0.1, up=up)
                p.beam(o + V(0, GATE, 0), o + V(0, END - 1.3, 0), 0.56, 0.56, "armor", 0.1, up=up)
                # Plates let into each, and bolts down its length.
                for y0, y1, mat in ((CORE + 0.35, CORE + 2.3, "armor"), (CORE + 2.6, GATE - 0.65, "dark"), (GATE + 0.55, GATE + 1.75, "armor"), (GATE + 2.4, END - 1.55, "dark")):
                    p.beam(o + V(x * 0.27, y0, 0), o + V(x * 0.27, y1, 0), 0.34, 0.08, mat, 0.03, up=(x, 0, 0))
                    p.beam(o + V(0, y0, z * 0.27), o + V(0, y1, z * 0.27), 0.34, 0.08, "armor", 0.03, up=(0, 0, z))
                    rivets(p, o + V(x * 0.31, y0 + 0.12, 0), o + V(x * 0.31, y1 - 0.12, 0), max(2, int((y1 - y0) / 0.7)), (x, 0, 0), 0.05)
        hoop(p, GATE - 0.3, 0.6, 1.31, 1.27, "accent", 0.15)
        hoop(p, GATE + 1.9, 0.4, 1.31, 1.27, "armor", 0.09)
        # Cables run along under it, and a sight on top.
        for x in (0.22, -0.22):
            p.pipe([(x, CORE - 1.6, -1.36), (x, CORE - 0.1, -1.24), (x, 7.0, -1.18), (x, GATE - 0.2, -1.22)], 0.12, "recess", ribs=1)
        p.beam((0, BREECH + 1.2, 1.88), (0, CORE + 1.9, 1.88), 0.3, 0.28, "steel", 0.05)
        for y in (BREECH + 1.35, CORE - 0.6, CORE + 1.75):
            p.beam((0, y, 1.0), (0, y, 1.92), 0.32, 0.32, "dark", 0.05, up=(0, 1, 0))
        p.lathe((0, BREECH + 2.0, 2.2), (0, BREECH + 5.2, 2.2), [(0, 0.17, "recess"), (0.02, 0.21, "steel"), (0.65, 0.21, "dark"), (0.72, 0.17, "dark"), (1.6, 0.17, "dark"), (1.75, 0.26, "dark"), (2.3, 0.26, "dark"), (2.36, 0.21, "recess"), (2.26, 0.17, "sensor"), (2.3, 0.02, "sensor")], "dark", 18)
        tip(p)
        p.mark((9, BREECH + 2.2, 0.05), (-1, 0, 0), (0, 0, 1), 0.9, 0.62, "number")


def tip(p):
    """The end of it: two collars and one solid block, as thick as the four rails, with a bore a third as wide."""
    with p.at((0, END - 1.25, 0), base=basis(V(0, 1, 0), (0, 0, 1))):
        for z, mat in ((0, "accent"), (0.52, "dark")):
            p.loft([oct8(1.3, 1.26, z), oct8(1.44, 1.4, z + 0.07), oct8(1.44, 1.4, z + 0.37), oct8(1.3, 1.26, z + 0.44)], mat, tint=0.5)
            for x in (1, -1):
                for y in (0.55, -0.55):
                    p.bolt((x * 1.44, y * 1.25, z + 0.22), (x, 0, 0), 0.07)
        p.lathe((0, 0, 0), (0, 0, 1), [(0, 1.02, "recess"), (1.1, 1.02, "recess")], "recess", 24)
        bore(p, 1.02, 1.42, 1.36, 1.1, 0.55, 0.95)


def light_pivot(i):
    """Six lie behind the gate, where the coil is wound close, and two further on, where it is wide."""
    return GRIP + V(0, CORE + 0.2 + 0.96 * i if i < 6 else GATE + (0.42, 2.45)[i - 6], AXIS)


def light(p, i):
    """A stretch of the coil: rings of dark steel and what glows between them."""
    at = light_pivot(i)
    if i < 6:
        for k in range(2):
            q = at + V(0, 0.47 * k, 0)
            p.lathe(q, q + V(0, 1, 0), [(0, 0.75, "glow"), (0.15, 0.76, "glow"), (0.16, 0.95, "steel"), (0.21, 1.0, "dark"), (0.38, 1.0, "dark"), (0.43, 0.95, "steel"), (0.45, 0.75, "steel")], "dark", 26)
    else:
        for k in range(3 if i == 6 else 2):
            q = at + V(0, 0.5 * k, 0)
            p.lathe(q, q + V(0, 1, 0), [(0, 0.75, "glow"), (0.17, 0.75, "glow"), (0.18, 0.9, "steel"), (0.4, 0.9, "dark"), (0.46, 0.75, "dark")], "dark", 26)


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "groundswell_legs": [(skirt_front, (1.2, 1.25, 9.1), "pelvis"), (skirt, (1.95, 0, 9.05), "pelvis"), (thigh, HIP, "pelvis"), (shin, KNEE, "thigh"), (foot, ANKLE, "shin"), (toe, TOE, "foot"), (spade, HEEL, "foot")],
    "groundswell_arms": [(shoulder, SHOULDER, "torso"), (upper_arm, ARM, "shoulder"), (forearm, ELBOW, "upper_arm"), (hand, WRIST, "forearm")],
    "groundswell_engines": [(engine, SIDE, "torso")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part)
        part.finish()
        parts.append(part)

    one("groundswell_legs/pelvis", (0, 0, 8.6), None, pelvis)
    one("groundswell_torso/torso", (0, 0, WAIST), "groundswell_legs/pelvis", torso)
    one("groundswell_torso/cell", CELLS, "groundswell_torso/torso", cells)
    one("groundswell_head/head", NECK, "groundswell_torso/torso", head)
    one("groundswell_gun/great", GRIP, "groundswell_torso/torso", cannon)
    for i in range(LIGHTS):
        one(f"groundswell_gun/light{i}", light_pivot(i), "groundswell_gun/great", lambda p, i=i: light(p, i))
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                above = f"{item}/{parent}_{letter}" if parent in own else {"pelvis": "groundswell_legs/pelvis", "torso": "groundswell_torso/torso"}[parent]
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        for i in range(LEAVES):
            parts.append(mirrored(lambda p, i=i: petal(p, i), f"groundswell_engines/petal{i}_{letter}", petal_pivot(i)[0], f"groundswell_engines/engine_{letter}", side))
    return parts
