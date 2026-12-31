//! 曲。タイトル画面と 6 つの土地のぶんを、譜面から計算で作る。
use crate::math::Rng;
use std::f32::consts::TAU;

/// 曲の細かさ(1 秒の点の数)。鳴らすときに、出力に合わせて伸ばす。
pub const RATE: f32 = 24000.0;
/// タイトル、土地 6 つ、締めくくり
pub const SONGS: usize = 8;
pub const HOME: usize = 7;

/// 楽器
#[derive(Clone, Copy, PartialEq)]
enum Tone {
    /// 木琴
    Wood,
    /// 笛
    Flute,
    /// 鈴
    Bell,
    /// 角のある、おどけた音
    Reed,
    /// 弦をはじく音
    Pluck,
    /// 低音
    Bass,
    /// 低くうなり続ける音
    Drone,
}

struct Song {
    /// 1 分の拍の数。1 拍は 2 コマ
    bpm: f32,
    /// 裏の拍を遅らせる割合
    swing: f32,
    /// 旋律の楽器。1 回目と 2 回目で変える
    lead: [Tone; 2],
    back: (Tone, f32),
    low: (Tone, f32),
    /// 伴奏の形。0〜3 は和音の下からの音、x は和音をいっぺんに
    arp: &'static str,
    /// 低音の形。r は根音、f は 5 度、o は 1 オクターブ上
    bass: &'static str,
    /// 打楽器の形。k は太鼓、s は拍子木、h は鈴のような砂の音
    drum: &'static str,
    /// 和音と旋律。1 行が 1 小節、- は伸ばす、. は休み
    bars: [(&'static str, &'static str); 16],
}

/// タイトルと締めくくりで使う、ウォンバットの旋律
const WOMBAT: [(&str, &str); 16] = [
    ("C", "e5 - g5 - e5 - c5 -"), ("C", "e5 g5 . g5 a5 - g5 -"), ("F", "f5 - a5 - f5 - c5 -"), ("C", "e5 - - - g4 - - ."),
    ("C", "e5 - g5 - e5 - c5 -"), ("Am", "a4 c5 . c5 e5 - c5 -"), ("G", "d5 - b4 - g4 a4 b4 d5"), ("C", "c5 - . g4 c5 - . ."),
    ("F", "a5 - f5 - c5 - f5 -"), ("C", "g5 - e5 - c5 - . ."), ("G", "b4 d5 g5 - f5 - d5 -"), ("C", "e5 - - - c5 - . ."),
    ("F", "a5 - f5 - a5 c6 a5 f5"), ("Em", "g5 - e5 - b4 - e5 -"), ("Dm", "d5 f5 a5 - f5 - d5 -"), ("G", "g5 - g4 - b4 - d5 -"),
];

const BOOK: [Song; SONGS] = [
    // タイトル: のしのし歩く、おどけた行進
    Song {
        bpm: 126.0, swing: 0.28, lead: [Tone::Reed, Tone::Flute], back: (Tone::Wood, 0.5), low: (Tone::Bass, 1.0),
        arp: "..x...x.", bass: "r-..f-..", drum: "k.s.k.sh",
        bars: WOMBAT,
    },
    // 乾いた土地: 低いうなりと拍子木、木琴
    Song {
        bpm: 104.0, swing: 0.0, lead: [Tone::Wood, Tone::Pluck], back: (Tone::Pluck, 0.32), low: (Tone::Drone, 0.9),
        arp: "..2..1..", bass: "r-----r-", drum: "s..s..s.",
        bars: [
            ("Dm", "d5 . f5 d5 . a4 . c5"), ("Dm", "d5 - - . . a4 c5 d5"), ("C", "e5 . g5 e5 . c5 . d5"), ("Dm", "d5 - - - . . . ."),
            ("Dm", "a5 . g5 f5 . d5 . f5"), ("F", "a4 . c5 f5 - - g5 f5"), ("C", "e5 . d5 c5 . g4 . c5"), ("Dm", "d5 - - - . . . ."),
            ("F", "f5 - . a5 - . g5 f5"), ("C", "g5 - . e5 - . c5 ."), ("Dm", "f5 - . d5 - . a4 ."), ("Dm", "d5 . a4 . d5 - . ."),
            ("F", "c5 . f5 . a5 - g5 f5"), ("C", "e5 . g5 . c6 - g5 ."), ("Am", "a5 . e5 . c5 . b4 a4"), ("Dm", "d5 - - - . . . ."),
        ],
    },
    // 川の土地: 流れる分散和音と笛。1 小節 6 コマ
    Song {
        bpm: 92.0, swing: 0.0, lead: [Tone::Flute, Tone::Bell], back: (Tone::Pluck, 0.5), low: (Tone::Bass, 0.7),
        arp: "012321", bass: "r--f--", drum: "h..h.h",
        bars: [
            ("G", "d5 - b4 g4 - b4"), ("D", "a4 - d5 f#5 - e5"), ("Em", "e5 - g5 b5 - g5"), ("C", "e5 - - c5 - ."),
            ("G", "d5 - g5 b5 - a5"), ("C", "g5 - e5 c5 - e5"), ("D", "f#5 - e5 d5 - a4"), ("G", "g4 - - - - ."),
            ("Em", "b5 - g5 e5 - g5"), ("Bm", "f#5 - d5 b4 - d5"), ("C", "e5 - g5 c6 - b5"), ("G", "b5 - - g5 - ."),
            ("Am", "a5 - e5 c5 - e5"), ("D", "f#5 - a5 d6 - c6"), ("G", "b5 - g5 d5 - b4"), ("D", "a4 - - d5 - ."),
        ],
    },
    // 岩山: 足を踏み鳴らす、力強い拍子
    Song {
        bpm: 116.0, swing: 0.0, lead: [Tone::Reed, Tone::Pluck], back: (Tone::Pluck, 0.42), low: (Tone::Bass, 1.1),
        arp: "x..x..x.", bass: "r.rr..f.", drum: "k.ks.kks",
        bars: [
            ("Em", "e5 . e5 g5 - a5 b5 -"), ("Em", "b5 . a5 g5 - e5 . ."), ("G", "g5 . g5 b5 - d6 b5 -"), ("D", "a5 - f#5 - d5 - . ."),
            ("Em", "e5 . e5 d5 - b4 g4 -"), ("C", "c5 . b4 g4 - e4 g4 -"), ("D", "a4 . a4 f#4 - a4 b4 -"), ("Em", "e5 - - - . . . ."),
            ("C", "c5 - e5 - g5 - e5 -"), ("D", "d5 - f#5 - a5 - f#5 -"), ("Em", "g5 - e5 - b4 - e5 -"), ("Em", "e5 - - - . . . ."),
            ("C", "g5 . e5 c5 . e5 g5 ."), ("G", "d5 . b4 g4 . b4 d5 ."), ("D", "a4 . d5 f#5 . e5 d5 ."), ("Bm", "b4 - d5 - f#5 - d5 -"),
        ],
    },
    // 雪の高原: ゆっくりした鈴の音
    Song {
        bpm: 84.0, swing: 0.0, lead: [Tone::Bell, Tone::Flute], back: (Tone::Bell, 0.28), low: (Tone::Bass, 0.6),
        arp: "0.2.3.2.", bass: "r---f---", drum: "h...h...",
        bars: [
            ("F", "c5 - f5 - a5 - g5 f5"), ("C", "e5 - g5 - c6 - - ."), ("Dm", "a5 - f5 - d5 - f5 -"), ("Bb", "d5 - f5 - bb5 - - ."),
            ("F", "a5 - f5 - c5 - f5 -"), ("Bb", "d5 - f5 - g5 - f5 -"), ("C", "e5 - g5 - e5 - c5 -"), ("F", "f5 - - - - - . ."),
            ("Bb", "bb5 - a5 g5 f5 - d5 -"), ("F", "c5 - f5 - a5 - - ."), ("Gm", "g5 - bb5 - d6 - bb5 -"), ("Dm", "a5 - - - f5 - . ."),
            ("Bb", "f5 - d5 - bb4 - d5 -"), ("F", "c5 - a4 - c5 - f5 -"), ("C", "g5 - e5 - g5 - c6 -"), ("C", "c6 - bb5 - g5 - e5 -"),
        ],
    },
    // 焼けた森: さびしく、間のある音
    Song {
        bpm: 76.0, swing: 0.0, lead: [Tone::Pluck, Tone::Flute], back: (Tone::Wood, 0.36), low: (Tone::Drone, 0.7),
        arp: "0..2..1.", bass: "r-----..", drum: "k.....s.",
        bars: [
            ("Am", "a4 - - c5 e5 - - -"), ("Am", "e5 - d5 c5 - - . ."), ("F", "a4 - - c5 f5 - - -"), ("Em", "e5 - - - b4 - . ."),
            ("Am", "c5 - - e5 a5 - - -"), ("Dm", "f5 - e5 d5 - - . ."), ("E", "b4 - - d5 g#4 - b4 -"), ("Am", "a4 - - - - - . ."),
            ("F", "c5 - - a4 f4 - - -"), ("C", "g4 - - c5 e5 - - -"), ("Dm", "d5 - f5 - a5 - - -"), ("Am", "e5 - - - c5 - . ."),
            ("F", "f5 - - e5 c5 - - -"), ("Dm", "d5 - - c5 a4 - - -"), ("E", "g#4 - b4 - e5 - - -"), ("E", "e5 - - d5 b4 - g#4 -"),
        ],
    },
    // 月夜の荒れ地: 追い立てられるような、最後の土地
    Song {
        bpm: 138.0, swing: 0.0, lead: [Tone::Flute, Tone::Reed], back: (Tone::Pluck, 0.42), low: (Tone::Bass, 1.0),
        arp: "02320232", bass: "r.rrr.rf", drum: "k.hsk.hs",
        bars: [
            ("Bm", "b4 - . d5 - . f#5 -"), ("Bm", "f#5 - . e5 - . d5 -"), ("G", "d5 - . b4 - . g4 -"), ("A", "c#5 - . e5 - . a5 -"),
            ("Bm", "b5 - . f#5 - . d5 -"), ("Em", "g5 - . e5 - . b4 -"), ("F#", "a#4 - . c#5 - . f#5 -"), ("Bm", "b4 - - - - - . ."),
            ("G", "g5 - - - d5 - b4 -"), ("A", "a5 - - - e5 - c#5 -"), ("Bm", "b5 - a5 - f#5 - d5 -"), ("D", "f#5 - - - a5 - - -"),
            ("G", "b5 - - - g5 - d5 -"), ("Em", "g5 - - - e5 - b4 -"), ("F#", "f#5 - e5 - c#5 - a#4 -"), ("F#", "f#4 - a#4 - c#5 - e5 -"),
        ],
    },
    // 締めくくり: タイトルの旋律を、子守歌のようにゆったりと
    Song {
        bpm: 88.0, swing: 0.12, lead: [Tone::Bell, Tone::Flute], back: (Tone::Pluck, 0.34), low: (Tone::Bass, 0.6),
        arp: "0.1.2.1.", bass: "r---f---", drum: "....h...",
        bars: WOMBAT,
    },
];

/// 音の名前の頭から、ド = 0 の高さと、残りの文字。
fn letter(s: &str) -> (i32, &str) {
    let base = match s.as_bytes()[0].to_ascii_lowercase() {
        b'c' => 0,
        b'd' => 2,
        b'e' => 4,
        b'f' => 5,
        b'g' => 7,
        b'a' => 9,
        _ => 11,
    };
    match s.as_bytes().get(1) {
        Some(b'#') => (base + 1, &s[2..]),
        Some(b'b') => (base - 1, &s[2..]),
        _ => (base, &s[1..]),
    }
}
/// 根音、3 度、5 度、1 オクターブ上の根音。
fn chord(s: &str) -> [i32; 4] {
    let (root, rest) = letter(s);
    [root, root + if rest == "m" { 3 } else { 4 }, root + 7, root + 12]
}
/// 音の番号。60 が真ん中のド。
fn pitch(s: &str) -> i32 {
    let (n, oct) = letter(s);
    n + 12 * (oct.parse::<i32>().unwrap() + 1)
}
fn hz(n: i32) -> f32 {
    440.0 * 2f32.powf((n - 69) as f32 / 12.0)
}
/// 音の出始めのコマ、長さ、文字。
fn spans<'a>(cells: &[&'a str]) -> Vec<(usize, usize, &'a str)> {
    let held = |i: usize| cells[i + 1..].iter().take_while(|c| **c == "-").count() + 1;
    (0..cells.len()).filter(|i| !matches!(cells[*i], "-" | ".")).map(|i| (i, held(i), cells[i])).collect()
}
fn cells(s: &str) -> Vec<&str> {
    s.split("").filter(|c| !c.is_empty()).collect()
}

/// 終わりをはみ出した響きは、頭へ回す。くり返しの継ぎ目で音が切れない。
struct Tape(Vec<f32>);
impl Tape {
    fn add(&mut self, at: f32, secs: f32, mut f: impl FnMut(f32) -> f32) {
        let (n, from, len) = (self.0.len(), (at * RATE) as usize, (secs * RATE) as usize);
        for i in 0..len {
            let end = ((len - i) as f32 / 200.0).min(1.0);
            self.0[(from + i) % n] += f(i as f32 / RATE) * end;
        }
    }
    fn note(&mut self, tone: Tone, n: i32, at: f32, held: f32, vol: f32) {
        let w = TAU * hz(n);
        let up = |t: f32, k: f32| (t * k).min(1.0);
        // 押さえている間は鳴り、離すと消える
        let gate = |t: f32, k: f32| if t < held { 1.0 } else { (-(t - held) * k).exp() };
        match tone {
            Tone::Wood => self.add(at, 0.55, |t| vol * up(t, 400.0) * ((w * t).sin() * (-t * 7.0).exp() + (w * 4.0 * t).sin() * 0.3 * (-t * 22.0).exp())),
            Tone::Bell => self.add(at, 1.5, |t| vol * 0.8 * up(t, 400.0) * ((w * t).sin() * (-t * 2.8).exp() + (w * 2.0 * t).sin() * 0.3 * (-t * 5.0).exp() + (w * 3.01 * t).sin() * 0.14 * (-t * 9.0).exp())),
            Tone::Pluck => self.add(at, 0.9, |t| vol * up(t, 500.0) * (1..=5).map(|k| (w * k as f32 * t).sin() / k as f32 * (-t * (2.5 + 2.2 * k as f32)).exp()).sum::<f32>() * 0.8),
            Tone::Flute => self.add(at, held + 0.12, |t| {
                let p = w * t + 0.10 * up(t, 2.5) * (TAU * 5.2 * t).sin() * (w / TAU / 440.0);
                vol * 0.75 * up(t, 28.0) * gate(t, 30.0) * (p.sin() + 0.22 * (2.0 * p).sin() + 0.08 * (3.0 * p).sin())
            }),
            Tone::Reed => self.add(at, held + 0.08, |t| vol * 0.62 * up(t, 90.0) * gate(t, 45.0) * (0.55 + 0.45 * (-t * 6.0).exp()) * ((w * t).sin() + (w * 3.0 * t).sin() * 0.34 + (w * 5.0 * t).sin() * 0.14)),
            // 小さなスピーカーでも聞こえるよう、上の倍音を多めにする
            Tone::Bass => self.add(at, held + 0.08, |t| vol * up(t, 200.0) * gate(t, 45.0) * (0.35 + 0.65 * (-t * 4.0).exp()) * ((w * t).sin() * 0.8 + (w * 2.0 * t).sin() * 0.42 + (w * 3.0 * t).sin() * 0.20)),
            Tone::Drone => self.add(at, held + 0.15, |t| {
                let open = 0.5 + 0.5 * (TAU * 3.1 * t).sin();
                vol * 0.62 * up(t, 14.0) * gate(t, 22.0) * ((w * t).sin() + (w * 2.0 * t).sin() * 0.45 + ((w * 3.0 * t).sin() * 0.40 + (w * 5.0 * t).sin() * 0.24) * open)
            }),
        }
    }
    fn drum(&mut self, c: &str, at: f32, r: &mut Rng) {
        match c {
            "k" => self.add(at, 0.22, |t| 0.8 * (TAU * (58.0 * t + 92.0 * (1.0 - (-t * 26.0).exp()) / 26.0)).sin() * (-t * 13.0).exp()),
            "s" => self.add(at, 0.09, |t| 0.26 * ((TAU * 1180.0 * t).sin() + (TAU * 1870.0 * t).sin() * 0.6) * (-t * 60.0).exp()),
            _ => self.add(at, 0.07, |t| 0.10 * (r.f() * 2.0 - 1.0) * (-t * 55.0).exp()),
        }
    }
}

/// 曲を 2 回ぶん(2 回目は旋律の楽器を変えて)作る。親分の面では、速く、拍を強くする。
pub fn render(song: usize, boss: bool) -> Vec<i16> {
    let s = &BOOK[song];
    let n = s.arp.len();
    let cell = 30.0 / (s.bpm * if boss { 1.18 } else { 1.0 });
    let bar = cell * n as f32;
    let mut tape = Tape(vec![0.0; (bar * 32.0 * RATE) as usize]);
    let mut r = Rng(99);
    let when = |b: usize, i: usize| b as f32 * bar + (i as f32 + if i % 2 == 1 { s.swing } else { 0.0 }) * cell;
    let (arp, bass, drum) = (cells(s.arp), cells(s.bass), cells(s.drum));
    for b in 0..32 {
        let (name, tune) = s.bars[b % 16];
        let c = chord(name);
        for (i, len, x) in spans(&tune.split(' ').collect::<Vec<_>>()) {
            // 長い音は、少し早めに切って次の音と分ける
            tape.note(s.lead[b / 16], pitch(x), when(b, i), len as f32 * cell * 0.9, 0.62);
        }
        for (i, _, x) in spans(&arp) {
            let one = [0, 1, 2, 3];
            let which = x.parse::<usize>().map_or(&one[..3], |k| &one[k..=k]);
            for k in which {
                tape.note(s.back.0, 60 + c[*k] - if c[0] > 6 { 12 } else { 0 }, when(b, i), cell * 0.8, s.back.1 * if which.len() > 1 { 0.6 } else { 1.0 });
            }
        }
        for (i, len, x) in spans(&bass) {
            let up = match x {
                "f" => 7,
                "o" => 12,
                _ => 0,
            };
            tape.note(s.low.0, 36 + c[0] + if c[0] < 4 { 12 } else { 0 } + up - if up == 7 && c[0] < 4 { 12 } else { 0 }, when(b, i), len as f32 * cell * 0.85, 0.55 * s.low.1);
        }
        for (i, _, x) in spans(&drum) {
            tape.drum(x, when(b, i), &mut r);
        }
        if boss {
            for i in (0..n).step_by(if n == 6 { 3 } else { 2 }) {
                tape.drum("k", when(b, i), &mut r);
                tape.drum("h", when(b, i + 1), &mut r);
            }
        }
    }
    // どの曲も、同じくらいの大きさにそろえる
    let loud = (tape.0.iter().map(|x| x * x).sum::<f32>() / tape.0.len() as f32).sqrt();
    tape.0.iter().map(|x| ((x * 0.17 / loud).tanh() * 32000.0) as i16).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scores_are_well_formed() {
        for (k, s) in BOOK.iter().enumerate() {
            let n = s.arp.len();
            assert!(s.bass.len() == n && s.drum.len() == n, "曲 {k}");
            for (b, (name, tune)) in s.bars.iter().enumerate() {
                let row: Vec<&str> = tune.split(' ').collect();
                assert_eq!(row.len(), n, "曲 {k} 小節 {b}");
                // 小節の頭の音は、和音の中の音
                let c = chord(name);
                assert!(c.iter().any(|x| (pitch(row[0]) - x) % 12 == 0), "曲 {k} 小節 {b} {name} {}", row[0]);
                for (i, _, x) in spans(&row) {
                    // 伸びる音が、和音の音と半音でぶつからない
                    let p = pitch(x);
                    assert!((64..=86).contains(&p), "曲 {k} 小節 {b} {x}");
                    let clash = c.iter().any(|q| matches!((p - q).rem_euclid(12), 1));
                    assert!(!(clash && i % 4 == 0), "曲 {k} 小節 {b} {name} {x}");
                }
            }
        }
    }
    #[test]
    fn songs_are_even_and_loop_without_a_click() {
        for k in 0..SONGS {
            for boss in [false, true] {
                let v = render(k, boss);
                let loud = (v.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / v.len() as f64).sqrt() / 32768.0;
                assert!((0.13..0.19).contains(&loud), "曲 {k} {loud}");
                assert!(v.iter().all(|x| x.abs() < 31500), "曲 {k} が割れる");
                let step = |a: i16, b: i16| (a as i32 - b as i32).abs();
                let most = v.windows(2).map(|w| step(w[0], w[1])).max().unwrap();
                assert!(step(v[0], v[v.len() - 1]) <= most / 2, "曲 {k} の継ぎ目");
            }
        }
    }
}
