"""Carapace: a turtle whose shell leaves its back and stands in front of it.

Broad and low, in the blue gray of old slate with a belly of pale plates. Its head is a blunt beak under a heavy brow. Behind its
back six long plates float in one plane, held by nothing: they are the drones that hold up its shield. When they are out, all there
is on its back is a bare dome with the three lights that they hang on.

The pieces are called by their items in crates/mech-sim/src/parts.rs: `carapace_head`, `_torso`, `_arms`, `_legs`, `_engines`, and
`carapace_gun` with the gun and the plates. It is wider than the standard mech, and so are its joints: hips, shoulders and all that
hangs from them are further out, at the same height.
"""

import math
import random

from mathutils import Vector

from ammonite import both
from crosscurrent import CALM, dressed, hatch, jet, on, rivets, slots
from kit import Part, V, basis, mirrored
from plates import blade, hand as plated_hand, shell, tasset

HIP, KNEE, ANKLE, TOE = V(1.95, 0, 8.7), V(2.2, 0.15, 5), V(2.35, -0.12, 1.15), V(2.35, 1.32, 0.42)
SHOULDER, ARM, ELBOW, WRIST = V(2.9, -0.1, 13.2), V(4.5, -0.1, 13.2), V(4.72, -0.1, 9.85), V(4.78, 0.05, 6.85)
HEAD = V(0, 0.95, 14.55)
SIDE = V(1.7, -2.75, 11.9)      # an engine: it hangs straight down from here, and the stance slants it
PETALS, RING, LIP = 10, 1.0, -3.2
# Where the plates float: upper, middle and lower, seen from behind like the scutes round the edge of a shell.
SEATS = [V(2.0, -5.6, 18.0), V(4.1, -5.6, 14.5), V(2.0, -5.6, 11.0)]
WIDE, HIGH = 2.15, 3.3


def cap(p, at, out, r, mat="armor", bolts=6):
    """A round cover over the end of a joint."""
    at, out = Vector(at), Vector(out).normalized()
    p.lathe(at, at + out, [(0, r, "dark"), (0.06, r * 1.04, mat), (0.16, r * 0.98, mat), (0.2, r * 0.7, "steel"), (0.17, r * 0.62, "steel"), (0.24, r * 0.46, mat), (0.26, r * 0.1, mat)], mat, 18)
    B = basis(out, (0, 0.3, 1))
    for k in range(bolts):
        t = 2 * math.pi * k / bolts
        p.bolt(at + out * 0.18 + B @ V(math.cos(t), math.sin(t), 0) * r * 0.84, out, 0.05)


# Legs ------------------------------------------------------------------------------------------
def pelvis(p):
    shell(p, (0, 0, 7.3), (0, 0, 9.7), [(0, 1.0, 0.7, 0.8, 0.12), (0.4, 2.3, 1.05, 1.1, 0.18), (0.75, 3.1, 1.25, 1.25, 0.15), (1, 2.6, 1.1, 1.1, 0.1)], "dark", tech=0.4)
    shell(p, (0, 1.16, 6.3), (0, 1.36, 9.6), [(0, 0.5, 0.12, 0.25, 0.08), (0.3, 1.1, 0.24, 0.35, 0.2), (0.8, 1.6, 0.3, 0.35, 0.22), (1, 1.2, 0.12, 0.35, 0.1)], "armor", rim="accent", tech=0, cuts=(0.55,))
    shell(p, (0, 1.68, 7.5), (0, 1.72, 9.1), [(0, 0.3, 0.1, 0.2, 0.05), (0.5, 0.7, 0.16, 0.2, 0.1), (1, 0.4, 0.08, 0.2, 0.05)], "bone", tech=0, rim="accent")
    for k in range(3):
        z = 9.5 + 0.24 * k
        with p.at(scale=(1.1, 0.95, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.22), [(0, 1.2, "recess"), (0.05, 1.42), (0.17, 1.42), (0.22, 1.2, "recess")], "steel" if k == 1 else "frame", 24)
    shell(p, (0, -1.2, 7.1), (0, -1.3, 9.6), [(0, 0.8, 0.25, 0.25), (0.5, 1.8, 0.35, 0.45, 0, 0.12), (1, 1.5, 0.3, 0.3, 0, 0.05)], "armor", tech=0.3, rim="accent")

    def side(_):
        p.lathe((1.0, 0, 8.7), (2.0, 0, 8.7), [(0, 0.8, "recess"), (0.1, 0.96, "steel"), (0.3, 0.96), (0.36, 0.84, "recess"), (0.55, 0.84), (0.6, 0.96), (1.0, 0.92)], "frame", 22)
        p.pipe([(0.9, -1.05, 9.4), (1.6, -1.35, 9.0), (1.9, -0.95, 8.1)], 0.13, "recess", ribs=1)
        p.pipe([(0.7, -1.1, 9.5), (1.3, -1.5, 9.3), (1.6, -1.2, 8.5)], 0.1, "recess", ribs=1)
        p.piston((0.85, 1.15, 9.3), (1.75, 1.0, 7.9), 0.14)
        rivets(p, (0.62, 1.62, 8.95), (0.5, 1.6, 7.7), 5, (0.3, 1, 0), 0.05)
    both(p, side)


def skirt_front(p):
    p.box((1.35, 1.1, 9.35), (0.8, 0.45, 0.34), "steel", 0.05)
    tasset(p, (1.35, 1.25, 9.5), (1.95, 1.75, 6.9), 1.15, 1.45, "armor", (0.35, 1, 0.1), rim="accent", thick=0.18, point=0.14, cuts=(0.45,))
    rivets(p, (1.12, 1.62, 8.95), (1.2, 1.72, 8.45), 3, (0.35, 1, 0.1), 0.05)
    slots(p, (1.72, 1.86, 8.0), (1.8, 1.92, 7.5), 4, 0.6, (0.35, 1, 0.1))


def skirt_side(p):
    """The broad edge of the shell over each hip."""
    p.box((2.45, 0, 9.5), (0.5, 1.1, 0.4), "steel", 0.06)
    tasset(p, (2.3, 0.05, 9.95), (3.75, 0.1, 6.5), 1.9, 2.35, "armor", (1, 0.1, 0.38), rim="accent", thick=0.22, point=0.1, cuts=(0.36, 0.72))
    shell(p, (2.86, 0.06, 9.35), (3.78, 0.09, 7.15), [(0, 0.6, 0.1, 0.2, 0.05), (0.4, 1.2, 0.2, 0.25, 0.12), (1, 0.7, 0.08, 0.2, 0.04)], "bone", up=(1, 0.1, 0.38), tech=0, rim="accent", cuts=(0.5,))
    for s in (1, -1):
        rivets(p, (3.0, s * 0.86, 8.75), (3.45, s * 0.98, 7.6), 5, (1, 0.1, 0.38), 0.05)
        p.piston((2.3, s * 0.5, 9.2), (2.9, s * 0.55, 7.9), 0.12)
    p.mark((6, -0.75, 7.05), (-1, 0, 0), (0, 0, 1), 0.62, 0.42, "number")


def skirt_rear(p):
    p.box((1.1, -1.35, 9.35), (0.8, 0.4, 0.34), "steel", 0.05)
    tasset(p, (1.15, -1.35, 9.5), (1.6, -2.05, 6.7), 1.2, 1.45, "armor", (0.2, -1, 0.1), rim="accent", thick=0.17, point=0.14, cuts=(0.45,))
    slots(p, (1.38, -2.05, 7.9), (1.46, -2.16, 7.35), 4, 0.7, (0.2, -1, 0.1))
    p.piston((1.1, -1.1, 9.0), (1.3, -1.4, 7.6), 0.11)


def thigh(p):
    n = lambda t: HIP.lerp(KNEE, t)
    p.joint((1.15, 0, 8.7), (2.75, 0, 8.7), 0.98)
    p.cyl(HIP, KNEE, 0.6, "frame", 14)
    shell(p, n(0.04), n(0.88), [(0, 1.85, 1.15, 1.05, 0.05), (0.3, 2.35, 1.35, 1.2, 0.14), (0.75, 1.95, 1.15, 0.95, 0.12), (1, 1.6, 0.9, 0.75, 0.05)], "dark", cuts=(0.3, 0.72), tech=0.6)
    # A slab over the front of it, and a second one lower down that rides over the knee.
    shell(p, n(0.12) + V(0.02, 0.98, 0), n(0.62) + V(0, 0.98, 0), [(0, 1.0, 0.22, 0.35, 0.08), (0.4, 1.7, 0.36, 0.4, 0.16), (1, 1.4, 0.24, 0.35, 0.1)], "armor", tech=0.2, rim="accent")
    shell(p, n(0.58) + V(0.02, 0.86, 0), n(0.86) + V(0, 0.8, 0), [(0, 1.2, 0.2, 0.3, 0.1), (0.5, 1.5, 0.3, 0.3, 0.14), (1, 1.1, 0.14, 0.3, 0.1)], "armor", tech=0, rim="accent")
    shell(p, n(0.12) + V(0.95, -0.05, 0), n(0.8) + V(0.8, -0.05, 0), [(0, 0.8, 0.18, 0.25, 0.05), (0.35, 1.5, 0.28, 0.3, 0.08), (0.75, 1.25, 0.24, 0.3, 0.08), (1, 0.7, 0.12, 0.25, 0.03)], "armor", up=(1, 0, 0), tech=0, cuts=(0.5,))
    slots(p, n(0.27) + V(1.24, -0.05, 0), n(0.42) + V(1.22, -0.05, 0), 5, 0.8, (1, 0, 0))
    hatch(p, n(0.66) + V(1.12, -0.05, 0), (1, 0, 0.05), (0, 0, 1), 0.7, 0.5)
    for s in (1, -1):
        rivets(p, n(0.2) + V(s * 0.6, 1.3, 0), n(0.52) + V(s * 0.6, 1.3, 0), 4, (s * 0.4, 1, 0), 0.055)
        p.piston(KNEE + V(s * 0.45, -0.95, 1.75), KNEE + V(s * 0.45, -0.82, 0.2), 0.16)
    p.pipe([n(0.1) + V(-0.8, -0.65, 0), n(0.4) + V(-0.98, -0.95, 0), n(0.8) + V(-0.65, -0.8, 0)], 0.12, "recess", ribs=1)
    p.joint(KNEE - V(0.95, 0, 0), KNEE + V(0.95, 0, 0), 0.8)


def shin(p):
    a, b = ANKLE.lerp(KNEE, 0.06), ANKLE.lerp(KNEE, 0.92)
    n = lambda t: a.lerp(b, t)
    # It widens to the ground like the foot of an elephant.
    shell(p, a, b, [(0, 2.1, 1.05, 1.15, 0.14, 0.05), (0.16, 1.75, 0.9, 1.0, 0.16, 0.05), (0.55, 2.2, 1.05, 1.42, 0.24, 0.1), (0.85, 2.05, 1.05, 1.25, 0.24, 0.08), (1, 1.65, 0.85, 0.85, 0.16, 0)], "armor", cuts=(0.18, 0.5), tech=0.6)
    shell(p, n(0.2) + V(0, 0.95, 0), n(0.82) + V(0, 1.14, 0), [(0, 0.9, 0.18, 0.3, 0.09), (0.55, 1.35, 0.28, 0.4, 0.18), (1, 0.95, 0.12, 0.4, 0.1)], "armor", tech=0, rim="accent", cuts=(0.5,))
    # A heavy hem of plates round the ankle.
    shell(p, a + V(0, 0, -0.12), a + V(0, 0, 0.62), [(0, 2.45, 1.22, 1.3, 0.16, 0.05), (0.5, 2.4, 1.2, 1.28, 0.16, 0.05), (1, 2.05, 1.0, 1.1, 0.14, 0.05)], "armor", rim="accent", tech=0)
    for t in range(5):
        x = -0.8 + 0.4 * t
        p.bolt(a + V(x, 1.26 - 0.1 * abs(x), 0.3), (0.1 * x, 1, 0.1), 0.055)
    shell(p, n(0.3) + V(0.98, -0.3, 0), n(0.92) + V(1.05, -0.35, 0), [(0, 0.7, 0.14, 0.25, 0.04), (0.5, 1.5, 0.22, 0.3, 0.08), (1, 0.8, 0.1, 0.25, 0.02)], "dark", up=(1, -0.1, 0), tech=0, rim="accent")
    slots(p, n(0.5) + V(1.24, -0.32, 0), n(0.7) + V(1.26, -0.34, 0), 5, 0.8, (1, -0.1, 0), "burnt")
    hatch(p, n(0.62) + V(-1.1, 0.05, 0), (-1, 0, 0), (0, 0, 1), 0.6, 0.5)
    slots(p, n(0.5) + V(0, -1.46, 0), n(0.84) + V(0, -1.32, 0), 6, 1.1, (0, -1, 0), "burnt", 0.09, 0.3)
    for s in (0.42, -0.42):
        jet(p, n(0.4) + V(s, -1.42, 0), (0, -0.45, -1), 0.36)
        p.piston(n(0.06) + V(s * 1.7, -0.95, 0), n(0.42) + V(s * 2.2, -1.05, 0), 0.12)
    # The knee: a broad pale dome.
    q = KNEE + V(0, 0.9, 0)
    shell(p, q + V(0, 0.1, -1.35), q + V(0, -0.1, 1.25), [(0, 0.6, 0.12, 0.2, 0.05), (0.3, 1.45, 0.38, 0.4, 0.16), (0.62, 1.7, 0.46, 0.45, 0.2), (0.85, 1.35, 0.32, 0.4, 0.14), (1, 0.7, 0.08, 0.3, 0.05)], "bone", rim="accent", tech=0, cuts=(0.46,))
    for s in (1, -1):
        cap(p, KNEE + V(s * 0.93, 0, 0), (s, 0, 0), 0.58)
    p.mark((7, 0.35, 3.05), (-1, 0, 0), (0, 0, 1), 0.7, 0.2, "small")


def foot(p):
    p.joint((1.7, -0.12, 1.15), (3.0, -0.12, 1.15), 0.58)
    shell(p, (2.35, -1.4, 0.46), (2.35, 1.42, 0.38), [(0, 1.2, 0.36, 0.42, 0, 0, 0.18), (0.5, 1.5, 0.46, 0.34, 0.05, 0, 0.22), (1, 1.75, 0.34, 0.34, 0.05, 0, 0.2)], "dark", up=(0, 0, 1), tech=0)
    shell(p, (2.35, 0.35, 1.25), (2.35, 1.5, 0.74), [(0, 1.4, 0.28, 0.45, 0.14, 0, 0.18), (0.6, 1.8, 0.26, 0.42, 0.17, 0, 0.22), (1, 1.8, 0.18, 0.32, 0.13, 0, 0.2)], "armor", up=(0, 0.35, 1), rim="accent", tech=0)
    shell(p, (2.35, -1.12, 0.35), (2.35, -0.85, 1.7), [(0, 1.3, 0.36, 0.36, 0, 0.06, 0.18), (0.5, 1.2, 0.3, 0.44, 0, 0.1, 0.16), (1, 0.8, 0.16, 0.24, 0, 0.05, 0.12)], "armor", rim="accent", tech=0)
    for s in (0.55, -0.55):
        p.piston((2.35 + s, -0.65, 0.76), (2.35 + s * 0.9, -0.45, 1.6), 0.1)
        p.box((2.35 + s * 1.5, 0.3, 0.42), (0.3, 1.3, 0.5), "armor", 0.08)
        p.bolt((2.35 + s * 1.78, 0.0, 0.46), (s, 0, 0), 0.06)
        p.bolt((2.35 + s * 1.78, 0.6, 0.46), (s, 0, 0), 0.06)


def toe(p):
    """Three blunt claws side by side."""
    p.cyl((1.6, 1.32, 0.42), (3.1, 1.32, 0.42), 0.28, "steel", 14)
    for x, w, l in ((-0.58, 0.62, 2.55), (0, 0.72, 2.9), (0.58, 0.62, 2.55)):
        shell(p, (2.35 + x, 1.36, 0.36), (2.35 + x * 1.12, l, 0.24), [(0, w, 0.42, 0.32, 0.1, 0, 0.14), (0.5, w * 0.98, 0.36, 0.24, 0.1, 0, 0.14), (0.9, w * 0.8, 0.2, 0.2, 0.06, 0, 0.1), (1, w * 0.5, 0.08, 0.16, 0.02, 0, 0.05)], "armor", up=(0, 0, 1), tech=0, cuts=(0.4,))
        shell(p, (2.35 + x * 1.08, l - 0.6, 0.42), (2.35 + x * 1.12, l + 0.12, 0.2), [(0, w * 0.5, 0.12, 0.2, 0.05), (0.5, w * 0.6, 0.14, 0.2, 0.06), (1, w * 0.26, 0.05, 0.1, 0.02)], "bone", up=(0, 0.2, 1), tech=0)


# Body ------------------------------------------------------------------------------------------
BELLY = [(10.35, 2.4), (11.4, 3.05), (12.45, 3.6), (13.45, 3.75)]


def torso(p):
    for k in range(5):
        z = 9.8 + 0.22 * k
        with p.at(scale=(1.15, 0.9, 1)):
            p.lathe((0, 0, z), (0, 0, z + 0.2), [(0, 1.0, "recess"), (0.05, 1.2), (0.15, 1.2), (0.2, 1.0, "recess")], "steel" if k % 2 else "frame", 22)
    shell(p, (0, 0, 10.3), (0, -0.2, 14.75), [(0, 2.5, 1.2, 1.2), (0.35, 4.0, 1.6, 1.7, 0.2), (0.78, 5.0, 1.5, 2.1, 0.2), (1, 3.4, 0.8, 1.6)], "dark", steps=4, cuts=(0.42, 0.7), tech=0.6)
    # The belly of a turtle: broad plates, each one under the next.
    for i, (z, w) in enumerate(BELLY):
        shell(p, (0, 0.95 + 0.12 * i, z), (0, 0.95 + 0.1 * i, z + 1.3), [(0, w * 0.86, 0.75, 0.4, 0.12), (0.5, w, 0.85, 0.4, 0.16), (1, w * 0.9, 0.5, 0.4, 0.08)], "bone" if i < 3 else "armor", tech=0, rim=None if i < 3 else "accent", steps=2)
    # What each of them is held with, the seam down their middle, and the reactor's light in the gaps.
    for i, (z, w) in enumerate(BELLY):
        for s in (1, -1):
            for t in (0.3, 0.42):
                at, n = on(p, (s * w * t, 8, z + 0.52), (0, -1, 0))
                p.bolt(at, n, 0.065)
        if i < 3:
            at, n = on(p, (0, 8, z + 0.5), (0, -1, 0))
            p.beam(at + V(0, -0.02, -0.34), at + V(0, -0.02, 0.36), 0.1, 0.06, "dark", 0.015, up=(0, 1, 0))
            p.beam((-w * 0.36, 1.28 + 0.12 * i, z + 1.22), (w * 0.36, 1.28 + 0.12 * i, z + 1.22), 0.07, 0.5, "glow", 0.01, up=(0, 0, 1))
    for s in (1, -1):
        hatch(p, *on(p, (s * 1.0, 8, 14.05), (0, -1, 0)), (0, 0, 1), 0.8, 0.44)

    def side(s):
        p.joint((2.2, -0.1, 13.2), (3.4, -0.1, 13.2), 1.05)
        # Flank: a plate with slats, a brace, and what runs down to the hips.
        shell(p, (1.62, 0.35, 10.9), (2.35, 0.3, 13.0), [(0, 0.8, 0.14, 0.3, 0.04), (0.5, 1.35, 0.22, 0.35, 0.08), (1, 1.2, 0.12, 0.35, 0.04)], "armor", up=(1, 0.5, -0.3), tech=0, rim="accent")
        slots(p, (2.1, 0.6, 11.55), (2.34, 0.62, 12.2), 5, 0.75, (1, 0.5, -0.3))
        p.piston((1.15, 1.0, 10.2), (2.2, 1.05, 12.2), 0.16)
        p.pipe([(1.3, -0.8, 9.9), (1.85, -1.1, 10.8), (2.3, -1.2, 11.9)], 0.17, "recess", ribs=1)
        p.pipe([(1.35, 0.1, 9.8), (1.8, 0.2, 10.5), (2.0, 0.1, 11.2)], 0.12, "recess", ribs=1)
        # The collar that the head sits down in.
        shell(p, (1.0, 0.35, 14.25), (1.5, 0.1, 15.3), [(0, 1.5, 0.7, 0.9), (0.6, 1.0, 0.6, 0.9), (1, 0.4, 0.3, 0.6)], "armor", up=(0.4, 1, 0), rim="accent", inside="dark", deep=0, tech=0)
        # The arm that carries an engine.
        p.beam((0.9, -1.9, 12.4), SIDE + V(-0.1, 0.6, -0.35), 0.9, 1.0, "frame", 0.1)
        p.piston((1.0, -2.0, 10.7), SIDE + V(-0.35, 0.75, -1.1), 0.15)
    both(p, side)
    # The dome on its back, with ribs that the plates lie over at rest and the three lights they hang on.
    shell(p, (0, -2.1, 9.8), (0, -2.35, 16.3), [(0, 1.6, 0.8, 0.7), (0.4, 4.0, 1.0, 1.2, 0, 0.15), (0.75, 4.1, 1.0, 1.15, 0, 0.15), (1, 1.8, 0.7, 0.6)], "dark", steps=5, cuts=(0.2, 0.42, 0.62, 0.84), tech=0.5)
    shell(p, (0, -3.0, 10.4), (0, -3.0, 16.0), [(0, 0.4, 0.2, 0.3, 0, 0.05), (0.5, 0.95, 0.3, 0.75, 0, 0.12), (1, 0.4, 0.2, 0.3, 0, 0.05)], "bone", up=(0, 1, 0), tech=0, rim="accent", cuts=(0.3, 0.52, 0.74))
    for x, z in ((-1.3, 14.7), (1.3, 14.7), (0, 12.1)):
        at, _ = on(p, (x, -8, z), (0, 1, 0))
        a, b = at + V(0, 0.25, 0), at + V(0, -0.75, 0)
        p.lathe(a, b, [(0, 0.78, "armor"), (0.3, 0.76, "armor"), (0.38, 0.66, "steel"), (0.6, 0.62, "steel"), (0.62, 0.5, "recess"), (0.45, 0.46, "recess"), (0.46, 0.4, "glow"), (0.54, 0.3, "glow"), (0.56, 0.05, "glow")], "steel", 22)
        for k in range(6):
            t = math.pi * (k + 0.5) / 3
            p.bolt(at + V(0.7 * math.cos(t), -0.08, 0.7 * math.sin(t)), (0, -1, 0), 0.05)
            p.beam(at + V(0.56 * math.cos(t), -0.05, 0.56 * math.sin(t)), at + V(0.52 * math.cos(t), -0.5, 0.52 * math.sin(t)), 0.12, 0.14, "dark", 0.02, up=(math.cos(t), 0, math.sin(t)))
    for s in (1, -1):
        for z in (10.9, 13.0):
            at, n = on(p, (s * 1.45, -8, z), (0, 1, 0))
            with p.at(at, base=basis(n, (0, 0, 1))):
                p.plate([V(-0.42, -0.3, 0), V(0.42, -0.3, 0), V(0.42, 0.3, 0), V(-0.42, 0.3, 0)], "frame", 0.06, 0, 0.02)
                for k in range(4):
                    p.beam((-0.34, -0.2 + 0.13 * k, 0.08), (0.34, -0.2 + 0.13 * k, 0.08), 0.05, 0.1, "burnt", 0.012, up=(0, -0.7, 1))
    p.cyl((0, 0.7, 14.2), (0, 0.95, 15.0), 0.6, "frame", 18)
    p.mark((-1.28, 8, 13.62), (0, -1, 0), (0, 0, 1), 0.5, 0.2, "small")


def head(p):
    """A blunt beak under a heavy brow, low between the shoulders."""
    with p.at(HEAD):
        p.lathe((0, -0.1, -0.35), (0, 0, 0.35), [(0, 0.6, "recess"), (0.15, 0.7, "frame"), (0.35, 0.6, "recess"), (0.55, 0.66, "frame"), (0.7, 0.55)], "frame", 20)
        shell(p, (0, -0.6, 0.62), (0, 1.2, 0.5), [(0, 1.2, 0.55, 0.6), (0.45, 1.5, 0.6, 0.62, 0.05), (0.85, 1.1, 0.42, 0.5, 0.05), (1, 0.7, 0.3, 0.34)], "dark", up=(0, 0, 1), inside="dark", deep=0, **CALM)
        # The skull, and the brow that stands out over the eyes.
        shell(p, (0, -0.75, 0.95), (0, 1.22, 0.98), [(0, 1.1, 0.35, 0.3), (0.35, 1.6, 0.52, 0.2, 0.08), (0.8, 1.42, 0.36, 0.12, 0.1), (1, 0.9, 0.16, 0.08, 0.05)], "armor", up=(0, 0.06, 1), inside="armor", deep=0, rim="accent", **CALM)
        # The beak, in bone, and the jaw under it.
        shell(p, (0, 0.72, 0.62), (0, 1.62, 0.38), [(0, 1.0, 0.16, 0.3, 0.05), (0.5, 0.8, 0.16, 0.3, 0.08), (1, 0.3, 0.05, 0.2, 0.02)], "bone", up=(0, 0.25, 1), inside="bone", deep=0, cuts=(0.4,), **CALM)
        shell(p, (0, 0.2, 0.12), (0, 1.3, 0.14), [(0, 1.1, 0.18, 0.24), (0.6, 0.9, 0.18, 0.22), (1, 0.45, 0.1, 0.12)], "armor", up=(0, 0, 1), inside="armor", deep=0, rim="accent", **CALM)
        for s in (1, -1):
            # The slit bends back round each side.
            p.beam((s * 0.02, 1.13, 0.83), (s * 0.5, 1.02, 0.83), 0.11, 0.14, "sensor", 0.012, up=(0, 1, 0))
            p.beam((s * 0.48, 1.03, 0.83), (s * 0.72, 0.5, 0.83), 0.11, 0.14, "sensor", 0.012, up=(s, 0.3, 0))
            cap(p, (s * 0.7, -0.15, 0.62), (s, 0, 0), 0.3, "steel", 5)
            slots(p, (s * 0.35, -0.55, 1.36), (s * 0.35, 0.05, 1.48), 4, 0.36, (0, 0, 1))
            p.pipe([(s * 0.4, -0.7, 0.6), (s * 0.55, -0.95, 0.1), (s * 0.5, -0.7, -0.5)], 0.09, "recess", ribs=1)
            p.bolt((s * 0.36, 0.75, 1.3), (0, 0.2, 1), 0.05)


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    p.joint((2.9, -0.1, 13.2), (5.05, -0.1, 13.2), 0.95)
    shell(p, (3.0, -0.1, 13.35), (5.1, -0.1, 13.2), [(0, 1.7, 0.7, 0.6), (0.5, 2.1, 0.75, 0.75), (1, 1.6, 0.55, 0.6)], "dark", up=(0, 0, 1), tech=0)
    # Three great scales that overlap down the arm, the uppermost the largest.
    up = V(0.62, 0, 0.82)
    a, b = V(2.15, -0.1, 14.95), V(5.75, -0.1, 12.45)
    along = (b - a).normalized()
    shell(p, a.lerp(b, 0.42) - up * 0.18, b + along * 0.45 - up * 0.1, [(0, 2.6, 0.3, 0.5, 0.05), (0.6, 2.7, 0.42, 0.6, 0.1), (1, 1.9, 0.16, 0.5, 0.04)], "armor", up=up, rim="accent", inside="dark", tech=0)
    shell(p, a, a.lerp(b, 0.8), [(0, 2.1, 0.3, 0.6), (0.2, 2.8, 0.5, 0.7, 0.08), (0.65, 3.35, 0.72, 0.8, 0.14), (1, 2.5, 0.3, 0.6, 0.06)], "armor", up=up, rim="accent", inside="dark", deep=0, cuts=(0.42,), steps=4, tech=0.4)
    shell(p, a.lerp(b, 0.1) + up * 0.42, a.lerp(b, 0.64) + up * 0.62, [(0, 0.9, 0.12, 0.3, 0.04), (0.55, 1.7, 0.26, 0.4, 0.1), (1, 0.9, 0.1, 0.3, 0.03)], "bone", up=up, tech=0, rim="accent", inside="bone", deep=0, cuts=(0.55,))
    for s in (1, -1):
        for t in (0.3, 0.42, 0.54, 0.66):
            at, n = on(p, a.lerp(b, t) + V(0, s * 1.22, 0) + up * 5, -up)
            p.bolt(at, n, 0.06)
        slots(p, b + V(0.02, s * 0.62, 0) + up * 0.28, b + along * 0.32 + V(0, s * 0.55, 0) + up * 0.2, 4, 0.55, up)
    p.pipe([(2.9, -1.05, 13.6), (3.7, -1.45, 13.6), (4.5, -1.0, 13.3)], 0.15, "recess", ribs=1)
    p.pipe([(2.9, 0.8, 13.5), (3.7, 1.15, 13.4), (4.5, 0.8, 13.2)], 0.13, "recess", ribs=1)
    p.mark(a.lerp(b, 0.55) + V(0, 1.12, 0) + up * 5, -up, along * -1, 0.6, 0.42, "number")


def upper_arm(p):
    n = lambda t: ARM.lerp(ELBOW, t)
    p.cyl(ARM, ELBOW, 0.55, "frame", 14)
    shell(p, n(0.04), n(0.84), [(0, 1.5, 0.9, 0.85), (0.35, 1.8, 0.98, 0.95), (1, 1.4, 0.78, 0.76)], "dark", up=(1, 0.3, 0), cuts=(0.5,), tech=0.5)
    shell(p, n(0.36) + V(0.8, 0.05, 0), n(0.84) + V(0.76, 0.05, 0), [(0, 0.9, 0.12, 0.25, 0.05), (0.5, 1.3, 0.22, 0.3, 0.08), (1, 0.8, 0.1, 0.25, 0.02)], "armor", up=(1, 0.1, 0), tech=0, rim="accent")
    p.joint(ELBOW - V(0, 0.95, 0), ELBOW + V(0, 0.95, 0), 0.74)
    p.piston(ELBOW + V(-0.72, 0.25, 0.2), ELBOW + V(-0.86, 0.25, 2.0), 0.15)
    p.piston(ELBOW + V(-0.72, -0.25, 0.2), ELBOW + V(-0.86, -0.25, 2.0), 0.15)
    p.pipe([n(0.3) + V(0.1, -0.95, 0), n(0.6) + V(0.2, -1.08, 0), n(0.95) + V(0.35, -0.8, 0)], 0.1, "recess", ribs=1)


def forearm(p):
    along = lambda t: ELBOW.lerp(WRIST, t)
    p.cyl(ELBOW, WRIST, 0.5, "frame", 14)
    shell(p, along(0.02), along(0.92), [(0, 1.55, 0.88, 0.8, 0.1), (0.3, 2.15, 1.12, 1.0, 0.16), (0.8, 1.9, 1.0, 0.92, 0.14), (1, 2.0, 1.04, 0.98, 0.12)], "armor", up=(1, 0.15, 0), cuts=(0.26, 0.76), rim="accent", tech=0.5)
    # A slab of bone along the outside, like the edge of a flipper.
    shell(p, along(0.9) + V(1.02, -0.05, 0), along(-0.12) + V(1.15, -0.12, 0), [(0, 0.7, 0.12, 0.3, 0.03), (0.4, 1.25, 0.24, 0.35, 0.1), (0.8, 1.1, 0.2, 0.3, 0.08), (1, 0.4, 0.06, 0.2, 0.02)], "bone", up=(1, 0.1, 0), tech=0, rim="accent", cuts=(0.48,))
    slots(p, along(0.34) + V(-0.94, 0, 0), along(0.64) + V(-0.9, 0, 0), 6, 0.85, (-1, 0, 0))
    for s in (1, -1):
        p.piston(along(0.7) + V(0, s * 0.72, 0), along(1.02) + V(0, s * 0.4, 0), 0.11)
        cap(p, ELBOW + V(0, s * 0.93, 0), (0, s, 0), 0.52)
        rivets(p, along(0.42) + V(0.62, s * 0.98, 0), along(0.7) + V(0.58, s * 0.88, 0), 4, (0.6, s, 0), 0.055)
    p.lathe(along(0.88), along(1.02), [(0, 0.66, "dark"), (0.1, 0.76, "steel"), (0.3, 0.76, "steel"), (0.36, 0.6, "recess")], "steel", 22)


def hand(p):
    """The right one is a fist round a grip. The left one is open, since it is the hand that sends the plates out."""
    left = p.name.endswith("_L")
    plated_hand(p, WRIST + V(0, 0, -0.2), (0.0, 0.12, -1), (-1, 0.0, 0), 1.42, 20 if left else 68, back="armor", spread=9 if left else 6)
    shell(p, WRIST + V(0.6, 0.1, -0.35), WRIST + V(0.66, 0.2, -1.5), [(0, 0.8, 0.12, 0.2, 0.04), (0.5, 1.25, 0.2, 0.24, 0.06), (1, 0.95, 0.12, 0.2, 0.03)], "armor", up=(1, 0, 0), tech=0, rim="accent")


# Engines ---------------------------------------------------------------------------------------
def engine(p):
    """Short and thick. It lifts a great weight, slowly."""
    with p.at(SIDE):
        top = V(0, 0, 0.75)
        p.lathe(top, top - V(0, 0, 1), [(0, 0.5, "recess"), (-0.08, 0.72, "steel"), (0.05, 0.9, "steel"), (0.2, 0.98, "armor"), (0.7, 1.12, "armor"), (1.1, 1.18, "armor"), (1.14, 1.26, "accent"), (1.46, 1.26, "accent"), (1.5, 1.16, "armor"),
                                      (2.3, 1.1, "armor"), (2.36, 0.98, "steel"), (2.6, 0.96, "steel"), (2.64, 0.84, "recess"), (3.1, 0.84, "recess"), (3.12, 0.98, "steel"), (3.34, 1.0, "steel"), (3.4, 0.9, "burnt"), (3.75, 0.86, "burnt"),
                                      (3.6, 0.7, "heat"), (3.0, 0.5, "heat"), (2.95, 0.1, "heat")], "armor", 26)
        p.lathe(top + V(0, 0, 0.32), top - V(0, 0, 0.7), [(0, 0.03, "steel"), (0.2, 0.2, "steel"), (0.42, 0.28, "dark")], "steel", 14)
        for k in range(8):
            t = 2 * math.pi * k / 8
            o = V(math.cos(t), math.sin(t), 0)
            p.beam(top + o * 0.2 + V(0, 0, -0.12), top + o * 0.66 + V(0, 0, -0.08), 0.06, 0.2, "steel", 0.01, up=(0, 0, 1))
            p.cyl(top + o * 1.0 - V(0, 0, 2.45), top + o * 0.95 - V(0, 0, 3.2), 0.07, "steel" if k % 2 else "recess", 8)
            p.bolt(top + o * 1.27 - V(0, 0, 1.3), o, 0.06)
        # Two pale fins, and the block that it hangs from.
        for t in (-1.0, -2.1):
            o = V(math.cos(t), math.sin(t), 0)
            blade(p, [top + o * 1.0 - V(0, 0, 0.3), top + o * 1.34 - V(0, 0, 1.2), top + o * 1.12 - V(0, 0, 2.3)], [(0, 0.1, 0.1), (0.5, 0.3, 0.42), (1, 0.1, 0.1)], "bone", up=o, steps=3)
        p.box((-0.2, 0.8, -0.35), (0.9, 0.7, 1.1), "frame", 0.08)
        for z in (-0.65, -0.05):
            p.bolt((-0.66, 0.85, z), (-1, 0, 0), 0.08)
        p.mark(top + V(6, -0.25, -1.9), (-1, 0, 0), (0, 0, 1), 0.7, 0.22, "small")


def petal_pivot(i):
    t = 360 * (i + 0.5) / PETALS
    return SIDE + V(math.cos(math.radians(t)) * RING, math.sin(math.radians(t)) * RING, LIP + 0.18), t


def petal(p, i):
    """One leaf of the exhaust. It opens and closes about its upper edge."""
    _, t = petal_pivot(i)
    with p.at(SIDE, (0, 0, t)):
        z = LIP + 0.18
        half = RING * math.tan(math.pi / PETALS)
        shell(p, (RING, 0, z + 0.1), (RING, 0, z - 0.95), [(0, half * 1.88, 0.06, 0.06, 0, 0, 0.03), (0.7, half * 1.8, 0.06, 0.06, 0, 0, 0.03), (1, half * 1.4, 0.04, 0.05, 0, 0, 0.02)], "burnt", up=(1, 0, 0), tech=0, lip=0.02, inside="burnt")
        p.beam((RING + 0.08, 0, z - 0.05), (RING + 0.08, 0, z - 0.7), 0.16, 0.08, "steel", 0.02, up=(1, 0, 0))


# The plates ------------------------------------------------------------------------------------
def outline(k, z, w=WIDE, h=HIGH):
    """Long and eight-cornered, a little wider above the middle than below it."""
    return [V(x * k, y * k, z) for x, y in ((-w * 0.34, h / 2), (-w / 2, h * 0.22), (-w * 0.44, -h * 0.26), (-w * 0.2, -h / 2), (w * 0.2, -h / 2), (w * 0.44, -h * 0.26), (w / 2, h * 0.22), (w * 0.34, h / 2))]


FIST = WRIST + V(0, 0.56, -0.87)     # the middle of its right fist, which holds the grip on the gun's back
BORE, REAR, FRONT = -1.72, -2.1, 2.05


def bore(y=0.0, x=0.0, z=0.0):
    """A place on the gun: y along its bore from right under the fist, and x and z from that line."""
    return FIST + V(x, y, BORE + z)


def gun(p):
    """Short and as thick as its forearm: a block of iron in armor, with a drum on each flank that shows how full it is."""
    p.cyl(FIST + V(0, -0.9, 0), FIST + V(0, 0.9, 0), 0.2, "recess", 12)
    for y in (-1.08, 1.08):
        p.beam(FIST + V(0, y, 0.16), FIST + V(0, y * 1.1, -0.85), 0.46, 0.42, "steel", 0.06, up=(0, 1, 0))
        p.cyl(FIST + V(-0.3, y, 0), FIST + V(0.3, y, 0), 0.2, "dark", 12)
    p.beam(FIST + V(0, 0.5, -0.28), FIST + V(0, 0.44, -0.6), 0.14, 0.16, "steel", 0.02)
    shell(p, bore(REAR), bore(FRONT), [(0, 1.5, 0.76, 0.66), (0.12, 2.1, 1.02, 0.94), (0.45, 2.26, 1.08, 1.12), (0.82, 2.24, 1.06, 1.08), (1, 2.12, 0.98, 0.98)], "armor", up=(0, 0, 1), cuts=(0.3, 0.72), rim="accent", steps=4, tech=0.25)
    # A keel of bone under it, and a hump of dark armor on its back ahead of the grip.
    blade(p, [bore(-1.7, z=-0.82), bore(-0.4, z=-1.14), bore(0.9, z=-1.16), bore(1.9, z=-0.9)], [(0, 0.2, 0.2), (0.5, 0.62, 0.34), (1, 0.2, 0.2)], "bone", up=(1, 0, 0), steps=3)
    p.beam(bore(1.45, z=0.98), bore(2.2, z=0.92), 0.9, 0.34, "dark", 0.08, up=(0, 0, 1))
    slots(p, bore(1.52, z=1.17), bore(2.1, z=1.12), 5, 0.62, (0, 0, 1), "steel", 0.08, 0.12)
    for s in (1, -1):
        side = V(s, 0, 0)
        # The drum lies in a cradle, and light shows between its hoops.
        p.beam(bore(-1.35, s * 1.09, -0.12), bore(1.45, s * 1.09, -0.12), 1.0, 0.16, "recess", 0.04, up=side)
        p.lathe(bore(-1.3, s * 1.23, -0.12), bore(1.4, s * 1.23, -0.12), [(0, 0.2, "steel"), (0.1, 0.4, "steel"), (0.42, 0.44, "armor"), (0.48, 0.34, "glow"), (0.68, 0.34, "glow"), (0.74, 0.46, "armor"), (1.0, 0.46, "armor"), (1.06, 0.34, "glow"), (1.26, 0.34, "glow"), (1.32, 0.46, "armor"), (1.58, 0.46, "armor"), (1.64, 0.34, "glow"), (1.84, 0.34, "glow"), (1.9, 0.44, "armor"), (2.3, 0.4, "steel"), (2.42, 0.2, "steel")], "steel", 22)
        for y in (-1.12, 1.12):
            p.beam(bore(y, s * 1.15, 0.5), bore(y, s * 1.15, -0.76), 0.3, 0.3, "steel", 0.06, up=side)
            for z in (0.4, -0.66):
                p.bolt(bore(y, s * 1.32, z), side, 0.08)
        p.pipe([bore(-1.3, s * 1.23, -0.12), bore(-1.85, s * 1.24, -0.16), bore(-2.25, s * 0.8, -0.1), bore(-2.3, s * 0.35, 0)], 0.12, "recess", ribs=1)
        rivets(p, bore(1.55, s * 1.1, 0.3), bore(1.55, s * 1.1, -0.6), 4, side, 0.05)
    p.lathe(bore(REAR + 0.1), bore(REAR - 0.4), [(0, 0.5, "steel"), (0.24, 0.52, "steel"), (0.3, 0.4, "recess"), (0.42, 0.4, "burnt"), (0.46, 0.48, "steel"), (0.62, 0.42, "steel"), (0.64, 0.24, "recess")], "steel", 20)
    # What the muzzle slides in.
    p.lathe(bore(FRONT - 0.15), bore(FRONT + 1), [(0, 0.8, "dark"), (0.22, 0.86, "steel"), (0.34, 0.86, "steel"), (0.38, 0.68, "chrome"), (1.2, 0.66, "chrome")], "chrome", 24)
    p.mark(bore(-1.7, 4, 0.5), (-1, 0, 0), (0, 0, 1), 0.7, 0.2, "code")


def barrel(p):
    """Shorter than it is thick around. It is thrown back by a shot, and slides home again."""
    dressed(p, bore(FRONT + 0.32), 1.1, 1.0, 2.75, 0.46, vents=1, k=1.2)


def scute(p, seat):
    """One plate of the shell. Its keel looks away from the mech at rest, and at the enemy once it is out. Its pilot only sees the
    other side: four small engines round the coil that holds up the shield."""
    with p.at(seat, base=basis(V(0, -1, 0), V(0, 0, 1))):
        p.loft([outline(0.8, -0.3), outline(0.95, -0.24), outline(1, -0.1), outline(1, 0.06), outline(0.94, 0.15)], "accent", tint=0.5)
        p.loft([outline(0.87, 0.1), outline(0.85, 0.24), outline(0.6, 0.4)], "armor", tint=0.5)
        p.loft([outline(0.5, 0.36), outline(0.47, 0.45), outline(0.42, 0.45)], "dark", tint=0.5)
        p.loft([outline(0.4, 0.42), outline(0.35, 0.56), outline(0.16, 0.66)], "bone", tint=0.5)
        rim = outline(0.955, 0.12)
        for i in range(8):
            # Along the edges runs the light of the field, broken at the corners.
            a, b = rim[i], rim[(i + 1) % 8]
            if i in (1, 5, 0, 6, 2, 4):
                p.beam(a.lerp(b, 0.16), a.lerp(b, 0.84), 0.09, 0.1, "glow", 0.015, up=(0, 0, 1))
        for q in outline(0.72, 0.33):
            p.bolt(q, q.normalized() * 0.3 + V(0, 0, 1), 0.055)
        for s in (1, -1):
            p.beam((s * 0.66, 0.42, 0.315), (s * 0.6, -0.5, 0.315), 0.05, 0.05, "recess", 0.01, up=(s * 0.3, 0, 1))
            slots(p, (s * 0.2, 1.1, 0.33), (s * 0.2, 1.32, 0.27), 3, 0.3, (0, 0.2, 1))
        # Its other side.
        p.loft([outline(0.74, -0.28)[::-1], outline(0.7, -0.38)[::-1], outline(0.56, -0.42)[::-1]], "dark", tint=0.5)
        p.lathe((0, 0.05, -0.36), (0, 0.05, -1.36), [(0, 0.62, "armor"), (0.1, 0.6, "armor"), (0.14, 0.5, "steel"), (0.2, 0.46, "steel"), (0.21, 0.4, "recess"), (0.1, 0.36, "recess"), (0.11, 0.3, "glow"), (0.18, 0.2, "glow"), (0.19, 0.03, "glow")], "steel", 20)
        for k in range(6):
            t = math.pi * k / 3
            o = V(math.cos(t), math.sin(t), 0)
            p.beam(V(0, 0.05, -0.44) + o * 0.48, V(0, 0.05, -0.4) + o * 0.72, 0.1, 0.12, "steel", 0.02, up=(0, 0, 1))
        for x, y in ((0.52, 0.98), (-0.52, 0.98), (0.42, -1.02), (-0.42, -1.02)):
            jet(p, (x, y, -0.36), (x * 0.25, y * 0.12, -1), 0.17)
        for s in (1, -1):
            p.pipe([(s * 0.5, 0.75, -0.42), (s * 0.68, 0.3, -0.46), (s * 0.6, -0.4, -0.46), (s * 0.42, -0.8, -0.42)], 0.055, "recess", ribs=1, steps=3)


# What there is ---------------------------------------------------------------------------------
JOINTED = {
    "carapace_legs": [(skirt_front, (1.35, 1.2, 9.45), "pelvis"), (skirt_side, (2.35, 0, 9.6), "pelvis"), (skirt_rear, (1.15, -1.4, 9.4), "pelvis"),
                      (thigh, HIP, "pelvis"), (shin, KNEE, "thigh"), (foot, ANKLE, "shin"), (toe, TOE, "foot")],
    "carapace_arms": [(shoulder, SHOULDER, "torso"), (upper_arm, ARM, "shoulder"), (forearm, ELBOW, "upper_arm"), (hand, WRIST, "forearm")],
    "carapace_engines": [(engine, SIDE, "torso")],
}


def build_parts():
    parts = []

    def one(name, pivot, parent, build):
        part = Part(name, pivot, parent, random.Random(name).randrange(100))
        build(part)
        part.finish()
        parts.append(part)

    one("carapace_legs/pelvis", (0, 0, 9.0), None, pelvis)
    one("carapace_torso/torso", (0, 0, 9.9), "pelvis", torso)
    one("carapace_head/head", HEAD, "torso", head)
    for side, letter in ((1, "R"), (-1, "L")):
        for item, pieces in JOINTED.items():
            own = [build.__name__ for build, _, _ in pieces]
            for build, pivot, parent in pieces:
                if parent in own:
                    above = f"{item}/{parent}_{letter}"
                elif parent == "pelvis":
                    above = "carapace_legs/pelvis"
                else:
                    above = "torso" if parent == "torso" else f"{parent}_{letter}"
                parts.append(mirrored(build, f"{item}/{build.__name__}_{letter}", pivot, above, side))
        for i in range(PETALS):
            parts.append(mirrored(lambda p, i=i: petal(p, i), f"carapace_engines/petal{i}_{letter}", petal_pivot(i)[0], f"carapace_engines/engine_{letter}", side))
        for i, seat in enumerate(SEATS):
            parts.append(mirrored(lambda p, seat=seat: scute(p, seat), f"carapace_gun/scute{i}_{letter}", seat, "torso", side))
    # One gun, in its right hand.
    parts.append(mirrored(gun, "carapace_gun/gun_R", FIST, "hand_R", 1))
    parts.append(mirrored(barrel, "carapace_gun/barrel_R", bore(FRONT), "carapace_gun/gun_R", 1))
    return parts
