"""Draws what the falling fortress falls into: one square of clouds that repeats, seen from above.

Red is how much of the ground they hide, green how the sun lights them, and blue a grain that is drawn
out one way, for whatever burns.

python gravamen_textures.py ../../crates/mech-assets/assets/textures
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import map_coordinates

from drift_textures import N, noise, step


def grain():
    """Threads along y, as noise that varies far slower that way."""
    rng = np.random.default_rng(5)
    f = np.hypot(np.fft.fftfreq(N)[:, None] * N * 7, np.fft.rfftfreq(N)[None] * N)
    keep = np.where((f >= 3) & (f <= 700), np.maximum(f, 1.0) ** -1.05, 0)
    a = np.fft.irfft2(np.fft.rfft2(rng.standard_normal((N, N), dtype=np.float32)) * keep, s=(N, N))
    return step(a / a.std(), -1.4, 2.2)


def descent(out):
    y, x = np.mgrid[0:N, 0:N].astype(np.float32)
    dx, dy = (noise(43, 2.1, 1, 50) - 0.5) * 520, (noise(44, 2.1, 1, 50) - 0.5) * 300
    rng = np.random.default_rng(29)
    eyes = np.zeros((N, N), np.float32)
    # One great storm in the middle, where the ship is headed, and a few more round it.
    storms = [(0.5, 0.44, 250, 5.4)] + [(rng.random(), rng.random(), rng.uniform(60, 130), rng.uniform(3.5, 5.5)) for _ in range(5)]
    for cx, cy, size, turn in storms:
        rx, ry = (x - cx * N + N / 2) % N - N / 2, (y - cy * N + N / 2) % N - N / 2
        far = np.hypot(rx, ry) / size
        a = turn * np.exp(-far * 1.4)
        dx += rx * np.cos(a) - ry * np.sin(a) - rx
        dy += rx * np.sin(a) + ry * np.cos(a) - ry
        eyes += np.exp(-far**2 * 1.1) - 1.6 * np.exp(-((far / 0.1) ** 2))
    pulled = lambda a: map_coordinates(a, [y + dy, x + dx], order=1, mode="grid-wrap")
    broad, fine, wisps = pulled(noise(51, 1.75, 2)), pulled(noise(52, 1.2, 18)), pulled(noise(53, 0.95, 110))
    cloud = broad * 1.0 + (fine - 0.5) * 0.6 + (wisps - 0.5) * 0.32 + np.clip(eyes, -1, 1) * 0.22
    cover = step(cloud, 0.52, 0.88)
    light = np.clip(0.62 + (np.roll(cloud, 3, 1) - np.roll(cloud, -3, 1)) * 1.6 + (np.roll(cloud, 2, 0) - np.roll(cloud, -2, 0)) * 0.8, 0, 1)
    whole = np.stack([cover, light, grain()], -1)
    Image.fromarray((np.clip(whole, 0, 1) * 255 + 0.5).astype(np.uint8)).save(out / "descent.jpg", quality=78, subsampling=0)
    print("wrote descent")


if __name__ == "__main__":
    descent(Path(sys.argv[1]))
