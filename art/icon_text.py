"""アイコンの絵に「BUMP!」の文字を重ねて、2 つの大きさで書き出す。
使い方: python3 art/icon_text.py 字体のあるフォルダ(Mochiy Pop One、SIL Open Font License)"""
import os, subprocess, sys, tempfile
FONTS = os.path.abspath(sys.argv[1])
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
DARK = "#3a160c"
# (文字, x, y, 大きさ, 傾き)
CHARS = [("B", 82, 470, 172, -8), ("U", 188, 474, 160, 4), ("M", 300, 474, 156, -3), ("P", 404, 468, 160, 6), ("!", 473, 462, 172, 10)]
text = ""
for look in (f'fill="{DARK}" stroke="{DARK}" stroke-width="40" transform="translate(0,9)"', f'fill="{DARK}" stroke="{DARK}" stroke-width="36"',
             'fill="#fff3c4" stroke="#fff3c4" stroke-width="15"', 'fill="url(#hot)"'):
    for c, x, y, z, a in CHARS:
        text += f'<g {look}><text x="{x}" y="{y}" font-size="{z}" transform="rotate({a} {x} {y - z * .35})">{c}</text></g>'
tmp = tempfile.mkdtemp()
jobs = []
for size, name in ((512, "icon-512.png"), (100, "butt-bump.png")):
    page = f"{tmp}/{size}.html"
    open(page, "w").write(f"""<meta charset="utf-8"><style>@font-face{{font-family:M;src:url('file://{FONTS}/MochiyPopOne-Regular.ttf')}}body{{margin:0}}svg{{display:block}}</style>
<svg width="{size}" height="{size}" viewBox="0 0 512 512" font-family="M" text-anchor="middle" stroke-linejoin="round">
<defs><clipPath id="r"><rect x="2" y="2" width="508" height="508" rx="62"/></clipPath><linearGradient id="hot" x1="0" y1="0" x2="0" y2="1"><stop offset=".15" stop-color="#fff04a"/><stop offset=".55" stop-color="#ffc21a"/><stop offset=".95" stop-color="#f2650f"/></linearGradient></defs>
<g clip-path="url(#r)"><image href="file://{ROOT}/art/icon-base.png" width="512" height="512"/><g transform="translate(18,30) scale(.925)">{text}</g></g></svg>""")
    jobs.append(subprocess.Popen([CHROME, "--headless", "--disable-gpu", "--allow-file-access-from-files", "--hide-scrollbars", "--default-background-color=00000000",
                                  f"--user-data-dir={tmp}/{size}", f"--window-size={size},{size}", f"--screenshot={ROOT}/packaging/{name}", f"file://{page}"], stderr=subprocess.DEVNULL))
for j in jobs:
    try:
        j.wait(5)
    except subprocess.TimeoutExpired:
        j.kill()  # 画像を書いたあとも終わらないことがある
