"""Portcullis: a chest that opens like a gate, with two rotary cannons behind it.

The upper plate lifts and the lower one drops, each about a hinge that runs along x. The guns lie in
the hollow behind them and slide forward once it is open. `OPEN` and `SLIDE` are how far everything
can go before it would touch the head, the hips or something else; crates/mech-art/src/mech.rs turns them.
"""

import math

import mech
from kit import V, normal_of, rect_ring
from mech import quad

HINGES = ((0, 1.6, 13.95), (0, 1.7, 11.05))   # of the upper and the lower plate
OPEN = (62, 80)                                # degrees up, and degrees down
GUN = (0.8, -0.1, 12.5)                        # what the right one spins round
SLIDE = 1.1                                    # metres

# From hinge to seam: forward, up, half the keel, half the whole width, and how far the breasts fall back.
UPPER = ((1.75, 14.02, 0.22, 1.6, 0.16), (2.8, 13.5, 0.26, 1.98, 0.72), (3.3, 12.66, 0.3, 2.1, 0.98))
LOWER = ((1.78, 10.98, 0.2, 1.35, 0.14), (2.75, 11.55, 0.24, 1.68, 0.66), (3.24, 12.6, 0.3, 2.06, 0.96))
JAMB = 1.72   # the front of the frame the plates close on


def facing(q, way):
    return q if normal_of(q).dot(way) > 0 else [q[1], q[0], q[3], q[2]]


def slab(p, q, way, thick, paint, size=2.0, extra=0.2, inner="frame", h=0.09):
    """A plate as thick as a person is tall, tiled on the outside and bare within."""
    q = facing(q, way)
    n = normal_of(q)
    p.loft([[a - n * thick for a in q], q], inner)
    p.cover(q, paint, size, h, 0.03, 0.9, None, extra)


def across(rows, i, s, u, v=0.0):
    """A place on a breast: from the keel (0) to its outer edge (1), and from row i (0) to the next (1)."""
    ends = [V(s * (a + (b - a) * u), y - d * u, z) for y, z, a, b, d in rows[i:i + 2]] * 2
    return ends[0].lerp(ends[1], v)


def on_breast(p, rows, i, s, box, paint, h, lift=0.09):
    """A second plate laid over part of a breast."""
    u0, u1, v0, v1 = box
    q = facing([across(rows, i, s, u, v) for u, v in ((u0, v0), (u1, v0), (u1, v1), (u0, v1))], V(s, 1, 0))
    n = normal_of(q)
    p.plate([a + n * lift for a in q], paint, h, 0.0, 0.03, n=n)


def shell(p, rows, paints):
    """The keel, the two breasts and the two cheeks of a plate, hollow behind."""
    line = [[V(-b, y - d, z), V(-a, y, z), V(a, y, z), V(b, y - d, z)] for y, z, a, b, d in rows]
    for (lo, hi), paint in zip(zip(line, line[1:]), paints):
        for k in range(3):
            slab(p, [lo[k], lo[k + 1], hi[k + 1], hi[k]], V((k - 1) * 0.9, 1, 0), 0.2, paint[k != 1])
        for s, k in ((-1, 0), (1, 3)):
            back = [V(q[k].x - s * 0.05, min(JAMB + 0.03, q[k].y - 0.06), q[k].z) for q in (lo, hi)]
            slab(p, [lo[k], hi[k], back[1], back[0]], V(s, 0, 0), 0.16, "dark", 1.4, 0.1, h=0.05)


# Where the teeth are, from the keel outward. They lock the plates together.
TEETH = (0.3, 0.76)


def hinge(p, at, half, knuckles):
    """Knuckles on a pin: these belong to the plate, and the ones between them to the chest."""
    _, y, z = at
    p.cyl((-half, y, z), (half, y, z), 0.1, "chrome", 12)
    for x in knuckles:
        for s in (1, -1):
            p.cyl((s * x - 0.16, y, z), (s * x + 0.16, y, z), 0.2, "steel", 14)
            p.box((s * x, y + 0.2, z), (0.3, 0.46, 0.26), "frame", 0.05)


def gate_upper(p):
    shell(p, UPPER, (("dark", "armor"), ("accent", "bone")))
    hinge(p, HINGES[0], 1.5, (0.35, 1.2))
    p.box((0, 3.18, 13.12), (0.3, 0.24, 0.5), "dark", 0.05, rot=(-31, 0, 0))
    for s in (1, -1):
        on_breast(p, UPPER, 1, s, (0.1, 0.9, 0.16, 0.5), "accent", 0.09, 0.13)
        on_breast(p, UPPER, 0, s, (0.1, 0.8, 0.3, 0.86), "armor", 0.1, 0.1)
        for u in TEETH:
            root, tip = across(UPPER, 1, s, u, 0.8), across(UPPER, 1, s, u, 1.0) - V(0, 0.02, 0.5)
            out = V(s * 0.45, 0.85, 0.1)
            p.beam(root + out * 0.1, tip + out * 0.07, 0.74, 0.26, "dark", 0.06, up=out, taper=(0.66, 0.8))
            p.beam(root.lerp(tip, 0.25) + out * 0.2, root.lerp(tip, 0.75) + out * 0.19, 0.3, 0.12, "steel", 0.03, up=out)
        # Ribs inside, and the rams that lift it.
        for u in (0.05, 0.6):
            a, b, c = across(UPPER, 0, s, u, 0.1), across(UPPER, 1, s, u, 0.0), across(UPPER, 1, s, u, 0.9)
            for e, f in ((a, b), (b, c)):
                p.beam(e - V(0, 0.32, 0.1), f - V(0, 0.32, 0.1), 0.18, 0.2, "steel", 0.04)
        p.beam(across(UPPER, 1, s, 0.0, 0.93) - V(0, 0.34, 0), across(UPPER, 1, s, 0.86, 0.93) - V(0, 0.3, 0), 0.2, 0.2, "hazard", 0.03)
        p.cyl((s * 1.62, 1.75, 13.5), (s * 1.62, 2.1, 13.2), 0.09, "chrome", 10)
    p.mark((-1.0, 6, 13.76), (0, -1, 0), (0, 0, 1), 0.52, 0.39, "number")
    p.mark((1.0, 6, 13.76), (0, -1, 0), (0, 0, 1), 0.9, 0.22, "name")


def gate_lower(p):
    shell(p, LOWER, (("dark", "dark"), ("dark", "armor")))
    hinge(p, HINGES[1], 1.3, (0.35, 1.05))
    for s in (1, -1):
        # Pockets for the teeth of the one above, and vents for the smoke under them.
        for u in TEETH:
            a, b = across(LOWER, 1, s, u, 0.6), across(LOWER, 1, s, u, 0.98)
            out = V(s * 0.45, 0.8, -0.35)
            p.beam(a + out * 0.03, b + out * 0.03, 0.86, 0.2, "recess", 0.03, up=out)
        q = [across(LOWER, 1, s, u, v) + V(s * 0.06, 0.11, -0.04) for u, v in ((0.2, 0.1), (0.8, 0.1), (0.8, 0.46), (0.2, 0.46))]
        p.louvre(facing(q, V(s, 1, 0)), "dark", 4, 0.16)
        for u in (0.05, 0.6):
            a, b, c = across(LOWER, 0, s, u, 0.1), across(LOWER, 1, s, u, 0.0), across(LOWER, 1, s, u, 0.9)
            for e, f in ((a, b), (b, c)):
                p.beam(e - V(0, 0.32, -0.1), f - V(0, 0.32, -0.1), 0.18, 0.2, "steel", 0.04)
        p.beam(across(LOWER, 1, s, 0.0, 0.93) - V(0, 0.34, 0), across(LOWER, 1, s, 0.86, 0.93) - V(0, 0.3, 0), 0.2, 0.2, "hazard", 0.03)
        p.cyl((s * 1.42, 1.8, 11.5), (s * 1.42, 2.15, 11.8), 0.09, "chrome", 10)


def chestgun(p):
    """Six barrels, each as wide as a doorway is deep, in a cage that turns as one."""
    with p.at(GUN):
        p.lathe((0, -0.7, 0), (0, 0.65, 0), [(0, 0.3), (0.08, 0.56, "dark"), (0.42, 0.62, "accent"), (0.62, 0.62, "steel"), (0.7, 0.54, "recess"),
                (0.86, 0.54, "steel"), (0.94, 0.64, "steel"), (1.2, 0.64, "dark"), (1.35, 0.5)], "steel", 24)
        for i in range(6):
            t = i * math.pi / 3
            x, z = 0.46 * math.cos(t), 0.46 * math.sin(t)
            p.lathe((x, 0.5, z), (x, 2.22, z),
                    [(0, 0.2), (0.5, 0.2, "steel"), (1.2, 0.19, "burnt"), (1.24, 0.228, "burnt"), (1.66, 0.228, "burnt"), (1.72, 0.2, "burnt"),
                     (1.72, 0.15, "recess"), (1.2, 0.14, "recess")], "steel", 12)
            # Struts between them, and a bolt for each.
            t += math.pi / 6
            c, k = math.cos(t), math.sin(t)
            p.beam((0.5 * c, 0.62, 0.5 * k), (0.5 * c, 1.62, 0.5 * k), 0.08, 0.1, "frame", 0.015, up=(c, 0, k))
            p.bolt((0.4 * c, 1.76, 0.4 * k), (0, 1, 0), 0.06)
        for y in (0.98, 1.58):
            p.lathe((0, y, 0), (0, y + 0.16, 0), [(0, 0.58), (0.04, 0.665), (0.12, 0.665), (0.16, 0.58)], "frame", 24)
        p.lathe((0, 0.6, 0), (0, 2.0, 0), [(0, 0.2), (1.1, 0.16, "accent"), (1.25, 0.16, "steel"), (1.4, 0.04)], "frame", 12)


def torso(p):
    for i in range(3):
        z = 9.85 + i * 0.33
        p.lathe((0, 0, z), (0, 0, z + 0.3), [(0, 0.95), (0.06, 1.14), (0.24, 1.14), (0.3, 0.95)], "frame" if i % 2 else "steel", 24)
    p.armor([rect_ring(1.35, 1.4, 1.3, -1.0, 0.22, 9.75), rect_ring(2.0, 1.9, 1.5, -1.1, 0.3, 10.45),
             rect_ring(2.5, 2.3, 1.45, -1.15, 0.3, 10.8)], "dark", 1.2, 0.07, mats={(0, 0): "armor"})
    # The hollow: a floor, a back wall and a roof between two towers.
    p.box((0, 0.3, 10.93), (3.7, 2.75, 0.34), "frame", 0.06)
    p.box((0, -1.0, 12.4), (3.7, 0.4, 3.2), "recess", 0.06)
    p.armor([rect_ring(3.5, 3.6, 1.5, -1.3, 0.3, 13.72), rect_ring(3.3, 3.5, 1.45, -1.3, 0.35, 14.1), rect_ring(2.1, 2.6, 0.95, -1.2, 0.3, 14.42)],
            "armor", 1.6, 0.08, calm=0.9, extra=0.15, caps=("recess", "dark"), mats={(0, 0): "dark"})
    for s in (1, -1):
        with p.at(scale=(s, 1, 1)):
            p.piston((0.95, 0.95, 9.75), (1.25, 1.15, 10.95), 0.15)
            p.piston((0.95, -0.85, 9.75), (1.25, -0.95, 10.95), 0.15)
            p.pipe([(1.1, 0.2, 9.6), (1.5, 0.25, 10.2), (1.4, 0.2, 10.85)], 0.13, "recess", ribs=1)
            # The tower. The plates close against its front.
            p.armor([rect_ring(0.55, 0.6, JAMB - 0.25, -1.2, 0.12, 10.8, 1.72), rect_ring(0.72, 0.75, JAMB - 0.05, -1.3, 0.16, 11.7, 2.0),
                     rect_ring(0.78, 0.8, JAMB, -1.35, 0.18, 12.9, 2.1), rect_ring(0.6, 0.7, JAMB - 0.3, -1.3, 0.16, 14.1, 1.85)],
                    "dark", 1.4, 0.07, calm=0.8, extra=0.35, mats={(0, 6): "armor", (1, 6): "armor", (2, 7): "bone", (1, 7): "bone"}, vents=((1, 5),))
            p.box((1.98, JAMB, 12.62), (0.42, 0.16, 0.34), "steel", 0.05)     # the catch
            p.box((2.42, JAMB - 0.28, 13.1), (0.1, 0.16, 0.5), "sensor", 0.02, rot=(0, -4, -40))
            for z in (11.5, 12.05):
                p.bolt((1.95, JAMB - 0.03, z), (0, 1, 0), 0.08)
            p.lathe((1.7, -0.1, 13.0), (2.62, -0.1, 13.0), [(0, 0.7), (0.4, 0.82), (0.75, 0.82, "steel"), (0.86, 0.74, "recess"), (0.87, 0.6, "steel"), (0.92, 0.5)],
                    "frame", 20)
            # A shoulder slab that carries the line of the chest up to the collar.
            p.armor([rect_ring(0.55, 0.55, 1.5, -1.05, 0.13, 13.75, 1.35), rect_ring(0.5, 0.5, 1.55, -1.15, 0.13, 14.45, 1.45),
                     rect_ring(0.24, 0.24, 0.85, -1.1, 0.07, 15.1, 1.52)], "armor", 1.8, 0.06, calm=0.95, extra=0.1, mats={(1, 6): "accent", (1, 2): "accent"})
            # What is inside: the cradle a gun slides in, its motor, a belt of shells, a working light.
            x, y, z = GUN
            p.lathe((x, -0.95, z), (x, -0.7, z), [(0, 0.5), (0.05, 0.62), (0.2, 0.62), (0.25, 0.4)], "steel", 20)
            for at in (0.05, 1.25):
                p.lathe((x, at, z), (x, at + 0.2, z), [(0, 0.7), (0, 0.79), (0.2, 0.79), (0.2, 0.7)], "frame", 24, closed=True)
                p.box((x, at + 0.1, 11.42), (0.7, 0.24, 0.7), "frame", 0.05, taper=(0.7, 1))
                p.box((x, at + 0.1, 13.5), (0.4, 0.24, 0.5), "frame", 0.05)
            for k in (-0.26, 0.26):
                p.cyl((x + k, -0.75, 11.62), (x + k, 1.5, 11.62), 0.07, "chrome", 10)
            for i in range(15):
                t = math.radians(126 - i * 10.5)
                cx, cz = x - 0.02 + 0.88 * math.cos(t), z + 0.88 * math.sin(t)
                if cx > 1.62:
                    cx = 1.62
                p.lathe((cx, 0.42, cz), (cx, 1.12, cz), [(0, 0.065, "burnt"), (0.44, 0.065, "steel"), (0.7, 0.015)], "burnt", 6)
            p.box((1.58, 1.42, 11.75), (0.1, 0.14, 0.5), "heat", 0.02)
            p.box((0.09, 1.38, 13.5), (0.18, 0.1, 0.1), "heat", 0.02)
            # The chest's half of each hinge.
            for (_, hy, hz), out in zip(HINGES, ((0.0, 0.78), (0.0, 0.7))):
                hx = out[1]
                p.cyl((hx - 0.2, hy, hz), (hx + 0.2, hy, hz), 0.21, "steel", 14)
                p.box((hx, hy - 0.22, hz), (0.36, 0.5, 0.32), "dark", 0.06)
    p.box((0, 0.5, 12.5), (0.07, 2.2, 2.6), "dark", 0.02)
    p.greebles(quad((-1.5, -0.8, 13.6), (1.5, -0.8, 13.6), (1.5, -0.8, 11.2), (-1.5, -0.8, 11.2)), 10, hmax=0.2, smax=0.5)
    # A brow over it with a slit to see through, and the neck.
    p.box((0, 1.56, 14.2), (1.5, 0.34, 0.3), "dark", 0.07)
    p.box((0, 1.74, 14.21), (1.05, 0.05, 0.09), "sensor", 0.01)
    p.lathe((0, 0.15, 14.2), (0, 0.15, 14.75), [(0, 0.66), (0.12, 0.66), (0.18, 0.54, "recess"), (0.3, 0.58), (0.55, 0.42)], "frame", 20)
    p.mark((8, 0.9, 12.2), (-1, 0, 0), (0, 0, 1), 0.8, 0.2, "code")
    mech.backpack(p)


PIECES = [("torso", torso, (0, 0, 9.9), "pelvis"), ("gate_upper", gate_upper, HINGES[0], "torso"),
          ("gate_lower", gate_lower, HINGES[1], "torso"), ("chestgun", chestgun, GUN, "torso")]
