"""Draws the night side of the planet under the Halyard: one square of it that repeats, seen from orbit. Red is the light
of its cities, green how thick the clouds are, and blue is 1 on land.

python halyard_textures.py ../../crates/mech-assets/assets/textures
"""

import sys
from pathlib import Path

import numpy as np
from drift_textures import N, noise, step
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter, map_coordinates


def wrapped(draw, points, **how):
    """A line that goes on at the other side."""
    for dx in (-N, 0, N):
        for dy in (-N, 0, N):
            draw.line([(x + dx, y + dy) for x, y in points], **how)


def night(out):
    rng = np.random.default_rng(17)
    y, x = np.mgrid[0:N, 0:N].astype(np.float32)
    height = noise(31, 1.9, 2) + (noise(32, 1.3, 24) - 0.5) * 0.3
    land = step(height, 0.5, 0.515)
    # People live along the coasts and the rivers, and a few large cities have grown together.
    coast = np.exp(-((height - 0.53) / 0.035) ** 2) * land + 0.18 * land
    weight = (coast * (0.25 + noise(33, 1.2, 3) ** 3 * 6)).ravel()
    spots = rng.choice(N * N, 900, replace=False, p=weight / weight.sum())
    towns = [(int(s % N), int(s // N), float(rng.pareto(1.5) + 0.35)) for s in spots]
    towns.sort(key=lambda town: -town[2])
    roads = Image.new("L", (N, N))
    draw = ImageDraw.Draw(roads)
    for i, (ax, ay, size) in enumerate(towns[1:420], 1):
        near = sorted(towns[:i], key=lambda t: ((t[0] - ax + N / 2) % N - N / 2) ** 2 + ((t[1] - ay + N / 2) % N - N / 2) ** 2)[:2]
        for bx, by, _ in near:
            dx, dy = (bx - ax + N / 2) % N - N / 2, (by - ay + N / 2) % N - N / 2
            far = np.hypot(dx, dy)
            if far > 300:
                continue
            bend = rng.uniform(-0.12, 0.12)
            line = [(ax + dx * t - dy * bend * np.sin(t * np.pi), ay + dy * t + dx * bend * np.sin(t * np.pi)) for t in np.linspace(0, 1, 14)]
            wrapped(draw, line, fill=int(min(120, 40 + size * 30)), width=1)
    light = np.asarray(roads, np.float32) / 255 * 0.42 * (0.35 + 0.65 * land)
    grain = noise(34, 0.35, 90) * 2 - 0.55
    for cx, cy, size in towns:
        r = int(min(90, 5 + size * 9))
        a = np.arange(-2 * r, 2 * r + 1)
        rows, cols = (cy + a) % N, (cx + a) % N
        dy, dx = np.meshgrid(a, a, indexing="ij")
        far = np.hypot(dx, dy) / r
        turn = np.arctan2(dy, dx)
        arms = 1 + 0.55 * np.cos(turn * rng.integers(3, 7) + rng.uniform(0, 6))
        body = np.exp(-(far / 0.55) ** 1.4 * (1.6 - 0.5 * arms))
        light[np.ix_(rows, cols)] += body * np.clip(grain[np.ix_(rows, cols)], 0.05, 2) * min(1.6, 0.55 + size * 0.2)
    light *= 0.25 + 0.75 * land
    light = np.clip(light + gaussian_filter(light, 5, mode="wrap") * 0.3, 0, 1)
    # Clouds in long fronts.
    dx, dy = (noise(41, 2.1, 1, 60) - 0.5) * 420, (noise(42, 2.1, 1, 60) - 0.5) * 300
    pulled = lambda a: map_coordinates(a, [y + dy, x + dx], order=1, mode="grid-wrap")
    cloud = pulled(noise(43, 1.7, 2)) + (pulled(noise(44, 1.1, 24)) - 0.5) * 0.6 + (pulled(noise(45, 0.9, 120)) - 0.5) * 0.3
    cover = step(cloud, 0.5, 0.95)
    rgb = np.stack([np.sqrt(light), cover, land], -1)
    Image.fromarray((np.clip(rgb, 0, 1) * 255 + 0.5).astype(np.uint8)).save(out / "night.jpg", quality=88, subsampling=0)
    print("wrote night")


if __name__ == "__main__":
    night(Path(sys.argv[1]))
