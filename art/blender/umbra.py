"""The Gnomon, a cannon more than a kilometre long that killed a fleet, and the ships that come to get it back.

The simulation collides with blocks. They are read from its source, and each kind of piece is one model that fills its
blocks, with its own middle at the origin. The barrel looks toward -y here, which is +z in the game.

It is a tool and was never meant to be seen from close by: pale ceramic staves held together by brass hoops, round a
bore whose coils light up one after another before it fires. The fleet's wrecks come from drift.py. What burns away of
them flies off as the chunks that are at the end of this file.
"""

import math
import re
from pathlib import Path

from arena import block_box
from drift import dress, hull_ring, splinters
from kit import Part, V, rect_ring

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/umbra.rs"
# How far out the staves of the barrel go, and how wide the bore is.
OUTER, BORE = 158.0, 99.0


def kinds():
    """The blocks of each kind of piece by its name: middle x and y, wide, deep, bottom and top."""
    found = {}
    for name, body in re.findall(r"/// (\w+)\nconst [A-Z_]+: &\[Solid\] = *&\[(.*?)\];", SOURCE.read_text(), re.S):
        numbers = re.findall(r"block\(([^)]*)\)", body)
        found[name] = [(x, -z, w, d, low, high) for x, z, w, d, low, high in
                       ([int(n.replace("_", "")) for n in numbers.split(",")] for numbers in numbers)]
    return found


def ring_at(p, y):
    """Inside, z runs along the barrel toward its breech, and the axis is at the origin."""
    return p.at((0, y, 0), rot=(-90, 0, 0))


def spin(p, count, first=0.0):
    """Turns about the barrel's axis, where z runs along it."""
    for k in range(count):
        angle = first + 360.0 * k / count
        with p.at(rot=(0, 0, angle)):
            yield k


# The cannon --------------------------------------------------------------------------------------
def barrel(p, _):
    p.uv_size = 32.0
    long = 260.0
    with ring_at(p, -long / 2):
        # The tube: what is between the staves, and the coils of the bore.
        inside = []
        for coil in range(8):
            a = 6.0 + coil * 31.5
            inside += [(a, BORE, "gnomon_dark"), (a + 14, BORE, "gnomon_dark"), (a + 15.5, BORE + 5, "gnomon_glow"),
                       (a + 21, BORE + 5, "gnomon_glow"), (a + 22.5, BORE - 2.5, "gnomon_brass"), (a + 27, BORE - 2.5, "gnomon_brass")]
        profile = [(0.0, BORE), (0.0, OUTER - 14), (long, OUTER - 14), (long, BORE)]
        p.lathe((0, 0, 0), (0, 0, long), [(t, r, "gnomon_dark") for t, r in profile] + [(t, r, m) for t, r, m in reversed(inside)], "gnomon_dark", 40, closed=True)
        # Hoops, two broad and two narrow.
        for at, wide, far in ((10, 15, 5), (74, 7, 2), (138, 15, 5), (200, 7, 2)):
            r = OUTER + far
            p.lathe((0, 0, at), (0, 0, at + wide), [(0, OUTER - 16), (0, r - 2), (1.5, r), (wide - 1.5, r), (wide, r - 2), (wide, OUTER - 16)], "gnomon_brass", 40, closed=True)
        # Staves, with a gap between every two in which pipes run.
        half = math.radians(11.5)
        for k in spin(p, 12):
            x, y = OUTER * math.sin(half), OUTER * math.cos(half)
            for a, b in ((27, 72), (83, 136), (155, 198), (209, 258)):
                quad = [V(-x, y, a), V(x, y, a), V(x, y, b), V(-x, y, b)]
                block_box(p, -x, x, y - 13, y - 1.2, a, b, "gnomon_dark", 0.6)
                p.cover([quad[1], quad[0], quad[3], quad[2]], "gnomon", 26, 1.8, 0.7, calm=0.62, extra=0.12)
            with p.at(rot=(0, 0, 15)):
                p.cyl((-5, OUTER - 9, 0), (-5, OUTER - 9, long), 3.2, "steel", 9, ch=0)
                p.cyl((5, OUTER - 9, 0), (5, OUTER - 9, long), 2.2, "gnomon_brass", 8, ch=0)
                if k % 3 == 0:
                    for at in (50, 112, 178, 236):
                        block_box(p, -11, 11, OUTER - 8, OUTER + 7, at - 7, at + 7, "gnomon_dark", 1.4)
                        block_box(p, -2, 2, OUTER + 6, OUTER + 8, at - 4, at + 4, "gnomon_glow", 0.3)


def muzzle():
    """Blades round the mouth that stand open like the leaves of a flower."""
    p = Part("muzzle", (0, 0, 0), None, 3)
    p.uv_size = 32.0
    with ring_at(p, 0):
        p.lathe((0, 0, -34), (0, 0, 16), [(0, 118), (0, 176), (4, 186), (30, 186), (50, 172), (50, 126), (34, 104), (14, 106)], "gnomon_dark", 40, closed=True)
        p.lathe((0, 0, -35.5), (0, 0, -30), [(0, 122), (0, 138), (5, 138), (5, 122)], "gnomon_glow", 40, closed=True)
        for k in spin(p, 12, 15):
            long = 190 if k % 2 == 0 else 128
            lean = 17 if k % 2 == 0 else 27
            with p.at((0, 176, -8), rot=(-lean, 0, 0)):
                # From here a blade goes along -z, and gets narrow.
                shape = lambda z, w, d: [V(w, -d, z), V(w * 0.62, d, z), V(-w * 0.62, d, z), V(-w, -d, z)]
                rings = [shape(26, 25, 9), shape(-20, 35, 11), shape(-long * 0.62, 27, 7), shape(-long, 6, 2.5)]
                p.armor(rings, "gnomon", 24, 1.5, 0.6, calm=0.6, extra=0.12, caps=("gnomon_dark", "gnomon_brass"), mats={0: "gnomon_dark", 2: "gnomon_dark"})
                p.beam((0, -12, 14), (0, -8, -long * 0.8), 7, 3, "gnomon_brass", 0.5)
                p.beam((0, -14.2, 8), (0, -9.8, -long * 0.72), 2.2, 1.4, "gnomon_glow", 0.2)
            p.piston(V(0, 182, 34), V(0, 198, -36), 5.5)
    p.finish()
    return p


def breech(p, blocks):
    """The chamber at the end of the barrel. Its roof is open."""
    p.uv_size = 32.0
    for index, block in enumerate(blocks):
        dress(p, block, "gnomon", "gnomon_dark", lambda *_: 0.05, "gnomon_brass", cell=52.0)
    # What is around it: haunches that carry the barrel, tanks, and lines of light along the inside.
    for x in (-1, 1):
        for low, high in ((-150, 150),):
            for y in range(-130, 131, 52):
                a, b = sorted((x * 158.5, x * 161))
                block_box(p, a, b, y - 3, y + 3, low + 22, high - 22, "gnomon_glow", 0.4)
        p.lathe((x * 262, -150, -40), (x * 262, 170, -40), [(0, 20), (14, 46), (130, 46), (134, 52, "gnomon_brass"), (146, 52, "gnomon_brass"), (150, 46), (300, 46), (320, 20)], "gnomon_dark", 24)
        p.lathe((x * 250, -120, 120), (x * 250, 150, 120), [(0, 12), (10, 30), (250, 30), (270, 12)], "gnomon", 20)
        for y in (-100, 0, 100):
            p.beam((x * 212, y, 60), (x * 256, y, -40), 16, 12, "gnomon_dark", 1)
    for turn in range(8):
        a = math.radians(22.5 + 45 * turn)
        p.beam((150 * math.cos(a), -150, 150 * math.sin(a)), (190 * math.cos(a), -128, 190 * math.sin(a)), 60, 16, "gnomon", 2)
    # Arrows on the floor and light round the way out.
    for x0, x1, y0, y1 in ((-59, -56, 76, 236 - 150), (56, 59, 76, 86)):
        block_box(p, x0, x1, y0, y1, 148, 150.6, "gnomon_glow", 0.2)
    for s in (1, -1):
        block_box(p, s * 57 - 1.4, s * 57 + 1.4, -74, 86, 145.5, 149.4, "lamp", 0.2)
        block_box(p, s * 57 - 1.4, s * 57 + 1.4, -74, 86, 214.4, 216, "lamp", 0.2)
    p.lathe((0, 150 - 1, 0), (0, 128, 0), [(0, 120), (6, 118), (8, 92, "gnomon_brass"), (14, 88, "gnomon_brass"), (15, 70, "gnomon_glow"), (17, 40, "gnomon_glow"), (21, 34)], "gnomon_dark", 32)


def seat(p, blocks):
    """Where it is aimed from: a deck, a chair for a mech, and the frame of a sight in front of it."""
    p.uv_size = 16.0
    deck, back = blocks
    dress(p, deck, "gnomon", "gnomon_dark", lambda *_: 0.0, "gnomon_brass", ("bottom",), cell=13.0)
    x, y, w, d, low, high = back
    with p.at((x, y, low)):
        r = lambda less, z: rect_ring(w - less, w - less, d / 2 - less * 0.2, less * 0.2 - d / 2, 5, z)
        p.armor([r(0, 0), r(0, 20), r(12, high - low)], "gnomon", 9, 0.7, 0.35, calm=0.6, extra=0.2, caps=(None, "gnomon_dark"), mats={(1, 0): "gnomon_brass"})
    # The post that it stands on.
    p.lathe((0, 0, -10), (0, 0, -150), [(0, 34), (8, 42, "gnomon_brass"), (16, 42, "gnomon_brass"), (20, 26), (120, 30), (140, 60)], "gnomon_dark", 20)
    for s in (1, -1):
        p.beam((s * 60, 0, -8), (s * 14, 0, -96), 14, 10, "gnomon", 1)
        # Handles.
        p.pipe([V(s * 30, 10, 0), V(s * 32, -8, 12), V(s * 20, -22, 20)], 1.7, "steel", 10)
        block_box(p, s * 19 - 2.4, s * 19 + 2.4, -26, -18, 17, 24, "gnomon_dark", 0.5)
        # Two arms that hold the sight. The way it looks is free between them.
        p.pipe([V(s * 52, -34, -4), V(s * 60, -58, 22), V(s * 56, -72, 54)], 3.4, "gnomon_brass", 12)
        block_box(p, s * 55 - 2, s * 55 + 2, -75, -69, 40, 70, "gnomon_glow", 0.5)
        block_box(p, s * 55 - 4.6, s * 55 + 4.6, -74, -66, 36, 74, "gnomon_dark", 0.8)
    for x0, x1 in ((-46, -8), (8, 46)):
        block_box(p, x0, x1, -44.4, -43.2, -8, -3, "lamp", 0.2)


def fin(p, blocks):
    """A sail that gets rid of the heat of a shot."""
    p.uv_size = 32.0
    x, y, w, d, low, high = blocks[0]
    y0, y1 = y - d / 2, y + d / 2
    p.beam((x, y0 + 14, low), (x, y0 + 60, high), 30, 26, "gnomon_dark", 2)
    p.beam((x, y1 - 14, low), (x, y1 - 14, high), 30, 26, "gnomon_dark", 2)
    count = 9
    for i in range(count):
        a, b = low + 10 + (high - low - 20) * i / count, low + 10 + (high - low - 20) * (i + 1) / count - 6
        front = y0 + 24 + 44 * (i + 0.5) / count
        block_box(p, x - 5, x + 5, front, y1 - 22, a, b, "gnomon_dark", 1.2)
        for s in (1, -1):
            quad = [V(x + s * 5, front, a), V(x + s * 5, y1 - 22, a), V(x + s * 5, y1 - 22, b), V(x + s * 5, front, b)]
            p.cover(quad if s > 0 else quad[::-1], "gnomon", 38, 1.4, 0.7, calm=0.7, extra=0.05)
        block_box(p, x - 3, x + 3, front, y1 - 22, b + 1.4, b + 4.6, "gnomon_glow", 0.2)
    block_box(p, x - 13, x + 13, y0 + 40, y1, high - 8, high, "gnomon_brass", 1.5)
    for t in range(3):
        block_box(p, x - 2, x + 2, y1 - 30 - 150 * t, y1 - 26 - 150 * t, high, high + 26, "steel", 0.4)
        block_box(p, x - 2.4, x + 2.4, y1 - 30.4 - 150 * t, y1 - 25.6 - 150 * t, high + 25, high + 29, "lamp", 0.4)


def core(p, blocks):
    """What feeds it."""
    p.uv_size = 64.0
    x, y, w, d, low, high = blocks[0]
    with ring_at(p, y):
        r = w / 2
        ball = [(r * -0.98 + r, r * 0.2, "gnomon_dark")]
        for step in range(1, 20):
            a = math.pi * step / 20
            t, far = r - r * math.cos(a), r * math.sin(a) * 1.08
            ball += [(t - 1.5, far, "gnomon"), (t, far - 5, "gnomon_dark"), (t + 3, far - 5, "gnomon_glow" if step in (7, 13) else "gnomon_dark"), (t + 4.5, far, "gnomon")]
        with p.at((0, 0, -r)):
            p.lathe((0, 0, 0), (0, 0, 2 * r), ball, "gnomon", 48)
        for z in (-0.42, 0.42):
            far = r * 1.08 * math.sqrt(1 - z * z)
            p.lathe((0, 0, z * r - 14), (0, 0, z * r + 14), [(0, far - 20), (0, far + 15), (28, far + 15), (28, far - 20)], "gnomon_brass", 48, closed=True)
        for k in spin(p, 8, 22.5):
            with p.at((0, r * 1.02, 0)):
                block_box(p, -26, 26, -20, 22, -60, 60, "gnomon_dark", 4)
                for s in (-1, 1):
                    p.cyl((s * 12, 14, -70), (s * 12, 14, -r * 1.35), 8, "gnomon_brass" if k % 2 else "steel", 12)
    for block in blocks[1:]:
        dress(p, block, "gnomon_dark", "gnomon_dark", lambda *_: 0.1, "gnomon_brass", cell=30.0)


# The ships ---------------------------------------------------------------------------------------
def living(front):
    """Half of a ship of the line, 660 m from end to end. Its bow points to +x here. Where the halves meet it is hot, and
    that is only seen once it is cut."""
    p = Part("living_bow" if front else "living_stern", (0, 0, 0), None, 5 + front)
    p.uv_size = 32.0
    rng = p.rng
    way = 1 if front else -1
    if front:
        shape = [(0, 112, 58, -60), (70, 116, 60, -62), (150, 108, 54, -56), (225, 80, 42, -38), (290, 46, 28, -16), (330, 14, 16, 2)]
    else:
        shape = [(0, 112, 58, -60), (-90, 118, 62, -66), (-190, 126, 66, -70), (-262, 130, 66, -66), (-296, 116, 56, -56)]
    # Inside, z runs to the bow, y is up and x to the side.
    with p.at(base=None, rot=(90, 0, 90)):
        p.armor([hull_ring(w, top, low, z) for z, w, top, low in shape], "husk", 26, 1.3, 0.8, calm=0.55, extra=0.14, caps=(None, "fleet_dark"),
                mats={2: "husk_trim", 6: "husk_trim", 4: "fleet_dark", (0, 0): "fleet_dark"})
        # Decks where it will be cut, and all of it hot.
        for y in range(-54, 56, 9):
            wide = 92 - max(0, -y - 24) * 1.7
            deep = rng.uniform(4, 22)
            p.box((0, y, -way * deep / 2), (wide, 1.6, deep), "fleet_dark", 0.3)
            for _ in range(2):
                x = rng.uniform(-wide * 0.42, wide * 0.42)
                p.box((x, y + 4, -way * 1.5), (rng.uniform(8, 22), 4.5, 3), "heat", 0.3)
        # Rows of windows down its flanks. They say that somebody is in there.
        for side in (1, -1):
            for row, (y, share) in enumerate(((20, 0.85), (6, 0.7), (-10, 0.55))):
                for i in range(20):
                    z = way * (12 + i * 11.5)
                    if rng.random() > share or abs(z) > (205 if front else 250):
                        continue
                    k = abs(z) / 330
                    x = side * ((55 - 26 * max(0, k - 0.4) * 1.6) if front else 57 + 5 * k) * (1.0 - abs(y - 20) * 0.004)
                    p.box((x, y, z), (3.4, 1.6, rng.uniform(3, 7)), "lit", 0.1)
        # Guns on its back, that look the way it goes to the side.
        for z in ((60, 120, 180) if front else (-50, -240)):
            with p.at((0, 58, z), rot=(-90, 0, 0)):
                p.armor([rect_ring(40, 40, 24, -24, 8, 0), rect_ring(44, 44, 26, -26, 9, 6), rect_ring(34, 34, 20, -20, 7, 15)], "fleet_dark", 14, 0.9, 0.5, calm=0.5, extra=0.3)
                for x in (-9, 9):
                    p.cyl((x * way, 16, 9), (x * way, 66, 13), 2.6, "steel", 10)
        if not front:
            for w, d, z, y, tall in ((62, 96, -130, 60, 26), (42, 62, -134, 86, 30), (24, 30, -124, 116, 42)):
                with p.at((0, y, z), rot=(-90, 0, 0)):
                    r = lambda less, at: rect_ring(w - less, w - less, (d - less) / 2, (less - d) / 2, min(w, d) * 0.12, at)
                    p.armor([r(0, 0), r(0, tall * 0.5), r(3, tall * 0.56), r(3, tall * 0.76), r(0, tall * 0.82), r(7, tall)], "husk", 14, 0.9, 0.5, calm=0.5, extra=0.3, caps=(None, "fleet_dark"), mats={2: "lit", 4: "husk_trim"})
            for x, y, r in ((-32, -14, 25), (32, -14, 25), (0, 28, 19)):
                p.nozzle((x, y, -294), (0, 0, -1), r, r * 1.3, petals=16, glow=True)
                p.lathe((x, y, -300), (x, y, -304), [(0, r * 0.7), (4, r * 0.7)], "lamp", 20)
        for _ in range(60):
            z = way * rng.uniform(14, 200)
            x, s = rng.uniform(-34, 34), rng.uniform(2, 8)
            p.box((x, 58 + rng.uniform(0, 3), z), (s, rng.uniform(2, 7), s * rng.uniform(0.6, 2.4)), rng.choice(["fleet_dark", "husk", "steel"]), 0.3)
    p.finish()
    return p


# What burns away -----------------------------------------------------------------------------------
def chunk(index):
    """A piece out of a wreck, 30 to 60 m, whose torn sides still glow."""
    p = Part("chunk_" + "abcdef"[index], (0, 0, 0), None, 70 + index)
    p.uv_size = 32.0
    rng = p.rng
    w, d, h = ((46, 30, 16), (34, 26, 24), (58, 20, 12), (30, 30, 14), (40, 18, 22), (24, 20, 16))[index]
    paint = "husk" if index in (1, 4) else "fleet"
    x, y = w / 2, d / 2
    low, high = -h / 2, h / 2
    dress(p, (0, 0, w, d, low, high), paint, "fleet_dark", lambda *_: 0.3, "fleet_trim" if paint == "fleet" else "husk_trim", (1, 3), cell=13.0)
    for way in (1, -1):
        splinters(p, way * (x - 1), -y, y, low, high, way, 10, 11)
        for _ in range(5):
            u, z = rng.uniform(-y + 2, y - 2), rng.uniform(low + 2, high - 2)
            a, b = sorted((way * (x - 0.6), way * (x + 0.6)))
            block_box(p, a, b, u - rng.uniform(1, 4), u + rng.uniform(1, 4), z - 0.8, z + 0.8, "heat", 0.08)
    p.finish()
    return p


def build_parts():
    made = {"barrel": barrel, "breech": breech, "seat": seat, "fin": fin, "core": core}
    parts = []
    for name, blocks in kinds().items():
        p = Part(name, (0, 0, 0), None, 0)
        made[name](p, blocks)
        p.finish()
        parts.append(p)
    return parts + [muzzle(), living(True), living(False)] + [chunk(index) for index in range(6)]


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        total += part.tris()
        low = [min(v[k] for v in part.v) for k in range(3)]
        high = [max(v[k] for v in part.v) for k in range(3)]
        print(f"{part.name:12} {part.tris():7}", *(f"{a:.0f}..{b:.0f}" for a, b in zip(low, high)))
    print("total", total)
