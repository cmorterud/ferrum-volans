"""The enemies on foot that nobody pilots: a lancer with a long beam gun at its hip, a drummer bent under a drum of rounds,
and a stoker that carries two cannons on its shoulders.

All are plain next to a full mech: two legs, two arms, a small head with one slit for an eye, and a few large flat plates.
What tells them apart from far off is the gun, the shoulders and the stance.

They are drawn as tall as a full mech, with their legs straight, and made smaller by `SIZE`. How they move is in
crates/mech-app/src/light.rs, and light/land.rs there has the joints below too, in meters.
"""

import math
from contextlib import contextmanager

from ammonite import hull
from kit import SLOT, V, Part, basis, mirrored, rect_ring
from mathutils import Vector


class Frame:
    """The joints of one, before `size`: the heights of hips, knees and ankles, and how far a hip is to the side. `lift` is how
    much higher its upper body is than where it is drawn, and `gun` and `extra` are where the pieces it carries turn."""

    def __init__(self, size, hips, knee, ankle, side, lift, gun, extra=None):
        self.size, self.hips, self.knee, self.ankle, self.side, self.lift = size, hips, knee, ankle, side, lift
        self.gun, self.extra = V(*gun), extra and V(*extra)

    def above(self, at):
        return (Vector(at) + V(0, 0, self.lift)) * self.size


FRAMES = {
    "lancer": Frame(0.72, 9.4, 5.5, 1.5, 1.45, 0.4, (2.9, 0.4, 10.2)),
    "drummer": Frame(0.74, 9.0, 5.3, 1.6, 1.9, 0.8, (1.9, 1.6, 9.3), (0, -2.6, 13.6)),
    "stoker": Frame(0.84, 8.4, 5.0, 1.9, 2.3, 0.8, (0, -0.4, 15.3)),
}


@contextmanager
def turned(p, pivot, rot):
    with p.at(pivot, rot), p.at(-Vector(pivot)):
        yield


def slab(p, a, b, rings, mat, up=(0, 1, 0), **more):
    """A few large plates round the line from a to b. Each ring: how far along, width, front, back, corner."""
    hull(p, a, b, rings, mat, up=up, size=4.0, h=0.09, extra=0.0, **more)


def bearing(p, a, b, r, mat="frame"):
    a, b = Vector(a), Vector(b)
    long = (b - a).length
    p.lathe(a, b, [(0, r * 0.35, "steel"), (0.03, r * 0.7, "steel"), (0.05, r * 0.78, "dark"), (0.1, r, mat), (long - 0.1, r, mat), (long - 0.05, r * 0.78, "dark"), (long - 0.03, r * 0.7, "steel"), (long, r * 0.35, "steel")], mat, 14)


# Legs ------------------------------------------------------------------------------------------
def leg(p, frame, w, flare, piece):
    """One piece of the right leg, straight down."""
    x, hip, knee, ankle = frame.side, frame.hips, frame.knee, frame.ankle
    if piece == "thigh":
        bearing(p, (x - 0.85 * w, 0, hip), (x + 0.7 * w, 0, hip), 0.82 * w)
        p.cyl((x, 0, knee), (x, 0, hip), 0.45 * w, "frame", 10)
        slab(p, (x, 0, hip - 0.35), (x, 0, knee + 0.45), [(0, 1.75 * w, 0.95 * w, 0.9 * w, 0.3), (0.6, 1.6 * w, 0.9 * w, 0.8 * w, 0.28), (1, 1.3 * w, 0.72 * w, 0.62 * w, 0.2)], "dark")
        # One plate down the outside.
        slab(p, (x + 0.8 * w, 0, hip + 0.35), (x + 0.68 * w, 0, knee + 1.3), [(0, 1.0 * w, 0.16, 0.2, 0.1), (0.45, 1.35 * w, 0.22, 0.2, 0.18), (1, 0.8 * w, 0.14, 0.2, 0.1)], "armor", up=(1, 0, 0))
    elif piece == "shin":
        bearing(p, (x - 0.82 * w, 0, knee), (x + 0.82 * w, 0, knee), 0.72 * w)
        p.cyl((x, 0, ankle - 0.1), (x, 0, knee), 0.4 * w, "frame", 10)
        long = knee - ankle
        # A boot, with a dark band above the ankle.
        slab(p, (x, 0, ankle - 0.15), (x, 0, knee - 0.12 * long), [(0, 2.05 * w * flare, 0.95 * w * flare, 1.05 * w * flare, 0.35), (0.2, 1.98 * w * flare, 0.93 * w * flare, 1.06 * w * flare, 0.34), (0.58, 1.75 * w, 0.88 * w, 1.05 * w, 0.32), (1, 1.35 * w, 0.72 * w, 0.72 * w, 0.25)],
             "armor", mats={(0, i): "accent" for i in range(8)})
        # The knee: a pointed plate that stands off it.
        slab(p, (x, 0.82 * w, knee - 1.05 * w), (x, 0.8 * w, knee + 1.0 * w), [(0, 0.75 * w, 0.18, 0.25, 0.12), (0.5, 1.4 * w, 0.36, 0.3, 0.2), (1, 0.85 * w, 0.14, 0.25, 0.12)], "accent")
        # A plate down the calf.
        slab(p, (x, -1.0 * w * flare, ankle + 0.75), (x, -0.86 * w, knee - 0.85), [(0, 1.0 * w, 0.16, 0.2, 0.12), (0.6, 0.9 * w, 0.24, 0.2, 0.12), (1, 0.6 * w, 0.12, 0.2, 0.1)], "dark", up=(0, -1, 0))
    else:
        bearing(p, (x - 0.7 * w, 0, ankle), (x + 0.7 * w, 0, ankle), 0.5 * w)
        tall = ankle / (1.35 * w)
        p.loft([rect_ring(1.9 * w, 1.6 * w, 2.0 * w, -1.25 * w, 0.35 * w, 0, x), rect_ring(1.95 * w, 1.65 * w, 2.05 * w, -1.25 * w, 0.35 * w, 0.35 * w * tall, x), rect_ring(1.25 * w, 1.3 * w, 0.75 * w, -0.9 * w, 0.25 * w, 1.2 * w * tall, x)], "dark")
        for s in (1, -1):
            p.box((x + s * 0.5 * w, 1.55 * w, 0.42 * w * tall), (0.82 * w, 1.7 * w, 0.78 * w * tall), "bone", 0.12, taper=(0.85, 0.55), shift=(0, -0.3 * w))
        p.box((x, -1.2 * w, 0.5 * w * tall), (1.0 * w, 0.8 * w, 0.9 * w * tall), "steel", 0.12, taper=(0.8, 0.7), shift=(0, 0.12))


# Upper bodies ----------------------------------------------------------------------------------
def pelvis(p, z, w=1.0):
    p.box((0, 0, z), (2.7 * w, 1.9 * w, 1.6 * w), "dark", 0.3 * w, taper=(1.15, 1))
    slab(p, (0, 1.0 * w, z - 1.35 * w), (0, 1.05 * w, z + 0.75 * w), [(0, 0.7 * w, 0.15, 0.2, 0.1), (0.5, 1.2 * w, 0.25, 0.25, 0.15), (1, 1.1 * w, 0.15, 0.25, 0.12)], "armor")
    slab(p, (0, -1.0 * w, z - 1.2 * w), (0, -1.05 * w, z + 0.75 * w), [(0, 0.9 * w, 0.2, 0.15, 0.1), (0.5, 1.4 * w, 0.25, 0.22, 0.15), (1, 1.2 * w, 0.25, 0.15, 0.12)], "dark")
    p.lathe((0, 0, z + 0.6 * w), (0, 0, z + 2.6 * w), [(0, 1.0 * w), (0.5 * w, 0.95 * w), (0.55 * w, 0.8 * w, "recess"), (0.7 * w, 0.95 * w), (1.2 * w, 0.95 * w), (1.25 * w, 0.8 * w, "recess"), (1.4 * w, 1.0 * w), (2.0 * w, 1.05 * w)], "frame", 16)


def chest(p, z0, z1, w0, w1, deep, plate="accent"):
    slab(p, (0, 0, z0), (0, -0.1, z1), [(0, w0, deep * 0.62, deep * 0.62, 0.3), (0.55, w1, deep, deep, 0.45), (1, w1 * 0.72, deep * 0.6, deep * 0.75, 0.35)], "armor")
    long = z1 - z0
    # The breastplate, and a bright line under the collar.
    slab(p, (0, deep * 0.76, z0 + long * 0.2), (0, deep * 0.8, z0 + long * 0.78), [(0, w0 * 0.62, 0.25, 0.3, 0.15), (0.6, w1 * 0.66, 0.42, 0.3, 0.2), (1, w1 * 0.5, 0.2, 0.3, 0.15)], plate)
    p.beam((-w1 * 0.26, deep * 0.72, z0 + long * 0.9), (w1 * 0.26, deep * 0.72, z0 + long * 0.9), 0.34, 0.3, "bone", 0.07, up=(0, 1, 0.4))


def head(p, at, w=1.0, wide=1.0, eyes=False):
    """A block with a lid over it, and between them one slit all the way across."""
    with p.at(at):
        if eyes:
            p.beam((-0.62 * w * wide, 0.8 * w, 0.76 * w), (0.62 * w * wide, 0.8 * w, 0.76 * w), 0.24 * w, 0.16 * w, "sensor", 0.03, up=(0, 0, 1))
            return
        p.cyl((0, 0, -0.7), (0, 0, 0.2), 0.45 * w, "frame", 12)
        p.box((0, 0.05, 0.42 * w), (1.35 * w * wide, 1.45 * w, 0.85 * w), "dark", 0.2 * w, taper=(1.1, 1.05))
        p.box((0, 0.68 * w, 0.28 * w), (0.95 * w * wide, 0.4 * w, 0.62 * w), "bone", 0.1 * w)
        p.box((0, 0.0, 1.2 * w), (1.6 * w * wide, 1.85 * w, 0.62 * w), "armor", 0.18 * w, taper=(0.72, 0.68), shift=(0, -0.14 * w))


def arm(p, shoulder, elbow, wrist, w=1.0, face=None):
    shoulder, elbow, wrist = Vector(shoulder), Vector(elbow), Vector(wrist)
    out = V(1 if shoulder.x > 0 else -1, 0.2, 0.1) if face is None else Vector(face)
    bearing(p, shoulder - V(0.8 * w, 0, 0), shoulder + V(0.8 * w, 0, 0), 0.75 * w)
    p.cyl(shoulder, elbow, 0.4 * w, "frame", 10)
    p.cyl(elbow, wrist, 0.35 * w, "frame", 10)
    slab(p, shoulder.lerp(elbow, 0.1), shoulder.lerp(elbow, 0.85), [(0, 1.15 * w, 0.6 * w, 0.6 * w, 0.18), (1, 1.0 * w, 0.55 * w, 0.55 * w, 0.16)], "dark", up=out)
    bearing(p, elbow - V(0, 0.6 * w, 0), elbow + V(0, 0.6 * w, 0), 0.6 * w)
    slab(p, elbow.lerp(wrist, 0.08), wrist, [(0, 1.2 * w, 0.62 * w, 0.62 * w, 0.2), (0.4, 1.6 * w, 0.82 * w, 0.78 * w, 0.26), (0.72, 1.5 * w, 0.76 * w, 0.74 * w, 0.24), (1, 1.4 * w, 0.7 * w, 0.7 * w, 0.22)],
         "armor", up=out, mats={(2, i): "accent" for i in range(8)})
    way = (wrist - elbow).normalized()
    p.beam(wrist, wrist + way * 1.15 * w, 0.95 * w, 1.05 * w, "frame", 0.15 * w, up=out)


def pad(p, at, tip, w, mat, up, thick=0.42):
    slab(p, at, tip, [(0, w * 0.75, thick * 0.7, thick, 0.2), (0.4, w, thick, thick, 0.25), (1, w * 0.8, thick * 0.5, thick, 0.2)], mat, up=up)


def thruster(p, at, way, r, long):
    at, way = Vector(at), Vector(way).normalized()
    p.lathe(at, at + way * long, [(0, r * 0.85, "frame"), (long * 0.3, r, "steel"), (long * 0.4, r * 0.95, "burnt"), (long * 0.95, r * 0.82, "burnt"), (long, r * 0.74, "burnt"), (long * 0.6, r * 0.6, "recess"), (long * 0.5, r * 0.2, "recess")], "burnt", 14)


def cannon(p, start, long, r, steps):
    """A heavy barrel straight ahead in armored sleeves, each narrower than the last, with a small dark bore. It never widens."""
    start = Vector(start)
    profile = [(0, r * 0.8, "steel"), (0.02, r, "armor")]
    for i in range(steps):
        a, b, now = i / steps * long, (i + 1) / steps * long, r * (1 - 0.13 * i)
        mat = "armor" if i == 0 else "dark" if i % 2 else "accent"
        profile += [(a + 0.05, now, mat), (b - 0.3, now * 0.97, mat), (b - 0.24, now * 0.82, "steel"), (b - 0.02, now * 0.82, "steel")]
    tip = profile[-1][1]
    # The end is a thick ring of steel round the bore.
    profile += [(long, tip, "steel"), (long + 0.55, tip * 0.95, "steel"), (long + 0.65, tip * 0.82, "steel"), (long + 0.65, tip * 0.42, "recess"), (long + 0.05, tip * 0.36, "recess"), (long + 0.02, 0.02, "recess")]
    p.lathe(start, start + V(0, 1, 0) * long, profile, "steel", 16)


def charge(p, start, long, r, steps):
    """What lights up down in the bore of such a cannon as it is about to fire."""
    x, y, z = start
    tip = r * (1 - 0.13 * (steps - 1)) * 0.82
    p.lathe((x, y + long + 0.12, z), (x, y + long + 0.3, z), [(0, tip * 0.36, "sensor"), (0.18, tip * 0.34, "sensor"), (0.18, 0.02, "sensor")], "sensor", 12)


# The lancer ------------------------------------------------------------------------------------
def lancer(p, eyes=False):
    with turned(p, (0, 0, 11), (-6, 0, -16)):
        head(p, (0, 0.3, 15.45), 1.0, eyes=eyes)
        if eyes:
            return
        chest(p, 11.3, 15.2, 2.5, 3.9, 1.45)
        pad(p, (2.2, 0, 16.0), (4.3, 0, 13.6), 2.5, "accent", (1, 0, 0.8))
        pad(p, (-2.2, 0.1, 16.1), (-4.5, 0.2, 12.7), 3.3, "accent", (-1, 0, 0.7))
        p.beam((-2.5, 1.45, 15.7), (-4.35, 1.35, 12.9), 0.35, 0.4, "bone", 0.08, up=(-1, 0, 0.7))
        p.box((0, -1.9, 13.6), (2.5, 1.3, 2.6), "dark", 0.25)
        for s in (1, -1):
            thruster(p, (s * 0.65, -2.1, 12.5), (s * 0.1, -0.5, -1), 0.62, 1.4)
    pelvis(p, 9.5, 0.95)
    # The right hand has the grip, and the left one holds it up further ahead.
    arm(p, (2.4, -0.7, 14.5), (3.9, -2.0, 11.9), (3.1, -0.3, 10.6))
    arm(p, (-2.45, 0.75, 14.5), (-2.3, 2.6, 11.6), (1.4, 3.4, 10.3))


LANCE = ((2.9, 4.2, 10.2), 5.1, 0.58, 4)


def lancer_gun(p):
    x, _, z = FRAMES["lancer"].gun
    # The housing that balances it, a lighter one round its middle, and then the barrel.
    slab(p, (x, -4.4, z), (x, 1.5, z), [(0, 1.0, 0.6, 0.6, 0.3), (0.2, 1.75, 0.98, 0.9, 0.45), (0.85, 1.75, 0.98, 0.9, 0.45), (1, 1.2, 0.7, 0.7, 0.3)], "armor", up=(0, 0, 1))
    slab(p, (x, 1.3, z), (x, 4.4, z), [(0, 1.55, 0.98, 0.78, 0.35), (0.35, 1.55, 0.98, 0.78, 0.35), (1, 1.15, 0.65, 0.6, 0.25)], "bone", up=(0, 0, 1))
    cannon(p, *LANCE)
    for y in (-3.2, -2.5, -1.8):
        p.box((x, y, z + 0.98), (1.0, 0.34, 0.26), "dark", 0.06)
    p.beam((x, -0.6, z + 1.05), (x, 1.2, z + 1.05), 0.5, 0.4, "accent", 0.08, up=(0, 0, 1))
    p.beam((x, 0.2, z - 0.5), (x, 0.0, z - 1.6), 0.5, 0.7, "frame", 0.1, up=(0, 1, 0))


# The drummer -----------------------------------------------------------------------------------
def drummer(p, eyes=False):
    with turned(p, (0, 0, 10), (-15, 0, 0)):
        head(p, (0, 0.95, 14.3), 0.95, wide=1.1, eyes=eyes)
        if eyes:
            return
        chest(p, 10.3, 14.2, 3.1, 4.7, 1.7, plate="accent")
        p.box((0, -2.0, 12.4), (3.0, 1.5, 2.6), "dark", 0.25)
        for s in (1, -1):
            pad(p, (s * 2.7, 0, 14.9), (s * 5.0, 0.2, 12.9), 2.7, "armor", (s, 0, 1.0))
            p.beam((s * 4.75, -0.9, 13.45), (s * 4.75, 1.25, 13.45), 0.3, 0.34, "bone", 0.07, up=(s, 0, 1))
    pelvis(p, 8.5, 1.15)
    arm(p, (2.95, 1.0, 13.3), (4.4, 0.6, 10.6), (2.9, 2.0, 9.6), 1.12)
    arm(p, (-2.95, 1.0, 13.3), (-3.6, 2.9, 10.8), (0.3, 4.3, 9.6), 1.12)
    # The belt, from the drum over its shoulder and down into the gun.
    way = [V(1.2, -0.7, 16.7), V(3.3, 1.6, 15.9), V(3.8, 3.2, 12.4), V(2.5, 1.9, 10.3)]
    for i in range(16):
        t = i / 15 * 3
        j = min(2, int(t))
        at, along = way[j].lerp(way[j + 1], t - j), (way[j + 1] - way[j]).normalized()
        p.beam(at - V(0.5, 0, 0), at + V(0.5, 0, 0), 0.4, 0.32, "steel" if i % 2 else "bone", 0.05, up=along)


def drum(p):
    """It stands behind the head, and is as tall as the whole upper body."""
    c, r = V(0, -2.75, 14.5), 3.0
    p.lathe(c - V(2, 0, 0), c + V(2, 0, 0), [(0, r * 0.3, "steel"), (0.02, r * 0.8, "dark"), (0, r * 0.95, "accent"), (0.12, r, "accent"), (0.8, r, "accent"), (0.85, r * 0.94, "armor"), (3.15, r * 0.94, "armor"), (3.2, r, "accent"), (3.88, r, "accent"), (4.0, r * 0.95, "dark"), (3.98, r * 0.8, "dark"), (4.0, r * 0.3, "steel")], "armor", 22)
    for s in (1, -1):
        p.cyl(c + V(s * 1.9, 0, 0), c + V(s * 2.3, 0, 0), 0.7, "steel", 12)
        for i in range(5):
            t = math.tau * i / 5 + 0.3
            at = c + V(s * 1.95, r * 0.58 * math.cos(t), r * 0.58 * math.sin(t))
            p.cyl(at, at + V(s * 0.2, 0, 0), 0.45, "bone", 10)
    p.beam(c + V(0, 1.6, -2.4), c + V(0, 2.4, -1.6), 2.4, 1.2, "frame", 0.2, up=(0, 0, 1))


def drummer_gun(p):
    x, _, z = FRAMES["drummer"].gun
    p.beam((x, -1.0, z), (x, 3.0, z), 1.75, 1.95, "dark", 0.25, up=(0, 0, 1))
    slab(p, (x, -0.6, z + 0.95), (x, 2.4, z + 0.95), [(0, 1.5, 0.3, 0.3, 0.12), (0.7, 1.9, 0.36, 0.3, 0.15), (1, 1.5, 0.25, 0.3, 0.12)], "accent", up=(0, 0, 1))
    p.box((x + 1.0, 0.9, z), (0.5, 1.6, 1.2), "steel", 0.1)
    # Six barrels in three rings.
    for i in range(6):
        t = math.tau * i / 6
        at = V(x + 0.52 * math.cos(t), 2.8, z + 0.52 * math.sin(t))
        p.cyl(at, at + V(0, 5.2, 0), 0.23, "steel", 8)
    for y, r in ((3.0, 0.98), (4.9, 0.92), (7.3, 0.86)):
        p.lathe((x, y, z), (x, y + 0.42, z), [(0, r * 0.7), (0.05, r), (0.37, r), (0.42, r * 0.7)], "dark", 16)
    p.cyl((x, 2.8, z), (x, 7.7, z), 0.2, "frame", 8)


# The stoker ------------------------------------------------------------------------------------
def stoker(p, eyes=False):
    with turned(p, (0, 0, 9), (-4, 0, 0)):
        head(p, (0, 0.9, 13.9), 1.05, wide=1.15, eyes=eyes)
        if eyes:
            return
        chest(p, 9.9, 14.0, 4.0, 5.6, 2.1)
        # The yoke that carries the guns.
        p.beam((-3.6, -0.6, 13.6), (3.6, -0.6, 13.6), 1.5, 1.5, "frame", 0.25)
        p.box((0, -2.2, 12.0), (3.6, 1.4, 3.0), "dark", 0.3)
        for s in (1, -1):
            arm(p, (s * 3.5, 0.1, 12.3), (s * 5.0, 0.2, 9.6), (s * 4.7, 2.2, 7.4), 1.42)
            # What a gun turns in.
            p.box((s * 3.75, -0.5, 13.95), (2.0, 3.0, 1.3), "dark", 0.2)
            for z in (11.2, 12.0, 12.8):
                p.box((s * 0.85, -2.95, z), (1.2, 0.3, 0.4), "steel", 0.08)
    pelvis(p, 7.9, 1.45)


CANNON = ((2.5, 15.3), 3.9, 1.0, 3)


def stoker_guns(p):
    """Two square cannons, closed all round, that turn on the yoke together."""
    for s in (1, -1):
        x, z = s * 3.75, 15.3
        bearing(p, (x - 1.65, -0.4, z), (x + 1.65, -0.4, z), 0.95)
        slab(p, (x, -5.2, z), (x, 2.8, z), [(0, 1.9, 1.2, 1.1, 0.5), (0.12, 2.75, 1.6, 1.4, 0.5), (0.62, 2.75, 1.6, 1.4, 0.5), (1, 2.15, 1.15, 1.15, 0.45)], "armor", up=(0, 0, 1))
        cannon(p, (x, *CANNON[0]), *CANNON[1:])
        for y in (-3.6, -2.7, -1.8):
            p.box((x, y, z + 1.58), (1.9, 0.44, 0.36), "dark", 0.08)
            p.box((x + s * 1.4, y, z + 0.1), (0.32, 0.44, 1.6), "dark", 0.08)
        p.beam((x, -0.9, z + 1.55), (x, 1.6, z + 1.3), 0.9, 0.35, "accent", 0.1, up=(0, 0, 1))
        p.box((x, -5.3, z), (1.3, 0.5, 1.4), "steel", 0.12)


def lancer_charge(p):
    charge(p, *LANCE)


def stoker_charge(p):
    for s in (1, -1):
        charge(p, (s * 3.75, *CANNON[0]), *CANNON[1:])


CHARGES = {"lancer": lancer_charge, "stoker": stoker_charge}
BODIES = {"lancer": (lancer, lancer_gun, 1.0, 1.0), "drummer": (drummer, drummer_gun, 1.12, 1.0), "stoker": (stoker, stoker_guns, 1.42, 1.12)}


def build_parts():
    parts = []
    for kind, (body, gun, thick, flare) in BODIES.items():
        frame = FRAMES[kind]
        size = (frame.size,) * 3

        def one(name, pivot, build):
            part = Part(f"{kind}_{name}", pivot)
            with part.at(scale=size), part.at((0, 0, frame.lift)):
                build(part)
            part.finish()
            parts.append(part)

        waist = V(0, 0, frame.hips * frame.size)
        one("hull", waist, body)
        one("eyes", waist, lambda part: body(part, eyes=True))
        one("gun", frame.above(frame.gun), gun)
        if kind in CHARGES:
            one("charge", frame.above(frame.gun), CHARGES[kind])
        if frame.extra:
            one("extra", frame.above(frame.extra), drum)
        for side, letter in ((1, "R"), (-1, "L")):
            for piece, height in (("thigh", frame.hips), ("shin", frame.knee), ("foot", frame.ankle)):
                def build(part, piece=piece):
                    with part.at(scale=size):
                        leg(part, frame, thick, flare, piece)
                parts.append(mirrored(build, f"{kind}_{piece}_{letter}", V(frame.side, 0, height) * frame.size, None, side))
    # The gaps between plates are painted like the rest, so that all of a piece is drawn in one go.
    for part in parts:
        part.m = [SLOT["dark"] if m == SLOT["recess"] else m for m in part.m]
    return parts


def seen_together(parts):
    """For the shade where they meet."""
    return [[p for p in parts if p.name.startswith(kind)] for kind in BODIES]


def joints():
    """What light/land.rs has to say about each, in meters, with y up and ahead of it at -z."""
    for kind, f in FRAMES.items():
        s = f.size
        turns = lambda at: at and tuple(round(c, 3) for c in (f.above(at).x, f.above(at).z, -f.above(at).y))
        print(f"{kind}: hips {f.hips * s:.3f} hip {f.side * s:.3f} thigh {(f.hips - f.knee) * s:.3f} shin {(f.knee - f.ankle) * s:.3f} ankle {f.ankle * s:.3f} gun {turns(f.gun)} extra {turns(f.extra)}")
