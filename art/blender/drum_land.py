"""The land inside the drum, unrolled: where its towns, streets and buildings are.

drum_textures.py paints it and drum.py stands buildings on it, so both read it from here. `u` runs
round the drum in metres from the middle of the arena: along the flat ground first, and up the
curve from there. `z` runs down the drum, as it does in the game.
"""

import math
import random

R = 3200.0        # from the drum's axis to the land
FLAT = 1000.0     # the arena, and the flat strip it lies on, reach this far to each side
AXIS = math.sqrt(R * R - FLAT * FLAT)  # the axis is this high over the arena
FIRST = math.asin(FLAT / R)            # where the curve begins, as an angle round the axis
REPEAT = 11000.0  # the picture of the land repeats after this much of z
PITCH = 135.0
LOT = 90.0
HOLE = (1.72, -5200.0, 1100.0)  # the great hole: angle round the axis, z, and radius


def on_land(u):
    """x, y and the slope at u."""
    if abs(u) <= FLAT:
        return u, 0.0, 0.0
    a = math.copysign(FIRST + (abs(u) - FLAT) / R, u)
    return R * math.sin(a), AXIS - R * math.cos(a), a


def angle(u):
    """The angle round the axis at u."""
    return math.atan2(u, AXIS) if abs(u) <= FLAT else math.copysign(FIRST + (abs(u) - FLAT) / R, u)


def lots():
    """The middles of the lots in one direction, from 0 outward: 105, 240, 375 and so on."""
    return [s * (PITCH * k - 30.0) for k in range(1, 27) for s in (1, -1)]


def suburbs():
    """Every building near the arena but outside it: u, z, width, depth, foot, top."""
    rng = random.Random(77)
    found = []
    for u in lots():
        for z in lots():
            far = max(abs(u), abs(z)) - 1000.0
            if far < 60 or far > 2350 or rng.random() < 0.16 + far / 9000:
                continue
            if (abs(u) - 1000) > 1650:
                continue
            tall = max(0.0, 1.0 - far / 2300)
            kind = rng.random()
            low = rng.choice([14, 20, 26, 34, 44, 56]) * (0.55 + 0.6 * tall)
            if kind < 0.42:
                found.append((u, z, LOT, LOT, 0, low))
                if rng.random() < 0.55 * tall + 0.08:
                    w = rng.choice([40, 48, 56])
                    found.append((u, z, w, w, low, low + rng.uniform(50, 170) * (0.45 + 0.75 * tall)))
            elif kind < 0.62:
                found.append((u - 24, z, 38, LOT, 0, low * 1.5))
                found.append((u + 24, z, 38, LOT, 0, low))
            elif kind < 0.82:
                for a in (-24, 24):
                    for b in (-24, 24):
                        if rng.random() < 0.85:
                            found.append((u + a, z + b, 36, 36, 0, rng.uniform(10, 34)))
            else:
                w = rng.choice([44, 52, 60])
                found.append((u, z, w, w * rng.choice([1, 1.4]), 0, rng.uniform(60, 210) * (0.4 + 0.75 * tall)))
    return found
