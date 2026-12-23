"""Paints what the places besides the colony need: ice, and the giant planet in the sky.

python place_textures.py <out dir>
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

from textures import noise, normal_map, save, step


def cells(n, count, seed, squash=(1.0, 1.0)):
    """Repeating cells: for every pixel, how far it is from the nearest edge between two of them
    (in tiles), and a number from 0 to 1 that belongs to its cell."""
    rng = np.random.default_rng(seed)
    at, own = rng.random((count, 2)), rng.random(count).astype(np.float32)
    first, second = np.full((n, n), 9.0, np.float32), np.full((n, n), 9.0, np.float32)
    who = np.zeros((n, n), np.float32)
    g = (np.arange(n, dtype=np.float32) + 0.5) / n
    for (x, y), mine in zip(at, own):
        dx = np.abs(g - x)
        dy = np.abs(g - y)
        dx, dy = np.minimum(dx, 1 - dx) * squash[0], np.minimum(dy, 1 - dy) * squash[1]
        d = np.sqrt(dx[None, :] ** 2 + dy[:, None] ** 2)
        near = d < first
        second = np.where(near, first, np.minimum(second, d))
        first = np.where(near, d, first)
        who = np.where(near, mine, who)
    return second - first, who


def bend(a, dx, dy):
    """Reads a repeating picture at places pushed about, which takes the straightness out of it."""
    n = a.shape[0]
    y, x = np.mgrid[0:n, 0:n]
    return a[(y + (dy * n).astype(int)) % n, (x + (dx * n).astype(int)) % n]


def ice(out, n=1024):
    """Old ice, 40 m to the tile.

    ice_maps: red is how much frost lies on it, green the cracks, blue how deep the ice looks.
    ice_normal: its bumps.
    """
    big, mid, fine = noise(n, 1, 5, 101), noise(n, 5, 40, 102), noise(n, 40, 420, 103, slope=0.5)
    sx, sy = (noise(n, 2, 14, 104) - 0.5) * 0.05, (noise(n, 2, 14, 105) - 0.5) * 0.05
    wide, plate = (bend(a, sx, sy) for a in cells(n, 16, 106))
    small, chip = (bend(a, sy, sx) for a in cells(n, 110, 107))
    hair, _ = (bend(a, sx, -sy) for a in cells(n, 420, 108))
    crack = np.maximum.reduce([1 - step(wide, 0.0, 0.009), (1 - step(small, 0.0, 0.004)) * 0.7 * step(mid, 0.35, 0.6),
                               (1 - step(hair, 0.0, 0.0022)) * 0.45 * step(big, 0.45, 0.65)])
    frost = np.clip(step(big * 0.45 + mid * 0.35 + plate * 0.25, 0.42, 0.66) * (0.75 + 0.5 * (fine - 0.5)) + 0.35 * step(fine * 0.6 + mid * 0.4, 0.6, 0.75), 0, 1)
    frost *= 1 - 0.8 * crack
    depth = np.clip(0.25 + 0.55 * mid + 0.3 * (chip - 0.5) + 0.25 * (plate - 0.5), 0, 1)
    save(np.dstack([frost, crack, depth]), out / "ice_maps.png")
    height = 2.2 * plate * 0.4 + 1.5 * mid + 0.9 * chip * 0.35 + frost * 1.1 + 0.5 * fine - 2.6 * crack
    save(normal_map(height, 2.2), out / "ice_normal.png")


def steam(out, n=512):
    """Billows, soft and round, for a column of steam."""
    puffs = 0
    for k, (lo, hi, amp) in enumerate(((2, 5, 0.55), (5, 12, 0.3), (12, 30, 0.15))):
        puffs = puffs + amp * np.abs(noise(n, lo, hi, 251 + k, slope=1.4) * 2 - 1) ** 0.7
    puffs = (puffs - puffs.min()) / (puffs.max() - puffs.min())
    soft = noise(n, 1, 8, 255, slope=1.6)
    Image.fromarray((np.clip(0.55 * puffs + 0.45 * soft, 0, 1) * 255).astype(np.uint8)).convert("RGB").save(out / "steam.png")
    print("wrote steam")


def vent(out, n=512):
    """The mouth of a vent from above: a dark hole, wet ice sloping into it, and cracks that run
    out from it and glow. vent_glow is what glows."""
    y, x = (np.mgrid[0:n, 0:n].astype(np.float32) + 0.5) / n * 2 - 1
    r, turn = np.hypot(x, y), np.arctan2(y, x) / (2 * np.pi)
    bumps, fine = noise(n, 3, 16, 261), noise(n, 16, 120, 262, slope=0.6)
    r = r + 0.16 * (bumps - 0.5)
    rng = np.random.default_rng(263)
    cracks = np.zeros_like(r)
    for _ in range(17):
        at, reach, wide = rng.random(), rng.uniform(0.6, 1.0), rng.uniform(0.006, 0.013)
        off = np.abs((turn + 0.05 * (bumps - 0.5) + 0.02 * np.sin(r * 9 + at * 20) - at + 0.5) % 1 - 0.5) * 2 * np.pi * r
        cracks = np.maximum(cracks, (1 - step(off, 0, wide * 2.2)) * (1 - step(r, reach * 0.75, reach)) * step(r, 0.25, 0.42))
    hole = 1 - step(r, 0.24, 0.4)
    wet = 1 - step(r, 0.5, 0.95)
    tone = (0.45 + 0.1 * fine + 0.45 * bumps)[..., None]
    color = np.array([0.20, 0.36, 0.42], np.float32) * tone * (1 - 0.35 * wet)[..., None]
    color = color * (1 - hole[..., None]) * (1 - 0.6 * cracks[..., None])
    alpha = np.clip(np.maximum(wet * (0.8 + 0.2 * (fine - 0.5)), cracks), 0, 1) * (1 - step(np.hypot(x, y), 0.88, 0.99))
    save(np.dstack([color, alpha]), out / "vent.png")
    rim = np.exp(-(((r - 0.33) / 0.07) ** 2)) * 0.5 + 0.22 * hole * bumps
    glow = np.clip(cracks * (1.1 - r) + rim, 0, 1)[..., None] * np.array([0.35, 0.85, 1.0], np.float32)
    save(glow, out / "vent_glow.png")


def value_noise(p, seed, size=32):
    """Smooth noise in space, from 0 to 1. p is an array of points."""
    box = np.random.default_rng(seed).random((size, size, size), dtype=np.float32)
    i = np.floor(p).astype(np.int32)
    t = p - i
    t = t * t * (3 - 2 * t)
    total = 0
    for dx in (0, 1):
        for dy in (0, 1):
            for dz in (0, 1):
                w = np.abs(1 - dx - t[..., 0]) * np.abs(1 - dy - t[..., 1]) * np.abs(1 - dz - t[..., 2])
                total = total + w * box[(i[..., 0] + dx) % size, (i[..., 1] + dy) % size, (i[..., 2] + dz) % size]
    return total


def clouds(p, seed, octaves=5):
    total, amp, most = 0, 1.0, 0
    for o in range(octaves):
        total = total + amp * value_noise(p * 2.03**o + 11.3 * o, seed + o)
        most += amp
        amp *= 0.52
    return total / most


def giant(out, w=2048, h=1024):
    """A banded gas giant, unrolled. The bands shear past each other and curl up where they meet."""
    lon = (np.arange(w, dtype=np.float32) + 0.5) / w * 2 * np.pi
    lat = (0.5 - (np.arange(h, dtype=np.float32) + 0.5) / h) * np.pi
    lon, lat = np.meshgrid(lon, lat)
    p = np.dstack([np.cos(lat) * np.cos(lon), np.sin(lat), np.cos(lat) * np.sin(lon)]).astype(np.float32)
    # Winds: long streaks along the bands, and eddies along their edges.
    streak = p * np.array([2.2, 16.0, 2.2], np.float32)
    warp = clouds(streak, 201) - 0.5
    eddy = clouds(p * 7.0 + warp[..., None] * 2.2, 211) - 0.5
    curl = clouds(p * np.array([13.0, 26.0, 13.0], np.float32) + eddy[..., None] * 3.4, 221) - 0.5
    y = p[..., 1] + 0.055 * warp + 0.075 * eddy * np.cos(lat) + 0.034 * curl
    # Broad bands, narrower ones on them, and threads on those.
    rng = np.random.default_rng(236)
    dark = np.zeros_like(y)
    for count, amp in ((9, 0.5), (23, 0.36), (70, 0.2), (190, 0.1)):
        dark += amp * np.interp((y + 1.2) / 2.4 * count, np.arange(count + 1), rng.random(count + 1))
    dark = np.clip((dark - 0.3) / 0.56 + 0.5 * curl + 0.25 * warp, 0, 1)
    hue = np.interp((y + 1.2) / 2.4 * 7, np.arange(8), rng.random(8))[..., None]
    stops = np.array([(0.97, 0.94, 0.86), (0.84, 0.77, 0.66), (0.58, 0.47, 0.48), (0.30, 0.31, 0.42)], np.float32)
    color = np.dstack([np.interp(dark, [0, 0.35, 0.7, 1], stops[:, k]) for k in range(3)]).astype(np.float32)
    color *= 1 - 0.3 * hue * np.array([1.0, 0.55, 0.1], np.float32)
    color *= (1 + 0.3 * eddy)[..., None]
    pole = step(np.abs(lat), 1.05, 1.45)[..., None]
    color = color * (1 - pole * 0.6) + np.array([0.42, 0.44, 0.5], np.float32) * pole * 0.6
    a = (np.clip(color, 0, 1) * 255 + 0.5).astype(np.uint8)
    Image.fromarray(a).save(out / "giant.jpg", quality=90)
    print("wrote giant")


def rings(out, n=1024):
    """The rings from the inside out, as one row: how bright they are and how much they hide."""
    g = np.linspace(0, 1, n, dtype=np.float32)
    rng = np.random.default_rng(241)
    hide = np.zeros(n, np.float32)
    for k, amp in ((9, 0.5), (37, 0.3), (120, 0.25), (430, 0.16)):
        hide += amp * (np.interp(g * k, np.arange(k + 2), rng.random(k + 2)) - 0.35)
    hide = np.clip(hide + 0.35, 0.02, 0.96)
    for at, wide in ((0.09, 0.012), (0.56, 0.022), (0.61, 0.006), (0.86, 0.008)):
        hide *= 1 - 0.95 * np.exp(-(((g - at) / wide) ** 2))
    hide *= step(g, 0, 0.03) * (1 - step(g, 0.95, 1.0))
    tone = 0.72 + 0.28 * np.interp(g * 60, np.arange(62), rng.random(62))
    warm = np.interp(g * 14, np.arange(16), rng.random(16))
    row = np.dstack([tone, tone * (0.93 - 0.05 * warm), tone * (0.84 - 0.13 * warm), hide])[0]
    a = (np.clip(np.repeat(row[None], 4, 0), 0, 1) * 255 + 0.5).astype(np.uint8)
    Image.fromarray(a).save(out / "rings.png")
    print("wrote rings")


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    ice(out), giant(out), rings(out), steam(out), vent(out)
