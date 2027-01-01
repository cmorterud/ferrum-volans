"""What is in the snowed-in city and in no other: the bunker that drinks its heat, the trams that got no further, the
fountain, its street lamps and the grating over the pipes that the heat goes along.

The simulation collides with a few blocks for each, in places/hearthside.rs. +y here is -z in the game, so the side that
looks at the street is the one toward -y. Every foot is at the origin. Snow is laid on all of it in the game.
"""

import math

import cape
from arena import block_box, out, up
from gravamen import NAMES
from kit import SLOT, Part, V
from tether import CALM, octagon

# The guns on their piers are those of the fortress on the cape, in this city's paint.
PAINTS = {"hull": "hearth", "hull_dark": "hearth_dark", "trim": "hearth_trim", "bone": "hearth_pale", "beacon_hot": "hearth_hot",
          "keep": "hearth", "keep_dark": "hearth_dark", "keep_pale": "hearth_pale", "keep_trim": "hearth_trim"}


def finish(p):
    p.m = [SLOT[PAINTS.get(name, name)] for name in (NAMES[m] for m in p.m)]
    p.finish()
    return p


def gun(p):
    p.m = [SLOT[PAINTS.get(name, name)] for name in (NAMES[m] for m in p.m)]
    return p


def slab(w, d, z, cut=5.0):
    return octagon(w / 2, d / 2, cut, z)


def casemate(p):
    """Three floors of concrete, each one leaning in, with slits that look down the street."""
    lower = [slab(74, 58, 0), slab(76, 60, 3), slab(76, 60, 9), slab(71, 55, 18), slab(68, 52, 22)]
    p.armor(lower, "hearth_pale", 15, 0.9, 0.5, **CALM, caps=(None, "hearth_dark"), mats={0: "hearth_dark"})
    with p.at((0, 4, 0)):
        p.armor([slab(46, 38, 22, 4), slab(46, 38, 27, 4), slab(41, 33, 34, 4), slab(38, 30, 36, 4)], "hearth_pale", 11, 0.7, 0.4, **CALM, caps=(None, "hearth_dark"), mats={0: "hearth"})
    # Buttresses, as thick as a house is wide.
    for s in (1, -1):
        for y in (-20, 0, 20):
            rings = [[V(s * (x0 if k else x1), y + w, z) for k, w in ((0, -3.4), (1, -3.4), (1, 3.4), (0, 3.4))] for x0, x1, z in ((31, 38, 0), (31, 38, 8), (31, 34.5, 19))]
            p.loft(rings, "hearth")
        for x in (11, 27):
            p.loft([[V(s * x + a, y, z) for a, y in ((-2.6, -23), (2.6, -23), (2.6, y0), (-2.6, y0))] for y0, z in ((-30, 0), (-30, 8), (-26.4, 20))], "hearth")
    # A door that nobody has opened in years, and a hood over it.
    block_box(p, -6, 6, -30.4, -27, 0, 11.5, "hearth_dark", 0.4)
    for x in (-2.9, 2.9):
        block_box(p, x - 2.5, x + 2.5, -30.9, -30, 0.6, 10.6, "hearth", 0.3)
    block_box(p, -8.4, 8.4, -34, -26, 12, 13.8, "hearth_dark", 0.5)
    # What it sees with.
    for turn, far, wide in ((0, 29.4, 19), (90, 37.3, 15), (180, 29.4, 26), (270, 37.3, 15)):
        with p.at(rot=(0, 0, turn)):
            for x in ((-wide, wide) if turn == 0 else (0,)):
                block_box(p, x - 6.5, x + 6.5, -far - 0.9, -far + 2, 13.6, 17.2, "hearth_dark", 0.3)
                block_box(p, x - 5.4, x + 5.4, -far - 1.1, -far, 14.9, 15.9, "hearth_hot", 0.05)
    with p.at((0, 4, 0)):
        for x in (-12, 0, 12):
            block_box(p, x - 4.4, x + 4.4, -18.6, -15, 29.4, 32.4, "hearth_dark", 0.3)
            block_box(p, x - 3.5, x + 3.5, -18.8, -17, 30.5, 31.3, "hearth_hot", 0.05)


def drinker(p):
    """What takes in the heat: a column of fins over the roof, and six pipes as thick as a tunnel that come up out of the
    ground all round and end in it."""
    with p.at((0, 4, 0)):
        profile = [(0, 9, "hearth_dark"), (2, 9, "hearth_trim"), (3, 6.4, "hearth_dark")]
        for k in range(6):
            z = 4 + k * 2.6
            profile += [(z, 4.4, "hearth_hot"), (z + 0.8, 4.4, "hearth_hot"), (z + 0.8, 7.6 - k * 0.35, "hearth"), (z + 1.7, 7.6 - k * 0.35, "hearth"), (z + 1.9, 4.6, "hearth_hot")]
        profile += [(20, 5.2, "hearth_dark"), (21, 5.2, "hearth_trim"), (22, 2.2, "hearth_dark")]
        p.lathe((0, 0, 36), (0, 0, 58), profile, "hearth", 28)
        for i in range(8):
            with p.at(rot=(0, 0, i * 45 + 22.5)):
                p.beam((0, 8.4, 36.4), (0, 5.2, 56), 1.1, 1.8, "hearth_dark", 0.2)
    for i in range(6):
        turn = 30 + i * 60
        with p.at(rot=(0, 0, turn)):
            p.pipe([V(0, 63, -3), V(0, 62, 5), V(0, 54, 11), V(0, 42, 15 if i % 3 else 17), V(0, 30, 26), V(0, 21, 33)], 3.1, "hearth", 14, ribs=0, steps=7)
            for a, b in (((0, 61.9, 4), (0, 60.3, 7.2)), ((0, 46, 13.7), (0, 43, 14.8)), ((0, 31, 25.2), (0, 29, 26.9))):
                p.cyl(a, b, 4.1, "hearth_trim", 16)
            # Where the glow shows through.
            p.cyl((0, 51, 12.0), (0, 48.6, 12.9), 3.5, "hearth_hot", 16)


def icehouse():
    p = Part("icehouse", (0, 0, 0), None, 1)
    p.uv_size = 20.0
    casemate(p)
    drinker(p)
    p.finish()
    return p


def shoe():
    """One of those that stand in a ring round it and hold up the edge of the shield."""
    p = Part("shield_shoe", (0, 0, 0), None, 2)
    p.uv_size = 16.0
    p.loft([[V(x * k, y * k + lean, z) for x, y in ((-5, -4), (5, -4), (5, 4), (-5, 4))] for k, lean, z in ((1, 0, -1), (1, 0, 2.4), (0.72, 0.6, 5.4), (0.6, 1.4, 8))], "hearth_dark")
    block_box(p, -3.6, 3.6, 0.6, 4.6, 2.6, 4.2, "hearth_trim", 0.2)
    for x in (-1.8, 1.8):
        p.beam((x, 1.6, 7), (x, 3.0, 12.4), 0.9, 1.3, "hearth", 0.15)
    block_box(p, -2.6, 2.6, 1.6, 2.6, 8.2, 9.3, "hearth_hot", 0.05)
    p.finish()
    return p


def pier():
    """What one of its guns stands on: 26 m square, 40 m high."""
    p = Part("pier", (0, 0, 0), None, 3)
    p.uv_size = 20.0
    p.armor([slab(26, 26, 0, 3), slab(26, 26, 4, 3), slab(22, 22, 10, 3), slab(20, 20, 31, 3), slab(26, 26, 36, 3), slab(26, 26, 40, 3)], "hearth_pale", 9, 0.6, 0.35, **CALM,
            caps=(None, "hearth_dark"), mats={0: "hearth_dark", 4: "hearth"})
    for turn in range(4):
        with p.at(rot=(0, 0, turn * 90)):
            p.beam((0, -10.2, 9), (0, -10.2, 32), 5, 1.5, "hearth_dark", 0.3)
            for z in (14, 20, 26):
                block_box(p, -1.4, 1.4, -11.3, -10.6, z, z + 1.0, "hearth_lit", 0.05)
            block_box(p, -13, 13, -13.3, -12.4, 37.4, 38.6, "hearth_trim", 0.2)
    p.finish()
    return p


def tram():
    """Two cars of a heavy tram on one frame: 52 m long, 13 m wide and 13 m high, for a city that freezes half the year.
    Its front is toward +x."""
    p = Part("tram", (0, 0, 0), None, 4)
    p.uv_size = 14.0
    for s in (1, -1):
        with p.at((s * 13.1, 0, 0), rot=(0, 0, 0 if s > 0 else 180)):
            # Seen from the side, with a raked front.
            side = [(-12.6, 1.6), (11.2, 1.6), (12.9, 3.6), (12.2, 7.6), (9.8, 12.2), (-12.6, 12.2)]
            p.loft([[V(x, y, z) for x, z in side] for y in (-6.1, 6.1)], "hearth_trim")
            # Its roof hangs over, and carries what it is heated with.
            p.loft([[V(x, y, z) for x, y in ((-12.6, -6.5), (9.6, -6.5), (9.6, 6.5), (-12.6, 6.5))] for z in (11.7, 12.5)], "hearth_dark")
            block_box(p, -9, 2, -3.6, 3.6, 12.4, 13.0, "hearth", 0.2)
            for t in (1, -1):
                # A band of windows with posts between them, some of them still lit.
                y = t * 6.12
                for k in range(7):
                    x = -11.4 + k * 3.1
                    block_box(p, x, x + 2.5, min(y, y + t * 0.1), max(y, y + t * 0.1), 6.3, 10.2, "hearth_lit" if (k * 3 + (t > 0) + (s > 0) * 2) % 4 else "recess", 0.02)
                block_box(p, -12.6, 11.0, min(y, y + t * 0.25), max(y, y + t * 0.25), 4.5, 5.5, "hearth_pale", 0.1)
                # A door, and a step under it.
                x = -3.4
                block_box(p, x - 1.9, x + 1.9, min(y, y + t * 0.16), max(y, y + t * 0.16), 1.8, 10.4, "hearth_dark", 0.05)
                block_box(p, x - 1.5, x + 1.5, min(y, y + t * 0.22), max(y, y + t * 0.22), 5.6, 9.9, "hearth_lit", 0.02)
                block_box(p, x - 2.2, x + 2.2, min(y, y + t * 1.0), max(y, y + t * 1.0), 1.1, 1.6, "hearth_dark", 0.1)
            # What it looks ahead through, and its lamps.
            p.add([V(12.72, -5.3, 4.9), V(12.72, 5.3, 4.9), V(12.24, 5.3, 7.7), V(12.24, -5.3, 7.7), V(10.5, 5.1, 11.1), V(10.5, -5.1, 11.1)], [(0, 1, 2, 3), (3, 2, 4, 5)], "recess", solid=False)
            for t in (1, -1):
                p.cyl((12.2, t * 4.4, 3.9), (13.1, t * 4.4, 3.9), 0.8, "hearth_lit", 12)
            # A plough, for all the good it did.
            p.loft([[V(x, t * 6.2, z) for x, z in ((12.0 + b, 0.2), (12.9 + b, 0.2), (12.9 + b * 0.6, 3.0), (11.8 + b * 0.6, 3.0))] for t, b in ((-1, -0.9), (0, 0.0), (1, -0.9))], "hearth_dark")
            # Its bogies.
            for x in (-8, 6.5):
                block_box(p, x - 3.6, x + 3.6, -5.2, 5.2, 0.9, 2.0, "hearth_dark", 0.2)
                for a in (-2, 2):
                    for t in (1, -1):
                        p.cyl((x + a, t * 4.2, 1.0), (x + a, t * 5.6, 1.0), 1.0, "steel", 14)
    # The bellows between the cars.
    for k in range(5):
        block_box(p, -1.1 + k * 0.45, -0.85 + k * 0.45, -5.6, 5.6, 2.0, 11.6, "recess" if k % 2 else "hearth_dark", 0.05)
    p.finish()
    return p


def fountain():
    """The middle of the city: a great bowl with a hearth in it, all in copper, where a fire used to burn."""
    p = Part("fountain", (0, 0, 0), None, 5)
    p.uv_size = 14.0
    p.lathe((0, 0, 0), (0, 0, 5), [(0, 20, "hearth"), (1.2, 20, "hearth_pale"), (1.4, 18.6, "hearth"), (4.2, 18.6, "hearth_pale"), (4.6, 19.4, "hearth_pale"), (5, 19.4, "hearth_pale"), (5, 16.8, "hearth_pale"), (3.4, 16.4, "hearth_dark"), (3.2, 0.1, "hearth_dark")], "hearth", 40)
    p.lathe((0, 0, 3), (0, 0, 12), [(0, 5, "hearth_pale"), (1.4, 5, "hearth_pale"), (2.2, 3.4, "hearth"), (5.6, 2.4, "hearth"), (7, 3.4, "hearth_trim"), (8.2, 7.4, "hearth_trim"), (9, 8, "hearth_trim"), (9, 7, "hearth_trim"), (8, 0.1, "hearth_dark")], "hearth", 32)
    # Tongues of copper that close over where the fire was.
    for i in range(7):
        with p.at((0, 0, 11), rot=(0, 0, i * 360 / 7)):
            points = [(0, 6.2, 1.8), (3.4, 6.9, 1.9), (7.4, 5.2, 1.5), (11, 2.6, 0.9), (15, 0.9 + (i % 2) * 1.1, 0.15)]
            p.loft([[V(-w, r, z), V(w, r, z), V(w * 0.6, r - 0.6, z), V(-w * 0.6, r - 0.6, z)] for z, r, w in points], "hearth_trim")
    for i in range(4):
        with p.at(rot=(0, 0, 45 + i * 90)):
            block_box(p, -3, 3, 15.4, 19.9, 0, 5.4, "hearth_pale", 0.4)
            p.lathe((0, 17.6, 5.2), (0, 17.6, 8.6), [(0, 1.8, "hearth"), (1, 1.2, "hearth"), (1.8, 1.8, "hearth_trim"), (3, 1.8, "hearth_trim"), (3.4, 0.4, "hearth_trim")], "hearth", 14)
    p.finish()
    return p


def lamp():
    """A street lamp, 24 m high, with an arm over the street toward +x and a heater under its hood."""
    p = Part("street_lamp", (0, 0, 0), None, 6)
    p.uv_size = 8.0
    p.lathe((0, 0, 0), (0, 0, 24), [(0, 1.5, "hearth_dark"), (2.4, 1.3, "hearth_trim"), (2.9, 0.75, "hearth_dark"), (21, 0.5, "hearth_dark"), (24, 0.35, "hearth_dark")], "hearth_dark", 10)
    p.pipe([V(0, 0, 21), V(1.6, 0, 24), V(5, 0, 25), V(8, 0, 24)], 0.35, "hearth_dark", 7)
    p.lathe((8, 0, 24.4), (8, 0, 21.6), [(0, 0.5, "hearth_dark"), (0.5, 2.4, "hearth"), (1.5, 2.7, "hearth"), (1.5, 2.1, "hearth_lit"), (2.4, 1.3, "hearth_lit"), (2.8, 0.2, "hearth_lit")], "hearth", 14)
    p.finish()
    return p


def grating():
    """Six by thirty metres of iron bars in the middle of the street, with the city's pipes glowing under them."""
    p = Part("grating", (0, 0, 0), None, 7)
    p.uv_size = 8.0
    block_box(p, -3, 3, -15, 15, -0.1, 0.02, "hearth_hot", 0.05)
    for s in (1, -1):
        block_box(p, s * 3.1 - 0.35, s * 3.1 + 0.35, -15.4, 15.4, -0.1, 0.45, "hearth_dark", 0.1)
    for k in range(21):
        y = -15 + k * 1.5
        block_box(p, -3, 3, y - 0.42, y + 0.42, 0.05, 0.36, "hearth_dark", 0.05)
    block_box(p, -0.5, 0.5, -15, 15, 0.1, 0.42, "hearth_dark", 0.05)
    p.finish()
    return p


def build_parts():
    guns = [gun(cape.gun_base()), gun(cape.head("needle", cape.needle)), gun(cape.head("scythe", cape.scythe))]
    return [icehouse(), shoe(), pier(), tram(), fountain(), lamp(), grating()] + guns


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        total += part.tris()
        low = [min(v[k] for v in part.v) for k in range(3)]
        high = [max(v[k] for v in part.v) for k in range(3)]
        print(f"{part.name:18} {part.tris():7}", *(f"{a:.1f}..{b:.1f}" for a, b in zip(low, high)))
    print("total", total)
