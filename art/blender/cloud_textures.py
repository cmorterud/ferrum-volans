"""Paints the sky over the refinery: towers of cloud all round, and the sea of cloud they stand in.

python cloud_textures.py <out dir>

The sun never moves there, so all the light is worked out here, once, and the game only looks it up.
It takes a few minutes on four processors.
"""

import sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, map_coordinates

from textures import save, step

# Toward the sun, as in places/refinery.rs. y is up. Everything here is in kilometers.
SUN = np.array([-0.75, 0.32, -0.7]) / np.linalg.norm([-0.75, 0.32, -0.7])
WIDE, HIGH = 4096, 1024
CELL, REACH, TALL = 0.1, 26.0, 9.0
EYE = np.array([0.0, 0.2, 0.0], np.float32)
THICK = 26.0  # how much light a kilometer of cloud takes

# The great towers: degrees to the right of straight ahead, how far, how wide and how high.
TOWERS = [(29, 10, 3.6, 5.2), (44, 13, 4.4, 3.4), (62, 16, 5.0, 6.6), (4, 19, 4.6, 3.0), (-15, 15, 2.8, 1.9), (-33, 22, 4.0, 2.2), (-73, 11, 3.6, 4.4), (-88, 13, 4.0, 2.4),
          (-104, 17, 5.0, 6.0), (-133, 12, 3.6, 2.6), (166, 11.5, 4.2, 5.0), (150, 14, 4.0, 2.8), (135, 18, 5.0, 6.4), (103, 12.5, 3.8, 3.0), (-160, 19, 5.0, 4.2), (82, 9, 2.0, 1.5)]


def bumps(n, count, seed):
    """A repeating volume of round bumps, 1 at the middle of each."""
    from scipy.spatial import cKDTree

    at = np.random.default_rng(seed).random((count, 3))
    around = np.concatenate([at + (i, j, k) for i in (-1, 0, 1) for j in (-1, 0, 1) for k in (-1, 0, 1)])
    g = (np.arange(n) + 0.5) / n
    where = np.stack(np.meshgrid(g, g, g, indexing="ij"), -1).reshape(-1, 3)
    far = cKDTree(around).query(where, workers=-1)[0].reshape(n, n, n) * count ** (1 / 3)
    return (1 - np.clip(far, 0, 1) ** 2).astype(np.float32)


def heaps():
    """How far every place is from the nearest round of cloud: a grid of distances, less than 0 inside."""
    rng = np.random.default_rng(5)
    balls = []

    def heap(x, z, wide, high):
        first = []
        n = 5
        for i in range(n):
            up = i / n
            r = min(wide, high) * (0.5 - 0.2 * up) * rng.uniform(0.85, 1.15)
            for _ in range(6 - i):
                turn, out = rng.uniform(0, 2 * np.pi), wide * 0.8 * (1 - up * 0.8) * rng.uniform(0.2, 1)
                first.append((x + np.cos(turn) * out, high * up * 0.92, z + np.sin(turn) * out, r))
        balls.extend(first)
        for _ in range(2):
            more = []
            for bx, by, bz, r in first:
                for _ in range(5):
                    way = rng.normal(size=3)
                    way /= np.linalg.norm(way)
                    way[1] = abs(way[1]) * 0.9
                    more.append((bx + way[0] * r * 0.85, by + way[1] * r * 0.85, bz + way[2] * r * 0.85, r * rng.uniform(0.3, 0.5)))
            balls.extend(more)
            first = more

    for turn, far, wide, high in TOWERS:
        a = np.radians(turn)
        heap(np.sin(a) * far, -np.cos(a) * far, wide, high)
    for _ in range(170):
        a, far = rng.uniform(0, 2 * np.pi), rng.uniform(4.5, 24)
        size = rng.uniform(0.35, 0.8) * (0.6 + far / 16)
        heap(np.sin(a) * far, -np.cos(a) * far, size, size * rng.uniform(0.3, 0.6))
    n, m = int(2 * REACH / CELL), int(TALL / CELL)
    grid = np.full((n, m, n), 1.0, np.float32)
    for x, y, z, r in balls:
        if r < 0.12 or max(abs(x), abs(z)) > REACH - 0.2:
            continue
        lo = [max(0, int((c - r - 0.9) / CELL)) for c in (x + REACH, y, z + REACH)]
        hi = [min(s, int((c + r + 0.9) / CELL) + 2) for c, s in zip((x + REACH, y, z + REACH), (n, m, n))]
        gx, gy, gz = (np.arange(a, b, dtype=np.float32) * CELL for a, b in zip(lo, hi))
        d = np.sqrt((gx[:, None, None] - REACH - x) ** 2 + (gy[None, :, None] - y) ** 2 + (gz[None, None, :] - REACH - z) ** 2) - r
        part = grid[lo[0]:hi[0], lo[1]:hi[1], lo[2]:hi[2]]
        np.minimum(part, d, out=part)
    print("wrote", len(balls), "rounds of cloud")
    return grid


def look_up(volume, p, size):
    """Reads a repeating volume whose tile is `size` km wide."""
    n = volume.shape[0]
    return map_coordinates(volume, (p * (n / size)).T, order=1, mode="grid-wrap", prefilter=False)


def distance(p):
    c = np.stack([(p[:, 0] + REACH) / CELL, np.maximum(p[:, 1], 0) / CELL, (p[:, 2] + REACH) / CELL])
    return map_coordinates(GRID, c, order=1, mode="constant", cval=1.0, prefilter=False)


def density(p, d=None, fine=True):
    d = distance(p) if d is None else d
    big = look_up(BIG, p, 2.9)
    much = -d + (big - 0.62) * 0.42
    if fine:
        much = much + (look_up(SMALL, p + 0.31, 1.13) - 0.6) * 0.17 + (look_up(BIG, p + 0.77, 0.47) - 0.6) * 0.06
    return np.clip(much / 0.07, 0, 1)


def horizon(d):
    """The haze low over the clouds: gold toward the sun and mauve away from it."""
    flat = d[:, [0, 2]] / np.maximum(np.linalg.norm(d[:, [0, 2]], axis=1, keepdims=True), 1e-4)
    near = np.clip(flat @ (SUN[[0, 2]] / np.linalg.norm(SUN[[0, 2]])), -1, 1)[:, None] * 0.5 + 0.5
    return np.array([0.34, 0.27, 0.31]) * (1 - near) + np.array([0.86, 0.58, 0.34]) * near + np.array([0.35, 0.22, 0.08]) * near ** 12


def rings(d):
    """The planet's rings, seen from under them: an arch from one horizon to the other."""
    axis = np.array([0.5, -0.36, -0.8])
    axis = axis / np.linalg.norm(axis)
    off = d @ axis
    x = (off - 0.49) / 0.1  # across the band
    rng = np.random.default_rng(12)
    lines = gaussian_filter(rng.random(600), 4)
    lines = (lines - lines.min()) / (lines.max() - lines.min()) * 0.6 + 0.4
    wide = gaussian_filter(rng.random(600), 14)
    lines *= step((wide - wide.min()) / (wide.max() - wide.min()), 0.12, 0.4)
    at = np.clip(x * 599, 0, 599)
    much = np.interp(at, np.arange(600), lines) * step(x, 0, 0.02) * (1 - step(x, 0.98, 1.0))
    much = much * np.where(np.abs(x - 0.63) < 0.018, 0.1, 1.0)
    return much


def sky(d):
    up = np.clip(d[:, 1:2], 0, 1)
    toward = np.clip(d @ SUN, -1, 1)[:, None]
    high = np.array([0.028, 0.115, 0.23])
    mid = np.array([0.12, 0.3, 0.4])
    color = mid * np.exp(-up * 3.2) + high * (1 - np.exp(-up * 3.2))
    low = np.exp(-up * 7.5)
    color = color * (1 - low) + horizon(d) * low
    color = color + np.array([1.0, 0.72, 0.42]) * (0.32 * np.clip(toward, 0, 1) ** 9 + 0.4 * np.clip(toward, 0, 1) ** 70)
    color = color + rings(d)[:, None] * np.array([0.3, 0.27, 0.22]) * step(up, 0.0, 0.2)
    # Thin high cloud, drawn out by the wind.
    t = 9.0 / (up[:, 0] + 0.3)
    p = np.stack([d[:, 0] * t, np.full(len(d), 0.3), d[:, 2] * t], 1).astype(np.float32)
    turn = np.array([[0.8, 0, 0.6], [0, 1, 0], [-0.6, 0, 0.8]], np.float32)
    q = p @ turn.T
    warp = look_up(BIG, q * np.array([0.3, 1, 0.3], np.float32), 9.0)
    wisps = look_up(SMALL, (q + warp[:, None] * 0.8) * np.array([0.22, 1, 1.0], np.float32), 7.0) * 0.6 + look_up(SMALL, (q + warp[:, None]) * np.array([0.5, 1, 2.6], np.float32), 7.0) * 0.4
    veil = (step(wisps, 0.5, 0.95) * step(warp, 0.45, 0.8) * step(up[:, 0], 0.05, 0.3))[:, None] * 0.13
    return color * (1 - veil) + np.array([0.9, 0.78, 0.66]) * (0.75 + 0.5 * np.clip(toward, 0, 1) ** 4) * veil


def march(rows):
    """The colors of some rows of the picture."""
    u = (np.arange(WIDE, dtype=np.float32) + 0.5) / WIDE
    turn = (u - 0.5) * 2 * np.pi
    out = []
    for row in rows:
        v = 1 - (row + 0.5) / HIGH
        el = np.radians(90) * v ** (1 / 0.6)
        d = np.stack([np.cos(turn) * np.cos(el), np.full(WIDE, np.sin(el)), np.sin(turn) * np.cos(el)], 1).astype(np.float32)
        color, through = np.zeros((WIDE, 3), np.float32), np.ones(WIDE, np.float32)
        rng = np.random.default_rng(row)
        t = 3.0 + rng.random(WIDE).astype(np.float32) * 0.04
        toward = np.clip(d @ SUN, -1, 1)
        haze = horizon(d) + np.array([0.3, 0.2, 0.1]) * (np.clip(toward, 0, 1) ** 8)[:, None]
        # More light comes through toward the sun.
        ahead = 0.75 + 0.9 * np.clip(toward, 0, 1) ** 6 + 2.0 * np.clip(toward, 0, 1) ** 50
        live = np.arange(WIDE)
        for _ in range(420):
            p = EYE + d[live] * t[live, None]
            keep = (t[live] < 30) & (through[live] > 0.01) & (p[:, 1] < TALL)
            live, p = live[keep], p[keep]
            if not len(live):
                break
            near = distance(p)
            go = np.maximum(near - 0.3, 0.035)
            within = np.flatnonzero(near < 0.34)
            if len(within):
                much = density(p[within], near[within])
                here = within[much > 0.004]
                much = much[much > 0.004]
                if len(here):
                    q, who = p[here], live[here]
                    depth = np.zeros(len(here), np.float32)
                    last = 0.0
                    for far in (0.03, 0.08, 0.17, 0.34, 0.7, 1.4):
                        depth += density(q + SUN.astype(np.float32) * far, fine=far < 0.2) * (far - last) * THICK
                        last = far
                    # Light that has been thrown about a few times gets deeper in.
                    lit = 0.62 * np.exp(-depth) + 0.27 * np.exp(-depth * 0.32) + 0.11 * np.exp(-depth * 0.09)
                    edge = 1 - 0.55 * np.exp(-np.clip(-near[here] + 0.25, 0, 1) * 7.0)
                    above = density(q + np.array([0, 0.22, 0], np.float32), fine=False)
                    # What is in the shade still has a shape: it opens to the sky here and folds in there.
                    fold = density(q + np.array([0, 0.07, 0], np.float32))
                    back = density(q - SUN.astype(np.float32) * np.array([1, -1, 1], np.float32) * 0.11)
                    height = np.clip(q[:, 1] / 4.0, 0, 1)
                    shade = (np.array([0.135, 0.125, 0.205]) * (1 - height)[:, None] + np.array([0.15, 0.2, 0.31]) * height[:, None]) * ((1.3 - 0.45 * above) * (1.0 - 0.38 * fold) * (1.0 - 0.3 * back))[:, None]
                    glow = np.array([1.0, 0.8, 0.59]) * (lit * ahead[who] * edge * 1.3)[:, None] + shade
                    air = 1 - np.exp(-np.maximum(t[who] - 2.0, 0) * 0.052 * np.exp(-q[:, 1] * 0.22))
                    glow = glow * (1 - air)[:, None] + haze[who] * air[:, None]
                    step_through = np.exp(-much * THICK * go[here])
                    color[who] += (through[who] * (1 - step_through))[:, None] * glow
                    through[who] *= step_through
            t[live] += go
        color += through[:, None] * sky(d)
        # It is hazy right down at the edge of the sea, where the game's own clouds take over.
        low = np.exp(-el / np.radians(1.1))
        out.append(color * (1 - low) + horizon(d) * low)
    return rows[0], np.array(out, np.float32)


def sea(out, n=2048, size=3.2):
    """The tops of the clouds from above, a tile 3.2 km wide. Red is how much sun they get, green how open
    they lie to the sky, and blue how high they stand."""
    from scipy.spatial import cKDTree

    g = (np.arange(n) + 0.5) / n
    where = np.stack(np.meshgrid(g, g, indexing="ij"), -1).reshape(-1, 2)

    def rounds(count, seed, push):
        at = np.random.default_rng(seed).random((count, 2))
        around = np.concatenate([at + (i, j) for i in (-1, 0, 1) for j in (-1, 0, 1)])
        far = cKDTree(around).query(where + push, k=5, workers=-1)[0] * count ** 0.5
        # Neighbours run into each other instead of meeting in a crease.
        high = 1 - np.clip(far * 0.95, 0, 1) ** 2
        return (np.log(np.exp(high * 7).sum(1) / 5) / 7).reshape(n, n).astype(np.float32)

    from textures import noise

    push = np.stack([(noise(n, 2, 60, 71 + i, slope=1.5) - 0.5).ravel() * 0.05 for i in (0, 1)], 1)
    swell = noise(n, 1, 6, 70, slope=1.3)
    high = 0.36 * swell + 0.34 * rounds(46, 61, push) * (0.4 + swell) + 0.2 * rounds(260, 62, push) + 0.07 * rounds(1400, 63, push) + 0.018 * rounds(7000, 64, push) + 0.03 * noise(n, 8, 160, 73, slope=1.5)
    high = (high - high.min()) / (high.max() - high.min())
    high = gaussian_filter(high, 3.0, mode="wrap")
    tall = 0.24  # km from the lowest to the highest
    pixel = size / n
    # Rows are z and columns are x. Sunlight, softened by what it goes through.
    depth = np.zeros((n, n), np.float32)
    flat = np.hypot(SUN[0], SUN[2])
    for far in 0.012 * 1.32 ** np.arange(16):
        dx, dz = SUN[0] / flat * far / pixel, SUN[2] / flat * far / pixel
        there = map_coordinates(high, np.mgrid[0:n, 0:n].astype(np.float32) + np.array([dz, dx], np.float32)[:, None, None], order=1, mode="grid-wrap", prefilter=False)
        depth += np.clip((there - high) * tall - far * SUN[1] / flat, 0, 0.05) * 26
    gz, gx = (np.roll(high, -1, a) - np.roll(high, 1, a) for a in (0, 1))
    slope = tall / (2 * pixel)
    way = np.stack([-gx * slope, np.ones_like(gx), -gz * slope])
    way /= np.linalg.norm(way, axis=0)
    face = np.clip(np.tensordot(SUN, way, 1) * 0.72 + 0.28, 0, 1)
    light = face * (0.7 * np.exp(-depth) + 0.3 * np.exp(-depth * 0.25))
    light = gaussian_filter(light, 2.0, mode="wrap")
    light = light / np.percentile(light, 99.5)
    open_sky = np.clip(0.62 + sum((high - gaussian_filter(high, s, mode="wrap")) * k for s, k in ((6, 3.0), (24, 1.6), (80, 0.9))), 0, 1)
    save(np.dstack([np.clip(light, 0, 1), open_sky, high]), out / "cloud_sea.png")


def main(out):
    global GRID, BIG, SMALL
    sea(out)
    BIG, SMALL = 0.65 * bumps(128, 190, 1) + 0.35 * bumps(128, 1500, 2), 0.6 * bumps(128, 420, 3) + 0.4 * bumps(128, 3400, 4)
    GRID = heaps()
    rows = [list(range(i, min(i + 8, HIGH))) for i in range(0, HIGH, 8)]
    picture = np.zeros((HIGH, WIDE, 3), np.float32)
    with Pool(4) as pool:
        for first, part in pool.imap_unordered(march, rows):
            picture[first:first + len(part)] = part
    # Stored at 2/3 of its brightness, to leave room for what is brighter than white.
    c = np.clip(picture / 1.5, 0, 1)
    c = np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)
    Image.fromarray((c * 255 + 0.5).astype(np.uint8)).save(out / "cloud_sky.jpg", quality=93, subsampling=0)
    print("wrote cloud_sky")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
