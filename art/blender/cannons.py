"""The front ends of the ready-made mechs' beam cannons.

A cannon is a thick barrel in armored sleeves, never wider toward its end, and stops in a blunt block with a small dark
bore. What light there is sits far down in that, in the material `glow`, so it grows with the charge.
"""

import math

from mathutils import Vector

from kit import V, basis


def oct8(w, h, z, c=0.3):
    """Eight corners of a box with its edges cut off, w and h from the middle."""
    k = min(w, h) * c
    corners = ((w - k, h), (w, h - k), (w, -h + k), (w - k, -h), (-w + k, -h), (-w, -h + k), (-w, h - k), (-w + k, h))
    return [V(x, y, z) for x, y in corners]


def round_in(w, h, r, z, q, grow=1.0, n=24):
    """A ring that is the edge of an `oct8` at q = 0 and a circle of radius r at q = 1."""
    edge, out = oct8(w, h, 0), []
    for i in range(n):
        t = math.radians(80 - i * 360 / n)
        u, far = V(math.cos(t), math.sin(t), 0), 1e9
        for a, b in zip(edge, edge[1:] + edge[:1]):
            side = V(b.y - a.y, a.x - b.x, 0)
            side = side if side.dot(a) > 0 else -side
            if side.dot(u) > 1e-6:
                far = min(far, side.dot(a) / side.dot(u))
        out.append(u * (far * grow * (1 - q) + r * q) + V(0, 0, z))
    return out


def bore(p, z, w, h, long, r, deep, mat="dark"):
    """A blunt block of metal with a hole through its face, from z to z + long, w and h from the middle: thick walls that
    slope in to a round collar, and `deep` down in the hole a dull glow."""
    end, m = z + long, min(w, h)
    cut = m * 0.42
    ring = lambda at, q, grow=1.0: round_in(w, h, r, at, q, grow)
    p.loft([ring(z, 0, 0.94), ring(z + m * 0.08, 0), ring(end - cut, 0), ring(end - cut * 0.72, 0, 0.93),
            ring(end - cut * 0.12, 0.45, 0.80), ring(end - cut * 0.12, 1)], mat, caps=False, tint=0.5)
    # The collar and the bore are one turned piece, so that the bore shows its inside. It begins behind the bottom.
    turned = [(end - deep - 0.3, 1.62, "frame"), (end + m * 0.02, 1.56, "frame"), (end + m * 0.10, 1.42, "frame"),
              (end + m * 0.10, 1.12, "frame"), (end + m * 0.06, 1.0, "frame"), (end - m * 0.06, 0.98, "recess")]
    for i, share in enumerate((0.30, 0.55, 0.80)):
        # Rings down the bore, each lit a little on its far side.
        at, inner = end - deep * share, 0.80 - i * 0.05
        turned += [(at + deep * 0.05, 0.95, "dark"), (at + deep * 0.03, inner, "dark"), (at - deep * 0.02, inner, "glow"),
                   (at - deep * 0.05, 0.93, "recess")]
    turned += [(end - deep, 0.92, "glow"), (end - deep, 0.62, "recess"), (end - deep + 0.1, 0.45, "dark"),
               (end - deep + 0.14, 0.3, "glow"), (end - deep + 0.12, 0.02, "glow")]
    p.lathe((0, 0, 0), (0, 0, 1), [(at, q * r, paint) for at, q, paint in turned], "frame", 28)
    for x in (1, -1):
        for y in (1, -1):
            p.bolt((x * w * 0.60, y * h * 0.60, end - cut * 0.42), (x * 0.45, y * 0.45, 1), m * 0.10)


def muzzle(p, at, d, up, w, h, long, r, vents=2, mat="armor", band="accent", k=1.0):
    """The front of a beam cannon: armored sleeves, each a little slimmer than the one behind it, and a brake of slabs with
    gaps between them, the last of which has the bore. Never wider toward the end. `k` is the size of its small parts."""
    with p.at(Vector(at), base=basis(Vector(d).normalized(), up)):
        def sleeve(a, b, w, h, paint):
            p.loft([oct8(w * 0.93, h * 0.93, a), oct8(w, h, a + 0.09 * k), oct8(w, h, b - 0.09 * k), oct8(w * 0.93, h * 0.93, b)],
                   paint, tint=0.5)
        p.loft([oct8(w * 0.8, h * 0.8, 0), oct8(w * 0.78, h * 0.78, long * 0.72)], "recess")
        sleeve(0, long * 0.30, w, h, mat)
        sleeve(long * 0.325, long * 0.40, w, h, band)
        sleeve(long * 0.425, long * 0.66, w * 0.94, h * 0.94, mat)
        for s in (1, -1):
            # Bolted cheeks, and a rib over it and one under it.
            p.box((s * w * 0.94, 0, long * 0.545), (0.16 * k, h * 0.9, long * 0.17), "dark", 0.05)
            p.box((0, s * h * 0.95, long * 0.42), (w * 0.62, 0.22 * k, long * 0.5), "dark", 0.06)
            for q in (-1, 1):
                p.bolt((s * (w * 0.94 + 0.08 * k), q * h * 0.27, long * 0.545), (s, 0, 0), 0.13 * k)
        w, h, back, gap = w * 0.93, h * 0.93, long * 0.68, 0.15 * k
        thick = (long * 0.11 - gap * vents) / vents
        p.loft([oct8(w * 0.7, h * 0.7, back), oct8(w * 0.7, h * 0.7, long * 0.81)], "recess")
        for i in range(vents):
            z = back + i * (thick + gap)
            sleeve(z, z + thick, w, h, "dark")
            ring = min(w, h) * 0.74
            p.lathe((0, 0, z + thick + gap * 0.3), (0, 0, long), [(0, ring), (gap * 0.4, ring)], "glow", 20)
        bore(p, long * 0.79, w, h, long * 0.21, r, long * 0.19)
