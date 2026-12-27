"""The launch site: the rocket and its tower, what stands round them, the guns that come for it, and the ship that
waits for it in orbit.

The simulation collides with blocks. The rocket and the ship are sections of a few blocks each, and every section is
one model that fills them, with its foot at the origin. What stands on the site is a model for each size of block.
All of them are read from the simulation's source. +y here is -z in the game, which is where the attack comes from.

The rocket is nearly eleven hundred metres tall, so it needs the small things that tell so: windows, rails, hatches
and rows of lamps on it, and plates whose seams line up round it.
"""

import math
import re
from pathlib import Path

import arena
import gravamen
from arena import block_box, face_out, out, sides, up
from gravamen import slabby, strakes, tile
from kit import SLOT, Part, V
from tether import CALM, octagon

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/spaceport.rs"
NAMES = {index: name for name, index in SLOT.items()}
# What the shapes from other places are painted with here.
SITE = {"hull": "site", "hull_dark": "site_dark", "bone": "site", "trim": "site_trim", "lit": "site_lit", "frame": "site_dark", "dark": "site_dark"}
SHIP = {"grave": "warden", "grave_dark": "warden_dark", "grave_pale": "warden", "grave_trim": "warden_band", "grave_lit": "warden_lit",
        "hull": "warden", "hull_dark": "warden_dark", "bone": "warden", "trim": "warden_band", "keep": "warden", "keep_dark": "warden_dark", "keep_pale": "warden",
        "keep_trim": "warden_band", "keep_lit": "warden_lit", "beacon_hot": "grave_hot", "frame": "warden_dark", "dark": "warden_dark"}


def finish(p, paints):
    p.m = [SLOT[paints.get(NAMES[m], NAMES[m])] for m in p.m]
    p.finish()
    return p


def blocks_in(text, known):
    found = []
    for numbers in re.findall(r"block\(([^)]*)\)", text):
        x, z, w, d, low, high = (eval(n.replace("_", ""), {}, known) for n in numbers.split(","))
        found.append((x, -z, w, d, low, high))
    return found


def read():
    """The blocks of each section by its name, and those of the site."""
    source = SOURCE.read_text()
    known = {name: int(value) for name, value in re.findall(r"const (\w+): i32 = (\d+);", source)}
    named = {name: blocks_in(body, known) for name, body in re.findall(r"/// (\w+)\nconst [A-Z_]+: &\[Solid\] = *&\[(.*?)\];", source, re.S)}
    return named, blocks_in(source.split("SITE: &[Solid] = &[")[1].split("\n];")[0], known)


# Round things ------------------------------------------------------------------------------------

def ring(r, z, a):
    return V(r * math.cos(a), r * math.sin(a), z)


def skin(p, profile, n, paint, tall=26.0, wide=3, h=0.35, gap=0.22, other=None, odds=0.1, patches=None):
    """Plates round an upright hull. `profile` is (height, radius) from the bottom up, `wide` how many of its `n`
    sides are one plate, and `patches` says what paint a plate has by its height and its side."""
    rng = p.rng
    p.lathe((0, 0, 0), (0, 0, 1), [(z, r - 0.6) for z, r in profile], "rocket_dark", n)
    for (z0, r0), (z1, r1) in zip(profile, profile[1:]):
        rows = max(1, round((z1 - z0) / tall))
        for row in range(rows):
            a0, a1 = z0 + (z1 - z0) * row / rows, z0 + (z1 - z0) * (row + 1) / rows
            b0, b1 = r0 + (r1 - r0) * row / rows, r0 + (r1 - r0) * (row + 1) / rows
            for start in range(0, n, wide):
                shade = rng.uniform(0.4, 0.62)
                color = (patches and patches((a0 + a1) / 2, (start + wide / 2) / n)) or (other if other and rng.random() < odds else paint)
                for i in range(start, min(start + wide, n)):
                    t0, t1 = math.tau * i / n, math.tau * (i + 1) / n
                    q = [ring(b0 - 0.5, a0, t0), ring(b0 - 0.5, a0, t1), ring(b1 - 0.5, a1, t1), ring(b1 - 0.5, a1, t0)]
                    normal = V(math.cos((t0 + t1) / 2), math.sin((t0 + t1) / 2), (b0 - b1) / max(a1 - a0, 0.1)).normalized()
                    # Its seams are along its own edges only.
                    left, right = i == start, i == min(start + wide, n) - 1
                    panel(p, q, normal, color, h, gap, left, right, shade)


def panel(p, q, n, paint, h, gap, left, right, tint):
    """One side of a curved plate."""
    a, b, c, d = q
    across, rise = (b - a).normalized(), (d - a).normalized()
    a, b, c, d = a + rise * gap, b + rise * gap, c - rise * gap, d - rise * gap
    if left:
        a, d = a + across * gap, d + across * gap
    if right:
        b, c = b - across * gap, c - across * gap
    base, first = [a, b, c, d], len(p.f)
    face = [v + n * h for v in base]
    faces = [(4, 5, 6, 7), (0, 1, 5, 4), (2, 3, 7, 6)] + ([(3, 0, 4, 7)] if left else []) + ([(1, 2, 6, 5)] if right else [])
    p.add(base + face, faces, paint, tint, solid=False)
    turn = p.xf[-1].to_3x3()
    from kit import normal_of
    for k in range(first, len(p.f)):
        want = n if k == first else {1: -rise, 2: rise}.get(k - first, -across if left and k == first + 3 else across)
        if normal_of([p.v[j] for j in p.f[k]]).dot(turn @ want) < 0:
            p.f[k] = tuple(reversed(p.f[k]))


def hoop(p, z, r, thick, high, paint, n=48):
    p.lathe((0, 0, z - high / 2), (0, 0, z + high / 2), [(0, r - 1.0), (0, r + thick * 0.7), (high * 0.2, r + thick), (high * 0.8, r + thick), (high, r + thick * 0.7), (high, r - 1.0)], paint, n, closed=True)


def round_windows(p, z, r, n, paint="rocket_lit", high=2.4, skip=0.25):
    """A row of small windows round a hull, over a dark band."""
    hoop(p, z, r - 0.2, 0.7, high + 2.2, "rocket_dark", 48)
    for i in range(n):
        if p.rng.random() < skip:
            continue
        with p.at(rot=(0, 0, 360 * i / n)), p.at((r + 0.7, 0, z)):
            half = math.pi * r / n * 0.62
            block_box(p, -0.3, 0.22, -half, half, -high / 2, high / 2, paint, 0.05)


def raceway(p, turn, r, z0, z1, wide=3.2, paint="rocket"):
    """A covered duct up the side of a hull, with clamps."""
    with p.at(rot=(0, 0, turn)):
        p.beam((r + 0.8, 0, z0), (r + 0.8, 0, z1), wide, 2.6, paint, 0.6, up=(1, 0, 0))
        for i in range(int((z1 - z0) / 22)):
            z = z0 + 11 + i * 22
            block_box(p, r - 0.2, r + 2.6, -wide / 2 - 0.7, wide / 2 + 0.7, z - 1.2, z + 1.2, "rocket_dark", 0.3)


def feed(p, turn, r, z0, z1, thick=2.4):
    """A fuel line as thick as a mech."""
    with p.at(rot=(0, 0, turn)):
        p.pipe([(r - 2, 0, z1 + 12), (r + thick + 0.5, 0, z1), (r + thick + 0.5, 0, (z0 + z1) / 2), (r + thick + 0.5, 0, z0), (r - 2, 0, z0 - 12)], thick, "steel", 12, steps=8)
        for i in range(int((z1 - z0) / 30) + 1):
            z = z0 + i * 30
            p.cyl((r + thick + 0.5, 0, z - 1), (r + thick + 0.5, 0, z + 1), thick * 1.3, "rocket_dark", 12)


def bell(p, x, y, z, r, long, glow=True):
    """An engine bell that points down from z."""
    with p.at((x, y, z)):
        p.nozzle((0, 0, 0), (0, 0, -1), r, long, 16, glow)
        for i in range(4):
            with p.at(rot=(0, 0, 45 + i * 90)):
                p.pipe([(r * 0.5, 0, 4), (r * 1.0, 0, -long * 0.08), (r * 0.86, 0, -long * 0.3)], r * 0.08, "steel", 8)


def rail(p, path, z, every=6.0, lamps=0):
    """A rail along the edge of a deck, and lamps in it."""
    for (a, b) in zip(path, path[1:] + path[:1]):
        a, b = V(*a, z), V(*b, z)
        long = (b - a).length
        for high in (1.4, 2.6):
            p.beam(a + V(0, 0, high), b + V(0, 0, high), 0.28, 0.28, "rocket_band", 0.05)
        n = max(1, round(long / every))
        for i in range(n):
            at = a.lerp(b, i / n)
            p.beam(at, at + V(0, 0, 2.7), 0.34, 0.34, "rocket_dark", 0.05)
        if lamps:
            m = max(1, round(long / lamps))
            for i in range(m):
                at, to = a.lerp(b, (i + 0.25) / m), a.lerp(b, (i + 0.75) / m)
                p.beam(at + V(0, 0, -2.6), to + V(0, 0, -2.6), 0.7, 0.7, "rocket_lit", 0.05)


def cut(half, corner):
    """An eight-sided deck: how far its sides are from the middle, and how long its slanted ones go in."""
    c = half - corner
    return [(half, -c), (half, c), (c, half), (-c, half), (-half, c), (-half, -c), (-c, -half), (c, -half)]


def gallery(p, half, corner, inner, z0, z1, brackets=True):
    """A deck round a hull: plates on top, light along its edge, and struts that hold it from below."""
    shape = cut(half, corner)
    pts = lambda z, e=0.0: [V(x * (1 - e / half), y * (1 - e / half), z) for x, y in shape]
    p.loft([pts(z0 + 2, 3.5), pts(z0 + 4, 0.4), pts(z1 - 1.6, 0.4), pts(z1 - 0.5, 1.0)], "rocket_dark")
    # Its plates run round the hull in eight wedges.
    for a, b in zip(shape, shape[1:] + shape[:1]):
        a, b = V(*a, z1 - 0.45), V(*b, z1 - 0.45)
        k = inner / half
        q = [a * 0.985, b * 0.985, V(b.x * k, b.y * k, b.z), V(a.x * k, a.y * k, a.z)]
        for v in q:
            v.z = z1 - 0.45
        strakes(p, q, (half - inner) / 4, 13, "rocket_dark", 0.42, 0.2, "rocket", 0.25)
        # A painted line round its edge.
        e0, e1 = a * 0.955, b * 0.955
        e0.z = e1.z = z1 - 0.05
        p.beam(e0, e1, 1.5, 0.12, "rocket_band", 0.02, up=(0, 0, 1))
        side = [V(b.x, b.y, z0 + 4.4), V(a.x, a.y, z0 + 4.4), V(a.x, a.y, z1 - 1.8), V(b.x, b.y, z1 - 1.8)]
        from kit import normal_of
        if normal_of(side).dot(V(a.x + b.x, a.y + b.y, 0)) < 0:
            side.reverse()
        strakes(p, side, 9, 12, "rocket", 0.35, 0.2, "rocket_band", 0.12)
        if brackets:
            n = max(1, round((b - a).length / 26))
            for i in range(n):
                at = a.lerp(b, (i + 0.5) / n)
                p.beam(V(at.x * 0.93, at.y * 0.93, z0 + 3), V(at.x * inner / half * 0.97, at.y * inner / half * 0.97, z0 - (half - inner) * 0.75), 3.0, 1.8, "rocket_dark", 0.4)
    rail(p, shape, z1 - 0.2, lamps=11)


def locker(p, x, y, w, d, low, high):
    """What stands on a deck: a store with a door, tall enough to hide behind."""
    with p.at((x, y, 0)):
        p.armor([octagon(w, d, 1.2, low - 0.3), octagon(w, d, 1.2, high - 1.4), octagon(w - 1.6, d - 1.6, 1.2, high)], "rocket", 6, 0.3, 0.2, **CALM, caps=(None, "rocket_dark"))
        for s in (1, -1):
            if w > d:
                block_box(p, -w * 0.36, w * 0.36, s * d / 2 - 0.2, s * d / 2 + 0.12, low + 7.6, low + 8.5, "rocket_lit", 0.05)
            else:
                block_box(p, s * w / 2 - 0.2, s * w / 2 + 0.12, -d * 0.36, d * 0.36, low + 7.6, low + 8.5, "rocket_lit", 0.05)


def bands(*spans):
    """Paint by height: (from, to, paint)."""
    def at(z, side):
        for low, high, paint in spans:
            if low <= z < high:
                return paint
        return None
    return at


# The rocket --------------------------------------------------------------------------------------

def booster(p, blocks):
    R = 32
    check = lambda z, side: ("rocket_band" if int(side * 8) % 2 else "rocket_dark") if 330 <= z < 356 else bands((96, 104, "rocket_band"), (52, 82, "rocket_dark"), (300, 308, "rocket_band"))(z, side)
    skin(p, [(52, R - 1), (82, R), (96, R - 0.4), (104, R - 0.4), (300, R - 0.4), (308, R - 0.4), (330, R - 0.4), (356, R - 0.4), (406, R - 0.4)], 40, "rocket", 25, 5, other="rocket_dark", odds=0.04, patches=check)
    skin(p, [(406, R - 0.6), (424, R - 4), (440, R - 11), (454, R - 19), (466, R - 27)], 40, "rocket", 16, 5, patches=bands((440, 455, "rocket_band")))
    p.lathe((0, 0, 464), (0, 0, 474), [(0, 5.2), (4, 4), (10, 0.8)], "rocket_band", 16)
    for z in (84, 98, 202, 298, 312, 404):
        hoop(p, z, R - 0.4, 0.9, 3.0, "rocket_dark", 40)
    round_windows(p, 390, R - 0.4, 34, high=1.8)
    for turn in (20, 160, 250):
        raceway(p, turn, R - 0.6, 108, 398, 2.6)
    feed(p, 75, R - 0.6, 122, 286, 1.7)
    # Its skirt, and four bells under it.
    p.lathe((0, 0, 44), (0, 0, 54), [(0, 29, "rocket_dark"), (0, R - 0.4, "rocket_dark"), (7, R - 0.4, "rocket_band"), (10, R - 1, "rocket_dark"), (10, 28, "rocket_dark")], "rocket_dark", 40)
    for x, y in ((13.5, 13.5), (-13.5, 13.5), (13.5, -13.5), (-13.5, -13.5)):
        bell(p, x, y, 50, 11.5, 24)
    for z, s in ((250, 13), (160, 13)):
        for turn in (0, 90, 180, 270):
            with p.at(rot=(0, 0, turn)):
                p.mark((0, 60, z), (0, -1, 0), (0, 0, 1), 16, 24, "deck")
    # Small engines that throw it off when it is spent.
    for turn in (45, 135, 225, 315):
        with p.at((0, 0, 0), rot=(0, 0, turn)):
            for z in (372, 118):
                p.lathe((R - 1, 0, z), (R + 4.5, 0, z + 4), [(0, 3.4, "rocket_dark"), (4, 2.6, "steel"), (7, 3.6, "burnt"), (7, 3.0, "burnt"), (3, 1.2, "burnt")], "steel", 14)


def skirt(p, blocks):
    gallery(p, 145, 40, 96, 138, 150)
    for x, y, w, d, low, high in blocks[-4:]:
        locker(p, x, y, w, d, low, high)
    # What ties the boosters to the core and to each other.
    for turn in (45, 135, 225, 315):
        with p.at(rot=(0, 0, turn)):
            for z in (128, 330):
                p.beam((54, 9, z), (84, 9, z), 4, 4, "rocket_dark", 0.6)
                p.beam((54, -9, z), (84, -9, z), 4, 4, "rocket_dark", 0.6)
    for turn in (0, 90, 180, 270):
        with p.at(rot=(0, 0, turn)):
            for z in (126, 226, 336):
                p.beam((78, 48, z), (78, -48, z), 4.4, 4.4, "rocket_dark", 0.6)
                p.beam((78, 46, z - 14), (78, -46, z + 14), 1.8, 1.8, "steel", 0.3)
            strakes(p, up(56, 101, -47, 47, 149.6), 14, 24, "rocket_dark", 0.38, 0.22, "rocket", 0.2)
            p.mark((74, 0, 200), (0, 0, -1), (1, 0, 0), 30, 30, "hazard" if "hazard" in __import__("textures").CELLS else "stripes")


def core(p, blocks):
    R = 55
    paint = lambda z, side: ("rocket_dark" if int(side * 12) % 2 else "rocket") if 430 <= z < 462 else bands((48, 84, "rocket_dark"), (214, 226, "rocket_band"), (380, 392, "rocket_band"), (528, 562, "rocket_dark"))(z, side)
    skin(p, [(48, R - 1), (84, R), (214, R - 0.4), (226, R - 0.4), (380, R - 0.4), (392, R - 0.4), (430, R - 0.4), (462, R - 0.4), (528, R - 0.4), (562, R - 5)], 60, "rocket", 26, 5, other="rocket_dark", odds=0.03, patches=paint)
    for z in (86, 140, 210, 230, 300, 376, 396, 428, 464, 526):
        hoop(p, z, R - 0.4, 1.0, 3.4, "rocket_dark", 60)
    for z in (405, 412.5, 505.5, 513):
        round_windows(p, z, R - 0.4, 60)
    for turn in (22, 112, 202, 292):
        raceway(p, turn, R - 0.6, 92, 470, 4.0)
        raceway(p, turn + 8, R - 0.6, 92, 470, 2.2, "rocket_band")
    for turn in (0, 90, 180, 270):
        feed(p, turn + 60, R - 0.6, 240, 440, 2.6)
    # Struts between the stages, with the next one's engines behind them.
    p.lathe((0, 0, 560), (0, 0, 569), [(0, R - 5, "rocket_dark"), (5, 47, "rocket_dark"), (9, 47, "rocket_dark")], "rocket_dark", 48)
    # Nine bells.
    p.lathe((0, 0, 40), (0, 0, 50), [(0, R - 6, "rocket_dark"), (0, R - 0.6, "rocket_dark"), (7, R - 0.6, "rocket_band"), (10, R - 1, "rocket_dark"), (10, 46, "rocket_dark")], "rocket_dark", 60)
    p.lathe((0, 0, 44), (0, 0, 46), [(0, 0.5), (0, 51), (2, 51)], "recess", 48)
    bell(p, 0, 0, 48, 14, 30)
    for i in range(8):
        a = math.tau * (i + 0.5) / 8
        bell(p, 35 * math.cos(a), 35 * math.sin(a), 48, 12.2, 28)
    gallery(p, 115, 26, 55, 482, 496)
    for x, y, w, d, low, high in blocks[-4:]:
        locker(p, x, y, w, d, low, high)
    for turn in (45, 225):
        with p.at(rot=(0, 0, turn)):
            p.mark((0, 90, 300), (0, -1, 0), (0, 0, 1), 34, 46, "deck")


def upper(p, blocks):
    R = 45
    paint = bands((568, 596, "rocket_dark"), (664, 674, "rocket_band"), (790, 802, "rocket_band"), (846, 880, "rocket_dark"))
    skin(p, [(568, R), (596, R - 0.4), (664, R - 0.4), (674, R - 0.4), (790, R - 0.4), (802, R - 0.4), (846, R - 0.4), (872, R - 0.4), (886, 55.4)], 50, "rocket", 24, 5, other="rocket_dark", odds=0.03, patches=paint)
    for z in (598, 640, 678, 760, 788, 806, 844):
        hoop(p, z, R - 0.4, 0.9, 3.0, "rocket_dark", 50)
    for z in (724, 731.5, 739, 818, 825.5):
        round_windows(p, z, R - 0.4, 50)
    for turn in (30, 150, 270):
        raceway(p, turn, R - 0.6, 600, 690, 3.4)
        raceway(p, turn, R - 0.6, 744, 842, 3.4)
    gallery(p, 105, 24, 45, 700, 714)
    # Four engines of its own, that are only seen once the stage under it has gone.
    p.lathe((0, 0, 560), (0, 0, 572), [(0, 42, "rocket_dark"), (0, R - 0.6, "rocket_dark"), (9, R - 0.6, "rocket_band"), (12, R - 1, "rocket_dark"), (12, 38, "rocket_dark")], "rocket_dark", 48)
    p.lathe((0, 0, 566), (0, 0, 568), [(0, 0.5), (0, 42), (2, 42)], "recess", 40)
    for x, y in ((18, 18), (-18, 18), (18, -18), (-18, -18)):
        bell(p, x, y, 568, 14.5, 32)
    # What it carries, in two shells that meet along a seam.
    seam = lambda z, side: "rocket_band" if 900 <= z < 908 or 1000 <= z < 1012 else None
    skin(p, [(886, 55.6), (900, 55.6), (908, 55.6), (1_000, 55.6), (1_012, 53), (1_036, 45), (1_058, 32), (1_076, 18), (1_086, 8)], 56, "rocket", 23, 7, patches=seam)
    p.lathe((0, 0, 1_084), (0, 0, 1_096), [(0, 8.4), (6, 5), (12, 0.6)], "rocket_band", 24)
    for z in (888, 1_002):
        hoop(p, z, 55.4, 0.9, 3.0, "rocket_dark", 56)
    for turn in (0, 180):
        with p.at(rot=(0, 0, turn)):
            p.beam((55.6, 0, 890), (55.6, 0, 1_004), 3.6, 1.8, "rocket_dark", 0.5, up=(1, 0, 0))
            p.mark((0, 90, 950), (0, -1, 0), (0, 0, 1), 54, 54, "fish")
    # Little engines that turn it.
    for turn in (45, 135, 225, 315):
        with p.at(rot=(0, 0, turn)):
            block_box(p, 53, 60, -5, 5, 976, 990, "rocket_dark", 0.8)
            for s in (1, -1):
                p.lathe((58, s * 4, 983), (58, s * 9, 983), [(0, 1.0, "steel"), (5, 2.4, "burnt"), (5, 2.0, "burnt"), (1, 0.6, "burnt")], "steel", 12)


def arm(p, blocks):
    """A bridge from the tower to the rocket, with a lit cabin at its end and hoses that hang from it."""
    x0, x1 = -162, -56
    for y in (-8.6, 8.6):
        for z in (1.4, 14.6):
            p.beam((x0, y, z), (x1, y, z), 2.2, 2.2, "site_trim", 0.3)
        n = 9
        for i in range(n):
            a, b = x0 + (x1 - x0) * i / n, x0 + (x1 - x0) * (i + 1) / n
            p.beam((a, y, 1.4), (b, y, 14.6) if i % 2 else (b, y, 1.4), 1.1, 1.1, "site_trim", 0.15)
            p.beam((a, y, 14.6) if i % 2 == 0 else (a, y, 1.4), (b, y, 1.4) if i % 2 == 0 else (b, y, 14.6), 1.1, 1.1, "site_trim", 0.15)
            p.beam((a, y, 1), (a, y, 15), 1.4, 1.4, "site_trim", 0.2)
    strakes(p, up(x0, x1, -8, 8, 2.2), 8, 14, "site_dark", 0.3, 0.2)
    strakes(p, up(x0, x1, -9.6, 9.6, 15.6), 10, 14, "site_dark", 0.35, 0.2, "site", 0.2)
    block_box(p, x1 - 18, x1, -9.8, 9.8, 0.4, 15.8, "site", 0.8)
    for s in (1, -1):
        for i in range(4):
            block_box(p, x1 - 16 + i * 4, x1 - 13.4 + i * 4, s * 9.8 - 0.2, s * 9.8 + 0.2, 8, 11.4, "site_lit", 0.05)
        for i in range(5):
            block_box(p, x0 + 10 + i * 16, x0 + 13 + i * 16, s * 9.4 - 0.3, s * 9.4 + 0.4, 12.6, 13.6, "site_lit", 0.05)
        p.pipe([(x0 + 30, s * 6, 0), (x0 + 52, s * 6, -16), (x0 + 76, s * 6, -20), (x1 - 3, s * 6, -6)], 1.3, "recess", 9, ribs=1)
    p.pipe([(x0 + 22, 0, 0), (x0 + 50, 0, -24), (x0 + 78, 0, -29), (x1 - 2, 0, -12)], 1.8, "steel", 10, ribs=1)


# The site ----------------------------------------------------------------------------------------

def lattice(p, w0, w1, z0, z1, step, thick, paint, floors=False):
    """Four legs that lean in, with braces between them."""
    n = max(1, round((z1 - z0) / step))
    half = lambda z: (w0 + (w1 - w0) * (z - z0) / (z1 - z0)) / 2 - thick / 2
    for i in range(n):
        a, b = z0 + (z1 - z0) * i / n, z0 + (z1 - z0) * (i + 1) / n
        ha, hb = half(a), half(b)
        for turn in (0, 90, 180, 270):
            with p.at(rot=(0, 0, turn)):
                p.beam((ha, ha, a), (hb, hb, b), thick, thick, paint, thick * 0.12)
                p.beam((ha, -ha, b), (ha, ha, b), thick * 0.7, thick * 0.7, paint, thick * 0.1)
                p.beam((ha, -ha, a), (hb, hb, b), thick * 0.5, thick * 0.5, paint, 0)
                p.beam((ha, ha, a), (hb, -hb, b), thick * 0.5, thick * 0.5, paint, 0)


def tower(p, w, d, h):
    lattice(p, w, w, 0, h - 14, 24, 4.2, "site_trim")
    # A shaft with two lifts, stairs, and a floor every other storey.
    p.armor([octagon(22, 22, 3, 0), octagon(22, 22, 3, h - 30)], "site_dark", 20, 0.5, 0.3, **CALM, caps=(None, "site_dark"))
    for i in range(int((h - 20) / 48)):
        z = 24 + i * 48
        block_box(p, -w / 2 + 1, w / 2 - 1, -d / 2 + 1, d / 2 - 1, z - 0.8, z + 0.8, "site_dark", 0.2)
        for s in (1, -1):
            for x in (-16, 0, 16):
                block_box(p, x - 3.4, x + 3.4, s * (d / 2 - 1.5) - 0.5, s * (d / 2 - 1.5) + 0.7, z + 2.4, z + 3.6, "site_lit", 0.05)
                block_box(p, s * (w / 2 - 1.5) - 0.5, s * (w / 2 - 1.5) + 0.7, x - 3.4, x + 3.4, z + 2.4, z + 3.6, "site_lit", 0.05)
        if i % 3 == 1:
            # Rooms with a view of the rocket.
            block_box(p, 8, w / 2 - 0.2, -18, 18, z + 0.8, z + 14, "site", 0.8)
            for k in range(6):
                block_box(p, w / 2 - 0.5, w / 2 + 0.1, -16 + k * 5.6, -12 + k * 5.6, z + 7, z + 11, "site_lit", 0.05)
    for x, y in ((-20, 14), (-20, 0), (-20, -14)):
        p.cyl((x, y, 0), (x, y, h - 40), 2.2, "steel", 10)
    block_box(p, -w / 2, w / 2, -d / 2, d / 2, h - 14, h - 9, "site_dark", 0.8)
    # The crane on top.
    block_box(p, -14, 10, -12, 12, h - 9, h - 0.4, "site", 1.0)


def crane():
    """What stands on the tower and reaches over the rocket. Nobody gets there."""
    p = Part("crane", (0, 0, 0), None, 4)
    p.uv_size = 32.0
    lattice(p, 16, 12, 0, 56, 14, 2.0, "site_trim")
    for y in (-4, 4):
        p.beam((-70, y, 52), (128, y, 60), 2.4, 2.4, "site_trim", 0.3)
        p.beam((-70, y, 64), (128, y, 64), 1.8, 1.8, "site_trim", 0.3)
    for i in range(18):
        x = -70 + 11 * i
        for y in (-4, 4):
            p.beam((x, y, 52 + i * 0.44), (x + 11, y, 64), 0.9, 0.9, "site_trim", 0)
            p.beam((x, y, 64), (x + 11, y, 52.4 + i * 0.44), 0.9, 0.9, "site_trim", 0)
    p.beam((0, 0, 56), (0, 0, 98), 5, 5, "site_trim", 0.6, taper=(0.4, 0.4))
    for x in (-66, 60, 118):
        p.beam((0, 0, 96), (x, 0, 65), 0.8, 0.8, "steel", 0)
    block_box(p, -84, -62, -9, 9, 44, 62, "site_dark", 1.0)
    for x in (-60, 126):
        block_box(p, x - 1.4, x + 1.4, -1.4, 1.4, 66, 69, "warning", 0.1)
    block_box(p, -1.6, 1.6, -1.6, 1.6, 98, 101.4, "warning", 0.1)
    return finish(p, SITE)


def mast(p, w, d, h):
    """It takes the lightning, so that the rocket doesn't."""
    block_box(p, -w / 2, w / 2, -d / 2, d / 2, -1, 12, "site", 1.2)
    lattice(p, w - 4, 7, 12, h * 0.8, 21, 2.2, "site_trim")
    p.lathe((0, 0, h * 0.8 - 2), (0, 0, h), [(0, 3.6, "site_dark"), (8, 3.6, "site_dark"), (10, 2.2, "steel"), (h * 0.2 - 10, 1.0, "steel"), (h * 0.2 + 2, 0.3, "steel")], "steel", 12)
    for z in (h * 0.4, h * 0.8):
        for turn in (0, 90, 180, 270):
            with p.at(rot=(0, 0, turn)):
                block_box(p, 4.4, 6.6, -1.1, 1.1, z, z + 3, "warning", 0.1)


def pad(p, w, d, h):
    """Half of what the rocket stands on. The fire goes out beside it, through a trench lined with bricks."""
    block_box(p, -w / 2 + 2, w / 2 - 2, -d / 2 + 2, d / 2 - 2, 0, h - 1, "recess", 0.1)
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)), p.at((0, far, 0)):
            strakes(p, out(-width / 2, width / 2, 0, h - 5, -0.6), 11, 24, "site", 0.55, 0.3, "site_dark", 0.2)
            block_box(p, -width / 2, width / 2, -1.4, 0, h - 5, h - 3, "site_trim", 0.2)
            block_box(p, -width / 2, width / 2, -1.4, -0.1, h - 3, h - 0.1, "site_dark", 0.3)
            for i in range(int(width / 36)):
                x = -width / 2 + width * (i + 0.5) / int(width / 36)
                block_box(p, x - 6, x + 6, -0.8, 0.0, h - 8.4, h - 6.8, "site_lit", 0.05)
                slabby(p, x + 14, x + 19, -0.8, 0.0, 0, h - 6, "site_dark")
    strakes(p, up(-w / 2 + 1.5, w / 2 - 1.5, -d / 2 + 1.5, d / 2 - 1.5, h - 0.5), 26, 36, "site_dark", 0.45, 0.35, "site", 0.3)
    for s in (1, -1):
        block_box(p, s * (w / 2 - 6) - 1, s * (w / 2 - 6) + 1, -d / 2 + 8, d / 2 - 8, h - 0.2, h + 0.06, "site_trim", 0.02)
        for i in range(9):
            y = -d / 2 + d * (i + 0.5) / 9
            block_box(p, s * (w / 2 - 3) - 0.7, s * (w / 2 - 3) + 0.7, y - 6, y + 6, h - 0.3, h + 0.15, "site_lit", 0.05)


def ramp(p, w, d, h):
    block_box(p, -w / 2 + 1, w / 2 - 1, -d / 2 + 1, d / 2 - 1, 0, h - 0.8, "site_dark", 0.2)
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)), p.at((0, far, 0)):
            strakes(p, out(-width / 2, width / 2, 0, h - 1, -0.6), 9, 24, "site", 0.55, 0.3, "site_dark", 0.2)
    strakes(p, up(-w / 2 + 0.6, w / 2 - 0.6, -d / 2 + 0.6, d / 2 - 0.6, h - 0.45), 20, 30, "site_dark", 0.4, 0.3, "site", 0.3)


def clamps():
    """What holds the rocket down until its engines pull hard enough: eight great claws round its foot, and the ring
    that they stand on. It bridges the trench."""
    p = Part("clamps", (0, 0, 0), None, 8)
    p.uv_size = 32.0
    for y in (-128, -40, 40, 128):
        for s in (1, -1):
            p.beam((s * 66, y, 30), (-s * 0, y, 38), 9, 12, "site_dark", 1.0)
    for x, y in ((78, 78), (-78, 78), (78, -78), (-78, -78)):
        for turn in (0, 90, 180, 270):
            with p.at((x, y, 0), rot=(0, 0, turn + 45)):
                p.armor([octagon(11, 18, 2, 30), octagon(9, 14, 2, 48)], "site", 8, 0.4, 0.25, **CALM, caps=(None, "site_dark"))
                with p.at((0, 37, 0)):
                    p.armor([octagon(9, 14, 2, 30), octagon(8, 11, 2, 60), octagon(6, 7, 1.5, 78)], "site_trim", 8, 0.4, 0.25, **CALM, caps=(None, "site_dark"))
                    p.beam((0, 0, 74), (0, -7, 80), 7, 5, "steel", 0.6)
    # What throws the fire to both sides of the trench.
    for s in (1, -1):
        ring_ = lambda y, z: [V(59, s * y, z), V(-59, s * y, z), V(-59, s * y, -1), V(59, s * y, -1)]
        p.loft([ring_(0.0, 30), ring_(26, 20), ring_(60, 8), ring_(110, 0.5)], "burnt")
    return finish(p, SITE)


def hall(p, w, d, h):
    """The hall that the rocket was built in, with a gate as tall as it is."""
    block_box(p, -w / 2 + 6, w / 2 - 6, -d / 2 + 6, d / 2 - 6, 0, h - 2, "recess", 0.1)
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)), p.at((0, far - 0.4, 0)):
            gate = turn in (0, 90)
            e = 13
            for s in (1, -1):
                strakes(p, out(min(s * width / 2, s * (width / 2 - e * 2)), max(s * width / 2, s * (width / 2 - e * 2)), 0, h - 20, 0), 60, 26, "site", 0.5, 0.35)
            inner = width / 2 - e * 2
            if gate:
                g = inner * 0.52
                for s in (1, -1):
                    strakes(p, out(min(s * inner, s * g), max(s * inner, s * g), 0, h - 20, -1.4), 44, 30, "site_dark", 0.5, 0.35, "site", 0.15)
                # Its leaves stand open, and it is bright in there.
                p.add(out(-g, g, 0, h - 70, -5), [(0, 1, 2, 3)], "site", solid=False)
                for i in range(6):
                    for k in range(18):
                        x, z = -g + 2 * g * (i + 0.5) / 6, (h - 70) * (k + 0.5) / 18 + 9
                        block_box(p, x - g * 0.09, x + g * 0.09, -5, -4.3, z - 0.9, z + 0.9, "site_lit", 0.05)
                face_out(p)
                for i in range(9):
                    z = (h - 70) * i / 9
                    block_box(p, -g, g, -5, -2.4, z, z + 7, "site_dark", 0.4)
                for i in range(7):
                    x = -g + 2 * g * i / 6
                    block_box(p, x - 3.4, x + 3.4, -5, -1.6, 0, h - 70, "site_dark" if i not in (0, 6) else "site_trim", 0.4)
                strakes(p, out(-g, g, h - 70, h - 20, -1.4), 50, 40, "site", 0.5, 0.35, "site_trim", 0.2)
            else:
                strakes(p, out(-inner, inner, 0, h - 20, -1.4), 70, 40, "site", 0.5, 0.35, "site_dark", 0.2)
                for i in range(6):
                    x = -inner + 2 * inner * (i + 0.5) / 6
                    slabby(p, x - 3, x + 3, -1.4, 0.4, 0, h - 20, "site_dark")
            for k in range(3):
                strakes(p, out(-width / 2, width / 2, h - 20 + k * 6.6, h - 20 + (k + 1) * 6.6, 0), 7, 40, ("site_dark", "site_trim", "site")[k], 0.4, 0.3)
            for i in range(9):
                x = -width / 2 + width * (i + 0.5) / 9
                block_box(p, x - 3, x + 3, -0.2, 0.4, h - 26, h - 23, "site_lit", 0.1)
    strakes(p, up(-w / 2 + 1, w / 2 - 1, -d / 2 + 1, d / 2 - 1, h - 0.6), 40, 60, "site_dark", 0.5, 0.4, "site", 0.3)


def floodlight(p, w, d, h):
    block_box(p, -w / 2, w / 2, -d / 2, d / 2, -1, 6, "site", 0.8)
    lattice(p, 8, 5, 6, h - 20, 13, 1.2, "site_dark")
    block_box(p, -w / 2, w / 2, -w / 2, w / 2, h - 21, h - 19, "site_dark", 0.3)
    for turn in (0, 90, 180, 270):
        with p.at(rot=(0, 0, turn)):
            block_box(p, -6.6, 6.6, 4.6, 6.4, h - 19, h - 0.2, "site_dark", 0.4)
            for i in range(3):
                for k in range(4):
                    block_box(p, -5.6 + i * 4, -2.4 + i * 4, 6.2, 6.9, h - 17.6 + k * 4.3, h - 14.4 + k * 4.3, "site_lit", 0.1)


def blast_wall(p, w, d, h):
    p.armor([octagon(w, d, 2, -1), octagon(w, d, 2, 5), octagon(w - 1, d - 4, 2, h - 2), octagon(w - 2, d - 5, 2, h)], "site", 15, 0.6, 0.4, **CALM, caps=(None, "site_dark"), mats={0: "site_dark"})
    for i in range(4):
        x = -w / 2 + w * (i + 0.5) / 4
        for s in (1, -1):
            block_box(p, x - 3, x + 3, s * d / 2 - 1.6, s * d / 2, 0, h - 5, "site_dark", 0.5)
    for s in (1, -1):
        p.mark((0, s * 40, 11), (0, -s, 0), (0, 0, 1), 40, 9, "stripes")


def site(w, d, h):
    p = Part(f"site_{w}x{d}x{h}", (0, 0, 0), None, 0)
    p.uv_size = 32.0
    make = {(152, 440, 34): pad, (152, 60, 17): ramp, (56, 56, 816): tower, (26, 26, 660): mast, (360, 300, 560): hall,
            (14, 14, 110): floodlight, (90, 12, 22): blast_wall}
    make.get((w, d, h), arena.building)(p, w, d, h)
    return finish(p, SITE)


# What comes for it -------------------------------------------------------------------------------

def breaker():
    """A siege gun's carriage: four crawlers as large as houses, and a turntable."""
    p = Part("breaker", (0, 0, 0), None, 11)
    p.uv_size = 24.0
    for sx in (1, -1):
        for sy in (1, -1):
            with p.at((sx * 21, sy * 21, 0)):
                # One of its crawlers, with a track round it.
                side = [(-15, 2.5), (-11, 0), (11, 0), (15, 2.5), (15, 8), (10, 11.5), (-10, 11.5), (-15, 8)]
                p.loft([[V(x, y, z) for y, z in side] for x in (-7, 7)], "recess")
                for a, b in zip(side, side[1:] + side[:1]):
                    a, b = V(0, *a), V(0, *b)
                    n = max(1, round((b - a).length / 3))
                    for i in range(n):
                        q, r = a.lerp(b, (i + 0.1) / n), a.lerp(b, (i + 0.9) / n)
                        p.beam(q, r, 15.4, 1.1, "warden_dark", 0.15, up=(1, 0, 0) if False else None)
                for s in (1, -1):
                    for y in (-9, 0, 9):
                        p.cyl((s * 6.5, y, 5.6), (s * 8.2, y, 5.6), 3.6, "steel", 18)
                p.armor([octagon(18, 24, 3, 10.5), octagon(16, 20, 3, 16)], "warden", 8, 0.4, 0.25, **CALM, caps=(None, "warden_dark"))
    p.armor([octagon(40, 54, 6, 11), octagon(50, 62, 8, 15), octagon(48, 58, 8, 21), octagon(40, 46, 8, 24)], "warden", 12, 0.6, 0.3, **CALM, caps=("warden_dark", "warden_dark"), mats={0: "warden_band"})
    p.lathe((0, 0, 23), (0, 0, 28), [(0, 17, "warden_dark"), (2, 17, "steel"), (3, 15, "warden_dark"), (5, 15, "warden_dark")], "steel", 32)
    for s in (1, -1):
        for y in (-18, 0, 18):
            block_box(p, s * 24.6 - 0.4, s * 24.6 + 0.5, y - 3, y + 3, 17, 18.6, "grave_hot", 0.1)
        p.louvre(out(-14, 14, 12.5, 20, 31.4), "warden_dark", 5, 1.0)
    return finish(p, SHIP)


def breaker_gun():
    """Its gun, whose bore runs along +y through the origin: two jaws with a furnace behind them."""
    p = Part("breaker_gun", (0, 0, 0), None, 12)
    p.uv_size = 24.0
    p.armor([octagon(22, 34, 5, -9), octagon(28, 40, 6, -3), octagon(26, 38, 6, 8), octagon(16, 26, 5, 14)], "warden", 9, 0.5, 0.3, **CALM, caps=("warden_dark", "warden_dark"), mats={2: "warden_band"})
    p.lathe((0, 8, 0), (0, 60, 0), [(0, 7.5, "warden_dark"), (3, 7.5, "warden_band"), (6, 6.4, "warden_dark"), (12, 6.4, "steel"), (13, 4.6, "grave_hot"), (17, 4.6, "grave_hot"), (18, 6.2, "steel"), (24, 5.6, "warden_dark"), (25, 4.0, "grave_hot"), (28, 4.0, "grave_hot"), (29, 5.4, "steel"), (34, 4.4, "warden_dark"), (34, 2.6, "grave_hot"), (30, 0.3, "grave_hot")], "steel", 24)
    for s in (1, -1):
        p.armor([[V(s * 6 + x, y, z) for x, y in ((-2.4, 10), (2.4, 10), (2.4, 58), (-2.4, 62))] for z in (-6, 6)], "warden", 9, 0.4, 0.25, **CALM)
        for y in (22, 36, 50):
            block_box(p, s * 6 - 3.2, s * 6 + 3.2, y - 1.4, y + 1.4, -7, 7, "warden_dark", 0.4)
        p.cyl((s * 15, -10, 0), (s * 15, 12, 0), 4.2, "warden_dark", 16)
        p.cyl((s * 15, 12, 0), (s * 15, 14, 0), 3.0, "grave_hot", 16)
    for i in range(5):
        block_box(p, -9 + i * 4, -7 + i * 4, -19.6, -18.6, 0, 6, "grave_hot", 0.1)
    return finish(p, SHIP)


def gunship():
    """A flying battery that climbs beside the rocket on two great engines. Its foot is under its belly, and it looks
    along +y."""
    p = Part("gunship", (0, 0, 0), None, 14)
    p.uv_size = 24.0
    cuts = lambda y, w, low, high, c: [V(w / 2 - c, y, high), V(-w / 2 + c, y, high), V(-w / 2, y, high - c), V(-w / 2, y, low + c), V(-w / 2 + c, y, low), V(w / 2 - c, y, low), V(w / 2, y, low + c), V(w / 2, y, high - c)]
    p.armor([cuts(-34, 12, 8, 18, 3), cuts(-26, 22, 5, 22, 5), cuts(4, 24, 4, 24, 5), cuts(22, 18, 5, 19, 5), cuts(38, 6, 8, 13, 2)], "warden", 9, 0.5, 0.3, **CALM, caps=("warden_dark", "warden_dark"), mats={0: "warden_dark", (2, 0): "warden_band"})
    block_box(p, -6, 6, -18, 6, 23, 29, "warden_dark", 1.2)
    for i in range(5):
        block_box(p, -5 + i * 2.2, -3.6 + i * 2.2, 5.6, 6.3, 25, 27.4, "warden_lit", 0.05)
    for s in (1, -1):
        p.beam((s * 10, -2, 14), (s * 30, -2, 16), 16, 5, "warden_dark", 0.8, up=(0, 0, 1))
        # An engine that points down, and its intake over it.
        p.lathe((s * 34, -2, 2), (s * 34, -2, 32), [(0, 8.6, "warden_dark"), (4, 10.6, "warden"), (14, 11.4, "warden"), (18, 11.4, "warden_band"), (22, 11.4, "warden_band"), (28, 10.6, "warden"), (30, 9.6, "steel"), (28, 8.4, "recess"), (24, 1.0, "recess")], "warden", 28)
        p.nozzle((s * 34, -2, 4), (0, 0, -1), 8.4, 11, 14)
        p.beam((s * 8, -26, 16), (s * 18, -38, 30), 2.2, 12, "warden", 0.4, up=(0, 1, 0))
        for y in (-16, -4, 8):
            block_box(p, s * 12 - 0.6, s * 12 + 0.6, y - 2.4, y + 2.4, 11, 12.4, "grave_hot", 0.1)
        # Missiles under its wings that it never seems to need.
        for k in range(3):
            p.cyl((s * (17 + k * 3.2), -10, 9.6), (s * (17 + k * 3.2), 10, 9.6), 1.3, "steel", 10)
    return finish(p, SHIP)


def gunship_gun():
    """The gun in its chin, whose bore runs along +y through the origin."""
    p = Part("gunship_gun", (0, 0, 0), None, 15)
    p.uv_size = 16.0
    p.lathe((0, 0, -4), (0, 0, 5), [(0, 3), (2, 5), (7, 5), (9, 3.6)], "warden_dark", 20)
    for s in (1, -1):
        p.lathe((s * 2.2, 3, 0), (s * 2.2, 22, 0), [(0, 1.7, "warden"), (6, 1.5, "steel"), (7, 2.0, "warden_band"), (9, 2.0, "warden_band"), (10, 1.3, "steel"), (17, 1.2, "steel"), (18, 1.7, "warden_dark"), (19, 1.7, "warden_dark"), (19, 0.8, "grave_hot"), (16, 0.2, "grave_hot")], "steel", 14)
    return finish(p, SHIP)


# The ship in orbit -------------------------------------------------------------------------------

def ship_body(p, blocks, levels, open_ends=("stern", "bow")):
    """Its blocks, dressed like the falling fortress but in its own paint. It lies along x here, so what that calls out
    and in are its two ends."""
    from gravamen import body, dark, house, pale, plates, slabs, trim, windows, works
    for index, block in enumerate(blocks):
        x, y, w, d, low, high = block
        tall = high - low
        if index == 0:
            long = [(12, dark), (60, lambda p, a, b, c, e: slabs(p, a, b, c, e, 120, "grave", "grave_dark", 0.12, 9.0, 6.0, 0.2)), (9, works), (16, windows), (9, trim), (70, lambda p, a, b, c, e: slabs(p, a, b, c, e, 150, "grave", "grave_pale", 0.1, 9.0, 6.0, 0.4)), (12, windows), (16, dark)]
        elif tall < 40:
            long = [(1, plates)]
        else:
            long = [(10, dark), (10, windows), (30, plates), (6, trim), (10, windows)]
        body(p, block, {name: long for name in ("bow", "stern", "out", "in")}, "deck", True, cut=min(9.0, tall * 0.22, d * 0.2, w * 0.2), deep=11.5 if index == 0 else min(6.0, d * 0.3))


def bow(p, blocks):
    ship_body(p, blocks[:4], None)
    # The ram at its front end, which fills the rest of them.
    ring_ = lambda x, w, h: [V(x, w, h), V(x, -w, h), V(x, -w, -h), V(x, w, -h)]
    p.armor([ring_(-338, 82, 62), ring_(-392, 60, 40), ring_(-440, 12, 14)], "grave", 34, 1.0, 0.5, **CALM, caps=(None, "grave_trim"), mats={0: "grave_dark"})
    for s in (1, -1):
        p.cyl((-340, s * 40, 74), (-420, s * 40, 74), 7, "steel", 16)
        p.cyl((-416, s * 40, 74), (-424, s * 40, 74), 5, "grave_hot", 16)


def waist(p, blocks):
    ship_body(p, blocks, None)
    # The gate that rockets are taken in through, seen from below.
    with p.at((0, 0, -190), rot=(90, 0, 0)):
        gravamen.bay(p, -150, 150, -60, 60)


def tail(p, blocks):
    ship_body(p, blocks[:6], None)
    # Its engines, which fill the rest of them.
    for s in (1, -1):
        for z in (-46, 46):
            with p.at((318, s * 90, z)):
                p.nozzle((0, 0, 0), (1, 0, 0), 38, 60, 18)
    p.beam((-90, 0, 338), (-90, 0, 430), 6, 6, "steel", 0.6, taper=(0.3, 0.3))
    for z in (360, 384, 404):
        p.beam((-90, -26, z), (-90, 26, z), 2, 2, "steel", 0.2)
    block_box(p, -92, -88, -2, 2, 430, 435, "warning", 0.2)


def section(name, blocks):
    p = Part(name, (0, 0, 0), None, 0)
    ship = name in ("bow", "waist", "tail")
    p.uv_size = 48.0 if ship else 32.0
    globals()[name](p, blocks)
    return finish(p, SHIP if ship else SITE if name == "arm" else {})


def ship_parts(guns):
    import cape
    made = [cape.gun_base(), cape.head("needle", cape.needle), cape.head("scythe", cape.scythe), cape.head("rake", cape.rake), cape.generator()]
    return [finish(p, SHIP) for p in made]


def build_parts():
    named, stands = read()
    sizes = sorted({(w, d, high - low) for _, _, w, d, low, high in stands})
    return [section(name, blocks) for name, blocks in named.items()] + [site(*size) for size in sizes] + [clamps(), crane(), breaker(), breaker_gun(), gunship(), gunship_gun()] + ship_parts(None)


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        total += part.tris()
        low = [min(v[k] for v in part.v) for k in range(3)]
        high = [max(v[k] for v in part.v) for k in range(3)]
        print(f"{part.name:18} {part.tris():7}", *(f"{a:.0f}..{b:.0f}" for a, b in zip(low, high)))
    print("total", total)
