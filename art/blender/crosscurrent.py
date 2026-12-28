"""Crosscurrent: a beam cannon in each hand. They fire apart, one after the other, or meet in one stream.

Lean, in dusky violet with pale blades of bone at its knees and down its chest. Its head is a hammer, far wider than it is
deep, with one slit from end to end. The guns are deep and flat like the fins of a ray and hang from a grip on their back.
On each hip hangs the tank that feeds the gun on that side: full it is bright, after a shot it fills again, and after both
guns together the two of them are dark. The doors on the guns stand open then, and what is behind them glows with heat.

The pieces are called by their items in crates/mech-sim/src/parts.rs: `crosscurrent_gun` is both guns, and the rest is
`crosscurrent_head`, `_torso`, `_arms`, `_legs` (with the tanks) and `_engines`. Its joints are where the standard mech has
them, so any of these fits on any other mech.
"""

import math
import random

from mathutils import Vector
from mathutils.bvhtree import BVHTree

import mech
from ammonite import both
from kit import Part, V, basis, mirrored
from plates import blade, hand as plated_hand, shell, tasset

ARM = V(4.05, -0.1, 13.0)
SIDE = V(1.3, -2.55, 13.4)      # an engine: it hangs straight down from here, and the stance slants it
PETALS, RING, LIP = 8, 0.86, -3.35
TANK = V(2.35, -0.85, 9.35)     # where a tank hangs from the hips
FIST = V(4.1, 0.5, 6.05)        # the middle of a fist, which holds the grip on a gun's back
BORE = -1.55                    # how far under that the middle of a gun is
CALM = dict(tech=0, lip=0.04)


def rivets(p, a, b, n, up, r=0.042):
    """A row of small bolts from a to b."""
    for k in range(n):
        p.bolt(Vector(a).lerp(Vector(b), (k + 0.5) / n), up, r)


def slots(p, a, b, n, wide, up, mat="dark", h=0.07, d=0.16):
    """A row of cooling slats from a to b, each `wide` across."""
    a, b, up = Vector(a), Vector(b), Vector(up).normalized()
    along = (b - a).normalized()
    side = along.cross(up).normalized()
    for k in range(n):
        q = a.lerp(b, k / max(1, n - 1))
        p.beam(q - side * wide / 2, q + side * wide / 2, h, d, mat, 0.015, up=(up + along * 0.6))


def on(p, start, toward):
    """Where a line from start first meets what is there so far, and which way that faces."""
    x = p.xf[-1]
    way = (x.to_3x3() @ Vector(toward)).normalized()
    at, n, _, _ = BVHTree.FromPolygons(p.v, p.f).ray_cast(x @ Vector(start), way)
    assert at is not None, (p.name, start)
    back = x.inverted()
    n = (back.to_3x3() @ (n if n.dot(way) < 0 else -n)).normalized()
    return back @ at, n


def hatch(p, at, n, up, w, h, mat="armor"):
    """A small door with a bolt in every corner."""
    with p.at(at, base=basis(n, up)):
        p.plate([V(-w / 2, -h / 2, 0), V(w / 2, -h / 2, 0), V(w / 2, h / 2, 0), V(-w / 2, h / 2, 0)], mat, 0.05, 0, 0.02)
        for x in (-1, 1):
            for y in (-1, 1):
                p.bolt((x * (w / 2 - 0.08), y * (h / 2 - 0.08), 0.05), (0, 0, 1), 0.035)


def jet(p, at, way, r):
    """A small engine: a ring, a throat and what glows in it."""
    at, way = Vector(at), Vector(way).normalized()
    p.lathe(at, at + way, [(-0.1, r * 0.7, "dark"), (0.05, r, "steel"), (0.4, r * 1.12, "steel"), (0.42, r * 1.02, "burnt"), (0.2, r * 0.72, "burnt"), (0.12, r * 0.6, "heat"), (0.1, r * 0.2, "heat")], "steel", 16)


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    shell(p, (0, 0, 7.5), (0, 0, 9.5), [(0, 0.7, 0.5, 0.6, 0.12), (0.4, 1.7, 0.82, 0.88, 0.18), (0.75, 2.5, 0.95, 0.98, 0.15), (1, 2.0, 0.8, 0.82, 0.1)], "dark")
    # A long keel in front, like the bow of a boat upside down.
    shell(p, (0, 0.92, 5.7), (0, 1.12, 9.5), [(0, 0.16, 0.06, 0.2, 0.05), (0.35, 0.72, 0.18, 0.3, 0.2), (0.8, 1.08, 0.24, 0.3, 0.26), (1, 0.8, 0.1, 0.3, 0.1)], "armor", rim="accent", tech=0, cuts=(0.62,))
    blade(p, [(0, 1.46, 7.6), (0, 1.62, 8.6), (0, 1.5, 9.3)], [(0, 0.06, 0.08), (0.5, 0.26, 0.16), (1, 0.08, 0.08)], "bone")
    for k in range(4):
        z = 9.35 + 0.19 * k
        p.lathe((0, 0, z), (0, 0, z + 0.17), [(0, 0.95), (0.04, 1.1), (0.13, 1.1), (0.17, 0.95)], "steel" if k == 1 else "frame", 20)
    shell(p, (0, -0.95, 7.3), (0, -1.05, 9.45), [(0, 0.5, 0.2, 0.2), (0.5, 1.2, 0.3, 0.35, 0, 0.12), (1, 1.0, 0.3, 0.25, 0, 0.05)], "armor", tech=0, rim="accent")

    def side(_):
        p.lathe((0.8, 0, 8.7), (1.7, 0, 8.7), [(0, 0.6, "recess"), (0.1, 0.74, "steel"), (0.3, 0.74), (0.36, 0.66, "recess"), (0.5, 0.66), (0.56, 0.74), (0.9, 0.7)], "frame", 20)
        p.pipe([(0.7, -0.85, 9.3), (1.3, -1.1, 8.9), (1.5, -0.7, 8.1)], 0.1, "recess", ribs=1)
        p.piston((0.65, 0.85, 9.1), (1.4, 0.75, 7.9), 0.1)
        # The arm that carries a tank, and the hose that feeds it from the reactor.
        p.beam((0.9, -0.5, 9.3), TANK + V(-0.1, 0.05, -0.05), 0.5, 0.5, "frame", 0.07)
        p.lathe(TANK + V(-0.32, 0, 0), TANK + V(0.12, 0, 0), [(0, 0.32, "recess"), (0.06, 0.4, "steel"), (0.2, 0.4), (0.25, 0.34, "recess"), (0.44, 0.38)], "frame", 18)
        p.pipe([(0.7, -1.05, 9.55), (1.35, -1.6, 9.75), (2.0, -1.45, 9.75), TANK + V(0.0, -0.4, 0.2)], 0.14, "recess", ribs=1)
    both(p, side)


def skirt_front(p):
    p.box((0.95, 0.92, 9.35), (0.65, 0.4, 0.3), "steel", 0.05)
    tasset(p, (0.98, 1.02, 9.5), (1.6, 1.55, 6.2), 0.85, 1.12, "armor", (0.4, 1, 0.1), rim="accent", thick=0.14, point=0.2, cuts=(0.4,))
    rivets(p, (0.86, 1.32, 8.95), (0.96, 1.42, 8.35), 4, (0.4, 1, 0.1))
    p.beam((1.42, 1.62, 7.7), (1.52, 1.7, 7.0), 0.16, 0.06, "bone", 0.02, up=(0.4, 1, 0.1))


def skirt_side(p):
    """The tank. It swings a little on its pivot, as something full does."""
    d = V(0.10, -0.12, -1).normalized()
    a = TANK + V(0.62, -0.25, 1.05)
    at = lambda t: a + d * t
    p.cyl(TANK + V(0.0, 0, 0), TANK + V(0.5, -0.15, 0), 0.26, "steel", 14)
    p.beam(TANK + V(0.35, -0.12, 0.2), at(1.0) + V(-0.1, 0, 0), 0.6, 0.7, "frame", 0.06)
    # Three cells between bands of armor. The light is in them.
    cell = lambda t, r, l: [(t, r, "steel"), (t + 0.05, r, "glow"), (t + l - 0.05, r, "glow"), (t + l, r, "steel")]
    profile = [(0, 0.26, "steel"), (0.1, 0.5, "armor"), (0.22, 0.62, "armor"), (0.86, 0.72, "armor"), (0.95, 0.68, "steel")]
    profile += cell(0.98, 0.55, 0.62) + [(1.62, 0.7, "armor"), (1.7, 0.75, "armor"), (1.98, 0.75, "armor"), (2.05, 0.7, "steel")]
    profile += cell(2.08, 0.54, 0.62) + [(2.72, 0.69, "armor"), (2.8, 0.73, "armor"), (3.06, 0.72, "armor"), (3.13, 0.66, "steel")]
    profile += cell(3.16, 0.5, 0.58) + [(3.76, 0.64, "armor"), (3.86, 0.67, "armor"), (4.3, 0.55, "armor"), (4.36, 0.5, "accent"), (4.52, 0.46, "accent"), (4.55, 0.4, "steel"), (5.0, 0.2, "steel"), (5.05, 0.05, "steel")]
    p.lathe(a, a + d, profile, "armor", 24)
    B = basis(d, (0, 1, 0))
    for k in range(4):
        # Rods that hold the bands together, a little off the glass.
        t = math.radians(45 + 90 * k)
        out = B @ V(math.sin(t), math.cos(t), 0)
        p.cyl(at(0.8) + out * 0.68, at(3.95) + out * 0.62, 0.06, "steel", 8)
        for q in (1.84, 2.93):
            p.box(at(q) + out * 0.74, (0.2, 0.2, 0.22), "dark", 0.03, rot=(0, 0, -math.degrees(math.atan2(out.x, out.y))))
    for k in range(8):
        t = 2 * math.pi * k / 8
        out = B @ V(math.sin(t), math.cos(t), 0)
        p.bolt(at(0.55) + out * 0.68, out, 0.045)
        p.bolt(at(4.05) + out * 0.62, out, 0.045)
    # The cap, and the coupling that the hose of the gun would be plugged into.
    p.cyl(at(-0.1), at(0.15), 0.34, "steel", 16)
    p.pipe([at(-0.05), at(-0.35) + V(0.1, 0.1, 0), at(-0.25) + V(0.3, 0.45, 0), at(0.35) + V(0.28, 0.66, 0)], 0.1, "recess", ribs=1)
    p.mark(at(0.55) + V(4, 0, 0), (-1, 0, 0), (0, 0, 1), 0.55, 0.2, "small")


def skirt_rear(p):
    p.box((0.85, -1.05, 9.35), (0.6, 0.35, 0.3), "steel", 0.05)
    tasset(p, (0.85, -1.05, 9.5), (1.25, -1.8, 6.1), 0.9, 1.05, "armor", (0.25, -1, 0.1), rim="accent", thick=0.13, point=0.2, cuts=(0.42,))
    p.piston((0.85, -0.85, 9.0), (1.0, -1.15, 7.6), 0.09)


def thigh(p):
    hip, knee = Vector(mech.HIP), Vector(mech.KNEE)
    n = lambda t: hip.lerp(knee, t)
    p.joint((1.0, 0, 8.7), (2.3, 0, 8.7), 0.78)
    p.cyl(hip, knee, 0.44, "frame", 14)
    shell(p, n(0.05), n(0.86), [(0, 1.45, 0.9, 0.8, 0.05), (0.3, 1.85, 1.05, 0.88, 0.14), (0.75, 1.45, 0.85, 0.68, 0.12), (1, 1.18, 0.66, 0.54, 0.05)], "dark", cuts=(0.28, 0.7))
    # A plate of armor over the front of it, and one down the outside with slats let into it.
    shell(p, n(0.1) + V(0.02, 0.72, 0), n(0.76) + V(0, 0.62, 0), [(0, 0.5, 0.2, 0.25, 0.08), (0.4, 1.2, 0.3, 0.3, 0.16), (1, 0.72, 0.16, 0.25, 0.1)], "armor", tech=0, rim="accent", cuts=(0.55,))
    shell(p, n(0.12) + V(0.72, -0.05, 0), n(0.8) + V(0.58, -0.05, 0), [(0, 0.5, 0.18, 0.2, 0.05), (0.35, 1.15, 0.26, 0.25, 0.08), (0.75, 0.95, 0.22, 0.25, 0.08), (1, 0.4, 0.12, 0.2, 0.03)], "armor", up=(1, 0, 0), tech=0)
    slots(p, n(0.32) + V(0.98, -0.05, 0), n(0.5) + V(0.94, -0.05, 0), 5, 0.62, (1, 0, 0))
    rivets(p, n(0.6) + V(0.88, 0.22, 0), n(0.72) + V(0.82, 0.18, 0), 3, (1, 0.1, 0))
    rivets(p, n(0.6) + V(0.88, -0.32, 0), n(0.72) + V(0.82, -0.28, 0), 3, (1, -0.1, 0))
    p.pipe([n(0.1) + V(-0.6, -0.5, 0), n(0.4) + V(-0.72, -0.72, 0), n(0.8) + V(-0.45, -0.6, 0)], 0.09, "recess", ribs=1)
    p.joint(knee - V(0.74, 0, 0), knee + V(0.74, 0, 0), 0.62)
    for s in (0.32, -0.32):
        p.piston(knee + V(s, -0.7, 1.6), knee + V(s, -0.62, 0.2), 0.12)


def shin(p):
    knee, ankle = Vector(mech.KNEE), Vector(mech.ANKLE)
    a, b = ankle.lerp(knee, 0.05), ankle.lerp(knee, 0.93)
    n = lambda t: a.lerp(b, t)
    shell(p, a, b, [(0, 1.32, 0.66, 0.78, 0.18, 0.05), (0.2, 1.08, 0.56, 0.66, 0.2, 0.05), (0.62, 1.66, 0.78, 1.18, 0.3, 0.1), (0.85, 1.6, 0.8, 1.0, 0.3, 0.08), (1, 1.25, 0.64, 0.64, 0.2, 0)], "armor", cuts=(0.2, 0.44))
    # The greave over it, split down the middle by the keel, and a fin on the outside of the calf.
    shell(p, n(0.13) + V(0, 0.68, 0), n(0.8) + V(0, 0.96, 0), [(0, 0.44, 0.16, 0.22, 0.09), (0.6, 0.94, 0.22, 0.32, 0.18), (1, 0.64, 0.1, 0.32, 0.1)], "armor", tech=0, rim="accent")
    shell(p, n(0.2) + V(0.6, -0.4, 0), n(1.06) + V(0.92, -0.62, 0), [(0, 0.3, 0.11, 0.2, 0.04), (0.45, 1.2, 0.16, 0.22, 0.08), (0.8, 1.08, 0.16, 0.22, 0.08), (1, 0.36, 0.07, 0.15, 0.02)], "dark", up=(1, -0.25, 0), tech=0.3, rim="accent")
    slots(p, n(0.5) + V(0.98, -0.5, 0), n(0.68) + V(1.05, -0.55, 0), 5, 0.55, (1, -0.25, 0), "burnt")
    hatch(p, n(0.34) + V(-0.66, 0.05, 0), (-1, 0, 0), (0, 0, 1), 0.5, 0.42)
    # The calf opens to the back round two small jets.
    slots(p, n(0.52) + V(0, -1.2, 0), n(0.82) + V(0, -1.12, 0), 5, 0.8, (0, -1, 0), "burnt", 0.08, 0.26)
    for s in (0.34, -0.34):
        jet(p, n(0.4) + V(s, -1.12, 0), (0, -0.45, -1), 0.29)
        p.piston(n(0.08) + V(s * 1.5, -0.7, 0), n(0.42) + V(s * 2.0, -0.82, 0), 0.09)
    p.pipe([n(0.02) + V(-0.4, -0.6, 0), n(0.25) + V(-0.62, -0.66, 0), n(0.5) + V(-0.78, -0.55, 0)], 0.07, "recess", ribs=1)
    # The knee: a long pale blade that stands over the thigh and reaches down half the greave.
    q = knee + V(0, 0.68, 0)
    shell(p, q + V(0, 0.12, -1.95), q + V(0, -0.1, 1.35), [(0, 0.12, 0.08, 0.12, 0.03), (0.3, 0.62, 0.24, 0.3, 0.16), (0.58, 1.16, 0.36, 0.34, 0.26), (0.72, 1.18, 0.36, 0.34, 0.28), (1, 0.4, 0.05, 0.2, 0.05)], "bone", rim="accent", tech=0, cuts=(0.52,))
    for s in (1, -1):
        p.cyl(knee + V(s * 0.72, 0, 0), knee + V(s * 0.94, 0, 0), 0.42, "armor", 20)
        p.cyl(knee + V(s * 0.9, 0, 0), knee + V(s * 1.0, 0, 0), 0.25, "steel", 16)
        for i in range(6):
            t = math.pi * i / 3
            p.bolt(knee + V(s * 0.94, 0.33 * math.cos(t), 0.33 * math.sin(t)), (s, 0, 0), 0.035)
    p.mark((6, -0.05, 2.55), (-1, 0, 0), (0, 0, 1), 0.6, 0.42, "number")


def foot(p):
    p.joint((1.45, -0.12, 1.15), (2.51, -0.12, 1.15), 0.5)
    shell(p, (1.98, -1.25, 0.44), (1.98, 1.42, 0.36), [(0, 0.8, 0.32, 0.4, 0, 0, 0.16), (0.5, 1.06, 0.42, 0.3, 0.05, 0, 0.2), (1, 1.3, 0.3, 0.3, 0.05, 0, 0.18)], "dark", up=(0, 0, 1))
    shell(p, (1.98, 0.3, 1.2), (1.98, 1.5, 0.66), [(0, 1.0, 0.24, 0.42, 0.14, 0, 0.16), (0.6, 1.34, 0.22, 0.4, 0.17, 0, 0.2), (1, 1.36, 0.16, 0.3, 0.13, 0, 0.18)], "armor", up=(0, 0.35, 1), rim="accent", tech=0)
    shell(p, (1.98, -1.02, 0.35), (1.98, -0.75, 1.65), [(0, 0.84, 0.32, 0.34, 0, 0.06, 0.16), (0.5, 0.78, 0.28, 0.42, 0, 0.14, 0.15), (1, 0.45, 0.14, 0.2, 0, 0.05, 0.1)], "armor", rim="accent")
    for s in (0.38, -0.38):
        p.piston((1.98 + s, -0.6, 0.72), (1.98 + s * 0.9, -0.42, 1.55), 0.08)


def toe(p):
    """Long, and pointed at the end."""
    p.cyl((1.45, 1.32, 0.42), (2.51, 1.32, 0.42), 0.25, "steel", 14)
    shell(p, (1.98, 1.36, 0.32), (1.98, 3.35, 0.18), [(0, 1.28, 0.36, 0.3, 0.12, 0, 0.18), (0.4, 1.12, 0.3, 0.2, 0.13, 0, 0.16), (0.85, 0.7, 0.16, 0.16, 0.08, 0, 0.1), (1, 0.26, 0.06, 0.13, 0.02, 0, 0.04)], "armor", up=(0, 0, 1), tech=0, cuts=(0.3,))
    shell(p, (1.98, 2.45, 0.42), (1.98, 3.42, 0.2), [(0, 0.5, 0.12, 0.2, 0.06), (0.5, 0.56, 0.12, 0.2, 0.08), (1, 0.2, 0.04, 0.1, 0.02)], "bone", up=(0, 0.2, 1), tech=0)


# Body ------------------------------------------------------------------------------------------
def torso(p):
    for k in range(6):
        z, r = 9.75 + 0.2 * k, 0.82 - 0.12 * math.sin(math.pi * (k + 0.5) / 6)
        with p.at(scale=(1.15, 0.88, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.17), [(0, r * 0.86, "recess"), (0.04, r), (0.13, r), (0.17, r * 0.86, "recess")], "steel" if k % 3 == 1 else "frame", 20)
    shell(p, (0, 0, 10.45), (0, -0.1, 14.05), [(0, 1.6, 0.8, 0.82), (0.35, 2.8, 1.05, 1.1), (0.8, 3.75, 1.08, 1.32), (1, 2.3, 0.6, 0.92)], "dark", steps=4)
    # A deep wedge of a chest, narrow at the waist and wide under the shoulders.
    shell(p, (0, 0.55, 10.4), (0, 0.44, 14.0), [(0, 0.7, 0.46, 0.3, 0.14), (0.3, 1.75, 0.76, 0.4, 0.3), (0.7, 3.3, 0.95, 0.5, 0.36), (0.88, 3.2, 0.72, 0.5, 0.3), (1, 2.1, 0.3, 0.5, 0.1)], "armor", cuts=(0.33, 0.72), steps=4, tech=0.3)
    # The long pale blade down the middle of it, with a lit seam in it.
    shell(p, (0, 1.28, 10.75), (0, 1.2, 13.75), [(0, 0.14, 0.14, 0.3, 0.05), (0.5, 0.78, 0.46, 0.4, 0.12), (0.72, 0.74, 0.56, 0.4, 0.12), (1, 0.4, 0.42, 0.3, 0.06)], "bone", tech=0, rim="accent", cuts=(0.46,))
    p.beam((0, 1.93, 12.45), (0, 1.88, 13.15), 0.1, 0.12, "sensor", 0.02, up=(0, 1, 0))

    def side(s):
        p.joint((1.4, -0.1, 13.0), (2.65, -0.1, 13.0), 0.8)
        # Ribs that show under the wedge.
        for k in range(5):
            z = 10.95 + 0.3 * k
            p.beam((0.82 + 0.2 * k, 0.82, z), (1.28 + 0.14 * k, 0.4, z + 0.05), 0.08, 0.2, "steel" if k == 2 else "dark", 0.02, up=(0, 0, 1))
        # On the breast a door and a row of bolts, under it a grille and a second leaf of armor.
        for at, w, h in (((0.92, 6, 13.25), 0.62, 0.4),):
            hatch(p, *on(p, at, (0, -1, 0)), (0, 0, 1), w, h)
        for k in range(5):
            at, n = on(p, (0.42 + 0.22 * k, 6, 12.86), (0, -1, 0))
            p.bolt(at, n, 0.042)
        at, n = on(p, (0.66, 6, 11.75), (0, -1, 0))
        with p.at(at, base=basis(n, (0.1, 0, 1))):
            p.plate([V(-0.24, -0.42, 0), V(0.2, -0.42, 0), V(0.36, 0.42, 0), V(-0.24, 0.42, 0)], "frame", 0.05, 0, 0.02)
            for k in range(5):
                p.beam((-0.18, -0.3 + 0.15 * k, 0.07), (0.18 + 0.03 * k, -0.3 + 0.15 * k, 0.07), 0.05, 0.1, "dark", 0.012, up=(0, -0.7, 1))
        at, n = on(p, (1.12, 6, 12.3), (0, -1, 0))
        with p.at(at, base=basis(n, (0, 0, 1))):
            p.plate([V(-0.2, -0.36, 0), V(0.14, -0.36, 0), V(0.4, 0.36, 0), V(-0.2, 0.36, 0)], "armor", 0.07, 0, 0.03)
            for q in ((-0.12, -0.28), (-0.12, 0.28), (0.26, 0.28)):
                p.bolt((*q, 0.07), (0, 0, 1), 0.035)
        # The collar.
        shell(p, (0.66, -0.15, 13.6), (0.98, -0.3, 14.65), [(0, 1.1, 0.9, 0.72), (0.65, 0.55, 0.75, 0.62), (1, 0.2, 0.4, 0.4)], "armor", up=(0.35, 1, 0), rim="accent", tech=0)
        p.piston((0.65, 0.9, 10.5), (1.75, 0.72, 12.3), 0.12)
        p.pipe([(1.0, -0.5, 9.9), (1.4, -0.75, 10.7), (1.7, -0.9, 11.6)], 0.13, "recess", ribs=1)
        p.pipe([(0.9, 0.35, 9.8), (1.25, 0.55, 10.5), (1.35, 0.6, 11.1)], 0.09, "recess", ribs=1)
        # What carries an engine.
        p.beam((0.7, -1.5, 13.0), SIDE + V(-0.1, 0.55, -0.25), 0.7, 0.8, "frame", 0.09)
        p.piston((0.8, -1.6, 11.6), SIDE + V(-0.35, 0.65, -0.8), 0.12)
        p.pipe([(0.45, -1.75, 13.6), (0.8, -2.2, 14.0), SIDE + V(-0.35, 0.4, 0.4)], 0.11, "recess", ribs=1)
        hatch(p, (1.86, -0.5, 11.85), (1, 0, -0.15), (0, 0, 1), 0.6, 0.5)
    both(p, side)
    p.cyl((0, 0, 13.6), (0, 0.1, 14.8), 0.42, "frame", 16)
    for s in (1, -1):
        p.pipe([(s * 0.35, 0.35, 13.8), (s * 0.46, 0.45, 14.25), (s * 0.28, 0.25, 14.8)], 0.08, "recess", ribs=1)
    # The back, with a spine of bone.
    shell(p, (0, -1.3, 10.5), (0, -1.3, 13.95), [(0, 1.2, 0.5, 0.35, 0, 0.06), (0.5, 2.5, 0.55, 0.5, 0, 0.16), (1, 1.7, 0.5, 0.3, 0, 0.06)], "armor", rim="accent", cuts=(0.5,))
    blade(p, [(0, -1.86, 11.1), (0, -2.12, 12.4), (0, -1.78, 13.7)], [(0, 0.12, 0.12), (0.5, 0.42, 0.3), (1, 0.12, 0.12)], "bone")
    p.mark((-0.95, 6, 13.55), (0, -1, 0), (0, 0, 1), 0.5, 0.3, "number")
    p.mark((0.62, -6, 11.3), (0, 1, 0), (0, 0, 1), 0.7, 0.2, "small")


def head(p):
    """A hammer: far wider than it is deep, with one slit from end to end."""
    with p.at((0, 0.12, 14.5)):
        p.lathe((0, 0, -0.35), (0, 0, 0.3), [(0, 0.4, "recess"), (0.2, 0.47, "frame"), (0.4, 0.4, "recess"), (0.65, 0.44)], "frame", 18)
        shell(p, (0, 0, 0.0), (0, 0, 0.95), [(0, 0.55, 0.38, 0.36, 0.1), (0.6, 0.8, 0.48, 0.5, 0.1), (1, 0.95, 0.52, 0.6, 0.1)], "dark", **CALM)
        # The jaw: a short keel under the slit.
        shell(p, (0, 0.22, -0.2), (0, 0.3, 0.68), [(0, 0.24, 0.2, 0.2, 0.06), (0.5, 0.52, 0.34, 0.25, 0.12), (1, 0.72, 0.36, 0.3, 0.1)], "bone", inside="bone", deep=0.0, **CALM)
        for s in (1, -1):
            # The wings above the slit and below it.
            shell(p, (0, 0.12, 1.12), (s * 1.95, -0.3, 1.16), [(0, 1.6, 0.44, 0.14), (0.45, 1.34, 0.38, 0.12), (0.86, 1.04, 0.27, 0.1), (1, 0.6, 0.12, 0.06)], "armor", up=(0, 0, 1), inside="armor", deep=0, rim="accent", **CALM)
            shell(p, (0, 0.1, 0.78), (s * 1.8, -0.3, 0.98), [(0, 1.42, 0.1, 0.34), (0.45, 1.2, 0.08, 0.28), (0.86, 0.94, 0.06, 0.2), (1, 0.55, 0.03, 0.1)], "armor", up=(0, 0, 1), inside="armor", deep=0, **CALM)
            # The end of the hammer: a round eye that looks out to the side.
            p.lathe((s * 1.72, -0.3, 1.05), (s * 2.02, -0.3, 1.05), [(0, 0.24, "dark"), (0.06, 0.3, "steel"), (0.2, 0.28, "steel"), (0.24, 0.18, "steel"), (0.25, 0.15, "sensor"), (0.28, 0.02, "sensor")], "steel", 16)
            for i in range(4):
                x = s * (0.55 + 0.27 * i)
                p.box((x, -0.6 + 0.12 * i, 1.44 - 0.035 * i), (0.1, 0.42, 0.12), "dark", 0.015, rot=(0, 0, s * 10))
            p.bolt((s * 1.35, 0.02, 1.44), (0, 0, 1), 0.045)
            p.pipe([(s * 0.2, -0.42, 0.7), (s * 0.34, -0.6, 0.25), (s * 0.3, -0.36, -0.3)], 0.06, "recess", ribs=1)
        # The slit, in eight straight pieces.
        n = 8
        for i in range(n):
            u0, u1 = -1 + 2 * i / n, -1 + 2 * (i + 1) / n
            a, b = V(u0 * 1.5, 0.76 - 0.5 * u0 * u0, 0.965), V(u1 * 1.5, 0.76 - 0.5 * u1 * u1, 0.965)
            p.beam(a, b, 0.09, 0.12, "sensor", 0.01, up=(0, 1, 0))
        # A low crest from the brow to the back.
        shell(p, (0, 0.88, 1.36), (0, -1.1, 1.46), [(0, 0.1, 0.05, 0.1), (0.4, 0.26, 0.26, 0.15, 0.06), (0.8, 0.22, 0.26, 0.15, 0.06), (1, 0.08, 0.05, 0.1)], "bone", up=(0, 0, 1), inside="bone", deep=0, **CALM)


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    p.joint((2.3, -0.1, 13.0), (4.45, -0.1, 13.0), 0.7)
    shell(p, (2.7, -0.1, 13.1), (4.5, -0.1, 13.0), [(0, 1.3, 0.5, 0.5), (0.5, 1.6, 0.55, 0.6), (1, 1.2, 0.4, 0.5)], "dark", up=(0, 0, 1), tech=0)
    # A long plate like a wing case, high at the neck and down to a point over the arm.
    a, b, up = V(1.75, -0.1, 14.55), V(5.0, -0.1, 12.35), V(0.56, 0, 0.83)
    shell(p, a, b, [(0, 1.5, 0.22, 0.45), (0.12, 1.85, 0.36, 0.5, 0.08), (0.42, 2.5, 0.5, 0.45, 0.16), (0.8, 1.7, 0.32, 0.4, 0.12), (1, 0.6, 0.1, 0.25, 0.03)], "armor", up=up, rim="accent", inside="dark", deep=0, cuts=(0.3, 0.66), steps=4, tech=0.35)
    # A second leaf on top of that, shorter, and the light at its end.
    shell(p, a.lerp(b, 0.06) + up * 0.52, a.lerp(b, 0.68) + up * 0.62, [(0, 0.7, 0.1, 0.25, 0.04), (0.45, 1.3, 0.2, 0.35, 0.1), (1, 0.3, 0.08, 0.3, 0.03)], "armor", up=up, tech=0, rim="bone", inside="dark", deep=0)
    along = (b - a).normalized()
    for s in (1, -1):
        rivets(p, a.lerp(b, 0.36) + V(0, s * 0.98, 0) + up * 0.2, a.lerp(b, 0.6) + V(0, s * 0.86, 0) + up * 0.2, 5, up + V(0, s * 0.5, 0))
        slots(p, a.lerp(b, 0.72) + V(0, s * 0.42, 0) + up * 0.4, a.lerp(b, 0.84) + V(0, s * 0.34, 0) + up * 0.33, 4, 0.36, up)
    p.pipe([(2.4, -0.8, 13.4), (3.1, -1.15, 13.4), (3.8, -0.8, 13.1)], 0.12, "recess", ribs=1)
    p.pipe([(2.4, 0.6, 13.3), (3.1, 0.9, 13.2), (3.8, 0.6, 13.0)], 0.1, "recess", ribs=1)
    p.mark((3.05, 8, 13.35), (0, -1, 0), (0, 0, 1), 0.7, 0.4, "number")


def upper_arm(p):
    elbow = Vector(mech.ELBOW)
    n = lambda t: ARM.lerp(elbow, t)
    p.cyl(ARM, elbow, 0.4, "frame", 14)
    shell(p, n(0.05), n(0.82), [(0, 1.15, 0.66, 0.66), (0.35, 1.35, 0.74, 0.72), (1, 1.02, 0.58, 0.58)], "dark", up=(1, 0.4, 0), cuts=(0.34, 0.7))
    shell(p, n(0.26) + V(0.6, 0.05, 0), n(0.8) + V(0.55, 0.05, 0), [(0, 0.5, 0.12, 0.2, 0.05), (0.5, 0.86, 0.18, 0.22, 0.08), (1, 0.36, 0.08, 0.2, 0.02)], "armor", up=(1, 0.1, 0), tech=0, rim="accent")
    p.joint(elbow - V(0, 0.72, 0), elbow + V(0, 0.72, 0), 0.58)
    p.piston(elbow + V(-0.55, 0.1, 0.2), elbow + V(-0.66, 0.1, 1.9), 0.12)
    p.pipe([n(0.3) + V(0.1, -0.7, 0), n(0.6) + V(0.2, -0.82, 0), n(0.95) + V(0.35, -0.6, 0)], 0.08, "recess", ribs=1)


def forearm(p):
    elbow, wrist = Vector(mech.ELBOW), Vector(mech.WRIST)
    along = lambda t: elbow.lerp(wrist, t)
    p.cyl(elbow, wrist, 0.36, "frame", 14)
    shell(p, along(0.04), along(0.94), [(0, 1.15, 0.66, 0.56, 0.1), (0.3, 1.6, 0.86, 0.72, 0.18), (0.8, 1.24, 0.68, 0.6, 0.15), (1, 1.42, 0.76, 0.7, 0.14)], "armor", up=(1, 0.15, 0), cuts=(0.24, 0.8), rim="accent")
    # A fin of bone back past the elbow.
    shell(p, along(0.72) + V(0.78, -0.05, 0), along(-0.22) + V(1.02, -0.18, 0), [(0, 0.3, 0.1, 0.2, 0.03), (0.4, 0.76, 0.16, 0.24, 0.08), (0.75, 0.7, 0.14, 0.2, 0.06), (1, 0.12, 0.05, 0.1, 0.02)], "bone", up=(1, 0.1, 0), tech=0, rim="accent")
    slots(p, along(0.32) + V(-0.68, 0, 0), along(0.62) + V(-0.62, 0, 0), 5, 0.62, (-1, 0, 0))
    for s in (1, -1):
        p.piston(along(0.7) + V(0, s * 0.52, 0), along(1.02) + V(0, s * 0.28, 0), 0.08)
        p.cyl(elbow + V(0, s * 0.7, 0), elbow + V(0, s * 0.88, 0), 0.4, "armor", 20)
        p.cyl(elbow + V(0, s * 0.84, 0), elbow + V(0, s * 0.94, 0), 0.2, "steel", 14)
        rivets(p, along(0.45) + V(0.5, s * 0.72, 0), along(0.7) + V(0.45, s * 0.6, 0), 4, (0.6, s, 0))
    p.lathe(along(0.9), along(1.04), [(0, 0.5, "dark"), (0.1, 0.57, "steel"), (0.28, 0.57, "steel"), (0.34, 0.45, "recess")], "steel", 22)
    p.mark((1, 0.02, 8.2), (1, 0, 0), (0, 0, 1), 0.6, 0.16, "small")


def hand(p):
    """A fist round a grip that runs ahead and back."""
    wrist = Vector(mech.WRIST)
    plated_hand(p, wrist + V(0, 0, -0.18), (0.0, 0.12, -1), (-1, 0.0, 0), 1.14, 68, back="armor")
    shell(p, wrist + V(0.48, 0.1, -0.3), wrist + V(0.52, 0.18, -1.2), [(0, 0.6, 0.1, 0.18, 0.04), (0.5, 0.95, 0.16, 0.2, 0.06), (1, 0.7, 0.1, 0.18, 0.03)], "armor", up=(1, 0, 0), tech=0, rim="accent")


# Engines ---------------------------------------------------------------------------------------
def engine(p):
    """Slim and long, with a glowing throat. Three fins run down the back of it."""
    with p.at(SIDE):
        p.joint((-0.9, 0.15, -0.25), (-0.35, 0.15, -0.25), 0.5)
        top = 1.45
        p.lathe((0, 0, top), (0, 0, LIP), [(0, 0.44, "recess"), (-0.12, 0.6, "steel"), (0.0, 0.74, "steel"), (0.18, 0.8, "steel"), (0.24, 0.84, "armor"), (0.9, 0.94, "armor"), (0.95, 0.88, "recess"), (1.05, 0.88, "recess"),
                                          (1.1, 0.97, "armor"), (1.75, 0.98, "armor"), (1.8, 1.03, "accent"), (2.15, 1.03, "accent"), (2.2, 0.96, "armor"), (2.95, 0.88, "armor"), (3.0, 0.74, "recess"), (3.12, 0.72, "steel"), (3.62, 0.7, "burnt"),
                                          (3.68, 0.78, "steel"), (3.86, 0.78, "steel"), (3.9, 0.7, "burnt"), (4.4, 0.74, "burnt"), (top - LIP, 0.8, "steel"), (top - LIP + 0.02, 0.72, "burnt"), (4.1, 0.6, "burnt"), (3.7, 0.4, "burnt"), (3.68, 0.34, "heat"), (3.66, 0.02)], "armor", 30)
        # The intake: a cone and struts in it.
        p.lathe((0, 0, top - 0.25), (0, 0, top + 0.35), [(0, 0.42, "frame"), (0.2, 0.36, "steel"), (0.6, 0.03, "steel")], "steel", 18)
        for i in range(6):
            t = 2 * math.pi * i / 6
            o = V(math.cos(t), math.sin(t), 0)
            p.beam(o * 0.3 + V(0, 0, top - 0.06), o * 0.72 + V(0, 0, top - 0.06), 0.06, 0.2, "steel", 0.01, up=(0, 0, 1))
        for i in range(10):
            t = 2 * math.pi * (i + 0.5) / 10
            o = V(math.cos(t), math.sin(t), 0)
            # Fuel lines and valves where the cowling ends.
            p.cyl(o * 0.8 + V(0, 0, -1.55), o * 0.76 + V(0, 0, -2.25), 0.055, "steel" if i % 2 else "recess", 8)
            p.bolt(o * 1.03 + V(0, 0, -0.52), o, 0.05)
            if i % 2:
                p.beam(o * 0.96 + V(0, 0, -0.85), o * 0.9 + V(0, 0, -1.4), 0.18, 0.06, "recess", 0.01, up=o)
        for i, t in enumerate((-90, -40, -140)):
            o = V(math.cos(math.radians(t)), math.sin(math.radians(t)), 0)
            blade(p, [o * 0.86 + V(0, 0, 1.0), o * 1.16 + V(0, 0, -0.1), o * 0.98 + V(0, 0, -1.9)], [(0, 0.08, 0.1), (0.45, 0.42 if i == 0 else 0.3, 0.14), (1, 0.06, 0.06)], "bone" if i == 0 else "dark", up=o.cross(V(0, 0, 1)))
        p.pipe([(-0.7, 0.5, 0.6), (-0.95, 0.3, 0.0), (-0.85, 0.2, -1.2), (-0.62, 0.1, -1.9)], 0.09, "recess", ribs=1)
        p.mark((5, -0.2, 0.0), (-1, 0, 0), (0, 0, 1), 0.7, 0.2, "code")


def petal_pivot(i):
    t = 2 * math.pi * (i + 0.5) / PETALS
    return SIDE + V(math.cos(t), math.sin(t), 0) * RING + V(0, 0, LIP + 0.12), math.degrees(t)


def petal(p, i):
    """One leaf of the exhaust. It opens and closes about its upper edge."""
    _, t = petal_pivot(i)
    with p.at(SIDE, (0, 0, t)):
        z = LIP + 0.12
        half = RING * math.tan(math.pi / PETALS)
        shell(p, (RING, 0, z + 0.1), (RING + 0.0, 0, z - 1.05), [(0, half * 1.86, 0.05, 0.05, 0, 0, 0.03), (0.55, half * 1.8, 0.05, 0.05, 0, 0, 0.03), (1, half * 1.0, 0.03, 0.04, 0, 0, 0.02)], "burnt", up=(1, 0, 0), tech=0, lip=0.02, inside="burnt")
        p.beam((RING + 0.07, 0, z - 0.05), (RING + 0.07, 0, z - 0.7), 0.14, 0.07, "steel", 0.02, up=(1, 0, 0))
        p.cyl((RING, -half * 0.7, z + 0.08), (RING, half * 0.7, z + 0.08), 0.055, "steel", 8)


# The guns --------------------------------------------------------------------------------------
# In the gun's own space: y runs ahead, z is up, and 0 is the middle of the bore under the fist.
def bore(y=0.0, x=0.0, z=0.0):
    return FIST + V(x, y, BORE + z)


FIN = [(0, 0.5, 0.34, 0.3), (0.08, 0.86, 0.62, 0.52), (0.3, 1.12, 0.78, 1.15), (0.56, 1.14, 0.8, 1.75), (0.74, 1.04, 0.76, 1.2), (0.9, 0.94, 0.7, 0.78), (1, 0.86, 0.62, 0.62)]
REAR, FRONT = -2.7, 4.3


def gun(p):
    """Deep and flat, like the fin of a ray: thin from above and wide from the side."""
    # The grip, and the two posts that carry it.
    p.cyl(FIST + V(0, -0.75, 0), FIST + V(0, 0.75, 0), 0.17, "recess", 12)
    for y in (-0.92, 0.92):
        p.beam(FIST + V(0, y, 0.12), FIST + V(0, y * 1.12, -0.95), 0.34, 0.36, "steel", 0.05, up=(0, 1, 0))
        p.cyl(FIST + V(-0.24, y, 0), FIST + V(0.24, y, 0), 0.17, "dark", 12)
    p.beam(FIST + V(0, 0.42, -0.24), FIST + V(0, 0.36, -0.52), 0.12, 0.14, "steel", 0.02)
    # The body: iron inside, plates over the sides. The doors lie in the gap between those.
    shell(p, bore(REAR), bore(FRONT), FIN, "armor", up=(0, 0, 1), cuts=(0.2, 0.52, 0.82), rim="accent", steps=4, tech=0.25)
    # The keel under it, in bone, where the belly is deepest.
    blade(p, [bore(-1.5, z=-0.86), bore(-0.1, z=-1.38), bore(1.2, z=-1.78), bore(2.3, z=-1.4), bore(3.5, z=-0.88)], [(0, 0.08, 0.14), (0.5, 0.36, 0.4), (1, 0.08, 0.14)], "bone", up=(1, 0, 0), steps=3)
    for s in (1, -1):
        side = V(s, 0, 0)
        # The line of light along each flank shows how full it is.
        p.beam(bore(-0.7, s * 0.56, 0.36), bore(3.9, s * 0.47, 0.3), 0.3, 0.1, "dark", 0.03, up=side)
        p.beam(bore(-0.55, s * 0.62, 0.36), bore(3.75, s * 0.53, 0.3), 0.15, 0.08, "glow", 0.02, up=side)
        # The hollow that a door covers: slats that are red hot after the great blast.
        p.beam(bore(-0.45, s * 0.53, -0.45), bore(2.3, s * 0.54, -0.62), 0.92, 0.08, "recess", 0.02, up=side)
        for k in range(8):
            y = -0.3 + 0.35 * k
            p.beam(bore(y, s * 0.6, -0.05), bore(y + 0.1, s * 0.6, -0.95), 0.1, 0.1, "burnt", 0.015, up=side)
        # A brace at the back and one in front, bolted through.
        for y, h, w in ((-1.55, 0.62, 0.43), (2.95, 0.72, 0.5)):
            p.beam(bore(y, s * w, 0.55), bore(y + 0.12, s * w, -h), 0.34, 0.16, "steel", 0.04, up=side)
            for z in (0.4, -h + 0.2):
                p.bolt(bore(y + 0.06, s * (w + 0.09), z), side, 0.07)
        p.pipe([bore(-2.3, s * 0.36, -0.2), bore(-1.9, s * 0.6, -0.5), bore(-1.2, s * 0.56, -0.95), bore(-0.6, s * 0.44, -1.1)], 0.1, "recess", ribs=1)
        rivets(p, bore(3.2, s * 0.5, -0.3), bore(4.05, s * 0.47, -0.3), 4, side)
    # On its back: a rail, a sight and cooling slats ahead of the grip.
    p.beam(bore(1.6, z=0.84), bore(4.0, z=0.74), 0.4, 0.22, "dark", 0.04, up=(0, 0, 1))
    slots(p, bore(1.75, z=0.98), bore(2.9, z=0.94), 7, 0.5, (0, 0, 1), "steel", 0.07, 0.14)
    p.cyl(bore(3.0, z=1.05), bore(3.7, z=1.03), 0.16, "dark", 14)
    p.cyl(bore(3.68, z=1.03), bore(3.74, z=1.03), 0.12, "sensor", 14)
    # The tail: the coupling of the hose, and two vents.
    p.lathe(bore(REAR + 0.15), bore(REAR - 0.55), [(0, 0.3, "steel"), (0.2, 0.34, "steel"), (0.25, 0.27, "recess"), (0.4, 0.27, "recess"), (0.44, 0.34, "steel"), (0.66, 0.3, "steel"), (0.7, 0.16, "recess")], "steel", 18)
    p.pipe([bore(REAR - 0.4), bore(REAR - 0.95, z=0.1), bore(REAR - 0.9, z=0.7), bore(REAR - 0.1, z=1.05), bore(REAR + 0.75, z=0.8)], 0.15, "recess", ribs=1)
    # What the muzzle slides in.
    p.lathe(bore(FRONT - 0.1), bore(FRONT + 1.0), [(0, 0.55, "dark"), (0.15, 0.62, "steel"), (0.3, 0.62, "steel"), (0.35, 0.46, "chrome"), (1.6, 0.44, "chrome")], "chrome", 22)
    p.mark(bore(3.4, 4, -0.05), (-1, 0, 0), (0, 0, 1), 0.8, 0.2, "stripes")
    p.mark(bore(0.6, 4, 0.62), (-1, 0, 0), (0, 0, 1), 0.9, 0.2, "code")


def ring8(w, h, y, x=0.0):
    """Eight points round the bore: a box, w and h from its middle, with its edges cut off."""
    k = min(w, h) * 0.34
    return [bore(y, x + a, b) for a, b in ((w - k, h), (w, h - k), (w, -h + k), (w - k, -h), (-w + k, -h), (-w, -h + k), (-w, h - k), (-w + k, h))]


def barrel(p):
    """The coil, and a solid nose that narrows to two jaws with an upright blade of light between them. There is no tube to look into.
    It is thrown back by a shot, and slides home again."""
    for i in range(3):
        y = FRONT + 0.36 + 0.46 * i
        p.lathe(bore(y), bore(y + 1), [(0, 0.5, "glow"), (0.13, 0.5, "glow"), (0.13, 0.7, "steel"), (0.18, 0.76, "steel"), (0.32, 0.76, "armor"), (0.38, 0.7, "steel"), (0.42, 0.5, "steel")], "steel", 26)
    for t in (45, 135, 225, 315):
        o = V(math.cos(math.radians(t)), 0, math.sin(math.radians(t)))
        p.cyl(bore(FRONT + 0.3, o.x * 0.68, o.z * 0.72), bore(FRONT + 1.9, o.x * 0.6, o.z * 0.82), 0.07, "dark", 8)
    m = FRONT + 1.62
    # How wide and how high it is, from its middle: from the coil to the root of the jaws, and to their ends.
    size = lambda y: (0.6 - 0.05 * y, 0.94 - 0.085 * y)
    band = lambda y, more: ring8(*(q + more for q in size(y)), m + y)
    p.loft([ring8(0.5, 0.78, m), band(0.08, 0), band(0.78, 0)], "armor", tint=0.5)
    p.loft([band(0.76, -0.05), band(0.86, -0.05)], "recess")
    p.loft([band(0.84, 0), band(0.87, 0.07), band(1.12, 0.07), band(1.16, 0)], "accent", tint=0.5)
    p.loft([band(1.14, -0.05), band(1.24, -0.05)], "recess")
    p.loft([band(1.22, 0), band(1.56, 0)], "armor", tint=0.5)
    root, tip, gap = 1.54, 2.95, 0.115
    for s in (1, -1):
        side = V(s, 0, 0)

        def jaw(y, less=0.0):
            w, h = (q - less for q in size(y))
            half = [(gap, h - 0.06), (w * 0.62, h - 0.02), (w, h * 0.62), (w, -h * 0.62), (w * 0.62, -h + 0.02), (gap, -h + 0.06)]
            return [bore(m + y, s * a, b) for a, b in half][::s]
        p.loft([jaw(root, 0.03), jaw(root + 0.06, 0.03), jaw(2.55), jaw(tip, 0.13)], "dark", tint=0.5)
        # A plate over each jaw with slats let into it, and what bolts it to the block.
        w = lambda y: size(y)[0]
        p.beam(bore(m + 1.72, s * (w(1.72) - 0.01)), bore(m + 2.5, s * (w(2.5) - 0.01)), 0.62, 0.07, "armor", 0.025, up=side)
        for k in range(4):
            y = 1.86 + 0.16 * k
            p.beam(bore(m + y, s * (w(y) + 0.03), -0.2), bore(m + y + 0.05, s * (w(y) + 0.03), 0.2), 0.05, 0.05, "burnt", 0.01, up=side)
        for z in (0.62, -0.62):
            p.beam(bore(m + 0.2, s * 0.56, z * 0.72), bore(m + 1.75, s * 0.5, z * 0.72), 0.13, 0.13, "steel", 0.03, up=side)
            for y in (0.3, 1.0, 1.65):
                p.bolt(bore(m + y, s * (0.65 - 0.05 * y), z * 0.72), side, 0.045)
        p.mark(bore(m + 0.45, s * 4, 0.02), (-s, 0, 0), (0, 0, 1), 0.44, 0.2, "small")
        # A pale ridge along the top and the bottom draws the line on from the body.
        z = lambda y: s * (size(y)[1] - 0.02)
        p.beam(bore(m + 0.1, z=z(0.1)), bore(m + 0.74, z=z(0.74)), 0.36, 0.1, "bone", 0.03, up=(0, 0, s))
    # What is between the jaws, and the blade of light. It stands a little behind their ends.
    h = lambda y: size(y)[1]
    p.loft([[bore(m + y, a * gap * 1.02, b * (h(y) - 0.14)) for a, b in ((1, 1), (1, -1), (-1, -1), (-1, 1))] for y in (root, 2.5)], "recess")
    p.loft([[bore(m + y, a * gap * 0.8, b * (h(y) - q)) for a, b in ((1, 1), (1, -1), (-1, -1), (-1, 1))] for y, q in ((root + 0.1, 0.09), (2.6, 0.09), (2.78, 0.26))], "glow")


DOOR = (0.0, 0.62, 0.02)     # the upper edge of a door, which it hangs from


def door(p, s):
    """The door over the slats in one flank. It stands open while a gun has nothing left."""
    side = V(s, 0, 0)
    shell(p, bore(-0.62, s * 0.64, -0.5), bore(2.5, s * 0.64, -0.66), [(0, 0.66, 0.07, 0.07, 0, 0, 0.04), (0.14, 0.98, 0.08, 0.07, 0, 0, 0.05), (0.8, 1.12, 0.08, 0.07, 0, 0, 0.05), (1, 0.62, 0.06, 0.07, 0, 0, 0.04)], "armor", up=side, tech=0, rim="accent", cuts=(0.5,), lip=0.03, inside="dark")
    # Its inner face is as hot as what it covers.
    p.beam(bore(-0.3, s * 0.555, -0.5), bore(2.2, s * 0.555, -0.64), 0.7, 0.05, "heat", 0.01, up=side)
    p.cyl(bore(-0.4, s * 0.68, 0.0), bore(2.2, s * 0.68, -0.1), 0.07, "steel", 10)
    for y in (0.1, 1.7):
        p.beam(bore(y, s * 0.74, -0.08), bore(y, s * 0.74, -0.75), 0.18, 0.06, "dark", 0.02, up=side)
        p.bolt(bore(y, s * 0.78, -0.66), side, 0.05)


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "crosscurrent_legs": [(skirt_front, (0.98, 1.05, 9.4), "pelvis"), (skirt_side, TANK, "pelvis"), (skirt_rear, (0.9, -1.1, 9.4), "pelvis"),
                          (thigh, mech.HIP, "pelvis"), (shin, mech.KNEE, "thigh"), (foot, mech.ANKLE, "shin"), (toe, mech.TOE, "foot")],
    "crosscurrent_arms": [(shoulder, mech.SHOULDER, "torso"), (upper_arm, ARM, "shoulder"), (forearm, mech.ELBOW, "upper_arm"), (hand, mech.WRIST, "forearm")],
    "crosscurrent_engines": [(engine, SIDE, "torso")],
    "crosscurrent_gun": [(gun, FIST, "hand"), (barrel, bore(FRONT), "gun")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part)
        part.finish()
        parts.append(part)

    one("crosscurrent_legs/pelvis", (0, 0, 9.0), None, pelvis)
    one("crosscurrent_torso/torso", (0, 0, 9.9), "pelvis", torso)
    one("crosscurrent_head/head", (0, 0.15, 14.4), "torso", head)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                if parent in own:
                    above = f"{item}/{parent}_{letter}"
                elif parent == "pelvis":
                    above = "crosscurrent_legs/pelvis"
                else:
                    above = "torso" if parent == "torso" else f"{parent}_{letter}"
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        for i in range(PETALS):
            parts.append(mirrored(lambda p, i=i: petal(p, i), f"crosscurrent_engines/petal{i}_{letter}", petal_pivot(i)[0], f"crosscurrent_engines/engine_{letter}", side))
        for i, s in enumerate((1, -1)):
            parts.append(mirrored(lambda p, s=s: door(p, s), f"crosscurrent_gun/door{i}_{letter}", bore(0.9, s * DOOR[1], DOOR[2]), f"crosscurrent_gun/gun_{letter}", side))
    return parts
