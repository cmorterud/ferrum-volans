"""Smooth plates: the shells, blades and hanging leaves that the serious rivals are made of. Next to the tiled hulls of
the other mechs they are few, large and calm, and their edges do the drawing.
"""

import math

from mathutils import Matrix, Vector

from kit import V, basis, center_of, normal_of


def smooth(keys, vals, t):
    """A curve through the points that never overshoots them."""
    n = len(keys)
    if t <= keys[0]: return vals[0]
    if t >= keys[-1]: return vals[-1]
    i = max(j for j in range(n - 1) if keys[j] <= t)
    h = [keys[j + 1] - keys[j] for j in range(n - 1)]
    d = [(vals[j + 1] - vals[j]) / h[j] if h[j] > 1e-9 else 0 for j in range(n - 1)]
    def m(j):
        if j == 0: return d[0]
        if j == n - 1: return d[-1]
        return 0 if d[j - 1] * d[j] <= 0 else 2 * d[j - 1] * d[j] / (d[j - 1] + d[j])
    if h[i] < 1e-9: return vals[i + 1]
    s = (t - keys[i]) / h[i]
    return ((2 * s**3 - 3 * s * s + 1) * vals[i] + (s**3 - 2 * s * s + s) * h[i] * m(i)
            + (3 * s * s - 2 * s**3) * vals[i + 1] + (s**3 - s * s) * h[i] * m(i + 1))


def ring(w, f, b, k, kb, c, z, off=0.0, cx=0.0, cy=0.0):
    """Ten points round: the front keel, then down one side to the back keel and up the other."""
    a = max(0.01, w / 2 - off); f = max(0.01, f - off); b = max(0.01, b - off)
    c = min(c, a * 0.9, (f + b) * 0.45)
    half = [(a - c, f), (a, f - c), (a, -b + c), (a - c, -b)]
    pts = [(0, f + k)] + half + [(0, -b - kb)] + [(-x, y) for x, y in reversed(half)]
    return [V(x + cx, y + cy, z) for x, y in pts]


def shell(p, a, b, secs, mat, up=(0, 1, 0), cuts=(), bands=(), sides=None, rim=None, lip=0.09, steps=3,
          inside="recess", bend=0.0, hot=None, tech=0.55, deep=0.35):
    """secs: (t, w, front, back[, keel, back keel, corner, cx, cy]). bands: (t0, t1, paint).
    cuts: seams across. sides: a paint for some of the ten faces round. rim: paint at both ends."""
    a, b = Vector(a), Vector(b); L = (b - a).length
    secs = [tuple(s) + (0.0, 0.0, min(s[1], s[2] + s[3]) * 0.24, 0.0, 0.0)[len(s) - 4:] for s in secs]
    keys = [s[0] for s in secs]
    def at(t, off=0.0):
        q = [smooth(keys, [s[i] for s in secs], t) for i in range(1, 9)]
        return ring(*q[:6], t * L, off, q[6], q[7] + bend * (1 - (2 * (t - keys[0]) / (keys[-1] - keys[0]) - 1) ** 2))
    ts = set()
    for i in range(len(keys) - 1):
        n = 1 if keys[i + 1] - keys[i] < 0.03 else steps
        ts |= {keys[i] + (keys[i + 1] - keys[i]) * j / n for j in range(n + 1)}
    for t0, t1, _ in bands: ts |= {t0, t1}
    lo, hi = keys[0], keys[-1]
    if rim: ts |= {lo + 0.16 / L, hi - 0.16 / L}; bands = [*bands, (lo, lo + 0.16 / L, rim), (hi - 0.16 / L, hi, rim)]
    g = 0.045 / L
    rows = [(t, 0.0) for t in ts if not any(abs(t - c) < g * 1.01 for c in cuts)]
    for c in cuts: rows += [(c - g, 0.0), (c - g * 0.8, 0.07), (c + g * 0.8, 0.07), (c + g, 0.0)]
    rows.sort()
    rings = [at(t, o) for t, o in rows]
    with p.at(a, base=basis(b - a, up)):
        k = 10
        verts = [q for r in rings for q in r]; faces = []; mats = []
        for j in range(len(rings) - 1):
            tm = (rows[j][0] + rows[j + 1][0]) / 2
            m = mat
            for t0, t1, bm in bands:
                if t0 <= tm <= t1: m = bm
            for i in range(k):
                faces.append((j * k + i, j * k + (i + 1) % k, (j + 1) * k + (i + 1) % k, (j + 1) * k + i))
                mm = "recess" if rows[j][1] or rows[j + 1][1] else m
                if sides and i in sides and mm == mat: mm = sides[i]
                mats.append(mm)
        # both ends turn in and go dark, so a shell looks like a plate with something inside
        for r, t, way, flip in ((0, lo, 1, True), (len(rings) - 1, hi, -1, False)):
            base = len(verts)
            verts += at(t, lip) + [q + V(0, 0, way * min(deep, L * 0.12)) for q in at(t, lip * 1.4)]
            for i in range(k):
                i2 = (i + 1) % k
                for x, y, m in ((r * k, base, rim or mat), (base, base + k, inside)):
                    f = (x + i, x + i2, y + i2, y + i)
                    faces.append(tuple(reversed(f)) if flip else f); mats.append(m)
            f = tuple(range(base + k, base + 2 * k))
            faces.append(tuple(reversed(f)) if flip else f); mats.append(hot or inside)
        first = len(p.f)
        p.add(verts, faces, mats, 0.5)
        lips = (len(rings) - 1) * k
        p.edge.update(first + lips + end * (2 * k + 1) + i for end in (0, 1) for i in range(k))
        # Large plates stay calm; here and there a second plate, a vent or a hatch tells the scale.
        rng = p.rng
        spans = [j for j in range(len(rings) - 1) if not rows[j][1] and not rows[j + 1][1]]
        busy = {j: rng.randrange(5) for j in rng.sample(spans, min(len(spans), 2 if len(spans) > 4 else 1))} if tech else {}
        for j in busy:
            if rows[j][1] or rows[j + 1][1]: continue
            tm = (rows[j][0] + rows[j + 1][0]) / 2; m = mat; banded = False
            for t0, t1, bm in bands:
                if t0 <= tm <= t1: m = bm; banded = True
            if banded or tech <= 0: continue
            rolls = {i: rng.random() if i in (busy[j], (busy[j] + 2) % 5) else 1 for i in range(5)}; kind = {i: rng.random() for i in range(5)}
            for i in range(k):
                q = [rings[j][i], rings[j][(i + 1) % k], rings[j + 1][(i + 1) % k], rings[j + 1][i]]
                wd = min((q[1] - q[0]).length, (q[2] - q[3]).length); ln = min((q[3] - q[0]).length, (q[2] - q[1]).length)
                r = rolls[min(i, 9 - i)]; kd = kind[min(i, 9 - i)]
                if wd < 0.34 or ln < 0.34 or r > tech: continue
                mid = center_of([v for w_ in (rings[j], rings[j + 1]) for v in w_])
                if (center_of(q) - mid).dot(normal_of(q)) < 0: q = [q[1], q[0], q[3], q[2]]
                mm = sides[i] if sides and i in sides else m
                if kd < 0.2 and wd > 0.5: p.louvre([a_.lerp(center_of(q), 0.22) for a_ in q], "dark", slats=max(3, int(ln / 0.2)), depth=0.1)
                elif kd < 0.8: p.plate(q, mm, h=0.055, gap=0.16, c=0.025)
                else:
                    z = [a_.lerp(center_of(q), 0.45) for a_ in q]; p.plate(z, "frame", h=0.04, gap=0, c=0.015)
                    for a_ in [a_.lerp(center_of(q), 0.2) for a_ in q]: p.bolt(a_, normal_of(q), 0.05)


def blade(p, pts, secs, mat, up=(0, 1, 0), bands=(), steps=8, n=6):
    """A long blade through the points. secs: (t, width, thickness)."""
    pts = [Vector(q) for q in pts]; m = len(pts) - 1
    kx = [i / m for i in range(m + 1)]
    pos = lambda t: V(*(smooth(kx, [q[i] for q in pts], t) for i in range(3)))
    ks = [s[0] for s in secs]
    ts = sorted({i / (steps * m) for i in range(steps * m + 1)} | set(ks) | {t for b in bands for t in b[:2]})
    verts, faces, mats = [], [], []
    for t in ts:
        d = (pos(min(1, t + 0.01)) - pos(max(0, t - 0.01)))
        B = basis(d, up); w = smooth(ks, [s[1] for s in secs], t) / 2; h = smooth(ks, [s[2] for s in secs], t) / 2
        verts += [pos(t) + B @ V(x * w, y * h, 0) for x, y in ((1, 0), (0.35, 1), (-0.35, 1), (-1, 0), (-0.35, -1), (0.35, -1))]
    for j in range(len(ts) - 1):
        m_ = mat; tm = (ts[j] + ts[j + 1]) / 2
        for a, b, bm in bands:
            if a <= tm <= b: m_ = bm
        for i in range(n):
            faces.append((j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i)); mats.append(m_)
    faces += [tuple(reversed(range(n))), tuple(range(len(verts) - n, len(verts)))]; mats += [mat, mat]
    p.add(verts, faces, mats, 0.5)
    return pos


def tasset(p, at, tip, w0, w1, mat, up, rim=None, thick=0.16, bands=(), bend=0.0, cuts=(), point=0.12):
    """A long hanging plate, narrower at the hip, cut to a shallow point at the bottom."""
    shell(p, at, tip, [(0, w0 * 0.8, thick, thick, 0.03, 0, 0.1), (0.08, w0, thick, thick, 0.08, 0, 0.1), (0.7, w1, thick, thick, 0.12, 0, 0.1), (1 - point, w1 * 0.96, thick, thick, 0.12, 0, 0.1), (1, w1 * 0.25, thick * 0.6, thick * 0.6, 0.04, 0, 0.05)], mat, up=up, rim=rim, bands=bands, bend=bend, cuts=cuts, lip=0.05)


def hand(p, at, way, palm, k=1.0, curl=60, mat="frame", spread=6, point=False, back="armor", thumb=1):
    """way: from the wrist to the knuckles; palm: where the palm looks. curl: 0 open, 90 a fist. thumb: which side it is
    on. With the arm down and the palm toward the body, -1 has it in front, where it is on a right hand."""
    way = Vector(way).normalized(); palm = Vector(palm)
    with p.at(at, base=basis(way, palm), scale=(1, 1, 1)):
        with p.at(scale=(k, k, k)):
            p.cyl((0, 0, -0.35), (0, 0, 0.1), 0.34, "steel", 14)
            p.box((0, 0, 0.5), (0.95, 0.42, 0.9), mat, 0.08, taper=(1.1, 0.9))
            p.box((0, -0.25, 0.45), (0.86, 0.16, 0.9), back, 0.06, taper=(1.1, 1))
            for i in range(4):
                x = (i - 1.5) * 0.27; l = (0.42, 0.48, 0.46, 0.36)[i]
                cu = 8 if point and i == 0 else curl
                with p.at((x, 0, 0.98), (0, (i - 1.5) * spread, 0)):
                    m = Matrix.Identity(4); a = 0; q = V(0, 0, 0)
                    for j, f in enumerate((0.8, 1.15, 0.9)):
                        a += cu * f; d = V(0, math.sin(math.radians(a)), math.cos(math.radians(a)))
                        q2 = q + d * l * (1, 0.8, 0.65)[j]
                        p.beam(q, q2, 0.21, 0.23, mat if j % 2 else "dark", 0.04, up=(1, 0, 0), taper=(0.9, 0.9)); q = q2
            q = V(0.5 * thumb, 0.08, 0.3)
            for d, l in ((V(0.6, 0.55, 0.6), 0.45), (V(0.15, 0.8, 0.6) if curl > 30 else V(0.35, 0.4, 0.8), 0.42)):
                d.x *= thumb
                p.beam(q, q + d.normalized() * l, 0.23, 0.25, mat, 0.04, taper=(0.9, 0.9)); q = q + d.normalized() * l


def hollow(at, k):
    """The middle of what a fist closes round, for a hand from `hand` whose arm hangs down and whose palm looks to (-1, 0, 0)."""
    return Vector(at) + V(-0.37, 0.11, -0.9) * k


def raked_grip(p, at, k, deck, lean=58):
    """A grip on a gun's back that leans ahead like a pistol's, and a guard in front of the fingers. at: the hollow of the
    fist that holds it, k: how large that is, deck: how high the gun's back is from there. An arm that carries a gun comes down
    to it aslant, and one that aims comes from behind it, so an upright grip fits neither and this one both."""
    g = V(0, math.cos(math.radians(lean)), math.sin(math.radians(lean)))
    at = Vector(at); low, top = at + g * ((deck - 0.1) / g.z), at + g * 0.76 * k
    p.cyl(low, top, 0.15 * k, "recess", 12)
    for t in range(7):
        q = at + g * k * (t - 3) * 0.16
        p.cyl(q - g * 0.03 * k, q + g * 0.03 * k, 0.175 * k, "dark", 12)
    p.lathe(low - g * 0.1, low + g * 0.34 * k, [(0, 0.34 * k, "steel"), (0.22 * k, 0.32 * k, "steel"), (0.34 * k, 0.2 * k, "dark")], "steel", 14)
    # The guard: over the top of the fist, and down in front of it.
    bow, foot = V(at.x, at.y + 1.22 * k, at.z + 0.36 * k), V(at.x, at.y + 1.5 * k, at.z + deck - 0.1)
    p.beam(top - g * 0.08 * k + V(0, -0.14 * k, 0), bow, 0.36 * k, 0.22 * k, "steel", 0.05, up=(1, 0, 0))
    p.beam(bow + V(0, -0.06 * k, 0.1 * k), foot, 0.36 * k, 0.24 * k, "steel", 0.05, up=(1, 0, 0))
    p.cyl(bow + V(-0.22 * k, 0, 0), bow + V(0.22 * k, 0, 0), 0.13 * k, "dark", 12)
    p.beam(at + V(0, 0.2 * k, 0.3 * k), at + V(0, 0.5 * k, 0.1 * k), 0.1 * k, 0.12 * k, "steel", 0.02)


def end_grip(p, at, k, back, low, high, lean=58, wide=0.36, closed=True):
    """A grip at the very end of a gun, in a frame like the handle of a saw, for one that must not reach back along the arm that
    holds it. at: the hollow of the fist, k: how large that is, back, low and high: how far ahead of there the gun begins, and how
    high its back goes from and to. One that isn't closed has no bow under the fist. Whether the arm comes from above or from behind, there is only the frame in its way."""
    g = V(0, math.cos(math.radians(lean)), math.sin(math.radians(lean)))
    at = Vector(at); foot, top = at - g * (0.84 if closed else 0.7) * k, at + g * 0.84 * k
    p.cyl(foot, top, 0.15 * k, "recess", 12)
    for t in range(7):
        q = at + g * k * (t - 3) * 0.16
        p.cyl(q - g * 0.03 * k, q + g * 0.03 * k, 0.175 * k, "dark", 12)
    beam = lambda a, b, w, d, mat="steel": p.beam(a, b, w * k, d * k, mat, 0.06, up=(1, 0, 0))
    # Over the thumb and under the little finger, and from there into the gun.
    for end, turn, into in ((top, V(0, 0.95, 0.98), high), (foot, V(0, 0.55, -1.12), low))[: 2 if closed else 1]:
        bend = at + turn * k
        beam(end - (bend - end).normalized() * 0.1 * k, bend, 0.24, wide)
        beam(bend + (end - bend).normalized() * 0.08 * k, V(at.x, at.y + back + 0.5, at.z + into), 0.3, wide * 1.25, "dark")
        p.cyl(end - V(wide * 0.62 * k, 0, 0), end + V(wide * 0.62 * k, 0, 0), 0.19 * k, "steel", 14)
        p.cyl(bend - V(wide * 0.75 * k, 0, 0), bend + V(wide * 0.75 * k, 0, 0), 0.17 * k, "frame", 14)
    if not closed:
        p.cyl(foot - g * 0.05 * k, foot + g * 0.08 * k, 0.24 * k, "steel", 14)
    # The trigger, in front of the first finger.
    p.beam(at + V(0, 0.8 * k, 0.95 * k), at + V(0, 0.66 * k, 0.3 * k), 0.12 * k, 0.12 * k, "steel", 0.02)
