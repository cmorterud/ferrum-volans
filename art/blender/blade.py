"""The firebrand, which every mech has in it in place of its guns: a forked torch for the right hand, and
gills that come out of the armor to let its heat out.

`emitter` is held like a gun: its grip runs up and down through GRIP, and its two prongs run along +y.
A line of light leaves each and they meet far ahead; the game draws those. The gills hang down from
their hinges when they are shut. crates/mech-art/src/blade.rs moves them all, and only shows them when
they are out.
"""

from kit import V, rect_ring
from mech import mirrored, quad

GRIP = (4.1, 0.5, 6.05)
# Where each gill's hinge is on the right side, its parent, how long it is and how wide at the hinge.
GILLS = [((4.35, -1.45, 14.0), "shoulder", 3.3, 1.7), ((4.6, -1.5, 13.0), "shoulder", 2.6, 1.9), ((1.95, -1.05, 4.5), "shin", 2.3, 1.25)]


def emitter(p):
    with p.at(GRIP):
        p.box((0, 0, 0), (0.26, 0.34, 1.35), "recess", 0.05)
        # The block that the prongs come out of, with a cell behind it.
        for s in (1, -1):
            p.beam((0, -0.35, s * 0.82), (0, 1.5, s * 0.82), 0.62, 0.42, "dark", 0.09)
            p.beam((0, 1.2, s * 0.86), (0, 3.6, s * 0.62), 0.5, 0.44, "armor", 0.1, taper=(0.55, 0.5))
            p.beam((0, 0.4, s * 1.06), (0, 2.5, s * 0.98), 0.26, 0.16, "accent", 0.04, taper=(0.7, 0.7))
            # The slit that burns, on the side that faces the other prong.
            p.beam((0, 1.3, s * 0.63), (0, 3.62, s * 0.5), 0.12, 0.1, "heat", 0.01)
            p.lathe((0, 3.5, s * 0.6), (0, 4.0, s * 0.56), [(0, 0.17), (0.08, 0.2, "steel"), (0.34, 0.16, "burnt"), (0.5, 0.1, "burnt"),
                    (0.36, 0.06)], "burnt", 14)
            p.joint((-0.4, -0.2, s * 0.82), (0.4, -0.2, s * 0.82), 0.26)
        # A guard in front of the knuckles ties them together.
        p.beam((0, 0.95, -0.8), (0, 0.95, 0.8), 0.7, 0.2, "armor", 0.06)
        p.box((0, 1.08, 0), (0.34, 0.12, 0.9), "heat", 0.02)
        p.lathe((0, -0.4, 0.82), (0, -1.5, 0.82), [(0, 0.24, "steel"), (0.1, 0.32, "dark"), (0.35, 0.32, "steel"), (0.42, 0.25, "heat"),
                (0.72, 0.25, "steel"), (0.8, 0.32, "dark"), (1.0, 0.28, "steel"), (1.1, 0.1)], "dark", 18)
        p.pipe([(0.2, -0.3, -0.8), (0.42, -0.9, -0.2), (0.2, -1.0, 0.7)], 0.09, "recess", ribs=1)


def gill(p, long, wide):
    """A long scale that hangs from its hinge at the origin. Its outside faces back, and there is a seam of heat
    down the middle of both sides."""
    p.joint((-wide * 0.42, 0, 0), (wide * 0.42, 0, 0), 0.2)
    p.armor([rect_ring(wide * 0.34, wide * 0.2, 0.05, -0.1, 0.03, -long), rect_ring(wide * 0.8, wide * 0.66, 0.1, -0.16, 0.06, -long * 0.62),
             rect_ring(wide, wide * 0.84, 0.12, -0.2, 0.07, -long * 0.2), rect_ring(wide * 0.8, wide * 0.7, 0.12, -0.14, 0.05, 0.0)],
            "armor", 1.6, 0.05, calm=0.9, extra=0.1, mats={(0, i): "accent" for i in range(8)} | {(1, 0): "recess", (2, 0): "recess"})
    p.beam((0, -0.24, -long * 0.18), (0, -0.17, -long * 0.8), wide * 0.13, 0.06, "heat", 0.01)
    for s in (1, -1):
        p.beam((s * wide * 0.2, 0.15, -long * 0.12), (s * wide * 0.1, 0.1, -long * 0.8), wide * 0.13, 0.08, "heat", 0.01)


def build_parts():
    parts = [mirrored(emitter, "blade/emitter_R", GRIP, "hand_R", 1)]
    for side, letter in ((1, "R"), (-1, "L")):
        for i, (at, parent, long, wide) in enumerate(GILLS):
            def build(p, at=at, long=long, wide=wide):
                with p.at(at):
                    gill(p, long, wide)
            parts.append(mirrored(build, f"blade/gill{i}_{letter}", at, f"{parent}_{letter}", side))
    for part in parts:
        part.finish()
    return parts
