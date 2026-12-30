//! 3D の計算。x は右、y は上、z は奥。
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
pub const fn v(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}
impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for V3 {
    type Output = V3;
    fn mul(self, k: f32) -> V3 {
        v(self.x * k, self.y * k, self.z * k)
    }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        self * -1.0
    }
}
impl V3 {
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        v(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn unit(self) -> V3 {
        self * (1.0 / self.dot(self).sqrt().max(1e-6))
    }
    pub fn mul(self, o: V3) -> V3 {
        v(self.x * o.x, self.y * o.y, self.z * o.z)
    }
    pub fn lerp(self, o: V3, t: f32) -> V3 {
        self + (o - self) * t
    }
}

/// 回転・拡大(列ベクトル 3 本)と移動。
#[derive(Clone, Copy)]
pub struct M {
    pub c: [V3; 3],
    pub t: V3,
}
impl M {
    pub const ID: M = M { c: [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)], t: v(0.0, 0.0, 0.0) };
    pub fn dir(&self, p: V3) -> V3 {
        self.c[0] * p.x + self.c[1] * p.y + self.c[2] * p.z
    }
    pub fn at(&self, p: V3) -> V3 {
        self.dir(p) + self.t
    }
    /// 先に `o`、次に `self` をかける。
    pub fn then(&self, o: M) -> M {
        M { c: o.c.map(|c| self.dir(c)), t: self.at(o.t) }
    }
    pub fn mv(self, x: f32, y: f32, z: f32) -> M {
        self.then(M { t: v(x, y, z), ..M::ID })
    }
    pub fn scale(self, x: f32, y: f32, z: f32) -> M {
        self.then(M { c: [v(x, 0.0, 0.0), v(0.0, y, 0.0), v(0.0, 0.0, z)], ..M::ID })
    }
    /// 右から見て、正の角度で鼻先が下がる。
    pub fn rx(self, a: f32) -> M {
        let (s, c) = a.sin_cos();
        self.then(M { c: [v(1.0, 0.0, 0.0), v(0.0, c, s), v(0.0, -s, c)], ..M::ID })
    }
    pub fn ry(self, a: f32) -> M {
        let (s, c) = a.sin_cos();
        self.then(M { c: [v(c, 0.0, -s), v(0.0, 1.0, 0.0), v(s, 0.0, c)], ..M::ID })
    }
    pub fn rz(self, a: f32) -> M {
        let (s, c) = a.sin_cos();
        self.then(M { c: [v(c, s, 0.0), v(-s, c, 0.0), v(0.0, 0.0, 1.0)], ..M::ID })
    }
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 種から決まる乱数。
#[derive(Clone)]
pub struct Rng(pub u32);
impl Rng {
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16777216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}
/// 場所から決まる 0〜1 の値。
pub fn hash(a: i32, b: i32) -> f32 {
    let mut h = (a.wrapping_mul(374761393)).wrapping_add(b.wrapping_mul(668265263)) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}
