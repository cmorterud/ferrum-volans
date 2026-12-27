"""The field of wrecks in open space: a harbour's hub, what is left of the fleet that died over it, and
the far larger wrecks that nobody gets to.

The simulation collides with blocks, and each of its wrecks is a few of them. They are read from its
source, and every wreck here is one model that fills its blocks, with its own middle at the origin.
"""

import math
import re
from pathlib import Path

import arena
from arena import block_box, out, sides
from kit import Part, V, rect_ring

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/drift.rs"


def wrecks():
    """The blocks of each wreck by its name: middle x and y, wide, deep, bottom and top."""
    found = {}
    for name, body in re.findall(r"/// (\w+)\n(?:pub\(super\) )?const [A-Z]+: &\[Solid\] = &\[(.*?)\];", SOURCE.read_text(), re.S):
        numbers = re.findall(r"block\(([^)]*)\)", body)
        found[name] = [(x, -z, w, d, low, high) for x, z, w, d, low, high in (map(int, n.split(",")) for n in numbers)]
    return found


# Surfaces --------------------------------------------------------------------------------------
def panel(p, x0, x1, z0, z1, paint, torn, cell=24.0, h=0.9):
    """A face of plates that looks toward +y. `torn(x, z)` is how likely a stretch of it is gone, and
    there its frames and pipes show."""
    rng = p.rng
    w, l = x1 - x0, z1 - z0
    nx, nz = max(1, round(w / cell)), max(1, round(l / cell))
    for i in range(nx):
        for k in range(nz):
            a, b = x0 + w * i / nx, x0 + w * (i + 1) / nx
            c, d = z0 + l * k / nz, z0 + l * (k + 1) / nz
            u, v = (a + b) / 2, (c + d) / 2
            if rng.random() < torn(u, v):
                bones(p, a, b, c, d)
                continue
            p.cover(out(a, b, c, d, 0.0), paint(u, v) if callable(paint) else paint, max(7.0, min(b - a, d - c) * 0.72), h, 0.34, calm=0.6, extra=0.16)


def bones(p, x0, x1, z0, z1):
    """What is under a plate that is gone: frames, a pipe or two, and now and then something that still glows."""
    rng = p.rng
    n = max(2, round((x1 - x0) / 6))
    for i in range(n + 1):
        x = x0 + 0.4 + (x1 - x0 - 0.8) * i / n
        if rng.random() < 0.85:
            block_box(p, x - 0.35, x + 0.35, -0.9, 0.5, z0, z1 - rng.uniform(0, 0.3) * (z1 - z0), "fleet_dark", 0.08)
    for z in (z0 + 0.6, (z0 + z1) / 2, z1 - 0.6):
        block_box(p, x0, x1, -0.9, 0.2, z - 0.4, z + 0.4, "steel", 0.08)
    for _ in range(2):
        z = rng.uniform(z0 + 1, z1 - 1)
        p.cyl((x0, -0.3, z), (x1, -0.3, z), rng.uniform(0.25, 0.6), "steel", 7, ch=0)
    if rng.random() < 0.16:
        x, z = rng.uniform(x0 + 1, x1 - 1), rng.uniform(z0 + 1, z1 - 1)
        block_box(p, x - 0.8, x + 0.8, -0.8, -0.2, z - 0.5, z + 0.5, "heat", 0.08)


def dress(p, block, paint="fleet", dark="fleet_dark", torn=lambda x, y, z: 0.12, trim=None, skip=(), cell=24.0):
    """A block with its corners cut off, and plates on its faces. `skip` are faces nobody can see: 0 to 3
    are the sides as in arena.py, "top" and "bottom"."""
    x, y, w, d, low, high = block
    tall = high - low
    cut = min(2.6, 0.22 * min(w, d, tall))
    p.box((x, y, (low + high) / 2), (w - 0.9, d - 0.9, tall - 0.9), dark, cut)
    e = cut + 0.5
    pick = lambda u, v: trim if trim and p.rng.random() < 0.12 else paint
    for k, (turn, far, width) in enumerate(sides(w, d)):
        if k in skip or width < 4 or tall < 4:
            continue
        with p.at((x, y, 0), rot=(0, 0, -turn)):
            with p.at((0, far - 0.75, 0)):
                panel(p, -width / 2 + e, width / 2 - e, low + e, high - e, pick, lambda u, v: torn(x + (u if turn == 0 else 0), y, v), cell, 0.75)
    for name, z, turn in (("top", high, 90), ("bottom", low, -90)):
        if name in skip or min(w, d) < 4:
            continue
        with p.at((x, y, z), rot=(turn, 0, 0)):
            with p.at((0, -0.75, 0)):
                panel(p, -w / 2 + e, w / 2 - e, -d / 2 + e, d / 2 - e, pick, lambda u, v: torn(x + u, y + v, z), cell, 0.75)


def splinters(p, x, y0, y1, z0, z1, way, count=14, long=9.0):
    """The broken end of a hull at x: beams, decks and pipes that end anywhere. `way` is 1 toward +x."""
    rng = p.rng
    for z in range(int(z0) + 4, int(z1) - 2, 9):
        a, b = sorted((x - way * 3, x + way * rng.uniform(0.5, long * 0.6)))
        block_box(p, a, b, y0 + rng.uniform(1, 6), y1 - rng.uniform(1, 6), z, z + 0.9, "fleet_dark", 0.1)
    for _ in range(count):
        y, z = rng.uniform(y0 + 1, y1 - 1), rng.uniform(z0 + 1, z1 - 1)
        end = V(x + way * rng.uniform(1, long), y + rng.uniform(-2, 2), z + rng.uniform(-2, 2))
        if rng.random() < 0.5:
            p.beam((x - way * 2, y, z), end, rng.uniform(0.6, 1.5), 0.8, rng.choice(["fleet_dark", "steel"]), 0.1)
        else:
            p.cyl((x - way * 2, y, z), end, rng.uniform(0.25, 0.8), "steel", 7, ch=0)
    for _ in range(3):
        y, z = rng.uniform(y0 + 3, y1 - 3), rng.uniform(z0 + 3, z1 - 3)
        a, b = sorted((x, x + way * 0.7))
        block_box(p, a, b, y - 1.2, y + 1.2, z - 0.4, z + 0.4, "heat", 0.08)


def along_x(p, x, y=0.0, z=0.0, back=False):
    """Inside, z runs along x, x is up, and y stays. `back` runs toward -x."""
    return p.at((x, y, z), rot=(0, 90, 0)) if not back else p.at((x, y, z), rot=(0, -90, 0))


def windows(p, w, d, z0, z1, off, every=5.0, lit=0.55):
    """A row of windows round a tower whose middle is here."""
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, 0)):
                half = width / 2 - 2.0
                n = max(1, round(2 * half / every))
                for i in range(n):
                    a, b = -half + 2 * half * i / n, -half + 2 * half * (i + 1) / n
                    p.plate(out(a + 0.3, b - 0.3, z0, z1, -off), "lit" if p.rng.random() < lit else "recess", 0.12, 0.05, 0.04)


# The wrecks ------------------------------------------------------------------------------------
def hub(p, blocks):
    """The harbour: decks round a gate, and towers that stand up and hang down. It still has power."""
    p.uv_size = 32.0
    decks, towers, links = blocks[:4], blocks[4:8], blocks[8:]
    for block in decks:
        dress(p, block, "hull", "hull_dark", lambda x, y, z: 0.1, "trim", cell=30.0)
    for x, y, w, d, low, high in towers:
        with p.at((x, y, 10 if low > 0 else -10), rot=(0, 0, 0) if low > 0 else (180, 0, 0)):
            arena.building(p, w, d, high - low)
            arena.roof(p, w, d, high - low, mark="arrow")
    for block in links:
        dress(p, block, "hull", "hull_dark", lambda x, y, z: 0.25, "trim", cell=15.0)
    # Lamps all round the gate, and clamps that ships lay in.
    for turn, far, width in sides(120, 120):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, 0)):
                for s in (1, -1):
                    block_box(p, -width / 2 + 2, width / 2 - 2, 0.2, 2.4, s * 9.6 - 0.6, s * 9.6 + 0.6, "trim", 0.2)
                    for i in range(-5, 6):
                        block_box(p, i * 10 - 1.2, i * 10 + 1.2, -0.2, 0.4, s * 5 - 0.6, s * 5 + 0.6, "lamp", 0.1)
                for x in (-34, 34):
                    block_box(p, x - 4, x + 4, -5.0, 0.5, -5, 5, "hull_dark", 0.8)
                    block_box(p, x - 2.4, x + 2.4, -8.0, -4.5, -3, 3, "trim", 0.5)
    for s in (1, -1):
        p.mark((-40 * s, 105 * s, 60), (0, 0, -1), (0, 1, 0), 44, 33, "number")
        p.mark((40, 105 * s, -60), (0, 0, 1), (0, 1, 0), 60, 30, "stripes")
    # Masts at the outer corners.
    for x, y in ((144, 60), (-144, -60)):
        for s in (1, -1):
            p.cyl((x, y, s * 9), (x, y, s * 46), 1.1, "hull", 10, r2=0.4)
            block_box(p, x - 0.6, x + 0.6, y - 0.6, y + 0.6, *sorted((s * 46, s * 47.4)), "heat", 0.1)


def carrier(p, blocks):
    """Deck, hull, island and engines. It went dead in one piece, so its deck can still be landed on."""
    p.uv_size = 32.0
    deck, hull, island, bridge, engine = blocks
    near = lambda x, y, z: 0.55 if (x - 24) ** 2 + (y - 78) ** 2 < 900 or (x + 30) ** 2 + (y + 60) ** 2 < 500 else 0.05
    dress(p, deck, "fleet", "fleet_dark", near, None, cell=18.0)
    # Two lanes down the deck.
    for x in (-34, 26):
        for y in range(-132, 140, 22):
            if near(x, y, 0) < 0.5:
                block_box(p, x - 0.7, x + 0.7, y - 6, y + 6, -0.35, 0.12, "fleet_trim", 0.08)
    p.mark((-4, 112, 40), (0, 0, -1), (0, 1, 0), 44, 33, "number")
    p.mark((-4, -108, 40), (0, 0, -1), (0, 1, 0), 40, 40, "deck")
    x, y, w, d, low, high = hull
    # Along the ship, from its bow at +y to its stern.
    with p.at((x, y, (low + high) / 2), rot=(-90, 0, 0)):
        half, tall = d / 2, high - low
        ring = lambda wide, deep, at, drop=0.0: rect_ring(wide, wide * 0.72, tall / 2 - drop, -tall / 2 + deep, 7, at)
        p.armor([ring(w * 0.94, 0, -half), ring(w, 0, -half * 0.6), ring(w, 0, half * 0.45), ring(w * 0.72, 6, half * 0.8), ring(w * 0.34, 16, half)],
                "fleet", 17, 0.9, 0.4, calm=0.6, extra=0.18, caps=("fleet_dark", "fleet_dark"), mats={2: "fleet_trim", 6: "fleet_trim"})
    x, y, w, d, low, high = island
    with p.at((x, y, low)):
        ring = lambda less, z: rect_ring(w - less, w - less, d / 2 - less, less - d / 2, 3, z)
        p.armor([ring(0, 0), ring(0, 12), ring(2.5, 15), ring(2.5, 30), ring(0, 33), ring(1.5, high - low - 0.5)], "fleet", 11, 0.7, 0.35, calm=0.6, extra=0.25,
                caps=(None, "fleet_dark"), mats={1: "fleet_dark", 3: "fleet_dark", 4: "fleet_trim"})
        windows(p, w, d, 19, 22, 1.3)
        windows(p, w, d, 25, 28, 1.3)
    x, y, w, d, low, high = bridge
    with p.at((x, y, low)):
        ring = lambda less, z: rect_ring(w - less, w - less, d / 2 - less / 2, less / 2 - d / 2, 2, z)
        p.armor([ring(2, 0), ring(2, 12), ring(0, 16), ring(0, 24), ring(2.5, high - low - 0.5)], "fleet", 8, 0.5, 0.3, calm=0.6, extra=0.25, caps=(None, "fleet_dark"), mats={2: "fleet_trim"})
        windows(p, w, d, 17.5, 21, 0.2, 3.4)
        for s in (1, -1):
            p.cyl((0, s * 8, high - low - 1), (0, s * 8, high - low + 13), 0.5, "steel", 8, r2=0.2)
    x, y, w, d, low, high = engine
    dress(p, (x, y, w, d, low, high), "fleet_dark", "fleet_dark", lambda *_: 0.15, "fleet", cell=16.0)
    for s in (1, -1):
        p.nozzle((x + s * 12, y - d / 2 - 1, (low + high) / 2), (0, -1, 0), 10.5, 12, petals=14, glow=False)


def bow(p, blocks):
    """The front of a cruiser. Its prow points to -x, and it broke off at the other end."""
    p.uv_size = 32.0
    ring = lambda wide, low, high, at, cut=9.0: rect_ring(high - low, (high - low) * 0.8, wide / 2, -wide / 2, cut, at, 0.0)
    with along_x(p, 0, back=True):
        # Up is +x here, so the middle of each slice is given by shifting it.
        def slice_at(at, wide, low, high, cut):
            return [q + V((low + high) / 2, 0, 0) for q in ring(wide, low, high, at, cut)]
        p.armor([slice_at(-101, 62, -29, 27, 12), slice_at(-40, 64, -30, 28, 12), slice_at(56, 62, -29, 27, 12), slice_at(76, 44, -23, 20, 9), slice_at(126, 36, -19, 14, 7), slice_at(158, 20, -12, 7, 4), slice_at(172, 6, -6, 3, 1.4)],
                "fleet", 17, 0.95, 0.42, calm=0.55, extra=0.2, caps=("fleet_dark", "fleet_dark"), mats={2: "fleet_trim", (2, 0): "fleet_trim", (2, 4): "fleet_trim", 4: "fleet_dark"})
    splinters(p, 102, -29, 29, -28, 26, 1, 30, 11)
    _, _, _, works, mast, keel = blocks
    x, y, w, d, low, high = works
    with p.at((x, y, low - 1)):
        r = lambda less, z: rect_ring(w - 2 * less, w - 2 * less, d / 2 - less, less - d / 2, 5, z)
        p.armor([r(0, 0), r(0, 10), r(1.8, 12), r(1.8, 17), r(0, 19), r(3, high - low + 0.5)], "fleet", 13, 0.8, 0.4, calm=0.6, extra=0.25, caps=(None, "fleet_dark"), mats={1: "fleet_dark", 2: "fleet_dark", 3: "fleet_dark"})
        windows(p, w, d, 13, 16, 0.6, 6.0, 0.35)
    x, y, w, d, low, high = mast
    with p.at((x, y, low - 1)):
        r = lambda less, z: rect_ring(w - 2 * less, w - 2 * less, d / 2 - less, less - d / 2, 3, z)
        p.armor([r(0, 0), r(3.5, 6), r(3.5, 22), r(0, 27), r(0, 33), r(3, high - low + 0.5)], "fleet", 9, 0.6, 0.35, calm=0.6, extra=0.25, caps=(None, "fleet_dark"), mats={1: "fleet_dark", 3: "fleet_trim"})
        windows(p, w, d, 28, 31.5, 0.2, 3.6, 0.35)
        for s in (1, -1):
            p.cyl((s * 5, 0, high - low), (s * 5, 0, high - low + 16), 0.6, "steel", 8, r2=0.2)
    # A gun on the foredeck, out of its bearings.
    with p.at((-28, 3, 28), rot=(4, 9, 24)):
        p.armor([rect_ring(30, 30, 12, -12, 5, 0), rect_ring(24, 24, 10, -10, 4, 8)], "fleet_dark", 9, 0.6, 0.3, calm=0.6)
        for s in (-4, 4):
            p.cyl((-12, s, 4.5), (-38, s, 6), 1.4, "steel", 12)
    dress(p, keel, "fleet_dark", "fleet_dark", lambda x, y, z: 0.3, None, ("top",), 14.0)


def ribs(p, blocks):
    """A freighter that burned out. Only its spine, its floor and its frames are left."""
    p.uv_size = 32.0
    spine, frames, floor = blocks[0], blocks[1:-1], blocks[-1]
    dress(p, spine, "fleet_dark", "fleet_dark", lambda *_: 0.2, "fleet_trim", cell=16.0)
    dress(p, floor, "fleet", "fleet_dark", lambda x, y, z: 0.42, "fleet_trim", ("bottom",) if False else (), 19.0)
    for x, y, w, d, low, high in frames:
        upright = d < 40
        if upright:
            block_box(p, x - 1.4, x + 1.4, y - d / 2 + 1, y + d / 2 - 1, low, high, "fleet_dark", 0.2)
            for s in (1, -1):
                block_box(p, x - w / 2, x + w / 2, y + s * (d / 2 - 1) - 1, y + s * (d / 2 - 1) + 1, low, high, "fleet" if s * y > 0 else "fleet_dark", 0.35)
            for z in range(int(low) + 6, int(high) - 8, 13):
                for s in (1, -1):
                    p.beam((x + s * 2.4, y - d / 2 + 1, z), (x + s * 2.4, y + d / 2 - 1, z + 9), 1.3, 1.0, "steel", 0.1)
            # The outside still has a strake of plate here and there.
            for z in range(int(low) + 4, int(high) - 12, 16):
                if p.rng.random() < 0.55:
                    o = 1 if y > 0 else -1
                    a, b = x - w / 2 - p.rng.uniform(0, 5), x + w / 2 + p.rng.uniform(0, 6)
                    block_box(p, a, b, *sorted((y + o * (d / 2 - 0.2), y + o * (d / 2 + 0.9))), z, z + p.rng.uniform(8, 13), p.rng.choice(["fleet", "fleet", "fleet_trim"]), 0.3)
            if high < 50 and not any(b[0] == x and b[3] > 40 for b in frames):
                # Broken off.
                for _ in range(5):
                    a = V(x + p.rng.uniform(-4, 4), y + p.rng.uniform(-5, 5), high - 1)
                    p.beam(a, a + V(p.rng.uniform(-3, 3), p.rng.uniform(-4, 4), p.rng.uniform(3, 9)), 1.0, 0.8, "steel", 0.1)
        else:
            block_box(p, x - 1.4, x + 1.4, y - d / 2 - 6, y + d / 2 + 6, low + 1, high - 1, "fleet_dark", 0.2)
            for z in (low + 1, high - 1):
                block_box(p, x - w / 2, x + w / 2, y - d / 2 - 7, y + d / 2 + 7, z - 1, z + 1, "fleet", 0.35)
            n = 10
            for i in range(n):
                a, b = y - d / 2 + d * i / n, y - d / 2 + d * (i + 1) / n
                for s in (1, -1):
                    p.beam((x + s * 2.4, a, low + 2), (x + s * 2.4, b, high - 2), 1.2, 1.0, "steel", 0.1)
            # Haunches, which make a hoop of it.
            for s in (1, -1):
                p.beam((x, y + s * (d / 2 - 1), low - 13), (x, y + s * (d / 2 - 16), low + 1), 7, 2.4, "fleet_dark", 0.3)
    # Stringers from frame to frame, and what is left of the cargo's racks.
    for y, z in ((62, 34), (-62, 34), (63, -14), (-63, -14), (40, 64), (-34, 64)):
        x = -146
        while x < 90:
            if p.rng.random() < 0.72:
                p.beam((x, y, z), (x + 56, y, z), 2.2, 1.6, p.rng.choice(["steel", "fleet_dark"]), 0.15)
            x += 56
    for x in range(-120, 130, 30):
        block_box(p, x - 6, x + 6, -30, 30, -44.5, -42, "steel", 0.2)
    splinters(p, 150, -60, 60, -56, -44, 1, 16, 14)


def drive(p, blocks):
    """The engine room of a battleship: four bells, each wide enough for a mech to stand in."""
    p.uv_size = 32.0
    room, neck, bells, fin = blocks[0], blocks[1], blocks[2:6], blocks[6]
    x, y, w, d, low, high = room
    with along_x(p, x):
        r = lambda wide, tall, at, cut=14: rect_ring(tall, tall, wide / 2, -wide / 2, cut, at)
        p.armor([r(d - 16, high - low - 14, -w / 2), r(d, high - low, -w / 2 + 14), r(d, high - low, w / 2 - 22), r(d - 6, high - low - 5, w / 2 - 20), r(d - 6, high - low - 5, w / 2 - 8), r(d, high - low, w / 2)],
                "husk", 18, 1.0, 0.45, calm=0.55, extra=0.22, caps=("fleet_dark", "fleet_dark"), mats={2: "husk_trim", 3: "fleet_dark", (1, 2): "husk_trim", (1, 6): "husk_trim"})
    dress(p, neck, "husk", "fleet_dark", lambda x, y, z: 0.45, "husk_trim", cell=15.0)
    x, y, w, d, low, high = neck
    splinters(p, x - w / 2, y - d / 2, y + d / 2, low, high, -1, 26, 10)
    for x, y, w, d, low, high in bells:
        p.nozzle((x - w / 2 - 1, y, (low + high) / 2), (1, 0, 0), min(d, high - low) / 2, w, petals=18, glow=False)
        for t in range(4):
            a = math.pi / 4 + t * math.pi / 2
            c, s = math.cos(a), math.sin(a)
            p.pipe([V(x - w / 2 - 1, y + 21 * c, (low + high) / 2 + 21 * s), V(x - 12, y + 23 * c, (low + high) / 2 + 23 * s), V(x, y + 20 * c, (low + high) / 2 + 20 * s)], 1.1, "steel", 8)
    x, y, w, d, low, high = fin
    with p.at((x, y, low - 1)):
        r = lambda less, z, back=0.0: [q + V(back, 0, 0) for q in rect_ring(w - less, w - less, d / 2 - less * 0.06, less * 0.06 - d / 2, 3, z)]
        p.armor([r(0, 0), r(8, 24, 3), r(24, high - low + 0.6, 9)], "husk", 13, 0.7, 0.35, calm=0.6, extra=0.15, caps=(None, "fleet_dark"), mats={(1, 0): "husk_trim", (1, 4): "husk_trim"})


def turret(p, blocks):
    """A battleship's main battery, torn out with the drum it turned on."""
    p.uv_size = 16.0
    house, drum, *barrels = blocks
    x, y, w, d, low, high = house
    with p.at((x, y, low)):
        tall = high - low
        r = lambda wide, deep, at, back=0.0: [q + V(back, 0, 0) for q in rect_ring(wide, wide, deep / 2, -deep / 2, 13, at)]
        p.armor([r(w * 0.86, d * 0.86, 0), r(w, d, tall * 0.2), r(w, d, tall * 0.55), r(w * 0.8, d * 0.84, tall - 0.6, -5)], "husk", 13, 0.8, 0.36, calm=0.55, extra=0.25, caps=("fleet_dark", "husk"), mats={(1, 2): "husk_trim", (1, 6): "husk_trim", 2: "husk"})
        for s in (1, -1):
            p.cyl((-20, s * 20, tall - 1), (-20, s * 20, tall + 2.4), 4, "fleet_dark", 16)
            block_box(p, -8, 6, s * (d / 2 + 0.5) - 1.2, s * (d / 2 + 0.5) + 1.2, tall * 0.62, tall * 0.8, "fleet_dark", 0.4)
        p.mark((-w, 0, tall * 0.4), (1, 0, 0), (0, 0, 1), 24, 18, "number")
    x, y, w, d, low, high = drum
    p.lathe((x, y, high + 1), (x, y, low), [(0, w * 0.5, "steel"), (3, w * 0.5, "steel"), (3.4, w * 0.46, "fleet_dark"), (9, w * 0.46, "fleet_dark"), (9.4, w * 0.5, "steel"), (12, w * 0.5, "steel"), (12.4, w * 0.42, "fleet_dark"),
                                            (high - low - 1, w * 0.4, "fleet_dark"), (high - low + 1, w * 0.38, "steel"), (high - low, w * 0.3, "recess"), (high - low - 9, w * 0.28, "recess")], "fleet_dark", 40)
    for x, y, w, d, low, high in barrels:
        r = (high - low) / 2
        z = (low + high) / 2
        broken = w < 100
        profile = [(0, r, "fleet_dark"), (12, r, "fleet_dark"), (13, r * 0.8, "husk"), (w * 0.42, r * 0.76, "husk"), (w * 0.43, r * 0.92, "steel"), (w * 0.46, r * 0.92, "steel"), (w * 0.47, r * 0.7, "husk")]
        profile += [(w - 1, r * 0.66, "husk"), (w, r * 0.6, "steel"), (w - 1, r * 0.4, "recess"), (w - 9, r * 0.36, "recess")] if broken else \
                   [(w - 12, r * 0.62, "husk"), (w - 11, r * 0.88, "fleet_dark"), (w - 0.6, r * 0.88, "fleet_dark"), (w, r * 0.76, "steel"), (w - 0.5, r * 0.46, "recess"), (w - 9, r * 0.4, "recess")]
        p.lathe((x - w / 2, y, z), (x + w / 2, y, z), profile, "husk", 22)


def slab(p, blocks):
    """A sheet of armor as big as a square in a town. Its frames are still on its back."""
    p.uv_size = 32.0
    sheet, box = blocks
    x, y, w, d, low, high = sheet
    ragged = lambda x, y, z: 0.55 if abs(x) > 56 or abs(y) > 34 else 0.06
    dress(p, sheet, "fleet", "fleet_dark", ragged, "fleet_trim", cell=16.0)
    for i in range(-4, 5):
        a = p.rng.uniform(30, 46)
        block_box(p, i * 16 - 0.9, i * 16 + 0.9, -a, p.rng.uniform(30, 46), high - 0.8, high + 1.6, "fleet_dark", 0.2)
    splinters(p, w / 2 - 1, -d / 2, d / 2, low, high, 1, 9, 6)
    splinters(p, -w / 2 + 1, -d / 2, d / 2, low, high, -1, 9, 6)
    dress(p, box, "fleet", "fleet_dark", lambda *_: 0.3, None, ("bottom",), 13.0)
    p.mark((-30, 0, -40), (0, 0, 1), (0, 1, 0), 52, 39, "number")


def spoke(p, blocks):
    """A tower of the harbour that was torn off it: a shaft, rings that ships lay at, and its head."""
    p.uv_size = 32.0
    shaft, head, *rings = blocks
    x, y, w, d, low, high = shaft
    r = w / 2
    prof = [(0, r * 0.7, "hull_dark"), (1, r, "hull_dark")]
    at = 8.0
    while at < high - low - 14:
        prof += [(at, r, "hull"), (at + 0.6, r * 0.93, "hull_dark"), (at + 2.4, r * 0.93, "hull_dark"), (at + 3, r, "hull")]
        at += 14
    prof += [(high - low, r, "hull")]
    p.lathe((x, y, low), (x, y, high + 1), prof, "hull", 16)
    for k in range(8):
        a = math.pi / 8 + k * math.pi / 4
        c, s = math.cos(a), math.sin(a)
        if k % 2 == 0:
            p.beam((r * c, r * s, low + 4), (r * c, r * s, high), 3.0, 2.2, "hull_dark", 0.3)
        else:
            for z in range(int(low) + 14, int(high) - 10, 14):
                if p.rng.random() < 0.6:
                    with p.at((r * c, r * s, z), rot=(0, 0, math.degrees(a) - 90)):
                        p.plate(out(-4.5, 4.5, 0, 6, 0.1), "lit" if p.rng.random() < 0.5 else "recess", 0.3, 0.05, 0.05)
    for x, y, w, d, low, high in rings:
        h = high - low
        p.lathe((x, y, low), (x, y, high), [(0, w * 0.34, "hull_dark"), (0, w * 0.46, "hull_dark"), (3, w * 0.5, "trim"), (6, w * 0.5, "hull"), (h - 6, w * 0.5, "hull"), (h - 3, w * 0.5, "trim"), (h, w * 0.46, "hull_dark"), (h, w * 0.34, "hull_dark")], "hull", 24)
        for k in range(6):
            a = k * math.pi / 3
            c, s = math.cos(a) * w * 0.5, math.sin(a) * w * 0.5
            with p.at((c, s, (low + high) / 2), rot=(0, 0, math.degrees(a) - 90)):
                block_box(p, -4, 4, -1, 1.2, -6, 6, "hull_dark", 0.4)
                block_box(p, -2.6, 2.6, 0.6, 1.5, -4.4, 4.4, "recess", 0.1)
                block_box(p, -0.8, 0.8, 0.6, 1.7, 7, 8, "lamp", 0.1)
    x, y, w, d, low, high = head
    with p.at((x, y, low)):
        arena.building(p, w, d, high - low, "lit")
        arena.roof(p, w, d, high - low)
    x, y, w, d, low, high = shaft
    with p.at((0, 0, low), rot=(0, 90, 0)):
        splinters(p, 0, -r + 2, r - 2, -r + 2, r - 2, 1, 26, 12)


# Far off, and small ------------------------------------------------------------------------------
def buoy():
    """Marks the edge of the field. Its lamps can be seen from the other side."""
    p = Part("buoy", (0, 0, 0), None, 5)
    p.uv_size = 16.0
    p.lathe((0, 0, -9), (0, 0, 9), [(0, 0.6, "steel"), (1, 2.0, "trim"), (4, 2.6, "hull_dark"), (5, 3.4, "trim"), (7.5, 3.4, "hull"), (10.5, 3.4, "hull"), (13, 3.4, "trim"), (14, 2.6, "hull_dark"), (17, 2.0, "trim"), (18, 0.6, "steel")], "hull", 12)
    for turn in range(3):
        with p.at(rot=(0, 0, turn * 120)):
            block_box(p, -0.7, 0.7, 3, 11, -0.4, 0.4, "steel", 0.1)
            block_box(p, -3.4, 3.4, 9, 10, -4.6, 4.6, "hull_dark", 0.2)
            block_box(p, -1.6, 1.6, 3.2, 3.8, -1.6, 1.6, "heat", 0.2)
    for s in (1, -1):
        p.box((0, 0, s * 9.8), (1.8, 1.8, 1.8), "heat", 0.3)
    return p


def scrap(p, at, size, paint):
    """A torn piece of plate, bent once."""
    rng = p.rng
    with p.at(at, rot=[rng.uniform(0, 360) for _ in range(3)]):
        w, l, t = size * rng.uniform(0.6, 1.0), size * rng.uniform(0.4, 0.9), size * 0.05
        bend = size * rng.uniform(-0.25, 0.25)
        top = [V(-w / 2, -l / 2 * rng.uniform(0.5, 1), bend), V(0, -l / 2, 0), V(w / 2 * rng.uniform(0.6, 1), -l * 0.3, bend), V(w / 2, l / 2 * rng.uniform(0.4, 1), bend), V(0, l / 2, 0), V(-w / 2, l * 0.4 * rng.uniform(0.3, 1), bend)]
        low = [q - V(0, 0, t) for q in top]
        k = len(top)
        faces = [(0, 1, 4, 5), (1, 2, 3, 4), (k + 5, k + 4, k + 1, k), (k + 4, k + 3, k + 2, k + 1)]
        faces += [(k + i, k + (i + 1) % k, (i + 1) % k, i) for i in range(k)]
        p.add(top + low, faces, paint)


def cloud(name, seed, count, box, sizes, lumps=0.25):
    """Scraps strewn through a box, thicker in its middle."""
    p = Part(name, (0, 0, 0), None, seed)
    p.uv_size = 32.0
    rng = p.rng
    for _ in range(count):
        at = V(*(b * max(-1.0, min(1.0, rng.gauss(0, 0.42))) for b in box))
        size = sizes[0] * (sizes[1] / sizes[0]) ** (rng.random() ** 2.2)
        paint = rng.choice(["fleet", "fleet", "fleet_dark", "fleet_dark", "husk", "steel"])
        if rng.random() < lumps:
            with p.at(at, rot=[rng.uniform(0, 360) for _ in range(3)]):
                p.box((0, 0, 0), (size * rng.uniform(0.3, 0.9), size * rng.uniform(0.2, 0.5), size * rng.uniform(0.15, 0.4)), paint, size * 0.04)
        elif rng.random() < 0.3:
            with p.at(at, rot=[rng.uniform(0, 360) for _ in range(3)]):
                p.beam((-size * 0.6, 0, 0), (size * 0.6, 0, 0), size * 0.07, size * 0.05, "steel", size * 0.005)
        else:
            scrap(p, at, size, paint)
    return p


def hull_ring(w, top, low, z, x=0.0):
    """A slice through a great ship: a flat back, a keel, and shoulders that lean out."""
    h = top - low
    return [V(x + w * 0.34, top, z), V(x - w * 0.34, top, z), V(x - w * 0.5, top - h * 0.3, z), V(x - w * 0.42, low + h * 0.3, z),
            V(x - w * 0.12, low, z), V(x + w * 0.12, low, z), V(x + w * 0.42, low + h * 0.3, z), V(x + w * 0.5, top - h * 0.3, z)]


def titan(front):
    """Half of the flagship. It is 3 km from end to end, and it broke in the middle. z runs to its bow."""
    p = Part("titan_bow" if front else "titan_stern", (0, 0, 0), None, 11 + front)
    p.uv_size = 64.0
    rng = p.rng
    if front:
        shape = [(0, 300, 130, -190), (160, 320, 140, -200), (420, 330, 140, -190), (700, 300, 130, -170), (980, 240, 112, -130), (1220, 160, 92, -70), (1400, 84, 70, -10), (1480, 34, 58, 24)]
    else:
        shape = [(0, 300, 130, -190), (-150, 320, 140, -205), (-430, 350, 150, -215), (-700, 380, 160, -210), (-900, 400, 160, -200), (-980, 360, 140, -180)]
    p.armor([hull_ring(w, top, low, z) for z, w, top, low in shape], "fleet", 70, 3.0, 2.2, calm=0.5, extra=0.12, caps=(None, "fleet_dark"),
            mats={2: "fleet_trim", 6: "fleet_trim", 4: "fleet_dark", (2, 0): "fleet_dark"})
    way = 1 if front else -1
    # Its broken end: decks, frames, and fires that have not gone out.
    for y in range(-170, 125, 17):
        wide = 250 - max(0, -y - 90) * 1.7
        deep = rng.uniform(8, 60)
        p.box((0, y, -way * deep / 2), (wide, 3, deep), "fleet_dark", 0.6)
        if rng.random() < 0.7:
            x = rng.uniform(-wide * 0.4, wide * 0.4)
            p.box((x, y + 7, -way * 3), (rng.uniform(8, 34), 5, 5), "heat", 0.4)
    for i in range(34):
        t = 2 * math.pi * i / 34
        x, y = 148 * math.cos(t), -30 + 150 * math.sin(t)
        p.beam((x, y, way * 10), (x * rng.uniform(0.8, 1.08), y * rng.uniform(0.8, 1.08), -way * rng.uniform(20, 110)), 8, 5, "fleet_dark", 0.8)
    # Batteries and towers down its back.
    spots = [(200, 0.9), (430, 0.9), (660, 0.8), (880, 0.62)] if front else [(-130, 0.9), (-760, 0.9)]
    for z, size in spots:
        with p.at((0, 136, z), rot=(-90, 0, 0)), p.at(scale=(size, size, size)):
            p.armor([rect_ring(110, 110, 62, -62, 20, 0), rect_ring(120, 120, 66, -66, 24, 14), rect_ring(96, 96, 54, -54, 20, 36)], "fleet_dark", 34, 2, 1.2, calm=0.5, extra=0.3)
            for x in (-30, 0, 30):
                p.cyl((x, 50 * way, 20), (x, 190 * way, 26 + rng.uniform(-6, 18)), 7, "fleet", 14)
    if not front:
        for w, d, z, y, tall in ((190, 330, -430, 140, 60), (130, 220, -450, 196, 70), (70, 110, -410, 262, 110), (110, 60, -400, 366, 26)):
            with p.at((0, y, z), rot=(-90, 0, 0)):
                ring = lambda less, at: rect_ring(w - less, w - less, (d - less) / 2, (less - d) / 2, min(w, d) * 0.12, at)
                p.armor([ring(0, 0), ring(0, tall * 0.5), ring(6, tall * 0.55), ring(6, tall * 0.75), ring(0, tall * 0.8), ring(16, tall)], "fleet", 30, 2.0, 1.2, calm=0.5, extra=0.3, caps=(None, "fleet_dark"), mats={2: "lit", 4: "fleet_trim"})
        for x, y, r in ((-104, -40, 86), (104, -40, 86), (0, 84, 58)):
            p.nozzle((x, y, -976), (0, 0, -1), r, r * 1.5, petals=22, glow=False)
    for _ in range(170):
        z = rng.uniform(0.04, 0.72) * (1400 if front else -960)
        x, s = rng.uniform(-90, 90), rng.uniform(6, 22)
        p.box((x, 134 + rng.uniform(0, 8), z), (s, rng.uniform(5, 16), s * rng.uniform(0.6, 2.4)), rng.choice(["fleet_dark", "fleet", "steel"]), 0.8)
    return p


def wheel():
    """The harbour's outer ring, 1 km across in the model, with a third of it gone. Its hub is where the fight is not."""
    p = Part("wheel", (0, 0, 0), None, 21)
    p.uv_size = 64.0
    rng = p.rng
    radius, count = 500.0, 54
    for i in range(count):
        if 36 < i < 50 or i == 20:
            continue
        a = 2 * math.pi * i / count
        long = 2 * math.pi * radius / count - (1.2 if rng.random() < 0.8 else 9)
        with p.at((radius * math.cos(a), radius * math.sin(a), 0), rot=(0, 0, math.degrees(a) - 90)):
            slip = rng.uniform(0, 5) if i in (35, 36, 50, 51, 19, 21) else 0.0
            with p.at((0, slip * 2, slip), rot=(slip * 2, slip, slip * 1.5)):
                ring = lambda x: [V(x, y, z) for y, z in ((22, 26), (22, -26), (12, -38), (-14, -38), (-22, -28), (-22, 28), (-14, 38), (12, 38))]
                p.armor([ring(-long / 2), ring(long / 2)], "hull", 33, 1.1, 0.8, calm=0.6, extra=0.12, caps=("hull_dark", "hull_dark"), mats={4: "lit", 2: "hull_dark", 6: "hull_dark", 0: "trim" if i % 6 == 0 else "hull"})
                for _ in range(2):
                    s = rng.uniform(4, 11)
                    p.box((rng.uniform(-20, 20), 23, rng.uniform(-18, 18)), (s, 7, s * 1.4), rng.choice(["hull_dark", "steel"]), 0.6)
                if i % 3 == 0:
                    block_box(p, -1.6, 1.6, 22, 34, -1.6, 1.6, "steel", 0.2)
                    block_box(p, -1.6, 1.6, 34, 37, -1.6, 1.6, "heat", 0.2)
    for i, reach in ((4, 1.0), (13, 1.0), (22, 0.62), (31, 1.0), (43, 0.55)):
        a = 2 * math.pi * i / count
        with p.at(rot=(0, 0, math.degrees(a) - 90)):
            p.armor([[V(x, 60, z) for x, z in ((9, 15), (-9, 15), (-15, 9), (-15, -9), (-9, -15), (9, -15), (15, -9), (15, 9))],
                     [V(x, 60 + (radius - 82) * reach, z) for x, z in ((9, 15), (-9, 15), (-15, 9), (-15, -9), (-9, -15), (9, -15), (15, -9), (15, 9))]],
                    "hull", 40, 1.2, 0.9, calm=0.6, extra=0.12, caps=(None, "hull_dark"), mats={1: "lit", 5: "lit"})
    p.lathe((0, 0, -90), (0, 0, 90), [(0, 24, "hull_dark"), (12, 44, "hull"), (40, 52, "hull"), (42, 60, "trim"), (60, 72, "hull"), (120, 72, "hull"), (138, 60, "trim"), (140, 52, "hull"), (168, 44, "hull"), (180, 24, "hull_dark")], "hull", 32)
    for t in range(16):
        a = 2 * math.pi * t / 16
        with p.at((72 * math.cos(a), 72 * math.sin(a), 0), rot=(0, 0, math.degrees(a) - 90)):
            p.plate(out(-9, 9, -20, 20, 0.2), "lit" if t % 3 else "recess", 0.8, 0.2, 0.2)
    return p


def build_parts():
    kinds = {"hub": hub, "carrier": carrier, "bow": bow, "ribs": ribs, "drive": drive, "turret": turret, "slab": slab, "spoke": spoke}
    parts = []
    for name, blocks in wrecks().items():
        p = Part(name, (0, 0, 0), None, 0)
        kinds[name](p, blocks)
        p.finish()
        parts.append(p)
    parts += [buoy(), titan(True), titan(False), wheel()]
    # Close by, small enough to fly through. Further off, whole belts.
    parts += [cloud("litter_a", 31, 70, (80, 80, 80), (0.5, 3.4)), cloud("litter_b", 32, 70, (80, 80, 80), (0.5, 3.4))]
    parts += [cloud("belt_a", 41, 420, (900, 260, 90), (5, 80)), cloud("belt_b", 42, 420, (900, 260, 90), (5, 60))]
    return parts


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        total += part.tris()
        low = [min(v[k] for v in part.v) for k in range(3)]
        high = [max(v[k] for v in part.v) for k in range(3)]
        print(f"{part.name:12} {part.tris():7}", *(f"{a:.0f}..{b:.0f}" for a, b in zip(low, high)))
    print("total", total)
