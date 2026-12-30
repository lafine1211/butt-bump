"""岩、草、木、茂み、巣の盛り土、四角いフンと、その表面の画像を作る。

Blender -b --factory-startup --python art/scenery.py
座標はゲームと同じ(x 右、y 上、z 前)。書き出す形は art/make.py と同じ。
"""
import math
import os
import random
import struct

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
N = 256
ROCK, BARK, LEAF, SOIL, DUNG = 8, 9, 10, 11, 12  # render.rs の画像の番号


# ---- 画像 ----
def noise(seed, fx, fy, octaves=4):
    """継ぎ目のない雲のような濃淡。0〜1。"""
    r = np.random.default_rng(seed)
    out, amp, total = np.zeros((N, N)), 1.0, 0.0
    for _ in range(octaves):
        g = r.random((fy, fx))
        y, x = np.mgrid[0:N, 0:N] / N
        x, y = x * fx, y * fy
        i, j = x.astype(int), y.astype(int)
        u, w = x - i, y - j
        u, w = u * u * (3 - 2 * u), w * w * (3 - 2 * w)
        q = lambda a, b: g[(j + b) % fy, (i + a) % fx]
        out += amp * ((q(0, 0) * (1 - u) + q(1, 0) * u) * (1 - w) + (q(0, 1) * (1 - u) + q(1, 1) * u) * w)
        total += amp
        amp, fx, fy = amp * 0.55, fx * 2, fy * 2
    return out / total


def ramp(t, *stops):
    """濃淡を色に置きかえる。stops は (位置, 色)。"""
    x = [s[0] for s in stops]
    return np.dstack([np.interp(t, x, [s[1][k] for s in stops]) for k in range(3)])


def cells(seed, n):
    """いちばん近い点と、2 番目に近い点までの距離(継ぎ目なし)。"""
    p = np.random.default_rng(seed).random((n, 2)) * N
    y, x = np.mgrid[0:N, 0:N]
    d = np.stack([np.hypot((x - a + N / 2) % N - N / 2, (y - b + N / 2) % N - N / 2) for a, b in p])
    d.sort(0)
    return d[0], d[1]


def save(name, a):
    im = bpy.data.images.new(name, N, N)
    im.colorspace_settings.name = "Non-Color"
    # Blender の画像は下の行から並ぶ
    im.pixels = np.dstack([np.clip(a, 0, 1)[::-1], np.ones((N, N))]).astype(np.float32).ravel()
    im.filepath_raw, im.file_format = f"{ROOT}/assets/{name}.png", "PNG"
    im.save()


def pictures():
    # 岩: 土色がかった灰色に、層としみ、ひび、地衣類
    t = noise(1, 4, 7, 5) * 0.65 + noise(2, 24, 24, 3) * 0.35
    a = ramp(t, (0.25, (0.27, 0.25, 0.23)), (0.5, (0.48, 0.45, 0.42)), (0.75, (0.68, 0.64, 0.58)))
    near, far = cells(3, 16)
    bend = noise(4, 8, 8, 4) * 7
    a *= (1 - 0.55 * np.exp(-np.abs(far - near + bend - 4) / 1.3))[..., None]
    moss = np.clip((noise(5, 6, 6, 5) - 0.60) * 14, 0, 1)[..., None]
    a = a * (1 - moss * 0.75) + np.array((0.62, 0.56, 0.30)) * moss * 0.75
    save("rock", a)
    # ユーカリの幹: たてに長いまだら。はがれた皮の下は明るい
    t = noise(11, 6, 2, 5) * 0.75 + noise(12, 40, 5, 2) * 0.25
    a = ramp(t, (0.30, (0.42, 0.33, 0.27)), (0.42, (0.62, 0.55, 0.48)), (0.47, (0.88, 0.84, 0.76)), (0.62, (0.97, 0.94, 0.87)), (0.72, (0.76, 0.78, 0.74)))
    a *= (0.80 + 0.35 * noise(13, 50, 3, 2))[..., None]
    save("bark", a)
    # 葉: 細長い葉を、奥の暗い葉から手前の明るい葉へ重ねる
    r = random.Random(7)
    a = np.zeros((N, N, 3)) + (0.09, 0.13, 0.08)
    y, x = np.mgrid[0:N, 0:N]
    count = 620
    for i in range(count):
        cx, cy, ang, ln = r.random() * N, r.random() * N, r.gauss(math.pi / 2, 0.65), r.uniform(13, 23)
        dx, dy = (x - cx + N / 2) % N - N / 2, (y - cy + N / 2) % N - N / 2
        u, w = dx * math.cos(ang) + dy * math.sin(ang), -dx * math.sin(ang) + dy * math.cos(ang)
        wide = 3.6 * (1 - np.clip(np.abs(u) / ln, 0, 1) ** 2)
        on = (np.abs(u) < ln) & (np.abs(w) < wide)
        k = 0.35 + 0.65 * i / count
        c = np.array((0.42, 0.56, 0.34)) * (1 - 0.35 * r.random()) + np.array((0.12, 0.05, 0.0)) * r.random()
        shade = np.where(w > 0, 1.0, 0.78) * np.where(np.abs(w) < 0.6, 1.22, 1.0)
        a[on] = (c * k * shade[..., None])[on]
    save("leaf", a * 1.25)
    # 赤土: つぶと小石
    t = noise(21, 9, 9, 5)
    a = ramp(t, (0.25, (0.36, 0.20, 0.12)), (0.5, (0.60, 0.35, 0.22)), (0.75, (0.78, 0.50, 0.33)))
    near, _ = cells(22, 70)
    stone = np.clip((5.5 - near) / 1.5, 0, 1)[..., None]
    a = a * (1 - stone * 0.9) + np.array((0.74, 0.58, 0.46)) * (0.7 + 0.5 * noise(23, 30, 30, 2))[..., None] * stone * 0.9
    save("soil", a)
    # フン: こげ茶に、かみ砕いた草の繊維がまざる
    t = noise(31, 7, 7, 5)
    a = ramp(t, (0.25, (0.45, 0.29, 0.16)), (0.5, (0.52, 0.34, 0.19)), (0.75, (0.59, 0.40, 0.23)))
    r = random.Random(9)
    for _ in range(90):
        cx, cy, ang, ln = r.random() * N, r.random() * N, r.uniform(0, math.pi), r.uniform(5, 14)
        dx, dy = (x - cx + N / 2) % N - N / 2, (y - cy + N / 2) % N - N / 2
        u, w = dx * math.cos(ang) + dy * math.sin(ang), -dx * math.sin(ang) + dy * math.cos(ang)
        a[(np.abs(u) < ln) & (np.abs(w) < 1.3)] = r.choice(((0.70, 0.54, 0.30), (0.62, 0.52, 0.26), (0.36, 0.22, 0.12)))
    save("dung", a)


# ---- 形 ----
class Shape:
    def __init__(self):
        self.v, self.f = [], []

    def tri(self, p, n, c, tex=0, uv=((0, 0),) * 3):
        k = len(self.v)
        self.v += [(Vector(p[i]), Vector(n[i]).normalized(), c[i]) for i in range(3)]
        self.f.append(((k, k + 1, k + 2), tex, uv))

    def face(self, p, c, tex=0, uv=None, n=None, both=False):
        """平らな多角形。"""
        flat = (Vector(p[1]) - Vector(p[0])).cross(Vector(p[2]) - Vector(p[0]))
        if flat.length < 1e-9:
            return
        c = c if isinstance(c, list) else [c] * len(p)
        n = n or [flat] * len(p)
        uv = uv or [(0, 0)] * len(p)
        for i in range(1, len(p) - 1):
            q = (0, i, i + 1)
            self.tri([p[j] for j in q], [n[j] for j in q], [c[j] for j in q], tex, [uv[j] for j in q])
            if both:
                q = (0, i + 1, i)
                self.tri([p[j] for j in q], [n[j] for j in q], [c[j] for j in q], tex, [uv[j] for j in q])


def wrap(p, n, k):
    """面の向きに合わせて、画像を平らに当てる。"""
    x, y, z = map(abs, n)
    return (p.x * k, -p.z * k) if y > max(x, z) else ((p.z * k, -p.y * k) if x > z else (p.x * k, -p.y * k))


def stone(s, seed, at, size, cuts=15, tone=1.0):
    """角のある石。箱をいろいろな向きの平面で割り、角を少し欠く。"""
    r = random.Random(seed)
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=2.0)
    for i in range(cuts):
        d = Vector((r.gauss(0, 1), abs(r.gauss(0, 0.8)) if i % 4 else -0.4, r.gauss(0, 1))).normalized()
        cut = bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], plane_co=d * r.uniform(0.72, 0.98), plane_no=d, clear_outer=True)
        edge = [e for e in cut["geom_cut"] if isinstance(e, bmesh.types.BMEdge)]
        if edge:
            bmesh.ops.contextual_create(bm, geom=edge)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=0.10)
    bmesh.ops.dissolve_limit(bm, angle_limit=0.08, verts=bm.verts, edges=bm.edges)
    made = bmesh.ops.bevel(bm, geom=bm.edges[:], offset=0.055, segments=1, affect="EDGES", profile=0.5)
    worn = set(made["faces"])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    base = min(v.co.y for v in bm.verts)
    turn = Matrix.Rotation(r.uniform(0, 6.28), 3, "Y")
    for f in bm.faces:
        q = [turn @ Vector((v.co.x * size[0], (v.co.y - base) * size[1] * 0.5, v.co.z * size[2])) + Vector(at) for v in f.verts]
        n = (q[1] - q[0]).cross(q[2] - q[0]).normalized()
        if n.y < -0.5:
            continue  # 地面に接する面は見えない
        k = tone * (1.10 if f in worn else 1.0) * r.uniform(0.92, 1.06)
        c = [tuple(k * (0.58 + 0.50 * min(1.0, p.y / 0.35)) for _ in range(3)) for p in q]
        s.face(q, c, ROCK, [wrap(p, n, 0.95) for p in q])
    bm.free()


def rock(seed):
    s = Shape()
    stone(s, seed, (0, 0, 0), (0.60, 0.86, 0.54), 15)
    # 足もとに、欠け落ちた石
    r = random.Random(seed + 50)
    for i in range(2):
        a = r.uniform(0, 6.28)
        k = r.uniform(0.15, 0.23)
        stone(s, seed * 7 + i, (math.cos(a) * 0.60, 0, math.sin(a) * 0.56), (k, k * 1.3, k), 7, 0.92)
    return s


def blade(s, root, out, height, wide, bend, low, high, both=False, droop=0.0):
    """しなった 1 枚の葉。根もとが暗く、先が明るい。"""
    side = Vector((-out.z, 0, out.x)) * wide
    p = [Vector(root) + out * (bend * t * t) + Vector((0, height * (t - droop * t * t * t), 0)) for t in (0.0, 0.55, 1.0)]
    c = [tuple(a + (b - a) * t for a, b in zip(low, high)) for t in (0.0, 0.55, 1.0)]
    n = [Vector((0, 1, 0)) + out * 0.4] * 4
    s.face([p[0] - side * 0.7, p[0] + side * 0.7, p[1] + side, p[1] - side], [c[0], c[0], c[1], c[1]], n=n, both=both)
    s.face([p[1] - side, p[1] + side, p[2]], [c[1], c[1], c[2]], n=n[:3], both=both)


def grass(seed):
    """株になった草。外の葉はしなって垂れ、まん中から穂が立つ。"""
    r = random.Random(seed)
    s = Shape()
    for ring, (count, h, bend, lift) in enumerate(((9, 0.40, 0.46, 0.45), (8, 0.62, 0.28, 0.20), (4, 0.74, 0.12, 0.05))):
        for i in range(count):
            a = (i + r.uniform(-0.3, 0.3)) / count * 6.283 + ring
            out = Vector((math.cos(a), 0, math.sin(a)))
            g = r.uniform(0.82, 1.12)
            low, high = (0.04 * g, 0.26 * g, 0.05), (0.42 * g + 0.10 * ring, 1.10 * g, 0.22)
            blade(s, out * (0.09 - 0.03 * ring), out, h * r.uniform(0.85, 1.15), r.uniform(0.032, 0.048), bend * r.uniform(0.8, 1.2), low, high, droop=lift)
    for i in range(3):
        a = r.uniform(0, 6.28)
        out = Vector((math.cos(a), 0, math.sin(a)))
        side = Vector((-out.z, 0, out.x))
        top = out * r.uniform(0.10, 0.20) + Vector((0, r.uniform(0.78, 0.92), 0))
        s.face([-side * 0.010, side * 0.010, top], [(0.20, 0.45, 0.10), (0.20, 0.45, 0.10), (0.85, 0.95, 0.35)])
        for k in range(3):
            q = top * (0.80 + 0.10 * k)
            s.face([q - side * 0.040, q + side * 0.040, q + Vector((0, 0.13, 0)) + out * 0.03], (1.15, 1.0, 0.42))
    return s


def clump(s, c, r3, seed, tone, seg=9, rings=6, leaves=12):
    """葉のかたまり。でこぼこの玉に葉の絵を貼り、縁から葉を飛び出させる。"""
    r = random.Random(seed)
    c = Vector(c)
    ball = {}
    for j in range(rings + 1):
        for i in range(seg):
            a, b = i / seg * 2 * math.pi, j / rings * math.pi
            d = Vector((math.cos(a) * math.sin(b), math.cos(b), math.sin(a) * math.sin(b)))
            k = 1.0 if j in (0, rings) else r.uniform(0.80, 1.16)
            ball[j, i] = (c + Vector((d.x * r3[0], d.y * r3[1] * (0.65 if d.y < 0 else 1.0), d.z * r3[2])) * k, d)
    for j in range(rings):
        for i in range(seg):
            q = [ball[j, i], ball[j, (i + 1) % seg], ball[j + 1, (i + 1) % seg], ball[j + 1, i]]
            if j == 0:
                q = [q[0], q[2], q[3]]
            elif j == rings - 1:
                q = q[:3]
            p, n = [x[0] for x in q], [x[1] for x in q]
            mid = sum(n, Vector())
            # 上は日なた、下は陰
            col = [tuple(tone * (1.02 + 0.50 * d.y) for _ in range(3)) for d in n]
            s.face(p, col, LEAF, [wrap(x, mid, 0.75) for x in p], n)
    for i in range(leaves):
        a, h = r.uniform(0, 6.283), r.uniform(-0.45, 0.75)
        d = Vector((math.cos(a) * math.sqrt(1 - h * h), h, math.sin(a) * math.sqrt(1 - h * h)))
        root = c + Vector((d.x * r3[0], d.y * r3[1], d.z * r3[2])) * 0.92
        side = d.cross(Vector((0, 1, 0))).normalized() * 0.07 * r3[0] ** 0.5
        tip = root + d * r.uniform(0.20, 0.34) * r3[0] ** 0.5 + Vector((0, -0.07, 0))
        g = tone * r.uniform(0.75, 1.1)
        s.face([root - side, root + side, tip], [(0.26 * g, 0.36 * g, 0.22 * g)] * 2 + [(0.50 * g, 0.64 * g, 0.40 * g)], n=[d] * 3, both=True)


def limb(s, path, seg=7):
    """曲がった幹や枝。path は (中心, 太さ)。"""
    ring = []
    for i, (p, r) in enumerate(path):
        a = Vector(path[max(i - 1, 0)][0])
        b = Vector(path[min(i + 1, len(path) - 1)][0])
        up = (b - a).normalized()
        x = up.cross(Vector((0, 0, 1))).normalized()
        z = x.cross(up)
        ring.append([(Vector(p) + (x * math.cos(k / seg * 6.283) + z * math.sin(k / seg * 6.283)) * r) for k in range(seg)])
    high = 0.0
    for i in range(len(path) - 1):
        a, b = Vector(path[i][0]), Vector(path[i + 1][0])
        low, high = high, high + (b - a).length * 0.42
        for k in range(seg):
            m = (k + 1) % seg
            q = [ring[i][k], ring[i][m], ring[i + 1][m], ring[i + 1][k]]
            n = [q[0] - a, q[1] - a, q[2] - b, q[3] - b]
            if (q[1] - q[0]).cross(q[2] - q[0]).dot(n[0]) < 0:
                q, n = q[::-1], n[::-1]
                uv = [(k / seg, -high), ((k + 1) / seg, -high), ((k + 1) / seg, -low), (k / seg, -low)]
            else:
                uv = [(k / seg, -low), ((k + 1) / seg, -low), ((k + 1) / seg, -high), (k / seg, -high)]
            c = [tuple([0.72 + 0.30 * min(1.0, max(0.0, p.y) / 0.8)] * 3) for p in q]
            s.face(q, c, BARK, uv, n)


def tree(kind):
    """ユーカリ。曲がった白い幹が枝分かれし、枝先ごとに平たい葉のかたまりが付く。"""
    s = Shape()
    if kind == 0:
        limb(s, [((0, -0.1, 0), 0.34), ((0.03, 0.25, 0), 0.21), ((0.14, 1.2, 0.04), 0.16), ((0.02, 2.1, 0), 0.14), ((0.10, 3.4, 0), 0.07)], 8)
        limb(s, [((0.06, 1.75, 0), 0.10), ((0.55, 2.35, 0.12), 0.075), ((0.95, 3.05, 0.20), 0.04)], 5)
        limb(s, [((0.03, 2.1, 0), 0.09), ((-0.45, 2.6, -0.10), 0.065), ((-0.90, 3.25, -0.20), 0.035)], 5)
        tufts = [((0.10, 3.85, 0), (1.0, 0.62, 0.9)), ((1.05, 3.25, 0.2), (0.72, 0.42, 0.62)), ((-1.0, 3.45, -0.2), (0.74, 0.44, 0.64)), ((0.35, 3.15, -0.55), (0.55, 0.34, 0.5))]
    else:
        limb(s, [((0, -0.1, 0), 0.30), ((-0.04, 0.25, 0), 0.18), ((-0.22, 1.5, 0), 0.14), ((-0.05, 2.7, 0.05), 0.12), ((-0.12, 4.3, 0), 0.06)], 8)
        limb(s, [((-0.10, 2.4, 0), 0.09), ((-0.65, 3.0, 0.15), 0.06), ((-0.95, 3.8, 0.2), 0.035)], 5)
        limb(s, [((-0.06, 2.9, 0), 0.08), ((0.42, 3.4, -0.1), 0.06), ((0.80, 4.05, -0.15), 0.035)], 5)
        tufts = [((-0.12, 4.75, 0), (0.95, 0.60, 0.85)), ((-1.05, 4.05, 0.2), (0.70, 0.42, 0.60)), ((0.90, 4.25, -0.15), (0.74, 0.46, 0.64)), ((-0.35, 3.75, -0.5), (0.5, 0.30, 0.46))]
    for i, (c, r3) in enumerate(tufts):
        clump(s, c, r3, 100 * kind + i, 0.88 + 0.10 * (i % 3))
    return s


def bush():
    s = Shape()
    for i, (x, z, r) in enumerate([(0.0, 0.0, 0.44), (0.40, 0.10, 0.30), (-0.36, 0.16, 0.34), (0.05, -0.34, 0.28)]):
        clump(s, (x, r * 0.62, z), (r, r * 0.88, r), 30 + i, 0.82 + 0.12 * (i % 3), 8, 5, 9)
    return s


def mound():
    """巣の入口がある、赤土の盛り土。石と草の株がまざる。"""
    s = Shape()
    r = random.Random(3)
    seg, rings = 18, 10
    ball = {}
    for j in range(rings + 1):
        for i in range(seg):
            a, b = i / seg * 2 * math.pi, j / rings * math.pi * 0.62
            d = Vector((math.cos(a) * math.sin(b), math.cos(b), math.sin(a) * math.sin(b)))
            k = 1.0 if j == 0 else r.uniform(0.955, 1.05)
            ball[j, i] = (Vector((d.x * 3.4, -0.3 + d.y * 2.35, 1.9 + d.z * 2.2)) + d * (k - 1) * 2.4, d)
    for j in range(rings):
        for i in range(seg):
            q = [ball[j, i], ball[j, (i + 1) % seg], ball[j + 1, (i + 1) % seg], ball[j + 1, i]]
            q = [q[0], q[2], q[3]] if j == 0 else q
            p, n = [x[0] for x in q], [x[1] for x in q]
            s.face(p, [tuple([0.78 + 0.34 * max(0.0, d.y)] * 3) for d in n], SOIL, [wrap(x, sum(n, Vector()), 0.55) for x in p], n)
    # 掘り出した土が、入口を囲む
    for i in range(11):
        a = -0.35 + i / 10 * (math.pi + 0.7)
        c, k = Vector((math.cos(a) * 0.80, 0.52 + math.sin(a) * 0.70, 0.02)), r.uniform(0.17, 0.25)
        q = {}
        for j in range(6):
            for m in range(7):
                u, w = m / 7 * 6.283, j / 5 * math.pi
                d = Vector((math.cos(u) * math.sin(w), math.cos(w), math.sin(u) * math.sin(w)))
                q[j, m] = (c + Vector((d.x * k, d.y * k, d.z * k * 1.25)) * r.uniform(0.86, 1.12), d)
        for j in range(5):
            for m in range(7):
                g = [q[j, m], q[j, (m + 1) % 7], q[j + 1, (m + 1) % 7], q[j + 1, m]]
                s.face([x[0] for x in g], [tuple([0.72 + 0.25 * x[1].y] * 3) for x in g], SOIL, [wrap(x[0], sum((y[1] for y in g), Vector()), 0.8) for x in g], [x[1] for x in g])
    for x, z, k, seed in ((-1.55, 0.28, 0.34, 5), (1.60, 0.35, 0.28, 6), (1.95, 0.75, 0.40, 8)):
        stone(s, seed, (x, 0.15, z), (k, k * 1.6, k), 9)
    return s


def cube():
    """四角いフン。面は平らで、角だけを細く落とす。"""
    s = Shape()
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    r = random.Random(4)
    for v in bm.verts:
        v.co = Vector(((v.co.x + r.uniform(-0.02, 0.02)) * 0.64, (v.co.y + 0.5) * 0.60, (v.co.z + r.uniform(-0.02, 0.02)) * 0.64))
    flat = set(bmesh.ops.bevel(bm, geom=bm.edges[:], offset=0.035, segments=1, affect="EDGES", profile=0.5)["faces"])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        n = f.normal
        if n.y < -0.5:
            continue
        # 上の面を明るく、横の面を暗くして、角を見せる
        k = 1.35 if f in flat and n.y > -0.1 else (1.12 if n.y > 0.9 else 0.80)
        q = [v.co.copy() for v in f.verts]
        s.face(q, (k, k, k), DUNG, [wrap(p, n, 0.9) for p in q])
    bm.free()
    return s


def outward(s):
    """面の表が、頂点の向きの側になるようそろえる(両面の葉は、そのまま)。"""
    out = []
    for q, tex, uv in s.f:
        a, b, c = (s.v[i][0] for i in q)
        if tex and (b - a).cross(c - a).dot(s.v[q[0]][1] + s.v[q[1]][1] + s.v[q[2]][1]) < 0:
            q, uv = (q[0], q[2], q[1]), (uv[0], uv[2], uv[1])
        out.append((q, tex, uv))
    s.f = out


def export(all):
    out = bytearray([len(all)])
    for name, s in all.items():
        outward(s)
        # 同じ頂点をまとめる
        seen, vs, remap = {}, [], []
        for p, n, c in s.v:
            key = struct.pack("<3h3b3B", *(round(x * 4096) for x in p), *(round(x * 127) for x in n), *(max(0, min(255, round(x * 127))) for x in c))
            if key not in seen:
                seen[key] = len(vs)
                vs.append(key)
            remap.append(seen[key])
        out += struct.pack("<B", len(name)) + name.encode() + struct.pack("<HH", len(vs), len(s.f)) + b"".join(vs)
        for q, tex, uv in s.f:
            out += struct.pack("<3HB", *(remap[i] for i in q), tex)
            if tex:
                # 画像はくり返すので、大きな値は 0 の近くへ戻す
                du, dv = math.floor(uv[0][0]), math.floor(uv[0][1])
                out += struct.pack("<6h", *(round(x * 4096) for a, b in uv for x in (a - du, b - dv)))
        print("部品", name, len(vs), "点", len(s.f), "面")
    open(f"{ROOT}/assets/scenery.bin", "wb").write(out)


pictures()
export({**{f"rock{i}": rock(k) for i, k in enumerate((3, 11, 24))}, **{f"grass{i}": grass(i + 1) for i in range(3)}, "tree0": tree(0), "tree1": tree(1), "bush": bush(), "mound": mound(), "cube": cube()})
