"""The second set of weapons: Thresher, Chandelier, Stormglass, Loom and Floodgate for one hand,
Stampede, Carillon and Wolfpack for the shoulders. Plumbline, for both hands, is in plumbline.py.

Hand weapons are built with their grip at the origin and the muzzle toward +y. What moves is a piece
of its own, with its origin where it turns: crates/mech-art/src/mech.rs moves it.
"""

import math

from kit import V, rect_ring
from mech import quad

GRIP = (4.1, 0.5, 6.05)


def held(build):
    def placed(p):
        with p.at(GRIP):
            build(p)
    return placed


def grip(p):
    p.box((0, 0, -0.1), (0.26, 0.34, 1.2), "recess", 0.05)


def on(point):
    """A point of a hand weapon, on the mech."""
    return tuple(a + b for a, b in zip(GRIP, point))


def round_about(count, start=0.0):
    for i in range(count):
        t = 2 * math.pi * i / count + math.radians(start)
        yield V(math.cos(t), 0, math.sin(t))


# Thresher --------------------------------------------------------------------------------------
BORE = 1.5
# Fourteen barrels: five, four and five.
FOURTEEN = [((i - 2) * 0.54, 0.47) for i in range(5)] + [((i - 1.5) * 0.54, 0.0) for i in range(4)] + [((i - 2) * 0.54, -0.47) for i in range(5)]


@held
def thresher(p):
    """A scatter cannon as wide as a harvester, with the wheel that feeds it standing out of its back."""
    grip(p)
    p.armor([rect_ring(1.1, 1.0, 2.0, -2.0, 0.2, 0.5), rect_ring(1.9, 1.6, 2.4, -2.4, 0.35, 0.95),
             rect_ring(1.95, 1.6, 2.4, -2.4, 0.35, 1.9), rect_ring(1.2, 1.1, 1.7, -1.9, 0.25, 2.35)],
            "dark", 1.4, 0.08, mats={(1, 2): "armor", (1, 6): "armor", (2, 2): "accent", (2, 6): "accent"})
    # The slide the barrels kick back along: two rails and a buffer each side.
    for s in (1, -1):
        p.beam((s * 1.12, 0.4, 0.98), (s * 1.12, 5.0, 0.98), 0.26, 0.34, "frame", 0.05)
        p.beam((s * 1.12, 0.9, 1.92), (s * 1.12, 3.1, 1.92), 0.2, 0.24, "steel", 0.04)
        p.piston((s * 0.62, 0.6, 2.42), (s * 0.62, 3.0, 2.42), 0.15, 0.6)
        p.box((s * 0.62, 0.5, 2.36), (0.42, 0.6, 0.42), "frame", 0.06)
    p.box((0, 4.9, 0.74), (2.5, 0.34, 0.26), "frame", 0.06)
    p.beam((0, 1.6, 0.6), (0, 4.9, 0.68), 0.7, 0.3, "dark", 0.07)
    # Six drums of slugs on a wheel, half of it sunk into the gun.
    with p.at((0, -1.0, 2.35)):
        p.cyl((-0.86, 0, 0), (0.86, 0, 0), 0.34, "steel", 18)
        for i in range(6):
            t = math.radians(i * 60 + 12)
            y, z = 0.78 * math.cos(t), 0.78 * math.sin(t)
            p.lathe((-0.78, y, z), (0.78, y, z), [(0, 0.24, "steel"), (0.05, 0.35, "burnt"), (0.22, 0.35, "accent"), (0.62, 0.35, "dark"), (0.94, 0.35, "accent"),
                    (1.34, 0.35, "burnt"), (1.51, 0.35, "steel"), (1.56, 0.24)], "dark", 14)
        for s in (1, -1):
            p.lathe((s * 0.8, 0, 0), (s * 0.98, 0, 0), [(0, 0.6), (0.03, 0.92, "armor"), (0.11, 0.92, "steel"), (0.13, 0.5, "steel"), (0.18, 0.4)], "armor", 24)
            for i in range(6):
                t = math.radians(i * 60 + 42)
                p.bolt((s * 0.92, 0.72 * math.cos(t), 0.72 * math.sin(t)), (s, 0, 0), 0.08)
    p.beam((0, -2.1, 1.2), (0, -3.2, 0.9), 0.9, 0.8, "dark", 0.12, taper=(0.8, 0.8))
    p.box((0, -3.25, 0.88), (0.95, 0.3, 1.0), "recess", 0.08)
    for s in (1, -1):
        p.pipe([(s * 0.75, -2.0, 0.8), (s * 1.05, -0.8, 0.62), (s * 0.9, 1.4, 0.7)], 0.1, "recess", ribs=1)
        p.greebles(quad((s * 1.0, 1.0, 1.15), (s * 0.95, -1.6, 1.15), (s * 0.95, -1.6, 1.75), (s * 1.0, 1.0, 1.75))[::s], 5, hmax=0.12, smax=0.4)
    p.mark((5, 0.5, 1.45), (-1, 0, 0), (0, 0, 1), 1.4, 0.35, "code")


@held
def thresher_barrel(p):
    with p.at((0, 0, BORE)):
        # A sleeve round all of them, open in front, with slots down its sides.
        p.box((0, 3.0, 0), (2.74, 0.9, 1.62), "dark", 0.14)
        p.box((0, 2.98, 0), (2.86, 0.34, 1.74), "accent", 0.12)
        for z in (1, -1):
            p.beam((0, 3.4, z * 0.82), (0, 5.55, z * 0.82), 2.5, 0.16, "armor", 0.05)
            for x in (-0.8, 0, 0.8):
                p.beam((x, 3.55, z * 0.92), (x, 5.35, z * 0.92), 0.5, 0.1, "bone" if x else "dark", 0.03)
        for s in (1, -1):
            for y in (3.75, 4.35, 4.95):
                p.box((s * 1.36, y, 0), (0.12, 0.26, 1.5), "armor", 0.04)
            p.beam((s * 1.36, 3.4, 0.62), (s * 1.36, 5.5, 0.62), 0.14, 0.4, "armor", 0.04, up=(s, 0, 0))
            p.beam((s * 1.36, 3.4, -0.62), (s * 1.36, 5.5, -0.62), 0.14, 0.4, "armor", 0.04, up=(s, 0, 0))
        p.box((0, 4.3, 0), (2.3, 1.8, 1.2), "recess", 0.05)
        # The choke: a heavy lip with tines, like the comb of a harvester.
        for z in (1, -1):
            p.box((0, 5.75, z * 0.86), (3.0, 0.5, 0.36), "bone", 0.09)
            for i in range(6):
                x = (i - 2.5) * 0.54
                p.beam((x, 5.9, z * 0.9), (x, 6.95, z * 0.74), 0.2, 0.28, "burnt", 0.04, taper=(0.45, 0.4))
        for s in (1, -1):
            p.box((s * 1.42, 5.75, 0), (0.3, 0.5, 1.5), "bone", 0.08)
            p.bolt((s * 1.58, 5.75, 0.4), (s, 0, 0), 0.08)
            p.bolt((s * 1.58, 5.75, -0.4), (s, 0, 0), 0.08)
        for x, z in FOURTEEN:
            p.lathe((x, 3.2, z), (x, 6.3, z), [(0, 0.2), (2.0, 0.21), (2.2, 0.245, "burnt"), (3.05, 0.245, "burnt"), (3.1, 0.22, "burnt"),
                    (3.1, 0.175, "recess"), (2.3, 0.16, "recess")], "steel", 12)


# Chandelier ------------------------------------------------------------------------------------
CROWN = 1.55


@held
def chandelier(p):
    """A gun that throws a lamp over the enemy's head: its shells hang round the breech like candles."""
    grip(p)
    p.armor([rect_ring(0.95, 0.9, 2.2, -1.6, 0.18, 0.5), rect_ring(1.35, 1.25, 2.6, -2.0, 0.28, 0.95),
             rect_ring(1.4, 1.3, 2.6, -2.0, 0.28, 2.0), rect_ring(0.9, 0.85, 2.2, -1.4, 0.2, 2.4)],
            "dark", 1.4, 0.08, mats={(1, 2): "bone", (1, 6): "bone", (2, 0): "accent"})
    # The crown: eight shells on a wheel about the bore, noses forward, each with its embers showing.
    for y in (-2.1, -3.7):
        p.lathe((0, y, CROWN), (0, y + 0.24, CROWN), [(0, 0.95), (0.03, 1.5), (0.21, 1.5), (0.24, 0.95)], "frame" if y > -3 else "armor", 32)
    p.lathe((0, -4.3, CROWN), (0, -1.8, CROWN), [(0, 0.3), (0.15, 0.62, "dark"), (0.6, 0.62, "steel"), (0.7, 0.5, "frame"), (2.5, 0.5)], "dark", 20)
    for o in round_about(8, 22.5):
        c = V(0, 0, CROWN) + o * 1.2
        p.lathe(c + V(0, -4.0, 0), c + V(0, -0.9, 0), [(0, 0.24, "steel"), (0.06, 0.38, "burnt"), (0.3, 0.4, "accent"), (0.62, 0.4, "dark"), (1.5, 0.4, "steel"),
                (1.58, 0.33, "heat"), (1.72, 0.33, "steel"), (1.8, 0.4, "dark"), (2.0, 0.4, "steel"), (2.06, 0.33, "heat"), (2.2, 0.33, "steel"), (2.28, 0.4, "bone"),
                (2.6, 0.32, "bone"), (2.95, 0.16, "steel"), (3.1, 0.05)], "dark", 12)
        p.beam(V(0, -2.0, CROWN) + o * 1.44, V(0, -3.6, CROWN) + o * 1.44, 0.3, 0.1, "armor", 0.03, up=o)
    # The cradle under the barrel, and the arc that sets how high it throws.
    for s in (1, -1):
        p.piston((s * 0.5, 0.8, 2.72), (s * 0.5, 4.4, 2.72), 0.18, 0.6)
        p.box((s * 0.5, 0.7, 2.6), (0.44, 0.7, 0.44), "frame", 0.07)
        p.beam((s * 0.72, 2.0, 0.8), (s * 0.72, 4.8, 0.86), 0.26, 0.36, "dark", 0.06)
    p.box((0, 4.75, 0.72), (1.8, 0.4, 0.36), "frame", 0.07)
    p.lathe((0.72, 0.4, CROWN), (0.96, 0.4, CROWN), [(0, 0.8), (0.03, 0.9, "steel"), (0.16, 0.9, "steel"), (0.19, 0.62, "recess"), (0.2, 0.5, "steel"), (0.24, 0.3)], "steel", 24)
    for i in range(7):
        t = math.radians(20 + i * 23)
        p.box((0.98, 0.4 + 0.76 * math.cos(t), CROWN + 0.76 * math.sin(t)), (0.05, 0.07, 0.2), "hazard", 0.01, rot=(math.degrees(t) - 90, 0, 0))
    p.box((-0.72, 0.6, 2.35), (0.36, 1.3, 0.46), "dark", 0.07)
    p.cyl((-0.72, 1.2, 2.35), (-0.72, 1.38, 2.35), 0.15, "sensor", 14)
    p.pipe([(-0.6, -1.6, 0.9), (-0.95, -0.4, 0.75), (-0.85, 1.6, 0.85)], 0.1, "recess", ribs=1)
    p.mark((-5, 1.0, 1.45), (1, 0, 0), (0, 0, 1), 1.4, 0.35, "name")


@held
def chandelier_barrel(p):
    # Eight-sided and stepped, with a mouth that opens like a flower.
    p.lathe((0, 1.8, CROWN), (0, 8.6, CROWN),
            [(0, 0.7), (0.9, 0.7, "dark"), (1.0, 0.92, "armor"), (2.7, 0.88, "steel"), (2.8, 0.98, "accent"), (3.15, 0.98, "steel"), (3.25, 0.78, "armor"),
             (4.9, 0.72, "steel"), (5.0, 0.86, "dark"), (5.4, 0.9, "bone"), (6.6, 1.28, "burnt"), (6.8, 1.26, "burnt"), (6.72, 1.08, "recess"), (5.2, 0.62, "recess"), (4.2, 0.58, "recess")],
            "steel", 8)
    # The shell that waits in it, with its embers showing.
    p.lathe((0, 5.6, CROWN), (0, 7.75, CROWN), [(0, 0.5), (0.5, 0.52, "steel"), (0.56, 0.46, "heat"), (0.8, 0.46, "steel"), (0.86, 0.52, "bone"), (1.3, 0.42, "accent"), (1.5, 0.34, "bone"),
            (1.95, 0.12, "steel"), (2.15, 0.04)], "dark", 18)
    for o in round_about(8, 22.5):
        # Petals over the mouth, and straps down the corners.
        p.beam(V(0, 7.1, CROWN) + o * 1.0, V(0, 9.0, CROWN) + o * 1.46, 0.62, 0.16, "bone", 0.05, up=o, taper=(0.55, 0.7))
        p.beam(V(0, 3.0, CROWN) + o * 0.92, V(0, 4.4, CROWN) + o * 0.9, 0.12, 0.12, "frame", 0.02, up=o)
        p.box(V(0, 6.55, CROWN) + o * 0.72, (0.2, 0.5, 0.2), "heat", 0.03, rot=(0, -math.degrees(math.atan2(o.z, o.x)), 0))
    p.box((0, 5.1, CROWN + 1.0), (0.24, 0.5, 0.5), "dark", 0.05)
    p.box((0, 4.6, CROWN - 0.92), (1.2, 0.4, 0.44), "frame", 0.07)


# Stormglass ------------------------------------------------------------------------------------
STORM = (0, 3.9, 1.6)


@held
def stormglass(p):
    """A storm in a ball of glass, held in claws, with nothing in front of it but where it wants to go."""
    grip(p)
    _, y, z = STORM
    p.armor([rect_ring(0.9, 0.85, 1.6, -1.8, 0.18, 0.5), rect_ring(1.45, 1.3, 1.9, -2.1, 0.3, 1.0),
             rect_ring(1.45, 1.3, 1.8, -2.1, 0.3, 2.1), rect_ring(0.8, 0.8, 1.1, -1.6, 0.2, 2.55)],
            "dark", 1.3, 0.07, mats={(1, 2): "armor", (1, 6): "armor", (2, 2): "bone", (2, 6): "bone", (1, 0): "accent"})
    # Stacks of pale insulators, as on a power line: two behind and one up the middle.
    for x, zz, a, b in ((0.62, 1.2, -1.9, -4.4), (-0.62, 1.2, -1.9, -4.4), (0, 2.25, -1.4, -3.9)):
        prof = [(0, 0.2, "steel")]
        for i in range(6):
            t = 0.25 + i * 0.34
            prof += [(t, 0.22, "bone"), (t + 0.08, 0.5, "bone"), (t + 0.2, 0.42, "bone"), (t + 0.26, 0.22, "steel")]
        prof += [(2.3, 0.2, "steel"), (2.34, 0.34, "steel"), (2.5, 0.3)]
        p.lathe((x, a, zz), (x, b, zz), prof, "bone", 16)
    p.pipe([(0.62, -4.3, 1.2), (0.7, -4.75, 1.8), (0, -4.3, 2.3), (-0.7, -4.75, 1.8), (-0.62, -4.3, 1.2)], 0.1, "chrome")
    # The collar the claws grow from.
    p.lathe((0, 1.7, z), (0, 2.9, z), [(0, 0.7), (0.1, 0.98, "armor"), (0.5, 1.02, "accent"), (0.66, 1.02, "steel"), (0.74, 0.86, "recess"), (0.9, 0.8, "sensor"),
            (1.0, 0.7, "steel"), (1.2, 0.36)], "steel", 28)
    # The ball: dark glass, with the lightning in it frozen where it ran.
    p.lathe((0, y - 1.0, z), (0, y + 1.0, z), [(1.0 - math.cos(math.radians(a)), max(0.02, math.sin(math.radians(a)))) for a in range(0, 181, 15)], "recess", 24)
    def spot(lat, lon, r):
        lat = math.radians(lat)
        return V(0, y, z) + V(math.sin(lat) * math.cos(lon), -math.cos(lat), math.sin(lat) * math.sin(lon)) * r

    def flash(a, b, wide):
        out = ((a + b) / 2 - V(0, y, z)).normalized()
        along = (b - a).normalized()
        side = out.cross(along) * wide / 2
        a, b = a - along * 0.03, b + along * 0.03
        p.plate([a - side, b - side, b + side, a + side], "sensor", 0.03, 0, 0.01, n=out)

    for i in range(9):
        last = None
        for k in range(9):
            lat, lon = 14 + k * 18.5, math.radians(i * 40) + 0.27 * ((k * 7 + i * 5) % 5 - 2) / 2
            at = spot(lat, lon, 0.99)
            if last:
                flash(last, at, 0.15 if i % 3 == 0 else 0.09)
                if k % 3 == i % 3 and k < 8:
                    flash(at, spot(lat + 11, lon + 0.38, 0.99), 0.06)
            last = at
    # Three claws, each in two joints, that end in polished balls.
    for o in round_about(3, 90):
        root, knee, wrist, tip = (V(0, 0, z) + o * r + V(0, yy, 0) for r, yy in ((0.95, 2.1), (1.72, 3.5), (1.6, 5.4), (0.72, 8.1)))
        p.beam(root, knee, 0.62, 0.42, "dark", 0.08, up=o)
        p.beam(root + o * 0.2, knee + o * 0.22, 0.42, 0.2, "armor", 0.05, up=o)
        p.beam(knee, wrist, 0.5, 0.36, "armor", 0.08, up=o)
        p.beam(knee + V(0, 0.3, 0) + o * 0.18, wrist - V(0, 0.3, 0) + o * 0.18, 0.3, 0.12, "accent", 0.03, up=o)
        p.beam(wrist, tip, 0.4, 0.3, "steel", 0.05, up=o, taper=(0.35, 0.4))
        side = V(-o.z, 0, o.x)
        for at in (knee, wrist):
            p.cyl(at - side * 0.36, at + side * 0.36, 0.27, "frame", 14)
        p.lathe(tip - V(0, 0.2, 0), tip + V(0, 0.34, 0), [(0, 0.08), (0.08, 0.2), (0.2, 0.26), (0.34, 0.26), (0.46, 0.18), (0.54, 0.03)], "chrome", 14)
        for k in (0.22, 0.42, 0.62):
            q = wrist.lerp(tip, k)
            p.lathe(q, q + (tip - wrist).normalized() * 0.16, [(0, 0.22), (0.04, 0.36 - k * 0.12), (0.12, 0.36 - k * 0.12), (0.16, 0.22)], "bone", 12)
    for s in (1, -1):
        p.pipe([(s * 0.6, -1.8, 0.8), (s * 0.98, -0.4, 0.75), (s * 0.95, 1.2, 0.95), (s * 0.7, 2.0, 1.1)], 0.11, "accent" if s > 0 else "recess", ribs=s < 0)
    for i in range(5):
        p.box((0, -0.9 + i * 0.4, 2.64), (0.8, 0.12, 0.34), "steel", 0.02)
    p.mark((5, 0.0, 1.55), (-1, 0, 0), (0, 0, 1), 1.0, 0.5, "danger")


@held
def stormglass_rotor(p):
    """A wheel of collectors that runs round the ball."""
    with p.at(STORM):
        p.lathe((0, -0.2, 0), (0, 0.2, 0), [(0, 1.16), (0.06, 1.3), (0.34, 1.3), (0.4, 1.16)], "chrome", 32, closed=True)
        for i, o in enumerate(round_about(6)):
            p.beam(o * 1.22 + V(0, -0.5, 0), o * 1.22 + V(0, 0.5, 0), 0.3, 0.22, "burnt" if i % 2 else "dark", 0.05, up=o)
            p.box(o * 1.08, (0.12, 0.5, 0.12), "heat", 0.02, rot=(0, -math.degrees(math.atan2(o.z, o.x)), 0))


# Loom ------------------------------------------------------------------------------------------
WARP = 1.45
FAN = 2.3      # how far ahead of the grip the two halves hinge


@held
def loom(p):
    """Eight needles side by side, each fed by a spool of light at the back."""
    grip(p)
    p.armor([rect_ring(1.3, 1.1, 1.7, -1.8, 0.2, 0.5), rect_ring(2.5, 1.9, 2.1, -2.2, 0.45, 1.0),
             rect_ring(2.5, 1.9, 2.0, -2.1, 0.45, 1.75), rect_ring(1.5, 1.3, 1.2, -1.7, 0.25, 2.15)],
            "dark", 1.4, 0.07, mats={(1, i): "armor" for i in (1, 2, 6, 7)} | {(1, 0): "accent", (2, 0): "bone", (2, 1): "bone", (2, 7): "bone"})
    # Four spools a side would be too many to see: two, wound with light.
    for s in (1, -1):
        for x, z in ((0.5, 1.95), (0.92, 0.95)):
            p.lathe((s * x, -1.9, z), (s * x, -4.0, z), [(0, 0.2, "steel"), (0.05, 0.52, "armor"), (0.2, 0.52, "steel"), (0.24, 0.36, "sensor"), (0.9, 0.42, "sensor"), (1.55, 0.36, "steel"),
                    (1.6, 0.52, "armor"), (1.78, 0.52, "steel"), (1.86, 0.24, "steel"), (2.1, 0.16)], "steel", 20)
        p.pipe([(s * 0.92, -3.9, 0.95), (s * 1.35, -3.6, 1.2), (s * 1.32, -2.0, 1.5), (s * 1.1, -0.6, 1.95), (s * 0.7, 1.2, 1.95)], 0.09, "recess", ribs=1)
        # The bracket each half hangs in.
        for z in (0.72, 2.12):
            p.beam((s * 0.55, 1.0, z), (s * 0.68, FAN + 0.2, z), 0.7, 0.24, "frame", 0.06)
        p.cyl((s * 0.68, FAN, 0.56), (s * 0.68, FAN, 2.3), 0.2, "steel", 16)
        # The ram that opens it.
        p.piston((s * 1.24, 0.2, 1.4), (s * 1.3, 2.2, 1.4), 0.12)
    p.box((0, 0.2, 2.32), (0.34, 1.6, 0.4), "dark", 0.06)
    p.cyl((0, 0.95, 2.36), (0, 1.14, 2.36), 0.14, "sensor", 12)
    p.mark((0, -0.6, 6), (0, 0, -1), (0, 1, 0), 0.9, 0.24, "code")


def fan(s):
    """Half of the needles. They lie parallel until it swings outward."""
    @held
    def build(p):
        with p.at((s * 0.68, FAN, WARP)):
            p.box((s * 0.02, 0.1, 0), (1.1, 0.7, 1.1), "armor", 0.12)
            p.armor([rect_ring(1.1, 0.8, 1.7, 0.1, 0.16, -0.44, s * 0.06), rect_ring(1.24, 0.9, 1.9, 0.1, 0.18, 0, s * 0.06), rect_ring(1.1, 0.8, 1.7, 0.1, 0.16, 0.44, s * 0.06)],
                    "bone", 1.3, 0.06, calm=0.95, extra=0.1)
            for i in range(4):
                x = s * (-0.5 + i * 0.345)
                far = 6.9 - i * 0.55
                z = 0.17 if i % 2 else -0.17
                p.lathe((x, 1.4, z), (x, far, z), [(0, 0.19, "dark"), (0.9, 0.17, "steel"), (0.96, 0.1, "sensor"), (far - 2.6, 0.085, "steel"), (far - 2.55, 0.16, "dark"),
                        (far - 1.7, 0.14, "steel"), (far - 1.5, 0.05, "sensor"), (far - 1.4, 0.03)], "steel", 10)
                for k in range(4):
                    y = 2.75 + k * (far - 4.4) / 3
                    p.lathe((x, y, z), (x, y + 0.14, z), [(0, 0.1), (0.03, 0.165), (0.11, 0.165), (0.14, 0.1)], "steel", 10)
            # Combs that hold them apart.
            for y in (2.5, 3.8):
                p.box((s * 0.02, y, 0), (1.34, 0.2, 0.2), "dark", 0.04)
            # The outer edge is armored, like the guard of a hand.
            for a, b, paint in ((1.7, 3.0, "armor"), (3.05, 4.3, "accent"), (4.35, 5.4, "armor")):
                p.beam((s * (0.86 - a * 0.01), a, 0), (s * (0.86 - b * 0.02), b, 0), 0.16, 0.66 - a * 0.05, paint, 0.05, up=(0, 0, 1), taper=(1, 0.86))
    return build


# Floodgate -------------------------------------------------------------------------------------
FACE = 2.25   # how far ahead of the grip the shield stands
HEART = 0.75  # and how far above it its middle is


@held
def floodgate(p):
    """A sluice in a dam: a slab with a furnace mouth in it, that two leaves shut."""
    grip(p)
    # What joins it to the fist.
    p.beam((0, 0.2, 0.62), (0, 1.7, 0.75), 0.9, 0.5, "frame", 0.1)
    p.beam((0, 0.2, -0.85), (0, 1.7, -0.6), 0.7, 0.4, "frame", 0.08)
    for s in (1, -1):
        p.piston((s * 0.5, 0.1, 0.7), (s * 1.0, 1.75, 2.3), 0.13)
    with p.at((0, FACE, HEART)):
        # A dark core, the frame round it, and the mouth: bars with the swallowed fire between them.
        p.box((0, -0.42, 0), (2.5, 0.5, 4.6), "recess", 0.1)
        for x in (-0.84, -0.42, 0, 0.42, 0.84):
            p.box((x, -0.14, 0), (0.2, 0.1, 2.3), "sensor", 0.02)
        for x in (-1.05, -0.63, -0.21, 0.21, 0.63, 1.05):
            p.beam((x, 0.02, -1.25), (x, 0.02, 1.25), 0.13, 0.42, "steel", 0.03, up=(0, 1, 0))
        for z in (-0.62, 0, 0.62):
            p.box((0, -0.06, z), (2.2, 0.14, 0.1), "burnt", 0.02)
        for s in (1, -1):
            with p.at(scale=(s, 1, 1)):
                # Side towers, raked back, with vents that let off what it can't hold.
                p.armor([rect_ring(0.4, 0.5, 0.1, -0.7, 0.1, -3.7, 1.0), rect_ring(0.85, 0.9, 0.5, -0.75, 0.18, -2.0, 1.62), rect_ring(0.95, 1.0, 0.6, -0.75, 0.2, 0, 1.75),
                         rect_ring(0.85, 0.9, 0.45, -0.75, 0.18, 2.1, 1.66), rect_ring(0.5, 0.6, 0.0, -0.75, 0.12, 3.9, 1.2)],
                        "armor", 2.0, 0.09, calm=0.85, extra=0.2, mats={(1, 0): "bone", (2, 0): "bone", (1, 7): "accent", (2, 7): "accent", (0, 4): "dark", (3, 4): "dark"})
                p.box((2.28, -0.12, 0), (0.18, 0.66, 3.2), "dark", 0.06)
                for z in (-1.2, -0.6, 0, 0.6, 1.2):
                    p.box((2.36, -0.12, z), (0.08, 0.44, 0.3), "heat", 0.02)
                    p.box((2.42, -0.12, z + 0.24), (0.22, 0.6, 0.1), "steel", 0.03, rot=(0, 20, 0))
                p.beam((1.24, 0.12, -2.7), (1.24, 0.12, 2.8), 0.14, 0.2, "chrome", 0.03, up=(0, 1, 0))   # the leaves run on these
                p.pipe([(0.9, -0.75, 2.4), (1.25, -1.1, 1.4), (1.2, -1.1, -0.6), (0.8, -0.75, -1.8)], 0.13, "recess", ribs=1)
                p.lathe((0.75, -0.6, 1.0), (0.75, -1.25, 1.0), [(0, 0.5), (0.08, 0.56, "accent"), (0.35, 0.56, "steel"), (0.42, 0.4, "sensor"), (0.5, 0.3, "steel"), (0.62, 0.1)], "dark", 18)
        # Above and below the mouth it is solid. The leaves slide out over this.
        for s in (1, -1):
            rings = [rect_ring(2.3, 2.3, 0.18, -0.7, 0.12, s * 1.5), rect_ring(2.2, 2.2, 0.16, -0.7, 0.14, s * 2.6), rect_ring(1.3, 1.4, -0.15, -0.7, 0.12, s * 3.75)]
            p.armor(rings if s > 0 else rings[::-1], "armor", 1.6, 0.08, calm=0.9, extra=0.15, mats={(0 if s > 0 else 1, 0): "dark", (1 if s > 0 else 0, 0): "accent"})
        p.greebles(quad((-1.1, -0.68, 2.1), (1.1, -0.68, 2.1), (1.1, -0.68, -2.0), (-1.1, -0.68, -2.0)), 12, hmax=0.25, smax=0.6)
        p.mark((1.75, 6, 0.9), (0, -1, 0), (0, 0, 1), 0.5, 0.38, "number")


def leaf(up):
    """One of the two leaves. Shut, they meet in the middle."""
    @held
    def build(p):
        with p.at((0, FACE, HEART), scale=(1, 1, up)):
            p.box((0, 0.42, 0.86), (2.56, 0.26, 1.66), "dark", 0.08)
            p.plate([V(-1.2, 0.55, 0.14), V(1.2, 0.55, 0.14), V(1.2, 0.55, 1.62), V(-1.2, 0.55, 1.62)][::-1], "armor", 0.12, 0.02, 0.05, n=V(0, 1, 0))
            for x in (-0.78, 0, 0.78):
                p.box((x, 0.72, 0.9), (0.3, 0.16, 1.4), "bone" if x else "accent", 0.05)
            # A lip of teeth that mesh with the other leaf.
            p.box((0, 0.5, 0.1), (2.5, 0.42, 0.22), "steel", 0.05)
            for i in range(5):
                x = (i - 2 + (0.25 if up > 0 else -0.25)) * 0.5
                p.box((x, 0.72, 0.06), (0.24, 0.12, 0.3), "steel", 0.03)
            for s in (1, -1):
                p.box((s * 1.24, 0.26, 1.2), (0.3, 0.3, 0.5), "frame", 0.05)
                p.bolt((s * 1.05, 0.66, 1.5), (0, 1, 0), 0.07)
    return build


# Stampede --------------------------------------------------------------------------------------
HERD = (4.3, -0.2, 16.35)
# Twenty tubes: thirteen round seven.
TWENTY = [(1.06, 360 / 13 * i) for i in range(13)] + [(0.52, 60 * i) for i in range(6)] + [(0.0, 0)]


def stampede(p):
    """The cradle that a great revolving drum of rockets lies in."""
    x, y, z = HERD
    for at, w in ((-1.5, 0.34), (0.35, 0.34)):
        p.lathe((x, y + at, z), (x, y + at + w, z), [(0, 1.42), (0.0, 1.58), (0.06, 1.66), (w - 0.06, 1.66), (w, 1.58), (w, 1.42)], "frame", 32, closed=True)
        p.box((x, y + at + w / 2, z - 1.5), (1.9, w + 0.1, 0.5), "frame", 0.08)
    # Armor over the lower half and the outer side; above, the drum is bare.
    for a, paint in ((-28, "armor"), (-72, "bone"), (-118, "dark"), (-162, "armor"), (16, "accent")):
        t = math.radians(a)
        o = V(math.cos(t), 0, math.sin(t))
        c = V(x, y, z)
        for y0, y1 in ((-1.62, 0.0), (0.06, 1.16)):
            p.beam(c + o * 1.68 + V(0, y0, 0), c + o * 1.68 + V(0, y1, 0), 1.24, 0.18, paint, 0.06, up=o)
        p.bolt(c + o * 1.8 + V(0, 0.9, 0) + V(-o.z, 0, o.x) * 0.45, o, 0.07)
        p.bolt(c + o * 1.8 + V(0, -1.4, 0) - V(-o.z, 0, o.x) * 0.45, o, 0.07)
    # The motor that turns it, and the box that takes the blast out behind.
    p.lathe((x, y - 1.9, z), (x, y - 2.6, z), [(0, 0.9), (0.06, 1.3, "dark"), (0.3, 1.3, "steel"), (0.36, 1.05, "recess"), (0.4, 0.7, "steel"), (0.7, 0.5)], "steel", 26)
    for s in (1, -1):
        p.nozzle((x + s * 0.72, y - 2.1, z - 0.7), (s * 0.3, -1, -0.2), 0.42, 0.6, 8, glow=False)
        p.beam((x + s * 0.85, y - 1.2, z - 1.55), (x + s * 0.6, y - 0.9, 14.75), 0.4, 0.7, "dark", 0.08)
    p.box((x + 1.62, y - 0.6, z + 0.95), (0.4, 1.1, 0.5), "dark", 0.08)
    p.cyl((x + 1.62, y - 0.02, z + 0.95), (x + 1.62, y + 0.14, z + 0.95), 0.16, "sensor", 14)
    p.box((4.15, -0.3, 14.8), (1.9, 2.1, 0.4), "frame", 0.1)
    p.mark((9, y + 0.62, z - 0.86), (-1, 0, 0.3), (0, 0, 1), 0.8, 0.2, "code")


def stampede_drum(p):
    with p.at(HERD):
        p.lathe((0, -1.8, 0), (0, 1.3, 0), [(0, 0.9, "dark"), (0.05, 1.32, "dark"), (0.3, 1.36, "steel"), (0.4, 1.28, "armor"), (1.6, 1.28, "steel"), (1.7, 1.36, "accent"), (1.95, 1.36, "steel"),
                (2.05, 1.28, "armor"), (2.9, 1.28, "steel"), (2.95, 1.37, "steel"), (3.1, 1.35, "recess"), (3.02, 1.28, "recess"), (2.9, 0.1, "recess")], "armor", 26)
        for r, a in TWENTY:
            t = math.radians(a)
            x, z = r * math.cos(t), r * math.sin(t)
            p.lathe((x, 0.9, z), (x, 1.42, z), [(0, 0.24), (0.48, 0.24), (0.52, 0.225), (0.5, 0.19, "recess"), (0.0, 0.19, "recess")], "steel", 12, closed=True)
            p.lathe((x, 0.9, z), (x, 1.62, z), [(0, 0.17, "armor"), (0.3, 0.17, "accent"), (0.42, 0.17, "steel"), (0.62, 0.09, "steel"), (0.72, 0.01)], "bone", 10)


# Carillon --------------------------------------------------------------------------------------
BELFRY = (4.25, -0.9, 15.3)
RAKE = 26.0   # how far the tubes lean forward from straight up, in degrees
PIPES = ((-0.66, -0.62, 4.5), (0.66, -0.62, 4.1), (-0.66, 0.66, 3.7), (0.66, 0.66, 3.3))


def leaning(p):
    return p.at(BELFRY, (-RAKE, 0, 0))


def carillon(p):
    """The bed four mortars stand in, and the arms that take their kick."""
    p.box((4.2, -0.4, 14.8), (2.1, 2.3, 0.44), "frame", 0.1)
    for s in (1, -1):
        p.beam((4.25 + s * 1.2, 0.5, 14.9), (4.25 + s * 1.42, 0.35, 16.6), 0.4, 0.7, "dark", 0.08)
        p.beam((4.25 + s * 1.1, -1.2, 14.9), (4.25 + s * 1.42, 0.1, 16.5), 0.36, 0.5, "frame", 0.07)
        p.joint((4.25 + s * 1.28, 0.2, 16.5), (4.25 + s * 1.62, 0.2, 16.5), 0.42, n=14)
    with leaning(p):
        p.armor([rect_ring(2.3, 2.3, 1.15, -1.1, 0.3, -0.5), rect_ring(2.75, 2.75, 1.4, -1.36, 0.36, 0.1), rect_ring(2.75, 2.75, 1.4, -1.36, 0.36, 0.75)],
                "armor", 1.7, 0.09, calm=0.85, mats={(0, i): "dark" for i in range(8)} | {(1, 0): "accent", (1, 2): "bone", (1, 6): "bone"}, caps=("dark", "recess"))
        for s in (1, -1):
            for y in (-0.9, 0.95):
                p.piston((s * 1.32, y, 0.5), (s * 1.32, y, 2.2), 0.11, 0.6)
    p.pipe([(3.4, -1.9, 15.2), (3.3, -2.0, 15.9), (3.7, -1.5, 16.3)], 0.12, "recess", ribs=1)
    p.mark((9, -0.7, 15.7), (-1, 0, 0), (0, 0, 1), 1.0, 0.25, "name")


def carillon_tubes(p):
    """Four pipes of four lengths, each with a mouth like a bell."""
    with leaning(p):
        for i, (x, y, top) in enumerate(PIPES):
            p.lathe((x, y, 0.5), (x, y, top + 0.5),
                    [(0, 0.5), (0.4, 0.56, "dark"), (1.0, 0.56, "steel"), (1.06, 0.5, "armor"), (top - 1.3, 0.47, "steel"), (top - 1.26, 0.56, "accent"), (top - 0.95, 0.56, "steel"),
                     (top - 0.9, 0.5, "bone"), (top - 0.35, 0.56, "bone"), (top - 0.08, 0.71, "burnt"), (top, 0.71, "burnt"), (top - 0.02, 0.58, "recess"), (top - 0.5, 0.42, "recess"),
                     (top - 1.6, 0.4, "recess")], "steel", 20)
            # The nose of the shell that waits in it.
            p.lathe((x, y, top - 0.9), (x, y, top + 0.32), [(0, 0.36), (0.3, 0.37, "accent"), (0.45, 0.35, "dark"), (0.95, 0.16, "steel"), (1.22, 0.04)], "dark", 14)
            for k in range(3):
                t = math.radians(k * 120 + 40 + i * 30)
                o = V(math.cos(t), math.sin(t), 0)
                p.beam(V(x, y, 1.6) + o * 0.5, V(x, y, top - 0.8) + o * 0.48, 0.14, 0.1, "frame", 0.02, up=o)
        # Yokes that tie them together, so that they move as one.
        for z, w in ((1.75, 0.3), (2.75, 0.24)):
            p.box((0, 0.02, z), (2.42, 0.3, w), "frame", 0.07)
            p.box((0, 0.02, z), (0.3, 2.3, w), "frame", 0.07)
        for s in (1, -1):
            p.beam((s * 1.24, 0.0, 1.6), (s * 1.24, 0.0, 3.0), 0.9, 0.16, "armor", 0.05, up=(s, 0, 0))
            p.beam((s * 1.33, 0.0, 1.8), (s * 1.33, 0.0, 2.8), 0.5, 0.06, "accent", 0.02, up=(s, 0, 0))


# Wolfpack --------------------------------------------------------------------------------------
KENNEL = (4.3, -0.3, 0)
DENS = (15.5, 16.54, 17.58)   # how high each of the three waits


def wolfpack(p):
    """Three berths one over another, open in front, each with a rail to be thrown from."""
    x, y, _ = KENNEL
    p.box((4.15, -0.3, 14.76), (1.9, 2.1, 0.36), "frame", 0.1)
    # A spine behind, with the charging arms.
    p.armor([rect_ring(1.5, 1.3, y - 1.35, y - 2.3, 0.22, 14.75, x), rect_ring(1.8, 1.6, y - 1.35, y - 2.5, 0.28, 15.8, x), rect_ring(1.7, 1.5, y - 1.35, y - 2.45, 0.26, 17.5, x),
             rect_ring(1.0, 0.9, y - 1.4, y - 2.1, 0.18, 18.5, x)], "armor", 1.7, 0.08, calm=0.85, mats={(1, 4): "accent", (0, 0): "dark", (1, 0): "dark", (2, 0): "dark"}, vents=((1, 3), (1, 5)))
    for z in DENS:
        under = z - 0.5
        p.beam((x, y - 1.5, under), (x, y + 1.25, under), 0.5, 0.16, "steel", 0.04)
        for s in (1, -1):
            p.beam((x + s * 0.24, y - 1.2, under + 0.09), (x + s * 0.24, y + 1.2, under + 0.09), 0.07, 0.08, "chrome", 0.01)
            p.beam((x + s * 0.62, y - 1.45, under - 0.02), (x + s * 0.2, y + 0.5, under - 0.04), 0.14, 0.16, "frame", 0.03)
        p.cyl((x, y - 1.5, z), (x, y - 1.22, z), 0.2, "sensor", 14)
        p.box((x, y + 1.3, under), (0.6, 0.14, 0.2), "hazard", 0.03)
    # Posts down the sides and a roof.
    for s in (1, -1):
        p.beam((x + s * 1.42, y - 1.2, 14.9), (x + s * 1.42, y - 0.9, 18.3), 0.24, 0.62, "dark", 0.06, up=(s, 0, 0))
        p.beam((x + s * 1.52, y - 1.12, 15.4), (x + s * 1.52, y - 0.95, 17.7), 0.1, 0.44, "armor", 0.03, up=(s, 0, 0))
        p.beam((x + s * 1.42, y - 1.05, 14.86), (x + s * 0.9, y - 0.4, 14.86), 0.3, 0.3, "frame", 0.05)
    p.armor([rect_ring(2.5, 2.9, y + 0.7, y - 1.7, 0.4, 18.24, x), rect_ring(2.1, 2.5, y + 0.3, y - 1.8, 0.35, 18.56, x)], "armor", 1.7, 0.07, calm=0.9, caps=("recess", "bone"), mats={(0, 0): "accent"})
    p.beam((x + 0.9, y - 1.6, 18.5), (x + 1.05, y - 2.0, 19.9), 0.08, 0.16, "armor", 0.02, taper=(0.5, 0.5))


def drone(i):
    """A small jet, all engine and gun, with its origin in its middle. The game flies these too."""
    def build(p):
        with p.at((KENNEL[0], KENNEL[1], DENS[i]), scale=(1.17, 1.17, 1.17)):
            # The body: a wedge with one eye.
            p.armor([rect_ring(0.5, 0.8, 1.15, -1.0, 0.14, -0.24), rect_ring(0.66, 1.0, 1.5, -1.15, 0.18, 0.0), rect_ring(0.36, 0.64, 0.7, -1.05, 0.12, 0.27)],
                    "armor", 1.5, 0.035, 0.02, calm=0.95, extra=0.05, mats={(1, 0): "bone", (1, 1): "bone", (1, 7): "bone", (0, 0): "dark"})
            p.box((0, 1.5, 0.02), (0.36, 0.14, 0.12), "sensor", 0.02)
            for s in (1, -1):
                # Wings swept forward, with a drooped tip.
                p.loft([[V(s * a, b, c) for b, c in ((y0, 0.05), (y1, 0.05), (y1, -0.03), (y0, -0.03))] for a, y0, y1 in ((0.42, -0.95, 0.25),)]
                       + [[V(s * 1.2, b, c) for b, c in ((-0.45, 0.02), (0.42, 0.02), (0.42, -0.03), (-0.45, -0.03))]], "accent")
                p.beam((s * 1.2, -0.62, -0.02), (s * 1.2, 0.66, -0.02), 0.1, 0.3, "bone", 0.03, taper=(0.8, 0.6))
                p.lathe((s * 0.34, -0.55, 0.06), (s * 0.34, -1.5, 0.06), [(0, 0.2), (0.1, 0.26, "dark"), (0.6, 0.27, "burnt"), (0.95, 0.22, "burnt"), (0.92, 0.17, "burnt"), (0.6, 0.12, "heat"), (0.58, 0.01)], "steel", 12)
            # The gun under its chin.
            p.lathe((0, -0.1, -0.31), (0, 1.75, -0.31), [(0, 0.1), (0.06, 0.14, "dark"), (0.9, 0.13, "steel"), (0.95, 0.085, "steel"), (1.6, 0.085, "burnt"), (1.62, 0.12, "burnt"), (1.85, 0.12, "burnt"),
                    (1.85, 0.07, "recess"), (1.6, 0.06, "recess")], "steel", 10)
    return build


RACK = (4.05, -0.3, 14.7)

PIECES = {
    "thresher": [("gun", thresher, GRIP, "hand"), ("barrel", thresher_barrel, on((0, 3.0, BORE)), "gun")],
    "chandelier": [("gun", chandelier, GRIP, "hand"), ("barrel", chandelier_barrel, on((0, 2.6, CROWN)), "gun")],
    "stormglass": [("gun", stormglass, GRIP, "hand"), ("rotor", stormglass_rotor, on(STORM), "gun")],
    "loom": [("gun", loom, GRIP, "hand"), ("fan0", fan(1), on((0.68, FAN, WARP)), "gun"), ("fan1", fan(-1), on((-0.68, FAN, WARP)), "gun")],
    "floodgate": [("gun", floodgate, GRIP, "hand"), ("leaf0", leaf(1), on((0, FACE, HEART)), "gun"), ("leaf1", leaf(-1), on((0, FACE, HEART)), "gun")],
    "stampede": [("rack", stampede, RACK, "shoulder"), ("drum", stampede_drum, HERD, "rack")],
    "carillon": [("rack", carillon, RACK, "shoulder"), ("tubes", carillon_tubes, BELFRY, "rack")],
    "wolfpack": [("rack", wolfpack, RACK, "shoulder")] + [(f"drone{i}", drone(i), (KENNEL[0], KENNEL[1], z), "rack") for i, z in enumerate(DENS)],
}
