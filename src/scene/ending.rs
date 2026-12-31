//! 締めくくりの絵。夜明け、最後のドン、6 つの土地の帰り道、巣穴で眠るまで。
use super::*;
use crate::ending::*;

/// 1 つの土地の幅。帰り道は、月夜の荒れ地から乾いた土地へ右へ進む
const WIDE: f32 = 6.4;
const LANDS: i32 = 6;
/// 巣穴の位置
const DEN: f32 = WIDE * 5.72;
const DEN_Z: f32 = 1.35;
/// 夜明けと最後のドンの場所
const HILL: f32 = -30.0;
const LEFT: f32 = -PI / 2.0;

/// 横の位置にある土地。
fn land_at(x: f32) -> usize {
    (LANDS - 1 - (x / WIDE).floor().clamp(0.0, (LANDS - 1) as f32) as i32) as usize
}
/// 地面の 2 色と、草木にかける色。
fn paint(land: usize) -> (V3, V3, V3) {
    match land {
        0 => (v(0.74, 0.62, 0.38), v(0.55, 0.55, 0.33), v(0.95, 0.85, 0.80)),
        1 => (v(0.60, 0.63, 0.36), v(0.40, 0.54, 0.32), v(0.72, 0.95, 0.66)),
        2 => (v(0.74, 0.50, 0.37), v(0.60, 0.44, 0.36), v(1.05, 0.90, 0.70)),
        3 => (v(0.88, 0.92, 0.98), v(0.74, 0.81, 0.92), v(1.25, 1.20, 1.55)),
        4 => (v(0.42, 0.35, 0.32), v(0.31, 0.27, 0.27), v(0.32, 0.26, 0.26)),
        _ => (v(0.50, 0.48, 0.60), v(0.38, 0.38, 0.52), v(0.60, 0.66, 1.00)),
    }
}
/// 土地ごとに、目を回して見送る敵。
fn foes(land: usize) -> [Kind; 2] {
    match land {
        0 => [Kind::Fox, Kind::Eagle],
        1 => [Kind::Dingo, Kind::Fox],
        2 => [Kind::Fox, Kind::Dingo],
        3 => [Kind::Eagle, Kind::Dingo],
        4 => [Kind::Dingo, Kind::Fox],
        _ => [Kind::Eagle, Kind::Fox],
    }
}

impl Scene {
    pub(super) fn ending(&mut self, g: &Game) {
        let t = g.t;
        let fog = (self.r.fog, self.r.fog_from, self.r.fog_to);
        // 夜から朝焼け、青空へ
        let (dawn, day) = (smooth((t - 0.6) / 3.6), smooth((t - TRIP) / 5.0));
        let mix = |a: V3, b: V3, c: V3| a.lerp(b, dawn).lerp(c, day);
        self.r.fog = mix(v(0.13, 0.17, 0.32), v(1.0, 0.64, 0.38), v(0.80, 0.88, 0.94));
        let top = mix(v(0.025, 0.035, 0.13), v(0.27, 0.30, 0.55), v(0.30, 0.54, 0.86));
        self.r.ambient = mix(v(0.40, 0.44, 0.62), v(0.64, 0.52, 0.54), v(0.62, 0.62, 0.64));
        self.r.light = mix(v(0.60, 0.60, 0.62), v(0.95, 0.74, 0.52), v(0.86, 0.82, 0.70));
        (self.r.fog_from, self.r.fog_to) = (14.0, 46.0);
        let high = -0.13 + 0.25 * smooth((t - 0.8) / 4.6) + 0.28 * day;
        let sky = |s: &mut Scene| s.heaven(top, (1.0 - dawn * 1.2).max(0.0), Some(high));
        if t < BUMP {
            self.sunrise(t, sky);
        } else if t < TRIP {
            self.last_bump(t, sky);
        } else {
            self.way_home(t, sky);
        }
        (self.r.fog, self.r.fog_from, self.r.fog_to) = fog;

        // 場面の変わり目は、暗くしてつなぐ
        let dark = |at: f32, k: f32| (1.0 - (t - at).abs() / k).max(0.0);
        let shade = dark(0.0, 0.7).max(dark(BUMP, 0.25)).max(dark(TRIP, 0.3)).max(dark(OVER, 0.7));
        if shade > 0.0 {
            self.r.rect(0, 0, W as i32, H as i32, v(0.0, 0.0, 0.0), shade);
        }
        if g.note.1 > 0.0 {
            self.text.draw(&mut self.r, 315.0, 3.0, 1.0, g.note.0, 10.5, PALE);
        }
    }
    fn aim_at(&mut self, eye: V3, look: V3, fov: f32) {
        let k = self.shake * self.shake * 0.05;
        let j = v(self.rng.range(-k, k), self.rng.range(-k, k), 0.0);
        (self.eye, self.look) = (eye + j, look + j);
        self.r.begin(&Camera { eye: self.eye, look: self.look, fov, roll: 0.0 });
    }
    /// 映画の字幕のように、下に出す文。
    fn subtitle(&mut self, s: &str, c: V3) {
        self.text.fit(&mut self.r, 160.0, 146.0, 0.5, s, 15.0, 306.0, c);
    }
    /// 土地の色が続く地面と、草木と岩。
    fn ground(&mut self) {
        let lit = self.r.ambient + self.r.light * 0.62;
        let (x0, fog) = ((self.eye.x / 1.6).floor() as i32, self.r.fog);
        for j in -2..11 {
            // 奥ほど、大きなます目にする
            let z = |j: i32| if j < 3 { j as f32 * 1.6 } else { 4.8 + ((j - 3) as f32).powf(1.5) * 1.75 };
            let (near, far) = (z(j), z(j + 1));
            let half = ((near - self.eye.z).max(1.0) * 0.86 / 1.6) as i32 + 2;
            let k = ((near - self.eye.z - 10.0) / 40.0).clamp(0.0, 1.0);
            for i in x0 - half..=x0 + half {
                let x = i as f32 * 1.6;
                let (a, b, _) = paint(land_at(x + 0.8));
                let c = a.lerp(b, hash(i, j + 40)).mul(lit) * (0.86 + 0.20 * hash(i, j));
                self.r.quad([v(x, 0.0, near), v(x, 0.0, far), v(x + 1.6, 0.0, far), v(x + 1.6, 0.0, near)], c.lerp(fog, k), 1.0);
            }
        }
        let seen = |s: &Scene, x: f32, z: f32| (x - s.eye.x).abs() < (z - s.eye.z) * 0.84 + 1.0;
        let first = (self.eye.x / 1.7).floor() as i32;
        for i in first - 9..=first + 9 {
            let (x, z) = (i as f32 * 1.7 + hash(i, 5), 3.4 + hash(i, 6) * 6.5);
            let land = land_at(x);
            // 朝日と巣穴は、木で隠さない
            let sunny = ((x - HILL) / (z + 4.6) - 0.12).abs() < 0.14;
            if !seen(self, x, z) || sunny || (x - DEN).abs() < 2.0 || (land == 1 && self.river(x).abs() < 1.6) {
                continue;
            }
            self.r.tint = paint(land).2;
            let at = M::ID.mv(x, 0.0, z).ry(i as f32 * 2.3);
            match (land, i.rem_euclid(3)) {
                (2, 0 | 1) => {
                    let k = 1.0 + hash(i, 8);
                    self.r.tint = v(1.15, 0.86, 0.74);
                    self.r.mesh(&self.m.rock[i.rem_euclid(3) as usize], &at.scale(k, k * 1.3, k));
                }
                (0, 0) | (3, 1) => self.r.mesh(&self.m.bush, &at.scale(1.3, 1.2, 1.3)),
                _ => self.r.mesh(&self.m.tree[i.rem_euclid(2) as usize], &at),
            }
        }
        // 足もとの草。歩く道は空けておく
        let first = (self.eye.x / 0.8).floor() as i32;
        for i in first - 9..=first + 9 {
            let (x, z) = (i as f32 * 0.8 + hash(i, 25) * 0.6, if i % 3 == 0 { -1.35 } else { 1.0 + hash(i, 26) * 2.4 });
            if !seen(self, x, z) || hash(i, 27) < 0.25 || ((x - DEN).abs() < 1.9) || (land_at(x) == 1 && self.river(x).abs() < 1.2) {
                continue;
            }
            let k = 0.5 + 0.4 * hash(i, 28);
            self.r.tint = paint(land_at(x)).2;
            self.r.mesh(&self.m.grass[i.rem_euclid(3) as usize], &M::ID.mv(x, 0.0, z).ry(i as f32).scale(k, k * 0.9, k));
        }
        self.r.tint = WHITE;
    }
    /// 川の真ん中からの、横の離れ。
    fn river(&self, x: f32) -> f32 {
        x - WIDE * 4.5
    }
    fn dizzy(&mut self, kind: Kind, p: V3, yaw: f32, k: f32) {
        self.shadow(p, 0.55 * k, 0.45);
        let t = self.clock + p.x;
        let at = M::ID.mv(p.x, p.y, p.z).ry(yaw).rz((t * 4.0).sin() * 0.10).scale(k, k, k);
        self.beast(Some(kind), at, Pose { mood: Mood::Dizzy, crouch: 0.06, head: 0.1 + (t * 3.0).sin() * 0.08, wing: -1.05, ..Pose::default() });
        let top = if kind == Kind::Boss { 2.35 } else { 1.95 };
        for i in 0..3 {
            let (s, c) = (self.clock * 5.0 + i as f32 * TAU / 3.0).sin_cos();
            self.r.dot(p + v(c * 0.42, top * k, s * 0.42), 0.13, YELLOW, 1.0);
        }
    }

    /// 朝日を眺める、うしろ姿。
    fn sunrise(&mut self, t: f32, sky: impl Fn(&mut Scene)) {
        let near = smooth(t / BUMP) * 0.7;
        self.aim_at(v(HILL, 1.25, -4.6 + near), v(HILL, 1.02, 0.0), 0.80);
        sky(self);
        self.ground();
        self.dizzy(Kind::Boss, v(HILL + 1.9, 0.0, 0.9), LEFT - 0.5, 0.95);
        let at = v(HILL - 0.75, 0.0, 0.0);
        self.shadow(at, 0.7, 0.5);
        let breath = (self.clock * 2.4).sin();
        // うれしくて、ときどきお尻を振る
        let wag = smooth((t - 2.6) / 0.3) * (1.0 - smooth((t - 4.2) / 0.3)) * (t * 15.0).sin();
        self.beast(None, M::ID.mv(at.x, 0.0, at.z).ry(0.25 + wag * 0.10).rz(wag * 0.05).scale(1.0, 1.0 + breath * 0.012, 1.0), Pose { look: 0.5, lift: 0.06, wag, ..Pose::default() });
        if t > 1.2 {
            self.subtitle(l("長い夜が明けた。縄張りは、もう大丈夫", "The long night is over. The land is safe", "漫长的夜晚结束了，领地平安无事"), WHITE);
        }
    }
    /// 目を回した親分を、朝日の空へ飛ばす。
    fn last_bump(&mut self, t: f32, sky: impl Fn(&mut Scene)) {
        let after = t - HIT;
        let follow = smooth((after - 0.15) / 0.8);
        self.aim_at(v(HILL, 1.35, -4.7), v(HILL, 1.0 + follow * 0.45, 0.0), 0.80);
        sky(self);
        self.ground();
        // お尻は右の奥を向く
        let yaw = LEFT - 0.55;
        let rear = v(-yaw.sin(), 0.0, -yaw.cos());
        let (wind, gone) = (smooth((after + 0.75) / 0.45) * (1.0 - smooth((after + 0.10) / 0.10)), smooth((after + 0.10) / 0.10));
        let hop = ((after - 0.6) * 5.5).max(0.0);
        let hop = if after < 2.6 { hop.sin().abs() * 0.24 * (after > 0.6) as i32 as f32 } else { 0.0 };
        let base = v(HILL - 0.75, 0.0, -0.35);
        let me = base - rear * (wind * 0.42) + rear * (gone * (1.0 - smooth((after - 0.25) / 0.4)) * 0.38);
        // ふらふら寄ってきて、当たったあとは一瞬止まって見える
        let fly = (after - 0.10).max(0.0);
        let come = base + rear * (1.85 + 1.2 * (1.0 - smooth((t - BUMP) / 1.5)));
        if after < 0.10 {
            self.dizzy(Kind::Boss, come + v(0.0, 0.0, (t * 5.0).sin() * 0.05), LEFT + 0.35, 0.95);
        } else if t < STAR {
            let p = come + v(8.0 * fly, 5.6 * fly - 1.1 * fly * fly, 30.0 * fly);
            let k = 0.95 * (1.0 - 0.35 * fly);
            let at = M::ID.mv(p.x, p.y + 0.8, p.z).ry(t * 8.0).rx(t * 11.0).mv(0.0, -0.8 * k, 0.0).scale(k, k, k);
            self.beast(Some(Kind::Boss), at, Pose { mood: Mood::Dizzy, stride: 0.9, step: t * 24.0, ..Pose::default() });
        }
        self.shadow(me, 0.75, 0.5);
        let mood = if wind > 0.2 || (-0.1..0.35).contains(&after) { Mood::Strain } else if after > 0.0 { Mood::Happy } else { Mood::Plain };
        let peek = smooth((t - BUMP - 0.5) / 0.3) * (1.0 - smooth((after + 0.8) / 0.2));
        self.beast(None, M::ID.mv(me.x, hop, me.z).ry(yaw).rx(wind * -0.10 + gone * (1.0 - smooth((after - 0.3) / 0.3)) * 0.16), Pose { mood, crouch: wind * 0.08, look: -0.7 * peek, wag: (t * 9.0).sin() * 0.25, ..Pose::default() });
        for b in &self.bits {
            self.r.dot(b.p + v(HILL - 0.4, 0.2, 0.5), b.size * (1.0 - b.t / b.life), b.c, 1.0);
        }
        if (0.0..0.12).contains(&after) {
            self.r.rect(0, 0, W as i32, H as i32, WHITE, 0.6 * (1.0 - after / 0.12));
        }
        if (0.0..1.15).contains(&after) {
            let size = (54.0 * (1.0 + 0.5 * (1.0 - smooth(after / 0.14)))).round();
            self.text.draw(&mut self.r, 160.0, 34.0 - size / 2.0, 0.5, l("ドン！", "BUMP!", "咚！"), size, YELLOW);
        }
        // 空の星になる
        let s = t - STAR;
        if (0.0..0.9).contains(&s) {
            let p = self.r.project(come + v(9.2, 4.9, 34.5)).map_or((240.0, 50.0), |p| (p.0, p.1));
            let k = (s / 0.9 * PI).sin();
            for i in 0..8 {
                let (sn, cs) = (i as f32 * PI / 4.0 + s * 0.8).sin_cos();
                let far = if i % 2 == 0 { 17.0 } else { 8.0 } * k;
                for d in 0..far as i32 {
                    let a = 1.0 - d as f32 / far;
                    self.r.ring(p.0 + cs * d as f32, p.1 + sn * d as f32, 0.4, 0.9, WHITE, a);
                }
            }
            self.r.ring(p.0, p.1, 1.5 * k, 3.0 * k, WHITE, 1.0);
        }
        if after < -0.75 {
            self.subtitle(l("親分は、まだふらふら。最後に、もう一発！", "The boss still wobbles. One last time!", "老大还在摇摇晃晃。最后再来一下！"), WHITE);
        } else if s > 0.2 {
            self.subtitle(l("さようなら、親分！", "Farewell, boss!", "再见了，老大！"), YELLOW);
        }
    }
    /// 来た道を帰り、巣穴で眠る。
    fn way_home(&mut self, t: f32, sky: impl Fn(&mut Scene)) {
        let go = ((t - TRIP) / (HOME - TRIP)).min(1.0);
        // 最後だけ、ゆるめて止まる
        let go = if go > 0.9 { 0.9 + 0.1 * (1.0 - (1.0 - (go - 0.9) * 10.0).powi(2)) * 0.5 + 0.05 * smooth((go - 0.9) * 10.0) } else { go };
        let x = 0.6 + (DEN - 0.6) * go;
        let close = smooth((t - TURN) / 3.2);
        let lead = 1.0 - smooth((t - HOME + 2.0) / 2.0);
        self.aim_at(v(x + 0.7 * lead, 1.55 - close * 0.25, -5.4 + close * 1.7), v(x + 0.7 * lead, 1.05 - close * 0.02, close * 0.6), 0.80);
        sky(self);
        self.ground();
        self.water();
        let land = land_at(x);
        for k in 0..LANDS {
            let left = k as f32 * WIDE;
            let kind = foes((LANDS - 1 - k) as usize);
            for (i, (dx, z)) in [(if k == LANDS - 1 { 0.2 } else { 1.5 }, 1.7), (4.4, 2.1)].into_iter().enumerate() {
                let p = v(left + dx, 0.0, z);
                if (p.x - self.eye.x).abs() < 5.9 && (p.x - DEN).abs() > 2.4 {
                    self.dizzy(kind[i], p, PI + if i == 0 { -0.5 } else { 0.5 }, 0.82);
                }
            }
        }
        self.den();
        self.sleeper(t, x);
        if land == 3 {
            // 雪の高原だけ、雪が舞う
            for i in 0..40 {
                let y = (hash(i, 2) * 170.0 + self.clock * (16.0 + 12.0 * hash(i, 1))) % 170.0;
                let x = (hash(i, 3) * 340.0 + (self.clock + i as f32).sin() * 6.0).rem_euclid(320.0);
                self.r.rect(x as i32, y as i32, 1 + (i % 3 == 0) as i32, 1, WHITE, 0.9);
            }
        }
        if t < HOME - 0.1 {
            let n = land as u8 * LAND;
            let s = fill(l("{}〜{}面", "Stages {}-{}", "第 {}-{} 关"), &[&(n + 1), &(n + LAND)]);
            self.text.draw(&mut self.r, 160.0, 7.0, 0.5, land_text(land).0, 19.0, YELLOW);
            self.text.draw(&mut self.r, 160.0, 30.0, 0.5, &s, 12.0, WHITE);
            self.subtitle(l("来た道を、とことこ帰る", "Trotting back the way we came", "沿着来时的路，慢慢走回家"), WHITE);
        } else if t > FIN {
            let k = smooth((t - FIN) / 0.6);
            let size = 38.0;
            self.text.draw(&mut self.r, 160.0, 16.0 - (1.0 - k) * 70.0, 0.5, l("おしまい", "The End", "剧终"), size, YELLOW);
            if t > FIN + 1.0 {
                self.text.draw(&mut self.r, 160.0, 146.0, 0.5, l("制作  lafine1211", "Made by  lafine1211", "制作  lafine1211"), 13.0, WHITE);
            }
        } else if t > SLEEP {
            self.subtitle(l("おやすみ。また、夜に", "Sleep tight. See you at nightfall", "晚安，夜里再见"), WHITE);
        } else {
            self.subtitle(l("ただいま", "Home, sweet home", "我回来了"), WHITE);
        }
    }
    /// 川と、フンで埋めた渡り道。
    fn water(&mut self) {
        let mid = WIDE * 4.5;
        if (mid - self.eye.x).abs() > 9.0 {
            return;
        }
        let c = v(0.22, 0.52, 0.80).mul(self.r.ambient + self.r.light * 0.5);
        self.r.quad([v(mid - 0.95, 0.012, -3.4), v(mid - 0.95, 0.012, 14.0), v(mid + 0.95, 0.012, 14.0), v(mid + 0.95, 0.012, -3.4)], c, 1.0);
        for i in 0..9 {
            let z = (hash(i, 61) * 9.0 - self.clock * 0.7).rem_euclid(9.0) - 2.5;
            let p = v(mid - 0.6 + hash(i, 62) * 1.0, 0.02, z);
            self.r.quad([p, p + v(0.0, 0.0, 0.07), p + v(0.32, 0.0, 0.07), p + v(0.32, 0.0, 0.0)], v(0.85, 0.95, 1.0), 0.7);
        }
        for i in 0..2 {
            // 上の面だけが出るよう、川に沈める
            self.r.mesh(&self.m.cube, &M::ID.mv(mid - 0.46 + i as f32 * 0.92, -0.50, 0.0).scale(1.25, 1.0, 1.35));
        }
    }
    /// 巣穴と、わきに積んだフン。
    fn den(&mut self) {
        if (DEN - self.eye.x).abs() > 9.0 {
            return;
        }
        let at = M::ID.mv(DEN, 0.0, DEN_Z);
        self.r.mesh(&self.m.mound, &at);
        self.r.mesh(&self.m.hole, &at);
        for (x, y, z, turn) in [(-1.75, 0.0, 0.1, 0.1), (-2.35, 0.0, 0.3, -0.2), (-2.03, 0.55, 0.2, 0.3), (1.8, 0.0, 0.1, -0.15)] {
            self.r.mesh(&self.m.cube, &M::ID.mv(DEN + x, y, DEN_Z + z - 0.4).ry(turn).scale(0.8, 0.8, 0.8));
        }
    }
    /// 歩いて帰り、こちらを向いてひと息つき、お尻から巣穴に入る。
    fn sleeper(&mut self, t: f32, x: f32) {
        let walk = 1.0 - smooth((t - HOME + 0.1) / 0.3);
        let turn = smooth((t - TURN) / 0.6);
        let back = smooth((t - BACK) / (SLEEP - BACK));
        let moving = (BACK..SLEEP).contains(&t);
        let rest = smooth((t - SLEEP) / 0.6);
        let sigh = ((t - SIGH) / 0.9).clamp(0.0, 1.0);
        let sigh = (sigh * PI).sin();
        let wiggle = if moving { (t * 15.0).sin() } else { 0.0 };
        let p = v(x, 0.0, back * (DEN_Z - 0.35));
        self.shadow(p, 0.72, 0.5 * (1.0 - back));
        let breath = (self.clock * if t > SLEEP { 1.6 } else { 2.6 }).sin() * 0.014 + sigh * 0.05;
        let k = 1.0 - back * 0.12;
        let trot = (t * 18.0).sin().abs() * 0.05 * walk;
        let yaw = PI / 2.0 + turn * PI / 2.0 + wiggle * 0.10;
        let mood = if (turn > 0.5 && !moving) || walk > 0.5 && t < HOME { Mood::Happy } else { Mood::Plain };
        self.beast(
            None,
            M::ID.mv(p.x, trot, p.z).ry(yaw).rz(wiggle * 0.05).scale(k, k * (1.0 + breath), k),
            Pose { mood, step: t * 18.0, stride: (0.6 * walk).max(if moving { 0.35 } else { 0.0 }), crouch: rest * 0.12, head: rest * 0.12 - sigh * 0.10, wag: (t * 9.0).sin() * 0.2 * walk, ..Pose::default() },
        );
        if sigh > 0.05 {
            let u = (t - SIGH) / 0.9;
            for i in 0..3 {
                let a = (u - i as f32 * 0.12).clamp(0.0, 1.0);
                self.r.dot(p + v(0.12 + a * 0.5, 0.55 + a * 0.18, -0.95 - a * 0.2), 0.10 + a * 0.16, WHITE, (1.0 - a) * 0.8);
            }
        }
        if t > SLEEP + 0.5 {
            if let Some((x, y, _)) = self.r.project(p + v(0.38, 0.75, -0.7)) {
                for i in 0..3 {
                    let a = ((t - SLEEP) * 0.38 + i as f32 / 3.0) % 1.0;
                    if t - SLEEP - 0.5 > i as f32 * 0.8 {
                        let size = (10.0 + a * 11.0).round();
                        self.text.draw(&mut self.r, x + a * 30.0 + (a * 9.0).sin() * 3.0, y - a * 42.0 - 8.0, 0.5, if a < 0.5 { "z" } else { "Z" }, size, PALE);
                    }
                }
            }
        }
    }
}
