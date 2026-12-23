"""The refinery over the storms: its decks and what stands on them, and the gasbags that help hold it up.

As in arena.py, sizes are read from the simulation's source and every model fills its block. Only
struts and pipes hang out below a deck, and they are thin enough to fly through.
"""

import math
import re
from pathlib import Path

import arena
from arena import block_box, out, sides, up
from kit import Part, V, rect_ring

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/refinery.rs"
LEG = 36  # how wide the legs are; they share one model
LONG = 210  # and how much of a leg is modelled, down from the deck. The clouds hide the rest


def blocks():
    text = SOURCE.read_text()
    found = {}
    for name in ("COLUMN", "NEAR_SIDE"):
        part = text.split(f"const {name}: &[Solid] = &[")[1].split("];")[0]
        for numbers in re.findall(r"block\(([^)]*)\)", part):
            _, _, wide, deep, bottom, top = (int(n) for n in numbers.split(","))
            if (wide, deep, bottom) != (LEG, LEG, 0):
                found[wide, deep, top - bottom] = bottom
    return sorted((*size, bottom) for size, bottom in found.items())


def round_ring(r, z, n=8):
    turn = math.pi / n
    return [V(r * math.cos(turn + 2 * math.pi * i / n), r * math.sin(turn + 2 * math.pi * i / n), z) for i in range(n)]


def hoop(p, z, r, thick, high, mat, n=32):
    """A band round a tower."""
    p.lathe((0, 0, z), (0, 0, z + 1), [(0, r, mat), (0, r + thick, mat), (high, r + thick, mat), (high, r, mat)], mat, n)


def strut(p, a, b, thick, mat):
    """A square bar without chamfers, because there are thousands."""
    p.cyl(a, b, thick * 0.7, mat, 4, ch=0)


def lamps(p, a, b, y, z, every=24.0):
    n = max(1, round((b - a) / every))
    for i in range(n):
        x = a + (b - a) * (i + 0.5) / n
        block_box(p, x - 1.3, x + 1.3, y - 0.5, y + 0.1, z - 0.7, z, "lamp", 0.1)


def deck(p, w, d, h):
    """Plates to stand on, an edge that can be seen from far off, and the frame that carries it."""
    rng = p.rng
    e = 2.4
    big = min(w, d) > 100
    tone = lambda u, v: "hull_dark" if (int(u * w / 40) * 3 + int(v * d / 40)) % 5 == 0 else "hull"
    p.cover(up(-w / 2 + e, w / 2 - e, -d / 2 + e, d / 2 - e, h - 0.4), tone, 24 if big else 15, 0.4, 0.4, calm=0.6, extra=0.08)
    block_box(p, -w / 2 + 2.6, w / 2 - 2.6, -d / 2 + 2.6, d / 2 - 2.6, h * 0.45, h - 0.6, "recess", 1.0)
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, 0)):
                half = width / 2
                block_box(p, -half, half, -e, 0, h - 1.5, h, "trim", 0.35)
                block_box(p, -half, half, -2.0, -0.2, 0, 1.6, "hull_dark", 0.35)
                n = max(2, round(width / 22))
                xs = [-half + width * i / n for i in range(n + 1)]
                for i in range(n):
                    a, b = xs[i], xs[i + 1]
                    kind = rng.random()
                    if kind < 0.2 and h > 12:
                        p.louvre(out(a + 1.2, b - 1.2, 2.2, h - 2.2, -1.1), "hull_dark", 5, 1.2)
                    elif kind < 0.42 and h > 12:
                        # Bare frame with the pipes showing behind it.
                        strut(p, (a + 0.8, -1.2, 1.6), (b - 0.8, -1.2, h - 1.6), 1.1, "steel")
                        strut(p, (a + 0.8, -1.2, h - 1.6), (b - 0.8, -1.2, 1.6), 1.1, "steel")
                    else:
                        p.cover(out(a + 0.5, b - 0.5, 1.8, h - 1.7, -1.1), rng.choice(["hull", "hull", "hull_dark"]), 14, 0.7, 0.4, calm=0.7, extra=0.15)
                    block_box(p, a - 0.7 if i else a, a + 0.7, -1.6, 0, 0.4, h - 1.5, "hull_dark", 0.2)
                    if big and i % 2 == 0:
                        # Struts from under the edge back to the frame.
                        strut(p, (a + 1, -4, 1), ((a + b) / 2, -20, -11), 2.0, "steel")
                        strut(p, (b - 1, -4, 1), ((a + b) / 2, -20, -11), 2.0, "steel")
                lamps(p, -half, half, 0.1, h - 1.6, 30.0)
    # Girders below, and pipes that run along them.
    along = w >= d
    long, short = (w, d) if along else (d, w)
    with p.at(rot=(0, 0, 0 if along else 90)):
        n = max(2, round(short / 44))
        for i in range(n + 1):
            y = -short / 2 + 6 + (short - 12) * i / n
            block_box(p, -long / 2 + 3, long / 2 - 3, y - 1.4, y + 1.4, 0.2, h * 0.5, "hull_dark", 0.4)
        for i in range(max(2, round(long / 50)) + 1):
            x = -long / 2 + 6 + (long - 12) * i / max(2, round(long / 50))
            block_box(p, x - 1.4, x + 1.4, -short / 2 + 3, short / 2 - 3, 0.6, h * 0.5, "hull_dark", 0.4)
        for y, r in ((-short * 0.31, 1.7), (-short * 0.31 + 4.4, 1.1), (short * 0.22, 2.3)):
            p.cyl((-long / 2 + 2, y, -r - 0.2), (long / 2 - 2, y, -r - 0.2), r, "steel" if r < 2 else "bone", 12, ch=0)
    if min(w, d) >= 88:
        s = min(w, d) * 0.4
        p.mark((w * 0.18, -d * 0.14, h + 20), (0, 0, -1), (0, 1, 0), s, s, "deck")
    if min(w, d) > 180:
        for sx, sy in ((-1, 1), (-1, -1)):
            p.mark((sx * w * 0.34, sy * d * 0.36, h + 20), (0, 0, -1), (0, 1, 0), 44, 11, "stripes")


def span(p, w, d, h):
    """A bridge between two decks: a road on a truss, with the pipes that go the same way slung below."""
    along = w >= d
    long, short = max(w, d), min(w, d)
    with p.at(rot=(0, 0, 0 if along else 90)):
        arena.roof(p, long, short, h, "hull")
        block_box(p, -long / 2 + 0.5, long / 2 - 0.5, -short / 2 + 1.5, short / 2 - 1.5, h * 0.5, h - 0.6, "recess", 0.4)
        n = max(3, round(long / 15))
        for s in (1, -1):
            y = s * (short / 2 - 1.1)
            block_box(p, -long / 2, long / 2, y - 1.0, y + 1.0, 0, 1.8, "trim", 0.3)
            for i in range(n):
                a, b = -long / 2 + long * i / n, -long / 2 + long * (i + 1) / n
                strut(p, (a + 0.4, y, 1.4), ((a + b) / 2, y, h - 1.8), 1.2, "steel")
                strut(p, ((a + b) / 2, y, h - 1.8), (b - 0.4, y, 1.4), 1.2, "steel")
                block_box(p, a - 0.6 if i else a, a + 0.6, y - 0.9, y + 0.9, 1.6, h - 1.5, "hull_dark", 0.2)
            with p.at(rot=(0, 0, 0 if s > 0 else 180)):
                lamps(p, -long / 2, long / 2, short / 2 + 0.1, h - 1.6, 30.0)
        for i in range(n + 1):
            x = max(-long / 2 + 0.8, min(long / 2 - 0.8, -long / 2 + long * i / n))
            block_box(p, x - 0.8, x + 0.8, -short / 2 + 1, short / 2 - 1, 0.2, 1.6, "hull_dark", 0.2)
        for y, r, mat in ((-short * 0.24, 2.6, "bone"), (short * 0.05, 1.6, "steel"), (short * 0.24, 2.0, "steel")):
            p.cyl((-long / 2 + 0.3, y, -r), (long / 2 - 0.3, y, -r), r, mat, 14, ch=0)
            for i in range(1, n, 2):
                x = -long / 2 + long * i / n
                p.cyl((x - 0.8, y, -r), (x + 0.8, y, -r), r + 0.35, "hull_dark", 14, ch=0)


def leg():
    """What a deck stands on. Its top is at the origin and it goes down into the clouds."""
    p = Part("leg", (0, 0, 0), None, 1)
    p.uv_size = 32.0
    p.armor([rect_ring(30, 30, 15, -15, 7, z) for z in (-LONG, -LONG * 0.66, -LONG * 0.33, 0)], "hull_dark", 26, 1.0, 0.7, calm=0.6, extra=0.12, caps=(None, None))
    for z, mat in ((-24, "trim"), (-72, "hull"), (-120, "hull"), (-168, "trim")):
        p.armor([rect_ring(LEG, LEG, LEG / 2, -LEG / 2, 9, z), rect_ring(LEG, LEG, LEG / 2, -LEG / 2, 9, z + 11)], mat, 16, 0.4, 0.5, calm=0.7, extra=0.1, caps=("hull_dark", "hull_dark"))
    # It spreads under the deck.
    for sx in (1, -1):
        for sy in (1, -1):
            p.beam((sx * 13, sy * 13, -26), (sx * 34, sy * 34, 0), 5, 5, "hull", 0.6, up=(sx, -sy, 0))
        p.cyl((sx * 16.6, 4, -LONG), (sx * 16.6, 4, 0), 1.3, "steel", 9, ch=0)
        p.cyl((6 * sx, sx * 16.6, -LONG), (6 * sx, sx * 16.6, 0), 1.7, "bone", 9, ch=0)
    for turn in (0, 90, 180, 270):
        with p.at(rot=(0, 0, turn)):
            for z in (-13.5, -62, -109):
                block_box(p, -2.4, 2.4, LEG / 2 - 0.6, LEG / 2 + 0.1, z - 7.4, z - 6.2, "lamp", 0.1)
    return p


def scaffold(p, w, d, h, every=26.0, thick=1.5):
    """Uprights at the corners, with rings and braces between them: the outside of what is round within."""
    n = max(1, round(h / every))
    for sx in (1, -1):
        for sy in (1, -1):
            block_box(p, sx * (w / 2 - thick / 2) - thick / 2, sx * (w / 2 - thick / 2) + thick / 2, sy * (d / 2 - thick / 2) - thick / 2, sy * (d / 2 - thick / 2) + thick / 2, 0, h, "hull_dark", 0.25)
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, 0)):
                for i in range(n):
                    z0, z1 = h * i / n, h * (i + 1) / n
                    block_box(p, -width / 2 + thick, width / 2 - thick, -1.3, -0.1, z1 - 1.3, z1, "trim" if i == n - 1 else "steel", 0.2)
                    s = 1 if (i + turn // 90) % 2 else -1
                    strut(p, (-s * (width / 2 - 1), -0.8, z0 + 0.6), (s * (width / 2 - 1), -0.8, z1 - 1.4), 0.8, "steel")


def cracker(p, w, d, h):
    """A tall still in a scaffold, with a landing at every few storeys and pipes down its side."""
    r = w / 2 - 3.4
    p.lathe((0, 0, 0), (0, 0, h), [(0, r, "hull_dark"), (10, r, "hull_dark"), (10.5, r - 1, "bone"), (h * 0.3, r - 1, "bone"), (h * 0.31, r - 0.6, "trim"), (h * 0.34, r - 0.6, "trim"), (h * 0.35, r - 1, "bone"),
            (h * 0.7, r - 1, "bone"), (h * 0.71, r - 2.4, "hull"), (h - 12, r - 2.4, "hull"), (h - 5, r - 5, "hull_dark"), (h - 2, r - 8, "hull_dark")], "bone", 28)
    scaffold(p, w, d, h)
    n = max(3, round(h / 26))
    for i in range(1, n):
        z = h * i / n
        hoop(p, z - 2.4, r - 2.4, 2.8, 1.2, "hull_dark", 28)
        for a in (45, 135, 225, 315):
            c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
            strut(p, (c * (r - 1), s * (r - 1), z - 1.8), (c * (w / 2 * 1.30), s * (w / 2 * 1.30), z - 1.8), 1.0, "steel")
        block_box(p, r - 1.8, w / 2 - 0.4, -1.4, 1.4, z + 2, z + 2.8, "lamp", 0.1)
    for a, rr in ((20, 0.9), (38, 0.6), (200, 1.2), (290, 0.8)):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        p.cyl((c * (r + 0.6), s * (r + 0.6), 0), (c * (r + 0.6), s * (r + 0.6), h * 0.68), rr, "steel", 8, ch=0)
    # A plate on top to stand on.
    p.cover(up(-w / 2 + 1.5, w / 2 - 1.5, -d / 2 + 1.5, d / 2 - 1.5, h - 0.35), "hull_dark", 12, 0.35, 0.3, calm=0.7, extra=0.1)
    block_box(p, -w / 2 + 1.5, w / 2 - 1.5, -d / 2 + 1.5, d / 2 - 1.5, h - 2.0, h - 0.4, "recess", 0.2)


def silo(p, w, d, h):
    """A tank as wide as its block, under a shallow roof with a walk round it."""
    r = w / 2 - 0.6
    p.lathe((0, 0, 0), (0, 0, h), [(0, r, "hull_dark"), (3, r, "hull_dark"), (3.2, r - 1.2, "bone"), (h * 0.55, r - 1.2, "bone"), (h * 0.56, r - 0.9, "trim"), (h * 0.7, r - 0.9, "trim"), (h * 0.71, r - 1.2, "bone"),
            (h - 4, r - 1.2, "bone"), (h - 3.6, r, "hull_dark"), (h - 2.2, r, "hull_dark"), (h - 2.0, r - 2.5, "hull"), (h, r * 0.45, "hull"), (h, 2, "hull_dark")], "bone", 40)
    for i in range(20):
        a = 2 * math.pi * i / 20
        c, s = math.cos(a), math.sin(a)
        p.beam((c * (r - 0.9), s * (r - 0.9), 3), (c * (r - 0.9), s * (r - 0.9), h - 3.6), 0.9, 0.9, "hull", 0.12, up=(c, s, 0))
    # A stair that winds up it, and pipes in the corners.
    for i in range(26):
        a = math.radians(20 + i * 7)
        c, s = math.cos(a), math.sin(a)
        z = 3 + (h - 7) * i / 26
        strut(p, (c * (r - 1), s * (r - 1), z), (c * (r + 0.6), s * (r + 0.6), z), 2.9, "steel")
    for sx in (1, -1):
        for sy in (1, -1):
            block_box(p, sx * (w / 2 - 3) - 3, sx * (w / 2 - 3) + 3, sy * (d / 2 - 3) - 3, sy * (d / 2 - 3) + 3, 0, 4, "hull_dark", 0.5)
            p.cyl((sx * (w / 2 - 3), sy * (d / 2 - 3), 3), (sx * (w / 2 - 3), sy * (d / 2 - 3), h - 3), 1.6, "steel", 10, ch=0)
            block_box(p, sx * (w / 2 - 3) - 3, sx * (w / 2 - 3) + 3, sy * (d / 2 - 3) - 3, sy * (d / 2 - 3) + 3, h - 3.4, h - 1.6, "trim", 0.4)
    p.mark((0, 60, h * 0.36), (0, -1, 0), (0, 0, 1), 15, 11.5, "number")
    p.mark((0, -60, h * 0.36), (0, 1, 0), (0, 0, 1), 15, 11.5, "number")


def flare(p, w, d, h):
    """A thin stack that burns off what is left over. The flame is drawn by the game."""
    p.cyl((0, 0, 0), (0, 0, h - 10), 2.4, "steel", 14, ch=0)
    scaffold(p, w, d, h - 26, 17.0, 1.1)
    for i in range(1, 6):
        hoop(p, (h - 26) * i / 6, 2.3, 1.0, 1.2, "hull_dark", 14)
    p.lathe((0, 0, h - 26), (0, 0, h), [(0, 3, "hull_dark"), (3, 5.4, "hull_dark"), (5, 5.4, "trim"), (8, 3.4, "burnt"), (16, 3.4, "burnt"), (25, 5.6, "burnt"), (26, 5.2, "burnt"), (22, 3.4, "heat")], "burnt", 22)


def column(p, w, d, h):
    """The heart of it: a bundle of pipes in armored collars, from the clouds to far over the decks."""
    p.uv_size = 32.0
    low = h > 200
    r = w / 2
    ring = lambda k, z: rect_ring(w * k, w * k, r * k, -r * k, r * k * 0.5, z)
    if low:
        rings = [ring(0.8, 0), ring(0.8, h)]
        p.armor(rings, "hull_dark", 26, 1.0, 0.6, calm=0.55, extra=0.2, caps=(None, "hull_dark"))
        for i in range(8):
            a = math.pi / 8 + i * math.pi / 4
            c, s = math.cos(a), math.sin(a)
            fat = 4.4 if i % 2 else 2.8
            at = r * 0.86
            p.cyl((c * at, s * at, 0), (c * at, s * at, h - 1), fat, "bone" if i % 2 else "steel", 14, ch=0)
        for z, tall, mat in ((52, 16, "hull"), (106, 26, "trim"), (152, 8, "hull_dark"), (186, 14, "hull"), (212, 17, "trim"), (242, 7, "hull_dark"), (262, 20, "hull"), (288, 12, "trim")):
            p.armor([ring(0.93, z), ring(1.0, z + 2.5), ring(1.0, z + tall - 2.5), ring(0.93, z + tall)], mat, 18, 0.0 + 0.5, 0.5, calm=0.6, extra=0.2, caps=("hull_dark", "hull_dark"))
            for turn in (0, 90, 180, 270):
                with p.at(rot=(0, 0, turn)):
                    if tall > 13:
                        block_box(p, -10, 10, r - 0.4, r + 0.1, z + tall / 2 - 1.2, z + tall / 2 + 1.2, "lit", 0.1)
                    else:
                        block_box(p, -6, 6, r - 0.4, r + 0.1, z + tall / 2 - 0.5, z + tall / 2 + 0.5, "lamp", 0.1)
        # Between the collars, what it draws up can be seen glowing.
        for z in (80, 172, 203, 254):
            for turn in (0, 90, 180, 270):
                with p.at(rot=(0, 0, turn)):
                    p.louvre(out(-9, 9, z - 6, z + 6, r * 0.8 + 0.8), "hull_dark", 5, 1.6, lit=True)
    else:
        p.armor([ring(1.0, 0), ring(1.0, 14), ring(0.8, 20), ring(0.8, h - 40), ring(1.0, h - 32), ring(1.0, h - 12), ring(0.7, h - 0.5)], "hull", 17, 0.6, 0.5, calm=0.55, extra=0.25,
                caps=(None, "hull_dark"), mats={1: "hull_dark", 3: "hull_dark", 5: "hull_dark", 7: "hull_dark", (0, 0): "trim", (0, 4): "trim", (4, 0): "trim", (4, 4): "trim", (4, 2): "trim", (4, 6): "trim"})
        for turn in (0, 90, 180, 270):
            with p.at(rot=(0, 0, turn)):
                p.cyl((0, r * 0.8 + 1.6, 16), (0, r * 0.8 + 1.6, h - 36), 2.2, "bone", 12, ch=0)
                for z in (30, 44, 58):
                    block_box(p, 5, 13, r * 0.8, r * 0.8 + 1.0, z, z + 5, "lit", 0.1)
                block_box(p, -11, 11, r - 0.5, r + 0.1, h - 24, h - 20, "lit", 0.1)
        for x, y, tall in ((0, 0, 60), (9, 7, 30), (-8, 9, 22)):
            p.cyl((x, y, h - 1), (x, y, h + tall), 0.9, "steel", 10, r2=0.4)
            p.box((x, y, h + tall), (1.6, 1.6, 1.6), "heat", 0.2)
        for z in (14, 28, 42):
            strut(p, (-6 + z / 10, 0, h + z), (6 - z / 10, 0, h + z), 0.6, "steel")


def hall(p, w, d, h):
    """An ordinary building, but with what a refinery has on its roofs."""
    arena.building(p, w, d, h)
    rng = p.rng
    if min(w, d) >= 52:
        for _ in range(3):
            x, y = rng.uniform(-w / 2 + 9, w / 2 - 9), rng.uniform(-d / 2 + 9, d / 2 - 9)
            p.cyl((x, y, h - 0.4), (x, y, h + 0.2), rng.uniform(3, 5), "hull_dark", 16)


def balloon():
    """One of the gasbags: 420 m long in a cage, with an engine car under it."""
    p = Part("balloon", (0, 0, 0), None, 9)
    p.uv_size = 64.0
    p.lathe((-210, 0, 0), (210, 0, 0), [(0, 6, "steel"), (10, 34, "bone"), (45, 66, "bone"), (110, 86, "bone"), (150, 89, "trim"), (168, 90, "bone"), (250, 90, "bone"), (268, 89, "trim"), (310, 84, "bone"),
            (375, 60, "bone"), (410, 30, "bone"), (420, 5, "steel")], "bone", 40)
    for i in range(10):
        a = 2 * math.pi * i / 10
        pts = [(x, r * math.cos(a), r * math.sin(a)) for x, r in ((-206, 24), (-165, 70), (-100, 90), (0, 94), (100, 90), (165, 66), (206, 22))]
        p.pipe(pts, 2.2, "steel", 6, steps=4)
    with p.at((0, 0, -108)):
        p.armor([rect_ring(150, 150, 20, -20, 8, -14), rect_ring(170, 170, 24, -24, 9, 12)], "hull_dark", 20, 1, 0.8, calm=0.6, mats={0: "lit", 4: "lit"})
        for x in (-60, 60):
            for s in (1, -1):
                p.cyl((x - 16, s * 34, -4), (x + 16, s * 34, -4), 8, "hull", 18)
                strut(p, (x, s * 20, 0), (x, s * 30, -4), 4, "steel")
    # Fins at its tail.
    for turn in (0, 90, 180, 270):
        with p.at(rot=(turn, 0, 0)):
            p.box((-160, 0, 92), (70, 4, 62), "hull", 1.2, taper=(0.6, 1), shift=(-14, 0))
            p.box((-196, 0, 92), (12, 3.4, 56), "trim", 0.8, shift=(-14, 0))
    return p


def buoy():
    """A light that floats on a small gasbag of its own. A line of them marks where play ends."""
    p = Part("buoy", (0, 0, 0), None, 5)
    p.uv_size = 16.0
    p.lathe((0, 0, 4), (0, 0, 22), [(0, 1.5, "steel"), (2, 5, "bone"), (6, 7.6, "bone"), (8, 7.8, "trim"), (10, 7.8, "trim"), (12, 7.6, "bone"), (16, 5, "bone"), (18, 1.2, "steel")], "bone", 20)
    p.cyl((0, 0, -26), (0, 0, 4), 0.5, "steel", 8, ch=0)
    p.armor([rect_ring(7, 7, 3.5, -3.5, 1.4, -14), rect_ring(7, 7, 3.5, -3.5, 1.4, -4)], "hull_dark", 5, 0.2, 0.2, calm=0.7)
    for turn in (0, 90, 180, 270):
        with p.at(rot=(0, 0, turn)):
            p.box((0, 3.7, -9), (4.4, 0.5, 4.4), "heat", 0.1)
    p.cyl((0, 0, -30), (0, 0, -26), 2.2, "hull_dark", 12)
    return p


def block(w, d, h, bottom):
    p = Part(f"refinery_{w}x{d}x{h}", (0, 0, 0), None, 0)
    p.uv_size = 32.0
    thin = h <= 20 and min(w, d) >= 28 and max(w, d) > 80 or (w, d, h) in ((34, 60, 10), (60, 48, 10))
    if thin and (min(w, d) <= 64):
        span(p, w, d, h)
    elif thin:
        deck(p, w, d, h)
    elif w == d and bottom in (0, 300):
        column(p, w, d, h)
    elif w == d == 32:
        cracker(p, w, d, h)
    elif w == d == 14:
        flare(p, w, d, h)
    elif (w, d, h) == (48, 48, 42):
        silo(p, w, d, h)
    else:
        hall(p, w, d, h)
    p.finish()
    over = max(max(abs(v.x) for v in p.v) - w / 2, max(abs(v.y) for v in p.v) - d / 2, max(v.z for v in p.v) - h)
    if over > 0.4:
        print(f"{p.name} stands {over:.2f} m out of its block")
    return p


def build_parts():
    return [block(*b) for b in blocks()] + [leg(), balloon(), buoy()]


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        total += part.tris()
        print(part.name, part.tris())
    print("total", total)
