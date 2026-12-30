//! 動物と景色の形。どれも +z が前。
use crate::math::*;
use crate::render::{Mesh, Vert};
use std::collections::HashMap;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Mood {
    #[default]
    Plain,
    /// 必死、びっくり
    Strain,
    Happy,
    Dizzy,
}

pub struct Beast {
    pub body: Mesh,
    /// 表情ごとの頭。`Mood` の順
    pub heads: [Mesh; 4],
    pub leg: Mesh,
    pub tail: Mesh,
    pub legs: Vec<V3>,
    pub neck: V3,
    pub tail_at: V3,
    /// 右と左の翼と、右のつけ根(ワシ)
    pub wings: Option<([Mesh; 2], V3)>,
}
pub struct Models {
    pub wombat: Beast,
    pub dingo: Beast,
    pub fox: Beast,
    pub eagle: Beast,
    pub cube: Mesh,
    /// 親分の冠
    pub crown: Mesh,
    pub rock: [Mesh; 3],
    pub grass: [Mesh; 3],
    pub tree: [Mesh; 2],
    /// 乾いた土地の低い茂み
    pub bush: Mesh,
    pub mound: Mesh,
    pub hole: Mesh,
}

fn at(x: f32, y: f32, z: f32) -> M {
    M::ID.mv(x, y, z)
}

/// Blender で作った部品(art/make.py が書き出す)。
static BEASTS: &[u8] = include_bytes!("../assets/beasts.bin");
/// art/scenery.py で作る岩や草木
static SCENERY: &[u8] = include_bytes!("../assets/scenery.bin");

/// 部品を読む。`unit` は位置の 1 m。
fn parts(mut d: &[u8], unit: f32) -> HashMap<String, Mesh> {
    let mut take = |n: usize| {
        let (a, b) = d.split_at(n);
        d = b;
        a
    };
    let mut out = HashMap::new();
    let count = take(1)[0];
    for _ in 0..count {
        let n = take(1)[0] as usize;
        let name = String::from_utf8(take(n).to_vec()).unwrap();
        let head = take(4);
        let u = |b: &[u8]| u16::from_le_bytes([b[0], b[1]]);
        let (nv, nf) = (u(head) as usize, u(&head[2..]) as usize);
        let mut m = Mesh::default();
        for q in take(nv * 12).chunks(12) {
            let p = |i: usize| u(&q[i * 2..]) as i16 as f32 / unit;
            let n = |i: usize| q[6 + i] as i8 as f32 / 127.0;
            let c = |i: usize| q[9 + i] as f32 / 127.0;
            m.v.push(Vert { p: v(p(0), p(1), p(2)), n: v(n(0), n(1), n(2)), c: v(c(0), c(1), c(2)) });
        }
        for _ in 0..nf {
            let f = take(7);
            let kind = f[6];
            m.f.push([u(f), u(&f[2..]), u(&f[4..])]);
            if kind > 0 {
                let q = take(12);
                let p = |i: usize| u(&q[i * 2..]) as i16 as f32 / 4096.0;
                m.skin.resize(m.f.len(), None);
                m.skin[m.f.len() - 1] = Some((kind - 1, [[p(0), p(1)], [p(2), p(3)], [p(4), p(5)]]));
            }
        }
        out.insert(name, m);
    }
    out
}

fn beast(all: &mut HashMap<String, Mesh>, who: &str, legs: Vec<V3>, neck: V3, tail_at: V3) -> Beast {
    let mut get = |p: &str| all.remove(&format!("{who}_{p}")).expect("assets/beasts.bin に部品がない");
    Beast { body: get("body"), heads: ["head0", "head1", "head2", "head3"].map(&mut get), leg: get("leg"), tail: get("tail"), legs, neck, tail_at, wings: None }
}
/// 左右を入れかえた形。
fn mirror(m: &Mesh) -> Mesh {
    let flip = |p: V3| v(-p.x, p.y, p.z);
    Mesh { v: m.v.iter().map(|q| Vert { p: flip(q.p), n: flip(q.n), c: q.c }).collect(), f: m.f.iter().map(|f| [f[0], f[2], f[1]]).collect(), two_sided: m.two_sided, skin: m.skin.iter().map(|s| s.map(|(k, q)| (k, [q[0], q[2], q[1]]))).collect() }
}

impl Models {
    pub fn new() -> Models {
        let mut land = parts(SCENERY, 4096.0);
        let mut get = |n: &str| land.remove(n).expect("assets/scenery.bin に部品がない");
        let rock = ["rock0", "rock1", "rock2"].map(&mut get);
        let grass = ["grass0", "grass1", "grass2"].map(&mut get).map(|m| Mesh { two_sided: true, ..m });
        let tree = ["tree0", "tree1"].map(&mut get);
        let (bush, mound, cube) = (get("bush"), get("mound"), get("cube"));
        let mut crown = Mesh::default();
        let gold = v(1.5, 1.10, 0.15);
        crown.cone(at(0.0, 0.0, 0.0), 0.24, 0.28, 0.14, 10, gold);
        for i in 0..5 {
            let (s, c) = (i as f32 * 1.2566).sin_cos();
            crown.cone(at(c * 0.24, 0.12, s * 0.24), 0.08, 0.005, 0.20, 5, gold);
        }
        crown.two_sided = true;
        let mut hole = Mesh::default();
        hole.ball(at(0.0, 0.52, -0.06), v(0.76, 0.68, 0.18), 1.0, 14, v(0.035, 0.025, 0.04));
        let mut all = parts(BEASTS, 8192.0);
        let sides = |x: f32, y: f32, front: f32, x2: f32, back: f32| vec![v(-x, y, front), v(x, y, front), v(-x2, y, back), v(x2, y, back)];
        let wombat = beast(&mut all, "wombat", sides(0.23, 0.26, 0.40, 0.26, -0.42), v(0.0, 0.62, 0.70), v(0.0, 0.50, -0.70));
        let mut canine = |who: &str| beast(&mut all, who, sides(0.16, 0.62, 0.34, 0.14, -0.44), v(0.0, 1.30, 0.56), v(0.0, 0.88, -0.56));
        let (dingo, fox) = (canine("dingo"), canine("fox"));
        let mut eagle = beast(&mut all, "eagle", vec![v(-0.12, 0.22, 0.04), v(0.12, 0.22, 0.04)], v(0.0, 0.98, 0.08), v(0.0, 0.46, -0.48));
        let wing = all.remove("eagle_wing").expect("assets/beasts.bin に部品がない");
        eagle.wings = Some(([wing.clone(), mirror(&wing)], v(0.24, 0.64, 0.0)));
        Models { wombat, dingo, fox, eagle, cube, crown, rock, grass, tree, bush, mound, hole }
    }
}
