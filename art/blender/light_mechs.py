"""The rocketeer of a battle, under a fan of launch tubes.

It is seen in crowds, from far off and often from above, so it is a few bold shapes and hardly any detail: a barrel with a
half round fan standing up behind it. What is painted brightest, and what lies on top, tells whose side it is on. It has no
head, which tells it from everybody else.

All of them share their meshes. How it moves is in crates/mech-app/src/light.rs, which has the joints below too. The
simulation has its rockets leave 11.5 up. The other light mechs are in land.py and flyers.py.
"""

import math

from ammonite import ALL, both, hull
from kit import SLOT, Part, V, mirrored, rect_ring
from mech import ngon

HIP, KNEE, ANKLE = V(1.5, 0, 5.4), V(1.5, 0, 2.7), V(1.5, 0, 0.75)
# The legs are straight here. How far the knees bend is up to the game.
WAIST = V(0, 0, 5.4)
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
    """For the shade where they meet."""
    return [parts]
