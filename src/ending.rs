//! 30 面を越えたあとの締めくくりの筋書き。絵は scene/ending.rs で描く。
use crate::play::{Fx, DT};

/// 場面の始まり(秒): 夜明け、最後のドン、帰り道、巣穴、おしまい
pub const BUMP: f32 = 5.0;
pub const TRIP: f32 = 10.4;
pub const HOME: f32 = 21.2;
pub const FIN: f32 = 27.2;
pub const OVER: f32 = 32.0;
/// お尻が親分に当たる瞬間と、親分が空の星になる瞬間
pub const HIT: f32 = BUMP + 2.3;
pub const STAR: f32 = HIT + 1.25;
/// 巣穴の前での動き: こちらを向く、ひと息つく、お尻から入る、眠る
pub const TURN: f32 = HOME + 0.5;
pub const SIGH: f32 = HOME + 1.3;
pub const BACK: f32 = HOME + 2.3;
pub const SLEEP: f32 = HOME + 3.8;
/// 足音の間隔
const PACE: f32 = 0.17;

/// `t` まで進んだコマで鳴らす音。
pub fn step(t: f32, fx: &mut Vec<Fx>) {
    let at = |k: f32| t - DT < k && t >= k;
    for (k, f) in [(HIT - 0.12, Fx::Thrust), (HIT, Fx::Slam), (HIT + 0.12, Fx::Yelp(Default::default())), (STAR, Fx::Twinkle), (BACK + 0.9, Fx::Home)] {
        if at(k) {
            fx.push(f);
        }
    }
    let walking = (TRIP..TURN).contains(&t) || (BACK..SLEEP).contains(&t);
    if walking && (t / PACE).floor() != ((t - DT) / PACE).floor() {
        fx.push(Fx::Trot((t / PACE) as i32 % 2 == 0));
    }
}
