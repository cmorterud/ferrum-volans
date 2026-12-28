"""The end of the drum, whose wall is broken open: the torn wall, the doors that are to close the hole, the machine
that stands in it, its cables' anchors, the ground up to it, and what the air carries out.

The city in front of it is made of the buildings of drum.py. Where things stand is read from the simulation's source.
In here the wall's inner face is at y = 800 and the city lies toward -y.
"""

import math
import re
from pathlib import Path

import cape
import drum
from arena import block_box
from drum import lane, lie, tree
from kit import SLOT, Part, V, normal_of

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/bulkhead.rs"
WALL, THICK, MOUTH = 800.0, 40.0, 230.0
# The hole is this high, and a great arch frames it.
HIGH, ARCH = 640.0, 800.0
# The doors: as wide as the simulation has them, and higher than anybody flies.
DOOR, TALL, SLAB = 240.0, 676.0, 22.0
HALF = 1000.0


def face(p, corners, mat, want):
    """One flat face that looks along `want`."""
    p.add(corners, [tuple(range(len(corners)))], mat, solid=False)
    if normal_of([p.v[i] for i in p.f[-1]]).dot(p.xf[-1].to_3x3() @ V(*want)) < 0:
        p.f[-1] = tuple(reversed(p.f[-1]))


def noise(a, *waves):
    return sum(size * math.sin(a * often + shift) for size, often, shift in waves)


def edge(k, n=150):
    """The torn edge of the hole, seen from the city: from the ground on one side over the top to the other."""
    a = math.pi * k / n
    c, s = math.cos(a), math.sin(a)
    # Nearly square at the bottom and round at the top.
    x = math.copysign(abs(c) ** 0.42, c) * (MOUTH + 6)
    z = abs(s) ** 0.62 * HIGH
    ragged = noise(a, (17, 11, 0.4), (13, 29, 1.9), (7, 53, 0.2), (4, 81, 2.2))
    # Outward only where somebody can touch it. Whole plates went, so it goes in steps.
    ragged = 0.55 * ragged + 0.45 * round(ragged / 12) * 12
    push = min(abs(ragged) * 1.35, 44) if z < 480 else ragged * 2.0 - 14
    d = V(c, 0, s * 0.8 + 0.05).normalized()
    return x + d.x * push, max(0.0, z + d.z * push)


def wall():
    """The wall round the hole, up to an arch that frames it. Further off it is painted into the sky."""
    p = Part("breach_wall", (0, 0, 0), None, 0)
    p.uv_size = 16.0
    rng = p.rng
    n = 150
    ring = [edge(k, n) for k in range(n + 1)]
    with p.at(loc=(0, WALL, 0)):
        # From the torn edge to a frame of plates: x is as the city sees it, and the face looks along -y.
        frame = []
        for x, z in ring:
            a = math.atan2(z, x)
            c, s = math.cos(a), math.sin(a)
            far = min(286 / max(abs(c), 1e-6), 700 / max(s, 1e-6))
            frame.append((c * far, s * far))
        for k in range(n):
            (ax, az), (bx, bz) = ring[k], ring[k + 1]
            (cx, cz), (dx, dz) = frame[k], frame[k + 1]
            for t0, t1, mat, y0, y1 in ((0.0, 0.3, "burnt", -1.5, 0.5), (0.3, 1.0, "hull_dark", 0.5, 0.0)):
                def at(x0, z0, x1, z1, t, y):
                    return V(x0 + (x1 - x0) * t, y, z0 + (z1 - z0) * t)
                face(p, [at(ax, az, cx, cz, t0, y0), at(bx, bz, dx, dz, t0, y0), at(bx, bz, dx, dz, t1, y1), at(ax, az, cx, cz, t1, y1)], mat, (0, -1, 0))
        # What is under it: decks, pipes and frames, cut open.
        layers = [(-1.5, 0, "hull"), (1.5, 5, "recess"), (3, 2, "steel"), (5, 8, "burnt"), (12, 6, "recess"), (13, 10, "hull_dark"), (16, 5, "burnt"),
                  (24, 7, "recess"), (25, 12, "steel"), (28, 8, "burnt"), (36, 9, "ship_dark"), (THICK, 4, "ship_dark"), (THICK + 3, 14, "burnt")]
        for (y0, i0, mat), (y1, i1, _) in zip(layers, layers[1:]):
            for k in range(n):
                q = []
                for j, i, y in ((k, i0, y0), (k + 1, i0, y0), (k + 1, i1, y1), (k, i1, y1)):
                    x, z = ring[j]
                    d = V(x, 0, z * 0.7).normalized()
                    shake = 2.4 * math.sin(j * 7.3 + y * 3.1)
                    q.append(V(x + d.x * (i + shake), y, z + d.z * (i + shake)))
                mid = sum(q, V(0, 0, 0)) / 4
                face(p, q, mat, (-mid.x, -20, 300 - mid.z))
        # Its other side, for whoever is blown out of it.
        for k in range(n):
            q = []
            for j, far in ((k, 0), (k + 1, 0), (k + 1, 1), (k, 1)):
                x, z = ring[j]
                d = V(x, 0, z * 0.7).normalized()
                a = math.pi * j / n
                q.append(V(1500 * math.cos(a), THICK + 3, 1200 * math.sin(a)) if far else V(x + d.x * 14, THICK + 3, z + d.z * 14))
            face(p, q, "hull_dark", (0, 1, 0))
        # Decks that end in the open, every 18 m, with something of what was on them.
        for level in range(1, 34):
            z = level * 18.0
            for side in (1, -1):
                k = min(range(n // 2 + 1), key=lambda k: abs(ring[k][1] - z))
                x = abs(ring[k][0])
                long = rng.uniform(3, 15) * (0.6 if z < 480 else 1.6)
                block_box(p, *sorted((side * (x - long), side * (x + 14))), 6, 36, z - 0.7, z + 0.7, "steel", 0.1)
                for _ in range(3):
                    y, w = rng.uniform(8, 33), rng.uniform(1, 3)
                    block_box(p, *sorted((side * (x - long * rng.uniform(0.2, 1.3)), side * (x + 10))), y, y + w, z - 2.6, z - 1.0, rng.choice(["hull_dark", "steel", "burnt"]), 0.1)
                if level % 3 == 0:
                    block_box(p, *sorted((side * (x + 1), side * (x + 3))), 10, 30, z + 3, z + 4, "lamp", 0.05)
        # Frames that were bent outward as the air went.
        for k in range(4, n - 3, 7):
            x, z = ring[k]
            if z < 30:
                continue
            d = V(-x, 0, 220 - z).normalized()
            reach = rng.uniform(10, 24) if z < 470 else rng.uniform(26, 70)
            a = V(x - d.x * 9, 14, z - d.z * 9)
            b = a + d * reach * 0.7 + V(0, reach * 0.35, 0)
            c = b + d * reach * 0.3 + V(0, reach * rng.uniform(0.7, 1.2), 0)
            p.beam(a, b, 2.6, 3.4, "steel", 0.2)
            p.beam(b, c, 2.2, 3.0, "burnt", 0.2)
        # Glowing where it tore last.
        for k in range(6, n - 6):
            if noise(k, (1, 0.21, 0.3), (1, 0.083, 2)) > 0.75:
                (ax, az), (bx, bz) = ring[k], ring[k + 1]
                face(p, [V(ax, -1.7, az), V(bx, -1.7, bz), V(bx * 1.007, -1.7, bz * 1.004), V(ax * 1.007, -1.7, az * 1.004)], "heat", (0, -1, 0))
        plates(p, rng)
        arch(p)
    return p


def plates(p, rng):
    """The whole part of the wall: ribs from the ground up, galleries across, and plates and windows between."""
    wide, high = 52.0, 60.0
    for i in range(-15, 15):
        for j in range(13):
            x0, z0 = i * wide, j * high
            x1, z1 = x0 + wide, z0 + high
            far = max(math.hypot(x, z) for x in (x0, x1) for z in (z0, z1))
            if far > ARCH + 30 or (max(x0, -286) < min(x1, 286) and z0 < 700):
                if not (max(x0, -286) < min(x1, 286) and z0 < 700) or far > ARCH + 30:
                    continue
                # What is left beside the frame of the hole.
                if x0 >= -286 and x1 <= 286:
                    continue
                x0, x1 = (x0, -286.0) if x0 < -286 else (286.0, x1)
                if x1 - x0 < 4:
                    continue
            face(p, [V(x0, 0, z0), V(x1, 0, z0), V(x1, 0, z1), V(x0, 0, z1)], "hull_dark", (0, -1, 0))
            if x1 - x0 < wide - 1:
                continue
            kind = rng.random()
            a, b = x0 + 5, x1 - 5
            if kind < 0.5:
                # Two plates, one over the other.
                m = z0 + rng.choice([20, 28, 36])
                for c, d in ((z0 + 4, m - 1), (m + 1, z1 - 4)):
                    p.plate([V(a, 0, c), V(b, 0, c), V(b, 0, d), V(a, 0, d)], rng.choice(["hull", "hull", "hull_dark"]), 1.6, 0.6, 0.5, n=V(0, -1, 0))
            elif kind < 0.78:
                # Where people lived: storeys of windows behind a balcony each.
                block_box(p, a, b, -3.0, 0, z0 + 6, z1 - 6, "hull", 0.3)
                for k in range(5):
                    z = z0 + 9 + k * 9
                    face(p, [V(a + 1.5, -3.1, z), V(b - 1.5, -3.1, z), V(b - 1.5, -3.1, z + 5.4), V(a + 1.5, -3.1, z + 5.4)], "lit", (0, -1, 0))
                    block_box(p, a, b, -5.4, -3.0, z - 1.4, z - 0.5, "hull_dark", 0.1)
            else:
                # Machines behind louvres.
                block_box(p, a, b, -1.0, 0, z0 + 5, z1 - 5, "recess", 0.2)
                for k in range(9):
                    block_box(p, a, b, -2.6, -0.6, z0 + 8 + k * 5, z0 + 9.6 + k * 5, "steel", 0.1)
    for i in range(-15, 16):
        x = i * wide
        top = math.sqrt(max(0.0, ARCH ** 2 - x * x))
        low = 712.0 if abs(x) < 290 else 0.0
        if top - low < 20:
            continue
        thick = 9.0 if i % 3 == 0 else 4.0
        block_box(p, x - thick / 2, x + thick / 2, -thick, 0.5, low, top, "hull", 0.6)
        if i % 3 == 0:
            for z in range(int(low) + 40, int(top) - 20, 60):
                block_box(p, x - 1.2, x + 1.2, -thick - 0.4, -thick + 0.2, z, z + 7, "lamp", 0.1)
    for j in range(1, 13):
        z = j * high
        reach = math.sqrt(max(0.0, ARCH ** 2 - z * z))
        spans = [(-reach, -290.0), (290.0, reach)] if z < 712 else [(-reach, reach)]
        for a, b in spans:
            if b - a > 10:
                block_box(p, a, b, -6.5, 0.5, z - 1.2, z + 0.6, "steel", 0.2)
                block_box(p, a, b, -6.7, -6.3, z + 1.8, z + 2.2, "trim", 0.05)
                for k in range(int((b - a) / 26)):
                    block_box(p, a + 13 + k * 26, a + 13.6 + k * 26, -6.7, -6.3, z + 0.5, z + 2.0, "steel", 0.05)


def arch(p):
    """The ring that carries the wall over the hole, and the rails that the doors run on."""
    n = 72
    for k in range(n):
        a, b = math.pi * k / n, math.pi * (k + 1) / n
        for r0, r1, y, mat in ((ARCH - 16, ARCH + 34, -20, "hull"), (ARCH - 4, ARCH + 14, -26, "hull_dark")):
            q = [V(r * math.cos(t), y, r * math.sin(t)) for r, t in ((r0, a), (r0, b), (r1, b), (r1, a))]
            v = q + [V(c.x, 2, c.z) for c in q]
            p.add(v, [(0, 1, 2, 3), (7, 6, 5, 4), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], mat)
        if k % 2 == 0:
            t = (a + b) / 2
            with p.at((ARCH * math.cos(t), -27, ARCH * math.sin(t)), rot=(0, -math.degrees(t), 0)):
                p.box((0, 0, 0), (26, 3, 9), "hull", 0.5)
                p.box((-15, 1, 0), (2.4, 2.4, 11), "lamp", 0.1)
    for s in (1, -1):
        # A slot for each door to stand in, and a rail over both.
        block_box(p, *sorted((s * 232, s * 492)), -4.0, 0.5, 0, TALL + 8, "recess", 0.3)
    block_box(p, -500, 500, -30, 0, TALL + 4, TALL + 22, "hull", 1.0)
    block_box(p, -500, 500, -30.6, -29, TALL + 9, TALL + 12, "trim", 0.1)
    for k in range(-12, 13):
        block_box(p, k * 40 - 3, k * 40 + 3, -34, -28, TALL, TALL + 26, "hull_dark", 0.6)


def plug():
    """The wall as it was where the hole is going to be."""
    p = Part("breach_plug", (0, 0, 0), None, 3)
    p.uv_size = 16.0
    with p.at(loc=(0, WALL, 0)):
        for i in range(-5, 5):
            for j in range(11):
                x0, z0 = i * 54, j * 62
                block_box(p, x0 + 1, x0 + 53, -1.5, 6, z0, z0 + 61, "hull_dark", 0.4)
                p.plate([V(x0 + 6, -1.5, z0 + 5), V(x0 + 48, -1.5, z0 + 5), V(x0 + 48, -1.5, z0 + 56), V(x0 + 6, -1.5, z0 + 56)], p.rng.choice(["hull", "hull", "hull_dark"]), 1.8, 0.6, 0.5, n=V(0, -1, 0))
            block_box(p, i * 54 - 3, i * 54 + 3, -7, 2, 0, 682, "hull", 0.6)
            for z in range(60, 640, 60):
                block_box(p, i * 54 - 1, i * 54 + 1, -7.4, -6.8, z, z + 6, "lamp", 0.1)
    return p


def door():
    """One of two emergency doors, seen from the city. Its edge that meets the other one is at x = 0, and it goes on
    toward +x. The other one is the same turned upside down. Its face is at y = 0."""
    p = Part("breach_door", (0, 0, 0), None, 1)
    p.uv_size = 16.0
    w, h, d = DOOR, TALL, SLAB
    block_box(p, 0, w, 6, d, 0, h, "ship_dark", 0.5)
    for k in range(17):
        # The edge that bites into the other one's.
        z = k * h / 17
        block_box(p, 0, 11, 1 if k % 2 else 3.5, 6.5, z + 1.5, z + h / 17 - 1.5, "steel", 0.5)
    for j in range(8):
        z0, z1 = j * h / 8, (j + 1) * h / 8
        for i in range(4):
            x0, x1 = 12 + i * 56, 12 + (i + 1) * 56
            block_box(p, x0 + 2.5, x1 - 2.5, 2, 7, z0 + 4, z1 - 4, "hull" if (i + j) % 2 else "ship", 1.6)
            block_box(p, x0 + 12, x1 - 12, 0.6, 3, z0 + 18, z1 - 18, "ship_dark", 0.8)
            block_box(p, x0 + 16, x1 - 16, 0, 1.6, z0 + 30, z0 + 33, "lamp" if i == 0 else "steel", 0.1)
    # Beams across it, and the painted edge that everybody has to keep away from.
    for z in (0.0, h * 0.25, h * 0.5, h * 0.75, h):
        block_box(p, 6, w, -2, 6, max(0.0, z - 7), min(h, z + 7), "ship", 1.0)
    block_box(p, 11, 28, -0.2, 6, 0, h, "ship_dark", 0.4)
    for k in range(22):
        z = 4 + k * 31
        if z + 22 < h:
            face(p, [V(13, -0.4, z), V(26, -0.4, z + 10), V(26, -0.4, z + 22), V(13, -0.4, z + 12)], "trim", (0, -1, 0))
        if k % 2 == 0:
            block_box(p, 29.5, 32.5, -1.2, 2, z + 5, z + 10, "warning", 0.2)
    return p


def crowbar():
    """What broke the wall: a wedge of a machine that stands in the hole, with most of it still outside."""
    p = Part("crowbar", (0, 0, 0), None, 2)
    p.uv_size = 12.0
    dark, plate = "ship_dark", "ship"
    with p.at(loc=(0, 838, 0)):
        # Its body, in steps, and the back of it out in space.
        p.loft([[V(x * w, y * d + s, z) for x, y in ((-1, -0.7), (-0.7, -1), (0.7, -1), (1, -0.7), (1, 0.7), (0.7, 1), (-0.7, 1), (-1, 0.7))]
                for w, d, s, z in ((44, 40, 0, 0), (47, 46, 0, 24), (47, 47, 0, 150), (40, 43, 4, 196), (30, 36, 8, 238))], dark)
        for j, (z0, z1) in enumerate(((10, 52), (56, 104), (108, 146), (150, 192), (196, 234))):
            k = 1.0 - max(0, j - 2) * 0.16
            for s in (1, -1):
                p.box((s * 25 * k, -45 * k - (4 if j < 3 else -2), (z0 + z1) / 2), (44 * k, 10, z1 - z0), plate, 3.0, taper=(0.86, 1))
                p.box((s * 46 * k, 0, (z0 + z1) / 2), (9, 70 * k, z1 - z0), plate, 2.5, taper=(1, 0.86))
                for t in range(3):
                    p.box((s * (12 + 11 * t) * k, -50.6 * k - (3 if j < 3 else -3), z0 + 7), (6, 1.4, 2.2), "warning" if (t + j) % 3 == 0 else "steel", 0.2)
        # The beak that went through first, split along its middle.
        for s in (1, -1):
            v = [V(s * 3, 24, 58), V(s * 23, 24, 58), V(s * 23, 24, 202), V(s * 3, 24, 202), V(s * 2, 86, 96), V(s * 9, 84, 96), V(s * 9, 84, 172), V(s * 2, 86, 172)]
            v = [V(c.x, -c.y, c.z) for c in v]
            p.add(v, [(0, 1, 2, 3), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], plate)
            for z in (90, 118, 146, 174):
                p.beam((s * 22, -34, z), (s * 8.6, -84, 134 + (z - 134) * 0.8), 3, 5, "steel", 0.5)
            block_box(p, *sorted((s * 1, s * 3)), -80, -30, 100, 168, "heat", 0.2)
        # Its back: tanks and engines that hold it against the hull.
        for s in (1, -1):
            for z in (46, 122):
                p.lathe((s * 34, 44, z), (s * 34, 210, z), [(0, 20), (12, 27, plate), (90, 27, dark), (104, 24, plate), (130, 21, "burnt"), (166, 29, "burnt"), (160, 22, "heat"), (140, 6, "heat")], dark, 28)
        p.lathe((0, 40, 176), (0, 190, 176), [(0, 16), (10, 24, plate), (100, 22, dark), (128, 17, "burnt"), (150, 24, "burnt"), (146, 18, "heat"), (130, 5, "heat")], dark, 28)
        for z in (30, 86, 140, 200):
            p.box((0, 70, z), (70, 60, 8), "steel", 1.2)
        # Shoulders for the rams, and drums for the cables.
        for s in (1, -1):
            p.box((s * 48, -8, 82), (18, 54, 62), plate, 4)
            p.cyl((s * 40, -46, 212), (s * 40, -22, 212), 12, "steel", 24)
            p.cyl((s * 40, -49, 212), (s * 40, -46, 212), 15, dark, 24)
        # Where its guns stand.
        p.box((0, 2, 237), (92, 62, 6), plate, 1.5)
        p.box((0, -66, 197), (30, 26, 6), plate, 1.0)
    return p


def ram():
    """A joint of one of its rams, as the simulation has it: 40 m wide and 44 m high."""
    p = Part("ram", (0, 0, 0), None, 4)
    p.uv_size = 8.0
    p.cyl((0, 13, 22), (0, -15, 22), 20, "ship", 32, 2)
    p.cyl((0, -14, 22), (0, -18, 22), 15, "steel", 32, 1)
    p.cyl((0, -17, 22), (0, -19.4, 22), 11, "heat", 32, 0.5)
    for k in range(8):
        a = math.pi / 4 * k + 0.39
        with p.at((17.5 * math.cos(a), -15.6, 22 + 17.5 * math.sin(a))):
            p.box((0, 0, 0), (3.4, 2.4, 3.4), "warning" if k % 2 else "trim", 0.4)
    p.box((0, 2, 2), (34, 26, 4), "ship_dark", 0.6)
    p.box((0, 2, 42), (30, 24, 4), "ship_dark", 0.6)
    return p


def ram_arm():
    """The bar from a ram to a door, 100 m long toward +x from 0. The game makes it as long as it has to be."""
    p = Part("ram_arm", (0, 0, 0), None, 5)
    p.uv_size = 8.0
    p.cyl((0, 0, 0), (100, 0, 0), 9, "steel", 24, 0.5)
    for k in range(5):
        p.cyl((6 + k * 20, 0, 0), (12 + k * 20, 0, 0), 11, "ship_trim", 24, 0.5)
    return p


def ram_foot():
    """And what it pushes with."""
    p = Part("ram_foot", (0, 0, 0), None, 6)
    p.uv_size = 8.0
    p.box((-5, 0, 0), (10, 26, 78), "ship", 2.0, taper=(1, 0.8))
    p.box((-13, 0, 0), (8, 20, 40), "ship_dark", 1.5)
    for z in (-28, 28):
        p.box((-1, -13.4, z), (6, 1.4, 10), "warning", 0.3)
    return p


def anchor():
    """Three claws in the street, and a drum that the cable comes off: 34 m high."""
    p = Part("anchor", (0, 0, 0), None, 7)
    p.uv_size = 8.0
    for k in range(3):
        a = 2 * math.pi * k / 3 + math.pi / 2
        with p.at(rot=(0, 0, math.degrees(a))):
            p.beam((3, 0, 19), (13.5, 0, 11), 7, 6, "ship", 1.0)
            p.beam((13, 0, 12.5), (15.4, 0, -4), 5, 5, "steel", 0.6, taper=(0.5, 0.5))
            p.box((13.6, 0, 11.5), (6, 8, 6), "ship_dark", 0.8)
            p.box((16.4, 0, 11.6), (0.8, 4, 1.6), "warning", 0.1)
    p.lathe((0, 0, 4), (0, 0, 34), [(0, 4), (4, 9, "ship_dark"), (12, 9.5, "ship"), (20, 8, "steel"), (22, 6, "heat"), (25, 6, "ship_dark"), (28, 8, "ship"), (30, 5, "ship")], "ship", 24)
    # Broken street round it.
    for k in range(11):
        a, r = p.rng.uniform(0, 6.28), p.rng.uniform(9, 17)
        p.box((r * math.cos(a), r * math.sin(a), 0.6), (p.rng.uniform(3, 7), p.rng.uniform(3, 6), 2), "asphalt", 0.2, rot=(p.rng.uniform(-24, 24), p.rng.uniform(-24, 24), p.rng.uniform(0, 90)))
    return p


def cable():
    """A length of one of its cables, 1 m from 0 toward +x and 1.6 m thick. The game draws it out."""
    p = Part("cable", (0, 0, 0), None, 8)
    p.uv_size = 4.0
    rings = 40
    for strand in range(3):
        pts = []
        for i in range(rings + 1):
            a = i * 0.7 + strand * 2.094
            pts.append(V(i / rings, 0.42 * math.cos(a), 0.42 * math.sin(a)))
        rows = [[c + V(0, 0.44 * math.cos(t), 0.44 * math.sin(t)) for t in (0, 1.05, 2.09, 3.14, 4.19, 5.24)] for c in pts]
        p.loft(rows, "steel")
    return p


# What flies ---------------------------------------------------------------------------------------
def truck():
    p = Part("wreck_truck", (0, 0, 0), None, 9)
    p.uv_size = 6.0
    p.box((0, 2.6, 0.4), (5.4, 10.6, 5.2), "hull", 0.25)
    for y in (-1, 1.6, 4.2, 6.6):
        p.box((0, y, 0.4), (5.7, 0.4, 5.5), "hull_dark", 0.08)
    p.box((0, -5.4, -0.4), (5.0, 4.6, 4.0), "clay", 0.6, taper=(0.92, 0.7), shift=(0, 0.5))
    p.box((0, -7.5, 0.5), (4.2, 0.6, 1.4), "glass", 0.1, rot=(18, 0, 0))
    p.box((0, 0.4, -2.6), (4.4, 15.4, 0.7), "steel", 0.1)
    for y in (-5.6, 3.4, 5.6):
        for s in (1, -1):
            p.cyl((s * 1.7, y, -2.9), (s * 2.8, y, -2.9), 1.25, "recess", 16)
            p.cyl((s * 2.6, y, -2.9), (s * 2.9, y, -2.9), 0.6, "steel", 10)
    for s in (1, -1):
        p.box((s * 1.7, -7.75, -1.4), (0.8, 0.3, 0.5), "lamp", 0.05)
    return p


def tram():
    """Two cars of it, 48 m long, with one end torn off."""
    p = Part("wreck_tram", (0, 0, 0), None, 10)
    p.uv_size = 6.0
    for y0, y1 in ((-23.5, -0.8), (0.8, 21.5)):
        m, d = (y0 + y1) / 2, y1 - y0
        p.box((0, m, 0), (8.4, d, 8.6), "stone", 0.9)
        for s in (1, -1):
            block_box(p, *sorted((s * 4.1, s * 4.3)), y0 + 2, y1 - 2, 0.2, 2.6, "glass", 0.05)
            block_box(p, *sorted((s * 4.15, s * 4.36)), y0 + 1, y1 - 1, -1.6, -0.6, "trim", 0.05)
            for k in range(3):
                y = y0 + 4 + k * (d - 8) / 2
                block_box(p, *sorted((s * 4.2, s * 4.4)), y - 1.2, y + 1.2, -3.4, 3.0, "hull_dark", 0.05)
        block_box(p, -2.2, 2.2, y0 + 3, y1 - 3, 4.2, 5.2, "hull_dark", 0.2)
        for y in (y0 + 5, y1 - 5):
            p.box((0, y, -4.8), (6, 6, 1.6), "steel", 0.2)
    p.box((0, 0, -0.4), (6.4, 3, 6.4), "recess", 0.2)
    p.box((0, -23.6, 1.2), (6.2, 0.6, 3.0), "glass", 0.1)
    for s in (1, -1):
        p.box((s * 2.8, -23.8, -2.2), (1.2, 0.4, 0.8), "lamp", 0.05)
    for k in range(9):
        a = p.rng.uniform(0, 6.28)
        c = V(3.6 * math.cos(a), 21, 3.6 * math.sin(a))
        p.beam(c, c + V(p.rng.uniform(-1.5, 1.5), p.rng.uniform(1.5, 5), p.rng.uniform(-1.5, 1.5)), 0.5, 0.9, "burnt", 0.05)
    return p


# What lives here -----------------------------------------------------------------------------------
def car(name, paint, van=False):
    """One of the cars in the streets. It drives toward +y and stands on z = 0."""
    p = Part(name, (0, 0, 0), None, 21)
    p.uv_size = 4.0
    long, high = (8.4, 3.6) if van else (7.4, 1.5)
    p.box((0, 0, 0.55 + high / 2), (3.1, long, high), paint, 0.22)
    if van:
        p.box((0, long / 2 - 0.05, 2.9), (2.7, 0.3, 1.2), "recess", 0.05)
        for s in (1, -1):
            p.box((s * 1.56, long / 2 - 1.5, 2.9), (0.1, 1.7, 1.1), "recess", 0.02)
    else:
        p.box((0, -0.5, 2.55), (2.7, 4.2, 1.2), "recess", 0.12, taper=(0.82, 0.68))
        p.box((0, -0.5, 3.2), (2.2, 2.7, 0.18), paint, 0.05)
    for y in (-long * 0.31, long * 0.31):
        p.cyl((-1.62, y, 0.62), (1.62, y, 0.62), 0.62, "recess", 8, ch=0)
    for s in (1, -1):
        p.box((s * 1.1, long / 2 + 0.02, 1.35), (0.7, 0.12, 0.35), "lamp", 0.02)
        p.box((s * 1.1, -long / 2 - 0.02, 1.35), (0.7, 0.12, 0.35), "trim", 0.02)
    return p


def whole_tram():
    """Three cars of it, 66 m long, the same at both ends, on z = 0."""
    p = Part("street_tram", (0, 0, 0), None, 22)
    p.uv_size = 6.0
    for m, d in ((-22, 20.5), (0, 20.5), (22, 20.5)):
        p.box((0, m, 5.2), (7.4, d, 7.4), "bone", 0.8)
        p.box((0, m, 2.5), (7.6, d - 1, 1.0), "trim", 0.1)
        for s in (1, -1):
            block_box(p, *sorted((s * 3.66, s * 3.78)), m - d / 2 + 1.6, m + d / 2 - 1.6, 5.2, 7.6, "lit", 0.03)
            for k in range(4):
                y = m - d / 2 + 3.2 + k * (d - 6.4) / 3
                block_box(p, *sorted((s * 3.7, s * 3.86)), y - 0.5, y + 0.5, 2.0, 8.0, "hull_dark", 0.04)
        block_box(p, -2, 2, m - 6, m + 6, 8.8, 9.7, "hull_dark", 0.2)
        for y in (m - 6, m + 6):
            p.box((0, y, 0.9), (5, 5, 1.6), "steel", 0.2)
    for y in (-11, 11):
        p.box((0, y, 5), (5.6, 2.6, 5.8), "recess", 0.2)
    for s in (1, -1):
        p.box((0, s * 32.25, 6.2), (5.6, 0.3, 2.8), "recess", 0.1)
        for t in (1, -1):
            p.box((t * 2.5, s * 32.3, 3.2), (1.0, 0.3, 0.7), "lamp", 0.05)
    return p


def lifeboat():
    """What the people leave in: 54 m of hull with a row of windows, and four engines that burn. It flies toward +y."""
    p = Part("lifeboat", (0, 0, 0), None, 23)
    p.uv_size = 12.0
    p.lathe((0, -24, 0), (0, 30, 0), [(0, 5.0, "hull_dark"), (1.5, 8.0, "hull_dark"), (5, 9.0, "bone"), (15, 9.4, "trim"), (18, 9.4, "bone"), (38, 9.0, "bone"), (47, 6.8, "bone"), (52, 3.6, "bone"), (54, 0.8, "hull_dark")], "bone", 20)
    for s in (1, -1):
        for k in range(9):
            y = -3 + k * 3.1
            p.box((s * 9.0, y, 1.8), (1.0, 1.7, 1.4), "lamp", 0.1)
        p.box((s * 12.5, -13, 0), (9, 12, 1.4), "bone", 0.3, taper=(0.9, 0.7))
        for z in (4.6, -4.6):
            p.cyl((s * 6.6, -29, z), (s * 6.6, -17, z), 3.0, "hull_dark", 14)
            p.cyl((s * 6.6, -29.4, z), (s * 6.6, -28.9, z), 2.4, "lamp", 14, ch=0)
            p.lathe((s * 6.6, -56, z), (s * 6.6, -29.2, z), [(0, 0.05), (12, 0.9), (22, 1.9), (26.8, 2.1)], "lamp", 10)
    p.box((0, -14, 11), (1.4, 12, 8), "trim", 0.3, taper=(0.8, 0.5), shift=(0, -2.5))
    return p


def slab(name, seed):
    """A piece of a building: three floors and what stood between them, torn off all round. About 20 m."""
    p = Part(name, (0, 0, 0), None, seed)
    p.uv_size = 8.0
    rng = p.rng
    for z in (-6.5, 0.0, 6.0):
        n = 11
        ring = []
        for k in range(n):
            a = 2 * math.pi * k / n
            r = rng.uniform(6.5, 11.5)
            ring.append(V(r * math.cos(a), r * math.sin(a) * 0.8, 0))
        p.loft([[V(c.x, c.y, z - 0.7) for c in ring], [V(c.x * 1.04, c.y * 1.04, z) for c in ring], [V(c.x * 0.97, c.y * 0.97, z + 0.7) for c in ring]], "stone")
        for k in range(6):
            c = ring[rng.randrange(n)]
            d = V(c.x, c.y, 0).normalized()
            p.beam(V(c.x, c.y, z) * 0.9 + V(0, 0, z * 0.1), V(c.x, c.y, z) + d * rng.uniform(1, 4) + V(0, 0, rng.uniform(-1, 1)), 0.25, 0.25, "burnt", 0.02)
    for k in range(5):
        x, y = rng.uniform(-5, 5), rng.uniform(-4, 4)
        block_box(p, x - 0.7, x + 0.7, y - 0.7, y + 0.7, -6, 6, "stone", 0.1)
    block_box(p, -6, 5, 5.0, 5.5, -6, 0, "clay", 0.1)
    block_box(p, -6, 5, 5.1, 5.6, 0.4, 5.6, "glass", 0.1)
    return p


def torn():
    """What hangs from the top of a building once it is torn off, for each size there is: the broken walls and pillars of
    the floor below it, and its ceiling. Turned over it is what is left standing."""
    text = SOURCE.read_text().split("const PIECES: ")[1].split("\n];")[0]
    sizes = {(int(w), int(d)) for w, d in re.findall(r"Piece::Top\(\d+\), block\(-?\d+, -?\d+, (\d+), (\d+),", text)}
    for w, d in sorted(sizes):
        p = Part(f"torn_{w}x{d}", (0, 0, 0), None, w + d)
        p.uv_size = 8.0
        rng = p.rng
        block_box(p, -w / 2 + 0.6, w / 2 - 0.6, -d / 2 + 0.6, d / 2 - 0.6, -1.2, 0.2, "burnt", 0.1)

        def wall(a, b, most, thick, mats):
            # In pieces, each broken off somewhere else.
            n = max(2, round((b - a).length / 3.4))
            for k in range(n):
                low = most * rng.choice([0.15, 0.3, 0.45, 0.6, 0.8, 1.0]) * rng.uniform(0.7, 1.0)
                m, half = a.lerp(b, (k + 0.5) / n), (b - a) / n / 2
                x, y = abs(half.x) + thick / 2, abs(half.y) + thick / 2
                block_box(p, m.x - x, m.x + x, m.y - y, m.y + y, -1.0 - low, -1.0, rng.choice(mats), 0.05)

        x, y = w / 2 - 0.7, d / 2 - 0.7
        for a, b in ((V(-x, -y, 0), V(x, -y, 0)), (V(-x, y, 0), V(x, y, 0)), (V(-x, -y, 0), V(-x, y, 0)), (V(x, -y, 0), V(x, y, 0))):
            wall(a, b, 7.0, 1.0, ["stone", "stone", "clay"])
        nx, ny = max(2, round(w / 13)), max(2, round(d / 13))
        for i in range(1, nx):
            at = -w / 2 + w * i / nx
            wall(V(at, -y, 0), V(at, y, 0), 4.0, 0.5, ["stone", "clay", "burnt"])
        for j in range(1, ny):
            at = -d / 2 + d * j / ny
            wall(V(-x, at, 0), V(x, at, 0), 4.0, 0.5, ["stone", "clay", "burnt"])
        for i in range(nx):
            for j in range(ny):
                a, b = -w / 2 + w * (i + 0.5) / nx, -d / 2 + d * (j + 0.5) / ny
                if rng.random() < 0.4:
                    block_box(p, a - 2.4, a + 2.4, b - 0.4, b + 0.4, -1.5, -1.1, "lamp", 0.05)
                if rng.random() < 0.6:
                    low = rng.uniform(3, 8)
                    block_box(p, a - 0.9, a + 0.9, b - 0.9, b + 0.9, -low, -1.0, "stone", 0.1)
                    for _ in range(3):
                        c = V(a + rng.uniform(-0.6, 0.6), b + rng.uniform(-0.6, 0.6), -low + 0.2)
                        p.beam(c, c + V(rng.uniform(-1.2, 1.2), rng.uniform(-1.2, 1.2), -rng.uniform(1.5, 3.5)), 0.2, 0.2, "burnt", 0.02)
        yield p


# The ground ---------------------------------------------------------------------------------------
def streets():
    p = Part("breach_streets", (0, 0, 0), None, 0)
    p.uv_size = 32.0
    far = HALF + 24
    lines_x, lines_y = [-far, -700, -350, 0, 350, 700, far], [-far, -700, -350, 0, 350, 600, 784]
    for x0, x1 in zip(lines_x, lines_x[1:]):
        for y0, y1 in zip(lines_y, lines_y[1:]):
            lie(p, x0, x1, y0, y1, 0, "asphalt")
    # The last of it is torn off along with the wall.
    n = 60
    front = [V(-far + 2 * far * k / n, 784, 0) for k in range(n + 1)]
    back = []
    for c in front:
        over = abs(c.x) < 230
        y = 846 + noise(c.x * 0.05, (9, 1, 0), (7, 2.7, 1), (4, 6.1, 2)) if over else 802
        back.append(V(c.x, y, 0))
    for k in range(n):
        face(p, [front[k], front[k + 1], back[k + 1], back[k]], "stone", (0, 0, 1))
        if abs(front[k].x) < 240:
            for z0, z1, i0, i1, mat in ((0, -4, 0, -3, "burnt"), (-4, -5, -3, 2, "steel"), (-5, -14, 2, -6, "burnt"), (-14, -16, -6, 0, "steel"), (-16, -26, 0, -9, "burnt")):
                a, b = back[k], back[k + 1]
                face(p, [V(a.x, a.y + i0, z0), V(b.x, b.y + i0, z0), V(b.x, b.y + i1, z1), V(a.x, a.y + i1, z1)], mat, (0, 1, 0))
    streets_x = [172.5 + 135 * k for k in range(7)]
    lots = [105 + 135 * k for k in range(7)]
    for t in (1, -1):
        for y0, y1 in ((-HALF, -500), (-500, 0), (0, 500), (500, 690)):
            lane(p, *sorted((t * 5.0, t * 36.0)), y0, y1, True)
        for x0, x1 in ((60, 500), (500, HALF)):
            for s in (1, -1):
                lane(p, *sorted((s * x0, s * x1)), *sorted((t * 5.0, t * 36.0)), False)
    built = [b for name in ("CITY", "PIECES") for b in blocks_of(name)]
    for x in lots:
        for sx in (1, -1):
            for y in lots:
                for sy in (1, -1):
                    a, b = sx * x, sy * y
                    if b > 690:
                        continue
                    for e in ((x + 67.5),):
                        lane(p, *sorted((sx * e - 22.5, sx * e + 22.5)), b - 45, b + 45, True)
                        lane(p, a - 45, a + 45, sy * (y + 67.5) - 22.5, sy * (y + 67.5) + 22.5, False)
                    block_box(p, a - 51, a + 51, b - 51, b + 51, -0.3, 0.12, "stone", 0.05)
                    if not any(abs(c[0] - a) < 52 and abs(c[1] + b) < 52 and c[4] < 30 for c in built):
                        drum.park(p, a, b)
    # Grass in the middle of the avenue and along it.
    stops = [-940, -805, -670, -535, -400, -265, -130, 130, 265, 400, 535, 670]
    for y0, y1 in zip(stops, stops[1:]):
        if y0 == -130:
            continue
        for x0, x1 in ((-3.6, 3.6), (38.5, 49.5), (-49.5, -38.5)):
            block_box(p, x0 - 0.4, x1 + 0.4, y0 + 26 - 0.4, y1 - 26 + 0.4, -0.3, 0.10, "stone", 0.05)
            lie(p, x0, x1, y0 + 26, y1 - 26, 0.13, "lawn")
    # A square in front of the wall, with a track for the doors.
    block_box(p, -500, 500, 776, 799, -0.3, 0.16, "steel", 0.05)
    for y in (781, 787, 793):
        block_box(p, -500, 500, y - 0.6, y + 0.6, 0, 0.5, "recess", 0.05)
    block_box(p, -500, 500, 772.5, 775, -0.3, 0.18, "trim", 0.05)
    # The bank round the other three sides.
    for turn in (90, 180, 270):
        with p.at(rot=(0, 0, turn)):
            for i in range(16):
                a, b = -far + 2 * far * i / 16, -far + 2 * far * (i + 1) / 16
                block_box(p, a + 0.4, b - 0.4, HALF + 3, HALF + 12, -1, 11, "stone", 0.6)
                block_box(p, a + 0.4, b - 0.4, HALF + 2.7, HALF + 3.2, 8.2, 9.4, "trim", 0.05)
                p.box(((a + b) / 2, HALF + 7, 12.6), (3, 3, 1.2), "lamp", 0.2)
    return p


def blocks_of(name):
    kind = "&[Solid]" if name == "CITY" else "&[(Piece, Solid)]"
    text = SOURCE.read_text().split(f"const {name}: {kind} = &[")[1].split("\n];")[0]
    return [tuple(int(n) for n in numbers.split(",")) for numbers in re.findall(r"block\(([-\d, ]*)\)", text)]


def trees():
    parts = [Part(f"breach_trees_{k}", (0, 0, 0), None, k) for k in range(2)]
    built = [b for name in ("CITY", "PIECES") for b in blocks_of(name)]
    rng = parts[0].rng

    def plant(x, y, tall):
        if any(abs(b[0] - x) < b[2] / 2 + 4 and abs(b[1] + y) < b[3] / 2 + 4 and b[4] < 30 for b in built):
            return
        tree(parts[y > 0], x, y, 0.05, tall)
    for k in range(-60, 43):
        y = 16 * k
        if abs(y) < 90 or min(abs(abs(y) - (172.5 + 135 * i)) for i in range(7)) < 30:
            continue
        for t in (1, -1):
            # Hardly any are left near the hole.
            if rng.random() < 0.95 - max(0, y) / 700:
                plant(t * 44 + rng.uniform(-3, 3), y, rng.uniform(8, 13))
    lots = [s * (105 + 135 * k) for k in range(7) for s in (1, -1)]
    for a in lots:
        for b in lots:
            if b > 560 or any(abs(c[0] - a) < 52 and abs(c[1] + b) < 52 and c[4] < 30 for c in built):
                continue
            for _ in range(14):
                x, y = rng.uniform(-44, 44), rng.uniform(-44, 44)
                if math.hypot(x - 24, y + 22) > 20 and min(abs(x + 1), abs(y + 1)) > 4:
                    plant(a + x, b + y, rng.uniform(9, 17))
    return parts


def in_its_paint(gun):
    """One of the guns of cape.py, in the colors of what it stands on here."""
    swap = {"keep": "ship", "keep_dark": "ship_dark", "keep_pale": "ship", "keep_trim": "ship_trim", "beacon_hot": "heat"}
    swap = {SLOT[a]: SLOT[b] for a, b in swap.items()}
    gun.m = [swap.get(m, m) for m in gun.m]
    return gun


def build_parts():
    guns = [cape.gun_base(), cape.head("needle", cape.needle), cape.head("scythe", cape.scythe), cape.head("rake", cape.rake)]
    return [wall(), plug(), door(), crowbar(), ram(), ram_arm(), ram_foot(), anchor(), cable(), truck(), tram(), car("car_a", "bone"), car("car_b", "accent"), car("car_c", "hull_dark"),
            car("car_van", "stone", True), whole_tram(), lifeboat(),
            slab("wreck_slab_a", 11), slab("wreck_slab_b", 12), *torn(), streets(), *trees(), *(p for p in drum.suburbs("breach_suburb", 24 - WALL) if p.f),
            *(in_its_paint(gun) for gun in guns)]


if __name__ == "__main__":
    for part in build_parts():
        print(part.name, part.tris())
