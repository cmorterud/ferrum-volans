"""The city in the drum: the buildings a fight collides with, the streets between them, the hole in
the middle, and what stands outside the arena.

As in arena.py, sizes are read from the simulation's source and every model fills its block. The
windows are 4 m wide and storeys are 4 m high everywhere, which is what gives the city its scale.
"""

import math
import re
from pathlib import Path

import arena
import drum_land as land
from arena import block_box, face_out, out, sides, up
from kit import SLOT, Part, V, rect_ring

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/drum.rs"
FLOOR = 4.0
# How far the glass is set back from the block's faces.
DEEP = 1.2
# The hole's own size, and where the ground round it begins.
HOLE, CRUST = 84.0, 92.0
HALF = 1000.0


def blocks():
    """Every block of the near side, as it stands in the game: x, z, wide, deep, bottom, top."""
    text = SOURCE.read_text().split("CITY: &[Solid] = &[")[1].split("];")[0]
    return [tuple(int(n) for n in numbers.split(",")) for numbers in re.findall(r"block\(([^)]*)\)", text)]


def sizes():
    """Every different size of block, and whether something stands on it, or it hangs in the air."""
    all_of_them, found = blocks(), {}
    for x, z, wide, deep, bottom, top in all_of_them:
        under = any(b[4] == top and abs(b[0] - x) < 30 and abs(b[1] - z) < 30 for b in all_of_them)
        stands = bottom == 0 or any(b[5] == bottom for b in all_of_them)
        was = found.get((wide, deep, top - bottom), (True, False))
        found[wide, deep, top - bottom] = (was[0] and under, was[1] or not stands)
    return [(*size, *how) for size, how in sorted(found.items())]


def quad(p, corners, mat):
    """One flat face that looks along +y."""
    p.add(corners, [(0, 1, 2, 3)], mat, solid=False)
    face_out(p)


def lie(p, x0, x1, y0, y1, z, mat, uv=None):
    """One flat face that looks up."""
    p.add(up(x0, x1, y0, y1, z), [(0, 1, 2, 3)], mat, solid=False)
    f = [p.v[i] for i in p.f[-1]]
    if (f[1] - f[0]).cross(f[2] - f[0]).z < 0:
        p.f[-1] = tuple(reversed(p.f[-1]))
        uv = uv and list(reversed(uv))
    if uv:
        p.uv[len(p.f) - 1] = uv


def ledge(p, half, z0, z1, mat, back=DEEP, front=0.0):
    """A band along a wall: its front, its top and its underside."""
    a, b = -half, half
    v = [V(a, -back, z0), V(b, -back, z0), V(b, -front, z0), V(a, -front, z0), V(a, -back, z1), V(b, -back, z1), V(b, -front, z1), V(a, -front, z1)]
    p.add(v, [(0, 1, 2, 3), (7, 6, 5, 4), (3, 2, 6, 7)], mat, solid=False)
    # An open shape can come out inside out: its front has to look along +y.
    from kit import normal_of
    want = p.xf[-1].to_3x3() @ V(0, 1, 0)
    if normal_of([p.v[i] for i in p.f[-1]]).dot(want) < 0:
        for i in range(len(p.f) - 3, len(p.f)):
            p.f[i] = tuple(reversed(p.f[i]))


def pier(p, x, wide, z0, z1, mat, back=DEEP, front=0.0):
    """An upright on a wall: its front and both sides."""
    a, b = x - wide / 2, x + wide / 2
    v = [V(a, -back, z0), V(a, -front, z0), V(b, -front, z0), V(b, -back, z0), V(a, -back, z1), V(a, -front, z1), V(b, -front, z1), V(b, -back, z1)]
    p.add(v, [(0, 1, 5, 4), (2, 3, 7, 6), (1, 2, 6, 5)], mat, solid=False)
    from kit import normal_of
    want = p.xf[-1].to_3x3() @ V(0, 1, 0)
    if normal_of([p.v[i] for i in p.f[-1]]).dot(want) < 0:
        for i in range(len(p.f) - 3, len(p.f)):
            p.f[i] = tuple(reversed(p.f[i]))


def roof(p, w, d, h, kind, paint="stone"):
    """A roof to land on. Nothing on it stands higher than the block's top."""
    e = 1.4
    for s in (1, -1):
        block_box(p, -w / 2, w / 2, s * (d / 2 - e / 2) - e / 2, s * (d / 2 - e / 2) + e / 2, h - 1.4, h, paint, 0.2)
        block_box(p, s * (w / 2 - e / 2) - e / 2, s * (w / 2 - e / 2) + e / 2, -d / 2 + e, d / 2 - e, h - 1.4, h, paint, 0.2)
    x, y = w / 2 - e, d / 2 - e
    lie(p, -x, x, -y, y, h - 0.35, "asphalt" if kind == "pad" else "stone")
    if kind == "garden":
        # Beds of grass with paths between them.
        nx, ny = max(1, round(x / 15)), max(1, round(y / 15))
        for i in range(nx):
            for j in range(ny):
                a, b = -x + 2 + (2 * x - 2) * i / nx, -y + 2 + (2 * y - 2) * j / ny
                c, f = a + (2 * x - 2) / nx - 2, b + (2 * y - 2) / ny - 2
                if (i * 3 + j * 5) % 7 == 3:
                    block_box(p, a, c, b, f, h - 0.6, h - 0.12, "steel", 0.1)
                    lie(p, a + 0.5, c - 0.5, b + 0.5, f - 0.5, h - 0.08, "glass")
                else:
                    block_box(p, a, c, b, f, h - 0.6, h - 0.15, "clay", 0.1)
                    lie(p, a + 0.4, c - 0.4, b + 0.4, f - 0.4, h - 0.1, "lawn")
    elif kind == "sun":
        # Panels that drink the lamp's light.
        n = max(2, round(2 * y / 9))
        for j in range(n):
            b = -y + 1.5 + (2 * y - 3) * j / n
            for i in range(max(1, round(2 * x / 18))):
                m = max(1, round(2 * x / 18))
                a = -x + 1.5 + (2 * x - 3) * i / m
                c, f = a + (2 * x - 3) / m - 1.6, b + (2 * y - 3) / n - 2.2
                block_box(p, a, c, b, f, h - 0.5, h - 0.1, "steel", 0.05)
                lie(p, a + 0.25, c - 0.25, b + 0.25, f - 0.25, h - 0.06, "glass")
    elif kind == "pad":
        r = min(x, y) * 0.82
        for k in range(32):
            a, b = 2 * math.pi * k / 32, 2 * math.pi * (k + 0.72) / 32
            q = [V(c * math.cos(t), c * math.sin(t), h - 0.2) for c, t in ((r, a), (r, b), (r * 0.94, b), (r * 0.94, a))]
            p.add(q, [(0, 1, 2, 3)], "trim", solid=False)
            f = [p.v[i] for i in p.f[-1]]
            if (f[1] - f[0]).cross(f[2] - f[0]).z < 0:
                p.f[-1] = tuple(reversed(p.f[-1]))
        for t in range(4):
            a = math.pi / 4 + math.pi / 2 * t
            p.box((r * 1.12 * math.cos(a), r * 1.12 * math.sin(a), h - 0.12), (1.0, 1.0, 0.24), "lamp", 0.1)


STYLES = {
    # Style, roof, and the color of the bands.
    (52, 52, 160): ("fins", "pad", "stone"), (56, 56, 176): ("grid", "sun", "stone"), (44, 70, 100): ("bands", "garden", "clay"),
    (70, 40, 70): ("bands", "garden", "stone"), (60, 60, 110): ("curtain", "pad", "stone"), (76, 76, 160): ("curtain", "stone", "stone"),
    (110, 110, 60): ("grid", "garden", "stone"), (44, 44, 70): ("curtain", "pad", "stone"), (280, 60, 36): ("grid", "garden", "stone"),
    (70, 60, 104): ("grid", "stone", "stone"), (224, 30, 40): ("fins", "sun", "clay"), (82, 30, 40): ("fins", "sun", "clay"),
    (30, 68, 40): ("fins", "sun", "clay"), (90, 50, 100): ("bands", "sun", "stone"), (70, 70, 84): ("grid", "stone", "clay"),
    (46, 46, 66): ("grid", "stone", "clay"), (24, 24, 36): ("fins", "pad", "clay"), (224, 90, 36): ("bands", "sun", "stone"),
}


def building(p, w, d, h, bare=False, hangs=False):
    """Storeys of glass behind stone, metal or nothing at all."""
    rng = p.rng
    style, top, paint = STYLES.get((w, d, h)) or (rng.choice(["bands", "grid", "bands", "fins"]), rng.choice(["garden", "sun", "garden", "pad"]), rng.choice(["stone", "stone", "clay"]))
    back = 0.35 if style == "curtain" else DEEP
    base = 0.0 if h < 14 or hangs else 8.0
    crown = h - 1.4 - (0 if h < 40 else 3.0)
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, 0)):
                half = width / 2
                quad(p, out(-half + 0.5, half - 0.5, 0, h - 0.5, -back), "glass")
                # Shops along the street, behind a row of pillars.
                if base:
                    ledge(p, half - 0.3, base - 1.1, base + 0.5, paint)
                    n = max(2, round(width / 12))
                    for i in range(n + 1):
                        x = max(-half + 0.9, min(half - 0.9, -half + width * i / n))
                        pier(p, x, 1.6, 0, base - 1.0, "stone")
                        if i < n:
                            quad(p, out(x + 2.2, x + width / n - 2.2, base - 1.9, base - 1.25, -DEEP + 0.9 if style != "curtain" else -0.1), "lamp")
                floors = [k * FLOOR for k in range(1, int(h / FLOOR) + 1) if base + 1 < k * FLOOR < crown - 1]
                fold = [x for x in (8.0 * k for k in range(-20, 21)) if abs(x) < half - 3]
                if style == "bands":
                    for z in floors:
                        ledge(p, half - 0.1, z - 0.9, z + 0.75, paint)
                elif style == "grid":
                    for z in floors:
                        ledge(p, half - 0.2, z - 0.45, z + 0.4, paint, front=0.25)
                    for x in fold:
                        pier(p, x, 1.1, base, crown, paint)
                elif style == "fins":
                    for k, z in enumerate(floors):
                        if k % 5 == 3:
                            ledge(p, half - 0.1, z - 1.4, z + 1.2, paint)
                    for x in (4.0 * k for k in range(-60, 61)):
                        if abs(x) < half - 2:
                            pier(p, x, 0.45, base, crown, "steel" if paint == "stone" else paint, front=0.1)
                else:
                    for k, z in enumerate(floors):
                        if k % 3 == 2:
                            ledge(p, half - 0.1, z - 0.2, z + 0.2, "steel", back, 0.0)
                    for x in fold:
                        pier(p, x, 0.3, base, crown, "steel", back)
                # The top storey: machines behind louvres.
                if h >= 40:
                    ledge(p, half - 0.1, crown - 0.3, crown + 0.4, paint)
                    quad(p, out(-half + 0.5, half - 0.5, crown, h - 1.2, -DEEP * 0.7), "recess")
                    for i in range(int(width / 2.6)):
                        pier(p, -half + 1.5 + i * 2.6, 0.5, crown + 0.3, h - 1.3, "steel", 0.8, 0.15)
                post = 1.6 if style != "curtain" else 0.7
                for s in (1, -1):
                    pier(p, s * (half - post / 2), post, 0, h - 1.3, "stone" if style != "curtain" else "steel", back + 0.5)
                if top == "pad" and h > 90:
                    for s in (1, -1):
                        p.box((s * (half - 1), -0.4, h - 2.2), (0.9, 0.7, 0.9), "heat", 0.1)
    if hangs:
        lie(p, -w / 2, w / 2, -d / 2, d / 2, 0.0, "stone")
        p.f[-1] = tuple(reversed(p.f[-1]))
        for i in range(int(w / 14)):
            x = -w / 2 + 7 + i * 14
            block_box(p, x - 0.9, x + 0.9, -d / 2 + 3, d / 2 - 3, 0.0, 0.5, "steel", 0.1)
            lie(p, x + 4, x + 10, -d / 2 + 6, d / 2 - 6, 0.12, "lamp")
            p.f[-1] = tuple(reversed(p.f[-1]))
    if bare:
        lie(p, -w / 2, w / 2, -d / 2, d / 2, h, "stone")
    roof(p, w, d, h, "stone" if bare else top, "trim" if top == "pad" and not bare else "stone")


def pavilion(p, w, d, h):
    """A low hall in the park: a thick roof on pillars, glass between."""
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, 0)):
                quad(p, out(-width / 2 + 2, width / 2 - 2, 0, h - 2, -2.4), "glass")
                ledge(p, width / 2 - 0.05, h - 3.0, h - 0.6, "clay", 2.4)
                for i in range(6):
                    pier(p, -width / 2 + 1 + (width - 2) * i / 5, 1.0, 0, h - 2.8, "stone", 1.6)
    roof(p, w, d, h, "garden")


def railway(p, w, d, h):
    """A line on stilts, long in x: a trough with two tracks in it."""
    block_box(p, -w / 2, w / 2, -d / 2 + 2.5, d / 2 - 2.5, 0.9, h - 1.0, "stone", 0.2)
    block_box(p, -w / 2, w / 2, -d / 2 + 6, d / 2 - 6, 0, 1.0, "stone", 0.2)
    lie(p, -w / 2, w / 2, -d / 2 + 1.4, d / 2 - 1.4, h - 0.7, "asphalt")
    for s in (1, -1):
        y = s * (d / 2 - 0.7)
        block_box(p, -w / 2, w / 2, y - 0.7, y + 0.7, h - 3.4, h, "stone", 0.2)
        block_box(p, -w / 2, w / 2, s * (d / 2 - 0.05) - 0.05, s * (d / 2 - 0.05) + 0.05, h - 2.6, h - 1.9, "trim", 0.02)
        for rail in (3.0, 6.4):
            block_box(p, -w / 2, w / 2, s * rail - 0.22, s * rail + 0.22, h - 0.7, h - 0.3, "steel", 0.05)
    n = round(w / 13.5)
    for i in range(n):
        x = -w / 2 + w * (i + 0.5) / n
        block_box(p, x - 0.6, x + 0.6, -d / 2 + 0.6, d / 2 - 0.6, 0.6, h - 1.2, "stone", 0.1)
        for s in (1, -1):
            p.box((x + 5, s * (d / 2 - 1.55), h - 0.5), (1.6, 0.3, 0.3), "lamp", 0.05)
    for i in range(round(w / 4.5)):
        x = -w / 2 + 2 + i * 4.5
        lie(p, x - 0.9, x + 0.9, -7.8, 7.8, h - 0.62, "stone")


def stilt(p, w, d, h):
    p.armor([rect_ring(w * 0.72, w * 0.72, d * 0.36, -d * 0.36, 1, 0), rect_ring(w * 0.72, w * 0.72, d * 0.36, -d * 0.36, 1, h - 6)], "stone", 40, 0.1, 0.05, base="stone", calm=1, extra=0, caps=(None, None))
    p.loft([rect_ring(w * 0.72, w * 0.72, d * 0.36, -d * 0.36, 1, h - 6), rect_ring(w, w, d / 2, -d / 2, 1, h - 1.2), rect_ring(w, w, d / 2, -d / 2, 1, h)], "stone")
    block_box(p, -w / 2, w / 2, -d / 2, d / 2, 0, 1.4, "stone", 0.3)
    block_box(p, -w * 0.38, w * 0.38, -d * 0.38, d * 0.38, 2.5, 4.0, "trim", 0.1)


def spoke(p, w, h):
    """A length of one of the spokes that carry the lamp. Lifts run up its four grooves."""
    r = w / 2
    def ring(k, z):
        return rect_ring(2 * k, 2 * k, k, -k, k * 0.24, z)
    p.loft([ring(r - 4, 0), ring(r - 4, h)], "stone", caps=False)
    levels = round(h / 65)
    for i in range(levels):
        z0, z1 = h * i / levels, h * (i + 1) / levels
        p.loft([ring(r - 3, z1 - 9), ring(r, z1 - 7), ring(r, z1 - 1.5), ring(r - 3, z1)], "stone" if i % 2 else "hull")
        for turn in range(4):
            with p.at(rot=(0, 0, 90 * turn)):
                with p.at((0, r - 4, 0)):
                    for x in (-22, 22):
                        quad(p, out(x - 9, x + 9, z0 + 1, z1 - 9, 0.08), "glass")
                        for k in range(1, 7):
                            z = z0 + (z1 - z0 - 9) * k / 7
                            block_box(p, x - 9.4, x + 9.4, -0.5, 1.0, z - 0.5, z + 0.5, "stone", 0.1)
                    for x in (-32, -12, 12, 32):
                        block_box(p, x - 1.3, x + 1.3, -0.5, 3.0, z0, z1 - 8, "stone", 0.1)
                    quad(p, out(-10, 10, z0, z1 - 8, 0.1), "recess")
                    for x in (-7, 0, 7):
                        block_box(p, x - 0.4, x + 0.4, 0, 1.4, z0, z1 - 8, "steel", 0.1)
                    p.box((0, 3.6, z1 - 4.4), (16, 0.6, 1.6), "lamp", 0.1)
                    p.box((r * 0.62, 3.8, z1 - 4.4), (2, 0.6, 2), "heat", 0.1)
                    if (i + turn) % 3 == 1:
                        z = z0 + 14
                        block_box(p, -8, 8, 0.2, 3.4, z, z + 11, "clay", 0.5)
                        quad(p, out(-7, 7, z + 4, z + 9, 3.45), "glass")


def spoke_foot(p, w, h):
    spoke(p, w, h)
    r = w / 2
    for turn in range(4):
        with p.at(rot=(0, 0, 90 * turn)):
            block_box(p, -r + 11, r - 11, r - 5, r, 0, 12, "stone", 0.4)
            block_box(p, -12, 12, r - 0.4, r + 0.05, 0.5, 9, "recess", 0.1)
            p.box((0, r + 0.1, 10.4), (26, 0.4, 1.0), "trim", 0.05)


def model(w, d, h, bare, hangs):
    p = Part(f"city_{w}x{d}x{h}", (0, 0, 0), None, 0)
    p.uv_size = 32.0
    if h > 500:
        spoke_foot(p, w, h)
    elif (w, d) == (10, 10):
        stilt(p, w, d, h)
    elif d == 24 and h == 8:
        railway(p, w, d, h)
    elif h <= 12:
        pavilion(p, w, d, h)
    else:
        building(p, w, d, h, bare, hangs)
    p.finish()
    reach = [max(abs(v[k]) for v in p.v) for k in (0, 1)] + [max(v.z for v in p.v)]
    over = max(reach[0] - w / 2, reach[1] - d / 2, reach[2] - h)
    if over > 0.35:
        print(f"{p.name} stands {over:.2f} m out of its block")
    return p


# The ground -------------------------------------------------------------------------------------
def rim(k, n=96):
    """How far the broken edge of the ground is from the middle, at the k-th of n places round it."""
    a = 2 * math.pi * k / n
    ragged = 2.6 * math.sin(a * 5 + 1) + 1.9 * math.sin(a * 11 + 2.2) + 1.3 * math.sin(a * 23 + 0.4) + 0.8 * math.sin(a * 37)
    return a, CRUST + ragged


def ground_square(p):
    """The square in the middle, up to the ring of the hole's broken edge."""
    n, s = 96, 135.0
    inner = [V(r * math.cos(a), r * math.sin(a), 0) for a, r in (rim(k) for k in range(n))]
    outer = []
    for k in range(n):
        a = 2 * math.pi * k / n
        c, q = math.cos(a), math.sin(a)
        far = s / max(abs(c), abs(q))
        outer.append(V(c * far, q * far, 0))
    for k in range(n):
        j = (k + 1) % n
        p.add([inner[k], outer[k], outer[j], inner[j]], [(0, 1, 2, 3)], "stone", solid=False)
        f = [p.v[i] for i in p.f[-1]]
        if (f[1] - f[0]).cross(f[2] - f[0]).z < 0:
            p.f[-1] = tuple(reversed(p.f[-1]))


def lane(p, x0, x1, y0, y1, along_y, z=0.02):
    """A painted street. Its lanes run along y, or along x."""
    if along_y:
        u, v = (x1 - x0) / 45.0, (y1 - y0) / 45.0
        lie(p, x0, x1, y0, y1, z, "road", [(0, 0), (1, 0), (1, v), (0, v)])
    else:
        v = (x1 - x0) / 45.0
        lie(p, x0, x1, y0, y1, z, "road", [(0, 0), (0, v), (1, v), (1, 0)])


def streets():
    """Everything flat: asphalt, painted lanes, pavements round the lots, squares and lawns."""
    p = Part("streets", (0, 0, 0), None, 0)
    p.uv_size = 32.0
    ground_square(p)
    s, far = 135.0, HALF + 24
    # Asphalt round it, in pieces that are light to light.
    lines = [-far, -720, -s, s, 720, far]
    for x0, x1 in zip(lines, lines[1:]):
        for y0, y1 in zip(lines, lines[1:]):
            if (x0, y0) != (-s, -s):
                lie(p, x0, x1, y0, y1, 0, "asphalt")
    edge = [172.5 + 135 * k for k in range(7)]
    # The avenues: a street each way, with trees and lamps beside it.
    for sign in (1, -1):
        for t in (1, -1):
            for a, b in ((s, 440.0), (440.0, 720.0), (720.0, HALF)):
                lane(p, *sorted((t * 5.0, t * 36.0)), *sorted((sign * a, sign * b)), True)
                lane(p, *sorted((sign * a, sign * b)), *sorted((t * 5.0, t * 36.0)), False)
            # Grass in the middle and along the sides, in lengths between the crossings.
            stops = [s] + [e for e in edge] + [HALF]
            for a, b in zip(stops, stops[1:]):
                a, b = a + 26, b - 26
                if b - a < 20:
                    continue
                for c, d in ((-3.6, 3.6), (38.5, 49.5), (-49.5, -38.5)):
                    if t > 0:
                        for turned in (False, True):
                            x0, x1, y0, y1 = c, d, *sorted((sign * a, sign * b))
                            if turned:
                                x0, x1, y0, y1 = y0, y1, x0, x1
                            block_box(p, x0 - 0.4, x1 + 0.4, y0 - 0.4, y1 + 0.4, -0.3, 0.10, "stone", 0.05)
                            lie(p, x0, x1, y0, y1, 0.13, "lawn")
    # The other streets, between the crossings.
    lot_middles = [105 + 135 * k for k in range(7)]
    for e in edge[:-1]:
        for m in lot_middles:
            for a in (1, -1):
                for b in (1, -1):
                    lane(p, a * e - 22.5, a * e + 22.5, b * m - 45, b * m + 45, True)
                    lane(p, b * m - 45, b * m + 45, a * e - 22.5, a * e + 22.5, False)
    # Pavements round every lot, whether something stands on it or not.
    built = blocks()
    built = [(b[0] * t, b[1] * t, *b[2:]) for b in built for t in (1, -1)]
    for i in lot_middles:
        for j in lot_middles:
            for a in (1, -1):
                for b in (1, -1):
                    x, z = a * i, b * j
                    # The starting squares are one open floor.
                    start = i == 105 and j in (375, 510)
                    stadium = (450 < x < 710 and 200 < z < 420) or (450 < -x < 710 and 200 < -z < 420)
                    if stadium or start:
                        continue
                    empty = not any(abs(c[0] - x) < 60 + c[2] / 2 - 45 and abs(c[1] - z) < 60 + c[3] / 2 - 45 and c[4] < 30 for c in built)
                    block_box(p, x - 51, x + 51, -z - 51, -z + 51, -0.3, 0.12, "stone", 0.05)
                    if empty:
                        park(p, x, -z)
    for t in (1, -1):
        # Square slabs under the starts, and grass in the stadium.
        block_box(p, -195, -50.5, *sorted((-t * 330, -t * 555)), -0.3, 0.12, "stone", 0.05)
        block_box(p, 50.5, 195, *sorted((-t * 330, -t * 555)), -0.3, 0.12, "stone", 0.05)
        for x in (-150, 150):
            for z in (375, 510):
                lie(p, x - 24, x + 24, *sorted((-t * z - 24, -t * z + 24)), 0.16, "lawn")
        x, y = t * 577, -t * 307.5
        block_box(p, x - 118, x + 118, y - 116, y + 116, -0.3, 0.12, "stone", 0.05)
        block_box(p, x - 74, x + 74, y - 70, y + 70, -0.3, 0.18, "trim", 0.05)
        for k in range(8):
            lie(p, x - 72 + 18 * k, x - 54 + 18 * k, y - 68, y + 68, 0.21, "lawn")
            p.t[-1] = 0.2 + 0.6 * (k % 2)
    levee(p)
    return p


def park(p, x, y):
    """A lot nobody built on: grass, two paths and a pond."""
    for i in (0, 1):
        for j in (0, 1):
            a, b = x - 48 + i * 50, y - 48 + j * 50
            lie(p, a, a + 46, b, b + 46, 0.16, "lawn")
    r = 15
    ring = [V(x + 24 + r * math.cos(t), y - 22 + r * 0.8 * math.sin(t), 0.2) for t in (2 * math.pi * k / 20 for k in range(20))]
    p.add(ring, [tuple(range(20))], "glass", solid=False)
    if (p.v[p.f[-1][1]] - p.v[p.f[-1][0]]).cross(p.v[p.f[-1][2]] - p.v[p.f[-1][0]]).z < 0:
        p.f[-1] = tuple(reversed(p.f[-1]))


def levee(p):
    """The bank round the arena: the edge of play, seen from any street."""
    far = HALF + 3
    for turn in range(4):
        with p.at(rot=(0, 0, 90 * turn)):
            n = 16
            for i in range(n):
                x0, x1 = -far - 20 + (2 * far + 40) * i / n, -far - 20 + (2 * far + 40) * (i + 1) / n
                block_box(p, x0 + 0.4, x1 - 0.4, far, far + 9, -1, 11, "stone", 0.6)
                block_box(p, x0 + 0.4, x1 - 0.4, far - 0.3, far + 0.2, 8.2, 9.4, "trim", 0.05)
                block_box(p, (x0 + x1) / 2 - 3, (x0 + x1) / 2 + 3, far - 1, far + 10, 0, 13, "stone", 0.5)
                p.box(((x0 + x1) / 2, far + 4, 13.6), (3, 3, 1.2), "lamp", 0.2)
                lie(p, x0, x1, far + 8, far + 21, 10.6, "lawn")


def tree(p, x, y, z, tall):
    r = tall * p.rng.uniform(0.27, 0.36)
    turn = p.rng.uniform(0, 1.2)
    p.add([V(x + 0.4 * math.cos(a), y + 0.4 * math.sin(a), k) for k in (z, z + tall * 0.45) for a in (0, 2.1, 4.2)], [(0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5)], "clay")
    rows = [(0.28, 0.55), (0.5, 1.0), (0.78, 0.8), (1.0, 0.1)]
    v = [V(x + r * k * math.cos(turn + 1.047 * i + j * 0.5) * p.rng.uniform(0.85, 1.12), y + r * k * math.sin(turn + 1.047 * i + j * 0.5) * p.rng.uniform(0.85, 1.12), z + tall * a)
         for j, (a, k) in enumerate(rows) for i in range(6)]
    f = [(j * 6 + i, j * 6 + (i + 1) % 6, j * 6 + 6 + (i + 1) % 6, j * 6 + 6 + i) for j in range(3) for i in range(6)]
    p.add(v, f + [tuple(range(18, 24)), tuple(reversed(range(6)))], "leaf")


def trees():
    """Along the avenues and in the parks, in four parts so that those behind the camera cost nothing."""
    parts = [Part(f"trees_{k}", (0, 0, 0), None, k) for k in range(4)]
    built = [(b[0] * t, b[1] * t, *b[2:]) for b in blocks() for t in (1, -1)]

    def plant(x, z, tall):
        if any(abs(b[0] - x) < b[2] / 2 + 4 and abs(b[1] - z) < b[3] / 2 + 4 and b[4] < 30 for b in built):
            return
        p = parts[(x > 0) * 2 + (z > 0)]
        tree(p, x, -z, 0.05, tall)
    rng = parts[0].rng
    for k in range(9, 63):
        a = 16 * k
        if min(abs(a - (172.5 + 135 * i)) for i in range(7)) < 30 or a > 985:
            continue
        for s in (1, -1):
            for t in (1, -1):
                plant(t * 44 + rng.uniform(-3, 3), s * a, rng.uniform(8, 13))
                plant(s * a, t * 44 + rng.uniform(-3, 3), rng.uniform(8, 13))
    for i in [105 + 135 * k for k in range(7)]:
        for j in [105 + 135 * k for k in range(7)]:
            for a in (1, -1):
                for b in (1, -1):
                    x, z = a * i, b * j
                    if any(abs(c[0] - x) < 60 + c[2] / 2 - 45 and abs(c[1] - z) < 60 + c[3] / 2 - 45 and c[4] < 30 for c in built) or i == j == 105 or (i == 105 and j in (375, 510)):
                        continue
                    for _ in range(16):
                        px, pz = rng.uniform(-44, 44), rng.uniform(-44, 44)
                        if math.hypot(px - 24, pz - 22) > 20 and min(abs(px + 1), abs(pz + 1)) > 4:
                            plant(x + px, z + pz, rng.uniform(9, 17))
    return parts


# The hole ---------------------------------------------------------------------------------------
def hole():
    """The hull's bare frame over the hole, the broken layers under the edge of the ground, and the
    lamps that warn of it."""
    p = Part("hole", (0, 0, 0), None, 0)
    p.uv_size = 16.0
    n = 96
    edge = [rim(k) for k in range(n)]
    layers = [(0.0, 0.0, "stone"), (-0.9, -1.6, "clay"), (-2.6, -1.2, "recess"), (-3.4, -4.6, "steel"), (-4.2, -3.4, "burnt"), (-6.5, -4.2, "recess"), (-7.4, -7.0, "steel"),
              (-8.2, -6.0, "burnt"), (-11.0, -6.4, "recess"), (-12.0, -8.5, "steel"), (-13.4, -7.8, "burnt"), (-16.0, -8.0, "burnt")]
    for (z0, i0, mat), (z1, i1, _) in zip(layers, layers[1:]):
        for k in range(n):
            (a, r), (b, s) = edge[k], edge[(k + 1) % n]
            shake = lambda t, z: 1.1 * math.sin(t * 41 + z * 3) * (z < -0.5)
            q = [V((c + i + shake(t, z)) * math.cos(t), (c + i + shake(t, z)) * math.sin(t), z) for t, c, i, z in ((a, r, i0, z0), (b, s, i0, z0), (b, s, i1, z1), (a, r, i1, z1))]
            p.add(q, [(0, 1, 2, 3)], mat, solid=False)
            f = [p.v[i] for i in p.f[-1]]
            mid = sum(f, V(0, 0, 0)) / 4
            if (f[1] - f[0]).cross(f[2] - f[0]).dot(V(-mid.x, -mid.y, 40)) < 0:
                p.f[-1] = tuple(reversed(p.f[-1]))
    # The frame: heavy beams every 28 m, light ones every 7.
    for k in range(-12, 13):
        at = k * 7.0
        heavy = k % 4 == 0
        reach = math.sqrt(max(0.0, (HOLE + 5) ** 2 - at * at))
        w, h = (2.6, 3.6) if heavy else (0.9, 1.5)
        for turned in (False, True):
            top = 0.0 if not turned else -0.05
            x0, x1, y0, y1 = (-reach, reach, at - w / 2, at + w / 2) if not turned else (at - w / 2, at + w / 2, -reach, reach)
            block_box(p, x0, x1, y0, y1, top - h, top, "ship" if heavy else "steel", 0.15 if heavy else 0.05)
            if heavy:
                for s in (1, -1):
                    c = at + s * (w / 2 - 0.4)
                    lie(p, *((-reach, reach, c - 0.2, c + 0.2) if not turned else (c - 0.2, c + 0.2, -reach, reach)), 0.04, "trim")
    # Lamps round it, on posts let into the ground.
    for k in range(24):
        a = 2 * math.pi * (k + 0.5) / 24
        r = CRUST + 9
        with p.at((r * math.cos(a), r * math.sin(a), 0), rot=(0, 0, math.degrees(a))):
            p.box((0, 0, 0.1), (2.6, 7.0, 0.5), "trim", 0.1)
            p.box((-0.9, 0, 0.4), (0.7, 6.0, 0.3), "warning", 0.05)
    return p


def shutter():
    """One of the two halves that close the hole. It slides along +x, under the ground."""
    p = Part("shutter", (0, 0, 0), None, 0)
    p.uv_size = 16.0
    r, z = 104.0, -7.0
    rows = 14
    for i in range(rows):
        x0, x1 = r * i / rows, r * (i + 1) / rows
        w = math.sqrt(max(0.0, r * r - x0 * x0))
        block_box(p, x0 + 0.15, x1 - 0.15, -w, w, z - 1.6, z - (0.0 if i % 2 else 0.5), "ship_dark" if i else "trim", 0.2)
        if i % 3 == 1:
            for k in range(-4, 5):
                if abs(k * 20) < w - 10:
                    p.box(((x0 + x1) / 2, k * 20, z + 0.1), (3.4, 9, 0.5), "ship", 0.2)
    for k in range(-9, 10):
        p.box((2.0, k * 10, z + 0.25), (2.4, 4.6, 0.3), "warning", 0.05)
    return p


# Outside the arena ------------------------------------------------------------------------------
def suburbs(name="suburb", end=-math.inf):
    """The buildings of drum_land.py in twelve parts. Each is a box: the picture on it has the rest.
    There are none beyond the `end`, a z of the simulation's."""
    parts = [Part(f"{name}_{k}", (0, 0, 0), None, k) for k in range(12)]
    for u, z, wide, deep, foot, top in land.suburbs():
        if z - deep / 2 < end:
            continue
        x, y, slope = land.on_land(u)
        which = int((math.atan2(z, u) + math.pi) / (2 * math.pi) * 11.999)
        p = parts[which]
        c, s = math.cos(slope), math.sin(slope)

        def at(a, b, h):
            # Along the land, down the drum, and up from the land.
            return V(x + a * c - h * s, -(z + b), y + a * s + h * c)
        # A hill of its own to stand on, so that no corner hangs over the slope.
        low = foot - (3 if foot == 0 else 0)
        ring = [(-wide / 2, -deep / 2), (wide / 2, -deep / 2), (wide / 2, deep / 2), (-wide / 2, deep / 2)]
        v = [at(a, b, h) for h in (low, top) for a, b in ring]
        base = len(p.f)
        mats = ["facade"] * 4 + ["stone"]
        if p.rng.random() < 0.3:
            mats = ["glass"] * 4 + ["stone"]
        elif p.rng.random() < 0.25:
            mats[4] = "lawn"
        p.add(v, [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7), (4, 5, 6, 7)], mats)
        size = 32.0 if mats[0] == "glass" else 64.0
        shift = 4.0 * p.rng.randrange(16) / 64.0
        for i in range(4):
            long = wide if i % 2 == 0 else deep
            # The corners of a face, in the order the face has them now.
            uv = {i: (0, low), (i + 1) % 4: (long, low), (i + 1) % 4 + 4: (long, top), i + 4: (0, top)}
            p.uv[base + i] = [(uv[j - (len(p.v) - 8)][0] / size + shift, uv[j - (len(p.v) - 8)][1] / size) for j in p.f[base + i]]
        p.uv[base + 4] = [(ring[j - (len(p.v) - 4)][0] / 32, ring[j - (len(p.v) - 4)][1] / 32) for j in p.f[base + 4]]
    return parts


def spoke_up():
    """Goes on where the simulation's block ends, 504 m at a time, up to the lamp."""
    p = Part("spoke", (0, 0, 0), None, 1)
    p.uv_size = 32.0
    spoke(p, 84, 504)
    return p


def build_parts():
    return [model(*size) for size in sizes()] + [streets(), *trees(), hole(), shutter(), *suburbs(), spoke_up()]


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        print(part.name, part.tris())
        total += part.tris()
    print(total)
