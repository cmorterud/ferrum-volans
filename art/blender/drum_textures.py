"""Paints what the drum city needs: glass, stone, streets, lawns, distant walls, and the land that
curves up overhead.

python drum_textures.py <out dir>
"""

import random
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

import drum_land as land
from textures import noise, normal_map, orm, save, step


def glass(out, n=1024):
    """Curtain wall, 32 m to the tile: eight storeys of 4 m, and eight panes to each."""
    rng = np.random.default_rng(301)
    c = n // 8
    yy, xx = np.mgrid[0:c, 0:c].astype(np.float32) / c
    frame = np.maximum.reduce([1 - step(xx, 0.012, 0.03), step(xx, 0.97, 0.988), 1 - step(yy, 0.02, 0.05), step(yy, 0.95, 0.98)])
    bar = np.exp(-(((yy - 0.72) / 0.009) ** 2) * 2) * 0.9
    frame = np.clip(np.maximum(frame, bar), 0, 1)
    color, rough, metal = np.zeros((n, n, 3), np.float32), np.zeros((n, n), np.float32), np.zeros((n, n), np.float32)
    glow, high = np.zeros((n, n, 3), np.float32), np.zeros((n, n), np.float32)
    smudge = noise(n, 2, 30, 302)
    for r in range(8):
        lit = rng.random() < 0.4
        for q in range(8):
            at = np.s_[r * c:(r + 1) * c, q * c:(q + 1) * c]
            tone = rng.uniform(0.7, 1.15)
            pane = np.array([0.15, 0.23, 0.27], np.float32) * tone
            # Blinds, let down to different heights, and what stands behind the glass.
            down = rng.choice([0, 0, 0.18, 0.34, 0.6, 0.95], p=[0.3, 0.12, 0.2, 0.18, 0.12, 0.08])
            blind = 1 - step(yy, down, down + 0.02) if down else np.zeros_like(yy)
            slats = 0.85 + 0.15 * np.sign(np.sin(yy * c * 1.1))
            dark = step(yy, 0.55, 0.9) * 0.35 * rng.random()
            inside = pane * (1 - dark)[..., None]
            inside = inside * (1 - blind[..., None]) + np.array([0.50, 0.50, 0.46], np.float32) * (blind * slats)[..., None]
            color[at] = inside * (1 - frame[..., None]) + np.array([0.42, 0.44, 0.46], np.float32) * frame[..., None]
            rough[at] = (0.07 + 0.22 * blind) * (1 - frame) + 0.42 * frame
            metal[at] = (0.85 * (1 - 0.8 * blind)) * (1 - frame) + 0.7 * frame
            # No pane sits quite straight, which breaks up what the wall reflects.
            tx, ty = rng.normal(0, 0.0085, 2)
            high[at] = (tx * xx + ty * yy) * c * (1 - frame) + frame * 0.5
            if lit and rng.random() < 0.55:
                warm = np.array([(1, 0.72, 0.42), (1, 0.86, 0.66)][rng.integers(2)], np.float32)
                glow[at] = warm * ((1 - frame) * (1 - 0.7 * blind) * rng.uniform(0.25, 0.8) * (1 - 0.5 * yy))[..., None]
    rough = np.clip(rough + 0.1 * (smudge - 0.5), 0.04, 1)
    save(color * (0.92 + 0.16 * smudge)[..., None], out / "glass_color.png")
    save(orm(rough, metal), out / "glass_orm.png")
    save(normal_map(high, 0.5), out / "glass_normal.png")
    save(np.asarray(Image.fromarray((glow * 255).astype(np.uint8)).resize((512, 512), Image.LANCZOS)) / 255.0, out / "glass_glow.png")


def stone(out, n=1024):
    """Pale stone in slabs of 4 by 2 m, 16 m to the tile, with rain marks down it."""
    rng = np.random.default_rng(311)
    big, mid, fine = noise(n, 1, 6, 312), noise(n, 6, 60, 313), noise(n, 60, 450, 314, slope=0.4)
    runs = noise(n, 3, 110, 315, stretch=(1, 0.05))
    y, x = np.mgrid[0:n, 0:n].astype(np.float32)
    rows, h, w = 8, n / 8, n / 4
    row = np.floor(y / h).astype(int)
    sx = (x + (row % 2) * w / 2) % n
    col = np.floor(sx / w).astype(int)
    tone = rng.random((rows, 4))[row, col].astype(np.float32)
    edge = np.minimum(np.minimum(y % h, h - y % h), np.minimum(sx % w, w - sx % w))
    joint = 1 - step(edge, 0.8, 2.6)
    color = 0.60 + 0.09 * (tone - 0.5) + 0.10 * (big - 0.5) + 0.09 * (mid - 0.5) + 0.06 * (fine - 0.5) - 0.16 * step(runs, 0.6, 0.85) * step(big, 0.35, 0.65)
    color = color * (1 - 0.5 * joint)
    warm = np.array([1.0, 0.975, 0.93], np.float32) + (tone[..., None] - 0.5) * np.array([0.04, 0.0, -0.05], np.float32)
    save(color[..., None] * warm, out / "stone_color.png")
    save(orm(np.clip(0.78 + 0.2 * (mid - 0.5) + 0.1 * (fine - 0.5), 0, 1), np.zeros_like(mid)), out / "stone_orm.png")
    save(normal_map(-2.2 * joint + 0.5 * mid + 0.5 * fine + 0.5 * tone, 1.2), out / "stone_normal.png")


def road(out, n=1024):
    """A street 45 m wide and 45 m of its length: three lanes each way."""
    big, mid, fine = noise(n, 1, 8, 321), noise(n, 8, 80, 322), noise(n, 80, 500, 323, slope=0.3)
    m = n / 45.0
    y, x = np.mgrid[0:n, 0:n].astype(np.float32) / m
    tar = 0.105 + 0.03 * (big - 0.5) + 0.035 * (mid - 0.5) + 0.05 * (fine - 0.5)
    # Tyres polish two tracks in every lane.
    for lane in (4.4, 10.4, 16.4, 28.6, 34.6, 40.6):
        for side in (-1.0, 1.0):
            tar -= 0.017 * np.exp(-(((x - lane - side) / 0.5) ** 2))
    rng = np.random.default_rng(324)
    for _ in range(9):
        px, py, pw, ph = rng.uniform(1, 38), rng.uniform(0, 36), rng.uniform(2, 6), rng.uniform(3, 9)
        inside = step(x, px, px + 0.1) * (1 - step(x, px + pw, px + pw + 0.1)) * step(y, py, py + 0.1) * (1 - step(y, py + ph, py + ph + 0.1))
        tar += inside * rng.uniform(-0.03, 0.025)
    color = np.repeat(tar[..., None], 3, 2) * np.array([1.0, 1.0, 1.03], np.float32)

    def line(at, wide, dash=None):
        a = (1 - step(np.abs(x - at), wide / 2, wide / 2 + 0.06))
        if dash:
            a = a * (1 - step(np.abs((y + 1.1) % 9.0 - 2.2), 2.1, 2.2))
        return a * (0.55 + 0.45 * step(mid * 0.6 + fine * 0.4, 0.3, 0.5))
    white = np.maximum.reduce([line(1.3, 0.3), line(43.7, 0.3), line(7.4, 0.24, 1), line(13.4, 0.24, 1), line(31.6, 0.24, 1), line(37.6, 0.24, 1)])
    amber = np.maximum(line(21.9, 0.25), line(23.1, 0.25))
    color = color * (1 - white[..., None]) + 0.62 * white[..., None]
    color = color * (1 - amber[..., None]) + np.array([0.66, 0.42, 0.08], np.float32) * amber[..., None]
    save(color, out / "road_color.png")


def lawn(out, n=512):
    """Grass, 16 m to the tile."""
    big, mid, fine = noise(n, 1, 6, 331), noise(n, 6, 50, 332), noise(n, 50, 250, 333, slope=0.2)
    t = np.clip(0.5 + 0.9 * (big - 0.5) + 0.8 * (mid - 0.5) + 1.0 * (fine - 0.5), 0, 1)[..., None]
    a, b = np.array([0.22, 0.31, 0.11], np.float32), np.array([0.45, 0.50, 0.23], np.float32)
    save(a + (b - a) * t, out / "lawn_color.png")


def facade(out, n=1024):
    """Walls of distant buildings, 64 m to the tile: storeys of 4 m with windows in them."""
    rng = np.random.default_rng(341)
    color, rough, metal = np.zeros((n, n, 3), np.float32), np.zeros((n, n), np.float32), np.zeros((n, n), np.float32)
    c = n // 16
    yy, xx = np.mgrid[0:c, 0:c].astype(np.float32) / c
    window = step(yy, 0.2, 0.24) * (1 - step(yy, 0.80, 0.84)) * step(xx, 0.10, 0.14) * (1 - step(xx, 0.86, 0.90))
    stain = noise(n, 2, 40, 342, stretch=(1, 0.2))
    for r in range(16):
        for q in range(16):
            at = np.s_[r * c:(r + 1) * c, q * c:(q + 1) * c]
            pane = np.array([0.10, 0.15, 0.185], np.float32) * rng.uniform(0.6, 1.5)
            if rng.random() < 0.2:
                pane = np.array([0.42, 0.41, 0.36], np.float32) * rng.uniform(0.7, 1)
            color[at] = np.array([0.56, 0.545, 0.51], np.float32) * (1 - window[..., None]) + pane * window[..., None]
            rough[at], metal[at] = 0.85 - 0.7 * window, 0.7 * window
    save(color * (0.86 + 0.28 * stain)[..., None], out / "facade_color.png")
    save(orm(rough, metal), out / "facade_orm.png")


def noises(h, w, lo, hi, seed, slope=1.0):
    """Repeating noise over the unrolled land. lo and hi are lengths in metres."""
    rng = np.random.default_rng(seed)
    f = np.fft.rfft2(rng.standard_normal((h, w)).astype(np.float32))
    y = np.fft.fftfreq(h, 1 / h)[:, None] / land.REPEAT
    x = np.fft.rfftfreq(w, 1 / w)[None, :] / (2 * np.pi * land.R)
    r = np.hypot(x, y)
    a = np.fft.irfft2(f * np.where((r >= 1 / hi) & (r <= 1 / lo), np.maximum(r, 1e-6) ** -slope, 0), (h, w))
    return np.clip((a - a.mean()) / a.std() * 0.22 + 0.5, 0, 1).astype(np.float32)


def ground(out, w=4096, h=2048):
    """The land, unrolled: once round the drum across, 11 km of its length down."""
    from place_textures import cells
    mx, my = 2 * np.pi * land.R / w, land.REPEAT / h
    turn = ((np.arange(w) + 0.5) / w - 0.5) * 2 * np.pi
    around = turn * land.R
    z = ((np.arange(h) + 0.5) / h - 0.5) * land.REPEAT
    U, Z = np.meshgrid(around.astype(np.float32), z.astype(np.float32))
    big, mid = noises(h, w, 900, 9000, 351, 1.3), noises(h, w, 160, 1200, 352)
    small, fine = noises(h, w, 40, 200, 353), noises(h, w, 10, 45, 354, 0.4)
    # Fields between hedges, each with a crop of its own.
    edge, own = cells(2048, 900, 355)
    edge = np.asarray(Image.fromarray(edge).resize((w, h), Image.BILINEAR))
    own = np.asarray(Image.fromarray(own).resize((w, h), Image.NEAREST))
    crops = np.array([(0.33, 0.36, 0.15), (0.42, 0.40, 0.20), (0.26, 0.33, 0.13), (0.50, 0.45, 0.26), (0.30, 0.38, 0.19), (0.37, 0.32, 0.20)], np.float32)
    color = crops[(own * 5.99).astype(int)] * (0.85 + 0.3 * small)[..., None]
    rows = 0.94 + 0.12 * (np.sin((U * np.cos(own * 40) + Z * np.sin(own * 40)) * 0.21) > 0)
    color *= (rows * (0.62 + 0.38 * step(edge, 0.0012, 0.0035)))[..., None]
    woods = step(mid * 0.7 + small * 0.3, 0.53, 0.58)
    color = color * (1 - woods[..., None]) + (np.array([0.10, 0.17, 0.075], np.float32) * (0.55 + 0.9 * fine)[..., None]) * woods[..., None]

    # Towns, on the same grid of streets as the city under the arena.
    here = np.exp(-((np.maximum(np.abs(U) - 1500, 0) / 900) ** 2)) * np.exp(-((np.maximum(np.abs(Z) - 2300, 0) / 900) ** 2))
    town = step(np.maximum(here * 1.3, step(big, 0.62, 0.7) * 0.9) + 0.35 * (mid - 0.5), 0.45, 0.55)
    # Beyond the flat strip the lots are measured along the curve.
    first = land.FIRST * land.R
    flat = np.abs(U) < first
    u = np.where(flat, np.tan(U / land.R) * land.AXIS, np.sign(U) * (land.FLAT + np.abs(U) - first))
    lx, lz = (np.abs(u) + 30.0) % land.PITCH, (np.abs(Z) + 30.0) % land.PITCH
    cx = np.minimum(lx, land.PITCH - lx)
    cz = np.minimum(lz, land.PITCH - lz)
    # Both avenues are wider than the streets.
    lot = (1 - step(cx, 46, 50)) * (1 - step(cz, 46, 50)) * (np.abs(u) > 58) * (np.abs(Z) > 58)
    iu, iz = np.floor((np.abs(u) + 30.0) / land.PITCH + 0.5).astype(int), np.floor((np.abs(Z) + 30.0) / land.PITCH + 0.5).astype(int)
    key = (iu * 73856093 ^ iz * 19349663 ^ (u > 0) * 83492791 ^ (Z > 0) * 2971215073) & 0x7FFFFFFF
    pick = ((key * 1103515245 + 12345) >> 8) % 1000 / 1000.0
    quarter = ((key * 69069 + 7 + (lx > 67.5) * 5 + ((np.abs(u) + 30.0) % 67.5 > 33) * 3 + ((np.abs(Z) + 30.0) % 67.5 > 33) * 17) * 48271 >> 9) % 1000 / 1000.0
    roofs = np.array([(0.56, 0.54, 0.50), (0.42, 0.42, 0.42), (0.50, 0.34, 0.25), (0.62, 0.60, 0.56), (0.36, 0.39, 0.42), (0.28, 0.36, 0.17)], np.float32)
    roof = roofs[((pick * 0.6 + quarter * 0.4) * 5.99).astype(int)] * (0.78 + 0.4 * quarter)[..., None]
    paved = np.array([0.20, 0.20, 0.205], np.float32) * (0.9 + 0.2 * fine)[..., None]
    city = paved * (1 - lot[..., None]) + roof * lot[..., None]
    color = color * (1 - town[..., None]) + city * town[..., None]

    # A river down the drum, with lakes along it.
    bend = 420 * np.sin(z / land.REPEAT * 4 * np.pi) + 230 * np.sin(z / land.REPEAT * 10 * np.pi + 1.3)
    for at, wide in ((-2.35, 90), (1.05, 60)):
        off = np.abs(U - at * land.R - bend[:, None] - 260 * (mid - 0.5))
        lake = 420 * step(big, 0.42, 0.25) + 120 * mid
        water = 1 - step(off - wide - lake * (at < 0), -6, 10)
        bank = (1 - step(off - wide - lake * (at < 0), 10, 45)) * (1 - water)
        color = color * (1 - 0.5 * bank[..., None]) + np.array([0.46, 0.42, 0.28], np.float32) * 0.5 * bank[..., None]
        color = color * (1 - water[..., None]) + np.array([0.115, 0.20, 0.235], np.float32) * (0.9 + 0.25 * small)[..., None] * water[..., None]
    # Roads round the drum and along it. They show how it curves.
    for at in np.arange(-4, 4) * land.REPEAT / 8 + 1375 / 2:
        far = np.abs((z - at + land.REPEAT / 2) % land.REPEAT - land.REPEAT / 2)[:, None]
        a = (1 - step(far, 9, 14))[..., None]
        color = color * (1 - a) + np.array([0.60, 0.58, 0.53], np.float32) * a
    for at in np.arange(12) * np.pi / 6 + np.pi / 12:
        far = np.abs((turn - at + np.pi) % (2 * np.pi) - np.pi)[None, :] * land.R
        a = (1 - step(far, 7, 12))[..., None] * 0.8
        color = color * (1 - a) + np.array([0.55, 0.53, 0.49], np.float32) * a

    # The buildings round the arena, each with the shadow it throws.
    dark = Image.new("L", (w, h), 0)
    tops = Image.new("L", (w, h), 0)
    ds, dt = ImageDraw.Draw(dark), ImageDraw.Draw(tops)

    def spot(q, s):
        return land.angle(q) * land.R / mx + w / 2, s / my + h / 2
    for q, s, wide, deep, _, top in land.suburbs():
        a, b = spot(q - wide / 2, s - deep / 2), spot(q + wide / 2, s + deep / 2)
        run = min(top, 130) * 0.75
        ox, oy = run * 0.5 / 0.66 / mx, -run * 0.42 / 0.66 / my
        for k in range(8):
            ds.rectangle((a[0] + ox * k / 7, a[1] + oy * k / 7, b[0] + ox * k / 7, b[1] + oy * k / 7), fill=170)
        dt.rectangle((*a, *b), fill=255)
    shade = np.asarray(dark.filter(ImageFilter.GaussianBlur(1.0))).astype(np.float32) / 255
    color *= (1 - 0.8 * shade)[..., None]
    print("land", color.mean(axis=(0, 1)))
    Image.fromarray((np.clip(color, 0, 1) * 255 + 0.5).astype(np.uint8)).save(out / "land.jpg", quality=88)
    print("wrote land")


def sky(out, n=1024):
    """Cloud, for the shell of it that hangs inside the drum: how much of it there is."""
    a = 0.6 * noise(n, 1, 7, 361, slope=1.4) + 0.28 * noise(n, 5, 40, 362, slope=1.2) + 0.12 * noise(n, 30, 250, 363)
    ragged = noise(n, 20, 300, 364, slope=0.8)
    a = step(a + 0.06 * (ragged - 0.5), 0.45, 0.85)
    Image.fromarray((a * 255).astype(np.uint8)).save(out / "clouds.png")
    print("wrote clouds")


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    what = sys.argv[2:] or ["glass", "stone", "road", "lawn", "facade", "ground", "sky"]
    for name in what:
        globals()[name](out)
