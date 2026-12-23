"""Draws the sky over the outskirts: a clear dawn, with thin cloud high up that the sun lights from below. The game
only looks it up.

python dawn.py <out dir>
dawn.jpg is laid out like dusk.jpg, which dusk.py describes.
"""

import sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image

from dusk import HIGH, WIDE, col, fbm, mix, smooth

# As places/outskirts.rs has it.
SUN = np.array([0.36, 0.115, -0.93])
SUN /= np.linalg.norm(SUN)


def strip(rows):
    y0, y1 = rows
    v = (np.arange(y0, y1, dtype=np.float32) + 0.5) / HIGH
    lift = (1 - v) ** 2 * np.pi / 2
    turn = (np.arange(WIDE, dtype=np.float32) + 0.5) / WIDE * 2 * np.pi
    lift, turn = np.meshgrid(lift, turn, indexing="ij")
    d = np.stack([np.cos(lift) * np.sin(turn), np.sin(lift), -np.cos(lift) * np.cos(turn)], -1)
    height = d[..., 1]
    toward = np.clip(d @ SUN.astype(np.float32), 0, 1)
    flat = SUN * [1, 0, 1] / np.linalg.norm(SUN * [1, 0, 1])
    level = np.sin(turn) * flat[0] - np.cos(turn) * flat[2]
    near = np.clip(0.5 + 0.5 * level, 0, 1) ** 2.6
    pixel = 2 * np.pi / WIDE

    # Smoke-brown and gold along the horizon, rose over that, and a cold blue overhead.
    low = mix(col(0.40, 0.30, 0.31), col(1.75, 0.92, 0.42), near)
    mid = mix(col(0.24, 0.24, 0.33), col(0.95, 0.60, 0.44), near)
    high = mix(col(0.075, 0.125, 0.215), col(0.20, 0.26, 0.36), near)
    color = mix(low, mid, smooth(0.0, 0.16, height))
    color = mix(color, high, smooth(0.08, 0.46, height))
    color = mix(color, np.broadcast_to(col(0.04, 0.078, 0.155), color.shape), smooth(0.4, 1.0, height) * 0.8)
    color += col(1.0, 0.62, 0.28) * (toward ** 90 * 0.9 + toward ** 14 * 0.3)[..., None]

    up = np.maximum(height, 0.004)
    way = flat[[0, 2]].astype(np.float32)
    # Thin cloud in long combed streaks, and under it a broken field of small ones.
    for lies, size, cover, pull, amount, body in [(9000.0, 5200.0, 0.5, 4.5, 0.75, 0.25), (3000.0, 1500.0, 0.55, 1.5, 0.92, 0.75)]:
        x, z = d[..., 0] / up * lies / size, d[..., 2] / up * lies / size
        # The streaks run across the way to the sun.
        s, t = x * way[1] - z * way[0], x * way[0] + z * way[1]
        least = pixel * lies / size / up ** 1.5 * 0.5
        warp = fbm(s * 0.5 + 3, t * 0.5 + 8, 4, least)

        def thick(ps, pt):
            n = fbm(ps / pull + warp * 1.2 + lies, pt * 1.1 + warp * 1.5, 7, least)
            big = fbm(ps * 0.13 + 5, pt * 0.16 + lies * 0.01, 3, least * 0.2)
            return np.clip((n + (big - 0.46) * 1.3 - cover) / 0.24, 0, 1)

        here = thick(s, t)
        shade = np.zeros_like(here)
        for step in (0.08, 0.22, 0.5):
            shade += thick(s, t + step) * (0.5 + step)
        light = np.exp(-shade * 1.5 * body) * (1 - 0.35 * here * body)
        fire = mix(col(0.55, 0.36, 0.38), col(2.0, 1.05, 0.5), np.clip(near * 1.35, 0, 1))
        dark = mix(col(0.12, 0.125, 0.17), col(0.36, 0.22, 0.2), near)
        cloud = fire * light[..., None] + dark * (1 - 0.6 * light[..., None])
        cloud = mix(mix(low, mid, smooth(0.0, 0.1, height)), cloud, smooth(0.02, 0.16, height))
        color = mix(color, cloud, (1 - np.exp(-here * (1.2 + 2.0 * body))) * amount * smooth(0.02, 0.12, height))

    # Whatever burns in the city's outskirts has drawn smoke along the horizon.
    drift = fbm(np.cos(turn) * 4 + 60, height * 46 + np.sin(turn) * 4, 6, pixel * 5)
    veil = smooth(0.46, 0.72, drift) * smooth(0.0, 0.02, height) * smooth(0.13, 0.04, height)
    color = mix(color, low * 0.55, veil * 0.55)
    color = mix(color, low, smooth(0.022, 0.0, height) * 0.8)

    out = np.clip(color / 2, 0, 1)
    out = np.where(out <= 0.0031308, out * 12.92, 1.055 * out ** (1 / 2.4) - 0.055) * 255
    out += np.random.default_rng(y0).random(out.shape) - 0.5
    return np.clip(out + 0.5, 0, 255).astype(np.uint8)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    step = 32
    with Pool() as pool:
        rows = pool.map(strip, [(y, y + step) for y in range(0, HIGH, step)])
    Image.fromarray(np.concatenate(rows)).save(out / "dawn.jpg", quality=92, subsampling=0)
