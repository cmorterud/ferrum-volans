"""Paints what the frozen sea needs: gas for the disk round its black hole, and the sky as the ice
mirrors it.

python frozen_sea.py <out dir> [<view.jpg>]

The sky itself is worked out live in black_hole.wesl. The ice needs it blurred, so sky() here does the
same sums once, for every direction. Change both together. With a second path it also saves that sky
the way a camera sees it, which is the quick way to try a change.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image

# Lengths are in radii of the hole. These match black_hole.rs.
EYE = 20.0
INNER, OUTER = 2.7, 11.5
YAW, HIGH = 6.0, 17.0
ABOVE, ROLL = 10.0, -20.0
STAR = (26.0, np.radians(200.0))
STAR_SIZE = 1.5
SPIN = -1.0

REACH, TURNS = 1.75, 3 * np.pi
SHADOW = np.arcsin(np.sqrt(27 / 4 * (1 - 1 / EYE)) / EYE)


def unit(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def rise(lo, hi, x):
    t = np.clip((x - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def gas(h=512, w=1024):
    """Red is gas drawn out along its way round, green the clouds in it. It repeats from side to side."""
    rng = np.random.default_rng(4)

    def layer(down, across):
        out, amp, total = np.zeros((h, w)), 1.0, 0.0
        for octave in range(6):
            gy, gx = min(down << octave, h), min(across << octave, w)
            g = rng.random((gy + 1, gx))
            yy, xx = np.arange(h) / h * gy, np.arange(w) / w * gx
            y0, x0 = yy.astype(int), xx.astype(int)
            fy, fx = rise(0, 1, yy - y0)[:, None], rise(0, 1, xx - x0)[None]
            x1, y1 = (x0 + 1) % gx, np.minimum(y0 + 1, gy)
            top = g[y0][:, x0] * (1 - fx) + g[y0][:, x1] * fx
            low = g[y1][:, x0] * (1 - fx) + g[y1][:, x1] * fx
            out += amp * (top * (1 - fy) + low * fy)
            total += amp
            amp *= 0.62
        return out / total

    return layer(24, 4), layer(6, 12)


def bend(across=512, down=512):
    """How light goes round the hole: for each angle off the hole that we look at, and each angle it has
    gone round since, one over how far out it is. Below 0 it has left, above 1 it has fallen in."""
    side = 2 * (np.arange(across) + 0.5) / across - 1
    a = np.maximum(SHADOW + np.sign(side) * side**2 * REACH, 1e-4)
    u, v = np.full(across, 1 / EYE), np.sqrt(1 - 1 / EYE) / EYE / np.tan(a)
    table, h = np.zeros((down, across)), TURNS / (down - 1) / 16
    # Light that has left goes straight on, or the sums would bring it back.
    pull = lambda u: np.where(u < 0, 0, 1.5 * u * u - u)
    for row in range(down):
        table[row] = u
        for _ in range(16):
            u1, v1 = v, pull(u)
            u2, v2 = v + h / 2 * v1, pull(u + h / 2 * u1)
            u3, v3 = v + h / 2 * v2, pull(u + h / 2 * u2)
            u4, v4 = v + h * v3, pull(u + h * u3)
            on = (u > -0.29) & (u < 1.29)
            u = np.where(on, np.clip(u + h / 6 * (u1 + 2 * u2 + 2 * u3 + u4), -0.3, 1.3), u)
            v = np.where(on, v + h / 6 * (v1 + 2 * v2 + 2 * v3 + v4), v)
    return table


def read(m, x, y):
    """A picture at places given in its own dots, repeating across."""
    h, w = m.shape
    y = np.clip(y, 0, h - 1.001)
    x0, y0 = np.floor(x).astype(int), y.astype(int)
    fx, fy = x - x0, y - y0
    x0, x1 = x0 % w, (x0 + 1) % w
    return (m[y0, x0] * (1 - fx) + m[y0, x1] * fx) * (1 - fy) + (m[y0 + 1, x0] * (1 - fx) + m[y0 + 1, x1] * fx) * fy


def sky(d, streaks, clouds, table):
    hole = unit([np.sin(np.radians(YAW)), np.tan(np.radians(HIGH)), -np.cos(np.radians(YAW))])
    eye = -hole
    right = unit(np.cross(hole, [0, 1, 0]))
    c, s = np.cos(np.radians(ROLL)), np.sin(np.radians(ROLL))
    e1 = right * c + np.cross(right, hole) * s
    n = np.cross(e1, hole) * np.cos(np.radians(ABOVE)) - hole * np.sin(np.radians(ABOVE))
    e2 = np.cross(n, e1)
    down, across = table.shape
    toward = np.clip(d @ hole, -1, 1)
    a = np.arccos(toward)
    p = d - hole * toward[..., None]
    p /= np.maximum(np.linalg.norm(p, axis=-1), 1e-6)[..., None]
    x = (0.5 + 0.5 * np.sign(a - SHADOW) * np.sqrt(np.abs(a - SHADOW) / REACH)) * across - 0.5
    x = np.clip(x, 0, across - 1.001)
    passes = EYE * np.sin(a) / np.sqrt(1 - 1 / EYE)
    round_ = passes * (np.cross(np.broadcast_to(eye, p.shape), p) @ n)
    color, clear = np.zeros(d.shape), np.ones(a.shape)
    first = np.mod(np.arctan2(-(n @ eye) * np.ones(a.shape), p @ n), np.pi)
    for k in range(2):
        angle = first + k * np.pi
        u = read(table, x, angle / TURNS * (down - 1))
        r = 1 / np.maximum(u, 1e-3)
        at = np.cos(angle)[..., None] * eye + np.sin(angle)[..., None] * p
        az = np.arctan2(at @ e2, at @ e1)
        # The disk.
        out = np.log(np.maximum(r, 1) / INNER) / np.log(OUTER / INNER)
        speed = np.sqrt(0.5 / np.maximum(r, 1.6) ** 3)
        shift = np.sqrt(np.maximum(1 - 1.5 / np.maximum(r, 1.6), 0.01)) / (1 + SPIN * speed * round_)
        s1 = read(streaks, az / (2 * np.pi) * 1024 + out * 300, np.clip(out, 0, 1) * 511)
        c1 = read(clouds, az / np.pi * 1024 + out * 200, np.clip(out * 0.9, 0, 1) * 511)
        dense = rise(0, 0.06, out) * (1 - rise(0.45, 1, out)) * (0.25 + 0.75 * rise(0.32, 0.62, s1))
        dense = dense * (1 - 0.9 * (1 - rise(0.3, 0.65, c1)) * rise(0.25, 0.8, out)) * (u > 1e-2) * (x < across - 2)
        heat = (INNER / np.maximum(r, 1)) ** 1.15 * shift
        h = heat * (0.75 + 0.5 * s1)
        light = np.stack([rise(0.05, 0.45, h), rise(0.12, 0.85, h) * 0.78, rise(0.3, 1.25, h) * 0.72], -1)
        light *= (6.5 * heat**1.6 * shift**2)[..., None]
        light += np.array([0.10, 0.035, 0.12]) * (rise(0.35, 0.9, out) * (0.4 + 1.2 * c1))[..., None]
        color += (clear * dense)[..., None] * light
        # What is pulled off the star.
        f = (np.mod(STAR[1] - az + 0.6, 2 * np.pi) - 0.6) / 3.0
        rest = np.clip(1 - f, 0, 1)
        wide = 0.5 + 1.3 * rest**9 + 0.55 * np.clip(f, 0, 1)
        off = (r - OUTER * 0.7 - (STAR[0] - OUTER * 0.7) * rest**1.9) / wide
        m = np.exp(-(off**2)) * rise(-0.03, 0.02, f) * (1 - rise(0.6, 1, f)) * (u > 0.012) * (x < across - 2)
        tint = np.stack([0.32 + 0.75 * np.clip(f, 0, 1), 0.55 - 0.1 * f, 1.05 - 0.75 * np.clip(f, 0, 1)], -1)
        color += (clear * m * 0.6)[..., None] * tint
        clear = clear * (1 - np.clip(dense * 1.25, 0, 0.97))
    place = STAR[0] * (np.cos(STAR[1]) * e1 + np.sin(STAR[1]) * e2) - eye * EYE
    size = STAR_SIZE / np.linalg.norm(place)
    off = np.arccos(np.clip(d @ unit(place), -1, 1))
    limb = np.sqrt(np.maximum(1 - (off / size) ** 2, 0))
    color += ((off < size) * (0.4 + 0.6 * limb))[..., None] * np.array([5, 6.6, 9.0])
    color += (np.exp(-off / size * 1.1) * 0.9 + 0.25 * np.exp(-off * 9))[..., None] * np.array([0.35, 0.55, 1.0])
    return color


def main():
    out = Path(sys.argv[1])
    streaks, clouds = gas()
    table = bend()
    picture = np.dstack([streaks, clouds, clouds])
    Image.fromarray((picture * 255 + 0.5).astype(np.uint8)).save(out / "sea_gas.jpg", quality=92, subsampling=0)
    # All the way round, and from 15 degrees under the horizon to 75 over it. Below, it is mirrored.
    # What is kept is the square root of the light, of which 9 is the most.
    yaw = ((np.arange(2048) + 0.5) / 2048 - 0.5) * 2 * np.pi
    high = np.abs(np.radians(75 - (np.arange(512) + 0.5) / 512 * 90))[:, None]
    yaw = np.broadcast_to(yaw, (512, 2048))
    d = np.stack([np.sin(yaw) * np.cos(high), np.sin(high) * np.ones_like(yaw), -np.cos(yaw) * np.cos(high)], -1)
    light = np.sqrt(np.clip(sky(d, streaks, clouds, table) / 9, 0, 1))
    Image.fromarray((light * 255 + 0.5).astype(np.uint8)).save(out / "sea_sky.jpg", quality=92, subsampling=0)
    if len(sys.argv) > 2:
        w, h, t = 1600, 700, 1.0
        x, y = np.meshgrid((np.arange(w) + 0.5) / w * 2 - 1, 1 - (np.arange(h) + 0.5) / h * 2)
        d = np.stack([x * t * w / h - 0.45, y * t + 0.35, -np.ones_like(x)], -1)
        c = sky(d / np.linalg.norm(d, axis=-1)[..., None], streaks, clouds, table)
        Image.fromarray(((1 - np.exp(-c)) ** (1 / 2.2) * 255).astype(np.uint8)).save(sys.argv[2])


if __name__ == "__main__":
    main()
