//! 遊びの進行。1 手の結果を順に動かして見せ、1 手戻す・能力を選ぶ・勝ち負けを受け持つ。
use crate::ending;
use crate::intro::Intro;
use crate::board::*;
use crate::bot;
use crate::lang::{self, l};
use crate::math::*;

pub const DT: f32 = 1.0 / 60.0;
/// 1 面で戻せる手数
pub const UNDOS: u8 = 3;
/// 面をやり直すと減る点
pub const RETRY: u32 = 50;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Title,
    Board,
    /// 面を越えた
    Clear,
    Perk,
    /// 全部の面を越えた締めくくり
    Ending,
    Win,
    Lose,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cmd {
    Act(Act),
    /// スペース。盤の上ではドン、ほかでは決定
    Space,
    Undo,
    Help,
    /// 言葉を切り替える
    Lang,
    Restart,
    /// 続きがあっても、1 面目から始める
    New,
}
/// 絵の飾りと音のきっかけ。
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fx {
    Start,
    Step(u8),
    Eat(u8),
    Warp(u8),
    Thrust,
    Boom(V3),
    Crash(V3),
    Yelp(V3),
    /// 倒した場所と、この手で何匹目か
    Ko(V3, u8, Tile),
    Put(u8),
    Fill(u8),
    Splash(u8),
    Shatter(u8),
    Dig(u8),
    Clang(V3),
    Ouch(V3),
    Miss,
    Swoop,
    /// 朝日で減った
    Dawn,
    /// 夜明けまでの残りの手数。0 で朝になる
    Soon(u16),
    Open,
    Spawn(u8),
    /// まとめて倒したごほうび。ハートが戻ったか
    Combo(bool),
    No,
    Pick,
    Undo,
    /// タイトル画面で、お尻をこすった
    Rub(bool),
    /// タイトルの字が打ち込まれた
    Slam,
    /// 締めくくり: 歩く、親分が星になる、巣穴に入る
    Trot(bool),
    Twinkle,
    Home,
    Clear,
    Win,
    Lose,
}

/// 画面に出ている敵。
#[derive(Clone, Copy)]
pub struct Actor {
    pub id: u8,
    pub kind: Kind,
    pub hp: u8,
    /// 盤の上の位置。y は高さ
    pub p: V3,
    pub yaw: f32,
    pub to: f32,
    pub up: bool,
    pub stun: bool,
    pub flash: f32,
    /// 走っている、飛ばされている
    pub run: bool,
    pub flung: bool,
    /// かむ動き(0〜1)
    pub bite: f32,
    /// このかみつきは、もう当たった
    bit: bool,
}
/// 倒されて飛んでいく敵。
#[derive(Clone, Copy)]
pub struct Gone {
    pub kind: Kind,
    pub p: V3,
    pub dir: V3,
    pub t: f32,
    pub into: Tile,
}
struct Cue {
    at: f32,
    len: f32,
    step: Step,
    begun: bool,
    done: bool,
}
/// ドンの予告。
#[derive(Clone, Default)]
pub struct Aim {
    /// 飛ばされる敵や物の、元と先
    pub land: Vec<(u8, u8)>,
    /// 倒せる場所
    pub ko: Vec<u8>,
    /// 自分が止まる場所と、当たる場所
    pub me: u8,
    pub hit: u8,
}

pub struct Game {
    pub phase: Phase,
    /// 場面に入ってからの秒数
    pub t: f32,
    pub b: Board,
    pub tiles: [Tile; CELLS],
    pub actors: Vec<Actor>,
    pub gone: Vec<Gone>,
    pub me: V3,
    pub yaw: f32,
    pub walking: bool,
    /// 突進の向きと強さ
    pub thrust: f32,
    pub hurt: f32,
    pub happy: f32,
    pub sink: f32,
    pub hp: u8,
    /// すべっている物
    pub slide: Option<(Tile, V3)>,
    pub aim: Option<Aim>,
    pub undos: u8,
    pub offer: [Perk; 3],
    pub pick: usize,
    pub picks: u8,
    pub best: u32,
    pub new_best: bool,
    /// 前の続きがあれば、その記録
    pub resume: Option<String>,
    /// 書き出してほしい続きの記録。中が None なら消す
    pub save: Option<Option<String>>,
    /// 今の面を作る前の様子。1 面目にはない
    snap: Option<Board>,
    pub help: bool,
    /// タイトル画面で順に見せるもの
    pub intro: Intro,
    /// デモ(自動で遊ぶ)
    pub demo: bool,
    /// デモで次に打つ手と、打つまでの秒数
    pub thought: Option<(Act, f32)>,
    pub note: (&'static str, f32),
    pub stop: f32,
    pub fx: Vec<Fx>,
    /// 今の面の加点を除いた得点
    base: u32,
    cues: Vec<Cue>,
    now: f32,
    slid: Option<(u8, Tile)>,
    history: Vec<Board>,
    queued: Option<Act>,
    sure: f32,
    kos_now: u8,
    fling: V3,
}

/// マスの中心。横は x、奥が z。
pub fn spot(c: u8) -> V3 {
    v((c as usize % N) as f32 - 3.0, 0.0, 3.0 - (c as usize / N) as f32)
}
pub fn dir(d: u8) -> V3 {
    let (x, y) = DIRS[d as usize];
    v(x as f32, 0.0, -y as f32)
}
pub fn yaw(d: u8) -> f32 {
    d as f32 * std::f32::consts::FRAC_PI_2
}
fn turn(a: f32, to: f32, k: f32) -> f32 {
    let pi = std::f32::consts::PI;
    a + ((to - a + pi).rem_euclid(2.0 * pi) - pi) * k
}

impl Game {
    pub fn new(seed: u32) -> Game {
        let b = Board::new(seed);
        let mut g = Game {
            phase: Phase::Title, t: 0.0, b, tiles: b.tiles, actors: vec![], gone: vec![], me: spot(b.at), yaw: 0.0, walking: false, thrust: 0.0, hurt: 0.0, happy: 0.0,
            sink: 0.0, hp: b.hp, slide: None, aim: None, undos: UNDOS, offer: [Perk::Far; 3], pick: 1, picks: 0, best: 0, new_best: false, resume: None, save: None, snap: None, help: false, intro: Intro::default(), demo: false, thought: None,
            note: ("", 0.0), stop: 0.0, fx: vec![], base: 0, cues: vec![], now: 0.0, slid: None, history: vec![], queued: None, sure: 0.0, kos_now: 0, fling: dir(2),
        };
        g.sync();
        g
    }
    /// 遊び方を見せるための、決まった盤。
    pub fn lesson(b: Board) -> Game {
        let mut g = Game::new(1);
        (g.b, g.history, g.phase) = (b, vec![b], Phase::Board);
        g.sync();
        (g.me, g.yaw) = (spot(b.at), yaw(b.face));
        g
    }
    pub fn score(&self) -> u32 {
        // 面を越えたあとは、この面のぶんは base に入っている
        let now = if self.b.end == End::Out { 0 } else { self.b.eaten as u32 * 10 + self.b.bonus as u32 };
        self.base + now + self.b.kos as u32 * 30
    }
    pub fn busy(&self) -> bool {
        !self.cues.is_empty()
    }
    fn go(&mut self, p: Phase) {
        (self.phase, self.t) = (p, 0.0);
    }
    /// 音の鳴らし方が変わったことを知らせる。
    pub fn hushed(&mut self, n: u8) {
        self.say(match n {
            0 => l("音: 曲と効果音", "Sound: music and effects", "声音：音乐和音效"),
            1 => l("音: 効果音だけ", "Sound: effects only", "声音：只有音效"),
            _ => l("音: なし", "Sound: off", "声音：关闭"),
        });
    }
    fn say(&mut self, s: &'static str) {
        self.note = (s, 2.2);
    }

    pub fn cmd(&mut self, c: Cmd) {
        if self.demo && c != Cmd::Lang {
            // どのキーでも、タイトル画面へ戻る
            let (best, seed) = (self.best, self.b.seed());
            let resume = self.resume.take();
            *self = Game::new(seed);
            (self.best, self.resume) = (best, resume);
            return;
        }
        // 物語の途中では、始める代わりにタイトルを見せる
        let begin = matches!(c, Cmd::Space | Cmd::New | Cmd::Act(Act::Dig));
        if self.phase == Phase::Title && begin && !self.help && self.intro.skip() {
            return;
        }
        if self.phase == Phase::Title && c == Cmd::Act(Act::Dig) {
            self.demo = true;
            self.enter();
            return;
        }
        self.run(c);
    }
    /// デモ: 次の手を考えて、少し見せてから打つ。
    fn autoplay(&mut self) {
        match self.phase {
            Phase::Board if !self.busy() => match &mut self.thought {
                None => {
                    // ハートと時間に余裕があるうちは、草を多く食べる
                    let want = if self.b.hp >= 3 && self.b.turn + 19 < self.b.dawn() { FEAST } else { 0 };
                    self.thought = Some((bot::choose(&self.b, &bot::Mind { want, fight: 8.0, ..bot::PLAIN }).0, 0.65));
                }
                Some((a, left)) if *left <= 0.0 => {
                    let a = *a;
                    self.thought = None;
                    self.ask(a);
                }
                Some((_, left)) => *left -= DT,
            },
            Phase::Clear if self.t > 2.5 => self.run(Cmd::Space),
            Phase::Perk => {
                const LIKE: [Perk; 6] = [Perk::Cheap, Perk::Hard, Perk::Far, Perk::Stone, Perk::Heart, Perk::Numb];
                let rank = |p: Perk| LIKE.iter().position(|q| *q == p).unwrap_or(9);
                if self.t > 1.2 {
                    self.pick = (0..3).min_by_key(|i| rank(self.offer[*i])).unwrap_or(0);
                }
                if self.t > 2.2 {
                    self.run(Cmd::Space);
                }
            }
            Phase::Win if self.t > 4.0 => self.restart(),
            Phase::Lose if self.t > 3.0 => self.run(Cmd::Space),
            _ => {}
        }
    }
    fn run(&mut self, c: Cmd) {
        if c == Cmd::Lang {
            lang::next();
            self.note.1 = 0.0;
            return;
        }
        if self.help {
            self.help = false;
            return;
        }
        if c == Cmd::Help {
            self.help = true;
            return;
        }
        match self.phase {
            Phase::Title => {
                if c == Cmd::Space && self.resume.is_some() {
                    let line = self.resume.take().unwrap_or_default();
                    self.load(&line);
                } else if matches!(c, Cmd::Space | Cmd::New) {
                    self.enter();
                } else if let Cmd::Act(Act::Go(d @ (1 | 3))) = c {
                    self.intro.turn(d == 1);
                }
            }
            Phase::Board => match c {
                Cmd::Act(a) => self.ask(a),
                Cmd::Space => self.ask(Act::Butt),
                Cmd::Undo => self.undo(),
                Cmd::Restart if self.sure > 0.0 => self.restart(),
                Cmd::Restart => {
                    self.sure = 2.2;
                    self.say(l("もう一度 R でタイトルへ戻る(続きは残る)", "R again: back to title (run is kept)", "再按 R 返回标题(进度会保留)"));
                }
                _ => {}
            },
            Phase::Clear => {
                if c == Cmd::Space && self.t > 0.5 {
                    if self.b.stage == STAGES {
                        self.finish(true);
                    } else {
                        self.reward();
                    }
                }
            }
            Phase::Perk => match c {
                Cmd::Act(Act::Go(1)) => self.pick = (self.pick + 1) % 3,
                Cmd::Act(Act::Go(3)) => self.pick = (self.pick + 2) % 3,
                Cmd::Space if self.t > 0.25 => {
                    self.b.gain(self.offer[self.pick]);
                    self.fx.push(Fx::Pick);
                    self.picks -= 1;
                    self.deal();
                }
                _ => {}
            },
            // 続けて押していたスペースで飛んでしまわないよう、2 回押したら飛ばす
            Phase::Ending if c == Cmd::Space && self.sure > 0.0 => self.curtain(),
            Phase::Ending => {
                if c == Cmd::Space && self.t > 0.6 {
                    self.sure = 2.2;
                    self.say(l("もう一度スペースで飛ばす", "Space again: skip", "再按空格跳过"));
                }
            }
            Phase::Win | Phase::Lose => match c {
                Cmd::Restart if self.t > 0.6 => self.restart(),
                // 全部の面を越えたあとは、終わりなしで続く
                Cmd::Space if self.t > 0.6 && self.phase == Phase::Win => self.reward(),
                Cmd::Undo if self.phase == Phase::Lose => self.undo(),
                Cmd::Space if self.t > 0.6 => {
                    // 同じ面を、別の配置と満タンのハートでやり直す。どうしても越えられない配置で詰まらない
                    self.b = match self.snap {
                        Some(mut b) => {
                            b.next_stage();
                            b
                        }
                        None => Board::new(self.b.seed()),
                    };
                    self.base = self.base.saturating_sub(RETRY);
                    self.enter();
                }
                _ => {}
            },
        }
    }
    /// 面を越えたごほうびを配る。
    fn reward(&mut self) {
        self.picks = self.b.picks();
        self.deal();
    }
    /// 能力を選ぶ画面へ。配り終えたら、次の面へ進む。
    fn deal(&mut self) {
        let offer = if self.picks > 0 { self.b.offer() } else { None };
        if let Some(o) = offer {
            (self.offer, self.pick) = (o, 1);
            self.go(Phase::Perk);
            return;
        }
        self.b.rest();
        self.snap = Some(self.b);
        self.b.next_stage();
        self.enter();
    }
    /// 次にこの面を始めるときは、ハートが全部あり、配置が変わる。
    fn heal_snap(&mut self) {
        if let Some(s) = &mut self.snap {
            s.hp = s.max_hp;
            s.shuffle();
        }
    }
    /// 続きの記録を書き出してもらう。
    fn keep(&mut self, cost: u32) {
        if !self.demo {
            self.save = Some(self.line(cost));
        }
    }
    /// 記録にある面。
    pub fn saved_stage(line: &str) -> Option<u32> {
        line.split_whitespace().nth(1)?.parse::<u32>().ok().map(|n| n + 1)
    }
    fn load(&mut self, line: &str) {
        let got = line.split_once(' ').and_then(|(base, rest)| Some((base.parse().ok()?, Board::unpack(rest)?)));
        if let Some((base, (snap, b))) = got {
            (self.base, self.snap, self.b) = (base, Some(snap), b);
        }
        self.enter();
    }
    /// 面を始める。
    fn enter(&mut self) {
        self.history = vec![self.b];
        self.undos = UNDOS + self.b.has(Perk::Undo);
        self.keep(0);
        self.queued = None;
        self.actors.clear();
        self.gone.clear();
        self.go(Phase::Board);
        self.sync();
        self.fx.push(Fx::Start);
    }
    /// タイトルへ戻る。続きの記録は残る。デモなら、そのまま次の回を始める。
    fn restart(&mut self) {
        let mut g = Game::new(self.b.seed());
        (g.best, g.demo, g.save) = (self.best, self.demo, self.save.take());
        if self.demo {
            g.resume = self.resume.take();
            *self = g;
            self.enter();
        } else {
            g.resume = self.line(if self.phase == Phase::Lose { RETRY } else { 0 });
            *self = g;
        }
    }
    fn line(&self, cost: u32) -> Option<String> {
        self.snap.map(|s| format!("{} {}", self.base.saturating_sub(cost), s.pack()))
    }
    fn finish(&mut self, won: bool) {
        self.go(if won { Phase::Ending } else { Phase::Lose });
        self.note.1 = 0.0;
        self.sure = 0.0;
        if !won {
            self.fx.push(Fx::Lose);
        }
        if won {
            // 終わりなしの面へは、結果の画面から続ける
            self.snap = None;
            self.keep(0);
        } else {
            self.heal_snap();
            self.keep(RETRY);
        }
        if !self.demo && self.score() > self.best {
            self.best = self.score();
            self.new_best = true;
        }
    }
    /// 締めくくりを終えて、結果の画面へ。
    fn curtain(&mut self) {
        self.note.1 = 0.0;
        self.go(Phase::Win);
        self.fx.push(Fx::Win);
    }
    fn undo(&mut self) {
        self.skip();
        if self.undos == 0 || self.history.len() < 2 {
            self.fx.push(Fx::No);
            self.say(if self.undos == 0 { l("この面では、もう戻せない", "No undos left in this stage", "这一关不能再撤销了") } else { l("まだ戻す手がない", "Nothing to undo yet", "还没有可撤销的步数") });
            return;
        }
        self.history.pop();
        self.b = *self.history.last().unwrap();
        self.undos -= 1;
        self.queued = None;
        self.gone.clear();
        self.go(Phase::Board);
        self.sync();
        self.fx.push(Fx::Undo);
    }
    /// 動きの途中なら、最後まで進める。
    fn skip(&mut self) {
        self.queued = None;
        while self.busy() {
            self.stop = 0.0;
            self.step();
        }
    }
    pub fn ask(&mut self, a: Act) {
        if self.busy() {
            self.queued = Some(a);
            return;
        }
        if !self.b.legal(a) {
            self.fx.push(Fx::No);
            self.say(match a {
                Act::Butt => l("お尻の後ろ 3 マスに、飛ばせるものがない", "Nothing to bump within 3 tiles behind you", "屁股后面 3 格内没有能撞的东西"),
                Act::Cube if self.b.belly < self.b.cube_cost() => l("フンの材料が足りない。草を食べよう", "Not enough for a cube. Eat some grass", "便便材料不足，先吃草吧"),
                Act::Cube => l("お尻の後ろに、置ける場所がない", "No room behind you", "屁股后面没有地方放"),
                Act::Dig if self.b.tiles.iter().filter(|t| **t == Tile::Hole).count() >= 2 => l("巣穴は 2 つまで", "Only 2 burrows at a time", "洞穴最多 2 个"),
                Act::Dig => l("ここには掘れない", "You can't dig here", "这里不能挖"),
                Act::Go(d) if shift(self.b.at, d).is_some_and(|t| self.b.tiles[t as usize] == Tile::Exit) => l("印を全部フンで埋めると、出口が開く", "Fill every mark with a cube to open the exit", "所有标记都放上便便，出口才会打开"),
                _ => l("そちらへは進めない", "You can't go that way", "那边走不过去"),
            });
            return;
        }
        let was = self.b.open();
        let steps = self.b.show(a);
        self.history.push(self.b);
        self.aim = None;
        self.kos_now = 0;
        self.now = 0.0;
        self.plan(steps);
        if self.b.open() && !was {
            let at = self.cues.iter().filter(|c| c.step != Step::Enemies).map(|c| c.at + c.len).fold(0.0, f32::max);
            self.cues.push(Cue { at, len: 0.0, step: Step::Face(9), begun: false, done: false });
        }
    }
    /// 起きたことに、始まりの時刻と長さをつける。敵の移動だけは同時に見せる。
    fn plan(&mut self, steps: Vec<Step>) {
        let (mut base, mut all) = (0.0f32, 0.0f32);
        let mut ends = [0.0f32; 256];
        for s in steps {
            let far = |a: u8, b: u8| dist(a, b) as f32;
            let len = match s {
                Step::Walk(..) => 0.12,
                Step::Warp(..) => 0.26,
                Step::Dash(a, b) => 0.07 + 0.045 * far(a, b),
                Step::Fly(_, a, b) => 0.05 + 0.07 * far(a, b),
                Step::Slide(_, a, b) => 0.04 + 0.05 * far(a, b),
                Step::Put(_) | Step::Dig(_) => 0.10,
                Step::DogWalk(..) => 0.13,
                Step::Bite(_, _, Bitten::Air) => 0.16,
                Step::Bite(..) => 0.24,
                Step::Swoop(..) => 0.30,
                Step::Rise(_) | Step::Hurt(..) | Step::Crash(_) => 0.05,
                Step::Dawn => 0.2,
                _ => 0.0,
            };
            let at = if let Step::DogWalk(id, ..) = s { ends[id as usize].max(base) } else { all };
            let end = at + len;
            if let Step::DogWalk(id, ..) = s {
                ends[id as usize] = end;
            } else {
                base = end;
            }
            all = all.max(end);
            self.cues.push(Cue { at, len, step: s, begun: false, done: false });
        }
    }

    pub fn step(&mut self) {
        if self.help {
            return;
        }
        self.t += DT;
        if self.phase == Phase::Title {
            self.intro.step(&mut self.fx);
        }
        if self.phase == Phase::Ending {
            ending::step(self.t, &mut self.fx);
            if self.t >= ending::OVER {
                self.curtain();
            }
        }
        if self.demo && self.stop <= 0.0 {
            self.autoplay();
        }
        self.note.1 -= DT;
        self.sure -= DT;
        if self.stop > 0.0 {
            self.stop -= DT;
            return;
        }
        for g in &mut self.gone {
            g.t += DT;
        }
        self.gone.retain(|g| g.t < 1.1);
        self.yaw = turn(self.yaw, yaw(self.b.face), 0.38);
        let ease = |x: &mut f32, k: f32| *x = (*x - DT / k).max(0.0);
        ease(&mut self.hurt, 0.5);
        ease(&mut self.happy, 0.9);
        ease(&mut self.thrust, 0.22);
        for a in &mut self.actors {
            a.yaw = turn(a.yaw, a.to, 0.30);
            ease(&mut a.flash, 0.25);
            let high = if a.up { 1.15 } else { 0.0 };
            if a.bite == 0.0 {
                a.p.y = lerp(a.p.y, high, 0.16);
            }
        }
        if self.cues.is_empty() {
            return;
        }
        // 次の手がもう押されていれば、早回しにする
        self.now += DT * if self.queued.is_some() { 2.4 } else { 1.0 };
        let mut cues = std::mem::take(&mut self.cues);
        for c in &mut cues {
            if c.done || self.now < c.at || self.stop > 0.0 {
                continue;
            }
            if !c.begun {
                c.begun = true;
                self.begin(c.step);
            }
            let k = if c.len > 0.0 { ((self.now - c.at) / c.len).min(1.0) } else { 1.0 };
            self.show(c.step, k);
            if k >= 1.0 {
                c.done = true;
                self.end(c.step);
            }
        }
        if cues.iter().any(|c| !c.done) {
            self.cues = cues;
            return;
        }
        self.settle();
    }
    fn actor(&mut self, id: u8) -> Option<&mut Actor> {
        self.actors.iter_mut().find(|a| a.id == id)
    }
    fn begin(&mut self, s: Step) {
        match s {
            Step::Walk(_, b) => {
                self.walking = true;
                self.fx.push(Fx::Step(b));
            }
            Step::Warp(a, _) => self.fx.push(Fx::Warp(a)),
            Step::Dash(..) => self.fx.push(Fx::Thrust),
            Step::Fly(id, a, b) => {
                if a != b {
                    self.fling = (spot(b) - spot(a)).unit();
                }
                if let Some(d) = self.actor(id) {
                    (d.flung, d.stun) = (true, true);
                }
            }
            Step::Slide(what, a, _) => {
                self.tiles[a as usize] = Tile::Ground;
                self.slide = Some((what, spot(a)));
            }
            Step::DogWalk(id, a, b) => {
                let to = (0..4).find(|d| shift(a, *d) == Some(b)).unwrap_or(0);
                if let Some(d) = self.actor(id) {
                    (d.run, d.to) = (true, yaw(to));
                }
            }
            Step::Bite(id, d, _) => {
                if let Some(a) = self.actor(id) {
                    (a.to, a.bit) = (yaw(d), false);
                }
            }
            Step::Swoop(..) => self.fx.push(Fx::Swoop),
            _ => {}
        }
    }
    fn show(&mut self, s: Step, k: f32) {
        let path = |a: u8, b: u8, k: f32| spot(a).lerp(spot(b), k);
        let arc = (k * std::f32::consts::PI).sin();
        match s {
            Step::Walk(a, b) => self.me = path(a, b, k) + v(0.0, arc * 0.13, 0.0),
            Step::Warp(a, b) => {
                self.me = spot(if k < 0.5 { a } else { b });
                self.sink = 1.0 - (k * 2.0 - 1.0).abs();
            }
            Step::Dash(a, b) => {
                self.me = path(a, b, k * k);
                self.thrust = 1.0;
            }
            Step::Fly(id, a, b) => {
                if let Some(d) = self.actor(id) {
                    d.p = path(a, b, k) + v(0.0, arc * 0.45, 0.0);
                }
            }
            Step::Slide(_, a, b) => {
                if let Some(s) = &mut self.slide {
                    s.1 = path(a, b, k);
                }
            }
            Step::DogWalk(id, a, b) => {
                if let Some(d) = self.actor(id) {
                    d.p = path(a, b, k) + v(0.0, arc * 0.12, 0.0);
                }
            }
            Step::Bite(id, _, what) => {
                let Some(a) = self.actor(id) else { return };
                a.bite = if k >= 1.0 { 0.0 } else { arc.max(0.01) };
                // いちばん伸びたときに、1 度だけ当たる
                if k >= 0.45 && !a.bit {
                    a.bit = true;
                    self.bitten(id, what);
                }
            }
            Step::Swoop(id, c, _) => {
                if let Some(a) = self.actor(id) {
                    let from = v(a.p.x, 1.15, a.p.z);
                    a.bite = if k >= 1.0 { 0.0 } else { 0.01 };
                    a.p = from.lerp(spot(c), (k * k).min(1.0));
                    let d = spot(c) - from;
                    if d.x.abs() + d.z.abs() > 0.1 {
                        a.to = d.x.atan2(d.z);
                    }
                }
            }
            _ => {}
        }
    }
    fn bitten(&mut self, id: u8, what: Bitten) {
        let Some(a) = self.actor(id) else { return };
        let nose = a.p + v(a.to.sin(), 0.8, a.to.cos()) * 0.5;
        match what {
            Bitten::Rump => {
                a.stun = true;
                self.fx.push(Fx::Clang(nose));
                self.thrust = 0.6;
                self.happy = 1.0;
                self.stop = 0.04;
            }
            Bitten::Face => self.ouch(),
            Bitten::Dog => {}
            Bitten::Air => self.fx.push(Fx::Miss),
        }
    }
    fn ouch(&mut self) {
        self.lose();
        self.fx.push(Fx::Ouch(self.me));
    }
    fn lose(&mut self) {
        self.hp = self.hp.saturating_sub(1);
        self.hurt = 1.0;
        self.stop = 0.07;
    }
    fn end(&mut self, s: Step) {
        match s {
            // 出口が開いた合図
            Step::Face(9) => self.fx.push(Fx::Open),
            Step::Walk(..) => self.walking = false,
            Step::Eat(c) => {
                self.tiles[c as usize] = Tile::Ground;
                self.fx.push(Fx::Eat(c));
            }
            Step::Warp(..) => self.sink = 0.0,
            Step::Dash(_, b) => {
                self.fx.push(Fx::Boom(spot(b) + dir(self.b.rear()) * 0.5 + v(0.0, 0.35, 0.0)));
                self.stop = 0.085;
            }
            Step::Fly(id, ..) => {
                if let Some(d) = self.actor(id) {
                    (d.flung, d.p.y) = (false, 0.0);
                }
            }
            Step::Crash(c) => {
                self.fx.push(Fx::Crash(spot(c) + v(0.0, 0.3, 0.0)));
                self.stop = 0.03;
            }
            Step::Hurt(id, hp) => {
                if let Some(d) = self.actor(id) {
                    (d.hp, d.flash) = (hp, 1.0);
                    let p = d.p;
                    self.fx.push(Fx::Yelp(p));
                }
            }
            Step::Ko(id, at) => {
                self.kos_now += 1;
                if let Some(i) = self.actors.iter().position(|a| a.id == id) {
                    let a = self.actors.remove(i);
                    let into = self.tiles[at as usize];
                    self.gone.push(Gone { kind: a.kind, p: a.p, dir: self.fling, t: 0.0, into });
                    self.fx.push(Fx::Ko(a.p, self.kos_now, into));
                }
            }
            Step::Put(c) => {
                self.tiles[c as usize] = Tile::Cube;
                self.fx.push(if self.b.marks().contains(&c) { Fx::Fill(c) } else { Fx::Put(c) });
            }
            Step::Slide(what, _, b) => {
                self.slide = None;
                self.slid = Some((b, self.tiles[b as usize]));
                self.tiles[b as usize] = what;
                if what == Tile::Cube && self.b.marks().contains(&b) {
                    self.fx.push(Fx::Fill(b));
                }
            }
            Step::Break(c, water) => {
                if let Some((s, was)) = self.slid.take() {
                    self.tiles[s as usize] = if water { Tile::Ground } else { was };
                }
                self.fx.push(if water { Fx::Splash(c) } else { Fx::Shatter(c) });
            }
            Step::Dig(c) => {
                self.tiles[c as usize] = Tile::Hole;
                self.fx.push(Fx::Dig(c));
            }
            Step::DogWalk(id, ..) => {
                if let Some(d) = self.actor(id) {
                    d.run = false;
                }
            }
            Step::Swoop(id, c, hit) => {
                let lands = self.b.dogs[..self.b.n].iter().any(|d| d.id == id && !d.up && d.at == c);
                if let Some(d) = self.actor(id) {
                    d.up = !lands;
                }
                if hit {
                    self.ouch();
                }
            }
            Step::Rise(id) => {
                if let Some(d) = self.actor(id) {
                    d.up = true;
                }
            }
            Step::Dawn => {
                // かまれた痛みと区別できるよう、朝日の印だけを出す
                self.lose();
                self.fx.push(Fx::Dawn);
            }
            Step::Spawn(c) => self.fx.push(Fx::Spawn(c)),
            Step::Combo(n, heal) => {
                self.hp += heal as u8;
                self.fx.push(Fx::Combo(heal));
                self.say(match (n, heal) {
                    (_, true) => l("+150 点 ・ ハート +1 ・ 次の敵が 2 手おくれる", "+150 pts · +1 heart · next foe 2 turns later", "+150 分 · 红心 +1 · 下一个敌人推迟 2 步"),
                    (HEAL.., _) => l("+150 点 ・ 次の敵が 2 手おくれる", "+150 pts · next foe 2 turns later", "+150 分 · 下一个敌人推迟 2 步"),
                    _ => l("+60 点 ・ 次の敵が 2 手おくれる", "+60 pts · next foe 2 turns later", "+60 分 · 下一个敌人推迟 2 步"),
                });
            }
            _ => {}
        }
    }
    /// 1 手の動きが終わった。
    fn settle(&mut self) {
        self.sync();
        match self.b.end {
            End::Out => {
                self.queued = None;
                self.base += (self.b.dawn().saturating_sub(self.b.turn)) as u32 * 5 + self.b.eaten as u32 * 10 + self.b.bonus as u32 + if self.b.feast() { 100 } else { 0 };
                self.go(Phase::Clear);
                self.fx.push(Fx::Clear);
            }
            End::Dead => {
                self.queued = None;
                self.finish(false);
            }
            End::Playing => {
                let left = self.b.dawn().saturating_sub(self.b.turn);
                let moved = self.history.len() < 2 || self.history[self.history.len() - 2].turn != self.b.turn;
                if moved && self.b.turn <= self.b.dawn() && matches!(left, 0..=3 | 8) {
                    self.fx.push(Fx::Soon(left));
                }
                if let Some(a) = self.queued.take() {
                    self.ask(a);
                }
            }
        }
    }
    /// 画面の様子を、盤に合わせる。
    fn sync(&mut self) {
        self.cues.clear();
        let b = &self.b;
        (self.tiles, self.hp, self.slide, self.slid) = (b.tiles, b.hp, None, None);
        (self.me, self.walking, self.sink) = (spot(b.at), false, 0.0);
        self.actors = b.dogs[..b.n]
            .iter()
            .map(|d| {
                let old = self.actors.iter().find(|a| a.id == d.id);
                let look = match d.plan {
                    Plan::Move(k, _) | Plan::Bite(k) => Some(yaw(k)),
                    _ => None,
                };
                let to = look.or(old.map(|a| a.to)).unwrap_or(std::f32::consts::PI);
                let mut p = spot(d.at);
                p.y = old.map_or(if d.up { 1.15 } else { 0.0 }, |a| a.p.y);
                if let (true, Some(a)) = (d.up, old) {
                    // 空のワシは、降りた場所の上に残る
                    (p.x, p.z) = (a.p.x, a.p.z);
                }
                Actor { id: d.id, kind: d.kind, hp: d.hp, p, yaw: old.map_or(to, |a| a.yaw), to, up: d.up, stun: d.stun > 0, flash: 0.0, run: false, flung: false, bite: 0.0, bit: false }
            })
            .collect();
        self.aim = b.target().filter(|_| b.end == End::Playing).map(|(me, hit)| {
            let mut c = *b;
            let steps = c.show(Act::Butt);
            let mut aim = Aim { me, hit, ..Aim::default() };
            // 敵の番より前に起きることだけを見せる
            for s in steps.iter().take_while(|s| **s != Step::Enemies) {
                match *s {
                    Step::Fly(_, a, b) | Step::Slide(_, a, b) => aim.land.push((a, b)),
                    Step::Ko(_, c) => aim.ko.push(c),
                    _ => {}
                }
            }
            aim
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bot::*;

    fn settle(g: &mut Game) {
        for _ in 0..600 {
            g.step();
            if !g.busy() && g.stop <= 0.0 {
                return;
            }
        }
        panic!("動きが終わらない");
    }
    #[test]
    fn whole_runs_reach_the_end_and_the_picture_matches_the_board() {
        let (mut won, mut lost, mut healed) = (0, 0, 0);
        for seed in 1..=6 {
            let mut g = Game::new(seed);
            g.cmd(Cmd::Space);
            for _ in 0..4000 {
                match g.phase {
                    Phase::Board => {
                        let a = choose(&g.b, &PLAIN).0;
                        let (hp, kos) = (g.hp, g.b.kos);
                        g.cmd(Cmd::Act(a));
                        // 動きの最後の 1 コマ前まで見て、盤と同じ結果になるか
                        let mut seen = (g.hp, g.actors.len());
                        for _ in 0..600 {
                            if !g.busy() {
                                break;
                            }
                            g.step();
                            if g.busy() {
                                seen = (g.hp, g.actors.len());
                            }
                        }
                        assert!(!g.busy());
                        let heal = (g.b.kos - kos >= HEAL as u16) as u8;
                        healed += (g.b.hp > hp) as i32;
                        assert!(g.b.hp <= hp + heal, "3 匹以上まとめて倒したときだけ、1 つ増える");
                        assert!(seen.0 + heal >= g.b.hp && g.tiles == g.b.tiles && g.actors.len() == g.b.n);
                    }
                    Phase::Win => break,
                    Phase::Lose => {
                        lost += 1;
                        (0..60).for_each(|_| g.step());
                        g.cmd(Cmd::Space);
                        assert!(g.phase == Phase::Board && g.b.hp == g.b.max_hp);
                    }
                    _ => {
                        (0..40).for_each(|_| g.step());
                        g.cmd(Cmd::Space);
                    }
                }
            }
            won += (g.phase == Phase::Win) as i32;
        }
        assert!(won > 0 && lost > 0 && healed > 0, "勝ち {won} 負け {lost} 回復 {healed}");
    }
    #[test]
    fn the_story_leads_to_the_title_and_not_straight_into_a_game() {
        use crate::intro::Page;
        for c in [Cmd::Space, Cmd::New, Cmd::Act(Act::Dig)] {
            let mut g = Game::new(3);
            g.intro = Intro::opening();
            (0..90).for_each(|_| g.step());
            assert_eq!(g.intro.page(), Page::Story);
            g.cmd(c);
            assert_eq!((g.phase, g.intro.page(), g.demo), (Phase::Title, Page::Logo, false), "{c:?}");
            g.cmd(Cmd::Space);
            assert_eq!((g.phase, g.b.stage), (Phase::Board, 1));
        }
        // 放っておいても、タイトルへ進む
        let mut g = Game::new(3);
        g.intro = Intro::opening();
        (0..60 * 44).for_each(|_| g.step());
        assert_eq!(g.intro.page(), Page::Logo);
        for f in [Fx::Slam, Fx::Clang(V3::default())] {
            assert_eq!(g.fx.iter().filter(|x| **x == f).count(), 1, "{f:?}");
        }
    }
    /// 最後の面を越えたところ。
    fn cleared() -> Game {
        let mut g = Game::new(4);
        g.cmd(Cmd::Space);
        (g.b.stage, g.phase, g.t) = (STAGES, Phase::Clear, 1.0);
        (g.save, g.fx) = (None, vec![]);
        g.cmd(Cmd::Space);
        g
    }
    #[test]
    fn the_ending_plays_through_to_the_results_and_endless() {
        let mut g = cleared();
        // 途中で閉じても、最高点は残り、越えた面はやり直しにならない
        assert_eq!((g.phase, g.new_best, g.save.take()), (Phase::Ending, g.score() > 0, Some(None)));
        assert_eq!(g.best, g.score());
        let mut secs = 0.0;
        while g.phase == Phase::Ending {
            g.step();
            secs += DT;
        }
        assert!((28.0..35.0).contains(&secs), "{secs} 秒");
        assert_eq!(g.phase, Phase::Win);
        for f in [Fx::Slam, Fx::Twinkle, Fx::Home, Fx::Win] {
            assert_eq!(g.fx.iter().filter(|x| **x == f).count(), 1, "{f:?}");
        }
        (0..60).for_each(|_| g.step());
        g.cmd(Cmd::Space);
        while g.phase == Phase::Perk {
            (0..30).for_each(|_| g.step());
            g.cmd(Cmd::Space);
        }
        assert_eq!((g.phase, g.b.stage), (Phase::Board, STAGES + 1));
    }
    #[test]
    fn the_ending_is_skipped_only_by_two_presses() {
        let mut g = cleared();
        g.cmd(Cmd::Space);
        (0..60).for_each(|_| g.step());
        g.cmd(Cmd::Act(Act::Wait));
        g.cmd(Cmd::Space);
        assert_eq!(g.phase, Phase::Ending);
        // 間があけば、数え直す
        (0..180).for_each(|_| g.step());
        g.cmd(Cmd::Space);
        assert_eq!(g.phase, Phase::Ending);
        g.cmd(Cmd::Space);
        assert_eq!(g.phase, Phase::Win);
    }
    #[test]
    fn a_run_can_be_continued_later() {
        let mut g = Game::new(4);
        g.cmd(Cmd::Space);
        assert_eq!(g.save.take(), Some(None), "1 面目には、続きがない");
        while g.b.stage < 3 {
            match g.phase {
                Phase::Board => {
                    g.cmd(Cmd::Act(choose(&g.b, &PLAIN).0));
                    settle(&mut g);
                }
                _ => {
                    (0..60).for_each(|_| g.step());
                    g.cmd(Cmd::Space);
                }
            }
        }
        let line = g.save.take().flatten().unwrap();
        assert_eq!(Game::saved_stage(&line), Some(3));
        // タイトルへ戻っても、続きは残る。デモを見たあとも残る
        let mut t = Game::new(7);
        t.resume = Some(line.clone());
        t.cmd(Cmd::Act(Act::Dig));
        t.cmd(Cmd::Act(Act::Wait));
        t.cmd(Cmd::Space);
        t.cmd(Cmd::Restart);
        t.cmd(Cmd::Restart);
        assert_eq!((t.phase, t.resume.as_ref()), (Phase::Title, Some(&line)));
        t.cmd(Cmd::New);
        assert_eq!((t.b.stage, t.save.take()), (1, Some(None)));
        let mut h = Game::new(99);
        h.resume = Some(line);
        h.cmd(Cmd::Space);
        assert_eq!((h.b.stage, h.b.tiles, h.b.perks, h.b.hp, h.score()), (3, g.b.tiles, g.b.perks, g.b.hp, g.score()));
        // 壊れた記録なら、1 面目から始める
        let mut h = Game::new(99);
        h.resume = Some("5 2 x".into());
        h.cmd(Cmd::Space);
        assert_eq!((h.phase, h.b.stage), (Phase::Board, 1));
    }
    #[test]
    fn undo_goes_back_exactly_and_is_limited() {
        let mut g = Game::new(3);
        g.cmd(Cmd::Space);
        let first = g.b;
        for _ in 0..4 {
            g.cmd(Cmd::Act(choose(&g.b, &PLAIN).0));
            settle(&mut g);
        }
        for _ in 0..5 {
            g.cmd(Cmd::Undo);
        }
        assert_eq!(g.undos, 0);
        assert_eq!(g.history.len(), 2);
        assert_eq!((g.history[0].at, g.history[0].tiles), (first.at, first.tiles));
        assert_eq!((g.tiles, g.me), (g.b.tiles, spot(g.b.at)));
    }
    #[test]
    fn a_fatal_move_can_be_taken_back() {
        let mut g = Game::new(3);
        g.cmd(Cmd::Space);
        g.b.hp = 1;
        g.b.turn = g.b.dawn();
        g.history = vec![g.b];
        g.cmd(Cmd::Act(Act::Wait));
        settle(&mut g);
        assert_eq!(g.phase, Phase::Lose);
        g.cmd(Cmd::Undo);
        assert_eq!((g.phase, g.b.hp), (Phase::Board, 1));
    }
    #[test]
    fn demo_plays_by_itself_and_any_key_leaves_it() {
        let mut g = Game::new(3);
        g.best = 5;
        g.cmd(Cmd::Act(Act::Dig));
        assert!(g.demo && g.phase == Phase::Board);
        let (mut perks, mut ends, mut stages) = (0, 0, 0);
        let mut was = g.phase;
        for _ in 0..60 * 600 {
            g.step();
            if g.phase != was {
                was = g.phase;
                perks += (was == Phase::Perk) as i32;
                ends += matches!(was, Phase::Win | Phase::Lose) as i32;
            }
            stages = stages.max(g.b.stage);
        }
        assert!(perks > 5 && ends >= 0 && stages > 8 && g.demo && g.save.is_none(), "{perks} {ends} {stages}");
        assert_eq!(g.best, 5, "デモは最高点に数えない");
        g.cmd(Cmd::Act(Act::Wait));
        assert!(!g.demo && g.phase == Phase::Title && g.best == 5);
    }
    #[test]
    fn dawn_is_announced_and_named_as_the_cause() {
        let mut g = Game::new(3);
        g.cmd(Cmd::Space);
        g.b.n = 0;
        g.b.turn = g.b.dawn() - 9;
        g.b.next.0 = 20;
        g.history = vec![g.b];
        g.fx.clear();
        let mut seen = vec![];
        for _ in 0..10 {
            g.cmd(Cmd::Act(Act::Wait));
            settle(&mut g);
            seen.append(&mut g.fx);
        }
        assert_eq!(seen, [Fx::Soon(8), Fx::Soon(3), Fx::Soon(2), Fx::Soon(1), Fx::Soon(0), Fx::Dawn]);
    }
    #[test]
    fn keys_pressed_during_a_move_are_kept() {
        let mut g = Game::new(3);
        g.cmd(Cmd::Space);
        g.cmd(Cmd::Act(Act::Wait));
        g.cmd(Cmd::Act(Act::Wait));
        settle(&mut g);
        assert_eq!(g.b.turn, 2);
    }
}
