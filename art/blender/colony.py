"""The arena: one stretch of the inside rim of a wheel-shaped colony three kilometres in radius.

Spin gives it gravity, so "up" is toward the hub. The rim climbs away at both ends of the deck and
closes overhead; its open sides look straight out at Earth. The deck is made of 120 m tiles and the
buildings are separate models, so a layout is only a list of names and places.
"""

import math

from mathutils import Vector

from kit import Part, V, rect_ring

RADIUS = 3000.0
SEGMENT = 5.0     # degrees of the rim in one repeated piece
DECK = 1080.0      # half the length of the flat arena deck
TILE = 120.0


def piece(name, seed=0):
    p = Part(name, (0, 0, 0), None, seed)
    p.uv_size = 32.0
    return p


def flat(x0, y0, x1, y1, z=0.0):
    return [V(x0, y0, z), V(x1, y0, z), V(x1, y1, z), V(x0, y1, z)]


def slab(p, x0, y0, x1, y1, z0, z1, mat="hull", size=14, h=0.4, **kw):
    """A plated block standing on the ground."""
    w, d = x1 - x0, y1 - y0
    c = min(w, d) * 0.12
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    with p.at((cx, cy, 0)):
        p.armor([rect_ring(w, w, d / 2, -d / 2, c, z0), rect_ring(w, w, d / 2, -d / 2, c, z1 - c * 0.6),
                 rect_ring(w - c * 1.4, w - c * 1.4, d / 2 - c * 0.7, -d / 2 + c * 0.7, c * 0.8, z1)],
                mat, size, h, 0.3, caps=(None, kw.pop("roof", "hull_dark")), **kw)


def lamps(p, a, b, n, size=0.5, mat="lamp"):
    a, b = Vector(a), Vector(b)
    for i in range(n):
        q = a.lerp(b, (i + 0.5) / n)
        p.box(q, (size, size, size * 0.6), mat, size * 0.15)


def deck_tile(kind):
    p = piece(f"deck_{kind}")
    H = TILE / 2
    p.add(flat(-H, -H, H, H, -0.45), [(0, 1, 2, 3)], "recess", solid=False)
    if p.v and (p.v[p.f[-1][1]] - p.v[p.f[-1][0]]).cross(p.v[p.f[-1][2]] - p.v[p.f[-1][0]]).z < 0:
        p.f[-1] = tuple(reversed(p.f[-1]))
    paint = {"a": lambda u, v: "hull", "b": lambda u, v: "hull_dark" if abs(u - 0.5) < 0.2 else "hull",
             "c": lambda u, v: "hull_dark" if abs(v - 0.5) < 0.12 or abs(u - 0.5) < 0.12 else "hull"}[kind]
    p.cover(flat(-H, -H, H, H, -0.45), paint, 26 if kind == "a" else 19, 0.4, 0.5, calm=0.6, extra=0.12)
    if kind == "b":
        # Runway: lamps set into the deck beside a painted lane.
        for s in (1, -1):
            for i in range(10):
                p.box((s * 26, -H + 6 + i * 12, 0), (0.9, 3.2, 0.14), "lamp", 0.05)
            p.box((s * 23.4, 0, -0.02), (0.7, TILE - 2, 0.12), "trim", 0.03)
        p.mark((0, 24, 9), (0, 0, -1), (0, 1, 0), 14, 28, "arrow")
    if kind == "c":
        p.mark((34, 34, 9), (0, 0, -1), (0, 1, 0), 34, 34, "deck")
        p.mark((0, -52, 9), (0, 0, -1), (0, 1, 0), 60, 9, "stripes")
        for x in (-40, -31, -22):
            slab(p, x, 28, x + 7, 50, -0.5, 1.4, "hull_dark", 6, 0.2)
            p.louvre(flat(x + 0.6, 29, x + 6.4, 49, 1.5), "hull_dark", 12, 1.0)
    p.finish()
    return p


def tower(name, w, d, z, seed, crown=True):
    """A stepped superstructure with lit floors."""
    p = piece(name, seed)
    rng = p.rng
    slab(p, -w * 0.62, -d * 0.62, w * 0.62, d * 0.62, 0, z * 0.13, "hull_dark", 12, 0.5)
    lv = [0.0, 0.3, 0.55, 0.78, 1.0]
    for k in range(4):
        s = 1 - k * 0.17
        z0, z1 = z * lv[k], z * lv[k + 1]
        ox = rng.uniform(-0.06, 0.06) * w
        slab(p, ox - w / 2 * s, -d / 2 * s, ox + w / 2 * s, d / 2 * s, z0, z1 - 1.5, "hull", 15, 0.6,
             calm=0.6, mats={rng.choice((0, 4)): "lit", rng.choice((2, 6)): "lit", 1: "hull_dark", 5: "hull_dark"})
        slab(p, ox - w / 2 * s - 0.7, -d / 2 * s - 0.7, ox + w / 2 * s + 0.7, d / 2 * s + 0.7, z1 - 5, z1 - 2.5, "trim" if k == 2 else "hull_dark", 20, 0.3)
        lamps(p, (ox - w / 2 * s, d / 2 * s + 1.0, z1 - 3.7), (ox + w / 2 * s, d / 2 * s + 1.0, z1 - 3.7), 6, 0.6)
        lamps(p, (ox - w / 2 * s, -d / 2 * s - 1.0, z1 - 3.7), (ox + w / 2 * s, -d / 2 * s - 1.0, z1 - 3.7), 6, 0.6)
        # Service ducts up the corners.
        for sx in (1, -1):
            p.cyl((ox + sx * w * 0.32 * s, d / 2 * s + 0.9, z0), (ox + sx * w * 0.32 * s, d / 2 * s + 0.9, z1 - 6), 0.9, "steel", 10)
    s = 0.49
    for q in range(10):
        x, y = rng.uniform(-w * s / 2, w * s / 2), rng.uniform(-d * s / 2, d * s / 2)
        p.box((x, y, z + 1), (rng.uniform(2, 6), rng.uniform(2, 6), rng.uniform(2, 7)), rng.choice(["hull_dark", "hull", "steel"]), 0.3)
    if crown:
        for x, hh in ((-3, 34), (4, 22), (1, 14)):
            p.lathe((x, 0, z), (x, 0, z + hh), [(0, 0.8), (hh * 0.5, 0.5), (hh * 0.51, 0.3), (hh, 0.12)], "steel", 8)
            p.box((x, 0, z + hh), (0.7, 0.7, 0.7), "heat", 0.1)
    p.mark((0, d, z * 0.18), (0, -1, 0), (0, 0, 1), w * 0.3, w * 0.3, "deck")
    p.finish()
    return p


def hall():
    """A low machine hall: cover for a whole mech."""
    p = piece("hall")
    slab(p, -30, -16, 30, 16, 0, 17, "hull", 10, 0.5, calm=0.6, extra=0.4)
    slab(p, -22, -12, 14, 12, 16, 24, "hull_dark", 9, 0.4)
    for x in (-24, -8, 8):
        slab(p, x, 15, x + 9, 19, 0, 13, "hull_dark", 7, 0.3)
        p.louvre([V(x + 1.4, 19.5, 2), V(x + 7.6, 19.5, 2), V(x + 7.6, 19.5, 11), V(x + 1.4, 19.5, 11)][::-1], "hull_dark", 9, 1.2)
    for i in range(4):
        y = -9 + i * 6
        p.cyl((18, y, 16), (18, y, 27), 2.2, "steel", 18)
        p.lathe((18, y, 27), (18, y, 29.5), [(0, 2.6, "hull_dark"), (0.5, 2.9, "hull_dark"), (2.2, 2.9, "hull_dark"), (2.5, 2.5, "recess"), (1.0, 2.2, "heat")], "hull_dark", 18)
    for y in (-13, 13.5):
        p.pipe([(-29, y, 18), (-10, y, 18.6), (12, y, 18.6), (26, y, 17), (31.5, y, 11), (31.5, y, 0)], 0.9, "steel", 10)
        p.pipe([(-29, y * 0.86, 18), (-10, y * 0.86, 18.2), (27, y * 0.86, 18), (32.5, y * 0.8, 9), (32.5, y * 0.8, 0)], 0.6, "trim", 8)
    lamps(p, (-29, -16.8, 13), (29, -16.8, 13), 9, 0.7)
    p.mark((-18, -30, 8), (0, 1, 0), (0, 0, 1), 12, 9, "number")
    p.mark((8, -30, 4), (0, 1, 0), (0, 0, 1), 22, 5.5, "stripes")
    p.finish()
    return p


def tanks():
    p = piece("tanks")
    slab(p, -20, -12, 20, 12, 0, 2, "hull_dark", 9, 0.3)
    for i, x in enumerate((-12, 0, 12)):
        z = 21
        p.lathe((x, 0, 1.5), (x, 0, z + 5), [(0, 5.4, "hull_dark"), (1, 5.6, "hull_dark"), (2, 5.2, "hull"), (7.9, 5.2, "steel"), (8, 5.45, "steel"),
                (8.8, 5.45, "steel"), (8.9, 5.2, "hull"), (12, 5.2, "trim"), (14.5, 5.2, "hull"), (18, 5.2, "hull"), (20.6, 4.6, "hull"), (22.6, 3.1, "hull_dark"),
                (23.4, 1.4, "steel"), (24.5, 1.2)], "hull", 28)
        for t in range(6):
            a = math.pi * t / 3 + 0.3
            p.beam((x + 5.7 * math.cos(a), 5.7 * math.sin(a), 1.5), (x + 5.5 * math.cos(a), 5.5 * math.sin(a), 19), 0.5, 0.5, "steel", 0.08)
        p.mark((x, -30, 6.5), (0, 1, 0), (0, 0, 1), 4.6, 3.4, "number")
        if i < 2:
            p.pipe([(x, 0, 26), (x + 3, 0, 28.5), (x + 9, 0, 28.5), (x + 12, 0, 26)], 0.6, "steel", 10, ribs=1)
    p.pipe([(-18, 9, 3), (-5, 9.5, 4), (8, 9.5, 4), (19, 8, 3)], 0.7, "trim", 10)
    p.finish()
    return p


def container():
    """A breakable cargo pod, waist high to a mech."""
    p = piece("container")
    p.uv_size = 12.0
    p.box((0, 0, 3.2), (13.6, 5.6, 5.6), "recess", 0.2)
    for s in (1, -1):
        for i in range(7):
            x = -5.7 + i * 1.9
            p.plate([V(x - 0.85, s * 2.8, 0.9), V(x + 0.85, s * 2.8, 0.9), V(x + 0.85, s * 2.8, 5.5), V(x - 0.85, s * 2.8, 5.5)][::-s], "trim" if i in (1, 5) else "hull", 0.22, 0.12, 0.07)
        p.plate([V(s * 6.8, -2.4, 0.9), V(s * 6.8, 2.4, 0.9), V(s * 6.8, 2.4, 5.5), V(s * 6.8, -2.4, 5.5)][::s], "hull_dark", 0.2, 0.1, 0.07)
        for y in (2.75, -2.75):
            p.beam((s * 6.8, y, 0), (s * 6.8, y, 6.2), 0.7, 0.7, "trim", 0.1)
        for z in (0.35, 6.0):
            p.beam((-6.8, s * 2.75, z), (6.8, s * 2.75, z), 0.6, 0.6, "steel", 0.1)
            p.beam((s * 6.8, -2.75, z), (s * 6.8, 2.75, z), 0.6, 0.6, "steel", 0.1)
    for i in range(3):
        p.plate(flat(-6 + i * 4.1, -2.4, -2 + i * 4.1, 2.4, 6.0), "hull", 0.15, 0.12, 0.05)
    p.mark((-1.9, -9, 3.6), (0, 1, 0), (0, 0, 1), 3, 0.75, "code")
    p.finish()
    return p


def dish():
    p = piece("dish")
    slab(p, -7, -7, 7, 7, 0, 7, "hull_dark", 6, 0.3)
    p.lathe((0, 0, 7), (0, 0, 17), [(0, 4.5), (1, 4.5), (1.5, 3.2, "hull"), (8, 2.4, "steel"), (10, 3)], "steel", 20)
    with p.at((0, 0, 19), (38, 0, 24)):
        prof = [(r * r * 0.026, r) for r in (0.5, 4, 7, 10, 12.5, 15)]
        p.lathe((0, 0, 0), (0, 0, 1), [(t - 0.35, r, "hull_dark") for t, r in prof] + [(t, r, "hull") for t, r in reversed(prof)], "hull", 40, closed=True)
        for i in range(16):
            a = 2 * math.pi * i / 16
            p.beam((2 * math.cos(a), 2 * math.sin(a), -0.6), (14.6 * math.cos(a), 14.6 * math.sin(a), 5.0), 0.25, 0.5, "steel", 0.04, up=(0, 0, 1))
        for i in range(3):
            a = 2 * math.pi * i / 3
            p.beam((13 * math.cos(a), 13 * math.sin(a), 4.6), (0, 0, 14), 0.3, 0.3, "steel", 0.05)
        p.cyl((0, 0, 13), (0, 0, 15.5), 1.2, "trim", 14)
        p.box((0, 0, 15.9), (0.8, 0.8, 0.8), "heat", 0.1)
        p.box((0, 0, -2), (5, 5, 3), "hull_dark", 0.4)
    p.finish()
    return p


def gantry():
    """A crane arch a mech can fly under."""
    p = piece("gantry")
    for s in (1, -1):
        for y in (-7, 7):
            p.beam((s * 42, y, 0), (s * 36, y * 0.55, 46), 2.2, 2.2, "trim" if y > 0 else "hull", 0.3)
        for i in range(6):
            t0, t1 = i / 6, (i + 1) / 6
            a = V(42 - 6 * t0, -7 + 3.1 * t0, 46 * t0)
            b = V(42 - 6 * t1, 7 - 3.1 * t1, 46 * t1)
            c = V(42 - 6 * t0, 7 - 3.1 * t0, 46 * t0)
            d = V(42 - 6 * t1, -7 + 3.1 * t1, 46 * t1)
            for u, w in ((a, b), (c, d)):
                p.beam((s * u.x, u.y, u.z), (s * w.x, w.y, w.z), 0.7, 0.7, "steel", 0.1)
        slab(p, s * 42 - 5, -10, s * 42 + 5, 10, 0, 4, "hull_dark", 6, 0.3)
        p.mark((s * 42, -30, 2), (0, 1, 0), (0, 0, 1), 7, 1.8, "stripes")
    for y in (-3.5, 3.5):
        for z in (46, 52):
            p.beam((-40, y, z), (40, y, z), 1.4, 1.4, "hull" if z > 50 else "trim", 0.2)
        for i in range(16):
            x0, x1 = -40 + i * 5, -35 + i * 5
            p.beam((x0, y, 46 if i % 2 else 52), (x1, y, 52 if i % 2 else 46), 0.6, 0.6, "steel", 0.08)
    slab(p, 4, -5.5, 18, 5.5, 40, 47, "hull_dark", 6, 0.3)
    for y in (-2, 2):
        p.cyl((11, y, 24), (11, y, 41), 0.22, "steel", 8)
    p.box((11, 0, 22.5), (4, 7, 3), "trim", 0.4)
    lamps(p, (-38, 0, 45), (38, 0, 45), 10, 0.9)
    p.finish()
    return p


def radiators():
    p = piece("radiators")
    slab(p, -4, -26, 4, 26, 0, 5, "hull_dark", 7, 0.3)
    for i in range(6):
        y = -21 + i * 8.4
        with p.at((0, y, 5), (0, 0, 0)):
            p.beam((0, 0, 0), (0, 0, 22), 1.4, 1.0, "steel", 0.15)
            for s in (1, -1):
                for k in range(5):
                    z = 2.5 + k * 4
                    p.plate([V(s * 1.0, 0.3, z), V(s * 10.5, 0.3, z), V(s * 10.5, 0.3, z + 3.7), V(s * 1.0, 0.3, z + 3.7)][::-s], "accent" if k % 2 else "bone", 0.3, 0.1, 0.08)
                    p.plate([V(s * 1.0, 0.2, z), V(s * 10.5, 0.2, z), V(s * 10.5, 0.2, z + 3.7), V(s * 1.0, 0.2, z + 3.7)][::s], "accent" if k % 2 else "bone", 0.3, 0.1, 0.08)
    p.finish()
    return p


def mast():
    p = piece("mast")
    slab(p, -2.4, -2.4, 2.4, 2.4, 0, 3, "hull_dark", 3, 0.2)
    p.lathe((0, 0, 3), (0, 0, 34), [(0, 0.9), (10, 0.7), (10.1, 0.55), (31, 0.4)], "steel", 12)
    for a in range(4):
        with p.at((0, 0, 32), (0, 0, a * 90)):
            p.box((1.6, 0, 0), (1.8, 2.6, 2.2), "hull_dark", 0.2, rot=(0, 28, 0))
            p.box((2.45, 0, -0.45), (0.2, 2.1, 1.6), "lamp", 0.05, rot=(0, 28, 0))
    p.finish()
    return p


def wall():
    """The parapet along the open sides of the deck."""
    p = piece("wall")
    p.armor([rect_ring(TILE - 0.6, TILE - 0.6, 5, -6, 1, -2), rect_ring(TILE - 0.6, TILE - 0.6, 5, -6, 1, 5),
             rect_ring(TILE - 0.6, TILE - 0.6, 1.5, -6, 0.8, 11)], "hull", 14, 0.5, 0.4, caps=(None, "trim"), calm=0.6)
    for i in range(6):
        x = -50 + i * 20
        slab(p, x - 2.5, -7, x + 2.5, 5.6, 0, 14, "hull_dark", 6, 0.3)
        p.box((x, 0, 14.6), (1.6, 3, 0.8), "lamp", 0.15)
    p.finish()
    return p


def ring_segment(kind, seed):
    """One piece of the rim, built flat at the origin with the hub straight up."""
    p = piece(f"ring_{kind}", seed)
    rng = p.rng
    L = 2 * RADIUS * math.sin(math.radians(SEGMENT / 2)) + 2
    p.uv_size = 48.0
    H, W = L / 2, 1100.0
    p.loft([rect_ring(L, L, W - 60, -W + 60, 1, -170), rect_ring(L, L, W, -W, 1, -90), rect_ring(L, L, W, -W, 1, -1)], "hull_dark")
    p.cover(flat(-H, -W, H, W, -1.0), lambda u, v: rng.choice(["hull", "hull", "hull_dark"]), 90, 1.5, 2.0, calm=0.5, extra=0.1)
    for s in (1, -1):
        # Side walls.
        y0, y1 = sorted((s * (W - 26), s * W))
        slab(p, -H, y0, H, y1, -1, 42, "hull", 60, 1.5, calm=0.6, mats={0: "lit", 4: "lit"})
        # Under-hull plating, seen across the ring.
        q = [V(-H, s * W, -88), V(H, s * W, -88), V(H, s * W, -4), V(-H, s * W, -4)]
        p.cover(q[::-s], lambda u, v: "trim" if v > 0.85 else rng.choice(["hull", "hull_dark", "lit"]), 60, 1.5, 1.5, calm=0.5, extra=0.1)
    p.cover([V(-H, W - 60, -170.5), V(H, W - 60, -170.5), V(H, -W + 60, -170.5), V(-H, -W + 60, -170.5)],
            lambda u, v: rng.choice(["hull", "hull_dark"]), 110, 2.0, 2.0, calm=0.5, extra=0.05)
    # The city along the floor.
    # It keeps to blocks and streets, low for the most part, with towers bunched together.
    downtown = rng.uniform(-W * 0.6, W * 0.6)
    for k in range(5 * 26):
        x, y = -H + 26 + (k % 5) * (2 * H - 52) / 4, -W + 75 + (k // 5) * (2 * W - 150) / 25
        near = max(0.0, 1 - abs(y - downtown) / 260)
        if min(abs(y), abs(abs(y) - 520)) < 24 or rng.random() < 0.22:
            continue
        w, d = rng.uniform(26, 44), rng.uniform(40, 68)
        z = rng.uniform(8, 22) + near * rng.choice([0, 25, 60, 110]) * rng.uniform(0.6, 1.2)
        m = rng.choice(["hull", "hull", "hull_dark"]) if z < 26 else rng.choice(["lit", "lit", "hull"])
        p.box((x, y, z / 2), (w, d, z), m, 1.2)
        if z > 30:
            p.box((x + rng.uniform(-5, 5), y, z + 6), (w * 0.6, d * 0.55, 12), "lit", 0.8)
    for k in range(3):
        y = (-1, 0, 1)[k] * 520
        p.box((0, y, 0.5), (L, 9, 2), "hull_dark", 0.4)
        lamps(p, (-H, y, 2), (H, y, 2), 14, 3)
    if kind == "b":
        p.box((0, 0, 60), (60, 90, 120), "hull", 4)
        p.box((0, 0, 126), (44, 70, 14), "lit", 2)
    return p


def end_wall():
    """Closes one end of the deck, where the rim climbs away. It faces +y here."""
    p = piece("end_wall")
    p.uv_size = 48.0
    W = 1100.0
    top = RADIUS - math.sqrt(RADIUS ** 2 - DECK ** 2)
    p.loft([rect_ring(2 * W, 2 * W, 0, -80, 2, -90), rect_ring(2 * W, 2 * W, 0, -80, 2, top)], "hull_dark")
    n = 13
    for i in range(n):
        x0 = -W + i * 2 * W / n
        x1 = x0 + 2 * W / n
        gate = i % 4 == 1
        if gate:
            slab(p, x0 + 2, -2, x0 + 16, 12, 0, top + 14, "hull", 30, 1.0)
            slab(p, x1 - 16, -2, x1 - 2, 12, 0, top + 14, "hull", 30, 1.0)
            slab(p, x0 + 14, -2, x1 - 14, 10, top - 16, top + 8, "trim", 30, 1.0)
            q = [V(x0 + 16, 0.5, 0), V(x1 - 16, 0.5, 0), V(x1 - 16, 0.5, top - 16), V(x0 + 16, 0.5, top - 16)]
            p.cover(q[::-1], "hull_dark", 36, 1.2, 0.8, calm=0.4)
            lamps(p, (x0 + 18, 10.5, top - 12), (x1 - 18, 10.5, top - 12), 6, 1.6)
            p.mark(((x0 + x1) / 2, 60, 28), (0, -1, 0), (0, 0, 1), 34, 34, "deck")
            p.mark(((x0 + x1) / 2, 60, 5), (0, -1, 0), (0, 0, 1), 56, 7, "stripes")
        else:
            slab(p, x0 + 1, -2, x1 - 1, p.rng.uniform(5, 16), 0, top - p.rng.uniform(4, 22), "hull", 52, 1.0, calm=0.5,
                 mats={0: p.rng.choice(["lit", "hull"])}, extra=0.2)
            slab(p, x0 + 8, -2, x1 - 8, 4, top - 24, top + p.rng.uniform(2, 14), "hull_dark", 40, 0.8, mats={0: "lit"})
            for x in (x0 + 12, x1 - 12):
                p.cyl((x, 17, 0), (x, 17, top - 30), 1.8, "steel", 12)
    p.finish()
    return p


def spoke():
    """One of the great columns between rim and hub. Its foot is at the origin."""
    p = piece("spoke")
    p.uv_size = 64.0
    top = RADIUS - 330
    slab(p, -120, -120, 120, 120, -5, 60, "hull", 50, 2, calm=0.5)
    slab(p, -95, -95, 95, 95, 55, 130, "hull_dark", 40, 2, mats={0: "lit", 2: "lit", 4: "lit", 6: "lit"})
    levels = 9
    for i in range(levels):
        z0 = 125 + (top - 125) * i / levels
        z1 = 125 + (top - 125) * (i + 1) / levels
        p.armor([rect_ring(100, 100, 50, -50, 26, z0), rect_ring(100, 100, 50, -50, 26, z1 - 46)], "hull", 75, 2.5, 2.0, calm=0.6, extra=0.1,
                mats={2: "lit", 6: "lit", 1: "hull_dark", 5: "hull_dark"})
        p.armor([rect_ring(126, 126, 63, -63, 34, z1 - 48), rect_ring(134, 134, 67, -67, 36, z1 - 24), rect_ring(126, 126, 63, -63, 34, z1)],
                "hull_dark", 50, 2, 2, mats={(0, i): "trim" for i in range(8)} if i % 3 == 0 else None)
        for a in range(4):
            with p.at(rot=(0, 0, 90 * a)):
                p.box((0, 69, z1 - 24), (8, 4, 8), "heat" if a % 2 else "lamp", 0.6)
                for x in (-20, 20):
                    p.beam((x, 56, z0), (x, 56, z1 - 46), 7, 9, "steel", 1)
    return p


def hub():
    """The hub, built about its own middle with the colony's axle along y."""
    p = piece("hub")
    p.uv_size = 64.0
    p.lathe((0, -900, 0), (0, 900, 0), [(0, 120, "hull_dark"), (10, 150, "hull"), (260, 150, "trim"), (290, 210, "hull"), (560, 230, "hull"), (570, 330, "hull_dark"),
            (620, 350, "hull"), (860, 350, "lit"), (940, 350, "hull"), (1180, 350, "hull_dark"), (1230, 330, "hull"), (1240, 230, "hull"), (1510, 210, "trim"),
            (1540, 150, "hull"), (1790, 150, "hull_dark"), (1800, 120)], "hull", 48)
    for i in range(24):
        a = 2 * math.pi * i / 24
        p.beam((236 * math.cos(a), -600, 236 * math.sin(a)), (236 * math.cos(a), -340, 236 * math.sin(a)), 16, 14, "hull_dark", 2, up=(math.cos(a), 0, math.sin(a)))
        p.beam((236 * math.cos(a), 340, 236 * math.sin(a)), (236 * math.cos(a), 600, 236 * math.sin(a)), 16, 14, "hull_dark", 2, up=(math.cos(a), 0, math.sin(a)))
    return p


def build_parts():
    return [deck_tile("a"), deck_tile("b"), deck_tile("c"), tower("tower_a", 46, 40, 165, 1), tower("tower_b", 36, 52, 110, 2),
            tower("tower_c", 30, 30, 70, 3), hall(), tanks(), container(), dish(), gantry(), radiators(), mast(), wall(),
            ring_segment("a", 1), ring_segment("b", 2), ring_segment("c", 3), end_wall(), spoke(), hub()]
