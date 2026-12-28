"""The light mechs of a battle: a lancer behind a shield, and a rocketeer under a fan of launch tubes.

They are seen in crowds, from far off and often from above, so each is a few bold shapes and hardly any detail. The lancer
is one long level line with a flared guard on it, and a slab of a shield. The rocketeer is a barrel with a half round fan
standing up behind it. What is painted brightest, and what lies on top, tells whose side it is on. Neither has a head,
which tells both from a full mech.

They share their legs, and all of a kind share their meshes. How they move is in crates/mech-app/src/light.rs, which has the
joints below too. The simulation has the end of the lance 2.4 to the right, 6.4 up and 6 ahead, and rockets leave 11.5 up.
"""

import math

from ammonite import ALL, both, hull
from kit import SLOT, Part, V, mirrored, rect_ring
from mech import ngon

HIP, KNEE, ANKLE = V(1.5, 0, 5.4), V(1.5, 0, 2.7), V(1.5, 0, 0.75)
# The legs are straight here. How far the knees bend is up to the game.
WAIST = V(0, 0, 5.4)
LANCE = V(2.4, 0.2, 6.4)
SHIELD = V(-2.2, 0.3, 7.2)
FAN = V(0, -1.5, 7.9)
TUBES = (-58, -29, 0, 29, 58)


def bearing(p, a, b, r, mat="frame"):
    """A joint of a few faces, since nobody comes near enough to count its bolts."""
    a, b = V(*a), V(*b)
    long = (b - a).length
    p.lathe(a, b, [(0, r * 0.55, "steel"), (0.04, r * 0.85, "steel"), (0.12, r, mat), (long - 0.12, r, mat), (long - 0.04, r * 0.85, "steel"), (long, r * 0.55, "steel")], mat, 12)


# Legs ------------------------------------------------------------------------------------------
def thigh(p):
    bearing(p, (0.75, 0, 5.4), (2.35, 0, 5.4), 0.72)
    hull(p, (1.55, 0, 2.9), (1.55, 0, 5.3), [(0, 0.9, 0.55, 0.55, 0.2), (0.45, 1.4, 0.85, 0.85, 0.32), (1, 1.15, 0.7, 0.7, 0.25)], "dark", size=3.0, extra=0.0)
    # One plate over the front and the outer side.
    hull(p, (1.75, 0.35, 3.3), (1.95, 0.25, 6.0), [(0, 1.15, 0.6, 0.4, 0.25), (0.6, 1.65, 0.9, 0.55, 0.4), (1, 1.2, 0.55, 0.45, 0.3)], "armor", size=3.0, h=0.1, extra=0.0, mats={(1, i): "accent" for i in (5, 6, 7)})


def shin(p):
    bearing(p, (0.75, 0, 2.7), (2.3, 0, 2.7), 0.64)
    hull(p, (1.55, -0.1, 0.6), (1.55, -0.1, 2.6), [(0, 0.95, 0.5, 0.6, 0.2), (0.5, 1.3, 0.6, 1.0, 0.3), (1, 0.9, 0.5, 0.55, 0.2)], "dark", size=3.0, extra=0.0)
    # A greave that flares toward the foot, with a band across it, and a bright knee.
    hull(p, (1.6, 0.35, 0.7), (1.6, 0.45, 2.75), [(0, 2.1, 0.75, 0.95, 0.35), (0.3, 1.95, 0.75, 0.8, 0.36), (0.58, 1.65, 0.7, 0.6, 0.32), (1, 1.2, 0.45, 0.35, 0.22)],
         "armor", size=3.0, h=0.1, extra=0.0, mats={(1, i): "accent" for i in ALL})
    hull(p, (1.55, 0.7, 2.25), (1.55, 0.55, 3.4), [(0, 0.9, 0.32, 0.3, 0.18), (0.5, 1.2, 0.5, 0.35, 0.28), (1, 0.7, 0.28, 0.28, 0.14)], "bone", size=2.4, extra=0.0)


def foot(p):
    bearing(p, (0.95, 0, 0.75), (2.1, 0, 0.75), 0.46)
    p.loft([rect_ring(1.75, 1.6, 0.85, -0.95, 0.3, 0.0, 1.5), rect_ring(1.75, 1.6, 0.85, -0.95, 0.3, 0.3, 1.5), rect_ring(1.2, 1.1, 0.55, -0.7, 0.22, 0.95, 1.5)], "dark")
    # Two toes ahead and a spur behind.
    for x, turn in ((0.98, 13), (2.05, -13)):
        with p.at((x, 0.45, 0), (0, 0, turn)):
            p.box((0, 0.85, 0.36), (0.95, 2.1, 0.68), "bone", 0.14, taper=(0.75, 0.5), shift=(0, -0.4))
    p.box((1.5, -1.15, 0.36), (0.85, 1.3, 0.65), "steel", 0.12, taper=(0.75, 0.6), shift=(0, 0.25))


# What both hulls sit on, and what drives them.
def waist(p):
    p.lathe((0, 0, 5.0), (0, 0, 6.1), [(0, 0.7, "steel"), (0.2, 1.0, "frame"), (0.55, 1.0, "recess"), (0.6, 1.25, "steel"), (1.0, 1.25, "frame"), (1.1, 1.0)], "frame", 18)
    p.beam((-0.95, 0, 5.4), (0.95, 0, 5.4), 0.9, 1.0, "frame", 0.15)


def thruster(p, at, r=0.95):
    at = V(*at)
    way = V(0, -1, -0.42).normalized()
    p.lathe(at, at + way, [(0, r * 0.7, "frame"), (0.4, r * 0.8, "steel"), (0.5, r * 0.72, "burnt"), (1.35, r, "burnt"), (1.4, r * 0.9, "burnt"), (0.7, r * 0.6, "recess"), (0.55, r * 0.2, "recess")], "burnt", 18)


# The lancer ------------------------------------------------------------------------------------
def lancer_hull(p):
    waist(p)
    # A low wedge that comes to an edge in front, like the bow of a boat turned over.
    hull(p, (0, -2.0, 7.1), (0, 3.1, 6.75), [(0, 2.7, 0.95, 0.8, 0.45), (0.25, 3.7, 1.15, 0.95, 0.6), (0.62, 3.5, 1.05, 0.9, 0.55), (1, 1.5, 0.35, 0.4, 0.2)], "armor", up=(0, 0, 1), size=2.8, h=0.1, extra=0.0,
         mats={(j, i): "dark" for j in range(3) for i in (3, 4, 5)})
    # A long pale crest along its back, which shows from above, and a stripe on each side of it.
    hull(p, (0, -2.3, 8.35), (0, 2.6, 7.45), [(0, 0.9, 0.5, 0.5, 0.2), (0.3, 1.35, 0.6, 0.6, 0.3), (0.75, 1.0, 0.4, 0.5, 0.2), (1, 0.5, 0.15, 0.3, 0.08)], "bone", up=(0, 0, 1), size=2.6, h=0.08, extra=0.0)
    def side(_):
        hull(p, (1.25, -1.7, 8.0), (0.8, 2.0, 7.55), [(0, 0.8, 0.22, 0.4, 0.1), (0.4, 1.0, 0.26, 0.4, 0.12), (1, 0.5, 0.16, 0.3, 0.06)], "accent", up=(0.25, 0, 1), size=2.6, h=0.08, extra=0.0)
        # The brow over its one long eye.
        p.beam((0.1, 3.2, 7.05), (1.75, 1.7, 7.35), 0.6, 0.28, "accent", 0.08, up=(0, 0, 1))
    both(p, side)
    # Shoulders: sockets for the lance and the shield.
    p.beam((-2.5, 0.2, 7.15), (2.5, 0.2, 7.15), 1.1, 1.1, "frame", 0.2)
    p.lathe((1.75, 0.2, 7.15), (3.05, 0.2, 7.15), [(0, 0.8), (0.15, 0.95), (1.15, 0.95), (1.3, 0.75)], "dark", 16)
    p.box((0, -2.2, 6.9), (1.9, 1.0, 1.5), "dark", 0.2)
    thruster(p, (0, -2.4, 6.9))


def lancer_eyes(p):
    def side(_):
        p.beam((0.0, 3.12, 6.8), (1.72, 1.62, 7.02), 0.34, 0.2, "sensor", 0.05, up=(0, 0, 1))
    both(p, side)
    p.lathe((0, -2.85, 6.7), (0, -3.0, 6.63), [(0, 0.5), (0.1, 0.5)], "sensor", 14)


def lance(p):
    """It runs from well behind the shoulder to its point far ahead: longer than the mech is tall."""
    x, z = LANCE.x, LANCE.z
    p.box((x, 0.2, z + 0.35), (1.0, 1.5, 1.3), "frame", 0.15)
    # The coil housing behind, which balances it.
    hull(p, (x + 0.05, -4.0, z), (x + 0.05, 0.7, z), [(0, 0.8, 0.5, 0.5, 0.25), (0.2, 1.35, 0.75, 0.7, 0.4), (0.8, 1.35, 0.8, 0.7, 0.4), (1, 0.9, 0.55, 0.55, 0.25)], "armor", up=(0, 0, 1), size=2.6, h=0.1, extra=0.0,
         mats={(1, 0): "accent", (1, 1): "accent", (1, 7): "accent"})
    for y in (-3.55, -2.9):
        p.lathe((x + 0.05, y, z), (x + 0.05, y + 0.3, z), [(0, 0.72), (0.06, 0.9), (0.24, 0.9), (0.3, 0.72)], "steel", 16)
    # The guard: a bell as on a rider's lance, which also hides the hand that isn't there.
    p.lathe((x, 0.6, z), (x, 2.5, z), [(0, 1.42, "dark"), (0.08, 1.55, "bone"), (0.35, 1.45, "bone"), (0.9, 0.95, "bone"), (1.5, 0.66, "bone"), (1.9, 0.55, "steel"), (1.9, 0.3)], "bone", 20)
    # Two long rails with the light between them.
    for s in (1, -1):
        p.beam((x + 0.36 * s, 2.2, z), (x + 0.2 * s, 6.0, z), 0.85, 0.3, "steel", 0.07, up=(1, 0, 0), taper=(0.55, 0.8))
    p.beam((x, 2.0, z), (x, 4.9, z), 0.22, 0.3, "recess", 0.04, up=(0, 0, 1))
    for y in (3.4, 4.6):
        p.box((x, y, z), (1.15, 0.45, 1.0), "accent" if y < 4 else "bone", 0.08)


def shield(p):
    """A slab with its upper corner cut off, taller than the hull it covers, and turned so that it is seen from ahead too."""
    p.beam((-2.2, 0.3, 7.2), (-3.0, 1.0, 7.2), 0.9, 0.9, "frame", 0.12)
    outline = [(-2.0, 9.4), (0.9, 10.1), (2.2, 8.9), (2.3, 5.6), (1.3, 3.4), (-0.2, 2.6), (-1.6, 3.9), (-2.3, 6.4)]
    with p.at((-3.15, 1.25, 0), (0, 0, -38)):
        def layer(out, grow, depth, mat, cy=0.0, cz=6.6):
            ring = lambda o, g: [V(0.03 * ((y - cy) * g) ** 2 - o, cy + (y - cy) * g, cz + (z - cz) * g) for y, z in outline]
            p.loft([ring(out, grow), ring(out + depth * 0.7, grow), ring(out + depth, grow * 0.95)], mat, tint=0.5)
        layer(-0.1, 0.92, 0.25, "recess")
        layer(0.0, 1.0, 0.36, "armor")
        # Its upper part is painted, and a pale keel runs from there to its foot.
        crown = [(-1.98, 7.9), (-1.8, 9.25), (0.85, 9.88), (2.0, 8.8), (2.05, 7.3)]
        p.loft([[V(0.03 * y * y - out, y * grow, 8.6 + (z - 8.6) * grow) for y, z in crown] for out, grow in ((0.2, 1.0), (0.48, 1.0), (0.54, 0.93))], "accent", tint=0.5)
        p.loft([[V(-w, y0, z), V(-w - 0.42, y, z), V(-w, y1, z), V(0.1, y1, z), V(0.1, y0, z)] for w, y0, y, y1, z in ((0.2, -0.05, 0.45, 0.95, 7.7), (0.34, -0.45, 0.1, 0.65, 5.6), (-0.1, -0.5, -0.25, 0.0, 2.75))], "bone", tint=0.5)


# The rocketeer ---------------------------------------------------------------------------------
def rocketeer_hull(p):
    waist(p)
    # A keg that leans ahead, widest at its shoulders.
    n = 8
    def ring(r, z, y, sy=0.9):
        return ngon(r, z, n, 1.0, sy, 0, y)
    painted = {(j, i): "armor" for j in range(4) for i in range(n)}
    painted |= {(2, i): "accent" for i in range(n)}
    p.armor([ring(1.5, 5.9, -0.1), ring(2.2, 6.6, -0.05), ring(2.6, 7.5, 0.1), ring(2.6, 8.4, 0.2), ring(1.5, 9.3, 0.0)], "armor", 3.0, 0.1, extra=0.0, mats=painted, caps=("dark", "bone"))
    # The door of a furnace: what it sees with glows behind bars, under a heavy hood.
    p.box((0, 2.2, 7.35), (2.7, 1.1, 1.9), "dark", 0.2, taper=(1.05, 0.9))
    p.box((0, 2.72, 7.3), (2.0, 0.2, 1.25), "recess", 0.05)
    for x in (-0.6, 0.0, 0.6):
        p.box((x, 2.84, 7.3), (0.22, 0.24, 1.5), "steel", 0.05)
    p.box((0, 2.35, 8.45), (3.2, 2.1, 0.5), "bone", 0.14, taper=(0.75, 0.8), shift=(0, -0.2), rot=(-13, 0, 0))
    # Hoppers at its sides, in place of arms.
    def side(_):
        bearing(p, (2.2, 0, 7.9), (2.9, 0, 7.9), 0.75)
        hull(p, (3.2, 0.25, 5.6), (3.15, 0.0, 9.1), [(0, 0.8, 0.8, 0.9, 0.22), (0.35, 1.25, 1.3, 1.35, 0.35), (0.8, 1.25, 1.35, 1.3, 0.35), (1, 0.85, 0.9, 0.9, 0.22)], "armor", size=3.2, h=0.1, extra=0.0, mats={(2, i): "bone" for i in ALL} | {(1, i): "accent" for i in (0, 1, 7)})
    both(p, side)
    p.box((0, -2.1, 7.3), (2.4, 1.0, 2.2), "dark", 0.2)
    thruster(p, (0, -2.4, 6.6))


def rocketeer_eyes(p):
    for x, wide in ((-0.9, 0.2), (-0.3, 0.32), (0.3, 0.32), (0.9, 0.2)):
        p.box((x, 2.8, 7.3), (wide, 0.12, 1.1), "sensor", 0.03)
    p.lathe((0, -2.85, 6.4), (0, -3.0, 6.33), [(0, 0.5), (0.1, 0.5)], "sensor", 12)


def fan(p):
    """Five tubes spread like the fingers of a hand, with a web between them. It leans forward to fire."""
    root = FAN
    p.lathe(root - V(0, 0.75, 0), root + V(0, 0.75, 0), [(0, 0.95, "steel"), (0.12, 1.1, "dark"), (1.38, 1.1, "dark"), (1.5, 0.95)], "steel", 18)
    way = lambda a: V(math.sin(math.radians(a)), 0, math.cos(math.radians(a)))
    # The web, which is what is seen from far off.
    turns = [-72 + 144 * k / 12 for k in range(13)]
    for y0, y1, r0, r1, mat in ((-0.25, 0.12, 0.8, 3.3, "accent"), (-0.33, 0.2, 1.9, 2.3, "bone")):
        verts, faces = [], []
        for a in turns:
            verts += [root + way(a) * r0 + V(0, y0, 0), root + way(a) * r1 + V(0, y0, 0), root + way(a) * r1 + V(0, y1, 0), root + way(a) * r0 + V(0, y1, 0)]
        for k in range(len(turns) - 1):
            b = k * 4
            faces += [(b + i, b + (i + 1) % 4, b + 4 + (i + 1) % 4, b + 4 + i) for i in range(4)]
        faces += [(3, 2, 1, 0), tuple(len(verts) - 4 + i for i in range(4))]
        # A bent shape is not turned right by its middle, so it goes in as wedges.
        for k in range(len(turns) - 1):
            b = verts[k * 4:k * 4 + 8]
            p.add(b, [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7), (3, 2, 1, 0), (4, 5, 6, 7)], mat, tint=0.5)
    for a in TUBES:
        w = way(a)
        long = 4.5 if a == 0 else 4.25
        p.lathe(root + w * 0.9, root + w * long, [(0, 0.42, "steel"), (0.25, 0.6, "armor"), (long - 1.75, 0.6, "armor"), (long - 1.7, 0.76, "accent"), (long - 1.0, 0.76, "accent"), (long - 0.9, 0.66, "accent"), (long - 0.9, 0.5, "recess"), (long - 1.3, 0.48, "recess"), (long - 1.3, 0.02)], "armor", 12)
        # The nose of the rocket that waits in it.
        p.lathe(root + w * (long - 0.75), root + w * (long + 0.2), [(0, 0.38), (0.45, 0.36), (0.8, 0.16), (0.95, 0.03)], "bone", 8)


def build_parts():
    parts = []
    def one(name, pivot, build):
        part = Part(name, pivot)
        build(part)
        part.finish()
        parts.append(part)
    one("lancer_hull", WAIST, lancer_hull)
    one("lancer_eyes", WAIST, lancer_eyes)
    one("lancer_lance", LANCE, lance)
    one("lancer_shield", SHIELD, shield)
    one("rocketeer_hull", WAIST, rocketeer_hull)
    one("rocketeer_eyes", WAIST, rocketeer_eyes)
    one("rocketeer_fan", FAN, fan)
    for side, letter in ((1, "R"), (-1, "L")):
        parts.append(mirrored(thigh, f"thigh_{letter}", HIP, None, side))
        parts.append(mirrored(shin, f"shin_{letter}", KNEE, None, side))
        parts.append(mirrored(foot, f"foot_{letter}", ANKLE, None, side))
    # The gaps between plates are painted like the rest, so that all of a piece is drawn in one go.
    for part in parts:
        part.m = [SLOT["dark"] if m == SLOT["recess"] else m for m in part.m]
    return parts


def seen_together(parts):
    """For the shade where they meet: legs under each of the hulls."""
    legs = [p for p in parts if "_hull" not in p.name and not p.name.startswith(("lancer", "rocketeer"))]
    return [[p for p in parts if p.name.startswith(kind)] + legs for kind in ("lancer", "rocketeer")]
