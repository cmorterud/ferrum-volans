"""What is taken apart in the fortress on the cape: its dynamos in their shells, what the lighthouse hangs on, and
the platform on the cliff behind it. The rest of the fortress is in cape.py. The sea is where +y is.
"""

import math

from arena import block_box, up
from cape import finish, flat_roof
from kit import Part, V
from tether import CALM, octagon, windows

# Blocks that have their models here and not in cape.py.
PLATFORM = (260, 90, 90)
GIRDER = (14, 152, 12)
PETALS = 8


def dynamo():
    """What the shell of one closes round. This much of it is still there when it is destroyed."""
    p = Part("dynamo", (0, 0, 0), None, 7)
    p.uv_size = 16.0
    p.lathe((0, 0, 0), (0, 0, 7), [(0, 27, "hull_dark"), (2.5, 27, "trim"), (3.2, 24.5, "hull"), (5, 23, "hull_dark"), (7, 13, "hull_dark"), (7, 0.1, "hull_dark")], "hull", 32)
    for i in range(PETALS):
        with p.at(rot=(0, 0, (i + 0.5) * 360 / PETALS)):
            # What each plate of the shell turns on, and what pushes it.
            p.beam((-3, 20, 5), (3, 20, 5), 4.4, 4.4, "hull", 0.5, up=(0, 0, 1))
            block_box(p, -5, 5, 21, 27, 1, 6.2, "bone" if i % 2 else "hull", 0.6)
            block_box(p, -1.4, 1.4, 26.4, 27.6, 3, 4.6, "lamp", 0.1)
    for i in range(4):
        with p.at(rot=(0, 0, 45 + i * 90)):
            p.pipe([V(0, 24, 4), V(0, 29, 6), V(0, 30.5, 1.5), V(0, 31, 0)], 1.6, "steel", 10)
    return finish(p)


def heart():
    """The part that is worth hitting: a coil that burns too bright to look at, between two iron yokes."""
    p = Part("dynamo_heart", (0, 0, 0), None, 8)
    p.uv_size = 16.0
    p.lathe((0, 0, 6), (0, 0, 33), [(0, 5, "beacon_hot"), (6, 8.5, "beacon_hot"), (13.5, 10, "beacon_hot"), (21, 8.5, "beacon_hot"), (27, 5, "beacon_hot")], "beacon_hot", 24)
    for z, r in ((10, 12), (16, 13.5), (22, 13.5), (28, 12)):
        p.lathe((0, 0, z - 1.2), (0, 0, z + 1.2), [(0, r - 2.4, "steel"), (0, r, "hull_dark"), (2.4, r, "hull_dark"), (2.4, r - 2.4, "steel")], "steel", 32, closed=True)
    for i in range(3):
        with p.at(rot=(0, 0, i * 120)):
            p.beam((0, 13.6, 5), (0, 13.6, 34), 2.6, 2.2, "steel", 0.3, up=(1, 0, 0))
    p.lathe((0, 0, 32), (0, 0, 39), [(0, 0.1, "hull_dark"), (0, 14, "hull_dark"), (1.6, 14.5, "trim"), (3.4, 11, "hull"), (5, 5, "hull_dark"), (7, 1.2, "steel"), (7, 0.1, "steel")], "hull", 28)
    return finish(p)


def petal():
    """One of the plates that make up the shell. It turns on its foot, which is where its model begins, and it leans in at
    the top. Shut they meet, 20 m from the middle at their feet."""
    p = Part("dynamo_petal", (0, 0, 0), None, 9)
    p.uv_size = 16.0
    half = lambda r: (20 + r) * math.tan(math.pi / PETALS) - 0.25
    # How far out and how high, from its foot up.
    line = [(0.6, 0), (2.2, 8), (1.4, 20), (-3.4, 29), (-11, 35), (-17, 37)]
    rings = []
    for off, z in line:
        w = max(half(off), 0.6)
        thick = 2.6 if z < 30 else 1.8
        rings.append([V(w, off + 0.6, z), V(-w, off + 0.6, z), V(-w * 0.94, off - thick, z - 0.6), V(w * 0.94, off - thick, z - 0.6)])
    p.armor(rings, "bone", 6, 0.35, 0.25, **CALM, caps=("hull_dark", "hull_dark"), mats={0: "hull_dark", 2: "hull", 3: "bone", 4: "trim"})
    # A rib down its back, with a slit that glows when what is inside does.
    for (a, za), (b, zb) in zip(line[:4], line[1:5]):
        p.beam((0, a + 1.6, za), (0, b + 1.6, zb), 3.4, 1.8, "hull_dark", 0.3, up=(1, 0, 0))
    for s in (1, -1):
        p.beam((s * 5, 3.0, 9.5), (s * 5, 2.4, 19), 1.0, 0.8, "heat", 0.1, up=(1, 0, 0))
    return finish(p)


def brace_foot():
    """What a brace of the lighthouse stands in. This is what has to be broken."""
    p = Part("brace_foot", (0, 0, 0), None, 10)
    p.uv_size = 16.0
    p.armor([octagon(38, 38, 8, -0.5), octagon(38, 38, 8, 6), octagon(30, 30, 7, 9), octagon(28, 28, 7, 13)], "hull", 9, 0.6, 0.4, **CALM, caps=(None, "hull_dark"), mats={0: "hull_dark", 1: "trim"})
    for s in (1, -1):
        # Two cheeks with a pin through them, and light in between.
        p.armor([[V(s * 14, 11, 12), V(s * 14, -11, 12), V(s * 7, -11, 12), V(s * 7, 11, 12)], [V(s * 13, 9, 26), V(s * 13, -9, 26), V(s * 7, -9, 26), V(s * 7, 9, 26)], [V(s * 12, 5, 34), V(s * 12, -5, 34), V(s * 7, -5, 34), V(s * 7, 5, 34)]],
                "bone", 6, 0.4, 0.3, **CALM, caps=(None, "hull"), mats={1: "trim"})
        p.cyl((s * 6, 0, 23), (s * 16, 0, 23), 4.6, "steel", 20)
        block_box(p, s * 14 - 0.8, s * 14 + 0.8, -8, 8, 14, 16.4, "heat", 0.1)
    p.lathe((-6.4, 0, 23), (6.4, 0, 23), [(0, 7.4, "beacon_hot"), (12.8, 7.4, "beacon_hot")], "beacon_hot", 24)
    for i in range(4):
        with p.at(rot=(0, 0, 45 + i * 90)):
            block_box(p, -3, 3, 15, 21, 0, 10, "hull_dark", 0.6)
    return finish(p)


BRACE = 392


def brace():
    """It stands upright here, on the pin of its foot: a mast of lattice, thick in the middle, with a skin on two sides."""
    p = Part("brace", (0, 0, 0), None, 11)
    p.uv_size = 32.0
    n = 13
    wide = lambda z: 4.2 + 5.2 * math.sin(math.pi * min(max(z / BRACE, 0.02), 0.98)) ** 0.7
    p.cyl((-7, 0, 0), (7, 0, 0), 5.4, "steel", 20)
    for i in range(n):
        a, b = BRACE * i / n, BRACE * (i + 1) / n
        for sx in (1, -1):
            for sy in (1, -1):
                p.beam((sx * wide(a), sy * wide(a), a), (sx * wide(b), sy * wide(b), b), 2.6, 2.6, "bone" if i % 4 == 2 else "hull", 0.2)
        for s in (1, -1):
            p.beam((-wide(a), s * wide(a), a), (wide(b), s * wide(b), b), 1.4, 1.4, "steel", 0.1)
            p.beam((s * wide(a), wide(a), a), (s * wide(b), -wide(b), b), 1.4, 1.4, "steel", 0.1)
        w = wide(b) + 1.6
        block_box(p, -w, w, -w, w, b - 2, b, "trim" if i % 4 == 2 else "hull_dark", 0.3)
        # What it carries up to the lamp.
        p.beam((0, 0, a), (0, 0, b), 3.6, 3.6, "hull_dark", 0.2)
        if i % 2 == 0:
            for s in (1, -1):
                block_box(p, -1, 1, s * w - 0.4, s * w + 0.4, b - 1.5, b - 0.5, "lamp", 0.1)
    return finish(p)


def hinge():
    """What the lighthouse hangs on in the end: a claw on the edge of the cliff that holds the girder."""
    p = Part("hinge", (0, 0, 0), None, 12)
    p.uv_size = 16.0
    p.armor([octagon(30, 24, 5, -0.5), octagon(30, 24, 5, 3.5), octagon(26, 20, 5, 6)], "hull", 7, 0.5, 0.3, **CALM, caps=(None, "hull_dark"), mats={0: "trim"})
    for s in (1, -1):
        p.armor([[V(s * 14, 9, 5), V(s * 14, -10, 5), V(s * 8.4, -10, 5), V(s * 8.4, 9, 5)], [V(s * 14, 10, 15), V(s * 14, -10, 15), V(s * 8.4, -10, 15), V(s * 8.4, 10, 15)], [V(s * 12, 8, 26), V(s * 12, -5, 26), V(s * 8.4, -5, 26), V(s * 8.4, 8, 26)]],
                "bone", 5, 0.4, 0.3, **CALM, caps=(None, "hull"), mats={1: "trim"})
        p.cyl((s * 8, 0, 13), (s * 16.5, 0, 13), 4.4, "steel", 20)
        p.cyl((s * 8, 2, 23), (s * 14.5, 2, 23), 2.2, "steel", 14)
        block_box(p, s * 14.3 - 0.6, s * 14.3 + 0.6, -7.5, 7.5, 7, 8.6, "heat", 0.1)
    p.lathe((-7.6, 0, 13), (7.6, 0, 13), [(0, 6.4, "beacon_hot"), (15.2, 6.4, "beacon_hot")], "beacon_hot", 24)
    p.beam((-8.6, 2, 24), (8.6, 2, 24), 4.4, 4.4, "hull_dark", 0.4)
    return finish(p)


def girder(p, w, d, h):
    """From the cliff to the neck of the lighthouse: a box of lattice with a deck to stand on."""
    n = 10
    p.cover(up(-w / 2 + 0.8, w / 2 - 0.8, -d / 2 + 0.8, d / 2 - 0.8, h - 0.4), lambda u, v: "hull" if int(v * 9) % 3 else "hull_dark", 7, 0.4, 0.3, **CALM)
    for s in (1, -1):
        x = s * (w / 2 - 0.9)
        block_box(p, x - 0.9, x + 0.9, -d / 2, d / 2, h - 2, h, "trim", 0.25)
        block_box(p, x - 0.9, x + 0.9, -d / 2, d / 2, 0, 1.9, "hull", 0.25)
        for i in range(n):
            y0, y1 = -d / 2 + d * i / n, -d / 2 + d * (i + 1) / n
            mid = (y0 + y1) / 2
            p.beam((x, y0 + 0.6, 1.8), (x, mid, h - 1.8), 1.2, 1.2, "steel", 0.12)
            p.beam((x, mid, h - 1.8), (x, y1 - 0.6, 1.8), 1.2, 1.2, "steel", 0.12)
            block_box(p, s * w / 2 - 0.25, s * w / 2 + 0.25, mid - 1.3, mid + 1.3, h - 1.5, h - 0.5, "lamp", 0.1)
    block_box(p, -w / 2 + 2, w / 2 - 2, -d / 2, d / 2, 0.4, 1.6, "hull_dark", 0.2)


def platform(p, w, d, h):
    """It hangs on the cliff. Only its front and its top are ever seen."""
    f = d / 2
    p.armor([[V(w / 2, f - 34, 0), V(-w / 2, f - 34, 0), V(-w / 2, -f, 0), V(w / 2, -f, 0)], [V(w / 2, f - 8, 40), V(-w / 2, f - 8, 40), V(-w / 2, -f, 40), V(w / 2, -f, 40)],
             [V(w / 2, f, 58), V(-w / 2, f, 58), V(-w / 2, -f, 58), V(w / 2, -f, 58)], [V(w / 2, f, h - 6), V(-w / 2, f, h - 6), V(-w / 2, -f, h - 6), V(w / 2, -f, h - 6)], [V(w / 2, f, h), V(-w / 2, f, h), V(-w / 2, -f, h), V(w / 2, -f, h)]],
            "bone", 20, 1.1, 0.6, **CALM, caps=(None, None), mats={0: "hull_dark", 1: "hull", 3: "trim"})
    flat_roof(p, w, d, h, 22)
    windows(p, w - 30, d, 66, 71, 1.4, 6)
    for i in range(7):
        x = -w / 2 + w * (i + 0.5) / 7
        p.beam((x, f - 36, -26), (x, f - 3, 57), 9, 9, "hull", 0.8, up=(1, 0, 0))
        block_box(p, x - 2, x + 2, f - 0.6, f + 0.3, h - 4.4, h - 2.4, "lamp", 0.1)


def block(make, size):
    w, d, h = size
    p = Part(f"cape_{w}x{d}x{h}", (0, 0, 0), None, 0)
    p.uv_size = 32.0
    make(p, w, d, h)
    return finish(p)


def build_parts():
    return [dynamo(), heart(), petal(), brace_foot(), brace(), hinge(), block(girder, GIRDER), block(platform, PLATFORM)]


if __name__ == "__main__":
    for part in build_parts():
        print(part.name, part.tris())
