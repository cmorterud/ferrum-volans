"""The Gravamen: a fortress three kilometres long that is being driven down on a planet, in the sections
that it breaks up into, and its drives, its heart and its guns.

The simulation collides with blocks, and each section is a few of them. They are read from its source,
and every section is one model that fills its blocks, with its own middle at the origin. The ship flies
toward +y here, which is -z in the game, and the outside of a hull is toward +x.

It is made to look heavy: dark plates in long rows, set back in steps, with machinery and light in what
is left between them. Where two sections meet their ends are hot, which is only seen once they part.
"""

import math
import re
from pathlib import Path

import cape
from arena import block_box, face_out, out, sides, up
from kit import SLOT, Part, V, normal_of, rect_ring

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/gravamen.rs"
CALM = {"calm": 0.7, "extra": 0.1}
# What the pieces that come from other places are painted with here.
PAINTS = {"hull": "grave", "bone": "grave_pale", "hull_dark": "grave_dark", "trim": "grave_trim", "beacon_hot": "grave_hot",
          "keep": "grave", "keep_pale": "grave_pale", "keep_dark": "grave_dark", "keep_trim": "grave_trim",
          "heat": "grave_hot", "liner_dark": "grave_dark", "frame": "grave_dark", "dark": "grave_dark"}


def sections():
    """The blocks of each section by its name: middle x and y, wide, deep, bottom and top."""
    found = {}
    for name, body in re.findall(r"/// (\w+)\nconst [A-Z_]+: &\[Solid\] = *&\[(.*?)\];", SOURCE.read_text(), re.S):
        numbers = re.findall(r"block\(([^)]*)\)", body)
        found[name] = [(x, -z, w, d, low, high) for x, z, w, d, low, high in (map(int, n.split(",")) for n in numbers)]
    return found


def finish(p):
    p.m = [SLOT[PAINTS.get(name, name)] for name in (NAMES[m] for m in p.m)]
    p.finish()
    return p


NAMES = {index: name for name, index in SLOT.items()}


def strakes(p, quad, tall, long, paint, h=0.5, gap=0.3, other=None, odds=0.12):
    """Covers a face with great panels side by side, each as high as the face and made of a few plates whose
    seams line up. Plates laid in rows with their seams set off, or each in a shade of its own, look like
    masonry from afar."""
    rng = p.rng
    a, b, c, d = quad
    length, height = (b - a).length, (d - a).length
    if min(length, height) < 1.5:
        return
    n = normal_of(quad)
    at = lambda x, y: a.lerp(b, x).lerp(d.lerp(c, x), y)
    u = 0.0
    while u < length - 0.01:
        u1 = u + long * rng.uniform(1.5, 3.4)
        if length - u1 < long * 0.9:
            u1 = length
        shade = rng.uniform(0.38, 0.62)
        rows = max(1, round(height / tall / rng.choice([1.0, 1.6, 2.4])))
        cuts = [0.0] + sorted((row + rng.uniform(-0.28, 0.28)) / rows for row in range(1, rows)) + [1.0]
        across = max(1, round((u1 - u) / long / rng.choice([1.0, 1.0, 2.0])))
        odd = other if other and rng.random() < odds * 1.6 else None
        first = rng.randrange(rows)
        for row, (v0, v1) in enumerate(zip(cuts, cuts[1:])):
            # Now and then one runs through as a single plate.
            count = 1 if rng.random() < 0.3 else across
            for i in range(count):
                s, t = (u + (u1 - u) * i / count) / length, (u + (u1 - u) * (i + 1) / count) / length
                q = [at(s, v0), at(t, v0), at(t, v1), at(s, v1)]
                edge = min((q[1] - q[0]).length, (q[2] - q[1]).length)
                p.plate(q, odd if odd and row == first else paint, h, min(gap, edge * 0.12), min(0.25, edge * 0.06), shade + rng.uniform(-0.05, 0.05), n=n)
        u = u1


# Surfaces --------------------------------------------------------------------------------------
# Each covers a stretch of a face that looks toward +y, from x0 to x1 and z0 to z1.

def plates(p, x0, x1, z0, z1, paint="grave", tall=11.0, long=36.0, odds=0.1):
    if x1 - x0 > 1 and z1 - z0 > 1:
        strakes(p, out(x0, x1, z0, z1, -0.5), min(tall, z1 - z0), long, paint, 0.6, 0.32, "grave_dark" if paint != "grave_dark" else "grave", odds)


def dark(p, x0, x1, z0, z1):
    plates(p, x0, x1, z0, z1, "grave_dark", 8.0, 22.0, 0.05)


def pale(p, x0, x1, z0, z1):
    plates(p, x0, x1, z0, z1, "grave_pale", 14.0, 48.0, 0.06)


def trim(p, x0, x1, z0, z1):
    plates(p, x0, x1, z0, z1, "grave_trim", z1 - z0, 60.0, 0.04)


def windows(p, x0, x1, z0, z1, every=7.0, lit=0.62):
    """Decks behind glass: small, so that they tell how large all the rest is."""
    rows = max(1, round((z1 - z0) / 5.5))
    p.add(out(x0, x1, z0, z1, -0.6), [(0, 1, 2, 3)], "grave_dark", solid=False)
    face_out(p)
    for r in range(rows):
        a, b = z0 + (z1 - z0) * r / rows, z0 + (z1 - z0) * (r + 1) / rows
        block_box(p, x0, x1, -0.6, 0.3, a - 0.45, a + 0.45, "grave", 0.1)
        n = max(1, round((x1 - x0) / every))
        dark_run = 0
        for i in range(n):
            if dark_run == 0 and p.rng.random() < 0.1:
                dark_run = p.rng.randrange(3, 9)
            if dark_run or p.rng.random() > lit:
                dark_run = max(0, dark_run - 1)
                continue
            c, d = x0 + (x1 - x0) * i / n, x0 + (x1 - x0) * (i + 1) / n
            p.add(out(c + 1.1, d - 1.1, a + 1.7, b - 1.3, -0.5), [(0, 1, 2, 3)], "grave_lit", solid=False)
            face_out(p)


def works(p, x0, x1, z0, z1, hot=0.12):
    """Machinery: ribs, pipes behind them, and some of it hot."""
    tall = z1 - z0
    p.add(out(x0, x1, z0, z1, -2.6), [(0, 1, 2, 3)], "recess", solid=False)
    face_out(p)
    for f in (0.24, 0.5, 0.78):
        p.cyl((x0, -1.6, z0 + tall * f), (x1, -1.6, z0 + tall * f), min(1.3, tall * 0.1) * p.rng.uniform(0.7, 1.1), "steel", 8, ch=0)
    n = max(2, round((x1 - x0) / 15))
    for i in range(n + 1):
        x = x0 + (x1 - x0) * i / n
        block_box(p, x - 1.1, x + 1.1, -2.6, 0.6, z0, z1, "grave_dark", 0.3)
        if i == n:
            continue
        r = p.rng.random()
        a, b = x + 2.6, x + (x1 - x0) / n - 2.6
        if r < hot:
            block_box(p, a, b, -2.6, -1.0, z0 + tall * 0.2, z1 - tall * 0.2, "grave_hot", 0.1)
        elif r < 0.45:
            block_box(p, a, b, -2.6, -0.4, z0 + tall * p.rng.uniform(0.08, 0.3), z1 - tall * p.rng.uniform(0.08, 0.3), "grave_dark", 0.3)
        elif r < 0.6:
            p.cyl(((a + b) / 2, -2.0, z0 + 1), ((a + b) / 2, -2.0, z1 - 1), min(3.2, (b - a) * 0.35), "steel", 10)


def torn(p, x0, x1, z0, z1):
    """The end of a section, where the next one is torn off it: decks and frames with fire behind them."""
    p.add(out(x0, x1, z0, z1, -2.4), [(0, 1, 2, 3)], "grave_hot", solid=False)
    face_out(p)
    levels = max(2, round((z1 - z0) / 13))
    for i in range(levels + 1):
        z = z0 + (z1 - z0) * i / levels
        block_box(p, x0, x1, -2.4, 0.4, z - 1.3, z + 1.3, "grave_dark", 0.1)
    n = max(2, round((x1 - x0) / 17))
    for i in range(n + 1):
        x = x0 + (x1 - x0) * i / n
        block_box(p, x - 1.2, x + 1.2, -2.4, 0.3, z0, z1, "grave_dark", 0.1)
    for i in range(n):
        for j in range(levels):
            if p.rng.random() < 0.62:
                a, b = x0 + (x1 - x0) * i / n, x0 + (x1 - x0) * (i + 1) / n
                c, d = z0 + (z1 - z0) * j / levels, z0 + (z1 - z0) * (j + 1) / levels
                block_box(p, a + 1, b - 1, -2.2, p.rng.uniform(-1.6, -0.2), c + 1, d - 1, p.rng.choice(["recess", "grave_dark", "steel"]), 0.1)


def pillars(p, x0, x1, z0, z1, every=31.0, deep=2.4, glow=True):
    """Uprights with a line of light in each, which make the speed plain to who flies by."""
    n = max(1, round((x1 - x0) / every))
    for i in range(n):
        x = x0 + (x1 - x0) * (i + 0.5) / n
        p.loft([[V(x + 3.4, 0, z), V(x - 3.4, 0, z), V(x - 2.0, deep * k, z), V(x + 2.0, deep * k, z)] for z, k in ((z0, 0.3), (z0 + 8, 1), (z1 - 8, 1), (z1, 0.3))], "grave")
        if glow:
            block_box(p, x - 0.5, x + 0.5, deep - 0.2, deep + 0.15, z0 + 10, z1 - 10, "lamp", 0.05)


def ends(p, half, z0, z1, levels):
    """A face made of levels: (how much of its height, what it is covered with)."""
    total = sum(share for share, _ in levels)
    z = z0
    for share, kind in levels:
        top = z + (z1 - z0) * share / total
        kind(p, -half, half, z, top)
        z = top


def body(p, block, faces, roof="deck", belly=False, cut=8.0):
    """A block. `faces` has what is on each of its sides, by "out", "in", "bow" and "stern": a list of
    levels from the bottom, or nothing for one that is never seen."""
    x, y, w, d, low, high = block
    with p.at((x, y, 0)):
        block_box(p, -w / 2 + 2.8, w / 2 - 2.8, -d / 2 + 2.8, d / 2 - 2.8, low + 1, high - 1, "recess", 0.1)
        # The long edges are cut off, and carry a rail.
        for sx in (1, -1):
            for z, up_ in ((low, 1), (high, -1)):
                ring = lambda yy: [V(sx * (w / 2 - 0.3), yy, z + up_ * cut), V(sx * (w / 2 - cut), yy, z + up_ * 0.3), V(sx * (w / 2 - cut - 3), yy, z + up_ * 3.5), V(sx * (w / 2 - 3.5), yy, z + up_ * (cut + 3))]
                p.loft([ring(-d / 2), ring(d / 2)], "grave_dark")
        for (turn, far, width), name in zip(sides(w, d), ("bow", "stern", "out", "in")):
            levels = faces.get(name)
            if not levels:
                continue
            with p.at(rot=(0, 0, -turn)), p.at((0, far - 0.2, 0)):
                e = cut + 0.4 if name in ("bow", "stern") else 0.6
                ends(p, width / 2 - e, low + cut, high - cut, levels)
        if roof:
            top(p, w, d, high, roof, cut)
        if belly:
            strakes(p, [V(q.x, q.y, low + 0.5) for q in reversed(up(-w / 2 + cut, w / 2 - cut, -d / 2 + 0.6, d / 2 - 0.6, 0))], 16, 44, "grave_dark", 0.5, 0.35, "grave", 0.12)


def top(p, w, d, h, kind, cut):
    """What is on a block: a deck to stand on, with a line of light along it and hatches."""
    e = cut + 0.4
    wide = w / 2 - e
    if wide < 3:
        return
    strakes(p, [V(wide, -d / 2 + 0.6, h - 0.5), V(wide, d / 2 - 0.6, h - 0.5), V(-wide, d / 2 - 0.6, h - 0.5), V(-wide, -d / 2 + 0.6, h - 0.5)],
            min(15, max(6, w / 9)), 38, "grave", 0.45, 0.35, "grave_dark", 0.22)
    if kind != "deck" or d < 60:
        return
    for s in (1, -1):
        n = int(d / 44)
        for i in range(n):
            y = -d / 2 + d * (i + 0.5) / n
            block_box(p, s * (wide - 2) - 0.4, s * (wide - 2) + 0.4, y - 12, y + 12, h - 0.3, h + 0.15, "lamp", 0.05)
    rng = p.rng
    for _ in range(int(w * d / 9_000)):
        x, y = rng.uniform(-wide + 9, wide - 9), rng.uniform(-d / 2 + 14, d / 2 - 14)
        a, b, tall = rng.uniform(4, 11), rng.uniform(6, 18), rng.uniform(0.8, 2.6)
        block_box(p, x - a / 2, x + a / 2, y - b / 2, y + b / 2, h - 0.2, h + tall, rng.choice(["grave_dark", "grave", "steel"]), 0.4)


OUTSIDE = [(18, dark), (52, plates), (14, works), (64, pale), (12, windows), (46, plates), (16, works), (54, pale), (8, trim), (16, dark)]
SHOULDER = [(6, works), (10, windows), (34, plates), (7, trim), (12, dark)]


def inner(p, x0, x1, z0, z1):
    """The side of a hull that the nave is on. Whoever flies through sees it from sixty metres."""
    tall = z1 - z0
    dark(p, x0, x1, z0, z0 + tall * 0.18)
    windows(p, x0, x1, z0 + tall * 0.18, z0 + tall * 0.3, 6.0)
    plates(p, x0, x1, z0 + tall * 0.3, z0 + tall * 0.52, "grave", 9, 26)
    works(p, x0, x1, z0 + tall * 0.52, z0 + tall * 0.62, 0.3)
    plates(p, x0, x1, z0 + tall * 0.62, z0 + tall * 0.86, "grave_pale", 10, 30)
    windows(p, x0, x1, z0 + tall * 0.86, z1, 6.0)
    pillars(p, x0, x1, z0, z1)


def house(p, block, lit=0.7):
    """Something built on a hull: quarters, stores, a tower."""
    x, y, w, d, low, high = block
    tall = high - low
    levels = [(5, dark), (9, windows), (5, trim), (tall * 0.3, plates), (7, windows), (tall * 0.25, pale)] if tall > 40 else [(4, dark), (10, windows), (12, plates)]
    body(p, block, {name: levels for name in ("bow", "stern", "out", "in")}, "deck", cut=7.0)
    rng = p.rng
    for _ in range(3):
        px, py = x + rng.uniform(-w / 3, w / 3), y + rng.uniform(-d / 3, d / 3)
        mast = rng.uniform(10, 26)
        p.cyl((px, py, high - 1), (px, py, high + mast), 0.7, "steel", 8, r2=0.3)
        block_box(p, px - 0.6, px + 0.6, py - 0.6, py + 0.6, high + mast, high + mast + 1.2, "lamp", 0.1)


# Sections --------------------------------------------------------------------------------------
JOINT = [(1, torn)]


def rampart(p, blocks):
    main, shoulder, *houses = blocks
    body(p, main, {"out": OUTSIDE, "in": [(1, inner)], "bow": JOINT, "stern": JOINT}, belly=True, cut=18.0)
    body(p, shoulder, {"out": SHOULDER, "in": SHOULDER, "bow": JOINT, "stern": JOINT})
    # Buttresses down its side, as deep as a house.
    x, y, w, d, low, high = main
    with p.at((x + w / 2, y, 0), rot=(0, 0, -90)):
        for i in range(5):
            at = -d / 2 + d * (i + 0.5) / 5
            ring = lambda z, deep, wide: [V(at + wide, -2, z), V(at - wide, -2, z), V(at - wide * 0.7, deep, z), V(at + wide * 0.7, deep, z)]
            p.armor([ring(-168, 0.2, 13), ring(-110, 3.4, 13), ring(30, 3.4, 11), ring(74, 0.2, 9)], "grave", 22, 0.5, 0.35, **CALM, caps=(None, None), mats={0: "grave_dark", 2: "grave_pale"})
            for z in (-90, -50, -10):
                block_box(p, at - 5, at + 5, 3.0, 3.9, z, z + 5, "grave_lit" if z != -50 else "lamp", 0.05)
    for block in houses:
        house(p, block)


def gallery(p, blocks):
    core, low, high, shoulder, tower = blocks
    x, y, w, d, z0, z1 = core
    wall = [(1, dark)]
    body(p, core, {"in": [(1, inner)], "bow": JOINT, "stern": JOINT, "out": [(150, dark), (8, works), (16, windows), (30, works), (24, windows), (12, dark), (80, dark)]}, roof=None, belly=True)
    body(p, low, {"out": [(20, dark), (50, pale), (12, windows), (50, plates), (8, trim)], "in": wall, "bow": JOINT, "stern": JOINT}, belly=True)
    body(p, high, {"out": [(10, dark), (24, pale), (8, trim), (30, plates)], "bow": JOINT, "stern": JOINT}, belly=True)
    # What stands in the trench: great tanks, and what holds the roof up.
    wide = low[2]
    for i in range(12):
        at = -d / 2 + d * (i + 0.5) / 12
        with p.at((low[0], at, 0)):
            if i % 3 == 1:
                p.lathe((0, -22, -5), (0, 22, -5), [(0, 6, "grave_dark"), (3, 19, "grave"), (9, 25, "grave_pale"), (20, 25, "grave_trim"), (24, 25, "grave_pale"), (35, 25, "grave"), (41, 19, "grave_dark"), (44, 6, "grave_dark")], "grave", 20)
            else:
                for px in (-22, 24):
                    p.beam((px, 0, -50), (px, 0, 40), 6, 9, "grave", 1.0)
                block_box(p, 27.2, 28.2, -0.8, 0.8, -40, 30, "lamp", 0.05)
    body(p, shoulder, {"out": SHOULDER, "in": SHOULDER, "bow": JOINT, "stern": JOINT})
    house(p, tower)


def stern(p, blocks):
    main, shoulder, tower, ledge, step = blocks
    back = [(30, dark), (30, plates), (16, windows), (40, pale), (12, works), (60, plates), (16, windows), (40, pale), (8, trim), (20, dark)]
    body(p, main, {"out": OUTSIDE, "in": [(1, inner)], "bow": JOINT, "stern": back}, belly=True, cut=18.0)
    body(p, shoulder, {"out": SHOULDER, "in": SHOULDER, "bow": JOINT, "stern": SHOULDER})
    house(p, tower)
    for block in (ledge, step):
        body(p, block, {name: [(10, dark), (30, plates), (6, trim), (20, pale), (8, windows)] for name in ("out", "in", "stern")}, belly=True)
    # The great bells that brought it here are cold.
    x, y, w, d, low, high = main
    for px, pz, r in ((68, -40, 40), (-62, -34, 34)):
        p.nozzle((x + px, y - d / 2 + 6, pz), (0, -1, 0), r, 52, 14, glow=False)


def prow(p, blocks):
    main, shoulder, tower, chin = blocks
    front = [(24, dark), (40, plates), (14, windows), (60, pale), (10, trim), (40, plates), (14, windows), (50, pale), (16, dark)]
    body(p, main, {"out": OUTSIDE, "in": [(1, inner)], "bow": front, "stern": JOINT}, belly=True, cut=18.0)
    body(p, shoulder, {"out": SHOULDER, "in": SHOULDER, "bow": SHOULDER, "stern": JOINT})
    house(p, tower)
    body(p, chin, {name: [(16, dark), (50, pale), (12, windows), (60, plates), (8, trim), (30, pale)] for name in ("out", "in", "bow")}, belly=True)


def nave(p, blocks):
    floor, keel, *over = blocks
    x, y, w, d, low, high = floor
    block_box(p, -w / 2, w / 2, -d / 2 + 0.4, d / 2 - 0.4, low, high - 0.6, "recess", 0.1)
    strakes(p, [V(w / 2, -d / 2 + 0.6, high - 0.5), V(w / 2, d / 2 - 0.6, high - 0.5), V(-w / 2, d / 2 - 0.6, high - 0.5), V(-w / 2, -d / 2 + 0.6, high - 0.5)], 15, 32, "grave_dark", 0.45, 0.35, "grave", 0.3)
    strakes(p, [V(q.x, q.y, low + 0.5) for q in reversed(up(-w / 2, w / 2, -d / 2 + 0.6, d / 2 - 0.6, 0))], 16, 44, "grave_dark", 0.5, 0.35, "grave", 0.12)
    # Lights let into the floor, that run away under whoever flies over them.
    for i in range(20):
        at = -d / 2 + d * (i + 0.5) / 20
        for s in (1, -1):
            block_box(p, s * 26 - 0.7, s * 26 + 0.7, at - 8, at + 8, high - 0.3, high + 0.12, "lamp", 0.05)
    body(p, keel, {"out": [(10, dark), (24, pale), (6, trim)], "in": [(10, dark), (24, pale), (6, trim)], "bow": JOINT, "stern": JOINT}, roof=None, belly=True)
    for block in over:
        x, y, w, d, low, high = block
        with p.at((0, y, 0)):
            p.armor([[V(px, a, z) for a, z in ((d / 2 - 0.4, low + 7), (d / 2 - 5, low + 0.4), (5 - d / 2, low + 0.4), (0.4 - d / 2, low + 7), (0.4 - d / 2, high - 5), (4 - d / 2, high - 0.4), (d / 2 - 4, high - 0.4), (d / 2 - 0.4, high - 5))] for px in (-w / 2, w / 2)], "grave", 24, 0.5, 0.3, **CALM, caps=(None, None), mats={1: "grave_dark", 5: "grave_pale"})
            for s in (1, -1):
                # A knee down each wall.
                p.loft([[V(s * 90, 8, z), V(s * 90, -8, z), V(s * (90 - k), -5, z), V(s * (90 - k), 5, z)] for z, k in ((low + 2, 34), (low - 16, 14), (low - 60, 5), (low - 90, 1))], "grave")
            for px in range(-70, 80, 20):
                block_box(p, px - 5, px + 5, -1.2, 1.2, low + 0.1, low + 0.9, "lamp", 0.05)


def lock(p, blocks):
    """A wall across the nave with one great doorway, lit round its edge."""
    for x, y, w, d, low, high in blocks:
        if min(w, high - low) < 3:
            continue
        with p.at((x, y, 0)):
            block_box(p, -w / 2, w / 2, 1 - d / 2, d / 2 - 1, low, high, "recess", 0.1)
            for turn in (0, 180):
                with p.at(rot=(0, 0, turn)), p.at((0, d / 2 - 0.2, 0)):
                    if min(w, high - low) < 20:
                        plates(p, -w / 2, w / 2, low, high, "grave_dark", 8, 16)
                    else:
                        ends(p, w / 2, low, high, [(5, plates), (1, windows), (4, pale), (1, trim), (3, plates)] if high - low > 80 else [(1, plates)])
    # Its doorway is what the blocks leave open.
    left, right, below, above = blocks
    x0, x1, z0, z1 = below[0] - below[2] / 2, below[0] + below[2] / 2, below[5], above[4]
    for s in (1, -1):
        y = s * 11
        for a, b, c, d in ((x0, x1, z0 - 3.4, z0), (x0, x1, z1, z1 + 3.4), (x0 - 3.4, x0, z0 - 3.4, z1 + 3.4), (x1, x1 + 3.4, z0 - 3.4, z1 + 3.4)):
            block_box(p, a, b, y - 1.4, y + 1.4, c, d, "grave_trim", 0.4)
            wide = b - a > d - c
            e, f = (0, 1.2) if wide else (1.2, 0)
            block_box(p, a + e, b - e, y + s * 1.2 - 0.3, y + s * 1.2 + 0.3, c + f, d - f, "warning", 0.1)


def yoke_part(p, block, roof="deck", front=True):
    """A block of the yoke: long pale plates over dark edges, thinner toward the bow."""
    x, y, w, d, low, high = block
    tall = high - low
    levels = [(tall * 0.16, dark), (tall * 0.34, pale), (tall * 0.1, trim), (tall * 0.28, plates), (tall * 0.12, dark)]
    body(p, block, {name: levels for name in ("bow", "stern", "out", "in")}, roof, belly=True, cut=min(8.0, tall * 0.16))


def neck(p, blocks):
    for block in blocks:
        yoke_part(p, block)
    x, y, w, d, low, high = blocks[0]
    for s in (1, -1):
        for z in (-30, 0, 30):
            p.cyl((s * (w / 2 + 0.6), y - d / 2 + 4, z), (s * (w / 2 + 0.6), y + d / 2 - 4, z), 2.6, "steel", 10)


def wing_in(p, blocks):
    for block in blocks:
        yoke_part(p, block)
    for px in range(-160, 170, 40):
        block_box(p, px - 6, px + 6, 84.6, 85.6, -12, -4, "grave_lit", 0.05)


def wing_out(p, blocks):
    wing, blade = blocks
    yoke_part(p, wing)
    x, y, w, d, low, high = blade
    ring = lambda z, a, b: [V(x + 6, b, z), V(x - 6, b, z), V(x - 6, a, z), V(x + 6, a, z)]
    p.armor([ring(low, -70, 60), ring(-40, -d / 2, d / 2), ring(60, -d / 2, d / 2 - 20), ring(high, -d / 2, -30)], "grave_pale", 26, 0.5, 0.35, **CALM, caps=("grave_dark", "grave_trim"), mats={0: "grave_trim", 2: "grave_dark"})
    block_box(p, x + 5.6, x + 6.8, -100, -40, 40, 44, "warning", 0.1)


def arch(p, blocks):
    left, right, beam, bridge = blocks
    yoke_part(p, left, None)
    yoke_part(p, right, None)
    # It is bent like what lies on an ox's neck.
    x, y, w, d, low, high = beam
    rings = []
    for i in range(13):
        t = i / 6 - 1
        px, drop, thin = t * w / 2, 26 * t * t, 1 - 0.18 * t * t
        a, b = low + 20 - drop * 0.7, high - drop
        rings.append([V(px, v, z) for v, z in ((d / 2 * thin, a + 22), (d / 2 * thin - 16, a), (16 - d / 2 * thin, a), (-d / 2 * thin, a + 22), (-d / 2 * thin, b - 14), (14 - d / 2 * thin, b), (d / 2 * thin - 14, b), (d / 2 * thin, b - 14))])
    p.armor(rings, "grave", 30, 0.7, 0.4, **CALM, mats={0: "grave_pale", 1: "grave_dark", 2: "grave_dark", 3: "grave_dark", 4: "grave_pale", 5: "grave_trim", 7: "grave_trim"})
    for i in range(24):
        px = -230 + i * 20
        for s in (1, -1):
            block_box(p, px - 5, px + 5, s * (d / 2 - 1.5) - 1.6, s * (d / 2 - 1.5) + 1.6, 232, 236, "grave_lit", 0.05)
    house(p, bridge)


def cradle(p, blocks):
    for block in blocks:
        x, y, w, d, low, high = block
        yoke_part(p, block, None)
    for s in (1, -1):
        for z in (-270, -230, -190):
            p.piston((s * 82, 0, z), (s * 58, 0, z - 6), 6)


def engine(p, blocks):
    bell, fore, bridge = blocks
    mid = (bell[4] + bell[5]) / 2
    # Its fire leaves toward the stern, along the hulls.
    p.lathe((0, -55, mid), (0, -100, mid), [(0, 40, "grave_dark"), (0, 66, "grave_dark"), (6, 74, "grave"), (30, 78, "grave_pale"), (34, 80, "grave_trim"), (40, 80, "grave_trim"), (45, 72, "grave_dark"), (45, 60, "grave_dark")], "grave", 36, closed=True)
    p.nozzle((0, -72, mid), (0, -1, 0), 74, 104, 18)
    for i in range(6):
        with p.at((0, 0, mid), rot=(0, i * 60 + 30, 0)):
            p.beam((0, -100, 70), (0, -58, 77), 16, 7, "grave_pale", 1.2)
    # In front of the bottle: a blunt head with a mouth.
    y0, y1 = 56, 196
    p.lathe((0, y0, mid), (0, y1, mid), [(0, 34, "grave_dark"), (0, 60, "grave_dark"), (8, 68, "grave"), (54, 69, "grave_pale"), (58, 71, "grave_trim"), (68, 71, "grave_trim"), (72, 68, "grave"), (112, 60, "grave_pale"), (130, 50, "grave_dark"), (140, 42, "grave_dark"), (138, 36, "recess"), (112, 24, "recess"), (100, 0.1, "grave_hot")], "grave", 32)
    for i in range(10):
        with p.at((0, 0, mid), rot=(0, i * 36, 0)):
            p.beam((0, 64, 69), (0, 164, 59), 5, 5, "grave_dark", 0.8)
            p.beam((0, 180, 40), (0, 172, 10), 4, 3, "steel", 0.4)
    x, y, w, d, low, high = bridge
    for px in (-26, 0, 26):
        p.beam((px, -60, high - 12), (px, 60, high - 12), 13, 15, "grave", 1.4)
    for px in (-60, 60):
        p.beam((px, -62, mid + 22), (px, 62, mid + 22), 9, 9, "grave_dark", 1.2)
        p.cyl((px * 1.05, -62, mid - 26), (px * 1.05, 62, mid - 26), 4.5, "steel", 12)
    # The feet it stands on.
    for y in (-110, 126):
        block_box(p, -40, 40, y - 24, y + 24, 41, 64, "grave_dark", 1.5)


def picket(p, blocks):
    plate, stem = blocks
    x, y, w, d, low, high = plate
    ring = lambda z, i: rect_ring(w - 2 * i, w - 2 * i, d / 2 - i, i - d / 2, 9, z)
    p.armor([ring(low, 6), ring(low + 4, 0.3), ring(high - 0.6, 0.3)], "grave", 14, 0.4, 0.25, **CALM, mats={0: "grave_trim", 4: "grave_trim"}, caps=("grave_dark", "grave_dark"))
    p.lathe((0, 0, -10), (0, 0, -60), [(0, 8, "grave_dark"), (8, 8, "grave"), (14, 6, "steel"), (36, 6, "steel"), (40, 8, "grave_trim"), (46, 7, "grave_dark"), (50, 3, "warning")], "grave", 16)
    for i in range(3):
        with p.at((0, 0, -34), rot=(0, 0, i * 120)):
            p.beam((5, 0, 0), (30, 0, -6), 1.2, 7, "grave_pale", 0.2)
    for sx in (1, -1):
        for sy in (1, -1):
            block_box(p, sx * 18 - 0.9, sx * 18 + 0.9, sy * 18 - 0.9, sy * 18 + 0.9, -0.6, 1.4, "warning", 0.1)


# What is destroyed -----------------------------------------------------------------------------

def drive():
    """The bottle in a drive's middle: rings round something too bright to look at. Its axis is the engine's."""
    p = Part("drive", (0, 0, 0), None, 7)
    p.uv_size = 32.0
    z = 84
    p.lathe((0, -54, z), (0, 56, z), [(0, 22, "grave_hot"), (20, 34, "grave_hot"), (55, 40, "grave_hot"), (90, 34, "grave_hot"), (110, 22, "grave_hot")], "grave_hot", 28)
    for y, r in ((-38, 50), (-13, 54), (13, 54), (38, 50)):
        p.lathe((0, y - 5, z), (0, y + 5, z), [(0, r - 11, "steel"), (0, r, "grave"), (3, r + 2.5, "grave_trim"), (7, r + 2.5, "grave_trim"), (10, r, "grave"), (10, r - 11, "steel")], "grave", 32, closed=True)
        block_box(p, -16, 16, y - 4, y + 4, 0, z - r + 4, "grave_dark", 0.8)
    for i in range(6):
        with p.at((0, 0, z), rot=(0, i * 60, 0)):
            p.beam((0, -50, 47), (0, 50, 47), 5, 4, "grave_dark", 0.6)
    return finish(p)


def heart(riders):
    """The reactor: a core that burns behind six torn shells, with the guns' stands on it, and what is left of
    the ship it was cut out of."""
    p = Part("heart", (0, 0, 0), None, 9)
    p.uv_size = 32.0
    rng = p.rng
    z = 76
    p.lathe((0, 0, 14), (0, 0, 138), [(0, 12, "grave_hot"), (18, 38, "grave_hot"), (40, 50, "grave_hot"), (62, 53, "grave_hot"), (84, 50, "grave_hot"), (106, 38, "grave_hot"), (124, 12, "grave_hot")], "grave_hot", 28)
    # The shells, a little apart.
    count, outline = 6, [(8, 26), (22, 52), (46, 66), (76, 71), (106, 66), (130, 50), (144, 26)]
    for i in range(count):
        a0, a1 = (i + 0.09) / count * math.tau, (i + 0.91) / count * math.tau
        for j in range(len(outline) - 1):
            for k in range(3):
                b0, b1 = a0 + (a1 - a0) * k / 3, a0 + (a1 - a0) * (k + 1) / 3
                if rng.random() < 0.09:
                    continue
                (za, ra), (zb, rb) = outline[j], outline[j + 1]
                quad = [V(ra * math.cos(b1), ra * math.sin(b1), za), V(ra * math.cos(b0), ra * math.sin(b0), za), V(rb * math.cos(b0), rb * math.sin(b0), zb), V(rb * math.cos(b1), rb * math.sin(b1), zb)]
                mid = sum(quad, V(0, 0, 0)) / 4
                n = (quad[1] - quad[0]).cross(quad[2] - quad[0])
                if n.dot(mid - V(0, 0, z)) < 0:
                    quad = [quad[1], quad[0], quad[3], quad[2]]
                p.cover(quad, "grave_trim" if j == 2 and k == 1 else "grave" if (i + j) % 3 else "grave_pale", 15, 4.5, 0.6, **CALM)
        am = (a0 + a1) / 2
        ribs = [V(r * 1.02 * math.cos(am), r * 1.02 * math.sin(am), h) for h, r in outline]
        for a, b in zip(ribs, ribs[1:]):
            p.beam(a, b, 9, 7, "grave_dark", 1.0, up=(math.cos(am), math.sin(am), 0))
    for h, r in ((38, 64), (114, 64)):
        p.lathe((0, 0, h - 4), (0, 0, h + 4), [(0, r, "steel"), (0, r + 7, "grave_dark"), (8, r + 7, "grave_dark"), (8, r, "steel")], "grave_dark", 36, closed=True)
    # A stand for each gun, and an arm to it.
    for gx, gy, gz in riders:
        x, y, h = gx, -gz, gy
        p.lathe((x, y, h - 7), (x, y, h - 0.2), [(0, 5, "grave_dark"), (2, 13, "grave_dark"), (5, 13, "grave_trim"), (6.8, 12, "grave")], "grave", 18)
        way = V(x, y, h - 4 - z)
        p.beam(V(0, 0, z) + way * 0.45, V(x, y, h - 4), 9, 9, "grave_dark", 1.2)
    # Beams and pipes that led into the ship.
    for _ in range(26):
        a, r = rng.uniform(0, math.tau), rng.uniform(16, 52)
        foot = V(r * math.cos(a), r * math.sin(a), 128 - r * 0.6)
        end = foot + V(rng.uniform(-14, 14), -rng.uniform(4, 44), rng.uniform(16, 66))
        if rng.random() < 0.6:
            p.beam(foot, end, rng.uniform(2, 5), rng.uniform(2, 5), rng.choice(["grave_dark", "grave", "steel"]), 0.3)
        else:
            p.pipe([foot, (foot + end) / 2 + V(rng.uniform(-8, 8), 0, 0), end], rng.uniform(1, 2.4), "steel", 8)
    return finish(p)


def chunk(name, seed):
    """A piece of hull seventeen metres to each side: a corner of three walls, torn all round, with what stood
    behind them still hot."""
    p = Part(name, (0, 0, 0), None, seed)
    p.uv_size = 24.0
    rng = p.rng
    block_box(p, -7, 7, -6, 8, -7, 6, "recess", 0.3)
    for (rx, rz), wide, tall in (((0, 0), 13, 12), ((0, 90), 11, 12), ((90, 0), 13, 10), ((0, 180), 7, 9)):
        with p.at(rot=(rx, 0, rz)), p.at((rng.uniform(-3, 3), 9.5, rng.uniform(-3, 3)), rot=(rng.uniform(-9, 9), rng.uniform(-14, 14), rng.uniform(-9, 9))):
            block_box(p, -wide, wide, -2.6, -0.4, -tall, tall, "grave_dark", 0.3)
            strakes(p, out(-wide - 1, wide - 1, -tall + 1, tall + 1, -0.2), 6, 9, "grave", 0.9, 0.4, "grave_pale", 0.3)
            # Its torn edge.
            for i in range(5):
                x = -wide + 2 * wide * (i + 0.5) / 5
                block_box(p, x - rng.uniform(0.8, 2.6), x + rng.uniform(0.8, 2.6), -2.2, -0.6, tall - 1, tall + rng.uniform(1, 5), "grave_dark", 0.2)
    for _ in range(9):
        a = V(rng.uniform(-7, 7), rng.uniform(-6, 7), rng.uniform(-7, 6))
        p.beam(a * 1.0, a * rng.uniform(1.5, 2.1), rng.uniform(1.2, 2.6), rng.uniform(1.2, 2.6), rng.choice(["grave_dark", "steel", "grave"]), 0.2)
    for _ in range(7):
        a = V(rng.uniform(-6, 6), rng.uniform(-6, 7), rng.uniform(-7, 6)) * 1.15
        block_box(p, a.x - 2, a.x + 2, a.y - 2, a.y + 2, a.z - 0.8, a.z + 0.8, "grave_hot", 0.1)
    return finish(p)


def riders():
    body = SOURCE.read_text().split("const RIDERS")[1].split("];")[0]
    return [tuple(int(n) for n in found.split(",")) for found in re.findall(r"Vec3Fp::ints\(([^)]*)\)", body)]


def section(name, blocks, mirror=False):
    p = Part(name + "_left" if mirror else name, (0, 0, 0), None, 0)
    p.uv_size = 64.0
    make = lock if name.startswith("lock") else globals()[name]
    with p.at(scale=(-1 if mirror else 1, 1, 1)):
        make(p, blocks)
    return finish(p)


def build_parts():
    parts = []
    for name, blocks in sections().items():
        parts.append(section(name, blocks))
        if name in ("stern", "prow"):
            parts.append(section(name, blocks, True))
    guns = [cape.gun_base(), cape.head("needle", cape.needle), cape.head("scythe", cape.scythe), cape.head("rake", cape.rake)]
    return parts + [finish(gun) for gun in guns] + [drive(), heart(riders()), chunk("chunk_a", 31), chunk("chunk_b", 32)]


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        total += part.tris()
        low = [min(v[k] for v in part.v) for k in range(3)]
        high = [max(v[k] for v in part.v) for k in range(3)]
        print(f"{part.name:12} {part.tris():7}", *(f"{a:.0f}..{b:.0f}" for a, b in zip(low, high)))
    print("total", total)
