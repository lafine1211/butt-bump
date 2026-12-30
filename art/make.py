"""ウォンバットとディンゴを作り、ゲーム用の部品と .blend を書き出す。

使い方: Blender -b --factory-startup --python art/make.py
座標はゲームと同じ(x 右、y 上、z 前)で書き、Blender では z が上になるよう置きかえる。
"""
import math
import os
import struct

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector
from mathutils.bvhtree import BVHTree

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
B = Matrix(((1, 0, 0), (0, 0, -1), (0, 1, 0)))  # ゲーム → Blender
G = B.transposed()

for o in list(bpy.data.objects):
    bpy.data.objects.remove(o)


def mix(a, b, t):
    t = max(0.0, min(1.0, t))
    t = t * t * (3 - 2 * t)
    return tuple(p + (q - p) * t for p, q in zip(a, b))


def add_ball(c, r, rot=(0, 0, 0), seg=24, rings=14, tip=0.0):
    """楕円体。tip を上げると、上の先がとがる。"""
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=rings, radius=1)
    o = bpy.context.object
    m = Euler(rot).to_matrix()
    for v in o.data.vertices:
        p = G @ v.co
        k = 1 - tip * max(0.0, p.y)
        v.co = B @ (m @ Vector((p.x * r[0] * k, p.y * r[1], p.z * r[2] * k)) + Vector(c))
    o.data.shade_smooth()
    return o


def paint(o, f):
    """頂点の場所から色を決める。"""
    a = o.data.color_attributes.get("Col") or o.data.color_attributes.new("Col", "FLOAT_COLOR", "POINT")
    for i, v in enumerate(o.data.vertices):
        c = f(G @ v.co) if callable(f) else f
        a.data[i].color = (*c, 1)
    return o


def join(objs, name):
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    if len(objs) > 1:
        bpy.ops.object.join()
    o = bpy.context.object
    o.name = o.data.name = name
    return o


def fuse(objs, name, faces, voxel=0.022, smooth=8):
    """かたまりを 1 つの皮につなぎ、なめらかにして、面を減らす。"""
    o = join(objs, name)
    for kind, conf in [("REMESH", dict(mode="VOXEL", voxel_size=voxel)), ("SMOOTH", dict(factor=0.5, iterations=smooth))]:
        m = o.modifiers.new(kind, kind)
        for k, v in conf.items():
            setattr(m, k, v)
        bpy.ops.object.modifier_apply(modifier=m.name)
    m = o.modifiers.new("D", "DECIMATE")
    m.ratio = min(1.0, faces / sum(len(p.vertices) - 2 for p in o.data.polygons))
    m.use_symmetry, m.symmetry_axis = True, "X"
    bpy.ops.object.modifier_apply(modifier=m.name)
    o.data.shade_smooth()
    return o


class Face:
    """顔の表面に、目や鼻をはりつける。"""

    def __init__(self, skin):
        me = skin.data
        self.t = BVHTree.FromPolygons([G @ v.co for v in me.vertices], [p.vertices for p in me.polygons])
        self.parts = []

    def on(self, x, y, r, c, rise=0.0, spin=0.0, seg=9, rings=6, lay=0.5):
        hit, n, _, _ = self.t.ray_cast(Vector((x, y, 3)), Vector((0, 0, -1)))
        if hit is None:
            raise RuntimeError(f"顔の外: {x} {y}")
        if n.z < 0:
            n = -n
        # 面の向きに寝かせる。ふつうは、前からも見えるよう半分だけ
        n = (n * lay + Vector((0, 0, 1)) * (1 - lay)).normalized()
        q = Vector((0, 0, 1)).rotation_difference(n).to_matrix() @ Euler((0, 0, spin)).to_matrix()
        o = add_ball((0, 0, 0), r, seg=seg, rings=rings)
        # 顔に埋まって見えない裏側は、描く手間を減らすために削る
        bm = bmesh.new()
        bm.from_mesh(o.data)
        bmesh.ops.delete(bm, geom=[v for v in bm.verts if (G @ v.co).z < -0.35 * r[2]], context="VERTS")
        bm.to_mesh(o.data)
        bm.free()
        for v in o.data.vertices:
            v.co = B @ (q @ (G @ v.co) + hit + n * rise)
        self.parts.append(paint(o, c))

    def pair(self, x, y, r, c, rise=0.0, spin=0.0, **k):
        for s in (-1, 1):
            self.on(s * x, y, r, c, rise, s * spin, **k)


BLACK, WHITE, PINK = (0.05, 0.035, 0.05), (1.45, 1.45, 1.45), (1.0, 0.50, 0.50)


def copy(o):
    n = o.copy()
    n.data = o.data.copy()
    bpy.context.collection.objects.link(n)
    return n


FACE_AT, FACE_WIDE = (0.5, 0.49), 0.86  # 顔の画像での鼻の位置と、画像の幅が頭の何 m にあたるか


# 貼る画像。番号は 1 から
SKINS = ["fur", "face", "fox_fur", "dingo_fur", "pale_fur", "eagle_feather", "eagle_wing"]


def skin_uv(o, face=False, pick=lambda p: "fur", k=1 / 1.15, down=0.0):
    """毛の画像を貼る。面の向きごとに平らに当て、毛並みは頭からお尻へ、お尻では下へ流す。顔は正面から映す。"""
    me = o.data
    tex = me.attributes.new("Tex", "INT", "FACE")
    uv = me.uv_layers.new(name="UVMap")
    for f in me.polygons:
        n = G @ f.normal
        c = G @ f.center
        front = face and n.z > 0.22
        tex.data[f.index].value = SKINS.index("face" if front else pick(c)) + 1
        for l in f.loop_indices:
            p = G @ me.vertices[me.loops[l].vertex_index].co
            if front:
                u, v = FACE_AT[0] + p.x / FACE_WIDE, FACE_AT[1] - p.y / FACE_WIDE
            elif abs(n.y) > max(abs(n.x), abs(n.z)):
                u, v = p.x * k, -p.z * k
            elif abs(n.x) > abs(n.z):
                # わき腹は、後ろ下がりに流す
                u, v = (p.y - p.z * 0.45) * k * 0.9, (-p.z - p.y * 0.45) * k * 0.9
            else:
                u, v = p.x * k, -p.y * k
            uv.data[l].uv = (u, 1 - v - down)
    return o


def wombat():
    """本物のヒメウォンバットの形: 腰がいちばん高い一枚の丸い背中、切り立った広いお尻、低い頭、小さな耳、短い足。"""
    # 毛の画像に掛ける色
    fur, light, dark = (1.0, 1.0, 1.0), (1.75, 1.62, 1.35), (0.74, 0.71, 0.70)
    body = fuse(
        [add_ball((0, 0.57, -0.28), (0.45, 0.45, 0.47)),
         add_ball((0, 0.47, -0.45), (0.42, 0.38, 0.35)),   # 切り立ったお尻
         add_ball((0, 0.54, 0.08), (0.42, 0.41, 0.46)),
         add_ball((0, 0.48, 0.40), (0.36, 0.33, 0.34)),
         add_ball((0, 0.29, -0.12), (0.40, 0.20, 0.55))],  # 地面に近いおなか
        "wombat_body", 520, smooth=4)

    def fur_at(p):
        c = mix(fur, dark, (p.y - 0.55) / 0.45 * 0.60)
        # お尻のすそと、おなかの毛は明るい
        low = (0.42 - p.y) / 0.30 + max(0.0, -p.z - 0.45) * 0.8
        return mix(c, light, low)
    paint(body, fur_at)

    skin_uv(body)

    skin = fuse(
        [add_ball((0, 0, 0.0), (0.345, 0.29, 0.34)), add_ball((0, -0.075, 0.26), (0.215, 0.165, 0.18)), add_ball((0, 0.01, 0.40), (0.095, 0.075, 0.075))]
        + [add_ball((s * 0.17, -0.09, 0.10), (0.17, 0.165, 0.20)) for s in (-1, 1)]
        + [add_ball((s * 0.215, 0.275, -0.05), (0.095, 0.145, 0.06), (0, 0, -s * 0.30), tip=0.55) for s in (-1, 1)],
        "wombat_skin", 600, voxel=0.018, smooth=3)
    # 光の当たる鼻先が白くならないよう、鼻だけ暗くする
    paint(skin, lambda p: mix((0.42, 0.40, 0.42), fur, (math.dist((p.x, p.y * 1.2, p.z), (0, 0.02, 0.47)) - 0.085) / 0.05))
    skin_uv(skin, True)

    def head(kind):
        f = Face(skin)
        f.pair(0.225, 0.285, (0.045, 0.075, 0.025), (0.62, 0.44, 0.40), 0.0, -0.30)  # 耳の中
        # 目は、顔の面に沿わせて薄く付ける
        ex, ey = 0.180, 0.140
        flat = dict(rise=0.001, lay=0.92)
        if kind == 0:
            f.pair(ex, ey, (0.050, 0.056, 0.014), BLACK, seg=12, rings=6, **flat)
            for s in (-1, 1):
                f.on(s * ex - 0.012, ey + 0.020, (0.016, 0.017, 0.006), WHITE, rise=0.013, lay=0.92)
        elif kind == 1:  # 必死: > <
            for s in (-1, 1):
                for d in (-1, 1):
                    f.on(s * ex, ey + d * 0.024, (0.058, 0.014, 0.012), BLACK, spin=-s * d * 0.50, **flat)
        elif kind == 2:  # にっこり: ^ ^
            for s in (-1, 1):
                for d in (-1, 1):
                    f.on(s * ex + d * 0.027, ey, (0.041, 0.014, 0.012), BLACK, spin=-d * 0.70, **flat)
        else:  # 目を回した: × ×
            for s in (-1, 1):
                for d in (-1, 1):
                    f.on(s * ex, ey, (0.058, 0.014, 0.012), BLACK, spin=d * 0.78, **flat)
        return join([copy(skin)] + f.parts, f"wombat_head{kind}")

    heads = [head(k) for k in range(4)]
    bpy.data.objects.remove(skin)
    leg = fuse([add_ball((0, -0.06, 0), (0.15, 0.18, 0.16)), add_ball((0, -0.19, 0.05), (0.145, 0.075, 0.17))], "wombat_leg", 130, smooth=2)
    paint(leg, lambda p: mix(fur, dark, (0.02 - p.y) / 0.15))
    skin_uv(leg)
    claws = [paint(add_ball((x, -0.225, 0.20), (0.022, 0.020, 0.05), seg=6, rings=4), (0.95, 0.85, 0.72)) for x in (-0.08, 0, 0.08)]
    leg = join([leg] + claws, "wombat_leg")
    # 毛に隠れて、ほとんど見えないしっぽ
    tail = paint(add_ball((0, 0, 0), (0.05, 0.045, 0.05), seg=6, rings=5), fur)
    tail.name = "wombat_tail"
    return [body] + heads + [leg, tail]


GOLD = (1.30, 0.80, 0.16)


def eyes(f, x, y, r, pupil):
    """顔の面に沿わせた、黒い縁取りの金色の目。"""
    for s in (-1, 1):
        f.on(s * x, y, (r, r * 0.95, 0.012), BLACK, rise=0.001, lay=0.8, seg=10, rings=6)
        f.on(s * x, y, (r * 0.76, r * 0.74, 0.008), GOLD, rise=0.009, lay=0.8, seg=10, rings=6)
        f.on(s * (x - r * 0.12), y, (pupil, pupil * 1.15, 0.006), BLACK, rise=0.015, lay=0.8, seg=8, rings=5)
        f.on(s * (x - r * 0.12) - 0.012, y + 0.018, (0.012, 0.012, 0.005), WHITE, rise=0.020, lay=0.8, seg=6, rings=4)


def squint(f, x, y, kind, slant):
    for s in (-1, 1):
        for d in (-1, 1):
            if kind == 2:
                f.on(s * x + d * 0.028, y, (0.045, 0.016, 0.014), BLACK, rise=0.002, spin=-d * slant, lay=0.8)
            else:
                f.on(s * x, y, (0.070, 0.017, 0.014), BLACK, rise=0.002, spin=d * 0.78, lay=0.8)


def canine(who, dark, sock, ear):
    """ディンゴとキツネ。色と耳の大きさだけが違う。"""
    fur, plain = f"{who}_fur", (1.0, 1.0, 1.0)
    body = fuse([
        add_ball((0, 0.80, 0.24), (0.27, 0.30, 0.36)), add_ball((0, 0.80, -0.22), (0.21, 0.22, 0.42)),
        add_ball((0, 1.04, 0.46), (0.17, 0.26, 0.17), (0.5, 0, 0))], f"{who}_body", 420, smooth=6)
    paint(body, plain)
    skin_uv(body, pick=lambda p: "pale_fur" if 0.74 - p.y + max(0.0, p.z - 0.15) * 0.75 > 0.08 else fur)
    skin = fuse(
        [add_ball((0, 0.02, 0.0), (0.36, 0.31, 0.29)), add_ball((0, -0.10, 0.30), (0.155, 0.125, 0.27))]
        + [add_ball((s * 0.22, -0.10, 0.06), (0.18, 0.16, 0.18)) for s in (-1, 1)]
        + [add_ball((s * 0.25, 0.34, -0.03), (0.15 * ear, 0.31 * ear, 0.07), (0, 0, -s * 0.32), tip=0.9) for s in (-1, 1)],
        f"{who}_skin", 640, voxel=0.018, smooth=3)
    paint(skin, plain)
    # 口のまわりと頬は白い毛。鼻すじは体の色
    skin_uv(skin, pick=lambda p: "pale_fur" if p.y < -0.01 - max(0.0, 0.10 - abs(p.x)) * 0.5 else fur)

    def head(kind):
        f = Face(skin)
        f.pair(0.262, 0.39, (0.07, 0.17, 0.022), PINK, 0.0, -0.32)
        # 鼻先のまるい鼻
        nose = [paint(add_ball((0, -0.03, 0.56), (0.075, 0.062, 0.06), seg=10, rings=6), BLACK),
                paint(add_ball((-0.02, 0.012, 0.60), (0.022, 0.014, 0.014), seg=6, rings=5), WHITE)]
        ex, ey = 0.135, 0.115
        if kind in (0, 1):
            eyes(f, ex, ey, 0.066 if kind == 0 else 0.080, 0.028 if kind == 0 else 0.018)
        else:
            squint(f, ex, ey, kind, 0.7)
        # 太い眉: ふだんは悪だくみ、びっくりすると八の字
        f.pair(ex + 0.005, 0.245 if kind != 1 else 0.262, (0.080, 0.022, 0.014), dark, 0.002, {0: 0.42, 1: -0.45, 2: -0.2, 3: -0.4}[kind])
        # 口と舌。鼻先の下に付ける
        gape = {0: 0.030, 1: 0.095, 2: 0.055, 3: 0.060}[kind]
        mouth = [paint(add_ball((0, -0.185 - gape * 0.6, 0.38), (0.10, gape + 0.02, 0.13), (0.15, 0, 0), seg=8, rings=6), (0.40, 0.08, 0.10)),
                 paint(add_ball((0.055, -0.235 - gape, 0.44), (0.045, 0.085, 0.028), (0.25, 0, 0.18), seg=8, rings=6), (1.15, 0.42, 0.45))]
        mouth += [paint(add_ball((s * 0.075, -0.205, 0.45), (0.018, 0.042, 0.018), seg=6, rings=5), WHITE) for s in (-1, 1)]
        return join([copy(skin)] + f.parts + nose + mouth, f"{who}_head{kind}")

    heads = [head(k) for k in range(4)]
    bpy.data.objects.remove(skin)
    leg = fuse([add_ball((0, -0.08, 0), (0.095, 0.17, 0.11)), add_ball((0, -0.32, 0), (0.06, 0.27, 0.065)), add_ball((0, -0.56, 0.05), (0.095, 0.065, 0.14))],
               f"{who}_leg", 130, voxel=0.02, smooth=2)
    paint(leg, lambda p: mix(sock, plain, (p.y + 0.46) / 0.12) if sock else plain)
    skin_uv(leg, pick=lambda p: fur if sock or p.y > -0.42 else "pale_fur")
    tail = fuse([add_ball((0, 0, -0.10), (0.06, 0.06, 0.16)), add_ball((0, 0.02, -0.36), (0.13, 0.13, 0.25))], f"{who}_tail", 130, smooth=3)
    paint(tail, plain)
    skin_uv(tail, pick=lambda p: "pale_fur" if p.z < -0.42 else fur)
    return [body] + heads + [leg, tail]


def eagle():
    fur, light, gold = (0.90, 0.86, 0.84), (1.5, 1.32, 1.0), (1.25, 0.85, 0.18)
    feather = dict(pick=lambda p: "eagle_feather", k=1 / 0.80)
    quill = dict(pick=lambda p: "eagle_wing", k=1 / 0.60, down=0.40)
    body = fuse([add_ball((0, 0.52, 0), (0.30, 0.36, 0.32)), add_ball((0, 0.50, -0.26), (0.18, 0.18, 0.28))], "eagle_body", 260, smooth=4)
    paint(body, lambda p: mix(fur, light, (p.z - 0.02) / 0.25))
    skin_uv(body, **feather)
    skin = fuse([add_ball((0, 0, 0), (0.29, 0.28, 0.27)), add_ball((0, -0.12, -0.06), (0.24, 0.16, 0.22))]
                + [add_ball((x, 0.27, -0.06), (0.035, 0.13, 0.05), (-0.5, 0, -x * 3)) for x in (-0.07, 0, 0.07)], "eagle_skin", 380, voxel=0.016, smooth=2)
    paint(skin, lambda p: mix(light, fur, (0.06 - p.y) / 0.2))
    skin_uv(skin, **feather)

    def head(kind):
        f = Face(skin)
        ex, ey = 0.115, 0.06
        if kind in (0, 1):
            eyes(f, ex, ey, 0.068 if kind == 0 else 0.080, 0.028 if kind == 0 else 0.018)
        else:
            squint(f, ex, ey, kind, 0.35)
        f.pair(ex, 0.155, (0.085, 0.024, 0.016), (0.16, 0.09, 0.07), 0.002, 0.45 if kind != 1 else -0.4)
        beak = [paint(add_ball((0, -0.055, 0.30), (0.075, 0.065, 0.15), (0.35, 0, 0), seg=10, rings=6), gold),
                paint(add_ball((0, -0.125, 0.39), (0.035, 0.07, 0.04), seg=8, rings=5), gold)]
        return join([copy(skin)] + f.parts + beak, f"eagle_head{kind}")

    heads = [head(k) for k in range(4)]
    bpy.data.objects.remove(skin)
    leg = join([paint(add_ball((0, -0.08, 0), (0.035, 0.13, 0.035), seg=6, rings=5), gold)]
               + [paint(add_ball((x, -0.19, 0.05), (0.025, 0.025, 0.08), (0, x * 5, 0), seg=6, rings=4), gold) for x in (-0.05, 0, 0.05)], "eagle_leg")
    tail = paint(add_ball((0, 0, -0.14), (0.16, 0.03, 0.20), seg=8, rings=5), fur)
    skin_uv(tail, **quill)
    tail.name = "eagle_tail"
    # 右の翼。つけ根が原点で、x の向きに伸びる
    wing = join([add_ball((0.30, 0, 0.02), (0.34, 0.045, 0.17), seg=10, rings=6)]
                + [add_ball((0.34 + 0.13 * k, -0.01, -0.10 + 0.025 * k), (0.07, 0.025, 0.22), (0, -0.25 * k, 0), seg=6, rings=5) for k in range(3)], "eagle_wing")
    paint(wing, lambda p: mix(fur, light, (-0.10 - p.z) / 0.15))
    skin_uv(wing, **quill)
    return [body] + heads + [leg, tail, wing]


def export(objs):
    out = bytearray([len(objs)])
    for o in objs:
        me = o.data
        me.calc_loop_triangles()
        col = me.color_attributes["Col"].data
        name = o.name.encode()
        out += struct.pack("<B", len(name)) + name + struct.pack("<HH", len(me.vertices), len(me.loop_triangles))
        for i, v in enumerate(me.vertices):
            p, n = G @ v.co, G @ v.normal
            out += struct.pack("<3h3b3B", *(round(c * 8192) for c in p), *(round(c * 127) for c in n), *(max(0, min(255, round(c * 127))) for c in col[i].color[:3]))
        tex, uv = me.attributes.get("Tex"), me.uv_layers.get("UVMap")
        for t in me.loop_triangles:
            kind = tex.data[t.polygon_index].value if tex else 0
            out += struct.pack("<3HB", *t.vertices, kind)
            if kind:
                out += struct.pack("<6h", *(round(q * 4096) for l in t.loops for q in (uv.data[l].uv[0], 1 - uv.data[l].uv[1])))
        print("部品", o.name, len(me.vertices), "点", len(me.loop_triangles), "面")
    open(f"{ROOT}/assets/beasts.bin", "wb").write(out)


parts = (
    wombat()
    + canine("dingo", (0.36, 0.17, 0.09), None, 1.0)
    + canine("fox", (0.16, 0.07, 0.07), (0.20, 0.20, 0.26), 1.25)
    + eagle()
)
export(parts)

# 見て直せるよう、組み立てた姿を .blend に残す
mat = bpy.data.materials.new("fur")
mat.use_nodes = True
nodes = mat.node_tree.nodes
links = mat.node_tree.links
attr = nodes.new("ShaderNodeVertexColor")
attr.layer_name = "Col"
kind = nodes.new("ShaderNodeAttribute")
kind.attribute_name = "Tex"
last = attr.outputs[0]
for i, name in enumerate(SKINS, 1):
    im = nodes.new("ShaderNodeTexImage")
    im.image = bpy.data.images.load(f"{ROOT}/art/textures/{name}.png")
    im.image.pack()
    mul = nodes.new("ShaderNodeMixRGB")
    mul.blend_type, mul.inputs[0].default_value = "MULTIPLY", 1.0
    links.new(attr.outputs[0], mul.inputs[1])
    links.new(im.outputs[0], mul.inputs[2])
    same = nodes.new("ShaderNodeMath")
    same.operation = "COMPARE"
    same.inputs[1].default_value, same.inputs[2].default_value = i, 0.1
    links.new(kind.outputs["Fac"], same.inputs[0])
    pick = nodes.new("ShaderNodeMixRGB")
    links.new(same.outputs[0], pick.inputs[0])
    links.new(last, pick.inputs[1])
    links.new(mul.outputs[0], pick.inputs[2])
    last = pick.outputs[0]
links.new(last, next(n for n in nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"])
CANINE = dict(head=(0, 1.30, 0.56), tail=(0, 0.88, -0.56), legs=[(-0.16, 0.62, 0.34), (0.16, 0.62, 0.34), (-0.14, 0.62, -0.44), (0.14, 0.62, -0.44)])
PLACE = {
    "wombat": dict(head=(0, 0.62, 0.70), tail=(0, 0.50, -0.70), legs=[(-0.23, 0.26, 0.40), (0.23, 0.26, 0.40), (-0.26, 0.26, -0.42), (0.26, 0.26, -0.42)], x=0),
    "dingo": dict(CANINE, x=2),
    "fox": dict(CANINE, x=4),
    "eagle": dict(head=(0, 0.98, 0.08), tail=(0, 0.46, -0.48), legs=[(-0.12, 0.22, 0.04), (0.12, 0.22, 0.04)], x=6, wing=(0.24, 0.64, 0)),
}
for o in parts:
    o.data.materials.clear()
    o.data.materials.append(mat)
    who, part = o.name.split("_")
    p = PLACE[who]
    base = Vector((p["x"], 0, 0))
    if part == "leg":
        for at in p["legs"][1:]:
            copy(o).location = B @ (base + Vector(at))
        o.location = B @ (base + Vector(p["legs"][0]))
    elif part.startswith("head"):
        o.location = B @ (base + Vector(p["head"]))
        if part != "head0":
            o.location.z += 1.2 * int(part[-1])
    elif part == "wing":
        o.location = B @ (base + Vector(p["wing"]))
    elif part == "tail":
        o.location = B @ (base + Vector(p["tail"]))
    else:
        o.location = B @ base
bpy.ops.wm.save_as_mainfile(filepath=f"{ROOT}/art/beasts.blend")
