"""What the enemies that nobody pilots are made of: a few large flat plates over a dark frame.

They come ten at a time, so a leg is five pieces and an arm four. Every plate has its edges cut, which is what catches the
light. All of it is drawn as tall as a full mech, about 17 m, and made smaller by whoever uses it.
"""

import math
from contextlib import contextmanager

from kit import V, Vector, basis, rect_ring


@contextmanager
def turned(p, pivot, rot):
    """Everything inside is turned about that point."""
    with p.at(pivot, rot), p.at(-Vector(pivot)):
        yield


def slab(p, a, b, rings, mat="armor", up=(0, 1, 0), bands=(), cut=0.09, rim=None):
    """One plate, or a shell closed all round, along the line from a to b. Each ring: how far along, width, front, back,
    and maybe how much of its corners is cut off. `bands` are painted otherwise: from, to, paint. So is `rim`, both ends."""
    a, b = Vector(a), Vector(b)
    long = (b - a).length
    rings = [(*ring[:4], ring[4] if len(ring) > 4 else min(ring[1], ring[2] + ring[3]) * 0.2) for ring in rings]

    def at(t):
        for low, high in zip(rings, rings[1:]):
            if t <= high[0]:
                k = (t - low[0]) / (high[0] - low[0])
                return [x + (y - x) * k for x, y in zip(low[1:], high[1:])]
        return list(rings[-1][1:])

    first, last = rings[0][0], rings[-1][0]
    edge = min(cut / long, (last - first) * 0.2)
    bands = [*bands, *([(first, first + 0.18 / long, rim), (last - 0.18 / long, last, rim)] if rim else [])]
    rows = sorted({ring[0] for ring in rings} | {first + edge, last - edge} | {t for band in bands for t in band[:2]})
    made = []
    for t in rows:
        wide, front, back, corner = at(t)
        less = cut if t in (first, last) else 0.0
        wide, front, back = max(wide - 2 * less, 0.04), front - less, back - less
        if front + back < 0.04:
            front = back = 0.02
        made.append(rect_ring(wide, wide, front, -back, min(corner, wide * 0.4, (front + back) * 0.4), t * long))
    with p.at(a, base=basis(b - a, up)):
        base = len(p.f)
        paint = []
        for low, high in zip(rows, rows[1:]):
            middle = (low + high) / 2
            paint += [next((band[2] for band in bands if band[0] <= middle <= band[1]), mat)] * 8
        p.loft(made, [*paint, paint[0], paint[-1]], tint=0.5)
        spans = len(rows) - 1
        # The slanted faces are where the paint wears off: those of the four corners, and all at the ends.
        p.edge.update(base + span * 8 + side for span in range(spans) for side in range(8) if side % 2 or span in (0, spans - 1))


def bearing(p, a, b, r, mat="frame"):
    a, b = Vector(a), Vector(b)
    long = (b - a).length
    p.lathe(a, b, [(0, r * 0.5, "steel"), (0.03, r * 0.82, "steel"), (0.12, r, mat), (long - 0.12, r, mat), (long - 0.03, r * 0.82, "steel"), (long, r * 0.5, "steel")], mat, 14)


def bell(p, at, way, r, long):
    """An engine: a bell with a ring round its throat."""
    at, way = Vector(at), Vector(way).normalized()
    p.lathe(at, at + way, [(0, r * 0.7, "frame"), (long * 0.24, r * 0.8, "steel"), (long * 0.32, r * 0.72, "burnt"), (long * 0.96, r, "burnt"),
                           (long, r * 0.9, "burnt"), (long * 0.5, r * 0.62, "dark"), (long * 0.4, r * 0.2, "dark")], "burnt", 16)


# Legs, straight down from the hip. x is the middle of the leg ------------------------------------
def thigh(p, x, high, long, w):
    hip, knee = V(x, 0, high), V(x, 0, high - long)
    bearing(p, hip - V(0.8 * w, 0, 0), hip + V(0.65 * w, 0, 0), 0.8 * w)
    p.cyl(hip, knee, 0.45 * w, "frame", 8)
    slab(p, hip.lerp(knee, 0.1), hip.lerp(knee, 0.86), [(0, 1.7 * w, 0.95 * w, 0.85 * w), (1, 1.4 * w, 0.75 * w, 0.65 * w)], "dark")


def shin(p, x, high, long, w, foot, mat="armor", cap="accent", flare=1.0):
    knee, ankle = V(x, 0, high), V(x, 0, high - long)
    bearing(p, knee - V(0.8 * w, 0, 0), knee + V(0.8 * w, 0, 0), 0.7 * w)
    p.cyl(knee, ankle, 0.4 * w, "frame", 8)
    slab(p, ankle.lerp(knee, 0.02), ankle.lerp(knee, 0.88), [(0, 2.05 * w * flare, 0.95 * w * flare, 1.05 * w * flare), (0.55, 1.75 * w, 0.85 * w, 1.05 * w), (1, 1.35 * w, 0.7 * w, 0.7 * w)],
         mat, bands=((0.12, 0.26, "dark"),))
    # A cap over the knee.
    slab(p, knee + V(0, 0.8 * w, -1.1 * w), knee + V(0, 0.72 * w, 0.95 * w), [(0, 0.8 * w, 0.18, 0.2), (0.5, 1.35 * w, 0.32, 0.3), (1, 0.9 * w, 0.14, 0.25)], cap)
    if foot == "shoe":
        # It hangs, toes down and back, since its owner never stands on it.
        with p.at(ankle - V(0, 0, 0.35 * w), (-58, 0, 0)):
            slab(p, (0, -1.1 * w, -0.5 * w), (0, 2.3 * w, -0.35 * w), [(0, 1.3 * w, 0.75 * w, 0.4 * w), (0.35, 1.8 * w, 0.95 * w, 0.4 * w), (1, 1.5 * w, 0.3 * w, 0.3 * w)], "dark", up=(0, 0, 1))
            slab(p, (0, 1.0 * w, -0.3 * w), (0, 2.6 * w, -0.32 * w), [(0, 1.5 * w, 0.75 * w, 0.2 * w), (1, 1.2 * w, 0.3 * w, 0.2 * w)], "bone", up=(0, 0, 1))
    else:
        # An engine in place of a foot, with a plate over it that still ends like a toe.
        bell(p, ankle + V(0, 0, 0.15), (0, 0, -1), 0.85 * w, 1.55 * w)
        slab(p, ankle + V(0, 0.95 * w, 0.6 * w), ankle + V(0, 1.15 * w, -1.7 * w), [(0, 1.2 * w, 0.2, 0.25), (1, 0.6 * w, 0.08, 0.15)], "bone")


# The body ----------------------------------------------------------------------------------------
def arm(p, shoulder, elbow, wrist, w=1.0, mat="armor", face=None, cuff="accent"):
    shoulder, elbow, wrist = Vector(shoulder), Vector(elbow), Vector(wrist)
    face = Vector(face) if face else V(1 if shoulder.x > 0 else -1, 0.2, 0.1)
    bearing(p, shoulder - V(0.75 * w, 0, 0) * (1 if shoulder.x > 0 else 0.6), shoulder + V(0.75 * w, 0, 0) * (1 if shoulder.x < 0 else 0.6), 0.72 * w)
    p.cyl(shoulder, elbow, 0.4 * w, "frame", 8)
    slab(p, shoulder.lerp(elbow, 0.12), shoulder.lerp(elbow, 0.86), [(0, 1.15 * w, 0.6 * w, 0.6 * w), (1, 1.0 * w, 0.55 * w, 0.55 * w)], "dark", up=face)
    bearing(p, elbow - V(0, 0.55 * w, 0), elbow + V(0, 0.55 * w, 0), 0.56 * w)
    slab(p, elbow.lerp(wrist, 0.05), wrist, [(0, 1.2 * w, 0.62 * w, 0.62 * w), (0.4, 1.6 * w, 0.8 * w, 0.75 * w), (1, 1.4 * w, 0.7 * w, 0.7 * w)], mat, up=face, bands=((0.7, 0.88, cuff),) if cuff else ())
    way = (wrist - elbow).normalized()
    p.beam(wrist, wrist + way * 1.15 * w, 0.95 * w, 1.05 * w, "frame", 0.15 * w, up=face)


def hips(p, z, w=1.0, skirt="armor"):
    p.box((0, 0, z), (2.7 * w, 1.9 * w, 1.6 * w), "dark", 0.25 * w, taper=(1.15, 1))
    slab(p, (0, 1.0 * w, z - 1.35 * w), (0, 1.05 * w, z + 0.75 * w), [(0, 0.7 * w, 0.15, 0.2), (0.5, 1.2 * w, 0.2, 0.25), (1, 1.1 * w, 0.15, 0.25)], skirt)
    p.lathe((0, 0, z + 0.6 * w), (0, 0, z + 2.6 * w), [(0, 1.0 * w), (0.5 * w, 0.95 * w), (0.55 * w, 0.8 * w, "dark"), (0.75 * w, 0.95 * w), (1.2 * w, 0.95 * w), (1.25 * w, 0.8 * w, "dark"), (1.45 * w, 1.0 * w), (2.0 * w, 1.05 * w)], "frame", 14)


def chest(p, low, high, waist, wide, deep, mat="armor", plate="accent"):
    slab(p, (0, 0, low), (0, -0.1, high), [(0, waist, deep * 0.62, deep * 0.62), (0.55, wide, deep, deep, deep * 0.42), (1, wide * 0.72, deep * 0.6, deep * 0.75)], mat, cut=0.14)
    if plate:
        long = high - low
        slab(p, (0, deep * 0.74, low + long * 0.2), (0, deep * 0.82, low + long * 0.8), [(0, waist * 0.62, 0.25, 0.3), (0.6, wide * 0.6, 0.42, 0.3), (1, wide * 0.5, 0.2, 0.3)], plate)


def pad(p, at, tip, w, mat, up, rim=None, thick=0.42):
    slab(p, at, tip, [(0, w * 0.75, thick * 0.7, thick), (0.4, w, thick, thick), (1, w * 0.8, thick * 0.5, thick)], mat, up=up, rim=rim)


def head(p, at, w=1.0, wide=1.0, brow="armor", jaw="bone"):
    """A block, a lid over it, and between the two a slit. What glows in there is `slit`."""
    with p.at(at):
        p.cyl((0, 0, -0.7), (0, 0, 0.2), 0.45 * w, "frame", 10)
        p.box((0, 0.05, 0.42 * w), (1.35 * w * wide, 1.45 * w, 0.85 * w), "dark", 0.18 * w, taper=(1.1, 1.05))
        p.box((0, 0.68 * w, 0.28 * w), (0.95 * w * wide, 0.4 * w, 0.62 * w), jaw, 0.1 * w)
        p.box((0, 0.0, 1.2 * w), (1.6 * w * wide, 1.85 * w, 0.62 * w), brow, 0.16 * w, taper=(0.72, 0.68), shift=(0, -0.14 * w))


def slit(p, at, w=1.0, wide=1.0):
    with p.at(at):
        p.beam((-0.64 * w * wide, 0.78 * w, 0.76 * w), (0.64 * w * wide, 0.78 * w, 0.76 * w), 0.24 * w, 0.2 * w, "sensor", 0.03, up=(0, 0, 1))


def barrels(p, at, way, count, r, long, bore, up=(0, 0, 1)):
    """A machine gun's: a bundle held by three rings."""
    with p.at(at, base=basis(Vector(way), up)):
        for i in range(count):
            t = 2 * math.pi * i / count
            q = V(r * math.cos(t), r * math.sin(t), 0)
            p.cyl(q, q + V(0, 0, long), bore, "steel", 7)
        for z in (long * 0.2, long * 0.52, long * 0.86):
            p.lathe((0, 0, z), (0, 0, z + 0.3), [(0, r + bore * 0.6), (0.05, r + bore * 1.7), (0.25, r + bore * 1.7), (0.3, r + bore * 0.6)], "dark", 14)
