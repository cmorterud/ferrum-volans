"""The starship that the fight stands on while it flies: its deck, everything a fight collides
with, and the rest of it out to the bow and the engines.

As in arena.py, sizes are read from the simulation's source and every model fills its block. The
ship flies toward +y here, which is -z in the game. Its plates are long and lie along the way it
goes, its edges are drawn out, and it is lit: it is alive.
"""

import math
import re
from pathlib import Path

from arena import block_box, face_out, out, sides, up
from kit import Part, V, inset, normal_of, rect_ring

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/headlong.rs"
# The deck's tiles are this long, and as wide.
TILE = 125
# From the middle to the edge of play.
HALF = 1000


def blocks():
    text = SOURCE.read_text().split("HULL: &[Solid] = &[")[1].split("];")[0]
    found = set()
    for numbers in re.findall(r"block\(([^)]*)\)", text):
        _, _, wide, deep, bottom, top = (int(n) for n in numbers.split(","))
        found.add((wide, deep, top - bottom))
    return sorted(found)


def tile(p, quad, paint, h, gap, n):
    """A plate with sloping edges and no sides under them, which a gap this narrow would hide."""
    low = inset(quad, n, gap * 0.5)
    high = low and inset(low, n, min(0.3, gap))
    if not high:
        return None
    k = len(quad)
    high = [q + n * h for q in high]
    faces = [(i, (i + 1) % k, k + (i + 1) % k, k + i) for i in range(k)] + [tuple(range(k, 2 * k))]
    base = len(p.f)
    p.add(low + high, faces, paint)
    p.edge.update(range(base, base + k))
    if normal_of([p.v[i] for i in p.f[-1]]).dot(p.xf[-1].to_3x3() @ n) < 0:
        for i in range(base, len(p.f)):
            p.f[i] = tuple(reversed(p.f[i]))
    return high


class Far(Part):
    """A part that is only ever seen from hundreds of metres away: its plates are flat."""

    def plate(self, poly, mat, h=0.06, gap=0.03, c=0.022, tint=None, sink=0.02, n=None):
        n = n or normal_of(poly)
        q = inset(poly, n, gap * 0.55) if gap else poly
        if not q:
            return None
        q = [a + n * h for a in q]
        self.add(q, [tuple(range(len(q)))], mat, tint, solid=False)
        if normal_of([self.v[i] for i in self.f[-1]]).dot(self.xf[-1].to_3x3() @ n) < 0:
            self.f[-1] = tuple(reversed(self.f[-1]))
        return q


def strakes(p, quad, tall, long, paint, h=0.5, gap=0.3, other=None, odds=0.12):
    """Covers a face with rows of long plates. The rows run from the first corner to the second."""
    rng = p.rng
    a, b, c, d = quad
    n = normal_of(quad)
    rows = max(1, round((d - a).length / tall))
    for r in range(rows):
        v0, v1 = r / rows, (r + 1) / rows
        length = (b - a).length
        u = -rng.random() * long
        while u < length:
            u1 = u + long * rng.uniform(0.6, 1.5)
            if length - u1 < long * 0.25:
                u1 = length
            s, t = max(0.0, u / length), min(1.0, u1 / length)
            u = u1
            if t - s < 1e-3:
                continue
            at = lambda x, y: a.lerp(b, x).lerp(d.lerp(c, x), y)
            q = [at(s, v0), at(t, v0), at(t, v1), at(s, v1)]
            m = other if other and rng.random() < odds else paint
            top = tile(p, q, m, h * rng.choice([1, 1, 1, 0.8]), gap, n)
            if top and rng.random() < 0.1:
                inner = inset(top, n, min((top[1] - top[0]).length, (top[2] - top[1]).length) * 0.3)
                if inner:
                    p.plate(inner, "liner_dark", 0.12, 0, 0.05, n=n)


def band(p, half, y, z0, z1, every=14.0, dark=0.35):
    """A row of long windows on a face toward +y, set back behind a sill."""
    middle, tall = (z0 + z1) / 2, min(2.6, z1 - z0) / 2
    p.add(out(-half, half, z0, z1, y - 0.1), [(0, 1, 2, 3)], "liner_dark", solid=False)
    face_out(p)
    n = max(1, round(2 * half / every))
    for i in range(n):
        a, b = -half + 2 * half * i / n, -half + 2 * half * (i + 1) / n
        block_box(p, b - 0.5, b + 0.5, y - 0.4, y + 1.0, z0, z1, "liner", 0.12)
        if p.rng.random() < dark:
            continue
        p.add(out(a + 1.4, b - 1.4, middle - tall, middle + tall, y + 0.1), [(0, 1, 2, 3)], "liner_lit", solid=False)
        face_out(p)


def ribs(p, half, y, z0, z1):
    """A deep band of machinery on a face toward +y: ribs, pipes behind them, and some of it hot."""
    p.add(out(-half, half, z0, z1, y - 1.2), [(0, 1, 2, 3)], "recess", solid=False)
    face_out(p)
    for f in (0.28, 0.7):
        p.cyl((-half, y - 0.4, z0 + (z1 - z0) * f), (half, y - 0.4, z0 + (z1 - z0) * f), min(1.1, (z1 - z0) * 0.13), "steel", 8, ch=0)
    n = max(2, round(half / 4.5))
    for i in range(n + 1):
        x = -half + 2 * half * i / n
        block_box(p, x - 0.6, x + 0.6, y - 1.2, y + 1.3, z0, z1, "liner_dark", 0.2)
        if i < n and p.rng.random() < 0.3:
            block_box(p, x + 1.4, x + 2 * half / n - 1.4, y - 1.2, y - 0.2, z0 + 0.8, z1 - 0.8, "liner_heat", 0.1)


def lights(p, x0, x1, y0, y1, z, paint="liner_glow", wide=0.5):
    """A line of light let into something, flush with its face."""
    block_box(p, x0 - wide / 2, x1 + wide / 2, y0 - wide / 2, y1 + wide / 2, z - 0.35, z + 0.06, paint, 0.05)


def flat_top(p, w, d, h, cut):
    """A roof to land on, with its long plates along the ship and an edge of light."""
    e = 2.4 if cut < 5 else cut * 0.8
    if cut >= 5:
        # The long corners, which the rows of plates leave out.
        p.add([q + V(0, 0, -0.25) for q in outline(w, d, 2.6, cut, h)], [tuple(range(8))], "liner_deck", solid=False)
        if normal_of([p.v[i] for i in p.f[-1]]).z < 0:
            p.f[-1] = tuple(reversed(p.f[-1]))
    strakes(p, [V(w / 2 - e, -d / 2 + e, h - 0.5), V(w / 2 - e, d / 2 - e, h - 0.5), V(-w / 2 + e, d / 2 - e, h - 0.5), V(-w / 2 + e, -d / 2 + e, h - 0.5)],
            min(13, max(6, w / 5)), 34, "liner_deck", 0.45, 0.35, "liner", 0.12)
    for s in (1, -1):
        if d > 40:
            run = min(cut * 2.4, d * 0.3)
            lights(p, s * (w / 2 - 2.6), s * (w / 2 - 2.6), -d / 2 + run + 1, d / 2 - run - 1, h, wide=0.45)


def outline(w, d, i, cut, z):
    """A slice of something drawn out along the ship: its corners are cut off long, like a boat's."""
    a, b, run = w / 2 - i, d / 2 - i, min(cut * 2.4, d * 0.3)
    return [V(a - cut, b, z), V(cut - a, b, z), V(-a, b - run, z), V(-a, run - b, z), V(cut - a, -b, z), V(a - cut, -b, z), V(a, run - b, z), V(a, b - run, z)]


def skin(p, w, d, h, bands=(), stripe=None, cut=None, low="liner_dark", tall=9.0, lean=2.2):
    """The ship's outside: rows of long white plates over a dark skirt, corners cut off, windows in
    `bands`, given as (from, to, what is in them), and a painted stripe."""
    cut = cut or min(9.0, w * 0.16)
    skirt = min(7.0, h * 0.2)
    top = h - 0.5
    block_box(p, -w / 2 + 2.6, w / 2 - 2.6, -d / 2 + 2.6, d / 2 - 2.6, 0, h - 1, "recess", 0.1)
    levels = [(0.0, skirt, 1.8, 0.6, low)]
    marks = sorted([(a, b, what) for a, b, what in bands] + ([(*stripe, "liner_band")] if stripe else []))
    z = skirt
    for a, b, paint in marks:
        if a > z + 1.5:
            levels.append((z, a, 0.6, 0.6, "liner"))
        levels.append((a, b, 0.6, 0.6, paint))
        z = b
    shoulder = top - min(6.0, h * 0.16)
    if shoulder > z + 1.5:
        levels.append((z, shoulder, 0.6, 0.6, "liner"))
        z = shoulder
    levels.append((z, top, 0.6, lean, "liner"))
    for z0, z1, i0, i1, paint in levels:
        rings = [outline(w, d, i, cut, z) for i, z in ((i0, z0), (i1, z1))]
        if paint in (band, ribs):
            # Behind the plates over and under it.
            run = min(cut * 2.4, d * 0.3)
            for turn, far, width in sides(w, d):
                with p.at(rot=(0, 0, -turn)), p.at((0, far, 0)):
                    paint(p, width / 2 - (cut if turn in (0, 180) else run), -2.3, z0, z1)
            continue
        for i in range(8):
            q = [rings[0][i], rings[0][(i + 1) % 8], rings[1][(i + 1) % 8], rings[1][i]]
            mid = V(0, 0, (z0 + z1) / 2)
            if (sum(q, V(0, 0, 0)) / 4 - mid).dot(normal_of(q)) < 0:
                q = [q[1], q[0], q[3], q[2]]
            if (q[1] - q[0]).length < 1.0:
                continue
            strakes(p, q, tall, 44 if paint == "liner" else 24, paint, 0.6, 0.3, "liner_dark" if paint == "liner" else None, 0.03)
    # The rim that carries the roof.
    p.loft([outline(w, d, i, cut, z) for i, z in ((lean + 1, h - 1.4), (lean + 0.2, h - 0.2), (lean + 0.9, h - 0.1))], "liner_dark")
    flat_top(p, w, d, h, cut)


def tanks(p, w, d, h):
    """Great tanks that lie along the ship in a frame, with a deck over them. What it burns is in there."""
    columns, rows = max(1, round(w / 42)), max(1, round(h / 44))
    foot, roof = 3.0, 5.0
    wide, tall = (w - 3) / columns, (h - foot - roof) / rows
    block_box(p, -w / 2, w / 2, -d / 2, d / 2, 0, foot, "liner_dark", 0.6)
    block_box(p, -w / 2 + 6, w / 2 - 6, -d / 2 + 12, d / 2 - 12, foot, h - roof, "recess", 0.1)

    def ring(x, z, y, f):
        return [V(x + math.cos(t) * wide * 0.475 * f, y, z + math.sin(t) * tall * 0.475 * f) for t in (math.pi * i / 12 for i in range(24))]

    # Its ends are domes, and bands go round it.
    line = [(0.0, 0.3, "liner_dark"), (0.5, 0.52, "liner"), (3, 0.78, "liner"), (7, 0.93, "liner"), (13, 1.0, "liner_band"), (19, 1.0, "liner")]
    for i in range(columns):
        for j in range(rows):
            x, z = -w / 2 + 1.5 + wide * (i + 0.5), foot + tall * (j + 0.5)
            profile = [(1 - d / 2 + a, f, paint) for a, f, paint in line] + [(d / 2 - 1 - a, f, paint) for a, f, paint in reversed(line)]
            for (y0, f0, paint), (y1, f1, after) in zip(profile, profile[1:]):
                p.loft([ring(x, z, y0, f0), ring(x, z, y1, f1)], paint if y0 < 0 else after)
            for s in (1, -1):
                p.cyl((x, s * (d / 2 - 2.6), z), (x, s * (d / 2 - 0.4), z), min(wide, tall) * 0.12, "steel", 14)
    # The frame that holds them, which is as wide as what a mech runs into.
    n = max(2, round(d / 36))
    for i in range(n + 1):
        y = -d / 2 + 14 + (d - 28) * i / n
        for s in (1, -1):
            block_box(p, s * (w / 2 - 1.6) - 1.6, s * (w / 2 - 1.6) + 1.6, y - 2, y + 2, 0, h - 2, "liner", 0.5)
            if i % 2:
                block_box(p, s * (w / 2 - 0.2) - 0.2, s * (w / 2 - 0.2) + 0.2, y - 0.5, y + 0.5, 8, h - 12, "liner_glow", 0.05)
        for j in range(1, rows):
            block_box(p, -w / 2 + 1, w / 2 - 1, y - 1.4, y + 1.4, foot + tall * j - 1.2, foot + tall * j + 1.2, "liner_dark", 0.3)
    # Feed pipes along the long sides.
    for s in (1, -1):
        for j in range(rows):
            z = foot + tall * (j + 0.12)
            p.cyl((s * (w / 2 - 2.6), 10 - d / 2, z), (s * (w / 2 - 2.6), d / 2 - 10, z), 1.1, "steel", 10, ch=0)
    block_box(p, -w / 2, w / 2, -d / 2, d / 2, h - roof, h - 1.2, "liner_dark", 0.8)
    strakes(p, [V(w / 2 - 1, -d / 2 + 1, h - 1.3), V(w / 2 - 1, d / 2 - 1, h - 1.3), V(1 - w / 2, d / 2 - 1, h - 1.3), V(1 - w / 2, 1 - d / 2, h - 1.3)], 12, 34, "liner_deck", 1.2, 0.35, "liner", 0.12)


def works(p, w, d, h):
    """Everything on the hull that has no better name: stores, machinery, quarters."""
    rng = p.rng
    if h > 48 and d > 1.45 * w:
        tanks(p, w, d, h)
        return
    if h < 14:
        skin(p, w, d, h, tall=6, cut=4)
        for y in range(int(-d / 2) + 9, int(d / 2) - 6, 12):
            block_box(p, -w / 2 + 5, w / 2 - 5, y - 0.5, y + 0.5, h - 0.4, h + 0.3, "steel", 0.1)
        return
    bands, z = [], 0.0
    if h > 30:
        z = h * rng.uniform(0.3, 0.4)
        # Somebody lives in the highest of them. The rest is machinery.
        kinds = [ribs, band] if h > 105 else [ribs, ribs]
        bands.append((z, z + (5.0 if kinds[0] is band else min(11.0, h * 0.18)), kinds[0]))
        if h > 66:
            bands.append((h * 0.68, h * 0.68 + (5.0 if kinds[1] is band else h * 0.12), kinds[1]))
    stripe = (h * 0.86, h * 0.86 + min(5, h * 0.08)) if h > 40 else None
    if stripe and bands and stripe[0] < bands[-1][1] + 2:
        stripe = None
    skin(p, w, d, h, bands, stripe, tall=max(7.0, min(13.0, h / 9)))
    # Machinery in the skirt's long sides, and buttresses that part whatever wind there is.
    for s in (1, -1):
        n = max(1, int(d / 42))
        for i in range(n):
            y = -d / 2 + d * (i + 0.5) / n
            with p.at((s * (w / 2 - 0.9), y, 0)):
                p.loft([rect_ring(1.6, 1.6, 9, -9, 0.4, 0), rect_ring(1.6, 1.6, 7, -9, 0.4, h * 0.3), rect_ring(1.6, 1.6, -2, -9, 0.4, h * 0.62)], "liner_dark")
    if h > 100:
        # A spine of light up both narrow ends.
        for s in (1, -1):
            block_box(p, -3.2, 3.2, s * (d / 2 - 0.9) - 0.9, s * (d / 2 - 0.9) + 0.9, 8, h - 8, "liner_dark", 0.4)
            block_box(p, -0.6, 0.6, s * (d / 2 - 0.3) - 0.3, s * (d / 2 - 0.3) + 0.3, 12, h - 12, "liner_glow", 0.1)


def fin(p, w, d, h):
    """A blade that stands along the ship, thin at both ends."""
    def ring(z, less):
        a, b, y = w / 2 - less, 1.6, d / 2 - less
        return [V(b, y, z), V(-b, y, z), V(-a, y - 13, z), V(-a, 13 - y, z), V(-b, -y, z), V(b, -y, z), V(a, 13 - y, z), V(a, y - 13, z)]
    rings = [ring(0, 0.4), ring(4, 0), ring(h - 7, 0), ring(h - 0.4, 2.2)]
    p.loft(rings, "recess")
    for j, paint in enumerate(("liner_dark", "liner", "liner_band")):
        for i in range(8):
            q = [rings[j][i], rings[j][(i + 1) % 8], rings[j + 1][(i + 1) % 8], rings[j + 1][i]]
            if (sum(q, V(0, 0, 0)) / 4 - V(0, 0, h / 2)).dot(normal_of(q).to_2d().to_3d()) < 0:
                q = [q[1], q[0], q[3], q[2]]
            if (q[1] - q[0]).length > 2:
                strakes(p, q, 6, 22, paint, 0.35, 0.25, "liner_dark" if paint == "liner" else None)
    block_box(p, -w / 2 + 3.4, w / 2 - 3.4, 16 - d / 2, d / 2 - 16, h - 1, h, "liner_deck", 0.3)
    lights(p, 0, 0, 18 - d / 2, d / 2 - 18, h, wide=0.7)


def leg(p, w, d, h):
    """An upright of a hoop."""
    ring = lambda z, i: rect_ring(w - 2 * i, w - 2 * i, d / 2 - i, i - d / 2, 5, z)
    block_box(p, -w / 2 + 3, w / 2 - 3, -d / 2 + 3, d / 2 - 3, 0, h, "recess", 0.1)
    p.armor([ring(0, 0.4), ring(12, 0.4), ring(18, 1.8), ring(h - 22, 1.8), ring(h - 12, 0.4), ring(h, 0.4)], "liner", 16, 0.6, 0.3, calm=0.7, extra=0.12, caps=(None, "liner_dark"),
            mats={0: "liner", (0, 0): "liner_dark", (0, 4): "liner_dark", (0, 2): "liner_dark", (0, 6): "liner_dark", (4, 0): "liner_band", (4, 4): "liner_band"})
    for s in (1, -1):
        # Light runs up it on the sides that are seen from along the ship.
        y = s * (d / 2 - 0.6)
        block_box(p, -3.6, 3.6, y - 1.0, y + 0.5, 16, h - 16, "liner_dark", 0.3)
        for z in range(22, int(h) - 22, 9):
            block_box(p, -2.4, 2.4, y - 0.2, y + 0.6, z, z + 5.5, "liner_glow", 0.1)


def span(p, w, d, h):
    """The top of a hoop: a beam with lights under it."""
    block_box(p, -w / 2, w / 2, -d / 2 + 1.6, d / 2 - 1.6, 1.5, h - 1.5, "recess", 0.1)
    for s in (1, -1):
        y = s * (d / 2 - 0.8)
        q = [V(-s * w / 2, y, 3.2), V(s * w / 2, y, 3.2), V(s * w / 2, y, h - 3), V(-s * w / 2, y, h - 3)]
        q = [q[1], q[0], q[3], q[2]] if normal_of(q).y * s < 0 else q
        strakes(p, q, h, 40, "liner", 0.7, 0.4, "liner_band", 0.2)
        block_box(p, -w / 2, w / 2, y - 2.2, y + 0.8, 0, 3, "liner_dark", 0.4)
        block_box(p, -w / 2, w / 2, y - 2.2, y + 0.8, h - 2.8, h, "liner_dark", 0.4)
        block_box(p, -w / 2 + 2, w / 2 - 2, y + 0.2, y + 0.9, 1.1, 1.9, "liner_glow", 0.08)
    strakes(p, up(-w / 2, w / 2, 3.2 - d / 2, d / 2 - 3.2, h - 0.6), 10, 30, "liner_deck", 0.5, 0.3)
    for i in range(round(w / 15)):
        x = -w / 2 + 7.5 + i * 15
        block_box(p, x - 1.2, x + 1.2, -d / 2 + 3, d / 2 - 3, 0.1, 1.7, "steel", 0.1)
        if i % 2:
            block_box(p, x + 5, x + 9, -3, 3, 0.9, 1.4, "lamp", 0.1)


def walkway(p, w, d, h):
    """A bridge over a track."""
    block_box(p, -w / 2, w / 2, -d / 2 + 1.4, d / 2 - 1.4, 1.2, h - 0.6, "recess", 0.1)
    strakes(p, up(-w / 2, w / 2, 1.5 - d / 2, d / 2 - 1.5, h - 0.5), 8, 24, "liner_deck", 0.45, 0.3)
    for s in (1, -1):
        y = s * (d / 2 - 0.8)
        block_box(p, -w / 2, w / 2, y - 0.8, y + 0.8, 0, 2, "liner_dark", 0.3)
        block_box(p, -w / 2, w / 2, y - 0.8, y + 0.8, h - 1.8, h, "liner_band", 0.3)
        n = round(w / 10)
        for i in range(n):
            a, b = -w / 2 + w * i / n, -w / 2 + w * (i + 1) / n
            p.beam((a + 0.5, y, 1.5), (b - 0.5, y, h - 1.5), 0.9, 0.8, "steel", 0.1)
            block_box(p, b - 0.6, b + 0.6 if i < n - 1 else b, y - 0.6, y + 0.6, 1, h - 1, "liner", 0.15)
    for i in range(round(w / 18)):
        x = -w / 2 + 9 + i * 18
        block_box(p, x - 2, x + 2, -1, 1, 0.7, 1.3, "lamp", 0.1)


def radiator(p, w, d, h):
    """A sheet that glows with the heat of the engines, in a white frame."""
    block_box(p, -1.5, 1.5, -d / 2 + 3, d / 2 - 3, 0, h - 2.5, "recess", 0.1)
    n = round(d / 20)
    for i in range(n + 1):
        y = max(1.6 - d / 2, min(d / 2 - 1.6, -d / 2 + d * i / n))
        block_box(p, -w / 2, w / 2, y - 1.4, y + 1.4, 0, h, "liner", 0.5)
    block_box(p, -w / 2, w / 2, -d / 2, d / 2, h - 3.4, h, "liner", 0.8)
    block_box(p, -w / 2, w / 2, -d / 2, d / 2, 0, 5, "liner_dark", 0.8)
    for i in range(n):
        y0, y1 = -d / 2 + d * i / n + 1.6, -d / 2 + d * (i + 1) / n - 1.6
        for s in (1, -1):
            # Dark vanes, with the glow of the pipes between them.
            m = max(5, round(h / 7))
            for k in range(m):
                z0, z1 = 5.5 + (h - 9.5) * k / m, 5.5 + (h - 9.5) * (k + 1) / m
                block_box(p, s * 2.6 - 1.1, s * 2.6 + 1.1, y0, y1, z0 + 0.8, z1 - 0.8, "liner_dark", 0.12)
                block_box(p, s * 1.7 - 0.4, s * 1.7 + 0.4, y0, y1, z1 - 0.7, z1 + 0.4, "liner_heat", 0.06)


def beacon(p, w, d, h):
    """The two lights in the middle of the avenue: a wide foot, and the lamp that stands on it."""
    if w > 40:
        skin(p, w, d, h, stripe=(17, 21), cut=16, tall=7)
        for x in (-24, 24):
            for y in (-20, 20):
                p.cyl((x * 0.92, y * 0.9, h - 0.6), (x * 0.92, y * 0.9, h + 0.5), 2.6, "steel", 14)
        return
    r = w / 2
    p.lathe((0, 0, 0), (0, 0, h), [(0, r, "liner"), (4, r, "liner"), (5, r - 1.4, "liner_dark"), (7, r - 5, "liner_dark"), (8, r - 8, "liner_glow"), (h - 9, r - 8, "liner_glow"), (h - 8, r - 5, "liner_dark"),
                                   (h - 6, r - 1.2, "liner"), (h - 1, r - 1.2, "liner"), (h, r - 2.4, "liner_deck")], "liner", 28)
    for i in range(12):
        t = math.pi * i / 6
        with p.at(rot=(0, 0, math.degrees(t))):
            p.loft([rect_ring(2.2, 1.4, r - 0.3, r - 6, 0.3, 3), rect_ring(2.2, 1.4, r - 2.2, r - 7.2, 0.3, h * 0.5), rect_ring(2.2, 1.4, r - 0.8, r - 6, 0.3, h - 5)], "liner")
    # The corners of its block, which a mech bumps into.
    for x in (-1, 1):
        for y in (-1, 1):
            p.beam((x * (r - 2.4), y * (r - 2.4), 0), (x * (r - 2.4), y * (r - 2.4), h - 0.5), 3.4, 3.4, "liner_dark", 0.6)
            block_box(p, x * (r - 1.4) - 0.7, x * (r - 1.4) + 0.7, y * (r - 1.4) - 0.7, y * (r - 1.4) + 0.7, 5, h - 6, "liner_band", 0.2)


def hangar_wall(p, w, d, h):
    block_box(p, -w / 2 + 3, w / 2 - 3, -d / 2 + 1, d / 2 - 1, 0, h, "recess", 0.1)
    n = 6
    for s in (1, -1):
        with p.at(rot=(0, 0, 90 if s < 0 else -90)), p.at((0, w / 2 - 1.2, 0)):
            strakes(p, out(-d / 2 + 1, d / 2 - 1, 8, 24, 0), 8, 26, "liner", 0.7, 0.3, "liner_dark", 0.1)
            band(p, d / 2 - 5, -0.6, 26, 33, 10, 0.35)
            strakes(p, out(-d / 2 + 1, d / 2 - 1, 35, h, 0), 7, 30, "liner", 0.7, 0.3, "liner_dark", 0.1)
            strakes(p, out(-d / 2 + 1, d / 2 - 1, 0, 8, 0), 8, 14, "liner_dark", 0.6, 0.3)
            for i in range(n + 1):
                x = -d / 2 + 1.6 + (d - 3.2) * i / n
                block_box(p, x - 1.5, x + 1.5, -1.6, 1.2, 0, h, "liner_dark", 0.4)
                if i < n:
                    block_box(p, x + 5, x + 9, 0.3, 1.1, 24.6, 25.8, "lamp", 0.1)
    for s in (1, -1):
        block_box(p, -w / 2, w / 2, s * (d / 2 - 1.5) - 1.5, s * (d / 2 - 1.5) + 1.5, 0, h, "liner_band", 0.7)
        block_box(p, -1, 1, s * (d / 2) - 0.3, s * (d / 2) + 0.3, 5, h - 5, "liner_glow", 0.1)


def hangar_roof(p, w, d, h):
    block_box(p, -w / 2 + 2, w / 2 - 2, -d / 2 + 2, d / 2 - 2, 4, h - 0.8, "recess", 0.1)
    flat_top(p, w, d, h, 4)
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)), p.at((0, far, 0)):
            block_box(p, -width / 2, width / 2, -2.6, 0, h - 3, h, "liner_dark", 0.5)
            strakes(p, out(-width / 2 + 0.5, width / 2 - 0.5, 2.6, h - 3, -1.0), 9, 30, "liner", 0.8, 0.3, "liner_band", 0.2)
            block_box(p, -width / 2, width / 2, -2.6, -0.1, 0, 2.6, "liner_dark", 0.4)
            if turn in (0, 180):
                block_box(p, -width / 2 + 8, width / 2 - 8, -0.5, 0.2, 1.0, 1.7, "liner_glow", 0.08)
    # Beams, and lamps between them, over whoever flies through.
    n = 6
    for i in range(n + 1):
        y = -d / 2 + 2.5 + (d - 5) * i / n
        block_box(p, -w / 2 + 1, w / 2 - 1, y - 1, y + 1, 0, 4.4, "liner", 0.3)
        if i < n:
            for x in (-36, 0, 36):
                block_box(p, x - 6, x + 6, y + 5.5, y + 7.5, 3.0, 4.0, "lamp", 0.1)
    for x in (-52, -47, 20, 50):
        p.cyl((x, -d / 2 + 0.5, 3), (x, d / 2 - 0.5, 3), 1.1, "steel", 10, ch=0)


def drum(p, w, d, h):
    """A battery's turning part."""
    p.armor([rect_ring(w * 0.9, w * 0.9, d * 0.45, -d * 0.45, 15, 0), rect_ring(w, w, d / 2, -d / 2, 17, h * 0.22), rect_ring(w, w, d / 2, -d / 2, 17, h * 0.62), rect_ring(w * 0.86, w * 0.86, d * 0.42, -d * 0.42, 15, h - 0.6)],
            "liner", 15, 0.7, 0.35, calm=0.7, extra=0.15, caps=(None, "liner_dark"), mats={0: "liner_dark", (1, 0): "liner_dark", (1, 4): "liner_dark", (1, 2): "liner_band", (1, 6): "liner_band"})
    for y in (-1, 1):
        for x in (-16, 16):
            p.lathe((x, y * (d / 2 - 6), 14.5), (x, y * d / 2, 14.5), [(0, 9, "liner_dark"), (3, 9, "liner_dark"), (5.6, 7.5, "steel"), (6, 6, "recess")], "liner_dark", 20)
    for x in (-24, 24):
        p.cyl((x, 0, h - 1), (x, 0, h + 0.3), 5, "liner_dark", 20)


def barrel(p, w, d, h):
    r = h / 2
    L = d
    p.lathe((0, -L / 2, r), (0, L / 2, r), [(0, r, "liner_dark"), (14, r, "liner_dark"), (15, r * 0.86, "liner"), (40, r * 0.8, "liner"), (41, r * 0.95, "steel"), (44, r * 0.95, "steel"), (45, r * 0.7, "liner"),
            (L - 14, r * 0.64, "liner"), (L - 13, r * 0.95, "liner_band"), (L - 1, r * 0.95, "liner_band"), (L, r * 0.8, "steel"), (L - 0.5, r * 0.5, "recess"), (L - 5, r * 0.44, "liner_glow")], "liner", 22)
    for z in (0.1, 2 * r - 0.9):
        block_box(p, -0.9, 0.9, -L / 2 + 16, L / 2 - 14, z, z + 0.8, "liner_dark", 0.1)


def tower(p, w, d, h):
    """The two upper parts of the citadel. From the top one the ship is flown."""
    if w > 40:
        skin(p, w, d, h, bands=[(16, 20, band), (30, 40, ribs), (48, 52, band)], stripe=(62, 66), tall=8)
        for s in (1, -1):
            for x in (-15, 15):
                block_box(p, x - 1, x + 1, s * (d / 2 - 1) - 1, s * (d / 2 - 1) + 0.9, 6, 60, "liner_dark", 0.4)
        return
    ring = lambda z, i: rect_ring(w - 2 * i, w - 2 * i, d / 2 - i, i - d / 2, 8, z)
    block_box(p, -w / 2 + 6, w / 2 - 6, -d / 2 + 6, d / 2 - 6, 0, h - 1, "recess", 0.1)
    p.armor([ring(0, 0.6), ring(6, 0.6), ring(11, 3.4), ring(19, 3.4), ring(25, 0.6), ring(28, 0.6)], "liner", 13, 0.6, 0.3, calm=0.7, extra=0.15, caps=(None, None), mats={1: "liner_dark", 2: "liner_dark", 3: "liner_dark"})
    p.armor([ring(35.5, 0.6), ring(42, 0.6), ring(h - 0.6, 3)], "liner", 13, 0.6, 0.3, calm=0.7, extra=0.15, caps=("liner_dark", "liner_deck"), mats={(0, 0): "liner_band", (0, 4): "liner_band"})
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)), p.at((0, far, 0)):
            band(p, width / 2 - 7.4, -2.6, 28.4, 35.2, 8.0, 0.0)
    p.cyl((0, -8, h - 1), (0, -8, h + 40), 1.3, "liner", 12, r2=0.4)
    for z, r in ((h + 10, 9), (h + 20, 6.5), (h + 30, 4)):
        p.beam((-r, -8, z), (r, -8, z), 0.7, 0.7, "steel", 0.08)
        for s in (1, -1):
            p.cyl((s * r, -8, z - 2), (s * r, -8, z + 4), 0.3, "steel", 8)
    p.cyl((0, -8, h + 40), (0, -8, h + 42), 0.9, "lamp", 10)


def block(w, d, h):
    p = Part(f"liner_{w}x{d}x{h}", (0, 0, 0), None, 0)
    p.uv_size = 32.0
    if w == 10:
        radiator(p, w, d, h)
    elif w == 14:
        fin(p, w, d, h)
    elif w == 8:
        barrel(p, w, d, h)
    elif (w, d) == (20, 30):
        leg(p, w, d, h)
    elif d == 26:
        span(p, w, d, h)
    elif h == 8:
        walkway(p, w, d, h)
    elif w == 16:
        hangar_wall(p, w, d, h)
    elif w == 146:
        hangar_roof(p, w, d, h)
    elif (w, d) in ((64, 60), (34, 34)):
        beacon(p, w, d, h)
    elif (w, d) == (80, 80) and h == 30:
        drum(p, w, d, h)
    elif (w, d) in ((50, 90), (36, 50)) and h in (76, 48):
        tower(p, w, d, h)
    else:
        works(p, w, d, h)
    over = max(max(abs(v.x) for v in p.v) - w / 2, max(abs(v.y) for v in p.v) - d / 2)
    if over > 0.5:
        print(f"{p.name} stands {over:.2f} m out of its block")
    return p


# The deck -------------------------------------------------------------------------------------------


def deck(name, seed):
    """A tile of the hull underfoot: long plates with seams along the ship, flat at the top."""
    p = Part(name, (0, 0, 0), None, seed)
    p.uv_size = 32.0
    rng = p.rng
    t = TILE / 2
    p.add(up(-t, t, -t, t, -0.7), [(0, 1, 2, 3)], "recess", solid=False)
    if normal_of([p.v[i] for i in p.f[-1]]).z < 0:
        p.f[-1] = tuple(reversed(p.f[-1]))
    # Rows of different widths. The edges of the tile are always seams.
    edges = [-t]
    while edges[-1] < t - 20:
        edges.append(edges[-1] + rng.choice([9, 13, 13, 18]))
    edges.append(t)
    for k, (x0, x1) in enumerate(zip(edges, edges[1:])):
        paint = "liner_deck"
        if k % 5 == 3 and name == "deck_a":
            paint = "liner"
        quad = [V(x1, -t, -0.45), V(x1, t, -0.45), V(x0, t, -0.45), V(x0, -t, -0.45)]
        if name == "deck_b" and k in (2, 5):
            # Machinery behind a grille, too narrow for a mech's foot.
            for i in range(15):
                y = -t + TILE * i / 15
                block_box(p, x0 + 0.6, x1 - 0.6, y + 0.4, y + 3.4, -0.6, -0.06, "liner_dark", 0.1)
            block_box(p, x0 + 2, x0 + 2.8, -t, t, -0.6, -0.25, "steel", 0.05)
            continue
        strakes(p, quad, 40, 46, paint, 0.42, 0.35, "liner_dark", 0.1)
    if name == "deck_c":
        # A hatch, and the lights round it.
        for s in (1, -1):
            block_box(p, s * 13 - 11, s * 13 + 11, -18, 18, -0.4, 0.05, "liner_dark", 0.3)
            for y in (-23, 23):
                lights(p, -20, 20, y, y, 0.06, "lamp", 0.8)
        p.mark((0, 40, 10), (0, 0, -1), (0, 1, 0), 26, 13, "stripes")
    if name == "deck_b":
        p.mark((0, 10, 10), (0, 0, -1), (0, 1, 0), 16, 24, "arrow")
    p.finish()
    return p


def shoulder():
    """A length of the ship's side: a low wall where play ends, and the hull curving away below. The
    outside is toward +x and its inner edge is at the origin."""
    p = Part("shoulder", (0, 0, 0), None, 2)
    p.uv_size = 64.0
    long = TILE  # half its length
    line = [(0, -1), (0, 9), (3, 12), (12, 12), (15, 2), (90, -6), (170, -34), (232, -92), (262, -170), (262, -230), (246, -236), (246, -262), (262, -268), (236, -400), (150, -520)]
    paints = ["liner_dark", "liner_dark", "liner_band", "liner_dark", "liner_deck", "liner", "liner", "liner", "liner", "recess", None, "recess", "liner_dark", "liner_dark"]
    for (x0, z0), (x1, z1), paint in zip(line, line[1:], paints):
        quad = [V(x0, long, z0), V(x0, -long, z0), V(x1, -long, z1), V(x1, long, z1)]
        n = normal_of(quad)
        if paint is None:
            m = 50
            for i in range(m):
                y0, y1 = -long + 2 * long * i / m, -long + 2 * long * (i + 0.7) / m
                p.add([V(x0 + 0.2, y0, z0), V(x0 + 0.2, y1, z0), V(x1 + 0.2, y1, z1), V(x1 + 0.2, y0, z1)], [(0, 1, 2, 3)], "liner_lit" if p.rng.random() < 0.8 else "recess", solid=False)
                if normal_of([p.v[k] for k in p.f[-1]]).x < 0:
                    p.f[-1] = tuple(reversed(p.f[-1]))
            continue
        p.add([q - n * 0.4 for q in quad], [(0, 1, 2, 3)], "recess", solid=False)
        if normal_of([p.v[k] for k in p.f[-1]]).dot(n) < 0:
            p.f[-1] = tuple(reversed(p.f[-1]))
        if paint != "recess":
            strakes(p, quad, max(9, min(34, (quad[2] - quad[1]).length / 2)), 70, paint, 1.0 if z0 < 0 else 0.4, 0.5, "liner_dark", 0.1)
    for i in range(10):
        y = -long + 25 * i + 12
        block_box(p, 5, 10, y - 3, y + 3, 11.6, 12.5, "lamp", 0.2)
        block_box(p, -0.5, 0.4, y - 8, y + 8, 6.4, 7.2, "liner_glow", 0.1)
    # Ribs over the curve.
    for y in (-83, 0, 83):
        for (x0, z0), (x1, z1) in zip(line[5:9], line[6:10]):
            p.beam((x0, y, z0), (x1, y, z1), 9, 5, "liner_dark", 0.8, up=(0, 1, 0))
    return p


def slice(y, half, top, low, side=0.62):
    """A cross-section of the whole ship: a broad flat back, shoulders and a narrower belly."""
    h = top - low
    return [V(half * 0.8, y, top), V(-half * 0.8, y, top), V(-half, y, top - h * 0.26), V(-half, y, top - h * 0.5), V(-half * side, y, low), V(half * side, y, low), V(half, y, top - h * 0.5), V(half, y, top - h * 0.26)]


def bow():
    """All of the ship ahead of where play ends, which is at the origin. It sweeps up to the prow, so
    that it is seen from the deck."""
    p = Far("bow", (0, 0, 0), None, 3)
    p.uv_size = 64.0
    shape = [(0, 1262, 0, -520), (260, 1240, 6, -520), (620, 1120, 26, -500), (1050, 900, 66, -440), (1500, 650, 122, -340), (1950, 420, 190, -210), (2350, 220, 262, -60), (2620, 90, 316, 90), (2740, 26, 346, 200)]
    rings = [slice(*s) for s in shape]
    p.armor(rings, "liner", 120, 3.2, 1.8, calm=0.6, extra=0, caps=(None, "liner_dark"), mats={2: "liner", 6: "liner", 3: "liner_dark", 4: "liner_dark", 5: "liner_dark", 0: lambda u, v: "liner_deck" if 0.18 < u < 0.82 else "liner"})
    # Where play ends there is a low wall, a breakwater like the ones on a sea ship.
    block_box(p, -HALF - 14, HALF + 14, 0, 12, -2, 9, "liner_dark", 1.0)
    block_box(p, -HALF - 14, HALF + 14, 1, 9, 9, 12, "liner_band", 0.8)
    for i in range(40):
        x = -975 + 50 * i
        block_box(p, x - 3, x + 3, 3, 7, 11.7, 12.6, "lamp", 0.2)
        block_box(p, x - 16, x + 16, -0.5, 0.2, 6.4, 7.2, "liner_glow", 0.1)
    top = lambda y: next(a[2] + (b[2] - a[2]) * (y - a[0]) / (b[0] - a[0]) for a, b in zip(shape, shape[1:]) if y <= b[0])
    wide = lambda y: next(a[1] + (b[1] - a[1]) * (y - a[0]) / (b[0] - a[0]) for a, b in zip(shape, shape[1:]) if y <= b[0])
    # A crest down the middle, and lines of light that run to the prow.
    crest = [(150, 40, 22), (420, 54, 60), (900, 46, 74), (1500, 34, 60), (2100, 20, 44), (2560, 8, 24)]
    p.armor([[V(a * 0.45, y, top(y) + h), V(-a * 0.45, y, top(y) + h), V(-a * 0.7, y, top(y) + h * 0.8), V(-a, y, top(y) - 4), V(-a * 0.5, y, top(y) - 8), V(a * 0.5, y, top(y) - 8), V(a, y, top(y) - 4), V(a * 0.7, y, top(y) + h * 0.8)] for y, a, h in crest],
            "liner", 90, 2.0, 1.2, calm=0.6, extra=0, caps=("liner_dark", "liner_dark"), mats={1: "liner_band", 7: "liner_band"})
    for s in (1, -1):
        for f in (0.32, 0.62):
            line = [V(s * f * wide(y), y, top(y) + 3.4) for y in range(60, 2660, 200)]
            for a, b in zip(line, line[1:]):
                p.beam(a, b, 5, 2.5, "liner_glow", 0.2)
        # What parts the dust ahead: two tall vanes, each with a light at its root.
        for x, y0, tall, long in ((520, 420, 210, 300), (300, 1350, 170, 240)):
            z = top(y0 + long / 2)
            blade = lambda f, thick, a, b: [V(s * (x + f * 60) + thick, a, z + f * tall), V(s * (x + f * 60) - thick, a, z + f * tall), V(s * (x + f * 60) - thick * 1.6, (2 * a + b) / 3, z + f * tall), V(s * (x + f * 60) - thick * 1.6, (a + 2 * b) / 3, z + f * tall),
                                            V(s * (x + f * 60) - thick, b, z + f * tall), V(s * (x + f * 60) + thick, b, z + f * tall), V(s * (x + f * 60) + thick * 1.6, (a + 2 * b) / 3, z + f * tall), V(s * (x + f * 60) + thick * 1.6, (2 * a + b) / 3, z + f * tall)]
            p.armor([blade(-0.06, 13, y0, y0 + long), blade(0.12, 11, y0, y0 + long * 0.98), blade(0.8, 5, y0 - long * 0.42, y0 + long * 0.34), blade(1.0, 3, y0 - long * 0.5, y0 + long * 0.16)],
                    "liner", 60, 1.6, 0.9, calm=0.6, extra=0, caps=(None, "liner_dark"), mats={(0, i): "liner_dark" for i in range(8)} | {(2, i): "liner_band" for i in range(8)})
            p.beam((s * (x + 58), y0 - long * 0.4, z + tall * 0.99), (s * (x + 58), y0 + long * 0.14, z + tall * 0.99), 3, 3, "liner_glow", 0.3)
    # Blocks and domes on the foredeck, smaller toward the prow.
    for _ in range(70):
        y = p.rng.uniform(60, 2100)
        x = p.rng.choice([1, -1]) * p.rng.uniform(0.12, 0.72) * wide(y)
        if abs(x) < 80:
            continue
        w, d, h = p.rng.uniform(20, 60), p.rng.uniform(60, 170), p.rng.uniform(10, 38)
        with p.at((x, y, top(y) - 3)):
            p.armor([rect_ring(w, w, d / 2, -d / 2, 9, 0), rect_ring(w, w, d / 2, -d / 2, 9, h * 0.6), rect_ring(w * 0.8, w * 0.8, d * 0.42, -d * 0.42, 8, h)], "liner", 70, 1.2, 0.8, calm=0.8, extra=0, caps=(None, "liner_deck"), mats={0: p.rng.choice(["liner", "liner_lit", "liner_dark"])})
    return p


def stern():
    """All of it behind play: a cliff of decks, four engines longer than towers, and two tail fins. The
    end of play is at the origin and the ship goes on toward -y."""
    p = Far("stern", (0, 0, 0), None, 4)
    p.uv_size = 64.0
    p.armor([slice(0, 1262, 0, -520), slice(-500, 1262, 0, -520), slice(-1100, 1180, -40, -480), slice(-1500, 900, -110, -400)], "liner", 130, 3.2, 1.8, calm=0.6, extra=0, caps=(None, "liner_dark"), mats={3: "liner_dark", 4: "liner_dark", 5: "liner_dark"})
    block_box(p, -HALF - 14, HALF + 14, -12, 0, -2, 9, "liner_dark", 1.0)
    block_box(p, -HALF - 14, HALF + 14, -9, -1, 9, 12, "liner_band", 0.8)
    for i in range(40):
        x = -975 + 50 * i
        block_box(p, x - 3, x + 3, -7, -3, 11.7, 12.6, "lamp", 0.2)
        block_box(p, x - 16, x + 16, -0.2, 0.5, 6.4, 7.2, "liner_glow", 0.1)
    # The cliff, in steps, with a gap down the middle.
    for s in (1, -1):
        for x0, x1, y0, y1, h in ((120, 960, -70, -420, 74), (170, 860, -150, -420, 140), (240, 560, -230, -420, 214)):
            with p.at((s * (x0 + x1) / 2, (y0 + y1) / 2, -2)):
                w, d = x1 - x0, y0 - y1
                ring = lambda i, z: rect_ring(w - 2 * i, w - 2 * i, d / 2 - i, i - d / 2, 24, z)
                p.armor([ring(0, 0), ring(0, h * 0.5), ring(5, h * 0.52), ring(5, h * 0.62), ring(0, h * 0.64), ring(0, h - 8), ring(7, h)], "liner", 74, 2, 1.2, calm=0.7, extra=0.02, caps=(None, "liner_deck"),
                        mats={0: "liner", 2: "liner_lit", 1: "liner_dark", 3: "liner_dark", 5: "liner_band"})
        # Radiators in front of it, hot.
        for i in range(12):
            x = s * (190 + i * 62)
            block_box(p, x - 3, x + 3, -66, -20, -2, 60, "liner", 1.2)
            for k in range(6):
                block_box(p, x - 4, x + 4, -62, -24, 6 + k * 9, 9 + k * 9, "liner_heat", 0.3)
        for x, z, r in ((250, 190, 170), (690, 130, 190)):
            y = -400
            p.lathe((s * x, y, z), (s * x, y - 1500, z), [(0, r * 0.06, "liner_dark"), (18, r * 0.3, "liner_dark"), (60, r * 0.44, "steel"), (92, r * 0.5, "recess"), (92, r * 0.74, "liner_glow"), (84, r * 0.77, "liner_dark"), (20, r * 0.82, "liner"), (110, r, "liner"), (170, r * 1.03, "liner"), (172, r * 0.96, "liner_heat"), (196, r * 0.96, "liner_heat"), (198, r * 1.04, "liner_band"), (260, r * 1.05, "liner"),
                    (560, r * 1.06, "liner"), (562, r * 0.97, "liner_heat"), (600, r * 0.97, "liner_heat"), (602, r * 1.05, "liner"), (960, r * 0.96, "liner_dark"), (1010, r * 0.8, "liner_dark"), (1020, r * 0.84, "steel"), (1500, r * 1.12, "burnt"), (1490, r * 1.05, "liner_glow"), (1040, r * 0.6, "liner_glow")], "liner", 40)
            for i in range(10):
                t = 2 * math.pi * i / 10
                c, q = math.cos(t), math.sin(t)
                p.beam((s * x + c * r * 1.06, y - 210, z + q * r * 1.06), (s * x + c * r * 1.06, y - 940, z + q * r * 1.06), 16, 10, "liner_dark", 1.5, up=(c, 0, q))
        # Tail fins, leaning out.
        root, tip = V(s * 470, 0, 210), V(s * 640, 0, 720)
        ring = lambda f, a, b, thick: [root.lerp(tip, f) + V(x, y, 0) for x, y in ((thick, a), (-thick, a), (-thick * 1.7, a * 0.7 + b * 0.3), (-thick * 1.7, a * 0.3 + b * 0.7), (-thick, b), (thick, b), (thick * 1.7, a * 0.3 + b * 0.7), (thick * 1.7, a * 0.7 + b * 0.3))]
        p.armor([ring(0, -330, -1150, 16), ring(0.2, -400, -1140, 14), ring(0.82, -760, -1180, 7), ring(1, -860, -1200, 4)], "liner", 80, 2, 1.1, calm=0.6, extra=0, caps=(None, "liner_dark"), mats={(2, i): "liner_band" for i in range(8)} | {(0, i): "liner_dark" for i in range(8)})
        p.beam(root.lerp(tip, 0.2) + V(0, -396, 0), root.lerp(tip, 1) + V(0, -856, 0), 6, 6, "liner_glow", 0.5)
    # Between them, a bridge with a great lit hall.
    with p.at((0, -330, 0)):
        p.armor([rect_ring(250, 250, 70, -70, 20, 120), rect_ring(250, 250, 70, -70, 20, 150), rect_ring(236, 236, 64, -64, 18, 152), rect_ring(236, 236, 64, -64, 18, 172), rect_ring(250, 250, 70, -70, 20, 174), rect_ring(230, 230, 60, -60, 20, 206)], "liner", 60, 1.6, 1, calm=0.6, extra=0, caps=("liner_dark", "liner_deck"), mats={2: "liner"} | {(2, i): "liner_lit" for i in range(8)} | {(4, 0): "liner_band"})
    return p


def track():
    """The bed of a cargo track, 40 m across and one tile long. What runs along it is a shader's."""
    p = Part("track", (0, 0, 0), None, 5)
    p.uv_size = 32.0
    t = TILE / 2
    for s in (1, -1):
        block_box(p, s * 19 - 1, s * 19 + 1, -t, t, -0.5, 0.5, "liner", 0.2)
        block_box(p, s * 21 - 0.6, s * 21 + 0.6, -t, t, -0.5, 0.3, "liner_dark", 0.2)
        for i in range(5):
            y = -t + TILE * (i + 0.5) / 5
            block_box(p, s * 19 - 1.6, s * 19 + 1.6, y - 1.6, y + 1.6, -0.5, 0.9, "liner_dark", 0.3)
    for i in range(10):
        y = -t + TILE * (i + 0.5) / 10
        block_box(p, -18, 18, y - 0.7, y + 0.7, -0.4, 0.16, "steel", 0.1)
    return p


def build_parts():
    whole = [deck("deck_a", 1), deck("deck_b", 2), deck("deck_c", 3), track(), shoulder(), bow(), stern()]
    names = {"deck_a": "liner_deck_a", "deck_b": "liner_deck_b", "deck_c": "liner_deck_c", "bow": "liner_bow", "stern": "liner_stern", "shoulder": "liner_shoulder", "track": "liner_track"}
    for p in whole:
        p.name = names[p.name]
    return [block(*b) for b in blocks()] + whole


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        total += part.tris()
        print(part.name, part.tris())
    print("total", total)
