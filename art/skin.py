"""毛と顔と羽の画像を、ゲーム用に 256 ドットへ縮める。小さくしても毛並みが見えるよう、濃淡を強める。

Blender -b --factory-startup --python art/skin.py
"""
import os
import bpy
import numpy as np

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
for name, contrast, gain in (
        ("fur", 1.55, 1.24), ("face", 1.30, 1.10), ("fox_fur", 1.5, 1.38), ("dingo_fur", 1.6, 1.04),
        ("pale_fur", 1.5, 1.12), ("eagle_feather", 1.35, 1.55), ("eagle_wing", 1.35, 1.55)):
    im = bpy.data.images.load(f"{ROOT}/art/textures/{name}.png")
    im.colorspace_settings.name = "Non-Color"
    a = np.array(im.pixels[:], dtype=np.float32).reshape(1024, 1024, 4)[..., :3]
    a = a.reshape(256, 4, 256, 4, 3).mean((1, 3))
    mean = a.mean((0, 1))
    a = np.clip((mean + (a - mean) * contrast) * gain, 0, 1)
    out = bpy.data.images.new(name + "_s", 256, 256)
    out.colorspace_settings.name = "Non-Color"
    out.pixels = np.dstack([a, np.ones((256, 256, 1), np.float32)]).ravel()
    out.filepath_raw = f"{ROOT}/assets/{name}.png"
    out.file_format = "PNG"
    out.save()
    print("部品", name, mean, a.mean((0, 1)))
