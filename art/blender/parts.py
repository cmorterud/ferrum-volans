"""Models for the parts and weapons that are not on the standard mech, by their ids in
crates/mech-sim/src/parts.rs. Some are in files of their own: arsenal.py, plumbline.py and portcullis.py.

A piece is called `<item>/<piece>`, such as `bellringer/gun_R`. What it hangs from is either another
piece of the same item or, by its plain name, one of the mech's: those are in the file as empty nodes. Either hand takes any hand
weapon, so each comes for the right and for the left.
"""

import math

import arsenal
import mech
import plumbline
import portcullis
from kit import Part, V, mirrored, rect_ring
from mech import quad

GRIP = (4.1, 0.5, 6.05)


def held(build):
    """A hand weapon, built with its grip at the origin and its muzzle toward +y."""
    def placed(p):
        with p.at(GRIP):
            p.box((0, 0, -0.1), (0.26, 0.34, 1.2), "recess", 0.05)
            build(p)
    return placed


@held
def bellringer(p):
    """A siege gun cut short: a bore a person could crawl into, and four shells racked beside it."""
    bore = 1.75
    p.armor([rect_ring(1.1, 1.1, 2.1, -2.2, 0.2, 0.5), rect_ring(1.75, 1.7, 2.5, -2.7, 0.35, 1.05),
             rect_ring(1.8, 1.75, 2.4, -2.8, 0.38, 2.2), rect_ring(1.2, 1.15, 1.7, -2.3, 0.25, 2.75)],
            "dark", 1.4, 0.08, mats={(1, 2): "armor", (1, 6): "armor", (2, 2): "accent", (2, 6): "accent", (1, 0): "armor"})
    # The barrel, thick at the breech, and a brake at the end to hold all that back.
    p.lathe((0, 2.2, bore), (0, 7.2, bore),
            [(0, 0.8), (0.1, 1.02), (0.7, 1.02, "accent"), (0.85, 1.02, "steel"), (0.95, 0.86, "armor"), (2.5, 0.8, "steel"),
             (2.6, 0.9, "steel"), (2.8, 0.9, "steel"), (2.9, 0.78, "dark"), (3.4, 0.78, "dark"), (3.5, 1.0, "armor"),
             (4.75, 1.08, "bone"), (4.95, 1.08, "bone"), (5.0, 1.0, "burnt"), (5.0, 0.64, "recess"), (3.6, 0.6, "recess")],
            "dark", 28)
    for s in (1, -1):
        for i in range(3):
            y = 5.95 + i * 0.36
            p.box((s * 1.0, y, bore), (0.26, 0.17, 1.0), "recess", 0.03, rot=(0, 0, s * 24))
            p.box((s * 1.07, y - 0.17, bore), (0.22, 0.07, 1.16), "burnt", 0.02, rot=(0, 0, s * 24))
    # It slides back in a cradle when it fires, and these push it out again.
    for s in (1, -1):
        p.piston((s * 0.62, 0.7, 2.92), (s * 0.55, 5.0, 2.68), 0.2, 0.62)
        p.box((s * 0.6, 0.55, 2.86), (0.5, 0.7, 0.5), "frame", 0.07)
        p.box((s * 0.55, 5.0, 2.6), (0.42, 0.36, 0.5), "frame", 0.05)
        p.beam((s * 0.7, 2.0, 0.78), (s * 0.62, 5.2, 0.92), 0.3, 0.34, "dark", 0.06)
    p.box((0, 5.15, 0.86), (1.7, 0.42, 0.36), "frame", 0.07)
    p.box((0, 3.4, 0.5), (0.4, 0.9, 0.7), "dark", 0.08, taper=(0.8, 0.8))
    # The breech, with its locking wheel.
    p.lathe((0, -2.5, bore), (0, -4.0, bore),
            [(0, 0.8), (0.12, 0.95), (0.55, 0.95, "accent"), (0.62, 0.86, "steel"), (1.05, 0.86, "dark"), (1.15, 0.6, "steel"),
             (1.4, 0.56, "steel"), (1.5, 0.4)], "steel", 24)
    for i in range(8):
        t = (i + 0.5) * math.pi / 4
        p.bolt((0.72 * math.cos(t), -3.66, bore + 0.72 * math.sin(t)), (0, -1, 0), 0.08)
    # Four shells ready to go, noses forward, in an open rack on the outer side.
    for y in (-1.75, 0.35):
        p.box((1.42, y, 1.62), (0.9, 0.2, 2.5), "frame", 0.06)
    for i in range(4):
        z = 0.72 + i * 0.6
        p.lathe((1.5, -2.2, z), (1.5, 1.25, z),
                [(0, 0.22, "steel"), (0.03, 0.28, "burnt"), (0.12, 0.28, "recess"), (0.18, 0.25, "burnt"), (1.9, 0.26, "steel"),
                 (2.0, 0.27, "accent"), (2.3, 0.27, "dark"), (2.9, 0.18, "dark"), (3.3, 0.05)], "burnt", 14)
    p.plate([V(1.9, -1.95, 2.95), V(1.9, 0.55, 2.95), V(1.05, 0.55, 3.0), V(1.05, -1.95, 3.0)][::-1], "armor", 0.1, 0.02, n=V(0, 0, 1))
    p.pipe([(-0.7, -2.6, 1.0), (-1.1, -1.4, 0.8), (-1.05, 0.8, 0.9), (-0.75, 2.4, 1.0)], 0.1, "recess", ribs=1)
    p.greebles(quad((-0.92, 1.6, 1.2), (-0.92, -2.0, 1.2), (-0.92, -2.0, 2.0), (-0.92, 1.6, 2.0)), 9, hmax=0.14, smax=0.5)
    p.box((-0.35, -0.6, 2.95), (0.34, 1.5, 0.4), "dark", 0.06)
    p.cyl((-0.35, 0.15, 2.97), (-0.35, 0.3, 2.97), 0.13, "sensor", 12)
    p.mark((-4, 1.2, 1.65), (1, 0, 0), (0, 0, 1), 1.4, 0.35, "code")
    p.mark((0, 5.0, 6), (0, 0, -1), (0, 1, 0), 0.9, 0.24, "stripes")


@held
def daybreaker(p):
    """A laser as long as the mech is tall: three rails round a burning core, and its own power behind."""
    axis = 1.5
    p.armor([rect_ring(0.85, 0.8, 3.0, -3.2, 0.18, 0.5), rect_ring(1.4, 1.3, 3.4, -3.7, 0.3, 1.0),
             rect_ring(1.35, 1.25, 3.1, -3.6, 0.3, 1.95), rect_ring(0.8, 0.75, 2.0, -2.8, 0.18, 2.45)],
            "dark", 1.4, 0.07, mats={(1, 2): "bone", (1, 6): "bone", (2, 2): "armor", (2, 6): "armor", (1, 0): "accent"})
    # Three capacitors side by side with lit cells, hung behind and below.
    for x, z in ((-0.52, 1.25), (0.52, 1.25), (0, 2.05)):
        p.lathe((x, -3.4, z), (x, -5.6, z),
                [(0, 0.3, "steel"), (0.05, 0.46, "steel"), (0.2, 0.48, "dark"), (0.6, 0.48, "steel"), (0.66, 0.4, "sensor"),
                 (0.86, 0.4, "steel"), (0.92, 0.48, "dark"), (1.3, 0.48, "steel"), (1.36, 0.4, "sensor"), (1.56, 0.4, "steel"),
                 (1.62, 0.48, "armor"), (2.05, 0.46, "steel"), (2.2, 0.3)], "dark", 18)
    p.box((0, -4.5, 0.62), (1.3, 1.9, 0.24), "frame", 0.06)
    # The core.
    p.lathe((0, 3.0, axis), (0, 12.2, axis), [(0, 0.34), (0.5, 0.34), (0.55, 0.2, "sensor"), (8.6, 0.16, "steel"), (9.2, 0.2)],
            "steel", 16)
    lengths = ((3.0, 6.0, 0.62), (6.08, 9.0, 0.52), (9.08, 11.7, 0.42))
    for k, turn in enumerate((90, 210, 330)):
        t = math.radians(turn)
        out = V(math.cos(t), 0, math.sin(t))
        for i, (y0, y1, wide) in enumerate(lengths):
            r = 0.66 - i * 0.07
            a, b = V(0, y0, axis) + out * r, V(0, y1, axis) + out * (r - 0.05)
            p.beam(a, b, wide, 0.4 - i * 0.05, ("armor", "dark", "armor")[i], 0.08, up=out)
            # A glowing seam down the middle of each rail: this gun runs hot.
            p.beam(a + out * 0.2 + V(0, 0.3, 0), b + out * (0.17 - i * 0.01) - V(0, 0.3, 0), 0.12, 0.06, "heat", 0.01, up=out)
    for y, r in ((3.1, 0.92), (6.0, 0.84), (9.0, 0.74)):
        p.lathe((0, y, axis), (0, y + 0.34, axis), [(0, r - 0.16), (0.06, r), (0.28, r), (0.34, r - 0.16)], "accent" if y == 6.0 else "steel", 18)
    for i in range(12):
        y = 3.7 + i * 0.66
        p.lathe((0, y, axis), (0, y + 0.14, axis), [(0, 0.24), (0.03, 0.33), (0.11, 0.33), (0.14, 0.24)], "chrome", 12)
    # The emitter: a deep lens in a flared collar.
    p.lathe((0, 11.5, axis), (0, 13.0, axis),
            [(0, 0.5), (0.12, 0.7, "bone"), (0.7, 0.78, "bone"), (0.8, 0.66, "accent"), (1.05, 0.66, "dark"), (1.15, 0.8, "dark"),
             (1.5, 0.86, "burnt"), (1.5, 0.6, "recess"), (1.1, 0.42, "sensor"), (1.0, 0.05, "sensor")], "dark", 24)
    # A bipod folded under it, a handle for the free hand, cooling fins and a long sight.
    for s in (1, -1):
        p.beam((s * 0.3, 7.6, 0.72), (s * 0.36, 4.3, 0.6), 0.16, 0.2, "frame", 0.03)
        p.box((s * 0.37, 4.2, 0.58), (0.26, 0.5, 0.3), "dark", 0.05)
    p.box((0, 7.65, 0.78), (0.9, 0.36, 0.3), "frame", 0.05)
    for i in range(12):
        p.box((0, -2.2 + i * 0.3, 2.58), (0.86, 0.09, 0.42), "steel", 0.015)
    p.box((0.62, 1.5, 2.5), (0.3, 2.3, 0.42), "dark", 0.07)
    p.cyl((0.62, 2.62, 2.52), (0.62, 2.8, 2.52), 0.14, "sensor", 14)
    p.pipe([(-0.5, -3.5, 0.95), (-0.95, -2.0, 0.75), (-0.9, 1.5, 0.95), (-0.5, 3.2, 1.1)], 0.11, "recess", ribs=1)
    p.pipe([(0.5, -3.5, 0.95), (0.95, -2.0, 0.7), (0.9, 1.5, 0.85), (0.5, 3.2, 1.05)], 0.11, "accent")
    p.pipe([(0.3, -3.4, 2.1), (0.75, -1.8, 2.35), (0.5, 0.0, 2.6)], 0.07, "steel")
    p.greebles(quad((0.68, 2.6, 1.1), (0.68, -2.8, 1.1), (0.68, -2.8, 1.75), (0.68, 2.6, 1.75))[::-1], 12, hmax=0.12, smax=0.45)
    p.mark((4, 0.4, 1.45), (-1, 0, 0), (0, 0, 1), 1.7, 0.42, "name")
    p.mark((-4, 0.4, 1.45), (1, 0, 0), (0, 0, 1), 1.7, 0.42, "code")


@held
def breakwater(p):
    """A plasma gun as broad as it is long: a comb of slots, each throwing a sheet of light."""
    p.armor([rect_ring(1.0, 0.95, 1.9, -2.0, 0.2, 0.5), rect_ring(1.7, 1.5, 2.3, -2.3, 0.32, 1.0),
             rect_ring(1.7, 1.45, 2.1, -2.2, 0.32, 1.85), rect_ring(1.0, 0.9, 1.3, -1.7, 0.2, 2.25)],
            "dark", 1.3, 0.07, mats={(1, 2): "armor", (1, 6): "armor", (2, 2): "accent", (2, 6): "accent"})
    # Three jaws one over another, each wider at the lip, with the light between them.
    for k, z in enumerate((0.72, 1.4, 2.08)):
        wide = 2.5 if k == 1 else 2.2
        p.loft([[V(x * w, y, z + s) for x, s in ((-0.5, -t), (0.5, -t), (0.5, t), (-0.5, t))]
                for y, w, t in ((1.9, 1.3, 0.2), (3.6, wide * 0.9, 0.24), (4.9, wide, 0.17), (5.0, wide * 0.97, 0.1))], "armor" if k != 1 else "bone")
        for x in (-0.8, -0.27, 0.27, 0.8):
            p.bolt((x, 4.4, z + 0.2), (0, 0, 1), 0.06)
    for z in (1.06, 1.74):
        p.box((0, 3.2, z), (1.7, 2.6, 0.22), "sensor", 0.04)
        for x in (-0.66, -0.22, 0.22, 0.66):
            p.box((x * 1.35, 4.35, z), (0.09, 0.9, 0.36), "steel", 0.02)
    for s in (1, -1):
        p.beam((s * 1.0, 2.2, 1.4), (s * 1.28, 4.5, 1.4), 0.2, 1.5, "dark", 0.06)
        p.piston((s * 1.08, 1.2, 1.9), (s * 1.22, 3.6, 2.0), 0.1)
        # Coils that squeeze the charge before it is let go.
        p.lathe((s * 0.62, -2.1, 1.2), (s * 0.62, -3.5, 1.2),
                [(0, 0.3, "steel"), (0.1, 0.46, "chrome"), (0.3, 0.46, "chrome"), (0.36, 0.36, "sensor"), (0.5, 0.36, "chrome"), (0.56, 0.46, "chrome"),
                 (0.76, 0.46, "chrome"), (0.82, 0.36, "sensor"), (0.96, 0.36, "dark"), (1.02, 0.48, "dark"), (1.3, 0.44, "steel"), (1.4, 0.3)], "steel", 18)
        p.pipe([(s * 0.6, -3.3, 1.5), (s * 0.95, -2.4, 2.2), (s * 0.8, -0.4, 2.3), (s * 0.6, 1.6, 2.1)], 0.1, "accent" if s > 0 else "recess", ribs=s < 0)
    for i in range(7):
        p.box((0, -1.4 + i * 0.36, 2.36), (0.9, 0.1, 0.34), "steel", 0.015)
    p.mark((4, 0.2, 1.4), (-1, 0, 0), (0, 0, 1), 1.3, 0.32, "code")
    p.mark((0, 4.0, 5), (0, 0, -1), (0, 1, 0), 1.2, 0.3, "stripes")


@held
def landslide(p):
    """Three furnaces in a frame. What each lets go of is as big as the furnace."""
    p.armor([rect_ring(1.1, 1.05, 1.7, -2.4, 0.2, 0.5), rect_ring(1.9, 1.7, 1.9, -2.9, 0.35, 1.0),
             rect_ring(1.9, 1.7, 1.8, -2.8, 0.35, 2.1), rect_ring(1.2, 1.1, 1.1, -2.2, 0.25, 2.65)],
            "dark", 1.5, 0.08, mats={(1, 2): "bone", (1, 6): "bone", (2, 2): "armor", (2, 6): "armor"}, vents=((1, 4),))
    for x, z in ((-0.92, 0.95), (0.92, 0.95), (0, 2.45)):
        p.lathe((x, 1.6, z), (x, 5.6, z),
                [(0, 0.5, "steel"), (0.1, 0.78, "armor"), (1.0, 0.84, "accent"), (1.25, 0.84, "steel"), (1.3, 0.66, "sensor"), (1.6, 0.7, "sensor"),
                 (1.9, 0.66, "steel"), (1.95, 0.86, "steel"), (2.2, 0.88, "armor"), (3.5, 0.98, "bone"), (3.85, 1.0, "burnt"), (4.0, 0.92, "burnt"),
                 (3.9, 0.76, "recess"), (2.6, 0.62, "sensor"), (2.5, 0.05, "sensor")], "armor", 24)
        # The cage round the hot part, and the prongs that shape the orb.
        for k in range(6):
            t = math.radians(k * 60 + 30)
            o = V(math.cos(t), 0, math.sin(t))
            p.beam(V(x, 2.65, z) + o * 0.84, V(x, 3.75, z) + o * 0.84, 0.14, 0.12, "frame", 0.02, up=o)
            if k % 2 == 0:
                p.beam(V(x, 4.9, z) + o * 1.0, V(x, 6.2, z) + o * 0.8, 0.42, 0.24, "steel", 0.03, up=o, taper=(0.5, 0.6))
    p.lathe((0, 1.5, 1.45), (0, 4.9, 1.45), [(0, 0.3), (0.1, 0.42), (3.1, 0.36, "dark"), (3.4, 0.2)], "frame", 14)
    for y in (2.2, 4.5):
        p.box((0, y, 1.35), (1.5, 0.3, 0.7), "frame", 0.07)
    # What feeds them.
    for s in (1, -1):
        p.lathe((s * 1.15, -0.6, 2.25), (s * 1.15, -3.3, 2.25), [(0, 0.1, "steel"), (0.2, 0.36, "armor"), (2.2, 0.36, "accent"), (2.35, 0.36, "steel"), (2.7, 0.14)], "armor", 16)
        p.pipe([(s * 1.1, -0.7, 2.2), (s * 1.35, 0.4, 2.0), (s * 1.1, 1.7, 1.5)], 0.14, "recess", ribs=1)
        p.pipe([(s * 0.5, -2.7, 0.9), (s * 1.0, -1.0, 0.55), (s * 0.9, 1.7, 0.6)], 0.1, "steel")
    p.pipe([(0, -2.4, 2.6), (0.1, -0.6, 3.1), (0, 1.7, 2.9)], 0.16, "recess", ribs=1)
    p.greebles(quad((0.5, 0.8, 2.72), (-0.5, 0.8, 2.72), (-0.5, -1.8, 2.72), (0.5, -1.8, 2.72))[::-1], 9, hmax=0.25, smax=0.5)
    p.mark((5, 0.2, 1.5), (-1, 0, 0), (0, 0, 1), 1.5, 0.38, "name")


RACK = (4.05, -0.3, 14.7)


def missile(p, x, z, y, r, paint="armor"):
    """One missile in its tube, nose out at y."""
    p.lathe((x, y - r * 3.0, z), (x, y, z),
            [(0, r * 0.72, paint), (r * 0.9, r * 0.72, "accent"), (r * 1.3, r * 0.72, paint), (r * 2.0, r * 0.52, "steel"),
             (r * 2.6, r * 0.24, "steel"), (r * 2.8, 0.02)], paint, 10)


def monsoon(p):
    """Sixteen missiles a side, four by four, in a launcher as big as the shoulder it stands on."""
    with p.at((4.3, -0.35, 16.05), (10, 0, 0)):
        w, h, d = 3.0, 2.5, 3.3
        front = d / 2
        p.armor([rect_ring(w * 0.84, w * 0.8, front - 0.2, -front, 0.25, -h / 2), rect_ring(w, w * 0.94, front, -front - 0.1, 0.3, -h * 0.3),
                 rect_ring(w, w * 0.94, front, -front - 0.1, 0.3, h * 0.32), rect_ring(w * 0.84, w * 0.8, front - 0.2, -front + 0.15, 0.25, h / 2)],
                "armor", 1.6, 0.08, calm=0.65, skip=(0,), mats={(1, 2): "bone", (1, 6): "bone"}, vents=((1, 4),))
        p.box((0, front - 0.35, 0), (w * 0.93, 0.3, h * 0.92), "recess", 0.06)
        for ix in range(4):
            for iz in range(4):
                x, z = (ix - 1.5) * 0.67, (iz - 1.5) * 0.56
                p.lathe((x, front - 0.6, z), (x, front + 0.12, z),
                        [(0, 0.26, "recess"), (0.5, 0.26, "steel"), (0.72, 0.245, "steel"), (0.7, 0.215, "recess"), (0.0, 0.215, "recess")],
                        "steel", 14, closed=True)
                missile(p, x, z, front + 0.3, 0.27, "bone" if (ix + iz) % 2 else "armor")
        # Hatches on top, for whoever loads it.
        for s in (1, -1):
            p.box((s * 0.62, -0.15, h / 2 + 0.05), (1.05, 2.1, 0.16), "armor", 0.06)
            p.box((s * 0.62, -0.75, h / 2 + 0.15), (0.6, 0.14, 0.1), "steel", 0.03)
            for y in (-1.0, 0.7):
                p.bolt((s * 1.0, y, h / 2 + 0.13), (0, 0, 1), 0.06)
        p.box((0, -0.4, h / 2 + 0.06), (0.16, 1.9, 0.2), "accent", 0.03)
        # The lid, thrown up and back, and what holds it there.
        with p.at((0, front - 0.1, h / 2 + 0.1), (62, 0, 0)):
            p.box((0, 0.75, 0), (w * 0.94, 1.5, 0.2), "armor", 0.07)
            p.box((0, 0.75, 0.12), (w * 0.6, 0.9, 0.1), "accent", 0.04)
            p.box((0, 0.75, -0.12), (w * 0.8, 1.2, 0.08), "frame", 0.03)
        for s in (1, -1):
            p.piston((s * 1.1, -0.2, h / 2 + 0.05), (s * 1.1, front + 0.2, h / 2 + 0.85), 0.09)
            # Blast doors down the sides, and the vents that let the launch out behind.
            p.box((s * (w / 2 + 0.1), 0.1, -0.1), (0.2, 2.0, 1.3), "dark", 0.07)
            for i in range(4):
                p.box((s * (w / 2 + 0.2), -0.5 + i * 0.42, -0.1), (0.08, 0.16, 1.0), "steel", 0.02, rot=(0, 0, s * 25))
            p.nozzle((s * 0.7, -front - 0.05, -0.35), (0, -1, -0.15), 0.42, 0.5, 10, glow=False)
        p.mark((8, -0.3, 0.75), (-1, 0, 0), (0, 0, 1), 1.0, 0.25, "code")
    p.box((4.15, -0.3, 14.85), (1.9, 2.1, 0.4), "frame", 0.1)
    p.beam((3.9, -1.2, 14.6), (4.3, -1.7, 15.6), 0.4, 0.4, "frame", 0.06)


def hammerfall(p):
    """Three missiles a side, each as long as a thigh, in heavy clamped tubes."""
    with p.at((4.2, -0.2, 15.95), (8, 0, 0)):
        for x, z in ((-0.68, -0.42), (0.68, -0.42), (0, 0.72)):
            p.lathe((x, -2.5, z), (x, 2.3, z),
                    [(0, 0.42, "burnt"), (0.12, 0.6, "dark"), (0.9, 0.62, "armor"), (3.6, 0.62, "armor"), (3.7, 0.68, "bone"), (4.3, 0.68, "bone"),
                     (4.42, 0.7, "accent"), (4.75, 0.7, "steel"), (4.8, 0.64, "steel"), (4.75, 0.54, "recess"), (3.4, 0.54, "recess")],
                    "armor", 22)
            # The missile, with half its nose already out.
            p.lathe((x, 0.6, z), (x, 3.0, z),
                    [(0, 0.46, "bone"), (0.95, 0.46, "accent"), (1.2, 0.46, "bone"), (1.6, 0.42, "steel"), (1.68, 0.4, "dark"), (2.1, 0.24, "steel"),
                     (2.35, 0.08, "steel")], "bone", 18)
            # Plates and a hatch round the outside of the tube.
            for k in range(6):
                t = math.radians(k * 60 + 30)
                o = V(math.cos(t), 0, math.sin(t))
                for y0, y1 in ((-1.3, 0.1), (0.62, 1.12)):
                    a, b = V(x, y0, z) + o * 0.61, V(x, y1, z) + o * 0.61
                    p.beam(a, b, 0.42, 0.1, "accent" if y0 > 0 and k % 3 == 0 else "armor", 0.03, up=o)
                p.bolt(V(x, 2.06, z) + o * 0.69, o, 0.06)
            for y in (-1.7, 0.2):
                p.lathe((x, y, z), (x, y + 0.3, z), [(0, 0.62), (0.05, 0.75), (0.25, 0.75), (0.3, 0.62)], "frame", 20)
        # The cradle between them.
        for y in (-1.55, 0.35):
            p.box((0, y, -0.02), (1.3, 0.34, 0.9), "frame", 0.08)
            p.box((0, y, -0.95), (2.1, 0.42, 0.3), "dark", 0.08)
        p.beam((0, -2.0, -0.98), (0, 1.6, -0.98), 0.9, 0.36, "dark", 0.08)
        p.greebles(quad((0.35, 0.1, -0.1), (-0.35, 0.1, -0.1), (-0.35, -1.3, -0.1), (0.35, -1.3, -0.1))[::-1], 6, hmax=0.3, smax=0.4)
        for s in (1, -1):
            p.plate([V(s * 1.42, 1.1, -0.95), V(s * 1.42, -1.6, -0.95), V(s * 1.42, -1.4, 0.0), V(s * 1.42, 0.9, 0.0)], "accent", 0.12, 0.02, n=V(s, 0, 0))
            p.pipe([(s * 0.5, -2.45, -0.5), (s * 0.6, -3.0, -0.8), (s * 0.3, -2.4, -1.15), (0, -1.6, -1.05)], 0.09, "recess", ribs=1)
            p.mark((s * 4, -0.25, -0.48), (-s, 0, 0), (0, 0, 1), 1.5, 0.38, "name")
    p.box((4.15, -0.3, 14.85), (1.8, 2.0, 0.4), "frame", 0.1)


# Legs ------------------------------------------------------------------------------------------
def buttress_thigh(p):
    """A leg like a bridge pier. Everything about it is a slab."""
    cx = 1.95
    p.beam(mech.HIP, mech.KNEE, 1.15, 1.15, "frame", 0.12)
    p.joint((1.7, 0, 8.7), (2.6, 0, 8.7), 0.85)
    p.armor([rect_ring(1.7, 1.6, 1.05, -1.0, 0.35, 5.6, cx + 0.05), rect_ring(2.15, 2.0, 1.45, -1.25, 0.42, 6.5, cx + 0.1),
             rect_ring(2.2, 2.0, 1.45, -1.3, 0.42, 7.6, cx + 0.1), rect_ring(1.7, 1.6, 1.0, -1.0, 0.35, 8.45, cx)],
            "armor", 2.0, 0.1, calm=0.85, mats={(0, i): "dark" for i in range(8)})
    # A second slab stands off the front and one off the side.
    p.armor([rect_ring(1.1, 1.3, 1.75, 1.35, 0.14, 6.1, cx + 0.1), rect_ring(1.45, 1.6, 1.98, 1.4, 0.16, 7.1, cx + 0.1),
             rect_ring(1.2, 1.4, 1.8, 1.35, 0.14, 8.1, cx + 0.1)], "bone", 2.0, 0.08, calm=0.95, mats={(1, i): "accent" for i in (0, 1, 7)})
    p.armor([rect_ring(0.3, 0.3, 0.75, -0.9, 0.09, 6.0, 3.22), rect_ring(0.42, 0.42, 1.1, -1.2, 0.12, 7.2, 3.35),
             rect_ring(0.3, 0.3, 0.8, -0.9, 0.09, 8.3, 3.15)], "armor", 1.8, 0.07, calm=0.8, mats={(1, 6): "accent"})
    for x in (-0.55, 0.55):
        p.piston((cx + x, -1.3, 7.4), (cx + x, -0.95, 5.0), 0.2)
    p.joint((0.95, 0.15, 5.0), (3.0, 0.15, 5.0), 0.82)
    p.mark((cx + 0.1, 5, 6.55), (0, -1, 0), (0, 0, 1), 0.9, 0.22, "small")


def buttress_shin(p):
    cx = 2.05
    p.beam(mech.KNEE, mech.ANKLE, 1.2, 1.2, "frame", 0.12)
    p.armor([rect_ring(2.1, 1.9, 1.2, -1.3, 0.4, 1.35, cx), rect_ring(2.7, 2.3, 1.45, -1.7, 0.5, 2.1, cx),
             rect_ring(2.75, 2.4, 1.55, -1.85, 0.52, 3.3, cx), rect_ring(2.3, 2.1, 1.4, -1.5, 0.45, 4.25, cx),
             rect_ring(1.7, 1.6, 1.05, -0.95, 0.35, 4.75, cx - 0.05)],
            "armor", 2.1, 0.11, 0.036, calm=0.85, vents=((1, 4), (2, 4)), mats={(0, i): "dark" for i in range(8)})
    # The knee: a wedge like a snowplough.
    p.armor([rect_ring(0.9, 1.5, 1.95, 1.1, 0.18, 3.3, cx - 0.05), rect_ring(1.5, 1.8, 2.4, 1.1, 0.28, 4.4, cx - 0.05),
             rect_ring(1.55, 1.8, 2.25, 1.1, 0.28, 5.3, cx - 0.05), rect_ring(1.0, 1.3, 1.65, 1.0, 0.2, 6.05, cx - 0.05)],
            "bone", 2.0, 0.09, calm=0.95, extra=0.1, mats={(1, i): "accent" for i in (0, 1, 7)})
    # A front slab low down, striped, for whatever it kneels on.
    p.armor([rect_ring(1.3, 1.6, 1.75, 1.2, 0.16, 1.2, cx), rect_ring(1.5, 1.8, 1.95, 1.3, 0.18, 2.1, cx),
             rect_ring(1.2, 1.5, 1.85, 1.3, 0.16, 3.05, cx)], "dark", 1.8, 0.08, calm=0.9, extra=0.1)
    p.mark((cx, 5, 2.05), (0, -1, 0), (0, 0, 1), 1.1, 0.28, "stripes")
    # Outriggers fold out from here to brace a landing.
    p.box((cx + 1.5, -0.15, 2.7), (0.5, 1.5, 2.3), "dark", 0.12, taper=(0.8, 0.8))
    p.piston((cx + 1.82, 0.25, 3.7), (cx + 1.7, 0.25, 1.4), 0.2)
    p.piston((cx + 1.82, -0.55, 3.7), (cx + 1.7, -0.55, 1.4), 0.2)
    p.armor([rect_ring(0.26, 0.26, 0.75, -1.05, 0.08, 1.1, cx + 2.1), rect_ring(0.32, 0.32, 0.95, -1.25, 0.1, 2.1, cx + 2.18),
             rect_ring(0.24, 0.24, 0.6, -0.9, 0.08, 3.3, cx + 2.08)], "armor", 1.7, 0.06, calm=0.8, mats={(1, 6): "accent"})
    p.box((cx, -1.7, 3.85), (1.9, 0.8, 0.8), "frame", 0.14)
    for x in (-0.55, 0.55):
        p.nozzle((cx + x, -1.9, 3.6), (0, -0.4, -1), 0.5, 1.15, 12)
    for x in (-0.95, 0.95):
        p.pipe([(cx + x, -0.6, 4.7), (cx + x * 1.15, -1.2, 4.3), (cx + x * 0.9, -1.8, 4.0)], 0.13, "recess", ribs=1)
    p.mark((7, -0.2, 2.2), (-1, 0, 0), (0, 0, 1), 0.9, 0.68, "number")


def buttress_foot(p):
    cx = 2.05
    p.joint((cx - 0.8, -0.1, 1.15), (cx + 0.8, -0.1, 1.15), 0.62)
    p.armor([rect_ring(2.9, 2.6, 1.35, -1.6, 0.4, 0.12, cx), rect_ring(2.8, 2.5, 1.35, -1.55, 0.4, 0.62, cx),
             rect_ring(1.8, 1.6, 0.95, -1.1, 0.3, 1.2, cx)], "dark", 1.6, 0.08)
    p.box((cx, -0.1, 0.09), (2.4, 2.7, 0.18), "recess", 0.05)
    p.armor([rect_ring(1.9, 1.8, 1.55, 0.7, 0.3, 0.8, cx), rect_ring(1.7, 1.6, 1.3, 0.6, 0.3, 1.4, cx),
             rect_ring(1.2, 1.2, 1.1, 0.6, 0.2, 2.0, cx)], "armor", 1.6, 0.08, calm=0.9, mats={(1, 0): "accent"})
    # Two heels, set wide.
    for s in (1, -1):
        x = cx + s * 0.85
        p.armor([rect_ring(0.95, 0.75, -1.2, -2.7, 0.16, 0.08, x), rect_ring(1.0, 0.8, -1.1, -2.65, 0.16, 0.6, x),
                 rect_ring(0.7, 0.6, -0.9, -1.8, 0.12, 1.25, x)], "armor", 1.6, 0.07, calm=0.9)
        p.piston((x, -1.75, 0.95), (cx + s * 0.5, -0.8, 1.9), 0.14)


def buttress_toe(p):
    cx = 2.05
    p.joint((cx - 1.25, 1.2, 0.46), (cx + 1.25, 1.2, 0.46), 0.42)
    for k in (-1, 0, 1):
        x, far = cx + k * 0.95, 3.1 if k == 0 else 2.8
        p.armor([rect_ring(0.72, 0.88, far, 1.3, 0.18, 0.08, x), rect_ring(0.7, 0.86, far - 0.05, 1.3, 0.18, 0.55, x),
                 rect_ring(0.5, 0.72, far - 0.9, 1.3, 0.14, 1.12, x)], "armor", 1.6, 0.07, calm=0.9, mats={(0, 0): "dark"})
        p.box((x, 2.1, 0.08), (0.62, 1.4, 0.14), "recess", 0.04)


def heron_thigh(p):
    """Bone and tendon: a slim strut with its machinery in the open."""
    p.beam(mech.HIP, mech.KNEE, 0.62, 0.72, "frame", 0.1)
    p.joint((1.4, 0, 8.7), (2.2, 0, 8.7), 0.6)
    p.armor([rect_ring(0.8, 0.7, 0.75, -0.1, 0.2, 5.9, 1.85), rect_ring(1.1, 0.95, 1.0, -0.35, 0.26, 7.3, 1.82),
             rect_ring(1.15, 1.0, 0.9, -0.55, 0.28, 8.0, 1.8), rect_ring(0.85, 0.8, 0.6, -0.5, 0.22, 8.6, 1.75)],
            "armor", 1.7, 0.06, calm=0.85, mats={(1, i): "bone" for i in range(8)} | {(0, i): "dark" for i in range(8)})
    for x in (-0.28, 0.28):
        p.piston((1.82 + x, -0.7, 8.1), (1.85 + x, -0.45, 5.2), 0.15, 0.6)
    p.pipe([(2.2, -0.3, 8.0), (2.5, -0.5, 7.0), (2.3, -0.3, 5.6)], 0.08, "accent")
    p.lathe((1.86, 0.1, 5.5), (1.86, 0.1, 6.0), [(0, 0.42), (0.08, 0.52), (0.4, 0.52), (0.5, 0.42)], "steel", 18)
    p.joint((1.35, 0.15, 5.0), (2.35, 0.15, 5.0), 0.56)


def heron_shin(p):
    cx = 1.92
    p.beam(mech.KNEE, mech.ANKLE, 0.55, 0.6, "frame", 0.1)
    p.armor([rect_ring(0.55, 0.6, 0.5, -0.2, 0.14, 1.5, cx), rect_ring(0.8, 0.8, 0.85, -0.35, 0.2, 2.9, cx),
             rect_ring(0.95, 0.9, 1.0, -0.4, 0.24, 4.2, cx), rect_ring(0.8, 0.75, 0.75, -0.35, 0.2, 4.7, cx)],
            "armor", 1.9, 0.06, 0.026, calm=0.85, mats={(0, i): "dark" for i in range(8)} | {(2, i): "bone" for i in range(8)})
    # A knee drawn up to a point.
    p.armor([rect_ring(0.4, 0.6, 1.15, 0.6, 0.1, 3.7, cx), rect_ring(0.72, 0.8, 1.45, 0.6, 0.16, 4.7, cx),
             rect_ring(0.6, 0.7, 1.35, 0.6, 0.14, 5.5, cx), rect_ring(0.16, 0.24, 1.0, 0.7, 0.04, 6.7, cx)],
            "accent", 1.7, 0.06, calm=0.95, extra=0.05)
    # The spring behind it: a long blade that takes the landing, and what loads it.
    p.armor([rect_ring(0.2, 0.2, -0.7, -1.0, 0.05, 0.9, cx), rect_ring(0.34, 0.3, -1.05, -1.65, 0.08, 2.4, cx),
             rect_ring(0.36, 0.3, -1.05, -1.9, 0.08, 3.6, cx), rect_ring(0.2, 0.18, -0.55, -1.6, 0.05, 5.3, cx)],
            "dark", 1.8, 0.05, calm=0.8, mats={(1, 4): "accent", (2, 4): "accent"})
    for s in (1, -1):
        p.piston((cx + s * 0.3, -1.3, 3.9), (cx + s * 0.3, -0.3, 1.5), 0.12, 0.6)
        p.nozzle((cx + s * 0.42, -1.0, 3.3), (s * 0.12, -0.45, -1), 0.3, 1.05, 10)
        p.box((cx + s * 0.36, -0.75, 3.55), (0.34, 0.7, 0.5), "frame", 0.07)
    p.pipe([(cx + 0.45, 0.2, 4.6), (cx + 0.6, -0.1, 3.4), (cx + 0.4, 0.0, 1.8)], 0.07, "steel")
    p.mark((5, 0.35, 3.4), (-1, 0, 0), (0, 0, 1), 0.8, 0.2, "code")


def heron_foot(p):
    cx = 1.98
    p.joint((cx - 0.42, -0.1, 1.15), (cx + 0.42, -0.1, 1.15), 0.42)
    p.armor([rect_ring(1.0, 0.7, 1.15, -0.8, 0.2, 0.15, cx), rect_ring(0.95, 0.65, 1.1, -0.75, 0.2, 0.5, cx),
             rect_ring(0.6, 0.55, 0.6, -0.5, 0.15, 1.05, cx)], "dark", 1.2, 0.05)
    p.armor([rect_ring(0.75, 0.7, 1.1, 0.5, 0.15, 0.7, cx), rect_ring(0.6, 0.55, 0.9, 0.4, 0.14, 1.3, cx),
             rect_ring(0.3, 0.3, 0.75, 0.45, 0.08, 2.1, cx)], "bone", 1.4, 0.05, calm=0.95)
    # One long heel, like a spur.
    p.armor([rect_ring(0.4, 0.2, -0.6, -2.7, 0.07, 0.06, cx), rect_ring(0.42, 0.22, -0.55, -2.5, 0.07, 0.34, cx),
             rect_ring(0.32, 0.25, -0.45, -1.1, 0.07, 0.95, cx)], "armor", 1.6, 0.04, calm=0.95)
    p.piston((cx, -1.2, 0.7), (cx, -0.45, 1.75), 0.1)


def heron_toe(p):
    cx = 1.98
    p.joint((cx - 0.55, 1.1, 0.42), (cx + 0.55, 1.1, 0.42), 0.28)
    for s in (1, -1):
        with p.at((cx + s * 0.24, 1.1, 0), (0, 0, -s * 9)):
            p.armor([rect_ring(0.2, 0.46, 2.45, 0.05, 0.06, 0.08), rect_ring(0.18, 0.44, 2.35, 0.05, 0.06, 0.32),
                     rect_ring(0.14, 0.34, 1.0, 0.05, 0.05, 0.82)], "armor", 1.6, 0.045, calm=0.95, mats={(1, 0): "accent"})


def legs(kind):
    joints = (("thigh", mech.HIP, "pelvis"), ("shin", mech.KNEE, "thigh"), ("foot", mech.ANKLE, "shin"), ("toe", mech.TOE, "foot"))
    return [(name, globals()[f"{kind}_{name}"], pivot, parent) for name, pivot, parent in joints]


# Torso -----------------------------------------------------------------------------------------
def rampart(p):
    """A chest like a gatehouse: slabs over slabs, and a cockpit that hides behind them."""
    for i in range(3):
        z = 9.85 + i * 0.36
        p.lathe((0, 0, z), (0, 0, z + 0.33), [(0, 1.0), (0.06, 1.2), (0.26, 1.2), (0.33, 1.0)], "frame" if i % 2 else "steel", 24)
    p.armor([rect_ring(1.5, 1.5, 1.35, -1.0, 0.25, 9.75), rect_ring(2.3, 2.1, 1.75, -1.1, 0.35, 10.7),
             rect_ring(2.6, 2.4, 1.8, -1.1, 0.35, 11.3)], "dark", 1.3, 0.08, mats={(0, 0): "armor", (1, 0): "accent"})
    p.armor([rect_ring(3.0, 2.8, 1.3, -1.15, 0.45, 10.9), rect_ring(4.1, 3.8, 1.8, -1.3, 0.55, 11.8),
             rect_ring(4.4, 4.1, 1.9, -1.4, 0.55, 13.1), rect_ring(3.8, 3.7, 1.3, -1.3, 0.5, 14.25)], "dark", 1.4, 0.07)
    for s in (1, -1):
        with p.at(scale=(s, 1, 1)):
            p.piston((0.95, 0.95, 9.8), (1.3, 1.2, 11.2), 0.17)
            p.piston((0.95, -0.85, 9.8), (1.3, -0.95, 11.2), 0.17)
            # The great breast slab, and a smaller one hung over it.
            lo = [V(0.5, 2.1, 11.3), V(2.2, 1.75, 11.5), V(2.25, 0.9, 11.5), V(0.5, 0.9, 11.3)]
            m1 = [V(0.5, 2.95, 12.1), V(2.65, 2.35, 12.25), V(2.7, 0.9, 12.25), V(0.5, 0.9, 12.1)]
            m2 = [V(0.5, 2.9, 13.35), V(2.6, 2.25, 13.45), V(2.65, 0.8, 13.45), V(0.5, 0.8, 13.35)]
            hi = [V(0.5, 1.5, 14.45), V(2.05, 1.2, 14.4), V(2.1, 0.3, 14.4), V(0.5, 0.3, 14.45)]
            p.armor([lo, m1, m2, hi], "armor", 2.3, 0.11, calm=0.9, extra=0.2, caps=("dark", "armor"), mats={(0, i): "dark" for i in range(4)})
            a, b, c, d = (q + V(0.1, 0.34, 0) for q in (m1[0], m1[1], m2[1], m2[0]))
            a, b, c, d = a.lerp(b, 0.1), a.lerp(b, 0.86), d.lerp(c, 0.86), d.lerp(c, 0.1)
            n = V(0.27, 0.96, 0.02).normalized()
            p.loft([[q - n * 0.3 for q in (a, b, c, d)], [a, b, c, d]], "dark")
            p.plate([a, b, c, d], "bone", 0.12, 0.03, 0.05, n=n)
            low, high = a.lerp(d, 0.36), a.lerp(d, 0.62)
            p.plate([q + n * 0.12 for q in (low, b.lerp(c, 0.36), b.lerp(c, 0.62), high)], "accent", 0.05, 0.03, n=n)
            for u, w in ((0.08, 0.1), (0.92, 0.1), (0.08, 0.9), (0.92, 0.9)):
                p.bolt(a.lerp(b, u).lerp(d.lerp(c, u), w) + n * 0.12, n, 0.08)
            # Ribs of armor down the flank, one lapped over the next.
            for k in range(3):
                z = 11.2 + k * 0.62
                p.armor([rect_ring(0.34, 0.34, 1.35, -1.0, 0.1, z, 2.2 + k * 0.12), rect_ring(0.4, 0.4, 1.4, -1.05, 0.12, z + 0.34, 2.3 + k * 0.12),
                         rect_ring(0.24, 0.24, 1.25, -0.95, 0.08, z + 0.66, 2.24 + k * 0.12)], "armor" if k != 1 else "dark", 1.8, 0.05, calm=0.9)
            # A collar as high as the jaw.
            p.armor([rect_ring(0.6, 0.6, 1.75, -1.0, 0.14, 13.95, 1.25), rect_ring(0.55, 0.55, 1.95, -1.15, 0.14, 14.75, 1.42),
                     rect_ring(0.3, 0.3, 1.4, -1.1, 0.08, 15.6, 1.55)], "armor", 1.9, 0.07, calm=0.95, mats={(1, 6): "accent", (1, 2): "accent"})
            p.joint((1.7, -0.1, 13.0), (2.6, -0.1, 13.0), 0.85)
    # Between the slabs: a narrow keel, and a slit to see through.
    p.armor([rect_ring(0.7, 1.0, 2.1, 0.8, 0.14, 11.0), rect_ring(0.9, 1.1, 3.1, 0.8, 0.2, 12.0),
             rect_ring(0.9, 1.1, 3.2, 0.8, 0.2, 13.2), rect_ring(0.8, 1.0, 1.9, 0.6, 0.16, 14.5)],
            "armor", 1.8, 0.09, calm=0.95, extra=0.1, mats={(0, 0): "dark", (1, 0): "accent"})
    p.box((0, 3.22, 13.0), (0.5, 0.14, 0.1), "sensor", 0.02)
    p.box((0, 3.24, 12.78), (0.62, 0.16, 0.16), "dark", 0.03)
    p.lathe((0, 0.15, 14.2), (0, 0.15, 14.75), [(0, 0.7), (0.12, 0.7), (0.18, 0.56, "recess"), (0.3, 0.6), (0.55, 0.42)], "frame", 20)
    p.mark((1.7, 6, 13.2), (0, -1, 0), (0, 0, 1), 1.0, 0.25, "name")
    p.mark((-1.7, 6, 12.45), (0, -1, 0), (0, 0, 1), 0.62, 0.46, "number")
    mech.backpack(p)


def crucible(p):
    """A furnace with a chest hung round it. The plates are thin and stand off, and the reactor shows between."""
    for i in range(4):
        z = 9.85 + i * 0.27
        p.lathe((0, 0, z), (0, 0, z + 0.24), [(0, 0.66), (0.05, 0.8), (0.17, 0.8), (0.24, 0.66)], "frame" if i % 2 else "steel", 24)
    # The reactor: an upright vessel in hoops, lit between them.
    p.lathe((0, 0.1, 10.8), (0, 0.1, 14.3),
            [(0, 0.7, "steel"), (0.15, 1.3, "frame"), (0.45, 1.42, "steel"), (0.5, 1.22, "heat"), (0.95, 1.26, "steel"), (1.0, 1.5, "steel"),
             (1.2, 1.5, "steel"), (1.25, 1.28, "heat"), (1.75, 1.28, "steel"), (1.8, 1.5, "steel"), (2.0, 1.5, "steel"), (2.05, 1.26, "heat"),
             (2.5, 1.2, "steel"), (2.55, 1.4, "frame"), (3.0, 1.25, "dark"), (3.5, 0.7)], "steel", 32)
    for i in range(10):
        t = 2 * math.pi * (i + 0.5) / 10
        c, k = math.cos(t), math.sin(t)
        p.beam((1.46 * c, 0.1 + 1.46 * k, 11.2), (1.46 * c, 0.1 + 1.46 * k, 13.45), 0.12, 0.16, "frame", 0.02, up=(c, k, 0))
    for s in (1, -1):
        with p.at(scale=(s, 1, 1)):
            p.piston((0.7, 0.7, 9.75), (0.9, 0.95, 11.0), 0.12)
            p.piston((0.7, -0.7, 9.75), (0.9, -0.8, 11.0), 0.12)
            p.pipe([(0.95, 0.1, 9.6), (1.35, 0.2, 10.3), (1.25, 0.2, 11.1)], 0.13, "recess", ribs=1)
            # A shell of three thin plates, open at the seams.
            p.armor([rect_ring(0.9, 0.7, 1.9, 1.55, 0.1, 11.0, 0.85), rect_ring(1.35, 1.1, 2.35, 1.75, 0.13, 11.8, 1.02),
                     rect_ring(1.2, 1.0, 2.2, 1.7, 0.12, 12.35, 1.06)], "armor", 1.7, 0.06, calm=0.9, extra=0.1)
            p.armor([rect_ring(1.3, 1.1, 2.3, 1.7, 0.13, 12.55, 1.1), rect_ring(1.45, 1.2, 2.15, 1.6, 0.13, 13.2, 1.15),
                     rect_ring(0.9, 0.8, 1.3, 0.9, 0.1, 14.1, 1.0)], "bone", 1.7, 0.06, calm=0.9, extra=0.1, mats={(1, i): "armor" for i in range(8)})
            p.armor([rect_ring(0.3, 0.3, 0.85, -0.9, 0.08, 11.3, 1.95), rect_ring(0.42, 0.42, 1.15, -1.1, 0.1, 12.3, 2.1),
                     rect_ring(0.3, 0.3, 0.9, -0.95, 0.08, 12.75, 2.05)], "armor", 1.6, 0.05, calm=0.85, mats={(1, 6): "accent", (1, 2): "accent"})
            for z in (11.6, 12.9):
                p.beam((1.2, 1.0, z), (1.35, 1.75, z), 0.2, 0.2, "frame", 0.03)
                p.beam((1.35, -0.2, z - 0.1), (1.95, -0.2, z - 0.1), 0.24, 0.2, "frame", 0.03)
            p.box((1.62, 2.25, 12.45), (0.5, 0.1, 0.1), "sensor", 0.02, rot=(0, 0, -20))
            # Shoulder beams, and chimneys behind them.
            p.beam((0.5, -0.1, 13.75), (2.2, -0.1, 13.3), 0.8, 0.45, "dark", 0.1)
            p.joint((1.7, -0.1, 13.0), (2.6, -0.1, 13.0), 0.72)
            p.lathe((0.95, -0.75, 13.8), (1.15, -1.1, 15.3), [(0, 0.3, "steel"), (0.2, 0.36, "burnt"), (1.2, 0.33, "steel"), (1.3, 0.4, "steel"), (1.5, 0.38, "burnt"),
                    (1.5, 0.26, "recess"), (0.9, 0.24, "heat"), (0.88, 0.02, "heat")], "steel", 16)
            p.armor([rect_ring(0.3, 0.3, 1.1, -0.4, 0.08, 14.0, 1.0), rect_ring(0.22, 0.22, 1.15, -0.5, 0.06, 14.75, 1.12)],
                    "armor", 1.5, 0.05, calm=0.95, mats={(0, 6): "accent", (0, 2): "accent"})
    p.armor([rect_ring(0.55, 0.8, 1.75, 1.3, 0.1, 10.9), rect_ring(0.8, 0.95, 2.6, 1.5, 0.16, 11.9),
             rect_ring(0.8, 0.95, 2.7, 1.5, 0.16, 12.8), rect_ring(0.55, 0.8, 1.7, 1.0, 0.12, 14.0)], "armor", 1.6, 0.07, calm=0.95, extra=0.1,
            mats={(0, 0): "dark", (2, 0): "dark"})
    p.box((0, 2.7, 12.3), (0.42, 0.14, 0.5), "accent", 0.04)
    p.lathe((0, 0.15, 14.1), (0, 0.15, 14.75), [(0, 0.62), (0.15, 0.62), (0.2, 0.5, "recess"), (0.35, 0.52), (0.65, 0.4)], "frame", 20)
    p.mark((-1.2, 6, 13.0), (0, -1, 0), (0, 0, 1), 0.66, 0.5, "number")
    p.mark((1.2, 6, 11.75), (0, -1, 0), (0, 0, 1), 0.7, 0.34, "hot")
    mech.backpack(p)


def lookout(p):
    """Mostly telescope. The head is what is left over once the long barrel is in it."""
    p.loft([rect_ring(0.7, 0.75, 0.8, -0.6, 0.15, 14.65), rect_ring(1.0, 1.0, 1.1, -0.85, 0.2, 15.2),
            rect_ring(0.95, 0.95, 1.05, -0.85, 0.2, 15.75)], "recess")
    p.armor([rect_ring(0.4, 0.66, 1.05, -0.5, 0.1, 14.62), rect_ring(0.62, 0.9, 1.4, -0.75, 0.16, 14.95),
             rect_ring(0.7, 0.98, 1.3, -0.85, 0.18, 15.25)], "armor", 1.1, 0.045, 0.02, calm=0.9, extra=0.0, mats={0: "dark"})
    # The barrel of the great lens, on the right, run out past the brow and balanced behind.
    x, z = 0.4, 15.62
    p.lathe((x, -1.5, z), (x, 2.05, z),
            [(0, 0.2, "steel"), (0.1, 0.32, "dark"), (0.6, 0.34, "steel"), (0.68, 0.42, "bone"), (1.7, 0.44, "bone"), (1.78, 0.36, "steel"), (2.3, 0.36, "accent"),
             (2.5, 0.36, "steel"), (2.56, 0.46, "armor"), (3.4, 0.5, "steel"), (3.55, 0.48, "steel"), (3.5, 0.4, "recess"), (3.2, 0.36, "sensor"), (3.26, 0.02, "sensor")],
            "steel", 24)
    for i in range(12):
        t = 2 * math.pi * i / 12
        p.box((x + 0.49 * math.cos(t), 1.35, z + 0.49 * math.sin(t)), (0.09, 0.4, 0.09), "dark", 0.02, rot=(0, -math.degrees(t), 0))
    # A narrow brow beside it, with three small lenses in a column under its edge.
    p.armor([rect_ring(0.62, 0.72, 1.2, -0.95, 0.14, 15.5, -0.32), rect_ring(0.6, 0.7, 1.0, -1.1, 0.14, 15.95, -0.32),
             rect_ring(0.3, 0.4, 0.3, -1.0, 0.08, 16.3, -0.3)], "bone", 1.3, 0.045, 0.02, calm=0.9, extra=0.1)
    p.box((-0.28, 1.06, 15.36), (0.5, 0.2, 0.36), "dark", 0.04)
    for dx, dz, r in ((-0.42, 15.42, 0.07), (-0.24, 15.3, 0.1), (-0.08, 15.45, 0.055)):
        p.cyl((dx, 1.12, dz), (dx, 1.25, dz), r + 0.03, "steel", 14)
        p.cyl((dx, 1.2, dz), (dx, 1.28, dz), r, "sensor", 14)
    # Two long masts swept back, and a dish folded flat against the side.
    for dx, dy, top in ((-0.5, -0.7, 18.3), (-0.22, -0.95, 17.5)):
        p.box((dx, dy, 16.1), (0.16, 0.36, 0.34), "dark", 0.03)
        p.beam((dx, dy, 16.2), (dx * 1.25, dy - 0.9, top), 0.07, 0.16, "armor", 0.015, taper=(0.4, 0.35))
    p.lathe((-0.55, -0.1, 15.55), (-0.82, -0.1, 15.55), [(0, 0.1, "steel"), (0.08, 0.4, "armor"), (0.2, 0.46, "steel"), (0.24, 0.42, "dark"), (0.16, 0.1, "steel"), (0.27, 0.05)],
            "armor", 22)
    p.armor([rect_ring(0.12, 0.12, 0.6, -0.8, 0.04, 14.85, 0.6), rect_ring(0.18, 0.18, 0.4, -1.1, 0.05, 15.15, 0.66)], "armor", 1.0, 0.035, 0.018, calm=0.8, extra=0)
    p.pipe([(x, -1.3, 15.45), (0.3, -1.45, 15.0), (0.1, -0.9, 14.7)], 0.07, "recess", ribs=1)


# Arms ------------------------------------------------------------------------------------------
def stonemason_shoulder(p):
    """A pauldron like a block of cut stone, stepped, with a buffer behind it to take the kick."""
    p.beam((2.6, -0.1, 13.0), (4.4, -0.1, 13.0), 1.1, 1.1, "frame", 0.12)
    p.joint((3.4, -0.1, 13.0), (4.6, -0.1, 13.0), 0.85)
    p.armor([rect_ring(2.2, 2.2, 1.6, -1.75, 0.35, 11.5, 4.95), rect_ring(2.75, 2.75, 2.0, -2.15, 0.42, 12.4, 4.8),
             rect_ring(2.8, 2.8, 2.0, -2.15, 0.42, 13.9, 4.5), rect_ring(2.3, 2.3, 1.5, -1.65, 0.36, 14.5, 4.2)],
            "armor", 2.1, 0.1, 0.036, calm=0.85, extra=0.2, caps=(None, "dark"), skip=(2,),
            mats={(0, i): "dark" for i in range(8)} | {(2, i): "bone" for i in range(8)}, vents=((0, 0), (0, 4)))
    # Two slabs over the outer face.
    for z0, z1, x0, x1, paint in ((11.8, 12.85, 6.35, 6.45, "accent"), (12.95, 13.95, 6.45, 6.2, "armor")):
        a = quad((x0, 1.45, z0), (x0, -1.6, z0), (x1, -1.6, z1), (x1, 1.45, z1))
        p.loft([a, [q + V(0.26, 0, 0) for q in a]], "dark")
        p.plate([q + V(0.26, 0, 0) for q in a], paint, 0.09, 0.03, 0.04, n=V(1, 0, 0))
        for y in (-1.3, 1.15):
            p.bolt((x0 + 0.36, y, z0 + 0.25), (1, 0, 0), 0.08)
    for y in (-0.7, 0.55):
        p.nozzle((5.7, y, 11.8), (0.8, 0, -0.6), 0.4, 0.62, 10)
    # Recoil buffers.
    for x in (4.2, 5.2):
        p.lathe((x, -2.0, 12.6), (x, -3.0, 12.6), [(0, 0.34), (0.1, 0.42, "dark"), (0.6, 0.42, "accent"), (0.7, 0.42, "steel"), (0.75, 0.3), (1.0, 0.26)], "steel", 16)
    p.mark((4.8, 5, 13.1), (0, -1, 0), (0, 0, 1), 1.5, 1.12, "number")
    p.box((4.05, -0.3, 14.62), (1.5, 1.8, 0.42), "frame", 0.08)


def stonemason_upper_arm(p):
    p.beam((4.05, -0.1, 12.9), mech.ELBOW, 0.95, 1.0, "frame", 0.1)
    p.armor([rect_ring(1.5, 1.5, 0.85, -1.05, 0.26, 10.3, 4.1), rect_ring(1.8, 1.8, 1.05, -1.25, 0.3, 11.1, 4.15),
             rect_ring(1.65, 1.65, 0.9, -1.1, 0.28, 12.1, 4.1)], "dark", 1.4, 0.08)
    for x in (3.7, 4.5):
        p.piston((x, 0.98, 11.3), (x, 0.7, 9.9), 0.17)
    p.pipe([(4.1, -1.15, 11.3), (4.1, -1.35, 10.4), (4.1, -0.8, 9.6)], 0.14, "recess", ribs=1)
    p.joint((3.2, -0.1, 9.75), (4.95, -0.1, 9.75), 0.72)


def stonemason_forearm(p):
    """Thicker than the arm above it, with a brace that locks when a big gun goes off."""
    cx = 4.15
    p.beam(mech.ELBOW, mech.WRIST, 0.9, 0.9, "frame", 0.1)
    p.armor([rect_ring(1.35, 1.35, 0.95, -0.85, 0.26, 6.95, cx), rect_ring(2.0, 2.0, 1.3, -1.15, 0.38, 7.6, cx),
             rect_ring(2.15, 2.15, 1.3, -1.45, 0.4, 8.8, cx), rect_ring(1.7, 1.7, 0.95, -1.3, 0.32, 9.6, cx)],
            "armor", 1.9, 0.1, calm=0.85, mats={(0, i): "dark" for i in range(8)}, vents=((1, 4),))
    p.armor([rect_ring(0.42, 0.42, 0.9, -0.95, 0.12, 6.9, cx + 1.2), rect_ring(0.6, 0.6, 1.15, -1.3, 0.15, 8.2, cx + 1.38),
             rect_ring(0.46, 0.46, 0.8, -1.5, 0.12, 10.1, cx + 1.3)], "bone", 2.0, 0.08, calm=0.9, mats={(0, 6): "accent", (0, 0): "accent"})
    for z in (7.5, 9.0):
        p.box((cx, 1.32, z), (1.3, 0.24, 0.42), "steel", 0.06)
        for x in (-0.45, 0.45):
            p.bolt((cx + x, 1.44, z), (0, 1, 0), 0.08)
    p.piston((cx - 0.75, -1.2, 9.6), (cx - 0.5, -0.85, 7.0), 0.17)
    p.piston((cx + 0.45, -1.45, 9.5), (cx + 0.35, -0.95, 7.0), 0.17)
    p.cyl((cx, 0.05, 6.65), (cx, 0.05, 7.05), 0.6, "steel", 20)
    p.mark((8, -0.1, 8.6), (-1, 0, 0), (0, 0, 1), 1.0, 0.25, "code")


# Engines ---------------------------------------------------------------------------------------
class Bigger:
    """The standard engine and all that hangs on it, resized about its mount and moved off a little."""

    def __init__(self, scale, off, extra):
        self.scale, self.off, self.extra = scale, off, extra

    def frame(self, p):
        return p.at([e + o for e, o in zip(mech.ENGINE, self.off)], scale=self.scale)

    def point(self, at):
        return tuple(e + o + (a - e) * k for a, e, o, k in zip(at, mech.ENGINE, self.off, self.scale))

    def wrap(self, build, *more):
        def built(p):
            with self.frame(p), p.at([-e for e in mech.ENGINE]):
                build(p, *more)
        return built

    def engine(self, p):
        self.wrap(mech.engine)(p)
        # A stub to the mount, wherever the engine has gone.
        x, y, z = mech.ENGINE
        p.beam((x - 0.5, y + 0.1, z), (x + self.off[0], y + self.off[1], z + self.off[2]), 0.7, 0.8, "frame", 0.1)
        with self.frame(p):
            self.extra(p)

    def pieces(self):
        out = [("engine", self.engine, mech.ENGINE, "torso"), ("fan", self.wrap(mech.fan), self.point(mech.ENGINE), "engine")]
        for i in range(mech.PETALS):
            out.append((f"petal{i}", self.wrap(mech.petal, i), self.point(mech.petal_pivot(i)[0]), "engine"))
        for i in range(len(mech.VANES)):
            out.append((f"vane{i}", self.wrap(mech.vane, i), self.point(mech.vane_pivot(i)[0]), "engine"))
        return out


def thunderhead(p):
    """Four boosters strapped round the outside, and a hoop to hold them."""
    for turn in (-8, 28, 64, 100):
        with p.at(rot=(0, 0, turn)):
            p.lathe((1.98, 0, 1.0), (1.98, 0, -3.0), [(0, 0.05, "accent"), (0.25, 0.2, "accent"), (0.7, 0.34, "bone"), (1.0, 0.36, "armor"), (3.2, 0.36, "dark"),
                    (3.5, 0.3, "steel"), (4.0, 0.28, "steel")], "armor", 16)
            p.nozzle((1.98, 0, -2.9), (0.06, 0, -1), 0.36, 1.1, 10)
            for z in (0.0, -1.9):
                p.beam((1.35, 0, z), (1.98, 0, z), 0.34, 0.3, "frame", 0.05)
                p.lathe((1.98, 0, z - 0.14), (1.98, 0, z + 0.14), [(0, 0.38), (0.04, 0.44), (0.24, 0.44), (0.28, 0.38)], "steel", 16)


def dragonfly(p):
    """Two long thin wings of armor, and small jets that look sideways."""
    for turn, reach in ((20, 1.0), (62, 0.85)):
        with p.at(rot=(0, 0, turn)):
            p.armor([rect_ring(0.9, 0.9, 0.09, -0.09, 0.03, -4.6 * reach, 3.6 * reach), rect_ring(1.4, 1.4, 0.12, -0.12, 0.04, -2.2, 2.6 * reach),
                     rect_ring(1.0, 1.0, 0.14, -0.14, 0.04, 0.4, 1.75), rect_ring(0.4, 0.4, 0.1, -0.1, 0.03, 1.6, 1.45)],
                    "armor", 1.9, 0.04, calm=0.9, extra=0.1, mats={(0, i): "accent" for i in range(8)})
    for turn in (-20, 42, 90):
        with p.at(rot=(0, 0, turn)):
            for z in (1.35, 0.55):
                p.nozzle((1.45, 0, z), (1, 0, -0.25), 0.26, 0.55, 8)


# The pieces of the mech that there is one of.
CENTRAL = ("pelvis", "torso", "head", "gate_upper", "gate_lower", "great", "bolt")

# By item: the piece's name, what builds it, its pivot and what it hangs from.
PIECES = {
    "sunspear": [("gun", mech.lance, GRIP, "hand")],
    "daybreaker": [("gun", daybreaker, GRIP, "hand")],
    "millstone": [("gun", mech.rotary, GRIP, "hand"), ("barrels", mech.barrels, (4.1, 0.5, 7.35), "gun")],
    "bellringer": [("gun", bellringer, GRIP, "hand")],
    "breakwater": [("gun", breakwater, GRIP, "hand")],
    "landslide": [("gun", landslide, GRIP, "hand")],
    "monsoon": [("rack", monsoon, RACK, "shoulder")],
    "hammerfall": [("rack", hammerfall, RACK, "shoulder")],
    "buttress": legs("buttress"),
    "heron": legs("heron"),
    "rampart": [("torso", rampart, (0, 0, 9.9), "pelvis")],
    "crucible": [("torso", crucible, (0, 0, 9.9), "pelvis")],
    "portcullis": portcullis.PIECES,
    "lookout": [("head", lookout, (0, 0.15, 14.65), "torso")],
    "stonemason": [
        ("shoulder", stonemason_shoulder, mech.SHOULDER, "torso"),
        ("upper_arm", stonemason_upper_arm, (4.05, -0.1, 13.0), "shoulder"),
        ("forearm", stonemason_forearm, mech.ELBOW, "upper_arm"),
    ],
    "thunderhead": Bigger((1.2, 1.2, 1.12), (0.55, -0.5, 0.3), thunderhead).pieces(),
    "dragonfly": Bigger((0.74, 0.74, 1.05), (-0.05, 0.2, 0.2), dragonfly).pieces(),
    **arsenal.PIECES,
    "plumbline": plumbline.PIECES,
}


# Pieces that move away from the rest of their item, so neither may leave its shade on the other.
APART = ("gate_upper", "gate_lower", "chestgun", "leaf0", "leaf1", "drone0", "drone1", "drone2")


def seen_together(parts):
    """The pieces in lists that shade each other: one item, on one side of the mech."""
    groups = {}
    for part in parts:
        item, name = part.name.split("/")
        base = name.removesuffix("_R").removesuffix("_L")
        groups.setdefault((item, name[-1], base if base in APART else ""), []).append(part)
    return list(groups.values())


def build_parts(only=None):
    """Every piece, or those of the items in `only`."""
    parts = []
    for item, pieces in PIECES.items():
        if only and item not in only:
            continue
        for name, build, pivot, parent in pieces:
            own = f"{item}/" if any(parent == other[0] for other in pieces) else ""
            if name in CENTRAL:
                part = Part(f"{item}/{name}", pivot, own + parent)
                build(part)
                part.finish()
                parts.append(part)
                continue
            for side, letter in ((1, "R"), (-1, "L")):
                hangs = own + parent if parent in CENTRAL else f"{own}{parent}_{letter}"
                parts.append(mirrored(build, f"{item}/{name}_{letter}", pivot, hangs, side))
    return parts
