//! 絵で描いた掛け声。art/words.py で作る。
use super::*;

/// 並びは art/words.py の CRIES に合わせる。
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Cry {
    Bump,
    Splash,
    Down,
    Got,
    Clang,
    Ouch,
    Fit,
    River,
    Open,
    Sunrise,
    Scrub,
    End,
}
/// 1 つの掛け声の高さ(幅は 320)
const TALL: usize = 64;

fn sheet() -> &'static [Vec<Image>; 3] {
    static S: std::sync::OnceLock<[Vec<Image>; 3]> = std::sync::OnceLock::new();
    S.get_or_init(|| [&include_bytes!("../../assets/words_ja.png")[..], include_bytes!("../../assets/words_en.png"), include_bytes!("../../assets/words_zh.png")].map(|d| Image::png(d).slices(TALL)))
}

/// 最初の掛け声で止まらないよう、裏で読んでおく。
pub(super) fn ready() {
    std::thread::spawn(sheet);
}

impl Scene {
    /// 掛け声の絵を、中心と大きさを決めて出す。
    pub(super) fn stamp(&mut self, c: Cry, x: f32, y: f32, k: f32, alpha: f32) {
        self.r.image(&sheet()[lang::now()][c as usize], x, y, k, alpha);
    }
    /// 出てから `t` 秒の、飛び出して少し縮む大きさで出す。
    pub(super) fn burst(&mut self, c: Cry, x: f32, y: f32, k: f32, t: f32) {
        let pop = if t < 0.08 { 0.6 + t * 8.0 } else { 1.24 - ((t - 0.08) / 0.12).min(1.0) * 0.24 };
        self.stamp(c, x, y, k * pop, 1.0);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_language_has_every_cry() {
        assert!(sheet().iter().all(|s| s.len() == Cry::End as usize + 1));
    }
}
