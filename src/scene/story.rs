//! 物語の絵。宇宙から大地へ降り、ウォンバットの暮らしと、敵の来た夜を見せる。
use super::cry::Cry;
use super::ending::{DEN, DEN_Z, HILL};
use super::*;
use crate::story::*;

const LEFT: f32 = -PI / 2.0;
/// 草を食べる場所と、フンを置く場所
const MEAL: f32 = 46.0;
const POST: f32 = 54.0;

struct Maps {
    earth: Image,
    /// 東経 108〜160 度、南緯 7〜46 度
    land: Image,
    clouds: Image,
}
fn maps() -> &'static Maps {
    static S: std::sync::OnceLock<Maps> = std::sync::OnceLock::new();
    S.get_or_init(|| Maps { earth: Image::png(include_bytes!("../../assets/earth.png")), land: Image::png(include_bytes!("../../assets/australia.png")), clouds: Image::png(include_bytes!("../../assets/clouds.png")) })
}

/// 上と下の黒い帯
const BARS: (f32, f32) = (12.0, 147.0);

/// 度で返す、速い atan2。誤差は 0.001 度ほど。
fn degrees(y: f32, x: f32) -> f32 {
    let (a, b) = (x.abs(), y.abs());
    let z = a.min(b) / a.max(b).max(1e-9);
    let s = z * z;
    let r = z * (0.999_977_3 + s * (-0.332_623_5 + s * (0.193_543_5 + s * (-0.116_432_9 + s * (0.052_653_3 - s * 0.011_721_2)))));
    let r = if b > a { PI / 2.0 - r } else { r };
    (if x < 0.0 { PI - r } else { r }).copysign(y).to_degrees()
}

impl Scene {
    pub(super) fn story(&mut self, t: f32) {
        let fog = (self.r.fog, self.r.fog_from, self.r.fog_to);
        (self.r.fog_from, self.r.fog_to) = (14.0, 46.0);
        // 夕焼けから夜へ
        let night = smooth((t - DUSK - 1.0) / 6.0);
        self.r.fog = v(1.0, 0.56, 0.34).lerp(v(0.16, 0.20, 0.36), night);
        self.r.ambient = v(0.62, 0.50, 0.52).lerp(v(0.46, 0.50, 0.68), night);
        self.r.light = v(0.95, 0.72, 0.50).lerp(v(0.74, 0.74, 0.72), night);
        let top = v(0.26, 0.24, 0.48).lerp(v(0.025, 0.035, 0.13), night);
        let sky = move |s: &mut Scene| s.heaven(top, night, (night < 0.9).then_some(0.10 - night * 0.30));
        if t < FALL {
            self.space(t);
        } else if t < DUSK {
            self.descend(t - FALL);
        } else if t < GRAZE {
            self.wake(t, sky);
        } else if t < MARK {
            self.graze(t, sky);
        } else if t < GUARD {
            self.mark(t, sky);
        } else if t < RAID {
            self.plug(t, sky);
        } else if t < STAND {
            self.raid(t, sky);
        } else {
            self.stand(t, sky);
        }
        (self.r.fog, self.r.fog_from, self.r.fog_to) = fog;

        let near = |at: f32, k: f32| (1.0 - (t - at).abs() / k).max(0.0);
        let full = |s: &mut Scene, c: V3, a: f32| {
            if a > 0.0 {
                s.r.rect(0, 0, W as i32, H as i32, c, a);
            }
        };
        full(self, v(0.0, 0.0, 0.0), near(0.0, 0.9).max([DUSK, GRAZE, MARK, GUARD, RAID, STAND].iter().map(|k| near(*k, 0.25)).fold(0.0, f32::max)));
        // 雲を抜けるときと、タイトルへ移るとき
        full(self, v(0.95, 0.97, 1.0), smooth(near(FALL, 1.0) * 1.3));
        full(self, WHITE, smooth((t - OVER + 0.35) / 0.3));

        // 映画のような黒い帯に、字幕を出す
        self.r.rect(0, 0, W as i32, BARS.0 as i32, v(0.0, 0.0, 0.0), 1.0);
        self.r.rect(0, BARS.1 as i32, W as i32, H as i32 - BARS.1 as i32, v(0.0, 0.0, 0.0), 1.0);
        let lines = [
            (0.8, FALL - 0.4, l("青い星の、南の大陸オーストラリア", "Far to the south of a blue planet: Australia", "蓝色星球的南方大陆，澳大利亚")),
            (FALL + 0.4, DUSK, l("その乾いた大地に、ウォンバットが暮らしている", "On its dry land lives a wombat", "干燥的大地上，住着一只袋熊")),
            (DUSK + 0.2, GRAZE, l("日が暮れると、巣穴から起き出して", "When the sun goes down, it leaves its burrow", "太阳下山，它就从洞穴里出来")),
            (GRAZE + 0.2, MARK, l("夜ごと何時間も、草をもぐもぐ", "and munches grass for hours, every night", "每天夜里，要吃上好几个小时的草")),
            (MARK + 0.2, GUARD, l("フンは、なんと四角。縄張りの目印になる", "Its poop is cube-shaped, and marks its land", "便便竟然是方的，用来标记领地")),
            (GUARD + 0.2, RAID, l("敵が来たら巣穴へ。硬いお尻でふたをする", "In danger, its tough butt plugs the burrow", "敌人来了就钻进洞，用硬屁股堵住洞口")),
            (RAID + 0.2, STAND, l("ある夜、冠の親分が、縄張りを奪いに来た", "One night, a crowned boss came to take its land", "一天夜里，戴冠的老大来抢领地了")),
            (STAND + 0.2, OVER, l("夜が明けるまで、お尻で縄張りを守れ！", "Defend your land, butt first, till dawn!", "天亮之前，用屁股守住领地！")),
        ];
        if let Some((a, _, s)) = lines.iter().find(|(a, b, _)| (*a..*b).contains(&t)) {
            let c = v(0.0, 0.0, 0.0).lerp(if t > STAND { YELLOW } else { WHITE }, smooth((t - a) / 0.4));
            self.text.fit(&mut self.r, 160.0, 149.5, 0.5, s, 14.5, 312.0, c);
        }
        self.text.draw(&mut self.r, 316.0, 0.0, 1.0, l("スペース: タイトルへ", "Space: skip to title", "空格: 到标题"), 9.5, v(0.6, 0.66, 0.78));
    }

    /// 回る地球へ近づき、オーストラリアを正面にとらえる。
    fn space(&mut self, t: f32) {
        self.r.rect(0, 0, W as i32, H as i32, v(0.004, 0.006, 0.022), 1.0);
        for i in 0..110 {
            let k = 0.25 + 0.55 * hash(i, 3) + 0.2 * (self.clock * 2.5 + i as f32).sin();
            self.r.ring(hash(i, 1) * W as f32, hash(i, 2) * H as f32, 0.2, 0.5 + 0.5 * hash(i, 5), WHITE, k);
        }
        let turn = smooth(t / 4.4);
        let (lat, lon) = ((8.0 - 33.5 * turn).to_radians(), (52.0 + 82.0 * turn).to_radians());
        // 高さは、同じ割合で縮めると、近づく速さが一定に見える
        let high = 2.9 * (0.26f32 / 2.9).powf(smooth((t - 1.4) / (FALL - 1.2)));
        let ((sa, ca), (so, co)) = (lat.sin_cos(), lon.sin_cos());
        let (out, east, north) = (v(ca * co, sa, ca * so), v(-so, 0.0, co), v(-sa * co, ca, -sa * so));
        let (eye, m, drift) = (out * (1.0 + high), maps(), t * 0.004);
        let sun = (out * 0.75 - east * 0.75 + north * 0.45).unit();
        let c = eye.dot(eye) - 1.0;
        let lens = 0.42 / (H as f32 / 2.0);
        self.r.paint(W, H, move |x, y| {
            if y < BARS.0 || y >= BARS.1 {
                return (WHITE, 0.0);
            }
            let d = (east * ((x + 0.5 - W as f32 / 2.0) * lens) - north * ((y + 0.5 - H as f32 / 2.0) * lens) - out).unit();
            let b = eye.dot(d);
            let disc = b * b - c;
            if disc < 0.0 {
                // 縁の外に、うすい大気の光
                let gap = (c + 1.0 - b * b).max(0.0).sqrt() - 1.0;
                return (v(0.35, 0.62, 1.0), 0.55 * (-gap * 26.0).exp());
            }
            let p = eye + d * (-b - disc.sqrt());
            let (lat, lon) = (degrees(p.y, (p.x * p.x + p.z * p.z).sqrt()), degrees(p.z, p.x));
            let (u, w) = ((lon - 108.0) / 52.0, (-7.0 - lat) / 39.0);
            let edge = (u.min(1.0 - u).min(w).min(1.0 - w) * 12.0).clamp(0.0, 1.0);
            let world = || m.earth.tone(lon / 360.0 + 0.5, 0.5 - lat / 180.0);
            let col = if edge >= 1.0 {
                m.land.tone(u, w)
            } else if edge > 0.0 {
                world().lerp(m.land.tone(u, w), edge)
            } else {
                world()
            };
            let cloud = m.clouds.tone(lon / 360.0 + 0.5 + drift, 0.5 - lat / 180.0).x;
            let col = col.lerp(WHITE, cloud * 0.9);
            let lit = p.dot(sun);
            let rim = 1.0 + p.dot(d);
            let col = col * (0.10 + 1.12 * ((lit + 0.12) * 1.2).clamp(0.0, 1.0));
            (col.lerp(v(0.45, 0.70, 1.0), (rim * rim * 0.8).min(0.8) * (0.25 + lit.max(0.0))), 1.0)
        });
    }
    /// 雲を抜け、赤い大地の巣穴へ降りる。
    fn descend(&mut self, u: f32) {
        let k = smooth(u / 4.3);
        let k = 1.0 - (1.0 - k).powf(1.6);
        self.r.fog = v(0.86, 0.84, 0.82);
        (self.r.fog_from, self.r.fog_to) = (45.0, 120.0);
        self.r.ambient = v(0.62, 0.60, 0.60);
        self.r.light = v(0.90, 0.84, 0.70);
        let (a, b) = (v(DEN - 16.0, 46.0, -46.0), v(DEN - 0.4, 2.3, -7.6));
        self.aim_at(a.lerp(b, k), v(DEN - 3.0, 0.0, 8.0).lerp(v(DEN, 1.1, 0.4), k), 0.80);
        self.heaven(v(0.28, 0.50, 0.84), 0.0, None);
        let lit = self.r.ambient + self.r.light * 0.62;
        for i in -16..16 {
            for j in -7..24 {
                let (x, z) = (DEN + i as f32 * 5.0, j as f32 * 5.0);
                let far = (v(x + 2.5, 0.0, z + 2.5) - self.eye).dot((self.look - self.eye).unit());
                if far < -4.0 {
                    continue;
                }
                let c = v(0.74, 0.42, 0.24).lerp(v(0.72, 0.60, 0.36), hash(i, j + 40)).lerp(v(0.50, 0.48, 0.28), 0.6 * hash(i / 2, j / 2 + 90));
                let c = c.mul(lit) * (0.88 + 0.16 * hash(i, j));
                self.r.quad([v(x, 0.0, z), v(x, 0.0, z + 5.0), v(x + 5.0, 0.0, z + 5.0), v(x + 5.0, 0.0, z)], c.lerp(self.r.fog, ((far - 45.0) / 75.0).clamp(0.0, 1.0)), 1.0);
            }
        }
        // 蛇行する川
        let bend = |k: i32| {
            let z = k as f32 * 4.0;
            v(DEN - 17.0 + (z * 0.11).sin() * 5.0, 0.02, z)
        };
        let (blue, w) = (v(0.24, 0.52, 0.74).mul(lit), v(1.5, 0.0, 0.0));
        for k in -7..22 {
            let far = ((bend(k) - self.eye).dot((self.look - self.eye).unit()) - 45.0) / 75.0;
            self.r.quad([bend(k) - w, bend(k + 1) - w, bend(k + 1) + w, bend(k) + w], blue.lerp(self.r.fog, far.clamp(0.0, 1.0)), 1.0);
        }
        for i in 0..34 {
            let (x, z) = (DEN + (hash(i, 71) - 0.5) * 52.0, 3.6 + hash(i, 72) * 44.0);
            if (x - bend((z / 4.0) as i32).x).abs() < 3.0 || (x - DEN).abs() < 3.2 && z < 7.0 {
                continue;
            }
            let at = M::ID.mv(x, 0.0, z).ry(i as f32 * 2.1);
            match i % 5 {
                0 => {
                    self.r.tint = v(1.15, 0.80, 0.66);
                    self.r.mesh(&self.m.rock[i as usize % 3], &at.scale(1.8, 1.6, 1.8));
                }
                1 => self.r.mesh(&self.m.bush, &at.scale(1.8, 1.5, 1.8)),
                _ => self.r.mesh(&self.m.tree[i as usize % 2], &at),
            }
            self.r.tint = WHITE;
        }
        self.den();
    }
    /// 夕暮れに、巣穴から起き出す。
    fn wake(&mut self, t: f32, sky: impl Fn(&mut Scene)) {
        let u = t - WAKE;
        self.aim_at(v(DEN, 1.35 - 0.05 * u.max(0.0), -4.4), v(DEN, 1.0, 0.4), 0.80);
        sky(self);
        self.ground();
        self.den();
        let out = smooth(u / 1.4);
        let walk = (out > 0.0 && out < 1.0) as i32 as f32;
        let yawn = (((u - 1.8) / 1.0).clamp(0.0, 1.0) * PI).sin();
        let p = v(DEN, 0.0, (DEN_Z - 0.35) * (1.0 - out) - 0.35 * out);
        self.shadow(p, 0.7, 0.5 * out);
        let up = 1.0 - smooth((u + 0.4) / 0.4);
        // 起きたら、ぶるっと体を振るう
        let shiver = if (2.7..3.2).contains(&u) { (t * 60.0).sin() * 0.06 } else { 0.0 };
        self.beast(None, M::ID.mv(p.x, 0.0, p.z).ry(PI + shiver).rz(shiver).scale(1.0, 1.0 + yawn * 0.05, 1.0), Pose { mood: if u < -0.3 || yawn > 0.3 { Mood::Happy } else { Mood::Plain }, step: t * 18.0, stride: 0.5 * walk, crouch: up * 0.12, head: up * 0.12 - yawn * 0.16, ..Pose::default() });
        if u < -0.3 {
            if let Some((x, y, _)) = self.r.project(p + v(0.40, 0.75, -0.7)) {
                let a = (t * 0.6) % 1.0;
                self.text.draw(&mut self.r, x + a * 24.0, y - a * 34.0 - 8.0, 0.5, "z", (10.0 + a * 9.0).round(), PALE);
            }
        }
    }
    /// 夜の草原で、草をかみちぎる。
    fn graze(&mut self, t: f32, sky: impl Fn(&mut Scene)) {
        let u = t - GRAZE;
        self.aim_at(v(MEAL - 0.5 - u * 0.10, 1.05, -3.9), v(MEAL - 0.5 - u * 0.10, 0.82, 0.0), 0.80);
        sky(self);
        self.ground();
        let p = v(MEAL, 0.0, 0.0);
        self.shadow(p, 0.8, 0.5);
        let bite = (t / CHEW).fract();
        let munch = (bite * TAU).sin();
        let left = 1.0 - (u / 4.4).clamp(0.0, 1.0);
        self.r.tint = v(0.95, 0.85, 0.80);
        for (i, (x, z)) in [(-1.28, -0.12), (-1.45, 0.16), (-1.12, 0.22)].into_iter().enumerate() {
            let k = 0.35 + 0.55 * left;
            self.r.mesh(&self.m.grass[i], &M::ID.mv(p.x + x, 0.0, z).ry(i as f32 * 2.0 + munch * 0.06).scale(0.7, k, 0.7));
        }
        self.r.tint = WHITE;
        self.beast(None, M::ID.mv(p.x, 0.0, p.z).ry(LEFT - 0.30), Pose { mood: if bite > 0.5 { Mood::Happy } else { Mood::Plain }, head: 0.34 + munch * 0.07, wag: munch * 0.2, crouch: 0.03, ..Pose::default() });
        for i in 0..6 {
            let a = (bite + i as f32 * 0.07) % 1.0;
            let s = hash(i, (t / CHEW) as i32) - 0.5;
            self.r.dot(p + v(-1.15 + s * 0.8 * a, 0.35 + a * 0.7 - a * a, -0.25 - a * 0.2), 0.05, GREEN, 1.0 - a);
        }
    }
    /// 四角いフンを、点々と置く。
    fn mark(&mut self, t: f32, sky: impl Fn(&mut Scene)) {
        const STEP: f32 = 0.85;
        let gone: f32 = POPS.iter().map(|k| smooth((t - k - 0.35) / 0.45)).sum();
        let x = POST - 0.1 - gone * 0.45;
        self.aim_at(v(x, 1.25, -4.4), v(x, 0.86, 0.0), 0.80);
        sky(self);
        self.ground();
        // 力んで、出したら 1 歩進む
        let push = POPS.iter().map(|k| smooth((t - k + 0.55) / 0.4) * (1.0 - smooth((t - k) / 0.12))).fold(0.0, f32::max);
        let me = POST - gone * STEP;
        let yaw = LEFT - 0.25;
        for (i, k) in POPS.iter().enumerate() {
            let a = ((t - k) / 0.38).clamp(0.0, 1.0);
            if t < *k {
                continue;
            }
            let from = POST - i as f32 * STEP;
            let (x, y) = (lerp(from + 0.62, from + 1.28, a), 0.55 * (1.0 - a) + (a * PI).sin() * 0.30);
            let squash = 1.0 - 0.25 * (1.0 - ((t - k - 0.38) / 0.15).abs()).max(0.0);
            let z = 0.12;
            self.shadow(v(x, 0.0, z), 0.40, 0.4);
            self.r.mesh(&self.m.cube, &M::ID.mv(x, y, z).ry(0.2 + a * 0.3 * (i as f32 - 1.0)).scale(0.78, 0.78 * squash, 0.78));
            let s = (t - k - 0.4) / 0.5;
            if (0.0..1.0).contains(&s) {
                for j in 0..7 {
                    let (sn, cs) = (j as f32 * TAU / 7.0).sin_cos();
                    self.r.dot(v(x + cs * (0.35 + s * 0.5), 0.35 + sn * (0.3 + s * 0.4), z - 0.3), 0.08, YELLOW, 1.0 - s);
                }
            }
        }
        self.shadow(v(me, 0.0, 0.0), 0.8, 0.5);
        let walk = (gone.fract() > 0.02 && gone.fract() < 0.98) as i32 as f32;
        let shake = push * (t * 55.0).sin() * 0.02;
        self.beast(None, M::ID.mv(me + shake, 0.0, 0.0).ry(yaw).rx(-push * 0.10), Pose { mood: if push > 0.3 { Mood::Strain } else if t > POPS[0] { Mood::Happy } else { Mood::Plain }, step: t * 18.0, stride: walk * 0.5, crouch: push * 0.10, look: -0.5 * (1.0 - push), wag: (t * 10.0).sin() * 0.2, ..Pose::default() });
    }
    /// 巣穴へ頭から飛び込み、硬いお尻でふさぐ。
    fn plug(&mut self, t: f32, sky: impl Fn(&mut Scene)) {
        let (u, after) = (t - GUARD, t - NIP);
        self.aim_at(v(DEN + 0.35, 1.35, -4.3), v(DEN + 0.35, 0.98, 0.4), 0.80);
        sky(self);
        self.ground();
        self.den();
        let (run, turn, dive) = (smooth(u / 1.1), smooth((u - 0.9) / 0.4), smooth((u - 1.3) / 0.5));
        let p = v(DEN + 3.6 * (1.0 - run), 0.0, -0.2 + dive * (DEN_Z - 0.05));
        self.shadow(p, 0.7, 0.5 * (1.0 - dive * 0.6));
        let jolt = if after > 0.0 { (-after * 7.0).exp() * (after * 40.0).sin() * 0.05 } else { 0.0 };
        let wiggle = if dive >= 1.0 && after < -0.3 { (t * 14.0).sin() * 0.10 } else { 0.0 };
        self.beast(None, M::ID.mv(p.x, 0.0, p.z + jolt).ry(LEFT * (1.0 - turn) + wiggle), Pose { step: t * 24.0, stride: if dive < 1.0 { 0.7 } else { 0.0 }, wag: wiggle * 2.0, ..Pose::default() });
        // 追ってきたディンゴが、お尻をかんで目を回す
        let come = smooth((u - 1.2) / 1.4);
        let leap = smooth((after + 0.22) / 0.22) * (1.0 - smooth((after - 0.05) / 0.3));
        let back = smooth((after - 0.05) / 0.4);
        let d = v(DEN + 4.6, 0.0, -1.1).lerp(v(DEN + 1.0, 0.0, -0.75), come).lerp(v(DEN + 0.42, 0.12, -0.32), leap).lerp(v(DEN + 1.55, 0.0, -0.85), back);
        if after > 0.12 {
            self.dizzy(Kind::Dingo, d, -0.75, 0.85);
        } else if u > 1.2 {
            self.shadow(d, 0.5, 0.45);
            self.beast(Some(Kind::Dingo), M::ID.mv(d.x, d.y, d.z).ry(LEFT + 0.75 * come).scale(0.85, 0.85, 0.85), Pose { step: t * 24.0, stride: if come < 1.0 { 0.8 } else { 0.0 }, long: leap * 0.15, head: -0.2 * leap, wag: (t * 8.0).sin() * 0.3, ..Pose::default() });
        }
        if (0.0..0.4).contains(&after) {
            for i in 0..9 {
                let (s, c) = (i as f32 * TAU / 9.0).sin_cos();
                let far = 0.25 + after * 2.0;
                self.r.dot(v(DEN + 0.2 + c * far, 0.62 + s * far, -0.5), 0.10, WHITE, 1.0 - after * 2.5);
            }
        }
        if (0.0..1.5).contains(&after) {
            self.burst(Cry::Clang, 160.0, 42.0, 0.85, after);
        }
    }
    /// 月の丘に、親分と手下が現れる。
    fn raid(&mut self, t: f32, sky: impl Fn(&mut Scene)) {
        let u = t - RAID;
        self.aim_at(v(HILL, 0.75, -5.6 + u * 0.28), v(HILL, 1.32, 0.0), 0.80);
        sky(self);
        self.ground();
        // 月を背にして、暗い影から浮かび上がる
        let seen = smooth((u - 0.5) / 1.8);
        let light = (self.r.ambient, self.r.light);
        self.r.ambient = self.r.ambient * (0.12 + 0.88 * seen);
        self.r.light = self.r.light * seen;
        let come = 1.0 - smooth(u / 2.4);
        let howl = smooth((u - 2.4) / 0.4) * (1.0 - smooth((u - 4.2) / 0.4));
        for (kind, x, z, k) in [(Kind::Fox, -1.75, 0.3, 0.85), (Kind::Dingo, 1.75, 0.4, 0.95), (Kind::Boss, 0.0, 0.0, 1.22)] {
            let p = v(HILL + x, 0.0, z + come * 4.0);
            self.shadow(p, 0.6 * k, 0.5);
            let boss = kind == Kind::Boss;
            self.beast(Some(kind), M::ID.mv(p.x, 0.0, p.z).ry(PI - x * 0.12).scale(k, k, k), Pose { mood: if boss { Mood::Plain } else { Mood::Happy }, step: t * 12.0 + x, stride: 0.5 * smooth(come * 5.0), head: if boss { -0.22 * howl } else { 0.0 }, wag: (t * 5.0 + x).sin() * 0.3, ..Pose::default() });
        }
        let e = v(HILL + 1.2 - u * 0.35, 2.55 + (t * 2.0).sin() * 0.10, 1.2);
        self.beast(Some(Kind::Eagle), M::ID.mv(e.x, e.y, e.z).ry(PI + 0.3).scale(0.8, 0.8, 0.8), Pose { wing: (t * 8.0).sin() * 0.6, ..Pose::default() });
        (self.r.ambient, self.r.light) = light;
    }
    /// 後ろから来る敵を、お尻でまとめて飛ばす。
    fn stand(&mut self, t: f32, sky: impl Fn(&mut Scene)) {
        let (u, after) = (t - STAND, t - HIT);
        self.aim_at(v(HILL, 1.25, -4.6), v(HILL, 0.98, 0.0), 0.80);
        sky(self);
        self.ground();
        let fly = after.max(0.0);
        let come = smooth(u / (HIT - STAND));
        for (i, (kind, x, k)) in [(Kind::Fox, -1.35, 0.80), (Kind::Dingo, 1.35, 0.88), (Kind::Boss, 0.25, 1.05)].into_iter().enumerate() {
            let p = v(HILL + x * (1.0 + (1.0 - come) * 0.8), 0.0, 1.35 + (1.0 - come) * 6.5);
            if after < 0.0 {
                self.shadow(p, 0.55 * k, 0.5);
                self.beast(Some(kind), M::ID.mv(p.x, (t * 11.0 + i as f32).sin().abs() * 0.08, p.z).ry(PI + x * 0.3).scale(k, k, k), Pose { step: t * 20.0 + i as f32, stride: 0.7, head: -0.1, ..Pose::default() });
            } else {
                let q = p + v((x - 0.1) * 5.0 * fly, 5.0 * fly - 2.0 * fly * fly, 9.0 * fly);
                self.beast(Some(kind), M::ID.mv(q.x, q.y + 0.6, q.z).ry(t * 9.0).rx(t * 11.0).mv(0.0, -0.6, 0.0).scale(k, k, k), Pose { mood: Mood::Dizzy, stride: 0.9, step: t * 24.0, ..Pose::default() });
            }
        }
        let wind = smooth((after + 0.8) / 0.4) * (1.0 - smooth((after + 0.12) / 0.12));
        let push = smooth((after + 0.10) / 0.10) * (1.0 - smooth((after - 0.3) / 0.4));
        let p = v(HILL - 0.35, 0.0, -0.75 - wind * 0.30 + push * 0.75);
        self.shadow(p, 0.75, 0.5);
        let wag = if after < -0.8 { (t * 13.0).sin() * smooth((u - 1.0) / 0.4) } else { 0.0 };
        self.beast(None, M::ID.mv(p.x, 0.0, p.z).ry(PI + wag * 0.12 + 0.12).rx(push * 0.16 - wind * 0.08).rz(wag * 0.05), Pose { mood: if wind > 0.2 || push > 0.2 { Mood::Strain } else if after > 0.0 { Mood::Happy } else { Mood::Plain }, crouch: wind * 0.08, wag, ..Pose::default() });
        if (0.0..0.12).contains(&after) {
            self.r.rect(0, 0, W as i32, H as i32, WHITE, 0.6 * (1.0 - after / 0.12));
        }
        if after > 0.0 {
            self.burst(Cry::Bump, 160.0, 44.0, 1.0, after);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quick_angles_agree_with_the_real_ones() {
        for i in 0..720 {
            let a = (i as f32 * 0.5 - 180.0 + 0.1).to_radians();
            let d = degrees(a.sin() * 0.7, a.cos() * 0.7);
            assert!((d - a.to_degrees()).abs() < 0.01, "{} {d}", a.to_degrees());
        }
    }
}
