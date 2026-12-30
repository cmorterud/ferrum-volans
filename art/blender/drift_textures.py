"""Draws the green planet under the field of wrecks: one square of it that repeats, seen from low orbit.

python drift_textures.py ../../crates/mech-assets/assets/textures
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import map_coordinates

N = 2048


def noise(seed, slope, low=1.0, high=N):
    """Repeating noise from 0 to 1 whose waves get weaker by `slope`, between two numbers of waves a side."""
    rng = np.random.default_rng(seed)
    f = np.hypot(np.fft.fftfreq(N)[:, None] * N, np.fft.rfftfreq(N)[None] * N)
    spectrum = np.fft.rfft2(rng.standard_normal((N, N), dtype=np.float32))
    keep = np.where((f >= low) & (f <= high), np.maximum(f, 1.0) ** -slope, 0)
    a = np.fft.irfft2(spectrum * keep, s=(N, N)).astype(np.float32)
    a = (a - a.mean()) / a.std()
    return np.clip(a * 0.2 + 0.5, 0, 1)


def step(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def verdant(out):
    y, x = np.mgrid[0:N, 0:N].astype(np.float32)
    # Winds carry the clouds along, and storms wind them up.
    dx, dy = (noise(3, 2.1, 1, 60) - 0.5) * 420, (noise(4, 2.1, 1, 60) - 0.5) * 260
    rng = np.random.default_rng(9)
    eyes = np.zeros((N, N), np.float32)
    for _ in range(9):
        cx, cy, size, turn = rng.random() * N, rng.random() * N, rng.uniform(70, 230), rng.choice([-1, 1]) * rng.uniform(3.5, 6.0)
        rx, ry = (x - cx + N / 2) % N - N / 2, (y - cy + N / 2) % N - N / 2
        far = np.hypot(rx, ry) / size
        a = turn * np.exp(-far * 1.5)
        dx += rx * np.cos(a) - ry * np.sin(a) - rx
        dy += rx * np.sin(a) + ry * np.cos(a) - ry
        eyes += np.exp(-far**2 * 1.2) - 1.5 * np.exp(-((far / 0.09) ** 2))
    pulled = lambda a: map_coordinates(a, [y + dy, x + dx], order=1, mode="grid-wrap")
    broad, fine, wisps = pulled(noise(11, 1.7, 2)), pulled(noise(12, 1.15, 20)), pulled(noise(13, 0.9, 120))
    cloud = broad * 0.95 + (fine - 0.5) * 0.55 + (wisps - 0.5) * 0.3 + np.clip(eyes, -1, 1) * 0.2
    cover = step(cloud, 0.5, 0.86)
    # Its seas are teal, and shallow over great green banks.
    banks = noise(21, 1.9, 2) + (noise(22, 1.2, 30) - 0.5) * 0.35
    deep, shoal, green = (np.array(c, np.float32) for c in ((0.006, 0.05, 0.062), (0.02, 0.17, 0.15), (0.045, 0.13, 0.05)))
    a, b = step(banks, 0.42, 0.56)[..., None], step(banks, 0.56, 0.66)[..., None]
    ground = (deep * (1 - a) + shoal * a) * (1 - b) + green * b * (0.7 + 0.6 * noise(23, 0.8, 60))[..., None]
    # The clouds' thicker parts stand up, and throw a shade to one side.
    light = np.clip(1 + (np.roll(cloud, 3, 1) - np.roll(cloud, -3, 1)) * 1.3, 0.6, 1.3)
    shade = 1 - 0.55 * np.roll(cover, (5, 9), (0, 1))
    white = np.array([0.8, 0.86, 0.8], np.float32) * light[..., None]
    color = ground * shade[..., None] * (1 - cover[..., None]) + white * cover[..., None]
    srgb = np.where(color < 0.0031308, color * 12.92, 1.055 * np.clip(color, 1e-6, 1) ** (1 / 2.4) - 0.055)
    Image.fromarray((np.clip(srgb, 0, 1) * 255 + 0.5).astype(np.uint8)).save(out / "verdant.jpg", quality=86)
    print("wrote verdant")


if __name__ == "__main__":
    verdant(Path(sys.argv[1]))
