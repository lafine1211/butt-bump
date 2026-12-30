//! パソコンの窓。
use crate::board::Act;
use crate::play::*;
use crate::render::{H, W};
use crate::{advance, audio, scene, seed, Store};
use minifb::{Key, KeyRepeat, Scale, Window, WindowOptions};
use std::time::{Duration, Instant};

fn command(k: Key) -> Option<Cmd> {
    Some(match k {
        Key::Up | Key::F => Cmd::Act(Act::Go(0)),
        Key::Right | Key::C => Cmd::Act(Act::Go(1)),
        Key::Down | Key::X => Cmd::Act(Act::Go(2)),
        Key::Left | Key::Z => Cmd::Act(Act::Go(3)),
        Key::Space | Key::Enter => Cmd::Space,
        Key::A => Cmd::Act(Act::Cube),
        Key::D => Cmd::Act(Act::Dig),
        Key::W => Cmd::Act(Act::Wait),
        Key::U | Key::Backspace => Cmd::Undo,
        Key::H => Cmd::Help,
        Key::R => Cmd::Restart,
        Key::N => Cmd::New,
        Key::L => Cmd::Lang,
        _ => return None,
    })
}

pub fn play(mut scene: scene::Scene) {
    let opt = WindowOptions { scale: Scale::X4, ..WindowOptions::default() };
    let mut win = Window::new("おしりドン！", W, H, opt).expect("窓を開けません");
    win.set_target_fps(0);
    let mut audio = audio::Audio::new();
    let mut g = Game::new(seed());
    let mut store = Store::load(&mut g);
    let (mut out, mut shown) = (vec![0u16; W * H], vec![0u32; W * H]);
    let (mut last, mut owed) = (Instant::now(), 0.0f32);
    while win.is_open() && !win.is_key_down(Key::Q) {
        for k in win.get_keys_pressed(KeyRepeat::No) {
            if k == Key::Escape {
                if !g.demo && !g.help {
                    return;
                }
                g.cmd(Cmd::Space);
                continue;
            }
            if k == Key::M {
                if let Some(a) = audio.as_mut() {
                    let n = a.hush();
                    g.hushed(n);
                }
            } else if let Some(c) = command(k) {
                g.cmd(c);
            }
        }
        // 動きは、画面の速さに関係なく毎秒 60 回進める
        owed = (owed + last.elapsed().as_secs_f32()).min(0.1);
        last = Instant::now();
        advance(&mut g, &mut scene, audio.as_mut(), &mut owed);
        store.keep(&mut g);
        scene.draw(&g);
        scene.r.rgb565(&mut out);
        for (s, p) in shown.iter_mut().zip(&out) {
            let (r, g, b) = ((p >> 11) as u32, (p >> 5 & 63) as u32, (p & 31) as u32);
            *s = (r << 3 | r >> 2) << 16 | (g << 2 | g >> 4) << 8 | (b << 3 | b >> 2);
        }
        if win.update_with_buffer(&shown, W, H).is_err() {
            break;
        }
        if let Some(rest) = Duration::from_micros(16_000).checked_sub(last.elapsed()) {
            std::thread::sleep(rest);
        }
    }
}
