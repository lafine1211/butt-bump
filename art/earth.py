"""オープニングの地球の絵を作る。地球全体、オーストラリア、雲の 3 枚を assets に書く。
使い方: python3 art/earth.py ne_50m_land.geojson(Pillow と numpy が要る)
海岸線は Natural Earth(公有)。https://www.naturalearthdata.com"""
import json, math, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../assets")
SHAPES = [g for f in json.load(open(sys.argv[1]))["features"] for g in ([f["geometry"]["coordinates"]] if f["geometry"]["type"] == "Polygon" else f["geometry"]["coordinates"])]
R = np.random.RandomState(7)

def noise(lon, lat, seed, scale, octaves=5):
    """経度の端でつながる、まだら。"""
    out, amp = np.zeros_like(lon), 1.0
    r = np.random.RandomState(seed)
    p = [np.cos(np.radians(lat)) * np.cos(np.radians(lon)), np.sin(np.radians(lat)), np.cos(np.radians(lat)) * np.sin(np.radians(lon))]
    total = 0
    for _ in range(octaves):
        g = r.rand(32, 32, 32)
        q = [(a * scale + 97.0) for a in p]
        i = [np.floor(a).astype(int) for a in q]
        f = [(a - b) for a, b in zip(q, i)]
        f = [a * a * (3 - 2 * a) for a in f]
        s = 0
        for c in range(8):
            d = [(c >> k) & 1 for k in range(3)]
            w = 1
            for k in range(3):
                w = w * (f[k] if d[k] else 1 - f[k])
            s = s + w * g[tuple((i[k] + d[k]) % 32 for k in range(3))]
        out += s * amp
        total += amp
        amp *= 0.55
        scale *= 2.1
    return out / total

def mix(a, b, k):
    return a + (np.array(b) / 255.0 - a) * np.clip(k, 0, 1)[..., None]

def chart(west, east, north, south, w, h):
    k = 4
    im = Image.new("L", (w * k, h * k), 0)
    d = ImageDraw.Draw(im)
    at = lambda p: ((p[0] - west) / (east - west) * w * k, (north - p[1]) / (north - south) * h * k)
    for rings in SHAPES:
        for n, ring in enumerate(rings):
            d.polygon([at(p) for p in ring], fill=0 if n else 255)
    im = im.resize((w, h), Image.LANCZOS)
    land = np.asarray(im) / 255.0
    near = np.asarray(im.filter(ImageFilter.GaussianBlur(w / (east - west) * 1.6))) / 255.0
    lon, lat = np.meshgrid(west + (np.arange(w) + .5) / w * (east - west), north - (np.arange(h) + .5) / h * (north - south))
    n, m = noise(lon, lat, 3, 5), noise(lon, lat, 11, 17, 4)
    a = np.abs(lat)
    sea = np.zeros((h, w, 3)) + np.array((10, 44, 104)) / 255
    sea = mix(sea, (16, 74, 140), n * 1.1)
    sea = mix(sea, (44, 150, 178), near * 1.5)
    g = np.zeros((h, w, 3)) + np.array((74, 112, 52)) / 255
    g = mix(g, (44, 92, 40), (1 - a / 14) * 1.4)
    dry = np.exp(-((a - 24) / 9) ** 2) * (0.55 + n * 1.2)
    g = mix(g, (206, 168, 104), dry * 1.25 - 0.25)
    g = mix(g, (72, 92, 58), (a - 44) / 12)
    g = mix(g, (232, 238, 244), (a - 60 - n * 14) / 7)
    # オーストラリア: 内陸は赤い土、東と北と南西の端だけ緑
    aus = (lon > 112) & (lon < 155) & (lat < -10) & (lat > -40)
    red = np.zeros_like(g) + np.array((184, 92, 46)) / 255
    red = mix(red, (214, 140, 78), m * 1.7 - 0.45)
    red = mix(red, (142, 66, 38), n * 2.4 - 1.25)
    core = 1 - np.sqrt(((lon - 131.5) / 18) ** 2 + ((lat + 25.5) / 11.5) ** 2)
    edge = np.clip(core * 3.2 + (n - .5) * 1.8 + .55, 0, 1)
    bush = mix(np.zeros_like(g) + np.array((112, 124, 62)) / 255, (66, 100, 48), m * 1.8 - .4)
    here = bush + (red - bush) * edge[..., None]
    g = np.where(aus[..., None], here, g)
    g *= (0.86 + 0.28 * m)[..., None]
    c = sea + (g - sea) * land[..., None]
    return Image.fromarray((np.clip(c, 0, 1) * 255).astype(np.uint8))

chart(-180, 180, 90, -90, 1024, 512).save(f"{OUT}/earth.png", optimize=True)
chart(108, 160, -7, -46, 1024, 768).save(f"{OUT}/australia.png", optimize=True)
lon, lat = np.meshgrid(-180 + (np.arange(512) + .5) / 512 * 360, 90 - (np.arange(256) + .5) / 256 * 180)
bend = noise(lon, lat, 21, 3, 3)
c = noise(lon + bend * 50, lat * 1.5 + bend * 24, 31, 5, 6)
c = np.clip((c - .50) * 5.0, 0, 1) ** .8
# 主役の大地には、雲をかけない
c *= 1 - .9 * np.exp(-(((lon - 134) / 26) ** 2 + ((lat + 26) / 17) ** 2) ** 2)
Image.fromarray((c * 255).astype(np.uint8)).convert("RGB").save(f"{OUT}/clouds.png", optimize=True)
