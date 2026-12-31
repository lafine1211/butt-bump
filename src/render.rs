//! 三角形を CPU だけで描く。端末でも同じものを使う。
use crate::math::*;

pub const W: usize = 320;
pub const H: usize = 170;
const NEAR: f32 = 0.2;

#[derive(Clone, Copy)]
pub struct Vert {
    pub p: V3,
    pub n: V3,
    pub c: V3,
}
#[derive(Clone, Default)]
pub struct Mesh {
    pub v: Vec<Vert>,
    pub f: Vec<[u16; 3]>,
    /// 裏の面も描く(草など)
    pub two_sided: bool,
    /// 面ごとに貼る画像の番号と、画像の中の位置。貼らない面は None か、並びの外
    pub skin: Vec<Option<(u8, [[f32; 2]; 3])>>,
}

/// 立体に貼る画像。遠いほど小さい版を使う。
struct Level {
    n: usize,
    px: Vec<V3>,
}
impl Level {
    /// なめらかにつないだ色。端は反対側へ続く。
    fn at(&self, u: f32, w: f32) -> V3 {
        let (x, y) = (u * self.n as f32 - 0.5, w * self.n as f32 - 0.5);
        let (i, j) = (x.floor(), y.floor());
        let (fx, fy, m) = (x - i, y - j, self.n - 1);
        let q = |a: i32, b: i32| self.px[(b as usize & m) * self.n + (a as usize & m)];
        let (i, j) = (i as i32, j as i32);
        q(i, j).lerp(q(i + 1, j), fx).lerp(q(i, j + 1).lerp(q(i + 1, j + 1), fx), fy)
    }
}
/// 毛と顔と羽。並びは art/make.py の SKINS と、art/scenery.py の番号に合わせる。
fn skins() -> &'static [Vec<Level>; 12] {
    static S: std::sync::OnceLock<[Vec<Level>; 12]> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        [
            &include_bytes!("../assets/fur.png")[..],
            include_bytes!("../assets/face.png"),
            include_bytes!("../assets/fox_fur.png"),
            include_bytes!("../assets/dingo_fur.png"),
            include_bytes!("../assets/pale_fur.png"),
            include_bytes!("../assets/eagle_feather.png"),
            include_bytes!("../assets/eagle_wing.png"),
            include_bytes!("../assets/rock.png"),
            include_bytes!("../assets/bark.png"),
            include_bytes!("../assets/leaf.png"),
            include_bytes!("../assets/soil.png"),
            include_bytes!("../assets/dung.png"),
        ]
        .map(|d| {
            let m = Image::png(d);
            let mut all = vec![Level { n: m.w, px: m.px.iter().map(|q| q.0).collect() }];
            while let Some(l) = all.last().filter(|l| l.n > 8) {
                let (n, h) = (l.n, l.n / 2);
                let px = (0..h * h).map(|i| {
                    let k = i / h * 2 * n + i % h * 2;
                    (l.px[k] + l.px[k + 1] + l.px[k + n] + l.px[k + n + 1]) * 0.25
                });
                let px = px.collect();
                all.push(Level { n: h, px });
            }
            all
        })
    })
}

pub struct Camera {
    pub eye: V3,
    pub look: V3,
    pub fov: f32,
    pub roll: f32,
}

/// 画像を貼らない面
const FLAT: [f32; 2] = [0.0; 2];
#[derive(Clone, Copy)]
struct Sv {
    x: f32,
    y: f32,
    /// 奥行きの逆数
    w: f32,
    c: V3,
    uv: [f32; 2],
}

pub struct Render {
    pub px: Vec<V3>,
    pub z: Vec<f32>,
    eye: V3,
    axes: [V3; 3],
    focal: f32,
    pub fog: V3,
    pub fog_from: f32,
    pub fog_to: f32,
    pub sun: V3,
    pub ambient: V3,
    pub light: V3,
    /// 色にかける
    pub tint: V3,
    /// 色に足す光(白く光らせる)
    pub glow: f32,
    pub tris: usize,
}

/// 透ける絵。
pub struct Image {
    w: usize,
    h: usize,
    px: Vec<(V3, f32)>,
}
impl Image {
    pub fn png(data: &[u8]) -> Image {
        let mut r = png::Decoder::new(data).read_info().unwrap();
        let mut b = vec![0; r.output_buffer_size()];
        let i = r.next_frame(&mut b).unwrap();
        let n = i.color_type.samples();
        let f = |x: u8| x as f32 / 255.0;
        Image { w: i.width as usize, h: i.height as usize, px: b[..i.buffer_size()].chunks(n).map(|c| (v(f(c[0]), f(c[1]), f(c[2])), c.get(3).map_or(1.0, |a| f(*a)))).collect() }
    }
}

impl Image {
    /// 縦に並んだ絵を、同じ高さの `n` 枚に分ける。
    pub fn slices(self, n: usize) -> Vec<Image> {
        let h = self.h / n;
        self.px.chunks(self.w * h).map(|p| Image { w: self.w, h, px: p.to_vec() }).collect()
    }
    /// 横と縦の割合(0〜1)の位置の色。横は反対側へ続く。
    pub fn tone(&self, u: f32, w: f32) -> V3 {
        let (x, y) = (u * self.w as f32 - 0.5, (w * self.h as f32 - 0.5).clamp(0.0, self.h as f32 - 1.001));
        let (i, j) = (x.floor(), y.floor());
        let (fx, fy) = (x - i, y - j);
        let row = |r: usize| {
            let q = |k: i32| self.px[r * self.w + k.rem_euclid(self.w as i32) as usize].0;
            q(i as i32).lerp(q(i as i32 + 1), fx)
        };
        row(j as usize).lerp(row(j as usize + 1), fy)
    }
}

impl Render {
    pub fn new() -> Render {
        Render {
            px: vec![V3::default(); W * H],
            z: vec![0.0; W * H],
            eye: V3::default(),
            axes: M::ID.c,
            focal: 1.0,
            fog: v(0.09, 0.15, 0.27),
            fog_from: 14.0,
            fog_to: 42.0,
            sun: v(-0.45, 0.8, -0.55).unit(),
            ambient: v(0.42, 0.48, 0.66),
            light: v(0.85, 0.82, 0.68),
            tint: v(1.0, 1.0, 1.0),
            glow: 0.0,
            tris: 0,
        }
    }
    pub fn begin(&mut self, cam: &Camera) {
        self.z.fill(0.0);
        self.tris = 0;
        let f = (cam.look - cam.eye).unit();
        let r = v(0.0, 1.0, 0.0).cross(f).unit();
        let u = f.cross(r);
        let (s, c) = cam.roll.sin_cos();
        self.axes = [r * c + u * s, u * c - r * s, f];
        self.eye = cam.eye;
        self.focal = H as f32 / 2.0 / (cam.fov / 2.0).tan();
    }
    fn to_cam(&self, p: V3) -> V3 {
        let d = p - self.eye;
        v(d.dot(self.axes[0]), d.dot(self.axes[1]), d.dot(self.axes[2]))
    }
    /// 画面の位置と、1 m が何ドットに見えるか。
    pub fn project(&self, p: V3) -> Option<(f32, f32, f32)> {
        let c = self.to_cam(p);
        (c.z > NEAR).then(|| (W as f32 / 2.0 + self.focal * c.x / c.z, H as f32 / 2.0 - self.focal * c.y / c.z, self.focal / c.z))
    }
    pub fn mesh(&mut self, m: &Mesh, at: &M) {
        // 画面に入らないものは飛ばす
        let o = self.to_cam(at.t);
        if o.z < -4.0 || o.z > self.fog_to + 4.0 {
            return;
        }
        let ps: Vec<(V3, V3, V3)> = m
            .v
            .iter()
            .map(|q| {
                let w = at.at(q.p);
                let n = at.dir(q.n).unit();
                let d = if m.two_sided { 0.6 } else { n.dot(self.sun).max(0.0) };
                let mut c = q.c.mul(self.tint).mul(self.ambient + self.light * d);
                c = c + v(1.0, 1.0, 1.0) * self.glow;
                let cam = self.to_cam(w);
                let f = ((cam.z - self.fog_from) / (self.fog_to - self.fog_from)).clamp(0.0, 1.0);
                (w, cam, c.lerp(self.fog, f))
            })
            .collect();
        // 画像の 1 ドットが、画面の 1 ドットくらいになる版を選ぶ
        let unit = at.dir(v(1.0, 0.0, 0.0));
        let dots = self.focal / o.z.max(NEAR) * unit.dot(unit).sqrt();
        let level = (256.0 / dots).log2().round().clamp(0.0, 5.0) as usize;
        for (i, f) in m.f.iter().enumerate() {
            let skin = m.skin.get(i).copied().flatten();
            let t = f.map(|i| ps[i as usize]);
            if !m.two_sided {
                let n = (t[1].0 - t[0].0).cross(t[2].0 - t[0].0);
                if n.dot(self.eye - t[0].0) <= 0.0 {
                    continue;
                }
            }
            match skin {
                Some((k, uv)) => self.tri([0, 1, 2].map(|i| (t[i].1, t[i].2, uv[i])), 1.0, Some(&skins()[k as usize][level])),
                None => self.tri(t.map(|q| (q.1, q.2, FLAT)), 1.0, None),
            }
        }
    }
    /// 半透明の円(影や光の輪)。
    pub fn disc(&mut self, c: V3, rx: f32, rz: f32, color: V3, alpha: f32) {
        let o = self.to_cam(c);
        for i in 0..14 {
            let p = |i: i32| {
                let a = i as f32 / 14.0 * std::f32::consts::TAU;
                (self.to_cam(c + v(a.cos() * rx, 0.0, a.sin() * rz)), color, FLAT)
            };
            self.tri([(o, color, FLAT), p(i), p(i + 1)], alpha, None);
        }
    }
    /// 色をそのまま塗る四角(床や印)。半透明なら、奥行きは書かない。
    pub fn quad(&mut self, p: [V3; 4], c: V3, alpha: f32) {
        let q = p.map(|p| (self.to_cam(p), c, FLAT));
        self.tri([q[0], q[1], q[2]], alpha, None);
        self.tri([q[0], q[2], q[3]], alpha, None);
    }
    /// 半透明の三角形(矢印の先)。
    pub fn wedge(&mut self, p: [V3; 3], c: V3, alpha: f32) {
        let q = p.map(|p| (self.to_cam(p), c, FLAT));
        self.tri(q, alpha, None);
    }
    /// カメラの位置から見た座標の三角形を描く。
    fn tri(&mut self, t: [(V3, V3, [f32; 2]); 3], alpha: f32, tex: Option<&Level>) {
        if t.iter().all(|q| q.0.z <= NEAR) {
            return;
        }
        let mut poly = [Sv { x: 0.0, y: 0.0, w: 0.0, c: V3::default(), uv: FLAT }; 4];
        let mut n = 0;
        for i in 0..3 {
            let (a, b) = (t[i], t[(i + 1) % 3]);
            let mut put = |p: V3, c: V3, uv: [f32; 2]| {
                poly[n] = Sv { x: W as f32 / 2.0 + self.focal * p.x / p.z, y: H as f32 / 2.0 - self.focal * p.y / p.z, w: 1.0 / p.z, c, uv };
                n += 1;
            };
            if a.0.z > NEAR {
                put(a.0, a.1, a.2);
            }
            if (a.0.z > NEAR) != (b.0.z > NEAR) {
                let k = (NEAR - a.0.z) / (b.0.z - a.0.z);
                let mut p = a.0.lerp(b.0, k);
                p.z = NEAR;
                put(p, a.1.lerp(b.1, k), [lerp(a.2[0], b.2[0], k), lerp(a.2[1], b.2[1], k)]);
            }
        }
        for i in 2..n {
            self.fill(poly[0], poly[i - 1], poly[i], alpha, tex);
        }
    }
    fn fill(&mut self, a: Sv, mut b: Sv, mut c: Sv, alpha: f32, tex: Option<&Level>) {
        let mut area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
        if area.abs() < 1e-4 {
            return;
        }
        if area < 0.0 {
            std::mem::swap(&mut b, &mut c);
            area = -area;
        }
        let lo = |p: f32, q: f32, r: f32| (p.min(q).min(r) - 0.5).ceil().max(0.0) as usize;
        let hi = |p: f32, q: f32, r: f32, m: usize| (p.max(q).max(r) + 0.5).floor().clamp(0.0, m as f32) as usize;
        let (x0, x1, y0, y1) = (lo(a.x, b.x, c.x), hi(a.x, b.x, c.x, W), lo(a.y, b.y, c.y), hi(a.y, b.y, c.y, H));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        self.tris += 1;
        let k = 1.0 / area;
        let edge = |p: Sv, q: Sv| ((p.y - q.y) * k, (q.x - p.x) * k, (p.x * q.y - p.y * q.x) * k);
        let (e0, e1, e2) = (edge(b, c), edge(c, a), edge(a, b));
        for y in y0..y1 {
            let fy = y as f32 + 0.5;
            for x in x0..x1 {
                let fx = x as f32 + 0.5;
                let u = e0.0 * fx + e0.1 * fy + e0.2;
                let s = e1.0 * fx + e1.1 * fy + e1.2;
                let t = e2.0 * fx + e2.1 * fy + e2.2;
                if u < 0.0 || s < 0.0 || t < 0.0 {
                    continue;
                }
                let w = a.w * u + b.w * s + c.w * t;
                let i = y * W + x;
                if w <= self.z[i] {
                    continue;
                }
                let mut col = a.c * u + b.c * s + c.c * t;
                if let Some(l) = tex {
                    let at = |i: usize| a.uv[i] * u + b.uv[i] * s + c.uv[i] * t;
                    col = col.mul(l.at(at(0), at(1)));
                }
                if alpha >= 1.0 {
                    self.z[i] = w;
                    self.px[i] = col;
                } else {
                    self.px[i] = self.px[i].lerp(col, alpha);
                }
            }
        }
    }
    /// 奥行きのある小さな四角(土けむりや星)。
    pub fn dot(&mut self, p: V3, size: f32, c: V3, alpha: f32) {
        let Some((x, y, k)) = self.project(p) else { return };
        let (r, w) = ((size * k / 2.0).max(0.5), k / self.focal);
        for yy in (y - r).max(0.0) as usize..((y + r).max(0.0) as usize + 1).min(H) {
            for xx in (x - r).max(0.0) as usize..((x + r).max(0.0) as usize + 1).min(W) {
                let (dx, dy) = (xx as f32 + 0.5 - x, yy as f32 + 0.5 - y);
                if dx * dx + dy * dy <= r * r + 0.3 && w >= self.z[yy * W + xx] {
                    self.put(xx as i32, yy as i32, c, alpha);
                }
            }
        }
    }
    pub fn put(&mut self, x: i32, y: i32, c: V3, a: f32) {
        if x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H {
            let i = y as usize * W + x as usize;
            self.px[i] = self.px[i].lerp(c, a.clamp(0.0, 1.0));
        }
    }
    /// 左上から `w`×`h` の範囲に、場所ごとの色と濃さを重ねる。
    pub fn paint(&mut self, w: usize, h: usize, f: impl Fn(f32, f32) -> (V3, f32)) {
        for y in 0..h {
            for x in 0..w {
                let (c, a) = f(x as f32, y as f32);
                self.put(x as i32, y as i32, c, a);
            }
        }
    }
    /// 絵を、中心を決めて伸び縮みさせて重ねる。
    pub fn image(&mut self, m: &Image, cx: f32, cy: f32, k: f32, alpha: f32) {
        let (hw, hh) = (m.w as f32 * k / 2.0, m.h as f32 * k / 2.0);
        for y in ((cy - hh).floor() as i32).max(0)..((cy + hh).ceil() as i32).min(H as i32) {
            for x in ((cx - hw).floor() as i32).max(0)..((cx + hw).ceil() as i32).min(W as i32) {
                let (u, w) = ((x as f32 + 0.5 - cx + hw) / k - 0.5, (y as f32 + 0.5 - cy + hh) / k - 0.5);
                let (i, j) = (u.floor(), w.floor());
                let (fu, fw) = (u - i, w - j);
                let (mut c, mut a) = (V3::default(), 0.0);
                for (dx, dy, f) in [(0, 0, (1.0 - fu) * (1.0 - fw)), (1, 0, fu * (1.0 - fw)), (0, 1, (1.0 - fu) * fw), (1, 1, fu * fw)] {
                    let (sx, sy) = (i as i32 + dx, j as i32 + dy);
                    if f > 0.0 && sx >= 0 && sy >= 0 && sx < m.w as i32 && sy < m.h as i32 {
                        let q = m.px[sy as usize * m.w + sx as usize];
                        c = c + q.0 * (q.1 * f);
                        a += q.1 * f;
                    }
                }
                if a > 0.0 {
                    self.put(x, y, c * (1.0 / a), a * alpha);
                }
            }
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: V3, a: f32) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.put(xx, yy, c, a);
            }
        }
    }
    pub fn ring(&mut self, x: f32, y: f32, r: f32, width: f32, c: V3, a: f32) {
        let m = r + width + 1.0;
        for yy in (y - m) as i32..=(y + m) as i32 {
            for xx in (x - m) as i32..=(x + m) as i32 {
                let d = ((xx as f32 + 0.5 - x).powi(2) + (yy as f32 + 0.5 - y).powi(2)).sqrt();
                self.put(xx, yy, c, a * (1.0 - ((d - r).abs() - width / 2.0).max(0.0)));
            }
        }
    }
    /// 端末と同じ RGB565 にする。色の段が目立たないよう、細かい網目でぼかす。
    pub fn rgb565(&self, out: &mut [u16]) {
        const B: [f32; 16] = [0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.];
        for (i, (p, o)) in self.px.iter().zip(out).enumerate() {
            let d = (B[(i / W % 4) * 4 + i % W % 4] + 0.5) / 16.0;
            let q = |c: f32, m: f32| (c.clamp(0.0, 1.0) * m + d).min(m) as u16;
            *o = q(p.x, 31.0) << 11 | q(p.y, 63.0) << 5 | q(p.z, 31.0);
        }
    }
}

impl Mesh {
    /// 楕円体。`sq` が 1 なら丸く、小さいほど四角くなる。
    pub fn ball(&mut self, at: M, r: V3, sq: f32, seg: usize, c: V3) -> &mut Self {
        let base = self.v.len();
        let rings = (seg / 2).max(3);
        let pw = |x: f32| x.signum() * x.abs().powf(sq);
        for i in 0..=rings {
            let a = i as f32 / rings as f32 * std::f32::consts::PI;
            for j in 0..=seg {
                let b = j as f32 / seg as f32 * std::f32::consts::TAU;
                let d = v(a.sin() * b.cos(), a.cos(), a.sin() * b.sin());
                let q = v(pw(d.x), pw(d.y), pw(d.z));
                self.v.push(Vert { p: at.at(q.mul(r)), n: at.dir(v(q.x / r.x, q.y / r.y, q.z / r.z)).unit(), c });
            }
        }
        for i in 0..rings {
            for j in 0..seg {
                let k = base + i * (seg + 1) + j;
                self.face([k, k + 1, k + seg + 1]);
                self.face([k + 1, k + seg + 2, k + seg + 1]);
            }
        }
        self
    }
    /// 面の向きを、頂点の向きにそろえて足す。
    pub fn face(&mut self, mut f: [usize; 3]) {
        let q = f.map(|i| self.v[i]);
        let g = (q[1].p - q[0].p).cross(q[2].p - q[0].p);
        if g.dot(g) < 1e-12 {
            return;
        }
        if g.dot(q[0].n + q[1].n + q[2].n) < 0.0 {
            f.swap(1, 2);
        }
        self.f.push(f.map(|i| i as u16));
    }
    /// 先が細くなる筒。y の向きに伸びる。
    pub fn cone(&mut self, at: M, r0: f32, r1: f32, h: f32, seg: usize, c: V3) -> &mut Self {
        let base = self.v.len();
        for j in 0..=seg {
            let (s, k) = (j as f32 / seg as f32 * std::f32::consts::TAU).sin_cos();
            for (r, y) in [(r0, 0.0), (r1, h)] {
                self.v.push(Vert { p: at.at(v(k * r, y, s * r)), n: at.dir(v(k, 0.2, s)).unit(), c });
            }
        }
        for j in 0..seg {
            let k = base + j * 2;
            self.face([k, k + 1, k + 2]);
            self.face([k + 1, k + 3, k + 2]);
        }
        self
    }
}
