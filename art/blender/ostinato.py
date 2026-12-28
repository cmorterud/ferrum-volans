"""The Ostinato: a fortress four hundred and sixty metres long that walks on a city. It hangs between six
spars that go right through it, and goes along on them like a boat that is poled.

The simulation collides with blocks, which are read from its source. The hull is one model that fills its blocks,
with the middle of its main deck at the origin. A spar has its foot at the origin. The bow is toward -y here, which
is +z in the game.

It is made to look heavy and old: red lead over iron, a pale keep in steps, black spars with teeth that rollers
bite in, and a furnace that shows through every gap. Its windows are small, and tell how large the rest is.
"""

import math
import re
from pathlib import Path

import cape
import gravamen
from arena import block_box, face_out, out
from gravamen import bay, dark, ends, pale, plates, slabby, slabs, strakes, trim, windows, works
from kit import SLOT, Part, V, normal_of, rect_ring

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/outskirts.rs"
CALM = {"calm": 0.7, "extra": 0.1}
# What the pieces that come from other places are painted with here.
PAINTS = {"grave": "tread", "grave_dark": "tread_dark", "grave_pale": "tread_pale", "grave_trim": "tread_trim", "grave_lit": "tread_lit", "grave_hot": "tread_hot",
          "hull": "tread", "bone": "tread_pale", "hull_dark": "tread_dark", "trim": "tread_trim", "beacon_hot": "tread_hot", "heat": "tread_hot",
          "frame": "tread_dark", "dark": "tread_dark"}
NAMES = {index: name for name, index in SLOT.items()}


def finish(p):
    p.m = [SLOT[PAINTS.get(NAMES[m], NAMES[m])] for m in p.m]
    p.finish()
    return p


def blocks(name):
    """The blocks of one constant: middle x and y, wide, deep, bottom and top."""
    body = re.search(rf"const {name}: [^=]*=([^;]*);", SOURCE.read_text()).group(1)
    return [(x, -z, w, d, low, high) for x, z, w, d, low, high in (map(int, n.split(",")) for n in re.findall(r"block\(([^)]*)\)", body))]


# Faces -----------------------------------------------------------------------------------------
# A wall is dressed at half size, with the surfaces that were made for a ship twenty times as long.

def wall(p, side, far, a0, a1, z0, z1, levels, scale=0.5):
    """What covers a face of the fortress. `far` is how far out it is, `a0` and `a1` where it begins and ends
    along x or y. For "down" and "up", z0 and z1 are along y."""
    turn, flip = {"aft": (0, 1), "fore": (180, -1), "right": (-90, -1), "left": (90, 1), "down": (0, 1), "up": (0, 1)}[side]
    a, b = (a0, a1) if flip == 1 else (-a1, -a0)
    if side == "up":
        z0, z1 = -z1, -z0
    k = 1 / scale
    with p.at(rot=({"down": -90, "up": 90}.get(side, 0), 0, turn)), p.at((0, far - 0.1, 0), scale=(scale,) * 3):
        total = sum(share for share, _ in levels)
        z = z0 * k
        for share, kind in levels:
            top = z + (z1 - z0) * k * share / total
            kind(p, a * k, b * k, z, top)
            z = top


def big(paint="grave", other="grave_pale", hot=0.16, wide=120, odds=0.16):
    return lambda p, x0, x1, z0, z1: slabs(p, x0, x1, z0, z1, wide, paint, other, hot, 9.0, 7.0, odds)


def grate(count, wide):
    """Upright slots with the furnace behind them."""
    def make(p, x0, x1, z0, z1):
        p.add(out(x0, x1, z0, z1, -9), [(0, 1, 2, 3)], "grave_hot", solid=False)
        face_out(p)
        step = (x1 - x0) / count
        for i in range(count + 1):
            x = x0 + step * i
            w = (step - wide) / 2
            a, b = max(x0, x - w), min(x1, x + w)
            ring = lambda z, y: [V(b, -10, z), V(a, -10, z), V(a + (b - a) * 0.2, y, z), V(b - (b - a) * 0.2, y, z)]
            p.loft([ring(z0, 0.5), ring(z0 + 10, 3), ring(z1 - 10, 3), ring(z1, 0.5)], "grave_dark")
        for z in (z0 + (z1 - z0) * 0.33, z0 + (z1 - z0) * 0.67):
            slabby(p, x0, x1, -9, -1, z - 1.6, z + 1.6, "grave_dark")
    return make


def flat(p, x0, x1, y0, y1, z, paint="grave", other="grave_dark", tall=9.0, long=24.0):
    """A deck to walk on."""
    strakes(p, [V(x1, y0, z - 0.3), V(x1, y1, z - 0.3), V(x0, y1, z - 0.3), V(x0, y0, z - 0.3)], tall, long, paint, 0.3, 0.2, other, 0.16)


def edge(p, x0, x1, y0, y1, z, lamps=True):
    """A rail round a deck, with lamps in it."""
    for a, b, c, d in ((x0, x1, y0, y0 + 1.6), (x0, x1, y1 - 1.6, y1), (x0, x0 + 1.6, y0, y1), (x1 - 1.6, x1, y0, y1)):
        block_box(p, a, b, c, d, z - 1.4, z + 1.0, "grave_trim", 0.2)
        if lamps:
            n = max(1, round(max(b - a, d - c) / 24))
            for i in range(n):
                t = (i + 0.5) / n
                x, y = ((a + (b - a) * t, (c + d) / 2) if b - a > d - c else ((a + b) / 2, c + (d - c) * t))
                block_box(p, x - 0.9, x + 0.9, y - 0.9, y + 0.9, z + 0.9, z + 1.7, "lamp", 0.05)


# The hull --------------------------------------------------------------------------------------
FLANK = [(16, dark), (74, big()), (10, trim), (22, works), (13, windows), (62, big(odds=0.05)), (13, windows), (20, plates)]
STEP = [(6, dark), (16, windows), (30, pale), (12, windows), (16, pale), (6, trim)]


def core(p):
    """What is behind all the plates."""
    for x, y, w, d, low, high in blocks("HULL"):
        if low < 0 and w > 60:
            block_box(p, x - w / 2 + 5, x + w / 2 - 5, y - d / 2 + 5, y + d / 2 - 5, low + 5, high - 1, "recess", 0.1)


def sides_of_hull(p):
    for side in ("right", "left"):
        wall(p, side, 115, -250, 250, -130, -15, FLANK)
        # The edge of the main deck, over the collars.
        wall(p, side, 115, -250, 250, -15, 0, [(1, trim)])
    wall(p, "aft", 250, -115, 115, -130, -15, [(16, dark), (60, big()), (13, windows), (84, big()), (13, windows), (20, works), (24, plates)])
    wall(p, "aft", 250, -115, 115, -15, 0, [(1, trim)])
    # The bow: slots with fire behind them to both sides of the gate.
    for s in (1, -1):
        a, b = sorted((s * 39, s * 113))
        wall(p, "fore", 250, a, b, -130, -15, [(30, dark), (84, grate(4, 9)), (12, trim), (30, plates), (13, windows), (61, big(odds=0))])
        a, b = sorted((s * 70, s * 115))
        wall(p, "fore", 250, a, b, -15, 0, [(1, trim)])
    wall(p, "fore", 250, -35, 35, -130, -115, [(1, dark)])
    # The frame of the gate.
    for x0, x1, z0, z1 in ((-41, -35, -118, -52), (35, 41, -118, -52), (-41, 41, -55, -50), (-41, 41, -120, -115)):
        block_box(p, x0, x1, -254, -246, z0, z1, "grave_trim", 0.8)


def belly(p):
    """What is over the head of whoever fights its legs."""
    for s in (1, -1):
        a, b = sorted((s * 32, s * 114))
        for y0, y1 in ((-248, -132), (-128, -46), (-42, 42), (46, 128), (132, 248)):
            wall(p, "down", 130, a, b, y0, y1, [(1, big(hot=0.55, wide=80, odds=0.1))])
        # Frames across it.
        for y in (-130, -44, 44, 130):
            p.beam((s * 28, y, -131), (s * 114, y, -131), 5, 9, "grave_dark", 1.0)
        # A line of fire down each side of the keel.
        for i in range(12):
            y = -200 + i * 36
            block_box(p, s * 33 - 1.4, s * 33 + 1.4, y - 12, y + 12, -131.4, -129, "grave_hot", 0.05)
    for side in ("right", "left"):
        wall(p, side, 30, -210, 210, -158, -130, [(12, dark), (26, works), (8, trim), (10, dark)])
    wall(p, "aft", 210, -30, 30, -158, -130, [(12, dark), (26, works), (18, trim)])
    wall(p, "fore", 210, -30, 30, -158, -130, [(12, dark), (26, works), (18, trim)])
    wall(p, "down", 158, -30, 30, -210, 210, [(1, dark)])
    # Shoes under the keel, that it drags itself along on.
    for s in (1, -1):
        p.armor([[V(s * 27 + a, y, z) for a, z in ((5, -160), (5, -146), (-5, -146), (-5, -160))] for y in (-206, 206)], "grave_dark", 30, 0.4, 0.3, **CALM)


def beak(p):
    """The bow reaches out over the gate: a ram that gets narrow."""
    rings = [[V(a, y, z) for a, z in ((w / 2, low + 6), (w / 2, high - 6), (w / 2 - 6, high), (6 - w / 2, high), (-w / 2, high - 6), (-w / 2, low + 6), (12 - w / 2, low), (w / 2 - 12, low))]
             for y, w, low, high in ((-249, 144, -57, -8), (-300, 140, -55, -8), (-336, 104, -52, -10), (-380, 62, -44, -15))]
    p.armor(rings, "grave", 15, 0.5, 0.3, **CALM, caps=(None, "grave_dark"), mats={1: "grave_pale", 3: "grave_pale", 6: "grave_dark"})
    # Its edge is iron, with teeth to break walls with.
    p.beam((-33, -381, -29), (33, -381, -29), 10, 26, "grave_dark", 2.5, up=(0, 0, 1))
    for i in range(5):
        x = -26 + 13 * i
        p.beam((x, -382, -29), (x, -394, -29), 7, 18, "grave_trim", 1.0, up=(0, 0, 1), taper=(0.4, 0.45))
    for s in (1, -1):
        for y in (-262, -276, -290):
            block_box(p, s * 71 - 1, s * 71 + 1, y - 4, y + 4, -40, -20, "grave_hot", 0.05)
        p.beam((s * 34, -372, -14), (s * 66, -262, -7), 4, 4, "grave_trim", 0.6)
        # Struts that hold it up from the bow.
        p.beam((s * 58, -250, -96), (s * 46, -322, -50), 9, 9, "grave_dark", 1.4)


def collar(p, x, y):
    """One of what holds the spars: two thick rims with rollers between them that bite in the teeth."""
    s = 1 if x > 0 else -1
    with p.at((x, y, 0)):
        for low, high in ((-78, -62), (-21, -5)):
            for a, b, c, d in ((-25, -17.8, -32, 32), (17.8, 25, -32, 32), (-18, 18, -32, -17.8), (-18, 18, 17.8, 32)):
                block_box(p, a, b, c, d, low, high, "grave", 1.2)
            for a, b, c, d in ((-26, 26, -33.2, -31), (-26, 26, 31, 33.2), (s * 25.2 - 1, s * 25.2 + 1, -33, 33)):
                block_box(p, a, b, c, d, (low + high) / 2 - 2.6, (low + high) / 2 + 2.6, "grave_trim", 0.2)
        for a in (-21, 21):
            for b in (-26, 26):
                block_box(p, a - 4, a + 4, b - 5.5, b + 5.5, -63, -20, "grave_dark", 0.8)
                block_box(p, a - 1, a + 1, b * 1.23 - 0.6, b * 1.23 + 0.6, -58, -25, "grave_hot", 0.05)
        # Rollers fore and aft of the spar, and the drums that drive them.
        for b in (-24.5, 24.5):
            for z in (-52, -31):
                p.lathe((-17, b, z), (17, b, z), [(0, 5, "steel"), (2, 7.4, "grave_dark"), (4, 6.2, "steel"), (30, 6.2, "steel"), (32, 7.4, "grave_dark"), (34, 5, "steel")], "steel", 18)
        p.lathe((s * 24, 0, -41.5), (s * 33, 0, -41.5), [(0, 15, "grave_dark"), (3, 16, "grave"), (6, 14, "grave_trim"), (7.5, 8, "grave_dark"), (7.5, 6, "grave_hot"), (8.4, 0.1, "grave_hot")], "grave", 28)
        # Knees that take the weight to the hull.
        for b in (-30, 30):
            p.beam((-s * 8, b, -72), (-s * 26, b * 1.5, -126), 9, 8, "grave_dark", 1.2)
            p.beam((s * 14, b, -8), (-s * 26, b * 1.6, 1), 7, 6, "grave", 1.0)


def shaft(p):
    """The way in: walls of machinery with fire far down in them."""
    for side, far, a0, a1 in (("right", -25, -24, 24), ("left", -25, -24, 24), ("fore", -24, -25, 25), ("aft", -24, -25, 25)):
        shift = (0, 90, 0)
        with p.at(shift):
            wall(p, side, far, a0, a1, -15, 118, [(1, works)] * 7)


def keep(p):
    """Three steps round the shaft."""
    for (wide, y0, y1), low, high, levels in (((190, -10, 190), 0, 45, STEP), ((146, 14, 166), 45, 90, STEP), ((102, 38, 142), 90, 135, [(8, dark), (12, windows), (26, big("grave_pale", "grave", 0.2, 70)), (12, windows), (20, pale), (12, trim)])):
        w = wide / 2
        for side in ("right", "left"):
            wall(p, side, w, y0, y1, low, high, levels)
        wall(p, "aft", y1, -w, w, low, high, levels)
        wall(p, "fore", -y0, -w, w, low, high, levels)
        for x0, x1, a, b in ((-w, w, y0, 66), (-w, w, 114, y1), (-w, -25, 66, 114), (25, w, 66, 114)):
            block_box(p, x0 + 4, x1 - 4 if x1 > 0 else x1, a + 4, b - 4, low, high - 0.5, "recess", 0.1)
            flat(p, x0, x1, a, b, high, "grave_pale", "grave")
        edge(p, -w, w, y0, y1, high)
        # Buttresses at its corners.
        for s in (1, -1):
            for y in (y0 + 9, y1 - 9):
                p.beam((s * (w + 1), y, low), (s * (w - 3), y, high - 3), 13, 10, "grave", 1.6, up=(0, 1, 0), taper=(0.7, 0.7))
    # The mouth of the shaft.
    for a, b, c, d in ((-31, 31, 60, 66), (-31, 31, 114, 120), (-31, -25, 66, 114), (25, 31, 66, 114)):
        block_box(p, a, b, c, d, 134, 136.4, "grave_trim", 0.5)
    for x in (-28, 28):
        for y in (63, 117):
            block_box(p, x - 1.6, x + 1.6, y - 1.6, y + 1.6, 136, 141, "warning", 0.2)
    # Masts.
    for x, y, tall in ((-40, 50, 84), (40, 50, 58), (-44, 130, 46), (42, 132, 70)):
        p.cyl((x, y, 134), (x, y, 135 + tall), 1.5, "steel", 8, r2=0.5)
        for k in (0.45, 0.7, 0.9):
            p.beam((x - 9 * (1.2 - k), y, 135 + tall * k), (x + 9 * (1.2 - k), y, 135 + tall * k), 0.6, 0.6, "steel", 0.05)
        block_box(p, x - 1, x + 1, y - 1, y + 1, 135 + tall, 137 + tall, "warning", 0.1)


def decks(p):
    for x0, x1, y0, y1 in ((-115, 115, -250, -10), (-115, -95, -10, 190), (95, 115, -10, 190), (-115, 115, 190, 250)):
        flat(p, x0, x1, y0, y1, 0, "grave", "grave_dark", 10, 30)
    edge(p, -115, 115, -250, 250, 0)
    # The roofs of the collars.
    for s in (1, -1):
        for y in (-170, 0, 170):
            for a, b in ((-32, -17.8), (17.8, 32)):
                flat(p, *sorted((s * 116, s * 165)), y + a, y + b, -4.7, "grave_dark", "grave")
    # The barbette, and the walls to hide behind.
    x, y, w, d, low, high = next(b for b in blocks("HULL") if b[2] == 70 and b[3] == 70)
    p.lathe((x, y, 0), (x, y, 20), [(0, 35, "grave_dark"), (3, 35, "grave"), (12, 34, "grave_pale"), (15, 34, "grave_trim"), (18, 35, "grave"), (20, 34, "grave_dark"), (20, 0.1, "grave_dark")], "grave", 24)
    for bx, by, bw, bd, blow, bhigh in blocks("HULL"):
        if (blow, bhigh) == (0, 16):
            ring = lambda z, i: [V(bx + q.x, by + q.y, z) for q in rect_ring(bw - 2 * i, bw - 2 * i, bd / 2 - i, i - bd / 2, 1.5, 0)]
            p.armor([ring(0, 0), ring(11, 0), ring(16, 1.5)], "grave_pale", 9, 0.3, 0.2, **CALM, caps=(None, "grave_trim"))
    rng = p.rng
    for _ in range(26):
        x, y = rng.choice([1, -1]) * rng.uniform(40, 106), rng.uniform(-240, -20)
        a, b, tall = rng.uniform(3, 9), rng.uniform(4, 12), rng.uniform(0.8, 2.2)
        block_box(p, x - a / 2, x + a / 2, y - b / 2, y + b / 2, -0.2, tall, rng.choice(["grave_dark", "grave", "steel"]), 0.3)


def funnels(p):
    for x, y, w, d, low, high in blocks("HULL"):
        if w == 24 and d == 24:
            r = 13.4
            p.lathe((x, y, 0), (x, y, high + 3), [(0, r + 3, "grave_dark"), (6, r + 3, "grave_dark"), (9, r, "grave"), (high * 0.62, r, "grave"), (high * 0.62, r + 1, "grave_trim"), (high * 0.72, r + 1, "grave_trim"),
                                                  (high * 0.72, r, "grave_dark"), (high - 3, r - 0.6, "grave_dark"), (high, r + 1, "steel"), (high + 3, r + 0.6, "steel"), (high + 3, r - 2, "burnt"), (high - 8, r - 3, "tread_hot"), (high - 8, 0.1, "tread_hot")], "grave", 24)
            for k in range(6):
                with p.at((x, y, 0), rot=(0, 0, k * 60 + 30)):
                    p.beam((0, r + 0.6, 8), (0, r - 0.2, high - 4), 1.6, 1.4, "steel", 0.2)
    p.beam((-38, 226, 60), (38, 226, 60), 5, 8, "grave_dark", 0.8)


def stern(p):
    """The seats of the two great wheels at its back."""
    for s in (1, -1):
        p.lathe((s * 56, 249, -72), (s * 56, 254, -72), [(0, 53, "grave_dark"), (2, 53, "grave_trim"), (4.4, 50, "grave_dark"), (4.4, 47, "recess"), (2, 46, "grave_hot"), (2, 0.1, "grave_hot")], "grave_dark", 48)


def hull():
    p = Part("hull", (0, 0, 0), None, 1)
    p.uv_size = 32.0
    core(p)
    sides_of_hull(p)
    belly(p)
    beak(p)
    for x in (-140, 140):
        for y in (-170, 0, 170):
            collar(p, x, y)
    decks(p)
    keep(p)
    shaft(p)
    funnels(p)
    stern(p)
    hall(p)
    return finish(p)


def hall(p):
    """The room inside, seen from the inside: x from -85 to 85, y from -130 to 140, z from -115 to -15."""
    side = [(20, dark), (14, windows), (50, big("grave_dark", "grave", 0.4, 90)), (12, trim), (40, works), (30, dark), (34, works)]
    for name in ("right", "left"):
        wall(p, name, -85, -130, 140, -115, -15, side)
    wall(p, "fore", -140, -85, 85, -115, -15, side)
    for s in (1, -1):
        a, b = sorted((s * 35, s * 85))
        wall(p, "aft", -130, a, b, -115, -15, side)
    wall(p, "aft", -130, -35, 35, -55, -15, [(1, works), (1, dark)])
    flat(p, -85, 85, -130, 140, -115, "grave_dark", "grave", 9, 26)
    # The way out.
    for s in ("right", "left"):
        wall(p, s, -35, -250, -130, -115, -55, [(20, dark), (13, windows), (40, works), (30, dark)])
    flat(p, -35, 35, -250, -130, -115, "grave_dark", "grave", 9, 26)
    wall(p, "down", 55, -35, 35, -250, -130, [(1, works)] * 3)
    # The roof, with ribs, round the shaft.
    for x0, x1, y0, y1 in ((-85, 85, -130, 66), (-85, 85, 114, 140), (-85, -25, 66, 114), (25, 85, 66, 114)):
        wall(p, "down", 15, x0, x1, y0, y1, [(1, dark)])
    for y in (-105, -70, -30, 10, 50, 128):
        for s in (1, -1):
            p.beam((s * 85, y, -50), (s * 56, y, -17), 7, 7, "grave", 1.0)
        p.beam((-85, y, -18), (85, y, -18), 6, 6, "grave", 0.8)
        for x in (-40, 40):
            block_box(p, x - 5, x + 5, y - 1, y + 1, -22, -21, "lamp", 0.05)


def wheel():
    """One of the two that turn at its back, as long as it goes on. Its axis is y, and its middle at the origin."""
    p = Part("wheel", (0, 0, 0), None, 3)
    p.uv_size = 24.0
    p.lathe((0, -1, 0), (0, 7, 0), [(0, 36, "steel"), (0, 46, "grave_dark"), (2, 47, "grave"), (6, 47, "grave"), (8, 45, "grave_trim"), (8, 37, "grave_trim"), (7, 36, "steel")], "grave", 56, closed=True)
    p.lathe((0, -1, 0), (0, 12, 0), [(0, 11, "steel"), (3, 13, "grave_dark"), (8, 12, "grave"), (11, 8, "grave_trim"), (13, 4, "steel"), (13, 0.1, "steel")], "grave", 28)
    for i in range(6):
        with p.at(rot=(0, i * 60, 0)):
            p.beam((0, 3, 8), (0, 3, 38), 9, 5, "grave_dark", 0.8, up=(0, 1, 0), taper=(0.65, 0.8))
            p.beam((0, 5.4, 10), (0, 5.4, 36), 3, 1.6, "grave_trim", 0.2, up=(0, 1, 0))
    for i in range(24):
        with p.at(rot=(0, i * 15, 0)):
            block_box(p, -2, 2, 1, 7.4, 46, 49, "steel", 0.3)
    return finish(p)


# The spars -------------------------------------------------------------------------------------

def shoe():
    """What one stands on, up to its joint: thick iron, with claws all round it."""
    p = Part("shoe", (0, 0, 0), None, 2)
    p.uv_size = 24.0
    ring = lambda z, i, c=14: rect_ring(66 - 2 * i, 66 - 2 * i, 33 - i, i - 33, c, z)
    p.armor([ring(0, 3), ring(3, 0), ring(8, 0.5), ring(12, 9)], "grave_dark", 16, 0.4, 0.3, **CALM, caps=("grave_dark", "grave"))
    for i in range(4):
        with p.at(rot=(0, 0, i * 90)):
            for x in (-16, 0, 16):
                p.beam((x, 26, 8), (x, 37, 2.6), 8, 6, "grave_trim", 1.0, taper=(0.6, 0.6))
            p.piston((13, 27, 10), (9, 17, 30), 2.4)
            p.piston((-13, 27, 10), (-9, 17, 30), 2.4)
    p.armor([rect_ring(34, 34, 17, -17, 5, 11), rect_ring(32, 32, 16, -16, 5, 22), rect_ring(26, 26, 13, -13, 4, 30)], "grave", 9, 0.4, 0.25, **CALM, caps=(None, "grave_dark"))
    return finish(p)


def spar():
    """All of one over its joint, seen from its foot. Teeth fore and aft, rails at the sides."""
    p = Part("spar", (0, 0, 0), None, 2)
    p.uv_size = 24.0
    _, _, long, head = blocks("SPAR")
    low, high = long[4], long[5]
    p.armor([rect_ring(24, 24, 12, -12, 4, low), rect_ring(33, 33, 16.5, -16.5, 4, low + 12), rect_ring(33, 33, 16.5, -16.5, 4, low + 34)], "grave", 10, 0.4, 0.25, **CALM, caps=("grave_dark", "grave_dark"), mats={0: "grave_pale", 4: "grave_pale"})
    low += 34
    block_box(p, -14.6, 14.6, -14.2, 14.2, low, high, "recess", 0.1)
    for x in (-14, 14):
        for y in (-14, 14):
            p.beam((x, y, low), (x, y, high), 6, 6, "grave_dark", 1.0, up=(0, 1, 0))
    n = round((high - low) / 9)
    for i in range(n):
        z = low + (high - low) * (i + 0.5) / n
        for s in (1, -1):
            p.beam((-11, s * 15.4, z), (11, s * 15.4, z), 4.6, 4.2, "steel", 0.8, up=(0, 0, 1))
    # Frames and panels at its sides, a painted band at every fifth, and a run of small windows.
    m = round((high - low) / 27)
    for i in range(m):
        z0, z1 = low + (high - low) * i / m, low + (high - low) * (i + 1) / m
        for s in (1, -1):
            block_box(p, s * 16 - 1, s * 16 + 1, -11, 11, z0, z0 + 3, "grave_dark", 0.3)
            wall(p, "right" if s > 0 else "left", 15.6, -11, 11, z0 + 3, z1, [(1, pale if i % 5 == 2 else dark)])
            if i % 5 == 2:
                for x in (-14, 14):
                    block_box(p, x - 3.3, x + 3.3, s * 14 - 3.3, s * 14 + 3.3, z0 + 6, z1 - 6, "grave_trim", 0.6)
            p.beam((s * 16.2, -10, z0 + 3), (s * 16.2, 10, z1), 1.6, 1.2, "steel", 0.2, up=(1, 0, 0))
            block_box(p, s * 17 - 0.5, s * 17 + 0.5, -1.4, 1.4, z0 + 1, z0 + 2.6, "warning" if i % 5 == 2 else "lamp", 0.05)
    # The weight at its top.
    low, high = head[4], head[5]
    p.armor([rect_ring(38, 38, 19, -19, 6, low - 14), rect_ring(58, 58, 29, -29, 9, low + 4), rect_ring(58, 58, 29, -29, 9, high - 14), rect_ring(44, 44, 22, -22, 8, high)], "grave", 15, 0.5, 0.3, **CALM, caps=("grave_dark", "grave_dark"), mats={(1, 0): "grave", (1, 4): "grave", 2: "grave_dark", 6: "grave_dark"})
    for i in range(4):
        with p.at(rot=(0, 0, i * 90)):
            # Ribs all the way up, and a band at its foot.
            for x in (-15, -7.5, 0, 7.5, 15):
                p.beam((x, 28.4, low + 8), (x, 28.4, high - 17), 3.2, 4.4, "grave_dark", 0.7, up=(0, 1, 0))
            block_box(p, -19, 19, 28.4, 29.4, low + 3.6, low + 7, "grave_trim", 0.3)
    p.cyl((0, 0, high), (0, 0, high + 26), 1.6, "steel", 8, r2=0.6)
    block_box(p, -1.6, 1.6, -1.6, 1.6, high + 26, high + 29, "warning", 0.2)
    return finish(p)


def ankle():
    """The joint, with its foot 30 m over the ground: a drum that turns, with something hot in it."""
    p = Part("ankle", (0, 0, 0), None, 4)
    p.uv_size = 16.0
    z = 21
    p.lathe((-15, 0, z), (15, 0, z), [(0, 9, "steel"), (0, 15, "grave_dark"), (2, 17.5, "grave_trim"), (6, 17.5, "grave_trim"), (7, 15.5, "grave_dark"), (9, 14, "grave_hot"), (21, 14, "grave_hot"), (23, 15.5, "grave_dark"), (24, 17.5, "grave_trim"), (28, 17.5, "grave_trim"), (30, 15, "grave_dark"), (30, 9, "steel")], "grave", 32)
    for i in range(8):
        with p.at((0, 0, z), rot=(i * 45, 0, 0)):
            p.beam((0, 0, 13), (0, 0, 17), 17, 4, "grave_dark", 0.6)
    for s in (1, -1):
        p.lathe((s * 14, 0, z), (s * 21, 0, z), [(0, 12, "grave_dark"), (3, 12, "grave"), (5, 9, "grave"), (5, 6, "grave_hot"), (4, 0.1, "grave_hot")], "grave", 24)
        p.beam((s * 10, 0, 0), (s * 10, 0, z), 7, 15, "grave", 1.4, up=(0, 1, 0))
        p.beam((s * 10, 0, z), (s * 10, 0, 43), 7, 15, "grave", 1.4, up=(0, 1, 0))
    return finish(p)


# Smaller things --------------------------------------------------------------------------------

def hatch():
    x, y, w, d, low, high = blocks("HATCH")[0]
    p = Part("hatch", (0, 0, 0), None, 5)
    p.uv_size = 24.0
    with p.at((x, y, 0)):
        for s in (1, -1):
            p.armor([[V(a, b * (d / 2 - 0.4), z) for a, z in ((s * 0.4, low), (s * w / 2, low), (s * w / 2, high - 3), (s * 0.4, high - 0.4))] for b in (-1, 1)], "grave_dark", 11, 0.4, 0.25, **CALM)
            for b in (-14, 0, 14):
                p.beam((s * 2, b, high - 0.6), (s * 24, b, high - 2.4), 3, 1.6, "grave_trim", 0.3)
        block_box(p, -0.6, 0.6, -d / 2 + 1, d / 2 - 1, high - 1.4, high - 0.2, "grave_hot", 0.05)
    return finish(p)


def gate():
    x, y, w, d, low, high = blocks("GATE")[0]
    p = Part("gate", (0, 0, 0), None, 6)
    p.uv_size = 24.0
    for s in (1, -1):
        a, b = sorted((s * 0.6, s * w / 2))
        block_box(p, a, b, y - 5, y + 5, low, high, "grave_dark", 0.6)
        for side, far in (("fore", 5.4 - y), ("aft", y + 5.4)):
            wall(p, side, far, a + 1, b - 1, low + 1, high - 1, [(1, plates), (0.3, trim), (1, plates), (0.3, trim), (1, plates)])
    return finish(p)


def plate():
    """One of three that go round the furnace, with its foot in the furnace's middle and its back to it."""
    x, y, w, d, low, high = blocks("PLATE")[0]
    p = Part("plate", (0, 0, 0), None, 7)
    p.uv_size = 24.0
    far = -y
    ring = lambda z, i: [V(q.x, q.y + y, z) for q in rect_ring(w - 2 * i, w - 2 * i, d / 2, -d / 2, 1.5, 0)]
    p.armor([ring(low + 1, 2), ring(low + 8, 0), ring(high - 10, 0), ring(high, 8)], "grave_dark", 14, 0.5, 0.3, **CALM, mats={0: "grave", 4: "grave"}, caps=("grave_dark", "grave_dark"))
    for z in (14, 74):
        block_box(p, -w / 2 + 2, w / 2 - 2, y - 4.2, y - 2.6, z, z + 4, "grave_trim", 0.3)
        block_box(p, -w / 2 + 2, w / 2 - 2, y + 2.6, y + 3.8, z, z + 4, "grave_hot", 0.05)
    return finish(p)


def furnace():
    """A pillar of fire between iron ribs, from the hall's floor to its roof."""
    p = Part("furnace", (0, 0, 0), None, 8)
    p.uv_size = 24.0
    p.lathe((0, 0, 0), (0, 0, 100), [(0, 27, "grave_dark"), (6, 27, "grave"), (9, 22, "grave_trim"), (11, 18, "grave_dark"), (13, 15, "grave_hot"), (30, 18.5, "grave_hot"), (55, 18.5, "grave_hot"), (74, 14, "grave_hot"), (77, 18, "grave_dark"), (81, 24, "grave_trim"), (86, 27, "grave"), (100, 30, "grave_dark")], "grave", 32)
    for i in range(9):
        with p.at(rot=(0, 0, i * 40)):
            p.beam((0, 23, 8), (0, 21, 46), 3.4, 4, "grave_dark", 0.5, up=(1, 0, 0))
            p.beam((0, 21, 46), (0, 22, 82), 3.4, 4, "grave_dark", 0.5, up=(1, 0, 0))
    for z in (28, 46, 64):
        p.lathe((0, 0, z - 1.6), (0, 0, z + 1.6), [(0, 20, "steel"), (0, 23, "grave_dark"), (1.6, 24, "grave_trim"), (3.2, 23, "grave_dark"), (3.2, 20, "steel")], "grave", 32, closed=True)
    return finish(p)


def maw():
    """The main gun, with the middle of its ball at the origin, pointing to the bow. The yoke that holds it hangs from the beak
    and is a part of its own, because it only turns from side to side."""
    p = Part("maw", (0, 0, 0), None, 10)
    p.uv_size = 24.0
    # The ball, a drum with coils round it, and the ring that the jaws are hinged to.
    p.lathe((0, 22, 0), (0, -30, 0), [(0, 0.1, "grave_dark"), (0, 7, "grave_dark"), (5, 14, "grave"), (12, 18.5, "grave"), (20, 20, "grave_pale"), (25, 20, "grave_trim"), (28, 17.5, "grave_dark"), (34, 16.5, "grave_dark"), (40, 16.5, "grave"), (45, 19, "grave_trim"), (50, 19, "grave_dark"), (52, 15, "steel"), (52, 9, "burnt"), (36, 7, "grave_hot"), (36, 0.1, "grave_hot")], "grave", 36)
    for i in range(12):
        with p.at(rot=(0, i * 30, 0)):
            p.beam((0, -4, 17), (0, -24, 18), 3.0, 4.6, "grave_dark", 0.5, up=(0, 0, 1))
            if i % 2 == 0:
                block_box(p, -1.0, 1.0, -21, -9, 19.4, 21.2, "grave_hot", 0.05)
    for s in (1, -1):
        p.lathe((s * 17, 0, 0), (s * 27, 0, 0), [(0, 11, "grave_dark"), (4, 11, "grave_trim"), (6, 8, "steel"), (10, 8, "steel")], "grave", 24)
    # What feeds it.
    for a in (-7, 0, 7):
        p.cyl((a, 16, 9), (a, 27, 30), 2.4, "steel", 10)
    return finish(p)


def yoke():
    """Two arms under the beak that the main gun hangs between. The middle of the gun is the origin."""
    p = Part("yoke", (0, 0, 0), None, 10)
    p.uv_size = 24.0
    p.lathe((0, 0, 40), (0, 0, 22), [(0, 0.1, "grave_dark"), (0, 24, "grave_dark"), (5, 24, "grave_trim"), (8, 21, "grave"), (15, 21, "grave_dark"), (18, 16, "grave_dark"), (18, 0.1, "grave_dark")], "grave", 32)
    for s in (1, -1):
        p.beam((s * 19, 0, 27), (s * 29, 0, 14), 9, 24, "grave", 1.6, up=(0, 1, 0))
        p.beam((s * 29, 0, 18), (s * 29, 0, -10), 8, 22, "grave_pale", 1.8, up=(0, 1, 0), taper=(0.8, 0.7))
        p.lathe((s * 24, 0, 0), (s * 35, 0, 0), [(0, 11, "grave_dark"), (6, 11, "grave"), (8, 9, "grave_trim"), (10, 5, "grave_hot"), (10, 0.1, "grave_hot")], "grave", 24)
        p.piston((s * 20, 12, 24), (s * 25, 9, 2), 1.8)
    return finish(p)


def jaw():
    """One of six that close over the muzzle. Its hinge is the origin, z leads away from the barrel and the bow is toward -y."""
    p = Part("jaw", (0, 0, 0), None, 10)
    p.uv_size = 24.0

    def ring(y, far, thick, share=0.94):
        """Seen from the middle of the barrel, which is 15 m under the hinge."""
        turn = math.pi / 6 * share
        outer = [V(far * math.sin(t), y, far * math.cos(t) - 15) for t in (turn, turn / 3, -turn / 3, -turn)]
        far -= thick
        inner = [V(far * math.sin(t), y, far * math.cos(t) - 15) for t in (-turn, 0, turn)]
        return outer + inner

    p.armor([ring(1, 17.5, 4), ring(-8, 19.5, 5), ring(-26, 17, 5), ring(-40, 10.5, 4), ring(-49, 4.6, 3)], "grave", 11, 0.4, 0.3, **CALM, caps=("grave_dark", "grave_trim"), mats={1: "grave_pale", 4: "burnt", 5: "burnt"})
    p.beam((0, 3, 1), (0, -12, 5), 6, 5, "grave_dark", 0.8, up=(0, 0, 1))
    for y0, y1, z in ((-14, -22, 3.4), (-26, -34, 0.4)):
        block_box(p, -0.8, 0.8, y1, y0, z - 1, z + 1.4, "grave_hot", 0.05)
    return finish(p)


def lock():
    """What holds the hatch shut: a wheel under strain between two posts."""
    p = Part("lock", (0, 0, 0), None, 9)
    p.uv_size = 16.0
    p.lathe((0, 0, 0), (0, 0, 5), [(0, 12, "grave_dark"), (2, 12, "grave_trim"), (3, 10, "grave"), (5, 9, "grave_dark"), (5, 0.1, "grave_dark")], "grave", 24)
    for s in (1, -1):
        p.beam((s * 8, 0, 3), (s * 7, 0, 24), 4, 8, "grave", 0.8, up=(0, 1, 0))
    p.lathe((-5, 0, 15), (5, 0, 15), [(0, 6, "steel"), (0, 9, "grave_dark"), (2, 10.4, "grave_trim"), (3, 8, "grave_hot"), (7, 8, "grave_hot"), (8, 10.4, "grave_trim"), (10, 9, "grave_dark"), (10, 6, "steel")], "grave", 24)
    block_box(p, -9, 9, -3, 3, 23, 26, "grave_dark", 0.6)
    block_box(p, -1.4, 1.4, -1.4, 1.4, 26, 29, "warning", 0.2)
    return finish(p)


def build_parts():
    guns = [cape.gun_base(), cape.head("needle", cape.needle), cape.head("scythe", cape.scythe), cape.head("rake", cape.rake)]
    return [hull(), wheel(), shoe(), spar(), ankle(), hatch(), gate(), plate(), furnace(), lock(), maw(), yoke(), jaw()] + [finish(gun) for gun in guns]


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        total += part.tris()
        low = [min(v[k] for v in part.v) for k in range(3)]
        high = [max(v[k] for v in part.v) for k in range(3)]
        print(f"{part.name:12} {part.tris():7}", *(f"{a:.0f}..{b:.0f}" for a, b in zip(low, high)))
    print("total", total)
