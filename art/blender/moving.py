"""Five parts that move with what the mech is doing. Shapes from the sea again: the fins of a lionfish, Pterois volans, the
two valves of a shell, the scales of a pine cone fish, the lid of an eye and the gill covers of something fast.

thunderhead  seven spines on a hub behind each shoulder, and a slim engine under it
stonemason   thick arms, and half a shield on each side
crucible     a furnace under rows of scales
lookout      a plain helm, and a visor over it
buttress     legs like piers, with three plates round each calf

Everything is modelled shut, and each piece that moves has its pivot where it turns. How far and which way is in
crates/mech-art/src/moving.rs, which has the same numbers as this file.
"""

import math

from mathutils import Matrix, Vector

import mech
from kit import Part, V, basis, mirrored, normal_of, rect_ring


def hull(p, a, b, secs, mat="armor", up=(0, 1, 0), size=1.8, h=0.07, **kw):
    """Armor round the line a..b. secs: (how far along, width, front, back, corner)."""
    a, b = Vector(a), Vector(b)
    with p.at(a, base=basis(b - a, up)):
        p.armor([rect_ring(s[1], s[1], s[2], -s[3], s[4], s[0] * (b - a).length) for s in secs], mat, size, h,
                **{**dict(calm=0.9, extra=0.12), **kw})


# Fins --------------------------------------------------------------------------------------------
HUB = V(1.75, -3.2, 13.2)
LONG = (8.4, 10.2, 11.0, 10.7, 9.6, 8.2, 6.8)
# How far from straight up the first and the last spine stand when open, in degrees.
FIRST, LAST = 18.0, 150.0
STEP = math.radians((LAST - FIRST) / (len(LONG) - 1))
# How deep the engine hangs under the hub, to its mouth.
MOUTH = 4.6


def hung(i):
    """Where the root of a spine is from the hub, and how it hangs there: round the back quarter, one lapping over the next."""
    f = math.radians(6 - 86 * i / (len(LONG) - 1))
    out = V(math.cos(f), math.sin(f), 0)
    tilt = math.radians(10 + 1.2 * (i % 2))
    z = (out * math.sin(tilt) - V(0, 0, 1) * math.cos(tilt)).normalized()
    x = (-out).cross(z).normalized()
    return out * (0.85 + 0.12 * (i % 2)) - V(0, 0, 0.1), Matrix((x, z.cross(x), z)).transposed()


def spine(p, i, hub=HUB, k=1.0):
    """A banded blade, and beside it a web of rungs that is lit when the engines run hot."""
    L, n = LONG[i], 11
    root, turned = hung(i)
    with p.at(hub + root * k, base=turned, scale=(k, k, k)):
        rings = []
        for j in range(n + 1):
            t = j / n
            w = 0.3 + 0.66 * math.sin(math.pi / 2 * min(1, t / 0.42)) ** 1.5 if t < 0.55 else 0.03 + 0.93 * ((1 - t) / 0.45) ** 0.85
            d = 0.36 - 0.31 * t ** 0.8
            y = -0.95 * t * t * L / 11
            rings.append([V(x * w, y + s * d, t * L) for x, s in ((0.5, 0), (0.24, 0.5), (-0.24, 0.5), (-0.5, 0), (-0.24, -0.5), (0.24, -0.5))])
        mats = {(j, k): "dark" if j < 3 or j == 10 else "accent" if j in (4, 7) else "bone" for j in range(n) for k in range(6)}
        p.armor(rings, "bone", 3.0, 0.045, 0.03, calm=1.0, extra=0.0, mats=mats, caps=(None, None))
        p.cyl((0, 0.26, 0.1), (0, -0.26, 0.1), 0.3, "steel", 14)
        if i == len(LONG) - 1:
            return

        def wide(r):
            full = r * math.tan(STEP) * 0.86
            return 0.22 + max(0.0, full - 0.3) * max(0.0, 1 - (r / (0.6 * L)) ** 4)
        rail, r = [], 0.75
        while r < 0.58 * L:
            rail.append((r, wide(r), -0.95 * (r / L) ** 2 * L / 11))
            r += 0.27
        for k, (r, w, y) in enumerate(rail):
            p.beam((0.16, y, r), (w, y, r + w * 0.12), 0.17, 0.06, "heat", 0.01, up=(0, 1, 0))
            if k % 4 == 2:
                p.beam((0.16, y, r + 0.13), (w, y, r + 0.13 + w * 0.12), 0.12, 0.12, "dark", 0.015, up=(0, 1, 0))
        p.pipe([(w, y, r + w * 0.12) for r, w, y in rail[::3] + rail[-1:]], 0.065, "dark", 6, steps=2)


def fins(hub=HUB, k=1.0):
    """The spines of one fan on this hub, this much larger than Thunderhead's: the name of each, its pivot and what builds it.
    They hang from the torso next to a piece called `hub`, whose pivot is `hub`."""
    return [(f"spine{i}", hub + hung(i)[0] * k, lambda p, i=i: spine(p, i, hub, k)) for i in range(len(LONG))]


def bearing(p):
    """What the spines turn on, and the arm to the back."""
    with p.at(HUB):
        p.lathe((0, 0.45, 0), (0, -0.75, 0), [(0, 0.5, "steel"), (0.1, 0.85, "dark"), (0.55, 0.95, "armor"), (0.75, 0.95, "steel"), (0.85, 0.75, "recess"),
                                             (1.0, 0.7, "steel"), (1.2, 0.35, "armor")], "dark", 28)
        for k in range(8):
            t = 2 * math.pi * (k + 0.5) / 8
            p.bolt((0.84 * math.cos(t), -0.42, 0.84 * math.sin(t)), (0, -1, 0), 0.07)
    p.beam(HUB + V(-1.25, 1.1, 0), HUB + V(0, 0.25, 0), 0.8, 0.8, "frame", 0.1)
    p.armor([[v + V(0, -2.2, 0) for v in rect_ring(w, w, 0.55, -0.55, 0.14, z, 0.85)] for w, z in ((0.55, 12.4), (0.85, 13.1), (0.5, 14.0))],
            "dark", 1.6, 0.05, calm=1.0, extra=0.0)


def slim_engine(p):
    """The fins are what is left of its cowling: it is a throat and a bell."""
    with p.at(HUB):
        p.cyl((-0.45, 0, 0), (0.45, 0, 0), 0.42, "steel", 18)
        hull(p, (0, 0, -0.35), (0, 0, -3.35), [(0, 1.0, 0.5, 0.5, 0.25), (0.3, 1.45, 0.75, 0.75, 0.42), (0.75, 1.35, 0.7, 0.7, 0.4), (1, 1.05, 0.55, 0.55, 0.28)], "dark",
             mats={(1, 4): "armor", (1, 0): "armor", (2, 4): "accent"})
        for s in (1, -1):
            p.pipe([(s * 0.35, -0.55, -0.4), (s * 0.55, -0.85, -1.4), (s * 0.5, -0.72, -3.0)], 0.09, "recess", ribs=1)
        p.nozzle((0, 0, 1.6 - MOUTH), (0, 0, -1), 0.86, 1.6, 12)


# Gates -------------------------------------------------------------------------------------------
WIDE, LOW, HIGH, FRONT, SLIT = 3.7, 2.6, 15.9, 3.6, 0.16
POST = V(2.4, -2.2, 0)


def shield(p):
    """One tall half. Shut it stands before the chest, and with its twin makes one pointed arch with a slit to fire through."""
    spring = HIGH - WIDE * 1.05   # where the arch begins

    def top(x):
        t = (x - SLIT) / (WIDE - SLIT)
        return spring + (HIGH - spring) * max(0.0, 1 - t) ** 0.62

    def face(x, z, out=0.0):
        # Folded back a little from the slit, and leaning in at the top.
        return V(x, FRONT - 0.42 * x - 0.035 * (z - LOW) + out, z)

    fan = [SLIT + (WIDE - SLIT) * t for t in (0, 0.12, 0.28, 0.46, 0.64, 0.8, 0.92, 1)]
    way = (face(1, LOW) - face(0, LOW)).cross(V(0, 0, 1)).normalized()
    way = way if way.y > 0 else -way

    def slab(poly, mat, h, gap=0.06, c=0.08, up=0.0):
        poly = [v + way * up for v in poly]
        p.plate(poly if normal_of(poly).dot(way) > 0 else poly[::-1], mat, h, gap, c, n=way)

    def tier(z0, z1, x0=SLIT, x1=WIDE, drop=0.32):
        """A plate right across. Its seams fall away from the slit, so that the two halves together point upward."""
        def z(a, x):
            return max(LOW, a - drop * (x - SLIT))
        if z1 is None:
            return [face(x0, z(z0, x0)), face(x1, z(z0, x1))] + [face(x, max(z(z0, x), top(x))) for x in fan[::-1]]
        return [face(x0, z(z0, x0)), face(x1, z(z0, x1)), face(x1, z(z1, x1)), face(x0, z(z1, x0))]

    outline = [face(SLIT, LOW), face(WIDE, LOW)] + [face(x, top(x)) for x in fan[::-1]]
    p.loft([[v - way * 0.5 for v in outline], outline], "recess")
    back = [v - way * 0.5 for v in outline]
    p.plate(back if normal_of(back).dot(way) < 0 else back[::-1], "dark", 0.06, 0.06, 0.03, n=-way)
    # Ribs on the back.
    for z in (4.6, 6.6, 8.6, 10.6):
        p.beam(face(0.5, z, -0.62), face(WIDE - 0.3, z, -0.62), 0.24, 0.2, "frame", 0.05, up=(0, 0, 1))
    for x in (0.55, 2.0, WIDE - 0.35):
        p.beam(face(x, LOW + 0.5, -0.62), face(x, spring - 0.2, -0.62), 0.2, 0.16, "steel", 0.04)
    # Great plates one over another, then a second skin on the two in the middle.
    a, b, c = LOW + 2.6, LOW + 6.2, LOW + 10.2
    slab(tier(LOW, a), "dark", 0.2)
    slab(tier(a, a + 0.55), "accent", 0.26, 0.05, 0.05)
    for z0, z1 in ((a + 0.55, b), (b, c), (c, None)):
        slab(tier(z0, z1), "armor", 0.2)
    for z0, z1 in ((a + 1.0, b - 0.35), (b + 0.35, c - 0.35)):
        slab(tier(z0, z1, SLIT + 0.75, WIDE - 0.45), "bone", 0.2, 0.0, 0.09, up=0.18)
    # A keel along the slit, and its lit edge.
    keel = [face(SLIT, LOW + 1.2), face(SLIT + 0.62, LOW + 1.6), face(SLIT + 0.42, HIGH - 3.0), face(SLIT, HIGH - 1.2)]
    slab(keel, "dark", 0.34, 0.0, 0.1, up=0.18)
    p.beam(face(SLIT - 0.01, LOW + 2.4, 0.1), face(SLIT - 0.01, HIGH - 2.6, 0.1), 0.07, 0.3, "sensor", 0.01, up=(0, 1, 0))
    # What it swings on: two struts to a post behind the shoulder, see `shield` in crates/mech-art/src/moving.rs.
    p.cyl((POST.x, POST.y, 8.4), (POST.x, POST.y, 11.6), 0.3, "steel", 16)
    for z in (8.9, 11.1):
        end = face(POST.x, z, -0.75)
        p.beam((POST.x, POST.y, z), end, 0.44, 0.34, "frame", 0.07)
        p.beam(end - V(0.75, 0, 0), end + V(0.75, 0, 0), 0.4, 0.3, "steel", 0.06)
    p.mark(face(1.95, LOW + 8.6) + way * 3, -way, (0, 0, 1), 1.5, 1.12, "number")


def stonemason_shoulder(p):
    """A pauldron like a block of cut stone, stepped, with a buffer behind it to take the kick. Its outer face is bare: that
    is where the shield goes."""
    p.beam((2.6, -0.1, 13.0), (4.2, -0.1, 13.0), 1.1, 1.1, "frame", 0.12)
    p.joint((3.3, -0.1, 13.0), (4.4, -0.1, 13.0), 0.85)
    p.armor([rect_ring(1.9, 1.9, 1.5, -1.65, 0.32, 11.6, 4.55), rect_ring(2.3, 2.3, 1.85, -2.0, 0.38, 12.4, 4.45),
             rect_ring(2.35, 2.35, 1.85, -2.0, 0.38, 13.9, 4.3), rect_ring(1.95, 1.95, 1.4, -1.55, 0.32, 14.5, 4.1)],
            "armor", 2.1, 0.1, 0.036, calm=0.9, extra=0.1, caps=(None, "dark"),
            mats={(0, i): "dark" for i in range(8)} | {(2, i): "bone" for i in range(8)}, vents=((0, 0), (0, 4)))
    for y in (-0.7, 0.55):
        p.nozzle((5.1, y, 11.9), (0.8, 0, -0.6), 0.36, 0.56, 10)
    # Recoil buffers.
    for x in (3.9, 4.8):
        p.lathe((x, -1.85, 12.6), (x, -2.8, 12.6), [(0, 0.34), (0.1, 0.42, "dark"), (0.6, 0.42, "accent"), (0.7, 0.42, "steel"), (0.75, 0.3), (0.95, 0.26)], "steel", 16)
    p.mark((4.4, 5, 13.1), (0, -1, 0), (0, 0, 1), 1.3, 0.97, "number")
    p.box((4.05, -0.3, 14.62), (1.5, 1.8, 0.42), "frame", 0.08)


def stonemason_upper_arm(p):
    p.beam((4.05, -0.1, 12.9), mech.ELBOW, 0.95, 1.0, "frame", 0.1)
    p.armor([rect_ring(1.5, 1.5, 0.85, -1.05, 0.26, 10.3, 4.1), rect_ring(1.75, 1.75, 1.05, -1.25, 0.3, 11.1, 4.1),
             rect_ring(1.6, 1.6, 0.9, -1.1, 0.28, 12.1, 4.05)], "dark", 1.4, 0.08)
    for x in (3.7, 4.5):
        p.piston((x, 0.98, 11.3), (x, 0.7, 9.9), 0.17)
    p.pipe([(4.1, -1.15, 11.3), (4.1, -1.35, 10.4), (4.1, -0.8, 9.6)], 0.14, "recess", ribs=1)
    p.joint((3.2, -0.1, 9.75), (4.95, -0.1, 9.75), 0.72)


def stonemason_forearm(p):
    """Thicker than the arm above it, with braces that lock when a big gun goes off."""
    cx = 4.1
    p.beam(mech.ELBOW, mech.WRIST, 0.9, 0.9, "frame", 0.1)
    p.armor([rect_ring(1.35, 1.35, 0.95, -0.85, 0.26, 6.95, cx), rect_ring(1.9, 1.9, 1.3, -1.15, 0.38, 7.6, cx),
             rect_ring(2.0, 2.0, 1.3, -1.45, 0.4, 8.8, cx), rect_ring(1.6, 1.6, 0.95, -1.3, 0.32, 9.6, cx)],
            "armor", 1.9, 0.1, calm=0.9, extra=0.1, mats={(0, i): "dark" for i in range(8)} | {(1, 2): "bone", (1, 6): "bone"}, vents=((1, 4),))
    for z in (7.5, 9.0):
        p.box((cx, 1.32, z), (1.3, 0.24, 0.42), "steel", 0.06)
        for x in (-0.45, 0.45):
            p.bolt((cx + x, 1.44, z), (0, 1, 0), 0.08)
    p.piston((cx - 0.75, -1.2, 9.6), (cx - 0.5, -0.85, 7.0), 0.17)
    p.piston((cx + 0.45, -1.45, 9.5), (cx + 0.35, -0.95, 7.0), 0.17)
    p.cyl((cx, 0.05, 6.65), (cx, 0.05, 7.05), 0.6, "steel", 20)
    p.mark((8, -0.1, 8.6), (-1, 0, 0), (0, 0, 1), 1.0, 0.25, "code")


# Scales ------------------------------------------------------------------------------------------
# z of the hinges, half width, half depth, how far forward, how many scales, how long.
ROWS = ((11.35, 1.75, 1.25, 0.1, 10, 1.15), (12.2, 2.2, 1.6, 0.15, 11, 1.25), (13.05, 2.45, 1.8, 0.2, 12, 1.3), (13.8, 2.25, 1.65, 0.15, 11, 1.25),
        (14.35, 1.6, 1.2, 0.05, 9, 1.1))


def furnace(p):
    """A chest that is nothing but a fire in a cage, for scales to lie over."""
    def ring(z, a, b, y, n=20):
        return [V(a * math.cos(2 * math.pi * i / n), y + b * math.sin(2 * math.pi * i / n), z) for i in range(n)]
    for i in range(4):
        z = 9.85 + i * 0.27
        p.lathe((0, 0, z), (0, 0, z + 0.24), [(0, 0.78), (0.05, 0.92), (0.17, 0.92), (0.24, 0.78)], "frame" if i % 2 else "steel", 24)
    prof = [(10.3, 1.1, 0.85, 0.05)] + [(z - 0.35, a * 0.84, b * 0.84, y) for z, a, b, y, *_ in ROWS] + [(ROWS[-1][0] + 0.15, 1.1, 0.8, 0.0)]
    p.loft([ring(*r) for r in prof], "heat")
    for i in range(len(prof) - 1):
        for t in (0.0, 0.5):
            z, a, b, y = (prof[i][j] + (prof[i + 1][j] - prof[i][j]) * t for j in range(4))
            p.pipe([(1.03 * a * math.cos(u), y + 1.03 * b * math.sin(u), z) for u in (2 * math.pi * j / 16 for j in range(17))], 0.08, "recess", 6, steps=1)
    for k in range(14):
        u = 2 * math.pi * (k + 0.5) / 14
        p.pipe([(1.05 * a * math.cos(u), y + 1.05 * b * math.sin(u), z) for z, a, b, y in prof], 0.09, "dark", 6, steps=2)
    # The collar, and the shoulder beams through it all.
    p.armor([rect_ring(2.3, 2.1, 1.1, -1.1, 0.5, 14.2), rect_ring(1.7, 1.6, 0.8, -0.9, 0.4, 14.75)], "dark", 2.0, 0.06, calm=1, extra=0)
    p.lathe((0, 0.15, 14.6), (0, 0.15, 15.0), [(0, 0.62), (0.1, 0.62), (0.14, 0.5, "recess"), (0.24, 0.52), (0.4, 0.4)], "frame", 20)
    for s in (1, -1):
        with p.at(scale=(s, 1, 1)):
            p.beam((0.8, -0.1, 13.35), (2.4, -0.1, 13.1), 0.9, 0.6, "dark", 0.1)
            p.joint((1.7, -0.1, 13), (2.6, -0.1, 13), 0.78)
    p.mark((-0.62, 6, 14.45), (0, -1, 0), (0, 0, 1), 0.5, 0.38, "number")
    mech.backpack(p)


def hinges():
    """The middle of each scale's upper edge, which way it looks out, its row, how wide it is and how long."""
    for r, (z, a, b, y, n, long) in enumerate(ROWS):
        for i in range(n):
            u = 2 * math.pi * (i + (r % 2) / 2) / n + math.pi / 2
            out = V(math.cos(u) * b, math.sin(u) * a, 0).normalized()
            yield V(a * math.cos(u), y + b * math.sin(u), z), out, r, math.pi * (a + b) / n * 1.07, long


def scale(p, at, out, row, w, long, first):
    """A six-sided plate with a raised middle. It hangs from its upper edge. All of it is painted, so that the whole coat is one
    mesh."""
    with p.at(at, base=Matrix((V(0, 0, 1).cross(out), out, V(0, 0, 1))).transposed()):
        with p.at(rot=(5, 0, 0)):
            poly = [V(-w * 0.44, 0, 0.1), V(w * 0.44, 0, 0.1), V(w * 0.5, 0.04, -long * 0.5), V(w * 0.2, 0.08, -long), V(-w * 0.2, 0.08, -long), V(-w * 0.5, 0.04, -long * 0.5)]
            p.loft([[v - V(0, 0.16, 0) for v in poly], poly], "burnt")
            p.plate(poly if normal_of(poly).y > 0 else poly[::-1], "accent" if first and row == 2 else "bone" if first and row == 4 else "armor", 0.08, 0.02, 0.035)
            mid = [V(v.x * 0.55, v.y + 0.07, -long * 0.42 + (v.z + long * 0.42) * 0.55) for v in poly]
            p.plate(mid if normal_of(mid).y > 0 else mid[::-1], "dark" if row % 2 else "armor", 0.05, 0.0, 0.03)


# A visor -----------------------------------------------------------------------------------------
NECK = V(0, 0.15, 14.65)
TEMPLE = NECK + V(0, 0, 0.85)


def helm(p):
    """A row of lenses that looks out from under the visor when that is up."""
    with p.at(NECK):
        p.cyl((0, 0, -0.25), (0, 0, 0.35), 0.5, "frame", 18)
        p.loft([rect_ring(0.8, 0.85, 0.72, -0.6, 0.2, 0.0), rect_ring(1.05, 1.05, 0.86, -0.75, 0.25, 0.6), rect_ring(1.0, 1.0, 0.8, -0.75, 0.25, 1.15)], "recess")
        # The skull cap, with a low keel along it.
        p.armor([rect_ring(1.22, 1.2, 0.3, -0.92, 0.3, 0.05), rect_ring(1.36, 1.3, 0.34, -1.05, 0.34, 0.75), rect_ring(1.22, 1.16, 0.42, -1.0, 0.34, 1.35),
                 rect_ring(0.6, 0.62, 0.15, -0.75, 0.2, 1.78)], "armor", 2.0, 0.05, 0.02, calm=1.0, extra=0)
        p.beam((0, 0.3, 1.72), (0, -1.05, 1.35), 0.14, 0.34, "accent", 0.03, up=(0, 0, 1))
        for x in (-0.26, 0.0, 0.26):
            p.cyl((x, 0.78, 0.78), (x, 0.93, 0.78), 0.13, "steel", 14)
            p.cyl((x, 0.88, 0.78), (x, 0.96, 0.78), 0.085, "sensor", 14)
        p.box((0, 0.84, 0.3), (0.5, 0.14, 0.3), "dark", 0.05)
        for s in (1, -1):
            p.box((s * 0.4, 0.8, 0.42), (0.18, 0.2, 0.5), "frame", 0.04)
            p.pipe([(s * 0.5, -0.8, 0.9), (s * 0.55, -1.05, 0.4), (s * 0.35, -0.8, -0.1)], 0.07, "recess", ribs=1)


def visor(p):
    """Two faces that meet in a prow, with one tall slot left between them. It turns about the temples."""
    with p.at(TEMPLE):
        for s in (1, -1):
            with p.at(scale=(s, 1, 1)):
                lo, hi = -1.0, 0.55
                a = [V(0.06, 1.3, lo + 0.05), V(0.34, 1.08, lo + 0.02), V(0.5, 1.12, hi), V(0.06, 1.42, hi)]
                b = [V(0.34, 1.08, lo + 0.02), V(0.74, 0.35, lo + 0.45), V(0.86, 0.25, hi), V(0.5, 1.12, hi)]
                for q in (a, b):
                    p.loft([[v * 0.9 for v in q], q], "recess")
                    out = center(q) - V(0, 0, center(q).z)
                    p.plate(q if normal_of(q).dot(out) > 0 else q[::-1], "bone", 0.05, 0.015, 0.02)
                p.beam((0.8, 0.1, 0.0), (0.8, 0.45, 0.0), 0.3, 0.12, "steel", 0.03, up=(1, 0, 0))
                p.cyl((0.66, 0, 0), (0.95, 0, 0), 0.26, "steel", 18)
                p.cyl((0.93, 0, 0), (1.0, 0, 0), 0.14, "accent", 14)
        p.box((0, 1.2, -0.2), (0.12, 0.05, 1.2), "sensor", 0.01)


def center(q):
    return sum(q, V(0, 0, 0)) / len(q)


# Air brakes --------------------------------------------------------------------------------------
# Round the shin from straight ahead, in degrees, and how long each plate is.
FLAPS = ((180, 4.3), (104, 3.7), (256, 3.7))
CX = 2.02          # the middle of the shin
STANDS_OFF = 1.02  # how far out of that the plates hang


def flap_at(i):
    t = math.radians(FLAPS[i][0])
    return V(CX - math.sin(t) * STANDS_OFF, -0.05 + math.cos(t) * STANDS_OFF, 5.0)


def buttress_thigh(p):
    """A leg like a bridge pier. Everything about it is a slab."""
    cx = 1.95
    p.beam(mech.HIP, mech.KNEE, 1.15, 1.15, "frame", 0.12)
    p.joint((1.7, 0, 8.7), (2.6, 0, 8.7), 0.85)
    p.armor([rect_ring(1.7, 1.6, 1.05, -1.0, 0.35, 5.6, cx + 0.05), rect_ring(2.15, 2.0, 1.45, -1.25, 0.42, 6.5, cx + 0.1),
             rect_ring(2.2, 2.0, 1.45, -1.3, 0.42, 7.6, cx + 0.1), rect_ring(1.7, 1.6, 1.0, -1.0, 0.35, 8.45, cx)],
            "armor", 2.0, 0.1, calm=0.85, mats={(0, i): "dark" for i in range(8)})
    # A second slab stands off the front and one off the side.
    p.armor([rect_ring(1.1, 1.3, 1.75, 1.35, 0.14, 6.1, cx + 0.1), rect_ring(1.45, 1.6, 1.98, 1.4, 0.16, 7.1, cx + 0.1),
             rect_ring(1.2, 1.4, 1.8, 1.35, 0.14, 8.1, cx + 0.1)], "bone", 2.0, 0.08, calm=0.95, mats={(1, i): "accent" for i in (0, 1, 7)})
    p.armor([rect_ring(0.3, 0.3, 0.75, -0.9, 0.09, 6.0, 3.22), rect_ring(0.42, 0.42, 1.1, -1.2, 0.12, 7.2, 3.35),
             rect_ring(0.3, 0.3, 0.8, -0.9, 0.09, 8.3, 3.15)], "armor", 1.8, 0.07, calm=0.8, mats={(1, 6): "accent"})
    for x in (-0.55, 0.55):
        p.piston((cx + x, -1.3, 7.4), (cx + x, -0.95, 5.0), 0.2)
    p.joint((0.95, 0.15, 5.0), (3.0, 0.15, 5.0), 0.82)
    p.mark((cx + 0.1, 5, 6.55), (0, -1, 0), (0, 0, 1), 0.9, 0.22, "small")


def buttress_shin(p):
    """What the plates lie round: a pier with a prow, and rams to throw them open."""
    p.beam(mech.KNEE, mech.ANKLE, 1.2, 1.2, "frame", 0.12)
    p.armor([rect_ring(1.5, 1.4, 0.8, -0.72, 0.3, 1.3, CX), rect_ring(1.75, 1.6, 1.0, -0.78, 0.34, 2.4, CX),
             rect_ring(1.85, 1.6, 1.2, -0.8, 0.36, 3.7, CX), rect_ring(1.6, 1.4, 1.1, -0.7, 0.3, 4.75, CX)],
            "dark", 2.2, 0.08, calm=1.0, extra=0.0)
    # The knee, a wedge like a snowplough, and a long prow under it.
    p.armor([rect_ring(0.9, 1.5, 1.95, 1.1, 0.18, 3.3, CX), rect_ring(1.5, 1.8, 2.4, 1.1, 0.28, 4.4, CX),
             rect_ring(1.55, 1.8, 2.25, 1.1, 0.28, 5.3, CX), rect_ring(1.0, 1.3, 1.65, 1.0, 0.2, 6.05, CX)],
            "bone", 2.0, 0.09, calm=0.95, extra=0.1, mats={(1, i): "accent" for i in (0, 1, 7)})
    p.armor([rect_ring(1.0, 1.7, 1.55, 0.8, 0.16, 1.15, CX), rect_ring(1.15, 1.95, 1.85, 0.8, 0.18, 2.2, CX),
             rect_ring(1.0, 1.9, 1.95, 0.9, 0.16, 3.3, CX)], "armor", 2.4, 0.08, calm=1.0, extra=0.0)
    p.mark((CX, 5, 2.2), (0, -1, 0), (0, 0, 1), 0.9, 0.23, "stripes")
    p.box((CX, -0.05, 5.0), (2.0, 1.9, 0.36), "frame", 0.1)
    for i, (turn, _) in enumerate(FLAPS):
        t = math.radians(turn)
        out = V(-math.sin(t), math.cos(t), 0)
        side = V(0, 0, 1).cross(out)
        at = flap_at(i)
        for s in (1, -1):
            p.box(at + side * s * 0.62 - out * 0.12, (0.22, 0.22, 0.44), "steel", 0.04, rot=(0, 0, turn))
        p.piston(at - out * 0.42 + V(0, 0, -2.9), at - out * 0.12 + V(0, 0, -1.7), 0.13)
    # Small bells between the plates, that push while it boosts.
    for x in (-0.5, 0.5):
        p.nozzle((CX + x, -0.6, 2.9), (0, -0.42, -1), 0.34, 0.9, 10)


def buttress_foot(p):
    cx = 2.05
    p.joint((cx - 0.8, -0.1, 1.15), (cx + 0.8, -0.1, 1.15), 0.62)
    p.armor([rect_ring(2.9, 2.6, 1.35, -1.6, 0.4, 0.12, cx), rect_ring(2.8, 2.5, 1.35, -1.55, 0.4, 0.62, cx),
             rect_ring(1.8, 1.6, 0.95, -1.1, 0.3, 1.2, cx)], "dark", 1.6, 0.08)
    p.box((cx, -0.1, 0.09), (2.4, 2.7, 0.18), "recess", 0.05)
    p.armor([rect_ring(1.9, 1.8, 1.55, 0.7, 0.3, 0.8, cx), rect_ring(1.7, 1.6, 1.3, 0.6, 0.3, 1.4, cx),
             rect_ring(1.2, 1.2, 1.1, 0.6, 0.2, 2.0, cx)], "armor", 1.6, 0.08, calm=0.9, mats={(1, 0): "accent"})
    # Two heels, set wide.
    for s in (1, -1):
        x = cx + s * 0.85
        p.armor([rect_ring(0.95, 0.75, -1.2, -2.7, 0.16, 0.08, x), rect_ring(1.0, 0.8, -1.1, -2.65, 0.16, 0.6, x),
                 rect_ring(0.7, 0.6, -0.9, -1.8, 0.12, 1.25, x)], "armor", 1.6, 0.07, calm=0.9)
        p.piston((x, -1.75, 0.95), (cx + s * 0.5, -0.8, 1.9), 0.14)


def buttress_toe(p):
    cx = 2.05
    p.joint((cx - 1.25, 1.2, 0.46), (cx + 1.25, 1.2, 0.46), 0.42)
    for k in (-1, 0, 1):
        x, far = cx + k * 0.95, 3.1 if k == 0 else 2.8
        p.armor([rect_ring(0.72, 0.88, far, 1.3, 0.18, 0.08, x), rect_ring(0.7, 0.86, far - 0.05, 1.3, 0.18, 0.55, x),
                 rect_ring(0.5, 0.72, far - 0.9, 1.3, 0.14, 1.12, x)], "armor", 1.6, 0.07, calm=0.9, mats={(0, 0): "dark"})
        p.box((x, 2.1, 0.08), (0.62, 1.4, 0.14), "recess", 0.04)


def flap(p, i):
    """Hinged under the knee. Its inside is a grille that is lit when it is thrown open."""
    turn, long = FLAPS[i]
    with p.at(flap_at(i), rot=(0, 0, turn)):
        p.cyl((-0.5, 0, 0), (0.5, 0, 0), 0.18, "steel", 12)
        p.armor([rect_ring(0.5, 0.42, 0.26, 0.08, 0.06, -long), rect_ring(1.35, 1.1, 0.5, 0.06, 0.15, -long * 0.72), rect_ring(1.75, 1.4, 0.62, 0.06, 0.18, -long * 0.4),
                 rect_ring(1.15, 0.95, 0.4, 0.0, 0.12, -0.1)],
                "armor", 3.0, 0.07, calm=1.0, extra=0, mats={(0, k): "accent" for k in range(8)} | {(2, 0): "bone"})
        p.box((0, 0.0, -long * 0.46), (0.95, 0.1, long * 0.62), "heat", 0.02)
        for k in range(9):
            p.box((0, -0.05, -long * (0.18 + 0.07 * k)), (1.02, 0.1, 0.1), "dark", 0.02)
        for x in (-0.5, 0.5):
            p.beam((x, -0.05, -long * 0.13), (x, -0.05, -long * 0.8), 0.1, 0.12, "frame", 0.02)


# What there is -----------------------------------------------------------------------------------
def build_parts():
    made = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, seed=len(made))
        build(part)
        part.finish()
        made.append(part)

    def two(name, pivot, parent, build, own=False):
        """One on either side. Its parent is one of its own item's pieces on that side, or a piece in the middle."""
        for s, side in ((1, "R"), (-1, "L")):
            above = f"{name.split('/')[0]}/{parent}_{side}" if own else parent
            made.append(mirrored(build, f"{name}_{side}", pivot, above, s))

    two("thunderhead/hub", HUB, "torso", bearing)
    two("thunderhead/engine", HUB, "torso", slim_engine)
    for name, pivot, build in fins():
        two(f"thunderhead/{name}", pivot, "torso", build)

    two("stonemason/shoulder", mech.SHOULDER, "torso", stonemason_shoulder)
    two("stonemason/upper_arm", (4.05, -0.1, 13.0), "shoulder", stonemason_upper_arm, own=True)
    two("stonemason/forearm", mech.ELBOW, "upper_arm", stonemason_forearm, own=True)
    two("stonemason/shield", (0, 0, 9.9), "torso", shield)

    one("crucible/torso", (0, 0, 9.9), "pelvis", furnace)
    seen = set()
    for n, (at, out, row, w, long) in enumerate(hinges()):
        first = row not in seen
        seen.add(row)
        one(f"crucible/scale{n}", at, "crucible/torso", lambda p: scale(p, at, out, row, w, long, first))

    one("lookout/head", NECK, "torso", helm)
    one("lookout/visor", TEMPLE, "lookout/head", visor)

    two("buttress/thigh", mech.HIP, "pelvis", buttress_thigh)
    two("buttress/shin", mech.KNEE, "thigh", buttress_shin, own=True)
    two("buttress/foot", mech.ANKLE, "shin", buttress_foot, own=True)
    two("buttress/toe", mech.TOE, "foot", buttress_toe, own=True)
    for i in range(len(FLAPS)):
        two(f"buttress/flap{i}", flap_at(i), "shin", lambda p, i=i: flap(p, i), own=True)
    return made


def seen_together(made):
    """The pieces in lists that shade each other. What moves must not leave its shade on what stays."""
    moves = ("spine", "shield", "visor", "flap", "engine")
    groups = {}
    for part in made:
        item, name = part.name.split("/")
        base = name.removesuffix("_R").removesuffix("_L")
        groups.setdefault((item, name[-1] if name[-2:] in ("_L", "_R") else "", base if base.startswith(moves) else ""), []).append(part)
    return list(groups.values())
