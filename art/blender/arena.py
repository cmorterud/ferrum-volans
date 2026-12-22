"""The blocks of the arena, dressed as buildings, bridges, cargo and cover.

The simulation decides where the blocks are and how big. Their sizes are read from its source, and
every model fills its block exactly: nothing stands out of it and its faces reach the block's own
faces, so a mech lands on the roof it sees and stops at the wall it sees.
"""

import math
import re
from pathlib import Path

from kit import Part, V

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/arena.rs"
# How far walls are set back from the block's faces, which leaves room for what stands on them.
DEEP = 1.3


def blocks():
    """Every different size of block: (wide, deep, high, whether it hangs in the air)."""
    text = SOURCE.read_text().split("NEAR_SIDE: &[Solid] = &[")[1].split("];")[0]
    found = {}
    for numbers in re.findall(r"block\(([^)]*)\)", text):
        _, _, wide, deep, bottom, top = (int(n) for n in numbers.split(","))
        high = top - bottom
        found[wide, deep, high] = bottom > 10
    return [(*size, hangs) for size, hangs in sorted(found.items())]


def out(x0, x1, z0, z1, y=0.0):
    """An upright rectangle facing +y."""
    return [V(x1, y, z0), V(x0, y, z0), V(x0, y, z1), V(x1, y, z1)]


def up(x0, x1, y0, y1, z):
    """A flat rectangle facing up."""
    return [V(x0, y0, z), V(x1, y0, z), V(x1, y1, z), V(x0, y1, z)]


def block_box(p, x0, x1, y0, y1, z0, z1, mat, ch=0.25):
    """A block between two corners. Only the big ones get a chamfer to catch the light."""
    if ch >= 0.2:
        p.box(((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2), (x1 - x0, y1 - y0, z1 - z0), mat, ch)
        return
    v = [V(x, y, z) for z in (z0, z1) for y in (y0, y1) for x in (x0, x1)]
    p.add(v, [(0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (1, 3, 7, 5), (3, 2, 6, 7), (2, 0, 4, 6)], mat)


def sides(w, d):
    """The four faces: turn, distance from the middle, and width."""
    return [(0, d / 2, w), (180, d / 2, w), (90, w / 2, d), (270, w / 2, d)]


def roof(p, w, d, h, paint="hull_dark", mark=None):
    """A roof to land on: flat at the block's top, with a painted edge."""
    e = 1.6
    p.cover(up(-w / 2 + e, w / 2 - e, -d / 2 + e, d / 2 - e, h - 0.4), lambda u, v: "hull" if (int(u * 4) + int(v * 4)) % 5 == 0 else paint,
            max(11, min(w, d) / 4), 0.4, 0.4, calm=0.6, extra=0.05)
    for s in (1, -1):
        block_box(p, -w / 2, w / 2, s * (d / 2 - e / 2) - e / 2, s * (d / 2 - e / 2) + e / 2, h - 1.6, h, "trim", 0.2)
        block_box(p, s * (w / 2 - e / 2) - e / 2, s * (w / 2 - e / 2) + e / 2, -d / 2 + e, d / 2 - e, h - 1.6, h, "trim", 0.2)
        for t in (1, -1):
            block_box(p, s * (w / 2 - 1.1) - 0.5, s * (w / 2 - 1.1) + 0.5, t * (d / 2 - 1.1) - 0.5, t * (d / 2 - 1.1) + 0.5, h - 0.3, h + 0.25, "heat", 0.1)
    if mark:
        s = min(w, d) * 0.55
        p.mark((0, 0, h + 20), (0, 0, -1), (0, 1, 0), s, s, mark)


def bay(p, kind, x0, x1, z0, z1, paint):
    """One panel of a wall, between its uprights."""
    w, h = x1 - x0, z1 - z0
    q = out(x0, x1, z0, z1, -DEEP)
    if kind == "lit":
        p.add(out(x0, x1, z0, z1, -DEEP + 0.15), [(0, 1, 2, 3)], "lit", solid=False)
        face_out(p)
        n = max(1, round(h / 5.0))
        for i in range(n):
            z = z0 + h * (i + 1) / n
            block_box(p, x0, x1, -DEEP, -0.45, z - 0.55, z, "hull_dark", 0.08)
        for i in range(1, max(2, round(w / 6))):
            x = x0 + w * i / max(2, round(w / 6))
            block_box(p, x - 0.2, x + 0.2, -DEEP, -0.6, z0, z1, "steel", 0.05)
    elif kind == "vent":
        p.louvre(out(x0 + 0.3, x1 - 0.3, z0 + 0.3, z1 - 0.3, -DEEP + 0.1), "hull_dark", max(4, min(7, int(h / 1.8))), 1.2)
    elif kind == "pipes":
        p.cover(q, "hull_dark", max(w, h), 0.2, 0.3, calm=1, extra=0)
        n = max(2, int(w / 3.2))
        for i in range(n):
            x = x0 + w * (i + 0.5) / n
            r = p.rng.choice([0.4, 0.55, 0.6])
            p.cyl((x, -0.66, z0), (x, -0.66, z1), r, p.rng.choice(["steel", "steel", "trim"]), 7, ch=0)
        for t in (0.25, 0.75):
            block_box(p, x0, x1, -DEEP, -0.1, z0 + h * t - 0.4, z0 + h * t + 0.4, "hull_dark", 0.1)
    elif kind == "fins":
        p.add(out(x0, x1, z0, z1, -DEEP + 0.05), [(0, 1, 2, 3)], "recess", solid=False)
        face_out(p)
        n = max(3, int(w / 2.4))
        for i in range(n):
            x = x0 + w * (i + 0.5) / n
            block_box(p, x - 0.22, x + 0.22, -DEEP, -0.05, z0 + 0.4, z1 - 0.4, paint, 0.06)
    elif kind == "gate":
        p.cover(q, "hull_dark", max(4, h / 2.2), 0.35, 0.3, calm=0.7, extra=0.1)
        for x in (x0 + 0.7, x1 - 0.7):
            block_box(p, x - 0.7, x + 0.7, -DEEP, -0.1, z0, z1, "trim", 0.15)
        block_box(p, x0, x1, -DEEP, -0.1, z1 - 1.2, z1, "trim", 0.15)
        sign(p, (x0 + x1) / 2, z0 + w * 0.09 + 0.6, w * 0.7, w * 0.175, "stripes")
    else:
        p.cover(q, paint, max(6.0, min(w, h) * 0.8), 0.55, 0.35, calm=0.7, extra=0.12)


def sign(p, x, z, w, h, cell):
    """A marking on a board of its own, so that no edge under it can bend it."""
    block_box(p, x - w / 2 - 0.3, x + w / 2 + 0.3, -DEEP, 0.0, z - h / 2 - 0.3, z + h / 2 + 0.3, "hull_dark", 0.1)
    p.mark((x, 5, z), (0, -1, 0), (0, 0, 1), w, h, cell)


def face_out(p):
    """Turns the last flat face, added alone, to look outward."""
    from kit import normal_of
    want = p.xf[-1].to_3x3() @ V(0, 1, 0)
    if normal_of([p.v[i] for i in p.f[-1]]).dot(want) < 0:
        p.f[-1] = tuple(reversed(p.f[-1]))


def building(p, w, d, h, wall=None):
    """Storeys of windows, plates and machinery between uprights and ledges."""
    rng = p.rng
    block_box(p, -w / 2 + DEEP, w / 2 - DEEP, -d / 2 + DEEP, d / 2 - DEEP, 0, h - 0.6, "recess", 0.1)
    pitch = min(30.0, max(13.0, max(w, d) / 6, h / 9))
    # Storeys are the same on every side, so the ledges meet at the corners.
    base = min(h * 0.32, 11.0) if h > 20 else h - 1.6
    levels = [0.0, base]
    left = h - 1.6 - base
    n = max(0, round(left / pitch)) if left > 5 else 0
    levels += [base + left * (i + 1) / n for i in range(n)]
    kinds = ["gate"]
    for i in range(n):
        kinds.append(wall or ("vent" if i == n - 1 and n > 2 else rng.choice(["lit", "lit", "plate", "plate", "pipes"]) if kinds[-1] != "lit" else rng.choice(["plate", "plate", "vent"])))
    band = rng.randrange(1, n + 1) if n > 1 else 0
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, 0)):
                bays = max(1, round((width - 6) / pitch))
                xs = [-width / 2 + 3 + (width - 6) * i / bays for i in range(bays + 1)]
                for k, kind in enumerate(kinds):
                    z0, z1 = levels[k], levels[k + 1]
                    ledge = 1.3
                    for i in range(bays):
                        here = kind
                        if kind == "gate":
                            here = "gate" if (i + turn // 90) % 3 == 1 % bays and base > 7 else rng.choice(["plate", "vent", "plate", "pipes"])
                        elif kind != "fins" and rng.random() < 0.12:
                            here = rng.choice(["vent", "pipes", "plate"])
                        paint = "trim" if k == band and kind == "plate" else "bone" if kind == "fins" and i % 3 == 1 else rng.choice(["hull", "hull", "hull_dark"])
                        bay(p, here, xs[i] + 0.7, xs[i + 1] - 0.7, z0 + (0 if k == 0 else 0.2), z1 - ledge, paint)
                    # The ledge over each storey, with lamps under it.
                    block_box(p, -width / 2 + 1.5, width / 2 - 1.5, -DEEP, 0, z1 - ledge, z1, "hull_dark" if k % 2 else "hull", 0.2)
                    if k in (0, 2, 5):
                        for i in range(bays):
                            x = (xs[i] + xs[i + 1]) / 2
                            block_box(p, x - 0.9, x + 0.9, -0.9, -0.25, z1 - ledge - 0.3, z1 - ledge + 0.05, "lamp", 0.05)
                for x in xs[1:-1]:
                    block_box(p, x - 0.7, x + 0.7, -DEEP, -0.12, 0, h - 1.6, "hull", 0.1)
                if width > 20 and h > 24:
                    wide = min(9.0, (xs[1] - xs[0]) * 0.6)
                    sign(p, (xs[0] + xs[1]) / 2, base * 0.5 + (levels[2] - base if n else 0), wide, wide * 0.77, "number")
    for sx in (1, -1):
        for sy in (1, -1):
            c = 3.0
            z = 0.0
            step = max(14.0, h / 6)
            while z < h - 1.7:
                top = min(h - 1.6, z + step)
                block_box(p, sx * (w / 2 - c / 2) - c / 2, sx * (w / 2 - c / 2) + c / 2, sy * (d / 2 - c / 2) - c / 2, sy * (d / 2 - c / 2) + c / 2,
                          z, top, "hull_dark" if z == 0 else "hull", 0.35)
                z = top
    roof(p, w, d, h, mark="deck" if min(w, d) >= 40 else None)


def girder(p, w, d, h):
    """A bridge or a gate's lintel: a road on trusses, long in x."""
    top, foot = 2.0, 1.8
    roof(p, w, d, h, "hull")
    block_box(p, -w / 2 + 0.6, w / 2 - 0.6, -d / 2 + 0.6, d / 2 - 0.6, h - top, h - 0.6, "hull_dark", 0.2)
    block_box(p, -w / 2 + 2, w / 2 - 2, -d / 2 + 6, d / 2 - 6, foot, h - top, "hull_dark", 0.4)
    n = max(4, round(w / (h * 1.5)))
    for y in (-d / 2 + 0.9, d / 2 - 0.9, -d / 2 + 5, d / 2 - 5):
        block_box(p, -w / 2, w / 2, y - 0.9, y + 0.9, 0, foot, "trim" if abs(y) > d / 2 - 2 else "hull", 0.25)
        for i in range(n):
            x0, x1 = -w / 2 + w * i / n, -w / 2 + w * (i + 1) / n
            mid = (x0 + x1) / 2
            p.beam((x0 + 0.6, y, foot), (mid, y, h - top), 1.0, 1.0, "steel", 0.12)
            p.beam((mid, y, h - top), (x1 - 0.6, y, foot), 1.0, 1.0, "steel", 0.12)
    for i in range(n + 1):
        x = max(-w / 2 + 0.7, min(w / 2 - 0.7, -w / 2 + w * i / n))
        block_box(p, x - 0.7, x + 0.7, -d / 2 + 0.2, d / 2 - 0.2, 0.1, foot - 0.2, "hull_dark", 0.15)
        if i < n:
            for y in (-d / 4, d / 4):
                block_box(p, x + w / n / 2 - 1.2, x + w / n / 2 + 1.2, y - 0.8, y + 0.8, 0.9, 1.5, "lamp", 0.1)
    for s in (1, -1):
        for i in range(n):
            if i % 3 == 1:
                x = -w / 2 + w * (i + 0.5) / n
                p.beam((x - 4, s * (d / 2 - 0.5), h * 0.5), (x + 4, s * (d / 2 - 0.5), h * 0.5), 3.4, 0.5, "hull", 0.1, up=(0, 1, 0))
        p.mark((0, s * 40, h * 0.5), (0, -s, 0), (0, 0, 1), min(20.0, w * 0.2), min(20.0, w * 0.2) / 4, "stripes")


def pod(p, x0, x1, y0, y1, z0, z1, paint):
    """A cargo container that fills its cell."""
    g = 0.12
    x0, x1, y0, y1, z0 = x0 + g, x1 - g, y0 + g, y1 - g, z0 + 0.02
    w, d, h = x1 - x0, y1 - y0, z1 - z0
    with p.at(((x0 + x1) / 2, (y0 + y1) / 2, z0)):
        block_box(p, -w / 2 + 0.45, w / 2 - 0.45, -d / 2 + 0.45, d / 2 - 0.45, 0.2, h - 0.2, "recess", 0.1)
        for turn, far, width in sides(w, d):
            with p.at(rot=(0, 0, -turn)):
                with p.at((0, far - 0.45, 0)):
                    n = max(2, round((width - 1.2) / 2.7))
                    for i in range(n):
                        a = -width / 2 + 0.6 + (width - 1.2) * i / n
                        b = a + (width - 1.2) / n
                        p.plate(out(a, b, 0.7, h - 0.7), paint if i % 5 else "hull_dark", 0.3, 0.14, 0.08)
                    for z in (0.35, h - 0.35):
                        block_box(p, -width / 2 + 0.3, width / 2 - 0.3, -0.2, 0.45, z - 0.35, z + 0.35, "steel", 0.1)
        for sx in (1, -1):
            for sy in (1, -1):
                block_box(p, sx * (w / 2 - 0.4) - 0.4, sx * (w / 2 - 0.4) + 0.4, sy * (d / 2 - 0.4) - 0.4, sy * (d / 2 - 0.4) + 0.4, 0, h, "trim", 0.1)
        n = max(2, round(w / 4))
        for i in range(n):
            p.plate(up(-w / 2 + 0.7 + (w - 1.4) * i / n, -w / 2 + 0.7 + (w - 1.4) * (i + 1) / n, -d / 2 + 0.7, d / 2 - 0.7, h - 0.2), paint, 0.2, 0.14, 0.05)


def cargo(p, w, d, h):
    nx, ny, nz = max(1, round(w / 13)), max(1, round(d / (13 if d > w else 5.5))), max(1, round(h / 6))
    if d > w:
        nx = max(1, round(w / 5.5))
    for i in range(nx):
        for j in range(ny):
            for k in range(nz):
                pod(p, -w / 2 + w * i / nx, -w / 2 + w * (i + 1) / nx, -d / 2 + d * j / ny, -d / 2 + d * (j + 1) / ny, h * k / nz, h * (k + 1) / nz,
                    p.rng.choice(["hull", "bone", "trim", "accent", "hull_dark"]))


def step(p, w, d, h):
    """A low platform with a lit edge."""
    block_box(p, -w / 2 + 0.4, w / 2 - 0.4, -d / 2 + 0.4, d / 2 - 0.4, -0.4, h - 0.45, "hull_dark", 0.15)
    p.cover(up(-w / 2 + 1.2, w / 2 - 1.2, -d / 2 + 1.2, d / 2 - 1.2, h - 0.4), lambda u, v: "hull_dark" if 0.35 < v < 0.65 else "hull", 13, 0.4, 0.4, calm=0.5, extra=0.12)
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, 0)):
                block_box(p, -width / 2, width / 2, -1.3, 0, h - 0.6, h, "trim", 0.12)
                n = round(width / 8)
                for i in range(n):
                    x = -width / 2 + width * (i + 0.5) / n
                    block_box(p, x - 2.4, x + 2.4, -0.6, -0.1, 0.15, h - 0.75, "hull", 0.1)
                    block_box(p, x - 0.7, x + 0.7, -0.3, -0.02, 0.5, h - 1.0, "lamp", 0.05)
    p.mark((0, 0, 30), (0, 0, -1), (0, 1, 0), min(w, d * 3) * 0.5, min(w, d * 3) * 0.125, "stripes")


def block(w, d, h, hangs):
    p = Part(f"block_{w}x{d}x{h}", (0, 0, 0), None, 0)
    p.uv_size = 32.0 if h > 12 else 16.0
    if hangs:
        girder(p, w, d, h)
    elif h <= 4:
        step(p, w, d, h)
    elif h == 12:
        cargo(p, w, d, h)
    elif w == 14:
        building(p, w, d, h, "fins")
    else:
        building(p, w, d, h)
    p.finish()
    reach = [max(abs(v[k]) for v in p.v) for k in (0, 1)] + [max(v.z for v in p.v)]
    over = max(reach[0] - w / 2, reach[1] - d / 2, reach[2] - h)
    if over > 0.35:
        print(f"{p.name} stands {over:.2f} m out of its block")
    return p


def build_parts():
    return [block(*b) for b in blocks()]


if __name__ == "__main__":
    for b in blocks():
        print(b, block(*b).tris())
