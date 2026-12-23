"""Draws the sky over the tether, and its waves. The game only looks them up.

python dusk.py <out dir>
dusk.jpg is the upper half of the sky, all the way round: x is the bearing, from -z round to the right,
and y goes up from the horizon, finely at first: the height is the square of it. Brightness is halved to
leave room for what glows. The sun itself isn't in it, because the shader draws that sharper and brighter.
waves.png repeats: slopes in red and green, height in blue.
"""

import sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image

WIDE, HIGH = 4096, 1024
SUN = np.array([-0.32, 0.085, -1.0])
SUN /= np.linalg.norm(SUN)

rng = np.random.default_rng(12)
GRID = rng.random((512, 512)).astype(np.float32)


def noise(x, y):
    ix, iy = np.floor(x), np.floor(y)
    fx, fy = (x - ix).astype(np.float32), (y - iy).astype(np.float32)
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    a, b = ix.astype(np.int64) & 511, iy.astype(np.int64) & 511
    c, d = (a + 1) & 511, (b + 1) & 511
    return (GRID[b, a] * (1 - fx) + GRID[b, c] * fx) * (1 - fy) + (GRID[d, a] * (1 - fx) + GRID[d, c] * fx) * fy


def fbm(x, y, octaves, least=None):
    """`least` is the size of a pixel there: what is finer than it is left out."""
    total, amount = np.zeros(x.shape, np.float32), 0.5
    size = 1.0
    for _ in range(octaves):
        part = noise(x, y)
        if least is not None:
            keep = np.clip(1.6 - 2.2 * least / size, 0, 1)
            part = 0.5 + (part - 0.5) * keep
        total += amount * part
        x, y = x * 1.6 - y * 1.2 + 7.3, x * 1.2 + y * 1.6 + 3.1
        amount *= 0.5
        size *= 0.5
    return total


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, t):
    return a + (b - a) * t[..., None]


def col(*c):
    return np.array(c, np.float32)


def strip(rows):
    y0, y1 = rows
    v = (np.arange(y0, y1, dtype=np.float32) + 0.5) / HIGH
    # The picture's first row is its top.
    lift = (1 - v) ** 2 * np.pi / 2
    turn = (np.arange(WIDE, dtype=np.float32) + 0.5) / WIDE * 2 * np.pi
    lift, turn = np.meshgrid(lift, turn, indexing="ij")
    d = np.stack([np.cos(lift) * np.sin(turn), np.sin(lift), -np.cos(lift) * np.cos(turn)], -1)
    height = d[..., 1]
    toward = d @ SUN.astype(np.float32)
    flat = SUN * [1, 0, 1] / np.linalg.norm(SUN * [1, 0, 1])
    level = np.cos(lift) * 1e-9 + (np.sin(turn) * flat[0] - np.cos(turn) * flat[2])  # 1 at the sun's bearing
    near = np.clip(0.5 + 0.5 * level, 0, 1) ** 2.2

    # Clear air: fire at the horizon under the sun, rose over it, a dark band opposite, night overhead.
    low = mix(col(0.2, 0.15, 0.24), col(1.35, 0.50, 0.13), near)
    mid = mix(col(0.17, 0.14, 0.27), col(0.74, 0.31, 0.24), near)
    top = col(0.028, 0.042, 0.115)
    color = mix(low, mid, smooth(0.0, 0.2, height))
    color = mix(color, np.broadcast_to(top, color.shape), smooth(0.1, 0.72, height))
    color += col(1.0, 0.42, 0.12) * (np.clip(toward, 0, 1) ** 40 * 0.55 + np.clip(toward, 0, 1) ** 8 * 0.16)[..., None]

    # Stars, where it is dark enough.
    cell_x, cell_y = turn * np.cos(lift) * 260, lift * 260
    dice = GRID[np.floor(cell_y).astype(int) & 511, np.floor(cell_x + 1000).astype(int) & 511]
    off = np.hypot(cell_x % 1 - 0.5, cell_y % 1 - 0.5)
    star = (dice > 0.965) * smooth(0.36, 0.0, off) * (dice - 0.965) / 0.035
    color += (star * smooth(0.25, 0.75, height) * 0.9)[..., None] * col(0.9, 0.95, 1.1)
    # Another of the planet's works, already in full sun: a ring of harbours round the whole world.
    axis = np.array([0.80, 0.42, -0.42])
    axis /= np.linalg.norm(axis)
    from_ring = d @ axis.astype(np.float32)
    along = np.arctan2(d @ np.cross(axis, [0, 1, 0]).astype(np.float32), height)
    beads = 0.55 + 0.45 * (np.sin(along * 420) > 0.2) + 1.2 * (np.sin(along * 34) > 0.985)
    ring = np.exp(-(from_ring / 0.0016) ** 2) * beads + 0.14 * np.exp(-np.abs(from_ring) / 0.008)
    color += (ring * smooth(0.03, 0.3, height) * 0.75)[..., None] * col(1.0, 0.86, 0.72)

    # Two decks of cloud, thickest first seen from below, lit from under their far side by a sun that has
    # almost set: each place is brighter the less cloud there is between it and the sun.
    up = np.maximum(height, 0.0035)
    way = flat[[0, 2]].astype(np.float32)
    pixel = 2 * np.pi / WIDE
    for high, size, cover, squeeze, dark, amount in [(6400.0, 3000.0, 0.475, 1.9, 0.42, 0.75), (2300.0, 2500.0, 0.5, 1.35, 1.0, 1.0)]:
        x, z = d[..., 0] / up * high / size, d[..., 2] / up * high / size
        # A pixel near the horizon covers a long stretch of cloud.
        least = pixel * high / size / up ** 1.5 * 0.5
        warp = fbm(x * 0.7 + 4, z * 0.7 + high * 0.01, 4, least)

        def thick(px, pz):
            n = fbm(px + warp * 1.1, pz * squeeze + warp * 0.9 + high, 8, least)
            big = fbm(px * 0.21 + 9, pz * 0.21 + high * 0.02, 3, least * 0.2)
            return np.clip((n + (big - 0.44) * 0.75 - cover) / 0.2, 0, 1)

        here = thick(x, z)
        shade = np.zeros_like(here)
        for step in (0.05, 0.13, 0.27, 0.5):
            shade += thick(x + way[0] * step, z + way[1] * step) * (0.5 + step)
        light = np.exp(-shade * 1.55) * (1 - 0.55 * here)
        fire = mix(col(0.34, 0.17, 0.24), col(2.0, 0.74, 0.21), np.clip(near * 1.25, 0, 1))
        cloud = fire * light[..., None] * 1.4 + mix(col(0.062, 0.055, 0.105), col(0.15, 0.075, 0.115), near) * (1.35 - 0.5 * dark * here[..., None])
        # The furthest of it fades into the air.
        cloud = mix(low * 0.9, cloud, smooth(0.0, 0.07, height))
        cover_it = (1 - np.exp(-here * 3.4)) * amount * smooth(0.0015, 0.03, height)
        color = mix(color, cloud, cover_it)

    # A squall on the horizon, to the right, with rain under it.
    bearing = (turn + np.pi) % (2 * np.pi) - np.pi
    storm = np.exp(-(((bearing - 0.92) / 0.27) ** 2) * 1.0)
    anvil = smooth(0.42, 0.12, height - 0.2 * fbm(bearing * 7 + 40, height * 6 + 5, 6))
    rain = 0.55 + 0.45 * fbm(bearing * 90 + height * 60, height * 3 + 2, 4)
    bulge = fbm(bearing * 16 + 3, height * 22, 7)
    body = mix(np.broadcast_to(col(0.05, 0.05, 0.09), color.shape), np.broadcast_to(col(0.34, 0.19, 0.2), color.shape), np.clip((bulge - 0.36) * 2.2, 0, 1) * smooth(0.05, 0.2, height))
    body *= (rain * smooth(0.12, 0.0, height) + smooth(0.0, 0.12, height))[..., None]
    color = mix(color, body, np.clip(storm * anvil * 1.25, 0, 0.93))
    # Haze where the water ends.
    color = mix(color, low * 0.86, smooth(0.035, 0.0, height) * 0.7)

    # Grain finer than the steps of a picture hides them.
    out = np.clip(color / 2, 0, 1)
    out = np.where(out <= 0.0031308, out * 12.92, 1.055 * out ** (1 / 2.4) - 0.055) * 255
    out += np.random.default_rng(y0).random(out.shape) - 0.5
    return np.clip(out + 0.5, 0, 255).astype(np.uint8)


def waves(size=512):
    """Wind waves out of random ones, by their lengths, in a tile that repeats."""
    k = np.fft.fftfreq(size) * size
    kx, ky = np.meshgrid(k, k)
    r = np.hypot(kx, ky)
    r[0, 0] = 1
    along = (kx * 0.86 + ky * 0.5) / r
    power = r ** -1.9 * np.exp(-((4.5 / r) ** 2)) * np.exp(-((r / 110) ** 2)) * (0.25 + 0.75 * along ** 2)
    dice = np.random.default_rng(5)
    wave = power * np.exp(2j * np.pi * dice.random((size, size)))
    wave[0, 0] = 0
    height = np.fft.ifft2(wave).real
    # Crests are sharper than troughs.
    height = height / height.std()
    height = height + 0.16 * height ** 2
    dx = (np.roll(height, -1, 1) - np.roll(height, 1, 1)) / 2
    dy = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) / 2
    scale = 3.2 * max(dx.std(), dy.std())
    part = lambda a: np.clip(127.5 + 127.5 * a, 0, 255).astype(np.uint8)
    return np.stack([part(dx / scale), part(dy / scale), part((height - height.mean()) / 3.4)], -1)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    step = 32
    with Pool() as pool:
        rows = pool.map(strip, [(y, y + step) for y in range(0, HIGH, step)])
    Image.fromarray(np.concatenate(rows)).save(out / "dusk.jpg", quality=93, subsampling=0)
    Image.fromarray(waves()).save(out / "waves.png")
