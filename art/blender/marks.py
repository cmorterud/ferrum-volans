"""Draws the sheet of emblems, digits and letters that a mech's own markings are put together from.

    python marks.py <out dir>

Needs numpy and pillow. White is painted in the color that somebody picked for the markings, and everything else
keeps its own. mech-art/src/marks.rs knows where each thing is: emblems in rows of five, then the digits, then the
letters."""
import math
import pathlib
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = pathlib.Path(__file__).resolve().parent
FONT = HERE.parents[1] / "crates/mech-app/assets/fonts/SairaStencilOne-Regular.ttf"
SHEET, EMBLEM, ACROSS = 2048, 384, 5
DIGIT, DIGITS_AT = (204, 300), 1536
LETTER, LETTERS_AT, IN_A_ROW = (97, 104), 1840, 21
LETTERS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-.'&/+"
# Everything is drawn this many times as large, and then made smaller, for smooth edges.
FINE = 3

WHITE, BLACK, RED, AMBER = (255, 255, 255, 255), (18, 19, 21, 255), (196, 48, 28, 255), (236, 160, 28, 255)
BLUE, NONE = (52, 118, 176, 255), (0, 0, 0, 0)


class Badge:
    """A square to draw on, from -1 to 1 with y up."""

    def __init__(self):
        self.size = EMBLEM * FINE
        self.image = Image.new("RGBA", (self.size, self.size), NONE)
        self.d = ImageDraw.Draw(self.image)

    def at(self, x, y):
        return (x * 0.97 + 1) * self.size / 2, (1 - y * 0.97) * self.size / 2

    def wide(self, w):
        return max(1, round(w * 0.97 * self.size / 2))

    def shape(self, points, color=WHITE):
        self.d.polygon([self.at(*p) for p in points], fill=color)

    def both(self, points, color=WHITE):
        """A shape and its mirror image."""
        self.shape(points, color)
        self.shape([(-x, y) for x, y in points], color)

    def disc(self, x, y, r, color=WHITE, ry=None):
        ry = r if ry is None else ry
        self.d.ellipse((*self.at(x - r, y + ry), *self.at(x + r, y - ry)), fill=color)

    def ring(self, x, y, r, w, color=WHITE):
        self.d.ellipse((*self.at(x - r, y + r), *self.at(x + r, y - r)), outline=color, width=self.wide(w))

    def arc(self, x, y, r, w, a, b, color=WHITE):
        """Counterclockwise from a to b, in degrees from the right."""
        self.d.arc((*self.at(x - r, y + r), *self.at(x + r, y - r)), -b, -a, fill=color, width=self.wide(w))

    def line(self, points, w, color=WHITE):
        """With round ends and corners."""
        self.d.line([self.at(*p) for p in points], fill=color, width=self.wide(w), joint="curve")
        for x, y in (points[0], points[-1]):
            self.disc(x, y, w / 2, color)

    def curve(self, *points, n=40):
        """Points on a smooth line that is pulled toward the ones in the middle."""
        out = []
        for i in range(n + 1):
            t, p = i / n, list(points)
            while len(p) > 1:
                p = [(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t) for a, b in zip(p, p[1:])]
            out.append(p[0])
        return out


def around(a, r=1.0, x=0.0, y=0.0):
    return x + math.cos(math.radians(a)) * r, y + math.sin(math.radians(a)) * r


def lionfish(b):
    """The game's own: seen from the side, inside a ring."""
    b.ring(0, 0, 0.98, 0.07)
    for i in range(9):
        a, reach = 160 - i * 17, 0.82
        b.line([(-0.1 + i * 0.045, 0.02), around(a, reach)], 0.055, RED if i % 2 else WHITE)
    b.shape([(-0.76, -0.12), (-0.3, 0.14), (0.4, 0.03), (0.8, 0.28), (0.64, -0.12), (0.8, -0.41), (0.4, -0.22), (-0.3, -0.38)])
    b.disc(-0.46, -0.07, 0.055, BLACK)


def anvil(b):
    b.shape([(-0.98, 0.3), (-0.45, 0.05), (-0.4, 0.3)])
    b.shape([(-0.42, 0.34), (0.85, 0.34), (0.85, 0.1), (0.45, -0.02), (0.22, -0.3), (0.3, -0.52), (0.6, -0.62), (0.6, -0.85),
             (-0.5, -0.85), (-0.5, -0.62), (-0.2, -0.52), (-0.12, -0.3), (-0.42, 0.0)])
    for a, r in ((52, 0.52), (90, 0.62), (128, 0.52)):
        b.line([around(a, 0.2, 0.2, 0.4), around(a, r, 0.2, 0.36)], 0.09, AMBER)


def comet(b):
    for i, (off, color) in enumerate(((0.36, WHITE), (0.0, AMBER), (-0.36, WHITE))):
        b.shape([(-0.95 + abs(off) * 0.9 + max(off, 0) * 0.2, 0.95 - abs(off) * 0.2 - max(-off, 0) * 1.1),
                 (0.38 + off * 0.75, -0.12 + off * 0.75), (0.12 + off * 0.75, -0.38 + off * 0.75)], color)
    b.disc(0.38, -0.38, 0.5)
    b.disc(0.45, -0.45, 0.3, RED)


def eclipse(b):
    for i in range(16):
        a, r = i * 22.5, 0.98 if i % 2 == 0 else 0.8
        b.shape([around(a - 7, 0.6), around(a, r), around(a + 7, 0.6)], AMBER if i % 2 == 0 else WHITE)
    b.disc(0, 0, 0.64)
    b.disc(0.07, 0.05, 0.53, BLACK)


def hare(b):
    b.both([(-0.08, 0.1), (-0.2, 0.98), (-0.42, 0.98), (-0.52, 0.55), (-0.42, 0.02)])
    b.both([(-0.2, 0.2), (-0.27, 0.8), (-0.38, 0.75), (-0.38, 0.2)], RED)
    b.shape([(-0.42, 0.12), (0.42, 0.12), (0.62, -0.25), (0.42, -0.62), (0.16, -0.95), (-0.16, -0.95), (-0.42, -0.62), (-0.62, -0.25)])
    b.both([(-0.5, -0.12), (-0.16, -0.32), (-0.42, -0.4)], BLACK)
    b.shape([(-0.12, -0.6), (0.12, -0.6), (0, -0.74)], RED)


def spade(b):
    b.disc(-0.4, -0.18, 0.42)
    b.disc(0.4, -0.18, 0.42)
    b.shape(b.curve((0, 0.98), (-0.25, 0.55), (-0.8, 0.25), (-0.8, -0.1)) + b.curve((0.8, -0.1), (0.8, 0.25), (0.25, 0.55), (0, 0.98)))
    b.shape([(-0.09, -0.1), (0.09, -0.1), (0.14, -0.6), (0.38, -0.95), (-0.38, -0.95), (-0.14, -0.6)])
    b.shape([(-0.3, 0.02), (0, 0.42), (0.3, 0.02), (0, -0.38)], RED)


def bolt(b):
    b.shape([around(30 + i * 60, 0.98) for i in range(6)])
    b.shape([around(30 + i * 60, 0.84) for i in range(6)], BLACK)
    b.shape([(0.2, 0.7), (-0.42, -0.1), (-0.06, -0.1), (-0.22, -0.7), (0.42, 0.14), (0.06, 0.14)], AMBER)


def wrenches(b):
    for s in (1, -1):
        way = around(90 - s * 45)
        side = (-way[1], way[0])
        def p(u, v):
            return way[0] * u + side[0] * v, way[1] * u + side[1] * v
        color = WHITE if s > 0 else RED
        b.line([p(-0.7, 0), p(0.5, 0)], 0.2, color)
        for end in (0.72, -0.78):
            b.disc(*p(end, 0), 0.27, color)
            t = 1 if end > 0 else -1
            b.shape([p(end - 0.02 * t, 0.12), p(end + 0.4 * t, 0.12), p(end + 0.4 * t, -0.12), p(end - 0.02 * t, -0.12)], NONE)


def lighthouse(b):
    b.shape([(0.12, 0.62), (0.98, 0.95), (0.98, 0.34)], AMBER)
    b.shape([(-0.12, 0.62), (-0.98, 0.95), (-0.98, 0.34)], AMBER)
    b.shape([(-0.2, 0.42), (0.2, 0.42), (0.36, -0.7), (-0.36, -0.7)])
    for y in (0.12, -0.34):
        w = 0.2 + (0.42 - y) * 0.143
        b.shape([(-w, y), (w, y), (w + 0.03, y - 0.2), (-w - 0.03, y - 0.2)], RED)
    b.shape([(-0.15, 0.48), (0.15, 0.48), (0.15, 0.76), (-0.15, 0.76)])
    b.shape([(-0.22, 0.78), (0.22, 0.78), (0, 0.98)], RED)
    b.shape([(-0.7, -0.74), (0.7, -0.74), (0.85, -0.95), (-0.85, -0.95)])


def breaker(b):
    b.shape(b.curve((-0.98, -0.75), (-0.75, 0.6), (0.1, 1.25), (0.82, 0.3)) + b.curve((0.82, 0.3), (0.5, 0.55), (0.1, 0.4), (0.12, 0.05))
            + b.curve((0.12, 0.05), (0.1, -0.45), (0.6, -0.55), (0.98, -0.75)))
    b.line(b.curve((-0.62, -0.6), (-0.5, 0.35), (-0.1, 0.7), (0.3, 0.55)), 0.07, BLUE)
    b.line(b.curve((-0.3, -0.6), (-0.3, 0.1), (-0.12, 0.35), (0.0, 0.36)), 0.07, BLUE)
    b.disc(0.62, 0.0, 0.08)
    b.disc(0.42, -0.12, 0.055)
    b.shape([(-0.98, -0.82), (0.98, -0.82), (0.98, -0.95), (-0.98, -0.95)])


def beetle(b):
    for y, up in ((0.2, 0.32), (-0.12, 0.0), (-0.42, -0.34)):
        for s in (-1, 1):
            b.line([(s * 0.3, y), (s * 0.72, y + up * 0.5 + 0.06), (s * 0.92, y + up - 0.12)], 0.09)
    b.disc(0, -0.28, 0.5, WHITE, 0.62)
    b.shape([(-0.36, 0.28), (0.36, 0.28), (0.26, 0.56), (-0.26, 0.56)])
    b.line([(0, 0.26), (0, -0.88)], 0.05, BLACK)
    b.both([(-0.1, 0.14), (-0.36, -0.02), (-0.4, -0.3), (-0.1, -0.12)], RED)
    b.line(b.curve((0, 0.5), (0.02, 0.95), (0.3, 1.0)), 0.11)
    b.line(b.curve((0, 0.5), (-0.02, 0.95), (-0.3, 1.0)), 0.11)


def hourglass(b):
    b.shape([(-0.62, 0.98), (0.62, 0.98), (0.62, 0.8), (-0.62, 0.8)])
    b.shape([(-0.62, -0.98), (0.62, -0.98), (0.62, -0.8), (-0.62, -0.8)])
    outer = b.curve((-0.5, 0.8), (-0.5, 0.2), (-0.07, 0.16), (-0.07, 0)) + b.curve((-0.07, 0), (-0.07, -0.16), (-0.5, -0.2), (-0.5, -0.8))
    b.shape(outer + [(-x, y) for x, y in reversed(outer)])
    inner = [(x * 0.74 if abs(x) > 0.1 else x * 0.4, y * 0.96) for x, y in outer]
    b.shape(inner + [(-x, y) for x, y in reversed(inner)], BLACK)
    b.shape([(-0.3, 0.38), (0.3, 0.38), (0.03, 0.06), (0.03, -0.45), (0.33, -0.76), (-0.33, -0.76), (-0.03, -0.45), (-0.03, 0.06)], AMBER)


def owl(b):
    b.shape([(-0.72, 0.95), (-0.35, 0.68), (0.35, 0.68), (0.72, 0.95), (0.74, 0.1), (0.5, -0.65), (0, -0.98), (-0.5, -0.65), (-0.74, 0.1)])
    for s in (-1, 1):
        b.disc(s * 0.33, 0.24, 0.31, BLACK)
        b.disc(s * 0.33, 0.24, 0.21, AMBER)
        b.disc(s * 0.3, 0.24, 0.1, BLACK)
    b.shape([(-0.11, 0.06), (0.11, 0.06), (0, -0.24)], RED)
    for row, y in enumerate((-0.36, -0.56)):
        for i in range(3 - row):
            x = (i - (2 - row) / 2) * 0.3
            b.line([(x - 0.09, y), (x, y - 0.1), (x + 0.09, y)], 0.05, BLACK)


def compass(b):
    b.ring(0, 0, 0.72, 0.07)
    for a in (45, 135, 225, 315):
        b.shape([(0, 0), around(a - 22, 0.2), around(a, 0.62), around(a + 22, 0.2)])
    for a in (0, 90, 180, 270):
        tip = around(a, 0.99)
        b.shape([(0, 0), around(a - 45, 0.24), tip], WHITE)
        b.shape([(0, 0), around(a + 45, 0.24), tip], RED if a == 90 else BLACK)


def serpent(b):
    b.arc(0, 0, 0.92, 0.24, 118, 442)
    for i in range(15):
        a = 142 + i * 18
        b.shape([around(a, 0.86), around(a + 5, 0.79), around(a, 0.72), around(a - 5, 0.79)], RED)
    b.shape([around(118, 0.93), around(118, 0.67), around(98, 0.76)])
    b.shape([(0.04, 1.0), (0.3, 1.0), (0.42, 0.78), (0.3, 0.56), (0.06, 0.6), (-0.1, 0.8)])
    b.disc(0.13, 0.84, 0.05, BLACK)
    b.shape([(0, 0.42), (0.3, 0), (0, -0.42), (-0.3, 0)], AMBER)


def summit(b):
    b.disc(0.42, 0.5, 0.3, AMBER)
    b.shape([(-0.98, -0.72), (-0.28, 0.78), (0.42, -0.72)])
    b.shape([(-0.1, -0.72), (0.46, 0.3), (0.98, -0.72)])
    b.line([(0.21, -0.32), (0.43, -0.72)], 0.05, BLACK)
    b.shape([(-0.28, 0.78), (-0.5, 0.3), (-0.36, 0.38), (-0.25, 0.2), (-0.14, 0.38), (-0.05, 0.3)], BLUE)
    b.shape([(-0.98, -0.8), (0.98, -0.8), (0.98, -0.92), (-0.98, -0.92)])


def lantern(b):
    b.ring(0, 0.76, 0.22, 0.07)
    b.shape([(-0.44, 0.42), (0.44, 0.42), (0.24, 0.62), (-0.24, 0.62)])
    b.shape([(-0.52, -0.98), (0.52, -0.98), (0.44, -0.72), (-0.44, -0.72)])
    b.shape([(-0.42, 0.36), (0.42, 0.36), (0.5, -0.66), (-0.5, -0.66)])
    b.shape([(-0.32, 0.28), (0.32, 0.28), (0.38, -0.58), (-0.38, -0.58)], BLACK)
    b.shape(b.curve((0, 0.24), (0.08, -0.02), (0.36, -0.2), (0.16, -0.52)) + b.curve((-0.16, -0.52), (-0.36, -0.2), (-0.12, -0.05), (0, 0.24)), AMBER)
    b.disc(0, -0.38, 0.09, WHITE, 0.13)


def fluke(b):
    b.both(b.curve((0, 0.36), (-0.2, 0.8), (-0.7, 0.98), (-0.98, 0.74)) + b.curve((-0.98, 0.74), (-0.7, 0.5), (-0.4, 0.2), (-0.16, -0.1))
           + b.curve((-0.16, -0.1), (-0.17, -0.3), (-0.3, -0.42), (-0.42, -0.5)) + [(0, -0.5)])
    for i, y in enumerate((-0.62, -0.84)):
        points = [(-0.98 + k * 0.049, y + math.sin(k * 0.62 + i * 2.1) * 0.055) for k in range(41)]
        b.line(points, 0.1, BLUE)


def antlers(b):
    for s in (-1, 1):
        b.line([(s * x, y) for x, y in b.curve((0.14, -0.05), (0.5, 0.05), (0.92, 0.35), (0.62, 0.96))], 0.11)
        for a, c in (((0.37, 0.12), (0.26, 0.58)), ((0.6, 0.31), (0.46, 0.86)), ((0.7, 0.5), (0.95, 0.74))):
            b.line([(s * a[0], a[1]), (s * c[0], c[1])], 0.09)
        b.shape([(s * 0.16, -0.14), (s * 0.62, 0.0), (s * 0.5, -0.24), (s * 0.24, -0.32)])
    b.shape([(-0.24, 0.02), (0.24, 0.02), (0.3, -0.28), (0.15, -0.82), (0.08, -0.95), (-0.08, -0.95), (-0.15, -0.82), (-0.3, -0.28)])
    b.both([(-0.22, -0.28), (-0.1, -0.4), (-0.18, -0.42)], BLACK)
    b.shape([(-0.09, -0.8), (0.09, -0.8), (0, -0.93)], RED)


def moth(b):
    b.both(b.curve((-0.06, 0.3), (-0.5, 0.75), (-0.98, 0.85), (-0.96, 0.62)) + b.curve((-0.96, 0.62), (-0.9, 0.1), (-0.5, -0.1), (-0.06, -0.05)))
    b.both(b.curve((-0.06, 0.0), (-0.6, 0.0), (-0.85, -0.3), (-0.6, -0.8)) + b.curve((-0.6, -0.8), (-0.35, -0.75), (-0.15, -0.5), (-0.06, -0.3)))
    for s in (-1, 1):
        b.disc(s * 0.6, 0.38, 0.15, BLACK)
        b.disc(s * 0.6, 0.38, 0.08, AMBER)
        b.disc(s * 0.45, -0.36, 0.13, RED)
        b.line([(s * x, y) for x, y in b.curve((0.03, 0.42), (0.1, 0.8), (0.32, 0.9))], 0.045)
    b.disc(0, -0.06, 0.11, WHITE, 0.52)
    for y in (-0.12, -0.28, -0.44):
        b.line([(-0.06, y), (0.06, y)], 0.045, BLACK)


# In the order of `Emblem` in marks.rs, after the one for none.
EMBLEMS = [lionfish, anvil, comet, eclipse, hare, spade, bolt, wrenches, lighthouse, breaker,
           beetle, hourglass, owl, compass, serpent, summit, lantern, fluke, antlers, moth]


def glyph(text, size, height):
    """One letter, as tall as letters get in a cell of this size."""
    w, h = size[0] * FINE, size[1] * FINE
    font = ImageFont.truetype(str(FONT), 10)
    box = font.getbbox("H")
    font = ImageFont.truetype(str(FONT), 10 * h * height / (box[3] - box[1]))
    box = font.getbbox("H")
    image = Image.new("RGBA", (w, h), NONE)
    left, _, right, _ = font.getbbox(text)
    # Letters wider than their cell are made to fit.
    wide = Image.new("RGBA", (max(w, right - left + 4), h), NONE)
    ImageDraw.Draw(wide).text(((wide.width - right - left) / 2, (h - box[3] - box[1]) / 2), text, font=font, fill=WHITE)
    image.paste(wide.resize((w, h), Image.LANCZOS) if wide.width > w else wide, (0, 0))
    return image


def smooth(size, grain, seed):
    """Noise from 0 to 1 with blotches about this many dots wide, in three sizes."""
    dice, out = np.random.default_rng(seed), np.zeros((size, size))
    for step, share in ((grain, 0.5), (grain / 2.3, 0.3), (grain / 5, 0.2)):
        n = max(2, round(size / step))
        dots = Image.fromarray((dice.random((n, n)) * 255).astype(np.uint8))
        out += np.asarray(dots.resize((size, size), Image.BICUBIC)) / 255 * share
    return out


def main():
    sheet = Image.new("RGBA", (SHEET, SHEET), NONE)
    for i, draw in enumerate(EMBLEMS):
        badge = Badge()
        draw(badge)
        sheet.paste(badge.image.resize((EMBLEM, EMBLEM), Image.LANCZOS), (i % ACROSS * EMBLEM, i // ACROSS * EMBLEM))
    for i in range(10):
        sheet.paste(glyph(str(i), DIGIT, 0.9).resize(DIGIT, Image.LANCZOS), (i * DIGIT[0], DIGITS_AT))
    for i, letter in enumerate(LETTERS):
        at = i % IN_A_ROW * LETTER[0], LETTERS_AT + i // IN_A_ROW * LETTER[1]
        sheet.paste(glyph(letter, LETTER, 0.86).resize(LETTER, Image.LANCZOS), at)
    a = np.asarray(sheet).copy()
    # Paint wears off, as on the sheet that the mechs come with.
    a[..., 3] = np.where(smooth(SHEET, 26, 31) > 0.7, 0, a[..., 3])
    # What isn't there is white, so that no edge gets a dark rim.
    a[a[..., 3] == 0, :3] = 255
    Image.fromarray(a).save(pathlib.Path(sys.argv[1]) / "marks.png")
    print("wrote marks")


if __name__ == "__main__":
    main()
