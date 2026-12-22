"""What breaks: containers, fuel tanks, masts and low walls, and the scraps they come apart into.

Sizes are the simulation's (crates/mech-sim/src/props.rs), and each model fills its box. Containers
and walls are longest along y or x as listed there; the game turns them a quarter for the others.

Scraps are one unit wide each way, and the game stretches them over the piece they stand for.
"""

from arena import block_box, out, sides, up
from kit import Part, V


def new(name, uv=8.0):
    p = Part(name, (0, 0, 0))
    p.uv_size = uv
    return p


def ribbed(p, width, z0, z1, paint, step=1.0):
    """A folded sheet across a side, facing +y."""
    n = max(2, round(width / step))
    rings = []
    for z in (z0, z1):
        row = []
        for i in range(n):
            x = -width / 2 + width * i / n
            s = width / n
            row += [V(x, -0.28, z), V(x + s * 0.18, 0, z), V(x + s * 0.5, 0, z), V(x + s * 0.68, -0.28, z)]
        row.append(V(width / 2, -0.28, z))
        rings.append(row)
    k = len(rings[0])
    p.add(rings[0] + rings[1], [(i + 1, i, i + k, i + k + 1) for i in range(k - 1)], paint, solid=False)
    # Face it outward, whichever way it was wound.
    from kit import normal_of
    want = p.xf[-1].to_3x3() @ V(0, 1, 0)
    first = len(p.f) - (k - 1)
    if normal_of([p.v[i] for i in p.f[first + 1]]).dot(want) < 0:
        for i in range(first, len(p.f)):
            p.f[i] = tuple(reversed(p.f[i]))


def container(name, paint):
    """8 wide, 16 long, 8 high: ribbed sheets in a frame, with doors at one end."""
    p = new(name)
    w, d, h = 7.8, 15.8, 7.9
    block_box(p, -w / 2 + 0.7, w / 2 - 0.7, -d / 2 + 0.7, d / 2 - 0.7, 0.2, h - 0.4, "recess", 0.1)
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far - 0.12, 0)):
                if turn == 0:
                    for s in (1, -1):
                        p.plate(out(min(0, s * (width / 2 - 0.75)) + 0.05, max(0, s * (width / 2 - 0.75)) - 0.05, 0.75, h - 0.75, -0.3), paint, 0.2, 0.05, 0.08)
                        for x in (0.8, 2.2):
                            p.cyl((s * x, 0.02, 0.8), (s * x, 0.02, h - 0.8), 0.11, "steel", 6, ch=0)
                            block_box(p, s * x - 0.35, s * x + 0.35, -0.1, 0.1, h * 0.36, h * 0.36 + 0.3, "steel", 0.05)
                else:
                    ribbed(p, width - 1.5, 0.7, h - 0.7, paint)
                for z in (0.4, h - 0.4):
                    block_box(p, -width / 2 + 0.5, width / 2 - 0.5, -0.5, 0.05, z - 0.36, z + 0.36, paint, 0.2)
                if turn in (90, 270):
                    block_box(p, -3.4, 0.6, -0.3, 0.06, h * 0.52, h * 0.52 + 2.3, "hull_dark", 0.1)
                    p.mark((-1.4, 5, h * 0.52 + 1.15), (0, -1, 0), (0, 0, 1), 3.6, 0.9, "name")
    for sx in (1, -1):
        for sy in (1, -1):
            x, y = sx * (w / 2 - 0.4), sy * (d / 2 - 0.4)
            block_box(p, x - 0.4, x + 0.4, y - 0.4, y + 0.4, 0.5, h - 0.5, paint, 0.2)
            for z in (0, h - 0.6):
                block_box(p, x - 0.5, x + 0.5, y - 0.5, y + 0.5, z, z + 0.65, "steel", 0.2)
    n = 7
    for i in range(n):
        y0 = -d / 2 + 0.9 + (d - 1.8) * i / n
        p.plate(up(-w / 2 + 0.9, w / 2 - 0.9, y0, y0 + (d - 1.8) / n, h - 0.45), paint, 0.2, 0.12, 0.05)
    p.finish()
    return p


def tank():
    """10 across and 14 high: a pressure vessel in a cage, with valves on top."""
    p = new("tank")
    p.lathe((0, 0, 0.9), (0, 0, 13.2), [
        (0, 2.6, "steel"), (0.5, 3.9, "bone"), (1.3, 4.45, "bone"), (2.6, 4.5, "bone"), (2.7, 4.62, "accent"), (4.1, 4.62, "accent"), (4.2, 4.5, "bone"),
        (7.6, 4.5, "bone"), (7.7, 4.62, "accent"), (8.5, 4.62, "accent"), (8.6, 4.5, "bone"), (10.2, 4.45, "bone"), (11.2, 3.8, "bone"), (11.8, 2.5, "steel"), (12.0, 1.2, "steel")], "bone", 28)
    p.lathe((0, 0, 0), (0, 0, 1), [(0, 4.9), (0.8, 4.9), (1.0, 4.6)], "hull_dark", 20)
    for i in range(6):
        with p.at(rot=(0, 0, 60 * i + 30)):
            block_box(p, -0.28, 0.28, 4.45, 4.95, 0.6, 11.0, "hull_dark", 0.12)
            p.beam((0, 4.7, 11.0), (0, 2.4, 13.0), 0.45, 0.45, "hull_dark", 0.08)
    for z in (6.4, 10.9):
        p.lathe((0, 0, z), (0, 0, z + 0.45), [(0, 4.6), (0, 4.98), (0.45, 4.98), (0.45, 4.6)], "trim", 28, closed=True)
    p.cyl((0, 0, 12.7), (0, 0, 13.6), 0.9, "steel", 12)
    p.cyl((0, 0, 13.5), (0, 0, 14.0), 1.5, "trim", 12)
    for s in (1, -1):
        p.pipe([(s * 0.9, 0, 13.2), (s * 2.8, 0, 13.3), (s * 4.7, 0, 11.6), (s * 4.75, 0, 7.0), (s * 4.75, 0, 1.0)], 0.22, "steel", 6, steps=3)
    for turn in (0, 180):
        with p.at(rot=(0, 0, turn)):
            block_box(p, -1.9, 1.9, 4.0, 4.98, 4.6, 7.3, "hull_dark", 0.15)
            p.mark((0, 9, 5.95), (0, -1, 0), (0, 0, 1), 3.4, 2.5, "number")
            block_box(p, -0.4, 0.4, 4.4, 4.99, 8.9, 9.5, "heat", 0.08)
    p.finish()
    return p


def mast():
    """4 across and 46 high: a lattice with lamps, a dish and a light at the top."""
    p = new("mast")
    block_box(p, -2, 2, -2, 2, 0, 1.6, "hull_dark", 0.3)
    block_box(p, -1.7, 1.7, -1.7, 1.7, 1.6, 3.4, "trim", 0.25)
    low, high, levels = 3.4, 40.0, 8

    def leg(sx, sy, k):
        r = 1.45 - 0.75 * k / levels
        return V(sx * r, sy * r, low + (high - low) * k / levels)

    for k in range(levels):
        for a, b in (((1, 1), (-1, 1)), ((-1, 1), (-1, -1)), ((-1, -1), (1, -1)), ((1, -1), (1, 1))):
            p.beam(leg(*a, k), leg(*a, k + 1), 0.42, 0.42, "trim" if k % 2 else "bone", 0.08)
            p.beam(leg(*a, k), leg(*b, k + 1), 0.24, 0.24, "steel", 0.04)
            p.beam(leg(*a, k + 1), leg(*b, k + 1), 0.28, 0.28, "steel", 0.04)
    p.cyl((0, 0, 3.4), (0, 0, high), 0.3, "steel", 8, ch=0)
    block_box(p, -1.6, 1.6, -1.6, 1.6, high, high + 1.0, "hull", 0.25)
    for turn in range(4):
        with p.at(rot=(0, 0, 90 * turn)):
            block_box(p, -1.3, 1.3, 1.3, 1.95, high - 2.6, high - 0.5, "hull_dark", 0.15)
            block_box(p, -1.05, 1.05, 1.9, 1.99, high - 2.35, high - 0.75, "lamp", 0.04)
    p.cyl((0, 0, high + 1), (0, 0, 45.3), 0.24, "steel", 8, ch=0)
    p.lathe((0.0, 0, 42.6), (1.2, 0, 43.4), [(0, 0.3), (0.5, 1.2), (0.6, 1.5), (0.45, 1.1), (0.1, 0.3)], "bone", 14)
    block_box(p, -0.4, 0.4, -0.4, 0.4, 45.2, 46.0, "heat", 0.12)
    p.finish()
    return p


def barrier():
    """24 long, 4 deep, 9 high: cast sections on feet, pale at the top and striped where it gets hit."""
    p = new("barrier")
    for i in range(3):
        x0, x1 = -12 + 8 * i + 0.12, -4 + 8 * i - 0.12
        rings = []
        for z, y in ((0, 2.0), (1.6, 2.0), (3.4, 1.3), (8.4, 1.0), (9.0, 0.75)):
            rings.append([V(x0, -y, z), V(x1, -y, z), V(x1, y, z), V(x0, y, z)])
        base = len(p.f)
        p.edge.update(range(base + 12, base + 16))
        p.loft(rings, "hull")
        for s in (0, 180):
            with p.at(((x0 + x1) / 2, 0, 0), rot=(0, 0, s)):
                block_box(p, -3.5, 3.5, 0.8, 1.42, 5.2, 7.6, "trim", 0.15)
                p.mark((0, 5, 6.4), (0, -1, 0), (0, 0, 1), 6.6, 1.65, "stripes")
                block_box(p, -0.9, 0.9, 1.4, 2.0, 0.7, 1.2, "lamp", 0.05)
                for x in (-3.0, 3.0):
                    block_box(p, x - 0.3, x + 0.3, 0.9, 1.85, 1.4, 4.6, "hull_dark", 0.12)
    for x in (-4, 4):
        block_box(p, x - 0.5, x + 0.5, -1.35, 1.35, 1.8, 8.2, "steel", 0.2)
    p.finish()
    return p


def scrap(name, paint, seed):
    """A torn plate one unit each way: painted outside, bare inside, with a ragged edge."""
    p = Part(name, (0, 0, 0), None, seed)
    p.uv_size = 1.0
    rng = p.rng
    n = 11
    rim = []
    from math import cos, pi, sin
    for i in range(n):
        a = 2 * pi * (i + rng.uniform(-0.3, 0.3)) / n
        c, s = cos(a), sin(a)
        r = 0.5 / max(abs(c), abs(s)) * rng.uniform(0.72, 1.0)
        rim.append((c * r, s * r, rng.uniform(-0.16, 0.16)))
    # Bent about the middle, so that light catches it differently on either side.
    top = [V(x, y, 0.3 + z - 0.35 * abs(x)) for x, y, z in rim]
    low = [V(x * 0.96, y * 0.96, -0.3 + z - 0.35 * abs(x)) for x, y, z in rim]
    face = [(i, (i + 1) % n, n) for i in range(n)]
    p.add(top + [V(0, 0, 0.42)], face, paint, solid=False)
    p.add(low + [V(0, 0, -0.18)], [tuple(reversed(f)) for f in face], "recess", solid=False)
    from kit import normal_of
    for i, f in enumerate(p.f):
        if (normal_of([p.v[j] for j in f]).z > 0) != (i < n):
            p.f[i] = tuple(reversed(f))
    p.add(top + low, [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)], "steel")
    for y in (-0.28, 0.22):
        block_box(p, -0.4, 0.4, y - 0.05, y + 0.05, -0.5, -0.24, "steel", 0.02)
    p.finish()
    return p


def lump(name, seed):
    """A chunk broken out of a cast wall."""
    p = Part(name, (0, 0, 0), None, seed)
    p.uv_size = 1.0
    rng = p.rng
    from math import cos, pi, sin
    rings = []
    for z, r in ((-0.5, 0.62), (-0.1, 0.98), (0.25, 0.9), (0.5, 0.55)):
        rings.append([V(max(-0.5, min(0.5, 0.6 * r * cos(2 * pi * i / 8 + 0.3) * rng.uniform(0.75, 1.1))),
                        max(-0.5, min(0.5, 0.6 * r * sin(2 * pi * i / 8 + 0.3) * rng.uniform(0.75, 1.1))), z + rng.uniform(-0.07, 0.07)) for i in range(8)])
    p.loft(rings, "hull")
    for k in range(2):
        a = rng.uniform(0, 2 * pi)
        p.cyl((0.2 * cos(a), 0.2 * sin(a), 0.2), (0.45 * cos(a), 0.45 * sin(a), 0.5), 0.03, "steel", 5, ch=0)
    p.finish()
    return p


def build_parts():
    whole = [container("cargo_a", "trim"), container("cargo_b", "bone"), container("cargo_c", "accent"), tank(), mast(), barrier()]
    paints = {"cargo_a": "trim", "cargo_b": "bone", "cargo_c": "accent", "tank": "bone", "mast": "trim"}
    scraps = [scrap(f"{of}_scrap{i}", paint, i) for of, paint in paints.items() for i in range(3)]
    return whole + scraps + [lump(f"barrier_scrap{i}", i) for i in range(3)]
