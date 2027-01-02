"""Hard-surface modelling kit: turns a few dimensions into detailed armor and machinery.

Everything is built from plain vertex and face lists, so a model is the same every time it is
built from the same numbers. Units are metres. In Blender z is up and a mech faces +y, which
glTF export turns into Bevy's y up and -z forward.
"""

import math
import random

import bpy
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

from textures import CELLS

# Material slots, in a fixed order so every part shares the same list.
SLOTS = [
    "armor",      # main armor paint
    "accent",     # second armor paint: the bands
    "bone",       # third armor paint: the pale plates
    "dark",       # dark armor paint
    "recess",     # what shows in the gaps between plates
    "frame",      # painted inner frame
    "steel",      # bare machined metal
    "chrome",     # piston rods
    "burnt",      # heat-stained nozzle metal
    "hazard",     # small warning marks
    "sensor",     # lit optics
    "heat",       # lit when the engines run
    "decal",      # stencilled markings
    "hull",       # colony plating
    "hull_dark",  # colony plating, dark
    "trim",       # colony safety paint
    "lit",        # colony walls with lit windows
    "lamp",       # colony lamps
    "ship",       # the wrecked warship's armor
    "ship_dark",  # what is behind it, and its decks
    "ship_trim",  # its one painted band
    "ship_lit",   # the few windows that still have power
    "liner",      # the speeding starship's white plates
    "liner_dark", # what is between and under them
    "liner_deck", # what is walked on
    "liner_band", # its painted bands
    "liner_lit",  # its windows
    "liner_glow", # lines of light
    "liner_heat", # hot radiators
    "stone",      # the drum city's walls, roofs and pavements
    "clay",       # its second color
    "asphalt",    # its streets where nothing is painted on them
    "road",       # and where lanes are
    "glass",      # walls of windows
    "facade",     # walls of buildings outside the arena, windows and all
    "lawn",       # grass
    "leaf",       # trees
    "warning",    # lamps round the hole in the drum
    "soot",       # the star forge's plating, black from its own smoke
    "soot_dark",  # the same in the shade
    "brick",      # what lines a furnace
    "molten",     # metal that has just been poured
    "ember",      # metal that has nearly set
    "fleet",      # the armor of the ships in the field of wrecks, faded by the sun
    "fleet_dark", # what is behind it
    "fleet_trim", # its painted bands
    "husk",       # the armor of those that they fought
    "husk_trim",  # and its bands
    "keep",       # the fortress on the cape: weathered plates
    "keep_dark",  # the same in the shade
    "keep_pale",  # its large faces
    "keep_trim",  # its one painted band
    "keep_lit",   # its windows
    "beacon",     # the lens of its lamp
    "beacon_hot", # where its guns and generators glow
    "grave",      # the falling fortress: dark, heavy plates
    "grave_dark", # what is between and under them
    "grave_pale", # its largest faces
    "grave_trim", # its bands, like tarnished brass
    "grave_lit",  # its windows
    "grave_hot",  # its drives, its heart, and wherever it is torn open
    "candle",     # the burning ship's pale plates and ribs
    "candle_dark", # its iron
    "candle_deck", # what is walked on
    "candle_trim", # its brass
    "candle_lit", # its lamps
    "candle_hot", # where the fire shows
    "candle_room", # rooms and landings with the light on, that people are seen against
    "candle_core", # what drives it, wherever that shows
    "candle_cut", # where a blade has just gone through it
    "candle_suit", # what its crew wears
    "candle_box_a", # containers: rust
    "candle_box_b", # faded blue
    "candle_box_c", # faded green
    "candle_box_d", # and bone
    "rocket",      # the rocket: white plates
    "rocket_dark", # what is between them, and its decks
    "rocket_band", # its painted bands
    "rocket_lit",  # its windows, and the lines of light along its decks
    "site",        # the launch site: concrete and steel with sand on them
    "site_dark",   # the same in the shade
    "site_trim",   # the paint of its tower and masts
    "site_lit",    # its floodlights and windows
    "warden",      # the ship that waits in orbit
    "warden_dark", # what is between its plates
    "warden_band", # its painted bands
    "warden_lit",  # its windows
    "tread",      # the walking fortress: red lead over old iron
    "tread_dark", # its spars, and what is between and under the plates
    "tread_pale", # its keep
    "tread_trim", # its painted bands
    "tread_lit",  # its windows
    "tread_hot",  # its furnace, and wherever that shows
    "field",      # the fields it has come over
    "earth",      # and the ground where it trod
    "yard",       # the space station's shells
    "yard_dark",  # what is between and under them
    "yard_pale",  # the brightest of them
    "yard_trim",  # its copper: whatever carries a load
    "yard_cell",  # the dark glass of its panels
    "yard_lit",   # its windows
    "yard_glow",  # its lines of light
    "yard_hot",   # wherever it is torn or cut
    "yard_ember", # and where that has cooled a little
    "gnomon",       # the great cannon's ceramic
    "gnomon_dark",  # what that covers
    "gnomon_brass", # its hoops
    "gnomon_glow",  # its coils, which light up before it fires
    "camp",       # the garrison: concrete and steel, painted for a plain
    "camp_dark",  # the same in the shade
    "camp_trim",  # its painted edges
    "camp_lit",   # its lamps and windows
    "haul",       # the carrier that stands there
    "haul_dark",  # what is between its plates
    "haul_band",  # its painted bands
    "shell",      # what everybody comes down in, scorched
    "shell_dark", # what is under that
    "shell_hot",  # and where it still glows
    "hearth",      # the snowed-in city's iron and stone: trams, lamps, and the bunker at the end of its street
    "hearth_dark", # the same in the shade
    "hearth_pale", # the bunker's concrete
    "hearth_trim", # painted edges, and the city's copper
    "hearth_lit",  # lamps and windows that are still on
    "hearth_hot",  # wherever the city's heat shows
    "stake_light", # what shines in the color of whoever holds it, at a relay and on a siege gun
    "abyss",       # the submarine that still hunts: its flanks and back
    "abyss_dark",  # what is between and under its plates
    "abyss_belly", # the red below its water line
    "abyss_trim",  # its worn bands, doors and fins
    "abyss_lit",   # its windows
    "abyss_eye",   # its great lamps
    "abyss_sonar", # what it calls with, which lights up when it does
    "wreck",       # what is left of ships like it
    "rest",        # the harbour on the sea floor: concrete and steel with years of silt on them
    "rest_dark",   # the same in the shade
    "rest_trim",   # its painted edges
    "rest_lamp",   # its lamps
    "mine",        # the iron of a mine
    "mine_trim",   # its bands, horns and chain
    "mine_lit",    # and the light that says it is live
]
# The first three halls of the burning ship are painted each in its own way, and the rest of it like the last.
SLOTS += [f"{name}@{hall}" for name in ("candle", "candle_dark", "candle_deck", "candle_trim", "candle_lit", "candle_room") for hall in range(3)]
SLOTS += ["glow"]   # light inside a gun, as bright as the gun is hot
# How wide the seams between plates are, as a share of what each call asks for. Narrower seams
# make the whole machine read as bigger.
SEAM = 0.55

SLOT = {name: i for i, name in enumerate(SLOTS)}


def V(*a):
    return Vector(a)


def normal_of(p):
    """Newell's normal, which also works for faces that are not quite flat."""
    n = Vector((0, 0, 0))
    for i, a in enumerate(p):
        b = p[(i + 1) % len(p)]
        n.x += (a.y - b.y) * (a.z + b.z)
        n.y += (a.z - b.z) * (a.x + b.x)
        n.z += (a.x - b.x) * (a.y + b.y)
    return n.normalized() if n.length > 1e-12 else Vector((0, 0, 1))


def center_of(p):
    return sum(p, Vector((0, 0, 0))) / len(p)


def inset(p, n, d):
    """Moves every edge of a convex polygon inward by d, or returns None if nothing is left."""
    out = []
    k = len(p)
    for i in range(k):
        e1 = (p[i] - p[i - 1]).normalized()
        e2 = (p[(i + 1) % k] - p[i]).normalized()
        m1, m2 = n.cross(e1), n.cross(e2)
        out.append(p[i] + (m1 + m2) * (d / max(0.25, 1 + m1.dot(m2))))
    for i in range(k):
        if (out[(i + 1) % k] - out[i]).dot(p[(i + 1) % k] - p[i]) <= 0:
            return None
    return out


def rect_ring(wf, wb, yf, yb, c, z, cx=0.0):
    """A chamfered cross-section: front width, back width, front y, back y, corner cut."""
    c = min(c, wf * 0.49, wb * 0.49, (yf - yb) * 0.49)
    a, b = wf / 2, wb / 2
    return [
        V(cx + a - c, yf, z), V(cx - a + c, yf, z), V(cx - a, yf - c, z), V(cx - b, yb + c, z),
        V(cx - b + c, yb, z), V(cx + b - c, yb, z), V(cx + b, yb + c, z), V(cx + a, yf - c, z),
    ]


def basis(axis, up=None):
    """A rotation whose z runs along axis and whose y is as near to up as it can be."""
    z = Vector(axis).normalized()
    up = Vector(up) if up else (V(0, 1, 0) if abs(z.y) < 0.9 else V(0, 0, 1))
    x = up.cross(z).normalized()
    y = z.cross(x)
    return Matrix((x, y, z)).transposed()


class Part:
    """One rigid, separately animated piece of a model."""

    def __init__(self, name, pivot, parent=None, seed=0):
        self.name, self.pivot, self.parent = name, Vector(pivot), parent
        self.v, self.f, self.m, self.t = [], [], [], []
        self.edge = set()   # faces that are worn plate edges
        self.uv = {}        # faces with their own texture coordinates
        self.marks = []     # markings, put on once the surface under them is finished
        self.hold = []      # how much damage each face stands before it breaks off; 2 is never
        self.grip = 2.0     # the hold given to faces added now
        self.uv_size = 4.0  # metres to one repeat of the surface textures
        self.xf = [Matrix.Identity(4)]
        self.rng = random.Random(f"{name}:{seed}")

    # Placement -----------------------------------------------------------------------------
    def at(self, loc=(0, 0, 0), rot=(0, 0, 0), scale=(1, 1, 1), base=None):
        """`with part.at(...)`: everything inside is moved, turned (degrees) and scaled."""
        part = self
        r = base.to_4x4() if base else Matrix.Identity(4)
        for ax, a in zip("XYZ", rot):
            r = Matrix.Rotation(math.radians(a), 4, ax) @ r
        m = Matrix.Translation(Vector(loc)) @ r @ Matrix.Diagonal((*scale, 1))

        class _At:
            def __enter__(self):
                part.xf.append(part.xf[-1] @ m)

            def __exit__(self, *_):
                part.xf.pop()

        return _At()

    def add(self, verts, faces, mats, tint=None, solid=True):
        """Adds faces, turned outward. `solid` shapes are closed; others face off their middle."""
        if tint is None:
            tint = self.rng.random()
        x = self.xf[-1]
        base = len(self.v)
        w = [x @ Vector(p) for p in verts]
        mid = center_of(w)
        total = 0.0
        for f in faces:
            p = [w[i] for i in f]
            n = Vector((0, 0, 0))
            for i in range(1, len(p) - 1):
                n += (p[i] - p[0]).cross(p[i + 1] - p[0])
            total += (center_of(p) - mid).dot(n)
        flip = total < 0
        self.v += w
        one = isinstance(mats, str)
        for i, f in enumerate(faces):
            self.f.append(tuple(base + j for j in (reversed(f) if flip else f)))
            self.m.append(SLOT[mats if one else mats[i]])
            self.t.append(tint)
            self.hold.append(self.grip)

    # Solids --------------------------------------------------------------------------------
    def loft(self, rings, mat, caps=True, tint=None):
        k = len(rings[0])
        verts = [p for r in rings for p in r]
        faces = []
        for j in range(len(rings) - 1):
            for i in range(k):
                a, b = j * k + i, j * k + (i + 1) % k
                faces.append((a, b, b + k, a + k))
        if caps:
            faces.append(tuple(reversed(range(k))))
            faces.append(tuple(range(len(verts) - k, len(verts))))
        self.add(verts, faces, mat, tint)

    def box(self, c, size, mat, ch=0.04, taper=(1, 1), shift=(0, 0), rot=(0, 0, 0), tint=None):
        """A block with every edge chamfered. taper and shift change its top (+z) face."""
        sx, sy, sz = (s / 2 for s in size)
        ch = min(ch, sx * 0.6, sy * 0.6, sz * 0.6)

        def ring(z, k, ins):
            tx, ty = 1 + (taper[0] - 1) * k, 1 + (taper[1] - 1) * k
            ox, oy = shift[0] * k, shift[1] * k
            ax, ay = sx * tx - ins, sy * ty - ins
            r = rect_ring(2 * ax, 2 * ax, ay, -ay, ch, z)
            return [p + V(ox, oy, 0) for p in r]

        k = ch / (2 * sz)
        with self.at(c, rot):
            base = len(self.f)
            self.edge.update([*range(base, base + 8), *range(base + 16, base + 24)])
            self.loft([ring(-sz, 0, ch), ring(-sz + ch, k, 0), ring(sz - ch, 1 - k, 0),
                       ring(sz, 1, ch)], mat, tint=tint)

    def beam(self, a, b, w, d, mat, ch=0.04, up=None, taper=(1, 1), tint=None):
        """A box from a to b."""
        a, b = Vector(a), Vector(b)
        with self.at((a + b) / 2, base=basis(b - a, up)):
            self.box((0, 0, 0), (w, d, (b - a).length), mat, ch, taper, tint=tint)

    def lathe(self, a, b, profile, mat, n=20, tint=None, closed=False):
        """Turns a profile of (distance along a..b, radius[, material]) about the axis a..b."""
        a, b = Vector(a), Vector(b)
        prof = list(profile)
        with self.at(a, base=basis(b - a)):
            verts, faces, mats = [], [], []
            for t, r, *_ in prof:
                r = max(r, 1e-4)
                verts += [V(r * math.cos(2 * math.pi * i / n), r * math.sin(2 * math.pi * i / n), t)
                          for i in range(n)]
            rows = len(prof)
            for j in range(rows if closed else rows - 1):
                j2 = (j + 1) % rows
                mm = prof[j][2] if len(prof[j]) > 2 else mat
                for i in range(n):
                    i2 = (i + 1) % n
                    faces.append((j * n + i, j * n + i2, j2 * n + i2, j2 * n + i))
                    mats.append(mm)
            if not closed:
                faces.append(tuple(reversed(range(n))))
                faces.append(tuple(range((rows - 1) * n, rows * n)))
                mats += [prof[0][2] if len(prof[0]) > 2 else mat,
                         prof[-1][2] if len(prof[-1]) > 2 else mat]
            self.add(verts, faces, mats, tint)

    def cyl(self, a, b, r, mat, n=16, ch=None, r2=None, tint=None):
        length = (Vector(b) - Vector(a)).length
        r2 = r if r2 is None else r2
        ch = min(r, r2, length) * 0.15 if ch is None else ch
        self.lathe(a, b, [(0, r - ch), (ch, r), (length - ch, r2), (length, r2 - ch)], mat, n, tint)

    def pipe(self, pts, r, mat, n=8, ribs=0, steps=6):
        """A hose through the points, ribbed if asked."""
        pts = [Vector(p) for p in pts]
        ext = [2 * pts[0] - pts[1]] + pts + [2 * pts[-1] - pts[-2]]
        path = []
        for i in range(1, len(ext) - 2):
            p0, p1, p2, p3 = ext[i - 1:i + 3]
            for s in range(steps):
                t = s / steps
                path.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                                   + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
        path.append(pts[-1])
        rings, up = [], None
        for i, p in enumerate(path):
            d = path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]
            b = basis(d, up)
            up = b.col[1]
            rr = r * (1.0 if not ribs or i % 2 else 1.22)
            rings.append([p + b @ V(rr * math.cos(2 * math.pi * k / n),
                                    rr * math.sin(2 * math.pi * k / n), 0) for k in range(n)])
        self.loft(rings, mat)

    def piston(self, a, b, r, split=0.55):
        """A hydraulic cylinder with a bright rod and a pinned eye at each end."""
        a, b = Vector(a), Vector(b)
        m = a.lerp(b, split)
        self.cyl(a, m, r, "frame", 12)
        self.cyl(m - (b - a).normalized() * r * 0.4, m + (b - a).normalized() * r * 0.3, r * 1.2, "steel", 12)
        self.cyl(m, b, r * 0.55, "chrome", 10)
        side = basis(b - a).col[0]
        for p in (a, b):
            self.cyl(p - side * r * 1.2, p + side * r * 1.2, r * 1.1, "steel", 10)

    def bolt(self, p, n, r=0.05, mat="steel"):
        p, n = Vector(p), Vector(n).normalized()
        self.cyl(p - n * r * 0.2, p + n * r * 0.55, r, mat, 6)

    # Plates --------------------------------------------------------------------------------
    def plate(self, poly, mat, h=0.06, gap=0.03, c=0.022, tint=None, sink=0.02, n=None):
        """A chamfered armor tile standing h proud of the polygon it sits on."""
        n = n or normal_of(poly)
        p = inset(poly, n, gap * SEAM) if gap else poly
        if not p:
            return None
        q = inset(p, n, c)
        if not q:
            return None
        k = len(p)
        verts = [a - n * sink for a in p] + [a + n * (h - c) for a in p] + [a + n * h for a in q]
        faces = []
        for j in range(2):
            for i in range(k):
                faces.append((j * k + i, j * k + (i + 1) % k, (j + 1) * k + (i + 1) % k, (j + 1) * k + i))
        faces.append(tuple(range(2 * k, 3 * k)))
        base = len(self.f)
        self.add(verts, faces, mat, tint)
        self.edge.update(range(base + k, base + 2 * k))
        # An open shape can be misjudged when it is very thin, so orient it by its cap instead.
        x = self.xf[-1].to_3x3()
        want = (x @ n).normalized() * (1 if x.determinant() > 0 else 1)
        cap = [self.v[i] for i in self.f[-1]]
        if normal_of(cap).dot(want) < 0:
            for i in range(base, len(self.f)):
                self.f[i] = tuple(reversed(self.f[i]))
        return [a + n * h for a in q]

    def louvre(self, poly, mat="dark", slats=5, depth=0.12, gap=0.03, lit=False):
        """A framed intake on a four-cornered face: slats lean over a dark or glowing hole."""
        n = normal_of(poly)
        p = inset(poly, n, gap)
        if not p or len(p) != 4:
            return
        fw = min((p[1] - p[0]).length, (p[2] - p[1]).length) * 0.13
        q = inset(p, n, fw)
        if not q:
            return
        for i in range(4):
            j = (i + 1) % 4
            self.plate([p[i], p[j], q[j], q[i]], mat, h=0.07, gap=0, c=0.012)
        self.add([a + n * 0.004 for a in q], [(0, 1, 2, 3)], "heat" if lit else "recess", solid=False)
        if normal_of([self.v[i] for i in self.f[-1]]).dot(self.xf[-1].to_3x3() @ n) < 0:
            self.f[-1] = tuple(reversed(self.f[-1]))
        for s in range(slats):
            t0, t1 = (s + 0.15) / slats, (s + 0.8) / slats
            a, b = q[0].lerp(q[3], t0), q[1].lerp(q[2], t0)
            c_, d = q[1].lerp(q[2], t1), q[0].lerp(q[3], t1)
            up = n * depth * 0.55
            th = n * 0.02
            v = [a + th * 0.4, b + th * 0.4, c_ + up, d + up,
                 a + th * 1.6, b + th * 1.6, c_ + up + th, d + up + th]
            self.add(v, [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6),
                         (3, 0, 4, 7)], mat)

    def cover(self, quad, mat, size=1.2, h=0.06, gap=0.028, calm=0.5, trim=None, extra=0.35):
        """Covers a four-cornered face with armor tiles, split into pieces no longer than size.

        calm is the chance that a piece near the limit is left whole; extra is how often a tile
        gets something on it: bolts, a second plate, a vent or a cut corner.
        """
        rng = self.rng
        n = normal_of(quad)
        a, b, c, d = quad

        def pt(u, v):
            return a.lerp(b, u).lerp(d.lerp(c, u), v)

        def split(u0, v0, u1, v1, depth):
            p = [pt(u0, v0), pt(u1, v0), pt(u1, v1), pt(u0, v1)]
            w = ((p[1] - p[0]).length + (p[2] - p[3]).length) / 2
            l = ((p[3] - p[0]).length + (p[2] - p[1]).length) / 2
            big = max(w, l)
            if big > size and depth < 6 and not (big < size * 1.6 and rng.random() < calm):
                t = rng.choice([0.34, 0.5, 0.5, 0.62, 0.7])
                if w > l:
                    m = u0 + (u1 - u0) * t
                    split(u0, v0, m, v1, depth + 1), split(m, v0, u1, v1, depth + 1)
                else:
                    m = v0 + (v1 - v0) * t
                    split(u0, v0, u1, m, depth + 1), split(u0, m, u1, v1, depth + 1)
                return
            # Anything fixed to a plate goes when it goes.
            keep = self.grip
            if keep >= 2.0:
                self.grip = rng.uniform(0.12, 1.25)
            tile(p, w, l, (u0 + u1) / 2, (v0 + v1) / 2)
            self.grip = keep

        def tile(p, w, l, u, v):
            small = min(w, l)
            mm = mat(u, v) if callable(mat) else mat
            hh = h * rng.choice([1, 1, 1, 1.25, 0.8])
            r = rng.random()
            if small > 0.3 and r < extra * 0.22:
                self.louvre(p, "dark", slats=min(9, max(3, int(l / 0.16))), gap=gap)
                return
            poly = list(p)
            if small > 0.45 and r < extra * 0.55:
                k = rng.randrange(4)
                cut = small * rng.uniform(0.22, 0.4)
                pa = poly[k] + (poly[k - 1] - poly[k]).normalized() * cut
                pb = poly[k] + (poly[(k + 1) % 4] - poly[k]).normalized() * cut
                self.bolt(poly[k] * 0.55 + (pa + pb) * 0.225 + n * 0.01, n, min(0.07, cut * 0.16))
                poly[k:k + 1] = [pa, pb]
            top = self.plate(poly, mm, hh, gap)
            if not top or small < 0.4:
                return
            if r > 1 - extra * 0.35:
                for q in inset(p, n, gap + 0.09) or []:
                    self.bolt(q + n * hh, n, 0.032)
            elif r > 1 - extra * 0.6:
                q = inset(p, n, small * rng.uniform(0.24, 0.32))
                if q:
                    self.plate([x + n * hh for x in q], trim or mm, 0.035, 0, 0.014)
            elif r > 1 - extra * 0.85:
                q = inset(p, n, small * 0.3)
                if q:
                    m0, m1 = q[0].lerp(q[1], 0.3), q[0].lerp(q[1], 0.7)
                    o = (q[3] - q[0]).normalized() * 0.07
                    self.plate([x + n * hh for x in (m0, m1, m1 + o, m0 + o)], "recess", 0.006, 0, 0.002)

        split(0, 0, 1, 1, 0)

    def armor(self, rings, mat="armor", size=1.2, h=0.06, gap=0.028, base="recess", skip=(),
              caps=("dark", "dark"), calm=0.5, extra=0.35, mats=None, trim=None, vents=()):
        """A lofted hull covered in tiles. Sides are numbered as in rect_ring: 0 front, 1 front
        left corner, 2 left, 3 back left corner, 4 back, 5, 6 right, 7.
        skip: sides left bare. mats: a paint for a side. vents: (span, side) made into intakes."""
        # The rings run either way up; put the first at the bottom of its own axis.
        self.loft(rings, base)
        k = len(rings[0])
        mid = center_of([p for r in rings for p in r])
        for j in range(len(rings) - 1):
            for i in range(k):
                if i in skip or (j, i) in skip:
                    continue
                q = [rings[j][i], rings[j][(i + 1) % k], rings[j + 1][(i + 1) % k], rings[j + 1][i]]
                if (center_of(q) - center_of(rings[j] + rings[j + 1])).dot(normal_of(q)) < 0:
                    q = [q[1], q[0], q[3], q[2]]
                w = (q[1] - q[0]).length + (q[2] - q[3]).length
                l = (q[3] - q[0]).length + (q[2] - q[1]).length
                if min(w, l) < 0.16:
                    continue
                if (j, i) in vents:
                    self.louvre(q, "dark", slats=min(12, max(3, int(l / 0.4))))
                    continue
                mm = (mats or {}).get((j, i), (mats or {}).get(i, mat))
                self.cover(q, mm, size, h, gap, calm, trim, extra)
        for r, m in ((rings[0], caps[0]), (rings[-1], caps[1])):
            if m:
                n = normal_of(r)
                if n.dot(center_of(r) - mid) < 0:
                    r = list(reversed(r))
                self.plate(list(r), m, h * 0.7, gap * 1.6)

    def greebles(self, quad, count, mats=("frame", "steel", "dark"), hmax=0.22, smin=0.12, smax=0.5):
        """Scatters small machinery over a face."""
        rng, n = self.rng, normal_of(quad)
        a, b, c, d = quad
        xdir = (b - a).normalized()
        up = n.cross(xdir)
        for _ in range(count):
            u, v = rng.uniform(0.1, 0.9), rng.uniform(0.1, 0.9)
            p = a.lerp(b, u).lerp(d.lerp(c, u), v)
            h = rng.uniform(0.3, 1) * hmax
            m = rng.choice(mats)
            if rng.random() < 0.25:
                self.cyl(p, p + n * h, rng.uniform(smin, smax) * 0.4, m, 10)
            else:
                with self.at(p + n * h / 2, base=basis(n, up)):
                    self.box((0, 0, 0), (rng.uniform(smin, smax), rng.uniform(smin, smax), h), m, 0.02)

    def joint(self, a, b, r, mat="frame", n=20):
        """A bearing: a drum with stepped, bolted end caps."""
        a, b = Vector(a), Vector(b)
        l = (b - a).length
        d = (b - a).normalized()
        s = min(0.1, l * 0.12)
        self.lathe(a, b, [(0, r * 0.45, "steel"), (0.02, r * 0.5, "recess"), (0.02, r * 0.62, "steel"),
                          (0, r * 0.68, "steel"), (0, r * 0.9, "steel"), (s, r, mat), (l * 0.4, r, "recess"),
                          (l * 0.42, r * 0.93, "recess"), (l * 0.58, r * 0.93, "recess"), (l * 0.6, r, mat),
                          (l - s, r, "steel"), (l, r * 0.9, "steel"), (l, r * 0.68, "steel"),
                          (l - 0.02, r * 0.62, "recess"), (l - 0.02, r * 0.5, "steel"), (l, r * 0.45)],
                   mat, n)
        bs = basis(d)
        for e, dd in ((a, -d), (b, d)):
            for i in range(8):
                t = i * math.pi / 4
                self.bolt(e + bs @ V(math.cos(t) * r * 0.79, math.sin(t) * r * 0.79, 0), dd, r * 0.06)

    def nozzle(self, p, d, r, length, petals=12, glow=True):
        """An engine bell: ringed throat, overlapping petals, hot lining."""
        p, d = Vector(p), Vector(d).normalized()
        L = length
        self.lathe(p, p + d, [(0, r * 0.5, "frame"), (L * 0.05, r * 0.72, "frame"), (L * 0.22, r * 0.75, "steel"),
                              (L * 0.24, r * 0.82, "steel"), (L * 0.3, r * 0.82, "frame"), (L * 0.32, r * 0.74, "burnt"),
                              (L * 0.55, r * 0.86, "burnt"), (L * 0.96, r * 0.97, "burnt"), (L, r * 0.95, "burnt"),
                              (L * 0.97, r * 0.89, "burnt"), (L * 0.5, r * 0.7, "burnt"), (L * 0.3, r * 0.42, "burnt"),
                              (L * 0.26, r * 0.3, "heat" if glow else "burnt")], "burnt", max(24, petals * 2))
        bs = basis(d)
        for i in range(petals):
            t = 2 * math.pi * i / petals
            hw = math.pi / petals * 0.86
            def q(rr, tt, z):
                return p + bs @ V(rr * math.cos(tt), rr * math.sin(tt), z)
            r0, r1, r2 = r * 0.83, r * 0.95, r * 1.02
            for z0, z1, ra, rb, m in ((L * 0.34, L * 0.66, r0, r1, "steel"), (L * 0.68, L * 0.97, r1, r2, "burnt")):
                poly = [q(ra, t - hw, z0), q(ra, t + hw, z0), q(rb, t + hw * 0.92, z1), q(rb, t - hw * 0.92, z1)]
                out = center_of(poly) - (p + d * (z0 + z1) / 2)
                if normal_of(poly).dot(out) < 0:
                    poly.reverse()
                self.plate(poly, m, r * 0.035, 0, r * 0.012)
            if i % 2 == 0:
                self.piston(q(r * 0.8, t, L * 0.16), q(r * 0.93, t, L * 0.5), r * 0.035)

    def mark(self, start, toward, up, w, h, cell):
        """Puts a marking where a line from start first meets this part. It never reads backwards,
        even on the mirrored side."""
        x = self.xf[-1]
        self.marks.append((x @ Vector(start), (x.to_3x3() @ Vector(toward)).normalized(),
                           (x.to_3x3() @ Vector(up)).normalized(), w, h, cell))

    def finish(self):
        """Lays the markings down. Call once, after everything else is in place."""
        if not self.marks:
            return
        tree = BVHTree.FromPolygons(self.v, self.f)
        for start, toward, up, w, h, cell in self.marks:
            p, n, face, _ = tree.ray_cast(start, toward)
            if p is None:
                print("marking missed", self.name, cell)
                continue
            if n.dot(toward) > 0:
                n = -n
            right = up.cross(n).normalized()
            up = n.cross(right)
            # Ride over whatever stands highest under the marking, so no plate cuts it in half.
            top = 0.0
            for i in (-0.45, -0.15, 0.15, 0.45):
                for j in (-0.45, 0.0, 0.45):
                    q, _, _, d = tree.ray_cast(p + n * 0.15 * self.uv_size / 4 + right * w * i + up * h * j, -n)
                    if q is not None:
                        top = max(top, (q - p).dot(n))
            p = p + n * (top + 0.003 * self.uv_size)
            cx, cy, cw, ch = (a / 8 for a in CELLS[cell])
            base = len(self.v)
            self.v += [p - right * w / 2 - up * h / 2, p + right * w / 2 - up * h / 2,
                       p + right * w / 2 + up * h / 2, p - right * w / 2 + up * h / 2]
            self.uv[len(self.f)] = [(cx, 1 - cy - ch), (cx + cw, 1 - cy - ch), (cx + cw, 1 - cy), (cx, 1 - cy)]
            self.f.append((base, base + 1, base + 2, base + 3))
            self.m.append(SLOT["decal"])
            self.t.append(0.5)
            self.hold.append(self.hold[face])

    # Output --------------------------------------------------------------------------------
    def texture_coords(self):
        """Lays the repeating textures on flat from the nearest side, shifted plate by plate."""
        out = []
        for i, f in enumerate(self.f):
            if i in self.uv:
                out += self.uv[i]
                continue
            p = [self.v[j] - self.pivot for j in f]
            n = normal_of(p)
            a = max(range(3), key=lambda k: abs(n[k]))
            shift = self.t[i] * 7.31 if self.uv_size < 10 else 0.0
            for q in p:
                s, t = ((q.y, q.z), (q.x, q.z), (q.x, q.y))[a]
                out.append((s / self.uv_size + shift, t / self.uv_size + shift * 1.7))
        return out

    def build(self, materials):
        """Makes the Blender object, with its own origin at the pivot."""
        me = bpy.data.meshes.new(self.name)
        me.from_pydata([v - self.pivot for v in self.v], [], self.f)
        used = sorted(set(self.m))
        for s in used:
            me.materials.append(materials[SLOTS[s]])
        at = {s: i for i, s in enumerate(used)}
        me.polygons.foreach_set("material_index", [at[m] for m in self.m])
        uv = me.uv_layers.new(name="UVMap")
        uv.data.foreach_set("uv", [c for q in self.texture_coords() for c in q])
        me.polygons.foreach_set("use_smooth", [True] * len(me.polygons))
        me.set_sharp_from_angle(angle=math.radians(32))
        me.update()
        ob = bpy.data.objects.new(self.name, me)
        bpy.context.scene.collection.objects.link(ob)
        return ob

    def tris(self):
        return sum(len(f) - 2 for f in self.f)


def mirrored(build, name, pivot, parent, side, seed=0):
    """Builds a right-side part, or its mirror image for the left. side is 1 or -1."""
    part = Part(name, (pivot[0] * side, pivot[1], pivot[2]), parent, seed)
    part.rng = random.Random(f"{name[:-2]}:{seed}")  # both sides are cut the same way
    with part.at(scale=(side, 1, 1)):
        build(part)
    part.finish()
    return part
