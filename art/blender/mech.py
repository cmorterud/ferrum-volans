"""The first mech: a 17 m humanoid built around two big engines.

Each engine wears three broad radiator vanes. Cold, they lie shut along its back like armor; when
the engines run hot they swing out and their tubes glow, so the silhouette itself shows the boost.
The red and pale bands come from the lionfish, Pterois volans.
"""

import math

from mathutils import Vector

from kit import Part, V, mirrored, rect_ring

HIP = (1.65, 0.0, 8.7)
KNEE = (1.85, 0.15, 5.0)
ANKLE = (1.98, -0.12, 1.15)
TOE = (1.98, 1.32, 0.42)
SHOULDER = (2.55, -0.1, 13.0)
ELBOW = (4.05, -0.1, 9.75)
WRIST = (4.1, 0.05, 6.75)
ENGINE = (2.15, -3.0, 13.3)
PETALS = 10
VANES = (-42.0, -92.0, -142.0)  # where the radiators sit round an engine, in degrees from its outer side
HINGE = 1.05   # how far up the engine they hinge


def ngon(r, z, n=12, sx=1.0, sy=1.0, cx=0.0, cy=0.0, turn=0.5):
    return [V(cx + sx * r * math.cos(2 * math.pi * (i + turn) / n),
              cy + sy * r * math.sin(2 * math.pi * (i + turn) / n), z) for i in range(n)]


def quad(*p):
    return [Vector(a) for a in p]


# Core ------------------------------------------------------------------------------------------
def pelvis():
    p = Part("pelvis", (0, 0, 9.0))
    p.armor([rect_ring(1.5, 1.6, 0.75, -0.8, 0.25, 8.0), rect_ring(2.0, 2.0, 0.95, -0.95, 0.3, 8.6),
             rect_ring(2.3, 2.2, 0.95, -0.95, 0.3, 9.45)], "dark", 0.9)
    # Front keel, with a lit marker.
    p.armor([rect_ring(0.55, 0.6, 1.0, 0.4, 0.12, 7.45), rect_ring(0.95, 0.9, 1.35, 0.4, 0.2, 8.4),
             rect_ring(1.15, 1.0, 1.25, 0.4, 0.2, 9.35)], "armor", 1.6, 0.07, extra=0.1)
    p.box((0, 1.4, 8.75), (0.34, 0.12, 0.5), "dark", 0.03)
    p.box((0, 1.46, 8.75), (0.18, 0.06, 0.34), "sensor", 0.02)
    p.armor([rect_ring(0.7, 0.6, -0.6, -1.1, 0.12, 7.7), rect_ring(1.1, 1.0, -0.6, -1.45, 0.2, 8.6),
             rect_ring(1.2, 1.1, -0.6, -1.3, 0.2, 9.4)], "armor", 1.2, 0.07)
    for s in (1, -1):
        p.joint((s * 0.95, 0, 8.7), (s * 1.75, 0, 8.7), 0.72)
        p.pipe([(s * 0.8, -0.8, 9.3), (s * 1.3, -1.0, 9.0), (s * 1.5, -0.7, 8.4)], 0.09, "recess", ribs=1)
        p.pipe([(s * 0.7, 0.8, 9.3), (s * 1.25, 0.95, 9.1), (s * 1.5, 0.6, 8.5)], 0.07, "steel", ribs=1)
        p.box((s * 1.35, 0, 9.4), (0.9, 1.3, 0.4), "frame", 0.08)
    p.lathe((0, 0, 9.3), (0, 0, 9.95), [(0, 1.0, "steel"), (0.12, 1.05, "steel"), (0.2, 0.9, "recess"),
            (0.3, 0.95, "frame"), (0.4, 0.85, "recess"), (0.5, 0.9, "frame"), (0.65, 0.8)], "frame", 28)
    return p


def skirt_front(p):
    p.box((0.95, 1.05, 9.4), (0.75, 0.3, 0.3), "steel", 0.05)
    p.armor([rect_ring(0.9, 0.8, 1.55, 1.2, 0.1, 7.2, 1.25), rect_ring(1.2, 1.1, 1.62, 1.15, 0.12, 8.2, 1.18),
             rect_ring(0.95, 0.9, 1.35, 1.05, 0.1, 9.4, 1.05)], "armor", 1.5, 0.07, calm=0.8,
            mats={(0, 0): "accent"})


def skirt_side(p):
    p.box((2.35, 0, 9.35), (0.3, 1.0, 0.3), "steel", 0.05)
    p.armor([rect_ring(0.42, 0.42, 0.75, -0.85, 0.1, 6.9, 2.95), rect_ring(0.6, 0.6, 1.0, -1.05, 0.14, 8.2, 2.8),
             rect_ring(0.4, 0.4, 0.75, -0.8, 0.1, 9.45, 2.4)], "armor", 1.4, 0.07, calm=0.7,
            mats={(1, 6): "accent"})
    for y in (-0.42, 0.42):
        p.nozzle((2.85, y, 7.1), (0.15, 0, -1), 0.24, 0.5, 8)


def skirt_rear(p):
    p.box((0.95, -1.05, 9.35), (0.7, 0.3, 0.3), "steel", 0.05)
    p.armor([rect_ring(0.8, 0.9, -1.45, -1.95, 0.1, 7.1, 1.25), rect_ring(1.1, 1.15, -1.25, -1.85, 0.12, 8.3, 1.15),
             rect_ring(0.9, 0.9, -1.0, -1.35, 0.1, 9.4, 1.0)], "armor", 1.0, 0.07)
    p.nozzle((1.25, -1.7, 7.25), (0, -0.35, -1), 0.3, 0.6, 8)


def torso():
    p = Part("torso", (0, 0, 9.9), "pelvis")
    # Waist: stacked rings, hoses and pistons that show between chest and hips.
    for i in range(4):
        z = 9.85 + i * 0.27
        p.lathe((0, 0, z), (0, 0, z + 0.24), [(0, 0.78), (0.05, 0.92), (0.17, 0.92), (0.24, 0.78)],
                "frame" if i % 2 else "steel", 24)
    for s in (1, -1):
        p.piston((s * 0.75, 0.75, 9.75), (s * 1.0, 0.85, 11.1), 0.13)
        p.piston((s * 0.75, -0.75, 9.75), (s * 1.0, -0.8, 11.1), 0.13)
        p.pipe([(s * 1.05, 0.2, 9.6), (s * 1.3, 0.25, 10.2), (s * 1.15, 0.2, 10.9)], 0.13, "recess", ribs=1)
        p.pipe([(s * 1.0, -0.25, 9.6), (s * 1.25, -0.3, 10.2), (s * 1.1, -0.2, 10.9)], 0.13, "recess", ribs=1)
    # Belly guard.
    p.armor([rect_ring(0.8, 0.8, 1.05, 0.7, 0.1, 9.9), rect_ring(1.35, 1.2, 1.3, 0.7, 0.15, 10.7)],
            "dark", 0.7, 0.05)
    # Rib cage.
    p.armor([rect_ring(2.5, 2.4, 1.1, -1.1, 0.4, 10.75), rect_ring(3.6, 3.4, 1.5, -1.25, 0.5, 11.7),
             rect_ring(4.2, 4.0, 1.6, -1.35, 0.5, 13.0), rect_ring(3.4, 3.4, 1.0, -1.25, 0.45, 14.1)],
            "dark", 1.1, 0.06)
    # Breast plates, one each side of the cockpit, over big intakes.
    for s in (1, -1):
        with p.at(scale=(s, 1, 1)):
            lo = [V(0.72, 1.75, 11.75), V(1.95, 1.4, 11.95), V(1.95, 0.9, 11.95), V(0.72, 0.9, 11.75)]
            m1 = [V(0.72, 2.45, 12.5), V(2.25, 1.85, 12.6), V(2.3, 0.9, 12.6), V(0.72, 0.9, 12.5)]
            m2 = [V(0.72, 2.3, 13.35), V(2.2, 1.7, 13.4), V(2.25, 0.8, 13.4), V(0.72, 0.8, 13.35)]
            hi = [V(0.72, 1.15, 14.2), V(1.75, 0.8, 14.15), V(1.8, 0.3, 14.15), V(0.72, 0.3, 14.2)]
            p.armor([lo, m1, m2, hi], "armor", 1.7, 0.08, calm=0.8, extra=0.3, vents=((0, 0),),
                    caps=("dark", "armor"), mats={(1, i): "bone" for i in range(4)})
            # The band across the breast.
            a, b, c, d = m1[0], m1[1], m2[1], m2[0]
            band = [a.lerp(b, 0.52), a.lerp(b, 0.8), d.lerp(c, 0.8), d.lerp(c, 0.52)]
            n = V(0.35, 0.93, 0.12).normalized()
            p.plate([q + n * 0.085 for q in band], "accent", 0.05, 0.02)
            # Running light at the outer corner.
            p.box((2.12, 1.86, 12.95), (0.16, 0.1, 0.4), "sensor", 0.02, rot=(0, 0, -22))
            # Side intake below the arm.
            q = quad((1.85, 1.05, 11.1), (1.85, -0.75, 11.1), (2.15, -0.8, 12.1), (2.15, 1.1, 12.1))
            p.louvre([q[1], q[0], q[3], q[2]], "dark", 6, 0.2)
            p.greebles(quad((1.3, -1.3, 13.0), (2.0, -1.3, 13.0), (1.9, -1.2, 13.9), (1.2, -1.2, 13.9)), 8)
            # Collar guards.
            p.armor([rect_ring(0.42, 0.42, 1.35, -0.7, 0.1, 13.9, 1.05), rect_ring(0.36, 0.36, 1.5, -0.8, 0.1, 14.5, 1.18),
                     rect_ring(0.22, 0.22, 0.9, -0.85, 0.07, 15.05, 1.32)], "armor", 1.5, 0.05, calm=0.9,
                    mats={(1, 6): "accent", (1, 2): "accent"})
            # Shoulder socket.
            p.joint((1.7, -0.1, 13.0), (2.6, -0.1, 13.0), 0.78)
    # Cockpit: a prow with a stepped hatch.
    prow = [rect_ring(0.75, 1.2, 1.7, 0.8, 0.14, 11.05), rect_ring(1.15, 1.4, 2.5, 0.8, 0.22, 11.9),
            rect_ring(1.2, 1.4, 2.85, 0.8, 0.24, 12.75), rect_ring(0.95, 1.3, 2.35, 0.7, 0.2, 13.6),
            rect_ring(0.8, 1.1, 1.5, 0.6, 0.15, 14.1)]
    p.armor(prow, "armor", 1.4, 0.08, calm=0.9, extra=0.15, mats={(0, 0): "dark", (2, 0): "dark"})
    p.box((0, 2.82, 12.35), (0.62, 0.16, 0.8), "accent", 0.05, rot=(-20, 0, 0))
    p.box((0, 2.72, 13.2), (0.55, 0.1, 0.12), "sensor", 0.02, rot=(30, 0, 0))
    for x in (-0.3, 0.3):
        p.bolt((x, 2.93, 12.65), (0, 1, 0.1), 0.05)
    # Neck.
    p.lathe((0, 0.15, 14.0), (0, 0.15, 14.7), [(0, 0.62), (0.15, 0.62), (0.2, 0.5, "recess"), (0.3, 0.55), (0.4, 0.45, "recess"),
            (0.5, 0.5), (0.7, 0.4)], "frame", 20)
    for s in (1, -1):
        p.pipe([(s * 0.5, -0.3, 13.9), (s * 0.55, -0.45, 14.4), (s * 0.3, -0.2, 14.8)], 0.07, "recess", ribs=1)
    p.mark((1.35, 6, 13.75), (0, -1, 0), (0, 0, 1), 1.0, 0.25, "name")
    p.mark((-1.35, 6, 12.95), (0, -1, 0), (0, 0, 1), 0.7, 0.52, "number")
    p.mark((0, 6, 11.5), (0, -1, 0), (0, 0, 1), 0.6, 0.15, "small")
    backpack(p)
    return p


def backpack(p):
    p.armor([rect_ring(1.6, 1.4, -1.1, -2.2, 0.25, 10.9), rect_ring(2.2, 1.9, -1.1, -2.9, 0.35, 11.9),
             rect_ring(2.2, 1.9, -1.1, -3.0, 0.35, 13.7), rect_ring(1.7, 1.5, -1.1, -2.3, 0.3, 14.6)],
            "dark", 1.0, 0.07, vents=((1, 4),), extra=0.5)
    # Centre spine housing, banded.
    p.armor([rect_ring(0.5, 0.45, -2.7, -3.2, 0.1, 12.2), rect_ring(0.7, 0.55, -2.8, -3.55, 0.14, 13.2),
             rect_ring(0.6, 0.5, -2.2, -3.1, 0.12, 14.5), rect_ring(0.4, 0.3, -1.9, -2.5, 0.08, 15.1)],
            "armor", 1.4, 0.06, mats={(1, 4): "accent"})
    for s in (1, -1):
        # Arms that carry the engines.
        p.joint((s * 0.95, -2.35, 13.3), (s * 1.75, -2.55, 13.3), 0.52)
        p.beam((s * 1.2, -2.4, 13.3), (s * 1.75, -2.95, 13.3), 0.7, 0.8, "frame", 0.1)
        p.piston((s * 0.95, -2.3, 11.6), (s * 1.6, -3.0, 12.7), 0.15)
        p.pipe([(s * 0.8, -2.8, 12.4), (s * 1.3, -3.4, 12.2), (s * 1.75, -3.3, 12.9)], 0.13, "recess", ribs=1)
        p.pipe([(s * 0.7, -2.9, 12.9), (s * 1.2, -3.6, 12.9), (s * 1.7, -3.4, 13.3)], 0.1, "steel", ribs=1)
        # Two fixed boosters low on the pack.
        p.nozzle((s * 0.5, -2.2, 11.15), (0, -0.55, -1), 0.42, 0.95, 10)


def head():
    p = Part("head", (0, 0.15, 14.65), "torso")
    # Inner skull and the dark band the optics sit in.
    p.loft([rect_ring(0.75, 0.8, 0.8, -0.55, 0.15, 14.65), rect_ring(1.05, 1.05, 1.1, -0.75, 0.2, 15.2),
            rect_ring(1.0, 1.0, 1.05, -0.75, 0.2, 15.6)], "recess")
    # Brow: a long flat wedge over the optics.
    brow = [rect_ring(1.16, 1.2, 1.32, -0.9, 0.24, 15.52), rect_ring(1.12, 1.14, 1.12, -0.95, 0.24, 15.85),
            rect_ring(0.62, 0.7, 0.35, -0.85, 0.15, 16.2)]
    p.armor(brow, "bone", 1.3, 0.045, 0.02, calm=0.9, extra=0.12)
    # Jaw: a blunt guard, split by a keel.
    jaw = [rect_ring(0.42, 0.7, 1.12, -0.5, 0.1, 14.62), rect_ring(0.72, 0.95, 1.36, -0.7, 0.2, 14.95),
           rect_ring(0.86, 1.05, 1.24, -0.72, 0.22, 15.22)]
    p.armor(jaw, "armor", 1.0, 0.045, 0.02, calm=0.9, extra=0.0, mats={0: "dark"})
    p.box((0, 1.33, 14.9), (0.5, 0.12, 0.34), "steel", 0.05, rot=(-10, 0, 0))
    for s in (1, -1):
        # Cheek vanes, swept back.
        p.armor([rect_ring(0.12, 0.12, 0.75, -0.9, 0.04, 14.85, s * 0.66), rect_ring(0.2, 0.2, 0.55, -1.25, 0.05, 15.35, s * 0.72),
                 rect_ring(0.1, 0.1, 0.0, -1.55, 0.03, 15.75, s * 0.76)], "armor", 1.0, 0.035, 0.018, calm=0.8, extra=0,
                mats={(1, 2): "accent", (1, 6): "accent"})
        p.cyl((s * 0.6, 0.1, 15.38), (s * 0.86, 0.1, 15.38), 0.2, "steel", 14)
    # The optics: one slot running round the front with lenses of three sizes in it.
    p.box((0, 1.05, 15.4), (0.8, 0.16, 0.2), "sensor", 0.03)
    for x, r in ((-0.28, 0.095), (0.02, 0.06), (0.26, 0.075)):
        p.cyl((x, 1.08, 15.4), (x, 1.24, 15.4), r + 0.035, "steel", 14)
        p.cyl((x, 1.2, 15.4), (x, 1.27, 15.4), r, "sensor", 14)
    for s in (1, -1):
        p.box((s * 0.5, 0.86, 15.4), (0.12, 0.3, 0.15), "sensor", 0.02, rot=(0, 0, -s * 40))
    # A mast on one side and a ranging pod on the other, so the head reads at any angle.
    p.box((0.42, -0.45, 16.0), (0.22, 0.5, 0.3), "dark", 0.04)
    p.beam((0.42, -0.45, 16.1), (0.5, -0.95, 17.3), 0.075, 0.18, "armor", 0.02, taper=(0.5, 0.45))
    p.box((-0.45, -0.2, 16.02), (0.28, 0.75, 0.26), "dark", 0.05)
    p.cyl((-0.45, 0.12, 16.03), (-0.45, 0.24, 16.03), 0.09, "sensor", 12)
    p.greebles(quad((0.35, -0.98, 15.0), (-0.35, -0.98, 15.0), (-0.3, -0.98, 15.7), (0.3, -0.98, 15.7)), 7,
               hmax=0.12, smin=0.06, smax=0.25)
    return p


# Arms ------------------------------------------------------------------------------------------
def shoulder(p):
    """The pauldron: banded, with a side thruster for quick boosts and a missile rack on top."""
    p.beam((2.6, -0.1, 13.0), (4.3, -0.1, 13.0), 0.9, 0.9, "frame", 0.12)
    p.joint((3.5, -0.1, 13.0), (4.5, -0.1, 13.0), 0.7)
    rings = [rect_ring(1.9, 1.9, 1.35, -1.5, 0.4, 11.75, 4.75), rect_ring(2.35, 2.35, 1.75, -1.85, 0.5, 12.7, 4.6),
             rect_ring(2.5, 2.5, 1.8, -1.9, 0.5, 13.7, 4.35), rect_ring(2.1, 2.1, 1.4, -1.5, 0.45, 14.5, 4.1)]
    p.armor(rings, "armor", 1.5, 0.09, 0.032, calm=0.75, extra=0.3, caps=(None, "dark"),
            mats={**{(1, i): "accent" for i in range(8)}, **{(2, i): "bone" for i in range(8)}}, skip=(2,), vents=((0, 0), (0, 4)))
    # A second, smaller plate over the outer face, standing off on struts.
    for y in (-0.8, 0.6):
        p.cyl((5.6, y, 13.2), (6.05, y, 13.25), 0.12, "steel", 10)
    a = quad((5.98, 1.15, 12.35), (5.98, -1.25, 12.35), (5.78, -1.05, 13.95), (5.78, 0.95, 13.95))
    p.loft([[q for q in a], [q + V(0.14, 0, 0.02) for q in a]], "recess")
    o = [q + V(0.14, 0, 0.02) for q in a]
    p.cover([o[1], o[0], o[3], o[2]], lambda u, v: "accent" if 0.3 < v < 0.7 else "armor", 1.4, 0.07, calm=0.5, extra=0.2)
    # Quick-boost thrusters look out under that plate.
    for y in (-0.62, 0.5):
        p.nozzle((5.45, y, 12.05), (0.85, 0, -0.5), 0.36, 0.62, 10)
    p.mark((4.7, 4, 13.2), (0, -1, 0), (0, 0, 1), 1.5, 1.12, "number")
    p.mark((8, -0.05, 13.55), (-1, 0, 0), (0, 0, 1), 0.95, 0.24, "code")
    p.mark((8, -0.1, 12.6), (-1, 0, 0), (0, 0, 1), 1.1, 1.1, "fish")
    p.mark((4.3, 0.1, 18), (0, 0, -1), (0, 1, 0), 0.8, 0.4, "nostep")
    # Rack mount.
    p.box((4.05, -0.3, 14.65), (1.3, 1.6, 0.35), "frame", 0.08)


def rack(p):
    """Twelve missiles behind a lid, tilted up so they clear the mech's own guns."""
    with p.at((4.05, -0.3, 15.45), (9, 0, 0)):
        w, h, d = 2.3, 1.45, 2.7
        p.armor([rect_ring(w * 0.9, w * 0.9, d / 2 - 0.12, -d / 2, 0.2, -h / 2),
                 rect_ring(w, w, d / 2, -d / 2, 0.22, -h * 0.2), rect_ring(w, w, d / 2, -d / 2, 0.22, h * 0.3),
                 rect_ring(w * 0.86, w * 0.86, d / 2 - 0.12, -d / 2 + 0.1, 0.2, h / 2)],
                "armor", 1.5, 0.06, calm=0.7, skip=(0,), mats={(1, 2): "accent", (1, 6): "accent"},
                vents=((1, 4),))
        for ix in range(4):
            for iz in range(3):
                x, z = (ix - 1.5) * 0.5, (iz - 1) * 0.42 - 0.02
                y = d / 2
                p.lathe((x, y - 0.5, z), (x, y + 0.07, z), [(0, 0.2, "recess"), (0.45, 0.2, "steel"), (0.57, 0.185, "steel"),
                        (0.55, 0.16, "recess"), (0.0, 0.16, "recess")], "steel", 14, closed=True)
                p.lathe((x, y - 0.4, z), (x, y + 0.05, z), [(0, 0.13, "armor"), (0.2, 0.13, "accent"), (0.27, 0.13, "armor"),
                        (0.38, 0.085, "steel"), (0.45, 0.02)], "armor", 12)
        p.box((0, d / 2 - 0.3, 0), (w * 0.95, 0.3, h * 0.92), "recess", 0.05)


def upper_arm(p):
    p.beam((4.05, -0.1, 12.9), ELBOW, 0.75, 0.8, "frame", 0.1)
    p.armor([rect_ring(1.05, 1.05, 0.55, -0.75, 0.2, 10.25, 4.08), rect_ring(1.25, 1.25, 0.7, -0.9, 0.24, 11.0, 4.1),
             rect_ring(1.15, 1.15, 0.6, -0.8, 0.22, 12.1, 4.08)], "dark", 1.1, 0.06)
    p.piston((4.05, 0.62, 11.0), (4.05, 0.4, 9.95), 0.12)
    p.pipe([(4.05, -0.85, 11.2), (4.05, -1.0, 10.4), (4.05, -0.55, 9.7)], 0.1, "recess", ribs=1)
    p.joint((3.5, -0.1, 9.75), (4.6, -0.1, 9.75), 0.52)


def forearm(p):
    p.beam(ELBOW, WRIST, 0.7, 0.7, "frame", 0.1)
    cx = 4.12
    p.armor([rect_ring(1.0, 1.0, 0.65, -0.55, 0.2, 7.0, cx), rect_ring(1.45, 1.45, 0.95, -0.8, 0.3, 7.6, cx),
             rect_ring(1.6, 1.6, 0.95, -1.05, 0.32, 8.7, cx), rect_ring(1.2, 1.2, 0.65, -0.95, 0.25, 9.55, cx)],
            "armor", 1.4, 0.075, calm=0.75, mats={(2, i): "dark" for i in range(8)}, vents=((1, 4),))
    # Outer bracer with a thruster at the elbow end.
    p.armor([rect_ring(0.3, 0.3, 0.6, -0.65, 0.1, 6.85, cx + 0.85), rect_ring(0.42, 0.42, 0.8, -0.95, 0.12, 8.3, cx + 1.0),
             rect_ring(0.34, 0.34, 0.45, -1.2, 0.1, 9.9, cx + 0.95)], "armor", 1.6, 0.06, calm=0.8,
            mats={(0, 6): "accent", (0, 0): "accent"})
    p.cyl((cx - 0.0, 0.05, 6.7), (cx, 0.05, 7.05), 0.42, "steel", 18)
    p.greebles(quad((cx - 0.4, 0.98, 7.7), (cx + 0.4, 0.98, 7.7), (cx + 0.4, 0.98, 8.5), (cx - 0.4, 0.98, 8.5))[::-1], 5, hmax=0.1)


def hand(p):
    """A closed fist round a grip that runs up and down through (4.1, 0.45, 6.05)."""
    cx = 4.1
    p.cyl((cx, 0.05, 6.45), (cx, 0.05, 6.8), 0.3, "frame", 14)
    p.box((cx, 0.05, 6.1), (0.34 + 0.55, 0.62, 0.85), "frame", 0.08)
    p.box((cx + 0.42, 0.05, 6.15), (0.16, 0.6, 0.7), "armor", 0.05)
    for i in range(4):
        z = 6.42 - i * 0.215
        # Knuckle, middle and tip, curling from the outside round the front to the inside.
        p.box((cx + 0.36, 0.5, z), (0.24, 0.42, 0.19), "dark", 0.035)
        p.box((cx + 0.12, 0.8, z), (0.5, 0.2, 0.18), "dark", 0.035)
        p.box((cx - 0.2, 0.66, z), (0.2, 0.36, 0.17), "frame", 0.03)
        p.bolt((cx + 0.49, 0.5, z), (1, 0, 0), 0.045)
    p.box((cx - 0.48, 0.32, 6.35), (0.24, 0.5, 0.24), "dark", 0.04, rot=(0, 0, -14))
    p.box((cx - 0.36, 0.68, 6.42), (0.2, 0.36, 0.2), "dark", 0.04, rot=(0, 0, -40))


def lance(p):
    """The laser cannon: a long split barrel round a lit core, fed from a capacitor drum."""
    with p.at((4.1, 0.5, 6.05)):
        p.box((0, 0, -0.1), (0.26, 0.34, 1.2), "recess", 0.05)
        # Receiver.
        p.armor([rect_ring(0.75, 0.7, 2.6, -2.3, 0.15, 0.55), rect_ring(1.05, 1.0, 2.9, -2.6, 0.2, 1.0),
                 rect_ring(1.0, 0.95, 2.6, -2.5, 0.2, 1.6), rect_ring(0.6, 0.6, 1.6, -2.0, 0.12, 1.95)],
                "dark", 1.3, 0.06, mats={(1, 2): "armor", (1, 6): "armor"})
        # Capacitor drum behind the grip, with lit cells.
        p.lathe((0, -1.2, 0.15), (0, -2.5, 0.15), [(0, 0.35, "steel"), (0.05, 0.5, "steel"), (0.2, 0.52, "dark"), (0.5, 0.52, "steel"),
                (0.55, 0.46, "sensor"), (0.7, 0.46, "steel"), (0.75, 0.52, "dark"), (1.2, 0.5, "steel"), (1.3, 0.35)], "dark", 20)
        # Rails above and below the lens tube.
        for z0, z1 in ((1.62, 1.35), (0.86, 1.08)):
            s = 1 if z0 > 1.2 else -1
            for y0, y1, th in ((2.6, 5.0, 0.36), (5.06, 7.3, 0.31), (7.36, 9.4, 0.25)):
                p.box((0, (y0 + y1) / 2, 1.23 + s * (0.42 - (y0 - 2.6) * 0.012)), (0.52 - (y0 - 2.6) * 0.02, y1 - y0, th),
                      "armor" if y0 < 5 else "dark", 0.06)
            p.box((0, 9.62, 1.23 + s * 0.34), (0.42, 0.5, 0.34), "accent", 0.06)
        p.lathe((0, 2.4, 1.23), (0, 9.3, 1.23), [(0, 0.24), (0.5, 0.24), (0.55, 0.15, "sensor"), (6.6, 0.12, "steel"), (6.9, 0.16)],
                "steel", 14)
        for i in range(9):
            y = 3.2 + i * 0.7
            p.lathe((0, y, 1.23), (0, y + 0.16, 1.23), [(0, 0.2), (0.03, 0.24), (0.13, 0.24), (0.16, 0.2)], "steel", 12)
        p.mark((4, 0.9, 1.3), (-1, 0, 0), (0, 0, 1), 1.3, 0.32, "code")
        p.mark((4, 3.8, 1.72), (-1, 0, 0), (0, 0, 1), 1.0, 0.24, "stripes")
        # Cooling fins and sight.
        for i in range(8):
            p.box((0, 0.2 + i * 0.22, 2.02), (0.62, 0.07, 0.3), "steel", 0.015)
        p.box((0.42, 1.1, 2.0), (0.24, 1.1, 0.3), "dark", 0.05)
        p.cyl((0.42, 1.6, 2.0), (0.42, 1.74, 2.0), 0.1, "sensor", 12)
        p.pipe([(-0.3, -1.4, 0.6), (-0.68, -0.2, 0.7), (-0.6, 1.6, 0.9), (-0.25, 2.8, 1.1)], 0.075, "recess", ribs=1)
        p.pipe([(0.3, -1.4, 0.6), (0.68, -0.2, 0.65), (0.6, 1.6, 0.8), (0.25, 2.8, 1.05)], 0.075, "accent")
        p.greebles(quad((0.5, 2.0, 0.9), (0.5, -1.5, 0.9), (0.5, -1.5, 1.4), (0.5, 2.0, 1.4))[::-1], 8, hmax=0.12, smax=0.4)


def rotary(p):
    """A heavy rotary cannon with a side drum. Its barrels are a separate part, so they spin."""
    with p.at((4.1, 0.5, 6.05)):
        p.box((0, 0, -0.1), (0.26, 0.34, 1.2), "recess", 0.05)
        p.armor([rect_ring(0.9, 0.9, 1.9, -1.9, 0.18, 0.5), rect_ring(1.35, 1.3, 2.2, -2.2, 0.28, 1.05),
                 rect_ring(1.2, 1.15, 2.0, -2.1, 0.25, 1.8), rect_ring(0.7, 0.7, 1.2, -1.7, 0.15, 2.1)],
                "dark", 1.2, 0.07, mats={(1, 6): "armor", (1, 2): "armor", (2, 0): "accent"})
        p.lathe((0.5, -0.6, 0.95), (1.55, -0.6, 0.95), [(0, 0.7), (0.05, 0.85), (0.3, 0.88, "accent"), (0.55, 0.88, "armor"),
                (0.95, 0.85, "armor"), (1.05, 0.7)], "armor", 22)
        for i in range(8):
            t = i * math.pi / 4
            p.bolt((1.55, -0.6 + 0.55 * math.cos(t), 0.95 + 0.55 * math.sin(t)), (1, 0, 0), 0.06)
        p.lathe((0, 1.9, 1.3), (0, 2.8, 1.3), [(0, 0.5), (0.1, 0.62), (0.6, 0.62, "accent"), (0.72, 0.62), (0.9, 0.5)], "steel", 22)
        p.beam((0, 1.8, 0.62), (0, 4.6, 0.75), 0.3, 0.22, "dark", 0.05)


def barrels(p):
    with p.at((4.1, 0.5, 6.05)):
        for i in range(6):
            t = i * math.pi / 3
            x, z = 0.4 * math.cos(t), 1.3 + 0.4 * math.sin(t)
            p.lathe((x, 2.6, z), (x, 6.9, z), [(0, 0.17), (3.5, 0.15), (3.52, 0.19, "frame"), (4.3, 0.19, "frame"), (4.3, 0.12, "recess"), (4.0, 0.11)],
                    "steel", 10)
        for y in (3.4, 4.7, 6.0):
            p.lathe((0, y, 1.3), (0, y + 0.18, 1.3), [(0, 0.52), (0.04, 0.6), (0.14, 0.6), (0.18, 0.52)], "frame", 18)
        p.cyl((0, 2.6, 1.3), (0, 6.2, 1.3), 0.12, "frame", 10)


# Legs ------------------------------------------------------------------------------------------
def thigh(p):
    p.beam(HIP, KNEE, 0.95, 0.95, "frame", 0.12)
    p.joint((1.75, 0, 8.7), (2.25, 0, 8.7), 0.66)
    p.armor([rect_ring(1.25, 1.2, 0.85, -0.7, 0.28, 5.75, 1.85), rect_ring(1.55, 1.45, 1.05, -0.9, 0.34, 6.6, 1.86),
             rect_ring(1.6, 1.5, 1.0, -0.95, 0.34, 7.6, 1.85), rect_ring(1.3, 1.2, 0.75, -0.75, 0.28, 8.35, 1.8)],
            "armor", 1.6, 0.075, calm=0.8, mats={(0, i): "dark" for i in range(8)})
    p.mark((1.85, 4, 7.6), (0, -1, 0), (0, 0, 1), 0.8, 0.2, "small")
    p.piston((1.5, -0.95, 7.2), (1.55, -0.75, 5.2), 0.14)
    p.piston((2.2, -0.95, 7.2), (2.15, -0.75, 5.2), 0.14)
    p.joint((1.15, 0.15, 5.0), (2.55, 0.15, 5.0), 0.62)
    p.plate([V(2.66, 0.75, 6.4), V(2.66, -0.6, 6.4), V(2.66, -0.5, 7.7), V(2.66, 0.6, 7.7)][::-1], "accent", 0.06, 0.02, n=V(1, 0, 0))


def shin(p):
    cx = 1.95
    p.beam(KNEE, ANKLE, 0.9, 0.9, "frame", 0.12)
    p.armor([rect_ring(1.35, 1.2, 0.75, -0.75, 0.3, 1.45, cx), rect_ring(1.95, 1.7, 1.0, -1.2, 0.42, 2.2, cx),
             rect_ring(2.05, 1.8, 1.2, -1.45, 0.45, 3.2, cx), rect_ring(1.75, 1.6, 1.15, -1.2, 0.4, 4.1, cx - 0.02),
             rect_ring(1.3, 1.2, 0.85, -0.7, 0.3, 4.65, cx - 0.04)],
            "armor", 1.7, 0.085, 0.032, calm=0.8, vents=((1, 4),), skip=((2, 4),),
            mats={**{(0, i): "dark" for i in range(8)}, (3, 0): "dark"})
    # Knee guard: a tall prow with a band.
    p.armor([rect_ring(0.6, 0.8, 1.45, 0.8, 0.14, 3.5, cx - 0.05), rect_ring(1.05, 1.1, 1.75, 0.8, 0.22, 4.5, cx - 0.05),
             rect_ring(1.1, 1.1, 1.6, 0.8, 0.22, 5.2, cx - 0.05), rect_ring(0.7, 0.8, 1.2, 0.75, 0.15, 5.95, cx - 0.05)],
            "bone", 1.5, 0.075, calm=0.95, extra=0.15, mats={(1, i): "accent" for i in (0, 1, 7)})
    p.mark((6, 0.0, 3.6), (-1, 0, 0), (0, 0, 1), 0.7, 0.52, "number")
    p.mark((cx, 4, 5.6), (0, -1, 0), (0, 0, 1), 0.5, 0.25, "danger")
    # Shin keel.
    p.armor([rect_ring(0.5, 0.6, 1.15, 0.7, 0.1, 1.6, cx), rect_ring(0.6, 0.7, 1.45, 0.8, 0.12, 2.5, cx),
             rect_ring(0.45, 0.6, 1.5, 0.9, 0.1, 3.45, cx)], "dark", 1.0, 0.05)
    # Calf engine: a pair of bells tucked under the calf plate.
    p.box((cx, -1.3, 3.75), (1.5, 0.75, 0.7), "frame", 0.12)
    for s in (1, -1):
        p.nozzle((cx + s * 0.4, -1.42, 3.5), (0, -0.42, -1), 0.38, 1.0, 10)
        # Side fins.
    p.armor([rect_ring(0.16, 0.16, 0.2, -1.4, 0.05, 2.0, cx + 1.12), rect_ring(0.26, 0.26, 0.5, -1.9, 0.07, 3.1, cx + 1.18),
             rect_ring(0.16, 0.16, 0.2, -2.3, 0.05, 4.5, cx + 1.05)], "armor", 1.5, 0.05, calm=0.7,
            mats={(1, 6): "accent", (1, 2): "accent"})
    p.pipe([(cx - 0.75, -0.6, 4.6), (cx - 0.95, -1.0, 4.2), (cx - 0.7, -1.4, 3.8)], 0.1, "recess", ribs=1)
    p.pipe([(cx + 0.65, -0.6, 4.6), (cx + 0.75, -1.0, 4.3), (cx + 0.6, -1.4, 3.9)], 0.1, "recess", ribs=1)


def foot(p):
    cx = 1.98
    p.joint((cx - 0.5, -0.1, 1.15), (cx + 0.5, -0.1, 1.15), 0.46)
    p.armor([rect_ring(1.75, 1.35, 1.1, -1.2, 0.3, 0.12, cx), rect_ring(1.7, 1.3, 1.1, -1.15, 0.3, 0.5, cx),
             rect_ring(1.15, 1.0, 0.75, -0.85, 0.25, 1.0, cx)], "dark", 1.0, 0.06)
    p.box((cx, -0.1, 0.09), (1.5, 2.1, 0.18), "recess", 0.05)
    # Heel spur.
    p.armor([rect_ring(0.7, 0.45, -1.05, -2.0, 0.12, 0.08, cx), rect_ring(0.75, 0.5, -0.95, -1.95, 0.12, 0.45, cx),
             rect_ring(0.5, 0.4, -0.8, -1.35, 0.1, 1.05, cx)], "armor", 1.2, 0.05, calm=0.9)
    # Ankle guard over the instep.
    p.armor([rect_ring(1.35, 1.2, 1.25, 0.6, 0.25, 0.75, cx), rect_ring(1.2, 1.1, 1.05, 0.5, 0.25, 1.25, cx),
             rect_ring(0.8, 0.8, 0.9, 0.5, 0.15, 1.85, cx)], "armor", 1.2, 0.06, calm=0.9, mats={(1, 0): "accent"})
    for s in (1, -1):
        p.piston((cx + s * 0.45, -0.75, 0.75), (cx + s * 0.4, -0.55, 1.75), 0.1)


def toe(p):
    cx = 1.98
    p.joint((cx - 0.75, 1.1, 0.42), (cx + 0.75, 1.1, 0.42), 0.32)
    for s in (1, -1):
        x = cx + s * 0.44
        p.armor([rect_ring(0.62, 0.8, 2.75, 1.2, 0.16, 0.08, x), rect_ring(0.6, 0.78, 2.7, 1.2, 0.16, 0.4, x),
                 rect_ring(0.42, 0.62, 1.95, 1.2, 0.12, 0.92, x)], "armor", 1.3, 0.055, calm=0.9, mats={(0, 0): "dark"})
        p.box((x, 1.95, 0.08), (0.55, 1.2, 0.14), "recess", 0.04)


# Engines --------------------------------------------------------------------------------------
def engine(p):
    """One of the two main engines. Built along its own axis: +z is the intake, -z the exhaust."""
    with p.at(ENGINE):
        n = 12
        # Mounting drum on the inner side.
        p.joint((-0.5, 0.1, 0), (-1.0, 0.1, 0), 0.6)
        # Core that shows wherever the cowling is open.
        p.lathe((0, 0, 2.2), (0, 0, -3.6), [(0, 0.95, "recess"), (0.4, 1.0, "frame"), (1.6, 1.0, "recess"), (2.6, 0.92, "steel"),
                (2.7, 1.0, "frame"), (3.3, 0.95, "burnt"), (4.4, 0.9, "burnt"), (4.6, 1.02, "steel"), (5.2, 1.05, "frame"), (5.8, 1.0)],
                "frame", 32)
        # Intake lip, hollow so the fan shows.
        p.lathe((0, 0, 1.55), (0, 0, 3.05), [(0, 1.18, "steel"), (0.5, 1.32, "bone"), (1.2, 1.36, "steel"), (1.42, 1.3, "steel"),
                (1.5, 1.22, "steel"), (1.42, 1.14, "steel"), (1.1, 1.08, "recess"), (0.62, 1.06, "recess"), (0.6, 0.2, "recess"), (0, 0.2)],
                "steel", 40, closed=True)
        for i in range(5):
            t = 2 * math.pi * i / 5 + 0.3
            p.beam((0.2 * math.cos(t), 0.2 * math.sin(t), 2.72), (1.12 * math.cos(t), 1.12 * math.sin(t), 2.72), 0.07, 0.3, "steel", 0.02,
                   up=(0, 0, 1))
        # Forward cowling.
        paint = {}
        for i in range(n):
            paint[(1, i)] = "accent"
        p.armor([ngon(1.3, 0.1, n), ngon(1.42, 0.7, n), ngon(1.42, 1.15, n), ngon(1.3, 1.85, n)], "armor", 1.3, 0.07, 0.026,
                calm=0.8, extra=0.25, mats=paint, caps=("dark", "dark"))
        # Open waist: fuel lines, valves and slots that glow when hot.
        for i in range(n):
            t = 2 * math.pi * i / n
            c, s = math.cos(t), math.sin(t)
            if i % 3 == 0:
                p.piston((1.12 * c, 1.12 * s, 0.05), (1.12 * c, 1.12 * s, -1.4), 0.09)
            else:
                p.pipe([(1.08 * c, 1.08 * s, 0.05), (1.2 * c, 1.2 * s, -0.5), (1.02 * c, 1.02 * s, -1.4)], 0.07,
                       "steel" if i % 2 else "recess", ribs=i % 2)
            t += math.pi / n
            c, s = math.cos(t), math.sin(t)
            p.box((0.98 * c, 0.98 * s, -0.7), (0.05, 0.14, 0.7), "heat", 0.01, rot=(0, 0, math.degrees(t)))
        # Rear cowling, longer on the outside.
        p.armor([ngon(1.22, -3.5, n), ngon(1.45, -2.9, n), ngon(1.5, -2.0, n), ngon(1.36, -1.3, n)], "armor", 1.5, 0.08, 0.03,
                calm=0.8, extra=0.35, mats={(0, i): "dark" for i in range(n)}, caps=("dark", "dark"))
        # Outer fairing: a long banded blade with a heat vent, which gives the engine its line.
        def ring(z, x, w, yf, yb):
            return rect_ring(w, w, yf, yb, 0.1, z, x)
        p.armor([ring(-3.9, 1.62, 0.22, 0.3, -0.35), ring(-2.7, 1.85, 0.5, 0.62, -0.7), ring(-0.9, 1.85, 0.6, 0.75, -0.8),
                 ring(0.9, 1.75, 0.5, 0.62, -0.7), ring(3.4, 1.5, 0.2, 0.2, -0.3)], "armor", 1.6, 0.07, calm=0.6, extra=0.35,
                mats={(1, i): "accent" for i in range(8)} | {(3, i): "dark" for i in range(8)}, vents=((2, 6),))
        # A strake on the side away from the radiators.
        for a in (90,):
            with p.at(rot=(0, 0, a)):
                p.armor([ring(-3.2, 1.5, 0.3, 0.12, -0.12), ring(-2.0, 1.72, 0.5, 0.16, -0.16), ring(0.6, 1.62, 0.4, 0.14, -0.14),
                         ring(1.5, 1.45, 0.2, 0.1, -0.1)], "dark", 1.4, 0.04, calm=0.6)
        p.mark((4, -0.1, -2.2), (-1, 0, 0), (0, 0, 1), 0.8, 0.4, "danger")
        p.mark((0.45, -4, 1.5), (0, 1, 0), (0, 0, 1), 0.9, 0.22, "code")
        p.mark((0.4, -4, 0.95), (0, 1, 0), (0, 0, 1), 0.7, 0.52, "number")
        p.mark((-0.5, -4, -2.5), (0, 1, 0), (0, 0, 1), 0.6, 0.3, "hot")
        p.mark((0.5, -4, -1.75), (0, 1, 0), (0, 0, 1), 0.9, 0.22, "stripes")
        # Throat: ringed, with the actuators that move the petals.
        p.lathe((0, 0, -3.4), (0, 0, -4.7), [(0, 1.05, "frame"), (0.15, 1.2, "steel"), (0.3, 1.2, "steel"), (0.34, 1.08, "recess"),
                (0.5, 1.08, "frame"), (0.55, 1.18, "steel"), (0.72, 1.18, "steel"), (0.76, 1.05, "burnt"), (1.3, 1.02, "burnt"),
                (1.28, 0.92, "burnt"), (0.7, 0.72, "burnt"), (0.55, 0.55, "heat")], "frame", 40)
        # Centre plug, lit round its foot.
        p.lathe((0, 0, -3.9), (0, 0, -5.5), [(0, 0.5, "heat"), (0.25, 0.46, "burnt"), (0.8, 0.36, "burnt"), (1.6, 0.05)], "burnt", 24)
        for i in range(PETALS):
            t = 2 * math.pi * (i + 0.5) / PETALS
            c, s = math.cos(t), math.sin(t)
            p.piston((1.2 * c, 1.2 * s, -3.45), (1.13 * c, 1.13 * s, -4.55), 0.06)


def fan(p):
    with p.at(ENGINE):
        p.lathe((0, 0, 2.2), (0, 0, 2.95), [(0, 0.34), (0.2, 0.34, "accent"), (0.32, 0.3, "steel"), (0.6, 0.16), (0.75, 0.02)], "steel", 20)
        for i in range(18):
            t = 2 * math.pi * i / 18
            r = Vector((math.cos(t), math.sin(t), 0))
            s = Vector((-math.sin(t), math.cos(t), 0))
            a, b = 0.3, 1.04
            v = []
            for rr, ch, tw in ((a, 0.1, 0.1), (b, 0.17, 0.03)):
                for k, z in ((-1, -tw), (1, tw)):
                    v += [r * rr + s * ch * k + V(0, 0, 2.38 + z), r * rr + s * ch * k + V(0, 0, 2.41 + z)]
            p.add(v, [(0, 2, 6, 4), (1, 5, 7, 3), (0, 4, 5, 1), (2, 3, 7, 6), (4, 6, 7, 5), (0, 1, 3, 2)], "steel")


def petal_pivot(i):
    t = 2 * math.pi * (i + 0.5) / PETALS
    return V(math.cos(t), math.sin(t), 0) * 1.1 + V(0, 0, -4.6) + Vector(ENGINE), t


def petal(p, i):
    """One leaf of the exhaust. Turning it about its hinge opens or closes the bell."""
    _, t = petal_pivot(i)
    with p.at(ENGINE, (0, 0, math.degrees(t))):
        hw = math.pi / PETALS

        def q(r, k, z):
            return V(r * math.cos(hw * k), r * math.sin(hw * k), z)
        outer = [q(1.12, -0.93, -4.62), q(1.12, 0.93, -4.62), q(1.2, 0.9, -5.5), q(1.2, -0.9, -5.5)]
        tail = [q(1.2, -0.9, -5.54), q(1.2, 0.9, -5.54), q(1.1, 0.62, -6.35), q(1.1, -0.62, -6.35)]
        for poly, m, h in ((outer, "steel", 0.075), (tail, "burnt", 0.06)):
            if (poly[1] - poly[0]).cross(poly[2] - poly[0]).x < 0:
                poly.reverse()
            n = (poly[1] - poly[0]).cross(poly[2] - poly[0]).normalized()
            p.plate(poly, m, h, 0, 0.02)
            back = [a - n * 0.03 for a in reversed(poly)]
            p.plate(back, "burnt", 0.02, 0.01, 0.01, sink=0.04)
        p.box((1.24, 0, -5.05), (0.08, 0.16, 0.8), "dark", 0.02, rot=(0, 5, 0))
        p.cyl(q(1.14, -0.5, -4.62), q(1.14, 0.5, -4.62), 0.05, "steel", 8)


def vane_pivot(i):
    t = math.radians(VANES[i])
    return V(math.cos(t), math.sin(t), 0) * 1.6 + V(0, 0, HINGE) + Vector(ENGINE), t


def vane(p, i):
    """One radiator, built shut against the engine: +x is away from it, and it hangs from its hinge."""
    _, t = vane_pivot(i)
    L = 4.7
    with p.at(ENGINE, (0, 0, math.degrees(t))):
        z0, z1 = HINGE - 0.1, HINGE - L
        x = 1.68
        w0, w1 = 0.56, 0.7   # half widths at the hinge and at the free end

        def w(z):
            return w0 + (w1 - w0) * (z0 - z) / (z0 - z1)
        p.cyl((1.6, -0.62, HINGE), (1.6, 0.62, HINGE), 0.13, "steel", 14)
        for y in (-0.42, 0.42):
            p.box((1.62, y, HINGE - 0.05), (0.3, 0.2, 0.46), "frame", 0.05)
        # The core: a hot plate, crossed by dark fins on both faces with the tubes showing between.
        p.loft([[V(x - 0.045, -w(z) + 0.1, z), V(x + 0.045, -w(z) + 0.1, z), V(x + 0.045, w(z) - 0.1, z), V(x - 0.045, w(z) - 0.1, z)]
                for z in (z0 - 0.35, z1 + 0.14)], "heat")
        n = 25
        for k in range(n):
            z = z0 - 0.42 + (z1 + 0.62 - z0) * k / (n - 1)
            for s in (1, -1):
                p.box((x + s * 0.085, 0, z), (0.09, 2 * w(z) - 0.22, 0.095), "steel" if k % 6 else "frame", 0.02)
        for y in (-0.24, 0.24):
            for s in (1, -1):
                p.beam((x + s * 0.13, y, z0 - 0.3), (x + s * 0.13, y * 1.15, z1 + 0.2), 0.07, 0.07, "frame", 0.015)
        # The armored border, banded like the rest of the machine.
        for s in (1, -1):
            for a, b, paint in ((0.05, 0.36, "bone"), (0.37, 0.63, "accent"), (0.64, 0.97, "bone")):
                za, zb = z0 + (z1 - z0) * a, z0 + (z1 - z0) * b
                p.beam((x + 0.02, s * w(za), za), (x + 0.02, s * w(zb), zb), 0.2, 0.3, paint, 0.05, up=(1, 0, 0))
        p.box((x + 0.03, 0, z0 - 0.2), (0.32, 2 * w0 + 0.1, 0.36), "armor", 0.06)
        p.box((x + 0.03, 0, z1 + 0.06), (0.3, 2 * w1 + 0.12, 0.26), "accent", 0.07)
        # The arm that pushes it open, and the coolant line that feeds it.
        p.piston((1.5, 0.0, HINGE - 0.35), (x - 0.12, 0.0, HINGE - 1.7), 0.07)
        for y in (-0.3, 0.3):
            p.pipe([(1.45, y, HINGE + 0.25), (1.85, y, HINGE + 0.22), (1.86, y, HINGE - 0.25)], 0.05, "steel", 8)


def stout(fn, k=1.2):
    """Widens a leg part about the leg's own line, so the legs can carry what is above them."""
    def build(p):
        with p.at((1.95 * (1 - k), 0, 0), scale=(k, k, 1)):
            fn(p)
    return build


def build_parts():
    parts = [pelvis(), torso(), head()]
    for part in parts:
        part.finish()
    for s, side in ((1, "R"), (-1, "L")):
        def add(fn, name, pivot, parent, seed=0):
            part = mirrored(fn, f"{name}_{side}", pivot, parent, s, seed)
            parts.append(part)
            return part
        add(skirt_front, "skirt_front", (1.0, 1.1, 9.4), "pelvis")
        add(skirt_side, "skirt_side", (2.3, 0, 9.4), "pelvis")
        add(skirt_rear, "skirt_rear", (1.0, -1.1, 9.35), "pelvis")
        add(stout(thigh), "thigh", HIP, "pelvis")
        add(stout(shin), "shin", KNEE, f"thigh_{side}")
        add(stout(foot), "foot", ANKLE, f"shin_{side}")
        add(stout(toe), "toe", TOE, f"foot_{side}")
        add(shoulder, "shoulder", SHOULDER, "torso")
        add(rack, "rack", (4.05, -0.3, 14.7), f"shoulder_{side}")
        add(upper_arm, "upper_arm", (4.05, -0.1, 13.0), f"shoulder_{side}")
        add(forearm, "forearm", ELBOW, f"upper_arm_{side}")
        add(hand, "hand", WRIST, f"forearm_{side}")
        if s == 1:
            add(lance, "lance", (4.1, 0.5, 6.05), f"hand_{side}")
        else:
            add(rotary, "rotary", (4.1, 0.5, 6.05), f"hand_{side}")
            add(barrels, "barrels", (4.1, 0.5, 7.35), f"rotary_{side}")
        add(engine, "engine", ENGINE, "torso")
        add(fan, "fan", ENGINE, f"engine_{side}")
        for i in range(PETALS):
            add(lambda p, i=i: petal(p, i), f"petal{i}", tuple(petal_pivot(i)[0]), f"engine_{side}")
        for i in range(len(VANES)):
            add(lambda p, i=i: vane(p, i), f"vane{i}", tuple(vane_pivot(i)[0]), f"engine_{side}")
    return parts
