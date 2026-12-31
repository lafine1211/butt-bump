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
scene = bpy.context.scene
for o in list(bpy.data.objects):
    if not o.name.startswith("wombat_") or o.name in ("wombat_head1", "wombat_head2", "wombat_head3", "wombat_tail"):
        bpy.data.objects.remove(o)

# お尻をこちらへ向けて、振り返る
head = bpy.data.objects["wombat_head0"]
head.location = (0.10, -0.62, 0.885)
head.rotation_euler = (math.radians(-6), 0, math.radians(138))

# 毛も顔も、ゲームの画像をそのまま使い、盤の上と同じ明るめの茶色にする
tree = bpy.data.materials["fur"].node_tree
skin = next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED")
warm = tree.nodes.new("ShaderNodeMixRGB")
warm.blend_type, warm.inputs[0].default_value, warm.inputs[2].default_value = "MULTIPLY", 1.0, (1.38, 1.14, 0.88, 1)
tree.links.new(skin.inputs["Base Color"].links[0].from_socket, warm.inputs[1])
tree.links.new(warm.outputs[0], skin.inputs["Base Color"])
skin.inputs["Specular IOR Level"].default_value = 0.0

# 目が灰色に見えないよう、黒目は黒く、光は白くする
bm = bmesh.new()
bm.from_mesh(head.data)
tex, col = bm.faces.layers.int["Tex"], bm.verts.layers.float_color["Col"]
for f in bm.faces:
    for q in f.verts if f[tex] == 0 else ():
        if max(q[col][:3]) < 0.2:
            q[col] = (0.004, 0.003, 0.003, 1)
        elif 0.9 < min(q[col][:3]) < 2:
            q[col] = (3.0, 3.0, 3.0, 1)
            q.co.y -= 0.004
bm.to_mesh(head.data)
bm.free()
for o in scene.objects:
    if o.name.startswith("wombat_"):
        m = o.modifiers.new("S", "SUBSURF")
        m.levels = m.render_levels = 2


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

for kind, energy, size, at in (("AREA", 480, 4, (3.0, 4.5, 5.0)), ("AREA", 330, 5, (-1.5, 6.0, 1.4))):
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
