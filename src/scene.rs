//! 盤と動物を絵にする。
use crate::board::*;
use crate::intro::{rub, Page, CAST, RUB, RULES, SLAM, WIND};
use crate::lang::{self, fill, l};
use crate::math::*;
use crate::models::*;
use crate::play::*;
use crate::render::*;
use crate::text::Text;
use std::f32::consts::{PI, TAU};

mod cry;
mod ending;
mod story;

use cry::Cry;

const WHITE: V3 = v(1.0, 1.0, 1.0);
const YELLOW: V3 = v(1.0, 0.86, 0.2);
const ORANGE: V3 = v(1.0, 0.55, 0.2);
const RED: V3 = v(1.0, 0.30, 0.28);
const GREEN: V3 = v(0.45, 0.95, 0.45);
const PALE: V3 = v(0.75, 0.85, 1.0);
const BLUE: V3 = v(0.35, 0.75, 1.0);
const VIOLET: V3 = v(0.80, 0.50, 1.0);
const SOIL: V3 = v(0.62, 0.50, 0.38);
/// 敵の移動の矢印。黄土色の地面でも、赤い土でも読める色
const MOVE: V3 = v(1.0, 1.0, 1.0);
const INK: V3 = v(0.10, 0.05, 0.05);
const DARK: V3 = v(0.03, 0.04, 0.12);

struct Bit {
    p: V3,
    v: V3,
    t: f32,
    life: f32,
    size: f32,
    c: V3,
    fall: f32,
}

pub struct Scene {
    m: Models,
    pub r: Render,
    text: Text,
    bits: Vec<Bit>,
    eye: V3,
    look: V3,
    clock: f32,
    /// タイトルの字。言葉ごとに、前半と後半の 2 枚
    logo: [[Image; 2]; 3],
    rng: Rng,
    shake: f32,
    /// 大きく出す言葉、色、出してからの秒数、大きさ
    word: (String, V3, f32, f32),
    /// 絵の掛け声と、出してからの秒数、大きさ
    cry: (Cry, f32, f32),
}

/// 動物の姿勢。
#[derive(Default, Clone, Copy)]
struct Pose {
    /// 足の運び(ラジアン)と、大きさ
    step: f32,
    stride: f32,
    crouch: f32,
    head: f32,
    wag: f32,
    /// 前後に伸びる割合
    long: f32,
    mood: Mood,
    /// 顔を横へ向ける角度
    look: f32,
    /// 翼の上げ下げ
    wing: f32,
    /// 頭を持ち上げる高さ
    lift: f32,
}

fn name(k: Kind) -> &'static str {
    match k {
        Kind::Fox => l("キツネ", "Fox", "狐狸"),
        Kind::Dingo => l("ディンゴ", "Dingo", "野犬"),
        Kind::Eagle => l("ワシ", "Eagle", "老鹰"),
        Kind::Boss => l("親分", "Boss", "老大"),
    }
}
fn perk_text(p: Perk) -> (&'static str, [&'static str; 2]) {
    match p {
        Perk::Far => (l("ふっとばし", "Long Shot", "击飞"), [l("ドンで飛ぶ", "Bumps knock", "撞飞的距离"), l("マスが +1", "1 tile farther", "+1 格")]),
        Perk::Hard => (l("石のお尻", "Stone Butt", "石头屁股"), [l("ドンを当てる", "Every bump", "只要撞到"), l("だけで痛手 1", "deals 1 damage", "就造成 1 伤害")]),
        Perk::Cheap => (l("フン名人", "Poop Pro", "便便高手"), [l("草 1 つで", "1 grass makes", "1 棵草就能"), l("フンが 1 つ", "1 cube", "做 1 个便便")]),
        Perk::Burst => (l("はじけるフン", "Burst Poop", "爆裂便便"), [l("当てた敵の", "Also hurts foes", "也会伤到"), l("となりにも痛手", "next to the hit", "旁边的敌人")]),
        Perk::Pop => (l("とび出し", "Pop Out", "破洞而出"), [l("巣穴から出ると", "Leaving a burrow", "出洞时伤害"), l("まわりに痛手", "hurts neighbors", "周围的敌人")]),
        Perk::Heart => (l("がんばり", "Tough", "毅力"), [l("ハートが +1", "+1 heart", "红心 +1"), l("全部なおる", "and full heal", "并全部恢复")]),
        Perk::Stone => (l("岩とばし", "Rock Bump", "撞飞岩石"), [l("岩もドンで", "You can bump", "岩石也能"), l("飛ばせる", "rocks too", "撞飞")]),
        Perk::Undo => (l("おかわり", "Second Try", "再来一次"), [l("もどせる手が", "+1 undo", "每关撤销"), l("1 面に +1", "per stage", "次数 +1")]),
        Perk::Night => (l("夜ふかし", "Night Owl", "夜猫子"), [l("朝が来るのが", "Dawn comes", "天亮推迟"), l("4 手おそい", "4 turns later", "4 步")]),
        Perk::Dash => (l("長い突進", "Long Dash", "长距离冲刺"), [l("突進できる", "Dash reaches", "冲刺距离"), l("マスが +1", "1 tile more", "+1 格")]),
        Perk::Numb => (l("しびれ尻", "Numb Bump", "麻痹屁股"), [l("当てた敵が", "Bumped foes", "撞到的敌人"), l("長くしびれる", "stay dizzy longer", "麻痹更久")]),
        Perk::Lunch => (l("おべんとう", "Packed Lunch", "便当"), [l("草 2 つぶんを", "Carry 2 more", "多带 2 份草"), l("次の面へ持つ", "grass onward", "到下一关")]),
    }
}

/// 土地の名前と、そこで気をつけること。
fn land_text(n: usize) -> (&'static str, &'static str) {
    match n {
        0 => (l("乾いた土地", "Dry Land", "干旱之地"), ""),
        1 => (l("川の土地", "River Land", "河流之地"), l("ここから印は 3 つ。敵は川へ落とそう", "3 marks from here. Knock foes into water!", "从这里起有 3 个标记，把敌人撞下河")),
        2 => (l("岩山", "Rocky Hills", "岩石山"), l("敵が増える。岩にぶつけて、まとめて倒そう", "More foes. Use the rocks, take out two at once!", "敌人变多，用岩石一次打倒几只")),
        3 => (l("雪の高原", "Snowfield", "雪原"), l("雪ですべって、敵が 1 マス遠くへ飛ぶ", "Slippery snow: foes fly 1 tile farther", "雪地很滑，敌人会多飞 1 格")),
        4 => (l("焼けた森", "Burnt Forest", "烧焦的森林"), l("草が少なめ。フンはむだなく使おう", "Less grass. Don't waste your cubes", "草比较少，省着用便便")),
        _ => (l("月夜の荒れ地", "Moonlit Wilds", "月夜荒野"), l("最後の土地。奥で、親分が待っている", "The last land. The boss awaits", "最后的土地，老大在深处等着")),
    }
}

impl Scene {
    pub fn new(text: Text) -> Scene {
        macro_rules! logo {
            ($n:literal) => {
                [Image::png(include_bytes!(concat!("../assets/logo_", $n, "0.png"))), Image::png(include_bytes!(concat!("../assets/logo_", $n, "1.png")))]
            };
        }
        cry::ready();
        Scene { logo: [logo!("ja"), logo!("en"), logo!("zh")], m: Models::new(), r: Render::new(), text, bits: vec![], eye: V3::default(), look: V3::default(), clock: 0.0, rng: Rng(77), shake: 0.0, word: (String::new(), WHITE, 9.0, 24.0), cry: (Cry::Bump, 9.0, 1.0) }
    }

    fn puff(&mut self, p: V3, n: usize, speed: f32, size: f32, c: V3, fall: f32) {
        for _ in 0..n {
            let a = self.rng.range(0.0, TAU);
            let s = self.rng.range(0.3, 1.0) * speed;
            let up = self.rng.range(0.2, 1.0) * speed;
            let life = self.rng.range(0.25, 0.65);
            let k = self.rng.range(0.6, 1.2);
            self.bits.push(Bit { p, v: v(a.cos() * s, up, a.sin() * s), t: 0.0, life, size: size * k, c: c * self.rng.range(0.85, 1.1), fall });
        }
    }
    fn say(&mut self, s: &str, c: V3) {
        self.word = (s.into(), c, 0.0, 24.0);
        self.cry.1 = 9.0;
    }
    /// 絵の掛け声を出す。
    fn cry(&mut self, c: Cry) {
        self.cry = (c, 0.0, if c == Cry::Bump { 0.86 } else { 0.72 });
        self.word.2 = 9.0;
    }

    /// 絵だけの動きを、1 コマぶん進める。
    pub fn update(&mut self, g: &Game, events: &[Fx]) {
        let g = if g.phase == Phase::Title { g.intro.board().unwrap_or(g) } else { g };
        let up = v(0.0, 0.25, 0.0);
        for e in events {
            match *e {
                Fx::Start => {
                    self.bits.clear();
                    let s = fill(l("{}面目", "Stage {}", "第 {} 关"), &[&g.b.stage]);
                    let s = if g.b.stage % LAND == 1 { format!("{s} {}", land_text(g.b.land()).0) } else { s };
                    self.say(&s, YELLOW);
                }
                Fx::Step(c) => self.puff(spot(c), 2, 0.8, 0.10, SOIL, 1.0),
                Fx::Eat(c) => self.puff(spot(c) + up, 9, 1.8, 0.08, GREEN, 5.0),
                Fx::Warp(c) => self.puff(spot(c), 12, 1.8, 0.12, SOIL, 4.0),
                Fx::Boom(p) => {
                    self.puff(p, 22, 4.0, 0.12, YELLOW, 6.0);
                    self.shake = 1.0;
                    self.cry(Cry::Bump);
                }
                Fx::Crash(p) => {
                    self.puff(p, 12, 2.6, 0.12, WHITE, 5.0);
                    self.shake = self.shake.max(0.6);
                }
                Fx::Ko(p, n, into) => {
                    let wet = into == Tile::Water;
                    self.puff(p + up, 18, 3.0, 0.11, if wet { BLUE } else { YELLOW }, 6.0);
                    match (n, into) {
                        (2.., _) => self.say(&fill(l("{}れんぱつ！", "{} in a row!", "{}连击！"), &[&n]), YELLOW),
                        (_, Tile::Water) => self.cry(Cry::Splash),
                        (_, Tile::Hole) => self.cry(Cry::Down),
                        _ => self.cry(Cry::Got),
                    }
                }
                Fx::Put(c) => self.puff(spot(c), 6, 1.2, 0.08, SOIL, 3.0),
                Fx::Fill(c) => {
                    self.puff(spot(c) + up, 20, 2.4, 0.09, YELLOW, 3.0);
                    self.cry(Cry::Fit);
                }
                Fx::Splash(c) => {
                    self.puff(spot(c), 24, 3.0, 0.11, BLUE, 7.0);
                    self.cry(Cry::River);
                }
                Fx::Shatter(c) => self.puff(spot(c) + up, 18, 3.2, 0.12, v(0.62, 0.42, 0.24), 6.0),
                Fx::Dig(c) => self.puff(spot(c), 18, 2.2, 0.13, SOIL, 5.0),
                Fx::Clang(p) => {
                    self.puff(p, 12, 2.4, 0.08, WHITE, 3.0);
                    self.cry(Cry::Clang);
                }
                Fx::Ouch(p) => {
                    self.puff(p + up, 14, 2.6, 0.11, RED, 5.0);
                    self.shake = 1.0;
                    self.cry(Cry::Ouch);
                }
                Fx::Dawn => {
                    self.puff(g.me + up * 2.0, 18, 2.0, 0.10, ORANGE, 2.0);
                    self.shake = 0.5;
                    self.say(l("朝日がまぶしい！ -1", "Sunburn! -1", "阳光刺眼！-1"), YELLOW);
                }
                Fx::Soon(0) => self.cry(Cry::Sunrise),
                Fx::Soon(n) => {
                    let s = fill(l("朝まであと {} 手", "Dawn in {}!", "离天亮还有 {} 步"), &[&n]);
                    self.say(&s, YELLOW);
                }
                Fx::Open => {
                    self.puff(spot(g.b.tiles.iter().position(|t| *t == Tile::Exit).unwrap_or(3) as u8) + up, 30, 3.0, 0.10, YELLOW, 3.0);
                    self.cry(Cry::Open);
                }
                Fx::Combo(heal) => self.puff(g.me + up, 20, 2.6, 0.10, if heal { RED } else { YELLOW }, 3.0),
                Fx::Spawn(c) => self.puff(spot(c), 12, 1.6, 0.13, VIOLET, 2.0),
                Fx::Clear | Fx::Win | Fx::Lose => (self.word.2, self.cry.1) = (9.0, 9.0),
                Fx::Yelp(_) | Fx::Thrust | Fx::Miss | Fx::Swoop | Fx::No | Fx::Pick | Fx::Undo | Fx::Trot(_) | Fx::Twinkle | Fx::Home => {}
                // 柱にこすれて、毛とほこりが舞う
                Fx::Rub(_) => self.puff(v(0.78, 0.5, -0.1), 5, 0.9, 0.05, v(0.72, 0.62, 0.50), 1.5),
                Fx::Slam => {
                    self.puff(v(0.85, 0.5, -0.1), 26, 3.6, 0.10, YELLOW, 5.0);
                    self.shake = 1.0;
                }
            }
        }
        self.clock += DT;
        self.word.2 += DT;
        self.cry.1 += DT;
        self.shake = (self.shake - DT * 4.0).max(0.0);
        for b in &mut self.bits {
            b.t += DT;
            b.v.y -= b.fall * DT;
            b.p = b.p + b.v * DT;
            if b.p.y < 0.03 {
                b.p.y = 0.03;
                b.v = b.v * 0.5;
            }
        }
        self.bits.retain(|b| b.t < b.life);
    }

    /// 表情と向きの一覧を描く(見た目の確認用)。
    pub fn cast(&mut self, who: Option<Kind>, mood: usize, turn: f32) {
        let mood = [Mood::Plain, Mood::Strain, Mood::Happy, Mood::Dizzy][mood];
        self.r.begin(&Camera { eye: v(0.0, 1.2, -4.3), look: v(0.0, if who.is_none() { 0.5 } else { 0.9 }, 0.0), fov: if who.is_none() { 0.34 } else { 0.62 }, roll: 0.0 });
        self.r.px.fill(v(0.20, 0.30, 0.34));
        self.shadow(V3::default(), 0.6, 0.4);
        self.beast(who, M::ID.ry(turn), Pose { mood, wing: -0.4, ..Pose::default() });
    }

    /// `who` がないときは、ウォンバット。
    fn beast(&mut self, who: Option<Kind>, at: M, p: Pose) {
        let b = match who {
            None => &self.m.wombat,
            Some(Kind::Dingo | Kind::Boss) => &self.m.dingo,
            Some(Kind::Fox) => &self.m.fox,
            Some(Kind::Eagle) => &self.m.eagle,
        };
        let r = &mut self.r;
        if who == Some(Kind::Boss) {
            r.tint = v(0.62, 0.50, 0.58);
        }
        let s = 1.0 + p.long;
        let base = at.mv(0.0, -p.crouch, 0.0).scale(1.0 / s.sqrt(), 1.0 / s.sqrt(), s);
        r.mesh(&b.body, &base);
        r.mesh(&b.heads[p.mood as usize], &base.mv(b.neck.x, b.neck.y + p.lift, b.neck.z).ry(p.look).rx(p.head));
        let droop = if matches!(who, Some(Kind::Dingo | Kind::Fox | Kind::Boss)) { -0.35 } else { 0.0 };
        r.mesh(&b.tail, &base.mv(b.tail_at.x, b.tail_at.y, b.tail_at.z).rx(droop).ry(p.wag));
        for (i, l) in b.legs.iter().enumerate() {
            // 前足と後ろ足を、組にして交互に出す
            let a = (p.step + if i < 2 { 0.0 } else { PI * 0.9 } + if i % 2 == 0 { 0.0 } else { 0.7 }).sin() * p.stride;
            r.mesh(&b.leg, &at.mv(l.x, l.y - p.crouch * 0.4 + (a * 0.25).max(0.0), l.z).rx(a));
        }
        if let Some((w, root)) = &b.wings {
            r.mesh(&w[0], &base.mv(root.x, root.y, root.z).rz(p.wing));
            r.mesh(&w[1], &base.mv(-root.x, root.y, root.z).rz(-p.wing));
        }
        r.tint = WHITE;
        if who == Some(Kind::Boss) {
            r.mesh(&self.m.crown, &base.mv(b.neck.x, b.neck.y, b.neck.z).ry(p.look).rx(p.head).mv(0.0, 0.33, 0.0));
        }
    }
    fn shadow(&mut self, p: V3, r: f32, a: f32) {
        self.r.disc(v(p.x, 0.035, p.z), r, r, v(0.02, 0.05, 0.08), a);
    }

    fn sky(&mut self) {
        self.heaven(v(0.025, 0.035, 0.13), 1.0, None);
    }
    /// 空。上の色、星と月の明るさ、朝日の高さ。
    fn heaven(&mut self, top: V3, night: f32, sun: Option<f32>) {
        let r = &mut self.r;
        // 地平線の位置に合わせて、空の色を変える
        let dir = (self.look - self.eye).unit();
        let hz = r.project(self.eye + v(dir.x, 0.0, dir.z).unit() * 100.0).map_or(-40.0, |p| p.1);
        for y in 0..H {
            let t = ((hz - y as f32) / 110.0).clamp(0.0, 1.0);
            let c = r.fog.lerp(top, t.powf(0.7));
            r.px[y * W..(y + 1) * W].fill(c);
        }
        for i in 0..70 {
            let a = hash(i, 1) * TAU;
            let e = 0.08 + hash(i, 2) * 0.9;
            if let Some((x, y, _)) = r.project(self.eye + v(a.sin() * e.cos(), e.sin(), a.cos() * e.cos()) * 50.0) {
                let k = 0.35 + 0.4 * hash(i, 3) + 0.25 * (self.clock * 2.0 + i as f32).sin();
                r.put(x as i32, y as i32, WHITE, k * night);
            }
        }
        if let Some((x, y, _)) = sun.and_then(|h| r.project(self.eye + v(0.10, h, 1.0) * 50.0)) {
            for (w, a) in [(74.0, 0.10), (50.0, 0.14), (34.0, 0.22)] {
                r.ring(x, y, w / 4.0, w / 2.0, v(1.0, 0.88, 0.55), a);
            }
            r.ring(x, y, 5.0, 11.0, v(1.0, 0.96, 0.78), 1.0);
        }
        if night <= 0.0 {
            return;
        }
        if let Some((x, y, _)) = r.project(self.eye + v(-0.42, 0.33, 1.0) * 50.0) {
            r.ring(x, y, 7.0, 15.0, v(0.98, 0.95, 0.80), night);
            r.ring(x, y, 17.0, 5.0, v(0.6, 0.65, 0.7), 0.13 * night);
        }
    }


    /// タイトル画面の「スペースで」が見えている間
    pub fn blink(&self) -> bool {
        self.clock % 1.0 < 0.65
    }
    /// 夜の野原。
    fn field(&mut self) {
        self.sky();
        // 奥へ行くほど、空の色にとける野原
        for i in 0..14 {
            for j in 0..14 {
                let (x, z) = ((i - 7) as f32 * 3.0, (j - 7) as f32 * 3.0);
                let far = (v(x + 1.5, 0.0, z + 1.5) - v(self.eye.x, 0.0, self.eye.z)).dot(self.look - self.eye).max(0.0) / 60.0;
                let c = v(0.42, 0.35, 0.20).lerp(v(0.29, 0.32, 0.20), hash(i, j + 40)) * (0.8 + 0.35 * hash(i, j));
                let c = c.lerp(self.r.fog, far.min(1.0));
                self.r.quad([v(x, 0.0, z), v(x, 0.0, z + 3.0), v(x + 3.0, 0.0, z + 3.0), v(x + 3.0, 0.0, z)], c, 1.0);
            }
        }
        for i in 0..16 {
            let a = i as f32 * 0.45 + hash(i, 4) * 0.2;
            let d = 7.5 + hash(i, 7) * 5.0;
            let at = M::ID.mv(a.sin() * d, 0.0, a.cos() * d).ry(a * 7.0);
            if i % 3 == 0 {
                self.r.mesh(&self.m.bush, &at.scale(1.5, 1.4, 1.5));
            } else {
                self.r.mesh(&self.m.tree[(i % 2) as usize], &at);
            }
        }
        // 主役の後ろにだけ、草むらと岩を散らす
        let ahead = v(self.look.x - self.eye.x, 0.0, self.look.z - self.eye.z);
        for i in 0..44 {
            let (a, d) = (i as f32 * 2.4, 1.5 + (i as f32 / 44.0).sqrt() * 6.5);
            let p = v(a.sin() * d, 0.0, a.cos() * d);
            if p.dot(ahead.unit()) < 1.1 {
                continue;
            }
            let k = 0.55 + 0.5 * hash(i, 21);
            let at = M::ID.mv(p.x, 0.0, p.z).ry(a * 3.0);
            if i % 6 == 0 {
                self.r.tint = v(0.62, 0.62, 0.66);
                self.r.mesh(&self.m.rock[(i / 6 % 3) as usize], &at.scale(k, k * 0.8, k));
            } else {
                self.r.tint = v(0.62, 0.50, 0.60);
                self.r.mesh(&self.m.grass[(i % 3) as usize], &at.scale(k, k * 0.9, k));
            }
        }
        self.r.tint = WHITE;
    }
    fn title(&mut self, g: &Game) {
        match g.intro.page() {
            Page::Logo => self.logo(g),
            Page::Cast(n, who) => self.meet(g, n, who),
            Page::Story => self.story(g.intro.t),
            Page::Rule(k) => {
                if let Some(b) = g.intro.board() {
                    self.lesson(g, b, k);
                }
            }
        }
    }
    /// 「ウォンバット注意」の標識。`lean` だけ右へ傾く。
    fn sign(&mut self, x: f32, lean: f32) {
        let m = M::ID.mv(x, 0.0, 0.0).rz(-lean);
        let mut pole = Mesh::default();
        pole.cone(M::ID, 0.034, 0.034, 1.62, 6, v(0.80, 0.80, 0.84));
        self.r.mesh(&pole, &m);
        let p = |x: f32, y: f32, z: f32| m.at(v(x, 1.62 + y, z));
        for (k, z, c) in [(0.47, -0.045, v(0.06, 0.05, 0.05)), (0.425, -0.05, v(1.0, 0.80, 0.08))] {
            self.r.quad([p(0.0, k, z), p(k, 0.0, z), p(0.0, -k, z), p(-k, 0.0, z)], c, 1.0);
        }
        // 黒い影絵のウォンバット
        let ink = v(0.05, 0.04, 0.04);
        let mut blob = |cx: f32, cy: f32, rx: f32, ry: f32| {
            for i in 0..12 {
                let a = |i: i32| (i as f32 / 12.0 * TAU).sin_cos();
                let ((s0, c0), (s1, c1)) = (a(i), a(i + 1));
                self.r.wedge([p(cx, cy, -0.055), p(cx + c0 * rx, cy + s0 * ry, -0.055), p(cx + c1 * rx, cy + s1 * ry, -0.055)], ink, 1.0);
            }
        };
        blob(0.05, 0.02, 0.19, 0.13);
        blob(-0.15, -0.02, 0.10, 0.085);
        blob(-0.13, 0.065, 0.025, 0.04);
        for x in [-0.09, -0.02, 0.11, 0.18] {
            blob(x, -0.10, 0.032, 0.065);
        }
    }
    fn logo(&mut self, g: &Game) {
        let t = g.intro.t;
        // 始めは横から寄って見せ、タイトルの字が出ると、引いて下へずらす
        let back = smooth((t - SLAM + 0.1) / 0.35);
        (self.eye, self.look) = (v(0.25, 1.15, -3.0 - back * 0.9), v(0.25, 0.80 + back * 0.36, 0.0));
        self.r.begin(&Camera { eye: self.eye, look: self.look, fov: 0.92, roll: 0.0 });
        self.field();
        let (k, sway) = rub(t);
        let walk = 1.0 - smooth(t / RUB);
        // 前へ力をためて、お尻から突き当たる
        let wind = smooth((t - WIND) / 0.35) * (1.0 - smooth((t - SLAM + 0.10) / 0.10));
        let hop = ((t - SLAM) * 5.0).clamp(0.0, PI).sin() * 0.22;
        let x = walk * 2.9 - wind * 0.32 + hop * 0.2;
        let swing = if t > SLAM { (-(t - SLAM) * 2.2).exp() * ((t - SLAM) * 16.0).sin() * 0.30 } else { 0.0 };
        let lean = sway * 0.085 + if t > SLAM { 0.74 * smooth((t - SLAM) / 0.12) + swing } else { 0.0 };
        self.shadow(v(x, 0.0, 0.0), 0.85, 0.5);
        // 傾いた柱は、足もとも少し押されている
        self.sign(0.93 + back * 0.10, lean);
        // 左を向き、お尻を少しこちらへ。こすっている間は、腰を上下と左右に振る
        let at = M::ID.mv(x, hop + sway.abs() * 0.02, 0.0).ry(-PI / 2.0 + 0.32 + sway * 0.10).rz(sway * 0.05).rx(sway * 0.11 + k * 0.05 - wind * 0.12);
        let mood = if wind > 0.2 { Mood::Strain } else if k > 0.1 || t > SLAM { Mood::Happy } else { Mood::Plain };
        // 着いたら、ちらっとこちらを見る
        let peek = smooth((t - RUB + 0.1) / 0.3) * (1.0 - wind);
        let pose = Pose { mood, step: t * 13.0, stride: if walk > 0.02 { 0.55 } else { 0.0 }, crouch: 0.05 * k + sway * 0.05 + wind * 0.08, look: -0.75 * peek + sway * 0.12, head: sway * 0.10, ..Pose::default() };
        self.beast(None, at, pose);
        for b in &self.bits {
            self.r.dot(b.p, b.size * (1.0 - b.t / b.life), b.c, 1.0);
        }
        if k > 0.3 && t < WIND {
            let (dx, dy) = ((t * 23.0).sin() * 1.5, sway * 4.0);
            self.stamp(Cry::Scrub, 258.0 + dx, 82.0 + dy, 0.5, 1.0);
        }
        // 前半の字は上から降り、後半の字は手前から打ち込まれる
        let [first, second] = &self.logo[lang::now()];
        let quake = if t > SLAM { ((t - SLAM) * 60.0).sin() * 4.0 * (-(t - SLAM) * 9.0).exp() } else { 0.0 };
        let drop = 1.0 - smooth((t - SLAM - 0.25) / 0.35);
        self.r.image(first, 160.0, 36.0 - drop * 80.0 + quake, 1.0, 1.0);
        let k = ((SLAM - t) / 0.22).clamp(0.0, 1.0);
        if t > SLAM - 0.22 {
            // 落ち着いたあとも、ときどき脈打つ
            let beat = if t > SLAM + 1.0 { 0.05 * (-(t % 1.905) * 7.0).exp() } else { 0.0 };
            self.r.image(second, 160.0, 36.0 - quake, 1.0 + k * 1.8 + beat, 1.0 - k * 0.7);
        }
        if t > SLAM && t < SLAM + 0.12 {
            self.r.rect(0, 0, W as i32, H as i32, WHITE, 0.55 * (1.0 - (t - SLAM) / 0.12));
        }
        let (r, x) = (&mut self.r, &self.text);
        if t > SLAM + 0.5 {
        x.draw(r, 160.0, 129.0, 0.5, l("敵の次の手を読んで、硬いお尻ではね返せ", "Read their next move. Use your rock-hard butt!", "看穿敌人的下一步，用硬屁股撞回去"), 12.0, WHITE);
        }
        x.draw(r, 5.0, 156.0, 0.0, l("D: デモを見る", "D: watch demo", "D: 观看演示"), 9.5, PALE);
        x.draw(r, 315.0, 156.0, 1.0, "L: 日本語 / English / 中文", 9.5, PALE);
        self.start(g, 142.0, 13.5);
    }
    fn start(&mut self, g: &Game, y: f32, size: f32) {
        let s = match g.resume.as_deref().and_then(Game::saved_stage) {
            Some(n) => fill(l("スペース: {}面目から ・ N: 最初から", "Space: stage {} · N: new game", "空格: 第 {} 关 · N: 重新开始"), &[&n]),
            None => l("スペースでスタート", "Press Space to start", "按空格键开始").into(),
        };
        if self.blink() {
            self.text.draw(&mut self.r, 160.0, y, 0.5, &s, size, YELLOW);
        }
    }
    /// 登場する動物の紹介。
    fn meet(&mut self, g: &Game, n: usize, who: Option<Kind>) {
        let t = g.intro.t;
        // 親分は大きいので、引いて全身を入れる
        let far = if who == Some(Kind::Boss) { 1.0 } else { 0.0 };
        (self.eye, self.look) = (v(0.95, 1.35, -3.9 - far), v(0.95, 0.82 + far * 0.16, 0.0));
        self.r.begin(&Camera { eye: self.eye, look: self.look, fov: 0.80, roll: 0.0 });
        self.field();
        let fly = who == Some(Kind::Eagle);
        let big = match who {
            Some(Kind::Boss) => 1.2,
            Some(Kind::Fox) => 1.1,
            _ => 1.0,
        };
        // 走って入ってきて、ゆっくりひと回りする
        let run = 1.0 - smooth(t / 0.7);
        let at = v(-0.60 - far * 0.2 - run * 2.6, if fly { 0.45 + (t * 2.4).sin() * 0.08 } else { 0.0 }, 0.0);
        let spin = PI - 0.7 + smooth((t - 1.0) / 3.4) * TAU;
        self.shadow(at, 0.62 * big, 0.45);
        let pose = Pose {
            mood: if who.is_none() && t > 1.0 { Mood::Happy } else { Mood::Plain },
            step: t * 14.0,
            stride: 0.6 * run.min(0.8),
            wing: if fly { (t * 7.0).sin() * 0.5 } else { 0.0 },
            wag: (t * 8.0).sin() * 0.25,
            ..Pose::default()
        };
        self.beast(who, M::ID.mv(at.x, at.y, at.z).ry(spin).scale(big, big, big), pose);
        let (name, lines, c) = match who {
            None => (l("ウォンバット", "Wombat", "袋熊"), [l("主役。お尻は岩より硬い", "Our hero. Butt harder than rock", "主角。屁股比岩石还硬"), l("前と横は、かまれると痛い", "Face and sides are soft", "脸和侧面怕被咬"), l("四角いフンで縄張りを守る", "Guards its land with cube poop", "用方形便便守住领地")], YELLOW),
            Some(Kind::Fox) => (l("キツネ", "Fox", "狐狸"), [l("1 手に 2 マス走ってくる", "Runs 2 tiles a turn", "每步跑 2 格"), l("すばしこいが、体は弱い", "Quick but weak", "动作快，但很弱"), l("1 回ぶつければ倒せる", "One hit and it's out", "撞一次就能打倒")], ORANGE),
            Some(Kind::Dingo) => (l("ディンゴ", "Dingo", "澳洲野犬"), [l("1 手に 1 マス進む", "Moves 1 tile a turn", "每步走 1 格"), l("がまん強く、痛手 2 回で倒れる", "Tough: takes 2 hits", "很耐打，要撞 2 次"), l("川や穴なら 1 回で倒せる", "Water or a hole: 1 hit", "撞进河或洞只要 1 次")], ORANGE),
            Some(Kind::Eagle) => (l("ワシ", "Eagle", "老鹰"), [l("空から、赤い丸へ落ちてくる", "Dives at the red circle", "从空中扑向红圈"), l("お尻で受けても痛い", "Even your butt can't block it", "用屁股挡也会受伤"), l("動いてよければ、すきだらけ", "Dodge it, then bump it", "躲开以后就是机会")], RED),
            Some(Kind::Boss) => (l("親分", "Boss", "老大"), [l("5 面ごとに出てくる、冠の主", "Crowned chief of every 5th stage", "每 5 关出现的戴冠首领"), l("重くて、あまり飛ばない", "Heavy: flies a shorter way", "很重，撞不远"), l("川か穴へ落とすのが早道", "Best knocked into water", "撞进河或洞最快")], VIOLET),
        };
        let (r, x) = (&mut self.r, &self.text);
        let ease = |d: f32| 1.0 - smooth((t - d) / 0.35);
        r.rect(150 + (ease(0.2) * 180.0) as i32, 26, 170, 104, DARK, 0.72);
        r.rect(150 + (ease(0.2) * 180.0) as i32, 26, 3, 104, c, 1.0);
        x.fit(r, 160.0 + ease(0.3) * 180.0, 31.0, 0.0, name, 23.0, 152.0, c);
        for (i, line) in lines.iter().enumerate() {
            x.fit(r, 160.0 + ease(0.6 + i as f32 * 0.35) * 180.0, 66.0 + i as f32 * 19.0, 0.0, line, 12.5, 154.0, WHITE);
        }
        x.draw(r, 5.0, 3.0, 0.0, &format!("{} {n}/{CAST}", l("登場する動物", "Cast", "登场动物")), 11.0, PALE);
        x.draw(r, 315.0, 3.0, 1.0, l("← → ページ", "← → pages", "← → 翻页"), 9.5, PALE);
        self.start(g, 146.0, 14.0);
    }
    /// 遊び方。実際の盤で動かして見せる。
    fn lesson(&mut self, g: &Game, b: &Game, k: usize) {
        self.board(b);
        self.sunlight(b);
        self.panel(b);
        self.shout();
        self.r.rect(0, 147, W as i32, 23, DARK, 0.88);
        self.r.rect(0, 146, W as i32, 1, YELLOW, 1.0);
        self.text.fit(&mut self.r, 160.0, 149.5, 0.5, g.intro.caption(), 14.0, 312.0, YELLOW);
        let c = if self.blink() { WHITE } else { PALE };
        let s = format!("{} {}/{RULES} ・ {}", l("遊び方", "How to play", "玩法"), k + 1, l("スペースでスタート", "Space: start", "按空格开始"));
        self.r.rect(0, 0, 234, 14, DARK, 0.62);
        self.text.fit(&mut self.r, 4.0, 1.0, 0.0, &s, 10.5, 226.0, c);
    }

    /// マスの上の四角。`inset` だけ内側、`y` の高さ。
    fn tile(&mut self, c: u8, inset: f32, y: f32, col: V3, a: f32) {
        let p = spot(c);
        let k = 0.5 - inset;
        self.r.quad([p + v(-k, y, -k), p + v(-k, y, k), p + v(k, y, k), p + v(k, y, -k)], col, a);
    }
    /// マスの四角いふち。
    fn frame(&mut self, c: u8, inset: f32, width: f32, col: V3, a: f32) {
        self.band(c, inset - 0.02, width + 0.05, INK, 0.5);
        self.band(c, inset, width, col, a);
    }
    fn band(&mut self, c: u8, inset: f32, width: f32, col: V3, a: f32) {
        let p = spot(c) + v(0.0, 0.03, 0.0);
        let (o, i) = (0.5 - inset, 0.5 - inset - width);
        for d in 0..4 {
            let (f, s) = (dir(d), dir((d + 1) % 4));
            self.r.quad([p + f * o - s * o, p + f * o + s * o, p + f * i + s * i, p + f * i - s * i], col, a);
        }
    }
    /// 暗いふちのついた矢印。地面の色に紛れない。
    fn arrow(&mut self, a: V3, b: V3, width: f32, c: V3, alpha: f32) {
        let f = (b - a).unit();
        self.dart(a - f * 0.03, b + f * 0.07, width + 0.07, INK, 0.65);
        self.dart(a, b, width, c, alpha);
    }
    fn dart(&mut self, a: V3, b: V3, width: f32, c: V3, alpha: f32) {
        let f = (b - a).unit();
        let s = v(f.z, 0.0, -f.x);
        let neck = b - f * (width * 2.2);
        self.r.quad([a - s * (width / 2.0), a + s * (width / 2.0), neck + s * (width / 2.0), neck - s * (width / 2.0)], c, alpha);
        self.r.wedge([neck - s * (width * 1.35), neck + s * (width * 1.35), b], c, alpha);
    }

    fn board(&mut self, g: &Game) {
        let dawn = smooth((g.b.turn as f32 / g.b.dawn() as f32 - 0.45) / 0.55);
        // 夜から朝へ、光の色を変える
        self.r.ambient = v(0.42, 0.48, 0.66).lerp(v(0.62, 0.56, 0.62), dawn);
        self.r.light = v(0.85, 0.82, 0.68).lerp(v(0.92, 0.80, 0.66), dawn);
        (self.r.fog_from, self.r.fog_to) = (30.0, 60.0);
        let k = self.shake * self.shake * 0.10;
        let j = v(self.rng.range(-k, k), self.rng.range(-k, k), 0.0);
        let look = v(1.72, 0.0, -0.10);
        self.r.begin(&Camera { eye: v(1.72, 13.2, -9.2) + j, look: look + j, fov: 0.438, roll: 0.0 });
        let lit = self.r.ambient + self.r.light * 0.72;
        // 土地ごとの色: まわり、地面 2 色、土、草木
        let (around, dry, damp, soil, leaf) = match g.b.land() {
            0 => (v(0.17, 0.12, 0.11), v(0.74, 0.64, 0.42), v(0.53, 0.56, 0.37), v(0.56, 0.27, 0.15), WHITE),
            1 => (v(0.08, 0.14, 0.15), v(0.62, 0.64, 0.40), v(0.42, 0.54, 0.36), v(0.42, 0.30, 0.20), v(0.75, 1.15, 0.75)),
            2 => (v(0.18, 0.11, 0.10), v(0.76, 0.56, 0.44), v(0.62, 0.50, 0.44), v(0.60, 0.30, 0.20), v(1.1, 0.95, 0.75)),
            3 => (v(0.20, 0.24, 0.33), v(0.80, 0.86, 0.95), v(0.68, 0.75, 0.88), v(0.42, 0.42, 0.52), v(1.7, 1.75, 2.1)),
            4 => (v(0.10, 0.07, 0.07), v(0.50, 0.43, 0.40), v(0.39, 0.36, 0.36), v(0.26, 0.17, 0.15), v(0.34, 0.28, 0.28)),
            _ => (v(0.07, 0.06, 0.16), v(0.58, 0.58, 0.72), v(0.46, 0.48, 0.64), v(0.30, 0.24, 0.40), v(0.62, 0.72, 1.15)),
        };
        self.r.px.fill(around.lerp(v(0.38, 0.23, 0.16), dawn));
        self.r.tint = leaf;
        for i in 0..26 {
            let (x, z) = (hash(i, 1) * 15.0 - 6.0, hash(i, 2) * 12.0 - 5.0);
            if x.abs() > 4.3 || z.abs() > 4.3 {
                self.r.mesh(&self.m.bush, &M::ID.mv(x, -0.5, z).ry(i as f32).scale(0.8, 0.7, 0.8));
            }
        }
        // 白い幹のユーカリ。盤を隠さない所にだけ立てる
        for (i, (x, z, s)) in [(-5.0, 2.6, 0.50), (-5.3, -0.6, 0.42), (-2.7, 5.4, 0.46), (3.0, 5.6, 0.50)].into_iter().enumerate() {
            self.r.mesh(&self.m.tree[i % 2], &M::ID.mv(x, -0.5, z).ry(i as f32 * 2.0).scale(s, s, s));
        }
        self.r.tint = WHITE;
        // 盤の厚み
        let e = 3.56;
        let q = |x: f32, y: f32| v(x, y, -e);
        self.r.quad([q(-e, -0.45), q(-e, 0.0), q(e, 0.0), q(e, -0.45)], soil.mul(lit), 1.0);
        for s in [-e, e] {
            self.r.quad([v(s, -0.45, -e), v(s, 0.0, -e), v(s, 0.0, e), v(s, -0.45, e)], (soil * 0.8).mul(lit), 1.0);
        }
        self.r.quad([v(-e, -0.005, -e), v(-e, -0.005, e), v(e, -0.005, e), v(e, -0.005, -e)], (soil * 0.72).mul(lit), 1.0);
        for c in 0..CELLS as u8 {
            let t = g.tiles[c as usize];
            let odd = (c as usize % N + c as usize / N) % 2 == 1;
            // 枯れ草と、くすんだ緑のまだら
            let base = dry.lerp(damp, hash(c as i32, 11) * 0.8) * if odd { 0.90 } else { 1.0 };
            let col = if t == Tile::Water { v(0.13, 0.38, 0.66) } else { base };
            self.tile(c, 0.015, 0.0, col.mul(lit), 1.0);
            let at = M::ID.mv(spot(c).x, 0.0, spot(c).z);
            let turn = hash(c as i32, 3) * TAU;
            match t {
                Tile::Water => {
                    for i in 0..2 {
                        let x = ((self.clock * 0.25 + hash(c as i32, i) + i as f32 * 0.5) % 1.0 - 0.5) * 0.6;
                        let z = -0.2 + 0.4 * i as f32;
                        let p = spot(c) + v(x, 0.012, z);
                        self.r.quad([p + v(-0.14, 0.0, -0.02), p + v(-0.14, 0.0, 0.03), p + v(0.14, 0.0, 0.03), p + v(0.14, 0.0, -0.02)], v(0.6, 0.85, 1.0), 0.6);
                    }
                }
                Tile::Grass => self.r.mesh(&self.m.grass[c as usize % 3], &at.ry(turn).scale(0.95, 0.85, 0.95)),
                Tile::Rock => {
                    self.shadow(spot(c), 0.45, 0.35);
                    self.r.mesh(&self.m.rock[c as usize % 3], &at.ry(turn).scale(0.62, 0.72, 0.68));
                }
                Tile::Hole => self.burrow(spot(c)),
                Tile::Exit => {
                    let home = at.mv(0.0, 0.0, 0.12).scale(0.42, 0.42, 0.30);
                    self.r.mesh(&self.m.mound, &home);
                    self.r.mesh(&self.m.hole, &home);
                    if g.b.open() {
                        let a = 0.55 + 0.25 * (self.clock * 5.0).sin();
                        self.tile(c, 0.03, 0.02, YELLOW, a);
                    } else {
                        // 印がそろうまで、岩でふさがっている
                        self.r.mesh(&self.m.rock[0], &at.mv(0.0, 0.0, -0.10).scale(0.50, 0.70, 0.35));
                    }
                }
                _ => {}
            }
        }
        // 縄張りの印
        for m in g.b.marks().to_vec() {
            let done = g.tiles[m as usize] == Tile::Cube;
            let c = if done { YELLOW } else { v(1.0, 0.98, 0.88) };
            let a = if done { 0.9 } else { 0.80 + 0.18 * (self.clock * 3.0).sin() };
            self.frame(m, 0.05, 0.08, c, a);
            if !done {
                self.tile(m, 0.27, 0.02, c, a * 0.6);
            }
        }
        if g.phase == Phase::Board && !g.busy() {
            self.signs(g);
        }
        for c in 0..CELLS as u8 {
            if g.tiles[c as usize] == Tile::Cube {
                self.cube(spot(c), 0.0);
            }
        }
        if let Some((what, p)) = g.slide {
            if what == Tile::Cube {
                self.cube(p, 0.0);
            } else {
                self.r.mesh(&self.m.rock[0], &M::ID.mv(p.x, 0.0, p.z).scale(0.62, 0.72, 0.68));
            }
        }
        for a in &g.actors {
            self.enemy(g, a);
        }
        for x in &g.gone {
            self.fallen(x);
        }
        if !(g.phase == Phase::Clear) {
            self.hero(g);
        }
        for i in 0..self.bits.len() {
            let b = &self.bits[i];
            let a = 1.0 - (b.t / b.life).powi(2);
            self.r.dot(b.p, b.size * (1.0 + b.t), b.c, a * 0.9);
        }
        if g.b.land() == 3 {
            // 降る雪
            for i in 0..34 {
                let t = self.clock * (14.0 + 10.0 * hash(i, 1));
                let y = (hash(i, 2) * 170.0 + t) % 170.0;
                let x = hash(i, 3) * 240.0 + (self.clock + i as f32).sin() * 5.0;
                self.r.put(x as i32, y as i32, WHITE, 0.85);
                self.r.put(x as i32 + 1, y as i32, WHITE, 0.35);
            }
        }
        if g.phase == Phase::Board && !g.busy() {
            self.labels(g);
        }
    }
    fn burrow(&mut self, p: V3) {
        self.r.disc(p + v(0.0, 0.014, 0.0), 0.45, 0.42, v(0.52, 0.28, 0.17), 1.0);
        self.r.disc(p + v(0.0, 0.028, 0.0), 0.33, 0.30, v(0.03, 0.02, 0.03), 1.0);
    }
    fn cube(&mut self, p: V3, y: f32) {
        self.shadow(p, 0.42, 0.4);
        self.r.mesh(&self.m.cube, &M::ID.mv(p.x, y, p.z));
    }

    /// 敵の次の手と、ドンの予告。
    fn signs(&mut self, g: &Game) {
        let pulse = 0.5 + 0.5 * (self.clock * 6.0).sin();
        let up = v(0.0, 0.045, 0.0);
        let (n, c, _) = g.b.next;
        if n <= 3 {
            self.frame(c, 0.10, 0.06, VIOLET, 0.45 + 0.4 * pulse);
        }
        for d in &g.b.dogs[..g.b.n] {
            if d.stun > 0 {
                continue;
            }
            let from = spot(d.at);
            match d.plan {
                Plan::Bite(k) => {
                    let Some(t) = shift(d.at, k) else { continue };
                    // お尻で受けられるなら青、痛いなら赤
                    let col = if t == g.b.at && k == g.b.face { BLUE } else { RED };
                    self.tile(t, 0.05, 0.025, col, 0.30 + 0.25 * pulse);
                    self.arrow(from + dir(k) * 0.30 + up, from + dir(k) * 0.86 + up, 0.20, col, 0.95);
                }
                Plan::Move(a, b) => {
                    let Some(m) = shift(d.at, a) else { continue };
                    let end = b.and_then(|b| shift(m, b)).unwrap_or(m);
                    if end != m {
                        let w = 0.05;
                        let s = dir((a + 1) % 4) * w;
                        let o = s * 1.7;
                        self.r.quad([from + dir(a) * 0.32 - o + up, from + dir(a) * 0.32 + o + up, spot(m) + o + up, spot(m) - o + up], INK, 0.65);
                        self.r.quad([from + dir(a) * 0.35 - s + up, from + dir(a) * 0.35 + s + up, spot(m) + s + up, spot(m) - s + up], MOVE, 0.9);
                        let k = b.unwrap();
                        self.arrow(spot(m) - dir(k) * w + up, spot(end) - dir(k) * 0.12 + up, 0.12, MOVE, 0.95);
                    } else {
                        self.arrow(from + dir(a) * 0.35 + up, spot(m) + up, 0.12, MOVE, 0.95);
                    }
                }
                Plan::Swoop(c) => {
                    let p = spot(c);
                    let r = 0.62 - 0.10 * pulse;
                    for i in 0..18 {
                        let q = |i: i32, r: f32| {
                            let a = i as f32 / 18.0 * TAU;
                            p + v(a.sin() * r, 0.05, a.cos() * r)
                        };
                        self.r.quad([q(i, r), q(i + 1, r), q(i + 1, r - 0.10), q(i, r - 0.10)], RED, 0.9);
                    }
                }
                Plan::None => {}
            }
        }
        // 硬いお尻の側に、青い盾の線
        let (r, s) = (dir(g.b.rear()), dir((g.b.rear() + 1) % 4));
        let p = spot(g.b.at) + up * 0.8;
        self.r.quad([p + r * 0.49 - s * 0.40, p + r * 0.49 + s * 0.40, p + r * 0.38 + s * 0.34, p + r * 0.38 - s * 0.34], BLUE, 0.9);
        if let Some(a) = &g.aim {
            if a.me != g.b.at {
                self.frame(a.me, 0.20, 0.05, YELLOW, 0.5);
            }
            self.frame(a.hit, 0.0, 0.07, YELLOW, 0.65 + 0.3 * pulse);
            for (from, to) in &a.land {
                if from != to {
                    let f = (spot(*to) - spot(*from)).unit();
                    self.arrow(spot(*from) + f * 0.45 + up * 1.3, spot(*to) + f * 0.20 + up * 1.3, 0.16, YELLOW, 0.8);
                }
            }
        }
    }
    /// 盤の上に重ねる小さな文字。
    fn labels(&mut self, g: &Game) {
        let (n, c, kind) = g.b.next;
        if n <= 3 {
            if let Some((x, y, _)) = self.r.project(spot(c)) {
                self.text.draw(&mut self.r, x, y - 8.0, 0.5, &n.to_string(), 14.0, VIOLET);
                if g.b.stage <= 2 {
                    self.text.draw(&mut self.r, x, y + 3.0, 0.5, name(kind), 9.0, VIOLET);
                }
            }
        }
        if let Some(a) = &g.aim {
            for c in &a.ko {
                if let Some((x, y, _)) = self.r.project(spot(*c) + v(0.0, 0.5, 0.0)) {
                    self.text.draw(&mut self.r, x, y - 9.0, 0.5, "KO", 12.0, YELLOW);
                }
            }
        }
    }

    fn hero(&mut self, g: &Game) {
        let p = g.me;
        let lost = g.phase == Phase::Lose;
        self.shadow(p, 0.42, 0.62 * (1.0 - g.sink));
        let breath = (self.clock * 2.6).sin();
        let mood = if lost {
            Mood::Dizzy
        } else if g.hurt > 0.2 || g.thrust > 0.3 {
            Mood::Strain
        } else if g.happy > 0.0 {
            Mood::Happy
        } else {
            Mood::Plain
        };
        let butt = (g.thrust * PI).sin().max(0.0);
        let wob = if g.hurt > 0.0 { (g.hurt * 40.0).sin() * 0.25 * g.hurt } else { 0.0 };
        let k = 0.71 * (1.0 - g.sink * 0.85);
        let at = M::ID.mv(p.x, p.y - g.sink * 0.3, p.z).ry(g.yaw + wob).rx(butt * 0.18).mv(0.0, 0.0, -butt * 0.12).scale(k * (1.0 + butt * 0.10), k * (1.0 + butt * 0.10 + breath * 0.012), k);
        let s = if g.walking { self.clock * 30.0 } else { 0.0 };
        self.r.glow = if g.hurt > 0.75 { 0.5 } else { 0.0 };
        // 岩や暗い地面にまぎれないよう、盤の上では毛を明るくする
        self.r.tint = v(1.38, 1.14, 0.88);
        self.beast(None, at, Pose { step: s, stride: if g.walking { 0.7 } else { butt * 0.5 }, wag: (self.clock * 4.0).sin() * 0.3, mood, crouch: if lost { 0.12 } else { 0.0 }, lift: if lost { 0.0 } else { 0.26 }, ..Pose::default() });
        self.r.tint = WHITE;
        self.r.glow = 0.0;
        if lost {
            self.stars(p + v(0.0, 0.85, 0.0));
        }
    }
    fn enemy(&mut self, g: &Game, a: &Actor) {
        let mut p = a.p;
        let f = v(a.yaw.sin(), 0.0, a.yaw.cos());
        if a.kind != Kind::Eagle {
            p = p + f * (a.bite * 0.42) + v(0.0, a.bite * 0.12, 0.0);
        }
        self.shadow(p, if a.up { 0.26 } else { 0.32 }, if a.up { 0.40 } else { 0.60 });
        let dizzy = a.stun || a.flung;
        let mood = if a.flash > 0.4 || a.flung { Mood::Strain } else if dizzy || g.phase == Phase::Lose && a.kind == Kind::Eagle { Mood::Dizzy } else if g.phase == Phase::Lose { Mood::Happy } else { Mood::Plain };
        let t = self.clock + a.id as f32;
        let k = match a.kind {
            Kind::Dingo => 0.56,
            Kind::Fox => 0.47,
            Kind::Eagle => 0.60,
            Kind::Boss => 0.72,
        };
        let bob = if a.up { (t * 3.0).sin() * 0.07 } else { 0.0 };
        let spin = if a.flung { t * 16.0 } else { 0.0 };
        let at = M::ID.mv(p.x, p.y + bob, p.z).ry(a.yaw + spin).rz(if dizzy { (t * 9.0).sin() * 0.10 } else { 0.0 }).rx(-a.bite * 0.25).scale(k, k, k);
        let wing = if a.up { 0.15 + (t * if a.bite > 0.0 { 26.0 } else { 9.0 }).sin() * 0.55 } else { -1.05 };
        self.r.glow = a.flash * 0.6;
        // 小さくても見分けがつくよう、盤の上では毛の色を濃くする
        self.r.tint = match a.kind {
            Kind::Fox => v(1.40, 0.80, 0.62),
            Kind::Dingo => v(1.24, 1.04, 0.50),
            Kind::Eagle => v(1.30, 1.20, 1.10),
            Kind::Boss => WHITE,
        };
        self.beast(Some(a.kind), at, Pose { step: t * 26.0, stride: if a.run || a.flung { 0.8 } else { 0.0 }, long: a.bite * 0.15, head: a.bite * -0.2, wag: (t * 6.0).sin() * 0.3, mood, wing, ..Pose::default() });
        self.r.glow = 0.0;
        if a.stun && !a.flung {
            self.stars(p + v(0.0, 2.0 * k, 0.0));
        }
        // 体力が 2 以上の敵には、残りを点で示す
        let full = g.b.tough(a.kind);
        if full > 1 && !a.flung {
            for i in 0..full {
                let c = if i < a.hp { RED } else { v(0.15, 0.15, 0.2) };
                if let Some((x, y, _)) = self.r.project(p + v(0.0, 1.96 * k, 0.0)) {
                    self.r.ring(x - 3.0 * (full - 1) as f32 + i as f32 * 6.0, y - 3.0, 0.8, 3.6, v(0.03, 0.03, 0.08), 0.9);
                    self.r.ring(x - 3.0 * (full - 1) as f32 + i as f32 * 6.0, y - 3.0, 0.6, 2.2, c, 1.0);
                }
            }
        }
    }
    fn fallen(&mut self, x: &Gone) {
        let k = match x.kind {
            Kind::Fox => 0.40,
            Kind::Boss => 0.68,
            _ => 0.50,
        };
        let t = x.t;
        let (p, size) = match x.into {
            // 落ちて、沈む
            Tile::Water | Tile::Hole => (x.p + v(0.0, 0.35 * (t * 6.0).sin().max(0.0) - t * 1.3, 0.0), (1.0 - t * 1.4).max(0.0)),
            _ => (x.p + x.dir * (5.5 * t) + v(0.0, 0.2 + 6.5 * t - 6.0 * t * t, 0.0), 1.0),
        };
        if size <= 0.05 {
            return;
        }
        let at = M::ID.mv(p.x, p.y + 0.35, p.z).ry(t * 9.0).rx(t * 13.0).mv(0.0, -0.35, 0.0).scale(k * size, k * size, k * size);
        self.beast(Some(x.kind), at, Pose { mood: Mood::Dizzy, stride: 0.9, step: t * 24.0, wing: (t * 30.0).sin() * 0.7, ..Pose::default() });
    }
    fn stars(&mut self, p: V3) {
        for i in 0..3 {
            let (s, c) = (self.clock * 6.0 + i as f32 * TAU / 3.0).sin_cos();
            self.r.dot(p + v(c * 0.24, 0.0, s * 0.24), 0.11, YELLOW, 1.0);
        }
    }

    pub fn draw(&mut self, g: &Game) {
        self.r.ambient = v(0.42, 0.48, 0.66);
        self.r.light = v(0.85, 0.82, 0.68);
        if g.phase == Phase::Title {
            self.title(g);
        } else {
            if g.phase == Phase::Ending {
                self.ending(g);
            } else {
                self.board(g);
                self.sunlight(g);
                self.panel(g);
            }
            match g.phase {
                Phase::Board => self.bottom(g),
                Phase::Clear => self.clear(g),
                Phase::Perk => self.cards(g),
                Phase::Win | Phase::Lose => self.result(g),
                Phase::Title | Phase::Ending => {}
            }
            if g.phase != Phase::Ending {
                self.shout();
            }
            if g.demo && !matches!(g.phase, Phase::Win | Phase::Lose) {
                let c = if self.clock % 1.2 < 0.8 { YELLOW } else { PALE };
                self.text.draw(&mut self.r, 4.0, 1.0, 0.0, l("デモ ・ 何か押すと終わる", "DEMO · any key: exit", "演示 · 按任意键结束"), 9.5, c);
            }
        }
        if g.help {
            self.help();
        }
    }
    /// 朝の光。毎手のダメージが続いていることを示す。
    fn sunlight(&mut self, g: &Game) {
        if g.b.turn < g.b.dawn() {
            return;
        }
        let k = 0.5 + 0.5 * (self.clock * 3.0).sin();
        for y in 0..155 {
            for x in 0..90 {
                let d = ((x * x + y * y) as f32).sqrt();
                // 左上の太陽から、筋になって広がる
                let ray = if ((y as f32).atan2(x as f32) * 14.0 + self.clock * 0.6).sin() > 0.0 { 1.0 } else { 0.55 };
                self.r.put(x, y, YELLOW, (1.0 - d / 90.0).max(0.0) * ray * (0.40 + 0.15 * k));
            }
        }
        self.r.ring(8.0, 8.0, 8.0, 17.0, ORANGE, 1.0);
        self.r.ring(8.0, 8.0, 6.0, 13.0, YELLOW, 1.0);
    }
    fn shout(&mut self) {
        let (c, t, k) = self.cry;
        if t < if matches!(c, Cry::Open | Cry::River | Cry::Sunrise) { 1.3 } else { 0.8 } {
            self.burst(c, 116.0, 32.0, k, t);
        }
        let (s, c, at, big) = &self.word;
        // 長い文は、読めるだけ長く出す
        if *at < if s.chars().count() > 7 { 1.3 } else { 0.7 } {
            // 飛び出して、少し縮んで止まる
            let size = (big * if *at < 0.08 { 0.6 + at * 8.0 } else { 1.24 - ((at - 0.08) / 0.12).min(1.0) * 0.24 }).round();
            self.text.fit(&mut self.r, 116.0, 30.0 - size / 2.0, 0.5, s, size, 226.0, *c);
        }
    }

    fn heart(r: &mut Render, x: f32, y: f32, c: V3) {
        r.ring(x - 2.6, y, 1.6, 4.4, c, 1.0);
        r.ring(x + 2.6, y, 1.6, 4.4, c, 1.0);
        for i in 0..6 {
            r.rect(x as i32 - 5 + i, y as i32 + 1 + i, 11 - 2 * i, 1, c, 1.0);
        }
    }
    /// 右の欄。
    fn panel(&mut self, g: &Game) {
        let (r, t, b) = (&mut self.r, &self.text, &g.b);
        const X: i32 = 238;
        r.rect(X - 4, 0, 86, H as i32, DARK, 0.62);
        let x = X as f32;
        t.draw(r, x, 1.0, 0.0, &if b.stage <= STAGES { format!("{}/{STAGES}", b.stage) } else { format!("{} ∞", b.stage) }, 12.5, YELLOW);
        t.draw(r, 316.0, 1.0, 1.0, &g.score().to_string(), 12.5, WHITE);
        for i in 0..b.max_hp {
            let step = if b.max_hp > 5 { 60.0 / b.max_hp as f32 } else { 14.0 };
            Self::heart(r, x + 6.0 + i as f32 * step, 24.0, if i < g.hp { RED } else { v(0.25, 0.25, 0.32) });
        }
        let row = |r: &mut Render, y: f32, name: &str, value: &str, c: V3| {
            t.fit(r, x, y, 0.0, name, 11.0, 52.0, PALE);
            t.draw(r, 316.0, y, 1.0, value, 12.0, c);
        };
        row(r, 36.0, l("印", "Marks", "标记"), &format!("{}/{}", b.marked(), b.need), if b.open() { YELLOW } else { WHITE });
        // 草 2 つで 1 個。余りは「半」と出す
        let (n, odd) = (b.belly / b.cube_cost(), b.belly % b.cube_cost() > 0);
        row(r, 51.0, l("フン A", "Cubes A", "便便 A"), &format!("{n}{}", if odd { l("こ半", "½", " 个半") } else { l("こ", "", " 个") }), if n > 0 { GREEN } else { WHITE });
        row(r, 66.0, l("食べた", "Eaten", "吃草"), &format!("{}/{}", b.eaten, FEAST), if b.feast() { YELLOW } else { WHITE });
        let left = b.dawn().saturating_sub(b.turn);
        let sun = if left == 0 { RED } else if left <= 8 { ORANGE } else { WHITE };
        row(r, 81.0, if left == 0 { l("朝日", "Sun", "阳光") } else { l("夜明け", "Dawn in", "天亮") }, &if left == 0 { l("毎手 -1", "-1/turn", "每步 -1").into() } else { format!("{left}") }, sun);
        row(r, 96.0, l("もどす U", "Undo U", "撤销 U"), &format!("{}", g.undos), if g.undos > 0 { WHITE } else { v(0.5, 0.5, 0.55) });
        if b.next.0 < 50 {
        t.draw(r, x, 112.0, 0.0, l("次に来る敵", "Next foe", "下一个敌人"), 10.0, VIOLET);
        t.draw(r, x, 124.0, 0.0, &fill(l("{} {}手", "{} in {}", "{} {}步后"), &[&name(b.next.2), &b.next.0]), 11.0, WHITE);
        }
        // 持っている能力
        let mut y = 139.0;
        let mut have: Vec<String> = vec![];
        for p in PERKS {
            match b.has(p) {
                0 => {}
                1 => have.push(perk_text(p).0.into()),
                n => have.push(format!("{}×{n}", perk_text(p).0)),
            }
        }
        for h in have.iter().rev().take(2) {
            t.draw(r, x, y, 0.0, h, 10.0, YELLOW);
            y += 12.0;
        }
        if have.len() > 2 {
            t.draw(r, 316.0, 151.0, 1.0, &format!("+{}", have.len() - 2), 10.0, YELLOW);
        }
    }
    /// デモで、次の手のねらいを説明する。
    fn doing(g: &Game, a: Act) -> &'static str {
        let b = &g.b;
        let to = if let Act::Go(d) = a { shift(b.at, d).map(|t| b.tiles[t as usize]) } else { None };
        let bitten = b.dogs[..b.n].iter().any(|d| d.stun == 0 && matches!(d.plan, Plan::Bite(k) if shift(d.at, k) == Some(b.at) && k != b.face));
        match a {
            Act::Butt if g.aim.as_ref().is_some_and(|a| b.dog_at(a.hit).is_some()) => l("スペース: 後ろの敵をドン！", "Space: bump the foe behind", "空格：撞飞后面的敌人！"),
            Act::Butt => l("スペース: 後ろのものを、すべらせて飛ばす", "Space: send the block behind sliding", "空格：把后面的东西撞出去"),
            Act::Cube if shift(b.at, b.rear()).is_some_and(|t| b.marks().contains(&t)) => l("A: 印にフンを置く", "A: put a cube on the mark", "A：在标记上放便便"),
            Act::Cube => l("A: フンを壁や弾にする", "A: a cube as a wall or a missile", "A：用便便当墙或炮弹"),
            Act::Dig => l("D: 巣穴を掘る", "D: dig a burrow", "D：挖洞穴"),
            Act::Wait => l("W: 1 手待って、敵を引きつける", "W: wait and lure the foes", "W：等一步，引敌人过来"),
            Act::Go(_) => match to {
                Some(Tile::Grass) => l("移動: 草を食べる", "Move: eat the grass", "移动：吃草"),
                Some(Tile::Exit) => l("移動: 出口へ！", "Move: out through the exit!", "移动：去出口！"),
                Some(Tile::Hole) => l("移動: 巣穴に入る", "Move: into the burrow", "移动：钻进洞穴"),
                _ if bitten => l("移動: かまれる前によける", "Move: dodge the bite", "移动：躲开攻击"),
                _ => l("移動: 位置と向きを整える", "Move: get into position", "移动：调整位置和方向"),
            },
        }
    }
    /// いま知っておくとよいこと。
    fn hint(g: &Game) -> (&'static str, V3) {
        let b = &g.b;
        let mut face = false;
        let mut rump = false;
        let mut sky = false;
        for d in b.dogs[..b.n].iter().filter(|d| d.stun == 0) {
            match d.plan {
                Plan::Bite(k) if shift(d.at, k) == Some(b.at) => {
                    if k == b.face {
                        rump = true;
                    } else {
                        face = true;
                    }
                }
                Plan::Swoop(_) => sky = true,
                _ => {}
            }
        }
        let foe = g.aim.as_ref().is_some_and(|a| b.dog_at(a.hit).is_some());
        if b.turn >= b.dawn() {
            (l("朝日で毎手ハートが減る！ 早く出口へ", "Sunlight costs a heart every turn! Get out!", "阳光下每步都掉红心！快去出口"), if g.t % 0.8 < 0.5 { RED } else { YELLOW })
        } else if face {
            (l("赤は痛い！ よけるか、ドンか、フンで防ごう", "Red hurts! Dodge, bump, or block with a cube", "红色会受伤！躲开、撞飞或用便便挡住"), RED)
        } else if b.turn + 8 >= b.dawn() {
            (l("もうすぐ朝。朝になると、毎手ハートが減る", "Almost dawn. Sunlight will cost a heart per turn", "快天亮了。天亮后每步都掉红心"), ORANGE)
        } else if b.turn == 0 && b.stage % LAND == 1 && b.stage > 1 && b.stage <= STAGES {
            (land_text(b.land()).1, YELLOW)
        } else if b.turn == 0 && b.dogs[..b.n].iter().any(|d| d.kind == Kind::Boss) {
            (l("冠の親分は重い。川か穴に落とすのが早い", "The crowned boss is heavy. Use water or holes", "戴冠的老大很重，撞进河或洞最快"), YELLOW)
        } else if g.aim.as_ref().is_some_and(|a| a.ko.len() >= 2) {
            (l("スペースで、まとめて倒せる！ ごほうびつき", "Space: knock out several at once for a bonus!", "按空格能一次打倒几只，有奖励！"), YELLOW)
        } else if b.stage > 2 {
            (l("スペース ドン ・ A フン ・ D 巣穴 ・ W 待つ ・ H 説明", "Space bump · A cube · D dig · W wait · H help", "空格 撞 · A 便便 · D 洞穴 · W 等待 · H 说明"), PALE)
        } else if foe && g.aim.as_ref().is_some_and(|a| !a.ko.is_empty()) {
            (l("スペースでドン！ 倒せる", "Space to bump: it's a KO!", "按空格撞！能打倒"), YELLOW)
        } else if rump {
            (l("青は平気。お尻をかんだ敵は、しびれて 1 回休む", "Blue is safe. Biting your butt stuns the foe", "蓝色没事。咬到屁股的敌人会麻痹 1 回合"), BLUE)
        } else if foe {
            (l("スペースで、お尻の後ろの敵をドン！", "Space bumps the foe behind your butt!", "按空格，撞飞屁股后面的敌人！"), YELLOW)
        } else if sky {
            (l("赤い丸にワシが落ちてくる。動いてよけよう", "The eagle dives at the red circle. Move!", "老鹰会扑向红圈，快躲开"), RED)
        } else if b.open() && !b.feast() {
            (l("出口が開いた。草を 7 つ食べて出ると能力 2 つ", "Exit open. Leave with 7 grass eaten: 2 perks", "出口已开。吃够 7 棵草再走，可得 2 个能力"), YELLOW)
        } else if b.open() {
            (l("ごちそうさま！ 光る出口へ", "Full belly! Head for the glowing exit", "吃饱了！去发光的出口吧"), YELLOW)
        } else if b.belly >= b.cube_cost() {
            (l("四角い印を踏んで 1 歩出て、A でフンを置こう", "Step on a mark, step off, then press A", "踩过方形标记再走一步，按 A 放便便"), GREEN)
        } else if b.turn == 0 {
            (l("矢印か F↑ X↓ Z← C→ で進む。敵も 1 手動く", "Move: arrows or F↑ X↓ Z← C→. Foes move too", "方向键或 F↑ X↓ Z← C→ 移动，敌人也走一步"), WHITE)
        } else {
            (l("草を 2 つ食べると、フンを 1 つ置ける", "Eat 2 grass to make 1 cube", "吃 2 棵草可以放 1 个便便"), WHITE)
        }
    }
    fn bottom(&mut self, g: &Game) {
        let (s, c) = if let Some((a, _)) = g.thought {
            (Self::doing(g, a), YELLOW)
        } else if g.note.1 > 0.0 {
            (g.note.0, WHITE)
        } else {
            Self::hint(g)
        };
        self.r.rect(0, 155, 234, 15, DARK, 0.62);
        self.text.fit(&mut self.r, 117.0, 155.0, 0.5, s, 11.5, 228.0, c);
    }
    fn clear(&mut self, g: &Game) {
        let a = smooth(g.t / 0.25);
        let (r, t, b) = (&mut self.r, &self.text, &g.b);
        r.rect(18, 36, 198, 98, DARK, 0.86 * a);
        t.draw(r, 117.0, 40.0, 0.5, &fill(l("{}面目クリア！", "Stage {} clear!", "第 {} 关通过！"), &[&b.stage]), 21.0, YELLOW);
        t.draw(r, 117.0, 68.0, 0.5, &fill(l("夜明けまで {} 手 ・ 倒した敵 {}", "Turns to dawn: {} · KOs: {}", "离天亮 {} 步 · 打倒 {}"), &[&b.dawn().saturating_sub(b.turn), &b.kos]), 11.5, WHITE);
        let (s, c) = if b.feast() {
            (fill(l("おなかいっぱい！ 能力 {} つと全回復", "Full belly! Perks: {}, full heal", "吃饱了！{} 个能力，红心全满"), &[&b.picks()]), GREEN)
        } else if b.picks() > 0 {
            (fill(l("能力 {} つと、ハート 1 つ回復", "Perks: {}, and 1 heart back", "{} 个能力，恢复 1 颗红心"), &[&b.picks()]), PALE)
        } else {
            (l("ハート 1 つ回復(草 7 つで能力)", "1 heart back (eat 7 grass for a perk)", "恢复 1 颗红心(吃 7 棵草可得能力)").into(), PALE)
        };
        t.fit(r, 117.0, 86.0, 0.5, &s, 11.5, 192.0, c);
        if g.t > 0.5 {
            t.draw(r, 117.0, 108.0, 0.5, if b.stage == STAGES { l("スペースで朝へ", "Space: greet the dawn", "按空格迎接天亮") } else { l("スペースで次へ", "Space: next", "按空格继续") }, 13.0, YELLOW);
        }
    }
    fn cards(&mut self, g: &Game) {
        let (r, t) = (&mut self.r, &self.text);
        r.rect(0, 0, W as i32, H as i32, DARK, 0.80);
        let s = if g.picks > 1 { fill(l("能力を選ぶ(あと {} つ)", "Choose a perk ({} left)", "选择能力(还有 {} 个)"), &[&g.picks]) } else { l("能力を選ぶ", "Choose a perk", "选择能力").into() };
        t.draw(r, 160.0, 12.0, 0.5, &s, 17.0, YELLOW);
        for (i, p) in g.offer.iter().enumerate() {
            let on = i == g.pick;
            let (x, y) = (9 + i as i32 * 103, if on { 42 } else { 47 });
            r.rect(x, y, 96, 80, if on { YELLOW } else { v(0.35, 0.40, 0.55) }, 1.0);
            r.rect(x + 2, y + 2, 92, 76, if on { v(0.16, 0.18, 0.36) } else { v(0.08, 0.10, 0.22) }, 1.0);
            let (name, lines) = perk_text(*p);
            let cx = x as f32 + 48.0;
            t.fit(r, cx, y as f32 + 8.0, 0.5, name, 14.0, 88.0, if on { YELLOW } else { WHITE });
            for (k, line) in lines.iter().enumerate() {
                t.fit(r, cx, y as f32 + 34.0 + k as f32 * 16.0, 0.5, line, 11.5, 88.0, WHITE);
            }
            let n = g.b.has(*p);
            if n > 0 {
                t.fit(r, cx, y as f32 + 65.0, 0.5, &fill(l("今 {} つ", "Have {}", "已有 {} 个"), &[&n]), 9.5, 88.0, GREEN);
            }
        }
        t.draw(r, 160.0, 142.0, 0.5, l("← →(Z C)で選んで、スペースで決める", "← → (Z C) to choose, Space to take", "← →(Z C)选择，空格确定"), 12.5, PALE);
    }
    fn result(&mut self, g: &Game) {
        let won = g.phase == Phase::Win;
        let a = smooth((g.t - 0.35) / 0.25);
        let (r, t) = (&mut self.r, &self.text);
        r.rect(18, 30, 198, 118, DARK, 0.86 * a);
        if a < 0.9 {
            return;
        }
        t.draw(r, 117.0, 33.0, 0.5, if won { l("縄張りを守りきった！", "Territory defended!", "守住了领地！") } else { l("やられた…", "Knocked out...", "被打败了…") }, 18.0, if won { YELLOW } else { ORANGE });
        t.draw(r, 117.0, 58.0, 0.5, &fill(l("得点 {} ・ {}面目 ・ 倒した敵 {}", "Score {} · Stage {} · KOs {}", "得分 {} · 第 {} 关 · 打倒 {}"), &[&g.score(), &g.b.stage, &g.b.kos]), 11.5, WHITE);
        let best = if g.new_best { l("新記録！", "New record!", "新纪录！").into() } else { fill(l("最高 {}", "Best {}", "最高 {}"), &[&g.best]) };
        t.draw(r, 117.0, 74.0, 0.5, &best, 11.5, if g.new_best { YELLOW } else { PALE });
        if won {
            t.draw(r, 117.0, 98.0, 0.5, l("スペース  終わりなしの奥へ", "Space  Go on, endless", "空格  继续无尽关卡"), 12.5, YELLOW);
            t.draw(r, 117.0, 118.0, 0.5, l("R  タイトルへ戻る", "R  Back to title", "R  返回标题"), 12.0, WHITE);
        } else {
            let c = if g.undos > 0 { GREEN } else { v(0.5, 0.5, 0.55) };
            t.draw(r, 117.0, 92.0, 0.5, &fill(l("U  1 手もどす(あと {})", "U  Undo ({} left)", "U  撤销一步(剩 {})"), &[&g.undos]), 12.0, c);
            t.fit(r, 117.0, 109.0, 0.5, &fill(l("スペース  配置を変えてもう一回(-{} 点)", "Space  Retry, new layout (-{} pts)", "空格  换个布局再试(-{} 分)"), &[&RETRY]), 12.0, 186.0, WHITE);
            t.draw(r, 117.0, 126.0, 0.5, l("R  タイトルへ戻る", "R  Back to title", "R  返回标题"), 12.0, WHITE);
        }
    }
    fn help(&mut self) {
        let (r, t) = (&mut self.r, &self.text);
        r.rect(0, 0, W as i32, H as i32, DARK, 0.90);
        for (i, (k, s)) in [
            (l("目的", "Goal", "目标"), l("印を全部フンで埋め、開いた出口から出る", "Fill every mark with a cube, leave by the exit", "所有标记都放上便便，从打开的出口离开")),
            (l("矢印", "Arrows", "方向键"), l("1 マス進む(F↑ X↓ Z← C→ も同じ)", "Move 1 tile (or F↑ X↓ Z← C→)", "移动 1 格(F↑ X↓ Z← C→ 也可以)")),
            (l("スペース", "Space", "空格"), l("ドン！ 後ろの敵やフンを飛ばす。2 マス突進", "Bump foes or cubes behind you, 2-tile dash", "撞飞后面的敌人或便便，可冲 2 格")),
            (l("A", "A", "A"), l("後ろにフンを置く。草 2 つぶん、手数なし", "Put a cube behind you. 2 grass, free action", "在后面放便便。需 2 棵草，不占步数")),
            (l("D", "D", "D"), l("巣穴を掘る。2 つがつながる。手数なし", "Dig a burrow. 2 burrows link up. Free", "挖洞穴。2 个洞相通，不占步数")),
            (l("W", "W", "W"), l("1 手待つ。朝になると、毎手ハートが減る", "Wait. After dawn, sunlight hurts every turn", "等待 1 步。天亮后每步都掉红心")),
            (l("U", "U", "U"), l("1 手もどす(1 面に 3 回から)", "Undo 1 move (3 or more per stage)", "撤销 1 步(每关至少 3 次)")),
            (l("お尻", "Butt", "屁股"), l("青い線の側はかまれても平気。前と横は痛い", "Blue side is bite-proof. Front and sides hurt", "蓝线一侧不怕咬，前面和侧面会受伤")),
            (l("倒す", "KO", "打倒"), l("川や穴、岩や敵にぶつける。2 匹一度でごほうび", "Use water, holes, rocks, foes. 2 at once: bonus", "撞进河、洞或撞岩石、敌人。一次 2 只有奖励")),
            (l("R・M・L・Q", "R M L Q", "R M L Q"), l("タイトルへ戻る ・ 音 ・ 言葉 ・ 終了", "Title · Sound · Language · Quit", "返回标题 · 声音 · 语言 · 退出")),
        ]
        .iter()
        .enumerate()
        {
            let y = 4.0 + i as f32 * 15.6;
            t.fit(r, 62.0, y, 1.0, k, 11.5, 58.0, YELLOW);
            t.fit(r, 70.0, y, 0.0, s, 11.5, 246.0, WHITE);
        }
        t.draw(r, 312.0, 156.0, 1.0, l("何か押すと戻る", "Any key: back", "按任意键返回"), 10.5, PALE);
    }
}
