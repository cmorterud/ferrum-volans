#!/usr/bin/env python3
"""Draws the signs on a gamepad's buttons, which the game's letters don't have, as a font of our own:
crates/mech-app/assets/fonts/PadSigns.ttf. Needs fonttools.

The four shapes are where Unicode has them. The four ways of the D-pad are in the private area, from U+E000: up, down,
left, right, each a cross with that arm filled."""

import math
import sys
from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

HERE = Path(__file__).resolve().parent
OUT = HERE.parents[1] / "crates/mech-app/assets/fonts/PadSigns.ttf"
# As high as the capitals of Saira Condensed, which stand 0 to 700, and a little over, as round letters do.
MIDDLE, HALF, THICK, WIDE = 350, 345, 84, 800
CENTRE = WIDE / 2


def ring(pen, points):
    """One outline, clockwise as it comes. Given the other way round it is a hole."""
    pen.moveTo(points[0])
    for point in points[1:]:
        pen.lineTo(point)
    pen.closePath()


def at(points):
    return [(round(CENTRE + x), round(MIDDLE + y)) for x, y in points]


def round_shape(radius, sides=48):
    turn = [2 * math.pi * step / sides for step in range(sides)]
    return [(radius * math.sin(a), radius * math.cos(a)) for a in turn]


def hollow(pen, outer, inner):
    ring(pen, at(outer))
    ring(pen, at(inner)[::-1])


def circle(pen):
    hollow(pen, round_shape(HALF), round_shape(HALF - THICK))


def square(pen):
    def corners(half):
        return [(-half, half), (half, half), (half, -half), (-half, -half)]

    hollow(pen, corners(HALF * 0.9), corners(HALF * 0.9 - THICK))


def triangle(pen):
    def corners(radius):
        # A little lower than its middle, where the eye expects it.
        turn = [0, 2 * math.pi / 3, 4 * math.pi / 3]
        return [(radius * math.sin(a), radius * math.cos(a) - 70) for a in turn]

    hollow(pen, corners(HALF * 1.24), corners(HALF * 1.24 - 2 * THICK))


def cross(pen):
    long, thick = HALF * 0.93, THICK / math.sqrt(2)
    ring(pen, at([
        (-long, long - thick), (-long + thick, long), (0, thick), (long - thick, long), (long, long - thick),
        (thick, 0), (long, -long + thick), (long - thick, -long), (0, -thick), (-long + thick, -long),
        (-long, -long + thick), (-thick, 0),
    ]))


def pad(way):
    """The whole cross as an outline, and one arm of it filled."""
    turns = {"up": 0, "right": 1, "down": 2, "left": 3}[way]

    def turned(points):
        for _ in range(turns):
            points = [(y, -x) for x, y in points]
        return points

    def plus(long, arm):
        return [
            (-arm, long), (arm, long), (arm, arm), (long, arm), (long, -arm), (arm, -arm),
            (arm, -long), (-arm, -long), (-arm, -arm), (-long, -arm), (-long, arm), (-arm, arm),
        ]

    def draw(pen):
        thick = 54
        hollow(pen, plus(HALF, 138), plus(HALF - thick, 138 - thick))
        ring(pen, at(turned([(-100, HALF - 20), (100, HALF - 20), (100, 60), (0, -40), (-100, 60)])))

    return draw


SIGNS = {
    0x25A1: ("square", square), 0x25B3: ("triangle", triangle), 0x25CB: ("circle", circle), 0x2715: ("cross", cross),
    0xE000: ("padUp", pad("up")), 0xE001: ("padDown", pad("down")),
    0xE002: ("padLeft", pad("left")), 0xE003: ("padRight", pad("right")),
}


def main():
    names = [".notdef"] + [name for name, _ in SIGNS.values()]
    glyphs = {".notdef": TTGlyphPen(None).glyph()}
    for name, draw in SIGNS.values():
        pen = TTGlyphPen(None)
        draw(pen)
        glyphs[name] = pen.glyph()
    font = FontBuilder(1000, isTTF=True)
    font.setupGlyphOrder(names)
    font.setupCharacterMap({code: name for code, (name, _) in SIGNS.items()})
    font.setupGlyf(glyphs)
    font.setupHorizontalMetrics({name: (WIDE, glyphs[name].xMin if name != ".notdef" else 0) for name in names})
    font.setupHorizontalHeader(ascent=ASCENT, descent=DESCENT)
    font.setupNameTable({"familyName": "Ferrum Pad Signs", "styleName": "Regular"})
    font.setupOS2(sTypoAscender=ASCENT, sTypoDescender=DESCENT, sTypoLineGap=0, usWinAscent=ASCENT, usWinDescent=-DESCENT)
    font.setupPost()
    # The same file every time.
    font.font["head"].created = font.font["head"].modified = 0
    font.font.recalcTimestamp = False
    font.save(sys.argv[1] if len(sys.argv) > 1 else OUT)


# Less than the letters have, so that a line with a sign in it is no higher.
ASCENT, DESCENT = 900, -200

if __name__ == "__main__":
    main()
