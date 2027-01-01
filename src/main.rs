//! おしりドン！ ウォンバットの、一手ごとに考えるゲーム。
mod audio;
mod music;
#[allow(dead_code)]
mod board;
#[allow(dead_code)]
mod bot;
#[cfg(target_os = "linux")]
#[path = "device.rs"]
mod host;
#[cfg(not(target_os = "linux"))]
#[path = "desktop.rs"]
mod host;
mod ending;
mod intro;
mod lang;
mod math;
mod models;
mod play;
mod render;
mod scene;
mod story;
mod text;

use board::*;
use play::*;
use render::{H, W};
use std::time::Instant;

fn main() {
    lang::load();
    let Some(text) = text::Text::load() else {
        eprintln!("日本語の文字の形が見つかりません");
        std::process::exit(1);
    };
    let scene = scene::Scene::new(text);
    match std::env::args().nth(1).as_deref() {
        Some("--shots") => shots(scene, &std::env::args().nth(2).unwrap_or("target/shots".into())),
        Some("--ending") => ending(scene, &std::env::args().nth(2).unwrap_or("target/ending".into())),
        Some("--story") => story(scene, &std::env::args().nth(2).unwrap_or("target/story".into())),
        Some("--bench") => bench(scene),
        Some("--songs") => songs(&std::env::args().nth(2).unwrap_or("target/songs".into())),
        _ => host::play(scene),
    }
}

/// 最高点と、続きの記録。
struct Store(u32);
impl Store {
    fn load(g: &mut Game) -> Store {
        g.intro = intro::Intro::opening();
        g.best = std::fs::read_to_string(data("best")).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        g.resume = std::fs::read_to_string(data("run")).ok().map(|s| s.trim().to_string()).filter(|s| Game::saved_stage(s).is_some());
        Store(g.best)
    }
    fn keep(&mut self, g: &mut Game) {
        if g.best > self.0 {
            self.0 = g.best;
            write(data("best"), &g.best.to_string());
        }
        match g.save.take() {
            Some(Some(line)) => write(data("run"), &line),
            Some(None) => {
                let _ = std::fs::remove_file(data("run"));
            }
            None => {}
        }
    }
}
/// 書きかけで壊れないよう、別名で書いてから名前を変える。
fn write(p: std::path::PathBuf, s: &str) {
    let tmp = p.with_extension("new");
    let _ = std::fs::create_dir_all(p.parent().unwrap()).and_then(|_| std::fs::write(&tmp, s)).and_then(|_| std::fs::rename(&tmp, &p));
}
fn data(name: &str) -> std::path::PathBuf {
    std::path::Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(".local/share/butt-bump").join(name)
}
fn seed() -> u32 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.subsec_nanos() | 1)
}
/// 経った時間のぶんだけ、毎秒 60 回の決まった速さで進める。
fn advance(g: &mut Game, scene: &mut scene::Scene, mut audio: Option<&mut audio::Audio>, owed: &mut f32) {
    while *owed >= DT {
        *owed -= DT;
        g.step();
        let ev = std::mem::take(&mut g.fx);
        scene.update(g, &ev);
        if let Some(a) = audio.as_mut() {
            ev.iter().for_each(|e| a.event(*e));
        }
    }
    if let Some(a) = audio {
        a.follow(g);
    }
}
fn write_png(scene: &scene::Scene, path: &str) {
    let mut px = vec![0u16; W * H];
    scene.r.rgb565(&mut px);
    let rgb: Vec<u8> = px.iter().flat_map(|p| [(p >> 11 << 3) as u8, (p >> 5 << 2) as u8, (p << 3) as u8]).collect();
    let mut e = png::Encoder::new(std::fs::File::create(path).unwrap(), W as u32, H as u32);
    e.set_color(png::ColorType::Rgb);
    e.write_header().unwrap().write_image_data(&rgb).unwrap();
}

/// 自動で遊ばせる。1 コマごとに `each` を呼ぶ。
fn auto(mut g: Game, frames: usize, mut each: impl FnMut(&Game, &[Fx])) {
    for _ in 0..frames {
        let wait = match g.phase {
            Phase::Title => 1.0,
            Phase::Board => 0.0,
            _ => 0.9,
        };
        if !g.busy() && g.t > wait {
            match g.phase {
                Phase::Board => g.cmd(Cmd::Act(bot::choose(&g.b, &bot::Mind { fight: 14.0, ..bot::PLAIN }).0)),
                Phase::Win if g.t > 1.5 => return,
                _ => g.cmd(Cmd::Space),
            }
        }
        g.step();
        let ev = std::mem::take(&mut g.fx);
        each(&g, &ev);
    }
}

/// 自動で遊ばせて、場面ごとに画像を書き出す。
fn shots(mut scene: scene::Scene, dir: &str) {
    std::fs::create_dir_all(dir).unwrap();
    for (who, name) in [(None, "wombat"), (Some(Kind::Fox), "fox"), (Some(Kind::Dingo), "dingo"), (Some(Kind::Eagle), "eagle")] {
        for (i, (mood, turn)) in [(0, 2.6), (0, 0.6), (0, 1.57), (1, 2.6), (2, 2.6), (3, 2.6)].into_iter().enumerate() {
            scene.cast(who, mood, turn);
            write_png(&scene, &format!("{dir}/cast_{name}{i}.png"));
        }
    }
    let mut seen = std::collections::HashSet::new();
    let mut n = 0;
    for (i, seed) in [5, 9, 14].into_iter().enumerate() {
        // 言葉ごとに別の回を遊ばせ、同じ場面も撮り直す
        lang::set(i);
        seen.clear();
        auto(Game::new(seed), 6000, |g, ev| {
            scene.update(g, ev);
            let idle = !g.busy() && g.phase == Phase::Board;
            let mut keys: Vec<String> = ev.iter().map(|e| format!("{e:?}").split('(').next().unwrap().to_string()).collect();
            if idle && g.b.turn % 6 == 0 {
                keys.push(format!("idle{}_{}", g.b.stage, g.b.turn));
            }
            if g.phase != Phase::Board && g.t > 0.7 {
                keys.push(format!("{:?}", g.phase));
            }
            keys.retain(|k| seen.insert(k.clone()));
            if let Some(k) = keys.first() {
                scene.draw(g);
                write_png(&scene, &format!("{dir}/{i}_{n:02}_{k}.png"));
                n += 1;
            }
        });
    }
    // タイトル画面のひと回り
    for i in 0..3 {
        lang::set(i);
        let mut g = Game::new(5);
        for f in 0..60 * 130 {
            g.step();
            let ev = std::mem::take(&mut g.fx);
            scene.update(&g, &ev);
            if f % 110 == 45 || (f < 480 && f % 24 == 0) {
                scene.draw(&g);
                write_png(&scene, &format!("{dir}/xx_{i}_{f:04}.png"));
            }
        }
    }
    // 土地ごとの始めと、親分の面
    for (i, stage) in [6, 11, 16, 21, 26, 5, 30].into_iter().enumerate() {
        lang::set(i % 3);
        let mut b = board::Board::new(7);
        while b.stage + 1 < stage {
            b.next_stage();
        }
        let mut g = Game::new(5);
        g.resume = Some(format!("4321 {}", b.pack()));
        while !scene.blink() {
            scene.update(&g, &[]);
        }
        scene.draw(&g);
        write_png(&scene, &format!("{dir}/yy_title{i}.png"));
        g.cmd(Cmd::Space);
        for f in 0..240 {
            g.step();
            let ev = std::mem::take(&mut g.fx);
            scene.update(&g, &ev);
            if f == 30 || f == 230 {
                scene.draw(&g);
                write_png(&scene, &format!("{dir}/yy_land{i}_{f}.png"));
            }
        }
    }
    for i in 0..3 {
        lang::set(i);
        let mut g = Game::new(5);
        scene.draw(&g);
        write_png(&scene, &format!("{dir}/zz_title{i}.png"));
        g.cmd(Cmd::Space);
        g.cmd(Cmd::Help);
        scene.draw(&g);
        write_png(&scene, &format!("{dir}/zz_help{i}.png"));
        g.help = false;
        // デモの場面
        let mut d = Game::new(9);
        d.cmd(Cmd::Act(Act::Dig));
        for f in 0..500 {
            d.step();
            let ev = std::mem::take(&mut d.fx);
            scene.update(&d, &ev);
            if f > 300 && d.thought.is_some() {
                break;
            }
        }
        scene.draw(&d);
        write_png(&scene, &format!("{dir}/zz_demo{i}.png"));
        // まとめて倒せる場面と、3 匹倒したところ
        const E: &str = ".......";
        let mut b = board::map([".~.....", ".f.....", "fof~...", "~......", "..@....", "..o....", "+.....+"]);
        (b.stage, b.hp, b.need) = (12, 2, 2);
        let mut c = Game::lesson(b);
        c.cmd(Cmd::Act(Act::Go(2)));
        for _ in 0..60 {
            c.step();
            let ev = std::mem::take(&mut c.fx);
            scene.update(&c, &ev);
        }
        scene.draw(&c);
        write_png(&scene, &format!("{dir}/zz_combo{i}.png"));
        let mut b = board::map([E, "...@...", "...f...", "...f...", "...#...", E, "+.....+"]);
        b.stage = 12;
        let mut c = Game::lesson(b);
        for _ in 0..20 {
            c.step();
            scene.update(&c, &[]);
        }
        scene.draw(&c);
        write_png(&scene, &format!("{dir}/zz_double{i}.png"));
        // 朝の場面
        g.b.turn = g.b.dawn();
        scene.update(&g, &[Fx::Dawn]);
        (0..14).for_each(|_| scene.update(&g, &[]));
        scene.draw(&g);
        write_png(&scene, &format!("{dir}/zz_dawn{i}.png"));
        (0..90).for_each(|_| scene.update(&g, &[]));
        g.phase = Phase::Lose;
        g.t = 2.0;
        scene.draw(&g);
        write_png(&scene, &format!("{dir}/zz_lose{i}.png"));
        g.phase = Phase::Win;
        scene.draw(&g);
        write_png(&scene, &format!("{dir}/zz_win{i}.png"));
        g.phase = Phase::Perk;
        for (n, o) in board::PERKS.chunks(3).enumerate() {
            g.b.gain(o[0]);
            g.offer = [o[0], o[1], o[2]];
            scene.draw(&g);
            write_png(&scene, &format!("{dir}/zz_perk{i}{n}.png"));
        }
    }
}

/// 物語を、半秒ごとに画像へ書き出す。
fn story(mut scene: scene::Scene, dir: &str) {
    std::fs::create_dir_all(dir).unwrap();
    let mut g = Game::new(5);
    g.intro = intro::Intro::opening();
    for f in 0.. {
        g.step();
        let ev = std::mem::take(&mut g.fx);
        scene.update(&g, &ev);
        if g.intro.page() != intro::Page::Story {
            return;
        }
        if f % 30 == 15 {
            lang::set(f / 30 % 3);
            scene.draw(&g);
            write_png(&scene, &format!("{dir}/{:04}.png", f * 100 / 60));
        }
    }
}
/// 締めくくりを、半秒ごとに画像へ書き出す。言葉は 1 コマずつ替える。
fn ending(mut scene: scene::Scene, dir: &str) {
    std::fs::create_dir_all(dir).unwrap();
    let mut g = Game::new(5);
    g.phase = Phase::Ending;
    g.t = 0.0;
    let mut f = 0;
    while g.phase == Phase::Ending {
        g.step();
        let ev = std::mem::take(&mut g.fx);
        scene.update(&g, &ev);
        if f % 30 == 15 {
            lang::set(f / 30 % 3);
            scene.draw(&g);
            write_png(&scene, &format!("{dir}/{:04}.png", f * 100 / 60));
        }
        f += 1;
    }
}

/// 曲を wav に書き出す。
fn songs(dir: &str) {
    std::fs::create_dir_all(dir).unwrap();
    for (k, boss) in (0..music::SONGS).map(|k| (k, false)).chain([(1, true), (6, true)]) {
        let t = Instant::now();
        let v = music::render(k, boss);
        println!("曲 {k} 親分 {boss}: {:.1} 秒ぶんを {:.2} 秒で作った", v.len() as f32 / music::RATE, t.elapsed().as_secs_f32());
        let (n, rate) = (v.len() as u32 * 2, music::RATE as u32);
        let mut b: Vec<u8> = b"RIFF".to_vec();
        for x in [&(36 + n).to_le_bytes()[..], b"WAVEfmt ", &16u32.to_le_bytes(), &1u16.to_le_bytes(), &1u16.to_le_bytes(), &rate.to_le_bytes(), &(rate * 2).to_le_bytes(), &2u16.to_le_bytes(), &16u16.to_le_bytes(), b"data", &n.to_le_bytes()] {
            b.extend_from_slice(x);
        }
        b.extend(v.iter().flat_map(|x| x.to_le_bytes()));
        std::fs::write(format!("{dir}/{k}{}.wav", if boss { "_boss" } else { "" }), b).unwrap();
    }
}

fn bench(mut scene: scene::Scene) {
    let mut out = vec![0u16; W * H];
    // 画像は初めて使うときに読むので、数えるのは 1 枚描いてから
    let mut draw = |g: &Game, ev: &[Fx], into: &mut Vec<(f32, usize)>| {
        let t = Instant::now();
        scene.update(g, ev);
        scene.draw(g);
        scene.r.rgb565(&mut out);
        into.push((t.elapsed().as_secs_f32() * 1000.0, scene.r.tris));
    };
    let (mut tale, mut title, mut board) = (vec![], vec![], vec![]);
    let mut g = Game::new(5);
    for f in 0..60 * 130 {
        g.step();
        let ev = std::mem::take(&mut g.fx);
        if f % 6 == 0 {
            draw(&g, &ev, if g.intro.page() == intro::Page::Story { &mut tale } else { &mut title });
        }
    }
    auto(Game::new(5), 1500, |g, ev| draw(g, ev, &mut board));
    // 敵がいちばん多い、最後の土地
    let mut deep = vec![];
    for seed in 1..=3 {
        let mut b = board::Board::new(seed);
        while b.stage + 1 < STAGES {
            b.next_stage();
        }
        let mut g = Game::new(seed);
        g.resume = Some(format!("0 {}", b.pack()));
        g.cmd(Cmd::Space);
        auto(g, 400, |g, ev| draw(g, ev, &mut deep));
    }
    let mut last = vec![];
    let mut g = Game::new(5);
    g.phase = Phase::Ending;
    while g.phase == Phase::Ending {
        g.step();
        let ev = std::mem::take(&mut g.fx);
        if (g.t / DT).round() as i32 % 3 == 0 {
            draw(&g, &ev, &mut last);
        }
    }
    for (name, mut all) in [("物語", tale), ("タイトル", title), ("盤", board), ("最後の面", deep), ("締めくくり", last)] {
        let first = all.remove(0).0;
        let n = all.len();
        let (sum, tris) = all.iter().fold((0.0, 0), |(s, t), a| (s + a.0, t.max(a.1)));
        let late = all.iter().filter(|a| a.0 > 33.3).count();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (most, worst) = (all[n * 99 / 100].0, all[n - 1].0);
        println!("{name}: {n} コマ 平均 {:.1} ms 99% は {most:.1} ms 以下 最大 {worst:.1} ms 遅れ {late} コマ 1 枚目 {first:.0} ms 三角形は最大 {tris}", sum / n as f32);
    }
}
