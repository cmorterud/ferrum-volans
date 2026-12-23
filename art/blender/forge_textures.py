"""The picture that the star forge's fire is drawn from: the face of the star, the molten metal and
the flames are all this one, at different sizes and speeds.

python forge_textures.py <out dir>
Red is slow folds of heat, green is how far it is to the nearest crack in the crust, and blue is
fine grain. It repeats on every side.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

SIZE = 1024


def clouds(rng, slope, low=1.0, high=1e9):
    """Noise that repeats, with more of its strength in large shapes the steeper `slope` is."""
    f = np.fft.fftfreq(SIZE) * SIZE
    r = np.hypot(*np.meshgrid(f, f))
    weight = np.where((r >= low) & (r <= high), np.maximum(r, 1.0) ** -slope, 0.0)
    field = np.fft.ifft2(np.fft.fft2(rng.standard_normal((SIZE, SIZE))) * weight).real
    return level(field)


def level(field):
    """Spread evenly from 0 to 1, whatever it was."""
    flat = np.empty(field.size, np.float32)
    flat[np.argsort(field, axis=None)] = np.linspace(0, 1, field.size, dtype=np.float32)
    return flat.reshape(field.shape)


def pick(field, x, y):
    """What is at a place, between the points as well, and round the edge."""
    x, y = x % SIZE, y % SIZE
    x0, y0 = np.floor(x).astype(int) % SIZE, np.floor(y).astype(int) % SIZE
    fx, fy = x - np.floor(x), y - np.floor(y)
    x1, y1 = (x0 + 1) % SIZE, (y0 + 1) % SIZE
    top = field[y0, x0] * (1 - fx) + field[y0, x1] * fx
    return top * (1 - fy) + (field[y1, x0] * (1 - fx) + field[y1, x1] * fx) * fy


def cracks(rng, x, y, across):
    """How far from the nearest edge between cells of a crust."""
    jitter = rng.random((across, across, 2))
    p = np.stack([x, y]) / SIZE * across
    cell = np.floor(p).astype(int)
    one, two = np.full(x.shape, 9.0), np.full(x.shape, 9.0)
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            at = jitter[(cell[1] + dy) % across, (cell[0] + dx) % across]
            d = np.hypot(cell[0] + dx + at[..., 0] - p[0], cell[1] + dy + at[..., 1] - p[1])
            two = np.where(d < one, one, np.minimum(two, d))
            one = np.minimum(one, d)
    return two - one


def fire(rng):
    y, x = np.mgrid[0:SIZE, 0:SIZE].astype(np.float64)
    bend = [clouds(rng, 2.0) - 0.5 for _ in range(4)]
    # Folded twice, which draws it out into threads.
    x1, y1 = x + bend[0] * 190, y + bend[1] * 190
    fold = pick(clouds(rng, 1.75, 2), x1 + pick(bend[2], x1, y1) * 150, y1 + pick(bend[3], x1, y1) * 150)
    threads = 1 - np.abs(pick(clouds(rng, 1.6, 4), x1, y1) * 2 - 1)
    folds = level(fold * 0.62 + threads**2 * 0.38)
    crust = np.minimum(cracks(rng, x + bend[2] * 70, y + bend[3] * 70, 9), 1.6 * cracks(rng, x + bend[0] * 50, y + bend[1] * 50, 21))
    grain = level(clouds(rng, 0.9, 12, 200) * 0.7 + (1 - cracks(rng, x + bend[1] * 40, y + bend[0] * 40, 48)) * 0.5)
    return np.stack([folds, np.clip(crust * 2.4, 0, 1), grain], -1)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    Image.fromarray((fire(np.random.default_rng(4)) * 255 + 0.5).astype(np.uint8)).save(out / "fire.png", optimize=True)
