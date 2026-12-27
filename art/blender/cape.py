"""The fortress on the cape: its wall and gate, what stands behind them, its guns, and the lighthouse.

As in arena.py, sizes are read from the simulation's source and every model fills its block. The sea is
where +y is. Cliffs, rocks and the ground behind the wall are made in places/cape.rs.
"""

import math
import re
from pathlib import Path

import arena
import tether
from arena import block_box, out, sides, up
from kit import SLOT, Part, V
from tether import CALM, octagon, windows

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/cape.rs"
# The fortress has paints of its own, over the same shapes.
PAINTS = {"hull": "keep", "hull_dark": "keep_dark", "bone": "keep_pale", "trim": "keep_trim", "lit": "keep_lit"}


def blocks():
    """Every size there is a model for, and the lowest that a block of it begins."""
    source = SOURCE.read_text()
    known = {name: int(value) for name, value in re.findall(r"const (\w+): i32 = (\d+);", source)}
    found = {(44, 44, known["FORT_TOP"]): 0}
    for text in (source.split("FORT: &[Solid] = &[")[1].split("\n];")[0], source.split("SEA: &[Solid] = &[")[1].split("\n];")[0]):
        for numbers in re.findall(r"block\(([^)]*)\)", text):
            _, _, wide, deep, bottom, top = (eval(n, {}, known) for n in numbers.split(","))
            found[wide, deep, top - bottom] = bottom
    # Those of what can be taken apart are in keep.py.
    return sorted(size for size in found if size not in ((260, 90, 90), (14, 152, 12)))


def finish(p):
    p.finish()
    swap = {SLOT[a]: SLOT[b] for a, b in PAINTS.items()}
    p.m = [swap.get(m, m) for m in p.m]
    return p


def ngon(n, r, z, turn=0.5):
    return [V(r * math.cos((i + turn) / n * math.tau), r * math.sin((i + turn) / n * math.tau), z) for i in range(n)]


def flat_roof(p, w, d, h, size=17):
    p.cover(up(-w / 2 + 1.6, w / 2 - 1.6, -d / 2 + 1.6, d / 2 - 1.6, h - 0.45), lambda u, v: "hull" if (int(u * 6) * 3 + int(v * 4)) % 5 == 0 else "hull_dark", size, 0.45, 0.4, **CALM)


# The wall ----------------------------------------------------------------------------------------

def leaning(w, yf, yb, z):
    """A cut through something long in x: its two ends are flush with what stands next to it."""
    return [V(w / 2, yf, z), V(-w / 2, yf, z), V(-w / 2, yb, z), V(w / 2, yb, z)]


def wall(p, w, d, h):
    f = d / 2
    p.armor([leaning(w, f, -f, -2), leaning(w, f, -f, 20), leaning(w, f - 4, -f + 3, 25), leaning(w, f - 9, -f + 6, 84), leaning(w, f, -f + 2, 91), leaning(w, f, -f, h - 6), leaning(w, f, -f, h)],
            "bone", 21, 1.1, 0.6, **CALM, caps=(None, None), skip=(1, 3), mats={0: "hull_dark", 1: "hull_dark", 3: "hull", 4: "hull", 5: "trim"})
    flat_roof(p, w, d, h, 24)
    for s in (1, -1):
        block_box(p, -w / 2, w / 2, s * (f - 1.2) - 1.2, s * (f - 1.2) + 1.2, h - 1.6, h, "hull", 0.3)
    n = 4
    for i in range(n):
        x = -w / 2 + w * (i + 0.5) / n
        # Buttresses, with a lamp at the foot and at the head of each.
        for s, lean in ((1, 9), (-1, 6)):
            p.armor([[V(x + 7, s * f, -2), V(x - 7, s * f, -2), V(x - 7, s * (f - 14), -2), V(x + 7, s * (f - 14), -2)],
                     [V(x + 7, s * f, 58), V(x - 7, s * f, 58), V(x - 7, s * (f - 14), 58), V(x + 7, s * (f - 14), 58)],
                     [V(x + 5, s * (f - 1), 88), V(x - 5, s * (f - 1), 88), V(x - 5, s * (f - 14), 88), V(x + 5, s * (f - 14), 88)]],
                    "hull", 15, 0.8, 0.5, **CALM, caps=(None, None), mats={(1, 0): "bone"} if s > 0 else None)
            block_box(p, x - 2.4, x + 2.4, s * f - 0.5, s * f + 0.3, 47, 49, "lamp", 0.1)
            block_box(p, x - 5.4, x + 5.4, s * f - 0.8, s * f + 0.25, 22, 24.5, "trim", 0.2)
        # Between them: slits with light behind, louvres, and pipes.
        x += w / n / 2
        if i < n - 1:
            for z in (36, 50, 64):
                y = f - 4 - 5 * (z - 25) / 59
                block_box(p, x - 13, x + 13, y - 3, y + 1.6, z - 2.6, z + 5.6, "hull_dark", 0.6)
                for k in range(4):
                    block_box(p, x - 10.6 + k * 5.6, x - 6.2 + k * 5.6, y, y + 1.9, z, z + 3, "lit" if (k * 7 + i * 3 + z) % 5 else "recess", 0.1)
            for k in (-1, 0, 1):
                p.cyl((x + k * 4.4, f - 4.2, 26), (x + k * 4.4, f - 8.2, 82), 1.5, "steel", 9, ch=0)
            p.louvre(out(x - 15, x + 15, 5, 17, f + 0.05), "hull_dark", 5, 1.4)
    p.mark((-w * 0.3, 60, 74), (0, -1, 0), (0, 0, 1), 16, 12, "number")


def gate_tower(p, w, d, h):
    p.armor([octagon(w, d, 6, -2), octagon(w, d, 6, 26), octagon(w - 4, d - 8, 8, 32), octagon(w - 8, d - 18, 10, 128), octagon(w, d - 2, 8, 138), octagon(w, d, 8, 156), octagon(w - 3, d - 3, 8, 160), octagon(w - 5, d - 5, 8, h - 0.5)],
            "bone", 22, 1.2, 0.7, **CALM, caps=(None, "hull_dark"), mats={0: "hull_dark", 1: "trim", 3: "hull", 4: "hull", 5: "trim", (2, 1): "hull", (2, 7): "hull"})
    for s in (1, -1):
        y0, y1 = s * (d / 2 - 4), s * (d / 2 - 9)
        # A tall slot full of light, seen from far out at sea.
        p.beam((0, y0, 34), (0, y1, 126), 9, 5, "hull_dark", 0.6, up=(1, 0, 0))
        p.beam((0, y0 + s * 2.2, 38), (0, y1 + s * 2.2, 122), 3, 2, "heat" if s > 0 else "lamp", 0.2, up=(1, 0, 0))
        for z in (52, 70, 88, 106):
            block_box(p, -8, 8, s * (d / 2 - 11), s * (d / 2 - 1.5 - 5 * (z - 32) / 96), z - 1.4, z + 1.4, "trim", 0.4)
        for x in (-19, 19):
            block_box(p, x - 4, x + 4, s * (d / 2 - 14), s * (d / 2 - 1), 116, 138, "hull_dark", 0.8)
    windows(p, w - 16, d, 144, 148, 1.2, 5)
    windows(p, w, d - 16, 144, 148, 1.2, 5)


def arch(p, w, d, h):
    arena.girder(p, w, d, h)
    for y in (d / 2 - 0.6, -d / 2 + 0.6):
        for k in range(8):
            x = -w / 2 + w * (k + 0.5) / 8
            block_box(p, x - 6, x + 6, y - 0.6, y + 0.6, h * 0.42, h * 0.58, "lit" if k % 3 else "hull_dark", 0.2)


def gate():
    """One of the four leaves that close the way in. They come apart when something large hits them."""
    p = Part("gate", (0, 0, 0), None, 3)
    p.uv_size = 32.0
    w, d, h = 40, 10, 104
    for i in range(6):
        z0, z1 = h * i / 6, h * (i + 1) / 6
        ring = lambda k, z: octagon(w - 0.6, d - k, 1.2, z)
        p.armor([ring(2.4, z0), ring(0, z0 + 2), ring(0, z1 - 2), ring(2.4, z1)], "hull" if i % 2 else "hull_dark", 13, 0.6, 0.5, **CALM, caps=("hull_dark", "hull_dark"))
        for s in (1, -1):
            block_box(p, -w / 2 + 2, w / 2 - 2, s * d / 2 - 0.6, s * d / 2 + 0.2, (z0 + z1) / 2 - 1.2, (z0 + z1) / 2 + 1.2, "trim", 0.2)
    for s in (1, -1):
        p.mark((0, s * 40, 52), (0, -s, 0), (0, 0, 1), 30, 7.5, "stripes")
    return finish(p)


# Behind it ---------------------------------------------------------------------------------------

def pedestal(p, w, d, h):
    p.armor([octagon(w, d, 9, -0.5), octagon(w, d, 9, 7), octagon(w - 5, d - 5, 9, h - 0.6)], "hull", 14, 0.6, 0.4, **CALM, caps=(None, "hull_dark"), mats={0: "hull_dark", 1: "trim"})
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            for x in (-14, 0, 14):
                block_box(p, x - 2.4, x + 2.4, far - 1, far + 0.2, 2.6, 4.4, "heat", 0.1)


def gun_tower(p, w, d, h):
    p.armor([octagon(w, d, 10, -0.5), octagon(w, d, 10, 12), octagon(w - 12, d - 12, 9, 20), octagon(w - 14, d - 14, 9, h - 22), octagon(w, d, 12, h - 12), octagon(w, d, 12, h - 3), octagon(w - 3, d - 3, 12, h - 0.5)],
            "bone", 15, 0.8, 0.5, **CALM, caps=(None, "hull_dark"), mats={0: "hull_dark", 3: "hull", 4: "trim"})
    for turn in (0, 90, 180, 270):
        with p.at(rot=(0, 0, turn)):
            for x in (-7, 7):
                block_box(p, x - 1.6, x + 1.6, 16, 19.6, 20, h - 18, "hull_dark", 0.5)
            for z in (30, 42):
                block_box(p, -4, 4, 17, 19.4, z, z + 3, "lit", 0.2)


def antenna(p, w, d, h):
    p.armor([octagon(w, d, 5, -0.5), octagon(w, d, 5, 8), octagon(w - 8, d - 8, 5, 13)], "hull_dark", 12, 0.6, 0.4, **CALM, caps=(None, "hull"))
    legs = [(sx, sy) for sx in (1, -1) for sy in (1, -1)]
    half = lambda z: 9.5 - 5.5 * z / h
    n = 9
    for i in range(n):
        a, b = 12 + (h - 16) * i / n, 12 + (h - 16) * (i + 1) / n
        for sx, sy in legs:
            p.beam((sx * half(a), sy * half(a), a), (sx * half(b), sy * half(b), b), 1.7, 1.7, "trim" if i % 2 else "bone", 0.15)
        for s in (1, -1):
            p.beam((-half(a), s * half(a), a), (half(b), s * half(b), b), 0.8, 0.8, "steel", 0.1)
            p.beam((s * half(a), half(a), a), (s * half(b), -half(b), b), 0.8, 0.8, "steel", 0.1)
        block_box(p, -half(b) - 0.6, half(b) + 0.6, -half(b) - 0.6, half(b) + 0.6, b - 0.7, b, "hull_dark", 0.2)
    for z, turn, r in ((h * 0.55, 30, 8), (h * 0.72, 150, 7), (h * 0.86, 275, 6)):
        with p.at((0, 0, z), rot=(0, 0, turn)):
            p.lathe((0, half(z) + 0.5, 0), (0, half(z) + 5, 1.2), [(0, 0.8, "steel"), (1.4, r * 0.75, "bone"), (3.4, r, "bone"), (3.1, r * 0.95, "hull_dark"), (1.8, 0.5, "hull_dark")], "bone", 20)
    p.cyl((0, 0, h - 4), (0, 0, h), 0.8, "steel", 8)
    block_box(p, -1.2, 1.2, -1.2, 1.2, h - 5, h - 3, "heat", 0.2)


def pier(p, w, d, h):
    tether.quay(p, w, d, h)
    p.marks.clear()


def sea_fort(p, w, d, h):
    for sx in (1, -1):
        for sy in (1, -1):
            p.armor([[V(sx * x, sy * y, z) for x, y in ((21, 21), (9, 21), (9, 9), (21, 9))] for z in (-3, 5)], "hull_dark", 12, 0.5, 0.4, **CALM, caps=(None, None))
            p.armor([[V(sx * x, sy * y, z) for x, y in ((19.5, 19.5), (10.5, 19.5), (10.5, 10.5), (19.5, 10.5))] for z in (5, 17)], "hull", 12, 0.5, 0.4, **CALM, caps=(None, None))
    block_box(p, -9.5, 9.5, -9.5, 9.5, -3, 17, "recess", 0.3)
    p.armor([octagon(w - 6, d - 6, 8, 15), octagon(w, d, 9, 20), octagon(w, d, 9, 27), octagon(w - 5, d - 5, 9, h - 0.5)], "bone", 13, 0.7, 0.4, **CALM, caps=("hull_dark", "hull_dark"), mats={0: "hull_dark", 1: "trim"})
    windows(p, w - 18, d, 22, 25, 1.0, 5)
    windows(p, w, d - 18, 22, 25, 1.0, 5)
    for s in (1, -1):
        p.cyl((s * 12, -21.4, -2), (s * 12, -21.4, 26), 0.9, "steel", 8, ch=0)
        block_box(p, s * 17 - 1, s * 17 + 1, 17, 19, h - 0.6, h + 0.6, "heat", 0.2)


def wreck(p, w, d, h):
    """A ship like those in the basin, broken in two, its stern in the air."""
    with p.at((-w * 0.25, 0, -6), rot=(9, 9, 0)):
        tether.barge(p, w * 0.5, d * 0.8, 20)
        block_box(p, -20, 2, -9, 9, 19, 30, "hull_dark", 0.8)
        windows_at = [(-18 + k * 4.6) for k in range(4)]
        for x in windows_at:
            block_box(p, x, x + 2.6, 8.6, 9.3, 24, 26.4, "recess", 0.1)
    with p.at((w * 0.27, 1, -9), rot=(-14, -13, 5)):
        tether.barge(p, w * 0.42, d * 0.78, 19)
    for i in range(9):
        x = -12 + i * 3.4
        p.beam((x, p.rng.uniform(-11, 11), -2), (x + p.rng.uniform(-7, 7), p.rng.uniform(-13, 13), p.rng.uniform(6, 21)), 1.0, 1.4, "steel", 0.1)


# The lighthouse ----------------------------------------------------------------------------------

def bastion(p, w, d, h):
    p.armor([octagon(w, d, 34, -1), octagon(w, d, 34, 14), octagon(w - 10, d - 10, 34, 20), octagon(w - 18, d - 18, 32, 44), octagon(w - 6, d - 6, 34, 48), octagon(w - 8, d - 8, 34, h - 0.6)],
            "bone", 22, 1.1, 0.6, **CALM, caps=(None, "hull_dark"), mats={0: "hull_dark", 1: "trim", 4: "hull"})
    for i in range(8):
        with p.at(rot=(0, 0, i * 45)):
            far = w / 2 - 6 if i % 2 == 0 else w / 2 * 1.13
            for x in (-20, 20) if i % 2 == 0 else (0,):
                p.beam((x, far + 1, 0), (x, far - 6, 45), 12, 10, "hull", 0.8, up=(1, 0, 0))
            if i % 2 == 0:
                block_box(p, -12, 12, far - 6, far - 0.5, 22, 38, "hull_dark", 0.8)
                for k in range(4):
                    block_box(p, -10 + k * 5.2, -5.8 + k * 5.2, far - 1, far, 25, 35, "lit", 0.15)


def shaft(p, w, d, h):
    """Round, in drums, with four spines that carry the current up to the lamp."""
    r = w / 2
    rings, mats, z = [], {}, 0
    radius = lambda z: r - 1 - 12 * min(1, z / (h * 0.8)) ** 0.7
    n = 9
    rings.append(ngon(16, r, -1))
    for i in range(n):
        z0, z1 = h * i / n, h * (i + 1) / n
        for q, grow in ((z0 + 5, 0), (z1 - 4, 0), (z1 - 2.5, 2.2), (z1 - 0.5, 2.2)):
            rings.append(ngon(16, min(r, radius(q) + grow), q))
            mats[len(rings) - 1] = {0: "bone" if i % 3 else "hull", 1: "hull", 2: "trim" if i % 3 == 2 else "hull_dark", 3: "hull"}[(len(rings) - 2) % 4]
    p.armor(rings, "bone", 17, 0.9, 0.5, **CALM, caps=(None, None), mats=mats)
    for i in range(4):
        with p.at(rot=(0, 0, 45 + i * 90)):
            for k in range(n):
                z0, z1 = h * k / n + 2, h * (k + 1) / n - 2
                a, b = radius(z0), radius(z1)
                p.beam((0, a + 1.5, z0), (0, b + 1.5, z1), 13, 9, "hull_dark", 0.9, up=(1, 0, 0))
                p.beam((0, a + 6, z0 + 3), (0, b + 6, z1 - 3), 3.4, 1.6, "heat", 0.2, up=(1, 0, 0))
                block_box(p, -8, 8, b - 3, b + 7.2, z1 - 1, z1 + 3, "trim" if k % 2 else "hull", 0.5)
        with p.at(rot=(0, 0, i * 90)):
            for k in range(n):
                z0 = h * (k + 0.35) / n
                a = radius(z0) * math.cos(math.pi / 16)
                block_box(p, -6, 6, a - 2, a + 1.6, z0 - 1.5, z0 + 9, "hull_dark", 0.5)
                for x in (-4.2, -1.2, 1.8):
                    block_box(p, x, x + 2.4, a, a + 1.9, z0, z0 + 7.5, "lit" if (k + int(x)) % 4 else "recess", 0.1)
    # It flares out to a walk round the top.
    p.lathe((0, 0, h - 22), (0, 0, h), [(0, radius(h - 22) + 1, "hull_dark"), (15, r - 2, "hull"), (19, r, "trim"), (22, r, "hull_dark"), (22, 0.1, "hull_dark")], "hull", 32)


def gallery(p, w, d, h):
    """The neck under the lamp. It is thin and its ribs stand free, so that a shot from below gets through."""
    r = w / 2
    p.lathe((0, 0, 0), (0, 0, h), [(-1, r + 9, "hull_dark"), (3, r + 9, "trim"), (4, r - 5, "hull"), (15, r - 5, "hull"), (15.5, r - 3, "trim"), (18, r - 3, "hull_dark"), (18.5, r - 5, "hull"), (h - 9, r - 5, "hull"), (h - 4, r, "hull_dark"), (h, r, "hull_dark")], "hull", 32)
    for i in range(12):
        with p.at(rot=(0, 0, i * 30)):
            block_box(p, -2.6, 2.6, r - 6, r - 4.4, 21, 34, "lit" if i % 4 else "lamp", 0.1)
    for i in range(8):
        with p.at(rot=(0, 0, i * 45 + 22.5)):
            p.beam((0, 48, -1), (0, 40, h * 0.55), 4.4, 3.2, "bone", 0.4, up=(1, 0, 0))
            p.beam((0, 40, h * 0.55 - 1), (0, 33, h + 1), 4.0, 3.0, "bone", 0.4, up=(1, 0, 0))
            p.beam((0, 24, h * 0.55), (0, 40, h * 0.55), 2.2, 2.2, "hull_dark", 0.3, up=(1, 0, 0))


def lamp_house():
    """What holds the lamp: a crown of ribs and a cap. It comes down when the lamp goes."""
    p = Part("lamp_house", (0, 0, 0), None, 8)
    p.uv_size = 16.0
    p.lathe((0, 0, 0), (0, 0, 9), [(0, 36, "hull_dark"), (3, 36, "trim"), (5, 32, "hull"), (9, 30, "hull_dark"), (9, 0.1, "hull_dark")], "hull", 32)
    for i in range(8):
        with p.at(rot=(0, 0, i * 45 + 22.5)):
            p.beam((0, 33, 2), (0, 30, 48), 4.2, 3.0, "bone", 0.4, up=(1, 0, 0))
            p.beam((0, 31, 47), (0, 14, 62), 4.0, 3.0, "bone", 0.4, up=(1, 0, 0))
            block_box(p, -2.6, 2.6, 28.4, 33.4, 26, 29, "trim", 0.4)
    p.lathe((0, 0, 48), (0, 0, 72), [(0, 0.1, "hull_dark"), (0, 33, "hull_dark"), (3, 34, "trim"), (6, 31, "hull"), (14, 18, "hull"), (17, 8, "hull_dark"), (24, 1.2, "steel")], "hull", 32)
    return finish(p)


def lamp_lens():
    """The lens, which turns: rings of glass, one in another, open to the side it burns toward."""
    p = Part("lamp_lens", (0, 0, 30), None, 9)
    p.uv_size = 16.0
    with p.at((0, 0, 30)):
        for r, wide in ((23, 2.2), (17.5, 1.8), (12, 1.6)):
            p.lathe((0, 20.5 - (23 - r) * 0.25, 0), (0, 25 - (23 - r) * 0.25, 0), [(0, r - wide, "steel"), (0, r, "steel"), (4, r, "hull_dark"), (4, r - wide, "hull_dark")], "steel", 40, closed=True)
        p.lathe((0, 14, 0), (0, 24, 0), [(0, 0.1, "beacon"), (0, 21, "beacon"), (5, 19, "beacon"), (8, 12, "beacon"), (9.5, 0.1, "beacon")], "beacon", 40)
        p.lathe((0, -24, 0), (0, 15, 0), [(0, 5, "hull_dark"), (4, 12, "hull_dark"), (16, 15, "hull"), (30, 23.5, "hull"), (39, 23.5, "trim")], "hull", 32)
        for i in range(6):
            with p.at(rot=(0, i * 60, 0)):
                p.beam((0, -10, 13), (0, 14, 24), 2.4, 2.4, "steel", 0.3)
    return finish(p)


# Guns and generators -----------------------------------------------------------------------------

def gun_base():
    p = Part("gun_base", (0, 0, 0), None, 4)
    p.uv_size = 16.0
    p.lathe((0, 0, 0), (0, 0, 5), [(0, 11, "hull_dark"), (1.6, 11, "trim"), (2.2, 9.6, "hull"), (4, 8.4, "hull_dark"), (5, 0.1, "hull_dark")], "hull", 28)
    for i in range(8):
        with p.at(rot=(0, 0, i * 45)):
            block_box(p, -1.4, 1.4, 8.6, 11, 0, 3.2, "hull", 0.3)
    return finish(p)


def cradle(p):
    """The house that a gun hangs in. Its middle is where the beam starts, 10 m up."""
    for s in (1, -1):
        p.armor([[V(s * 8.6, 4, -6), V(s * 8.6, -6.5, -6), V(s * 5.2, -6.5, -6), V(s * 5.2, 4, -6)], [V(s * 8.6, 3.2, 3), V(s * 8.6, -6, 3), V(s * 5.2, -6, 3), V(s * 5.2, 3.2, 3)],
                 [V(s * 8, 1, 6), V(s * 8, -4.5, 6), V(s * 5.2, -4.5, 6), V(s * 5.2, 1, 6)]], "bone", 5, 0.25, 0.15, **CALM, caps=(None, "hull"))
        p.cyl((s * 5, 0, 0), (s * 9, 0, 0), 2.6, "steel", 16)
    block_box(p, -5.4, 5.4, -8, -1, -6, 2.4, "hull_dark", 0.5)
    block_box(p, -3.4, 3.4, -10.5, -7, -4, 1.6, "hull", 0.5)
    p.louvre([V(3, -10.6, -3), V(-3, -10.6, -3), V(-3, -10.6, 1), V(3, -10.6, 1)], "hull_dark", 4, 0.3)


def head(name, make):
    p = Part(name, (0, 0, 10), None, 6)
    p.uv_size = 16.0
    with p.at((0, 0, 10)):
        cradle(p)
        make(p)
    return finish(p)


def needle(p):
    p.lathe((0, -5, 0), (0, 24, 0), [(0, 3, "hull_dark"), (2, 4.6, "hull"), (9, 4.4, "hull"), (10, 3.2, "hull_dark"), (16, 2.6, "steel"), (17, 3.3, "trim"), (19, 3.3, "trim"), (20, 2.4, "steel"), (26, 2.2, "steel"), (26.5, 3, "hull_dark"), (29, 2.8, "hull_dark"), (29, 1.7, "beacon_hot"), (27, 0.1, "beacon_hot")], "steel", 20)
    for i in range(3):
        with p.at(rot=(0, i * 120, 0)):
            p.beam((0, 4, 4.4), (0, 21, 3.2), 1.1, 1.1, "steel", 0.15)


def scythe(p):
    p.armor([[V(x, y, z) for x, z in ((8, 1.6), (-8, 1.6), (-8, -1.6), (8, -1.6))] for y in (-4,)] + [[V(x, 6, z) for x, z in ((11, 3), (-11, 3), (-11, -3), (11, -3))], [V(x, 14, z) for x, z in ((12.5, 2.2), (-12.5, 2.2), (-12.5, -2.2), (12.5, -2.2))]], "hull", 5, 0.25, 0.15, **CALM, caps=("hull_dark", "hull_dark"), mats={1: "trim"})
    block_box(p, -11, 11, 13.6, 14.9, -0.7, 0.7, "beacon_hot", 0.1)
    for s in (1, -1):
        block_box(p, s * 13 - 1.2, s * 13 + 1.2, 6, 16.5, -3, 3, "bone", 0.4)


def rake(p):
    block_box(p, -13.5, 13.5, 1, 7, -3.2, 3.2, "hull", 0.6)
    block_box(p, -14, 14, 7, 8.4, -3.8, 3.8, "trim", 0.4)
    for k in range(7):
        x = (k - 3) * 3.9
        p.lathe((x, 6, 0), (x, 17, 0), [(0, 1.7, "hull_dark"), (7, 1.5, "steel"), (7.5, 1.8, "hull_dark"), (11, 1.8, "hull_dark"), (11, 1.1, "beacon_hot"), (9.5, 0.1, "beacon_hot")], "steel", 12)


def generator():
    """Three rings held round something that burns too bright to look at."""
    p = Part("generator", (0, 0, 0), None, 7)
    p.uv_size = 16.0
    p.lathe((0, 0, 0), (0, 0, 6), [(0, 22, "hull_dark"), (3, 22, "trim"), (4.5, 19, "hull"), (6, 12, "hull_dark"), (6, 0.1, "hull_dark")], "hull", 32)
    for z, r in ((11, 17), (18, 19), (25, 17)):
        p.lathe((0, 0, z - 2.2), (0, 0, z + 2.2), [(0, r - 4.5, "steel"), (0, r, "hull"), (1.4, r + 0.8, "trim"), (3, r + 0.8, "trim"), (4.4, r, "hull"), (4.4, r - 4.5, "steel")], "hull", 32, closed=True)
    p.lathe((0, 0, 5), (0, 0, 31), [(0, 5, "beacon_hot"), (7, 9, "beacon_hot"), (13, 10, "beacon_hot"), (19, 9, "beacon_hot"), (26, 5, "beacon_hot")], "beacon_hot", 24)
    p.lathe((0, 0, 29), (0, 0, 36), [(0, 0.1, "hull_dark"), (0, 14, "hull_dark"), (2, 15, "trim"), (4, 12, "hull"), (7, 4, "hull_dark"), (7, 0.1, "hull_dark")], "hull", 32)
    for i in range(4):
        with p.at(rot=(0, 0, 45 + i * 90)):
            p.beam((0, 20.5, 2), (0, 18, 31), 5, 3.4, "bone", 0.5, up=(1, 0, 0))
            p.pipe([V(0, 21, 3), V(0, 24, 6), V(0, 26, 2), V(0, 29, 0)], 1.2, "steel", 9)
    return finish(p)


def rim():
    """A hundred metres of the edge of a step in the ground, from its top down. Its foot is at the top's edge."""
    p = Part("rim", (0, 0, 0), None, 2)
    p.uv_size = 32.0
    w = 100
    block_box(p, -w / 2, w / 2, -5, 1.4, -3, 0.4, "hull", 0.4)
    block_box(p, -w / 2, w / 2, 0.2, 1.8, -5, -3.4, "trim", 0.2)
    for i in range(5):
        x = -w / 2 + 20 * (i + 0.5)
        p.armor([[V(x + 3, 4, -56), V(x - 3, 4, -56), V(x - 3, -2, -56), V(x + 3, -2, -56)], [V(x + 2.6, 1.3, -3), V(x - 2.6, 1.3, -3), V(x - 2.6, -2, -3), V(x + 2.6, -2, -3)]], "hull", 13, 0.5, 0.3, **CALM, caps=(None, None))
        for z in range(4):
            p.cover(out(x + 3.2, x + 16.8, -17 - z * 13, -5.6 - z * 13, 0), "bone" if (i + z) % 3 else "hull_dark", 14, 0.5, 0.4, **CALM)
        block_box(p, x + 8, x + 12, 0.3, 1.2, -9, -7.6, "lamp", 0.1)
    return finish(p)


def block(w, d, h):
    p = Part(f"cape_{w}x{d}x{h}", (0, 0, 0), None, 0)
    p.uv_size = 32.0
    make = {(190, 70, 110): wall, (60, 110, 170): gate_tower, (160, 50, 30): arch, (64, 64, 14): pedestal, (50, 50, 70): tether.silo, (30, 30, 120): antenna, (50, 50, 80): gun_tower,
            (190, 190, 54): bastion, (110, 110, 250): shaft, (60, 60, 46): gallery, (200, 24, 12): pier, (150, 34, 18): tether.barge, (180, 40, 34): wreck, (44, 44, 34): sea_fort}
    make.get((w, d, h), arena.building)(p, w, d, h)
    finish(p)
    over = max(max(abs(v.x) for v in p.v) - w / 2, max(abs(v.y) for v in p.v) - d / 2)
    if over > 1.0:
        print(f"{p.name} stands {over:.2f} m out of its block")
    return p


def build_parts():
    guns = [gun_base(), head("needle", needle), head("scythe", scythe), head("rake", rake)]
    return [block(*size) for size in blocks()] + guns + [generator(), lamp_house(), lamp_lens(), gate(), rim()]


if __name__ == "__main__":
    for part in build_parts():
        print(part.name, part.tris())
