"""A garrison on a plain, the carrier on its pad behind it, and the shells that everybody comes down in.

What stands there is a model for each size of block, and the carrier and the leaves of its gate are sections of a few
blocks each. All of them are read from the simulation's source. +y here is -z in the game.
"""

import math
import re
from pathlib import Path

import arena
import gravamen
from arena import block_box, face_out, out, sides, up
from gravamen import slabby, strakes
from kit import SLOT, Part, V
from spaceport import NAMES, finish, lattice, panel, ring
from tether import CALM, octagon

SOURCE = Path(__file__).parents[2] / "crates/mech-sim/src/places/cantonment.rs"
# What the shapes from other places are painted with here.
CAMP = {"hull": "camp", "hull_dark": "camp_dark", "bone": "camp", "trim": "camp_trim", "lit": "camp_lit", "lamp": "camp_lit", "frame": "camp_dark", "dark": "camp_dark",
        "site": "camp", "site_dark": "camp_dark", "site_trim": "camp_trim", "site_lit": "camp_lit",
        "keep": "camp", "keep_dark": "camp_dark", "keep_pale": "camp", "keep_trim": "camp_trim", "keep_lit": "camp_lit", "beacon_hot": "grave_hot"}
HAUL = {"grave": "haul", "grave_dark": "haul_dark", "grave_pale": "haul", "grave_trim": "haul_band", "grave_lit": "camp_lit", "hull": "haul", "hull_dark": "haul_dark", "bone": "haul",
        "trim": "haul_band", "lit": "camp_lit", "frame": "haul_dark", "dark": "haul_dark"}
SHELL = {"frame": "shell_dark", "dark": "shell_dark"}


def blocks_in(text, known):
    found = []
    for numbers in re.findall(r"block\(([^)]*)\)", text):
        x, z, w, d, low, high = (eval(n.replace("_", ""), {}, known) for n in numbers.split(","))
        found.append((x, -z, w, d, low, high))
    return found


def read():
    source = SOURCE.read_text()
    known = {name: int(value.replace("_", "")) for name, value in re.findall(r"const (\w+): i32 = (-?[\d_]+);", source)}
    named = {name: blocks_in(body, known) for name, body in re.findall(r"/// (\w+)\nconst [A-Z_]+: &\[Solid\] = *&\[(.*?)\];", source, re.S)}
    stands = blocks_in(source.split("SITE: &[Solid] = &[")[1].split("\n];")[0], known)
    x, z, w, d, low, high = blocks_in(source.split("const fn tower")[1].split("}")[0].replace("block(x, z", "block(0, 0"), known)[0]
    return named, stands + [(x, z, w, d, low, high)]


# The base ----------------------------------------------------------------------------------------

def vault(w, h, rise, n=10):
    """A roof's cross-section over x: from one eave to the other."""
    return [(-w / 2 + w * i / n, h - rise + rise * (1 - abs(2 * i / n - 1) ** 2.2)) for i in range(n + 1)]


def curved_roof(p, w, d, h, rise, paint, ribs=9):
    line = vault(w, h - 0.6, rise)
    for (x0, z0), (x1, z1) in zip(line, line[1:]):
        for k in range(ribs - 1):
            y0, y1 = -d / 2 + d * k / (ribs - 1), -d / 2 + d * (k + 1) / (ribs - 1)
            strakes(p, [V(x0, y0, z0), V(x1, y0, z1), V(x1, y1, z1), V(x0, y1, z0)], w, 60, paint if (k % 4) else "camp_dark", 0.45, 0.25)
    for k in range(ribs):
        y = -d / 2 + 0.9 + (d - 1.8) * k / (ribs - 1)
        for (x0, z0), (x1, z1) in zip(line, line[1:]):
            p.beam((x0, y, z0 + 0.2), (x1, y, z1 + 0.2), 1.6, 1.5, "camp_dark", 0.2, up=(0, 1, 0))
    for x in (-w * 0.2, w * 0.2):
        for k in range(3):
            y = -d * 0.33 + d * 0.33 * k
            block_box(p, x - 3, x + 3, y - 6, y + 6, h - rise * 0.5, h - 0.2, "camp_dark", 0.5)
            p.cyl((x, y, h - 1.0), (x, y, h + 0.6), 1.9, "steel", 14)


def hangar(p, w, d, h, whole):
    """Its door is a whole long side, toward +x. `h` is over the ground, and the model's foot is `whole` under its top."""
    with p.at((0, 0, whole - h)):
        back = -w / 2
        # The back and the ends, inside and out.
        with p.at((back + 0.4, 0, 0), rot=(0, 0, 90)):
            strakes(p, out(-d / 2, d / 2, 0, h - 12, 0), 14, 34, "camp", 0.45, 0.25, "camp_dark", 0.2)
            for i in range(8):
                x = -d / 2 + d * (i + 0.5) / 8
                slabby(p, x - 1.4, x + 1.4, 0, 1.6, 0, h - 11, "camp_dark")
                block_box(p, x + 5, x + 11, -0.1, 0.5, 26, 28.6, "camp_lit", 0.05)
        with p.at((back + 11.4, 0, 0), rot=(0, 0, -90)):
            strakes(p, out(-d / 2 + 11, d / 2 - 11, 0, h - 12, 0), 15, 30, "camp_dark", 0.4, 0.25, "camp", 0.3)
            for i in range(5):
                x = -d / 2 + 34 + 38 * i
                # Where each of them is parked: a frame, hoses and a lamp.
                for s in (-1, 1):
                    p.beam((x + s * 9, 1.0, 0), (x + s * 9, 1.0, 26), 1.6, 2.2, "camp_trim", 0.2)
                    p.pipe([(x + s * 8, 1.6, 24), (x + s * 5, 5, 19), (x + s * 3, 6, 14)], 0.5, "recess", 7, ribs=1)
                p.beam((x - 9, 1.0, 26), (x + 9, 1.0, 26), 1.6, 2.2, "camp_trim", 0.2)
                block_box(p, x - 5, x + 5, 0.4, 1.2, 29, 30.6, "camp_lit", 0.05)
        for s in (1, -1):
            with p.at((0, s * (d / 2 - 0.4), 0), rot=(0, 0, 0 if s > 0 else 180)):
                strakes(p, out(-w / 2, w / 2, 0, h - 12, 0), 14, 34, "camp", 0.45, 0.25, "camp_dark", 0.2)
                for i in range(5):
                    x = -w / 2 + w * (i + 0.5) / 5
                    slabby(p, x - 1.3, x + 1.3, 0, 1.4, 0, h - 11, "camp_dark")
                p.mark((0 if s > 0 else 0, 30, 24), (0, -1, 0), (0, 0, 1), 26, 20, "number")
            with p.at((0, s * (d / 2 - 11.6), 0), rot=(0, 0, 180 if s > 0 else 0)):
                strakes(p, out(-w / 2 + 12, w / 2, 0, h - 12, 0), 15, 30, "camp_dark", 0.4, 0.25, "camp", 0.3)
            # The posts of the door, with stripes.
            block_box(p, w / 2 - 3.2, w / 2 + 0.2, s * (d / 2 - 6) - 6, s * (d / 2 - 6) + 6, 0, h - 11, "camp_trim", 0.5)
        # The lintel, trusses under the roof, and lamps on them.
        block_box(p, w / 2 - 2.6, w / 2, -d / 2, d / 2, h - 12, h - 6, "camp_trim", 0.4)
        for i in range(12):
            y = -d / 2 + d * (i + 0.5) / 12
            block_box(p, w / 2 - 0.2, w / 2 + 0.4, y - 3.2, y + 3.2, h - 11, h - 9.6, "camp_lit", 0.05)
        for i in range(7):
            y = -d / 2 + 6 + (d - 12) * i / 6
            p.beam((-w / 2 + 6, y, h - 11.4), (w / 2, y, h - 11.4), 1.2, 1.2, "camp_dark", 0.1)
            for k in range(8):
                a, b = -w / 2 + 6 + (w - 6) * k / 8, -w / 2 + 6 + (w - 6) * (k + 1) / 8
                p.beam((a, y, h - 11.4), ((a + b) / 2, y, h - 4), 0.7, 0.7, "camp_dark", 0)
                p.beam(((a + b) / 2, y, h - 4), (b, y, h - 11.4), 0.7, 0.7, "camp_dark", 0)
            if i % 2:
                for x in (-20, 24):
                    block_box(p, x - 5, x + 5, y - 1, y + 1, h - 12.8, h - 11.8, "camp_lit", 0.05)
        block_box(p, -w / 2 + 1, w / 2 - 1, -d / 2 + 1, d / 2 - 1, h - 5, h - 3.4, "recess", 0.1)
        curved_roof(p, w, d, h, 9, "camp")


def shut_hangar(p, w, d, h):
    block_box(p, -w / 2 + 2, w / 2 - 2, -d / 2 + 2, d / 2 - 2, 0, h - 9, "recess", 0.1)
    for turn, far, width in sides(w, d):
        with p.at(rot=(0, 0, -turn)), p.at((0, far - 0.4, 0)):
            strakes(p, out(-width / 2, width / 2, 0, h - 12, 0), 15, 36, "camp", 0.45, 0.25, "camp_dark", 0.2)
            for i in range(round(width / 25)):
                x = -width / 2 + width * (i + 0.5) / round(width / 25)
                slabby(p, x - 1.3, x + 1.3, 0, 1.4, 0, h - 11, "camp_dark")
            if turn in (90, 270):
                g = width * 0.36
                for i in range(6):
                    a, b = -g + 2 * g * i / 6, -g + 2 * g * (i + 1) / 6
                    strakes(p, out(a, b, 0, h - 18, 0.9), 12, 30, "camp_dark" if i % 2 else "camp_trim", 0.5, 0.3)
                block_box(p, -g - 2, g + 2, 0.2, 2.6, h - 18, h - 14, "camp_trim", 0.4)
                for i in range(8):
                    x = -g + 2 * g * (i + 0.5) / 8
                    block_box(p, x - 2.4, x + 2.4, 2.5, 3.0, h - 16.6, h - 15.4, "camp_lit", 0.05)
    curved_roof(p, w, d, h, 9, "camp_dark")


def base_house(p, w, d, h):
    arena.building(p, w, d, h)


def shaft(p, w, d, h):
    p.armor([octagon(w, d, w * 0.25, 0), octagon(w * 0.8, d * 0.8, w * 0.2, h * 0.5), octagon(w * 0.86, d * 0.86, w * 0.22, h)], "camp", 14, 0.4, 0.25, **CALM, caps=(None, "camp_dark"), mats={2: "camp_trim", 6: "camp_dark"})
    for turn in (0, 90, 180, 270):
        with p.at(rot=(0, 0, turn)):
            for i in range(int(h / 13)):
                z = 7 + i * 13
                r = w * (0.5 - 0.1 * min(1, z / h * 2)) + 0.1
                block_box(p, -1.4, 1.4, r - 0.3, r + 0.5, z, z + 3, "camp_lit", 0.05)


def cab(p, w, d, h):
    """Where they look out over all of it from."""
    p.armor([octagon(w * 0.6, d * 0.6, 6, -4), octagon(w * 0.94, d * 0.94, 9, 4), octagon(w * 0.94, d * 0.94, 9, 6)], "camp", 14, 0.4, 0.25, **CALM, caps=("camp_dark", "camp_dark"))
    p.loft([octagon(w * 0.86, d * 0.86, 8, 6), octagon(w * 0.98, d * 0.98, 9.6, 15)], "camp_lit")
    a, b = octagon(w * 0.87, d * 0.87, 8, 6), octagon(w * 0.99, d * 0.99, 9.6, 15)
    for i in range(8):
        for k in range(4 if i in (0, 2, 4, 6) else 2):
            t = k / (4 if i in (0, 2, 4, 6) else 2)
            p.beam(a[i].lerp(a[(i + 1) % 8], t), b[i].lerp(b[(i + 1) % 8], t), 0.8, 0.8, "camp_dark", 0.08)
    p.armor([octagon(w, d, 10, 15), octagon(w, d, 10, 18.5), octagon(w * 0.7, d * 0.7, 7, h)], "camp_dark", 14, 0.4, 0.25, **CALM, caps=("camp_dark", "camp_dark"), mats={0: "camp_trim"})
    for x, y, high in ((-8, 6, 22), (-4, 9, 14), (9, -7, 17)):
        p.beam((x, y, h - 1), (x, y, h + high), 0.7, 0.7, "steel", 0.05)
        block_box(p, x - 0.7, x + 0.7, y - 0.7, y + 0.7, h + high, h + high + 1.4, "warning", 0.05)


def gun_tower(p, w, d, h):
    p.armor([octagon(w, d, 6, 0), octagon(w - 6, d - 6, 5, 12), octagon(w - 9, d - 9, 5, h - 14), octagon(w, d, 6, h - 7), octagon(w, d, 6, h)], "camp", 13, 0.45, 0.28, **CALM, caps=(None, "camp_dark"), mats={2: "camp_dark", 6: "camp_dark", 3: "camp_trim"})
    for turn in (0, 90, 180, 270):
        with p.at(rot=(0, 0, turn)):
            for z in (24, 36):
                block_box(p, -5, 5, (d - 9) / 2 - 0.2, (d - 9) / 2 + 0.6, z, z + 2, "camp_lit", 0.05)
            p.beam((w / 2 - 4, d / 2 - 4, 2), (w / 2 - 6, d / 2 - 6, h - 12), 2.2, 2.2, "camp_dark", 0.2)
            block_box(p, -w / 2 + 6, w / 2 - 6, d / 2 - 1.2, d / 2 - 0.4, h, h + 2.6, "camp_dark", 0.2)


def site(w, d, h, bottom):
    p = Part(f"camp_{w}x{d}x{h}", (0, 0, 0), None, 0)
    p.uv_size = 24.0
    if (w, d, h) == (120, 230, 12):
        hangar(p, w, d, bottom + h, h)
    else:
        make = {(120, 230, 58): shut_hangar, (26, 26, 106): shaft, (18, 18, 62): shaft, (46, 46, 24): cab, (32, 32, 64): gun_tower}
        make.get((w, d, h), base_house)(p, w, d, h)
    return finish(p, CAMP)


def wall():
    """Eighty-three metres of the wall round it, along x, with walks and lamps on top."""
    p = Part("wall", (0, 0, 0), None, 3)
    p.uv_size = 24.0
    w, d, h = 83.0, 24.0, 34.0
    cut = lambda x: [V(x, d / 2, 0), V(x, d / 2 - 4, h - 3), V(x, d / 2 - 4, h), V(x, -d / 2 + 4, h), V(x, -d / 2 + 4, h - 3), V(x, -d / 2, 0)]
    p.loft([cut(-w / 2), cut(w / 2)], "recess")
    for s in (1, -1):
        a, b = V(-w / 2, s * d / 2, 0), V(w / 2, s * d / 2, 0)
        c, e = V(w / 2, s * (d / 2 - 4), h - 3), V(-w / 2, s * (d / 2 - 4), h - 3)
        strakes(p, [b, a, e, c] if s > 0 else [a, b, c, e], 34, 28, "camp", 0.6, 0.35, "camp_dark", 0.25)
        for i in range(3):
            x = -w / 2 + w * (i + 0.5) / 3
            p.loft([[V(x + u, s * (d / 2 + 0.2), 0), V(x + u, s * (d / 2 + 2.4), 0), V(x + u, s * (d / 2 - 3.2), h - 2), V(x + u, s * (d / 2 - 5), h - 2)] for u in (-2.2, 2.2)], "camp_dark")
            block_box(p, x + 8, x + 13, s * (d / 2 - 3.1) - 0.5, s * (d / 2 - 3.1) + 0.5, h - 9, h - 7.6, "camp_lit", 0.05)
        block_box(p, -w / 2, w / 2, s * (d / 2 - 4) - 1.2, s * (d / 2 - 4) + 0.6, h - 1.4, h + 3, "camp_dark", 0.3)
    strakes(p, up(-w / 2, w / 2, -d / 2 + 5, d / 2 - 5, h - 0.3), 14, 28, "camp_dark", 0.35, 0.25, "camp", 0.2)
    return finish(p, CAMP)


def gate(p, blocks):
    """One leaf, with ribs across it, and half of a warning over both."""
    x, y, w, d, low, high = blocks[0]
    block_box(p, -w / 2, w / 2, -d / 2 + 2, d / 2 - 2, 0, high - 1, "recess", 0.1)
    for s in (1, -1):
        with p.at((0, s * (d / 2 - 2), 0), rot=(0, 0, 0 if s > 0 else 180)):
            strakes(p, out(-w / 2, w / 2, 0, high - 8, 0), 18, 33, "camp_dark", 0.6, 0.35, "camp", 0.25)
            for i in range(4):
                a = -w / 2 + w * i / 4
                p.beam((a, 0.8, 1), (a + w / 4, 0.8, high - 9), 3.0, 1.6, "camp_trim", 0.3, up=(0, 1, 0))
            for z in (0.8, high - 7):
                block_box(p, -w / 2, w / 2, 0, 2.0, z, z + 5, "camp_trim", 0.4)
            for i in range(5):
                a = -w / 2 + w * (i + 0.5) / 5
                block_box(p, a - 3, a + 3, 1.8, 2.4, high - 5, high - 3.6, "camp_lit", 0.05)
    block_box(p, -w / 2, w / 2, -d / 2 + 1, d / 2 - 1, high - 2.6, high, "camp_dark", 0.4)


def dish():
    """The radar, which turns. Its foot is on its shaft."""
    p = Part("dish", (0, 0, 0), None, 9)
    p.uv_size = 16.0
    p.cyl((0, 0, -2), (0, 0, 7), 4.4, "camp_dark", 18)
    p.beam((-22, 0, 9), (22, 0, 9), 3, 3, "camp_dark", 0.3)
    n = 12
    for i in range(n):
        a, b = -27 + 54 * i / n, -27 + 54 * (i + 1) / n
        bend = lambda x: 7 - (x / 27) ** 2 * 7
        for k in range(3):
            z0, z1 = 4 + k * 6.6, 4 + (k + 1) * 6.6
            lean = lambda z: 2.4 - ((z - 14) / 10) ** 2 * 2.4
            q = [V(b, bend(b) - lean(z0), z0), V(a, bend(a) - lean(z0), z0), V(a, bend(a) - lean(z1), z1), V(b, bend(b) - lean(z1), z1)]
            p.plate(q, "camp", 0.3, 0.3, 0.05)
            p.plate(list(reversed(q)), "camp_dark", 0.3, 0.3, 0.05)
        p.beam((a, bend(a) - 1, 2), (a, bend(a) - 1, 25), 0.6, 0.6, "camp_trim", 0)
    p.beam((0, 5, 12), (0, 17, 12), 1.2, 1.2, "steel", 0.1)
    block_box(p, -2, 2, 15.6, 18.4, 10.4, 13.6, "camp_trim", 0.3)
    for s in (1, -1):
        block_box(p, s * 26 - 0.6, s * 26 + 0.6, -1, 0.4, 24.6, 26, "warning", 0.05)
    return finish(p, CAMP)


# The carrier -------------------------------------------------------------------------------------

def hull_ring(x, w, low, high, cut=0.28):
    """A cross-section of the hull at x, with its belly narrower than its back."""
    tall = high - low
    c, k = w * cut, tall * 0.3
    return [V(x, w / 2, low + tall * 0.42), V(x, w / 2, high - k), V(x, w / 2 - c, high), V(x, -w / 2 + c, high), V(x, -w / 2, high - k), V(x, -w / 2, low + tall * 0.42),
            V(x, -w / 2 + c * 1.1, low), V(x, w / 2 - c * 1.1, low)]


def carrier(p, blocks):
    """It looks toward +x. Its hold is open at the front, with a ramp, and it stands on six legs."""
    rings = [(-226, 34, 52, 78), (-204, 84, 30, 90), (-172, 114, 16, 92), (-140, 114, 14, 92), (-128, 94, 14, 80), (-40, 94, 14, 80), (60, 94, 14, 80), (156, 94, 14, 80), (182, 88, 17, 77), (216, 74, 24, 68), (236, 48, 34, 58), (246, 18, 42, 50)]
    p.armor([hull_ring(*r) for r in rings], "grave", 17, 0.7, 0.35, **CALM, caps=("grave_dark", "grave_trim"),
            mats={2: "grave_dark", 6: "grave_dark", 7: "grave_dark", 5: "grave_dark", (5, 0): "grave_trim", (5, 4): "grave_trim", (8, 1): "grave_trim", (8, 3): "grave_trim", (2, 0): "grave_trim"})
    # Its keel is lit, for whoever loads it in the dark.
    for s in (1, -1):
        for i in range(17):
            x = -120 + i * 17
            block_box(p, x - 4.5, x + 4.5, s * 47.3 - 0.4, s * 47.3 + 0.5, 46, 47.6, "grave_lit", 0.05)
        for i in range(26):
            if p.rng.random() < 0.75:
                x = -118 + i * 10.6
                block_box(p, x - 2, x + 2, s * 47.3 - 0.4, s * 47.3 + 0.4, 55.6, 57.4, "grave_lit", 0.05)
        # Two long ducts, and ribs over them.
        p.beam((-126, s * 34, 80), (170, s * 30, 79), 9, 6, "grave_dark", 1.0, up=(0, 0, 1))
        for i in range(9):
            x = -110 + i * 33
            p.pipe([(x, s * 49, 30), (x, s * 50, 60), (x, s * 38, 80), (x, s * 12, 82)], 2.2, "grave", 8)
        with p.at(rot=(0, 0, 0 if s > 0 else 180)):
            p.louvre(out(-60, -20, 60, 72, 47.4), "grave_dark", 7, 1.2)
        for x in (10, 100):
            p.mark((x, s * 90, 64), (0, -s, 0), (0, 0, 1), 46, 12 if x == 10 else 34, "name" if x == 10 else "number")
        # Pylons, and what the engines sit in.
        for x in (118, -104):
            p.loft([[V(x + a, s * y, z) for a, z in ((-20, lo), (20, lo), (17, hi), (-17, hi))] for y, lo, hi in ((44, 32, 58), (66, 36, 54), (76, 37, 53))], "grave")
            p.lathe((x, s * 88, 57), (x, s * 88, 66), [(0, 20, "grave_dark"), (2, 23.4, "grave"), (6, 23.4, "grave_trim"), (7.2, 22, "grave_dark"), (7.2, 14, "recess"), (4, 3, "recess"), (6.5, 0.4, "steel")], "grave", 32)
            for i in range(9):
                with p.at((x, s * 88, 63.4), rot=(0, 0, i * 40)):
                    p.beam((2, 0, 0), (20, 0, 0), 2.6, 0.6, "steel", 0.05, up=(0, 0.6, 1))
        # Fins at its stern, over each side.
        p.loft([[V(-150 - a, s * (y + b), z) for a, b in ((-18, -1.5), (-18, 1.5), (26, 1.2), (26, -1.2))] for y, z in ((44, 84), (56, 132))], "grave")
        p.loft([[V(-152 - a, s * (y + b), z) for a, b in ((-16, -1.8), (-16, 1.8), (26, 1.5), (26, -1.5))] for y, z in ((54, 122), (56, 133))], "grave_trim")
        block_box(p, -178, -174, s * 56 - 1, s * 56 + 1, 133, 136, "warning", 0.1)
        # Legs.
        for x in (-120, 0, 120):
            p.piston((x, s * 30, 18), (x, s * 38, 3), 3.4)
            block_box(p, x - 9, x + 9, s * 38 - 7, s * 38 + 7, 0, 3.4, "grave_dark", 0.8)
    # Its bridge.
    with p.at((-120, 0, 0)):
        p.armor([octagon(74, 58, 9, 76), octagon(66, 52, 9, 98), octagon(56, 46, 9, 115)], "grave", 13, 0.5, 0.3, **CALM, caps=(None, "grave_dark"), mats={0: "grave", 6: "grave_trim"})
        for turn, r, n in ((-90, 31.4, 9), (0, 25.4, 8), (180, 25.4, 8)):
            with p.at(rot=(0, 0, turn)):
                for i in range(n):
                    x = (i - (n - 1) / 2) * 4.7
                    block_box(p, x - 1.9, x + 1.9, r - 1.6, r + 0.4, 101, 106, "grave_lit", 0.05)
        for x, high in ((-16, 34), (-8, 22)):
            p.beam((x, 0, 114), (x, 0, 114 + high), 1.6, 1.6, "steel", 0.1, taper=(0.4, 0.4))
        p.beam((-16, -14, 136), (-16, 14, 136), 1, 1, "steel", 0.1)
    # What drives it once it is up.
    for y in (-30, 0, 30):
        p.nozzle((-212, y, 62), (-1, 0, 0), 13, 24, 14)
    # Its ramp, let down, with light from the hold behind it.
    for s in (1, -1):
        block_box(p, 176, 178.6, s * 20 - 1.4, s * 20 + 1.4, 16, 50, "grave_trim", 0.3)
    p.beam((172, 0, 15), (208, 0, 1), 36, 2, "grave_dark", 0.4, up=(0, 0, 1))
    p.add([V(181, 19, 18), V(181, -19, 18), V(188, -19, 24), V(188, 19, 24)], [(0, 1, 2, 3)], "grave_lit", solid=False)


def lifter():
    """One of its engines. Its foot is sixteen metres over the pad, and what is over it holds it."""
    p = Part("lifter", (0, 0, 0), None, 21)
    p.uv_size = 20.0
    p.lathe((0, 0, 0), (0, 0, 44), [(2, 15, "grave_dark"), (0, 17.6, "burnt"), (6, 19.6, "grave_dark"), (8, 21.4, "grave"), (20, 22, "grave"), (21, 22.6, "grave_trim"), (26, 22.6, "grave_trim"), (27, 22, "grave"), (38, 21, "grave"), (42, 18, "grave_dark"), (43, 10, "grave_dark")], "grave", 36)
    p.nozzle((0, 0, 6), (0, 0, -1), 16.5, 15, 18)
    for i in range(12):
        with p.at(rot=(0, 0, i * 30)):
            block_box(p, 21.4, 23.0, -1.0, 1.0, 9, 19, "grave_hot", 0.1)
            block_box(p, 20.6, 23.4, 3.4, 5.0, 7, 40, "grave_dark", 0.3)
    return finish(p, HAUL)


def lifter_broken():
    """What is left of one: its shell torn open round a core that burns."""
    p = Part("lifter_broken", (0, 0, 0), None, 22)
    p.uv_size = 20.0
    p.lathe((0, 0, 4), (0, 0, 44), [(0, 9, "grave_dark"), (10, 12, "grave_hot"), (24, 11, "grave_hot"), (30, 13, "burnt"), (40, 12, "grave_dark")], "burnt", 18)
    n = 14
    for i in range(n):
        if i in (2, 3, 8, 11):
            continue
        a0, a1 = math.tau * i / n, math.tau * (i + 0.9) / n
        low, high = p.rng.uniform(4, 14), p.rng.uniform(26, 41)
        bend = p.rng.uniform(-1, 6)
        q = [ring(21 + bend, low, a0), ring(21 + bend, low, a1), ring(21, high, a1), ring(21, high, a0)]
        p.plate(q, "burnt" if i % 3 == 0 else "grave_dark", 0.8, 0.1, 0.1)
        p.plate(list(reversed(q)), "burnt", 0.4, 0.1, 0.1)
    for i in range(9):
        a = p.rng.uniform(0, math.tau)
        p.pipe([ring(9, p.rng.uniform(10, 34), a), ring(17, p.rng.uniform(8, 36), a + 0.3), ring(p.rng.uniform(22, 28), p.rng.uniform(2, 30), a + 0.5)], 0.8, "steel", 6)
    return finish(p, HAUL)


# The shells --------------------------------------------------------------------------------------

BODY = [(-3.0, 8.6), (3.0, 9.6), (12.0, 9.8), (19.0, 8.8), (25.0, 6.2)]
SIDES = 24


def shell_nose():
    """What burns: a blunt shield of tiles, pointing down. The mech's feet are at the origin."""
    p = Part("shell_nose", (0, 0, 0), None, 31)
    p.uv_size = 6.0
    shape = [(-12.6, 0.4), (-12.2, 3.0), (-10.8, 6.0), (-8.4, 8.4), (-5.0, 9.8), (-3.0, 9.6)]
    p.lathe((0, 0, 0), (0, 0, 1), [(z, max(r - 0.35, 0.1)) for z, r in shape] + [(-3.4, 0.1)], "recess", SIDES)
    for row, ((z0, r0), (z1, r1)) in enumerate(zip(shape, shape[1:])):
        n = max(6, round(r1 * 2.6))
        for i in range(n):
            a0, a1 = math.tau * (i + row % 2 / 2) / n, math.tau * (i + 1 + row % 2 / 2) / n
            q = [ring(r0, z0, a0), ring(r0, z0, a1), ring(r1, z1, a1), ring(r1, z1, a0)]
            hot = p.rng.random() < (0.7 if row < 3 else 0.25)
            p.plate(q, "shell_hot" if hot and p.rng.random() < 0.55 else "shell", 0.35, 0.16, 0.06)
    return finish(p, SHELL)


def shell_petal():
    """A third of its sides, round the side toward +y, and what it throws itself off with."""
    p = Part("shell_petal", (0, 0, 0), None, 32)
    p.uv_size = 6.0
    k = SIDES // 3
    for row, ((z0, r0), (z1, r1)) in enumerate(zip(BODY, BODY[1:])):
        for i in range(0, k, 2):
            a0, a1 = math.pi / 2 + math.tau * (i / SIDES - 1 / 6), math.pi / 2 + math.tau * ((i + 2) / SIDES - 1 / 6)
            q = [ring(r0, z0, a0), ring(r0, z0, a1), ring(r1, z1, a1), ring(r1, z1, a0)]
            paint = "shell_dark" if (row + i // 2) % 4 == 0 else "haul_band" if row == 2 and i == 4 else "shell"
            p.plate(q, paint, 0.4, 0.14, 0.08)
            inside = [v * 1 for v in reversed(q)]
            p.plate(inside, "shell_dark", 0.25, 0.1, 0.05)
    # Ribs inside and out, and the bolts that blow.
    for i in (0, k // 2, k):
        a = math.pi / 2 + math.tau * (i / SIDES - 1 / 6)
        for (z0, r0), (z1, r1) in zip(BODY, BODY[1:]):
            p.beam(ring(r0 + 0.2, z0, a), ring(r1 + 0.2, z1, a), 0.9, 0.9, "shell_dark", 0.1)
    for z, r in ((1.0, 9.7), (12.0, 10.1), (20.0, 8.9)):
        for i in range(1, k, 3):
            a = math.pi / 2 + math.tau * (i / SIDES - 1 / 6)
            p.cyl(ring(r - 0.2, z, a), ring(r + 0.6, z, a), 0.5, "steel", 8)
    with p.at((0, 9.4, 8)):
        block_box(p, -1.6, 1.6, 0, 1.6, -3.4, 3.4, "shell_dark", 0.3)
        p.nozzle((0, 1.0, -3.4), (0, 0.4, -1), 1.0, 1.6, 8)
    p.mark((0, 30, 15.5), (0, -1, 0), (0, 0, 1), 5.0, 3.8, "number")
    return finish(p, SHELL)


def shell_cap():
    """Its stern, with three fins that steer it and the engine that slowed it down in orbit."""
    p = Part("shell_cap", (0, 0, 0), None, 33)
    p.uv_size = 6.0
    p.lathe((0, 0, 24.4), (0, 0, 33), [(0, 3.0, "shell_dark"), (0, 6.6, "shell_dark"), (1.4, 6.8, "haul_band"), (2.8, 6.2, "shell"), (5.2, 4.6, "shell_dark"), (6.6, 3.4, "shell_dark"), (6.6, 1, "recess")], "shell", 24)
    p.nozzle((0, 0, 30.4), (0, 0, 1), 3.2, 4.0, 10)
    for turn in (0, 120, 240):
        with p.at(rot=(0, 0, turn + 60)):
            p.loft([[V(x, y, z) for y, z in ((3.4, 23.6), (3.4, 30), (12.4, 36), (12.4, 32.6))] for x in (-0.45, 0.45)], "shell")
            p.beam((0, 12.2, 32), (0, 12.2, 36.6), 1.3, 1.2, "haul_band", 0.2)
            block_box(p, -0.4, 0.4, 12.6, 13.2, 34, 35.6, "warning", 0.05)
    return finish(p, SHELL)


def shell_far():
    """All of it in a few faces, for the hundreds that fall beside it."""
    p = Part("shell_far", (0, 0, 0), None, 34)
    p.uv_size = 12.0
    p.lathe((0, 0, 0), (0, 0, 1), [(-12.4, 0.5, "shell_hot"), (-10.8, 6.0, "shell_hot"), (-7.0, 9.2, "shell"), (-3.0, 9.8, "shell"), (12, 10, "shell_dark"), (13.6, 9.9, "haul_band"), (19, 9.0, "shell"), (25, 6.6, "shell_dark"), (31, 3.4, "shell_dark"), (34, 3.2, "recess"), (32, 0.4, "recess")], "shell", 12)
    for turn in (60, 180, 300):
        with p.at(rot=(0, 0, turn)):
            p.loft([[V(x, y, z) for y, z in ((3.4, 23.6), (3.4, 30), (12.4, 36), (12.4, 32.6))] for x in (-0.45, 0.45)], "shell_dark")
    return finish(p, SHELL)


def section(name, blocks):
    p = Part(name, (0, 0, 0), None, 0)
    p.uv_size = 28.0
    globals()[name](p, blocks)
    return finish(p, HAUL if name == "carrier" else CAMP)


def guns():
    import cape
    made = [cape.gun_base(), cape.head("needle", cape.needle), cape.head("scythe", cape.scythe), cape.head("rake", cape.rake)]
    return [finish(p, CAMP) for p in made]


def build_parts():
    named, stands = read()
    # The walls of a hangar that is open are drawn with its roof.
    walls = {(12, 230, 46), (108, 12, 46)}
    sizes = sorted({(w, d, high - low, low) for _, _, w, d, low, high in stands} - {(*size, 0) for size in walls})
    sizes = {size[:3]: size for size in sizes}.values()
    return [section(name, blocks) for name, blocks in named.items()] + [site(*size) for size in sizes] + [
        wall(), dish(), lifter(), lifter_broken(), shell_nose(), shell_petal(), shell_cap(), shell_far()] + guns()


if __name__ == "__main__":
    total = 0
    for part in build_parts():
        total += part.tris()
        low = [min(v[k] for v in part.v) for k in range(3)]
        high = [max(v[k] for v in part.v) for k in range(3)]
        print(f"{part.name:18} {part.tris():7}", *(f"{a:.0f}..{b:.0f}" for a, b in zip(low, high)))
    print("total", total)
