//! タイトル画面で順に見せる、タイトル、登場する動物、遊び方、物語。
use crate::board::*;
use crate::lang::l;
use crate::play::{Fx, Game, DT};
use crate::story;

/// 動物の紹介の数と、遊び方の数
pub const CAST: usize = 5;
pub const RULES: usize = 5;
const PAGES: usize = 1 + CAST + RULES + 1;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Logo,
    /// ウォンバット(None)と敵
    Cast(usize, Option<Kind>),
    Rule(usize),
    Story,
}

#[derive(Default)]
pub struct Intro {
    page: usize,
    pub t: f32,
    lesson: Option<Lesson>,
}
/// 実際の盤で、決めた手を順に打って見せる。
struct Lesson {
    g: Box<Game>,
    at: usize,
    /// 次の手までの秒数
    left: f32,
    said: usize,
}
/// (手の前に見せる説明の番号、待つ秒数、手)
type Script = &'static [(usize, f32, Act)];

const E: &str = ".......";
fn lesson(k: usize) -> (Board, Script) {
    use Act::*;
    let (rows, script): ([&str; 7], Script) = match k {
        0 => (
            ["...E...", ".#.....", "...+..~", "..#\"...", "...\"...", "...@...", E],
            &[(0, 1.6, Go(0)), (0, 0.5, Go(0)), (1, 1.8, Go(0)), (1, 0.6, Go(0)), (1, 0.8, Cube), (2, 1.2, Wait)],
        ),
        1 => (
            ["..E....", E, "..#@...", ".f.....", "...~...", "+......", E],
            &[(0, 2.2, Wait), (1, 1.6, Wait), (2, 2.2, Butt), (2, 1.2, Wait)],
        ),
        2 => (["..E....", "...f...", E, "...@...", ".#.....", "....~..", "+......"], &[(0, 1.6, Wait), (0, 1.0, Wait), (1, 2.4, Go(2)), (1, 0.8, Wait), (1, 0.8, Wait)]),
        3 => (["..E....", ".....o.", E, "..#....", ".@.....", "...f...", "+......"], &[(0, 1.6, Go(3)), (0, 0.5, Dig), (1, 1.6, Go(0)), (1, 0.7, Go(2)), (1, 1.4, Wait)]),
        _ => (["..E....", E, "....#..", "..@....", ".....~.", "+......", E], &[(0, 2.2, Wait), (0, 0.8, Wait), (1, 1.4, Wait), (1, 1.2, Wait)]),
    };
    let mut b = map(rows);
    b.need = 1;
    if k == 4 {
        b.turn = b.dawn() - 2;
    }
    (b, script)
}

impl Intro {
    /// 起動したときは、物語から始める。
    pub fn opening() -> Intro {
        Intro { page: PAGES - 1, ..Intro::default() }
    }
    /// 物語の途中なら、タイトルへ進む。
    pub fn skip(&mut self) -> bool {
        let on = self.page() == Page::Story;
        if on {
            self.turn(true);
        }
        on
    }
    pub fn page(&self) -> Page {
        match self.page {
            0 => Page::Logo,
            n if n <= CAST => Page::Cast(n, [None, Some(Kind::Fox), Some(Kind::Dingo), Some(Kind::Eagle), Some(Kind::Boss)][n - 1]),
            n if n <= CAST + RULES => Page::Rule(n - CAST - 1),
            _ => Page::Story,
        }
    }
    /// 遊び方を見せている盤。
    pub fn board(&self) -> Option<&Game> {
        self.lesson.as_ref().map(|x| &*x.g)
    }
    /// 前後のページへ。
    pub fn turn(&mut self, on: bool) {
        self.page = (self.page + if on { 1 } else { PAGES - 1 }) % PAGES;
        (self.t, self.lesson) = (0.0, None);
        if let Page::Rule(k) = self.page() {
            let (b, script) = lesson(k);
            self.lesson = Some(Lesson { g: Box::new(Game::lesson(b)), at: 0, left: script[0].1, said: 0 });
        }
    }
    pub fn step(&mut self, fx: &mut Vec<Fx>) {
        // タイトルの字が打ち込まれる瞬間
        let hit = self.t < SLAM && self.t + DT >= SLAM;
        self.t += DT;
        let done = match (self.page(), &mut self.lesson) {
            (Page::Logo, _) => {
                if hit {
                    fx.push(Fx::Slam);
                }
                // 折り返すたびに、こすれる音と毛ぼこり
                let half = |t: f32| (t * BEAT * 2.0 + 0.5).floor();
                if rub(self.t).0 > 0.4 && half(self.t) != half(self.t - DT) {
                    fx.push(Fx::Rub(half(self.t) as i32 % 2 == 0));
                }
                self.t > 14.0
            }
            (Page::Rule(k), Some(x)) => {
                let script = lesson(k).1;
                x.g.step();
                fx.append(&mut x.g.fx);
                if !x.g.busy() {
                    x.left -= DT;
                }
                if x.left > 0.0 {
                    false
                } else if let Some((_, _, a)) = script.get(x.at) {
                    x.g.ask(*a);
                    x.at += 1;
                    (x.said, x.left) = script.get(x.at).map_or((x.said, 2.0), |s| (s.0, s.1));
                    false
                } else {
                    true
                }
            }
            (Page::Story, _) => {
                story::step(self.t, fx);
                self.t >= story::OVER
            }
            _ => self.t > 5.0,
        };
        if done {
            self.turn(true);
        }
    }
    pub fn caption(&self) -> &'static str {
        let (Page::Rule(k), Some(x)) = (self.page(), &self.lesson) else { return "" };
        match (k, x.said) {
            (0, 0) => l("草を 2 つ食べると、フンを 1 つ作れる", "Eat 2 grass to make 1 cube of poop", "吃 2 棵草，可以做 1 个便便"),
            (0, 1) => l("印を踏んで 1 歩進み、A で後ろに置く", "Step on a mark, step off, press A", "踩过标记再走一步，按 A 放在身后"),
            (0, _) => l("印を全部埋めると、出口が開く！", "Fill every mark to open the exit!", "填满所有标记，出口就会打开！"),
            (1, 0) => l("白い矢印は、敵が次に動く道", "White arrows show where foes go next", "白色箭头是敌人下一步的路线"),
            (1, 1) => l("お尻をかまれても平気。敵がしびれる", "Your butt is bite-proof. It stuns foes", "屁股不怕咬，敌人反而会麻痹"),
            (1, _) => l("スペースでドン！ 川や穴へ落とそう", "Space: BUMP! Knock foes into water", "按空格咚！把敌人撞进河或洞里"),
            (2, 0) => l("顔と横をかまれると、ハートが減る", "Bites to your face or sides hurt", "脸和侧面被咬会掉红心"),
            (2, _) => l("敵には、お尻を向けよう！", "So turn your butt to the foe!", "所以要用屁股对着敌人！"),
            (3, 0) => l("D を押すと、足もとに巣穴を掘れる", "Press D to dig a burrow", "按 D 可以在脚下挖洞穴"),
            (3, _) => l("巣穴は 2 つでつながる。入ると遠くへ出る", "2 burrows link up. Pop in, pop out far away", "2 个洞穴相通，进去就到另一头"),
            (_, 0) => l("夜が明ける前に、出口から出よう", "Leave by the exit before dawn", "天亮之前，从出口离开"),
            _ => l("朝になると、毎手ハートが減る！", "After dawn, every turn costs a heart!", "天亮以后，每步都会掉红心！"),
        }
    }
}
/// タイトル画面の筋書き(秒): 標識まで歩く、お尻をこすりつける、力をためる、突き飛ばしてタイトルの字が出る
pub const RUB: f32 = 1.5;
pub const WIND: f32 = 4.7;
pub const SLAM: f32 = 5.3;
/// こすりつける速さ(1 秒の往復)
const BEAT: f32 = 2.1;
/// こすりつけている強さと、上下の揺れ。
pub fn rub(t: f32) -> (f32, f32) {
    let on = |a: f32, b: f32| ((t - a) / 0.3).clamp(0.0, 1.0) * ((b - t) / 0.2).clamp(0.0, 1.0);
    // タイトルが出たあとも、倒れかけた柱でまだこすっている
    let k = on(RUB, WIND).max(on(SLAM + 1.4, 99.0) * 0.8);
    (k, (t * BEAT * std::f32::consts::TAU).sin() * k)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_page_comes_up_and_the_lessons_show_what_they_say() {
        let mut i = Intro::default();
        let mut seen = vec![];
        let (mut fx, mut secs) = (vec![], 0.0);
        for _ in 0..PAGES {
            let p = i.page();
            fx.clear();
            let mut last = None;
            while i.page() == p {
                last = i.board().map(|g| (g.b, g.hp));
                i.step(&mut fx);
                secs += DT;
            }
            let has = |f: fn(&Fx) -> bool| fx.iter().any(f);
            if let Page::Rule(k) = p {
                let (b, _) = last.unwrap();
                assert!(!has(|f| matches!(f, Fx::No)), "遊び方 {k} に打てない手がある");
                assert_eq!(b.end, End::Playing, "遊び方 {k}");
                match k {
                    0 => assert!(b.open() && has(|f| matches!(f, Fx::Fill(_)))),
                    1 => assert!(b.hp == 3 && b.kos == 1 && has(|f| matches!(f, Fx::Clang(_))) && has(|f| matches!(f, Fx::Ko(_, _, Tile::Water)))),
                    2 => assert!(b.hp == 2 && has(|f| matches!(f, Fx::Ouch(_))) && has(|f| matches!(f, Fx::Clang(_)))),
                    3 => assert!(b.hp == 3 && has(|f| matches!(f, Fx::Dig(_))) && has(|f| matches!(f, Fx::Warp(_)))),
                    _ => assert!(b.hp < 3 && has(|f| matches!(f, Fx::Dawn))),
                }
            }
            seen.push(p);
        }
        assert_eq!((i.page(), seen.len()), (Page::Logo, PAGES));
        assert!((100.0..150.0).contains(&secs), "ひと回り {secs} 秒");
    }
}
