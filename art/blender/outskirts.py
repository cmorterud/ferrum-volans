"""The outskirts that the Ostinato walks through: low houses in rows, towers beside them, fields behind it and the
city in front of it.

Sizes are read from the simulation's source, and every model fills its block. The buildings are those of drum.py,
with its stone, glass and streets. What lies further out than play goes is plain boxes with a picture on them.
"""

import math
import random
import re
from pathlib import Path

import drum
from arena import block_box
from drum import lie, tree
from kit import Part, V

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/outskirts.rs"
HALF = 2600.0
LINE = 1500.0
# Where the streets of low houses are, as `houses` in the source has them.
ROWS = [-1150 + row * 130 for row in range(19)]
SIDE = 275.0


def sizes():
    """Every size of building, by wide, deep and tall."""
    text = SOURCE.read_text()
    found = set()
    for name in ("HOUSES", "TALLER", "HIGH_RISES"):
        body = re.search(rf"const {name}: [^=]*=\s*\[(.*?)\];", text, re.S).group(1)
        found |= {tuple(int(n) for n in size.split(",")) for size in re.findall(r"\[([\d, ]+)\]", body)}
    return sorted(found)


def house(size):
    wide, deep, tall = size
    p = Part(f"city_{wide}x{deep}x{tall}", (0, 0, 0), None, 0)
    p.uv_size = 32.0
    drum.building(p, wide, deep, tall)
    p.finish()
    return p


def road(p, x0, x1, z0, z1, along_z, z=0.03):
    drum.lane(p, x0, x1, -z1, -z0, along_z, z)


def press(p, x, z):
    """What a step leaves in the ground: a hollow with a wall of earth round it."""
    ring = [V(x + r * math.cos(t), -z + r * math.sin(t), h) for r, h in ((52, 0.02), (39, 3.4), (34, 0.3)) for t in (2 * math.pi * k / 16 for k in range(16))]
    faces = [(j * 16 + k, j * 16 + (k + 1) % 16, (j + 1) * 16 + (k + 1) % 16, (j + 1) * 16 + k) for j in range(2) for k in range(16)] + [tuple(range(32, 48))]
    first = len(p.f)
    p.add(ring, faces, "earth", solid=False)
    for f in range(first, len(p.f)):
        a, b, c = (p.v[q] for q in p.f[f][:3])
        if (b - a).cross(c - a).z < 0:
            p.f[f] = tuple(reversed(p.f[f]))


def step():
    p = Part("step", (0, 0, 0), None, 0)
    p.uv_size = 32.0
    press(p, 0, 0)
    return p


def land():
    """Everything flat: the streets of the suburb, the avenue round it, and the fields it was built on."""
    p = Part("land", (0, 0, 0), None, 0)
    p.uv_size = 32.0
    rng = p.rng
    far = HALF + 60
    # The ground under it all, in large pieces, so that each is light or dark by itself.
    step = 130.0
    n = math.ceil(far / step)
    for i in range(-n, n):
        for j in range(-n, n):
            x0, z0 = i * step, j * step
            x, z = x0 + step / 2, z0 + step / 2
            town = abs(x) < 330 and -1260 < z < LINE + 60 or z > LINE - 60
            if town:
                lie(p, x0, x0 + step, -z0 - step, -z0, 0, "asphalt")
                continue
            # Fields, some of them bare earth, with a hedge or a ditch between them.
            cut = rng.choice([1, 1, 2])
            for k in range(cut):
                a, b = x0 + step * k / cut, x0 + step * (k + 1) / cut
                lie(p, a, b, -z0 - step, -z0, 0, rng.choices(["lawn", "leaf", "field"], [5, 2, 4])[0])
                p.t[-1] = rng.random()
    # The suburb's lots, with gardens behind the houses.
    for z in ROWS:
        block_box(p, -SIDE, SIDE, -z - 62, -z + 22, -0.4, 0.12, "stone", 0.05)
        for i in range(8):
            x = -SIDE + 6 + i * (2 * SIDE) / 8
            for a, b in ((-18, -4), (12, 28), (46, 58)):
                lie(p, x, x + 2 * SIDE / 8 - 12, -z - b, -z - a, 0.16, "lawn")
        road(p, -SIDE - 40, SIDE + 40, z + 66, z + 106, False)
    for s in (1, -1):
        road(p, *sorted((s * 279, s * 318)), -1240, LINE - 60, True, 0.05)
    # The city's own streets: one between each two rows, and the avenue.
    for row in range(8):
        z = LINE + 70 + row * 150 - 75
        road(p, -780, 780, z - 20, z + 20, False)
    for s in (1, -1):
        road(p, *sorted((s * 3, s * 29)), LINE - 60, HALF, True, 0.05)
    # Country roads.
    for z in (-1900, -1330):
        road(p, -far, far, z, z + 26, False)
    for x in (-1500, 1500, -860, 900):
        road(p, x, x + 26, -far, LINE - 60, True, 0.05)
    # What it has walked over already: a print for every step, pressed in the ground and burnt.
    for i in range(14):
        for s in (1, -1):
            x, z = s * (174 + rng.uniform(-9, 9)), -980 - i * 118 - (59 if s > 0 else 0) + rng.uniform(-8, 8)
            press(p, x, z)
    return p


def groves():
    """Trees along the streets, round the fields and in woods, in six parts so that those out of sight cost
    nothing."""
    parts = [Part(f"grove_{k}", (0, 0, 0), None, k) for k in range(6)]
    rng = random.Random(8)

    def plant(x, z, tall):
        tree(parts[(x > 0) * 3 + min(2, int((z + HALF) / (2 * HALF) * 3))], x, -z, 0, tall)
    for z in ROWS:
        for i in range(16):
            if rng.random() < 0.55:
                plant(-SIDE + 18 + i * 34 + rng.uniform(-4, 4), z + 60 + rng.uniform(-2, 2), rng.uniform(7, 12))
    for _ in range(46):
        # A wood or a row at the edge of a field.
        x, z = rng.uniform(-HALF, HALF), rng.uniform(-HALF, LINE - 200)
        if abs(x) < 420 and z > -1300:
            continue
        for k in range(rng.randrange(8, 22)):
            plant(x + rng.gauss(0, 60), z + rng.gauss(0, 26), rng.uniform(10, 21))
    return parts


def skyline():
    """The city goes on behind play, up to the hills. Each building is a box: the picture on it has the rest."""
    parts = [Part(f"skyline_{k}", (0, 0, 0), None, k) for k in range(5)]
    rng = random.Random(5)
    for _ in range(620):
        x, z = rng.gauss(0, 2300), HALF + 70 + abs(rng.gauss(0, 1300))
        if abs(x) > 5200 or z > 7000:
            continue
        middle = math.exp(-((x / 1100) ** 2) - ((z - 2900) / 1500) ** 2)
        tall = rng.uniform(24, 70) + rng.random() ** 2 * 440 * middle + (60 * middle)
        wide, deep = rng.uniform(34, 78), rng.uniform(34, 78)
        box(parts[min(4, max(0, int((x + 2500) / 1000)))], x, z, wide, deep, tall, rng)
    # And lower ones to both sides of it, behind the fields.
    for _ in range(420):
        s = rng.choice((1, -1))
        x, z = s * (HALF + 60 + abs(rng.gauss(0, 900))), rng.uniform(-1200, 3400)
        box(parts[0 if s < 0 else 4], x, z, rng.uniform(24, 70), rng.uniform(24, 60), rng.uniform(10, 46), rng)
    return parts


def box(p, x, z, wide, deep, tall, rng):
    ring = [(-wide / 2, -deep / 2), (wide / 2, -deep / 2), (wide / 2, deep / 2), (-wide / 2, deep / 2)]
    v = [V(x + a, -z + b, h) for h in (-2, tall) for a, b in ring]
    glass = rng.random() < 0.3
    base = len(p.f)
    p.add(v, [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7), (4, 5, 6, 7)], ["glass" if glass else "facade"] * 4 + ["stone"])
    size, shift, first = (32.0 if glass else 64.0), 4.0 * rng.randrange(16) / 64.0, len(p.v) - 8
    for i in range(4):
        long = wide if i % 2 == 0 else deep
        uv = {i: (0, 0), (i + 1) % 4: (long, 0), (i + 1) % 4 + 4: (long, tall), i + 4: (0, tall)}
        p.uv[base + i] = [(uv[j - first][0] / size + shift, uv[j - first][1] / size) for j in p.f[base + i]]


def hills():
    """Low hills all round, with the land that leads up to them."""
    p = Part("hills", (0, 0, 0), None, 3)
    p.uv_size = 200.0
    rng = random.Random(2)
    phases = [(rng.uniform(0, 6.3), k) for k in (3, 5, 8, 13, 21, 34)]

    def crest(t):
        return sum(math.sin(t * k + a) / (1 + 0.32 * i) for i, (a, k) in enumerate(phases)) * 0.25 + 0.55
    rows = [(1.0, 0.0), (1.35, 0.0), (2.0, 0.02), (2.7, 0.22), (3.3, 0.62), (4.1, 1.0), (5.0, 0.8)]
    n = 120
    points = []
    for far, share in rows:
        for k in range(n):
            t = 2 * math.pi * k / n
            square = HALF + 58
            c, s = math.cos(t), math.sin(t)
            r = square / max(abs(c), abs(s)) if far == 1.0 else far * 2900
            # Lower toward the city, which has the sky to itself.
            low = 0.45 if s < -0.3 else 1.0
            points.append(V(c * r, s * r, max(0.0, crest(t + share * 0.4)) * share * 620 * low - (0 if far == 1.0 else 2)))
    for j in range(len(rows) - 1):
        for k in range(n):
            q = [points[a] for a in (j * n + k, j * n + (k + 1) % n, (j + 1) * n + (k + 1) % n, (j + 1) * n + k)]
            p.add(q, [(0, 1, 2, 3)], "field" if j < 2 and (j * 7 + k * 5) % 3 else "leaf", solid=False)
            a, b, c = (p.v[i] for i in p.f[-1][:3])
            if (b - a).cross(c - a).z < 0:
                p.f[-1] = tuple(reversed(p.f[-1]))
            p.t[-1] = 0.35 + 0.3 * ((j * 13 + k * 7) % 5) / 5
    return p


def build_parts():
    return [house(size) for size in sizes()] + [land(), step(), *groves(), *skyline(), hills()]


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        print(part.name, part.tris())
        total += part.tris()
    print(total)
