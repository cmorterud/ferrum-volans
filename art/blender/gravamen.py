"""The Gravamen: a fortress nine kilometres long that is being driven down on a planet, in the sections
that it breaks up into, and its drives, its heart, its guns, and the great cannon that ends it.

The simulation collides with blocks, and each section is a few of them. They are read from its source,
and every section is one model that fills its blocks, with its own middle at the origin. The ship flies
toward +y here, which is -z in the game, and the outside of a hull is toward +x.

It is made to look heavy: slabs of armor as large as a city block, with machinery and light in what is
left between them, and small rows of windows that tell how large all of that is. Where two sections meet
their ends are hot, which is only seen once they part.
"""

import math
import re
from pathlib import Path

import cape
from arena import block_box, face_out, out, sides, up
from kit import SLOT, Part, V, inset, normal_of, rect_ring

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


def tile(p, q, paint, h, gap, bevel, tint, n):
    """A plate without the sides that nobody sees at this size: its face, and the slope round it."""
    base = inset(q, n, gap)
    face = base and inset(base, n, bevel * 2)
    if not face:
        return
    k, first = len(base), len(p.f)
    p.add(base + [a + n * h for a in face], [(i, (i + 1) % k, k + (i + 1) % k, k + i) for i in range(k)] + [tuple(range(k, 2 * k))], paint, tint)
    p.edge.update(range(first, first + k))
    if normal_of([p.v[i] for i in p.f[-1]]).dot(p.xf[-1].to_3x3() @ n) < 0:
        for i in range(first, len(p.f)):
            p.f[i] = tuple(reversed(p.f[i]))


def slabby(p, x0, x1, y0, y1, z0, z1, paint):
    """A block that stands on a wall toward +y, without the side it stands on."""
    v = [V(x, y, z) for z in (z0, z1) for y in (y0, y1) for x in (x0, x1)]
    p.add(v, [(2, 3, 7, 6), (0, 1, 3, 2), (4, 6, 7, 5), (0, 2, 6, 4), (1, 5, 7, 3)], paint)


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
                tile(p, q, odd if odd and row == first else paint, h, min(gap, edge * 0.12), min(0.25, edge * 0.06), shade + rng.uniform(-0.05, 0.05), n)
        u = u1


# Surfaces --------------------------------------------------------------------------------------
# Each covers a stretch of a face that looks toward +y, from x0 to x1 and z0 to z1.

def plates(p, x0, x1, z0, z1, paint="grave", tall=18.0, long=58.0, odds=0.1):
    if x1 - x0 > 1 and z1 - z0 > 1:
        strakes(p, out(x0, x1, z0, z1, -0.5), min(tall, z1 - z0), long, paint, 0.6, 0.32, "grave_dark" if paint != "grave_dark" else "grave", odds)


def dark(p, x0, x1, z0, z1):
    plates(p, x0, x1, z0, z1, "grave_dark", 14.0, 38.0, 0.05)


def pale(p, x0, x1, z0, z1):
    plates(p, x0, x1, z0, z1, "grave_pale", 24.0, 76.0, 0.06)


def trim(p, x0, x1, z0, z1):
    plates(p, x0, x1, z0, z1, "grave_trim", z1 - z0, 90.0, 0.04)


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


def works(p, x0, x1, z0, z1, hot=0.12, every=30.0):
    """Machinery: ribs, pipes behind them, and some of it hot."""
    tall = z1 - z0
    p.add(out(x0, x1, z0, z1, -2.6), [(0, 1, 2, 3)], "recess", solid=False)
    face_out(p)
    for f in (0.24, 0.5, 0.78):
        p.cyl((x0, -1.6, z0 + tall * f), (x1, -1.6, z0 + tall * f), min(2.0, tall * 0.1) * p.rng.uniform(0.7, 1.1), "steel", 6, ch=0)
    n = max(2, round((x1 - x0) / every))
    for i in range(n + 1):
        x = x0 + (x1 - x0) * i / n
        slabby(p, x - 1.4, x + 1.4, -2.6, 0.6, z0, z1, "grave_dark")
        if i == n:
            continue
        r = p.rng.random()
        a, b = x + 2.6, x + (x1 - x0) / n - 2.6
        if r < hot:
            slabby(p, a, b, -2.6, -1.0, z0 + tall * 0.2, z1 - tall * 0.2, "grave_hot")
        elif r < 0.45:
            slabby(p, a, b, -2.6, -0.4, z0 + tall * p.rng.uniform(0.08, 0.3), z1 - tall * p.rng.uniform(0.08, 0.3), "grave_dark")
        elif r < 0.6:
            p.cyl(((a + b) / 2, -2.0, z0 + 1), ((a + b) / 2, -2.0, z1 - 1), min(3.2, (b - a) * 0.35), "steel", 10)


def torn(p, x0, x1, z0, z1, fire="grave_hot", closed=0.62):
    """The end of a section, where the next one is torn off it: decks and frames with fire behind them."""
    p.add(out(x0, x1, z0, z1, -2.4), [(0, 1, 2, 3)], fire, solid=False)
    face_out(p)
    levels = max(2, round((z1 - z0) / 34))
    for i in range(levels + 1):
        z = z0 + (z1 - z0) * i / levels
        slabby(p, x0, x1, -2.4, 0.8, z - 2, z + 2, "grave_dark")
    n = max(2, round((x1 - x0) / 42))
    for i in range(n + 1):
        x = x0 + (x1 - x0) * i / n
        slabby(p, x - 1.8, x + 1.8, -2.4, 0.6, z0, z1, "grave_dark")
    for i in range(n):
        for j in range(levels):
            if p.rng.random() < closed:
                a, b = x0 + (x1 - x0) * i / n, x0 + (x1 - x0) * (i + 1) / n
                c, d = z0 + (z1 - z0) * j / levels, z0 + (z1 - z0) * (j + 1) / levels
                slabby(p, a + 1, b - 1, -2.2, p.rng.uniform(-1.6, -0.2), c + 1, d - 1, p.rng.choice(["recess", "grave_dark", "steel"]))


def slabs(p, x0, x1, z0, z1, wide=170.0, paint="grave", other="grave_pale", hot=0.1, deep=13.0, gap=9.0, odds=0.3):
    """Armor in slabs a hundred metres and more across, that stand out from machinery and light. Each is
    made of plates, and some have a bay or a row of windows let into them."""
    rng = p.rng
    if x1 - x0 < 30 or z1 - z0 < 30:
        return plates(p, x0, x1, z0, z1, paint)
    with p.at((0, -deep, 0)):
        works(p, x0, x1, z0, z1, hot, 48.0)
    count = max(1, round((x1 - x0) / wide))
    cuts = [x0] + sorted(x0 + (x1 - x0) * (i + rng.uniform(-0.2, 0.2)) / count for i in range(1, count)) + [x1]
    for a, b in zip(cuts, cuts[1:]):
        tall = z1 - z0
        rows = 1 if tall < 90 else rng.choice([1, 2, 2]) if tall < 210 else rng.choice([2, 3])
        split = [z0] + [z0 + tall * (row + rng.uniform(-0.18, 0.18)) / rows for row in range(1, rows)] + [z1]
        for c, d in zip(split, split[1:]):
            u0, u1, v0, v1 = a + gap / 2, b - gap / 2, c + gap / 2, d - gap / 2
            colour = other if other and rng.random() < odds else paint
            # A slab with its edges cut off all round.
            cut = min(9.0, (u1 - u0) * 0.2, (v1 - v0) * 0.2)
            ring = lambda y, e: [V(u1 - e, y, v0 + e), V(u0 + e, y, v0 + e), V(u0 + e, y, v1 - e), V(u1 - e, y, v1 - e)]
            p.loft([ring(-deep + 0.4, 0), ring(-5.0, 0), ring(-0.4, cut)], "grave_dark" if colour == "grave" else "grave")
            u0, u1, v0, v1 = u0 + cut, u1 - cut, v0 + cut, v1 - cut
            kind = rng.random()
            if kind < 0.16 and u1 - u0 > 70 and v1 - v0 > 46:
                m = v0 + (v1 - v0) * rng.uniform(0.3, 0.55)
                plates(p, u0, u1, v0, m, colour, 20, 52)
                windows(p, u0, u1, m, m + 17, 7.5)
                plates(p, u0, u1, m + 17, v1, colour, 20, 52)
            elif kind < 0.3 and u1 - u0 > 90 and v1 - v0 > 70:
                w, h = min(96.0, (u1 - u0) * 0.5), min(44.0, (v1 - v0) * 0.36)
                x, z = (u0 + u1) / 2 + rng.uniform(-0.1, 0.1) * (u1 - u0), (v0 + v1) / 2
                plates(p, u0, u1, v0, z - h / 2, colour, 20, 52)
                plates(p, u0, u1, z + h / 2, v1, colour, 20, 52)
                plates(p, u0, x - w / 2, z - h / 2, z + h / 2, colour, 20, 40)
                plates(p, x + w / 2, u1, z - h / 2, z + h / 2, colour, 20, 40)
                bay(p, x - w / 2, x + w / 2, z - h / 2, z + h / 2)
            else:
                plates(p, u0, u1, v0, v1, colour, 20, 56)


def bay(p, x0, x1, z0, z1):
    """A gate in the armor with light behind it, large enough for a ship."""
    p.add(out(x0, x1, z0, z1, -0.3), [(0, 1, 2, 3)], "recess", solid=False)
    face_out(p)
    for a, b, c, d in ((x0 - 3, x1 + 3, z0 - 3, z0 + 1), (x0 - 3, x1 + 3, z1 - 1, z1 + 3), (x0 - 3, x0 + 1, z0, z1), (x1 - 1, x1 + 3, z0, z1)):
        block_box(p, a, b, -0.6, 2.6, c, d, "grave_trim", 0.5)
    n = max(3, round((x1 - x0) / 13))
    for i in range(n):
        x = x0 + (x1 - x0) * (i + 0.5) / n
        block_box(p, x - 4.4, x + 4.4, -0.4, 0.1, z1 - 8, z1 - 5, "grave_lit", 0.05)
        block_box(p, x - 0.8, x + 0.8, -0.4, 1.0, z0 + 1, z1 - 2, "grave_dark", 0.1)
        if p.rng.random() < 0.6:
            block_box(p, x - 3.6, x + 3.6, -0.4, 0.4, z0 + 1, z0 + p.rng.uniform(6, 16), p.rng.choice(["steel", "grave", "grave_trim"]), 0.1)
    block_box(p, x0 + 1, x1 - 1, -0.4, 0.2, z0 + 1.4, z0 + 2.6, "grave_lit", 0.05)


def pillars(p, x0, x1, z0, z1, every=50.0, deep=3.6, glow=True):
    """Uprights with a line of light in each, which make the speed plain to who flies by."""
    n = max(1, round((x1 - x0) / every))
    for i in range(n):
        x = x0 + (x1 - x0) * (i + 0.5) / n
        p.loft([[V(x + 5.4, 0, z), V(x - 5.4, 0, z), V(x - 3.2, deep * k, z), V(x + 3.2, deep * k, z)] for z, k in ((z0, 0.3), (z0 + 12, 1), (z1 - 12, 1), (z1, 0.3))], "grave")
        if glow:
            block_box(p, x - 0.8, x + 0.8, deep - 0.2, deep + 0.2, z0 + 14, z1 - 14, "lamp", 0.05)


def ends(p, half, z0, z1, levels):
    """A face made of levels: (how much of its height, what it is covered with)."""
    total = sum(share for share, _ in levels)
    z = z0
    for share, kind in levels:
        top = z + (z1 - z0) * share / total
        kind(p, -half, half, z, top)
        z = top


def body(p, block, faces, roof="deck", belly=False, cut=12.0, deep=16.5):
    """A block. `faces` has what is on each of its sides, by "out", "in", "bow" and "stern": a list of
    levels from the bottom, or nothing for one that is never seen."""
    x, y, w, d, low, high = block
    with p.at((x, y, 0)):
        block_box(p, -w / 2 + deep, w / 2 - deep, -d / 2 + deep, d / 2 - deep, low + 1, high - 1, "recess", 0.1)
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
            strakes(p, [V(q.x, q.y, low + 0.5) for q in reversed(up(-w / 2 + cut, w / 2 - cut, -d / 2 + 0.6, d / 2 - 0.6, 0))], 30, 80, "grave_dark", 0.5, 0.35, "grave", 0.12)


def top(p, w, d, h, kind, cut):
    """What is on a block: a deck to stand on, with a line of light along it and hatches."""
    e = cut + 0.4
    wide = w / 2 - e
    if wide < 3:
        return
    strakes(p, [V(wide, -d / 2 + 0.6, h - 0.5), V(wide, d / 2 - 0.6, h - 0.5), V(-wide, d / 2 - 0.6, h - 0.5), V(-wide, -d / 2 + 0.6, h - 0.5)],
            min(26, max(9, w / 9)), 62, "grave", 0.45, 0.35, "grave_dark", 0.22)
    if kind != "deck" or d < 60:
        return
    for s in (1, -1):
        n = int(d / 70)
        for i in range(n):
            y = -d / 2 + d * (i + 0.5) / n
            block_box(p, s * (wide - 3) - 0.7, s * (wide - 3) + 0.7, y - 19, y + 19, h - 0.3, h + 0.2, "lamp", 0.05)
    rng = p.rng
    for _ in range(int(w * d / 9_000)):
        x, y = rng.uniform(-wide + 14, wide - 14), rng.uniform(-d / 2 + 22, d / 2 - 22)
        a, b, tall = rng.uniform(6, 22), rng.uniform(10, 34), rng.uniform(1.2, 3.4)
        block_box(p, x - a / 2, x + a / 2, y - b / 2, y + b / 2, h - 0.2, h + tall, rng.choice(["grave_dark", "grave", "steel"]), 0.4)


PALE = lambda p, x0, x1, z0, z1: slabs(p, x0, x1, z0, z1, 210, "grave_pale", "grave", 0.08)
WIDE = lambda p, x0, x1, z0, z1: slabs(p, x0, x1, z0, z1, 180)
OUTSIDE = [(40, dark), (170, WIDE), (22, works), (18, windows), (190, PALE), (24, works), (18, windows), (150, WIDE), (13, trim), (30, dark)]
SHOULDER = [(12, works), (17, windows), (54, plates), (9, trim), (14, dark)]


def inner(p, x0, x1, z0, z1):
    """The side of a hull that the nave is on. Whoever flies through sees it from sixty metres."""
    tall = z1 - z0
    dark(p, x0, x1, z0, z0 + tall * 0.18)
    windows(p, x0, x1, z0 + tall * 0.18, z0 + tall * 0.26, 7.0)
    plates(p, x0, x1, z0 + tall * 0.26, z0 + tall * 0.52, "grave", 15, 42)
    works(p, x0, x1, z0 + tall * 0.52, z0 + tall * 0.62, 0.3)
    plates(p, x0, x1, z0 + tall * 0.62, z0 + tall * 0.9, "grave_pale", 17, 50)
    windows(p, x0, x1, z0 + tall * 0.9, z1, 7.0)
    pillars(p, x0, x1, z0, z1)


def house(p, block, lit=0.7):
    """Something built on a hull: quarters, stores, a tower."""
    x, y, w, d, low, high = block
    tall = high - low
    levels = [(8, dark), (15, windows), (7, trim), (tall * 0.3, plates), (11, windows), (tall * 0.25, pale)] if tall > 60 else [(7, dark), (16, windows), (20, plates)]
    body(p, block, {name: levels for name in ("bow", "stern", "out", "in")}, "deck", cut=11.0)
    rng = p.rng
    for _ in range(3):
        px, py = x + rng.uniform(-w / 3, w / 3), y + rng.uniform(-d / 3, d / 3)
        mast = rng.uniform(16, 52)
        p.cyl((px, py, high - 1), (px, py, high + mast), 1.2, "steel", 8, r2=0.5)
        block_box(p, px - 1, px + 1, py - 1, py + 1, high + mast, high + mast + 2, "lamp", 0.1)


# Sections --------------------------------------------------------------------------------------
JOINT = [(1, torn)]


def rampart(p, blocks):
    main, shoulder, *houses = blocks
    body(p, main, {"out": OUTSIDE, "in": [(1, inner)], "bow": JOINT, "stern": JOINT}, belly=True, cut=40.0)
    body(p, shoulder, {"out": SHOULDER, "in": SHOULDER, "bow": JOINT, "stern": JOINT})
    # Buttresses down its side, as deep as a house.
    x, y, w, d, low, high = main
    with p.at((x + w / 2, y, 0), rot=(0, 0, -90)):
        for i in range(5):
            at = -d / 2 + d * (i + 0.5) / 5
            ring = lambda z, deep, wide: [V(at + wide, -2, z), V(at - wide, -2, z), V(at - wide * 0.7, deep, z), V(at + wide * 0.7, deep, z)]
            p.armor([ring(low + 46, 0.4, 24), ring(low + 150, 8, 24), ring(high - 160, 8, 20), ring(high - 60, 0.4, 15)], "grave", 36, 0.6, 0.4, **CALM, caps=(None, None), mats={0: "grave_dark", 2: "grave_pale"})
            for k in range(5):
                z = low + 180 + k * 62
                block_box(p, at - 8, at + 8, 7.4, 8.8, z, z + 6, "grave_lit" if k % 2 else "lamp", 0.05)
    for block in houses:
        house(p, block)


def gallery(p, blocks):
    core, low, high, shoulder, tower = blocks
    x, y, w, d, z0, z1 = core
    wall = [(1, dark)]
    body(p, core, {"in": [(1, inner)], "bow": JOINT, "stern": JOINT, "out": [(300, dark), (14, works), (18, windows), (60, works), (18, windows), (60, works), (18, windows), (22, dark), (210, dark)]}, roof=None, belly=True)
    body(p, low, {"out": [(30, dark), (120, PALE), (18, windows), (110, WIDE), (13, trim)], "in": wall, "bow": JOINT, "stern": JOINT}, belly=True, cut=26.0)
    body(p, high, {"out": [(20, dark), (70, PALE), (13, trim), (60, plates)], "bow": JOINT, "stern": JOINT}, belly=True)
    # What stands in the trench: great tanks, and what holds the roof up.
    mid = (low[5] + high[4]) / 2
    for i in range(12):
        at = -d / 2 + d * (i + 0.5) / 12
        with p.at((low[0], at, mid), scale=(1.55, 1.6, 1.9)):
            if i % 3 == 1:
                p.lathe((0, -22, -8), (0, 22, -8), [(0, 6, "grave_dark"), (3, 19, "grave"), (9, 25, "grave_pale"), (20, 25, "grave_trim"), (24, 25, "grave_pale"), (35, 25, "grave"), (41, 19, "grave_dark"), (44, 6, "grave_dark")], "grave", 22)
            else:
                for px in (-22, 24):
                    p.beam((px, 0, -55), (px, 0, 55), 7, 10, "grave", 1.0)
                block_box(p, 27.6, 28.6, -0.8, 0.8, -44, 40, "lamp", 0.05)
    body(p, shoulder, {"out": SHOULDER, "in": SHOULDER, "bow": JOINT, "stern": JOINT})
    house(p, tower)


def stern(p, blocks):
    main, shoulder, tower, ledge, step = blocks
    back = [(50, dark), (90, plates), (18, windows), (110, WIDE), (22, works), (150, plates), (18, windows), (120, PALE), (13, trim), (40, dark)]
    body(p, main, {"out": OUTSIDE, "in": [(1, inner)], "bow": JOINT, "stern": back}, belly=True, cut=40.0)
    body(p, shoulder, {"out": SHOULDER, "in": SHOULDER, "bow": JOINT, "stern": SHOULDER})
    house(p, tower)
    for block in (ledge, step):
        body(p, block, {name: [(16, dark), (50, plates), (10, trim), (40, pale), (16, windows)] for name in ("out", "in", "stern")}, belly=True)
    # The great bells that brought it here are cold.
    x, y, w, d, low, high = main
    for px, pz, radius in ((130, -82, 78), (-118, -74, 70)):
        p.nozzle((x + px, y - d / 2 + 10, pz), (0, -1, 0), radius, 88, 18, glow=False)


def prow(p, blocks):
    main, shoulder, tower, chin = blocks
    front = [(40, dark), (120, WIDE), (18, windows), (140, PALE), (13, trim), (110, WIDE), (18, windows), (100, PALE), (30, dark)]
    body(p, main, {"out": OUTSIDE, "in": [(1, inner)], "bow": front, "stern": JOINT}, belly=True, cut=40.0)
    body(p, shoulder, {"out": SHOULDER, "in": SHOULDER, "bow": SHOULDER, "stern": JOINT})
    house(p, tower)
    body(p, chin, {name: [(26, dark), (110, PALE), (18, windows), (120, WIDE), (13, trim), (50, pale)] for name in ("out", "in", "bow")}, belly=True)


def nave(p, blocks):
    floor, keel, *over = blocks
    x, y, w, d, low, high = floor
    block_box(p, -w / 2, w / 2, -d / 2 + 0.4, d / 2 - 0.4, low, high - 0.6, "recess", 0.1)
    strakes(p, [V(w / 2, -d / 2 + 0.6, high - 0.5), V(w / 2, d / 2 - 0.6, high - 0.5), V(-w / 2, d / 2 - 0.6, high - 0.5), V(-w / 2, -d / 2 + 0.6, high - 0.5)], 24, 52, "grave_dark", 0.45, 0.35, "grave", 0.3)
    strakes(p, [V(q.x, q.y, low + 0.5) for q in reversed(up(-w / 2, w / 2, -d / 2 + 0.6, d / 2 - 0.6, 0))], 26, 70, "grave_dark", 0.5, 0.35, "grave", 0.12)
    # Lights let into the floor, that run away under whoever flies over them.
    for i in range(24):
        at = -d / 2 + d * (i + 0.5) / 24
        for s in (1, -1):
            block_box(p, s * 36 - 1, s * 36 + 1, at - 11, at + 11, high - 0.3, high + 0.15, "lamp", 0.05)
    body(p, keel, {"out": [(16, dark), (44, pale), (10, trim)], "in": [(16, dark), (44, pale), (10, trim)], "bow": JOINT, "stern": JOINT}, roof=None, belly=True)
    for block in over:
        x, y, w, d, low, high = block
        with p.at((0, y, 0)):
            p.armor([[V(px, a, z) for a, z in ((d / 2 - 0.4, low + 11), (d / 2 - 8, low + 0.4), (8 - d / 2, low + 0.4), (0.4 - d / 2, low + 11), (0.4 - d / 2, high - 8), (6 - d / 2, high - 0.4), (d / 2 - 6, high - 0.4), (d / 2 - 0.4, high - 8))] for px in (-w / 2, w / 2)], "grave", 38, 0.5, 0.3, **CALM, caps=(None, None), mats={1: "grave_dark", 5: "grave_pale"})
            for s in (1, -1):
                # A knee down each wall.
                p.loft([[V(s * 120, 13, z), V(s * 120, -13, z), V(s * (120 - k), -8, z), V(s * (120 - k), 8, z)] for z, k in ((low + 2, 48), (low - 26, 20), (low - 100, 7), (low - 150, 1))], "grave")
            for px in range(-94, 100, 27):
                block_box(p, px - 7, px + 7, -1.8, 1.8, low + 0.1, low + 1.1, "lamp", 0.05)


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
        y = s * 15
        for a, b, c, d in ((x0, x1, z0 - 3.4, z0), (x0, x1, z1, z1 + 3.4), (x0 - 3.4, x0, z0 - 3.4, z1 + 3.4), (x1, x1 + 3.4, z0 - 3.4, z1 + 3.4)):
            block_box(p, a, b, y - 1.4, y + 1.4, c, d, "grave_trim", 0.4)
            wide = b - a > d - c
            e, f = (0, 1.2) if wide else (1.2, 0)
            block_box(p, a + e, b - e, y + s * 1.2 - 0.3, y + s * 1.2 + 0.3, c + f, d - f, "warning", 0.1)


def yoke_part(p, block, roof="deck", cut=None):
    """A block of the yoke: long pale slabs over dark edges."""
    x, y, w, d, low, high = block
    tall = high - low
    levels = [(tall * 0.12, dark), (tall * 0.4, PALE), (tall * 0.07, trim), (tall * 0.33, WIDE), (tall * 0.08, dark)] if tall > 150 else [(tall * 0.16, dark), (tall * 0.34, pale), (tall * 0.1, trim), (tall * 0.28, plates), (tall * 0.12, dark)]
    body(p, block, {name: levels for name in ("bow", "stern", "out", "in")}, roof, belly=True, cut=cut or min(16.0, tall * 0.16))


def neck(p, blocks):
    for block in blocks:
        yoke_part(p, block)
    x, y, w, d, low, high = blocks[0]
    for s in (1, -1):
        for z in (-56, 0, 56):
            p.cyl((s * (w / 2 + 1), y - d / 2 + 6, z), (s * (w / 2 + 1), y + d / 2 - 6, z), 4.6, "steel", 12)
    for i in range(6):
        at = y - d / 2 + d * (i + 0.5) / 6
        for s in (1, -1):
            block_box(p, s * (w / 2 + 2) - 5, s * (w / 2 + 2) + 5, at - 7, at + 7, low + 20, high - 20, "grave_dark", 1.5)


collar = neck


def wing_in(p, blocks):
    for block in blocks:
        yoke_part(p, block)
    x, y, w, d, low, high = blocks[0]
    for i in range(14):
        px = -w / 2 + w * (i + 0.5) / 14
        block_box(p, px - 9, px + 9, d / 2 - 0.4, d / 2 + 1.0, -24, -12, "grave_lit", 0.05)


def wing_out(p, blocks):
    wing, blade = blocks
    yoke_part(p, wing)
    x, y, w, d, low, high = blade
    ring = lambda z, a, b: [V(x + 11, b, z), V(x - 11, b, z), V(x - 11, a, z), V(x + 11, a, z)]
    p.armor([ring(low, -150, 130), ring(-90, -d / 2, d / 2), ring(130, -d / 2, d / 2 - 40), ring(high, -d / 2, -70)], "grave_pale", 44, 0.6, 0.4, **CALM, caps=("grave_dark", "grave_trim"), mats={0: "grave_trim", 2: "grave_dark"})
    block_box(p, x + 10.6, x + 12, -220, -90, 92, 99, "warning", 0.1)


def arch(p, blocks):
    left, right, beam, bridge = blocks
    yoke_part(p, left, None)
    yoke_part(p, right, None)
    # It is bent like what lies on an ox's neck.
    x, y, w, d, low, high = beam
    rings = []
    for i in range(13):
        t = i / 6 - 1
        px, drop, thin = t * w / 2, 44 * t * t, 1 - 0.18 * t * t
        a, b = low + 34 - drop * 0.75, high - drop
        rings.append([V(px, v, z) for v, z in ((d / 2 * thin, a + 44), (d / 2 * thin - 34, a), (34 - d / 2 * thin, a), (-d / 2 * thin, a + 44), (-d / 2 * thin, b - 28), (28 - d / 2 * thin, b), (d / 2 * thin - 28, b), (d / 2 * thin, b - 28))])
    p.armor(rings, "grave", 56, 0.9, 0.5, **CALM, mats={0: "grave_pale", 1: "grave_dark", 2: "grave_dark", 3: "grave_dark", 4: "grave_pale", 5: "grave_trim", 7: "grave_trim"})
    for i in range(30):
        t = (i - 14.5) / 15
        px, thin = t * w / 2 * 0.94, 1 - 0.18 * t * t
        for s in (1, -1):
            block_box(p, px - 8, px + 8, s * d / 2 * thin - 2.6, s * d / 2 * thin + 2.6, 618, 625, "grave_lit", 0.05)
    house(p, bridge)


def engine(p, _):
    """Drawn at half its size, from the deck it stands on."""
    with p.at((0, 0, 10), scale=(2, 2, 2)):
        mid = 124
        # Its fire leaves toward the stern, along the hulls.
        p.lathe((0, -55, mid), (0, -100, mid), [(0, 40, "grave_dark"), (0, 66, "grave_dark"), (6, 74, "grave"), (30, 78, "grave_pale"), (34, 80, "grave_trim"), (40, 80, "grave_trim"), (45, 72, "grave_dark"), (45, 60, "grave_dark")], "grave", 40, closed=True)
        p.nozzle((0, -72, mid), (0, -1, 0), 74, 104, 22)
        for i in range(6):
            with p.at((0, 0, mid), rot=(0, i * 60 + 30, 0)):
                p.beam((0, -100, 70), (0, -58, 77), 16, 7, "grave_pale", 1.2)
        # In front of the bottle: a blunt head with a mouth.
        y0, y1 = 56, 196
        p.lathe((0, y0, mid), (0, y1, mid), [(0, 34, "grave_dark"), (0, 60, "grave_dark"), (8, 68, "grave"), (54, 69, "grave_pale"), (58, 71, "grave_trim"), (68, 71, "grave_trim"), (72, 68, "grave"), (112, 60, "grave_pale"), (130, 50, "grave_dark"), (140, 42, "grave_dark"), (138, 36, "recess"), (112, 24, "recess"), (100, 0.1, "grave_hot")], "grave", 36)
        for i in range(20):
            with p.at((0, 0, mid), rot=(0, i * 18, 0)):
                if i % 2 == 0:
                    p.beam((0, 64, 69), (0, 164, 59), 4, 5, "grave_dark", 0.8)
                    p.beam((0, 180, 40), (0, 172, 10), 4, 3, "steel", 0.4)
                else:
                    # Plates between the ribs, and a light on each.
                    p.beam((0, 70, 69.5), (0, 108, 69.5), 13, 2.2, "grave", 0.5)
                    block_box(p, -2.5, 2.5, 86, 90, 70.2, 71.2, "grave_lit", 0.05)
        for px in (-26, 0, 26):
            p.beam((px * 0.6, -60, 194), (px * 0.6, 60, 194), 9, 15, "grave", 1.4)
        for px in (-60, 60):
            p.beam((px, -62, mid + 22), (px, 62, mid + 22), 9, 9, "grave_dark", 1.2)
            p.cyl((px * 1.05, -62, mid - 26), (px * 1.05, 62, mid - 26), 4.5, "steel", 12)
        # The feet it stands on.
        for y in (-110, 126):
            block_box(p, -40, 40, y - 24, y + 24, 41, 64, "grave_dark", 1.5)


# The head --------------------------------------------------------------------------------------
HEAVY = lambda p, x0, x1, z0, z1: slabs(p, x0, x1, z0, z1, 230, "grave", "grave_pale", 0.22, 15.0, 13.0, 0.34)
FLANK = [(44, dark), (290, HEAVY), (30, works), (18, windows), (300, HEAVY), (18, windows), (16, trim), (280, HEAVY), (44, dark)]
TERRACE = [(14, dark), (150, PALE), (18, windows), (200, WIDE), (13, trim), (24, dark)]
LEDGE = [(8, works), (17, windows), (44, plates), (9, trim)]


def fins(p, block, count, deep, paint="grave"):
    """Great ribs over the top of a block, bent down over its edge."""
    x, y, w, d, low, high = block
    for i in range(count):
        at = y - d / 2 + d * (i + 0.5) / count
        path = [(x - w / 2 + 10, high), (x + w / 2 - 70, high), (x + w / 2, high - 70), (x + w / 2, high - 240)]
        rings = []
        for k, (a, b) in enumerate(path):
            nx, nz = [(0, 1), (0.35, 0.94), (0.94, 0.35), (1, 0)][k]
            t = deep * (0.35 if k in (0, 3) else 1)
            rings.append([V(a - nx * 6, at + 17, b - nz * 6), V(a - nx * 6, at - 17, b - nz * 6), V(a + nx * t, at - 11, b + nz * t), V(a + nx * t, at + 11, b + nz * t)])
        p.armor(rings, paint, 70, 0.7, 0.4, **CALM, caps=("grave_dark", "grave_dark"), mats={2: "grave_pale"})


def hilt(p, blocks):
    main, terrace, ledge, tower = blocks
    # What whoever comes out of the nave flies straight at: a wall with gates in it.
    wall = [(50, dark), (210, HEAVY), (22, works), (18, windows), (240, HEAVY), (18, windows), (16, trim), (220, HEAVY), (50, dark)]
    body(p, main, {"out": FLANK, "bow": JOINT, "stern": wall}, belly=True, cut=44.0, deep=19.0)
    body(p, terrace, {"out": TERRACE, "bow": TERRACE, "stern": TERRACE}, belly=True, cut=18.0)
    body(p, ledge, {name: LEDGE for name in ("out", "in", "bow", "stern")})
    house(p, tower)


def shank(p, blocks):
    main, terrace, ledge, tower = blocks
    shut = [(60, dark), (300, HEAVY), (22, works), (18, windows), (300, HEAVY), (18, windows), (16, trim), (300, HEAVY), (60, dark)]
    body(p, main, {"out": FLANK, "bow": shut, "stern": shut}, belly=True, cut=60.0, deep=19.0)
    body(p, terrace, {"out": TERRACE, "bow": TERRACE, "stern": TERRACE}, belly=True, cut=18.0)
    body(p, ledge, {name: LEDGE for name in ("out", "in", "bow", "stern")})
    house(p, tower)
    fins(p, (375, 0, 750, 800, -600, 600), 4, 26)


def brow(p, blocks):
    """The front of it, and the shaft that goes down to the heart. This is what is shot at, so everything
    here leads to the middle."""
    back, side, over, under, terrace, ledge, lip = blocks
    body(p, back, {"out": FLANK, "stern": JOINT}, belly=True, cut=44.0, deep=19.0)
    body(p, side, {"out": FLANK}, belly=True, cut=44.0, deep=19.0)
    body(p, over, {}, cut=1.0)
    body(p, under, {}, None, belly=True, cut=1.0)
    body(p, terrace, {"out": TERRACE, "bow": TERRACE, "stern": TERRACE}, belly=True, cut=18.0)
    body(p, ledge, {name: LEDGE for name in ("out", "in", "bow", "stern")})
    rng = p.rng
    front = side[1] + side[3] / 2
    with p.at((0, front - 0.4, 0)):
        # Slabs as broad as a harbour, with fire in what is between them.
        burnt = dict(wide=150, hot=0.5, deep=15.0, gap=16.0, odds=0.3)
        for x0, x1, z0, z1 in ((8, 366, 268, 456), (8, 366, -456, -268), (374, 576, -470, -160), (374, 576, -150, 150), (374, 576, 160, 470)):
            slabs(p, x0, x1, z0, z1, **burnt)
        for z0, z1 in ((456, 498), (-498, -456)):
            dark(p, 4, 576, z0, z1)
        dark(p, 580, 616, -456, 456)
        # Ribs that run out from the shaft to the edges.
        for turn in (90, 58, 32, 0, -32, -58, -90):
            c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
            far = min(600 / max(c, 1e-6), 486 / max(abs(s), 1e-6))
            wide = 15 if abs(turn) == 90 else 30
            shift = wide if abs(turn) == 90 else 0
            foot, end = V(c * 330 + shift, 0, s * 270), V(c * far + shift, 0, s * far)
            p.beam(foot + V(0, 16, 0), end + V(0, 2, 0), wide * 2, 44, "grave_pale", 7, up=(0, 1, 0), taper=(0.6, 0.5))
            for k in range(4):
                at = foot.lerp(end, (k + 0.6) / 4.6)
                block_box(p, at.x - 5, at.x + 5, 20, 40 - k * 6, at.z - 5, at.z + 5, "warning", 0.2)
    # The lip: a ring in eight pieces, half of it here, with teeth that point ahead.
    ring = [(-90, 1.0), (-67.5, 1.0), (-22.5, 1.0), (22.5, 1.0), (67.5, 1.0), (90, 1.0)]
    at = lambda turn, radius, y: V(radius * math.cos(math.radians(turn)), y, radius * math.sin(math.radians(turn)))
    for (a, _), (b, _) in zip(ring, ring[1:]):
        half = abs(b - a) < 40
        k = lambda t: 1 / math.cos(math.radians(22.5)) if abs(abs(t) - 90) > 1 else 1.0
        cross = lambda t: [at(t, r * k(t), y) for r, y in ((152, front - 6), (152, front + 40), (176, front + 60), (228, front + 60), (262, front + 34), (270, front - 6))]
        p.loft([cross(a + (0.8 if a > -90 else 0)), cross(b - (0.8 if b < 90 else 0))], "grave_dark")
        edge = lambda r0, y0, r1, y1: [at(a + 1.2, r0 * k(a), y0), at(b - 1.2, r0 * k(b), y0), at(b - 1.2, r1 * k(b), y1), at(a + 1.2, r1 * k(a), y1)]
        for quad, paint in ((edge(178, front + 60.2, 227, front + 60.2), "grave_pale"), (edge(230, front + 59, 261, front + 34.6), "grave_trim")):
            if normal_of(quad).y < 0:
                quad.reverse()
            strakes(p, quad, 60, 46, paint, 0.9, 0.5, "grave", 0.2)
        # Fire looks out of the shaft all round its edge.
        glow = edge(150.6, front + 2, 150.6, front + 34)
        p.add(glow, [(0, 1, 2, 3)], "grave_hot", solid=False)
        if normal_of([p.v[i] for i in p.f[-1]]).dot(p.xf[-1].to_3x3() @ -V(glow[0].x + glow[1].x, 0, glow[0].z + glow[1].z)) < 0:
            p.f[-1] = tuple(reversed(p.f[-1]))
        middle = (a + b) / 2
        for t in ((middle,) if half else (middle - 11, middle + 11)):
            p.beam(at(t, 204, front + 54), at(t, 222, front + 128), 30, 22, "grave", 5, up=at(t, 1, 0), taper=(0.45, 0.4))
            tip = at(t, 222, front + 128)
            block_box(p, tip.x - 3, tip.x + 3, tip.y - 1, tip.y + 5, tip.z - 3, tip.z + 3, "warning", 0.2)
    # Down the shaft: walls of machinery, and frames that get smaller to the eye the further down they are.
    y0, y1 = side[1] - side[3] / 2, front
    for loc, rot, x0, x1, z0, z1 in (((150, 0, 0), (0, 0, 90), y0, y1, -150, 150), ((0, 0, 150), (-90, 0, 0), 0, 150, y0, y1), ((0, 0, -150), (90, 0, 0), 0, 150, -y1, -y0)):
        with p.at(loc, rot=rot):
            works(p, x0, x1, z0, z1, 0.4, 40.0)
    deep = y1 - y0
    for i in range(9):
        y = y0 + deep * (i + 0.5) / 9
        inside = 136 - 2.5 * (8 - i)
        for a, b in ((-90, -45), (-45, 0), (0, 45), (45, 90)):
            k = 1 / math.cos(math.radians(45))
            corner = lambda t: V(0, 0, math.copysign(1, t)) if abs(t) == 90 else V(1, 0, 0) if t == 0 else V(0.72, 0, math.copysign(0.72, t)) * 1.0
            f, g = corner(a), corner(b)
            cross = lambda q, wide: [q * inside + V(0, y - wide, 0), q * inside + V(0, y + wide, 0), q * 160 + V(0, y + wide + 4, 0), q * 160 + V(0, y - wide - 4, 0)]
            p.loft([cross(f, 6), cross(g, 6)], "grave_dark" if i % 2 else "grave")
            m = (f + g) / 2 * (inside - 0.6)
            along = (g - f).normalized() * (g - f).length * inside * 0.36
            p.beam(m - along + V(0, y + 1, 0), m + along + V(0, y + 1, 0), 3, 3, "grave_hot" if i < 6 else "grave_lit", 0.2)


def tusk(p, blocks):
    """One of the four prongs round its face: armor in rings, thinner and hotter toward the tip."""
    root, tip = blocks
    _, y, w, d, low, high = root
    ring = lambda at, a, b: [V(q.x, at, q.y) for q in rect_ring(2 * a, 2 * a, b, -b, min(a, b) * 0.5, 0)]
    stages = [(y - d / 2, y - d / 2 + 190, 98, 108, 88, 98), (y - d / 2 + 206, y - d / 2 + 390, 86, 95, 74, 82), (y - d / 2 + 406, y + d / 2 - 8, 72, 80, 60, 70)]
    p.beam((0, y - d / 2 + 4, 0), (0, y + d / 2 + 60, 0), 96, 96, "grave_dark", 14)
    for y0, y1, a0, b0, a1, b1 in stages:
        p.armor([ring(y0, a0 - 14, b0 - 14), ring(y0 + 14, a0, b0), ring(y1 - 26, a1, b1), ring(y1, a1 - 18, b1 - 18)], "grave", 44, 0.9, 0.5, **CALM, caps=("grave_dark", "grave_dark"), mats={0: "grave_pale", 4: "grave_pale", (0, 2): "grave_trim", (0, 6): "grave_trim"})
        p.beam((0, y1 - 4, 0), (0, y1 + 14, 0), 104, 104, "grave_hot", 14)
    _, y, w, d, low, high = tip
    p.armor([ring(y - d / 2 - 6, 56, 64), ring(y - d / 2 + 60, 52, 58), ring(y + d / 2 - 16, 20, 24), ring(y + d / 2 - 2, 6, 7)], "grave_dark", 30, 0.8, 0.4, **CALM, caps=("grave_dark", "grave_hot"), mats={0: "grave_trim", 4: "grave_trim"})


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
    with p.at(scale=(2, 2, 2)):
        p.lathe((0, -54, z), (0, 56, z), [(0, 22, "grave_hot"), (20, 34, "grave_hot"), (55, 40, "grave_hot"), (90, 34, "grave_hot"), (110, 22, "grave_hot")], "grave_hot", 32)
        for y, r in ((-38, 50), (-13, 54), (13, 54), (38, 50)):
            p.lathe((0, y - 5, z), (0, y + 5, z), [(0, r - 11, "steel"), (0, r, "grave"), (3, r + 2.5, "grave_trim"), (7, r + 2.5, "grave_trim"), (10, r, "grave"), (10, r - 11, "steel")], "grave", 36, closed=True)
            block_box(p, -16, 16, y - 4, y + 4, 0, z - r + 4, "grave_dark", 0.8)
        for i in range(12):
            with p.at((0, 0, z), rot=(0, i * 30, 0)):
                p.beam((0, -50, 47), (0, 50, 47), 5 if i % 2 else 2.4, 4, "grave_dark", 0.6)
    return finish(p)


def heart():
    """The reactor at the bottom of its shaft: something round that burns, seen between claws that hold it."""
    p = Part("heart", (0, 0, 0), None, 9)
    p.uv_size = 32.0
    with p.at((0, 0, 110)):
        ball = [(0, 4), (8, 32), (24, 56), (46, 72), (72, 78), (98, 72), (120, 56), (136, 32), (144, 4)]
        p.lathe((0, -72, 0), (0, 72, 0), [(a, b, "grave_hot") for a, b in ball], "grave_hot", 36)
        for y, r, w in ((-46, 84, 9), (0, 98, 11), (44, 82, 8)):
            p.lathe((0, y - w, 0), (0, y + w, 0), [(0, r - 10, "steel"), (0, r + 2, "grave_dark"), (w * 0.6, r + 9, "grave_trim"), (w * 1.4, r + 9, "grave_trim"), (w * 2, r + 2, "grave_dark"), (w * 2, r - 10, "steel")], "grave", 44, closed=True)
        for i in range(8):
            with p.at(rot=(0, i * 45 + 22.5, 0)):
                # A claw from behind it, over its edge and in toward the middle.
                path = [(-106, 40), (-70, 100), (0, 109), (58, 92), (86, 58)]
                for (y0, r0), (y1, r1), wide in zip(path, path[1:], (24, 22, 18, 11)):
                    p.beam((0, y0, r0), (0, y1, r1), wide, 13, "grave" if i % 2 else "grave_pale", 2.0)
                p.cyl((0, -20, 104), (0, 30, 104), 4, "steel", 10)
    return finish(p)


def great_cannon():
    """What the mech ends it with. It is built round its bore, which runs along +y, like the other weapons that
    take both hands, and the fists close round posts at the same places as on those."""
    p = Part("great_cannon", (0, 0, 0), None, 5)
    p.uv_size = 5.0
    from great import GRIPS, post
    # The furnace: two halves of armor round a hot middle.
    p.lathe((0, -6.4, 0), (0, 3.4, 0), [(0, 0.7, "grave_dark"), (0.3, 1.5, "grave"), (1.2, 1.9, "grave_dark"), (1.5, 1.4, "grave_hot"), (2.0, 1.4, "grave_hot"), (2.3, 2.0, "grave_dark"), (3.8, 2.05, "steel"), (4.0, 1.5, "grave_hot"), (4.5, 1.5, "grave_hot"), (4.7, 1.9, "grave_dark"), (9.4, 1.4, "grave_dark"), (9.8, 1.0, "steel")], "grave_dark", 28)
    for s in (1, -1):
        p.armor([rect_ring(1.0, 1.5, 3.0, -5.8, 0.5, s * 1.1), rect_ring(2.2, 2.6, 3.4, -6.4, 0.7, s * 1.9), rect_ring(1.3, 1.6, 2.6, -5.4, 0.5, s * 2.5)], "grave_pale", 1.9, 0.09, mats={0: "grave_trim", 4: "grave_dark"})
        for y in (-5.2, -3.0):
            p.cyl((s * 1.5, y, -1.1), (s * 1.5, y, 1.1), 0.42, "steel", 14)
        # Cells along its flanks.
        for i in range(4):
            p.lathe((s * 2.0, -4.6 + i * 1.5, 0), (s * 2.0, -3.6 + i * 1.5, 0), [(0, 0.3, "steel"), (0.1, 0.5, "grave_dark"), (0.35, 0.4, "warning"), (0.65, 0.4, "grave_dark"), (0.9, 0.5, "steel"), (1.0, 0.3, "steel")], "steel", 14)
    # Four rails that carry the bore, with rings that squeeze the light between them.
    for turn in (45, 135, 225, 315):
        with p.at(rot=(0, turn, 0)):
            p.beam((0, 2.6, 1.35), (0, 16.4, 1.15), 0.85, 0.5, "grave", 0.1)
            p.beam((0, 3.2, 1.62), (0, 12.8, 1.42), 0.42, 0.22, "grave_pale", 0.05)
            p.beam((0, 15.6, 1.2), (0, 19.6, 1.75), 1.1, 0.42, "grave_pale", 0.1, taper=(0.5, 0.6))
            p.beam((0, 15.9, 0.98), (0, 19.0, 1.5), 0.3, 0.12, "grave_hot", 0.03)
    for i in range(7):
        y = 3.8 + i * 1.85
        p.lathe((0, y, 0), (0, y + 0.9, 0), [(0, 0.8, "steel"), (0.05, 1.75, "grave_dark"), (0.3, 1.85, "grave_trim" if i % 3 == 0 else "grave"), (0.6, 1.85, "grave_dark"), (0.85, 1.75, "grave_dark"), (0.9, 0.8, "steel")], "grave", 28)
    p.lathe((0, 3.0, 0), (0, 15.4, 0), [(0, 0.62, "grave_hot"), (12.2, 0.5, "grave_hot"), (12.4, 0.2, "grave_hot")], "grave_hot", 18)
    # A shield over the hands, a sight, and what feeds it.
    p.armor([rect_ring(0.3, 0.3, 4.6, 0.2, 0.05, 2.3), rect_ring(1.9, 1.9, 5.4, -0.4, 0.4, 2.75), rect_ring(1.2, 1.2, 4.2, 0.2, 0.3, 3.2)], "grave", 1.4, 0.07, mats={0: "grave_trim"})
    p.box((-1.35, 1.4, 2.7), (0.7, 2.2, 0.7), "grave_dark", 0.1)
    p.cyl((-1.35, 2.5, 2.7), (-1.35, 2.8, 2.7), 0.27, "warning", 16)
    for s in (1, -1):
        p.pipe([(s * 0.8, -5.9, -1.6), (s * 2.3, -3.0, -2.3), (s * 2.0, 1.4, -1.9), (s * 1.0, 4.4, -1.4)], 0.24, "recess", ribs=1)
    for at, side in zip(GRIPS, (1, -1)):
        post(p, at, side)
    return finish(p)


def sled():
    """What the great cannon waits on: two rails with clamps, engines at the corners, and lights to find it by."""
    p = Part("sled", (0, 0, 0), None, 6)
    p.uv_size = 12.0
    for s in (1, -1):
        p.beam((s * 8, -18, -5), (s * 8, 22, -5), 3.2, 4.4, "grave", 0.5)
        p.beam((s * 8, -16, -2.4), (s * 8, 20, -2.4), 1.4, 1.0, "grave_trim", 0.2)
        for y in (-13, 0, 13):
            p.beam((s * 8, y, -4), (s * 2.6, y, -3.2), 2.2, 1.6, "grave_dark", 0.3)
            p.beam((s * 4.6, y, -3.4), (s * 2.7, y, 0.2), 1.6, 0.9, "steel", 0.2)
        for y in (-19, 21):
            p.nozzle((s * 13.4, y - 2, -5), (0, -1, 0), 3.4, 8, 12)
            p.lathe((s * 13.4, y - 4, -5), (s * 13.4, y + 7, -5), [(0, 3.0, "grave_dark"), (2, 4.0, "grave"), (7, 4.0, "grave_pale"), (10, 2.6, "grave_trim"), (11, 0.6, "grave_dark")], "grave", 20)
            p.beam((s * 8, y, -5), (s * 13, y, -5), 3, 1.8, "grave_dark", 0.3)
            for z in (0, -10):
                block_box(p, s * 13.4 - 0.7, s * 13.4 + 0.7, y - 0.7, y + 0.7, z - 0.7, z + 0.7, "warning", 0.1)
    for y in (-15, 0, 18):
        p.beam((-8, y, -5.6), (8, y, -5.6), 2.4, 2.2, "grave_dark", 0.4)
    # A mast with a lamp at each end of it.
    p.beam((0, -20, -5), (0, -20, 26), 1.6, 1.6, "steel", 0.2, taper=(0.5, 0.5))
    block_box(p, -1.6, 1.6, -21.6, -18.4, 26, 29.2, "grave_hot", 0.3)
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


def section(name, blocks):
    p = Part(name, (0, 0, 0), None, 0)
    p.uv_size = 64.0
    make = lock if name.startswith("lock") else globals()[name]
    make(p, blocks)
    return finish(p)


def build_parts():
    parts = [section(name, blocks) for name, blocks in sections().items()]
    guns = [cape.gun_base(), cape.head("needle", cape.needle), cape.head("scythe", cape.scythe), cape.head("rake", cape.rake)]
    return parts + [finish(gun) for gun in guns] + [drive(), heart(), great_cannon(), sled(), chunk("chunk_a", 31), chunk("chunk_b", 32)]


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        total += part.tris()
        low = [min(v[k] for v in part.v) for k in range(3)]
        high = [max(v[k] for v in part.v) for k in range(3)]
        print(f"{part.name:12} {part.tris():7}", *(f"{a:.0f}..{b:.0f}" for a, b in zip(low, high)))
    print("total", total)
