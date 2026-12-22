"""Landmarks for places that are only ideas so far. The viewer draws them; the game has none of it.

Everything else in those pictures is made of the colony's and the arena's models.
"""

import math

import arena
from arena import block_box, out, up
from kit import Part, V, rect_ring


def octagon(r, z):
    return rect_ring(2 * r, 2 * r, r, -r, r * 0.58, z)


def anchor():
    """Where the cable meets the ground: a stepped drum 600 m across with a ring of buttresses."""
    p = Part("anchor", (0, 0, 0), None, 1)
    p.uv_size = 64.0
    for k, (r0, r1, z0, z1) in enumerate([(300, 280, -10, 70), (225, 205, 65, 160), (150, 125, 155, 300), (92, 70, 295, 520), (52, 40, 515, 800)]):
        p.armor([octagon(r0, z0), octagon(r1, z1 - 12), octagon(r1 * 0.95, z1)], "hull" if k % 2 else "hull_dark", 46, 2.2, 1.4, calm=0.55, extra=0.16, caps=(None, "hull_dark"),
                mats={i: "lit" for i in ((0, 2, 4, 6) if k in (1, 2) else ())})
        p.lathe((0, 0, z1 - 16), (0, 0, z1 - 4), [(0, r1 * 1.0, "trim"), (2, r1 * 1.06, "trim"), (10, r1 * 1.06, "hull_dark"), (12, r1, "hull_dark")], "trim", 8 if k < 2 else 32)
    for i in range(16):
        a = 2 * math.pi * (i + 0.5) / 16
        c, s = math.cos(a), math.sin(a)
        p.beam((c * 330, s * 330, -10), (c * 120, s * 120, 330), 14, 26, "hull", 2, up=(c, s, 0))
        block_box(p, c * 322 - 20, c * 322 + 20, s * 322 - 20, s * 322 + 20, -10, 60, "hull_dark", 3)
        p.box((c * 322, s * 322, 64), (8, 8, 6), "heat", 1)
    return p


def crucible():
    """A ladle that holds a lake of metal, tipped, on two towers."""
    p = Part("crucible", (0, 0, 0), None, 2)
    p.uv_size = 32.0
    for s in (1, -1):
        with p.at((s * 105, 0, 0)):
            p.armor([rect_ring(56, 56, 48, -48, 10, 0), rect_ring(44, 44, 36, -36, 9, 120), rect_ring(34, 34, 26, -26, 8, 232)], "hull_dark", 22, 1.2, 0.8, calm=0.6, extra=0.2, mats={(0, 0): "hull", (1, 4): "hull"})
            p.armor([rect_ring(52, 52, 40, -40, 8, 228), rect_ring(52, 52, 40, -40, 8, 262)], "trim", 18, 1.0, 0.8, calm=0.6)
            for y in (-30, 30):
                p.beam((-s * 22, y, 40), (-s * 22, y, 215), 5, 5, "steel", 0.5)
    p.beam((-130, 0, 285), (130, 0, 285), 40, 26, "hull", 3)
    with p.at((0, 0, 168), rot=(24, 0, 0)):
        p.lathe((0, 0, -80), (0, 0, 74), [(0, 40, "hull_dark"), (8, 56, "burnt"), (60, 70, "burnt"), (66, 77, "steel"), (78, 77, "steel"), (84, 73, "burnt"), (140, 80, "burnt"), (146, 86, "steel"), (154, 86, "steel"),
                                            (153, 76, "heat"), (128, 72, "heat"), (127, 0.1, "heat")], "burnt", 48)
        for i in range(24):
            a = 2 * math.pi * i / 24
            p.beam((62 * math.cos(a), 62 * math.sin(a), -66), (81 * math.cos(a), 81 * math.sin(a), 62), 4, 5, "steel", 0.4, up=(math.cos(a), math.sin(a), 0))
        p.box((0, 84, 70), (40, 30, 14), "steel", 3)
        for s in (1, -1):
            p.cyl((s * 70, 0, 0), (s * 98, 0, 0), 20, "steel", 28)
    return p


def mirror():
    """One of a field of mirrors that feed the furnaces: 130 m of facets on a mast."""
    p = Part("mirror", (0, 0, 0), None, 3)
    p.uv_size = 32.0
    p.armor([rect_ring(30, 30, 15, -15, 6, 0), rect_ring(16, 16, 8, -8, 4, 90)], "hull_dark", 14, 0.8, 0.5, calm=0.6)
    with p.at((0, 0, 120), rot=(-38, 0, 0)):
        for i in range(-3, 4):
            for j in range(-3, 4):
                if abs(i) + abs(j) < 6:
                    p.box((i * 18.5, 2 + 0.05 * (i * i + j * j) * 6, j * 18.5), (17.6, 1.4, 17.6), "chrome", 0.4, rot=(j * 5, 0, -i * 5))
        for k in range(-3, 4):
            p.beam((k * 18.5, -4, -60), (k * 18.5, -4, 60), 2, 4, "steel", 0.2)
            p.beam((-60, -6, k * 18.5), (60, -6, k * 18.5), 2, 4, "steel", 0.2)
    return p


def platform(name, w, d, seed):
    """A deck of the refinery: plated, edged with rails and lamps, on legs that go down out of sight."""
    p = Part(name, (0, 0, 0), None, seed)
    p.uv_size = 32.0
    h = 14
    p.cover(up(-w / 2 + 2, w / 2 - 2, -d / 2 + 2, d / 2 - 2, -0.4), lambda u, v: "hull_dark" if (int(u * 7) * 3 + int(v * 7)) % 5 == 0 else "hull", 22, 0.4, 0.4, calm=0.6, extra=0.1)
    block_box(p, -w / 2 + 3, w / 2 - 3, -d / 2 + 3, d / 2 - 3, -h, -0.6, "hull_dark", 1)
    for turn, far, width in arena.sides(w, d):
        with p.at(rot=(0, 0, -turn)):
            with p.at((0, far, -h)):
                block_box(p, -width / 2, width / 2, -3, 0, h - 2.4, h, "trim", 0.4)
                n = round(width / 24)
                for i in range(n):
                    a, b = -width / 2 + width * i / n, -width / 2 + width * (i + 1) / n
                    p.cover(out(a + 0.4, b - 0.4, 1, h - 3, -1), "hull", 14, 0.7, 0.4, calm=0.6, extra=0.15)
                    p.box(((a + b) / 2, -1, h + 0.4), (2.4, 1.2, 0.8), "lamp", 0.2)
                    p.beam((a + 1, -4, 0), ((a + b) / 2, -30, -40), 3, 3, "steel", 0.3)
                    p.beam((b - 1, -4, 0), ((a + b) / 2, -30, -40), 3, 3, "steel", 0.3)
    for x in (-w * 0.3, w * 0.3):
        for y in (-d * 0.3, d * 0.3):
            with p.at((x, y, 0)):
                p.armor([rect_ring(26, 26, 13, -13, 6, z) for z in (-900, -600, -300, -h)], "hull_dark", 38, 1.4, 1, calm=0.6, extra=0.1)
                for z in (-820, -520, -220, -60):
                    p.armor([rect_ring(38, 38, 19, -19, 9, z - 14), rect_ring(38, 38, 19, -19, 9, z)], "trim" if z == -60 else "hull", 24, 1, 1, calm=0.6)
    return p


def balloon():
    """What holds the refinery up: a gasbag 420 m long in a cage."""
    p = Part("balloon", (0, 0, 0), None, 9)
    p.uv_size = 64.0
    p.lathe((-210, 0, 0), (210, 0, 0), [(0, 6, "steel"), (10, 34, "bone"), (45, 66, "bone"), (110, 86, "bone"), (150, 89, "trim"), (168, 90, "bone"), (250, 90, "bone"), (268, 89, "trim"), (310, 84, "bone"), (375, 60, "bone"), (410, 30, "bone"), (420, 5, "steel")], "bone", 40)
    for i in range(10):
        a = 2 * math.pi * i / 10
        pts = [(x, r * math.cos(a), r * math.sin(a)) for x, r in ((-206, 24), (-165, 70), (-100, 90), (0, 94), (100, 90), (165, 66), (206, 22))]
        p.pipe(pts, 2.2, "steel", 6, steps=4)
    with p.at((0, 0, -108)):
        p.armor([rect_ring(150, 150, 20, -20, 8, -14), rect_ring(170, 170, 24, -24, 9, 12)], "hull_dark", 20, 1, 0.8, calm=0.6, mats={0: "lit", 4: "lit"})
    return p


def build_parts():
    return [anchor(), crucible(), mirror(), platform("platform_a", 300, 240, 5), platform("platform_b", 160, 160, 6), balloon()]


if __name__ == "__main__":
    for part in build_parts():
        print(part.name, part.tris())
