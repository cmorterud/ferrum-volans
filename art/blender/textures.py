"""Paints the shared, repeating surface textures, the markings sheet and the sky.

All of it is drawn from noise and shapes here, apart from the two NASA Earth pictures read by
earth(). Run: python textures.py <out dir> [<earth.jpg> <clouds.jpg>]
"""

import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont



def font(size):
    """DejaVu Sans Bold where it is installed, or the one that comes with Pillow."""
    try:
        return ImageFont.truetype("DejaVuSans-Bold.ttf", size)
    except OSError:
        return ImageFont.load_default(size)


def noise(n, lo, hi, seed, stretch=(1, 1), slope=1.0):
    """Repeating noise with features between lo and hi cycles per tile, from 0 to 1."""
    rng = np.random.default_rng(seed)
    f = np.fft.rfft2(rng.standard_normal((n, n)).astype(np.float32))
    y = np.fft.fftfreq(n, 1 / n)[:, None] / stretch[1]
    x = np.fft.rfftfreq(n, 1 / n)[None, :] / stretch[0]
    r = np.hypot(x, y)
    band = np.where((r >= lo) & (r <= hi), np.maximum(r, 1e-3) ** -slope, 0)
    a = np.fft.irfft2(f * band, (n, n))
    a = (a - a.mean()) / (a.std() + 1e-9)
    return np.clip(a * 0.22 + 0.5, 0, 1).astype(np.float32)


def step(a, lo, hi):
    t = np.clip((a - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def normal_map(h, strength):
    dx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * strength
    dy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * strength
    n = np.dstack([-dx, dy, np.ones_like(h)])
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    return n * 0.5 + 0.5


def save(a, path):
    Image.fromarray((np.clip(a, 0, 1) * 255 + 0.5).astype(np.uint8)).save(path)
    print("wrote", path)


def orm(rough, metal, occ=None):
    return np.dstack([np.ones_like(rough) if occ is None else occ, rough, metal])


def armor(out, n=1024):
    """Painted plate, 4 m to the tile: chips, scratches, grime and runs of dirt."""
    big, mid = noise(n, 1, 8, 1), noise(n, 6, 60, 2)
    fine = noise(n, 60, 400, 3, slope=0.4)
    runs = noise(n, 2, 90, 4, stretch=(1, 0.06))
    im = Image.new("L", (n, n), 0)
    d = ImageDraw.Draw(im)
    rng = np.random.default_rng(5)
    for _ in range(420):
        x, y = rng.uniform(0, n, 2)
        l, t = rng.exponential(28) + 6, rng.normal(0.5, 0.7)
        for ox in (-n, 0, n):
            for oy in (-n, 0, n):
                d.line((x + ox, y + oy, x + ox + l * math.cos(t), y + oy + l * math.sin(t)),
                       fill=int(rng.uniform(60, 220)), width=1)
    scratch = np.asarray(im, np.float32) / 255
    chips = step(mid * 0.5 + fine * 0.3 + big * 0.2, 0.7, 0.73)
    grime = step(big * 0.6 + mid * 0.4, 0.4, 0.72)
    dirt = step(runs, 0.5, 0.9) * step(big, 0.3, 0.7)
    tone = 0.92 - 0.12 * grime - 0.17 * dirt + 0.05 * (fine - 0.5)
    tone = tone * (1 - chips * 0.25) + scratch * 0.12
    warm = np.dstack([tone + 0.012 * grime, tone, tone - 0.02 * grime - 0.015 * dirt])
    save(warm, out / "armor_color.png")
    rough = 0.72 + 0.25 * grime + 0.2 * dirt - 0.22 * scratch + 0.18 * (mid - 0.5) - 0.2 * chips
    save(orm(rough, np.clip(0.55 + chips * 0.45, 0, 1)), out / "armor_orm.png")
    h = 0.5 * fine * 0.15 + 0.3 * mid - 0.35 * chips - 0.35 * scratch
    save(normal_map(h, 1.3), out / "armor_normal.png")


def panels(n, seed, smallest):
    """Splits a square into rectangles the way hull plating is laid."""
    rng = np.random.default_rng(seed)
    out, todo = [], [(0, 0, n, n)]
    while todo:
        x0, y0, x1, y1 = todo.pop()
        w, h = x1 - x0, y1 - y0
        if max(w, h) <= smallest or (max(w, h) < smallest * 4 and rng.random() < 0.2):
            out.append((x0, y0, x1, y1))
            continue
        t = rng.choice([0.25, 0.375, 0.5, 0.5, 0.625])
        if w > h * rng.uniform(0.7, 1.4):
            m = x0 + int(round(w * t / 8) * 8)
            todo += [(x0, y0, m, y1), (m, y0, x1, y1)]
        else:
            m = y0 + int(round(h * t / 8) * 8)
            todo += [(x0, y0, x1, m), (x0, m, x1, y1)]
    return [p for p in out if p[2] - p[0] > 6 and p[3] - p[1] > 6]


def hull(out, n=2048):
    """Colony plating, 32 m to the tile: panels, seams, rivets, hatches and paint."""
    rng = np.random.default_rng(11)
    tone, h, rough = np.full((n, n), 0.6, np.float32), np.zeros((n, n), np.float32), np.full((n, n), 0.75, np.float32)
    tint = np.zeros((n, n, 3), np.float32)
    for x0, y0, x1, y1 in panels(n, 12, 190):
        s = np.s_[y0:y1, x0:x1]
        tone[s] = rng.choice([0.64, 0.66, 0.68, 0.7, 0.6, 0.5], p=[0.25, 0.25, 0.2, 0.15, 0.11, 0.04]) + rng.normal(0, 0.008)
        rough[s] = rng.uniform(0.55, 0.9)
        h[s] = rng.choice([0, 0, 0.35, 0.7])
        w, hh = x1 - x0, y1 - y0
        if w > 60 and hh > 60:
            for t in range(14, w - 10, 22):
                for yy in (y0 + 9, y1 - 11):
                    h[yy:yy + 3, x0 + t:x0 + t + 3] += 0.5
                    tone[yy:yy + 3, x0 + t:x0 + t + 3] *= 0.72
            r = rng.random()
            if r < 0.3:  # a second layer of smaller plates
                for a0, b0, a1, b1 in panels(256, int(rng.integers(1e6)), 100):
                    c0, c1 = x0 + 16 + int((w - 32) * a0 / 256), x0 + 16 + int((w - 32) * a1 / 256)
                    e0, e1 = y0 + 18 + int((hh - 36) * b0 / 256), y0 + 18 + int((hh - 36) * b1 / 256)
                    q = np.s_[e0 + 2:e1 - 1, c0 + 2:c1 - 1]
                    tone[q] += rng.normal(0, 0.025)
                    h[q] += rng.uniform(0.2, 0.6)
            elif r < 0.45:  # a grille
                for yy in range(y0 + 18, y1 - 18, 10):
                    tone[yy:yy + 5, x0 + 16:x1 - 16] *= 0.35
                    h[yy:yy + 5, x0 + 16:x1 - 16] -= 1.2
            elif r < 0.55:  # a warning edge
                yy, xx = np.mgrid[y0 + 14:y0 + 26, x0 + 14:x1 - 14]
                stripe = ((xx + yy) // 12) % 2 == 0
                q = np.s_[y0 + 14:y0 + 26, x0 + 14:x1 - 14]
                tint[q][stripe] = (0.12, -0.06, -0.4)
                tone[q] = np.where(stripe, 0.72, 0.16)
        for q in (np.s_[y0:y0 + 3, x0:x1], np.s_[y0:y1, x0:x0 + 3]):
            tone[q], h[q], rough[q] = 0.13, -1.6, 0.95
    big, mid, fine = noise(n, 1, 7, 13), noise(n, 8, 80, 14), noise(n, 100, 700, 15, slope=0.3)
    runs = noise(n, 2, 120, 16, stretch=(1, 0.05))
    wear = step(big * 0.8 + mid * 0.2, 0.4, 0.8)
    streak = step(runs, 0.55, 0.95)
    tone = tone * (1 - 0.12 * wear - 0.1 * streak) + 0.03 * (fine - 0.5)
    color = tone[..., None] + tint * 0.8
    color[..., 2] += 0.012 - 0.02 * wear
    save(color, out / "hull_color.png")
    save(orm(np.clip(rough + 0.15 * wear + 0.1 * (mid - 0.5), 0, 1), np.full_like(tone, 0.6)), out / "hull_orm.png")
    save(normal_map(h + 0.12 * fine, 1.0), out / "hull_normal.png")


def inner(out, n=1024):
    """What lies under the armor, 3 m to the tile: ducts, ribs, looms and boxes."""
    rng = np.random.default_rng(51)
    tone, h, metal = np.full((n, n), 0.1, np.float32), np.zeros((n, n), np.float32), np.full((n, n), 0.8, np.float32)
    color = np.ones((n, n, 3), np.float32)
    yy, xx = np.mgrid[0:n, 0:n]
    for x0, y0, x1, y1 in panels(n, 52, 170):
        s = np.s_[y0 + 3:y1 - 3, x0 + 3:x1 - 3]
        tone[s], h[s] = rng.uniform(0.1, 0.32), rng.uniform(0, 5)
        w, l = x1 - x0, y1 - y0
        kind = rng.random()
        if kind < 0.6 and min(w, l) > 30:  # pipes or cables running the long way
            across = (xx if l > w else yy)[s] - (x0 if l > w else y0)
            size = rng.choice([14, 20, 30])
            t = (across % size) / size * 2 - 1
            round_ = np.sqrt(np.clip(1 - t * t, 0, 1))
            h[s] += round_ * size * 0.5
            tone[s] = rng.uniform(0.14, 0.5) * (0.35 + 0.65 * round_)
            if size == 14:
                metal[s] = 0.1
                pick = (across // size) % 5
                for k, c in enumerate([(1.0, 0.3, 0.16), (1.0, 0.75, 0.3), (0.5, 0.6, 0.7), (0.4, 0.4, 0.42), (0.75, 0.72, 0.65)]):
                    color[s][pick == k] = c
        elif kind < 0.85:  # ribs
            along = (yy if l > w else xx)[s]
            rib = (along // 9) % 2
            h[s] += rib * 5
            tone[s] *= 0.4 + 0.8 * rib
    tone *= 0.8 + 0.4 * noise(n, 2, 60, 53)
    save(tone[..., None] * color, out / "inner_color.png")
    save(orm(0.45 + 0.4 * noise(n, 3, 90, 54), metal), out / "inner_orm.png")
    save(normal_map(h, 0.35), out / "inner_normal.png")


def windows(out, n=1024):
    """Lit windows for the towers and the far side of the ring, 32 m to the tile."""
    rng = np.random.default_rng(21)
    a = np.zeros((n, n, 3), np.float32)
    rows, cols = 16, 32
    ch, cw = n // rows, n // cols
    for r in range(rows):
        busy = rng.choice([0.0, 0.12, 0.35, 0.65], p=[0.25, 0.3, 0.3, 0.15])
        for c in range(cols):
            if rng.random() < busy:
                col = np.array([(1, 0.72, 0.4), (1, 0.85, 0.62), (0.6, 0.85, 1)][rng.choice(3, p=[0.5, 0.35, 0.15])])
                a[r * ch + 18:r * ch + 40, c * cw + 5:c * cw + cw - 5] = col * rng.uniform(0.35, 1)
    save(a, out / "windows.png")


# Cells of the markings sheet: name, then x, y, width and height in eighths of it.
CELLS = {
    "number": (0, 0, 4, 3), "name": (4, 0, 4, 1), "stripes": (4, 1, 4, 1), "nostep": (4, 2, 2, 1),
    "hot": (6, 2, 2, 1), "fish": (0, 3, 3, 3), "arrow": (3, 3, 1, 2), "code": (4, 3, 2, 1),
    "danger": (6, 3, 2, 1), "deck": (4, 4, 4, 4), "tick": (3, 5, 1, 1), "small": (0, 6, 4, 1), "bar": (0, 7, 4, 1),
}


def decals(out, n=1024):
    im = Image.new("RGBA", (n, n), (255, 255, 255, 0))
    d = ImageDraw.Draw(im)
    e = n // 8

    def cell(k):
        x, y, w, h = CELLS[k]
        return x * e, y * e, w * e, h * e

    def text(k, s, col, fill=0.86):
        x, y, w, h = cell(k)
        size = 10
        while True:
            f = font(size + 2)
            b = d.textbbox((0, 0), s, font=f)
            if b[2] - b[0] > w * fill or b[3] - b[1] > h * fill:
                break
            size += 2
        f = font(size)
        b = d.textbbox((0, 0), s, font=f)
        d.text((x + (w - b[2] - b[0]) / 2, y + (h - b[3] - b[1]) / 2), s, font=f, fill=col)

    pale, black, amber, red = (225, 218, 200, 255), (18, 19, 21, 255), (236, 160, 28, 255), (196, 48, 28, 255)
    text("number", "07", pale)
    text("name", "FERRUM VOLANS", pale)
    text("nostep", "NO STEP", pale)
    text("hot", "HOT EXHAUST", red)
    text("code", "FV-07/A", pale)
    text("danger", "DANGER", amber)
    text("deck", "4", pale)
    text("small", "HYD 220 BAR  LOCK BEFORE SERVICE", pale)
    x, y, w, h = cell("stripes")
    band = Image.new("RGBA", (w, h))
    b = ImageDraw.Draw(band)
    for i in range(-2, 12):
        s = h * 0.9
        b.polygon([(i * s, h), ((i + 0.5) * s, h), ((i + 1.5) * s, 0), ((i + 1) * s, 0)], fill=amber)
        b.polygon([((i + 0.5) * s, h), ((i + 1) * s, h), ((i + 2) * s, 0), ((i + 1.5) * s, 0)], fill=black)
    im.paste(band, (x, y))
    x, y, w, h = cell("arrow")
    d.polygon([(x + w / 2, y + 10), (x + w - 12, y + h * 0.45), (x + w * 0.66, y + h * 0.45), (x + w * 0.66, y + h - 10),
               (x + w * 0.34, y + h - 10), (x + w * 0.34, y + h * 0.45), (x + 12, y + h * 0.45)], fill=amber)
    x, y, w, h = cell("tick")
    d.rectangle((x + 10, y + h * 0.4, x + w - 10, y + h * 0.6), fill=pale)
    d.rectangle((x + w * 0.4, y + 10, x + w * 0.6, y + h - 10), fill=pale)
    x, y, w, h = cell("bar")
    d.rectangle((x + 6, y + h * 0.3, x + w - 6, y + h * 0.7), fill=pale)
    # The unit's badge: a lionfish seen from the side, inside a ring.
    x, y, w, h = cell("fish")
    c = (x + w / 2, y + h / 2)
    r = w * 0.47
    d.ellipse((c[0] - r, c[1] - r, c[0] + r, c[1] + r), outline=pale, width=12)
    for i in range(9):
        t = math.radians(-160 + i * 17)
        a = (c[0] - 20 + i * 8, c[1] - 8)
        b = (c[0] + math.cos(t) * r * 0.84, c[1] + math.sin(t) * r * 0.84)
        d.line((*a, *b), fill=red if i % 2 else pale, width=11)
    d.polygon([(c[0] - r * 0.78, c[1] + 22), (c[0] - r * 0.3, c[1] - 26), (c[0] + r * 0.4, c[1] - 6), (c[0] + r * 0.82, c[1] - 52),
               (c[0] + r * 0.66, c[1] + 22), (c[0] + r * 0.82, c[1] + 76), (c[0] + r * 0.4, c[1] + 40), (c[0] - r * 0.3, c[1] + 70)], fill=pale)
    d.ellipse((c[0] - r * 0.52, c[1] + 4, c[0] - r * 0.52 + 18, c[1] + 22), fill=black)
    a = np.asarray(im).copy()
    # Paint wears off: thin it with noise.
    worn = noise(n, 20, 300, 31, slope=0.6)
    a[..., 3] = np.where(worn > 0.78, 0, a[..., 3])
    Image.fromarray(a).save(out / "decals.png")
    print("wrote decals")


FACES = [  # +x -x +y -y +z -z, in the order and turn that wgpu cube maps use
    lambda u, v: (np.ones_like(u), -v, -u), lambda u, v: (-np.ones_like(u), -v, u),
    lambda u, v: (u, np.ones_like(u), v), lambda u, v: (u, -np.ones_like(u), -v),
    lambda u, v: (u, -v, np.ones_like(u)), lambda u, v: (-u, -v, -np.ones_like(u)),
]


def sky(out, n=1024):
    """Stars and a band of dust, as six faces stacked into one tall picture."""
    rng = np.random.default_rng(41)
    axis = np.array([0.35, 0.55, 0.76])
    axis /= np.linalg.norm(axis)
    vol = np.random.default_rng(42).random((24, 24, 24)).astype(np.float32)

    def fbm(p):
        total, amp, f = 0, 0.5, 2.3
        for _ in range(5):
            q = p * f + 7.1
            i = np.floor(q).astype(int)
            t = q - i
            t = t * t * (3 - 2 * t)
            acc = 0
            for dx in (0, 1):
                for dy in (0, 1):
                    for dz in (0, 1):
                        w = (t[..., 0] if dx else 1 - t[..., 0]) * (t[..., 1] if dy else 1 - t[..., 1]) * (t[..., 2] if dz else 1 - t[..., 2])
                        acc = acc + w * vol[(i[..., 0] + dx) % 24, (i[..., 1] + dy) % 24, (i[..., 2] + dz) % 24]
            total = total + amp * acc
            amp, f = amp * 0.55, f * 2.1
        return total

    g = (np.arange(n) + 0.5) / n * 2 - 1
    u, v = np.meshgrid(g, g)
    faces = []
    for f in FACES:
        d = np.dstack(f(u, v)).astype(np.float32)
        d /= np.linalg.norm(d, axis=2, keepdims=True)
        lat = d @ axis
        a, b = fbm(d), fbm(d[..., ::-1] * 1.7 + 3)
        band = np.exp(-(lat / 0.2) ** 2)
        lane = step(b, 0.5, 0.68) * np.exp(-((lat - 0.02) / 0.09) ** 2)
        glow = band * step(a, 0.25, 0.85) * (1 - 0.85 * lane)
        img = glow[..., None] * np.array([0.21, 0.19, 0.2]) + (step(a, 0.5, 0.9) * 0.02)[..., None] * np.array([0.4, 0.5, 1.0])
        # Stars, denser in the band, a few of them bright.
        s = rng.random((n, n))
        dense = 0.0007 + 0.004 * band
        mag = np.where(s < dense, rng.pareto(1.6, (n, n)) * 0.09 + 0.08, 0)
        hot = rng.random((n, n, 1))
        img += np.clip(mag, 0, 1.0)[..., None] * (hot * np.array([1, 0.82, 0.62]) + (1 - hot) * np.array([0.72, 0.85, 1.0]))
        for y, x in np.argwhere(mag > 0.75):
            for dy, dx, k in ((0, 1, 0.5), (0, -1, 0.5), (1, 0, 0.5), (-1, 0, 0.5)):
                if 0 <= y + dy < n and 0 <= x + dx < n:
                    img[y + dy, x + dx] = np.maximum(img[y + dy, x + dx], k)
        faces.append(img)
    save(np.vstack(faces) ** (1 / 2.2), out / "sky.png")


def light_probe(out, earth_dir, earth_radius_deg, n=128):
    """What the metal reflects: dark sky, a broad blue Earth, and the pale deck below."""
    g = (np.arange(n) + 0.5) / n * 2 - 1
    u, v = np.meshgrid(g, g)
    e = np.array(earth_dir, float)
    e /= np.linalg.norm(e)
    faces = []
    for f in FACES:
        d = np.dstack(f(u, v))
        d /= np.linalg.norm(d, axis=2, keepdims=True)
        ang = np.degrees(np.arccos(np.clip(d @ e, -1, 1)))
        earth = step(-ang, -earth_radius_deg - 2, -earth_radius_deg + 2)
        deck = step(-d[..., 1], 0.0, 0.25)
        ring = np.exp(-(d[..., 2] / 0.2) ** 2) * step(d[..., 1], 0.0, 0.1)
        img = np.full((n, n, 3), 0.012) + earth[..., None] * (1 - deck)[..., None] * np.array([0.42, 0.52, 0.66])
        img += deck[..., None] * np.array([0.23, 0.225, 0.22]) + ring[..., None] * 0.14
        faces.append(img)
    save(np.vstack(faces) ** (1 / 2.2), out / "probe.png")


def earth(out, day, clouds):
    a = Image.open(day).convert("RGB").resize((4096, 2048), Image.LANCZOS)
    a.save(out / "earth_day.jpg", quality=90)
    Image.open(clouds).convert("L").save(out / "earth_clouds.jpg", quality=90)
    print("wrote earth")


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    armor(out), hull(out), inner(out), windows(out), decals(out), sky(out)
    light_probe(out, (0.3, 0.1, -1.0), 30)
    if len(sys.argv) > 3:
        earth(out, sys.argv[2], sys.argv[3])
