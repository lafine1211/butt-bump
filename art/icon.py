"""アプリのアイコンを作る。art/build.sh のあとに、Blender の画面なしで動かす。

Blender -b --factory-startup art/beasts.blend --python art/icon.py
このあと art/icon_text.py で文字を重ねる。
"""
import math
import os
import bmesh
import bpy
from mathutils import Vector

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
COAT = (0.170, 0.128, 0.093)  # 毛の画像の平均の色に合わせる
scene = bpy.context.scene
for o in list(bpy.data.objects):
    if not o.name.startswith("wombat_") or o.name in ("wombat_head0", "wombat_head1", "wombat_head3", "wombat_tail"):
        bpy.data.objects.remove(o)

# お尻をこちらへ向けて、笑って振り返る
head = bpy.data.objects["wombat_head2"]
head.location = (0.10, -0.62, 0.92)
head.rotation_euler = (math.radians(-6), 0, math.radians(138))

# 小さくても形がはっきり見えるよう、アイコンだけは毛の画像を使わず、つるっとした一色にする
mat = bpy.data.materials["fur"]
tree = mat.node_tree
skin = next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED")
kind = next(n for n in tree.nodes if n.type == "ATTRIBUTE")
tint = next(n for n in tree.nodes if n.type == "VERTEX_COLOR")
plain = tree.nodes.new("ShaderNodeMixRGB")
plain.blend_type, plain.inputs[0].default_value = "MULTIPLY", 1.0
plain.inputs[2].default_value = (*COAT, 1)
tree.links.new(tint.outputs[0], plain.inputs[1])
some = tree.nodes.new("ShaderNodeMath")
some.operation = "GREATER_THAN"
some.inputs[1].default_value = 0.5
tree.links.new(kind.outputs["Fac"], some.inputs[0])
pick = tree.nodes.new("ShaderNodeMixRGB")
tree.links.new(some.outputs[0], pick.inputs[0])
tree.links.new(tint.outputs[0], pick.inputs[1])
tree.links.new(plain.outputs[0], pick.inputs[2])
tree.links.new(pick.outputs[0], skin.inputs["Base Color"])
skin.inputs["Roughness"].default_value, skin.inputs["Specular IOR Level"].default_value = 0.55, 0.25


def ink(name, color, rough):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    n.inputs["Base Color"].default_value = (*color, 1)
    n.inputs["Roughness"].default_value = rough
    return m


# ゲーム用の細い目は外す
bm = bmesh.new()
bm.from_mesh(head.data)
tex, col = bm.faces.layers.int["Tex"], bm.verts.layers.float_color["Col"]
bmesh.ops.delete(bm, geom=[f for f in bm.faces if f[tex] == 0 and f.verts[0][col][0] < 0.2], context="FACES")
bm.to_mesh(head.data)
bm.free()

# 鼻と口と目は画像に描いてあるので、アイコンでは立体で付ける
black = ink("ink", (0.012, 0.008, 0.010), 0.35)
bpy.ops.mesh.primitive_uv_sphere_add(segments=32, ring_count=16)
nose = bpy.context.object
nose.data.shade_smooth()
nose.data.materials.append(black)
nose.parent, nose.location, nose.scale = head, (0, -0.445, 0.02), (0.115, 0.055, 0.080)


def line(points, width):
    """顔の表面に沿わせた線。点は、正面から見た (x, y)。"""
    c = bpy.data.curves.new("line", "CURVE")
    c.dimensions, c.bevel_depth, c.bevel_resolution, c.use_fill_caps = "3D", width, 6, True
    sp = c.splines.new("POLY")
    sp.points.add(len(points) - 1)
    for q, (x, y) in zip(sp.points, points):
        ok, hit, n, _ = head.ray_cast(Vector((x, -3, y)), Vector((0, 1, 0)))
        q.co = (*(hit if ok else Vector((x, -0.3, y))), 1)
    c.materials.append(black)
    o = bpy.data.objects.new("line", c)
    scene.collection.objects.link(o)
    o.parent = head


arc = [math.pi * i / 16 for i in range(17)]
for s in (-1, 1):
    line([(s * 0.18 + 0.062 * math.cos(a), 0.125 + 0.052 * math.sin(a)) for a in arc], 0.0135)
    line([(s * 0.048 + 0.048 * math.cos(a), -0.115 - 0.038 * math.sin(a)) for a in arc], 0.0095)
for o in scene.objects:
    if o.name.startswith("wombat_body"):
        # 粗い面のでこぼこが残らないよう、細かい面に作り直してならす
        m = o.modifiers.new("V", "REMESH")
        m.mode, m.voxel_size, m.use_smooth_shade = "VOXEL", 0.025, True
        m = o.modifiers.new("R", "SMOOTH")
        m.factor, m.iterations = 0.5, 90
        o.data.materials.clear()
        o.data.materials.append(ink("coat", COAT, 0.55))
        o.data.materials[0].node_tree.nodes["Principled BSDF"].inputs["Specular IOR Level"].default_value = 0.25
    elif o.name.startswith("wombat_"):
        m = o.modifiers.new("S", "SUBSURF")
        m.levels = m.render_levels = 2
        m = o.modifiers.new("R", "SMOOTH")
        m.factor, m.iterations = 0.5, 30 if "leg" not in o.name else 6


def flat(name, points, z, color):
    """カメラの前に置く、光に左右されない板。"""
    me = bpy.data.meshes.new(name)
    me.from_pydata([(x, y, z) for x, y in points], [], [list(range(len(points)))])
    o = bpy.data.objects.new(name, me)
    scene.collection.objects.link(o)
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n = m.node_tree.nodes
    n.clear()
    e, out = n.new("ShaderNodeEmission"), n.new("ShaderNodeOutputMaterial")
    e.inputs[0].default_value = (*color, 1)
    m.node_tree.links.new(e.outputs[0], out.inputs[0])
    me.materials.append(m)
    o.visible_diffuse = o.visible_glossy = o.visible_shadow = False
    o.parent = cam
    return o


cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
scene.collection.objects.link(cam)
scene.camera = cam
cam.data.type = "ORTHO"
cam.data.ortho_scale = 2.0
look = Vector((0.03, 0.0, 0.56))  # 下に文字を入れるので、上へ寄せる
cam.location = look + Vector((1.5, 4.2, 1.35))
cam.rotation_euler = (look - cam.location).to_track_quat("-Z", "Y").to_euler()

# 角の丸い板、衝撃の星
r, k = 0.24, 0.99
corner = []
for cx, cy, a0 in ((k - r, k - r, 0), (r - k, k - r, 90), (r - k, r - k, 180), (k - r, r - k, 270)):
    corner += [(cx + r * math.cos(math.radians(a0 + i * 9)), cy + r * math.sin(math.radians(a0 + i * 9))) for i in range(11)]
flat("back", corner, -9.0, (0.60, 0.10, 0.035))


def star(n, a, b):
    return [((a if i % 2 == 0 else b) * math.cos(i * math.pi / n + 0.2), (a if i % 2 == 0 else b) * math.sin(i * math.pi / n + 0.2)) for i in range(n * 2)]


flat("star", star(12, 0.96, 0.70), -8.9, (1.0, 0.50, 0.03))
flat("glow", star(12, 0.80, 0.58), -8.8, (1.0, 0.86, 0.35))

for kind, energy, size, at in (("AREA", 620, 3, (3.0, 4.5, 5.0)), ("AREA", 120, 4, (-4.0, 3.0, 2.0))):
    li = bpy.data.lights.new("l", kind)
    li.energy, li.size = energy, size
    lo = bpy.data.objects.new("l", li)
    scene.collection.objects.link(lo)
    lo.location = at
    lo.rotation_euler = (look - lo.location).to_track_quat("-Z", "Y").to_euler()

scene.render.engine = "CYCLES"
scene.cycles.samples = 64
scene.render.film_transparent = True
scene.view_settings.view_transform = "Standard"
scene.render.image_settings.file_format = "PNG"
scene.render.image_settings.color_mode = "RGBA"
scene.render.resolution_x = scene.render.resolution_y = 1024
scene.render.filepath = f"{ROOT}/art/icon-base.png"
# 作った場所や日時は、画像に書き込まない
for k in [p.identifier for p in scene.render.bl_rna.properties if p.identifier.startswith("use_stamp")]:
    setattr(scene.render, k, False)
bpy.ops.render.render(write_still=True)
