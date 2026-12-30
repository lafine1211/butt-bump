//! CardputerZERO の画面とキー。
use crate::board::Act;
use crate::play::*;
use crate::render::{H, W};
use crate::{advance, audio, scene, seed, Store};
use std::fs::{File, OpenOptions};
use std::io::Read;
use std::os::unix::fs::{FileExt, OpenOptionsExt};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

static STOP: AtomicBool = AtomicBool::new(false);
extern "C" fn on_signal(_: libc::c_int) {
    STOP.store(true, Ordering::Relaxed);
}

fn command(code: u16) -> Option<Cmd> {
    Some(match code {
        33 | 103 => Cmd::Act(Act::Go(0)), // 上(F)
        46 | 106 => Cmd::Act(Act::Go(1)), // 右(C)
        45 | 108 => Cmd::Act(Act::Go(2)), // 下(X)
        44 | 105 => Cmd::Act(Act::Go(3)), // 左(Z)
        57 | 28 => Cmd::Space,
        30 => Cmd::Act(Act::Cube),
        32 => Cmd::Act(Act::Dig),
        17 => Cmd::Act(Act::Wait),
        22 | 14 => Cmd::Undo,
        35 => Cmd::Help,
        19 => Cmd::Restart,
        49 => Cmd::New,
        38 => Cmd::Lang,
        _ => return None,
    })
}
fn keyboard() -> String {
    let all = std::fs::read_to_string("/proc/bus/input/devices").unwrap_or_default();
    let ev = all.split("\n\n").find(|b| b.contains("tca8418")).and_then(|b| b.split_whitespace().find(|t| t.starts_with("event")));
    format!("/dev/input/{}", ev.unwrap_or("event3"))
}
/// 押されたキーの番号。1 件は 24 バイト。
fn pressed(f: &mut File) -> Vec<u16> {
    let (mut out, mut b) = (vec![], [0u8; 24 * 16]);
    while let Ok(n) = f.read(&mut b) {
        if n == 0 {
            break;
        }
        for e in b[..n].chunks_exact(24) {
            let u = |i: usize| u16::from_le_bytes([e[i], e[i + 1]]);
            if u(16) == 1 && u(20) == 1 {
                out.push(u(18));
            }
        }
    }
    out
}

pub fn play(mut scene: scene::Scene) {
    // 確認のために、別のファイルを画面とキーの代わりにできる
    let env = |k: &str| std::env::var(k).ok();
    let fb = OpenOptions::new().write(true).open(env("BUTT_BUMP_FB").unwrap_or("/dev/fb0".into())).unwrap_or_else(|e| {
        eprintln!("画面(/dev/fb0)を開けません: {e}");
        std::process::exit(1)
    });
    let mut keys = OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(env("BUTT_BUMP_KEYS").unwrap_or_else(keyboard)).unwrap_or_else(|e| {
        eprintln!("キーボードを開けません: {e}");
        std::process::exit(1)
    });
    let stride = std::fs::read_to_string("/sys/class/graphics/fb0/stride").ok().and_then(|s| s.trim().parse().ok()).unwrap_or(W * 2);
    for s in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
        // 記録を書いている途中で切れないよう、印だけ付けて普通に終わる
        unsafe { libc::signal(s, on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t) };
    }
    let mut audio = audio::Audio::new();
    let mut g = Game::new(seed());
    let mut store = Store::load(&mut g);
    let (mut out, mut bytes) = (vec![0u16; W * H], vec![0u8; stride * H]);
    let (mut last, mut owed) = (Instant::now(), 0.0f32);
    while !STOP.load(Ordering::Relaxed) {
        for k in pressed(&mut keys) {
            match k {
                16 => return,             // 終了(Q)
                1 if g.help => g.help = false, // 説明を閉じる(Esc)
                1 if g.demo => g.cmd(Cmd::Space),
                1 => return,
                50 => {
                    if let Some(a) = audio.as_mut() {
                        let n = a.hush();
                        g.hushed(n);
                    }
                }
                _ => {
                    if let Some(c) = command(k) {
                        g.cmd(c);
                    }
                }
            }
        }
        let now = Instant::now();
        owed = (owed + (now - last).as_secs_f32()).min(0.12);
        last = now;
        advance(&mut g, &mut scene, audio.as_mut(), &mut owed);
        store.keep(&mut g);
        scene.draw(&g);
        scene.r.rgb565(&mut out);
        for (row, line) in bytes.chunks_mut(stride).zip(out.chunks(W)) {
            row.chunks_exact_mut(2).zip(line).for_each(|(b, p)| b.copy_from_slice(&p.to_le_bytes()));
        }
        let _ = fb.write_all_at(&bytes, 0);
        // 毎秒 30 コマまで
        if let Some(rest) = Duration::from_millis(33).checked_sub(now.elapsed()) {
            std::thread::sleep(rest);
        }
    }
}
