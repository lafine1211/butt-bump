//! 一手ごとに考えるゲームの規則。絵と音は持たない。
//!
//! 自分が 1 手動くと、敵も 1 手動く。敵の次の手は、先に決まっていて見える。
//! お尻の側からかまれても平気だが、食べる・進むのは顔の向く側だけ。

pub const N: usize = 7;
pub const CELLS: usize = N * N;
pub const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
pub const MAX_DOGS: usize = 12;
/// これだけ敵がいる間は、次の敵は来ない
const CROWD: usize = 7;
/// ここまで越えると、ひとまずの終わり。その先は、終わりなしで続く
pub const STAGES: u8 = 30;
/// 1 つの土地の面の数。最後の面に親分がいる
pub const LAND: u8 = 5;
/// 縄張りの印は、多くて 3 つ。すべてにフンを置くと、出口が開く
const MOST: usize = 3;
/// これだけ食べて出ると、能力を 2 つもらえる
pub const FEAST: u8 = 7;
/// 2 面目からの、夜の長さ
const LONG: u16 = 44;
/// おなかに入る量と、次の面へ持ち越せる量
pub const BELLY: u8 = 6;
pub const CARRY: u8 = 2;
/// ドンで突進できるマス数
pub const DASH: usize = 2;
/// 1 手で 2 匹以上倒すと、次の敵がこれだけ遅れる。3 匹以上なら、ハートも 1 つ戻る
pub const STALL: u8 = 2;
pub const HEAL: u8 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Ground,
    Grass,
    Rock,
    Water,
    Hole,
    Cube,
    Exit,
}
use Tile::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Go(u8),
    /// お尻でドン！
    Butt,
    /// 四角いフンを、お尻の側に置く。手数は使わない
    Cube,
    /// 足もとに巣穴を掘る。手数は使わない
    Dig,
    Wait,
}
pub const ACTS: [Act; 8] = [Act::Go(0), Act::Go(1), Act::Go(2), Act::Go(3), Act::Butt, Act::Cube, Act::Dig, Act::Wait];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// 1 手に 2 マス走る。弱い
    Fox,
    /// 1 手に 1 マス。2 回ぶつけないと倒れない
    Dingo,
    /// 上から、ねらったマスに落ちてくる。向きに関係なく痛い
    Eagle,
    /// 親分ディンゴ。3 回ぶつけないと倒れず、重くて 1 マス少なく飛ぶ
    Boss,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plan {
    None,
    /// この向きに 1 マス、続けて 2 マス目
    Move(u8, Option<u8>),
    Bite(u8),
    Swoop(u8),
}
#[derive(Clone, Copy, Debug)]
pub struct Dog {
    /// 画面で同じ敵を追うための番号
    pub id: u8,
    pub kind: Kind,
    pub hp: u8,
    pub at: u8,
    pub stun: u8,
    pub plan: Plan,
    /// 空にいる(ワシ)
    pub up: bool,
}

/// 面の合間に選ぶ能力。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Perk {
    /// ドンの飛距離 +1
    Far,
    /// ドンが直に 1 の痛手
    Hard,
    /// フンに要る草が 1 つ減る
    Cheap,
    /// フンが砕けると、まわりにも痛手
    Burst,
    /// 巣穴から飛び出す勢いが増す
    Pop,
    /// がんばり +1 と、全回復
    Heart,
    /// 岩をドンで飛ばせる
    Stone,
    /// 1 面で戻せる手数 +1
    Undo,
    /// 夜が 4 手長くなる
    Night,
    /// 突進が 1 マス長くなる
    Dash,
    /// ドンを当てた敵が、1 手長くしびれる
    Numb,
    /// フンの材料を 2 つ多く持ち越せる
    Lunch,
}
const KINDS: usize = 12;
pub const PERKS: [Perk; KINDS] = [Perk::Far, Perk::Hard, Perk::Cheap, Perk::Burst, Perk::Pop, Perk::Heart, Perk::Stone, Perk::Undo, Perk::Night, Perk::Dash, Perk::Numb, Perk::Lunch];
/// 重ねて持てる数
const LIMIT: [u8; KINDS] = [2, 2, 1, 2, 2, 5, 1, 2, 3, 1, 2, 2];

/// 1 手の間に起きたこと。画面が、この順に動かして見せる。
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    Face(u8),
    Walk(u8, u8),
    Eat(u8),
    Warp(u8, u8),
    Dash(u8, u8),
    /// 敵が飛ばされた: 番号、元、先
    Fly(u8, u8, u8),
    /// ぶつかった場所
    Crash(u8),
    Hurt(u8, u8),
    Ko(u8, u8),
    Put(u8),
    Slide(Tile, u8, u8),
    /// すべったものが消えた(川を埋めた、敵に当たった)
    Break(u8, bool),
    Dig(u8),
    /// ここから敵の番
    Enemies,
    DogWalk(u8, u8, u8),
    /// 敵がかむ: 番号、向き、どこをかんだか
    Bite(u8, u8, Bitten),
    Swoop(u8, u8, bool),
    Rise(u8),
    Dawn,
    Spawn(u8),
    /// 1 手でまとめて倒した数と、ハートが戻ったか
    Combo(u8, bool),
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bitten {
    Rump,
    Face,
    Dog,
    Air,
}
/// 記録。先読みの計算では使わない。
struct Log(Option<Vec<Step>>);
impl Log {
    fn put(&mut self, s: Step) {
        if let Some(v) = &mut self.0 {
            v.push(s);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum End {
    Playing,
    Out,
    Dead,
}

#[derive(Clone, Copy)]
pub struct Board {
    pub tiles: [Tile; CELLS],
    all_marks: [u8; MOST],
    /// 印の数
    pub need: usize,
    pub dogs: [Dog; MAX_DOGS],
    pub n: usize,
    pub at: u8,
    pub face: u8,
    pub hp: u8,
    pub max_hp: u8,
    pub perks: [u8; KINDS],
    /// 食べた数(出口と、ごほうび)と、おなかの中(フンの材料)
    pub eaten: u8,
    pub belly: u8,
    pub kos: u16,
    /// この面で、まとめて倒して得た得点
    pub bonus: u16,
    pub turn: u16,
    pub stage: u8,
    /// 次に現れる敵: 残りの手数、場所、種類
    pub next: (u8, u8, Kind),
    pub end: End,
    ids: u8,
    rng: u32,
}

fn rnd(r: &mut u32, n: usize) -> usize {
    *r ^= *r << 13;
    *r ^= *r >> 17;
    *r ^= *r << 5;
    ((*r >> 7) as usize) % n
}
pub fn shift(at: u8, d: u8) -> Option<u8> {
    let (x, y) = ((at as usize % N) as i32 + DIRS[d as usize].0, (at as usize / N) as i32 + DIRS[d as usize].1);
    (x >= 0 && y >= 0 && x < N as i32 && y < N as i32).then_some((y * N as i32 + x) as u8)
}
pub fn dist(a: u8, b: u8) -> i32 {
    let (a, b, n) = (a as i32, b as i32, N as i32);
    (a % n - b % n).abs() + (a / n - b / n).abs()
}

impl Board {
    pub fn new(seed: u32) -> Board {
        let dog = Dog { id: 0, kind: Kind::Fox, hp: 0, at: 0, stun: 0, plan: Plan::None, up: false };
        let mut b = Board {
            tiles: [Ground; CELLS], all_marks: [0; MOST], need: 2, dogs: [dog; MAX_DOGS], n: 0, at: 0, face: 0, hp: 3, max_hp: 3, perks: [0; KINDS], eaten: 0, belly: 0, kos: 0, bonus: 0,
            turn: 0, stage: 0, next: (9, 0, Kind::Fox), end: End::Playing, ids: 0, rng: seed.wrapping_mul(2654435761) | 1,
        };
        for _ in 0..5 {
            rnd(&mut b.rng, 2);
        }
        b.next_stage();
        b
    }
    /// 夜明けまでの手数。過ぎると、まぶしくて毎手がんばりが減る。
    pub fn dawn(&self) -> u16 {
        (if self.stage == 1 { 31 } else { LONG }) + 4 * self.has(Perk::Night) as u16
    }
    /// 次の敵が来るまでの手数。
    fn pace(&self) -> u8 {
        match self.stage {
            1 => 10, // 最初の面は、覚える時間をとる
            2 | 3 => 6,
            4..=10 => 5,
            _ => 4,
        }
    }
    /// 敵の始めの体力。奥の土地ほど、親分もディンゴも手ごわい。
    pub fn tough(&self, kind: Kind) -> u8 {
        let far = (self.stage.max(1) - 1) / LAND;
        match kind {
            Kind::Boss => 3 + (far / 2).min(3),
            Kind::Dingo => 2 + (far >= 6) as u8,
            _ => 1,
        }
    }
    /// 次のゲームの種。
    /// 次の面の配置を変える。
    pub fn shuffle(&mut self) {
        rnd(&mut self.rng, 2);
    }
    pub fn seed(&self) -> u32 {
        self.rng
    }
    pub fn has(&self, p: Perk) -> u8 {
        self.perks[p as usize]
    }
    pub fn gain(&mut self, p: Perk) {
        self.perks[p as usize] += 1;
        if p == Perk::Heart {
            self.max_hp += 1;
            self.hp = self.max_hp;
        }
    }
    /// たくさん食べて出たか。能力が 2 つになり、がんばりも全部戻る。
    pub fn feast(&self) -> bool {
        self.eaten >= FEAST
    }
    /// 面を越えたあとの休み。
    pub fn rest(&mut self) {
        self.hp = if self.feast() { self.max_hp } else { (self.hp + 1).min(self.max_hp) };
    }
    /// 面の終わりに示す 3 つ。
    pub fn offer(&mut self) -> Option<[Perk; 3]> {
        let mut all: Vec<Perk> = PERKS.into_iter().filter(|p| self.has(*p) < LIMIT[*p as usize]).collect();
        if all.len() < 3 {
            return None;
        }
        for i in 0..3 {
            let j = i + rnd(&mut self.rng, all.len() - i);
            all.swap(i, j);
        }
        Some([all[0], all[1], all[2]])
    }
    /// この面を越えて、いくつ能力をもらえるか。
    pub fn picks(&self) -> u8 {
        (self.stage <= 10) as u8 + self.feast() as u8 + self.stage.is_multiple_of(LAND) as u8
    }
    pub fn next_stage(&mut self) {
        self.stage = self.stage.saturating_add(1);
        self.need = if self.stage > LAND { 3 } else { 2 };
        (self.eaten, self.turn, self.bonus, self.end) = (0, 0, 0, End::Playing);
        self.belly = self.belly.min(CARRY + 2 * self.has(Perk::Lunch));
        loop {
            self.tiles = [Ground; CELLS];
            self.at = (N * (N - 1) + 1 + rnd(&mut self.rng, N - 2)) as u8;
            self.face = 0;
            let exit = 1 + rnd(&mut self.rng, N - 2);
            self.tiles[exit] = Exit;
            let (rock, water, grass) = [(4, 4, 11), (3, 7, 11), (7, 3, 13), (5, 4, 13), (6, 4, 11), (5, 6, 12)][self.land()];
            let mut put = |t: Tile, n: usize, rng: &mut u32| {
                let mut left = n;
                while left > 0 {
                    let c = rnd(rng, CELLS);
                    if self.tiles[c] == Ground && dist(c as u8, self.at) > 1 && dist(c as u8, exit as u8) > 1 {
                        self.tiles[c] = t;
                        left -= 1;
                    }
                }
            };
            let mut rng = self.rng;
            put(Hole, 1, &mut rng);
            put(Rock, rock, &mut rng);
            put(Water, water, &mut rng);
            put(Grass, grass, &mut rng);
            let mut m = 0;
            while m < self.need {
                let c = rnd(&mut rng, CELLS) as u8;
                let edge = [0, N - 1].contains(&(c as usize % N)) || [0, N - 1].contains(&(c as usize / N));
                // 出口のすぐ前には置かない。フンで入口がふさがって見える
                if self.tiles[c as usize] == Ground && !edge && dist(c, self.at) > 1 && dist(c, exit as u8) > 1 && self.all_marks[..m].iter().all(|o| dist(*o, c) > 2) {
                    self.all_marks[m] = c;
                    m += 1;
                } else if rnd(&mut rng, 200) == 0 {
                    break;
                }
            }
            self.rng = rng;
            if m < self.need {
                continue;
            }
            // 草にも印にも出口にも、巣穴や閉じた出口を通らずに歩いて行ける
            let d = self.on_foot();
            let all = (0..CELLS).all(|c| !(matches!(self.tiles[c], Grass | Exit) || self.marks().contains(&(c as u8))) || d[c] < 99);
            // 印を全部埋めても、行けた所にはまだ行ける
            let after = self.filled().on_foot();
            let open = (0..CELLS).all(|c| d[c] == 99 || after[c] < 99 || self.marks().contains(&(c as u8)));
            if all && open {
                break;
            }
        }
        self.n = 0;
        use Kind::*;
        // 土地の中で少しずつ手ごわくなり、最後に親分が出る。次の土地の始めは、ひと息つける
        let far = ((self.stage - 1) / LAND) as usize;
        let mut pack = match (self.stage, (self.stage - 1) % LAND) {
            (1 | 2, _) => vec![Fox],
            (3, _) => vec![Dingo, Fox, Fox],
            (4, _) => vec![Dingo, Fox, Eagle],
            (5, _) => vec![Boss, Fox],
            (_, 0) => vec![Dingo, Fox, Fox],
            (_, 1) => vec![Dingo, Dingo, Eagle],
            (_, 2) => vec![Dingo, Dingo, Fox, Fox],
            (_, 3) => vec![Dingo, Dingo, Fox, Eagle],
            _ => vec![Boss, Dingo, Fox],
        };
        // 土地を 1 つ進むごとに、1 匹ずつ増える
        pack.extend([Fox, Eagle, Dingo, Fox, Dingo].into_iter().take(far));
        let d = self.chase();
        for k in &pack {
            // 置ける所がなければ、その敵は出さない
            for _ in 0..2000 {
                let c = rnd(&mut self.rng, CELLS) as u8;
                if self.free(c) && dist(c, self.at) >= 4 && (*k == Eagle || d[c as usize] < 99) {
                    self.add(*k, c);
                    break;
                }
            }
        }
        self.call();
        self.think();
    }
    /// 今の面の印。
    pub fn marks(&self) -> &[u8] {
        &self.all_marks[..self.need]
    }
    /// 土地の種類。0 乾いた土地、1 川、2 岩山、3 雪の高原、4 焼けた森、5 月夜の荒れ地
    pub fn land(&self) -> usize {
        ((self.stage.max(1) - 1) / LAND % 6) as usize
    }
    /// 面と面のあいだの様子を、1 行の文にする。
    pub fn pack(&self) -> String {
        let p = self.perks.map(|p| p.to_string()).join(" ");
        format!("{} {} {} {} {} {} {p}", self.stage, self.hp, self.max_hp, self.belly, self.kos, self.rng)
    }
    /// `pack` の文から戻して、次の面を始める。
    /// 前の面を終えた様子と、始まった面を返す。
    pub fn unpack(s: &str) -> Option<(Board, Board)> {
        let n: Vec<u32> = s.split_whitespace().map(|x| x.parse().ok()).collect::<Option<_>>()?;
        if n.len() != 6 + KINDS || n[0] > 200 || n[1] == 0 || n[1] > n[2] || n[2] > 60 || n[5] == 0 || n[6..].iter().any(|p| *p > 60) {
            return None;
        }
        let mut b = Board::new(1);
        (b.stage, b.hp, b.max_hp, b.belly, b.kos, b.rng) = (n[0] as u8, n[1] as u8, n[2] as u8, n[3].min(BELLY as u32) as u8, n[4] as u16, n[5]);
        (0..KINDS).for_each(|i| b.perks[i] = (n[6 + i] as u8).min(LIMIT[i]));
        let before = b;
        b.next_stage();
        Some((before, b))
    }
    fn add(&mut self, kind: Kind, at: u8) {
        if self.n < MAX_DOGS {
            self.dogs[self.n] = Dog { id: self.ids, kind, hp: self.tough(kind), at, stun: 0, plan: Plan::None, up: kind == Kind::Eagle };
            self.n += 1;
            self.ids = self.ids.wrapping_add(1);
        }
    }
    /// 次に来る敵を決めて、知らせる。
    fn call(&mut self) {
        let wait = self.pace();
        let roll = rnd(&mut self.rng, 6);
        let kind = match (self.stage, roll) {
            (..=3, _) if roll + (self.stage as usize) < 5 => Kind::Fox,
            (..=3, _) => Kind::Dingo,
            (_, 0 | 1) => Kind::Fox,
            (_, 2 | 3) => Kind::Dingo,
            _ => Kind::Eagle,
        };
        // 川や岩に囲まれて出てこられない所は避ける。自分が囲まれているときは、どこでもよい
        let d = self.chase();
        let mut tries = 0;
        // 2 面目は、始めにキツネだけ。ディンゴは 12 手目に、予告してから来る
        let (wait, kind) = if self.stage == 2 && self.turn == 0 { (12, Kind::Dingo) } else { (wait, kind) };
        let edge = loop {
            let c = rnd(&mut self.rng, CELLS);
            let (x, y) = (c % N, c / N);
            tries += 1;
            if (x == 0 || y == 0 || x == N - 1 || y == N - 1) && !matches!(self.tiles[c], Rock | Water) && (d[c] < 99 || kind == Kind::Eagle || tries > 500) {
                break c as u8;
            }
        };
        self.next = (wait, edge, kind);
        self.dodge();
    }
    /// 朝になる手と、敵の登場が重ならないようにする。
    fn dodge(&mut self) {
        if self.turn + self.next.0 as u16 == self.dawn() {
            self.next.0 += 1;
        }
    }
    /// 1 手でまとめて倒したごほうび。
    pub fn prize(n: u16) -> u16 {
        match n {
            0 | 1 => 0,
            2 => 60,
            _ => 150,
        }
    }
    /// 地面にいる敵。
    pub fn dog_at(&self, c: u8) -> Option<usize> {
        (0..self.n).find(|i| self.dogs[*i].at == c && !self.dogs[*i].up)
    }
    /// 敵が入れるマスか。
    fn free(&self, c: u8) -> bool {
        matches!(self.tiles[c as usize], Ground | Grass | Exit) && c != self.at && self.dog_at(c).is_none()
    }
    pub fn open(&self) -> bool {
        self.marked() == self.need
    }
    /// フンを置いた印の数。
    pub fn marked(&self) -> usize {
        self.marks().iter().filter(|m| self.tiles[**m as usize] == Cube).count()
    }
    /// 印に置いたフンは、もう動かない。
    fn loose(&self, c: u8) -> bool {
        match self.tiles[c as usize] {
            Cube => !self.marks().contains(&c),
            Rock => self.has(Perk::Stone) > 0,
            _ => false,
        }
    }
    /// 歩く距離(敵は数えない)。
    pub fn walk(&self, from: u8) -> [u8; CELLS] {
        self.reach(from, true, false)
    }
    /// すべての印にフンを置いた様子。
    fn filled(&self) -> Board {
        let mut b = *self;
        self.marks().iter().for_each(|m| b.tiles[*m as usize] = Cube);
        b
    }
    /// 敵が自分の所まで歩く距離。敵は巣穴に入れない。来られない所は 99。
    pub fn chase(&self) -> [u8; CELLS] {
        self.reach(self.at, false, true)
    }
    /// 自分が、巣穴を使わずに歩く距離。出口は、着くことはできても通り抜けられない。
    fn on_foot(&self) -> [u8; CELLS] {
        self.reach(self.at, false, false)
    }
    fn reach(&self, from: u8, holes: bool, exit: bool) -> [u8; CELLS] {
        let mut d = [99u8; CELLS];
        let mut q = [0u8; CELLS];
        let (mut a, mut b) = (0, 1);
        q[0] = from;
        d[from as usize] = 0;
        while a < b {
            let c = q[a];
            a += 1;
            if !exit && self.tiles[c as usize] == Exit {
                continue;
            }
            for k in 0..4 {
                if let Some(t) = shift(c, k) {
                    if d[t as usize] == 99 && !matches!(self.tiles[t as usize], Rock | Water | Cube) && (holes || self.tiles[t as usize] != Hole) {
                        d[t as usize] = d[c as usize] + 1;
                        q[b] = t;
                        b += 1;
                    }
                }
            }
        }
        d
    }
    pub fn cube_cost(&self) -> u8 {
        2u8.saturating_sub(self.has(Perk::Cheap)).max(1)
    }
    pub fn rear(&self) -> u8 {
        (self.face + 2) % 4
    }
    pub fn legal(&self, a: Act) -> bool {
        match a {
            Act::Go(d) => {
                let Some(t) = shift(self.at, d) else { return false };
                // 進めない向きには、体の向きだけ変えられる
                self.can_step(t) || d != self.face
            }
            Act::Butt => self.target().is_some(),
            Act::Cube => self.belly >= self.cube_cost() && shift(self.at, self.rear()).is_some_and(|t| self.free(t) && self.tiles[t as usize] != Exit),
            Act::Dig => self.tiles[self.at as usize] == Ground && !self.marks().contains(&self.at) && self.tiles.iter().filter(|t| **t == Hole).count() < 2,
            Act::Wait => true,
        }
    }
    /// ドンで当たるもの。お尻の側へ 2 マスまで突進できる。(止まる場所、当たる場所)
    pub fn target(&self) -> Option<(u8, u8)> {
        let (mut me, r) = (self.at, self.rear());
        for _ in 0..=DASH + self.has(Perk::Dash) as usize {
            let t = shift(me, r)?;
            let what = self.tiles[t as usize];
            if self.dog_at(t).is_some() || self.loose(t) {
                return Some((me, t));
            }
            if !matches!(what, Ground | Grass) {
                return None;
            }
            me = t;
        }
        None
    }
    fn can_step(&self, t: u8) -> bool {
        self.dog_at(t).is_none()
            && match self.tiles[t as usize] {
                Rock | Water | Cube => false,
                Exit => self.open(),
                _ => true,
            }
    }

    pub fn play(&mut self, a: Act) {
        self.act(a, &mut Log(None));
    }
    /// 1 手進めて、起きたことを返す。
    pub fn show(&mut self, a: Act) -> Vec<Step> {
        let mut log = Log(Some(vec![]));
        self.act(a, &mut log);
        log.0.unwrap_or_default()
    }
    fn act(&mut self, a: Act, log: &mut Log) {
        let kos = self.kos;
        match a {
            Act::Go(d) => {
                self.face = d;
                log.put(Step::Face(d));
                if let Some(t) = shift(self.at, d).filter(|t| self.can_step(*t)) {
                    log.put(Step::Walk(self.at, t));
                    self.at = t;
                    match self.tiles[t as usize] {
                        Grass => {
                            self.tiles[t as usize] = Ground;
                            self.eaten += 1;
                            self.belly = (self.belly + 1).min(BELLY);
                            log.put(Step::Eat(t));
                        }
                        Exit => {
                            self.end = End::Out;
                            return;
                        }
                        // もう 1 つの穴から出る。先に敵がいれば出られない
                        Hole => {
                            if let Some(o) = (0..CELLS as u8).find(|c| *c != t && self.tiles[*c as usize] == Hole) {
                                if self.dog_at(o).is_none() {
                                    self.at = o;
                                    log.put(Step::Warp(t, o));
                                    // 飛び出した勢いで、まわりの敵をはじく
                                    for k in 0..4 {
                                        if let Some(c) = shift(o, k).filter(|c| self.dog_at(*c).is_some()) {
                                            self.launch(c, k, 1 + self.has(Perk::Pop) as i32, self.has(Perk::Pop), log);
                                        }
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            Act::Butt => {
                if let Some((me, t)) = self.target() {
                    log.put(Step::Dash(self.at, me));
                    self.at = me;
                    let struck = self.dog_at(t).map(|i| self.dogs[i].id);
                    // 雪の上では、よくすべって 1 マス遠くへ飛ぶ
                    self.launch(t, self.rear(), 2 + self.has(Perk::Far) as i32 + (self.land() == 3) as i32, self.has(Perk::Hard), log);
                    if let Some(i) = struck.and_then(|id| (0..self.n).find(|i| self.dogs[*i].id == id)) {
                        self.dogs[i].stun += self.has(Perk::Numb);
                    }
                }
            }
            Act::Cube => {
                self.belly -= self.cube_cost();
                let c = shift(self.at, self.rear()).unwrap();
                self.tiles[c as usize] = Cube;
                log.put(Step::Put(c));
                return;
            }
            Act::Dig => {
                self.tiles[self.at as usize] = Hole;
                log.put(Step::Dig(self.at));
                return;
            }
            Act::Wait => {}
        }
        self.sweep(log);
        log.put(Step::Enemies);
        self.enemies(log);
        self.sweep(log);
        let many = self.kos - kos;
        if many >= 2 && self.hp > 0 {
            let heal = many >= HEAL as u16 && self.hp < self.max_hp;
            self.hp += heal as u8;
            self.bonus += Board::prize(many);
            self.next.0 = self.next.0.saturating_add(STALL);
            log.put(Step::Combo(many as u8, heal));
        }
        if self.turn >= self.dawn() {
            log.put(Step::Dawn);
            self.hp = self.hp.saturating_sub(1);
        }
        if self.hp == 0 {
            self.end = End::Dead;
            return;
        }
        self.turn += 1;
        self.next.0 -= 1;
        if self.next.0 == 0 {
            let (_, c, k) = self.next;
            // 知らせたあとに道がふさがれたら、現れない
            if self.n < CROWD && (k == Kind::Eagle || (self.free(c) && self.chase()[c as usize] < 99)) {
                self.add(k, c);
                log.put(Step::Spawn(c));
            }
            self.call();
        }
        self.dodge();
        self.think();
    }

    fn hurt(&mut self, i: usize, n: u8, log: &mut Log) {
        if n > 0 {
            self.dogs[i].hp = self.dogs[i].hp.saturating_sub(n);
            log.put(Step::Hurt(self.dogs[i].id, self.dogs[i].hp));
        }
    }
    /// マス `c` にあるものを、`d` の向きへ `power` マス飛ばす。
    fn launch(&mut self, c: u8, d: u8, power: i32, extra: u8, log: &mut Log) {
        if let Some(i) = self.dog_at(c).filter(|i| self.dogs[*i].hp > 0) {
            self.hurt(i, extra, log);
            self.dogs[i].stun = self.dogs[i].stun.max(1);
            self.push(i, d, power, log);
        } else if self.loose(c) {
            // 四角いので、ぶつかるまですべる
            let what = self.tiles[c as usize];
            self.tiles[c as usize] = Ground;
            let mut p = c;
            while let Some(t) = shift(p, d) {
                if let Some(i) = self.dog_at(t) {
                    log.put(Step::Slide(what, c, p));
                    log.put(Step::Break(t, false));
                    self.hurt(i, 1, log);
                    self.dogs[i].stun = self.dogs[i].stun.max(1);
                    self.push(i, d, 1, log);
                    if self.has(Perk::Burst) > 0 {
                        for k in 0..4 {
                            if let Some(j) = shift(t, k).and_then(|q| self.dog_at(q)) {
                                self.hurt(j, self.has(Perk::Burst), log);
                            }
                        }
                    }
                    return;
                }
                match self.tiles[t as usize] {
                    Water => {
                        // 川にはまって、足場になる
                        self.tiles[t as usize] = Ground;
                        log.put(Step::Slide(what, c, t));
                        log.put(Step::Break(t, true));
                        return;
                    }
                    Rock | Cube | Exit | Hole => break,
                    _ => p = t,
                }
                // 印にはまると止まる
                if what == Cube && self.marks().contains(&p) {
                    break;
                }
            }
            log.put(Step::Slide(what, c, p));
            if self.tiles[p as usize] == Ground || self.tiles[p as usize] == Grass {
                self.tiles[p as usize] = what;
            }
        }
    }
    fn push(&mut self, i: usize, d: u8, power: i32, log: &mut Log) {
        let (id, from) = (self.dogs[i].id, self.dogs[i].at);
        let power = if self.dogs[i].kind == Kind::Boss { (power - 1).max(1) } else { power };
        for left in (0..power).rev() {
            let here = self.dogs[i].at;
            let t = shift(here, d);
            let wall = t.is_none_or(|t| t == self.at || matches!(self.tiles[t as usize], Rock | Cube));
            let other = t.and_then(|t| self.dog_at(t));
            if wall || other.is_some() {
                log.put(Step::Fly(id, from, here));
                log.put(Step::Crash(t.unwrap_or(here)));
                self.hurt(i, 1, log);
                if let Some(j) = other {
                    // 玉突き。残りの勢いを渡す
                    self.hurt(j, 1, log);
                    self.dogs[j].stun = self.dogs[j].stun.max(1);
                    self.push(j, d, left.max(1), log);
                }
                return;
            }
            let t = t.unwrap();
            self.dogs[i].at = t;
            if matches!(self.tiles[t as usize], Water | Hole) {
                self.dogs[i].hp = 0;
                break;
            }
        }
        log.put(Step::Fly(id, from, self.dogs[i].at));
    }
    fn sweep(&mut self, log: &mut Log) {
        let mut k = 0;
        for i in 0..self.n {
            if self.dogs[i].hp > 0 {
                self.dogs[k] = self.dogs[i];
                k += 1;
            } else {
                self.kos += 1;
                self.belly = (self.belly + 1).min(BELLY);
                log.put(Step::Ko(self.dogs[i].id, self.dogs[i].at));
            }
        }
        self.n = k;
    }

    /// 先に見せておいた手を、そのとおりに行う。
    fn enemies(&mut self, log: &mut Log) {
        for i in 0..self.n {
            let g = self.dogs[i];
            if g.hp == 0 {
                continue;
            }
            if g.stun > 0 {
                self.dogs[i].stun -= 1;
                continue;
            }
            match g.plan {
                Plan::None => {
                    if g.kind == Kind::Eagle {
                        self.dogs[i].up = true;
                        log.put(Step::Rise(g.id));
                    }
                }
                Plan::Move(a, b) => {
                    for d in [Some(a), b].into_iter().flatten() {
                        match shift(self.dogs[i].at, d).filter(|t| self.free(*t)) {
                            Some(t) => {
                                log.put(Step::DogWalk(g.id, self.dogs[i].at, t));
                                self.dogs[i].at = t;
                            }
                            None => break,
                        }
                    }
                }
                Plan::Bite(d) => {
                    let Some(t) = shift(g.at, d) else { continue };
                    if t == self.at {
                        if (d + 2) % 4 == self.rear() {
                            // お尻は硬い。かんだほうがしびれる
                            log.put(Step::Bite(g.id, d, Bitten::Rump));
                            self.dogs[i].stun = 1;
                        } else {
                            log.put(Step::Bite(g.id, d, Bitten::Face));
                            self.hp = self.hp.saturating_sub(1);
                        }
                    } else if let Some(j) = self.dog_at(t) {
                        log.put(Step::Bite(g.id, d, Bitten::Dog));
                        self.hurt(j, 1, log);
                    } else {
                        log.put(Step::Bite(g.id, d, Bitten::Air));
                    }
                }
                Plan::Swoop(c) => {
                    log.put(Step::Swoop(g.id, c, c == self.at));
                    if c == self.at {
                        self.hp = self.hp.saturating_sub(1);
                    } else if let Some(j) = self.dog_at(c) {
                        self.hurt(j, 1, log);
                    } else if self.free(c) {
                        // 外すと、地面に降りて 1 手すきができる
                        (self.dogs[i].up, self.dogs[i].at) = (false, c);
                    }
                }
            }
        }
    }
    /// 次の手を決める。
    fn think(&mut self) {
        let d = self.chase();
        for i in 0..self.n {
            let g = self.dogs[i];
            self.dogs[i].plan = if g.stun > 0 {
                Plan::None
            } else if g.kind == Kind::Eagle {
                if g.up { Plan::Swoop(self.at) } else { Plan::None }
            } else if let Some(k) = (0..4).find(|k| shift(g.at, *k) == Some(self.at)) {
                Plan::Bite(k)
            } else {
                let step = |from: u8| {
                    (0..4u8)
                        .filter_map(|k| shift(from, k).map(|t| (k, t)))
                        .filter(|(_, t)| self.free(*t) && d[*t as usize] < d[from as usize].max(1))
                        .min_by_key(|(_, t)| d[*t as usize])
                };
                match step(g.at) {
                    Some((a, t)) => Plan::Move(a, if g.kind == Kind::Fox && d[t as usize] > 1 { step(t).map(|s| s.0) } else { None }),
                    None => Plan::None,
                }
            };
        }
    }
}

/// 絵から盤を作る。@ 自分(上向き)、f キツネ、d ディンゴ、# 岩、~ 川、o 穴、" 草、X フン、+ 印、E 出口
pub fn map(rows: [&str; 7]) -> Board {
    let mut b = Board::new(1);
    (b.n, b.tiles, b.next.0, b.face) = (0, [Ground; CELLS], 99, 0);
    let mut m = 0;
    for (c, ch) in rows.concat().chars().enumerate() {
        match ch {
            '@' => b.at = c as u8,
            'f' => b.add(Kind::Fox, c as u8),
            'd' => b.add(Kind::Dingo, c as u8),
            '#' => b.tiles[c] = Rock,
            '~' => b.tiles[c] = Water,
            'o' => b.tiles[c] = Hole,
            '"' => b.tiles[c] = Grass,
            'X' => b.tiles[c] = Cube,
            'E' => b.tiles[c] = Exit,
            '+' => {
                b.all_marks[m] = c as u8;
                m += 1;
            }
            _ => {}
        }
    }
    b.think();
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    const E: &str = ".......";

    #[test]
    fn rump_is_hard_and_face_is_soft() {
        // 上を向いていて、下からかまれる: 平気で、相手がしびれる
        let mut b = map([E, E, E, "...@...", "...d...", E, "+.....+"]);
        assert_eq!(b.dogs[0].plan, Plan::Bite(0));
        b.play(Act::Wait);
        assert_eq!((b.hp, b.dogs[0].plan), (3, Plan::None));
        // 上からかまれる: 痛い
        let mut b = map([E, E, "...d...", "...@...", E, E, "+.....+"]);
        b.play(Act::Wait);
        assert_eq!(b.hp, 2);
    }
    #[test]
    fn butt_dashes_and_knocks_into_water_and_other_dogs() {
        // 2 マス離れた相手に突進し、川へ落とす
        let mut b = map([E, "...@...", E, "...f...", "...~...", E, "+.....+"]);
        b.play(Act::Butt);
        assert_eq!((b.n, b.kos, b.at), (0, 1, 2 * 7 + 3));
        // 玉突き: 両方に痛手
        let mut b = map([E, "...@...", "...d...", "...d...", E, E, "+.....+"]);
        b.play(Act::Butt);
        assert!(b.n == 2 && b.dogs[..2].iter().all(|d| d.hp == 1));
    }
    #[test]
    fn dogs_bite_each_other_when_you_step_away() {
        let mut b = map([E, E, "...f...", "...@...", "...f...", E, "+.....+"]);
        b.play(Act::Go(1));
        assert_eq!((b.n, b.hp), (2, 3));
        // 自分のいた所に別の敵が入っていれば、そこをかむ
        let mut b = map([E, E, "...f...", "..d@...", E, E, "+.....+"]);
        b.dogs[1].plan = Plan::Move(1, None);
        b.dogs.swap(0, 1);
        b.play(Act::Go(1));
        assert_eq!(b.dogs[..b.n].iter().find(|d| d.kind == Kind::Dingo).unwrap().hp, 1);
    }
    #[test]
    fn cubes_cost_no_turn_fill_marks_and_open_the_exit() {
        let mut b = map(["...E...", "...@...", "...+...", "...+...", E, E, E]);
        b.belly = 4;
        b.play(Act::Cube);
        assert_eq!((b.turn, b.marked(), b.open()), (0, 1, false));
        assert!(!b.legal(Act::Butt), "印のフンは動かない");
        b.tiles[3 * 7 + 3] = Cube;
        b.play(Act::Go(0));
        assert_eq!(b.end, End::Out);
        // 飛ばしたフンは、印にはまる
        let mut b = map([E, "...@...", "...X...", E, "...+...", E, "+......"]);
        b.play(Act::Butt);
        assert_eq!(b.marked(), 1);
    }
    #[test]
    fn burrows_link_and_dawn_hurts() {
        let mut b = map(["o......", E, E, "...o...", "...@...", E, "+.....+"]);
        b.play(Act::Go(0));
        assert_eq!(b.at, 0);
        b.turn = b.dawn();
        b.play(Act::Wait);
        assert_eq!(b.hp, 2);
    }
    #[test]
    fn every_lost_heart_was_shown_beforehand() {
        let (mut bites, mut swoops, mut dawns, mut late) = (0, 0, 0, 0);
        for seed in 1..2400 {
            let mut b = Board::new(seed);
            let mut r = seed;
            (0..seed % 33).for_each(|_| b.next_stage());
            b.hp = 9;
            while b.end == End::Playing && b.turn < b.dawn() + 6 {
                let ok: Vec<Act> = ACTS.into_iter().filter(|a| b.legal(*a)).collect();
                let was = b;
                let steps = b.show(ok[rnd(&mut r, ok.len())]);
                let plan = |id: u8| was.dogs[..was.n].iter().find(|d| d.id == id).unwrap().plan;
                let (mut lost, mut heal) = (0, 0);
                for s in steps {
                    match s {
                        Step::Bite(id, d, Bitten::Face) => {
                            assert_eq!(plan(id), Plan::Bite(d));
                            (lost, bites) = (lost + 1, bites + 1);
                        }
                        Step::Swoop(id, c, true) => {
                            assert_eq!(plan(id), Plan::Swoop(c));
                            (lost, swoops) = (lost + 1, swoops + 1);
                        }
                        Step::Dawn => {
                            assert!(was.turn >= was.dawn());
                            (lost, dawns) = (lost + 1, dawns + 1);
                        }
                        Step::Combo(n, true) => {
                            assert!(n >= HEAL && was.hp - lost.min(was.hp) < was.max_hp && heal == 0);
                            heal = 1;
                        }
                        Step::Spawn(_) if was.turn + 1 == was.dawn() => late += 1,
                        _ => {}
                    }
                }
                assert_eq!(b.hp, (was.hp + heal).saturating_sub(lost), "理由のない痛手 {seed}");
            }
        }
        println!("前と横 {bites} ワシ {swoops} 朝 {dawns} / 朝になる手に現れた敵 {late}");
        assert!(bites > 0 && swoops > 0 && dawns > 0);
        assert_eq!(late, 0, "朝と敵の登場は重ならない");
    }
    #[test]
    fn foes_never_appear_where_they_cannot_reach_you() {
        let (mut first, mut later, mut bad) = (0, 0, 0);
        for seed in 1..2400 {
            let mut b = Board::new(seed);
            let mut r = seed;
            (0..seed % 33).for_each(|_| b.next_stage());
            b.hp = 9;
            let d = b.chase();
            for g in b.dogs[..b.n].iter().filter(|g| g.kind != Kind::Eagle) {
                first += 1;
                bad += (d[g.at as usize] == 99) as i32;
            }
            while b.end == End::Playing && b.turn < b.dawn() {
                let ok: Vec<Act> = ACTS.into_iter().filter(|a| b.legal(*a)).collect();
                for s in b.show(ok[rnd(&mut r, ok.len())]) {
                    if let Step::Spawn(c) = s {
                        // 現れた敵は、いちばん後ろに入る
                        if b.n > 0 && b.dogs[b.n - 1].at == c && b.dogs[b.n - 1].kind != Kind::Eagle {
                            later += 1;
                            bad += (b.chase()[c as usize] == 99) as i32;
                        }
                    }
                }
            }
        }
        println!("始めから {first} あとから {later} 来られない {bad}");
        assert_eq!(bad, 0);
    }
    #[test]
    fn filling_the_marks_never_shuts_the_exit() {
        let (mut stages, mut front, mut shut) = (0, 0, 0);
        for seed in 1..500 {
            let mut b = Board::new(seed);
            for _ in 0..STAGES + 3 {
                let exit = b.tiles.iter().position(|t| *t == Exit).unwrap() as u8;
                stages += 1;
                front += b.marks().iter().any(|m| dist(*m, exit) == 1) as i32;
                shut += (b.filled().chase()[exit as usize] == 99) as i32;
                b.next_stage();
            }
        }
        println!("面 {stages} 出口の前に印 {front} 出口に行けなくなる {shut}");
        assert_eq!((front, shut), (0, 0));
    }
    #[test]
    fn stage_two_starts_with_a_fox_and_the_dingo_comes_later() {
        for seed in 1..300 {
            let mut b = Board::new(seed);
            b.next_stage();
            assert!(b.n == 1 && b.dogs[0].kind == Kind::Fox && (b.next.0, b.next.2) == (12, Kind::Dingo));
        }
    }
    #[test]
    fn a_saved_run_comes_back_the_same() {
        let mut b = Board::new(9);
        (0..5).for_each(|_| b.next_stage());
        (b.hp, b.belly, b.kos) = (2, 2, 40);
        b.gain(Perk::Far);
        let line = b.pack();
        let (_, c) = Board::unpack(&line).unwrap();
        b.next_stage();
        assert_eq!((c.stage, c.tiles, c.marks(), c.hp, c.kos, c.perks, c.n), (7, b.tiles, b.marks(), 2, 40, b.perks, b.n));
        for bad in ["", "1 2", "1 0 3 0 0 5 0 0 0 0 0 0 0 0 0 0 0 0", "x 1 3 0 0 5 0 0 0 0 0 0 0 0 0 0 0 0"] {
            assert!(Board::unpack(bad).is_none());
        }
    }
    #[test]
    fn the_boss_is_heavy_and_takes_three_hits() {
        let mut b = map([E, "...@...", "...f...", E, E, E, "+.....+"]);
        (b.dogs[0].kind, b.dogs[0].hp) = (Kind::Boss, 3);
        b.play(Act::Butt);
        assert_eq!((b.dogs[0].at, b.dogs[0].hp), (3 * 7 + 3, 3));
        let mut b = map([E, "...@...", "...f...", "...#...", E, E, "+.....+"]);
        (b.dogs[0].kind, b.dogs[0].hp) = (Kind::Boss, 3);
        b.play(Act::Butt);
        assert_eq!((b.n, b.dogs[0].hp), (1, 2));
    }
    #[test]
    fn beating_two_or_three_at_once_is_rewarded() {
        // 玉突きで、前の敵が岩に当たって 2 匹とも倒れる
        let mut b = map([E, "...@...", "...f...", "...f...", "...#...", E, "+.....+"]);
        (b.hp, b.next) = (2, (5, 0, Kind::Fox));
        b.play(Act::Butt);
        assert_eq!((b.n, b.kos, b.bonus, b.hp, b.next.0), (0, 2, 60, 2, 4 + STALL));
        // 飛び出した巣穴のまわりの 3 匹を、川へ落とす
        let mut b = map([".~.....", ".f.....", "fof~...", "~......", "..@....", "..o....", "+.....+"]);
        b.tiles[2 * 7 + 3] = Water;
        b.tiles[3 * 7] = Ground;
        (b.hp, b.next) = (2, (5, 0, Kind::Fox));
        b.play(Act::Go(2));
        assert_eq!((b.kos, b.bonus, b.hp, b.next.0), (3, 150, 3, 4 + STALL), "{:?}", &b.dogs[..b.n]);
        // 1 匹ずつなら、ごほうびはない
        let mut b = map([E, "...@...", "...f...", "...#...", E, E, "+.....+"]);
        b.play(Act::Butt);
        assert_eq!((b.kos, b.bonus), (1, 0));
        assert_eq!((Board::prize(1), Board::prize(2), Board::prize(3), Board::prize(5)), (0, 60, 150, 150));
    }
    #[test]
    fn deeper_lands_bring_more_foes_and_never_a_longer_night() {
        let mut b = Board::new(3);
        let mut seen = vec![];
        for _ in 0..STAGES {
            seen.push((b.n, b.need, b.pace(), b.dawn()));
            b.next_stage();
        }
        for (i, w) in seen.windows(LAND as usize + 1).enumerate().skip(1) {
            let (a, z) = (w[0], w[LAND as usize]);
            assert!(z.0 > a.0 && z.1 >= a.1 && z.2 <= a.2 && z.3 <= a.3, "{} 面目と 5 つ先 {a:?} {z:?}", i + 1);
        }
    }
    #[test]
    fn random_play_keeps_the_board_sound() {
        for seed in 1..800 {
            let mut b = Board::new(seed);
            (0..seed % 33).for_each(|_| b.next_stage());
            let mut r = seed;
            while b.end == End::Playing && b.turn < 60 {
                let ok: Vec<Act> = ACTS.into_iter().filter(|a| b.legal(*a)).collect();
                b.play(ok[rnd(&mut r, ok.len())]);
                for i in 0..b.n {
                    let d = b.dogs[i];
                    assert!(d.hp > 0 && (d.up || (d.at != b.at && !matches!(b.tiles[d.at as usize], Rock | Water | Cube | Hole) && b.dog_at(d.at) == Some(i))), "{seed} {d:?}");
                }
            }
        }
    }
    /// 歩いて届くマス。閉じた出口は通れず、巣穴にも入らない。規則の側の計算は使わずに確かめる。
    fn on_foot(b: &Board, blocked: &[u8]) -> Vec<bool> {
        let mut seen = vec![false; CELLS];
        let mut todo = vec![b.at];
        while let Some(c) = todo.pop() {
            if !std::mem::replace(&mut seen[c as usize], true) && b.tiles[c as usize] != Exit {
                todo.extend((0..4).filter_map(|k| shift(c, k)).filter(|t| !matches!(b.tiles[*t as usize], Rock | Water | Cube | Hole) && !blocked.contains(t)));
            }
        }
        seen
    }
    #[test]
    fn every_mark_and_grass_is_reachable_while_the_exit_is_closed() {
        let (mut all, mut bad) = (0, vec![]);
        for seed in 0..400 {
            let mut b = Board::new(seed);
            for _ in 0..36 {
                let now = on_foot(&b, &[]);
                let after = on_foot(&b, b.marks());
                let near = b.marks().iter().all(|m| now[*m as usize]) && (0..CELLS).all(|c| b.tiles[c] != Grass || now[c]);
                let out = (0..CELLS).all(|c| !now[c] || after[c] || b.marks().contains(&(c as u8))) && (0..CELLS).any(|c| b.tiles[c] == Exit && after[c]);
                all += 1;
                if !near || !out {
                    bad.push((seed, b.stage));
                }
                b.next_stage();
            }
        }
        assert!(bad.is_empty(), "{all} 面のうち {} 面: {:?}", bad.len(), &bad[..bad.len().min(8)]);
    }
}
