//! 起動すると流れる物語の筋書き。絵は scene/story.rs で描く。
use crate::play::{Fx, DT};

/// 場面の始まり(秒): 宇宙、雲を抜けて大地へ、夕暮れの巣穴、草を食べる、四角いフン、お尻でふさぐ、敵が来る、立ち向かう
pub const FALL: f32 = 7.0;
pub const DUSK: f32 = 11.5;
pub const GRAZE: f32 = 16.5;
pub const MARK: f32 = 21.0;
pub const GUARD: f32 = 26.5;
pub const RAID: f32 = 32.5;
pub const STAND: f32 = 37.5;
pub const OVER: f32 = 42.5;
/// 起き出す、草をかむ間隔、フンが出る 3 回、かみつかれる、ドン
pub const WAKE: f32 = DUSK + 1.6;
pub const CHEW: f32 = 0.62;
pub const POPS: [f32; 3] = [MARK + 1.2, MARK + 2.4, MARK + 3.6];
pub const NIP: f32 = GUARD + 3.3;
pub const HIT: f32 = OVER - 1.3;
const PACE: f32 = 0.17;

/// `t` まで進んだコマで鳴らす音。
pub fn step(t: f32, fx: &mut Vec<Fx>) {
    let at = |k: f32| t - DT < k && t >= k;
    let p = Default::default();
    for (k, f) in [(FALL - 1.0, Fx::Miss), (GUARD + 1.4, Fx::Warp(0)), (NIP - 0.15, Fx::Swoop), (NIP, Fx::Clang(p)), (NIP + 0.1, Fx::Yelp(p)), (RAID + 0.8, Fx::Spawn(0)), (RAID + 2.6, Fx::Spawn(0)), (HIT - 0.12, Fx::Thrust), (HIT, Fx::Slam), (HIT + 0.12, Fx::Yelp(p))] {
        if at(k) {
            fx.push(f);
        }
    }
    if POPS.iter().any(|k| at(*k)) {
        fx.push(Fx::Put(0));
    }
    let every = |n: f32| (t / n).floor() != ((t - DT) / n).floor();
    if (GRAZE + 0.6..MARK - 0.3).contains(&t) && every(CHEW) {
        fx.push(Fx::Eat(0));
    }
    let walking = (WAKE..WAKE + 1.4).contains(&t) || (GUARD..GUARD + 1.1).contains(&t) || (GUARD + 1.4..GUARD + 2.6).contains(&t);
    if walking && every(PACE) {
        fx.push(Fx::Trot((t / PACE) as i32 % 2 == 0));
    }
}
