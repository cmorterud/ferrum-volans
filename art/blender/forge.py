"""The star forge: the blocks a fight collides with, dressed as a foundry, and what stands round it.

As in arena.py, sizes are read from the simulation's source and every model fills its block. The
star, the molten metal and the flames are drawn by shaders in mech-art.
"""

import math
import re
from pathlib import Path

import arena
from arena import block_box, out, sides, up
from kit import SLOT, Part, V, rect_ring

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/forge.rs"
SMOKED = {"hull": "soot", "hull_dark": "soot_dark", "bone": "brick", "accent": "brick"}
# The ladle is two blocks across each other and one model. The other block has none.
LADLE, NO_MODEL = (120, 84, 120), (84, 120, 120)


def blocks():
    text = SOURCE.read_text()
    lists = [text.split(f"{name}: &[Solid] = &[")[1].split("];")[0] for name in ("MIDDLE", "WORKS")]
    found = set()
    for numbers in re.findall(r"\bblock\(([^)]*)\)", "".join(lists)):
        _, _, wide, deep, bottom, top = (int(n) for n in numbers.split(","))
        found.add((wide, deep, top - bottom))
    # The rest are drawn with the colony's buildings, painted anew.
    colony = {size[:3] for size in arena.blocks()}
    return sorted(found - colony - {NO_MODEL})


def smoke(p):
    """Turns what arena.py built in the colony's colors into the forge's."""
    known = {SLOT[a]: SLOT[b] for a, b in SMOKED.items()}
    p.m = [known.get(m, m) for m in p.m]


def ring(w, d, less, z, cut=0.2):
    """An eight-sided outline `less` metres inside a block's sides."""
    return rect_ring(w - 2 * less, w - 2 * less, d / 2 - less, less - d / 2, min(w, d) * cut - less * 0.4, z)


def glow_slits(p, w, d, z0, z1, off, every, paint="molten"):
    """Slits on all four sides that show how hot it is inside."""
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far - off, 0)):
                n = max(1, int(width * 0.6 / every))
                for i in range(n):
                    x = (i - (n - 1) / 2) * every
                    block_box(p, x - every * 0.36, x + every * 0.36, -0.6, 0.5, z0 - 0.6, z0, "steel", 0.1)
                    block_box(p, x - every * 0.3, x + every * 0.3, -0.6, 0.1, z0, z1, paint, 0.05)
                    block_box(p, x - every * 0.36, x + every * 0.36, -0.6, 0.9, z1, z1 + 0.9, "soot_dark", 0.15)


def frame(p, w, d, h):
    """An open tower: posts at the corners, a core with pipes, and braces between."""
    c = min(8.0, min(w, d) * 0.24)
    rng = p.rng
    levels = max(1, round(h / 37))
    block_box(p, -w / 2 + c * 0.7, w / 2 - c * 0.7, -d / 2 + c * 0.7, d / 2 - c * 0.7, 0, h - 1, "recess", 0.1)
    for sx in (1, -1):
        for sy in (1, -1):
            for k in range(levels):
                z0, z1 = h * k / levels, h * (k + 1) / levels
                x, y = sx * (w / 2 - c / 2), sy * (d / 2 - c / 2)
                p.armor([rect_ring(c, c, y + c / 2, y - c / 2, c * 0.18, z, cx=x) for z in (z0, z1 - 0.3)], "soot" if k else "soot_dark", c * 2.2, 0.35, 0.3, calm=0.6, extra=0.15, caps=(None, None))
    for turn, far, width in sides(w, d):
        half = width / 2 - c
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, 0)):
                for k in range(levels):
                    z0, z1 = h * k / levels, h * (k + 1) / levels
                    block_box(p, -half - 1, half + 1, -c * 0.7, -0.2, z1 - 3.4, z1, "soot", 0.35)
                    kind = rng.choice(["brace", "plate", "pipes", "brace"])
                    if half < 8:
                        kind = "plate"
                    if k == 0 or kind == "plate":
                        p.cover(out(-half + 0.4, half - 0.4, z0 + 0.5, z1 - 3.8, -c * 0.5), rng.choice(["soot", "brick", "soot_dark"]), 13, 0.7, 0.4, calm=0.6, extra=0.25)
                    elif kind == "pipes":
                        n = max(2, int(half / 2.6))
                        for i in range(n):
                            x = -half + 2 * half * (i + 0.5) / n
                            p.cyl((x, -c * 0.45, z0), (x, -c * 0.45, z1 - 3), rng.choice([0.8, 1.1, 1.4]), rng.choice(["steel", "soot_dark", "trim"]), 9, ch=0)
                        block_box(p, -half, half, -c * 0.7, -c * 0.12, (z0 + z1) / 2 - 0.8, (z0 + z1) / 2 + 0.8, "soot_dark", 0.2)
                    else:
                        for s in (1, -1):
                            p.beam((-s * half, -c * 0.35, z0 + 1), (s * half, -c * 0.35, z1 - 4), 2.2, 2.0, "steel", 0.25)
                    if k % 2 == 1:
                        for x in (-half * 0.6, 0, half * 0.6):
                            block_box(p, x - 1.4, x + 1.4, -0.6, 0.0, z1 - 2.6, z1 - 1.0, "lamp", 0.1)
                if h > 200:
                    block_box(p, -5, 5, -c * 0.6, -0.15, h * 0.5 + 8, h * 0.5 + 9.4, "molten", 0.1)
                    p.mark((0, 9, h / levels * 1.5), (0, -1, 0), (0, 0, 1), 22, 16.5, "number")
    arena.roof(p, w, d, h, "hull_dark")


def gallery(p, w, d, h):
    """A walk round the tower, on brackets."""
    p.cover(up(-w / 2 + 1, w / 2 - 1, -d / 2 + 1, d / 2 - 1, h - 0.4), "soot_dark", 14, 0.4, 0.4, calm=0.6, extra=0.08)
    block_box(p, -w / 2 + 2, w / 2 - 2, -d / 2 + 2, d / 2 - 2, 3, h - 0.6, "soot_dark", 0.3)
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, 0)):
                block_box(p, -width / 2, width / 2, -2, 0, h - 2.6, h, "trim", 0.3)
                n = round(width / 12)
                for i in range(n):
                    x = -width / 2 + width * (i + 0.5) / n
                    block_box(p, x - 0.8, x + 0.8, -11, -0.6, 0, h - 2.6, "steel", 0.2)
                    block_box(p, x + 3.0, x + 6.0, -1.4, -0.2, h - 4.2, h - 3.0, "lamp", 0.1)


def crossbeam(p, w, d, h):
    """What the ladle hangs from: a box girder as high as two mechs."""
    arena.roof(p, w, d, h, "hull", mark=None)
    block_box(p, -w / 2 + 1, w / 2 - 1, -d / 2 + 5, d / 2 - 5, 2, h - 1, "recess", 0.3)
    for y in (-d / 2 + 2.6, d / 2 - 2.6):
        for z in (0, h - 6):
            block_box(p, -w / 2, w / 2, y - 2.6, y + 2.6, z, z + 4.6, "soot", 0.6)
        n = 12
        for i in range(n):
            x0, x1 = -w / 2 + w * i / n, -w / 2 + w * (i + 1) / n
            p.beam((x0 + 1.5, y, 4 if i % 2 else h - 5), (x1 - 1.5, y, h - 5 if i % 2 else 4), 3.0, 2.6, "steel", 0.3)
            block_box(p, x0 - 1.4, x0 + 1.4, y - 2.4, y + 2.4, 4, h - 6, "soot_dark", 0.3)
    for s in (1, -1):
        # The winches.
        for x in (40, 64):
            p.lathe((s * x, -d / 2 + 5.4, h * 0.5), (s * x, d / 2 - 5.4, h * 0.5), [(0, 9, "steel"), (3, 9, "steel"), (3.2, 6.5, "soot_dark"), (d - 14, 6.5, "soot_dark"), (d - 13.8, 9, "steel"), (d - 10.8, 9, "steel")], "steel", 24)
        with p.at(rot=(0, 0, 0 if s > 0 else 180)):
            for x in (-120, 0, 120):
                p.mark((x, d, 2.6), (0, -1, 0), (0, 0, 1), 36, 4.0, "stripes")
    for x in range(-150, 151, 25):
        block_box(p, x - 2, x + 2, -3, 3, 0.2, 2.4, "lamp", 0.2)


def ladle(p, w, d, h):
    """It holds a lake of metal and opens at the bottom. Round, a little inside its eight corners."""
    r = 62
    p.lathe((0, 0, 0), (0, 0, h), [
        (0, 13, "molten"), (0.4, 16, "steel"), (0, 24, "steel"), (5, 27, "soot_dark"), (6, 40, "soot_dark"), (14, 50, "soot"), (30, 55, "soot"), (30.5, 58, "steel"), (36, 58, "steel"), (36.5, 55.5, "soot"),
        (62, 57, "soot"), (62.5, 60, "steel"), (70, 60, "steel"), (70.5, 57.5, "soot"), (98, 58.5, "brick"), (98.5, r - 1, "steel"), (108, r - 1, "steel"), (109, 59, "soot_dark"), (116, r, "soot_dark"),
        (h - 0.6, r, "steel"), (h - 0.6, 55, "brick"), (h - 5, 53, "molten"), (h - 5.2, 0.1, "molten")], "soot", 48)
    for i in range(16):
        a = 2 * math.pi * (i + 0.5) / 16
        c, s = math.cos(a), math.sin(a)
        p.beam((c * 53, s * 53, 13), (c * 58, s * 58, 97), 4.4, 3.2, "soot_dark", 0.5, up=(c, s, 0))
        with p.at(rot=(0, 0, math.degrees(a) + 11)):
            for z0, z1 in ((38, 60), (72, 96)):
                q = [V(57.2, 5.4, z0), V(57.2, -5.4, z0), V(58.6, -5.4, z1), V(58.6, 5.4, z1)]
                p.plate(q[::-1], p.rng.choice(["soot", "soot", "brick"]), 0.7, 0.3, 0.2)
        # Heat shows through the seams at its foot.
        p.beam((c * 42, s * 42, 7.2), (c * 49, s * 49, 13.4), 1.2, 1.4, "molten", 0.1, up=(c, s, 0))
    for s in (1, -1):
        p.lathe((s * 52, 0, 104), (s * 66, 0, 104), [(0, 14, "steel"), (9, 14, "steel"), (9.4, 11, "soot_dark"), (13, 11, "steel"), (14, 9.5, "steel")], "steel", 28)


def arm(p, w, d, h):
    """It carries one side of the ladle: a pair of plates with a chain of links between."""
    for y in (-d / 2 + 2, d / 2 - 2):
        block_box(p, -w / 2 + 1, w / 2 - 1, y - 2, y + 2, 0, h, "soot", 0.5)
    for k in range(6):
        z = h * (k + 0.5) / 6
        p.cyl((0, -d / 2 + 0.4, z), (0, d / 2 - 0.4, z), 3.2, "steel", 16)
        block_box(p, -w / 2, w / 2, -d / 2 + 5, d / 2 - 5, z - 4.4, z - 2.4 + 3, "trim" if k % 2 else "soot_dark", 0.4)


def runner(p, w, d, h):
    """A trough that metal runs along under a grate that can be walked on."""
    turned = d > w
    w, d = max(w, d), min(w, d)
    with p.at(rot=(0, 0, 90 if turned else 0)):
        arena.girder(p, w, d, h)
        block_box(p, -w / 2 + 3, w / 2 - 3, -6, 6, h - 1.0, h - 0.05, "molten", 0.1)
        for i in range(round(w / 4)):
            x = -w / 2 + 4 + i * 4
            block_box(p, x - 0.7, x + 0.7, -7, 7, h - 0.8, h + 0.1, "steel", 0.1)
        for s in (1, -1):
            block_box(p, -w / 2 + 2, w / 2 - 2, s * 7.4 - 0.9, s * 7.4 + 0.9, h - 0.8, h + 0.3, "soot_dark", 0.2)


def furnace(p, w, d, h):
    """One step of a blast furnace: shell plates, cooling hoops, and at the foot its tap holes."""
    foot = h > 100
    size = 15 if w > 50 else 9
    p.armor([ring(w, d, 3.2, 0), ring(w, d, 3.2, h * 0.3), ring(w, d, 3.2 + w * 0.03, h * 0.72), ring(w, d, 3.2, h - 3)], "soot", size, 0.8, 0.45, calm=0.55, extra=0.22, caps=(None, None),
            mats={(1, 0): "brick", (1, 4): "brick", (2, 2): "soot_dark", (2, 6): "soot_dark", (0, 1): "soot_dark", (0, 5): "soot_dark"})
    hoops = max(2, round(h / 17))
    for i in range(hoops):
        z = h * (i + 0.6) / hoops
        p.loft([ring(w, d, 1.6, z), ring(w, d, 0.6, z + 0.6), ring(w, d, 0.6, z + 2.0), ring(w, d, 1.6, z + 2.6)], "steel" if i % 2 else "soot_dark")
    p.loft([ring(w, d, 0.8, h - 3.4), ring(w, d, 0.0, h - 2.6), ring(w, d, 0.0, h)], "trim")
    p.plate(ring(w, d, 1.6, h - 0.05), "soot_dark", 0.12, 0, 0.05)
    for i in range(8):
        # Pipes up the corners, that feed it air.
        a = math.pi / 4 * i + math.pi / 8
        x, y = math.cos(a) * w * 0.475, math.sin(a) * d * 0.475
        p.cyl((x, y, 0), (x, y, h - 3), 1.5 if foot else 0.9, "steel" if i % 2 else "trim", 10, ch=0)
    if foot:
        glow_slits(p, w, d, 9, 17, 2.8, 15)
        glow_slits(p, w, d, 30, 32.4, 2.6, 9, "ember")
        p.mark((0, d, h * 0.6), (0, -1, 0), (0, 0, 1), 22, 16.5, "number")
    else:
        glow_slits(p, w, d, h * 0.45, h * 0.45 + 3, 2.4, 8, "ember" if w > 50 else "molten")


def stove(p, w, d, h):
    """A round tower that heats the furnace's air."""
    r = w / 2
    p.lathe((0, 0, 0), (0, 0, h), [(0, r, "soot_dark"), (6, r, "soot_dark"), (6.4, r - 1.2, "soot"), (30, r - 1.2, "soot"), (30.3, r - 0.3, "steel"), (32, r - 0.3, "steel"), (32.3, r - 1.2, "brick"), (50, r - 1.2, "brick"),
            (50.3, r - 0.3, "steel"), (52, r - 0.3, "steel"), (52.3, r - 1.2, "soot"), (78, r - 1.2, "soot"), (78.3, r - 0.3, "steel"), (80, r - 0.3, "steel"), (80.3, r - 1.2, "soot"), (h - 8, r - 1.2, "trim"),
            (h - 3, r - 2.2, "trim"), (h - 2.6, r - 0.4, "soot_dark"), (h, r - 0.4, "soot_dark")], "soot", 32)
    for i in range(12):
        a = 2 * math.pi * i / 12
        c, s = math.cos(a), math.sin(a)
        p.beam((c * (r - 0.8), s * (r - 0.8), 6), (c * (r - 0.8), s * (r - 0.8), h - 9), 1.0 if i % 3 else 2.4, 0.8, "soot_dark" if i % 3 else "steel", 0.1, up=(c, s, 0))
    for i in range(6):
        a = 2 * math.pi * (i + 0.5) / 6
        c, s = math.cos(a), math.sin(a)
        p.beam((c * (r - 0.9), s * (r - 0.9), 11), (c * (r - 0.9), s * (r - 0.9), 15), 3.4, 0.8, "molten", 0.1, up=(c, s, 0))
    p.mark((0, d, 40), (0, -1, 0), (0, 0, 1), 11, 8.25, "number")


def chimney(p, w, d, h):
    r = w / 2
    bands = [(0, r, "soot_dark"), (12, r, "soot_dark"), (13, r - 1.5, "soot")]
    n = max(4, round(h / 24))
    for i in range(1, n):
        z = 13 + (h - 25) * i / n
        paint = "trim" if i % 3 == 2 else "soot" if i % 2 else "brick"
        wide = r - 1.5 - 2.0 * i / n
        bands += [(z - 0.2, wide + 0.1, paint), (z, wide + 0.9, "steel"), (z + 1.6, wide + 0.9, "steel"), (z + 1.8, wide, paint)]
    top = r - 3.2
    bands += [(h - 11, top, "soot"), (h - 10, r - 0.6, "soot_dark"), (h - 2, r, "soot_dark"), (h, r, "steel"), (h, r - 3, "steel"), (h - 0.8, r - 3.4, "molten"), (h - 0.9, 0.1, "molten")]
    p.lathe((0, 0, 0), (0, 0, h), bands, "soot", 24)
    for i in range(4):
        a = math.pi / 2 * i + 0.6
        c, s = math.cos(a), math.sin(a)
        p.cyl((c * (r - 1.2), s * (r - 1.2), 2), (c * (r - 2.8), s * (r - 2.8), h - 12), 0.7, "steel", 7, ch=0)
    for z in range(40, int(h) - 14, 40):
        for i in range(4):
            a = math.pi / 2 * i
            p.box((math.cos(a) * (r - 1), math.sin(a) * (r - 1), z), (1.4, 1.4, 1.4), "heat", 0.2)


def mill_wall(p, w, d, h):
    """A side of the rolling mill: machines within, plates without, and slots that glow."""
    block_box(p, -w / 2 + 2.2, w / 2 - 2.2, -d / 2 + 0.4, d / 2 - 0.4, 0, h, "recess", 0.1)
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, 0)):
                if width < 40:
                    p.cover(out(-width / 2 + 0.5, width / 2 - 0.5, 0.3, h - 0.3, -0.7), "trim", 14, 0.6, 0.4, calm=0.6, extra=0.2)
                    continue
                n = 11
                for i in range(n):
                    a, b = -width / 2 + width * i / n, -width / 2 + width * (i + 1) / n
                    block_box(p, a - (0 if i else -0.0), a + 2.4, -2.4, 0, 0, h, "soot", 0.4)
                    for k, (z0, z1) in enumerate(((0.3, 13), (17, 33), (36, h - 1))):
                        kind = p.rng.choice(["plate", "pipes", "vent", "plate"]) if k else "plate"
                        arena.bay(p, kind, a + 2.7, b - 0.3, z0, z1, p.rng.choice(["hull", "hull", "bone", "hull_dark"]))
                    block_box(p, a + 2.6, b - 0.2, -2.0, -0.9, 13.8, 16.2, "molten", 0.1)
                    block_box(p, a + 2.4, b, -2.4, -0.4, 33.4, 35.6, "soot_dark", 0.2)
                block_box(p, width / 2 - 2.4, width / 2, -2.4, 0, 0, h, "soot", 0.4)


def mill_roof(p, w, d, h):
    """Trusses under it, and a slot along its back that lets the heat out."""
    with p.at(rot=(0, 0, 90)):
        arena.girder(p, d, w, h)
        for s in (1, -1):
            block_box(p, -d / 2 + 8, d / 2 - 8, s * 16 - 3, s * 16 + 3, h - 1, h - 0.1, "ember", 0.1)
        for i in range(round(d / 7)):
            x = -d / 2 + 8 + i * 7
            if x < d / 2 - 8:
                block_box(p, x - 0.9, x + 0.9, -20, 20, h - 0.8, h + 0.1, "steel", 0.1)


def ingot(p, w, d, h):
    """Cast metal on a cradle, crusted over and still hot inside."""
    base = 2.2
    n = max(1, round(max(w, d) / 12))
    along = w >= d
    for i in range(n):
        size = max(w, d) / n
        mid = -max(w, d) / 2 + size * (i + 0.5)
        ww, dd = (size - 0.5, d) if along else (w, size - 0.5)
        with p.at((mid if along else 0, 0 if along else mid, 0)):
            block_box(p, -ww / 2 + 0.3, ww / 2 - 0.3, -dd / 2 + 0.3, dd / 2 - 0.3, 0, base, "soot_dark", 0.4)
            c = min(ww, dd) * 0.1
            body = [rect_ring(ww - 1.4, ww - 1.4, dd / 2 - 0.7, 0.7 - dd / 2, c, base), rect_ring(ww - 1.4, ww - 1.4, dd / 2 - 0.7, 0.7 - dd / 2, c, h - 1.4), rect_ring(ww - 3, ww - 3, dd / 2 - 1.5, 1.5 - dd / 2, c, h - 0.5)]
            p.loft(body, "ember" if i % 2 else "molten")
            p.armor(body, "soot_dark", 5.5, 0.55, 0.75, base="ember", calm=0.4, extra=0.0, caps=(None, "soot_dark"))


def fins(p, w, d, h):
    """It throws heat away: a wall of vanes that glows from its foot."""
    block_box(p, -w * 0.2, w * 0.2, -d / 2 + 1, d / 2 - 1, 0, h - 1, "soot_dark", 0.3)
    block_box(p, -w * 0.26, w * 0.26, -d / 2 + 2, d / 2 - 2, 2, h * 0.3, "ember", 0.2)
    for s in (1, -1):
        for z in (0, h - 2.4):
            block_box(p, s * (w / 2 - 1) - 1, s * (w / 2 - 1) + 1, -d / 2, d / 2, z, z + 2.4, "soot", 0.4)
        p.cyl((s * (w / 2 - 1.2), -d / 2 + 0.5, h * 0.5), (s * (w / 2 - 1.2), d / 2 - 0.5, h * 0.5), 1.1, "steel", 10, ch=0)
    n = round(d / 5)
    for i in range(n + 1):
        y = max(-d / 2 + 0.4, min(d / 2 - 0.4, -d / 2 + d * i / n))
        heavy = i % 6 == 0
        t = 0.9 if heavy else 0.28
        block_box(p, -w / 2 + (0 if heavy else 0.8), w / 2 - (0 if heavy else 0.8), y - t, y + t, 0.3, h, "soot" if heavy else "brick" if i % 6 == 3 else "soot_dark", 0.2 if heavy else 0.05)


def works(p, w, d, h):
    """Halls and houses: arena.py's buildings, burning inside."""
    arena.building(p, w, d, h)
    lit = SLOT["lit"]
    for i, m in enumerate(p.m):
        if m == lit and p.rng.random() < 0.45:
            p.m[i] = SLOT["ember"]
    if h > 55:
        glow_slits(p, w, d, 4.5, 8.5, 0.55, max(14, w / 7), "molten")


def block(w, d, h):
    p = Part(f"forge_{w}x{d}x{h}", (0, 0, 0), None, 0)
    p.uv_size = 32.0 if h > 14 else 16.0
    kinds = {
        (56, 64, 300): frame, (84, 92, 8): gallery, (356, 44, 30): crossbeam, LADLE: ladle, (10, 24, 70): arm,
        (240, 36, 10): runner, (36, 200, 10): runner, (20, 28, 42): frame, (28, 20, 42): frame,
        (90, 90, 116): furnace, (64, 64, 74): furnace, (36, 36, 46): furnace, (34, 34, 104): stove,
        (16, 220, 50): mill_wall, (104, 220, 12): mill_roof, (48, 12, 13): ingot, (12, 44, 13): ingot, (24, 24, 20): ingot, (14, 190, 44): fins,
    }
    make = chimney if w == 26 else kinds.get((w, d, h), works)
    make(p, w, d, h)
    smoke(p)
    p.finish()
    reach = [max(abs(v[k]) for v in p.v) for k in (0, 1)] + [max(v.z for v in p.v)]
    over = max(reach[0] - w / 2, reach[1] - d / 2, reach[2] - h)
    if over > 0.4 and (w, d, h) != LADLE:
        print(f"{p.name} stands {over:.2f} m out of its block")
    return p


def kerb():
    """Sixty metres of a channel's lip, along x: refractory blocks, with the hot side toward +y."""
    p = Part("kerb", (0, 0, 0), None, 0)
    p.uv_size = 16.0
    for i in range(10):
        a, b = -30 + i * 6 + 0.15, -24 + i * 6 - 0.15
        y = p.rng.uniform(-0.15, 0.15)
        block_box(p, a, b, -2.6 + y, 1.6 + y, -0.6, 1.0, "brick" if i % 3 else "soot_dark", 0.35)
        block_box(p, a + 0.3, b - 0.3, 1.5 + y, 2.3 + y, -0.6, 0.62, "ember", 0.12)
    block_box(p, -30, 30, -3.6, -2.5, -0.6, 0.35, "steel", 0.2)
    return p


def rampart():
    """The edge of play: a shield against the star's heat, 125 m long and facing -y."""
    p = Part("rampart", (0, 0, 0), None, 0)
    p.uv_size = 32.0
    w = 125
    p.armor([rect_ring(w, w, 12, -9, 1, 0), rect_ring(w, w, 12, -9, 1, 14), rect_ring(w, w, 12, -3, 1, 30), rect_ring(w, w, 12, 1, 1, 34)], "soot", 21, 0.9, 0.5, calm=0.6, extra=0.2, caps=(None, "trim"), mats={(0, 4): "soot_dark"})
    for i in range(6):
        x = -w / 2 + w * (i + 0.5) / 6
        p.beam((x, -8.6, 0), (x, -0.6, 33), 4.2, 5.5, "soot_dark", 0.7, up=(0, -1, 0))
        block_box(p, x + 5, x + 15.5, -9.8, -8.8, 5, 7.4, "molten", 0.1)
        block_box(p, x - 1.2, x + 1.2, 0, 3, 34, 36.6, "lamp", 0.2)
    return p


def mirror():
    """One of a field of mirrors that feed the furnaces: 130 m of facets on a mast."""
    import ideas
    p = ideas.mirror()
    known = {SLOT["chrome"]: SLOT["steel"], SLOT["hull_dark"]: SLOT["soot_dark"]}
    p.m = [known.get(m, m) for m in p.m]
    return p


def build_parts():
    return [block(*b) for b in blocks()] + [kerb(), rampart(), mirror()]


if __name__ == "__main__":
    for part in build_parts():
        print(part.name, part.tris())
