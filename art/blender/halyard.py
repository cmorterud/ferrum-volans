"""The Halyard: one arm of a space station, four kilometres long, its neck, and the hub and ring that this holds it to.

The simulation collides with blocks, and each section is a few of them. They are read from its source, and every
section is one model that fills its blocks, with its own middle at the origin. The arm's crown lies toward -y
here, which is +z in the game, and the outside of a half is toward +x.

It is made to look light and cared for, so that it hurts to cut it: long pale shells with their corners rounded, drawn
tight over dark machinery, with copper where something carries a load and small rows of windows that tell how large all
of that is. Along its back lies a ridge with a line of light in it. The two halves of the neck end where the blade goes
through, and their ends are hot, which is only seen once they part.
"""

import math
import re
from pathlib import Path

import gravamen as g
from arena import block_box, face_out, out, up
from kit import SLOT, Part, V

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/halyard.rs"
# What the pieces that come from other places are painted with here.
PAINTS = {"grave": "yard", "grave_dark": "yard_dark", "grave_pale": "yard_pale", "grave_trim": "yard_trim", "grave_lit": "yard_lit",
          "grave_hot": "yard_hot", "hull": "yard", "bone": "yard_pale", "hull_dark": "yard_dark", "trim": "yard_trim",
          "beacon_hot": "yard_hot", "keep": "yard", "keep_pale": "yard_pale", "keep_dark": "yard_dark", "keep_trim": "yard_trim",
          "heat": "yard_hot", "liner_dark": "yard_dark", "frame": "yard_dark", "dark": "yard_dark", "lamp": "yard_glow"}
NAMES = {index: name for name, index in SLOT.items()}
# How far the long corners of a half are rounded.
ROUND = 36.0


def sections():
    """The blocks of each section by its name: middle x and y, wide, deep, bottom and top."""
    found = {}
    for name, body in re.findall(r"/// (\w+)\nconst [A-Z_]+: &\[Solid\] = *&\[(.*?)\];", SOURCE.read_text(), re.S):
        numbers = re.findall(r"block\(([^)]*)\)", body)
        found[name] = [(x, -z, w, d, low, high) for x, z, w, d, low, high in
                       ([int(n.replace("_", "")) for n in numbers.split(",")] for numbers in numbers)]
    return found


def finish(p):
    p.m = [SLOT[PAINTS.get(name, name)] for name in (NAMES[m] for m in p.m)]
    p.finish()
    return p


# Shells -----------------------------------------------------------------------------------------

def shell(p, x0, x1, low, high, y0, y1, outside=None, roof=None, paint="yard", ribs=5, steps=3):
    """One half of a hull, from its flat inner side at x0 to its rounded outside at x1. `outside` is a list of
    levels from the bottom for the flat part of that, and `roof` where its top begins."""
    r = ROUND
    arc = [math.radians(90 * i / steps) for i in range(steps + 1)]
    top_ = [V(x1 - r + r * math.sin(a), 0, high - r + r * math.cos(a)) for a in arc]
    foot = [V(x1 - r + r * math.cos(a), 0, low + r - r * math.sin(a)) for a in arc]
    # What is under the plates.
    inner = [V(x0 + 3.6, 0, high - 3), V(x1 - r, 0, high - 3), V(x1 - 13, 0, high - 13), V(x1 - 3, 0, high - r),
             V(x1 - 3, 0, low + r), V(x1 - 13, 0, low + 13), V(x1 - r, 0, low + 3), V(x0 + 3.6, 0, low + 3)]
    p.loft([[q + V(0, y, 0) for q in inner] for y in (y0 + 0.6, y1 - 0.6)], "yard_dark")
    parting(p, y0, y1, low, high)
    long = (y1 - y0) / ribs
    for i in range(ribs):
        a, b = y0 + long * i + 1.6, y0 + long * (i + 1) - 1.6
        shade = paint if i % ribs not in (0, ribs - 1) else "yard_pale"
        for one, two in [*zip(top_, top_[1:]), *zip(foot, foot[1:])]:
            g.strakes(p, [V(two.x, a, two.z), V(two.x, b, two.z), V(one.x, b, one.z), V(one.x, a, one.z)], 30, 34, shade, 0.5, 0.3)
        # The roof and the belly.
        g.strakes(p, [V(x1 - r, a, high - 0.5), V(x1 - r, b, high - 0.5), V(roof or x0, b, high - 0.5), V(roof or x0, a, high - 0.5)], 26, 32, shade, 0.45, 0.3, "yard_dark", 0.12)
        g.strakes(p, [V(x0, a, low + 0.5), V(x0, b, low + 0.5), V(x1 - r, b, low + 0.5), V(x1 - r, a, low + 0.5)], 30, 40, "yard_dark" if i % 2 else shade, 0.45, 0.3)
        # A hoop of copper where two stretches meet.
        if i:
            y = y0 + long * i
            loop = [V(x0, 0, high), *top_, *foot, V(x0, 0, low)]
            p.loft([[q + V(0, y + s, 0) for q in loop] for s in (-1.4, 1.4)], "yard_trim", caps=False)
    if outside:
        with p.at((x1, (y0 + y1) / 2, 0), rot=(0, 0, -90)), p.at((0, -0.2, 0)):
            g.ends(p, (y1 - y0) / 2 - 1, low + r, high - r, outside)
    # Where the next one joins on: frames, and what runs through them.
    for y, turn in ((y1, 0), (y0, 180)):
        with p.at(((x0 + x1) / 2, y, 0), rot=(0, 0, turn)):
            joint(p, (x1 - x0) / 2 - 4, low + 6, high - 6)


def joint(p, half, low, high):
    """The end of a piece of the arm. It is torn open there once it goes."""
    g.torn(p, -half, half, low, high)


def parting(p, y0, y1, low, high):
    """The side where a piece lies against its other half, which nobody sees until they part: its decks, and along the
    top what the blade has left, still molten and run down in tongues."""
    middle, half = (y0 + y1) / 2, (y1 - y0) / 2 - 1
    with p.at((1.2, middle, 0), rot=(0, 0, 90)):
        g.torn(p, -half, half, low + 4, high - 26, "yard_ember", 0.86)
        n = round(half * 2 / 7)
        for i in range(n):
            a, b = -half + half * 2 * i / n, -half + half * 2 * (i + 1) / n
            deep = 22 + 9 * math.sin(i * 0.7) + p.rng.uniform(-10, 18)
            bright = high + 12 + 3 * math.sin(i * 1.1) + p.rng.uniform(-6, 3)
            for z0, z1, paint in ((high - deep, bright, "yard_ember"), (bright, high + 22, "yard_hot")):
                p.add(g.out(a, b, z0, z1, 0.4), [(0, 1, 2, 3)], paint, solid=False)
                g.face_out(p)


def tank(p, a, b, r, paint="yard_pale"):
    """A tank with bands round it, lying from a to b."""
    a, b = V(*a), V(*b)
    long = (b - a).length
    p.lathe(a, b, [(0, r * 0.3, "yard_dark"), (r * 0.18, r * 0.72, paint), (r * 0.5, r, "yard_trim"), (r * 0.5 + 5, r, paint),
                   (long * 0.36, r, "yard"), (long * 0.6, r, paint), (long - r * 0.5 - 5, r, "yard_trim"), (long - r * 0.5, r, paint),
                   (long - r * 0.18, r * 0.72, "yard_dark"), (long, r * 0.3, "yard_dark")], paint, 20)
    for share in (0.2, 0.5, 0.8):
        at = a.lerp(b, share)
        p.lathe(at - (b - a) / long * 1.5, at + (b - a) / long * 1.5, [(0, r + 1.4), (3, r + 1.4)], "yard_dark", 20)


def truss(p, a, b, wide, thick=3.0, every=None, paint="yard_trim"):
    """Four chords from a to b with a lattice between them. It must lie along x, y or z."""
    a, b = V(*a), V(*b)
    way = (b - a).normalized()
    side = V(0, 0, 1) if abs(way.z) < 0.5 else V(1, 0, 0)
    other = way.cross(side)
    h = wide / 2
    chords = [(side * s + other * t) * h for s, t in ((1, 1), (1, -1), (-1, -1), (-1, 1))]
    for c in chords:
        p.beam(a + c, b + c, thick, thick, paint, 0.4)
    long = (b - a).length
    n = max(1, round(long / (every or wide * 1.1)))
    for i in range(n):
        one, two = a + way * (long * i / n), a + way * (long * (i + 1) / n)
        for k in range(4):
            c, d = chords[k], chords[(k + 1) % 4]
            if i % 2:
                c, d = d, c
            p.beam(one + c, two + d, thick * 0.6, thick * 0.6, paint, 0)
            p.beam(one + chords[k], one + chords[(k + 1) % 4], thick * 0.6, thick * 0.6, "yard_dark", 0)


def ridge(p, half, high):
    """The spine along the arm's back, half of it: a low wall with the line of light on top, and what crosses it."""
    y0, y1 = -half, half
    p.loft([[V(2, y, high - 2), V(30, y, high - 2), V(27, y, high + 14), V(17, y, high + 23.4), V(2, y, high + 23.4)] for y in (y0, y1)], "yard_dark")
    n = round((y1 - y0) / 30)
    for i in range(n):
        a, b = y0 + (y1 - y0) * i / n + 0.8, y0 + (y1 - y0) * (i + 1) / n - 0.8
        g.tile(p, [V(29.4, a, high + 1.5), V(29.4, b, high + 1.5), V(27.2, b, high + 13), V(27.2, a, high + 13)], "yard_pale", 0.7, 0.2, 0.25, p.rng.uniform(0.4, 0.6), V(0.98, 0, 0.19))
        g.tile(p, [V(26.6, a, high + 14.6), V(26.6, b, high + 14.6), V(17.4, b, high + 23), V(17.4, a, high + 23)], "yard" if i % 4 else "yard_trim", 0.7, 0.2, 0.25, p.rng.uniform(0.4, 0.6), V(0.67, 0, 0.74))
        block_box(p, 5.4, 16.4, a, b, high + 22, high + 24.6, "yard_dark" if i % 2 else "yard", 0.3)
        if i % 2:
            # Feeders that come out of the deck.
            m = (a + b) / 2
            p.pipe([V(48, m, high - 1), V(47, m, high + 6), V(38, m, high + 9), V(27, m, high + 8)], 2.0, "yard_trim", 8, steps=3)
            block_box(p, 43, 53, m - 5, m + 5, high - 1, high + 2.2, "yard_dark", 0.4)
    # The line itself. The place draws what is cut of it over this.
    block_box(p, 0, 3.4, y0, y1, high + 23, high + 24.3, "yard_glow", 0.05)


def hoop(p, leg, head):
    """An arch over the ridge, half of it. One flies through under it."""
    x, y, w, d, low, high = leg
    hx, _, hw, _, hlow, hhigh = head
    with p.at((0, y, 0)):
        for s in (1, -1):
            p.beam((x, s * (d / 2 - 3), low - 1), (x, s * (d / 2 - 3), high), w * 0.8, 6, "yard_pale", 1.0)
        truss(p, (x, 0, low), (x, 0, high), 11, 2.2, 18)
        p.loft([[V(hx + hw / 2, q, hlow + 4), V(hx + hw / 2 - 5, q, hhigh - 0.3), V(0, q, hhigh - 0.3), V(0, q, hlow + 0.3), V(hx + hw / 2 - 26, q, hlow + 0.3)] for q in (-d / 2, d / 2)], "yard_pale")
        for q in (-d / 2 - 0.2, d / 2 + 0.2):
            block_box(p, 4, 50, q - 0.4, q + 0.4, hlow + 9, hlow + 13, "yard_glow", 0.05)
            block_box(p, 0, 58, q - 0.3, q + 0.3, hhigh - 5, hhigh - 2, "yard_trim", 0.05)
        block_box(p, 0, 40, -4, 4, hlow - 0.4, hlow + 1, "yard_glow", 0.05)
        block_box(p, x - w / 2 - 4, x + w / 2 + 4, -d / 2 - 4, d / 2 + 4, low - 1, low + 2, "yard_trim", 0.6)


def deck(p, x0, x1, half, high):
    """What lies about on the back of the arm. None of it is higher than a mech's knee."""
    rng = p.rng
    n = round(half * 2 / 60)
    for i in range(n):
        y = -half + half * 2 * (i + 0.5) / n
        # Lines of light that run away under whoever flies along here.
        block_box(p, x1 - 5, x1 - 3.4, y - 20, y + 20, high - 0.3, high + 0.4, "yard_glow", 0.05)
        block_box(p, x0 + 7, x0 + 8.2, y - 9, y + 9, high - 0.3, high + 0.35, "yard_lit", 0.05)
    for _ in range(26):
        x, y = rng.uniform(x0 + 18, x1 - 16), rng.uniform(-half + 14, half - 14)
        a, b, tall = rng.uniform(4, 13), rng.uniform(5, 20), rng.uniform(0.8, 2.6)
        block_box(p, x - a / 2, x + a / 2, y - b / 2, y + b / 2, high - 0.4, high + tall, rng.choice(["yard_dark", "yard", "yard_pale", "steel"]), 0.3)
    for x in (x0 + 24, x0 + 28):
        p.cyl((x, -half + 2, high + 1.2), (x, half - 2, high + 1.2), 1.0, "yard_trim", 6, ch=0)


# What a face is covered with, from x0 to x1 and z0 to z1 ----------------------------------------------

def smooth(p, x0, x1, z0, z1):
    g.strakes(p, out(x0, x1, z0, z1, -0.5), 30, 46, "yard", 0.6, 0.3, "yard_pale", 0.2)


def pale(p, x0, x1, z0, z1):
    g.strakes(p, out(x0, x1, z0, z1, -0.5), 40, 62, "yard_pale", 0.6, 0.3, "yard", 0.2)


def band(p, x0, x1, z0, z1):
    g.strakes(p, out(x0, x1, z0, z1, -0.5), z1 - z0, 80, "yard_trim", 0.6, 0.3)


def glow(p, x0, x1, z0, z1):
    g.dark(p, x0, x1, z0, z1)
    block_box(p, x0 + 2, x1 - 2, -0.2, 0.5, (z0 + z1) / 2 - 0.9, (z0 + z1) / 2 + 0.9, "yard_glow", 0.05)


def gallery(p, x0, x1, z0, z1):
    g.windows(p, x0, x1, z0, z1, 6.0, 0.7)


def machines(p, x0, x1, z0, z1):
    with p.at((0, -5, 0)):
        g.works(p, x0, x1, z0, z1, 0.04, 26.0)


QUARTERS = [(26, pale), (12, gallery), (20, smooth), (12, gallery), (9, glow), (40, machines), (12, gallery), (30, pale), (18, gallery), (16, smooth)]
PLAIN = [(34, smooth), (8, band), (46, machines), (9, glow), (50, pale), (12, gallery), (24, smooth)]


# Sections -----------------------------------------------------------------------------------------

def reach(p, blocks):
    main, _, *hoops, tanks = blocks
    x, y, w, d, low, high = main
    shell(p, 0, w, low, high, -d / 2, d / 2, PLAIN, 30)
    ridge(p, d / 2, high)
    deck(p, 30, w - ROUND, d / 2, high)
    for leg, head in zip(hoops[::2], hoops[1::2]):
        hoop(p, leg, head)
    x, y, w, d, low, high = tanks
    r = (high - low) / 4 - 0.5
    # Two rows of tanks in a cradle.
    for i in range(3):
        a, b = -d / 2 + d * i / 3 + 4, -d / 2 + d * (i + 1) / 3 - 4
        for z in (low + r, high - r):
            tank(p, (x - 1, a, z), (x - 1, b, z), r - 1.5, "yard_pale" if (i + (z > 0)) % 2 else "yard")
    for i in range(4):
        q = (-d / 2 + 5) + (d - 10) * i / 3
        for z in (low + 2, (low + high) / 2, high - 2):
            p.beam((x - w / 2 - 2, q, z), (x + w / 2 - 2, q, z), 6, 4, "yard_trim", 0.6)
        p.beam((x + w / 2 - 3, q, low), (x + w / 2 - 3, q, high), 5, 5, "yard_trim", 0.6)
        block_box(p, x + w / 2 - 0.8, x + w / 2 + 0.2, q - 1.4, q + 1.4, -10, 10, "yard_glow", 0.05)


def wing(p, blocks):
    main, _, leg, head, boom, panel = blocks
    x, y, w, d, low, high = main
    shell(p, 0, w, low, high, -d / 2, d / 2, QUARTERS, 30)
    ridge(p, d / 2, high)
    deck(p, 30, w - ROUND, d / 2, high)
    hoop(p, leg, head)
    # The root of the panel turns, and a truss carries it out.
    x, y, w, d, low, high = boom
    block_box(p, x - w / 2 - 2, x + w / 2, -d / 2, d / 2, low, high, "yard_dark", 3.0)
    for s in (1, -1):
        p.cyl((x - 8, s * d * 0.32, 0), (x + 20, s * d * 0.32, 0), high - 1, "yard_trim", 20)
        p.cyl((x - 20, s * d * 0.32, 0), (x + 26, s * d * 0.32, 0), high - 7, "yard_pale", 20)
    with p.at((x + w / 2, 0, 0), rot=(0, 0, -90)):
        g.works(p, -d / 2 + 4, d / 2 - 4, low + 3, high - 3, 0.02)
    x, y, w, d, low, high = panel
    cells(p, x - w / 2, x + w / 2, d / 2, high)


def cells(p, x0, x1, half, high):
    """A panel that drinks sunlight on both sides: dark glass in copper frames, and thin enough to cut."""
    n, m = 7, 4
    for i in range(n):
        a, b = x0 + (x1 - x0) * i / n + 3, x0 + (x1 - x0) * (i + 1) / n - 3
        for j in range(m):
            c, d = -half + 2 * half * j / m + 3, -half + 2 * half * (j + 1) / m - 3
            block_box(p, a, b, c, d, -1.6, 1.6, "yard_dark", 0.05)
            for s in (1, -1):
                for k in range(4):
                    q, r = a + (b - a) * k / 4 + 0.7, a + (b - a) * (k + 1) / 4 - 0.7
                    quad = up(q, r, c + 1, d - 1, 2.2 * s)
                    p.add(quad if s > 0 else list(reversed(quad)), [(0, 1, 2, 3)], "yard_cell", p.rng.uniform(0.3, 0.7), solid=False)
                    side_out(p, s)
    for i in range(n + 1):
        x = x0 + (x1 - x0) * i / n
        x = min(max(x, x0 + 1.5), x1 - 1.5)
        block_box(p, x - 1.5, x + 1.5, -half, half, -3, 3, "yard_trim", 0.3)
    for j in range(m + 1):
        y = min(max(-half + 2 * half * j / m, -half + 1.5), half - 1.5)
        block_box(p, x0, x1, y - 1.5, y + 1.5, -high + 0.2, high - 0.2, "yard_trim" if j in (0, m) else "yard", 0.3)
    # The mast down its middle.
    p.cyl((x0 - 6, 0, 0), (x1 - 4, 0, 0), high + 0.0, "yard_pale", 14, r2=3.0)
    for s in (1, -1):
        block_box(p, x1 - 3, x1, s * (half - 6) - 3, s * (half - 6) + 3, -3.4, 3.4, "yard_glow", 0.2)


def side_out(p, s):
    """Turns the last face to look up or down."""
    f = p.f[-1]
    a, b, c = (p.v[i] for i in f[:3])
    if (b - a).cross(c - a).z * s < 0:
        p.f[-1] = tuple(reversed(f))


def yard(p, blocks):
    main, over, under, stern, bow, _, leg, head, foot, tower = blocks
    x, y, w, d, low, high = main
    inner = w + over[2]
    # Behind the dock is a flat wall, over and under it the shell goes on.
    p.loft([[V(3.6, q, high - 3), V(w, q, high - 3), V(w, q, low + 3), V(3.6, q, low + 3)] for q in (-d / 2 + 0.6, d / 2 - 0.6)], "yard_dark")
    parting(p, -d / 2, d / 2, low, high)
    r = ROUND
    for i in range(5):
        a, b = -d / 2 + d * i / 5 + 1.6, -d / 2 + d * (i + 1) / 5 - 1.6
        shade = "yard_pale" if i in (0, 4) else "yard"
        for s, z in ((1, high), (-1, low)):
            arc = [V(inner - r + r * math.sin(t), 0, z - s * (r - r * math.cos(t))) for t in (math.radians(30 * k) for k in range(4))]
            for one, two in zip(arc, arc[1:]):
                quad = [V(two.x, a, two.z), V(two.x, b, two.z), V(one.x, b, one.z), V(one.x, a, one.z)]
                g.strakes(p, quad if s > 0 else list(reversed(quad)), 30, 34, shade, 0.5, 0.3)
            flat = [V(inner - r, a, z - s * 0.5), V(inner - r, b, z - s * 0.5), V(30, b, z - s * 0.5), V(30, a, z - s * 0.5)]
            g.strakes(p, flat if s > 0 else list(reversed(flat)), 26, 32, shade, 0.45, 0.3, "yard_dark", 0.12)
    for x, y, w_, d_, a, b in (over, under):
        block_box(p, x - w_ / 2, x + w_ / 2 - 6, -d_ / 2 + 0.6, d_ / 2 - 0.6, a + 0.4, b - 12 if b > 0 else b - 0.4, "yard_dark", 0.4) if b > 0 else block_box(p, x - w_ / 2, x + w_ / 2 - 6, -d_ / 2 + 0.6, d_ / 2 - 0.6, a + 12, b - 0.4, "yard_dark", 0.4)
        with p.at((x + w_ / 2, 0, 0), rot=(0, 0, -90)):
            z0, z1 = (a, b - r) if b > 0 else (a + r, b)
            band(p, -d_ / 2 + 1, d_ / 2 - 1, z0 + 0.5, z1 - 0.5)
    for x, y, w_, d_, a, b in (stern, bow):
        with p.at((x + w_ / 2, y, 0), rot=(0, 0, -90)):
            g.ends(p, d_ / 2 - 1, a, b, [(20, pale), (12, gallery), (30, smooth), (12, gallery), (20, pale)])
        for turn in (0, 180):
            with p.at((x, y, 0), rot=(0, 0, turn)), p.at((0, d_ / 2, 0)):
                g.plates(p, -w_ / 2 + 1, w_ / 2 - 1, a, b, "grave", 20, 30)
    # The dock: a lit wall, cranes, and something half built that lies in it.
    a, b = bow[1] + bow[3] / 2 if bow[1] < 0 else stern[1] + stern[3] / 2, stern[1] - stern[3] / 2 if stern[1] > 0 else bow[1] - bow[3] / 2
    with p.at((w, 0, 0), rot=(0, 0, -90)):
        g.ends(p, d / 2 - 52, over[4] * -1, over[4], [(14, machines), (12, gallery), (60, smooth), (12, gallery), (20, machines), (12, glow)])
    for i in range(7):
        q = -150 + 50 * i
        p.beam((w + 2, q, -78), (w + 2, q, 78), 5, 5, "yard_trim", 0.5)
        block_box(p, w + 4, w + 44, q - 1.5, q + 1.5, 76, 79.4, "yard_glow", 0.1)
    for q in (-90, 40, 120):
        p.beam((w + 4, q, 66), (w + 46, q, 66), 6, 7, "yard_trim", 0.6)
        p.beam((w + 38, q, 64), (w + 38, q, p.rng.uniform(10, 40)), 2, 2, "steel", 0.2)
    ship(p, w + 25, -10, -34)
    with p.at((w / 2, 0, 0)):
        for turn, at in ((0, d / 2), (180, -d / 2)):
            with p.at((0, at, 0), rot=(0, 0, turn)):
                joint(p, w / 2 - 4, low + 6, high - 6)
    ridge(p, d / 2, high)
    deck(p, 30, 108, d / 2, high)
    hoop(p, leg, head)
    house(p, foot, [(9, g.dark), (14, gallery), (24, pale), (14, gallery), (10, glow), (28, smooth), (14, gallery)])
    house(p, tower, [(6, band), (16, gallery), (8, pale), (16, gallery), (8, band)])
    x, y, w_, d_, a, b = tower
    p.cyl((x, y, b - 1), (x, y, b + 60), 2.2, "yard_pale", 8, r2=0.7)
    block_box(p, x - 1.6, x + 1.6, y - 1.6, y + 1.6, b + 60, b + 63, "warning", 0.2)
    dish(p, (x - 4, y - 18, b), 13)


def ship(p, x, y, z):
    """A freighter under repair: ribs at one end, plates at the other."""
    ring = lambda q, k: [V(x + 17 * k * math.cos(t), q, z + 24 * k * math.sin(t)) for t in (math.tau * i / 10 for i in range(10))]
    p.loft([ring(y - 60, 0.5), ring(y - 40, 0.95), ring(y + 26, 1.0)], "yard_pale")
    p.loft([ring(y + 26, 0.8), ring(y + 104, 0.72)], "yard_dark")
    for i in range(7):
        q = y + 34 + 11 * i
        p.loft([ring(q, 1.0), ring(q + 2.4, 1.0)], "yard_trim")
    p.nozzle((x, y + 104, z), (0, 1, 0), 13, 16, 12, glow=False)


def dish(p, at, r):
    """An antenna that looks up and out."""
    x, y, z = at
    p.cyl((x, y, z - 1), (x, y, z + r * 0.9), r * 0.12, "yard_dark", 8)
    with p.at((x, y, z + r), rot=(-50, 0, -30)):
        p.lathe((0, 0, 0), (0, 0, r * 0.5), [(0, r * 0.2, "yard_dark"), (r * 0.12, r * 0.6, "yard_pale"), (r * 0.45, r, "yard_pale"), (r * 0.47, r * 0.96, "yard"), (r * 0.18, r * 0.5, "yard")], "yard_pale", 18)
        p.cyl((0, 0, r * 0.1), (0, 0, r * 0.8), r * 0.04, "yard_trim", 6)


def house(p, block, levels):
    x, y, w, d, low, high = block
    with p.at((x, y, 0)):
        block_box(p, -w / 2 + 3, w / 2 - 3, -d / 2 + 3, d / 2 - 3, low - 1, high - 1, "yard_dark", 0.3)
        for turn, far, wide in ((0, d / 2, w), (180, d / 2, w), (90, w / 2, d), (270, w / 2, d)):
            with p.at(rot=(0, 0, turn)), p.at((0, far - 0.6, 0)):
                g.ends(p, wide / 2 - 0.6, low, high - 1, levels)
        g.strakes(p, up(-w / 2 + 0.6, w / 2 - 0.6, -d / 2 + 0.6, d / 2 - 0.6, high - 0.5), 14, 18, "yard", 0.45, 0.3, "yard_dark", 0.3)


def crown(p, blocks):
    main, _, *lips = blocks
    x, y, w, d, low, high = main
    y0, y1 = y - d / 2, y + d / 2
    shell(p, 0, w, low, high, y0, y1, [(20, pale), (12, gallery), (24, smooth), (12, gallery), (8, band), (12, gallery), (24, pale), (12, gallery), (16, smooth)], 30, "yard_pale", 4)
    with p.at((0, y, 0)):
        ridge(p, d / 2, high)
        deck(p, 30, w - ROUND, d / 2, high)
    # Its face: a round port in a frame, half of it, with rings of light going in.
    for i, (r, paint) in enumerate(((104, "yard_trim"), (92, "yard_pale"), (78, "yard_dark"), (64, "yard_pale"))):
        arc = [math.radians(-90 + 180 * k / 14) for k in range(15)]
        for a, b in zip(arc, arc[1:]):
            q = y0 - 1 - i * 1.5
            ring = lambda k: [V(k * math.cos(a), q, k * math.sin(a)), V(k * math.cos(b), q, k * math.sin(b))]
            big, small = ring(r), ring(r - 11)
            p.add([*big, *reversed(small)], [(0, 1, 2, 3)], paint, 0.5, solid=False)
            toward(p, V(0, -1, 0))
            if i == 2:
                big, small = ring(r - 3), ring(r - 6)
                p.add([v - V(0, 0.5, 0) for v in (*big, *reversed(small))], [(0, 1, 2, 3)], "yard_glow", 0.5, solid=False)
                toward(p, V(0, -1, 0))
    for block in lips:
        x, y, w, d, low, high = block
        with p.at((x, y, 0)):
            block_box(p, -w / 2 + 3, w / 2 - 3, -d / 2 + 3, d / 2 - 3, low + 1, high - 1, "yard_dark", 3)
            for turn, far, wide in ((0, d / 2, w), (180, d / 2, w), (270, w / 2, d)):
                with p.at(rot=(0, 0, turn)), p.at((0, far - 0.5, 0)):
                    g.ends(p, wide / 2 - 0.5, low + 1, high - 1, [(10, band), (22, pale), (12, gallery), (22, smooth), (8, glow)])
            for z, s in ((high, 1), (low, -1)):
                quad = up(-w / 2 + 1, w / 2 - 1, -d / 2 + 1, d / 2 - 1, z - s * 0.5)
                g.strakes(p, quad if s > 0 else list(reversed(quad)), 20, 26, "yard_pale", 0.5, 0.3, "yard_trim", 0.15)


def toward(p, way):
    """Turns the last face to look this way."""
    f = p.f[-1]
    a, b, c = (p.v[i] for i in f[:3])
    if (b - a).cross(c - a).dot(way) < 0:
        p.f[-1] = tuple(reversed(f))


def collar(p, blocks):
    """What the arm hangs on: a frame round the neck, with sockets for the four webs in its other side."""
    big, small = blocks
    x, y, w, d, low, high = big
    cut = 90
    ring = lambda q, k: [V(sx * (w / 2 - k - (cut if e else 0)), q, sz * (high - k - (0 if e else cut))) for sx, sz, order in ((1, 1, (1, 0)), (1, -1, (0, 1)), (-1, -1, (1, 0)), (-1, 1, (0, 1))) for e in order]
    a, b = y - d / 2, y + d / 2
    p.armor([ring(q, k) for q, k in ((a, 14), (a + 16, 1), (b - 16, 1), (b, 14))], "yard_pale", 44, 0.8, 0.4, calm=0.7, extra=0.1, caps=(None, None))
    for q in (a + 22, b - 22):
        rings = [ring(q + s, -0.2) for s in (-3, 3)]
        p.loft(rings, "yard_trim", caps=False)
    for q, turn in ((a, 180), (b, 0)):
        with p.at((0, q, 0), rot=(0, 0, turn)):
            for z0, z1, half in ((-high + 15, -high + cut, w / 2 - cut - 8), (-high + cut, high - cut, w / 2 - 15), (high - cut, high - 15, w / 2 - cut - 8)):
                g.slabs(p, -half, half, z0, z1, 120, "yard", "yard_pale", 0.05, 7, 7)
    # Lights where the webs go in.
    for sx, sz in ((1, 0), (-1, 0)):
        block_box(p, sx * 306 - 3, sx * 306 + 3, b - 0.5, b + 1.2, -150, 150, "yard_glow", 0.2)
    x, y, w, d, low, high = small
    p.armor([rect(w, high - low, q, 60, k) for q, k in ((y - d / 2, 0), (y + d / 2, 0))], "yard", 50, 0.8, 0.4, calm=0.7, extra=0.1, caps=(None, None))


def rect(w, h, y, cut, k):
    a, b = w / 2 - k, h / 2 - k
    return [V(a - cut, y, b), V(a, y, b - cut), V(a, y, cut - b), V(a - cut, y, -b), V(cut - a, y, -b), V(-a, y, cut - b), V(-a, y, b - cut), V(cut - a, y, b)]


def web(p, blocks):
    """One of the four that hold the neck, half as long as the gap that it goes over. Its +y end is where it is cut
    through; what is seen of it once it is."""
    (x, y, w, d, low, high), = blocks
    block_box(p, -w / 2 + 2, w / 2 - 2, -d / 2, d / 2 - 3, low + 2, high - 2, "yard_dark", 1)
    for s in (1, -1):
        for i in range(4):
            a, b = -w / 2 + w * i / 4 + 4, -w / 2 + w * (i + 1) / 4 - 4
            quad = up(a, b, -d / 2 + 4, d / 2 - 34, high - 2.4)
            quad = quad if s > 0 else [V(q.x, q.y, -q.z) for q in reversed(quad)]
            g.strakes(p, quad, 40, 60, "yard" if i % 2 else "yard_pale", 1.6, 0.5, "yard_trim", 0.12)
        # A band of copper, and the light along the line that has to be cut.
        g.strakes(p, [V(q.x, q.y, s * (high - 2.2)) for q in (up(-w / 2 + 2, w / 2 - 2, d / 2 - 30, d / 2 - 12, 0) if s > 0 else reversed(up(-w / 2 + 2, w / 2 - 2, d / 2 - 30, d / 2 - 12, 0)))], 18, 60, "yard_trim", 1.6, 0.4)
        for i in range(5):
            x = -w / 2 + w * i / 4
            x = min(max(x, -w / 2 + 4), w / 2 - 4)
            block_box(p, x - 3.6, x + 3.6, -d / 2, d / 2 - 4, *sorted((s * (high - 3), s * high)), "yard_trim", 0.4)
        for i in range(12):
            x = -w / 2 + w * (i + 0.5) / 12
            block_box(p, x - 13, x + 13, d / 2 - 7, d / 2 - 5, *sorted((s * (high - 2), s * (high - 0.2))), "warning", 0.05)
    # Edges along its sides.
    for sx in (1, -1):
        block_box(p, *sorted((sx * w / 2, sx * (w / 2 - 6))), -d / 2, d / 2 - 2, low + 1, high - 1, "yard_pale", 1.4)
    with p.at((0, d / 2 - 0.4, 0)):
        g.torn(p, -w / 2 + 1, w / 2 - 1, low + 1, high - 1, "yard_ember", 0.7)
        # What the blade went through first is the hottest.
        for z0, z1 in ((low + 0.6, low + 5), (high - 5, high - 0.6)):
            p.add(g.out(-w / 2 + 1, w / 2 - 1, z0, z1, 0.9), [(0, 1, 2, 3)], "yard_hot", solid=False)
            g.face_out(p)


def cheek(p, blocks):
    """The same, standing up."""
    (x, y, w, d, low, high), = blocks
    with p.at(rot=(0, 90, 0)):
        web(p, [(0, 0, high - low, d, -w // 2, w // 2)])


def trunk(p, blocks):
    """All the lines that go through the neck."""
    (x, y, w, d, low, high), = blocks
    for i in range(7):
        t = math.tau * i / 6
        at = V(0, 0, 0) if i == 6 else V(math.cos(t), 0, math.sin(t)) * 32
        p.cyl(at - V(0, d / 2, 0), at + V(0, d / 2, 0), 15, ["yard_trim", "yard_dark", "yard"][i % 3], 12, ch=0)
    for i in range(9):
        y = -d / 2 + d * (i + 0.5) / 9
        p.lathe((0, y - 4, 0), (0, y + 4, 0), [(0, 50), (8, 50)], "yard_dark", 16)


def hub(p, blocks):
    wide, up_, down, top, foot = blocks
    x, y, w, d, low, high = wide
    x, y, w2, _, _, high2 = up_
    # Twelve sides, near enough round.
    def ring(q, k):
        half = [V(w2 / 2, q, high2), V(w / 2, q, high), V(w / 2, q, low), V(w2 / 2, q, -high2), V(-w2 / 2, q, -high2), V(-w / 2, q, low), V(-w / 2, q, high), V(-w2 / 2, q, high2)]
        return [v * k + V(0, q * (1 - k), 0) for v in half]
    stretches = [(-650, -420, "yard_pale"), (-420, -360, None), (-360, -60, "yard"), (-60, 60, None), (60, 360, "yard"), (360, 420, None), (420, 650, "yard_pale")]
    p.loft([ring(q, 0.965) for q in (-649, 649)], "yard_dark")
    for a, b, paint in stretches:
        if paint:
            p.armor([ring(q, 1.0) for q in (a, (a + b) / 2, b)], paint, 58, 0.8, 0.4, calm=0.7, extra=0.1, caps=(None, None))
            for q in (a + 3, b - 3):
                p.loft([ring(q + s, 1.004) for s in (-3, 3)], "yard_trim", caps=False)
        else:
            for s in (1, -1):
                with p.at((s * w / 2, (a + b) / 2, 0), rot=(0, 0, -90 * s)):
                    g.ends(p, (b - a) / 2, low + 10, high - 10, [(20, machines), (14, gallery), (14, gallery), (30, smooth), (14, gallery), (10, glow), (14, gallery), (30, smooth), (14, gallery), (14, gallery), (20, machines)])
    for q, turn in ((-650, 180), (650, 0)):
        with p.at((0, q, 0), rot=(0, 0, turn)):
            g.slabs(p, -w / 2 + 20, w / 2 - 20, low + 10, high - 10, 150, "yard", "yard_pale", 0.05, 9, 8)
    house(p, top, [(12, band), (16, gallery), (24, pale), (16, gallery), (16, gallery), (10, glow), (30, smooth), (16, gallery)])
    house(p, foot, [(20, smooth), (16, gallery), (30, pale), (16, gallery), (20, g.dark)])
    for x, y, r in ((-60, 180, 34), (70, -40, 26), (50, 200, 20)):
        dish(p, (x, y + top[1] - 80, top[5]), r)


def rim(p, blocks):
    """A twentieth of the ring that people live in. Its outside is up."""
    (x, y, w, d, low, high), = blocks
    block_box(p, -w / 2 + 1, w / 2 - 1, -d / 2 + 3, d / 2 - 3, low + 3, high - 3, "yard_dark", 1)
    for turn in (0, 180):
        with p.at(rot=(0, 0, turn)), p.at((0, d / 2 - 0.4, 0)):
            g.ends(p, w / 2 - 4, low + 6, high - 6, [(12, band), (22, pale), (14, gallery), (14, gallery), (8, glow), (14, gallery), (14, gallery), (22, smooth)])
    for z, s in ((high, 1), (low, -1)):
        for i in range(4):
            a, b = -w / 2 + w * i / 4 + 3, -w / 2 + w * (i + 1) / 4 - 3
            quad = up(a, b, -d / 2 + 4, d / 2 - 4, z - s * 0.5)
            g.strakes(p, quad if s > 0 else list(reversed(quad)), 40, 50, "yard_pale" if s > 0 else "yard", 0.6, 0.4, "yard_trim" if s > 0 else "yard_dark", 0.15)
    # Roofs of glass over gardens, on the side that is down for those who live there.
    for i in range(4):
        x = -w / 2 + w * (i + 0.5) / 4
        block_box(p, x - 34, x + 34, -50, 50, low - 2.4, low + 1, "yard_trim", 1)
        block_box(p, x - 31, x + 31, -47, 47, low - 3, low + 1, "yard_lit" if i % 3 else "yard_cell", 0.2)
    for sx in (1, -1):
        block_box(p, *sorted((sx * w / 2, sx * (w / 2 - 7))), -d / 2, d / 2, low, high, "yard_trim", 2)


def spoke(p, blocks):
    (x, y, w, d, low, high), = blocks
    truss(p, (0, 0, low), (0, 0, high), w - 6, 6, 74)
    p.cyl((0, 0, low), (0, 0, high), 21, "yard_pale", 14, ch=0)
    for i in range(9):
        z = low + (high - low) * (i + 0.5) / 9
        p.lathe((0, 0, z - 9), (0, 0, z + 9), [(0, 22), (4, 25), (14, 25), (18, 22)], "yard" if i % 2 else "yard_trim", 14)
        for s in (1, -1):
            block_box(p, -1.2, 1.2, *sorted((s * 24, s * 25.8)), z - 5, z + 5, "yard_glow", 0.1)
    for z in (low + 14, high - 14):
        block_box(p, -w / 2, w / 2, -d / 2, d / 2, z - 14, z + 14, "yard", 6)


def section(name, blocks):
    p = Part(name, (0, 0, 0), None, 0)
    p.uv_size = 48.0
    globals()[name](p, blocks)
    return finish(p)


def buoy():
    """What marks the way in: a lamp on a mast."""
    p = Part("buoy", (0, 0, 0), None, 3)
    p.uv_size = 6.0
    p.cyl((0, 0, 0), (0, 0, 20), 0.8, "yard_trim", 8, r2=0.5)
    p.box((0, 0, 2.4), (3.6, 3.6, 4), "yard_pale", 0.6)
    p.cyl((0, 0, 20), (0, 0, 24), 1.5, "warning", 10)
    for s in (1, -1):
        p.box((s * 2.4, 0, 12), (3.4, 0.4, 5), "yard_cell", 0.05)
    return finish(p)


def build_parts():
    import cape
    parts = [section(name, blocks) for name, blocks in sections().items()]
    guns = [cape.gun_base(), cape.head("needle", cape.needle), cape.head("scythe", cape.scythe), cape.head("rake", cape.rake)]
    return parts + [finish(gun) for gun in guns] + [buoy()]


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        total += part.tris()
        low = [min(v[k] for v in part.v) for k in range(3)]
        high = [max(v[k] for v in part.v) for k in range(3)]
        print(f"{part.name:12} {part.tris():7}", *(f"{a:.0f}..{b:.0f}" for a, b in zip(low, high)))
    print("total", total)
