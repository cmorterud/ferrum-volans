"""What lies on the floor of the sea at Keelrest: the submarine that still hunts there, the mines and the cradles that those
wait in, the docks it once lay at, lamps along the road, and what is left of ships like it.

The simulation collides with a few blocks for each, in places/keelrest.rs and deep.rs. +y here is -z in the game, so the
submarine's bow is toward +y. It comes in four lengths, because that is how it ends. What is fixed has its foot at the origin.
"""

import math

from arena import block_box
from kit import Part, V
from tether import CALM


def oval(y, wide, high, z=0.0, sharp=3.2, n=20):
    """A cut through a hull at y, this wide and high. The sharper, the nearer it is to a box. It starts at starboard and goes
    up first."""
    out = []
    for i in range(n):
        a = 2 * math.pi * (i + 0.5) / n
        c, s = math.cos(a), math.sin(a)
        k = (abs(c) ** sharp + abs(s) ** sharp) ** (-1 / sharp)
        out.append(V(c * k * wide / 2, y, z + s * k * high / 2))
    return out


# How the hull goes from stern to bow: y, width, height, and how high its middle is.
LINES = [
    (-170, 10, 10, 0), (-158, 15, 15, 0), (-146, 18.5, 18.5, 0), (-128, 21, 21, 0), (-112, 23.5, 23, 0), (-106, 34, 30, 0), (-92, 39, 33.4, 0),
    (-40, 40, 34, 0), (20, 40, 34, 0), (70, 40, 34, 0), (112, 39.4, 33.6, 0), (126, 37, 31, 0), (132, 33, 28, 0),
    (140, 27.6, 23.6, 0), (156, 26.4, 22, 0), (166, 22.5, 18, 0), (170, 17, 13, 0),
]


def cut(y):
    """The hull's measures anywhere along it."""
    for (a, *low), (b, *high) in zip(LINES, LINES[1:]):
        if a <= y <= b:
            t = (y - a) / (b - a)
            return [x + (w - x) * t for x, w in zip(low, high)]
    raise ValueError(y)


def hull(p, y0, y1, step=17.0):
    """A length of it: plates as long as a mech is high, rust red below the water line that it hasn't had for years, and a worn
    band along each side."""
    ys = [y0] + [y for y, *_ in LINES if y0 < y < y1] + [y1]
    full = [ys[0]]
    for a, b in zip(ys, ys[1:]):
        parts = max(1, round((b - a) / step))
        full += [a + (b - a) * (k + 1) / parts for k in range(parts)]
    rings = [oval(y, *cut(y)) for y in full]
    # Of its twenty sides the lower nine are its belly, and two are the band.
    mats = {i: "abyss_belly" for i in range(11, 20)}
    p.armor(rings, "abyss", 9.5, 0.42, 0.3, base="abyss_dark", caps=("abyss_dark", "abyss_dark"), calm=0.55, extra=0.12, mats=mats)


def side(y, z):
    """How far out its flank is there."""
    wide, high, middle = cut(y)
    k = max(0.0, 1 - abs((z - middle) / (high / 2)) ** 3.2) ** (1 / 3.2)
    return wide / 2 * k


def portholes(p, y0, y1, z, step, size=0.75):
    """A row of small round windows on both flanks."""
    y = y0
    while y <= y1:
        for s in (1, -1):
            x = side(y, z)
            p.cyl((s * (x - 0.6), y, z), (s * (x + 0.75), y, z), size * 1.5, "abyss_dark", 10)
            p.cyl((s * x, y, z), (s * (x + 0.95), y, z), size, "abyss_lit", 10)
        y += step


def hatch(p, x, y):
    """A door on its back that a light mech climbs out of."""
    z = 16.4
    block_box(p, x - 5.2, x + 5.2, y - 5.6, y + 5.6, z - 1.4, z + 0.7, "abyss_dark", 0.4)
    for s in (1, -1):
        block_box(p, x + (0.2 if s > 0 else -4.5), x + (4.5 if s > 0 else -0.2), y - 4.9, y + 4.9, z, z + 1.05, "abyss_trim", 0.3)
    for t in (-3, 0, 3):
        block_box(p, x - 4.2, x + 4.2, y + t - 0.35, y + t + 0.35, z + 1, z + 1.4, "abyss_dark", 0.05)


def ribs(p, y):
    """What shows at the end of a length once it has come off: the edge of its shell, and bulkheads behind it."""
    wide, high, _ = cut(y)
    for k, m in ((0.98, "abyss_trim"), (0.8, "abyss_dark")):
        p.loft([oval(y - 0.9, wide * k, high * k), oval(y + 0.9, wide * k, high * k)], m)


def bow():
    p = Part("hunter_bow", (0, 0, 0), None, 11)
    p.uv_size = 18.0
    hull(p, 72, 170)
    ribs(p, 72)
    # What it listens with: a broad mouth of slats across its face, which lights up with every ring.
    for row in range(5):
        z = -5.6 + row * 2.35
        wide = 8.8 - 0.28 * row * row
        block_box(p, -wide, wide, 168.6, 171.5, z, z + 1.15, "abyss_sonar", 0.1)
        block_box(p, -wide - 0.8, wide + 0.8, 168.2, 172.2, z + 1.15, z + 2.1, "abyss_dark", 0.2)
    # A brow over that, and a jaw.
    p.loft([[V(x, y, z) for x, z in ((-w, 5.6), (w, 5.6), (w * 0.8, h), (-w * 0.8, h))] for y, w, h in ((140, 11.5, 13.8), (160, 11.2, 12.4), (172.5, 9.4, 8.2))], "abyss_trim")
    p.loft([[V(x, y, z) for x, z in ((-w, -7), (w, -7), (w * 0.7, h), (-w * 0.7, h))] for y, w, h in ((134, 12, -15), (158, 11.5, -12.4), (171, 9, -9.6))], "abyss_belly")
    # Two lamps like eyes, as wide as a mech's chest, in rims that stand out.
    for s in (1, -1):
        a, b = V(s * 10.6, 156, 3.4), V(s * 11.6, 167.4, 3.0)
        p.lathe(a, b, [(0, 5.2, "abyss_dark"), (5, 5.6, "abyss_trim"), (10.6, 5.2, "abyss_trim"), (11.4, 4.5, "abyss_dark"), (10.4, 4.0, "abyss_dark")], "abyss_dark", 20)
        d = (b - a).normalized()
        p.lathe(a, b + d * 0.6, [(8, 4.2, "abyss_eye"), (10.6, 4.1, "abyss_eye"), (11.6, 2.6, "abyss_eye")], "abyss_eye", 18)
        for k in range(4):
            t = math.radians(45 + 90 * k)
            off = V(math.cos(t) * 4.7, 0, math.sin(t) * 4.7)
            p.beam(b + off - d * 1.0, b + off * 0.25 + d * 1.9, 0.5, 0.5, "abyss_dark", 0.08)
        # Doors that its torpedoes come out of.
        for y, z in ((144, -3.5), (134, -4.5)):
            x = side(y, z)
            p.cyl((s * (x - 3), y - 4, z), (s * (x + 1.2), y + 6, z), 2.6, "abyss_dark", 14)
            p.cyl((s * (x - 2), y - 2, z), (s * (x + 1.35), y + 6.5, z), 1.7, "abyss_trim", 14)
        # Planes that it dives with.
        p.loft([[V(s * x, y, z) for y, z in ((96 + sweep, -0.5), (102 + sweep * 0.5, 0.5), (114 - sweep * 0.2, 0.3), (118 - sweep * 0.3, -0.4))] for x, sweep in ((18.5, 0), (25.5, 7))], "abyss_trim")
    portholes(p, 80, 128, 6.5, 6.0)
    for y in (84, 108):
        for s in (1, -1):
            hatch(p, s * 7.2, y)
    p.pipe([V(0, 76, 17.2), V(0, 100, 17.8), V(0, 126, 16.2)], 0.8, "abyss_dark", 8)
    p.finish()
    return p


def fore():
    """With its tower."""
    p = Part("hunter_fore", (0, 0, 0), None, 12)
    p.uv_size = 18.0
    hull(p, -4, 72)
    ribs(p, -4)
    ribs(p, 72)

    def sail(z, y0, y1, w):
        # Round in front and sharp behind.
        c = w * 0.42
        return [V(c, y0, z), V(w / 2, y0 + 9, z), V(w / 2, y1 - 6, z), V(w * 0.26, y1, z), V(-w * 0.26, y1, z), V(-w / 2, y1 - 6, z), V(-w / 2, y0 + 9, z), V(-c, y0, z)]

    p.armor([sail(14, 20, 75, 15), sail(19, 23, 71, 12), sail(31, 25, 69.5, 11.6), sail(39, 27, 66, 10.6), sail(41.6, 29, 62, 8.6)], "abyss", 7.5, 0.35, 0.24, base="abyss_dark", caps=(None, "abyss_dark"), calm=0.5, extra=0.14,
            mats={(3, i): "abyss_trim" for i in range(8)})
    # Its bridge looks ahead through a slit, and below that through a row of eyes.
    p.loft([[V(x, y, z) for x, y in ((-4.9, 64.2), (-2.9, 69.4), (2.9, 69.4), (4.9, 64.2), (4.9, 62), (-4.9, 62))] for z in (34.6, 37.2)], "abyss_lit")
    for s in (1, -1):
        for y in (34, 42, 50, 58):
            p.cyl((s * 5.2, y, 27.0), (s * 6.5, y, 27.0), 1.0, "abyss_lit", 10)
        p.loft([[V(s * x, y, z) for y, z in ((a, 28.3), ((a + b) / 2, 28.0), (b, 29.0), (b, 29.8), ((a + b) / 2, 30.7), (a, 29.8))] for x, a, b in ((4, 44, 58), (15, 45, 56.5), (21.6, 47, 54))], "abyss_trim")
        p.cyl((s * 21.4, 46.5, 29.3), (s * 21.4, 55, 29.3), 1.3, "abyss_dark", 10)
        p.cyl((s * 21.4, 54.6, 29.3), (s * 21.4, 55.6, 29.3), 1.0, "abyss_lit", 10)
    # Masts that haven't been above water in years.
    for x, y, h, r in ((0, 38, 47, 0.9), (1.6, 45, 51, 0.7), (-1.8, 51, 45, 1.1)):
        p.cyl((x, y, 40), (x, y, h), r, "abyss_dark", 8)
        p.cyl((x, y, h - 2.2), (x, y, h), r * 1.7, "abyss_trim", 10)
    portholes(p, 2, 68, 6.5, 6.0)
    for s in (1, -1):
        hatch(p, s * 9.5, 10)
        # Keels along its bilges, which a mine gets torn off with everything else.
        p.loft([[V(s * x, y, z) for x, z in ((13, -11), (19.4, -15.4), (18.6, -16.2), (12, -12.6))] for y in (-2, 70)], "abyss_dark")
    for y in (20, 52):
        lamp_well(p, y)
    p.finish()
    return p


def lamp_well(p, y):
    """One of the lamps in its belly that look for whoever is on the ground."""
    p.lathe((0, y, -15), (0, y, -19), [(0, 5.4, "abyss_dark"), (2.6, 5.0, "abyss_trim"), (3.6, 4.4, "abyss_dark"), (3.0, 3.8, "abyss_dark")], "abyss_dark", 18)
    p.cyl((0, y, -16.5), (0, y, -18.3), 3.7, "abyss_eye", 16)


def aft():
    p = Part("hunter_aft", (0, 0, 0), None, 13)
    p.uv_size = 18.0
    hull(p, -86, -4)
    ribs(p, -86)
    ribs(p, -4)
    # A low deck house with what it breathes through, and the last of the hatches.
    p.armor([[V(x * w, y, z) for x, y in ((6, -66), (6, -16), (4, -10), (-4, -10), (-6, -16), (-6, -66))] for z, w in ((15, 1.15), (19.5, 1.0), (21, 0.8))], "abyss", 7, 0.3, 0.24, base="abyss_dark", caps=(None, "abyss_trim"), calm=0.5, extra=0.14)
    for y in (-58, -46, -34, -22):
        block_box(p, -3.4, 3.4, y - 3.6, y + 3.6, 20.6, 21.9, "abyss_dark", 0.3)
        for t in (-2, 0, 2):
            block_box(p, -2.9, 2.9, y + t - 0.3, y + t + 0.3, 21.7, 22.2, "abyss_trim", 0.05)
    for y in (-74,):
        for s in (1, -1):
            hatch(p, s * 7.2, y)
    portholes(p, -80, -8, 6.5, 6.0)
    for s in (1, -1):
        p.loft([[V(s * x, y, z) for x, z in ((13, -11), (19.4, -15.4), (18.6, -16.2), (12, -12.6))] for y in (-80, -6)], "abyss_dark")
        # What drives it is cooled along its flanks.
        for k in range(6):
            y = -72 + k * 9
            p.beam((s * 19.2, y, -6.5), (s * 19.9, y + 6, 1.5), 1.0, 2.6, "abyss_dark", 0.2)
    lamp_well(p, -40)
    p.finish()
    return p


def stern():
    p = Part("hunter_stern", (0, 0, 0), None, 14)
    p.uv_size = 18.0
    hull(p, -164, -86, 13)
    ribs(p, -86)
    # Four fins, and a ring round the screw behind them.
    for turn in range(4):
        with p.at(rot=(0, turn * 90, 0)):
            far = 36 if turn % 2 == 0 else 32
            p.armor([[V(x, y0, -t), V(x, y0, t), V(x, (y0 + y1) / 2, t * 1.5), V(x, y1, t * 0.5), V(x, y1, -t * 0.5), V(x, (y0 + y1) / 2, -t * 1.5)] for x, y0, y1, t in ((8, -153, -124, 1.3), (20, -152, -129, 1.1), (far, -150.5, -134, 0.7))],
                    "abyss", 7, 0.25, 0.2, base="abyss_dark", caps=(None, "abyss_trim"), calm=0.5, extra=0.12)
            p.cyl((far, -151, 0), (far, -133.5, 0), 1.1, "abyss_trim", 10)
            p.cyl((far, -133.8, 0), (far, -132.8, 0), 0.8, "abyss_lit", 8)
            p.beam((7, -162, 0), (15.2, -165, 0), 1.0, 4.6, "abyss_dark", 0.2)
    p.lathe((0, -158, 0), (0, -174, 0), [(0, 15.0, "abyss_trim"), (1.2, 16.4, "abyss"), (12, 15.4, "abyss"), (16, 13.2, "abyss_trim"), (15.6, 12.5, "abyss_dark"), (1.0, 14.2, "abyss_dark")], "abyss_dark", 36, closed=True)
    portholes(p, -124, -94, 4.0, 7.5)
    p.finish()
    return p


def screw():
    """What turns at its stern. Its axis is y and goes through the origin."""
    p = Part("hunter_screw", (0, 0, 0), None, 15)
    p.uv_size = 12.0
    p.lathe((0, 5, 0), (0, -9, 0), [(0, 4.6), (4, 4.4), (10, 2.6), (14, 0.4)], "abyss_trim", 18)
    for k in range(7):
        with p.at(rot=(0, k * 360 / 7, 0)):
            p.loft([[V(-w, -s, r), V(-w * 0.2, 0.3, r), V(w, s, r), V(w * 0.2, -0.3, r)] for r, w, s in ((3.4, 1.5, 1.7), (8, 2.9, 1.7), (12.2, 3.0, 1.0))], "abyss_trim")
    p.finish()
    return p


def mine():
    """A ball of iron with horns. Its middle is the origin."""
    p = Part("mine", (0, 0, 0), None, 21)
    p.uv_size = 7.0
    r = 3.5
    profile = [(r - r * math.cos(math.pi * k / 10), r * math.sin(math.pi * k / 10)) for k in range(11)]
    p.lathe((0, 0, -r), (0, 0, r), profile, "mine", 20)
    p.lathe((0, 0, -0.55), (0, 0, 0.55), [(0, r - 0.3), (0.1, r + 0.34), (1.0, r + 0.34), (1.1, r - 0.3)], "mine_trim", 24)
    for lift, many, off in ((38, 5, 0), (-38, 5, 36), (0, 6, 15), (90, 1, 0)):
        for k in range(many):
            a, b = math.radians(off + 360 * k / many), math.radians(lift)
            d = V(math.cos(a) * math.cos(b), math.sin(a) * math.cos(b), math.sin(b))
            p.lathe(d * (r - 0.2), d * (r + 1.5), [(0, 0.85, "mine_trim"), (0.35, 0.8, "mine_trim"), (0.5, 0.42, "mine_trim"), (1.4, 0.34, "mine_lit"), (1.7, 0.12, "mine_lit")], "mine_trim", 8)
    p.cyl((0, 0, -r - 1.4), (0, 0, -r + 0.3), 0.9, "mine_trim", 10)
    p.finish()
    return p


def chain():
    """What holds it: 48 m, from the mine down into the ground."""
    p = Part("mine_chain", (0, 0, 0), None, 22)
    p.uv_size = 6.0
    for k in range(24):
        z = -5 - k * 2.0
        with p.at((0, 0, z), rot=(0, 0, 90 * (k % 2))):
            for s in (1, -1):
                p.beam((s * 0.42, 0, -0.95), (s * 0.42, 0, 0.95), 0.26, 0.26, "mine_trim", 0.06)
                p.beam((-0.42, 0, s * 1.05), (0.42, 0, s * 1.05), 0.26, 0.26, "mine_trim", 0.06)
    p.finish()
    return p


def cradle():
    """Four arms that hold a mine 11 m up until a shot lets it go."""
    p = Part("cradle", (0, 0, 0), None, 23)
    p.uv_size = 10.0
    p.lathe((0, 0, -1), (0, 0, 4), [(0, 7.6), (1.6, 7.6), (2.6, 6.4), (3.4, 6.4), (4.2, 3.4), (5, 3.0)], "rest_dark", 8)
    p.lathe((0, 0, 1.4), (0, 0, 2.2), [(0, 6.6), (0.1, 6.95), (0.7, 6.95), (0.8, 6.6)], "rest_trim", 8)
    for k in range(4):
        with p.at(rot=(0, 0, 45 + 90 * k)):
            p.beam((4.6, 0, 1.5), (7.0, 0, 8), 1.7, 1.3, "rest", 0.2)
            p.beam((7.0, 0, 7.4), (4.9, 0, 13.4), 1.4, 1.0, "rest_trim", 0.16)
            p.cyl((7.0, -1.2, 7.8), (7.0, 1.2, 7.8), 1.0, "rest_dark", 12)
            block_box(p, 7.5, 7.9, -0.45, 0.45, 9.0, 11.6, "mine_lit", 0.05)
    p.cyl((0, 0, 3.5), (0, 0, 7.0), 1.5, "rest_dark", 12)
    p.finish()
    return p


def torpedo():
    """10 m long, its nose toward +y."""
    p = Part("torpedo", (0, 0, 0), None, 24)
    p.uv_size = 6.0
    p.lathe((0, -5, 0), (0, 5, 0), [(0, 0.45, "abyss_dark"), (0.5, 0.8, "abyss_dark"), (2.2, 1.15, "abyss_trim"), (3, 1.2, "abyss"), (8, 1.2, "abyss_trim"), (9.2, 1.0, "mine_lit"), (9.8, 0.6, "mine_lit"), (10, 0.2, "mine_lit")], "abyss", 14)
    for k in range(4):
        with p.at(rot=(0, 45 + 90 * k, 0)):
            p.beam((1.6, -4.4, 0), (1.6, -2.4, 0), 1.6, 0.18, "abyss_dark", 0.05)
    p.finish()
    return p


def charge():
    """A drum that sinks and then goes off."""
    p = Part("charge", (0, 0, 0), None, 25)
    p.uv_size = 6.0
    p.lathe((0, 0, -2.6), (0, 0, 2.6), [(0, 1.5), (0.3, 1.9), (1.5, 1.9), (1.6, 2.1), (2.0, 2.1), (2.1, 1.9), (3.1, 1.9), (3.2, 2.1), (3.6, 2.1), (3.7, 1.9), (4.9, 1.9), (5.2, 1.5)], "mine", 16)
    for s in (1, -1):
        p.cyl((0, 0, s * 2.4), (0, 0, s * 3.0), 0.9, "mine_lit", 12)
    p.finish()
    return p


def road_lamp():
    """A lamp 15 m high that leans over the road toward +x."""
    p = Part("road_lamp", (0, 0, 0), None, 31)
    p.uv_size = 8.0
    p.lathe((0, 0, -1), (0, 0, 2), [(0, 2.4), (1.6, 2.2), (2.4, 1.2), (3, 0.9)], "rest_dark", 10)
    p.pipe([V(0, 0, 1), V(0, 0, 9), V(0.8, 0, 13), V(3.6, 0, 15), V(6.2, 0, 14.6)], 0.5, "rest", 8)
    p.lathe((6.4, 0, 15.6), (6.4, 0, 12.6), [(0, 0.5, "rest_dark"), (0.5, 1.2, "rest_trim"), (2.3, 2.3, "rest_trim"), (2.5, 2.3, "rest_dark"), (2.3, 1.9, "rest_dark")], "rest_trim", 14)
    p.lathe((6.4, 0, 14.2), (6.4, 0, 12.5), [(0, 1.3), (1.0, 1.6), (1.7, 0.7)], "rest_lamp", 12)
    p.finish()
    return p


def dock():
    """A tenth of one of the piers, 44 m wide, 38 m long and 12 m high. The water side is toward +x."""
    p = Part("dock", (0, 0, 0), None, 32)
    p.uv_size = 16.0
    block_box(p, -21.6, 21.2, -19, 19, 0, 10.6, "rest_dark", 0.2)
    for y in (-9.5, 9.5):
        block_box(p, -21.8, 20.6, y - 9.2, y + 9.2, 10.3, 12.0, "rest", 0.35)
    for y in (-14.5, -4.8, 4.8, 14.5):
        p.loft([[V(x, y + w, z) for w in (-1.5, 1.5)] + [V(18, y + w, z) for w in (1.5, -1.5)] for x, z in ((22, 0), (22, 8.4), (20.8, 11.4))], "rest")
    block_box(p, 20.4, 22.0, -19, 19, 10.4, 12.5, "rest_trim", 0.3)
    # A rail, something to make fast to, and a lamp in the wall.
    for x in (6, 10):
        block_box(p, x - 0.35, x + 0.35, -19, 19, 11.9, 12.5, "rest_dark", 0.1)
    for y in (-10, 10):
        p.cyl((17, y, 11.8), (17, y, 14.2), 1.1, "rest_dark", 12)
        p.cyl((17, y, 14.0), (17, y, 14.9), 1.9, "rest_dark", 12)
    block_box(p, 21.6, 22.3, -2.2, 2.2, 6.4, 7.6, "rest_lamp", 0.1)
    p.finish()
    return p


def post():
    """What is left of the roof over the pens: a pillar 12 m wide and 92 m high, and a stump of the arch it carried, which
    reaches toward +x."""
    p = Part("post", (0, 0, 0), None, 33)
    p.uv_size = 16.0

    def square(w, d, z, c=1.2):
        return [V(a * w / 2, b * d / 2, z) for a, b in ((1, 1 - 2 * c / d), (1 - 2 * c / w, 1), (-1 + 2 * c / w, 1), (-1, 1 - 2 * c / d), (-1, -1 + 2 * c / d), (-1 + 2 * c / w, -1), (1 - 2 * c / w, -1), (1, -1 + 2 * c / d))]

    p.armor([square(12, 12, 0), square(12, 12, 7), square(9.6, 9.6, 12), square(8.6, 8.6, 40), square(8.6, 8.6, 74), square(11.6, 11.6, 84), square(11.6, 11.6, 92)], "rest", 7, 0.3, 0.2, base="rest_dark", caps=(None, "rest_dark"), calm=0.6, extra=0.1,
            mats={(1, i): "rest_trim" for i in range(8)})
    for y in (-3.4, 3.4):
        p.pipe([V(2, y, 84), V(7, y, 95), V(16, y, 103), V(24, y, 106)], 0.9, "rest_dark", 8)
    for a, b in (((5, 93), (13, 97)), ((12, 99.5), (19, 101))):
        p.beam((a[0], -3.4, a[1]), (b[0], 3.4, b[1]), 0.8, 0.8, "rest_dark", 0.1)
        p.beam((a[0], 3.4, a[1]), (b[0], -3.4, b[1]), 0.8, 0.8, "rest_dark", 0.1)
    # Cables that hang from it.
    for y, x, z in ((-3.4, 15, 102), (3.4, 21, 105)):
        p.pipe([V(x, y, z), V(x + 1, y * 1.3, z - 16), V(x + 0.3, y * 1.7, z - 30)], 0.3, "rest_dark", 6)
    for z in (22, 48, 66):
        block_box(p, 4.0, 4.9, -1.2, 1.2, z, z + 2.0, "rest_lamp", 0.1)
    p.finish()
    return p


def wreck(name, seed, wide, high, long, tower):
    """Half of a ship like the one that still swims, on its side, with its ribs open to one end. Its keel is at the origin, and
    it is as long as the block that stands for it."""
    p = Part(name, (0, 0, 0), None, seed)
    p.uv_size = 16.0
    rng = p.rng
    half = long / 2

    def at(y, k=1.0):
        return oval(y, wide * k, high * k, high * 0.44, 2.6, 16)

    whole = [(-half, 0.5), (-half + 5, 0.8), (-half + 14, 1.0), (half * 0.15, 1.0)]
    p.armor([at(y, k) for y, k in whole], "wreck", 7.0, 0.35, 0.3, base="abyss_dark", caps=("abyss_dark", None), calm=0.4, extra=0.2, mats={i: "abyss_belly" for i in range(2, 7)})
    y = half * 0.15
    while y < half:
        # Each rib is a hoop that has lost a piece of itself.
        gone = rng.randint(0, 15)
        lost = rng.randint(2, 6)
        outer, inner = at(y, 0.99), at(y, 0.88)
        for i in range(16):
            if (i - gone) % 16 < lost:
                continue
            j = (i + 1) % 16
            p.beam(outer[i].lerp(inner[i], 0.5), outer[j].lerp(inner[j], 0.5), 1.1, 0.8, "abyss_dark", 0.1)
        # And some plates still hang on to them.
        for i in range(16):
            if rng.random() < 0.3 - 0.2 * y / half and y + 6 < half:
                a, b = at(y), at(y + 6.2)
                j = (i + 1) % 16
                p.add([a[i], a[j], b[j], b[i], a[i] * 0.985, a[j] * 0.985, b[j] * 0.985, b[i] * 0.985], [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)], "wreck")
        y += 6.2
    for x, z in ((0, 0.9), (wide * 0.34, high * 0.24), (-wide * 0.34, high * 0.24)):
        p.beam((x, half * 0.1, z), (x, half - 1, z), 1.2, 1.2, "abyss_dark", 0.1)
    if tower:
        with p.at((0, -half * 0.3, high * 0.8), rot=(0, 24, 0)):
            p.armor([[V(x * k, y * k, z) for x, y in ((3, -9), (4, -2), (2.6, 8), (-2.6, 8), (-4, -2), (-3, -9))] for z, k in ((0, 1.1), (high * 0.3, 0.9))], "wreck", 6, 0.3, 0.24, base="abyss_dark", caps=(None, "abyss_dark"), calm=0.4, extra=0.2)
    p.finish()
    return p


def scraps():
    """What lies about round them: bent plates, and lengths of pipe."""
    out = []
    for index in range(3):
        p = Part(f"scrap_{index}", (0, 0, 0), None, 50 + index)
        p.uv_size = 10.0
        rng = p.rng
        for _ in range(4):
            a, far = rng.uniform(0, math.tau), rng.uniform(0, 6)
            with p.at((math.cos(a) * far, math.sin(a) * far, rng.uniform(0, 0.8)), rot=(rng.uniform(-26, 26), rng.uniform(-26, 26), rng.uniform(0, 360))):
                w, d = rng.uniform(2, 5), rng.uniform(3, 7)
                p.loft([[V(x, y, 0.15 * k + bend * (x / w) ** 2) for x in (-w, -w * 0.3, w * 0.3, w)] + [V(x, y, 0.15 * k + 0.35 + bend * (x / w) ** 2) for x in (w, w * 0.3, -w * 0.3, -w)] for y, k, bend in ((-d, 0, 1.2), (d, 1, 0.6))], "wreck")
        p.pipe([V(-7, 2, 0.6), V(-1, 3.4, 1.0), V(5, 1.4, 0.5), V(8, -2, 0.9)], 0.6, "abyss_dark", 8)
        p.finish()
        out.append(p)
    return out


def build_parts():
    return [bow(), fore(), aft(), stern(), screw(), mine(), chain(), cradle(), torpedo(), charge(), road_lamp(), dock(), post(),
            wreck("wreck_0", 41, 27, 21, 68, True), wreck("wreck_1", 42, 25, 20, 60, False)] + scraps()
