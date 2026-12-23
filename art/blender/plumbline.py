"""Plumbline, a rail gun for both hands: `great` is the gun and `bolt` the breech that slides back to load it.

Built like Solstice in great.py, round a bore that runs along +y through the origin, and held by the
same two posts.
"""

import math

from great import AXIS, GRIPS, post
from kit import V, rect_ring
from mech import quad

END = 14.6     # the muzzle
BACK = -1.0    # where the bolt starts


def plumbline(p):
    """Two rails as long as the mech is tall, dead straight, in a truss that keeps them so."""
    # The body: narrow and deep, like the keel of a ship.
    p.armor([rect_ring(0.8, 0.8, 3.2, -0.7, 0.18, -1.35), rect_ring(1.35, 1.3, 3.9, -1.0, 0.3, -0.7),
             rect_ring(1.35, 1.3, 3.9, -1.0, 0.3, 0.45), rect_ring(0.8, 0.8, 3.0, -0.4, 0.18, 1.0)],
            "dark", 1.5, 0.08, mats={(0, 2): "armor", (0, 6): "armor", (1, 2): "bone", (1, 6): "bone", (2, 2): "armor", (2, 6): "armor", (1, 0): "accent"})
    # The rails: one above and one below the bore, burning along their inner faces.
    for s in (1, -1):
        for y0, y1, tall, paint in ((3.7, 7.2, 0.62, "armor"), (7.26, 10.6, 0.54, "dark"), (10.66, END - 0.9, 0.46, "armor")):
            p.beam((0, y0, s * 0.62), (0, y1, s * 0.6), 0.62, tall, paint, 0.08, up=(0, 0, 1))
            p.beam((0, y0 + 0.2, s * (0.66 + tall / 2)), (0, y1 - 0.2, s * (0.64 + tall / 2)), 0.3, 0.12, "accent" if paint == "dark" else "steel", 0.03, up=(0, 0, 1))
        p.beam((0, 3.6, s * 0.27), (0, END - 0.5, s * 0.27), 0.3, 0.14, "chrome", 0.02, up=(0, 0, 1))
        p.beam((0, 3.8, s * 0.195), (0, END - 0.7, s * 0.195), 0.12, 0.05, "heat", 0.005, up=(0, 0, 1))
    # Clamps that hold them the same distance apart to a hair. Each is a frame with a lit coil in it.
    for i in range(7):
        y = 4.5 + i * 1.36
        r = 1.06 - i * 0.03
        for s in (1, -1):
            p.box((s * 0.5, y, 0), (0.24, 0.42, 2 * r), "frame", 0.07)
            p.box((s * 0.66, y, 0), (0.12, 0.24, 0.9), "sensor" if i % 2 == 0 else "burnt", 0.03)
            p.box((0, y, s * r), (1.2, 0.42, 0.22), "frame", 0.07)
            p.bolt((s * 0.62, y, r - 0.12), (s, 0, 0), 0.06)
            p.bolt((s * 0.62, y, -r + 0.12), (s, 0, 0), 0.06)
    # Stays from clamp to clamp, crossing.
    for i in range(6):
        y = 4.5 + i * 1.36
        for s in (1, -1):
            up = 0.78 if i % 2 else -0.78
            p.beam((s * 0.56, y + 0.16, up), (s * 0.56, y + 1.2, -up), 0.09, 0.09, "steel", 0.015)
    # The bob at the end: a great square weight that keeps the muzzle still.
    p.armor([[V(x, y, z) for x, z in ((-w, -h + c), (-w + c, -h), (w - c, -h), (w, -h + c), (w, h - c), (w - c, h), (-w + c, h), (-w, h - c))]
             for y, w, h, c in ((END - 1.7, 0.62, 0.95, 0.2), (END - 1.35, 0.86, 1.22, 0.26), (END - 0.45, 0.86, 1.22, 0.26), (END - 0.1, 0.66, 1.0, 0.22))],
            "bone", 1.6, 0.07, calm=0.95, extra=0.1, mats={(1, i): "accent" for i in (3, 7)}, caps=("dark", None))
    for s in (1, -1):
        p.box((0, END, s * 0.62), (0.9, 0.5, 0.56), "burnt", 0.08)
        p.box((s * 0.46, END - 0.12, 0), (0.22, 0.3, 1.5), "dark", 0.05)
        for k in range(3):
            p.box((s * 0.92, END - 1.2 + k * 0.3, 0), (0.12, 0.14, 1.5), "recess", 0.02)
    # What charges it: a row of tall cells down each side, like the pipes of an organ.
    for s in (1, -1):
        for i in range(5):
            y = -0.1 + i * 0.66
            top = 0.95 - abs(i - 2) * 0.12
            p.lathe((s * 0.92, y, -1.0), (s * 0.92, y, top), [(0, 0.16, "steel"), (0.08, 0.28, "dark"), (0.5, 0.28, "steel"), (0.56, 0.22, "sensor"), (0.95, 0.22, "steel"), (1.01, 0.28, "dark"),
                    (top + 0.88, 0.28, "steel"), (top + 1.0, 0.14)], "dark", 12)
        p.beam((s * 0.94, -0.4, -0.66), (s * 0.94, 2.85, -0.66), 0.16, 0.6, "frame", 0.05, up=(0, 0, 1))
        p.pipe([(s * 0.7, 2.6, -1.05), (s * 0.85, 3.5, -1.1), (s * 0.6, 4.4, -1.0)], 0.12, "recess", ribs=1)
        # Guides for the bolt, standing out behind.
        p.beam((s * 0.58, -0.8, 0.05), (s * 0.58, -3.5, 0.05), 0.2, 0.5, "dark", 0.05, up=(0, 0, 1))
        p.beam((s * 0.44, -0.9, 0.05), (s * 0.44, -3.4, 0.05), 0.08, 0.14, "chrome", 0.02, up=(0, 0, 1))
    p.box((0, -3.55, 0.05), (1.5, 0.3, 0.9), "armor", 0.09)
    p.box((0, -3.74, 0.05), (1.0, 0.16, 0.6), "recess", 0.05)
    # A long sight, for a gun that reaches across the arena.
    p.lathe((-0.2, 0.0, 1.62), (-0.2, 3.3, 1.62), [(0, 0.2, "steel"), (0.1, 0.3, "dark"), (0.9, 0.3, "accent"), (1.1, 0.24, "armor"), (2.3, 0.24, "steel"), (2.4, 0.36, "dark"), (3.2, 0.4, "steel"),
            (3.3, 0.36, "recess"), (3.1, 0.3, "sensor"), (3.05, 0.02)], "dark", 18)
    for y in (0.6, 2.2):
        p.box((-0.2, y, 1.22), (0.4, 0.3, 0.5), "frame", 0.05)
    for at, side in zip(GRIPS, (1, -1)):
        post(p, at, side)
    p.greebles(quad((0.3, 2.8, -1.38), (0.3, -0.4, -1.38), (-0.3, -0.4, -1.38), (-0.3, 2.8, -1.38)), 7, hmax=0.16, smax=0.4)
    p.mark((4, 3.45, -0.1), (-1, 0, 0), (0, 0, 1), 0.7, 0.18, "code")
    p.mark((4, 8.9, 0.6), (-1, 0, 0), (0, 0, 1), 1.0, 0.25, "name")
    p.mark((-4, 8.9, 0.6), (1, 0, 0), (0, 0, 1), 1.0, 0.25, "name")


def bolt(p):
    """The breech. Shut, only its back shows between the guides."""
    p.lathe((0, 0.4, 0.05), (0, -2.0, 0.05), [(0, 0.2, "chrome"), (0.9, 0.2, "chrome"), (1.0, 0.36, "steel"), (1.3, 0.36, "accent"), (1.6, 0.36, "steel"), (1.7, 0.3, "burnt"), (2.2, 0.3, "steel"), (2.3, 0.18)],
            "steel", 16)
    p.box((0, -1.5, 0.42), (0.5, 0.7, 0.34), "armor", 0.07)
    for s in (1, -1):
        p.box((s * 0.36, -1.0, 0.05), (0.18, 0.7, 0.3), "steel", 0.04)
    p.beam((0.0, -1.5, 0.5), (0.0, -1.7, 1.02), 0.24, 0.24, "dark", 0.05)
    p.cyl((-0.34, -1.72, 1.08), (0.34, -1.72, 1.08), 0.12, "steel", 12)


def on_axis(build):
    def placed(p):
        with p.at(AXIS):
            build(p)
    return placed


PIECES = [("great", on_axis(plumbline), AXIS, "torso"), ("bolt", on_axis(bolt), (AXIS[0], AXIS[1] + BACK, AXIS[2]), "great")]
