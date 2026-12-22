"""The warship that came down on the ice moon: the blocks a fight collides with, dressed as its
hull, and the two great pieces of it that lie beyond the edge of play.

As in arena.py, sizes are read from the simulation's source and every model fills its block. The
ice is not here: mech-art makes it when the game starts, from the same blocks.
"""

import math
import re
from pathlib import Path

import arena
from arena import block_box, out, sides, up
from kit import SLOT, Part, V, rect_ring

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/shipfall.rs"
SHIP = {"hull": "ship", "hull_dark": "ship_dark", "bone": "ship", "trim": "ship_trim", "accent": "ship_trim", "lit": "ship_lit"}
# Height of the hull's sides, and the depth of the walls and of the deck over them.
SIDE, THICK, DECK = 78, 14, 12


def blocks():
    text = SOURCE.read_text().split("SHIP: &[Solid] = &[")[1].split("];")[0]
    found = set()
    for numbers in re.findall(r"block\(([^)]*)\)", text):
        _, _, wide, deep, bottom, top = (int(n) for n in numbers.split(","))
        found.add((wide, deep, top - bottom))
    return sorted(found)


def repaint(p, few_lights=True):
    """Turns what arena.py built in the colony's colors into the ship's."""
    known = {SLOT[a]: SLOT[b] for a, b in SHIP.items()}
    p.m = [known.get(m, m) for m in p.m]
    if few_lights:
        for i, m in enumerate(p.m):
            if m == SLOT["ship_lit"] and p.rng.random() < 0.6:
                p.m[i] = SLOT["recess"]


def torn(p, x, half):
    """How likely a plate is gone at x: near the ends of a piece, where the hull broke."""
    return max(0.05, 1.0 - (half - abs(x)) / 17.0)


def side(p, w, d, h):
    """A length of the hull's side. Armor outside, frames and pipes inside, broken ends."""
    rng = p.rng
    block_box(p, -w / 2 + 1.5, w / 2 - 1.5, -d / 2 + 2.6, d / 2 - 2.4, 0, h, "recess", 0.1)
    bays = max(2, round(w / 13))
    xs = [-w / 2 + w * i / bays for i in range(bays + 1)]
    # Outside is toward -y, which is the side the start is on.
    with p.at(rot=(0, 0, 180)):
        with p.at((0, d / 2, 0)):
            for x in xs[1:-1]:
                block_box(p, x - 0.5, x + 0.5, -2.6, -0.8, 0, h, "steel", 0.08)
            for z in range(6, int(h), 9):
                block_box(p, -w / 2 + 1, w / 2 - 1, -2.4, -1.5, z, z + 0.8, "ship_dark", 0.08)
            rows = [(0, 22, "ship"), (22, 45, "ship"), (45, 52, "ship_trim"), (52, h - 1.5, "ship")]
            for k, (z0, z1, paint) in enumerate(rows):
                i = 0
                while i < bays:
                    n = min(bays - i, rng.choice([1, 2, 2]))
                    a, b = xs[i], xs[i + n]
                    i += n
                    if rng.random() < torn(p, (a + b) / 2, w / 2 + (6 if k else -2)):
                        # Gone. A scrap of it is left hanging.
                        if rng.random() < 0.5:
                            m = a + (b - a) * rng.uniform(0.3, 0.6)
                            p.plate([V(m, -1.2, z0 + 1), V(a, -1.2, z0 + 2), V(a, -1.2, z1), V(m + 2, -1.2, z1)], paint, 0.7, 0.2, 0.15)
                        continue
                    p.cover(out(a + 0.1, b - 0.1, z0 + 0.15, z1 - 0.15, -1.1), paint, 15 if paint == "ship" else 9, 0.8, 0.35, calm=0.6, extra=0.14)
            block_box(p, -w / 2, w / 2, -2.4, 0, h - 1.4, h, "ship_dark", 0.2)
            if w > 100:
                p.mark((-w * 0.2, 5, 34), (0, -1, 0), (0, 0, 1), 34, 25.5, "number")
    # Inside: frames, and between them whatever ran along the hull.
    with p.at((0, d / 2, 0)):
        for x in xs:
            x = max(-w / 2 + 0.9, min(w / 2 - 0.9, x))
            block_box(p, x - 0.9, x + 0.9, -2.4, 0, 0, h, "ship_dark", 0.2)
        levels = [0, 18, 38, 58, h]
        for k in range(4):
            block_box(p, -w / 2, w / 2, -2.4, -0.5, levels[k + 1] - 1.4, levels[k + 1], "ship_dark", 0.15)
            for i in range(bays):
                a, b = xs[i] + 1.0, xs[i + 1] - 1.0
                kind = rng.choice(["pipes", "pipes", "plate", "vent", "gone", "gone"])
                if kind != "gone":
                    arena.bay(p, kind, a, b, levels[k] + 0.2, levels[k + 1] - 1.6, "ship_dark")
                if k == 1 and i % 3 == 1:
                    block_box(p, (a + b) / 2 - 1.2, (a + b) / 2 + 1.2, -1.2, -0.2, levels[k + 1] - 2.6, levels[k + 1] - 1.8, "heat", 0.08)
    # The broken ends show its decks one over another.
    for s in (1, -1):
        for z in range(0, int(h), 9):
            block_box(p, s * w / 2 - (1.6 if s > 0 else 0), s * w / 2 + (0 if s > 0 else 1.6), -d / 2 + 1.5 + rng.uniform(0, 2), d / 2 - 1 - rng.uniform(0, 2), z, z + 1.0, "ship_dark", 0.12)
        for _ in range(7):
            y, z = rng.uniform(-d / 2 + 3, d / 2 - 3), rng.uniform(4, h - 8)
            p.cyl((s * (w / 2 - 3), y, z), (s * (w / 2 - 0.1), y, z), rng.uniform(0.3, 0.8), "steel", 8, ch=0)
    repaint(p)


def overhead(p, w, d, h):
    """The deck that is the roof of the hull's inside: plated above, beams and pipes below."""
    rng = p.rng
    e = 1.6
    p.cover(up(-w / 2 + e, w / 2 - e, -d / 2 + e, d / 2 - e, h - 0.4), lambda u, v: "ship_dark" if (int(u * 9) + int(v * 5)) % 7 == 0 else "ship", 17, 0.4, 0.4, calm=0.6, extra=0.1)
    block_box(p, -w / 2 + 1, w / 2 - 1, -d / 2 + 1, d / 2 - 1, 5.0, h - 0.6, "recess", 0.1)
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, 0)):
                block_box(p, -width / 2, width / 2, -e, 0, h - 2.2, h, "ship_dark", 0.25)
                if turn in (0, 180):
                    p.cover(out(-width / 2 + 0.5, width / 2 - 0.5, 0.4, h - 2.4, -1.0), "ship", 15, 0.8, 0.35, calm=0.7, extra=0.1)
                else:
                    for i in range(round(width / 9)):
                        x = -width / 2 + 4 + i * 9
                        block_box(p, x - 0.6, x + 0.6 + rng.uniform(0, 1.5), -2.5 - rng.uniform(0, 1), -rng.uniform(0, 0.8), 0.5, h - 2.4, "steel", 0.1)
    n = max(2, round(w / 16))
    for i in range(n + 1):
        x = max(-w / 2 + 1.1, min(w / 2 - 1.1, -w / 2 + w * i / n))
        block_box(p, x - 0.5, x + 0.5, -d / 2 + 1, d / 2 - 1, 0.6, 5.2, "ship_dark", 0.12)
        block_box(p, x - 1.1, x + 1.1, -d / 2 + 1, d / 2 - 1, 0, 0.7, "steel", 0.12)
        if i < n:
            for y in (-34, 0, 34):
                block_box(p, x + w / n / 2 - 2.2, x + w / n / 2 + 2.2, y - 0.6, y + 0.6, 4.0, 4.9, "lamp" if rng.random() < 0.3 else "recess", 0.1)
    for y in (-46, -42.5, -22, 17, 20.5, 44):
        p.cyl((-w / 2 + 0.2, y, 3.3), (w / 2 - 0.2, y, 3.3), rng.choice([0.8, 1.1, 1.4]), rng.choice(["steel", "ship_dark"]), 9, ch=0)
    if w > 200:
        p.mark((-w * 0.32, 0, h + 20), (0, 0, -1), (0, 1, 0), 40, 60, "arrow")


def rib(p, w, d, h):
    """A bare frame of the hull: an I-beam, upright or across."""
    tall = h > d
    if tall:
        block_box(p, -0.8, 0.8, -d / 2 + 0.8, d / 2 - 0.8, 0, h, "ship_dark", 0.15)
        for y in (-d / 2 + 0.7, d / 2 - 0.7):
            block_box(p, -w / 2, w / 2, y - 0.7, y + 0.7, 0, h, "ship", 0.25)
        for z in range(6, int(h) - 9, 11):
            for s in (1, -1):
                p.beam((s * 1.4, -d / 2 + 1, z), (s * 1.4, d / 2 - 1, z + 8), 1.1, 1.0, "steel", 0.1)
            block_box(p, -w / 2 + 0.3, w / 2 - 0.3, -d / 2 + 0.6, d / 2 - 0.6, z + 8.6, z + 9.4, "ship_dark", 0.1)
        p.plate([V(3, -d / 2 + 0.2, h * 0.56), V(-3, -d / 2 + 0.2, h * 0.5), V(-3, -d / 2 + 0.2, h * 0.8), V(3, -d / 2 + 0.2, h * 0.92)], "ship_trim", 0.2, 0.05, 0.08)
        return
    block_box(p, -0.8, 0.8, -d / 2, d / 2, 0.8, h - 0.8, "ship_dark", 0.15)
    for z in (0.7, h - 0.7):
        block_box(p, -w / 2, w / 2, -d / 2, d / 2, z - 0.7, z + 0.7, "ship", 0.25)
    n = round(d / 11)
    for i in range(n):
        y0, y1 = -d / 2 + d * i / n, -d / 2 + d * (i + 1) / n
        for s in (1, -1):
            p.beam((s * 1.4, y0 + 0.5, 1.4), (s * 1.4, y1 - 0.5, h - 1.4), 1.1, 1.0, "steel", 0.1)
        block_box(p, -w / 2 + 0.3, w / 2 - 0.3, y1 - 0.8, y1, 0.6, h - 0.6, "ship_dark", 0.1)
    for y in (-30, -8, 22):
        p.cyl((1.9, y, 2.5), (1.9, y + 26, 2.5), 0.5, "steel", 7, ch=0)


def turret(p, w, d, h):
    p.uv_size = 16.0
    p.armor([rect_ring(w * 0.8, w * 0.8, d * 0.42, -d * 0.42, 6, 0), rect_ring(w, w, d / 2, -d / 2, 9, h * 0.22), rect_ring(w, w, d / 2, -d / 2, 9, h * 0.45),
             rect_ring(w * 0.86, w * 0.86, d * 0.42, -d * 0.42, 8, h - 0.7)], "ship", 11, 0.6, 0.3, calm=0.6, extra=0.2, caps=(None, "ship_dark"), mats={2: "ship_trim"})
    for y in (-10, 10):
        block_box(p, w / 2 - 7, w / 2, y - 4.4, y + 4.4, 4.6, 13.6, "ship_dark", 0.8)
    for x, y in ((-14, 12), (-14, -12), (4, 0)):
        p.cyl((x, y, h - 1), (x, y, h), 3.2, "ship_dark", 14)


def fallen_turret(p, w, d, h):
    """One that landed on its back, with the drum it turned on in the air."""
    p.armor([rect_ring(w * 0.9, w * 0.9, d * 0.45, -d * 0.45, 7, 0), rect_ring(w, w, d / 2, -d / 2, 9, h * 0.4), rect_ring(w * 0.92, w * 0.92, d * 0.46, -d * 0.46, 8, h * 0.72)],
            "ship", 11, 0.6, 0.3, calm=0.6, extra=0.2, caps=(None, "ship_dark"))
    p.lathe((0, 0, h * 0.7), (0, 0, h), [(0, 17, "steel"), (1.4, 19.5, "ship_dark"), (3.4, 19.5, "steel"), (3.8, 18, "ship_dark"), (5.6, 18, "ship_dark"), (6, 17.2, "steel"), (5.6, 13, "recess"), (3, 12, "recess")], "ship_dark", 40)
    p.armor([rect_ring(30, 30, 17, -17, 9, h * 0.72), rect_ring(26, 26, 15, -15, 8, h - 0.6)], "ship_dark", 9, 0.5, 0.3, calm=0.6)


def barrel(p, w, d, h):
    r = h / 2
    p.lathe((-w / 2, 0, r), (w / 2, 0, r), [(0, r * 0.95, "ship_dark"), (10, r * 0.98, "ship_dark"), (11, r * 0.8, "ship"), (30, r * 0.76, "ship"), (31, r * 0.9, "steel"), (33, r * 0.9, "steel"),
            (34, r * 0.68, "ship"), (w - 9, r * 0.6, "ship"), (w - 8, r * 0.86, "ship_dark"), (w - 0.6, r * 0.86, "ship_dark"), (w, r * 0.74, "steel"), (w - 0.4, r * 0.45, "recess"), (w - 6, r * 0.4, "recess")], "ship", 20)


def belt(p, w, d, h):
    """A thick strake of armor along the foot of the side, with a ledge on top."""
    n = max(2, round(w / 26))
    for i in range(n):
        a, b = -w / 2 + w * i / n, -w / 2 + w * (i + 1) / n
        g = 0.35
        with p.at(((a + b) / 2, 0, 0)):
            half = (b - a) / 2 - g
            ring = lambda y, z: [V(half, d / 2, z), V(-half, d / 2, z), V(-half, -y, z), V(half, -y, z)]
            p.loft([ring(d / 2 - 3.5, 0), ring(d / 2, 9), ring(d / 2, h - 5), ring(d / 2 - 2.2, h)], "ship_dark")
            for y0, z0, y1, z1, paint in ((d / 2 - 3.5, 0.2, d / 2, 9, "ship_dark"), (d / 2, 9, d / 2, h - 5, "ship"), (d / 2, h - 5, d / 2 - 2.2, h, "ship_trim")):
                p.cover([V(-half, -y0, z0), V(half, -y0, z0), V(half, -y1, z1), V(-half, -y1, z1)], paint, 14, 0.35, 0.3, calm=0.7, extra=0.12)
            p.cover(up(-half, half, -d / 2 + 2.6, d / 2 - 0.3, h - 0.3), "ship_dark", 12, 0.3, 0.3, calm=0.7, extra=0.08)


def scrap(p, w, d, h):
    """A sheet of armor standing in the ice, frames on its back, its top edge ragged."""
    along = max(w, d)
    with p.at(rot=(0, 0, 0 if w > d else 90)):
        t = min(w, d)
        block_box(p, -along / 2 + 1, along / 2 - 1, -t * 0.12, t * 0.12, 0, h - 2, "recess", 0.1)
        n = max(3, round(along / 9))
        for i in range(n):
            a, b = -along / 2 + along * i / n, -along / 2 + along * (i + 1) / n
            tops = [h - p.rng.uniform(0, 1.8) for _ in range(2)]
            for s, paint in ((1, "ship"), (-1, "ship_dark")):
                y = s * (t / 2 - 1.0 if s > 0 else t * 0.14)
                q = [V(a, y, 0), V(b, y, 0), V(b, y, tops[1]), V(a, y, tops[0])]
                p.cover(q if s < 0 else [q[1], q[0], q[3], q[2]], paint if p.rng.random() < 0.8 else "ship_trim", 12, 0.7, 0.3, calm=0.7, extra=0.15)
            block_box(p, a - 0.0, a + 1.2, -t / 2, t * 0.2, 0, h - p.rng.uniform(0.5, 3), "steel", 0.15)
        for z in range(5, int(h) - 2, 8):
            block_box(p, -along / 2 + 0.5, along / 2 - 0.5, -t / 2 + 0.6, 0, z, z + 0.9, "ship_dark", 0.1)


def windows(p, w, d, z0, z1, off, every=9.0):
    """A row of lit windows all round, `off` metres in from the block's sides."""
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, 0)):
                half = width / 2 - 11
                block_box(p, -half - 1, half + 1, off - 0.2, off + 0.5, z0 - 0.7, z0, "ship_dark", 0.15)
                block_box(p, -half - 1, half + 1, off - 0.5, off + 0.5, z1, z1 + 0.9, "ship_dark", 0.15)
                n = max(1, round(2 * half / every))
                for i in range(n):
                    a, b = -half + 2 * half * i / n, -half + 2 * half * (i + 1) / n
                    paint = "ship_lit" if p.rng.random() < 0.7 else "recess"
                    p.plate(out(a + 0.4, b - 0.4, z0, z1, off - 0.1), paint, 0.12, 0.05, 0.04)


def citadel(p, w, d, h):
    """The works on the ship's back: sloped armor with its corners cut off, not a building."""
    cut = min(8.0, d * 0.2)
    ring = lambda less, z: rect_ring(w - 2 * less, w - 2 * less, d / 2 - less, less - d / 2, cut, z)
    size = 17 if w > 60 else 12
    if h < 30:
        p.armor([ring(0, 0), ring(0, h * 0.45), ring(2.6, h - 0.6)], "ship", size, 0.8, 0.4, calm=0.6, extra=0.2, caps=(None, "ship_dark"), mats={(0, 0): "ship_trim", (0, 4): "ship_trim"})
        for x in range(int(-w / 2) + 16, int(w / 2) - 10, 21):
            for s in (1, -1):
                block_box(p, x - 2.5, x + 2.5, s * (d / 2 - 5) - 2.5, s * (d / 2 - 5) + 2.5, h - 1.2, h + 1.2, p.rng.choice(["ship_dark", "steel"]), 0.4)
    elif w > 100:
        p.armor([ring(2.4, 0), ring(0, 7), ring(0, 20), ring(1.6, 21), ring(1.6, 27), ring(0, 28), ring(0, h - 9), ring(3, h - 0.6)], "ship", size, 0.9, 0.45, calm=0.55, extra=0.25,
                caps=(None, "ship_dark"), mats={5: "ship_trim", 1: "ship_dark", 3: "ship_dark", (3, 0): "recess", (3, 4): "recess"})
        windows(p, w, d, 21.8, 26.2, 1.5)
        for s in (1, -1):
            # Two small guns on each side, each on a drum.
            for x in (-30, 26):
                p.cyl((x, s * (d / 2 - 7), h - 1), (x, s * (d / 2 - 7), h + 2.6), 4.2, "ship_dark", 18)
                for g in (-1.3, 1.3):
                    p.cyl((x + g, s * (d / 2 - 6), h + 1.6), (x + g, s * (d / 2 + 1), h + 3.4), 0.6, "steel", 10)
    elif w > 50:
        p.armor([ring(0, 0), ring(0, 16), ring(2.2, 19), ring(2.2, 42), ring(0.4, 46), ring(0.4, 60), ring(3, h - 0.6)], "ship", size, 0.8, 0.4, calm=0.55, extra=0.25,
                caps=(None, "ship_dark"), mats={(0, 0): "ship_trim", (0, 4): "ship_trim", 1: "ship_dark", 5: "ship_dark"})
        windows(p, w, d, 24, 28, 2.0)
        windows(p, w, d, 34, 38, 2.0)
        for turn, far, width in sides(w, d):
            with p.at(rot=(0, 0, -turn)):
                with p.at((0, far, 0)):
                    for x in (-width * 0.3, 0, width * 0.3):
                        block_box(p, x - 0.9, x + 0.9, 0.2, 3, 17, 46, "ship_dark", 0.3)
    else:
        # The tower: a narrow neck, and the bridge at its top like a head on it.
        p.armor([ring(0, 0), ring(0, 9), ring(2.9, 14), ring(2.9, 62), ring(0, 69), ring(0, 73), ring(1.4, 74), ring(1.4, 80), ring(0, 81), ring(0, 88), ring(3, h - 0.6)], "ship", size, 0.7, 0.35,
                calm=0.55, extra=0.25, caps=(None, "ship_dark"), mats={1: "ship_dark", 3: "ship_dark", 5: "ship_dark", 7: "ship_dark", (8, 0): "ship_trim", (8, 4): "ship_trim", (8, 2): "ship_trim", (8, 6): "ship_trim"})
        windows(p, w, d, 74.6, 79.4, 1.3, 4.0)
        for z in (24, 38, 52):
            windows(p, w, d, z, z + 2.4, 2.8, 5.0)
        for s in (1, -1):
            block_box(p, s * (w / 2 - 1.5) - 1.4, s * (w / 2 - 1.5) + 1.4, -3, 3, 12, 64, "ship_dark", 0.4)
            p.pipe([V(s * 5, d / 2 - 2.0, 10), V(s * 5, d / 2 - 2.0, 62)], 0.7, "steel", 8)
        # What it listened with. Thin enough that a mech going through it is no matter.
        p.cyl((0, 0, h - 1), (0, 0, h + 34), 1.3, "ship", 12, r2=0.5)
        for z, r in ((h + 9, 9), (h + 17, 7), (h + 25, 4.5)):
            p.beam((-r, 0, z), (r, 0, z), 0.7, 0.7, "steel", 0.08)
            p.beam((0, -r * 0.7, z), (0, r * 0.7, z), 0.7, 0.7, "steel", 0.08)
            for s in (1, -1):
                p.cyl((s * r, 0, z - 2), (s * r, 0, z + 4), 0.28, "steel", 8)
        p.cyl((9, 0, h - 1), (9, 0, h + 5), 0.9, "steel", 10)
        p.lathe((9, 0, h + 6), (15, 0, h + 10), [(0, 0.8, "steel"), (0.4, 3.4, "ship"), (1.8, 6.4, "ship"), (2.6, 7.2, "ship_dark"), (1.9, 6.0, "ship"), (0.8, 3.0, "ship"), (0.6, 0.4, "steel")], "ship", 26)


def block(w, d, h):
    p = Part(f"ship_{w}x{d}x{h}", (0, 0, 0), None, 0)
    p.uv_size = 32.0
    if h == SIDE and w > 20:
        side(p, w, d, h)
    elif h == SIDE or (h == DECK and w == 6):
        rib(p, w, d, h)
    elif h == DECK:
        overhead(p, w, d, h)
    elif (w, d, h) == (56, 44, 18):
        turret(p, w, d, h)
    elif (w, d, h) == (44, 44, 20):
        fallen_turret(p, w, d, h)
    elif h == 6:
        barrel(p, w, d, h)
    elif d == THICK and h == 40:
        belt(p, w, d, h)
    elif min(w, d) <= 10:
        scrap(p, w, d, h)
    else:
        citadel(p, w, d, h)
    p.finish()
    repaint(p, few_lights=False)
    over = max(max(abs(v.x) for v in p.v) - w / 2, max(abs(v.y) for v in p.v) - d / 2, max(v.z for v in p.v) - h)
    if over > 0.4:
        print(f"{p.name} stands {over:.2f} m out of its block")
    return p


def ring(w, top, low, z, c=0.2):
    """A slice through the great hull: broad shoulders, a narrower keel."""
    h = top - low
    return [V(w * 0.3, top, z), V(-w * 0.3, top, z), V(-w * 0.5, top - h * c, z), V(-w * 0.5, low + h * 0.42, z), V(-w * 0.2, low, z), V(w * 0.2, low, z), V(w * 0.5, low + h * 0.42, z), V(w * 0.5, top - h * c, z)]


def bow():
    """The front third. Its broken end is at the origin and the prow is up, 900 m along z; the deck
    faces +y."""
    p = Part("bow", (0, 0, 0), None, 3)
    p.uv_size = 64.0
    shape = [(0, 190, 95, -105), (120, 200, 98, -110), (300, 190, 98, -108), (470, 160, 94, -96), (620, 118, 88, -70), (760, 70, 80, -34), (860, 32, 74, 6), (900, 10, 70, 36)]
    rings = [ring(w, top, low, z) for z, w, top, low in shape]
    p.armor(rings, "ship", 44, 2.2, 1.6, calm=0.55, extra=0.16, caps=(None, "ship_dark"), mats={2: "ship_trim", 6: "ship_trim", 4: "ship_dark"})
    # Batteries down the deck, a step in it, and the anchor recesses.
    for z, w in ((90, 70), (230, 70), (390, 58)):
        with p.at((0, 97, z), rot=(-90, 0, 0)):
            p.armor([rect_ring(w, w, 30, -30, 14, 0), rect_ring(w * 0.8, w * 0.8, 24, -24, 12, 24)], "ship_dark", 18, 1.2, 0.8, calm=0.6)
            for x in (-w * 0.2, w * 0.2):
                p.cyl((x, 20, 14), (x, 92, 14), 5, "ship", 14)
    with p.at((0, 97, 20), rot=(-90, 0, 0)):
        p.armor([rect_ring(96, 96, 40, -34, 12, 0), rect_ring(84, 84, 34, -30, 10, 46), rect_ring(46, 46, 22, -22, 8, 50), rect_ring(38, 38, 18, -18, 8, 118)], "ship", 22, 1.6, 1, calm=0.6, mats={(2, 0): "ship_lit"})
    # Frames that stick out of the broken end.
    for i in range(26):
        t = 2 * math.pi * i / 26
        x, y = 88 * math.cos(t), -5 + 92 * math.sin(t)
        long = p.rng.uniform(12, 70)
        p.beam((x, y, 10), (x * p.rng.uniform(0.85, 1.05), y * p.rng.uniform(0.85, 1.05), -long), 6, 4, "ship_dark", 0.6)
    for k in range(-90, 90, 22):
        p.box((0, k, -6 - p.rng.uniform(0, 22)), (150, 3, 40), "ship_dark", 0.5)
    repaint(p, few_lights=False)
    return p


def stern():
    """The engines: three bells, each wide enough to swallow a block of flats. They face -y."""
    p = Part("stern", (0, 0, 0), None, 4)
    p.uv_size = 64.0
    with p.at((0, 0, 60), rot=(90, 0, 0)):
        rings = [ring(w, top, low, z, 0.26) for z, w, top, low in ((-330, 210, 100, -110), (-160, 250, 120, -130), (-30, 280, 130, -140), (0, 262, 122, -132))]
        p.armor(rings, "ship", 42, 2.4, 1.6, calm=0.55, extra=0.16, caps=("ship_dark", "ship_dark"), mats={2: "ship_trim", 6: "ship_trim"})
        for x, y, r in ((-76, -20, 58), (76, -20, 58), (0, 66, 40)):
            p.nozzle((x, y, -6), (0, 0, 1), r, r * 1.7, petals=20, glow=False)
        for x in (-128, 128):
            p.armor([rect_ring(20, 14, 70, -70, 6, -230), rect_ring(16, 12, 52, -52, 5, 20)], "ship_dark", 30, 1.5, 1, calm=0.6)
            with p.at((x, 40, 0)):
                p.armor([rect_ring(16, 16, 110, -40, 5, -220), rect_ring(12, 12, 150, -20, 4, -40)], "ship", 34, 1.6, 1, calm=0.6)
    return p


def build_parts():
    return [block(*b) for b in blocks()] + [bow(), stern()]


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        total += part.tris()
        print(part.name, part.tris())
    print("total", total)
