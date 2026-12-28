"""The three enemies that fly and that nobody pilots: Skate under two fans, and Garfish and Grouper in open space.

Each has two arms and two legs, and is told from the others by what it hangs on, how thin it is and how it holds its gun.
They are seen in crowds and mostly from far off, so there are few plates on them and no small parts at all. What moves them
is in crates/mech-app/src/light/flyers.rs, which has the joints below too.

They are built standing straight, legs down and gun level, with their feet near the ground. In the game they always lean.
A gun and the arms that hold it are one piece, which turns about the shoulders. What glows only at times is a piece too.
"""

import math

from kit import SLOT, Part, V, basis, mirrored
from plain import arm, barrels, bell, chest, head, hips, pad, shin, slab, slit, thigh, turned

# How much smaller than drawn each is.
SKATE, GARFISH, GROUPER = 0.7, 0.74, 0.86
# Joints, as drawn: hip (side, height), thigh, shin, shoulders (height), neck (ahead, height).
SKATE_HIP, SKATE_THIGH, SKATE_SHIN = (1.15, 9.3), 3.75, 3.95
GARFISH_HIP, GARFISH_THIGH, GARFISH_SHIN = (1.0, 9.4), 4.05, 4.65
GROUPER_HIP, GROUPER_THIGH, GROUPER_SHIN = (1.6, 8.0), 3.2, 3.5
FAN = V(6.1, -1.6, 15.2)
FAN_SIZE = 2.75
# Which way ahead is for a gun, in the drawing of somebody who leans as far as this.
SKATE_LEAN, GARFISH_LEAN, GROUPER_LEAN = 48, 52, 12


def ahead(lean):
    return V(0, math.cos(math.radians(lean)), math.sin(math.radians(lean)))


# Skate -------------------------------------------------------------------------------------------
def skate_hull(p):
    hips(p, 9.5, 0.82)
    chest(p, 10.9, 14.6, 2.2, 3.6, 1.3)
    p.box((0, -1.8, 13.2), (2.2, 1.2, 2.6), "dark", 0.2)
    slab(p, (0, -2.45, 12.1), (0, -2.35, 14.4), [(0, 1.2, 0.2, 0.2), (0.5, 1.7, 0.2, 0.24), (1, 1.2, 0.2, 0.2)], "accent", up=(0, -1, 0))
    for s in (1, -1):
        # The booms that its fans hang from, and a plate over each shoulder.
        root, end = V(s * 1.0, -1.6, 14.0), V(s * (FAN.x - FAN_SIZE * 0.98), FAN.y, FAN.z - 0.1)
        slab(p, root, end, [(0, 1.7, 0.42, 0.42), (0.3, 1.5, 0.36, 0.36), (1, 0.9, 0.3, 0.3)], "armor", up=(0, 0, 1), bands=((0.62, 0.78, "accent"),))
        p.cyl(end - V(s * 0.35, 0, 0), end + V(s * 0.25, 0, 0), 0.5, "steel", 12)
        pad(p, (s * 2.0, 0, 15.1), (s * 3.6, 0.3, 13.0), 2.0, "armor", (s, 0, 0.9))


def skate_gun(p):
    f = ahead(SKATE_LEAN)
    # Built as it is held by one who leans, and then turned level.
    with turned(p, (0, 0, 14.0), (-SKATE_LEAN, 0, 0)):
        g = V(0.7, 2.6, 13.2)
        slab(p, g - f * 1.9, g + f * 1.6, [(0, 1.1, 0.6, 0.6), (0.2, 1.4, 0.75, 0.75), (1, 1.2, 0.65, 0.65)], "dark", up=(1, 0, 0))
        # Its two drums of rounds.
        p.lathe(g + V(-1.25, 0, 0), g + V(1.25, 0, 0), [(0, 0.6), (0.1, 0.95), (0.7, 0.95), (0.75, 0.5), (1.75, 0.5), (1.8, 0.95), (2.4, 0.95), (2.5, 0.6)], "accent", 14)
        barrels(p, g + f * 1.4, f, 4, 0.36, 4.4, 0.19, up=(1, 0, 0))
        arm(p, (2.3, 0, 14.0), (3.1, 1.2, 11.9), (1.3, 1.9, 12.5), 0.86)
        arm(p, (-2.3, 0, 14.0), (-2.9, 1.9, 12.4), (0.2, 4.3, 14.2), 0.86)


def skate_fan(p):
    """The ring and what holds the hub in it. Both sides use it."""
    r = FAN_SIZE
    p.lathe((0, 0, -0.75), (0, 0, 0.75), [(0, r * 0.88, "dark"), (0.1, r, "dark"), (0.4, r * 1.05, "armor"), (1.1, r * 1.05, "armor"), (1.4, r, "dark"), (1.5, r * 0.9, "dark"), (1.3, r * 0.84, "dark"), (0.2, r * 0.82, "dark")], "dark", 24, closed=True)
    p.lathe((0, 0, -0.62), (0, 0, 0), [(0, 0.3), (0.12, 0.5), (0.5, 0.5), (0.6, 0.3)], "frame", 12)
    for i in range(3):
        t = 2 * math.pi * i / 3 + math.pi / 2
        u = V(math.cos(t), math.sin(t), 0)
        p.beam(u * 0.4 - V(0, 0, 0.42), u * r * 0.86 - V(0, 0, 0.42), 0.22, 0.42, "frame", 0.04, up=(0, 0, 1))


def skate_rotor(p):
    r = FAN_SIZE
    for i in range(6):
        t = 2 * math.pi * i / 6
        u = V(math.cos(t), math.sin(t), 0)
        p.beam(u * 0.4 + V(0, 0, 0.18), u * r * 0.8 + V(0, 0, 0.18), 0.85, 0.12, "steel", 0.02, up=V(-u.y, u.x, 0) * 0.5 + V(0, 0, 1))
    p.lathe((0, 0, 0), (0, 0, 0.6), [(0, 0.45), (0.1, 0.56), (0.35, 0.52), (0.6, 0.12)], "bone", 12)


# Garfish -----------------------------------------------------------------------------------------
def garfish_hull(p):
    hips(p, 9.6, 0.74)
    slab(p, (0, 0, 10.9), (0, -0.1, 14.8), [(0, 1.8, 0.75, 0.75), (0.6, 3.0, 1.1, 1.1, 0.5), (1, 1.7, 0.6, 0.8)], "armor", cut=0.12)
    # A keel down its front.
    slab(p, (0, 0.75, 11.5), (0, 0.85, 14.4), [(0, 0.6, 0.3, 0.3), (0.6, 1.9, 0.55, 0.3, 0.3), (1, 1.0, 0.2, 0.3)], "accent")
    p.box((0, -1.4, 13.2), (1.8, 0.9, 2.2), "dark", 0.18)
    for s in (1, -1):
        # Two long fins that sweep back off its shoulders.
        slab(p, (s * 1.3, -1.2, 14.4), (s * 5.2, -3.4, 8.2), [(0, 1.0, 0.2, 0.2), (0.25, 2.1, 0.24, 0.2), (1, 0.5, 0.1, 0.1)], "armor", up=(s * 0.35, -1, 0.2), bands=((0.78, 1.0, "bone"),))
        bell(p, (s * 0.6, -1.7, 12.2), (s * 0.1, -0.35, -1), 0.6, 1.6)
        pad(p, (s * 1.6, 0, 15.3), (s * 3.2, 0, 12.9), 1.7, "accent", (s, 0, 0.7))
    # The arm it has no use for.
    arm(p, (-2.05, 0, 14.1), (-3.0, -0.6, 11.4), (-2.6, 0.3, 8.9), 0.8)


def garfish_head(p):
    head(p, (0, 0.2, 15.2), 0.8, wide=0.85)
    slab(p, (0, 0.5, 16.25), (0, -2.0, 16.95), [(0, 0.3, 0.14, 0.2), (0.4, 0.5, 0.34, 0.2), (1, 0.12, 0.1, 0.06)], "accent", up=(0, 0, 1), cut=0.05)


GARFISH_SHOULDER = V(2.05, 0, 14.1)


def garfish_gun(p):
    """One long line from the shoulder: arm, coil, barrel."""
    f = V(0, 1, 0)
    elbow = GARFISH_SHOULDER + V(0.45, 0, 0) + f * 2.3
    wrist = elbow + f * 2.4
    arm(p, GARFISH_SHOULDER, elbow, wrist, 0.8, face=(1, 0, 0))
    g = wrist + f * 0.7
    slab(p, g - f * 1.5, g + f * 1.9, [(0, 0.9, 0.5, 0.5), (0.25, 1.15, 0.65, 0.65), (0.8, 1.1, 0.6, 0.6), (1, 0.8, 0.42, 0.42)], "dark", up=(1, 0, 0))
    p.lathe(g + f * 1.7, g + f * 2.7, [(0, 0.4), (0.4, 0.4), (0.45, 0.34, "dark"), (1.0, 0.34, "dark"), (1.05, 0.5, "dark"), (2.3, 0.48, "dark"), (2.35, 0.4), (4.0, 0.37), (4.05, 0.46, "dark"), (5.3, 0.43, "dark"), (5.4, 0.37, "steel"), (5.4, 0.23, "dark"), (4.8, 0.22, "dark"), (4.8, 0.01, "dark")], "steel", 14)


def garfish_charge(p):
    g = GARFISH_SHOULDER + V(0.45, 5.4, 0)
    p.lathe(g + V(0, 2.12, 0), g + V(0, 2.72, 0), [(0, 0.36), (0.05, 0.46), (0.55, 0.46), (0.6, 0.36)], "sensor", 12)
    # Deep in the bore, which is dark as long as this isn't there.
    p.lathe(g + V(0, 6.6, 0), g + V(0, 6.85, 0), [(0, 0.2), (0.15, 0.2), (0.25, 0.05)], "sensor", 10)


# Grouper -----------------------------------------------------------------------------------------
def grouper_hull(p):
    hips(p, 8.3, 1.3)
    chest(p, 10.2, 14.4, 3.6, 5.0, 2.0)
    p.box((0, -2.1, 12.6), (3.0, 1.6, 3.4), "dark", 0.25)
    for s in (1, -1):
        # Round tanks: one for each shoulder, one for each side of its back.
        for c, r in ((V(s * 4.1, -0.5, 14.5), 2.05), (V(s * 2.2, -3.2, 12.0), 1.85)):
            p.lathe(c - V(0, r, 0), c + V(0, r, 0), [(r - r * math.cos(math.pi * i / 8), max(0.02, r * math.sin(math.pi * i / 8)), "bone" if i == 4 else "armor") for i in range(9)], "armor", 16)
            p.lathe(c - V(0, 0.3, 0), c + V(0, 0.3, 0), [(0, r * 0.98), (0.05, r + 0.12), (0.55, r + 0.12), (0.6, r * 0.98)], "dark", 18)
        bell(p, (s * 2.2, -4.6, 11.4), (s * 0.1, -1, -0.5), 0.85, 1.6)


GROUPER_GUN = V(1.3, 3.2, 10.6)


def grouper_gun(p):
    f = ahead(GROUPER_LEAN)
    g = GROUPER_GUN
    with turned(p, (0, 0, 13.4), (-GROUPER_LEAN, 0, 0)):
        slab(p, g - f * 3.8, g + f * 2.6, [(0, 1.7, 0.9, 0.9), (0.15, 2.4, 1.3, 1.3), (0.7, 2.4, 1.3, 1.3), (1, 1.7, 0.95, 0.95)], "accent", up=(1, 0, 0), cut=0.14)
        for s in (1, -1):
            p.beam(g - f * 2.6 + V(1.3 * s, 0, 0), g + f * 1.2 + V(1.3 * s, 0, 0), 1.3, 0.3, "armor", 0.08, up=(1, 0, 0))
        # It only ever narrows toward the lens.
        p.lathe(g + f * 2.4, g + f * 3.4, [(0, 0.98, "dark"), (0.5, 0.98, "dark"), (0.55, 0.74, "dark"), (0.95, 0.74, "dark"), (1.0, 0.98, "steel"), (1.5, 0.98, "steel"), (1.55, 0.7, "dark"), (1.95, 0.7, "dark"), (2.0, 0.94, "steel"),
                                           (2.5, 0.92, "steel"), (2.55, 0.86, "dark"), (3.5, 0.84, "dark"), (3.55, 0.76, "steel"), (3.8, 0.76, "steel"), (3.85, 0.82, "dark"), (4.7, 0.8, "dark"), (4.75, 0.72, "steel"), (5.0, 0.72, "steel"), (5.05, 0.8, "accent"), (6.35, 0.76, "accent"),
                                           (6.5, 0.66, "steel"), (6.5, 0.42, "dark"), (5.6, 0.4, "dark"), (5.6, 0.01, "dark")], "dark", 16)
        arm(p, (3.2, 0.2, 13.4), (4.8, 0.4, 10.9), (2.8, 2.6, 10.3), 1.25)
        arm(p, (-3.2, 0.2, 13.4), (-4.2, 2.2, 11.2), (-0.1, 5.6, 11.0), 1.25)


def grouper_charge(p):
    f = ahead(GROUPER_LEAN)
    g = GROUPER_GUN + f * 2.4
    with turned(p, (0, 0, 13.4), (-GROUPER_LEAN, 0, 0)):
        for t in (0.53, 1.53):
            p.lathe(g + f * t, g + f * (t + 0.45), [(0, 0.76), (0.04, 0.9), (0.41, 0.9), (0.45, 0.76)], "sensor", 14)
        # Deep in the bore, which is dark as long as this isn't there.
        p.lathe(g + f * 5.65, g + f * 6.0, [(0, 0.38), (0.2, 0.36), (0.35, 0.1)], "sensor", 12)


def build_parts():
    parts = []

    def one(name, k, pivot, build):
        part = Part(name, V(*pivot) * k)
        with part.at(scale=(k, k, k)):
            build(part)
        part.finish()
        parts.append(part)

    def legs(name, k, hip, long, w, below, **shape):
        for side, letter in ((1, "R"), (-1, "L")):
            x, high = hip
            def upper(p):
                with p.at(scale=(k, k, k)):
                    thigh(p, x, high, long, w)
            def lower(p):
                with p.at(scale=(k, k, k)):
                    shin(p, x, high - long, below, w, **shape)
            parts.append(mirrored(upper, f"{name}_thigh_{letter}", V(x, 0, high) * k, None, side))
            parts.append(mirrored(lower, f"{name}_shin_{letter}", V(x, 0, high - long) * k, None, side))

    one("skate_hull", SKATE, (0, 0, 14.0), skate_hull)
    one("skate_head", SKATE, (0, 0, 15.0), lambda p: head(p, (0, 0.3, 15.2), 0.88))
    one("skate_eyes", SKATE, (0, 0, 15.0), lambda p: slit(p, (0, 0.3, 15.2), 0.88))
    one("skate_gun", SKATE, (0, 0, 14.0), skate_gun)
    one("skate_fan", SKATE, (0, 0, 0), skate_fan)
    one("skate_rotor", SKATE, (0, 0, 0), skate_rotor)
    legs("skate", SKATE, SKATE_HIP, SKATE_THIGH, 0.86, SKATE_SHIN, foot="shoe")
    one("garfish_hull", GARFISH, (0, 0, 14.1), garfish_hull)
    one("garfish_head", GARFISH, (0, 0, 15.0), garfish_head)
    one("garfish_eyes", GARFISH, (0, 0, 15.0), lambda p: slit(p, (0, 0.2, 15.2), 0.8, wide=0.85))
    one("garfish_gun", GARFISH, (0, 0, 14.1), garfish_gun)
    one("garfish_charge", GARFISH, (0, 0, 14.1), garfish_charge)
    legs("garfish", GARFISH, GARFISH_HIP, GARFISH_THIGH, 0.8, GARFISH_SHIN, foot="jet", mat="accent", cap="armor")
    one("grouper_hull", GROUPER, (0, 0, 13.4), grouper_hull)
    one("grouper_head", GROUPER, (0, 0, 14.4), lambda p: head(p, (0, 0.8, 14.5), 1.0, wide=1.15))
    one("grouper_eyes", GROUPER, (0, 0, 14.4), lambda p: slit(p, (0, 0.8, 14.5), 1.0, wide=1.15))
    one("grouper_gun", GROUPER, (0, 0, 13.4), grouper_gun)
    one("grouper_charge", GROUPER, (0, 0, 13.4), grouper_charge)
    legs("grouper", GROUPER, GROUPER_HIP, GROUPER_THIGH, 1.3, GROUPER_SHIN, foot="jet")
    # The gaps between plates are painted like the rest, so that all of a piece is drawn in one go.
    for part in parts:
        part.m = [SLOT["dark"] if m == SLOT["recess"] else m for m in part.m]
    return parts


def seen_together(parts):
    """For the shade where they meet. The fan is apart from its owner, and what glows shades nothing."""
    whole = [[p for p in parts if p.name.startswith(kind)] for kind in ("skate", "garfish", "grouper")]
    apart = [p for p in parts if p.name in ("skate_fan", "skate_rotor")]
    glows = [p for p in parts if p.name.endswith(("_eyes", "_charge"))]
    return [[p for p in kind if p not in apart and p not in glows] for kind in whole] + [[p] for p in apart + glows]
