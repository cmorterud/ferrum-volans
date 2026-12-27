"""The Candlemas: a ship of great halls one behind the other, seen from inside while it burns.

The simulation collides with blocks. Its halls, and what hangs in their roofs or lies over the well, are read
from its source. Every hall is one model with the middle of its deck at the origin, and so are the walls
between them. The way through the ship is toward +y here, which is -z in the game.

It was built to be looked at: pale plates between dark ribs, brass, and rows of lamps, on a scale that makes a
mech look like somebody who walks through a church. Plates are missing everywhere, and what is behind them is hot.
"""

import math
import re
from pathlib import Path

from arena import block_box, face_out, out, sign, up
from kit import SLOT, SLOTS, Part, V, normal_of

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/candlemas.rs"
TEXT = SOURCE.read_text()


def number(name):
    return int(re.search(rf"const {name}: i32 = (-?\d+);", TEXT).group(1))


HALLS = [(int(a), int(b)) for a, b in re.findall(r"Hall \{ from: (-?\d+), to: (-?\d+) \}", TEXT)]
WALL, OUTSIDE, ROOF, WELL = (number(name) for name in ("WALL", "OUTSIDE", "ROOF", "WELL"))
DOOR, LINTEL, SPINE, LEDGE = (number(name) for name in ("DOOR", "LINTEL", "SPINE", "LEDGE"))
# How far apart the ribs of the walls and the arches of the roof are.
PITCH = 40.0


# Surfaces ----------------------------------------------------------------------------------------
# Each covers a stretch of a face that looks toward +y, from x0 to x1 and z0 to z1. `back` is how far behind
# the face's own plane it lies.

def panels(p, quad, tall, long, paint, h=0.5, gap=0.26, gone=0.0, other=None, odds=0.1):
    """Rows of plates that are as long as they are because somebody could afford it. `gone` is how many of them
    have burned through."""
    rng = p.rng
    a, b, c, d = quad
    length, height = (b - a).length, (d - a).length
    if min(length, height) < 1.0:
        return
    n = normal_of(quad)
    # What shows between them.
    p.add([v - n * 0.02 for v in quad], [(0, 1, 2, 3)], "recess", solid=False)
    turn(p, n)
    at = lambda x, y: a.lerp(b, x).lerp(d.lerp(c, x), y)
    rows, across = max(1, round(height / tall)), max(1, round(length / long))
    for row in range(rows):
        shade = rng.uniform(0.35, 0.65)
        u = 0
        while u < across:
            wide = min(across - u, 2 if rng.random() < 0.2 else 1)
            q = [at(u / across, row / rows), at((u + wide) / across, row / rows), at((u + wide) / across, (row + 1) / rows), at(u / across, (row + 1) / rows)]
            u += wide
            if rng.random() < gone:
                # What is left of it: a rim that still glows, and the fire behind.
                deep = n * -0.02
                p.add([v - deep for v in q], [(0, 1, 2, 3)], "candle_hot" if rng.random() < 0.6 else "recess", solid=False)
                turn(p, n)
                m = (q[0] + q[2]) / 2
                for k in range(4):
                    e, f = q[k], q[(k + 1) % 4]
                    s, t = rng.uniform(0.12, 0.42), rng.uniform(0.12, 0.42)
                    p.plate([e, f, f.lerp(m, s), e.lerp(m, t)], paint, h, 0.05, 0.1, shade, n=n)
                continue
            p.plate(q, other if other and rng.random() < odds else paint, h * rng.choice([1, 1, 1.3]), gap, 0.16, shade + rng.uniform(-0.07, 0.07), n=n)


def turn(p, n):
    """Turns the last flat face, added alone, the way it is meant to look."""
    want = p.xf[-1].to_3x3() @ n
    if normal_of([p.v[i] for i in p.f[-1]]).dot(want) < 0:
        p.f[-1] = tuple(reversed(p.f[-1]))


def sheet(p, x0, x1, z0, z1, y, paint):
    p.add(out(x0, x1, z0, z1, y), [(0, 1, 2, 3)], paint, solid=False)
    face_out(p)


def pale(p, x0, x1, z0, z1, back=2.4, gone=0.07):
    panels(p, out(x0, x1, z0, z1, -back - 0.5), 9.0, 17.0, "candle", gone=gone, other="candle_dark", odds=0.05)


def dark(p, x0, x1, z0, z1, back=2.4, gone=0.03):
    panels(p, out(x0, x1, z0, z1, -back - 0.5), 7.0, 11.0, "candle_dark", gone=gone, other="candle", odds=0.05)


def gallery(p, x0, x1, z0, z1, back=9.0):
    """A walk along the wall with doors and lamps behind it, for people. It tells how large the rest is."""
    tall = z1 - z0
    sheet(p, x0, x1, z0, z1, -back, "candle_dark")
    block_box(p, x0, x1, -back, 0.0, z0 - 1.6, z0, "candle_dark", 0.3)
    block_box(p, x0, x1, -back, -1.0, z1 - 1.2, z1, "candle_dark", 0.3)
    for z in (z0 + 1.0, z0 + 2.0):
        block_box(p, x0, x1, -0.55, -0.3, z - 0.12, z + 0.12, "candle_trim", 0.0)
    count = max(2, round((x1 - x0) / 7))
    for i in range(count):
        x = x0 + (x1 - x0) * (i + 0.5) / count
        block_box(p, x - 0.15, x + 0.15, -0.6, -0.25, z0, z0 + 2.1, "candle_trim", 0.0)
        if p.rng.random() < 0.72:
            sheet(p, x - 1.7, x + 1.7, z0 + 0.6, z0 + min(5.6, tall * 0.6), -back + 0.15, "candle_lit")
        block_box(p, x - 2.3, x - 1.9, -back, -back + 0.9, z0, z0 + tall * 0.66, "candle", 0.0)
        block_box(p, x + 1.9, x + 2.3, -back, -back + 0.9, z0, z0 + tall * 0.66, "candle", 0.0)


def main(p, a, b, r, paint, n=8):
    """A plain length of pipe."""
    p.lathe(a, b, [(0, r), ((V(*b) - V(*a)).length, r)], paint, n)


def plant(p, x0, x1, z0, z1, back=6.0, hot=0.2):
    """Machinery behind the plates, that is meant to be seen: great pipes, drums and valves, and some of it hot."""
    rng, tall = p.rng, z1 - z0
    sheet(p, x0, x1, z0, z1, -back, "recess")
    count = max(2, round(tall / 5.5))
    for i in range(count):
        z = z0 + tall * (i + 0.5) / count
        r = tall / count * rng.uniform(0.28, 0.42)
        paint = rng.choice(["steel", "candle_dark", "candle_trim", "steel"])
        main(p, (x0, -back + 2.6, z), (x1, -back + 2.6, z), r, paint)
        for x in (x0 + 2 + rng.random() * 6, x1 - 2 - rng.random() * 6):
            main(p, (x - 0.8, -back + 2.6, z), (x + 0.8, -back + 2.6, z), r * 1.35, "candle_dark")
    if rng.random() < hot * 2:
        x = rng.uniform(x0 + 6, x1 - 6)
        block_box(p, x - 4.2, x + 4.2, -back, -1.6, z0 + 1, z1 - 1, "candle_dark", 0.4)
        for k in range(5):
            z = z0 + tall * (0.2 + 0.15 * k)
            block_box(p, x - 3.2, x + 3.2, -1.7, -1.4, z - 0.5, z + 0.5, "candle_hot", 0.0)


def slats(p, x0, x1, z0, z1, back=3.0):
    p.louvre(out(x0 + 0.4, x1 - 0.4, z0 + 0.4, z1 - 0.4, -back), "candle_dark", max(4, min(9, int((z1 - z0) / 2.2))), 2.4, lit=p.rng.random() < 0.3)


def rib(p, x, low, high, wide=6.0, deep=9.0):
    """An upright of the hull: an I of plates with holes in its web, brass at its foot and a lamp in its face."""
    block_box(p, x - wide * 0.18, x + wide * 0.18, -deep, -0.6, low, high, "candle_dark", 0.2)
    block_box(p, x - wide / 2, x + wide / 2, -1.3, 0.0, low, high, "candle", 0.35)
    block_box(p, x - wide / 2 - 0.5, x + wide / 2 + 0.5, -1.6, 0.3, low, low + 5.0, "candle_trim", 0.4)
    for z in range(int(low) + 24, int(high) - 12, 32):
        block_box(p, x - 0.45, x + 0.45, -0.2, 0.18, z, z + 15, "candle_lit" if p.rng.random() < 0.7 else "recess", 0.0)
        block_box(p, x - wide / 2 - 0.35, x + wide / 2 + 0.35, -1.5, 0.22, z - 4.2, z - 2.4, "candle_trim", 0.2)


def wall(p, long, levels, low=0.0, high=float(ROOF), ribs=True, at=None, other=None):
    """A stretch of wall that looks toward +y with its middle at x = 0: ribs, and between them bays made of `levels`,
    each how high it is and what is in it. The ribs are evenly apart, or stand where `at` says. `other` has the levels
    of single bays."""
    if at is None:
        count = max(1, round(long / PITCH))
        at = [-long / 2 + long * i / count for i in range(count + 1)]
    count = len(at) - 1
    for i in range(count):
        x0, x1 = at[i] + 2.6, at[i + 1] - 2.6
        z = low
        here = (other or {}).get(i, levels)
        total = sum(share for share, _ in here)
        for share, kind in here:
            top = z + (high - low) * share / total
            pick = p.rng.choice(kind) if isinstance(kind, (list, tuple)) else kind
            pick(p, x0, x1, z, top)
            z = top
            if z < high - 1:
                block_box(p, x0, x1, -6.0, -0.9, z - 0.7, z + 0.7, "candle_dark", 0.2)
    if ribs:
        for i in range(count + 1):
            rib(p, max(-long / 2 + 3, min(long / 2 - 3, at[i])), low, high)


def landing(p, x0, x1, z0, z1, back=19.0):
    """One floor of the galleries that people wait on for the boats: open to the hall but for the bars of its glass, and
    lit, so that whoever runs there is seen."""
    sheet(p, x0, x1, z0, z1, -back, "candle_room")
    block_box(p, x0, x1, -back, 0.0, z0 - 1.5, z0, "candle", 0.3)
    block_box(p, x0, x1, -back, -0.8, z1 - 2.3, z1 - 1.5, "candle_dark", 0.0)
    # Lamps under the ceiling, one row at the back and one in front.
    for y in (-back + 3.0, -4.0):
        block_box(p, x0 + 1, x1 - 1, y - 0.5, y + 0.5, z1 - 2.7, z1 - 2.3, "candle_lit", 0.0)
    count = max(2, round((x1 - x0) / 9))
    for i in range(count):
        x = x0 + (x1 - x0) * (i + 0.5) / count
        # Doors in the back, and benches before them.
        block_box(p, x - 1.7, x + 1.7, -back, -back + 0.5, z0, z0 + 6.4, "candle_trim" if p.rng.random() < 0.5 else "candle_dark", 0.0)
        block_box(p, x + 2.3, x + 2.7, -back, -1.0, z1 - 3.4, z1 - 2.3, "candle_dark", 0.0)
    count = max(2, round((x1 - x0) / 6))
    for i in range(count + 1):
        x = x0 + (x1 - x0) * i / count
        block_box(p, x - 0.22, x + 0.22, -0.9, -0.3, z0, z1 - 1.5, "candle_dark", 0.0)
    for z in (z0 + 1.6, z0 + 8.2):
        block_box(p, x0, x1, -0.8, -0.35, z - 0.16, z + 0.16, "candle_trim", 0.0)


def shafts(p, x0, x1, z0, z1, back=19.0):
    """Two lifts side by side, all the way from the deck to the roof. Their cabs are models of their own."""
    sheet(p, x0, x1, z0, z1, -back, "candle_dark")
    m = (x0 + x1) / 2
    for a, b in ((x0, m), (m, x1)):
        for x in (a + 1.6, b - 1.6):
            block_box(p, x - 1.6, x + 1.6, -back, -1.0, z0, z1, "candle", 0.4)
            block_box(p, x - 0.3, x + 0.3, -1.1, -0.7, z0 + 3, z1 - 3, "candle_lit", 0.0)
        c = (a + b) / 2
        for x in (c - 3.4, c + 3.4):
            block_box(p, x - 0.5, x + 0.5, -back, -back + 1.4, z0, z1, "candle_trim", 0.0)
        for i in range(int((z1 - z0) / 7)):
            z = z0 + 7 * (i + 0.5)
            block_box(p, a + 3.2, b - 3.2, -back, -back + 0.7, z - 0.4, z + 0.4, "candle", 0.0)
    block_box(p, x0, x1, -back, 0.0, z0, z0 + 2.0, "candle_trim", 0.4)


def facing(p, side, y=0.0):
    """The side wall on the right for 1 and on the left for -1, as something that looks toward +y."""
    return p.at((side * WALL, y, 0), rot=(0, 0, 90 * side))


# Decks and roofs -----------------------------------------------------------------------------------

def deck(p, x0, x1, y0, y1, tile=(18.0, 25.0), gone=0.012, paint="candle_deck"):
    """What is walked on. Its plates end at 0."""
    quad = [V(q.x, q.y, -0.4) for q in up(x0, x1, y0, y1, 0)]
    panels(p, quad, tile[1], tile[0], paint, h=0.4, gap=0.3, gone=gone, other="candle_dark", odds=0.09)


def inlay(p, x0, x1, y0, y1, paint="candle_trim", h=0.06):
    p.add(up(x0, x1, y0, y1, h), [(0, 1, 2, 3)], paint, solid=False)
    turn(p, V(0, 0, 1))


def guide(p, x, y0, y1, every=16.0, odds=0.8):
    """A line of lamps along the deck."""
    inlay(p, x - 1.3, x + 1.3, y0, y1)
    count = int((y1 - y0) / every)
    for i in range(count):
        y = y0 + (y1 - y0) * (i + 0.5) / count
        if p.rng.random() < odds:
            block_box(p, x - 0.35, x + 0.35, y - 3.4, y + 3.4, 0.0, 0.16, "candle_lit", 0.0)


def arch(p, y, sag=0.0):
    """One of the arches that carry the roof, with a knee at each wall."""
    for s in (1, -1):
        # The knee comes out of the wall over the heads of whoever flies.
        ring = lambda t: [V(s * (WALL + 2 - 74 * t ** 1.6), y + w, 112 + 40 * t + sag * t - d) for w, d in ((-2.6, 0), (2.6, 0), (2.6, -9 - 6 * t), (-2.6, -9 - 6 * t))]
        p.loft([ring(k / 6) for k in range(7)], "candle")
        p.beam((s * WALL, y, 118), (s * (WALL - 74), y, 152), 1.0, 7.0, "candle_trim", 0.2, up=(0, 1, 0))
    for z, h, paint in ((ROOF + 1.2, 2.4, "candle"), (ROOF + 17, 2.0, "candle_dark")):
        block_box(p, -WALL, WALL, y - 2.8, y + 2.8, z - h / 2, z + h / 2, paint, 0.35)
    count = 14
    for i in range(count):
        a, b = -WALL + 2 * WALL * i / count, -WALL + 2 * WALL * (i + 1) / count
        p.beam((a, y, ROOF + (2 if i % 2 else 16)), (b, y, ROOF + (16 if i % 2 else 2)), 1.6, 1.6, "candle_dark", 0.0)


def roof(p, y0, y1, whole=0.55):
    """Arches, stringers from one to the next, and the plates that are still there. The sky shows through the rest."""
    rng = p.rng
    count = round((y1 - y0) / PITCH)
    at = lambda i: min(max(y0 + (y1 - y0) * i / count, y0 + 3), y1 - 3)
    for i in range(count + 1):
        arch(p, at(i))
    lines = [-WALL + 2 * WALL * k / 8 for k in range(9)]
    for x in lines[1:-1]:
        block_box(p, x - 1.4, x + 1.4, y0, y1, ROOF + 2.2, ROOF + 7, "candle_dark", 0.3)
    for i in range(count):
        a, b = at(i) + 2.8, at(i + 1) - 2.8
        for x0, x1 in zip(lines, lines[1:]):
            edge = min(abs(x0), abs(x1)) > 100
            r = rng.random()
            if r < whole or edge and r < whole + 0.3:
                z = ROOF + 7.5
                panels(p, [V(x0, b, z), V(x1, b, z), V(x1, a, z), V(x0, a, z)], 12.0, 15.0, rng.choice(["candle", "candle", "candle_dark"]), h=0.7, gone=0.14)
                block_box(p, x0, x1, a, b, z + 0.4, z + 1.0, "candle_dark", 0.0)
            elif r > 0.86:
                # One that hangs by an edge.
                with p.at(((x0 + x1) / 2, a, ROOF + 6), rot=(-rng.uniform(25, 62), rng.uniform(-9, 9), 0)):
                    block_box(p, -(x1 - x0) / 2 + 2, (x1 - x0) / 2 - 2, 0, (b - a) * 0.8, 0, 0.9, "candle", 0.2)
                    block_box(p, -(x1 - x0) / 2 + 3, (x1 - x0) / 2 - 5, (b - a) * 0.8, (b - a) * 0.8 + 0.6, 0.1, 0.8, "candle_hot", 0.0)


def pendant(p, x, y, low, lit=True, tilt=0.0):
    """One of the long lamps that hang in the middle of a hall."""
    with p.at((x, y, ROOF), rot=(tilt, tilt * 0.6, 0)):
        for s in (1, -1):
            p.beam((s * 5, 0, 2), (s * 5, 0, low - ROOF + 1), 0.35, 0.35, "candle_dark", 0.0)
        block_box(p, -9, 9, -1.3, 1.3, low - ROOF, low - ROOF + 1.6, "candle_trim", 0.3)
        block_box(p, -8.2, 8.2, -0.9, 0.9, low - ROOF - 0.7, low - ROOF, "candle_lit" if lit else "recess", 0.0)


def pendants(p, y0, y1, spread=58.0):
    count = round((y1 - y0) / PITCH)
    for i in range(count):
        y = y0 + (y1 - y0) * (i + 0.5) / count
        for s in (1, -1):
            r = p.rng.random()
            if r < 0.8:
                pendant(p, s * spread, y, 128, r < 0.58, 0.0 if r < 0.62 else p.rng.uniform(-22, 22))


def cables(p, y0, y1, count):
    """What has come loose up there and hangs down."""
    rng = p.rng
    for _ in range(count):
        x, y = rng.uniform(-150, 150), rng.uniform(y0 + 12, y1 - 12)
        long, off = rng.uniform(16, 32), rng.uniform(-9, 9)
        p.pipe([(x, y, ROOF + 3), (x + off * 0.3, y + 1, ROOF - long * 0.5), (x + off, y - off * 0.4, ROOF - long)], rng.uniform(0.3, 0.6), "candle_dark", 6, steps=4)


# The four halls ------------------------------------------------------------------------------------

def boat(p, x, y, z, side):
    """A small boat on its cradle, bow toward the middle of the ship's length."""
    with p.at((x, y, z), scale=(1, side, 1)):
        ring = lambda yy, w, h, lift: [V(w * a, yy, lift + h * b) for a, b in ((1, 0.45), (0.72, 0.95), (0.25, 1.15), (-0.25, 1.15), (-0.72, 0.95), (-1, 0.45), (-0.6, 0), (0.6, 0))]
        rings = [ring(-23, 6.5, 9, 3.4), ring(-14, 9.5, 13, 1.6), ring(4, 9.5, 13, 1.4), ring(16, 6.5, 9, 2.2), ring(24, 1.6, 3, 4.2)]
        p.loft(rings, "candle")
        block_box(p, -9.8, 9.8, -16, -2, 6.6, 8.0, "candle_trim", 0.3)
        sheet_at = [V(5.0, 6, 14.6), V(-5.0, 6, 14.6), V(-3.6, 14.5, 11.6), V(3.6, 14.5, 11.6)]
        p.plate(sheet_at, "recess", 0.7, 0.0, 0.3)
        for s in (1, -1):
            p.lathe((s * 3.6, -21, 7.6), (s * 3.6, -27, 7.6), [(0, 1.8, "candle_dark"), (6, 2.7, "candle_trim"), (6, 2.2, "candle_trim"), (2, 1.2, "recess")], "candle_dark", 10)
            block_box(p, s * 5 - 0.8, s * 5 + 0.8, -12, 8, -0.2, 3, "candle_dark", 0.2)


def rack(p, y, side):
    """Two boats, one over the other. It fills its block: thirty deep, fifty-six long and fifty-eight high."""
    x = side * (WALL - 15)
    with p.at((x, y, 0)):
        for sx in (1, -1):
            for sy in (1, -1):
                block_box(p, sx * 13 - 2, sx * 13 + 2, sy * 26 - 2, sy * 26 + 2, 0, 58, "candle_dark", 0.4)
                block_box(p, sx * 13 - 2.2, sx * 13 + 2.2, sy * 26 - 2.2, sy * 26 + 2.2, 0, 3.5, "candle_trim", 0.3)
        for z in (0, 28):
            block_box(p, -15, 15, -28, 28, z, z + 2.6, "candle_dark", 0.4)
            block_box(p, -side * 15 - 0.2, -side * 15 + 0.2, -22, 22, z + 0.6, z + 1.7, "candle_lit" if p.rng.random() < 0.7 else "candle_trim", 0.0)
        block_box(p, -15, 15, -28, 28, 54.6, 57.6, "candle", 0.5)
        panels(p, up(-14, 14, -27, 27, 57.6), 13, 14, "candle_dark", h=0.4)
        p.beam((-side * 13, -26, 4), (-side * 13, 26, 27), 1.0, 1.0, "candle_dark", 0.0)
    for z in (2.6, 30.6):
        if p.rng.random() < 0.8:
            boat(p, x, y, z, 1)


# Where the ribs of the first hall stand, along y. The racks fill every other bay, and in three of those between them
# are the lifts.
QUAY = [-200, -164, -116, -68, -20, 28, 76, 124, 172, 200]
LIFTS = (2, 4, 6)


def boats():
    """Where people go aboard, or did: white, bright, and three floors of them on each side."""
    p = hall("hall_boats", 0)
    y0, y1 = span(0)
    deck(p, -WALL, WALL, y0, y1)
    levels = [(9, dark), (51, pale), (14, landing), (14, landing), (14, landing), (36, pale), (12, dark)]
    for s in (1, -1):
        guide(p, s * 44, y0 + 12, y1 - 6)
        guide(p, s * 118, y0 + 12, y1 - 24, 24.0, 0.9)
        # Ways to the boats, across.
        for y in QUAY[2:-2]:
            inlay(p, min(s * 46, s * 146), max(s * 46, s * 146), y - 1.0, y + 1.0)
        with facing(p, s):
            wall(p, y1 - y0, levels, at=sorted(s * y for y in QUAY), other={i: [(138, shafts), (12, dark)] for i in LIFTS})
    for y in (-90.0, 30.0, 140.0):
        p.mark((0, y, 40), (0, 0, -1), (0, 1, 0), 60, 60, "arrow")
    for z in (800, 704, 608, 512):
        for s in (1, -1):
            rack(p, -(z - middle(0)), s)
    # The great doors at the stern, which the fire is behind.
    with p.at((0, y0, 0)):
        count = 6
        for i in range(count):
            a, b = -WALL + 2 * WALL * i / count, -WALL + 2 * WALL * (i + 1) / count
            sheet(p, a, b, 0, ROOF, -3.0, "candle_hot")
            for k in range(4):
                z = ROOF * k / 4
                panels(p, out(a + 1.6, b - 1.6, z + 1.6, z + ROOF / 4 - 1.6, -1.6), 18, 28, p.rng.choice(["candle", "candle", "candle_dark"]), h=1.2, gone=0.2)
            block_box(p, a - 2.2, a + 2.2, -3, 0, 0, ROOF, "candle_dark", 0.5)
        block_box(p, -WALL, WALL, -3, 0, ROOF - 9, ROOF, "candle_trim", 0.5)
        for i in range(8):
            sign(p, -WALL + 45 * (i + 0.5), 9, 34, 8.5, "stripes")
    roof(p, y0, y1, 0.62)
    pendants(p, y0, y1)
    cables(p, y0, y1, 12)
    return finish(p)


BOXES = ["candle_box_a", "candle_box_b", "candle_box_c", "candle_box_d"]


def container(p, x0, x1, y0, y1, z0, z1, paint, sides=(1, 1), ends=(1, 1)):
    """A container that lies along x. `sides` and `ends` are the faces that anybody sees."""
    block_box(p, x0 + 0.3, x1 - 0.3, y0 + 0.45, y1 - 0.45, z0 + 0.15, z1 - 0.25, paint, 0.3)
    for y, seen, s in ((y0, sides[0], -1), (y1, sides[1], 1)):
        if not seen:
            continue
        count = round((x1 - x0) / 3.4)
        for i in range(count):
            x = x0 + 1.6 + (x1 - x0 - 3.2) * (i + 0.5) / count
            block_box(p, x - 0.75, x + 0.75, *sorted((y - s * 0.6, y - s * 0.05)), z0 + 1.5, z1 - 1.6, paint, 0.0)
        for z in (z0 + 0.8, z1 - 0.9):
            block_box(p, x0, x1, *sorted((y - s * 0.7, y)), z - 0.6, z + 0.6, "candle_dark", 0.0)
    for x, seen, s in ((x0, ends[0], -1), (x1, ends[1], 1)):
        if not seen:
            continue
        m = (y0 + y1) / 2
        for a, b in ((y0 + 0.9, m - 0.2), (m + 0.2, y1 - 0.9)):
            block_box(p, *sorted((x - s * 0.5, x - s * 0.05)), a, b, z0 + 1.2, z1 - 1.3, paint, 0.0)
        for y in (m - 2.4, m + 2.4):
            block_box(p, *sorted((x - s * 0.3, x + s * 0.1)), y - 0.16, y + 0.16, z0 + 0.8, z1 - 0.8, "steel", 0.0)
        for y in (y0 + 0.5, y1 - 0.5):
            block_box(p, *sorted((x - s * 0.6, x + s * 0.05)), y - 0.45, y + 0.45, z0, z1, "candle_dark", 0.0)


def stack(p, x, y):
    """Containers between four guides. The block is forty to each side and a hundred and twelve high."""
    rng = p.rng
    with p.at((x, y, 0)):
        for layer in range(8):
            z = 14 * layer
            with p.at(rot=(0, 0, 90 * (layer // 2 % 2))):
                for i in range(3):
                    a, b = -19.2 + 12.8 * i, -19.2 + 12.8 * (i + 1)
                    paint = BOXES[(layer // 2 + i + rng.randrange(2)) % 4]
                    container(p, -19.2, 19.2, a + 0.1, b - 0.1, z, z + 14, paint, (i == 0, i == 2))
                    if rng.random() < 0.1:
                        # What is in this one is on fire.
                        e = rng.choice([1, -1])
                        block_box(p, *sorted((e * 19.15, e * 19.5)), a + 2, b - 2, z + 2.4, z + rng.uniform(6, 11), "candle_hot", 0.0)
        for sx in (1, -1):
            for sy in (1, -1):
                block_box(p, sx * 19.3 - 0.7, sx * 19.3 + 0.7, sy * 19.3 - 0.7, sy * 19.3 + 0.7, 0, 112, "candle_dark", 0.2)
                block_box(p, sx * 19 - 1, sx * 19 + 1, sy * 19 - 1, sy * 19 + 1, 0, 6, "candle_trim", 0.2)
                block_box(p, sx * 19.3 - 0.9, sx * 19.3 + 0.9, sy * 19.3 - 0.9, sy * 19.3 + 0.9, 60, 63, "candle_lit" if rng.random() < 0.7 else "candle_trim", 0.0)


def shelves(p, x0, x1, z0, z1, back=15.0):
    """Containers in the wall, end on, and places where one was."""
    sheet(p, x0, x1, z0, z1, -back, "recess")
    columns, rows = max(1, round((x1 - x0) / 13.0)), max(1, round((z1 - z0) / 13.0))
    for row in range(rows):
        a, b = z0 + (z1 - z0) * row / rows, z0 + (z1 - z0) * (row + 1) / rows
        block_box(p, x0, x1, -back, -1.4, b - 1.0, b, "candle_dark", 0.0)
        for i in range(columns):
            c, d = x0 + (x1 - x0) * i / columns, x0 + (x1 - x0) * (i + 1) / columns
            block_box(p, d - 0.6, d + 0.2, -back, -1.6, a, b, "candle_dark", 0.0)
            r = p.rng.random()
            if r < 0.16:
                continue
            with p.at(rot=(0, 0, 90)):
                off = p.rng.choice([-2.2, -2.2, -3.0, -5.5])
                container(p, -back, off, -d + 0.8, -c - 0.4, a + 0.1, b - 1.2, p.rng.choice(BOXES), (0, 0), (0, 1))


def crane(p, y, high=134.0):
    """What moved them. One of its ends has come off its rail, and what it carried still hangs from it."""
    a, b = V(-WALL + 4, y - 9, high + 4), V(WALL - 10, y + 10, high - 17)
    ahead = (b - a).normalized()
    side = ahead.cross(V(0, 0, 1)).normalized()
    for s in (1, -1):
        p.beam(a + side * s * 7, b + side * s * 7, 3.4, 8.0, "candle_trim", 0.4, up=(0, 0, 1))
        for t in range(9):
            c = a.lerp(b, (t + 0.5) / 9) + side * s * 7
            p.beam(c - V(0, 0, 3.4), c + V(0, 0, 3.4), 4.2, 1.0, "candle_dark", 0.0)
    for t in range(12):
        c, d = a.lerp(b, t / 12), a.lerp(b, (t + 1) / 12)
        p.beam(c + side * 7 * (1 if t % 2 else -1), d - side * 7 * (1 if t % 2 else -1), 1.2, 1.2, "candle_dark", 0.0)
    for end in (a, b):
        p.beam(end - side * 11, end + side * 11, 7, 7, "candle_dark", 0.6)
    # The trolley, and the container on its last two ropes.
    c = a.lerp(b, 0.36)
    p.beam(c - side * 8, c + side * 8, 12, 9, "candle_dark", 0.6)
    p.beam(c - side * 9 + V(0, 0, -4), c + side * 9 + V(0, 0, -4), 2, 2, "candle_lit", 0.0)
    with p.at((c.x, c.y, c.z - 11.5), rot=(8, 13, 24)):
        container(p, -16, 16, -6, 6, -6, 6, "candle_box_a")
        for x, yy in ((-14, -5), (14, 5)):
            p.beam((x, yy, 6), (x * 0.4, yy * 0.6, 13), 0.4, 0.4, "candle_dark", 0.0)


def hold():
    """The hold: dark, and stacked to the roof with what will never arrive."""
    p = hall("hall_hold", 1)
    y0, y1 = span(1)
    deck(p, -WALL, WALL, y0, y1, (20.0, 20.0), 0.02, "candle_dark")
    for s in (1, -1):
        guide(p, s * 48, y0 + 6, y1 - 6)
        # Lanes, painted.
        inlay(p, s * 82 - 0.8, s * 82 + 0.8, y0 + 4, y1 - 4)
        inlay(p, s * 134 - 0.8, s * 134 + 0.8, y0 + 4, y1 - 4)
        with facing(p, s):
            wall(p, y1 - y0, [(9, dark), (50, shelves), (9, gallery), (24, [shelves, shelves, plant]), (9, gallery), (35, [plant, dark]), (14, dark)])
        for z in (380, 290, 190, 100):
            stack(p, s * 108, -(z - middle(1)))
        # The rails that the crane ran on.
        block_box(p, *sorted((s * WALL, s * (WALL - 5))), y0, y1, 123, 127, "candle_trim", 0.4)
        # Mains, high along the wall.
        for x, z, r in ((s * 150, 141, 6),):
            p.cyl((x, y0, z), (x, y1, z), r, "steel", 14, ch=0)
            for i in range(10):
                y = y0 + (y1 - y0) * (i + 0.5) / 10
                p.cyl((x, y - 1.4, z), (x, y + 1.4, z), r * 1.16, "candle_dark", 14)
    crane(p, -(176 - middle(1)))
    # Mains that burst under the deck: the mouths that the fire comes out of.
    body = TEXT.split("let places = [")[1].split("];")[0]
    for x, z, _ in re.findall(r"\((-?\d+), (-?\d+), (\d+)\)", body):
        with p.at((int(x), -(int(z) - middle(1)), 0)):
            p.lathe((0, 0, -0.4), (0, 0, 1), [(0.0, 19.6, "candle_trim"), (0.75, 19.2, "candle_trim"), (0.75, 16.6, "candle_trim"), (0.55, 16.4, "candle_hot"), (0.55, 0.2, "candle_hot")], "candle_trim", 28)
            for i in range(9):
                w = 16.4 * math.sin(math.acos((i - 4) / 4.6))
                block_box(p, -w, w, (i - 4) * 3.6 - 0.8, (i - 4) * 3.6 + 0.8, 0.0, 0.45, "candle_dark", 0.0)
    roof(p, y0, y1, 0.86)
    pendants(p, y0, y1, 40.0)
    cables(p, y0, y1, 16)
    return finish(p)


def turbine(p, x0, x1, z0, z1, back=9.0):
    """A drum that lies along the wall and turned once, with its light in the gaps between its rings."""
    m, r = (z0 + z1) / 2, (z1 - z0) * 0.47
    sheet(p, x0, x1, z0, z1, -back, "recess")
    long = x1 - x0
    k = min(r, back * 1.7)
    at = [(0.0, 0.62, "candle_dark"), (0.06, 0.9, "candle"), (0.24, 0.9, "candle"), (0.25, 0.8, "candle_core"), (0.29, 0.8, "candle_core"), (0.3, 1.0, "candle_trim"), (0.36, 1.0, "candle_trim"), (0.37, 0.9, "candle_dark"), (0.63, 0.9, "candle_dark"), (0.64, 1.0, "candle_trim"), (0.7, 1.0, "candle_trim"), (0.71, 0.8, "candle_core"), (0.75, 0.8, "candle_core"), (0.76, 0.9, "candle"), (0.94, 0.9, "candle"), (1.0, 0.62, "candle_dark")]
    with p.at((x0, -back * 0.55, m), scale=(1, k / r, 1)):
        p.lathe((0, 0, 0), (long, 0, 0), [(t * long, share * r, paint) for t, share, paint in at], "candle", 18)
    for z in (z0 + 1.5, z1 - 1.5):
        main(p, (x0, -2.2, z), (x1, -2.2, z), 1.1, "steel", 7)


def tubes(p, x0, x1, z0, z1, back=6.0):
    """The wall of the well: pipes from top to bottom, and in some of them what the ship lived on."""
    plant(p, x0, x1, z0, z1, back, 0.12)
    count = max(2, round((x1 - x0) / 9))
    for i in range(count):
        x = x0 + (x1 - x0) * (i + 0.5) / count
        lit = i % 2 == 0
        p.cyl((x, -1.9, z0), (x, -1.9, z1), 1.5 if lit else 2.1, "candle_core" if lit else "candle_trim", 8, ch=0)
        for t in (0.12, 0.5, 0.88):
            z = z0 + (z1 - z0) * t
            block_box(p, x - 2.8, x + 2.8, -4.6, 0.2, z - 1.2, z + 1.2, "candle_dark", 0.2)


def coil(p, y, wide=15.0):
    """One of the great rings that the engine hall stands in: it goes up out of the well at both walls and meets under
    the roof."""
    def at(t):
        """Where it is, from -1 at the bottom on one side to 1 at the bottom on the other, and which way is in."""
        s, t = (1 if t > 0 else -1), abs(t)
        if t > 0.62:
            return V(s * 191, y, 20 - (WELL - 4 - 20) / -0.38 * (t - 0.62)), V(-s, 0, 0)
        a = t / 0.62 * math.pi / 2
        x, z = 191 * math.sin(a) ** (2 / 2.6), 20 + 124 * max(math.cos(a), 0.0) ** (2 / 2.6)
        n = V(-(x / 191) ** 1.6 / 191, 0, -((z - 20) / 124) ** 1.6 / 124).normalized()
        return V(s * x, y, z), V(s * n.x, 0, n.z)
    steps = 44
    path = [at(-1 + 2 * k / steps) for k in range(steps + 1)]
    def band(w0, w1, d0, d1, paint, closed=True):
        rings = [[c + V(0, w0, 0) + n * d0, c + V(0, w1, 0) + n * d0, c + V(0, w1, 0) + n * d1, c + V(0, w0, 0) + n * d1] for c, n in path]
        p.loft(rings, paint)
    band(-wide / 2, wide / 2, -8, 4, "candle_dark")
    for s in (1, -1):
        band(*sorted((s * wide / 2 - s * 3.2, s * wide / 2)), -8, 7.5, "candle")
    band(-1.3, 1.3, 4, 5.2, "candle_core")
    # Windings.
    for k in range(steps * 2):
        t = (k + 0.5) / steps - 1
        c, n = at(t)
        ahead = n.cross(V(0, 1, 0))
        for s in (1, -1):
            m = c + V(0, s * 2.7, 0) + n * 4
            p.beam(m - n * 1, m + n * 1.7, 2.6, 2.2, "candle_trim", 0.0, up=V(0, 1, 0))


def well():
    p = hall("hall_well", 2)
    y0, y1 = span(2)
    # The ledges at both ends and the way down the middle hold.
    for a, b in ((y0, y0 + LEDGE), (y1 - LEDGE, y1)):
        deck(p, -WALL, WALL, a, b, (20.0, 20.0), 0.0)
    deck(p, -SPINE, SPINE, y0 + LEDGE, y1 - LEDGE, (15.0, 20.0), 0.0, "candle")
    for s in (1, -1):
        guide(p, s * (SPINE - 4), y0 + 4, y1 - 4, 12.0, 0.9)
        with facing(p, s):
            wall(p, y1 - y0, [(46, tubes), (10, dark), (9, dark), (44, turbine), (9, gallery), (26, turbine), (9, gallery), (43, [plant, dark]), (14, dark)], float(WELL))
        # What the loose plates lie on: a sill along the wall and one along the way.
        for x, side in ((s * SPINE, s), (s * WALL, -s)):
            block_box(p, min(x, x + side * 3), max(x, x + side * 3), y0 + LEDGE, y1 - LEDGE, -8.6, -6.2, "candle_trim", 0.3)
        with p.at((s * SPINE, 0, 0), rot=(0, 0, -90 * s)):
            long = y1 - y0 - 2 * LEDGE
            for i in range(9):
                x = -long / 2 + long * (i + 0.5) / 9
                tubes(p, x - long / 18 + 2, x + long / 18 - 2, WELL, -10, 5.0)
                block_box(p, x + long / 18 - 2, x + long / 18 + 2, -5, 0, WELL, -8, "candle_dark", 0.4)
    block_box(p, -SPINE + 5.2, SPINE - 5.2, y0 + LEDGE, y1 - LEDGE, WELL, -1.0, "recess", 0.0)
    # And the ends of the well, under the ledges.
    for y, turned in ((y0 + LEDGE, 0), (y1 - LEDGE, 180)):
        with p.at((0, y, 0), rot=(0, 0, turned)):
            for s in (1, -1):
                with p.at((s * (SPINE + WALL) / 2, 0, 0)):
                    wall(p, WALL - SPINE, [(36, tubes), (12, dark), (12, slats)], float(WELL), 0.0)
    for y in (-160.0, -80.0, 0.0, 80.0, 160.0):
        coil(p, y)
    # What they turned: a shaft from one end of the hall to the other.
    for a, b, r, paint in ((y0, y1, 6.0, "candle_dark"), *((y - 14, y + 14, 9.5, "candle") for y in (-120.0, -40.0, 40.0, 120.0)), *((y - 2, y + 2, 10.4, "candle_core") for y in (-120.0, -40.0, 40.0, 120.0))):
        p.cyl((0, a, 140), (0, b, 140), r, paint, 18, ch=0)
    roof(p, y0, y1, 0.62)
    cables(p, y0, y1, 14)
    return finish(p)


def bow_of(p, rings, h, paint, y=0.0, n=48):
    """A flat ring that stands upright and looks toward +y: its middle, from its inner to its outer radius."""
    (x, z), inner, outer = rings
    p.lathe((x, y - h, z), (x, y, z), [(0, inner), (0, outer), (h, outer), (h, inner)], paint, n, closed=True)


def great_window(p, half):
    """The end of the ship, all of it glass once. It is a wheel in a wall of uprights."""
    sill, top, center, radius = 12.0, float(ROOF), (0.0, 82.0), 62.0
    block_box(p, -half, half, -6, 0, 0, sill, "candle_dark", 0.6)
    block_box(p, -half, half, -4, 0.0, sill - 2.4, sill, "candle_trim", 0.4)
    block_box(p, -half, half, -6, 0, top - 7, top, "candle", 0.6)
    bow_of(p, (center, radius - 4, radius), 4.0, "candle")
    bow_of(p, (center, radius, radius + 1.6), 3.0, "candle_trim")
    bow_of(p, (center, 24, 26.5), 3.0, "candle_trim")
    bow_of(p, (center, 8, 11), 3.0, "candle_trim")
    for i in range(16):
        a = 2 * math.pi * (i + 0.5) / 16
        way = V(math.cos(a), 0, math.sin(a))
        c = V(center[0], -1.6, center[1])
        p.beam(c + way * 10, c + way * (radius - 3), 1.6 if i % 2 else 2.4, 2.4, "candle" if i % 2 else "candle_dark", 0.2, up=(0, 1, 0))
        b = 2 * math.pi * i / 16
        way = V(math.cos(b), 0, math.sin(b))
        bow_of(p, ((center[0] + way.x * 43, center[1] + way.z * 43), 6.8, 7.9), 2.0, "candle", n=16)
    # Uprights beside it, joined by pointed arches.
    x = radius + 6
    while x < half - 4:
        for s in (1, -1):
            block_box(p, s * x - 1.7, s * x + 1.7, -4.5, 0, sill, top - 6, "candle", 0.4)
            for z in (52, 96):
                block_box(p, s * x - 9 if s * x > 0 else s * x, s * x if s * x > 0 else s * x + 9, -3.0, -1.6, z - 0.7, z + 0.7, "candle_dark", 0.1)
            for t in (1, -1):
                p.beam((s * x, -2, top - 24), (s * x + t * 8.6, -2, top - 8), 1.5, 1.8, "candle_trim", 0.1, up=(0, 1, 0))
        x += 17.2


def bays(p, long):
    """The side of the last hall: ribs, and nothing but sky between them."""
    count = round(long / PITCH)
    pitch = long / count
    for i in range(count):
        x0, x1 = -long / 2 + pitch * i + 3, -long / 2 + pitch * (i + 1) - 3
        m = (x0 + x1) / 2
        dark(p, x0, x1, 0, 16, 1.4, 0.05)
        block_box(p, x0, x1, -7, 0, 16, 18.5, "candle_trim", 0.4)
        block_box(p, x0, x1, -5, 0, ROOF - 10, ROOF, "candle", 0.5)
        block_box(p, m - 0.9, m + 0.9, -4, -1, 18, ROOF - 34, "candle", 0.3)
        for s in (1, -1):
            for a, b in (((m, ROOF - 34), (m + s * pitch * 0.4, ROOF - 9)), ((m + s * pitch * 0.42, ROOF - 46), (m, ROOF - 12))):
                p.beam((a[0], -2.4, a[1]), (b[0], -2.4, b[1]), 1.5, 2.2, "candle_trim", 0.1, up=(0, 1, 0))
        for z in (58, 86):
            block_box(p, x0, x1, -3.4, -1.8, z - 0.6, z + 0.6, "candle_dark", 0.1)
    for i in range(count + 1):
        rib(p, max(-long / 2 + 3, min(long / 2 - 3, -long / 2 + pitch * i)), 0.0, float(ROOF), 7.0, 14.0)


def column(p, x, y, wide):
    """What stands in a corner of the last hall, all the way up."""
    h = wide / 2
    with p.at((x, y, 0)):
        block_box(p, -h, h, -h, h, 0, 14, "candle_dark", 1.2)
        block_box(p, -h + 1, h - 1, -h + 1, h - 1, 14, 18, "candle_trim", 0.8)
        n = 7
        for turned in (0, 90, 180, 270):
            with p.at(rot=(0, 0, turned)):
                for i in range(n):
                    a = -h + 3.5 + (wide - 7) * (i + 0.5) / n
                    p.cyl((a, h - 3.4, 18), (a, h - 3.4, ROOF - 14), 3.1, "candle", 10, ch=0)
        block_box(p, -h + 3, h - 3, -h + 3, h - 3, 14, ROOF - 10, "candle_dark", 0.4)
        for z in (52, 96):
            block_box(p, -h + 0.2, h - 0.2, -h + 0.2, h - 0.2, z, z + 3, "candle_trim", 0.6)
            block_box(p, -h, h, -h, h, z + 1.0, z + 1.8, "candle_lit", 0.0)
        block_box(p, -h, h, -h, h, ROOF - 14, ROOF, "candle_dark", 1.2)


def broken_ribs(p, y0, y1):
    """What held the glass over the last hall. It reaches in from both sides, and ends where it burned off."""
    rng = p.rng
    count = round((y1 - y0) / PITCH)
    for i in range(count + 1):
        y = min(max(y0 + (y1 - y0) * i / count, y0 + 4), y1 - 4)
        for s in (1, -1):
            far = rng.uniform(0.35, 0.86) if i % 3 else rng.uniform(0.75, 1.0)
            path = lambda t: V(s * (WALL - 6 - 165 * t), y, ROOF - 2 + 62 * math.sin(t * math.pi / 2))
            steps = 7
            rings = []
            for k in range(steps + 1):
                t = far * k / steps
                w, d = 3.4 - 1.2 * t, 7.5 - 3.5 * t
                c, ahead = path(t), (path(t + 0.02) - path(t)).normalized()
                side, over = V(0, 1, 0), ahead.cross(V(0, 1, 0))
                rings.append([c + side * w + over * d * 0.5, c - side * w + over * d * 0.5, c - side * w - over * d * 0.5, c + side * w - over * d * 0.5])
            p.loft(rings, "candle")
            c, ahead = path(far), (path(far + 0.02) - path(far)).normalized()
            p.beam(c - ahead * 1.5, c + ahead * rng.uniform(2, 5), 4.4, 3.2, "candle_hot", 0.3, up=(0, 1, 0))
            if i < count and rng.random() < 0.75:
                t = rng.uniform(0.1, far * 0.7)
                q = path(t)
                p.beam(q, (q.x, y + (y1 - y0) / count, q.z), 1.6, 2.2, "candle_dark", 0.2)


# The side of the last hall that comes off: so many pieces beside each other, and two over each other.
TORN = 10
SEAM_AT = 74.0


def jagged(p, a, b, paint, wide, deep, count, out_=6.0):
    """An edge where plates were torn apart, from a to b: what is left of them ends anywhere, and glows."""
    rng = p.rng
    along = (b - a) / count
    n = V(0, 1, 0)
    way = n.cross(along).normalized()
    for i in range(count):
        c = a + along * (i + 0.5)
        far = rng.uniform(0.15, 1.0) * out_
        p.beam(c - way * 1.5 + n * rng.uniform(-deep, 0), c + way * far + n * rng.uniform(-deep, 0), along.length * rng.uniform(0.5, 1.1), rng.uniform(0.6, wide), rng.choice([paint, "candle_dark", "steel"]), 0.0, up=(0, 1, 0))
        if rng.random() < 0.7:
            c += way * far + n * rng.uniform(-deep, 0)
            p.beam(c - way * 0.4, c + way * rng.uniform(0.3, 1.1), along.length * 0.5, 0.7, "candle_hot", 0.0, up=(0, 1, 0))


def relief(p, x0, x1, z0, z1):
    """Ivory plates round a wheel of brass, as tall as a house."""
    pale(p, x0, x1, z0, z1, 2.4, 0.0)
    m, h, r = (x0 + x1) / 2, (z0 + z1) / 2, min(x1 - x0, z1 - z0) * 0.44
    bow_of(p, ((m, h), r * 0.86, r), 1.8, "candle_trim", n=28)
    bow_of(p, ((m, h), r * 0.3, r * 0.42), 1.8, "candle_trim", n=18)
    for i in range(12):
        a = 2 * math.pi * i / 12
        way, c = V(math.cos(a), 0, math.sin(a)), V(m, -1.2, h)
        p.beam(c + way * r * 0.42, c + way * r * 0.86, 0.9, 1.2, "candle_trim", 0.0, up=(0, 1, 0))


def torn_side(name, seed, high):
    """A piece of that side, from its left rib to the next one, with its middle at the origin. It looks toward +y."""
    p = small(name, 56.0, seed)
    x0, x1, half = -17.0, 17.0, (ROOF - SEAM_AT if high else SEAM_AT) / 2
    low = SEAM_AT if high else 0.0
    with p.at((0, 0, -half - low)):
        if high:
            for z0, z1, what in ((SEAM_AT, 92.0, dark), (92.0, 101.0, gallery), (101.0, 138.0, pale), (138.0, 150.0, dark)):
                what(p, x0 + 2.6, x1 - 2.6, z0, z1)
        else:
            for z0, z1, what in ((0.0, 14.0, dark), (14.0, 46.0, relief), (46.0, 59.0, pale), (59.0, 68.0, gallery), (68.0, SEAM_AT, dark)):
                what(p, x0 + 2.6, x1 - 2.6, z0, z1)
        top, foot = (float(ROOF), SEAM_AT) if high else (SEAM_AT, 0.0)
        rib(p, x0, foot, top, 7.0, 12.0)
        for z in (foot + 3, (foot + top) / 2, top - 3):
            block_box(p, x0, x1, -9, -0.6, z - 1, z + 1, "candle_trim", 0.3)
        # Its back: frames, and the skin of the ship.
        block_box(p, x0 + 1, x1 - 1, -13.0, -9.6, foot + 2, top - 2, "candle_dark", 0.5)
        with p.at((0, -13.0, 0), rot=(0, 0, 180)):
            panels(p, out(x0 + 1.5, x1 - 1.5, foot + 3, top - 3, 0.0), 15.0, 17.0, "candle", h=1.0, gone=0.1, other="candle_dark")
        # And all round it, where it was torn off.
        corners = [V(x0, -4, foot), V(x1, -4, foot), V(x1, -4, top), V(x0, -4, top)]
        for i in range(4):
            a, b = corners[i], corners[(i + 1) % 4]
            jagged(p, b, a, "candle", 2.4, 8.0, 8 if i % 2 == 0 else 14)
    return finish(p)


def stumps(p, long):
    """What is left where that side was. As long as it is there, nobody sees any of this."""
    rng = p.rng
    x = float(WALL)
    with facing(p, 1):
        for a, b in ((V(-long / 2, -4, 0.5), V(long / 2, -4, 0.5)), (V(long / 2, -4, ROOF - 1.0), V(-long / 2, -4, ROOF - 1.0))):
            jagged(p, b, a, "candle_deck", 3.0, 8.0, 60, 9.0)
        for s in (1, -1):
            a, b = V(s * long / 2, -4, 0), V(s * long / 2, -4, ROOF)
            jagged(p, *((b, a) if s < 0 else (a, b)), "candle", 3.0, 9.0, 24, 9.0)
        # Three of its frames hold, bent.
        for x, top, lean in ((-68.0, 150.0, 0.0), (34.0, 58.0, 0.09), (102.0, 150.0, 0.0)):
            with p.at((x, -9, 0), rot=(math.degrees(lean) * 2, math.degrees(lean), 0)):
                block_box(p, -2.6, 2.6, -4.5, -3.4, 0, top, "candle", 0.4)
                block_box(p, -2.6, 2.6, 3.4, 4.5, 0, top, "candle", 0.4)
                for k in range(int(top / 8)):
                    p.beam((0, -3.6 if k % 2 else 3.6, k * 8), (0, 3.6 if k % 2 else -3.6, k * 8 + 8), 1.4, 1.4, "candle_dark", 0.0)
                if top < ROOF:
                    block_box(p, -2.0, 2.0, -4, 4, top, top + 1.6, "candle_hot", 0.0)
        # The deck went on for a bit, and there is a rail that somebody might have leaned on.
        for i in range(30):
            a = -long / 2 + long * (i + 0.5) / 30
            far = rng.uniform(4, 22)
            block_box(p, a - long / 62, a + long / 62, -far, 0.0, -2.0 - rng.random(), -0.2 - 0.3 * rng.random(), rng.choice(["candle_deck", "candle_dark"]), 0.0)
            block_box(p, a - 1.6, a + 1.6, -far - 0.8, -far, -1.8, -0.6, "candle_hot", 0.0)
            if rng.random() < 0.5:
                block_box(p, a - 0.5, a + 0.5, -rng.uniform(4, 11), -1.0, 0, rng.uniform(2, 13), "candle_dark", 0.0)


def window_hall():
    p = hall("hall_window")
    y0, y1 = span(3)
    deck(p, -WALL, WALL, y0, y1, (18.0, 22.0), 0.006, "candle_deck")
    # Rings of brass in the deck, round where it ends.
    at = -(-620 - middle(3))
    for r, w in ((40, 1.6), (84, 3.2), (90, 0.9), (150, 1.6)):
        p.lathe((0, at, 0), (0, at, 1), [(0.02, r + w), (0.1, r + w * 0.9), (0.1, r - w * 0.9), (0.02, r - w)], "candle_trim", 72)
        p.f = p.f[:-2]
        for names in (p.m, p.t, p.hold):
            del names[-2:]
    for i in range(16):
        a = 2 * math.pi * i / 16
        with p.at((0, at, 0), rot=(0, 0, math.degrees(a))):
            inlay(p, 42, 80, -0.9, 0.9)
            if i % 2 == 0:
                inlay(p, 92, 148, -0.7, 0.7)
            block_box(p, 86.2, 87.8, -5, 5, 0.0, 0.16, "candle_lit", 0.0)
    inside = 50
    with facing(p, -1):
        bays(p, y1 - y0 - 2 * inside)
    stumps(p, y1 - y0 - 2 * inside)
    for s in (1, -1):
        for y in (y0 + inside / 2, y1 - inside / 2):
            column(p, s * (WALL - inside / 2), y, inside)
    with p.at((0, y1, 0), rot=(0, 0, 180)):
        great_window(p, WALL - inside)
    # The top of the wall that stays, which can be seen from up there.
    block_box(p, -OUTSIDE, -WALL, y0, y1, ROOF - 3, ROOF, "candle_dark", 0.6)
    block_box(p, -OUTSIDE, -WALL, y0, y1, 0, 14, "candle_dark", 0.6)
    broken_ribs(p, y0, y1)
    return finish(p)


# What stands between the halls, and what comes down ----------------------------------------------------

def bulkhead(tone):
    """One side of a wall between two halls, with half of its doorway. There are two of it back to back, because each
    is painted like the hall that it looks into. The leaves of its gate are apart."""
    p = hall(f"bulkhead_{tone}", tone if tone < 3 else None)
    deep = (HALLS[0][1] - HALLS[1][0]) / 2
    deck(p, -WALL, WALL, 0, deep, (20.0, 10.0), 0.0, "candle_dark")
    for turned in (0,):
        with p.at(rot=(0, 0, turned)), p.at((0, deep, 0)):
            for s in (1, -1):
                with p.at((s * (WALL + DOOR + 14) / 2, 0, 0)):
                    wall(p, WALL - DOOR - 14, [(9, dark), (44, [pale, dark]), (9, gallery), (24, [plant, slats]), (9, gallery), (32, pale), (12, dark)])
                # A pier beside the door, with lamps in it, and one of brass inside that.
                block_box(p, s * (DOOR + 8.5) - 6, s * (DOOR + 8.5) + 6, -deep, 0.0, 0, ROOF, "candle", 0.9)
                block_box(p, s * (DOOR + 1.4) - 1.4, s * (DOOR + 1.4) + 1.4, -deep, 0.4, 0, LINTEL + 2.8, "candle_trim", 0.5)
                block_box(p, s * (DOOR + 8.5) - 0.7, s * (DOOR + 8.5) + 0.7, -0.2, 0.25, 12, 92, "candle_lit", 0.0)
            block_box(p, -DOOR, DOOR, -deep, 0.4, LINTEL, LINTEL + 2.8, "candle_trim", 0.5)
            block_box(p, -DOOR - 2, DOOR + 2, -deep, -1.4, LINTEL + 2.8, LINTEL + 10, "candle_dark", 0.4)
            sign(p, 0, LINTEL + 6.4, 26, 6.0, "stripes")
            # A wheel of brass over it.
            block_box(p, -DOOR - 2, DOOR + 2, -deep, -3.4, LINTEL + 10, ROOF, "candle_dark", 0.4)
            pale(p, -DOOR - 2, DOOR + 2, LINTEL + 10, ROOF, 2.6, 0.04)
            bow_of(p, ((0, 116), 22, 25), 2.6, "candle_trim")
            bow_of(p, ((0, 116), 8, 10), 2.6, "candle_trim")
            for i in range(12):
                a = 2 * math.pi * i / 12
                way = V(math.cos(a), 0, math.sin(a))
                c = V(0, -1.4, 116)
                p.beam(c + way * 9, c + way * 23, 1.6, 1.8, "candle_trim", 0.1, up=(0, 1, 0))
            sheet(p, -7, 7, 109, 123, -1.9, "candle_lit")
    for s in (1, -1):
        with p.at((s * DOOR, 0, 0), rot=(0, 0, 90 * s)):
            for z in (14, 34, 54):
                block_box(p, *sorted((0, s * (deep - 1.5))), -1, 0.0, z, z + 1.2, "candle_lit", 0.0)
    return finish(p)


def leaf():
    """The half of a gate that closes against its right edge."""
    p = small("leaf", 32.0)
    deep, wide, high = 5.0, DOOR / 2.0, float(LINTEL)
    block_box(p, -wide, wide, -deep + 1.2, deep - 1.2, 0, high, "candle_dark", 0.6)
    for turned in (0, 180):
        with p.at(rot=(0, 0, turned)), p.at((0, deep, 0)):
            panels(p, out(-wide + 0.6, wide - 0.6, 12, high - 0.6, -1.0), 19, 15, "candle", h=0.8, gone=0.05)
            sign(p, 0, 6, 40, 10, "stripes")
            for k in range(3):
                block_box(p, -wide, wide, -1.4, 0.0, 14 + 19 * k - 1, 14 + 19 * k + 1.4, "candle_trim", 0.3)
            block_box(p, -1.0, 1.0, -0.4, 0.1, 22, 60, "candle_lit", 0.0)
    return finish(p)


# The way in that the rival cuts for themselves through the first gate, from its foot on the left to its foot on the
# right, as x and z.
CUT = [(-13.0, 0.0), (-12.0, 20.0), (-7.0, 27.0), (0.0, 27.5), (8.0, 28.0), (13.0, 19.0), (13.5, 0.0)]


def pane(p, corners, deep, paint="candle"):
    """A piece of a gate between these corners, plated on both of its sides."""
    p.loft([[V(x, y, z) for x, z in corners] for y in (-deep + 1.0, deep - 1.0)], "candle_dark")
    for s in (1, -1):
        q = [V(x, s * (deep - 1.0), z) for x, z in corners]
        n = V(0, s, 0)
        if normal_of(q).dot(n) < 0:
            q.reverse()
        p.plate(q, paint, 0.9, 0.5, 0.2, n=n)


def rim(p, path):
    """The cut itself, which is still hot where it comes out on both sides."""
    for (x0, z0), (x1, z1) in zip(path, path[1:]):
        p.beam((x0, 0, z0), (x1, 0, z1), 0.6, 8.0, "candle_dark", 0.0, up=(0, 1, 0))
        for y in (-3.9, 3.9):
            p.beam((x0, y, z0), (x1, y, z1), 0.8, 1.5, "candle_hot", 0.0, up=(0, 1, 0))


def cut_leaf(side):
    """A half of the first gate, on the left for -1 and on the right for 1, with half of a way in cut out of it."""
    p = small("leaf_left" if side < 0 else "leaf_right", 32.0)
    deep, edge, high = 5.0, side * float(DOOR), float(LINTEL)
    path = CUT[:4] if side < 0 else list(reversed(CUT[3:]))
    with p.at((-side * DOOR / 2, 0, 0)):
        for (x0, z0), (x1, z1) in zip(path, path[1:]):
            if abs(z1 - z0) > 2:
                pane(p, [(edge, z0), (x0, z0), (x1, z1), (edge, z1)], deep)
        x, z = path[-2]
        for low, top in ((z, 48.0), (48.0, high)):
            corners = [(edge, low), (x, z), path[-1], (0, top), (edge, top)] if low < 40 else [(edge, low), (0, low), (0, top), (edge, top)]
            pane(p, corners, deep)
        # What is left of its bands and its lamp.
        for y in (-deep, deep):
            for z in (33.0, 52.0):
                block_box(p, *sorted((edge, side * 0.6)), *sorted((y, y * 0.76)), z - 1, z + 1.4, "candle_trim", 0.3)
            block_box(p, side * DOOR / 2 - 1, side * DOOR / 2 + 1, *sorted((y * 1.02, y * 0.9)), 34.6, 60, "candle_lit", 0.0)
        rim(p, path)
        for turned in (0, 180):
            with p.at(rot=(0, 0, turned)):
                s = side if turned == 0 else -side
                sign(p, s * 29, 6, 26, 7, "stripes")
                block_box(p, *sorted((s * 1.5, s * (DOOR - 1))), deep - 1.4, deep, 46.4, 49.6, "candle_trim", 0.3)
    return finish(p)


def slab():
    """What was cut out of it, with its middle fourteen metres up."""
    p = small("slab", 32.0)
    with p.at((0, 0, -14)):
        pane(p, [(x * 0.97, 0.4 + z * 0.97) for x, z in CUT if x != 0.0], 5.0)
        rim(p, [(x * 0.97, 0.4 + z * 0.97) for x, z in CUT])
        block_box(p, -9, 9, -5.0, 5.0, 12.6, 14.4, "candle_trim", 0.3)
    return finish(p)


def spark():
    """A metre of the line that the blade leaves. It is drawn out to as long as it has to be."""
    p = small("spark", 8.0)
    block_box(p, -0.5, 0.5, -0.5, 0.5, -0.5, 0.5, "candle_cut", 0.0)
    return finish(p)


def girder():
    """What falls out of the roof: sixty-four long, nine to each side, and torn off hot at both ends."""
    p = small("girder", 24.0)
    long, half = 64.0, 4.5
    for sy in (1, -1):
        for z0, z1 in ((0.0, 2.0), (7.0, 9.0)):
            block_box(p, -long / 2 + 1.5, long / 2 - 1.5, sy * 3.4 - 1.1, sy * 3.4 + 1.1, z0, z1, "candle", 0.25)
    count = 9
    for i in range(count):
        a, b = -long / 2 + 3 + (long - 6) * i / count, -long / 2 + 3 + (long - 6) * (i + 1) / count
        for sy in (1, -1):
            p.beam((a, sy * 3.4, 1 if i % 2 else 8), (b, sy * 3.4, 8 if i % 2 else 1), 1.1, 1.1, "candle_dark", 0.0)
        for z in (1.0, 8.0):
            p.beam((a, -3.4 if i % 2 else 3.4, z), (b, 3.4 if i % 2 else -3.4, z), 0.9, 0.9, "candle_dark", 0.0)
        if p.rng.random() < 0.55:
            panels(p, out(a + 0.4, b - 0.4, 1.6, 7.4, half - 1.0), 6, 7, "candle", h=0.7, gone=0.1)
        block_box(p, a - 0.8, a + 0.8, -half, half, 0.6, 8.4, "candle_dark", 0.2)
    block_box(p, -14, 14, -1.1, 1.1, 2.4, 3.4, "candle_trim", 0.2)
    for s in (1, -1):
        for _ in range(7):
            y, z = p.rng.uniform(-3.4, 3.4), p.rng.uniform(1, 8)
            p.beam((s * (long / 2 - 5), y, z), (s * (long / 2 + p.rng.uniform(-1.5, 0.6)), y + p.rng.uniform(-1, 1), z + p.rng.uniform(-0.9, 0.9)), 1.3, 1.1, "candle_hot", 0.0)
    return finish(p)


def plate(name, seed):
    """One of the loose plates over the well, fifty by sixty and six thick, with its top at 0."""
    p = small(name, 48.0, seed)
    w, d = 25.0, 30.0
    block_box(p, -w + 0.4, w - 0.4, -d + 0.4, d - 0.4, -2.4, -0.4, "candle_dark", 0.3)
    deck(p, -w + 0.4, w - 0.4, -d + 0.4, d - 0.4, (16.5, 20.0), 0.05 if seed else 0.0)
    for x in (-18, -6, 6, 18):
        block_box(p, x - 0.8, x + 0.8, -d + 1, d - 1, -6, -2.2, "candle_dark", 0.2)
    for y in (-28.4, 0, 28.4):
        block_box(p, -w + 1, w - 1, y - 0.8, y + 0.8, -5.6, -2.2, "candle", 0.2)
    for s in (1, -1):
        block_box(p, s * (w - 0.7) - 0.5, s * (w - 0.7) + 0.5, -d + 2, d - 2, -0.6, 0.02, "candle_trim", 0.0)
        for y in (-20, 20):
            block_box(p, s * (w - 3) - 0.5, s * (w - 3) + 0.5, y - 3, y + 3, -0.2, 0.12, "warning", 0.0)
    return finish(p)


# Who is still on board, and what they leave in --------------------------------------------------------

def cab():
    """A lift, seen from its open side: its floor is at 0 and it is full."""
    p = small("cab", 24.0)
    p.tone = 0
    w, d, h = 7.0, 7.0, 12.0
    block_box(p, -w, w, -d, d, 0, 1.0, "candle_trim", 0.3)
    block_box(p, -w, w, -d, d, h - 1.6, h, "candle_trim", 0.3)
    sheet(p, -w + 0.4, w - 0.4, 1, h - 1.6, -d + 0.6, "candle_room")
    for x in (-w + 0.4, w - 0.4, 0):
        block_box(p, x - 0.3, x + 0.3, d - 0.8, d - 0.2, 1, h - 1.6, "candle_dark", 0.0)
    block_box(p, -w + 1, w - 1, d - 1.2, d - 0.6, h - 2.1, h - 1.6, "candle_lit", 0.0)
    for i in range(16):
        person(p, -w + 1.2 + 0.78 * i, p.rng.uniform(d - 4.4, d - 1.4), 1.0, False)
    return finish(p)


def person(p, x, y, z, runs, high=2.3):
    """Somebody in a suit. They are seen from a hundred metres, so this is all of them that there is."""
    k = high * (1.0 if runs else p.rng.uniform(0.86, 1.04))
    with p.at((x, y, z), scale=(k, k, k)):
        if runs:
            # Toward +x, leaning into it. The legs are apart as far as they go.
            p.beam((0.0, 0, 0.46), (0.1, 0, 0.82), 0.24, 0.17, "candle_suit", 0.03, up=(0, 1, 0))
            block_box(p, 0.05, 0.2, -0.08, 0.08, 0.85, 1.0, "candle_box_d", 0.0)
            for s in (1, -1):
                p.beam((0.1, s * 0.15, 0.8), (0.1 + s * 0.2, s * 0.17, 0.52), 0.08, 0.08, "candle_suit", 0.0, up=(0, 1, 0))
                p.beam((0.0, s * 0.07, 0.5), (-s * 0.24, s * 0.07, 0.04), 0.1, 0.1, "candle_dark", 0.0, up=(0, 1, 0))
        else:
            block_box(p, -0.13, 0.13, -0.09, 0.09, 0.44, 0.84, "candle_suit", 0.0)
            block_box(p, -0.1, 0.1, -0.07, 0.07, 0.0, 0.44, "candle_dark", 0.0)
            block_box(p, -0.075, 0.075, -0.075, 0.075, 0.86, 1.0, "candle_box_d", 0.0)


def runner():
    p = small("runner", 8.0)
    person(p, 0, 0, 0, True)
    return finish(p)


def pod():
    """One of the boats on its way, with its engines lit."""
    p = small("pod", 24.0)
    boat(p, 0, 0, -8, 1)
    for s in (1, -1):
        p.cyl((s * 3.6, -26.8, -0.4), (s * 3.6, -27.4, -0.4), 2.0, "candle_lit", 12)
        block_box(p, s * 7 - 0.6, s * 7 + 0.6, 6, 7.4, 6.4, 7.0, "candle_lit", 0.0)
    return finish(p)


def escort():
    """The ship that kept this one company, six hundred metres from end to end. It is never seen from nearer than a
    mile: a long hull on two keels, a tower, and its engines."""
    p = small("escort", 90.0)
    ring = lambda y, w, top, low: [V(w * a, y, top * b if b > 0 else -low * b) for a, b in ((1, 0.2), (0.62, 1), (-0.62, 1), (-1, 0.2), (-0.8, -0.6), (-0.3, -1), (0.3, -1), (0.8, -0.6))]
    rings = [ring(y, w, t, -l) for y, w, t, l in ((-250, 34, 26, 26), (-190, 46, 34, 34), (-40, 48, 36, 40), (120, 38, 26, 30), (250, 20, 12, 16), (310, 4, 3, 5))]
    p.loft(rings, "candle_dark")
    for near, far in zip(rings, rings[1:]):
        count = max(1, round((far[0].y - near[0].y) / 60))
        for i in range(8):
            for k in range(count):
                q = [near[i].lerp(far[i], k / count), near[(i + 1) % 8].lerp(far[(i + 1) % 8], k / count), near[(i + 1) % 8].lerp(far[(i + 1) % 8], (k + 1) / count), near[i].lerp(far[i], (k + 1) / count)]
                n = normal_of(q)
                if n.dot(sum(q, V(0, 0, 0)) / 4 - V(0, (near[0].y + far[0].y) / 2, 0)) < 0:
                    q.reverse()
                p.plate(q, "candle" if (i + k) % 3 else "candle_dark", 1.6, 2.4, 0.5)
    for s in (1, -1):
        p.beam((s * 58, -280, -24), (s * 58, 60, -24), 20, 26, "candle", 2.0)
        p.beam((s * 58, -120, -22), (s * 30, -120, -10), 14, 40, "candle_dark", 1.0)
        p.beam((s * 58, -10, -22), (s * 30, -10, -10), 14, 30, "candle_dark", 1.0)
        p.cyl((s * 58, -280, -24), (s * 58, -300, -24), 9, "candle_dark", 14, r2=12)
        p.cyl((s * 58, -298, -24), (s * 58, -301, -24), 9.5, "candle_core", 14)
        for i in range(26):
            y = -180 + 13 * i
            if p.rng.random() < 0.75:
                block_box(p, *sorted((s * 40, s * 49)), y - 3, y + 3, 7, 9.5, "candle_lit", 0.0)
    for y, w, z0, z1 in ((-120, 24, 30, 74), (-112, 15, 74, 98), (-150, 10, 30, 90), (10, 14, 30, 48)):
        block_box(p, -w, w, y - w * 1.4, y + w * 1.4, z0, z1, "candle", 2.0)
        block_box(p, -w - 0.6, w + 0.6, y - w, y + w, z1 - 9, z1 - 6, "candle_lit", 0.0)
    p.cyl((0, -250, 2), (0, -274, 2), 18, "candle_dark", 18, r2=24)
    p.cyl((0, -271, 2), (0, -275, 2), 20, "candle_core", 18)
    return finish(p)


# The ship from outside ------------------------------------------------------------------------------
# It is only seen once the duel is over, from more than half a mile off, as it breaks into these three. So this is
# all silhouette, ribs and rows of windows.

# Half of the way round it, from the top to the keel: x and z.
AROUND = [(0, 214), (104, 208), (178, 178), (236, 112), (252, 22), (238, -62), (176, -124), (84, -158), (0, -166)]
# Which face of that is covered with what.
FACES = ["candle", "candle", "candle", "candle_dark", "candle", "candle_dark", "candle", "candle_dark"]


def skin(p, y0, y1, faces, at, burned=0.05):
    """The hull from y0 to y1. `at` gives the corners all round at one y, from the top on the right to the keel."""
    count = max(1, round((y1 - y0) / PITCH))
    for i in range(count):
        a, b = y0 + (y1 - y0) * i / count, y0 + (y1 - y0) * (i + 1) / count
        near, far = at(a), at(b)
        for s in (1, -1):
            for k in faces:
                q = [V(s * x, y, z) for (x, z), y in ((near[k], a), (near[k + 1], a), (far[k + 1], b), (far[k], b))]
                if s < 0:
                    q.reverse()
                if (q[0] - q[2]).length < 8 or min((q[0] - q[1]).length, (q[1] - q[2]).length) < 4:
                    p.add(q, [(0, 1, 2, 3)], "candle_dark", solid=False)
                    continue
                # Rows of windows along the flank, and plates everywhere else.
                panels(p, q if s > 0 else [q[1], q[2], q[3], q[0]], 26.0, 38.0, FACES[k], h=1.8, gap=1.0, gone=burned, other="candle_dark", odds=0.12)
                if k in (3, 4) or k == 2 and i % 2:
                    windows(p, q)


def windows(p, q):
    """Rows of windows in a plate of the hull, on five decks."""
    n = normal_of(q)
    if n.x * q[0].x < 0:
        n = -n
    along = V(0, 1, 0)
    down = (n.cross(along)).normalized()
    c = sum(q, V(0, 0, 0)) / 4
    for row in range(5):
        for i in range(9):
            if p.rng.random() < 0.45:
                continue
            m = c + down * (row - 2) * 9.5 + along * (i - 4) * 4 + n * 2.2
            quad = [m - along * 0.8 - down * 1.5, m + along * 0.8 - down * 1.5, m + along * 0.8 + down * 1.5, m - along * 0.8 + down * 1.5]
            p.add(quad, [(0, 1, 2, 3)], "candle_lit" if p.rng.random() < 0.8 else "candle_hot", solid=False)
            turn(p, n)


def hoop(p, y, at, faces, wide=7.0, proud=9.0, paint="candle"):
    """A rib that goes all the way round the hull and stands out from it."""
    ring = at(y)
    for s in (1, -1):
        for k in faces:
            (x0, z0), (x1, z1) = ring[k], ring[k + 1]
            p.beam((s * x0, y, z0), (s * x1, y, z1), proud * 2, wide, paint, 0.6, up=(0, 1, 0))
            if k in (2, 3, 4):
                p.beam((s * x0 * 1.012, y, z0), (s * x1 * 1.012, y, z1), proud * 2 + 2, wide * 0.3, "candle_trim", 0.3, up=(0, 1, 0))


def spire(p, x, y, z, wide, high):
    """A tower on its back, with a point on it, as on a church."""
    rng, h = p.rng, wide / 2
    with p.at((x, y, z)):
        for low, top, share in ((0, high * 0.42, 1.0), (high * 0.42, high * 0.68, 0.74), (high * 0.68, high * 0.8, 0.5)):
            r = h * share
            block_box(p, -r + 1.5, r - 1.5, -r + 1.5, r - 1.5, low, top, "candle_dark", 0.6)
            for turned in (0, 90, 180, 270):
                with p.at(rot=(0, 0, turned)):
                    for k in range(3):
                        a = -r + 2 * r * k / 2
                        block_box(p, a - 1.5, a + 1.5, r - 2.2, r + 0.8, low, top + 6, "candle", 0.4)
                    for k in range(4):
                        # Tall and narrow in the middle of each side, and rows of small ones beside them.
                        m = r * (-0.76 + 0.24 * k + (0.8 if k > 1 else 0.0))
                        for level in range(int((top - low) / 8)):
                            if rng.random() < 0.5:
                                sheet(p, m - 0.9, m + 0.9, low + 3 + 8 * level, low + 6.4 + 8 * level, r - 1.3, "candle_lit")
                    for m in (-r * 0.12, r * 0.12):
                        sheet(p, m - 0.6, m + 0.6, low + (top - low) * 0.15, low + (top - low) * 0.85, r - 1.2, "candle_lit" if rng.random() < 0.6 else "candle_hot")
            block_box(p, -r - 1, r + 1, -r - 1, r + 1, top - 2, top + 1, "candle_trim", 0.5)
        r = h * 0.44
        p.loft([[V(a * r * t, b * r * t, high * (0.8 + 0.2 * (1 - t))) for a, b in ((1, 1), (-1, 1), (-1, -1), (1, -1))] for t in (1.0, 0.45, 0.04)], "candle")
        main(p, (0, 0, high * 0.98), (0, 0, high * 1.12), 0.7, "candle_trim", 6)


def buttress(p, y, s, at):
    """A flying one: from the shoulder of the hull out to a pier that stands beside it."""
    x = 330
    p.beam((s * 150, y, 192), (s * x, y, 120), 9, 6, "candle", 0.5, up=(0, 1, 0))
    p.beam((s * 236, y, 30), (s * x, y, 60), 8, 6, "candle", 0.5, up=(0, 1, 0))
    p.beam((s * 214, y, -92), (s * x, y, -10), 7, 6, "candle_dark", 0.5, up=(0, 1, 0))
    block_box(p, s * x - 9, s * x + 9, y - 12, y + 12, -40, 150, "candle", 1.0)
    block_box(p, s * x - 10, s * x + 10, y - 13, y + 13, 112, 118, "candle_trim", 0.6)
    for z in (0, 32, 64):
        for w in (-6, 0, 6):
            block_box(p, s * x - 9.4, s * x + 9.4, y + w - 0.9, y + w + 0.9, z, z + 17, "candle_lit" if p.rng.random() < 0.7 else "recess", 0.0)
    with p.at((s * x, y, 150)):
        p.loft([[V(a * 9 * t, b * 12 * t, 62 * (1 - t)) for a, b in ((1, 1), (-1, 1), (-1, -1), (1, -1))] for t in (1.0, 0.5, 0.05)], "candle_dark")


def torn(p, y, way, ring, count=46):
    """Where it broke: girders and pipes that end in the air, and all of it glowing."""
    rng = p.rng
    pts = [V(s * x, y - way * 3, z) for s in (1, -1) for x, z in ring]
    c = V(0, y - way * 3, 20)
    order = [V(x, y - way * 3, z) for x, z in ring] + [V(-x, y - way * 3, z) for x, z in reversed(ring[1:-1])]
    p.add(order + [c], [(i, (i + 1) % len(order), len(order)) for i in range(len(order))], "recess", solid=False)
    for _ in range(count):
        at = c.lerp(rng.choice(pts), rng.uniform(0.15, 0.97))
        out_ = V(rng.uniform(-9, 9), way * rng.uniform(10, 52), rng.uniform(-9, 9))
        p.beam(at, at + out_, rng.uniform(4, 11), rng.uniform(3, 8), rng.choice(["candle_dark", "candle", "steel"]), 0.2)
        p.beam(at + out_ * 0.9, at + out_ * 1.04, 5, 5, "candle_hot", 0.0)
    for z in (-60, 0, 60, 120):
        block_box(p, -190, 190, y - way * 2 - 2, y - way * 2 + 2, z, z + rng.uniform(3, 14), "candle_hot", 0.0)


def whole(y):
    """The middle of the ship is as wide all along."""
    return AROUND


def stern():
    """The boats and the engines, and what drove it."""
    p = hall("hull_stern")
    y0, y1 = -1420.0, -430.0
    # It swells over the engines, and closes behind them.
    def at(y):
        t = min(max((y + 1420) / 420, 0.0), 1.0)
        k = 1.0 + 0.2 * math.sin(t * math.pi) - 0.16 * (1 - t) ** 2
        return [(x * k, 20 + (z - 20) * k) for x, z in AROUND]
    skin(p, y0, y1, range(8), at)
    for i in range(13):
        hoop(p, y0 + 10 + (y1 - y0 - 20) * i / 12, at, range(8), 9.0 if i % 3 else 16.0)
    for i in range(5):
        for s in (1, -1):
            buttress(p, -960 + 112 * i, s, at)
    for x, y, wide, high in ((0, -620, 62, 300), (0, -800, 46, 190), (52, -700, 30, 150), (-52, -700, 30, 150), (0, -1010, 74, 236), (66, -920, 28, 120), (-66, -920, 28, 120)):
        spire(p, x, y, 200, wide, high)
    # Seven engines, out for good but for what still burns in them.
    ring = [(0.0, 20.0)] + [(136 * math.cos(math.radians(60 * i + 30)), 20 + 122 * math.sin(math.radians(60 * i + 30))) for i in range(6)]
    back = at(y0)
    p.add([V(x, y0 + 2, z) for x, z in back] + [V(-x, y0 + 2, z) for x, z in reversed(back[1:-1])], [tuple(range(16))], "recess", solid=False)
    turn(p, V(0, -1, 0))
    for x, z in ring:
        p.lathe((x, y0 + 20, z), (x, y0 - 150, z), [(0, 40), (30, 46), (60, 38), (110, 54), (170, 62), (170, 58), (110, 48), (62, 30), (50, 0.5)], "candle_dark", 28)
        for d, r in ((62, 41), (108, 56), (166, 64)):
            p.lathe((x, y0 + 20 - d, z), (x, y0 + 14 - d, z), [(0, r - 3), (0, r), (6, r), (6, r - 3)], "candle_trim", 28, closed=True)
        p.lathe((x, y0 - 38, z), (x, y0 - 40, z), [(0, 29), (2, 0.5)], "candle_hot", 20)
    torn(p, y1, 1, AROUND)
    return finish(p)


def midship():
    """The engine hall's end and the well: the longest stretch of plain hull, and the tallest towers."""
    p = hall("hull_mid")
    y0, y1 = -430.0, 390.0
    skin(p, y0, y1, range(8), whole)
    for i in range(11):
        hoop(p, y0 + 10 + (y1 - y0 - 20) * i / 10, whole, range(8), 9.0 if i % 3 else 16.0)
    for i in range(6):
        for s in (1, -1):
            buttress(p, -350 + 130 * i, s, whole)
    for x, y, wide, high in ((0, -250, 84, 420), (0, -60, 54, 250), (62, -330, 32, 190), (-62, -330, 32, 190), (62, -170, 32, 210), (-62, -170, 32, 210), (0, 130, 44, 200), (0, 290, 36, 150), (48, 60, 24, 110), (-48, 60, 24, 110)):
        spire(p, x, y, 200, wide, high)
    torn(p, y0, -1, AROUND)
    torn(p, y1, 1, AROUND)
    return finish(p)


def bow():
    """What the last hall stands on, which is open to the sky: the lower half of the hull, and a prow ahead of the
    great window."""
    p = hall("hull_bow")
    y0, y1, end = 390.0, 850.0, 1380.0
    low = [(252, 0), (252, -6), (238, -62), (176, -124), (84, -158), (0, -166)]
    def at(y):
        t = min(max((y - y1) / (end - y1), 0.0), 1.0)
        k = (1 - t) ** 0.62
        return [(0, 0), (0, 0), (0, 0)] + [(x * k, z * (0.18 + 0.82 * k) - 26 * t) for x, z in low]
    skin(p, y0, end - 8, range(3, 8), at, 0.03)
    for i in range(12):
        hoop(p, y0 + 10 + (end - y0 - 60) * i / 11, at, range(4, 8), 8.0 if i % 3 else 14.0, 7.0)
    # The deck round the hall and ahead of it.
    count = 14
    for i in range(count):
        a, b = y1 + (end - 10 - y1) * i / count, y1 + (end - 10 - y1) * (i + 1) / count
        (xa, za), (xb, zb) = at(a)[3], at(b)[3]
        panels(p, [V(-xa, a, za), V(xa, a, za), V(xb, b, zb), V(-xb, b, zb)], 24.0, 30.0, "candle", h=1.6, gap=0.9, gone=0.03, other="candle_dark", odds=0.2)
    for s in (1, -1):
        block_box(p, min(s * OUTSIDE, s * 252), max(s * OUTSIDE, s * 252), y0, y1, -6, 0, "candle", 0.6)
        for i in range(4):
            y = 440 + 120 * i
            block_box(p, s * 236 - 8, s * 236 + 8, y - 10, y + 10, 0, 176, "candle", 1.0)
            p.beam((s * 232, y, 150), (s * 186, y, 128), 6, 5, "candle", 0.4, up=(0, 1, 0))
            block_box(p, s * 236 - 9, s * 236 + 9, y - 11, y + 11, 128, 134, "candle_trim", 0.6)
            with p.at((s * 236, y, 176)):
                p.loft([[V(a * 8 * t, b * 10 * t, 66 * (1 - t)) for a, b in ((1, 1), (-1, 1), (-1, -1), (1, -1))] for t in (1.0, 0.5, 0.05)], "candle_dark")
    # A bowsprit, with what it is held by.
    p.beam((0, end - 120, -20), (0, end + 230, 34), 16, 14, "candle", 1.0, taper=(0.3, 0.3))
    for s in (1, -1):
        p.beam((s * 60, end - 170, -16), (0, end + 90, 12), 4, 4, "candle_trim", 0.2)
    torn(p, y0, -1, [(x, min(z, 0)) for x, z in AROUND if z < 30] , 30)
    return finish(p)


def middle(index):
    return sum(HALLS[index]) / 2


def span(index):
    half = (HALLS[index][0] - HALLS[index][1]) / 2
    return -half, half


def hall(name, tone=None):
    """`tone` is the hall whose paint it has, or None for the ship's own, which the last hall has too."""
    p = Part(name, (0, 0, 0), None, 0)
    p.uv_size = 56.0
    p.tone = tone
    return p


def small(name, size, seed=0):
    p = Part(name, (0, 0, 0), None, seed)
    p.uv_size = size
    p.tone = None
    return p


def finish(p):
    """Leaves out what has no area: the points of cones, and the ends of what a chamfer has eaten."""
    p.finish()
    faces = []
    for i, face in enumerate(p.f):
        corners = [j for k, j in enumerate(face) if (p.v[j] - p.v[face[k - 1]]).length > 2e-3]
        if len(corners) >= 3 and area(p, corners) > 2e-5:
            faces.append((i, tuple(corners)))
    kept = {old: new for new, (old, _) in enumerate(faces)}
    p.edge = {kept[i] for i in p.edge if i in kept}
    p.uv = {kept[i]: uv for i, uv in p.uv.items() if i in kept}
    p.f = [corners for _, corners in faces]
    for name in ("m", "t", "hold"):
        old = getattr(p, name)
        setattr(p, name, [old[i] for i, _ in faces])
    if p.tone is not None:
        p.m = [SLOT.get(f"{SLOTS[slot]}@{p.tone}", slot) for slot in p.m]
    return p


def area(p, corners):
    a, *rest = (p.v[j] for j in corners)
    return sum(((b - a).cross(c - a) for b, c in zip(rest, rest[1:])), V(0, 0, 0)).length / 2


def build_parts():
    sides = [torn_side(f"side_{level}_{letter}", seed, level == "high") for level in ("low", "high") for seed, letter in enumerate("ab")]
    return [boats(), hold(), well(), window_hall(), *(bulkhead(tone) for tone in range(4)), leaf(), cut_leaf(-1), cut_leaf(1), slab(), spark(), girder(), plate("plate_a", 0), plate("plate_b", 1), stern(), midship(), bow(), *sides, cab(), runner(), pod(), escort()]


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        total += part.tris()
        low = [min(v[k] for v in part.v) for k in range(3)]
        high = [max(v[k] for v in part.v) for k in range(3)]
        print(f"{part.name:14} {part.tris():7}", *(f"{a:.0f}..{b:.0f}" for a, b in zip(low, high)))
    print("total", total)
