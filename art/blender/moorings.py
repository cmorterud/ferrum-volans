"""What a war brings to the foot of the cable: crawlers that wade in to cut it, the siege guns behind them, and the
last lift that leaves.

The simulation collides with a few blocks for each, in stand.rs. +y here is -z in the game, which is ahead for
whatever moves, and every foot is at the origin.

A crawler is a hundred and twenty metres long and has to look it next to a mech of eighteen: rails, lamps and windows
that somebody could stand behind, and links in its tracks as large as a car.
"""

import math

import cape
from arena import block_box, out, up
from kit import Part, V
from spaceport import SHIP, breaker, breaker_gun, finish
from tether import CALM, car, octagon



def across(x0, x1, points):
    """A slice of something that is the same all the way from x0 to x1, by its outline seen from the side."""
    return [[V(x, y, z) for y, z in points] for x in (x0, x1)]


def track(p, s, broken=0):
    """One of the two that it wades on: twenty metres wide, a link every three and a half."""
    a, b = s * 14, s * 34
    x0, x1 = min(a, b), max(a, b)
    side = [(-54, 5), (-47, 0), (47, 0), (55, 6), (56, 9), (48, 13.6), (-48, 13.6), (-56, 8)]
    p.loft(across(x0 + 0.8, x1 - 0.8, side), "recess")
    for a, b in zip(side, side[1:] + side[:1]):
        a, b = V((x0 + x1) / 2, *a), V((x0 + x1) / 2, *b)
        n = max(1, round((b - a).length / 3.5))
        for i in range(n):
            if broken and p.rng.random() < broken:
                continue
            p.beam(a.lerp(b, (i + 0.08) / n), a.lerp(b, (i + 0.92) / n), 19.6, 1.5, "warden_dark", 0.2, up=(0, 0, 1) if abs((b - a).normalized().z) < 0.7 else (0, 1, 0))
    for y in range(-44, 45, 11):
        # Its wheels, seen from the side.
        p.cyl((x0 + 0.1, y, 6.4), (x1 - 0.1, y, 6.4), 4.6, "steel", 20)
        p.cyl((x0 - 0.3, y, 6.4), (x1 + 0.3, y, 6.4), 1.6, "warden_band", 12)


def guard(p, s):
    """The plates over a track, and what hangs down beside it."""
    x0, x1 = (13, 34) if s > 0 else (-34, -13)
    p.armor([[V(x, y, z) for x, y in ((x0, -57), (x1, -57), (x1, 57), (x0, 57))] for z in (13.4, 15)], "warden", 11, 0.4, 0.3, **CALM, caps=(None, "warden_dark"))
    edge = s * 34
    n = 7
    for i in range(n):
        y0, y1 = -50 + 100 * i / n, -50 + 100 * (i + 1) / n
        if i in (1, 3, 5):
            continue
        with p.at((edge, 0, 0), rot=(0, 0, -90 * s)):
            q = out(-y1 * s if s > 0 else y0, -y0 * s if s > 0 else y1, 8.2, 15, -0.7)
            p.cover(q, "warden" if i % 4 else "warden_band", 9, 0.6, 0.35, **CALM)


def hull(p):
    # The body between the tracks and over them: a slab with a raked bow.
    rings = [[V(w, y, z), V(-w, y, z), V(-w, y2, z), V(w, y2, z)] for w, y, y2, z in ((27, 50, -50, 11), (30, 60, -52, 17), (30, 58, -52, 28), (25, 50, -48, 33.6))]
    p.armor(rings, "warden", 13, 0.7, 0.4, **CALM, caps=("warden_dark", None), mats={0: "warden_dark", (1, 0): "warden_band"})
    p.cover(up(-23, 23, -46, 48, 33.4), lambda u, v: "warden_dark" if (int(u * 5) + int(v * 9)) % 3 else "warden", 12, 0.5, 0.4, **CALM)
    for s in (1, -1):
        # Windows and lamps along it, over the tracks.
        for y in range(-44, 45, 8):
            block_box(p, s * 30 - 0.6, s * 30 + 0.7, y - 2.4, y + 2.4, 21.6, 23.4, "warden_lit" if (y // 8) % 3 else "recess", 0.05)
        block_box(p, s * 30 - 0.4, s * 30 + 1.0, -50, 56, 25.4, 26.6, "warden_band", 0.2)
        # A rail to stand behind.
        for y in range(-44, 49, 6):
            p.beam((s * 23.6, y, 33.6), (s * 23.6, y, 36), 0.3, 0.3, "steel", 0.05)
        p.beam((s * 23.6, -46, 36), (s * 23.6, 48, 36), 0.35, 0.35, "steel", 0.05)
        # What drives it, with its exhausts.
        p.louvre([V(s * 21, -47, 33.9), V(s * 9, -47, 33.9), V(s * 9, -26, 33.9), V(s * 21, -26, 33.9)] if s < 0 else [V(9, -47, 33.9), V(21, -47, 33.9), V(21, -26, 33.9), V(9, -26, 33.9)], "warden_dark", 7, 1.2)
        for k in range(3):
            p.lathe((s * 24, -50 + k * 5, 30), (s * 24, -50 + k * 5, 44), [(0, 1.9, "warden_dark"), (11, 1.7, "steel"), (12, 2.2, "warden_dark"), (14, 2.2, "warden_dark"), (14, 1.4, "recess"), (11, 0.2, "recess")], "steel", 12)


def bridge(p):
    """Where it is steered from, at its stern. +y is ahead, so its windows look that way."""
    p.armor([octagon(36, 24, 4, 33.4), octagon(36, 24, 4, 42), octagon(31, 20, 4, 44), octagon(34, 22, 4, 45.4), octagon(34, 22, 4, 50), octagon(28, 17, 4, 53.4)], "warden", 9, 0.5, 0.3, **CALM,
            caps=(None, "warden_dark"), mats={2: "warden_dark", (3, 0): "warden_lit", (3, 1): "warden_lit", (3, 7): "warden_lit", (3, 2): "warden_lit", (3, 6): "warden_lit", (0, 0): "warden_band"})
    for x in (-10, 10):
        p.beam((x, 0, 53), (x, 0, 66 + x * 0.3), 0.6, 0.6, "steel", 0.1)
        for z in (57, 61):
            p.beam((x - 3, 0, z), (x + 3, 0, z), 0.3, 0.3, "steel", 0.05)
    p.lathe((0, -3, 53), (0, -3, 58), [(0, 3), (1, 5), (3, 5), (5, 2)], "warden_dark", 18)


def jaws(p):
    """What it cuts the cable with: an arm on each side of its bow, with the bearings of a saw between them."""
    for s in (1, -1):
        p.armor([[V(s * 9 + x, y, z) for x, z in ((2.6, high), (-2.6, high), (-2.6, low), (2.6, low))] for y, low, high in ((44, 15, 27), (60, 13, 27), (76, 14, 22))], "warden", 8, 0.4, 0.3, **CALM, mats={0: "warden_band"}, caps=("warden_dark", "warden_dark"))
        p.cyl((s * 5.6, 72, 18), (s * 12.6, 72, 18), 3.4, "steel", 18)
        p.piston((s * 9, 52, 31), (s * 9, 68, 23.4), 1.3)


def crawler():
    p = Part("crawler", (0, 0, 0), None, 1)
    p.uv_size = 24.0
    for s in (1, -1):
        track(p, s)
        guard(p, s)
    hull(p)
    with p.at((0, -34, 0)):
        bridge(p)
    jaws(p)
    # What the mast stands in: four feet round a socket that glows with what comes down.
    with p.at((0, 6, 0)):
        p.armor([octagon(18, 18, 4, 33.4), octagon(18, 18, 4, 36), octagon(13, 13, 3, 39.4)], "warden_band", 7, 0.4, 0.3, **CALM, caps=(None, "warden_dark"))
        for turn in (45, 135, 225, 315):
            with p.at(rot=(0, 0, turn)):
                p.pipe([V(0, 6, 38), V(0, 11, 40), V(0, 15, 36), V(0, 17, 33.5)], 0.9, "steel", 8, ribs=1)
    return finish(p, SHIP)


def saw():
    """The disc between its jaws. Its axle runs along x through the origin."""
    p = Part("crawler_saw", (0, 0, 0), None, 2)
    p.uv_size = 16.0
    p.lathe((-2.4, 0, 0), (2.4, 0, 0), [(0, 5.5, "warden_dark"), (1.2, 6, "warden_dark"), (1.7, 14.6, "steel"), (2.0, 16.4, "steel"), (2.8, 16.4, "steel"), (3.1, 14.6, "steel"), (3.6, 6, "warden_dark"), (4.8, 5.5, "warden_dark")], "steel", 40)
    for i in range(20):
        with p.at(rot=(i * 18, 0, 0)):
            p.box((0, 17, 0.6), (2.2, 3.0, 1.8), "warden_band" if i % 5 == 0 else "steel", 0.3, taper=(0.6, 0.5))
            if i % 2:
                block_box(p, -1.4, 1.4, 11.6, 13.2, -0.5, 0.5, "grave_hot", 0.05)
    return finish(p, SHIP)


def mast():
    """What leads a surge away from it: forty-eight metres of rod and insulators, with a crown that sparks. It has to
    be the first thing that anybody sees of a crawler."""
    p = Part("mast", (0, 0, 0), None, 3)
    p.uv_size = 16.0
    profile = [(0, 4.6, "warden_dark"), (2, 4.6, "warden_band"), (3.4, 3.4, "warden_dark")]
    for k in range(7):
        z = 4 + k * 5
        wide = 4.4 - k * 0.26
        profile += [(z, 1.7, "steel"), (z + 0.6, wide, "warden_lit" if k % 2 == 0 else "bone"), (z + 1.6, wide, "warden_lit" if k % 2 == 0 else "bone"), (z + 2.6, 1.7, "steel")]
    profile += [(39.6, 1.3, "steel"), (40.4, 2.6, "grave_hot"), (43, 2.6, "grave_hot"), (44, 1.0, "steel"), (51, 0.3, "steel")]
    p.lathe((0, 0, 0), (0, 0, 51), profile, "steel", 22)
    for i in range(6):
        with p.at(rot=(0, 0, i * 60)):
            p.pipe([V(0, 1.4, 40), V(0, 5.4, 41), V(0, 6.6, 45), V(0, 5.0, 49)], 0.45, "steel", 7)
            block_box(p, -0.7, 0.7, 4.2, 5.6, 48.6, 50, "grave_hot", 0.1)
    for turn in (0, 120, 240):
        with p.at(rot=(0, 0, turn)):
            p.beam((0, 8, 0.4), (0, 1.6, 17), 0.8, 0.8, "warden_dark", 0.1, up=(1, 0, 0))
    paints = {**SHIP, "bone": "bone"}
    return finish(p, paints)


def wreck():
    """What a surge leaves of one: its back is broken, and it glows inside."""
    p = Part("crawler_wreck", (0, 0, 0), None, 4)
    p.uv_size = 24.0
    for s in (1, -1):
        with p.at((0, 0, -2.6), rot=(0, s * 3, s * 2.4)):
            track(p, s, 0.3)
    # Two halves that fell away from each other, open where they were one.
    for s, y, tip in ((1, 34, -11), (-1, -30, 8)):
        with p.at((0, y, 2), rot=(tip, 5 * s, 4 * s)):
            rings = [[V(w, 24, z), V(-w, 24, z), V(-w, -22, z), V(w, -22, z)] for w, z in ((26, 4), (29, 9), (28, 17), (21, 20))]
            p.armor(rings, "warden_dark", 13, 0.7, 0.5, **CALM, caps=("warden_dark", "warden_dark"), mats={2: "warden", 3: "warden"}, skip=(2 if s > 0 else 0,))
            for x in range(-24, 25, 6):
                h = p.rng.uniform(8, 21)
                p.beam((x, -s * 22, 2), (x + p.rng.uniform(-3, 3), -s * p.rng.uniform(24, 31), h), 1.2, 1.8, "steel", 0.15)
    block_box(p, -22, 22, -6, 10, 0, 9, "grave_hot", 0.4)
    for _ in range(22):
        x, y = p.rng.uniform(-30, 30), p.rng.uniform(-44, 46)
        with p.at((x, y, p.rng.uniform(8, 19)), rot=(p.rng.uniform(-50, 50), p.rng.uniform(-50, 50), p.rng.uniform(0, 180))):
            p.box((0, 0, 0), (p.rng.uniform(5, 12), p.rng.uniform(3, 7), 1.1), p.rng.choice(["warden", "warden_dark", "warden_band"]), 0.2)
    with p.at((8, -38, 12), rot=(-16, 24, 8)):
        with p.at((0, 0, -33)):
            bridge(p)
    return finish(p, SHIP)


def stay():
    """What a tower or a bridge hangs on, and what to shoot to have it come down: a clamp round three bolts under so much
    strain that they glow."""
    p = Part("stay", (0, 0, 0), None, 5)
    p.uv_size = 16.0
    p.lathe((0, 0, 0), (0, 0, 24), [(0, 8, "hull_dark"), (0.8, 10.4, "trim"), (3.4, 10.4, "trim"), (4.4, 8.4, "hull_dark"), (5.4, 6.2, "hull_dark"), (18.6, 6.2, "hull_dark"), (19.6, 8.4, "hull_dark"), (20.6, 10.4, "trim"), (23.2, 10.4, "trim"), (24, 8, "hull_dark")], "hull", 24)
    for i in range(6):
        with p.at(rot=(0, 0, i * 60)):
            p.cyl((0, 8.2, 3), (0, 8.2, 21), 1.5, "heat" if i % 2 == 0 else "steel", 12)
            p.box((0, 9.6, 12), (3.2, 2.6, 5.4), "bone", 0.4)
            block_box(p, -0.8, 0.8, 10.7, 11.2, 10.4, 13.6, "heat", 0.1)
    return finish(p, {})


def platform():
    """The last lift: a plate for one mech, held to the cable by two arms ahead of it. Whoever stands on it stands at the
    origin."""
    p = Part("lift", (0, 0, 0), None, 6)
    p.uv_size = 16.0
    p.armor([octagon(30, 30, 6, -4), octagon(32, 32, 6, -2.4), octagon(32, 32, 6, -0.4)], "hull", 8, 0.4, 0.3, **CALM, caps=("hull_dark", "hull_dark"), mats={1: "trim"})
    p.cover(up(-14.4, 14.4, -14.4, 14.4, -0.45), lambda u, v: "hull_dark" if (int(u * 4) + int(v * 4)) % 2 else "hull", 7, 0.35, 0.3, **CALM)
    p.mark((0, 0, 20), (0, 0, -1), (0, 1, 0), 18, 18, "deck")
    for turn in (0, 90, 180, 270):
        with p.at(rot=(0, 0, turn)):
            block_box(p, -9, 9, 15.0, 15.8, -0.2, 0.3, "lamp", 0.05)
            for x in (-9, 9):
                p.beam((x, 15.2, -0.4), (x, 15.6, 3.4), 0.7, 0.7, "trim", 0.1)
            if turn != 180:
                p.beam((-9, 15.6, 3.2), (9, 15.6, 3.2), 0.5, 0.5, "steel", 0.08)
    for s in (1, -1):
        # The arms, and the wheels at their ends that run on the cable.
        p.beam((s * 8, 14, -2.4), (s * 8, 23, 1), 2.6, 3.4, "hull_dark", 0.4, up=(0, 0, 1))
        p.armor([[V(s * 8 + x, y, z) for x, y in ((2.4, 24.6), (-2.4, 24.6), (-2.4, 20.4), (2.4, 20.4))] for z in (-9, 13)], "bone", 6, 0.4, 0.3, **CALM, caps=("hull_dark", "hull_dark"))
        for z in (-6, 2, 10):
            p.cyl((s * 8 - 3.2, 24, z), (s * 8 + 3.2, 24, z), 2.0, "steel", 16)
        block_box(p, s * 8 - 0.6, s * 8 + 0.6, 19.9, 20.5, -5, 11, "lamp", 0.05)
    # What it falls back on: four small engines under it.
    for x in (-10, 10):
        for y in (-10, 10):
            p.nozzle((x, y, -3.6), (0, 0, -1), 2.2, 3.2, 10)
    return finish(p, {})


def ferry():
    """One of the boats that bring the last of the people, for far off: two hulls, a house full of windows and a deck of
    lamps. Seventy metres."""
    p = Part("ferry", (0, 0, 0), None, 7)
    p.uv_size = 24.0
    for s in (1, -1):
        p.loft([[V(s * 8 + x, y, z) for x, z in ((w, 5), (-w, 5), (-w * 0.5, -1), (w * 0.5, -1))] for y, w in ((-34, 3.6), (22, 3.8), (36, 0.4))], "bone")
    block_box(p, -12, 12, -34, 26, 4.6, 6.4, "hull_dark", 0.3)
    for k, (w, y0, y1) in enumerate(((10.5, -30, 20), (8.6, -26, 14), (6, -8, 8))):
        z = 6.4 + k * 4
        block_box(p, -w, w, y0, y1, z, z + 3.6, "bone", 0.3)
        for s in (1, -1):
            block_box(p, s * w - 0.15, s * w + 0.15, y0 + 1.5, y1 - 1.5, z + 1.2, z + 2.6, "lamp", 0.02)
        block_box(p, -w + 1, w - 1, y1 - 0.05, y1 + 0.15, z + 1.2, z + 2.6, "lamp", 0.02)
    p.beam((0, -14, 18), (0, -16, 27), 2.4, 5, "trim", 0.3)
    return finish(p, {})


def build_parts():
    gun = [breaker(), breaker_gun(), finish(cape.gun_base(), SHIP), finish(cape.head("scythe", cape.scythe), SHIP)]
    return [crawler(), saw(), mast(), wreck(), stay(), platform(), ferry()] + gun


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        total += part.tris()
        low = [min(v[k] for v in part.v) for k in range(3)]
        high = [max(v[k] for v in part.v) for k in range(3)]
        print(f"{part.name:18} {part.tris():7}", *(f"{a:.0f}..{b:.0f}" for a, b in zip(low, high)))
    print("total", total)
