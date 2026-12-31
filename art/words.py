"""「ドン！」などの掛け声の絵を作る。1 つ 320×64 を縦に並べた、言葉ごとに 1 枚の PNG にする。
使い方: python3 art/words.py 字体のあるフォルダ(Pillow が要る)
並びは src/scene/cry.rs の Cry と合わせる。"""
import math
from PIL import ImageFont
import logo
from logo import DARK, FONTS, M, Z, bang, burst, shoot, word

H, CX, CY = 64, 160, 32
INK = f'stroke="{DARK}" stroke-width="3" stroke-linejoin="round"'
FILLS = {"hot": ("#fff04a", "#ffc21a", "#f2650f"), "sea": ("#e8fbff", "#6fd3ff", "#1f7fe0"), "leaf": ("#fbffb0", "#b7ec4c", "#3aa53a"), "steel": ("#ffffff", "#cfe4ff", "#7f9fd8"),
         "red": ("#ffe0a8", "#ff7a4a", "#d81f2a"), "plum": ("#ffe9ff", "#e0a6ff", "#8a48d8"), "fur2": ("#fbdcae", "#dfa468", "#a9602c")}
logo.DEFS = logo.DEFS.replace("</defs>", "".join(
    f'<linearGradient id="{k}" x1="0" y1="0" x2="0" y2="1"><stop offset=".15" stop-color="{a}"/><stop offset=".55" stop-color="{b}"/><stop offset=".95" stop-color="{c}"/></linearGradient>'
    for k, (a, b, c) in FILLS.items() if k != "hot") + "</defs>")

def back(kind, half):
    """文字の後ろの形。"""
    rx = min(half + 26, 156)
    if kind == "burst":
        return burst(CX, CY, rx, 31, 16, f'fill="#d8341c" {INK}') + burst(CX, CY, rx * .86, 25, 16, 'fill="#ff8a1e"')
    if kind == "pain":
        return burst(CX, CY, rx, 31, 13, f'fill="#5a1030" {INK}', .62) + burst(CX, CY, rx * .84, 24, 13, 'fill="#ff4a4a"', .66)
    if kind == "clang":
        s = burst(CX, CY, rx, 31, 11, f'fill="#24407e" {INK}', .56) + burst(CX, CY, rx * .82, 23, 11, 'fill="#4f8df0"', .62)
        for a in (-150, -120, -60, -30, 35, 145):
            c, n = math.cos(math.radians(a)), math.sin(math.radians(a))
            s += f'<path d="M{CX + c * rx * .74:.0f},{CY + n * 22:.0f} L{CX + c * rx * .97:.0f},{CY + n * 30:.0f}" stroke="#fff" stroke-width="2.5" stroke-linecap="round"/>'
        return s
    if kind == "splash":
        # 波がしらと、飛び散るしずく
        n, p = 9, []
        for i in range(n + 1):
            x = CX - rx + 2 * rx * i / n
            y = CY + 22 - 34 * math.sin(math.pi * i / n) ** .6 - (6 if i % 2 else 0)
            p.append((x, y))
        d = f"M{p[0][0]:.1f},{CY + 26} L{p[0][0]:.1f},{p[0][1]:.1f} "
        for (a, b), (x, y) in zip(p, p[1:]):
            d += f"Q{(a + x) / 2 + 5:.1f},{min(b, y) - 13:.1f} {x:.1f},{y:.1f} "
        d += f"L{p[-1][0]:.1f},{CY + 26} Q{CX},{CY + 34} {p[0][0]:.1f},{CY + 26} Z"
        s = f'<path d="{d}" fill="#1b66c9" {INK}/>'
        for x, y, r in ((-.82, -18, 4), (-.66, -26, 2.6), (.70, -25, 3.2), (.86, -15, 4.4), (.95, -3, 2.4), (-.95, -4, 2.8)):
            s += f'<circle cx="{CX + x * rx:.0f}" cy="{CY + y}" r="{r}" fill="#9be6ff" stroke="{DARK}" stroke-width="1.6"/>'
        return s
    if kind == "rays":
        s = ""
        for i in range(18):
            a, b = math.pi * 2 * i / 18, math.pi * 2 * (i + .5) / 18
            s += f'<path d="M{CX},{CY} L{CX + math.cos(a) * rx:.1f},{CY + math.sin(a) * 31:.1f} L{CX + math.cos(b) * rx:.1f},{CY + math.sin(b) * 31:.1f} Z" fill="#ffd84a" opacity=".85"/>'
        return s
    if kind == "pit":
        return f'<ellipse cx="{CX}" cy="{CY + 15}" rx="{rx}" ry="16" fill="#2a1426" {INK}/><ellipse cx="{CX}" cy="{CY + 18}" rx="{rx * .8:.0f}" ry="10" fill="#0d060e"/>'
    if kind == "ribbon":
        a, b = CX - rx, CX + rx
        return (f'<path d="M{a - 2},{CY - 8} l22,-4 v38 l-22,4 l9,-19 Z M{b + 2},{CY - 8} l-22,-4 v38 l22,4 l-9,-19 Z" fill="#8f2417" {INK}/>'
                f'<path d="M{a + 14},{CY - 17} Q{CX},{CY - 26} {b - 14},{CY - 17} V{CY + 21} Q{CX},{CY + 12} {a + 14},{CY + 21} Z" fill="#d8341c" {INK}/>')
    return ""

# 形、文字の色、大きさ、びっくりマークをお尻にするか、日本語、英語、中国語
CRIES = [
    ("burst", "hot", 50, 1, "ドン", "BUMP", "咚"),
    ("splash", "sea", 40, 0, "ザブーン！", "SPLASH!", "扑通！"),
    ("pit", "plum", 42, 0, "ストン！", "DOWN IT GOES!", "掉下去了！"),
    ("burst", "hot", 42, 0, "やった！", "GOT IT!", "太棒了！"),
    ("clang", "steel", 42, 0, "カチン！", "CLANG!", "铛！"),
    ("pain", "red", 42, 0, "いたっ！", "OUCH!", "好痛！"),
    ("rays", "leaf", 42, 0, "ピタッ！", "PERFECT FIT!", "正好！"),
    ("splash", "leaf", 38, 0, "川をうめた！", "RIVER FILLED!", "填平了河！"),
    ("rays", "hot", 36, 0, "出口が開いた！", "EXIT OPEN!", "出口打开了！"),
    ("rays", "hot", 38, 0, "朝になった！", "SUNRISE!", "天亮了！"),
    ("", "fur2", 34, 0, "ゴシゴシ", "scritch scratch", "蹭蹭"),
    ("ribbon", "hot", 40, 0, "おしまい", "The End", "剧终"),
]

def line(text, fam, file, size, fill, butt):
    """幅に収めて並べ、1 字ずつ少し傾ける。"""
    font = lambda z: ImageFont.truetype(f"{FONTS}/{file}", z)
    wide = lambda z: sum(font(z).getlength(c) for c in text) + (34 if butt else 0)
    while wide(size) > 250:
        size -= 1
    half, out = wide(size) / 2, []
    x = CX - half
    calm = fill == "hot" and size == 40
    for i, c in enumerate(text):
        w = font(size).getlength(c)
        a = 0 if calm else (-7, 5, -4, 6)[i % 4]
        out.append((c.replace(" ", " "), round(x + w / 2, 1), round(CY + size * .36 + (0 if calm else (1.5, -1.5)[i % 2]), 1), size, a))
        x += w
    s = word(out, fam, fill, "#fff3c4")
    return half, s + (bang(CX + half - 13, CY + 17) if butt else "")

pages = []
for k, (name, fam, file) in enumerate((("ja", M, "MochiyPopOne-Regular.ttf"), ("en", M, "MochiyPopOne-Regular.ttf"), ("zh", Z, "ZCOOLKuaiLe-Regular.ttf"))):
    body = ""
    for i, c in enumerate(CRIES):
        half, s = line(c[4 + k], fam, file, c[2] + (8 if k == 2 and len(c[6]) < 4 else 0), c[1], c[3])
        body += f'<svg y="{i * H}" width="320" height="{H}">{back(c[0], half)}{s}</svg>'
    pages.append((f"words_{name}", H * len(CRIES), body))
shoot(pages, 320)
