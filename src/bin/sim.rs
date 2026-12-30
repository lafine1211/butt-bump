//! 規則に深みがあるかを、先読みの深さが違う遊び手で測る。
#[path = "../board.rs"]
#[allow(dead_code)]
mod board;
#[path = "../bot.rs"]
mod bot;
use board::*;
use bot::*;

const S: usize = STAGES as usize;
#[derive(Default, Clone)]
struct Stat {
    runs: f32,
    /// 面ごとの、(挑んだ回数、越えた回数、手数)
    gate: Vec<(f32, f32, f32)>,
    perks: Vec<f32>,
}

/// 負けたら同じ面を作り直して、30 面まで進む。
fn run(seed: u32, m: &Mind, s: &mut Stat) {
    let mut b = Board::new(seed);
    let mut start = b;
    let mut r = seed.wrapping_mul(747796405) | 1;
    let mut pick = |n: usize| {
        r ^= r << 13;
        r ^= r >> 17;
        r ^= r << 5;
        (r >> 8) as usize % n
    };
    s.runs += 1.0;
    let mut fails = 0;
    loop {
        // 余裕のあるうちだけ、ごちそうをねらう
        let now = if m.calm { Mind { want: if b.hp >= 3 && b.turn + 24 < b.dawn() { FEAST } else { 0 }, ..*m } } else { *m };
        b.play(choose(&b, &now).0);
        let i = b.stage as usize - 1;
        if b.end == End::Dead || b.turn > 120 {
            s.gate[i].0 += 1.0;
            fails += 1;
            if fails > 25 {
                return;
            }
            b = start;
            b.hp = b.max_hp;
            (0..=pick(5)).for_each(|_| {
                b.offer();
            });
            b.stage -= 1;
            b.next_stage();
        } else if b.end == End::Out {
            s.gate[i].0 += 1.0;
            s.gate[i].1 += 1.0;
            s.gate[i].2 += b.turn as f32;
            fails = 0;
            if b.stage == STAGES {
                s.perks.iter_mut().zip(b.perks).for_each(|(a, p)| *a += p as f32);
                return;
            }
            for _ in 0..b.picks() {
                if let Some(o) = b.offer() {
                    b.gain(o[pick(3)]);
                }
            }
            b.rest();
            b.next_stage();
            start = b;
        }
    }
}
fn many(name: &str, runs: u32, m: Mind) {
    let new = || Stat { runs: 0.0, gate: vec![(0.0, 0.0, 0.0); S], perks: vec![0.0; PERKS.len()] };
    let mut all = new();
    std::thread::scope(|t| {
        let hs: Vec<_> = (0..8).map(|k| t.spawn(move || {
            let mut s = new();
            (1..=runs).filter(|i| i % 8 == k).for_each(|i| run(i, &m, &mut s));
            s
        })).collect();
        for h in hs {
            let o = h.join().unwrap();
            all.runs += o.runs;
            all.gate.iter_mut().zip(o.gate).for_each(|(a, b)| *a = (a.0 + b.0, a.1 + b.1, a.2 + b.2));
            all.perks.iter_mut().zip(o.perks).for_each(|(a, b)| *a += b);
        }
    });
    let tries: f32 = all.gate.iter().map(|g| g.0).sum();
    println!("■ {name}: 30 面まで {:.0}%、挑んだ回数 {:.1}", all.gate[S - 1].1 / all.runs * 100.0, tries / all.runs);
    for five in all.gate.chunks(LAND as usize) {
        print!("  |");
        five.iter().for_each(|g| print!(" {:>3.0}% {:>2.0}手", g.1 / g.0.max(1.0) * 100.0, g.2 / g.1.max(1.0)));
    }
    println!("\n  能力の数 {:.1}", all.perks.iter().sum::<f32>() / all.gate[S - 1].1.max(1.0));
}

/// 奥の面に、能力を 1 種類だけ足して挑み、越えた割合を比べる。
fn each_perk(stage: u8) {
    let one = |add: Option<Perk>| {
        let (mut won, mut turns) = (0, 0);
        const RUNS: u32 = 240;
        std::thread::scope(|t| {
            let hs: Vec<_> = (0..8).map(|k| t.spawn(move || {
                let mut out = (0, 0);
                for seed in (1..=RUNS).filter(|i| i % 8 == k) {
                    let mut b = Board::new(seed);
                    b.stage = stage - 1;
                    [Perk::Far, Perk::Hard, Perk::Heart, Perk::Heart].into_iter().for_each(|p| b.gain(p));
                    if let Some(p) = add {
                        b.gain(p);
                        b.gain(p);
                    }
                    b.next_stage();
                    while b.end == End::Playing && b.turn < 120 {
                        b.play(choose(&b, &PLAIN).0);
                    }
                    out = (out.0 + (b.end == End::Out) as i32, out.1 + b.turn as i32);
                }
                out
            })).collect();
            for h in hs {
                let o = h.join().unwrap();
                (won, turns) = (won + o.0, turns + o.1);
            }
        });
        println!("{:<8} {:>3.0}% {:>2}手", add.map_or("なし".into(), |p| format!("{p:?}")), won as f32 / RUNS as f32 * 100.0, turns / RUNS as i32);
    };
    one(None);
    PERKS.into_iter().for_each(|p| one(Some(p)));
}

/// 負けた盤を文字で出す(原因を調べるため)。
fn losses(stage: u8) {
    let (mut left, mut lost) = (4, 0);
    for seed in 1..=240 {
        let mut b = Board::new(seed);
        b.stage = stage - 1;
        PERKS.into_iter().for_each(|p| b.gain(p));
        b.next_stage();
        let (mut acts, mut hits) = (vec![], [0; 3]);
        while b.end == End::Playing && b.turn < 120 {
            let a = choose(&b, &PLAIN).0;
            acts.push(format!("{a:?}"));
            for s in b.show(a) {
                match s {
                    Step::Bite(_, _, Bitten::Face) => hits[0] += 1,
                    Step::Swoop(_, _, true) => hits[1] += 1,
                    Step::Dawn => hits[2] += 1,
                    _ => {}
                }
            }
        }
        lost += (b.end != End::Out) as i32;
        if b.end != End::Out && left > 0 {
            left -= 1;
            println!("種 {seed} {}手 印 {}/{} 材料 {} 食べた {} かまれた・ワシ・朝 {hits:?} 向き {}", b.turn, b.marked(), b.need, b.belly, b.eaten, b.face);
            for y in 0..N {
                println!("  {}", (0..N).map(|x| {
                    let c = (y * N + x) as u8;
                    if c == b.at { '@' } else if let Some(i) = b.dog_at(c) { ['f', 'd', 'e', 'B'][b.dogs[i].kind as usize] } else {
                        match b.tiles[c as usize] { Tile::Ground if b.marks().contains(&c) => '+', Tile::Ground => '.', Tile::Grass => '"', Tile::Rock => '#', Tile::Water => '~', Tile::Hole => 'o', Tile::Cube if b.marks().contains(&c) => 'M', Tile::Cube => 'X', Tile::Exit => 'E' }
                    }
                }).collect::<String>());
            }
            println!("  終わりの手 {}", acts[acts.len().saturating_sub(16)..].join(" "));
        }
    }
    println!("負け {lost} / 240");
}

fn main() {
    if let (Some("losses"), Some(n)) = (std::env::args().nth(1).as_deref(), std::env::args().nth(2).and_then(|s| s.parse().ok())) {
        losses(n);
        return;
    }
    if let Some(n) = std::env::args().nth(1).and_then(|s| s.parse().ok()) {
        each_perk(n);
        return;
    }
    let t = std::time::Instant::now();
    many("1手先まで", 60, Mind { depth: 1, ..PLAIN });
    many("2手先まで", 200, Mind { depth: 2, ..PLAIN });
    many("3手先まで", 100, PLAIN);
    many("3手先まで、余裕なら欲ばる", 100, Mind { calm: true, ..PLAIN });
    many("3手先まで、穴なし", 60, Mind { ban: Some(3), ..PLAIN });
    println!("{:.1} 秒", t.elapsed().as_secs_f32());
}
