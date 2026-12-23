"""The harbour round the foot of a cable to orbit, on a flooded plain.

As in arena.py, sizes are read from the simulation's source and every model fills its block. The
foot of the cable is one model over many blocks. The buildings further out are the colony's.
"""

import math
import re
from pathlib import Path

import arena
from arena import block_box, out, roof, sides, up
from kit import Part, V, rect_ring

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/tether.rs"
CALM = dict(calm=0.65, extra=0.12)


def blocks():
    text = SOURCE.read_text().split("HARBOUR: &[Solid] = &[")[1].split("];")[0]
    found = {}
    for numbers in re.findall(r"block\(([^)]*)\)", text):
        _, _, wide, deep, bottom, top = (int(n) for n in numbers.split(","))
        found[wide, deep, top - bottom] = bottom
    return sorted((*size, bottom) for size, bottom in found.items())


def octagon(w, d, cut, z):
    return rect_ring(w, w, d / 2, -d / 2, cut, z)


def windows(p, w, d, z0, z1, off, every, dark=0.35):
    """A band of windows all round, `off` metres in from a block's sides."""
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, 0)):
                half = width / 2
                block_box(p, -half, half, off - 0.3, off + 0.5, z0 - 0.8, z0, "hull_dark", 0.15)
                block_box(p, -half, half, off - 0.3, off + 0.5, z1, z1 + 0.8, "hull_dark", 0.15)
                n = max(1, round(width / every))
                for i in range(n):
                    a, b = -half + width * i / n, -half + width * (i + 1) / n
                    p.plate(out(a + 0.25, b - 0.25, z0, z1, off - 0.1), "recess" if p.rng.random() < dark else "lit", 0.12, 0.05, 0.04)


# The foot of the cable ---------------------------------------------------------------------------

def leg(p):
    """One of the four that carry it: 44 m thick, with the ducts that bring the current down."""
    w = 44
    p.armor([octagon(w, w, 5, 0), octagon(w, w, 5, 13), octagon(w - 3, w - 3, 5, 17), octagon(w - 3, w - 3, 5, 60), octagon(w, w, 5, 66), octagon(w, w, 5, 90), octagon(w - 4, w - 4, 5, 95.6)],
            "bone", 19, 1.0, 0.7, **CALM, caps=(None, "hull_dark"), mats={0: "hull_dark", 4: "trim", 3: "hull"})
    windows(p, 28, w, 70, 74, 0.0, 5)
    windows(p, w, 28, 70, 74, 0.0, 5)
    for turn in (0, 90, 180, 270):
        with p.at(rot=(0, 0, turn)):
            with p.at((0, w / 2, 0)):
                for x in (-12, 12):
                    block_box(p, x - 2, x + 2, -1.6, 0, 16, 62, "hull", 0.5)
                for x in (-4.5, 0, 4.5):
                    p.cyl((x, -0.9, 14), (x, -0.9, 64), 1.3, "steel", 10, ch=0)
                for z in (24, 38, 52):
                    block_box(p, -7, 7, -1.7, 0.1, z - 1, z + 1, "hull_dark", 0.3)
                    for x in (-12, 12):
                        block_box(p, x - 0.8, x + 0.8, -0.3, 0.25, z - 1.6, z + 1.6, "lamp", 0.1)
                block_box(p, -15, 15, -0.9, 0.1, 5, 6.2, "lamp", 0.1)
    for sx in (1, -1):
        for sy in (1, -1):
            block_box(p, sx * 13 - 2.5, sx * 13 + 2.5, sy * 13 - 2.5, sy * 13 + 2.5, 95.4, 96.2, "heat", 0.2)


def cross_edges(a, b):
    """The outline of two crossed blocks, a x b and b x a, as (middle x, middle y, turn, width)."""
    k = (a - b) / 4
    edges = []
    for turn in (0, 90, 180, 270):
        t = math.radians(turn)
        turned = lambda x, y: (x * math.cos(t) - y * math.sin(t), x * math.sin(t) + y * math.cos(t))
        edges.append((*turned(0, a / 2), turn, b))
        edges.append((*turned(b / 2 + k, b / 2), turn, 2 * k))
        edges.append((*turned(-b / 2 - k, b / 2), turn, 2 * k))
    return edges


def cross_top(p, a, b, z, size, skip=0.0):
    """Plates over the top of a cross. What stands on it hides the middle, which is left out."""
    e = 1.6
    pick = lambda u, v: "hull" if (int(u * 5) * 3 + int(v * 5)) % 4 == 0 else "hull_dark"
    s = skip / 2
    long, wide = a / 2 - e, b / 2 - e
    for x0, x1, y0, y1 in ((-long, -s, -wide, wide), (s, long, -wide, wide), (-s, s, s, long), (-s, s, -long, -s), (s, wide, wide, long), (-wide, -s, wide, long), (s, wide, -long, -wide), (-wide, -s, -long, -wide)):
        if x1 - x0 > 1 and y1 - y0 > 1:
            p.cover(up(x0, x1, y0, y1, z - 0.4), pick, size, 0.4, 0.4, **CALM)


def deck(p):
    a, b, z0, z1 = 220, 130, 70, 88
    for w, d in ((a, b), (b, a)):
        block_box(p, -w / 2 + 2, w / 2 - 2, -d / 2 + 2, d / 2 - 2, z0 + 3 + (0.3 if w > d else 0), z1 - 0.6 - (0.05 if w > d else 0), "hull_dark", 0.2)
    cross_top(p, a, b, z1, 24, 70)
    for x, y, turn, width in cross_edges(a, b):
        with p.at((x, y, 0), rot=(0, 0, turn)):
            half = width / 2
            block_box(p, -half, half, -2.6, 0, z1 - 1.8, z1, "trim", 0.3)
            block_box(p, -half, half, -2.6, 0, z0, z0 + 2.6, "hull", 0.4)
            n = max(2, round(width / 15))
            for i in range(n):
                x0, x1 = -half + width * i / n, -half + width * (i + 1) / n
                kind = ["plate", "lit", "plate", "vent"][i % 4]
                with p.at((0, -0.4, 0)):
                    arena.bay(p, kind, x0 + 0.8, x1 - 0.8, z0 + 2.7, z1 - 2, p.rng.choice(["bone", "hull", "bone"]))
                block_box(p, x1 - 0.8, x1 + 0.8 if i < n - 1 else x1, -2, -0.05, z0 + 2.6, z1 - 1.8, "hull_dark", 0.2)
                block_box(p, (x0 + x1) / 2 - 1.6, (x0 + x1) / 2 + 1.6, -1.6, -0.4, z0 - 0.35, z0 + 0.1, "lamp", 0.1)
    # The underside, which is the roof over a launch between the legs: ribs, ducts and lamps.
    for t in range(-6, 7):
        y = t * 16
        half = 108 if abs(y) < 64 else 63
        block_box(p, -half, half, y - 1.6, y + 1.6, z0 + 0.4, z0 + 3.4, "hull", 0.3)
        for x in range(-90, 91, 30):
            if abs(x) < half and t % 2 == 0 and abs(x) + abs(y) > 20:
                block_box(p, x - 3, x + 3, y - 0.8, y + 0.8, z0 + 0.1, z0 + 0.5, "lamp", 0.1)
    for x in (-34, -30, 30, 34):
        p.cyl((x, -106, z0 + 1.5), (x, 106, z0 + 1.5), 1.2, "steel", 9, ch=0)
    # Rings round the rod, one in another, that glow when it is about to go off.
    for r in (14, 24, 36):
        p.lathe((0, 0, z0 + 1), (0, 0, z0 - 0.6), [(0, r - 1.6, "steel"), (0, r + 1.6, "steel"), (1.6, r + 1.2, "hull_dark"), (1.6, r - 1.2, "hull_dark")], "steel", 48, closed=True)
    p.lathe((0, 0, 70), (0, 0, 34), [(0, 7.8, "hull_dark"), (5, 7.8, "hull_dark"), (6, 4, "steel")] + [q for k in range(5) for q in ((8 + k * 4.4, 4, "steel"), (8.6 + k * 4.4, 7.6 - k * 0.6, "bone"), (10.4 + k * 4.4, 7.6 - k * 0.6, "bone"), (11 + k * 4.4, 4, "steel"))]
            + [(31, 4.6, "burnt"), (33, 4.2, "heat"), (36, 0.6, "heat")], "steel", 28)
    # Painted for whoever comes down on it.
    for x in (-88, 88):
        p.mark((x, -44, z1 + 20), (0, 0, -1), (0, 1, 0), 30, 30, "deck")


def works(p):
    """What stands on the deck: machine halls in steps, and the cable's collar."""
    a, b, z0, z1 = 120, 76, 88, 130
    for w, d in ((a, b), (b, a)):
        block_box(p, -w / 2 + 2, w / 2 - 2, -d / 2 + 2, d / 2 - 2, z0, z1 - 0.6 - (0.05 if w > d else 0), "recess", 0.2)
    cross_top(p, a, b, z1, 18, 60)
    for x, y, turn, width in cross_edges(a, b):
        with p.at((x, y, 0), rot=(0, 0, turn)):
            half = width / 2
            n = max(1, round(width / 13))
            for z, k in ((z0, 0), (z0 + 14, 1), (z0 + 28, 2)):
                top = min(z + 14, z1 - 1.6)
                for i in range(n):
                    x0, x1 = -half + width * i / n, -half + width * (i + 1) / n
                    kind = [["gate", "plate"], ["lit", "pipes", "lit"], ["vent", "plate"]][k][i % (2 if k != 1 else 3)]
                    arena.bay(p, kind, x0 + 0.7, x1 - 0.7, z + 0.2, top - 1.3, p.rng.choice(["bone", "hull", "bone"]))
                block_box(p, -half, half, -1.3, 0, top - 1.3, top, "trim" if k == 2 else "hull_dark", 0.2)
            for i in range(n + 1):
                x0 = max(-half + 0.8, min(half - 0.8, -half + width * i / n))
                block_box(p, x0 - 0.8, x0 + 0.8, -1.3, -0.05, z0, z1 - 1.6, "hull", 0.2)
    w = 64
    p.armor([octagon(w, w, 9, 130), octagon(w, w, 9, 138), octagon(w - 3, w - 3, 9, 141), octagon(w - 3, w - 3, 9, 172), octagon(w, w, 9, 177), octagon(w, w, 9, 184), octagon(w - 5, w - 5, 9, 189.6)],
            "bone", 18, 1.0, 0.6, **CALM, caps=(None, "hull_dark"), mats={0: "hull_dark", 4: "trim"})
    windows(p, w - 20, w, 146, 151, 1.4, 5)
    windows(p, w, w - 20, 146, 151, 1.4, 5)
    for turn in (0, 90, 180, 270):
        with p.at(rot=(0, 0, turn)):
            with p.at((0, w / 2, 0)):
                for x in (-17, -8.5, 0, 8.5, 17):
                    block_box(p, x - 1.4, x + 1.4, -1.5, 0, 154, 171, "hull_dark", 0.4)


def cable(p):
    """The last of it that a fight can reach: a mast with a strand at each corner and a rail up each side."""
    z0, z1 = 190, 480
    for sx in (1, -1):
        for sy in (1, -1):
            p.cyl((sx * 14.5, sy * 14.5, z0 - 6), (sx * 14.5, sy * 14.5, z1 + 30), 5.2, "hull_dark", 14, ch=0)
    n = 7
    for i in range(n):
        a, b = z0 + (z1 - z0) * i / n, z0 + (z1 - z0) * (i + 1) / n
        p.armor([octagon(31, 31, 7, a + 3), octagon(31, 31, 7, b - 3)], "bone" if i % 2 else "hull", 20, 0.8, 0.6, **CALM, caps=(None, None), skip=(1, 3, 5, 7))
        p.armor([octagon(40, 40, 8, a - 3), octagon(40, 40, 8, a + 3)], "trim" if i % 2 == 0 else "hull_dark", 16, 0.6, 0.4, **CALM, caps=("hull_dark", "hull_dark"))
        for turn in (0, 90, 180, 270):
            with p.at(rot=(0, 0, turn)):
                block_box(p, -3.4, 3.4, 16, 19.4, a + 3, b - 3, "steel", 0.5)
                for x in (-8, 8):
                    block_box(p, x - 0.5, x + 0.5, 15.4, 16.6, a + 6, b - 6, "lamp", 0.1)
    # Where the open cable begins, out of reach.
    p.armor([octagon(44, 44, 12, 478), octagon(74, 74, 20, 492), octagon(74, 74, 20, 502), octagon(50, 50, 14, 512)], "hull", 22, 1, 0.8, **CALM, caps=("hull_dark", "hull_dark"), mats={1: "trim"})


def foot():
    p = Part("foot", (0, 0, 0), None, 1)
    p.uv_size = 32.0
    for x in (70, -70):
        for y in (70, -70):
            with p.at((x, y, 0)):
                leg(p)
    deck(p)
    works(p)
    cable(p)
    p.finish()
    return p


# The harbour -------------------------------------------------------------------------------------

def hull_along_x(p, rings, mat, size, mats=None, h=0.5):
    """Plates over slices (x, half width, bottom, top, cut) of something that lies along x."""
    made = []
    for x, y, low, top, c in rings:
        made.append([V(x, y, low + c), V(x, y, top - c), V(x, y - c, top), V(x, c - y, top), V(x, -y, top - c), V(x, -y, low + c), V(x, c - y, low), V(x, y - c, low)])
    p.armor(made, mat, size, h, 0.4, **CALM, caps=("hull_dark", "hull_dark"), mats=mats)


def car(p, w, d, h):
    """What goes up the cable: a long pressure hull with the clamps that hold on to it down one side."""
    a, y = w / 2, d / 2
    c = min(d, h) * 0.24
    hull_along_x(p, [(-a, y * 0.55, h * 0.24, h * 0.76, c * 0.5), (-a * 0.8, y, h * 0.03, h * 0.97, c), (-a * 0.45, y, h * 0.03, h * 0.97, c), (-a * 0.38, y * 0.93, h * 0.07, h * 0.93, c),
                     (a * 0.38, y * 0.93, h * 0.07, h * 0.93, c), (a * 0.45, y, h * 0.03, h * 0.97, c), (a * 0.8, y, h * 0.03, h * 0.97, c), (a, y * 0.55, h * 0.24, h * 0.76, c * 0.5)],
                 "bone", 12, {0: "trim", 6: "trim", 1: "hull", 5: "hull"})
    for x in (-a * 0.62, -a * 0.2, a * 0.2, a * 0.62):
        for s in (1, -1):
            block_box(p, x - 1.2, x + 1.2, s * y - 1.4, s * y, h * 0.3, h * 0.7, "hull_dark", 0.3)
            for k in range(4):
                block_box(p, x + 2.4 + k * 2.2, x + 3.9 + k * 2.2, s * (y * 0.96) - 0.4, s * (y * 0.96) + 0.4, h * 0.52, h * 0.64, "lamp" if (k + int(x)) % 3 else "recess", 0.05)
        block_box(p, x - 1.6, x + 1.6, -y * 0.5, y * 0.5, h * 0.9, h, "hull_dark", 0.4)
        p.cyl((x, -y * 0.42, h * 0.955), (x, y * 0.42, h * 0.955), h * 0.04, "steel", 12)


def wrecked_car(p, w, d, h):
    """One that came down: on its side, its nose crushed, half of its plates gone."""
    with p.at(rot=(0, 0, 0 if w > d else 90)):
        long, wide = max(w, d), min(w, d)
        with p.at((0, 0, h * 0.5), rot=(24, 0, 3.2)):
            with p.at((0, 0, -h * 0.47)):
                car(p, long * 0.985, wide * 0.77, h * 0.9)
        # The frames that show where it burst, and what it brought down with it.
        for i in range(7):
            x = -long * 0.44 + i * long * 0.145
            p.beam((x, -wide * 0.42, 0), (x + p.rng.uniform(-2, 2), -wide * 0.3, h * p.rng.uniform(0.35, 0.85)), 1.1, 1.6, "steel", 0.1)
            p.beam((x + 3, wide * 0.44, 0), (x + p.rng.uniform(0, 5), wide * 0.28, h * p.rng.uniform(0.3, 0.7)), 1.1, 1.6, "steel", 0.1)
        for i in range(4):
            x, y = p.rng.uniform(-0.38, 0.38) * long, p.rng.choice([-1, 1]) * wide * 0.4
            with p.at((x, y, 1.6), rot=(p.rng.uniform(-14, 14), p.rng.uniform(-14, 14), p.rng.uniform(0, 90))):
                p.box((0, 0, 0), (6.5, 4, 1.2), p.rng.choice(["bone", "trim", "hull_dark"]), 0.2)


def barge(p, w, d, h):
    with p.at(rot=(0, 0, 0 if w > d else 90)):
        a, y = max(w, d) / 2, min(w, d) / 2
        rings = [[V(x, half, low), V(x, half, h - 0.5), V(x, -half, h - 0.5), V(x, -half, low)] for x, half, low in ((-a, y - 3, h * 0.45), (-a + 7, y, -1), (a - 7, y, -1), (a, y - 3, h * 0.45))]
        p.armor(rings, "hull_dark", 13, 0.5, 0.3, **CALM, caps=("hull_dark", "hull_dark"))
        p.cover(up(-a + 2, a - 2, -y + 1.6, y - 1.6, h - 0.4), lambda u, v: "hull" if int(u * 9) % 3 else "hull_dark", 11, 0.4, 0.4, **CALM)
        for s in (1, -1):
            block_box(p, -a + 5, a - 5, s * (y - 0.8) - 0.8, s * (y - 0.8) + 0.8, h - 1.2, h, "trim", 0.2)
            block_box(p, s * (a - 1.2) - 1.2, s * (a - 1.2) + 1.2, -y + 3, y - 3, h - 1.2, h, "trim", 0.2)
            n = round(2 * a / 9)
            for i in range(1, n):
                x = -a + 2 * a * i / n
                p.cyl((x, s * (y - 0.5), h - 4.2), (x, s * (y + 0.25), h - 4.2), 1.7, "recess", 14, ch=0.2)
                if i % 2:
                    block_box(p, x + 3.6, x + 5.2, s * (y - 0.5) - 0.5, s * (y - 0.5) + 0.6, h - 1.9, h - 1.3, "lamp", 0.05)
            for x in (-a + 9, a - 9):
                p.cyl((x, s * (y - 3), h - 0.4), (x, s * (y - 3), h + 0.5), 0.7, "steel", 10)
        p.mark((0, -40, h * 0.45), (0, 1, 0), (0, 0, 1), 16, 4, "stripes")


def breakwater(p, w, d, h):
    with p.at(rot=(0, 0, 0 if w > d else 90)):
        long, y = max(w, d), min(w, d) / 2
        n = round(long / 15)
        for i in range(n):
            a, b = -long / 2 + long * i / n, -long / 2 + long * (i + 1) / n
            with p.at(((a + b) / 2, 0, 0)):
                half = (b - a) / 2 - 0.25
                ring = lambda k, z: [V(half, k, z), V(-half, k, z), V(-half, -k, z), V(half, -k, z)]
                top = h - 0.3 - (0.5 if i % 2 else 0)
                p.armor([ring(y, -1), ring(y, 4.5), ring(y - 1.6, 6), ring(y - 1.6, top - 1), ring(y - 0.8, top)], "hull" if i % 3 else "bone", 11, 0.4, 0.3, **CALM, caps=(None, "hull_dark"), mats={0: "hull_dark", 3: "trim" if i % 2 else "hull"})
                block_box(p, -0.8, 0.8, -0.8, 0.8, top, h + 0.3, "lamp", 0.1)


def quay(p, w, d, h):
    block_box(p, -w / 2 + 1, w / 2 - 1, -d / 2 + 1, d / 2 - 1, -1, h - 0.6, "hull_dark", 0.2)
    p.cover(up(-w / 2 + 2, w / 2 - 2, -d / 2 + 2, d / 2 - 2, h - 0.4), lambda u, v: "hull_dark" if int(u * 8) % 4 == 1 else "hull", 19, 0.4, 0.4, **CALM)
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, 0)):
                block_box(p, -width / 2, width / 2, -2, 0, h - 1.4, h, "trim", 0.25)
                n = round(width / 11)
                for i in range(n):
                    x = -width / 2 + width * (i + 0.5) / n
                    block_box(p, x - 1.8, x + 1.8, -1.2, 0, -1, h - 1.4, "hull", 0.25)
                    if i % 2:
                        block_box(p, x + 4.4, x + 6.2, -1.2, -0.7, h - 2.6, h - 1.8, "lamp", 0.05)
    for x in (-24, 24):
        block_box(p, x - 0.5, x + 0.5, -d / 2 + 4, d / 2 - 4, h - 0.3, h + 0.15, "steel", 0.05)
    p.mark((0, 0, h + 20), (0, 0, -1), (0, 1, 0), 30, 30, "deck")


def crane_leg(p, w, d, h):
    for s in (1, -1):
        y = s * (d / 2 - 4)
        with p.at((0, y, 0)):
            p.armor([octagon(w, 8, 1.2, 0), octagon(w, 8, 1.2, 9), octagon(w - 3, 7, 1.2, 12), octagon(w - 3, 7, 1.2, h)], "trim", 12, 0.5, 0.3, **CALM, mats={0: "hull_dark"}, caps=(None, None))
    block_box(p, -w * 0.28, w * 0.28, -d / 2 + 7, d / 2 - 7, 8, h - 2, "recess", 0.2)
    n = 4
    for i in range(n):
        a, b = 10 + (h - 12) * i / n, 10 + (h - 12) * (i + 1) / n
        for s in (1, -1):
            x = s * (w / 2 - 2.4)
            flip = 1 if i % 2 else -1
            p.beam((x, -flip * (d / 2 - 7), a), (x, flip * (d / 2 - 7), b), 1.6, 2.2, "steel", 0.2, up=(1, 0, 0))
            block_box(p, x - 1.2, x + 1.2, -d / 2 + 7, d / 2 - 7, b - 1.6, b, "hull", 0.25)
            block_box(p, s * w * 0.29 - 0.2, s * w * 0.29 + 0.2, -8, 8, a + 4, a + 5.4, "lamp" if i % 2 else "hull_dark", 0.05)
    # It runs on rails, so it has wheels.
    for y in (-12, -5, 5, 12):
        p.cyl((-w * 0.32, y, 3), (w * 0.32, y, 3), 2.8, "steel", 16)


def crane_beam(p, w, d, h):
    roof(p, w, d, h, "hull")
    for s in (1, -1):
        y = s * (d / 2 - 3)
        for z, paint in ((1.4, "trim"), (h - 2.6, "trim")):
            block_box(p, -w / 2, w / 2, y - 3, y + 2.9, z - 1.4, z + 1.4, paint, 0.4)
        n = 10
        for i in range(n):
            a, b = -w / 2 + w * i / n, -w / 2 + w * (i + 1) / n
            p.beam((a + 0.6, y, 2.6 if i % 2 else h - 3.8), (b - 0.6, y, h - 3.8 if i % 2 else 2.6), 2, 2, "steel", 0.2)
            block_box(p, a + w / n / 2 - 1.2, a + w / n / 2 + 1.2, s * (d / 2 - 0.6) - 0.5, s * (d / 2 - 0.6) + 0.5, 0.8, 1.6, "lamp", 0.05)
    block_box(p, -w / 2 + 1, w / 2 - 1, -d / 2 + 6, d / 2 - 6, 3, h - 1, "recess", 0.2)
    # The trolley, with its cab.
    p.armor([octagon(26, d - 1, 2, 0.2), octagon(26, d - 1, 2, 5), octagon(20, d - 1, 2, 11)], "bone", 9, 0.4, 0.3, **CALM, mats={(0, 0): "lit", (0, 4): "lit"})
    p.mark((-w * 0.3, -60, h - 2.6), (0, 1, 0), (0, 0, 1), 11, 2.75, "stripes")


def pylon(p, w, d, h):
    p.armor([octagon(w, d, 3, -1), octagon(w, d, 3, 7), octagon(w - 3, d - 3, 3, 10), octagon(w - 3, d - 3, 3, h - 9), octagon(w, d, 3, h - 5), octagon(w, d, 3, h)], "bone", 14, 0.7, 0.4, **CALM, mats={0: "hull_dark", 4: "hull"}, caps=(None, "hull_dark"))
    for s in (1, -1):
        p.cyl((0, s * (d / 2 - 0.7), 9), (0, s * (d / 2 - 0.7), h - 6), 0.7, "steel", 8, ch=0)
        block_box(p, -4, 4, s * d / 2 - 0.4, s * d / 2 + 0.2, 7.4, 8.6, "lamp", 0.05)


def span(p, w, d, h):
    arena.girder(p, w, d, h)
    for y in (-3.4, 3.4):
        block_box(p, -w / 2, w / 2, y - 0.5, y + 0.5, h - 0.3, h + 0.2, "steel", 0.05)


def fallen_span(p, w, d, h):
    with p.at((0, 0, 1.2), rot=(3, 2.4, 1.5)):
        with p.at((0, 0, 1.4)):
            arena.girder(p, w - 4, d - 5, 10)
    for i in range(6):
        x = -w / 2 + 8 + i * (w - 16) / 5
        p.beam((x, p.rng.choice([-1, 1]) * (d / 2 - 3), 0), (x + p.rng.uniform(-6, 6), p.rng.uniform(-6, 6), h - 2), 1.2, 1.2, "steel", 0.1)
        with p.at((x, p.rng.uniform(-9, 9), 1.5), rot=(p.rng.uniform(-20, 20), p.rng.uniform(-20, 20), p.rng.uniform(0, 90))):
            p.box((0, 0, 0), (9, 5, 2), p.rng.choice(["hull", "hull_dark", "trim"]), 0.3)


def hall_roof(p, w, d, h):
    roof(p, w, d, h, "hull")
    block_box(p, -w / 2 + 1, w / 2 - 1, -d / 2 + 1, d / 2 - 1, 5, h - 0.8, "hull_dark", 0.2)
    n = round(w / 17)
    for i in range(n + 1):
        x = max(-w / 2 + 1.2, min(w / 2 - 1.2, -w / 2 + w * i / n))
        block_box(p, x - 1.2, x + 1.2, -d / 2, d / 2, 0, 5, "trim" if i % 3 == 0 else "hull", 0.3)
        if i < n:
            for y in (-26, 0, 26):
                block_box(p, x + 6, x + 11, y - 0.9, y + 0.9, 4.3, 5, "lamp", 0.05)
    for y in (-40, -13, 13, 40):
        block_box(p, -w / 2, w / 2, y - 0.8, y + 0.8, 1.5, 4.5, "steel", 0.2)
    for s in (1, -1):
        for i in range(n):
            x = -w / 2 + w * (i + 0.5) / n
            p.cover(out(x - 7, x + 7, 0.6, h - 1.8, -0.7) if s > 0 else [V(-q.x + 2 * x, -q.y, q.z) for q in out(x - 7, x + 7, 0.6, h - 1.8, -0.7)], "bone", 12, 0.5, 0.3, **CALM) if False else None
            block_box(p, x - 6.8, x + 6.8, s * d / 2 - 0.8, s * d / 2, 0.6, h - 1.8, "bone" if i % 2 else "hull", 0.3) if s > 0 else block_box(p, x - 6.8, x + 6.8, s * d / 2, s * d / 2 + 0.8, 0.6, h - 1.8, "bone" if i % 2 else "hull", 0.3)


def lookout(p, w, d, h):
    if h == 14:
        p.armor([octagon(w, d, 8, -1), octagon(w, d, 8, 6), octagon(w - 4, d - 4, 8, h - 0.5)], "hull", 14, 0.6, 0.4, **CALM, caps=(None, "hull_dark"), mats={0: "hull_dark", (1, 0): "trim", (1, 4): "trim"})
    elif h > 60:
        p.armor([octagon(w, d, 6, 0), octagon(w, d, 6, 9), octagon(w - 3, d - 3, 6, 14), octagon(w - 3, d - 3, 6, h - 14), octagon(w, d, 6, h)], "bone", 15, 0.7, 0.4, **CALM, caps=(None, None), mats={0: "hull_dark", 3: "trim"})
        for z in (30, 52, 74):
            windows(p, w - 11, d, z, z + 2.6, 1.3, 4)
            windows(p, w, d - 11, z, z + 2.6, 1.3, 4)
    else:
        p.armor([octagon(w - 14, d - 14, 14, 0), octagon(w, d, 16, 6), octagon(w, d, 16, 9), octagon(w - 3, d - 3, 16, 9.6), octagon(w - 3, d - 3, 16, 16.4), octagon(w, d, 16, 17), octagon(w, d, 16, 21), octagon(w - 6, d - 6, 15, h - 0.5)],
                "hull", 15, 0.6, 0.4, **CALM, caps=("hull_dark", "hull_dark"), mats={3: "lit", 1: "trim", 5: "bone"})
        p.cyl((0, 0, h - 1), (0, 0, h + 30), 0.9, "steel", 10, r2=0.4)
        for z, r in ((h + 8, 6), (h + 15, 4)):
            p.beam((-r, 0, z), (r, 0, z), 0.5, 0.5, "steel", 0.08)
        block_box(p, -0.8, 0.8, -0.8, 0.8, h + 29, h + 30.6, "heat", 0.1)


def silo(p, w, d, h):
    p.armor([octagon(w, d, 10, -1), octagon(w, d, 10, 5), octagon(w - 1.6, d - 1.6, 10, 6), octagon(w - 1.6, d - 1.6, 10, h - 9), octagon(w, d, 10, h - 8), octagon(w, d, 10, h - 5), octagon(w - 6, d - 6, 9, h - 0.6)], "bone", 16, 0.4, 0.4, **CALM,
            caps=(None, "hull_dark"), mats={0: "hull_dark", 4: "trim", 5: "hull"})
    for s in (1, -1):
        for x in (-6, 6):
            p.cyl((x, s * (d / 2 - 0.2), 0), (x, s * (d / 2 - 0.2), h - 8), 0.8, "steel", 9, ch=0)
        block_box(p, -9, 9, s * d / 2 - 1.2, s * d / 2, 17, 18.2, "hull_dark", 0.15)
        block_box(p, -9, 9, s * d / 2 - 1.2, s * d / 2, 30, 31.2, "hull_dark", 0.15)
    p.mark((0, -60, 24), (0, 1, 0), (0, 0, 1), 11, 8.5, "number")


def block(w, d, h, bottom):
    p = Part(f"tether_{w}x{d}x{h}", (0, 0, 0), None, 0)
    p.uv_size = 32.0 if h > 14 else 16.0
    long, wide = max(w, d), min(w, d)
    make = {(80, 16, 18): car, (100, 30, 9): barge, (170, 90, 6): quay, (40, 14, 80): crane_leg, (150, 20, 18): crane_beam, (40, 16, 44): pylon, (160, 30, 10): span, (90, 30, 10): span,
            (120, 32, 16): fallen_span, (80, 34, 28): wrecked_car, (170, 110, 12): hall_roof, (170, 10, 58): arena.building, (50, 50, 46): silo}.get((long, wide, h))
    if make is None:
        make = breakwater if h == 14 and wide == 12 else lookout
    make(p, w, d, h)
    p.finish()
    over = max(max(abs(v.x) for v in p.v) - w / 2, max(abs(v.y) for v in p.v) - d / 2)
    if over > 0.6:
        print(f"{p.name} stands {over:.2f} m out of its block")
    return p


def climber():
    """A car on its way up, seen from a kilometre below. Its foot is at the origin."""
    p = Part("climber", (0, 0, 0), None, 5)
    p.uv_size = 32.0
    with p.at(rot=(0, -90, 0)):
        with p.at((22, 0, -7)):
            car(p, 44, 13, 14)
    p.finish()
    return p


def build_parts():
    return [foot(), climber()] + [block(*b) for b in blocks()]


if __name__ == "__main__":
    for part in build_parts():
        print(part.name, part.tris())
