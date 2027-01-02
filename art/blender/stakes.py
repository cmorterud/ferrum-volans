"""What a big battle is fought over: the relays, and the siege gun that they call down.

Every foot is at the origin, and +y here is -z in the game, which is where a gun points. The simulation has them in
crates/mech-sim/src/contest.rs: a mech walks over a relay, and round a gun and its cells. Whatever is painted `stake_light`
shines in the color of the side that has it.
"""

import math

from arena import block_box
from kit import Part, V
from tether import CALM, octagon

LIGHT = "stake_light"


def new(name, seed, uv=12.0):
    p = Part(name, (0, 0, 0), None, seed)
    p.uv_size = uv
    return p


def relay_foot():
    """What a relay hangs over: a plate in the ground, low enough to walk across, with eight lamps that look inward."""
    p = new("relay_foot", 1)
    p.lathe((0, 0, -2), (0, 0, 0), [(0, 4.2, "hull_dark"), (2.15, 4.2, "hull_dark"), (2.4, 3.9, "hull_dark"), (2.45, 2.6, "trim"), (2.3, 2.2, LIGHT), (2.3, 0.1, LIGHT)], "hull_dark", 32)
    for i in range(8):
        with p.at(rot=(0, 0, 45 * i + 22.5)):
            half = lambda r: r * math.tan(math.pi / 8) - 0.35
            p.plate([V(-half(5), 5, 0.2), V(half(5), 5, 0.2), V(half(11.4), 11.4, 0.05), V(-half(11.4), 11.4, 0.05)][::-1], "bone" if i % 2 else "hull", 0.3, 0.1, 0.12, sink=1.5, n=V(0, 0, 1))
            block_box(p, -1.9, 1.9, 9.3, 10.2, 0.2, 0.62, LIGHT, 0.05)
            block_box(p, -0.5, 0.5, 5.6, 8.6, 0.2, 0.58, "recess", 0.05)
            # What holds it down.
            p.beam((half(11.4) + 0.3, 10.2, 0.1), (half(11.4) + 0.9, 13.0, -0.9), 1.1, 1.3, "hull_dark", 0.2, up=(0, 0, 1))
    p.finish()
    return p


def relay_head():
    """What hangs in the air over it, about its own middle: a spindle with a lamp all round, and three long vanes that hang
    from it like the arms of something in the sea."""
    p = new("relay_head", 2)
    p.lathe((0, 0, -6), (0, 0, 7), [
        (0, 0.2, "steel"), (2.0, 0.9, "steel"), (4.2, 2.1, "hull_dark"), (4.5, 2.9, "bone"), (5.6, 3.3, "bone"), (5.7, 2.7, LIGHT), (7.1, 2.7, LIGHT),
        (7.2, 3.3, "bone"), (8.4, 2.9, "bone"), (8.7, 2.0, "trim"), (9.3, 1.8, "hull_dark"), (11.2, 0.7, "steel"), (13.0, 0.12, "steel")], "bone", 24)
    for i in range(3):
        with p.at(rot=(0, 0, 120 * i)):
            # It goes out, and then a long way down.
            line = [(3.0, 1.4, 1.5), (5.0, 1.7, 2.1), (6.5, 0.2, 2.2), (6.9, -3.4, 1.9), (6.1, -7.4, 1.3), (4.6, -11.0, 0.5)]
            rings = [[V(s * w / 2, r + d, z) for s, d in ((-1, -0.35), (1, -0.35), (0.55, 0.45), (-0.55, 0.45))] for r, z, w in line]
            p.loft(rings, "hull")
            for (r0, z0, _), (r1, z1, _) in zip(line[1:4], line[2:5]):
                p.beam((0, r0 + 0.5, z0 - 0.2), (0, r1 + 0.5, z1 + 0.2), 0.42, 0.3, LIGHT, 0.04, up=(1, 0, 0))
            p.cyl((-0.9, 3.1, 1.4), (0.9, 3.1, 1.4), 0.75, "steel", 12)
    p.finish()
    return p


def siege_mount():
    """What the gun stands on. It comes down from orbit on this, so it has claws, and no wheels."""
    p = new("siege_mount", 3, 16.0)
    p.armor([octagon(13, 13, 3.4, 2), octagon(14.5, 14.5, 3.8, 5), octagon(14, 14, 3.8, 9), octagon(10, 10, 2.8, 13)], "hull", 6, 0.35, 0.25, **CALM,
            caps=("hull_dark", "hull_dark"), mats={0: "hull_dark", 2: "bone"})
    p.lathe((0, 0, 12.6), (0, 0, 19), [(0, 5.2, "hull_dark"), (0.8, 5.2, "trim"), (1.5, 5.2, "hull_dark"), (1.6, 4.5, LIGHT), (2.3, 4.5, LIGHT), (2.4, 5.0, "hull"), (4.6, 4.6, "hull"), (6.4, 3.0, "hull_dark")], "hull", 28)
    for i in range(3):
        # Between the cells, which stand ahead and to both sides behind.
        with p.at(rot=(0, 0, 120 * i + 60)):
            p.armor([[V(3.2, 5, 5.5), V(-3.2, 5, 5.5), V(-3.2, 5, 11), V(3.2, 5, 11)], [V(2.9, 12, 9), V(-2.9, 12, 9), V(-2.5, 11.6, 13.4), V(2.5, 11.6, 13.4)], [V(2.3, 17.5, 5.5), V(-2.3, 17.5, 5.5), V(-1.9, 19.5, 8.4), V(1.9, 19.5, 8.4)]],
                    "bone", 4, 0.3, 0.2, **CALM, caps=("hull_dark", "hull_dark"), mats={1: "hull"})
            p.loft([[V(s * w, y + d, z) for s, d in ((-1, -1.1), (1, -1.1), (1, 1.1), (-1, 1.1))] for w, y, z in ((1.9, 18.4, 7.6), (1.7, 20.4, 3.0), (0.5, 19.0, -2.5))], "hull_dark")
            p.piston((0, 7.2, 4.0), (0, 17.4, 6.0), 0.75)
            block_box(p, -1.5, 1.5, 13.4, 16.0, 11.1, 11.9, LIGHT, 0.05)
        # And the lines that a cell feeds it by.
        with p.at(rot=(0, 0, 120 * i)):
            for s in (-1, 1):
                p.pipe([V(s * 1.5, 6.4, 7.4), V(s * 1.7, 9.0, 10.6), V(s * 1.4, 12.2, 11.0), V(s * 1.0, 14.2, 9.6)], 0.5, "steel", 8, ribs=1)
            block_box(p, -2.6, 2.6, 6.2, 7.5, 5.6, 9.0, "hull_dark", 0.25)
    # The yoke, which the barrel turns in.
    for s in (1, -1):
        p.armor([[V(s * 6.2, 3.6, 16), V(s * 6.2, -3.6, 16), V(s * 3.9, -3.6, 16), V(s * 3.9, 3.6, 16)], [V(s * 6.6, 3.9, 21), V(s * 6.6, -3.9, 21), V(s * 4.1, -3.9, 21), V(s * 4.1, 3.9, 21)], [V(s * 6.0, 2.2, 27.5), V(s * 6.0, -2.2, 27.5), V(s * 4.1, -2.2, 27.5), V(s * 4.1, 2.2, 27.5)]],
                "hull", 4, 0.3, 0.2, **CALM, caps=(None, "trim"), mats={1: "bone"})
        p.cyl((s * 3.9, 0, 24), (s * 7.5, 0, 24), 2.1, "steel", 18)
    p.finish()
    return p


def siege_barrel():
    """It points along +y from what it turns on. The hoops that light up one after another as it takes aim are drawn in the
    game, between those that are here."""
    p = new("siege_barrel", 4, 16.0)
    p.armor([[V(3.4, -9, -2.6), V(3.4, -9, 2.6), V(-3.4, -9, 2.6), V(-3.4, -9, -2.6)], [V(3.7, -6, -3.3), V(3.7, -6, 3.5), V(-3.7, -6, 3.5), V(-3.7, -6, -3.3)], [V(3.7, 5, -3.3), V(3.7, 5, 3.5), V(-3.7, 5, 3.5), V(-3.7, 5, -3.3)], [V(2.6, 9, -2.4), V(2.6, 9, 2.6), V(-2.6, 9, 2.6), V(-2.6, 9, -2.4)]],
            "bone", 4, 0.3, 0.22, **CALM, caps=("hull_dark", "hull_dark"), mats={0: "hull_dark", 2: "trim"})
    block_box(p, -1.6, 1.6, -9.5, -8.8, -1.4, 1.4, LIGHT, 0.05)
    for s in (1, -1):
        block_box(p, s * 3.75 - 0.3, s * 3.75 + 0.3, -4.5, 3.6, 0.8, 1.9, LIGHT, 0.05)
    p.lathe((0, 7, 0), (0, 47, 0), [(0, 2.1, "hull_dark"), (31, 1.7, "hull_dark"), (31.2, 2.5, "trim"), (33.4, 2.5, "trim"), (33.6, 2.9, "hull"), (39, 2.5, "hull"), (40, 1.9, "steel"), (40, 1.3, "recess"), (34, 1.1, "recess")], "hull_dark", 22)
    for i in range(6):
        y = 11.5 + i * 4.6
        p.lathe((0, y, 0), (0, y + 1.5, 0), [(0, 1.9, "steel"), (0, 3.0, "hull"), (1.5, 2.9, "hull"), (1.5, 1.9, "steel")], "hull", 22, closed=True)
    # Two rails hold it straight.
    for s in (1, -1):
        p.beam((s * 2.7, 6, -1.7), (s * 2.2, 39, -1.3), 0.7, 1.0, "bone", 0.12, up=(0, 0, 1))
    p.beam((0, 6, 3.0), (0, 30, 2.7), 1.4, 0.8, "hull", 0.15, up=(0, 0, 1))
    p.finish()
    return p


def siege_cell():
    """What it draws on, and what has to be broken: a light in a cage, 11 m high."""
    p = new("siege_cell", 5)
    p.lathe((0, 0, 1.6), (0, 0, 9.2), [(0, 2.3, LIGHT), (1.2, 2.9, LIGHT), (3.8, 3.1, LIGHT), (6.4, 2.9, LIGHT), (7.6, 2.3, LIGHT)], LIGHT, 20)
    p.lathe((0, 0, 8.6), (0, 0, 11), [(0, 2.4, "hull_dark"), (0.1, 4.2, "trim"), (0.9, 4.3, "bone"), (1.6, 3.3, "bone"), (2.4, 1.2, "steel")], "bone", 24)
    for i in range(4):
        with p.at(rot=(0, 0, 90 * i + 45)):
            p.beam((0, 3.9, 0.8), (0, 3.7, 9.2), 1.2, 0.9, "hull_dark", 0.16)
            p.beam((0, 3.5, 5.0), (0, 4.6, 5.0), 1.9, 1.6, "trim", 0.16, up=(0, 0, 1))
    p.finish()
    return p


def siege_cell_foot():
    """What is left standing of it."""
    p = new("siege_cell_foot", 6)
    p.lathe((0, 0, -1), (0, 0, 1.8), [(0, 5.0, "hull_dark"), (1.9, 5.0, "hull_dark"), (2.3, 4.5, "bone"), (2.7, 3.4, "hull_dark"), (2.8, 0.1, "recess")], "hull_dark", 24)
    for i in range(4):
        with p.at(rot=(0, 0, 90 * i + 45)):
            block_box(p, -1.3, 1.3, 4.1, 6.2, -0.8, 1.5, "hull", 0.25)
            p.beam((0, 3.9, 1.2), (0.3 - 0.2 * i, 4.2, 2.4 + 0.5 * (i % 3)), 1.1, 0.8, "recess", 0.1)
    p.finish()
    return p


def build_parts():
    return [relay_foot(), relay_head(), siege_mount(), siege_barrel(), siege_cell(), siege_cell_foot()]
