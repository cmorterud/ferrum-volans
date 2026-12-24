"""What can be bolted onto a finished mech, for the looks of it: crests, fins, antennas, shoulder plates, skirt
plates and cables. crates/mech-art/src/extras.rs says where each goes.

Every one is built round the place where it is fixed, which is at the origin: the game finds the surface there on
whatever part the mech has, so a foot goes a little way in. There is only the right one of a pair. The left one is
that one mirrored, and so nothing here has anything written on it.

Most of a piece breaks off in one go (`grip`, see kit.py), and what held it stays.
"""

import math

from kit import Part, V, basis, normal_of, rect_ring

# Chordwise along the engine or the limb, and out from it: what `at` needs to build a fin on a side.
OUTWARD = basis((1, 0, 0), (0, 0, 1))
BACKWARD = basis((0, -1, 0), (0, 0, 1))
FORWARD = basis((0, 1, 0), (0, 0, 1))


def ring(z, lead, trail, thick):
    """A section of a fin: a blade with a blunt front and a thinner back."""
    return rect_ring(thick, thick * 0.55, lead, trail, thick * 0.3, z)


def fin(p, sections, paints, size=1.3, edge="steel"):
    """A blade through these sections, with a bare metal leading edge. `paints` has one for each span."""
    p.armor([ring(*s) for s in sections], "armor", size, 0.032, 0.016, calm=0.7, extra=0.12, caps=("dark", "dark"),
            mats={(i, side): paint for i, paint in enumerate(paints) for side in range(8)})
    for (z0, a, _, t0), (z1, b, _, t1) in zip(sections, sections[1:]):
        p.beam((0, a, z0), (0, b, z1), t0 * 0.62, 0.12, edge, 0.02, up=(0, 1, 0), taper=(t1 / t0, 0.9))


def foot(p, wide, long, deep=0.35, bolts=2):
    """What a piece stands on: a bolted plate that goes a little way into the armor."""
    p.box((0, 0, -deep / 2 + 0.07), (wide, long, deep), "frame", 0.05)
    p.box((0, 0, 0.1), (wide * 0.72, long * 0.86, 0.08), "steel", 0.02)
    for i in range(bolts):
        y = long * (0.4 - 0.8 * i / max(1, bolts - 1))
        for s in (1, -1):
            p.bolt((s * wide * 0.43, y, 0.08), (0, 0, 1), 0.05)


def slab(p, quad, paint, thick=0.16, size=1.6, extra=0.25, back="frame", h=0.05):
    """An armor plate as thick as a person's arm is long, tiled on the outside."""
    n = normal_of(quad)
    p.loft([[a - n * thick for a in quad], quad], back)
    p.cover(quad, paint, size, h, 0.024, 0.75, None, extra)


# Crests: on top of the head ---------------------------------------------------------------------
def keel(p):
    """One tall blade that rises out of the brow and rakes back."""
    foot(p, 0.42, 1.3, bolts=3)
    p.grip = 0.9
    fin(p, [(0.0, 0.72, -0.98, 0.3), (0.5, 0.42, -1.3, 0.26), (0.98, -0.04, -1.62, 0.21), (1.42, -0.62, -1.92, 0.15),
            (1.76, -1.24, -2.14, 0.08)], ["dark", "armor", "accent", "bone"], 0.9)
    # A second, shorter blade down the back of it, with a light where the two meet.
    p.armor([rect_ring(0.34, 0.24, -0.86, -1.42, 0.06, 0.05), rect_ring(0.3, 0.2, -1.22, -1.86, 0.06, 0.5),
             rect_ring(0.2, 0.12, -1.62, -2.1, 0.04, 0.86)], "armor", 0.8, 0.03, 0.014, calm=0.8, extra=0.0)
    p.box((0, -1.98, 0.98), (0.1, 0.16, 0.16), "sensor", 0.02, rot=(30, 0, 0))


def quills(p):
    """Five banded spines that fan out over the back of the head, like the fish on its shoulder."""
    foot(p, 0.4, 1.1, bolts=2)
    p.box((0, -0.12, 0.2), (0.3, 1.16, 0.26), "dark", 0.06, taper=(0.7, 0.9))
    for i in range(5):
        lean = math.radians(20 + 17 * i)
        way = V(0, -math.sin(lean), math.cos(lean))
        root = V(0, 0.34 - 0.24 * i, 0.22)
        long = 1.5 + 0.62 * math.sin(math.pi * (i + 0.7) / 5.2)
        p.cyl(root - way * 0.1, root + way * 0.16, 0.11, "steel", 10)
        # They go one by one.
        p.grip = 0.55 + 0.16 * ((i * 2) % 5)
        at = [0.1, 0.34, 0.46, 0.7, 0.8, 1.0]
        for k, (a, b) in enumerate(zip(at, at[1:])):
            wide = 0.24 * (1 - a * 0.86)
            p.beam(root + way * long * a, root + way * long * b, wide * 0.42, wide, "accent" if k % 2 else "bone", 0.02,
                   up=(0, 1, 0), taper=((1 - b * 0.86) / (1 - a * 0.86),) * 2)
        p.grip = 2.0


def hood(p):
    """Three plates that go round the back of the head from cheek to cheek, each over the one below."""
    foot(p, 0.5, 0.8, bolts=2)
    p.beam((0, -0.2, 0.08), (0, -1.02, 0.12), 0.34, 0.16, "frame", 0.04, up=(0, 0, 1))
    #           height and distance from the middle of the lower rim, then of the upper one
    rows = ((-1.02, 1.42, -0.42, 1.24, "armor", 1.1), (-0.52, 1.36, 0.06, 1.16, "accent", 0.85), (-0.04, 1.27, 0.42, 0.98, "bone", 0.6))
    steps = 7
    for row, (z0, r0, z1, r1, paint, grip) in enumerate(rows):
        p.grip = grip
        # From one side round the back to the other. The upper ones reach less far forward.
        reach = 118 - 12 * row
        def spot(k, r, z):
            t = math.radians(-90 - reach + 2 * reach * k / steps)
            return V(r * 0.88 * math.cos(t), -0.16 + r * math.sin(t), z)
        for k in range(steps):
            q = [spot(k, r0, z0), spot(k + 1, r0, z0), spot(k + 1, r1, z1), spot(k, r1, z1)]
            slab(p, q, "dark" if k in (0, steps - 1) and row == 0 else paint, 0.09, 1.4, 0.12, h=0.035)
        p.grip = 2.0
    for s in (1, -1):
        p.beam((s * 0.2, -0.25, 0.05), (s * 0.98, -0.2, -0.3), 0.14, 0.12, "steel", 0.03)


# Fins -------------------------------------------------------------------------------------------
def blades(p):
    """One long swept blade out from the side of each engine."""
    with p.at(base=OUTWARD):
        foot(p, 0.46, 2.0, 0.6, bolts=4)
        p.grip = 0.8
        fin(p, [(0.05, 1.05, -1.2, 0.34), (0.75, 0.62, -1.42, 0.27), (1.5, 0.05, -1.75, 0.21), (2.25, -0.62, -2.1, 0.15),
                (2.85, -1.32, -2.4, 0.08)], ["dark", "armor", "accent", "armor"], 1.2)
        # What moves it: a ram along the back edge.
        p.grip = 2.0
        p.piston((0.24, -0.6, 0.02), (0.18, -1.1, 0.9), 0.07)
        p.grip = 0.8
        p.box((0, -2.36, 2.72), (0.09, 0.2, 0.2), "sensor", 0.02)


def strakes(p):
    """Three short ones, one behind the other."""
    with p.at(base=OUTWARD):
        foot(p, 0.4, 2.9, 0.6, bolts=5)
        for i, (y, tall) in enumerate(((1.0, 1.0), (0.0, 1.3), (-1.0, 1.55))):
            p.grip = 0.6 + 0.2 * i
            with p.at((0, y, 0)):
                fin(p, [(0.05, 0.42, -0.4, 0.24), (tall * 0.55, 0.05, -0.62, 0.17), (tall, -0.42, -0.86, 0.08)],
                    ["bone" if i == 1 else "armor", "accent"], 1.0)


def heels(p):
    """A fin low on the outside of each leg, raked back past the calf."""
    with p.at(base=OUTWARD):
        foot(p, 0.4, 1.0, 0.5, bolts=2)
    p.grip = 0.75
    with p.at((0.16, 0, 0), (0, 8, 0)):
        p.armor([rect_ring(0.2, 0.1, 0.35, -1.35, 0.05, -1.25), rect_ring(0.3, 0.16, 0.62, -1.85, 0.07, -0.3),
                 rect_ring(0.24, 0.12, 0.35, -2.35, 0.05, 0.85), rect_ring(0.12, 0.06, -0.75, -2.75, 0.03, 1.95)],
                "armor", 1.1, 0.035, 0.016, calm=0.7, extra=0.15, mats={(1, i): "accent" for i in range(8)} | {(0, i): "dark" for i in range(8)})
        p.beam((0, 0.64, -0.3), (0, 0.36, 0.85), 0.16, 0.1, "steel", 0.02, up=(0, 1, 0))
        p.beam((0, 0.36, 0.85), (0, -0.74, 1.95), 0.14, 0.1, "steel", 0.02, up=(0, 1, 0), taper=(0.6, 0.8))


# Antennas: on the pack, between the engines -------------------------------------------------------
def whip(p):
    """The spring that a long rod stands on."""
    p.box((0, 0, -0.08), (0.42, 0.42, 0.34), "frame", 0.06)
    p.cyl((0, 0, 0.05), (0, 0, 0.3), 0.15, "steel", 12)
    turns = 5
    for i in range(turns):
        z = 0.32 + i * 0.09
        p.lathe((0, 0, z), (0, 0, z + 0.075), [(0, 0.09), (0.02, 0.125), (0.055, 0.125), (0.075, 0.09)], "steel", 12)


def rod(p):
    """The rod itself, from where the spring bends. It leans over as the mech goes."""
    p.grip = 1.0
    at = ((0.15, 0.062, "dark"), (1.6, 0.05, "steel"), (3.2, 0.038, "dark"), (4.8, 0.024, "dark"))
    for (z0, r0, m), (z1, r1, _) in zip(at, at[1:]):
        p.cyl((0, 0, z0 - 0.02), (0, 0, z1), r0, m, 7, 0.008, r1)
        p.cyl((0, 0, z1 - 0.07), (0, 0, z1 + 0.07), r1 * 1.9, "steel", 8)
    p.cyl((0, 0, 4.25), (0, 0, 4.5), 0.055, "accent", 8)
    p.cyl((0, 0, 4.74), (0, 0, 4.92), 0.05, "sensor", 8)


def mast(p):
    """A stout mast with a dish and a rake of short aerials on it."""
    p.box((0, 0, -0.1), (0.62, 0.62, 0.5), "frame", 0.08)
    p.lathe((0, 0, 0.1), (0, 0, 0.5), [(0, 0.27), (0.06, 0.27, "steel"), (0.12, 0.2, "recess"), (0.3, 0.2, "steel"), (0.4, 0.16)], "steel", 14)
    p.cyl((0, 0, 0.4), (0, 0, 1.75), 0.13, "dark", 12)
    p.cyl((0, 0, 1.65), (0, 0, 1.85), 0.17, "steel", 12)
    p.piston((0.2, 0, 0.1), (0.1, 0, 1.2), 0.06)
    p.pipe([(-0.2, 0.05, 0.1), (-0.26, 0.05, 0.7), (-0.14, 0.02, 1.4), (-0.1, 0, 1.75)], 0.04, "recess", 6, 1, 4)
    p.grip = 0.7
    p.cyl((0, 0, 1.8), (0, 0, 3.15), 0.085, "steel", 10, r2=0.06)
    # The rake, of three bars.
    for i, (z, half) in enumerate(((2.05, 0.72), (2.45, 0.58), (2.85, 0.44))):
        p.beam((-half, 0, z), (half, 0, z), 0.07, 0.09, "dark", 0.015)
        for s in (1, -1):
            for u in (0.55, 1.0):
                p.cyl((s * half * u, 0, z - 0.17), (s * half * u, 0, z + 0.17), 0.028, "steel", 6)
    p.cyl((0, 0, 3.1), (0, 0, 3.26), 0.075, "sensor", 10)
    # The dish looks back and up.
    p.grip = 0.95
    way = V(-0.25, -0.72, 0.62).normalized()
    at = V(0, 0, 1.45) + way * 0.2
    p.lathe(at, at + way, [(0, 0.12, "frame"), (0.1, 0.16, "frame"), (0.12, 0.26, "armor"), (0.2, 0.5, "armor"), (0.34, 0.74, "accent"),
                           (0.37, 0.75, "steel"), (0.36, 0.71, "steel"), (0.25, 0.48, "bone"), (0.18, 0.2, "bone"), (0.17, 0.02, "bone")],
            "armor", 22)
    p.cyl(at + way * 0.15, at + way * 0.62, 0.03, "steel", 6)
    p.cyl(at + way * 0.58, at + way * 0.7, 0.07, "sensor", 8)


# Shoulder plates --------------------------------------------------------------------------------
def struts(p, at, long):
    for y, z in at:
        p.cyl((-0.35, y, z), (long, y, z), 0.12, "steel", 10)
        p.cyl((0.02, y, z), (0.14, y, z), 0.2, "frame", 10)


def slabs(p):
    """A second skin over the outside of each shoulder, flared out at the top."""
    struts(p, ((0.85, -0.25), (-0.85, -0.25), (0.75, 0.75), (-0.75, 0.75)), 0.42)
    p.grip = 1.0
    lo = ((-1.15, 0.98), (-0.55, 1.46), (0.95, 1.62), (2.05, 1.18))
    out = (0.3, 0.36, 0.5, 0.86)
    for i, paint in enumerate(("dark", "armor", "armor")):
        (z0, w0), (z1, w1) = lo[i], lo[i + 1]
        a, b = out[i], out[i + 1]
        slab(p, [V(a, w0, z0), V(a, -w0, z0), V(b, -w1, z1), V(b, w1, z1)][::-1], paint, 0.2, 1.7, 0.3, h=0.07)
    # A smaller plate on top of that one, painted, and a hoop to lift it off by.
    p.grip = 0.6
    slab(p, [V(0.6, 0.98, -0.3), V(0.6, -0.98, -0.3), V(0.7, -1.06, 0.72), V(0.7, 1.06, 0.72)][::-1], "accent", 0.12, 2.4, 0.15, h=0.05)
    slab(p, [V(0.72, 0.42, 0.78), V(0.72, -0.42, 0.78), V(0.86, -0.36, 1.55), V(0.86, 0.36, 1.55)][::-1], "bone", 0.12, 2.0, 0.0, h=0.05)
    p.grip = 1.0
    p.pipe([(0.84, 0.5, 1.95), (0.9, 0.42, 2.3), (0.92, 0, 2.4), (0.9, -0.42, 2.3), (0.84, -0.5, 1.95)], 0.05, "steel", 7, 0, 3)
    for y in (1.12, -1.12):
        p.beam((0.36, y, -0.5), (0.52, y * 1.08, 0.9), 0.14, 0.2, "dark", 0.03, up=(1, 0, 0))


def door(p):
    """A shield as big as a hangar door that hangs from one shoulder over the whole arm."""
    struts(p, ((0.9, 0.55), (-0.9, 0.55)), 0.55)
    p.beam((0.42, 1.35, 0.62), (0.42, -1.35, 0.62), 0.34, 0.3, "frame", 0.06)
    for y in (1.0, -1.0):
        p.cyl((0.42, y - 0.2, 0.62), (0.42, y + 0.2, 0.62), 0.26, "steel", 14)
    p.grip = 1.15
    wide = ((1.75, 1.28, 0.62), (0.95, 1.76, 0.6), (-2.6, 1.72, 0.74), (-3.55, 1.12, 0.62))
    for i, paint in enumerate(("armor", "armor", "dark")):
        (z1, w1, b), (z0, w0, a) = wide[i], wide[i + 1]
        for lo, hi in ((0.0, 1.0),) if i != 1 else ((0.0, 0.36), (0.36, 0.64), (0.64, 1.0)):
            def at(w, x, z, lo_, hi_, t, w2=0, x2=0, z2=0):
                return V(x + (x2 - x) * t, w + (w2 - w) * t, z + (z2 - z) * t)
            q0, q1 = at(w0, a, z0, 0, 0, lo, w1, b, z1), at(w0, a, z0, 0, 0, hi, w1, b, z1)
            q = [q0, V(q0.x, -q0.y, q0.z), V(q1.x, -q1.y, q1.z), q1][::-1]
            slab(p, q, "accent" if i == 1 and lo == 0.36 else paint, 0.24, 1.9, 0.35, h=0.08)
    # Ribs across it, warning paint along the bottom, and a slit to look through.
    for z in (0.35, -0.42, -1.72, -2.5):
        p.beam((0.8, 1.5, z), (0.8, -1.5, z), 0.16, 0.13, "steel" if z in (0.35, -2.5) else "dark", 0.03, up=(1, 0, 0))
        for y in (1.3, 0.45, -0.45, -1.3):
            p.bolt((0.88, y, z), (1, 0, 0), 0.055)
    p.box((0.74, 0, -0.02), (0.1, 1.3, 0.2), "recess", 0.03)
    p.box((0.72, 0.35, -0.02), (0.1, 0.24, 0.12), "sensor", 0.02)
    p.grip = 0.7
    for k in range(5):
        y = 1.02 - k * 0.51
        p.beam((0.84, y + 0.16, -2.98), (0.84, y - 0.16, -2.68), 0.26, 0.05, "hazard", 0.012, up=(1, 0, 0))
    p.grip = 1.15
    for s in (1, -1):
        p.beam((0.62, s * 1.68, 0.8), (0.76, s * 1.66, -2.55), 0.2, 0.36, "dark", 0.05, up=(1, 0, 0))


def barbs(p):
    """Three hooked blades along the shoulder's edge."""
    p.beam((0.02, 1.25, 0.1), (0.02, -1.35, 0.1), 0.42, 0.3, "frame", 0.06, up=(1, 0, 0))
    for y in (0.6, -0.1, -0.75):
        p.bolt((0.2, y, 0.1), (1, 0, 0), 0.06)
    for i, (y, long) in enumerate(((0.95, 1.15), (0.0, 1.5), (-1.05, 1.9))):
        p.grip = 0.6 + 0.22 * i
        # Out, and then up and back.
        path = [V(0.05, y, 0.1), V(0.45 * long, y - 0.08 * long, 0.18 * long), V(0.8 * long, y - 0.3 * long, 0.55 * long),
                V(0.92 * long, y - 0.62 * long, 1.12 * long)]
        thick, tall = (0.34, 0.28, 0.2, 0.05), (0.62, 0.56, 0.4, 0.08)
        for k, (a, b) in enumerate(zip(path, path[1:])):
            p.beam(a, b, tall[k], thick[k], ("dark", "armor", "bone")[k], 0.05, up=(0.55, -0.25, 0.8),
                   taper=(tall[k + 1] / tall[k], thick[k + 1] / thick[k]))
        p.beam(path[1].lerp(path[2], 0.1) + V(0.08, 0, 0.12), path[1].lerp(path[2], 0.85) + V(0.05, 0, 0.1), 0.2, 0.16, "accent", 0.03, up=(0.55, -0.25, 0.8))


# Skirt plates -----------------------------------------------------------------------------------
def lames(p, wide, drop, paints, lean=0.1, first=0.6):
    """Plates that hang one from under the other, down from the origin and out along +z of `at`."""
    y, out = first, 0.1
    for i, paint in enumerate(paints):
        p.grip = 1.05 - 0.24 * i
        w0, w1 = wide * (1 - 0.05 * i), wide * (0.97 - 0.1 * i)
        low = y - drop * (1.12 if i == len(paints) - 1 else 1)
        a, b = out + 0.05, out + lean * drop + 0.14
        q = [V(w0 / 2, y, a), V(-w0 / 2, y, a), V(-w1 / 2, low, b), V(w1 / 2, low, b)]
        if normal_of(q).z < 0:
            q.reverse()
        slab(p, q, paint, 0.1, 1.5, 0.22, h=0.045)
        # The strap that the next one hangs from.
        for s in (1, -1):
            p.box((s * w1 * 0.36, low + 0.12, b + 0.06), (0.2, 0.3, 0.09), "steel", 0.02)
        y, out = low + drop * 0.2, b - 0.1
    p.grip = 2.0


def tasset_front(p):
    with p.at(base=FORWARD):
        foot(p, 0.6, 0.6, 0.4)
        lames(p, 1.3, 1.0, ("armor", "accent", "armor"))


def tasset_side(p):
    with p.at(base=OUTWARD):
        foot(p, 0.9, 0.6, 0.4)
        lames(p, 2.3, 1.1, ("armor", "accent", "armor"), 0.14)


def tails(p):
    """One long plate down behind each leg, like the tails of a coat."""
    with p.at(base=BACKWARD):
        foot(p, 0.7, 0.7, 0.4)
        p.grip = 0.95
        rows = ((0.55, 1.16, 0.14), (-0.75, 1.3, 0.42), (-2.3, 1.12, 0.92), (-3.5, 0.52, 1.36))
        for i, paint in enumerate(("armor", "armor", "accent")):
            (y1, w1, a), (y0, w0, b) = rows[i], rows[i + 1]
            q = [V(w1 / 2, y1, a), V(-w1 / 2, y1, a), V(-w0 / 2, y0, b), V(w0 / 2, y0, b)]
            if normal_of(q).z < 0:
                q.reverse()
            slab(p, q, paint, 0.12, 1.7, 0.25, h=0.05)
        for (y1, _, a), (y0, _, b) in zip(rows, rows[1:]):
            p.beam((0, y1, a + 0.06), (0, y0, b + 0.06), 0.2, 0.14, "dark", 0.03, up=(0, 0, 1), taper=(0.85, 1))
        p.box((0, -3.0, 1.32), (0.16, 0.3, 0.08), "sensor", 0.02, rot=(-20, 0, 0))


# Cables -----------------------------------------------------------------------------------------
def loop(p):
    """The two sockets that a bundle of hoses hangs from, under the arm."""
    for y in (1.05, -1.05):
        p.box((-0.12, y, 0.02), (0.5, 0.46, 0.5), "frame", 0.07)
        p.cyl((0.06, y, 0.0), (0.16, y, -0.36), 0.2, "steel", 12)


def hoses(p):
    """The bundle, from the middle of the line through its ends. It swings about that line."""
    for i, (dx, dy, r, low, m) in enumerate(((0.0, 0.0, 0.13, 2.0, "recess"), (0.13, 0.1, 0.09, 1.65, "steel"),
                                             (-0.07, -0.12, 0.085, 2.3, "accent"), (0.1, -0.1, 0.07, 1.9, "recess"))):
        p.grip = 0.8 + 0.12 * i
        p.pipe([(dx, 1.05 + dy, 0), (0.12 + dx, 1.0 + dy, 0.2 - low * 0.55), (0.18 + dx, 0.5 + dy * 0.4, 0.2 - low * 0.94),
                (0.18 + dx, -0.45 + dy * 0.4, 0.2 - low * 0.96), (0.12 + dx, -1.0 + dy, 0.2 - low * 0.55), (dx, -1.05 + dy, 0)],
               r, m, 7, 1 if m == "recess" else 0, 4)
    p.grip = 0.8
    for y in (0.5, -0.5):
        p.box((0.19, y, -1.66), (0.44, 0.12, 0.36), "steel", 0.03)


def tail(p):
    """The socket of a thick hose that was torn off something and never cut short."""
    p.box((0, 0.1, 0.0), (0.42, 0.5, 0.42), "frame", 0.06)
    p.cyl((0, -0.1, 0.0), (0, -0.16, -0.34), 0.19, "steel", 12)


def hose(p):
    """The upper half of it."""
    p.grip = 1.3
    p.pipe([(0, 0, 0.12), (0.02, -0.05, -0.7), (0.0, 0, -1.4), (0, 0, -2.05)], 0.12, "recess", 8, 1, 6)
    p.pipe([(0.12, 0.02, 0.08), (0.17, 0.03, -0.7), (0.13, 0, -1.4), (0.1, 0, -2.0)], 0.055, "accent", 6, 0, 4)
    p.cyl((0.05, 0, -1.09), (0.05, 0, -0.91), 0.23, "steel", 10)


def plug(p):
    """And the lower one, with the plug still on it."""
    p.grip = 1.1
    p.cyl((0.02, 0, -0.16), (0.02, 0, 0.16), 0.24, "steel", 10)
    p.pipe([(0, 0, 0.1), (0.03, -0.06, -0.8), (0, 0, -1.9)], 0.12, "recess", 8, 1, 6)
    p.pipe([(0.1, 0, 0.1), (0.14, -0.08, -0.6), (0.28, -0.1, -1.2)], 0.055, "accent", 6, 0, 4)
    p.lathe((0, 0, -1.8), (0, 0, -2.5), [(0, 0.14), (0.05, 0.2, "steel"), (0.18, 0.2, "steel"), (0.22, 0.17, "accent"), (0.42, 0.17, "accent"),
                                         (0.46, 0.21, "steel"), (0.66, 0.21, "steel"), (0.7, 0.16, "recess"), (0.55, 0.14, "recess")], "steel", 14)


# What holds a cloak -----------------------------------------------------------------------------
def clasp(p):
    """One of the clamps that the cloth hangs from. Out is +x."""
    p.box((0.0, 0, 0.02), (0.3, 0.3, 0.42), "steel", 0.05)
    p.box((0.16, 0, 0.0), (0.14, 0.4, 0.26), "dark", 0.04)
    p.bolt((0.24, 0, 0.0), (1, 0, 0), 0.08)


# Side thrusters ----------------------------------------------------------------------------------
# Every mech has these, whatever it wears: they push the ways that the engines on its back can't. Where their bells
# end and which way they look is also in crates/mech-art/src/puffers.rs.
def puffer(p, bells, wide):
    """A squat housing with bells that look out from under a hood. Out is +x, and `wide` is how far it runs along y."""
    p.box((-0.02, 0, 0.02), (0.62, wide, 0.62), "frame", 0.07)
    p.box((0.2, 0, 0.3), (0.72, wide + 0.16, 0.13), "armor", 0.04, rot=(0, 10, 0))
    p.box((0.52, 0, 0.235), (0.1, wide + 0.05, 0.15), "accent", 0.03, rot=(0, 10, 0))
    for s in (1, -1):
        p.box((0.16, s * (wide / 2 + 0.02), 0.0), (0.5, 0.1, 0.5), "dark", 0.03)
        p.bolt((0.2, s * (wide / 2 + 0.07), 0.08), (0, s, 0), 0.055)
    for at, way, r, long in bells:
        # A plain bell: from where it is seen the petals of the large ones would be too fine.
        p.lathe(at, V(*at) + V(*way), [(0, r * 0.6, "frame"), (long * 0.3, r * 0.78, "frame"), (long * 0.34, r * 0.92, "steel"),
                                       (long * 0.5, r * 0.92, "steel"), (long * 0.54, r * 0.84, "burnt"), (long, r, "burnt"),
                                       (long * 0.97, r * 0.88, "burnt"), (long * 0.4, r * 0.4, "recess")], "burnt", 14)


def puffer_side(p):
    """Two, one behind the other, on the outside of a shoulder."""
    puffer(p, [((0.12, y, -0.1), (0.9, 0, -0.42), 0.3, 0.6) for y in (0.36, -0.36)], 1.36)


def puffer_front(p):
    """A wider one on the front of it, turned a little to the outside."""
    with p.at(rot=(0, 0, 90)):
        puffer(p, [((0.14, 0, -0.08), (0.9, -0.3, -0.3), 0.4, 0.72)], 0.98)


PIECES = (keel, quills, hood, blades, strakes, heels, whip, rod, mast, slabs, door, barbs, tasset_front, tasset_side, tails, loop, hoses,
          tail, hose, plug, clasp, puffer_side, puffer_front)


def build_parts():
    made = []
    for build in PIECES:
        part = Part(build.__name__, (0, 0, 0))
        build(part)
        part.finish()
        made.append(part)
    return made
