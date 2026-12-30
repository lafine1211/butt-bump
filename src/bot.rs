//! 先読みする遊び手。規則の測定と、画面の自動確認に使う。
use crate::board::*;

#[derive(Clone, Copy)]
pub struct Mind {
    pub depth: u32,
    /// 使わない手
    pub ban: Option<u8>,
    /// 出口が開いてから、これだけ食べるまで残る
    pub want: u8,
    /// 余裕があるときだけ欲ばる
    pub calm: bool,
    /// 敵を倒すことの重み
    pub fight: f32,
}
pub const PLAIN: Mind = Mind { depth: 3, ban: None, want: 0, calm: false, fight: 4.0 };

pub fn group(a: Act) -> u8 {
    match a {
        Act::Go(_) => 0,
        Act::Butt => 1,
        Act::Cube => 2,
        Act::Dig => 3,
        Act::Wait => 4,
    }
}
fn value(b: &Board, m: &Mind) -> f32 {
    match b.end {
        End::Dead => return -9999.0,
        End::Out => return 500.0 + b.hp as f32 * 60.0 + b.eaten.min(m.want) as f32 * 10.0 + b.belly.min(6) as f32,
        End::Playing => {}
    }
    let d = b.walk(b.at);
    let near = |ok: &dyn Fn(usize) -> bool| (0..CELLS).filter(|c| ok(*c)).map(|c| d[c]).min().unwrap_or(20).min(20) as f32;
    let left = b.need - b.marked();
    let need = left as u8 * b.cube_cost();
    let goal = if left > 0 && b.belly >= b.cube_cost() {
        near(&|c| b.marks().contains(&(c as u8)) && b.tiles[c] != Tile::Cube)
    } else if left > 0 || b.eaten < m.want {
        near(&|c| b.tiles[c] == Tile::Grass)
    } else {
        near(&|c| b.tiles[c] == Tile::Exit)
    };
    b.hp as f32 * 60.0 + b.marked() as f32 * 110.0 + b.belly.min(need) as f32 * 14.0 + b.belly.min(need + 3) as f32 * 2.0
        + b.eaten.min(m.want) as f32 * 10.0 + b.kos as f32 * m.fight - goal * 2.5 - b.turn as f32 * 0.8
        - (b.turn as f32 + goal - b.dawn() as f32).max(0.0) * 25.0
}
fn look(b: &Board, m: &Mind, left: u32) -> f32 {
    if left == 0 || b.end != End::Playing {
        return value(b, m);
    }
    let mut best = -1e9f32;
    for a in ACTS {
        if m.ban != Some(group(a)) && b.legal(a) {
            let mut c = *b;
            c.play(a);
            best = best.max(look(&c, m, left - 1));
        }
    }
    best
}
pub fn choose(b: &Board, m: &Mind) -> (Act, Vec<(Act, f32)>) {
    let mut all: Vec<(Act, f32)> = ACTS
        .into_iter()
        .filter(|a| m.ban != Some(group(*a)) && b.legal(*a))
        .map(|a| {
            let mut c = *b;
            c.play(a);
            (a, look(&c, m, m.depth - 1))
        })
        .collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    (all[0].0, all)
}
