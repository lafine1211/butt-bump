"""タイトルのロゴを作る。Chrome で SVG を 320×70 の透ける PNG にする。
使い方: python3 art/logo.py 字体のあるフォルダ
字体は Mochiy Pop One と ZCOOL KuaiLe(どちらも SIL Open Font License)。"""
import math, os, subprocess, sys, tempfile
FONTS = os.path.abspath(sys.argv[1])
CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../assets")
DARK = "#3a160c"

def word(chars, fam, fill, rim):
    """(文字, x, y, 大きさ, 傾き) を、縁を重ねて描く。"""
    s = ""
    for layer in (0, 1, 2, 3):
        for c, x, y, z, a in chars:
            look = [f'fill="{DARK}" stroke="{DARK}" stroke-width="9" transform="translate(0,3)"', f'fill="{DARK}" stroke="{DARK}" stroke-width="8"',
                    f'fill="{rim}" stroke="{rim}" stroke-width="3.6"', f'fill="url(#{fill})"'][layer]
            s += f'<g {look}><text x="{x}" y="{y}" font-family="{fam}" font-size="{z}" text-anchor="middle" transform="rotate({a} {x} {y - z * .35})">{c}</text></g>'
    return s

def burst(cx, cy, rx, ry, n, fill, k=.72):
    p = []
    for i in range(n * 2):
        a = math.pi * i / n + .1
        r = 1 if i % 2 == 0 else k
        r *= 1 + .07 * math.sin(i * 2.7)
        p.append(f"{cx + math.cos(a) * rx * r:.1f},{cy + math.sin(a) * ry * r:.1f}")
    return f'<polygon points="{" ".join(p)}" {fill}/>'

def bang(x, y):
    """後ろから見たウォンバットが点になった、びっくりマーク。"""
    bar = "M-7,-48 Q0,-52 8,-48 L4,-19 Q0,-16 -4,-19 Z"
    ears = "M-10,-6 L-9.5,-14 L-3.5,-10 Z M10,-6 L9.5,-14 L3.5,-10 Z"
    rump = "M0,-11 C10,-11 15,-4 14.5,3 C14,10 9,11.5 0,11.5 C-9,11.5 -14,10 -14.5,3 C-15,-4 -10,-11 0,-11 Z"
    feet = "M-11,9 h7 v4.5 h-7 Z M4,9 h7 v4.5 h-7 Z"
    s = f'<g transform="translate({x},{y}) rotate(7)" stroke-linejoin="round">'
    for d, w, c in ((3, 8, DARK), (0, 7, DARK), (0, 3.2, "#fff3c4")):
        s += f'<g transform="translate(0,{d})" fill="{c}" stroke="{c}" stroke-width="{w}"><path d="{bar}"/><path d="{ears}"/><path d="{feet}"/><path d="{rump}"/></g>'
    s += f'<path d="{bar}" fill="url(#hot)"/><path d="{ears}" fill="#6b5546"/><path d="{feet}" fill="#4a3a30"/><path d="{rump}" fill="url(#coat)"/>'
    # 毛の流れ
    for a, b in ((-8, -4), (-3, -6), (3, -5), (8, -3), (-10, 2), (-5, 1), (0, 0), (5, 2), (10, 3), (-7, 7), (-1, 6), (5, 7)):
        s += f'<path d="M{a},{b} l{a * .06:.1f},3.2" stroke="#4a3a30" stroke-width="1.1" stroke-linecap="round" opacity=".65"/>'
    return s + '</g>'

HIT = 'fill="#d8341c" stroke="#3a160c" stroke-width="3" stroke-linejoin="round"'
IN = 'fill="#ff8a1e"'
M, Z = "Mochi", "Kuai"
def hit(cx, rx):
    return burst(cx, 36, rx, 33, 15, HIT) + burst(cx, 36, rx * .84, 27, 15, IN)
LOGOS = {
    "ja": (word([("お", 48, 39, 38, -9), ("し", 82, 35, 36, 5), ("り", 111, 37, 36, -4)], M, "fur", "#fff3c4"),
           hit(208, 84) + word([("ド", 176, 57, 56, -8), ("ン", 222, 58, 54, 5)], M, "hot", "#fff3c4") + bang(261, 52)),
    "en": (word([("B", 28, 42, 36, -9), ("u", 53, 41, 34, 4), ("t", 73, 40, 34, -4), ("t", 91, 41, 34, 7)], M, "fur", "#fff3c4"),
           hit(204, 100) + word([("B", 129, 56, 48, -8), ("u", 162, 55, 44, 5), ("m", 199, 56, 44, -3), ("p", 236, 52, 44, 6)], M, "hot", "#fff3c4") + bang(268, 51)),
    "zh": (word([("屁", 62, 43, 44, -8), ("股", 105, 41, 44, 5)], Z, "fur", "#fff3c4"),
           hit(206, 78) + word([("咚", 194, 60, 66, -6)], Z, "hot", "#fff3c4") + bang(246, 52)),
}
CSS = "".join(f"@font-face{{font-family:{n};src:url('file://{FONTS}/{f}')}}" for n, f in ((M, "MochiyPopOne-Regular.ttf"), (Z, "ZCOOLKuaiLe-Regular.ttf")))
DEFS = """<defs><linearGradient id="fur" x1="0" y1="0" x2="0" y2="1"><stop offset=".1" stop-color="#f3c18a"/><stop offset=".9" stop-color="#a9602c"/></linearGradient>
<linearGradient id="coat" x1="0" y1="0" x2="0" y2="1"><stop offset=".1" stop-color="#7d6859"/><stop offset=".65" stop-color="#9c8570"/><stop offset="1" stop-color="#dcc39c"/></linearGradient>
<linearGradient id="hot" x1="0" y1="0" x2="0" y2="1"><stop offset=".15" stop-color="#fff04a"/><stop offset=".55" stop-color="#ffc21a"/><stop offset=".95" stop-color="#f2650f"/></linearGradient></defs>"""
def shoot(pages, w):
    """(名前, 高さ, 中身) を、それぞれ透ける PNG にする。"""
    tmp = tempfile.mkdtemp()
    jobs = []
    for name, h, body in pages:
        page = f"{tmp}/{name}.html"
        open(page, "w").write(f'<meta charset="utf-8"><style>{CSS}body{{margin:0}}svg{{display:block}}</style><svg width="{w}" height="{h}" stroke-linejoin="round">{DEFS}{body}</svg>')
        jobs.append(subprocess.Popen([CHROME, "--headless", "--disable-gpu", "--allow-file-access-from-files", "--hide-scrollbars", "--default-background-color=00000000",
                                      f"--user-data-dir={tmp}/{name}", f"--window-size={w},{h}", f"--screenshot={OUT}/{name}.png", f"file://{page}"], stderr=subprocess.DEVNULL))
    for j in jobs:
        try:
            j.wait(9)
        except subprocess.TimeoutExpired:
            j.kill()  # 画像を書いたあとも終わらないことがある

if __name__ == "__main__":
    shoot([(f"logo_{name}{i}", 70, body) for name, parts in LOGOS.items() for i, body in enumerate(parts)], 320)
