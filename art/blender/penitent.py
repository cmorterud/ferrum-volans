"""Penitent: a heavy figure in a coat of long iron plates, its head bowed, its hands folded. On its back hangs a sword as
long as it is tall, sealed in a case, and it has sworn not to draw that.

Dark umber iron, few and large plates that hang rather than stand off, worn bone where something is bound or locked. It has
no face: a band is locked across where the eyes would be, and parts when the vow is broken. The seals burst then, the case
opens, and the slab of a blade comes out with one thin line of heat in it.

The pieces are called by their items in crates/mech-sim/src/parts.rs: `vow` is the sword, the case and what holds them to a
back, and the head, torso, arms, legs, engines and shoulders are `cowl`, `sackcloth`, `penance`, `pilgrim`, `censer` and
`litany`. Its joints are where the standard mech has them, so any of these fits on any other mech.
"""

import math
import random

from mathutils import Vector

import mech
from ammonite import both
from kit import Part, V, basis, mirrored
from plates import hand as plated_hand, shell, tasset

ARM = V(4.05, -0.1, 13.0)
# The sword: the middle of the right hand's grip is its pivot, the blade points ahead and its edge up. How the arms carry
# it is in crates/mech-art/src/greatsword.rs, which has these numbers too.
GRIP = V(0, 0, 13.0)
ROOT, TIP, POMMEL = 1.75, 14.4, -3.3
# Where the engines hang, low on the back, and the way they blow.
SIDE = V(1.15, -1.75, 10.9)
NOZZLE = V(0.12, -0.42, -1).normalized()


def rivets(p, a, b, n, up, r=0.045):
    """A row of small bolts from a to b."""
    for k in range(n):
        p.bolt(Vector(a).lerp(Vector(b), (k + 0.5) / n), up, r)


def seal(p, at, normal, r=0.5, up=(0, 0, 1), lit=False):
    """A six-sided plate with a slot through it, bolted over whatever it keeps shut."""
    with p.at(at, base=basis(normal, up)):
        p.loft([[V(q * math.sin(math.radians(60 * i + 30)), q * math.cos(math.radians(60 * i + 30)), z) for i in range(6)]
                for z, q in ((-0.2, r), (0.16, r), (0.24, r * 0.86), (0.24, r * 0.66), (0.17, r * 0.62))], "bone", tint=0.5)
        p.box((0, 0, 0.18), (r * 0.2, r * 0.8, 0.1), "heat" if lit else "recess", 0.01)
        for i in range(6):
            t = math.radians(60 * i)
            p.bolt(V(math.sin(t), math.cos(t), 0) * r * 0.74 + V(0, 0, 0.22), (0, 0, 1), r * 0.06)


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    shell(p, (0, 0, 7.5), (0, 0, 9.5), [(0, 1.0, 0.55, 0.65, 0.1), (0.4, 2.1, 0.9, 0.95, 0.15), (0.75, 2.85, 1.0, 1.05, 0.12), (1, 2.3, 0.85, 0.9, 0.08)], "dark")
    for k in range(4):
        z = 9.35 + 0.19 * k
        p.lathe((0, 0, z), (0, 0, z + 0.17), [(0, 1.0), (0.04, 1.18), (0.13, 1.18), (0.17, 1.0)], "steel" if k == 1 else "frame", 26)
    # The girdle that all the long plates hang from: links of bone round the hips.
    n = 16
    for i in range(n):
        t = 2 * math.pi * (i + 0.5) / n
        out = V(math.sin(t), math.cos(t), 0)
        at = V(1.74 * out.x, 1.16 * out.y, 9.42)
        with p.at(at, base=basis(out, (0, 0, 1))):
            p.box((0, 0, 0), (0.5, 0.4, 0.22), "bone" if i % 2 else "steel", 0.05)
            p.bolt((0, 0, 0.11), (0, 0, 1), 0.07)

    def side(_):
        p.joint((0.85, 0, 8.7), (1.7, 0, 8.7), 0.76)
        p.pipe([(0.7, -0.85, 9.2), (1.35, -1.1, 8.9), (1.5, -0.7, 8.1)], 0.1, "recess", ribs=1)
        p.piston((0.65, 0.85, 9.1), (1.45, 0.75, 7.9), 0.1)
    both(p, side)


def lames(p, at, tip, w0, w1, up, n, rim=None, thick=0.13):
    """A long hanging plate made of a few, each lapped over the one below it."""
    at, tip = Vector(at), Vector(tip)
    out = Vector(up).normalized()
    for k in reversed(range(n)):
        a, b = k / n, min(1.0, (k + 1.22) / n)
        wa, wb = w0 + (w1 - w0) * a, w0 + (w1 - w0) * b
        lift = out * (0.055 * (n - 1 - k))
        if k == n - 1:
            tasset(p, at.lerp(tip, a) + lift, tip + lift, wa, wb, "armor", up, rim=rim, thick=thick, point=0.13)
        else:
            shell(p, at.lerp(tip, a) + lift, at.lerp(tip, b) + lift, [(0, wa, thick, thick, 0.03, 0, 0.08), (0.85, wb, thick, thick, 0.08, 0, 0.08), (1, wb * 0.94, thick * 0.7, thick, 0.06, 0, 0.08)], "armor", up=up, lip=0.05)
            side = (tip - at).normalized().cross(out)
            q = at.lerp(tip, b) + lift + out * (thick + 0.02) - (tip - at).normalized() * 0.2
            rivets(p, q - side * wb * 0.4, q + side * wb * 0.4, 5, out, 0.04)


def apron(p):
    """The one in front, down to the shins."""
    p.box((0, 1.1, 9.35), (0.8, 0.35, 0.3), "steel", 0.05)
    lames(p, (0, 1.24, 9.5), (0, 1.62, 3.5), 0.95, 1.4, (0, 1, 0.08), 3, rim="bone")
    # A strip of bone down it, with a seal at the end.
    p.beam((0, 1.53, 8.7), (0, 1.78, 4.9), 0.34, 0.1, "bone", 0.03, up=(0, 1, 0.08))
    for z in (8.3, 7.4, 6.5, 5.6):
        p.box((0, 1.62 + (8.7 - z) * 0.065, z), (0.16, 0.06, 0.34), "recess", 0.01)
    seal(p, (0, 1.79, 4.75), (0, 1, 0.08), 0.36)


def train(p):
    """The one behind."""
    p.box((0, -1.15, 9.35), (0.9, 0.35, 0.3), "steel", 0.05)
    lames(p, (0, -1.28, 9.5), (0, -2.0, 2.7), 1.1, 1.7, (0, -1, 0.1), 3, rim="bone")


def skirt_front(p):
    p.box((1.05, 0.95, 9.35), (0.7, 0.4, 0.3), "steel", 0.05)
    lames(p, (1.1, 1.0, 9.5), (1.75, 1.45, 4.5), 1.0, 1.45, (0.4, 1, 0.1), 2)


def skirt_side(p):
    p.box((1.95, 0, 9.3), (0.4, 1.0, 0.3), "steel", 0.05)
    lames(p, (1.85, 0, 9.55), (3.0, -0.15, 4.0), 1.35, 1.8, (1, 0, 0.2), 3)
    for y in (-0.45, 0.4):
        p.piston((1.8, y, 9.2), (2.25, y, 7.6), 0.09)


def skirt_rear(p):
    p.box((1.1, -0.95, 9.35), (0.7, 0.35, 0.3), "steel", 0.05)
    lames(p, (1.2, -0.98, 9.5), (1.95, -1.75, 3.3), 1.2, 1.65, (0.45, -1, 0.1), 3)


def thigh(p):
    hip, knee = Vector(mech.HIP), Vector(mech.KNEE)
    p.joint((1.0, 0, 8.7), (2.35, 0, 8.7), 0.8)
    p.cyl(hip, knee, 0.48, "frame", 14)
    shell(p, hip.lerp(knee, 0.05), hip.lerp(knee, 0.86), [(0, 1.5, 0.9, 0.85, 0.05), (0.35, 1.9, 1.05, 0.95, 0.1), (0.78, 1.7, 0.95, 0.8, 0.1), (1, 1.4, 0.75, 0.6, 0.05)], "dark", cuts=(0.42,))
    shell(p, hip.lerp(knee, 0.2) + V(0.05, 0.92, 0), hip.lerp(knee, 0.8) + V(0, 0.86, 0), [(0, 0.8, 0.12, 0.25, 0.06), (0.5, 1.2, 0.16, 0.3, 0.12), (1, 0.8, 0.1, 0.25, 0.06)], "armor", tech=0, rim="bone")
    for k in range(4):
        q = hip.lerp(knee, 0.32 + 0.09 * k) + V(0.98 - 0.02 * k, 0, 0)
        p.beam(q - V(0, 0.34, 0), q + V(0, 0.34, 0), 0.08, 0.16, "dark", 0.02, up=(0, 0, 1))
    p.joint(knee - V(0.78, 0, 0), knee + V(0.78, 0, 0), 0.66)
    for s in (0.34, -0.34):
        p.piston(knee + V(s, -0.76, 1.6), knee + V(s, -0.66, 0.2), 0.13)


def shin(p):
    knee, ankle = Vector(mech.KNEE), Vector(mech.ANKLE)
    a, b = ankle.lerp(knee, 0.03), ankle.lerp(knee, 0.93)
    n = lambda t: a.lerp(b, t)
    # Wide at the foot, like something that is not going to be moved.
    shell(p, a, b, [(0, 1.85, 0.95, 1.05, 0.12, 0.05), (0.25, 1.6, 0.82, 0.95, 0.15, 0.05), (0.62, 1.85, 0.95, 1.2, 0.22, 0.1), (0.87, 1.75, 0.92, 1.05, 0.22, 0.08), (1, 1.45, 0.72, 0.75, 0.15, 0)], "armor", cuts=(0.24, 0.66))
    # A plain plate in front, held by two straps with a lock on each.
    shell(p, n(0.1) + V(0, 0.98, 0), n(0.84) + V(0, 1.08, 0), [(0, 0.95, 0.16, 0.3, 0.06), (0.6, 1.2, 0.2, 0.3, 0.12), (1, 0.95, 0.12, 0.3, 0.08)], "armor", tech=0, rim="bone")
    for t in (0.33, 0.6):
        q = n(t)
        w = 0.93 if t < 0.5 else 0.98
        for s in (1, -1):
            p.beam(q + V(s * 0.45, 1.24, 0), q + V(s * w, 0.55, 0), 0.34, 0.12, "bone", 0.03, up=(s * 0.5, 1, 0))
            p.beam(q + V(s * w, 0.62, 0), q + V(s * w, -0.7, 0), 0.34, 0.12, "bone", 0.03, up=(s, 0, 0))
        p.box(q + V(0, 1.32, 0), (0.62, 0.18, 0.44), "steel", 0.05)
        p.box(q + V(0, 1.42, 0), (0.1, 0.04, 0.24), "recess", 0.01)
    # The calf blows out at the back, close to the ground.
    for k in range(5):
        q = n(0.5 + 0.075 * k) + V(0, -1.24 + 0.02 * k, 0)
        p.beam(q - V(0.45, 0, 0), q + V(0.45, 0, 0), 0.08, 0.3, "burnt", 0.02, up=(0, -0.4, 1))
    for s in (0.36, -0.36):
        p.nozzle(n(0.4) + V(s, -1.12, 0), (0, -0.45, -1), 0.28, 0.65, 8)
        p.piston(n(0.1) + V(s * 2, -0.85, 0), n(0.44) + V(s * 2.2, -0.9, 0), 0.09)
    # The knee: a broad round plate, dented by kneeling.
    q = knee + V(0, 0.72, 0)
    shell(p, q + V(0, -0.05, -0.95), q + V(0, -0.12, 1.05), [(0, 0.8, 0.25, 0.2, 0.08), (0.45, 1.4, 0.4, 0.35, 0.16), (0.7, 1.4, 0.4, 0.35, 0.16), (1, 0.85, 0.12, 0.25, 0.05)], "armor", rim="bone", tech=0)
    for s in (1, -1):
        p.cyl(knee + V(s * 0.75, 0, 0), knee + V(s * 0.98, 0, 0), 0.46, "armor", 20)
        p.cyl(knee + V(s * 0.93, 0, 0), knee + V(s * 1.04, 0, 0), 0.26, "steel", 16)
    p.mark((6, -0.35, 4.2), (-1, 0, 0), (0, 0, 1), 0.7, 0.5, "number")


def foot(p):
    p.joint((1.38, -0.12, 1.15), (2.58, -0.12, 1.15), 0.52)
    shell(p, (1.98, -1.35, 0.44), (1.98, 1.42, 0.38), [(0, 1.05, 0.36, 0.4, 0, 0, 0.16), (0.5, 1.35, 0.46, 0.34, 0.04, 0, 0.2), (1, 1.6, 0.34, 0.34, 0.04, 0, 0.18)], "dark", up=(0, 0, 1))
    shell(p, (1.98, 0.2, 1.3), (1.98, 1.55, 0.74), [(0, 1.25, 0.26, 0.45, 0.08, 0, 0.16), (0.6, 1.65, 0.24, 0.42, 0.1, 0, 0.2), (1, 1.68, 0.18, 0.34, 0.08, 0, 0.18)], "armor", up=(0, 0.35, 1), rim="bone", tech=0)
    shell(p, (1.98, -1.1, 0.35), (1.98, -0.8, 1.7), [(0, 1.1, 0.34, 0.36, 0, 0.05, 0.16), (0.5, 1.0, 0.3, 0.42, 0, 0.1, 0.15), (1, 0.65, 0.16, 0.24, 0, 0.05, 0.1)], "armor")


def toe(p):
    """Broad and square at the end."""
    p.joint((1.35, 1.32, 0.42), (2.61, 1.32, 0.42), 0.25)
    shell(p, (1.98, 1.36, 0.36), (1.98, 2.95, 0.22), [(0, 1.62, 0.42, 0.34, 0.06, 0, 0.18), (0.5, 1.55, 0.36, 0.24, 0.06, 0, 0.18), (0.88, 1.3, 0.22, 0.2, 0.04, 0, 0.14), (1, 1.0, 0.1, 0.15, 0.02, 0, 0.08)], "armor", up=(0, 0, 1), tech=0, rim="bone")
    for s in (0.38, -0.38):
        p.beam((1.98 + s, 1.6, 0.8), (1.98 + s, 2.5, 0.6), 0.09, 0.08, "recess", 0.01, up=(0, 0, 1))


# Body ------------------------------------------------------------------------------------------
def torso(p):
    for k in range(6):
        z, r = 9.75 + 0.2 * k, 0.9 - 0.08 * math.sin(math.pi * (k + 0.5) / 6)
        with p.at(scale=(1.15, 0.88, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.17), [(0, r * 0.86, "recess"), (0.04, r), (0.13, r), (0.17, r * 0.86, "recess")], "steel" if k % 3 == 1 else "frame", 26)
    shell(p, (0, 0, 10.4), (0, -0.1, 14.15), [(0, 1.9, 0.9, 0.9), (0.35, 3.1, 1.15, 1.2, 0.08), (0.8, 4.0, 1.2, 1.45, 0.1), (1, 2.6, 0.7, 1.05)], "dark")
    # One broad plate in front that bulges low, like a heavy smock, and a second over the belly.
    shell(p, (0, 0.62, 11.0), (0, 0.5, 13.95), [(0, 2.35, 0.78, 0.4, 0.1), (0.4, 3.25, 0.98, 0.5, 0.2), (0.78, 3.3, 0.85, 0.5, 0.2), (1, 2.3, 0.35, 0.5, 0.08)], "armor", cuts=(0.3,), rim="bone")
    shell(p, (0, 0.55, 10.05), (0, 0.58, 11.35), [(0, 1.2, 0.48, 0.3, 0.06), (0.6, 2.0, 0.66, 0.4, 0.1), (1, 2.2, 0.6, 0.4, 0.08)], "armor", tech=0)

    def side(s):
        # The harness: two straps over the chest, down to the seal, and on under the arms.
        path = [V(1.45, 0.62, 13.95), V(1.15, 1.42, 13.25), V(0.5, 1.72, 12.55)]
        for a, b in zip(path, path[1:]):
            p.beam(a, b, 0.5, 0.18, "bone", 0.04, up=(0.15, 1, 0.3))
        path = [V(0.45, 1.72, 12.3), V(1.25, 1.42, 11.55), V(1.9, 0.75, 11.2)]
        for a, b in zip(path, path[1:]):
            p.beam(a, b, 0.42, 0.18, "bone", 0.04, up=(0.25, 1, 0.0))
        p.box((1.06, 1.6, 13.1), (0.5, 0.16, 0.34), "steel", 0.04, rot=(-25, 0, -12))
        p.joint((1.4, -0.1, 13.0), (2.7, -0.1, 13.0), 0.84)
        # The cowl laid back round the neck.
        shell(p, (0.72, -0.1, 13.6), (1.02, -0.42, 15.35), [(0, 1.25, 0.95, 0.9, 0.05), (0.6, 0.85, 0.85, 0.9, 0.05), (1, 0.34, 0.5, 0.65)], "armor", up=(0.35, 1, 0), rim="bone", tech=0)
        shell(p, (1.35, -0.2, 13.55), (1.75, -0.45, 14.65), [(0, 0.8, 0.85, 0.8, 0.05), (0.6, 0.55, 0.75, 0.8, 0.05), (1, 0.24, 0.45, 0.55)], "dark", up=(0.45, 1, 0), tech=0)
        for k in range(4):
            z = 11.35 + 0.33 * k
            p.beam((1.75 + 0.1 * k, 0.72, z), (1.95 + 0.1 * k, 0.05, z + 0.04), 0.09, 0.2, "dark", 0.02, up=(0, 0, 1))
        p.piston((0.8, 0.95, 10.4), (1.75, 0.7, 12.0), 0.13)
        p.pipe([(1.0, -0.5, 9.9), (1.4, -0.75, 10.7), (1.7, -0.9, 11.6)], 0.13, "recess", ribs=1)
    both(p, side)
    seal(p, (0, 1.72, 12.45), (0, 1, 0.12), 0.78, lit=True)
    p.cyl((0, 0, 13.6), (0, 0.1, 14.7), 0.48, "frame", 16)
    for s in (1, -1):
        p.pipe([(s * 0.35, 0.35, 13.8), (s * 0.5, 0.5, 14.2), (s * 0.3, 0.25, 14.7)], 0.09, "recess", ribs=1)
    # The high back of the cowl.
    shell(p, (0, -0.95, 13.4), (0, -1.12, 15.6), [(0, 2.3, 0.3, 0.45, 0, 0.1), (0.65, 1.8, 0.25, 0.35, 0, 0.12), (1, 0.8, 0.14, 0.18, 0, 0.05)], "armor", tech=0, rim="bone")
    shell(p, (0, -1.35, 10.4), (0, -1.35, 13.5), [(0, 1.4, 0.5, 0.35, 0, 0.05), (0.5, 2.8, 0.55, 0.45, 0, 0.1), (1, 2.2, 0.5, 0.3, 0, 0.05)], "dark")
    p.mark((-1.15, 6, 11.75), (0.1, -1, 0), (0, 0, 1), 0.55, 0.38, "number")


def head(p):
    """A bare iron helm with a brow plate that comes far down, and nothing that looks like a face. Behind the band there is one
    level slit."""
    k = dict(tech=0, lip=0.04)
    with p.at((0, 0.12, 14.42)):
        p.lathe((0, 0, -0.35), (0, 0, 0.2), [(0, 0.44, "recess"), (0.2, 0.52, "frame"), (0.4, 0.44, "recess"), (0.55, 0.48)], "frame", 18)
        shell(p, (0, 0, 0.05), (0, -0.1, 1.7), [(0, 0.62, 0.45, 0.4, 0.08), (0.4, 1.0, 0.6, 0.68, 0.1), (0.75, 1.04, 0.55, 0.78, 0.08), (1, 0.66, 0.25, 0.52)], "dark", **k)
        # The jaw, plain, with a row of slots to breathe through.
        shell(p, (0, 0.2, -0.26), (0, 0.24, 0.74), [(0, 0.42, 0.3, 0.2, 0.08), (0.5, 0.78, 0.43, 0.3, 0.13), (1, 0.94, 0.42, 0.3, 0.1)], "armor", inside="armor", deep=0.0, **k)
        for i in range(5):
            x = (i - 2) * 0.13
            p.box((x, 0.8 - abs(x) * 0.35, 0.2), (0.045, 0.08, 0.34), "recess", 0.01, rot=(0, 0, -x * 60))
        p.box((0, 0.7, 0.94), (0.94, 0.14, 0.07), "sensor", 0.02)
        p.box((0, 0.74, 1.04), (1.0, 0.2, 0.06), "dark", 0.01)
        p.box((0, 0.74, 0.84), (1.0, 0.18, 0.06), "dark", 0.01)
        # The brow and the crown in one plate, over the whole head.
        shell(p, (0, 0.9, 1.16), (0, -1.35, 1.62), [(0, 0.62, 0.12, 0.12, 0.04), (0.2, 1.06, 0.27, 0.2, 0.05), (0.6, 1.18, 0.36, 0.42, 0.07), (1, 0.66, 0.12, 0.3, 0.02)], "armor", up=(0, 0.25, 1), inside="armor", deep=0.0, rim="bone", **k)
        for s in (1, -1):
            shell(p, (s * 0.56, 0.15, 0.1), (s * 0.55, -0.55, 1.35), [(0, 0.6, 0.08, 0.12), (0.5, 0.95, 0.12, 0.14), (1, 0.6, 0.08, 0.1)], "armor", up=(s, 0, 0.05), inside="armor", deep=0.0, **k)
            p.cyl((s * 0.55, 0.32, 0.94), (s * 0.74, 0.32, 0.94), 0.2, "steel", 16)
            p.pipe([(s * 0.2, -0.42, 0.75), (s * 0.34, -0.62, 0.3), (s * 0.3, -0.4, -0.3)], 0.06, "recess", ribs=1)


HINGE = V(0.66, 0.44, 15.36)


def band(p):
    """Half of the band that is locked across its eyes. It swings out from the temple."""
    p.cyl(HINGE - V(0, 0, 0.24), HINGE + V(0, 0, 0.24), 0.1, "steel", 12)
    for a, b in ((V(0.66, 0.5, 15.36), V(0.46, 0.86, 15.36)), (V(0.5, 0.84, 15.36), V(0.02, 1.02, 15.36))):
        p.beam(a, b, 0.44, 0.13, "bone", 0.03, up=(0.4, 1, 0))
    for z in (-0.13, 0.13):
        p.bolt(V(0.3, 1.0, 15.36 + z), (0.35, 1, 0), 0.035)
    p.box((0.1, 1.06, 15.36), (0.17, 0.12, 0.3), "steel", 0.03, rot=(0, 0, -18))


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    p.joint((2.3, -0.1, 13.0), (4.5, -0.1, 13.0), 0.74)
    shell(p, (2.8, -0.1, 13.4), (4.7, -0.1, 13.05), [(0, 1.6, 0.4, 0.6, 0.06), (0.5, 1.95, 0.45, 0.7, 0.1), (1, 1.5, 0.3, 0.7, 0.06)], "dark", up=(0.2, 0, 1), tech=0)
    p.pipe([(2.4, -0.8, 13.5), (3.1, -1.15, 13.6), (3.8, -0.8, 13.2)], 0.12, "recess", ribs=1)


def upper_arm(p):
    elbow = Vector(mech.ELBOW)
    p.cyl(ARM, elbow, 0.45, "frame", 14)
    shell(p, ARM.lerp(elbow, 0.04), ARM.lerp(elbow, 0.82), [(0, 1.35, 0.75, 0.75), (0.4, 1.6, 0.88, 0.86), (1, 1.3, 0.72, 0.72)], "dark", up=(1, 0.4, 0), cuts=(0.6,))
    shell(p, ARM.lerp(elbow, 0.22) + V(0.74, 0.05, 0), ARM.lerp(elbow, 0.8) + V(0.68, 0.05, 0), [(0, 1.0, 0.16, 0.25, 0.05), (0.6, 1.1, 0.18, 0.25, 0.08), (1, 0.7, 0.1, 0.25, 0.04)], "armor", up=(1, 0.1, 0), tech=0, rim="bone")
    p.joint(elbow - V(0, 0.8, 0), elbow + V(0, 0.8, 0), 0.64)
    p.piston(elbow + V(-0.6, 0.1, 0.2), elbow + V(-0.75, 0.1, 1.9), 0.13)


def forearm(p):
    """Thick as a post: it strikes with these. Two straps with locks hold a plate over the outside."""
    elbow, wrist = Vector(mech.ELBOW), Vector(mech.WRIST)
    along = lambda t: elbow.lerp(wrist, t)
    p.cyl(elbow, wrist, 0.38, "frame", 14)
    shell(p, along(0.04), along(0.98), [(0, 1.4, 0.8, 0.7, 0.05), (0.3, 1.85, 1.0, 0.9, 0.1), (0.8, 1.75, 0.95, 0.85, 0.1), (1, 1.95, 1.0, 0.95, 0.08)], "armor", up=(1, 0.15, 0), cuts=(0.72,))
    shell(p, along(0.1) + V(0.92, 0.05, 0), along(0.92) + V(0.98, 0.05, 0), [(0, 1.0, 0.14, 0.25, 0.05), (0.5, 1.35, 0.2, 0.25, 0.1), (1, 1.3, 0.16, 0.25, 0.08)], "armor", up=(1, 0.1, 0), tech=0, rim="bone")
    for t in (0.32, 0.62):
        q = along(t)
        for s in (1, -1):
            p.beam(q + V(1.16, s * 0.5, 0), q + V(0.3, s * 1.0, 0), 0.3, 0.12, "bone", 0.03, up=(0.6, s, 0))
            p.beam(q + V(0.36, s * 1.0, 0), q + V(-0.55, s * 0.84, 0), 0.3, 0.12, "bone", 0.03, up=(0, s, 0))
        p.box(q + V(1.24, 0.05, 0), (0.18, 0.6, 0.38), "steel", 0.05)
        p.box(q + V(1.34, 0.05, 0), (0.04, 0.1, 0.22), "recess", 0.01)
    for k in range(4):
        q = along(0.34 + 0.08 * k) + V(-0.86, 0, 0)
        p.beam(q - V(0, 0.34, 0), q + V(0, 0.34, 0), 0.07, 0.16, "dark", 0.02, up=(0, 0, 1))
    p.lathe(along(0.9), along(1.05), [(0, 0.55, "dark"), (0.1, 0.62, "steel"), (0.3, 0.62, "steel"), (0.38, 0.5, "recess")], "steel", 22)
    for s in (1, -1):
        p.cyl(elbow + V(0, s * 0.76, 0), elbow + V(0, s * 0.96, 0), 0.44, "armor", 20)
        p.cyl(elbow + V(0, s * 0.92, 0), elbow + V(0, s * 1.02, 0), 0.22, "steel", 14)


def hand(p):
    """A fist, with room in it for a hilt that runs ahead and back, and a block of iron over the knuckles."""
    wrist = Vector(mech.WRIST)
    plated_hand(p, wrist + V(0, 0, -0.18), (0.06, 0.12, -1), (-1, 0.0, 0), 1.18, 68, back="armor")
    shell(p, wrist + V(0.5, 0.1, -0.35), wrist + V(0.55, 0.2, -1.5), [(0, 0.85, 0.12, 0.2, 0.04), (0.6, 1.25, 0.2, 0.2, 0.06), (1, 1.2, 0.16, 0.2, 0.04)], "armor", up=(1, 0, 0), tech=0, rim="bone")


# Shoulders -------------------------------------------------------------------------------------
def rack(p):
    """Three sloping plates lapped over each other, and behind them the mouths of three heavy mortars."""
    p.beam((3.1, -0.5, 13.6), (3.5, -0.5, 14.3), 0.7, 0.9, "frame", 0.1)
    for i, (turn, long, wide) in enumerate(((-9, 3.0, 3.0), (6, 2.85, 2.9), (22, 2.7, 2.7))):
        a = V(1.95 + 0.2 * i, -0.1, 14.75 - 0.5 * i)
        t = math.radians(42 + turn)
        d, up = V(math.cos(t), 0, -math.sin(t)), V(math.sin(t), 0, math.cos(t))
        shell(p, a, a + d * long, [(0, wide * 0.72, 0.28, 0.45, 0.05), (0.6, wide, 0.36, 0.4, 0.1), (1, wide * 0.86, 0.16, 0.35, 0.05)], "armor", up=up, rim="bone" if i == 0 else None, tech=0.3)
        for s in (1, -1):
            rivets(p, a + d * long * 0.35 + V(0, s * 0.42 * wide, 0) + up * 0.18, a + d * long * 0.9 + V(0, s * 0.42 * wide, 0) + up * 0.12, 5, up)
    for k in range(3):
        at = V(2.75 + 0.62 * k, -1.35, 14.3 - 0.42 * k)
        p.lathe(at + V(0, 0.5, -0.6), at + V(0, -0.45, 0.62), [(0, 0.24, "steel"), (0.12, 0.33, "dark"), (1.1, 0.33, "dark"), (1.15, 0.38, "steel"), (1.5, 0.38, "steel"), (1.53, 0.27, "recess"), (1.2, 0.25, "recess"), (1.18, 0.02, "recess")], "dark", 18)
    p.mark((4.4, 8, 13.3), (0, -1, 0), (0, 0, 1), 0.8, 0.45, "number")


# Engines ---------------------------------------------------------------------------------------
def engine(p):
    """Two bells, low on the back. Slots in their crowns let the smoke out, like something that is swung in a church."""
    at = SIDE
    p.beam(at + V(-0.25, 0.9, 0.5), at + V(0, 0.1, 0.3), 0.9, 0.7, "frame", 0.1)
    top, low = at - NOZZLE * 1.5, at + NOZZLE * 1.9
    p.lathe(top, low, [(0, 0.2, "steel"), (0.1, 0.3, "steel"), (0.3, 0.3, "steel"), (0.34, 0.5, "armor"), (0.7, 0.68, "armor"), (0.75, 0.62, "recess"), (0.95, 0.66, "recess"), (1.0, 0.76, "bone"),
                       (1.22, 0.78, "bone"), (1.26, 0.74, "armor"), (2.1, 0.8, "armor"), (2.15, 0.84, "bone"), (2.35, 0.86, "bone"), (2.4, 0.82, "burnt"), (3.0, 0.95, "burnt"), (3.3, 1.08, "burnt"),
                       (3.38, 1.06, "steel"), (3.34, 0.98, "burnt"), (2.9, 0.8, "burnt"), (2.5, 0.55, "burnt"), (2.45, 0.34, "heat"), (2.43, 0.02)], "armor", 30)
    B = basis(NOZZLE)
    for i in range(9):
        t = 2 * math.pi * i / 9
        out = B @ V(math.cos(t), math.sin(t), 0)
        p.beam(top + NOZZLE * 0.7 + out * 0.68, top + NOZZLE * 1.02 + out * 0.74, 0.16, 0.12, "armor", 0.02, up=out)
        q = top + NOZZLE * 1.68 + out * 0.77
        p.beam(q - NOZZLE * 0.26, q + NOZZLE * 0.26, 0.1, 0.1, "recess", 0.01, up=out)
        p.bolt(top + NOZZLE * 2.25 + out * 0.85, out, 0.05)
    p.pipe([at + V(-0.2, 0.7, 0.9), at + V(0.1, 0.15, 1.75), top + V(0, 0, 0.0)], 0.12, "recess", ribs=1)


# The sword -------------------------------------------------------------------------------------
def sword(p):
    """A slab with one edge, as wide as a door, cut off square."""
    with p.at(GRIP):
        # The hilt, bound with cord, and the block that keeps it from slipping.
        p.lathe((0, POMMEL, 0), (0, ROOT - 0.2, 0), [(0, 0.3, "steel"), (0.12, 0.42, "steel"), (0.45, 0.42, "bone"), (0.55, 0.3, "steel"), (0.62, 0.24)]
                + [(0.7 + 0.13 * i, 0.235 + 0.028 * (i % 2)) for i in range(29)] + [(4.5, 0.24), (4.52, 0.36, "steel"), (4.85, 0.36, "steel")], "frame", 14)
        seal(p, (0, POMMEL, 0), (0, -1, 0), 0.4)
        p.box((0, ROOT - 0.2, 0), (0.78, 0.85, 1.9), "dark", 0.14)
        p.box((0, ROOT - 0.2, 0), (0.86, 0.34, 2.0), "steel", 0.05)
        for z in (-0.62, 0.62):
            for s in (1, -1):
                p.bolt((s * 0.39, ROOT - 0.2, z), (s, 0, 0), 0.12)
        def cut(y, lo, hi, x, sharp):
            half = [(lo, x * 0.7), (lo + 0.14, x), (hi - 0.75, x), (hi - 0.7, x * 0.92), (hi - 0.08, sharp), (hi, 0.012)]
            return [V(a, y, z) for z, a in half] + [V(-a, y, z) for z, a in reversed(half)]
        a, b = ROOT + 0.1, TIP
        span = [cut(a, -0.8, 0.8, 0.22, 0.1), cut(a + 0.7, -1.12, 1.12, 0.26, 0.05), cut(a + 1.2, -1.15, 1.2, 0.26, 0.04), cut(8.0, -1.2, 1.25, 0.24, 0.04),
                cut(b - 1.0, -1.25, 1.3, 0.21, 0.04), cut(b - 0.14, -1.25, 1.3, 0.19, 0.03)]
        k = len(span[0])
        faces = [(j * k + i, j * k + (i + 1) % k, (j + 1) * k + (i + 1) % k, (j + 1) * k + i) for j in range(len(span) - 1) for i in range(k)]
        # The ground edge is the only bright thing about it.
        edge = {3, 4, 5, 6, 7}
        p.add([q for r in span for q in r], faces + [tuple(range(k)), tuple(range((len(span) - 1) * k, len(span) * k))],
              ["chrome" if i in edge else "steel" for _ in range(len(span) - 1) for i in range(k)] + ["steel", "steel"], 0.45)
        # Cut off a little aslant, so that the corner over the edge leads.
        end = cut(b - 0.14, -1.25, 1.3, 0.19, 0.03)
        p.loft([end, [V(q.x * 0.35, q.y + 0.1 + 0.16 * (q.z + 1.25), q.z * 0.97) for q in end]], "steel", tint=0.6)
        # Dark iron laid along both faces, with a slit all the way down it for the heat.
        for s in (1, -1):
            for y0, y1 in ((3.6, 6.1), (6.18, 9.1), (9.18, 12.6)):
                for z0, z1 in ((-0.92, -0.42), (-0.2, 0.32)):
                    p.beam((s * 0.255, y0, (z0 + z1) / 2), (s * 0.235, y1, (z0 + z1) / 2), 0.07, z1 - z0, "armor", 0.02, up=(0, 0, 1))
            p.beam((s * 0.245, 3.5, -0.31), (s * 0.225, 12.75, -0.31), 0.05, 0.16, "recess", 0.01, up=(0, 0, 1))
            p.beam((s * 0.262, 3.6, -0.31), (s * 0.24, 12.65, -0.31), 0.05, 0.08, "heat", 0.01, up=(0, 0, 1))
            for y in (3.9, 5.8, 6.5, 8.8, 9.5, 12.3):
                p.bolt((s * 0.285, y, 0.06), (s, 0, 0), 0.055)
                p.bolt((s * 0.285, y, -0.67), (s, 0, 0), 0.055)
            # What is left of the two seals next to the hilt.
            p.box((s * 0.3, 3.05, -0.1), (0.14, 0.46, 1.7), "bone", 0.04)
            p.box((s * 0.36, 3.05, -0.31), (0.06, 0.2, 0.5), "recess", 0.01)
        p.box((0, 3.05, -1.14), (0.62, 0.46, 0.24), "bone", 0.05)


def case(p, side):
    """Half of the case that the blade is sealed in. The two open away from each other when the seals burst."""
    a, b = ROOT + 0.55, TIP + 0.55
    def half(y, k, x):
        return [V(q, y, z * k) for q, z in ((0.0, 1.5), (x * 0.55, 1.5), (x, 1.2), (x, -1.2), (x * 0.55, -1.5), (0.0, -1.5))]
    with p.at(GRIP, scale=(side, 1, 1)):
        p.loft([half(a, 0.8, 0.42), half(a + 0.35, 1.0, 0.58), half(b - 1.4, 1.0, 0.55), half(b - 0.4, 0.86, 0.5), half(b, 0.66, 0.34)], "dark", tint=0.5)
        seals = (3.1, 6.6, 10.1, 13.3)
        for y0, y1 in zip(seals, seals[1:]):
            for z in (0.62, -0.62):
                p.beam((0.57, y0 + 0.62, z), (0.55, y1 - 0.62, z), 0.12, 1.02, "armor", 0.04, up=(0, 0, 1))
            p.beam((0.58, y0 + 0.6, 0), (0.56, y1 - 0.6, 0), 0.05, 0.14, "recess", 0.01, up=(0, 0, 1))
            rivets(p, (0.63, y0 + 0.75, 1.0), (0.61, y1 - 0.75, 1.0), 6, (1, 0, 0), 0.05)
            rivets(p, (0.63, y0 + 0.75, -1.0), (0.61, y1 - 0.75, -1.0), 6, (1, 0, 0), 0.05)
        for y in seals:
            # A clasp of bone round it, and a lock on that.
            ring = [V(q, 0, z) for q, z in ((0.0, 1.68), (0.42, 1.68), (0.76, 1.32), (0.76, -1.32), (0.42, -1.68), (0.0, -1.68))]
            p.loft([[V(q.x, y + d, q.z * k) for q in ring] for d, k in ((-0.44, 0.96), (-0.36, 1.0), (0.36, 1.0), (0.44, 0.96))], "bone", tint=0.5)
            seal(p, (0.76, y, 0), (1, 0, 0), 0.5, up=(0, 1, 0))
        p.mark((3, 8.35, -0.62), (-1, 0, 0), (0, 0, 1), 1.9, 0.4, "small")


def saddle(p):
    """What the sword hangs from between its shoulder blades: a bar across the back with a hook at the end."""
    lean = math.radians(24)
    along = V(-math.sin(lean), 0, -math.cos(lean))
    across = V(math.cos(lean), 0, -math.sin(lean))
    for z in (13.05, 11.4):
        at = V(1.95, -2.2, 16.5) + along * ((16.5 - z) / math.cos(lean))
        p.beam(V(at.x * 0.4, -1.6, z), at + V(0, 0.1, 0), 0.7, 0.55, "frame", 0.08, up=(0, 0, 1))
        p.beam(at - across * 1.25, at + across * 1.25, 0.5, 0.3, "bone", 0.05, up=(0, 1, 0))
        for s in (1, -1):
            p.beam(at + across * s * 1.3 + V(0, 0.12, 0), at + across * s * 1.42 + V(0, -0.75, 0), 0.5, 0.22, "steel", 0.05, up=across)
            p.bolt(at + across * s * 0.8 + V(0, -0.14, 0), (0, -1, 0), 0.1)


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "pilgrim": [(skirt_front, (1.1, 1.05, 9.4), "pelvis"), (skirt_side, (1.95, 0, 9.4), "pelvis"), (skirt_rear, (1.15, -1.0, 9.4), "pelvis"),
                (thigh, mech.HIP, "pelvis"), (shin, mech.KNEE, "thigh"), (foot, mech.ANKLE, "shin"), (toe, mech.TOE, "foot")],
    "penance": [(shoulder, mech.SHOULDER, "torso"), (upper_arm, ARM, "shoulder"), (forearm, mech.ELBOW, "upper_arm"), (hand, mech.WRIST, "forearm")],
    "litany": [(rack, (3.4, -0.3, 14.2), "torso")],
    "censer": [(engine, SIDE, "torso")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part)
        part.finish()
        parts.append(part)

    one("pilgrim/pelvis", (0, 0, 9.0), None, pelvis)
    one("pilgrim/apron", (0, 1.15, 9.4), "pilgrim/pelvis", apron)
    one("pilgrim/train", (0, -1.2, 9.4), "pilgrim/pelvis", train)
    one("sackcloth/torso", (0, 0, 9.9), "pelvis", torso)
    one("cowl/head", (0, 0.15, 14.4), "torso", head)
    one("vow/great", GRIP, "torso", sword)
    one("vow/saddle", (0, -1.4, 12.0), "torso", saddle)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                if parent in own:
                    above = f"{item}/{parent}_{letter}"
                else:
                    above = "pilgrim/pelvis" if parent == "pelvis" else "torso"
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        parts.append(mirrored(band, f"cowl/band_{letter}", HINGE, "cowl/head", side))
        one(f"vow/case{0 if side == 1 else 1}", GRIP + V(0, ROOT, 0), "vow/great", lambda p, s=side: case(p, s))
    return parts
