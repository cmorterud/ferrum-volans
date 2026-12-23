"""Draws the sky over the cape: a storm that breaks open where the sun comes up. The game only looks it up.

python storm.py <out dir>
storm.jpg is laid out like dusk.jpg, which dusk.py describes, with the same waves.
"""

import sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image

from dusk import HIGH, WIDE, col, fbm, mix, smooth

# As places/cape.rs has it.
SUN = np.array([-0.88, 0.075, -0.47])
SUN /= np.linalg.norm(SUN)


def towers(bearing, height, least):
    """A wall of cloud behind the coast, higher than the mountains: how solid it is, and how it bulges."""
    solid, bulge = np.zeros_like(height), np.zeros_like(height)
    for at, wide, top, seed in [(-0.25, 0.42, 0.30, 3), (0.5, 0.5, 0.46, 17), (1.35, 0.4, 0.25, 29), (-1.0, 0.35, 0.17, 41), (2.6, 0.7, 0.2, 53)]:
        off = (bearing - at + np.pi) % (2 * np.pi) - np.pi
        lumps = fbm(off * 7 + seed, height * 9 + seed, 7, least * 7)
        small = fbm(off * 19 + seed, height * 24, 6, least * 19)
        edge = top * np.exp(-((off / wide) ** 2)) * (0.62 + 0.8 * lumps) + 0.05 * (small - 0.5)
        here = smooth(-0.004, 0.02, edge - height)
        bulge = np.where(here > solid, lumps * 0.6 + small * 0.4, bulge)
        solid = np.maximum(solid, here)
    return solid, bulge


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
    near = np.clip(0.5 + 0.5 * level, 0, 1) ** 4
    bearing = (turn + np.pi) % (2 * np.pi) - np.pi
    pixel = 2 * np.pi / WIDE

    # A slit of clear air along the horizon, and the storm's lid over it.
    low = mix(col(0.23, 0.33, 0.37), col(1.7, 1.15, 0.62), near)
    mid = mix(col(0.12, 0.18, 0.215), col(0.72, 0.62, 0.5), near)
    top = col(0.045, 0.068, 0.092)
    color = mix(low, mid, smooth(0.0, 0.14, height))
    color = mix(color, np.broadcast_to(top, color.shape), smooth(0.06, 0.5, height))
    color += col(1.0, 0.7, 0.36) * (toward ** 60 * 0.8 + toward ** 10 * 0.22)[..., None]

    # The wall of cloud, bright on the side of the sun.
    solid, bulge = towers(bearing, height, pixel)
    beside, _ = towers(bearing - 0.035 * np.sign(bearing - np.arctan2(flat[0], -flat[2])), height + 0.012, pixel)
    lit = np.clip((bulge - 0.4) * 2.6, 0, 1) * (1.15 - 0.75 * beside)
    wall = mix(np.broadcast_to(col(0.062, 0.088, 0.112), color.shape), mix(col(0.3, 0.36, 0.39), col(1.25, 0.88, 0.58), np.clip(near * 1.5, 0, 1)), lit)
    wall = mix(low * 0.8, wall, smooth(0.0, 0.11, height) * 0.9)
    color = mix(color, wall, solid * 0.94)

    # The lid: torn cloud low overhead, lit from under its far side.
    up = np.maximum(height, 0.0035)
    way = flat[[0, 2]].astype(np.float32)
    for high, size, cover, squeeze, dark, amount in [(5200.0, 3600.0, 0.40, 1.7, 0.7, 0.85), (1500.0, 2300.0, 0.47, 1.25, 1.0, 0.96)]:
        x, z = d[..., 0] / up * high / size, d[..., 2] / up * high / size
        least = pixel * high / size / up ** 1.5 * 0.5
        warp = fbm(x * 0.8 + 4, z * 0.8 + high * 0.01, 4, least)

        def thick(px, pz):
            n = fbm(px + warp * 1.3, pz * squeeze + warp * 1.1 + high, 8, least)
            big = fbm(px * 0.23 + 9, pz * 0.23 + high * 0.02, 3, least * 0.2)
            return np.clip((n + (big - 0.44) * 0.8 - cover) / 0.22, 0, 1)

        here = thick(x, z)
        shade = np.zeros_like(here)
        for step in (0.05, 0.14, 0.3, 0.55):
            shade += thick(x + way[0] * step, z + way[1] * step) * (0.5 + step)
        light = np.exp(-shade * 1.4) * (1 - 0.5 * here)
        fire = mix(col(0.2, 0.27, 0.3), col(1.9, 1.2, 0.62), np.clip(near * 1.3, 0, 1))
        cloud = fire * light[..., None] * 1.25 + mix(col(0.05, 0.073, 0.094), col(0.17, 0.15, 0.14), near) * (1.4 - 0.55 * dark * here[..., None])
        cloud = mix(low * 0.75, cloud, smooth(0.0, 0.09, height))
        color = mix(color, cloud, (1 - np.exp(-here * 3.4)) * amount * smooth(0.05, 0.2, height) * (1 - 0.85 * solid * smooth(0.4, 0.15, height)))

    # Rain under it, in slanted curtains.
    for at, wide, seed in [(0.95, 0.2, 5), (-0.62, 0.11, 11), (2.2, 0.35, 23), (-2.5, 0.3, 31)]:
        off = (bearing - at - height * 0.35 + np.pi) % (2 * np.pi) - np.pi
        streak = 0.55 + 0.45 * fbm(off * 80 + seed, height * 2 + 2, 4)
        rain = np.exp(-((off / wide) ** 2)) * smooth(0.26, 0.05, height) * streak
        color = mix(color, np.broadcast_to(col(0.085, 0.12, 0.145), color.shape), rain * 0.8)
    color = mix(color, low * 0.82, smooth(0.028, 0.0, height) * 0.75)

    out = np.clip(color / 2, 0, 1)
    out = np.where(out <= 0.0031308, out * 12.92, 1.055 * out ** (1 / 2.4) - 0.055) * 255
    out += np.random.default_rng(y0).random(out.shape) - 0.5
    return np.clip(out + 0.5, 0, 255).astype(np.uint8)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    step = 32
    with Pool() as pool:
        rows = pool.map(strip, [(y, y + step) for y in range(0, HIGH, step)])
    Image.fromarray(np.concatenate(rows)).save(out / "storm.jpg", quality=92, subsampling=0)
