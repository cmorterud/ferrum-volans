"""Draws what the burning ship's fire and smoke are made of: one square that repeats.

Red is tongues of flame, drawn out upward and pulled about, green the finer licks between them, and blue
the billows of smoke.

python candlemas_textures.py ../../crates/mech-assets/assets/textures
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import map_coordinates

from drift_textures import N, noise, step


def drawn_out(seed, slope, low, high, long):
    """Noise that varies `long` times slower upward than across."""
    rng = np.random.default_rng(seed)
    f = np.hypot(np.fft.fftfreq(N)[:, None] * N * long, np.fft.rfftfreq(N)[None] * N)
    keep = np.where((f >= low) & (f <= high), np.maximum(f, 1.0) ** -slope, 0)
    a = np.fft.irfft2(np.fft.rfft2(rng.standard_normal((N, N), dtype=np.float32)) * keep, s=(N, N))
    return a / a.std()


def blaze(out):
    y, x = np.mgrid[0:N, 0:N].astype(np.float32)
    dx, dy = (noise(61, 1.9, 2, 40) - 0.5) * 420, (noise(62, 1.9, 2, 40) - 0.5) * 420
    pulled = lambda a, share: map_coordinates(a, [y + dy * share, x + dx * share], order=1, mode="grid-wrap")
    # Bright ridges with dark gaps, which is what tells a flame from a cloud.
    ridge = lambda a: 1 - np.abs(np.clip(a / 2.1, -1, 1))
    tongues = pulled(ridge(drawn_out(63, 1.55, 3, 260, 2.2)), 1.0) ** 1.5
    licks = pulled(ridge(drawn_out(64, 1.3, 9, 500, 1.8)), 0.7) ** 1.7
    smoke = pulled(noise(65, 1.45, 3), 1.2)
    billows = step(smoke + (pulled(noise(66, 1.0, 30), 1.0) - 0.5) * 0.35, 0.22, 0.82)
    whole = np.stack([step(tongues, 0.12, 0.98), step(licks, 0.1, 0.98), billows], -1)
    image = Image.fromarray((np.clip(whole, 0, 1) * 255 + 0.5).astype(np.uint8)).resize((1024, 1024), Image.BOX)
    image.save(out / "blaze.jpg", quality=86, subsampling=0)
    print("wrote blaze")


if __name__ == "__main__":
    blaze(Path(sys.argv[1]))
