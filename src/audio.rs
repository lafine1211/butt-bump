//! 音は、起動のときに計算で作る。
use crate::board::Tile;
use crate::music;
use crate::play::{Fx, Game, Phase};
use crate::math::Rng;
#[cfg(not(target_os = "linux"))]
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::f32::consts::{PI, TAU};
use std::sync::{Arc, Mutex};

struct Voice {
    pcm: Arc<Vec<f32>>,
    pos: f32,
    pitch: f32,
    vol: f32,
}
/// 鳴らしている曲。
struct Tune {
    pcm: Arc<Vec<i16>>,
    /// できあがって、入れ替わるのを待つ曲
    next: Option<Arc<Vec<i16>>>,
    pos: f64,
    /// 出力の 1 点で進む量
    step: f64,
    vol: f32,
    /// 向かう大きさ
    to: f32,
}
impl Tune {
    fn next(&mut self) -> f32 {
        let to = if self.next.is_some() { 0.0 } else { self.to };
        let k = (self.step as f32) / (music::RATE * 0.35);
        self.vol += (to - self.vol).clamp(-k, k);
        if self.vol <= 0.0 {
            // 消えてから入れ替え、頭から鳴らす
            if let Some(n) = self.next.take() {
                (self.pcm, self.pos) = (n, 0.0);
            }
            return 0.0;
        }
        let n = self.pcm.len();
        if n == 0 {
            return 0.0;
        }
        let i = self.pos as usize;
        let (a, b, f) = (self.pcm[i % n] as f32, self.pcm[(i + 1) % n] as f32, self.pos.fract() as f32);
        self.pos = (self.pos + self.step) % n as f64;
        (a + (b - a) * f) / 32768.0 * self.vol
    }
}
struct Mixer {
    voices: Vec<Voice>,
    tune: Tune,
}
impl Mixer {
    fn new(rate: f32) -> Arc<Mutex<Mixer>> {
        let tune = Tune { pcm: Default::default(), next: None, pos: 0.0, step: (music::RATE / rate) as f64, vol: 0.0, to: 0.0 };
        Arc::new(Mutex::new(Mixer { voices: vec![], tune }))
    }
    /// 鳴っている音を混ぜて、次の 1 点を返す。
    fn mix(&mut self) -> f32 {
        let mut s = self.tune.next();
        for q in self.voices.iter_mut() {
            s += q.pcm.get(q.pos as usize).copied().unwrap_or(0.0) * q.vol;
            q.pos += q.pitch;
        }
        (s * 0.8).tanh()
    }
    fn sweep(&mut self) {
        self.voices.retain(|q| (q.pos as usize) < q.pcm.len());
    }
}
/// 曲の大きさ。効果音がよく聞こえるよう、控えめにする。
const MUSIC: f32 = 0.42;

/// 長さと、時刻から波の値を返す式で作る。
fn make(rate: f32, secs: f32, mut f: impl FnMut(f32, &mut Rng) -> f32) -> Arc<Vec<f32>> {
    let mut r = Rng(4242);
    let n = (rate * secs) as usize;
    Arc::new((0..n).map(|i| f(i as f32 / rate, &mut r) * ((n - i) as f32 / (rate * 0.01)).min(1.0)).collect())
}
fn noise(r: &mut Rng) -> f32 {
    r.f() * 2.0 - 1.0
}
/// 高さが `a` から `b` へ下がる音の、時刻 `t` での位相。
fn slide(t: f32, a: f32, b: f32, k: f32) -> f32 {
    TAU * (b * t + (a - b) * (1.0 - (-k * t).exp()) / k)
}

pub struct Audio {
    #[cfg(not(target_os = "linux"))]
    _stream: cpal::Stream,
    #[cfg(target_os = "linux")]
    _out: Player,
    mixer: Arc<Mutex<Mixer>>,
    /// 0 すべて鳴らす、1 曲だけ止める、2 すべて止める
    quiet: u8,
    /// 作っているところの曲
    wait: Option<std::sync::mpsc::Receiver<Arc<Vec<i16>>>>,
    /// 今の曲と、親分の面か
    song: Option<(usize, bool)>,
    bank: Vec<Arc<Vec<f32>>>,
}

pub fn bank(rate: f32) -> Vec<Arc<Vec<f32>>> {
    let notes = |list: &'static [f32], each: f32| {
        make(rate, each * list.len() as f32 + 0.25, move |t, _| {
            list.iter().enumerate().map(|(i, f)| {
                let u = t - i as f32 * each;
                if u < 0.0 { 0.0 } else { (TAU * f * u).sin().signum() * 0.10 * (-u * 9.0).exp() + (TAU * f * u).sin() * 0.25 * (-u * 6.0).exp() }
            }).sum()
        })
    };
    vec![
        // 0 ドン: 低い胴鳴りと、当たった瞬間の破裂
        make(rate, 0.45, |t, r| (slide(t, 210.0, 46.0, 22.0).sin() * 1.5 * (-t * 8.0).exp()).tanh() * 0.85 + noise(r) * 0.55 * (-t * 70.0).exp()),
        // 1 ぴったり: 金づちのような高い響き
        make(rate, 0.7, |t, _| [1.0, 2.76, 5.4].iter().map(|k| (TAU * 620.0 * k * t).sin() * (-t * (5.0 + k * 2.5)).exp()).sum::<f32>() * 0.22),
        // 2 足音
        make(rate, 0.09, |t, r| slide(t, 130.0, 60.0, 40.0).sin() * 0.5 * (-t * 45.0).exp() + noise(r) * 0.10 * (-t * 60.0).exp()),
        // 3 草を食べる
        make(rate, 0.12, |t, r| noise(r) * 0.35 * (-((t * 24.0) % 1.4) * 5.0).exp() * (-t * 14.0).exp()),
        // 4 うなり声
        make(rate, 0.5, |t, r| ((TAU * 78.0 * t).sin() + (TAU * 117.0 * t).sin() * 0.6).tanh() * (0.6 + 0.4 * (TAU * 27.0 * t).sin()) * 0.38 * (t * 14.0).min(1.0) * (1.0 - t * 1.7).max(0.0) + noise(r) * 0.03),
        // 5 お尻を振る風切り
        make(rate, 0.13, |t, r| noise(r) * 0.28 * (t * TAU * 3.8).sin().abs()),
        // 6 キャン: はじかれたディンゴ
        make(rate, 0.3, |t, _| slide(t, 1350.0, 520.0, 9.0).sin().tanh() * 0.30 * (t * 90.0).min(1.0) * (-t * 9.0).exp()),
        // 7 カチン: 硬いお尻をかんだ音
        make(rate, 0.3, |t, _| [1.0, 1.51, 2.3].iter().map(|k| (TAU * 1450.0 * k * t).sin()).sum::<f32>() * 0.20 * (-t * 22.0).exp()),
        // 8 つまずき
        make(rate, 0.22, |t, r| slide(t, 260.0, 90.0, 20.0).sin() * 0.6 * (-t * 16.0).exp() + noise(r) * 0.25 * (-t * 40.0).exp()),
        // 9 飛びかかり
        make(rate, 0.32, |t, r| (slide(t, 330.0, 760.0, 7.0).sin().tanh() * 0.20 + noise(r) * 0.07) * (t * 30.0).min(1.0) * (-t * 7.0).exp()),
        // 10 倒した、11 勝ち、12 負け、13 始まり
        notes(&[988.0, 1319.0], 0.07),
        notes(&[523.0, 659.0, 784.0, 1047.0, 784.0, 1047.0], 0.11),
        notes(&[392.0, 370.0, 349.0, 262.0], 0.17),
        notes(&[392.0, 523.0, 659.0], 0.08),
        // 14 水しぶき、15 できない、16 印にはまる、17 1 手戻す
        make(rate, 0.5, |t, r| noise(r) * 0.4 * (t * 40.0).min(1.0) * (-t * 9.0).exp() + slide(t, 300.0, 900.0, 5.0).sin() * 0.10 * (-t * 12.0).exp()),
        make(rate, 0.13, |t, _| (TAU * 150.0 * t).sin().tanh() * 0.22 * (-t * 14.0).exp()),
        notes(&[659.0, 988.0], 0.06),
        notes(&[784.0, 587.0, 440.0], 0.045),
        // 18 ゴシゴシ
        make(rate, 0.2, |t, r| noise(r) * 0.30 * (0.55 + 0.45 * (TAU * 38.0 * t).sin()) * (t / 0.2 * PI).sin()),
    ]
}

/// 音を受け取って鳴らす pw-cat。ゲームが終わると、いっしょに終わる。
#[cfg(target_os = "linux")]
struct Player(std::process::Child);
#[cfg(target_os = "linux")]
impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Audio {
    #[cfg(target_os = "linux")]
    pub fn new() -> Option<Audio> {
        use std::io::Write;
        use std::os::fd::AsRawFd;
        use std::process::{Command, Stdio};
        let mut child = Command::new("pw-cat")
            .args(["--playback", "--raw", "--format", "s16", "--rate", "48000", "--channels", "1", "--latency", "25ms", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut pipe = child.stdin.take()?;
        // 管にたまる音を短くして、押してから鳴るまでを縮める
        unsafe { libc::fcntl(pipe.as_raw_fd(), libc::F_SETPIPE_SZ, 4096) };
        let mixer = Mixer::new(48000.0);
        let m = mixer.clone();
        std::thread::spawn(move || loop {
            let mut b = [0u8; 960];
            {
                let mut m = m.lock().unwrap();
                b.chunks_exact_mut(2).for_each(|o| o.copy_from_slice(&((m.mix() * 32000.0) as i16).to_le_bytes()));
                m.sweep();
            }
            if pipe.write_all(&b).is_err() {
                return;
            }
        });
        Some(Audio { _out: Player(child), mixer, quiet: 0, song: None, wait: None, bank: bank(48000.0) })
    }
    #[cfg(not(target_os = "linux"))]
    pub fn new() -> Option<Audio> {
        let dev = cpal::default_host().default_output_device()?;
        let conf = dev.default_output_config().ok()?;
        if conf.sample_format() != cpal::SampleFormat::F32 {
            return None;
        }
        let mut conf = conf.config();
        // 押してから鳴るまでを短くする
        conf.buffer_size = cpal::BufferSize::Fixed(256);
        let (rate, ch) = (conf.sample_rate.0 as f32, conf.channels as usize);
        let mixer = Mixer::new(rate);
        let m = mixer.clone();
        let fill = move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
            let mut m = m.lock().unwrap();
            for f in out.chunks_mut(ch) {
                f.fill(m.mix());
            }
            m.sweep();
        };
        let stream = dev.build_output_stream(&conf, fill, |e| eprintln!("音: {e}"), None).ok()?;
        stream.play().ok()?;
        Some(Audio { _stream: stream, mixer, quiet: 0, song: None, wait: None, bank: bank(rate) })
    }
    /// 鳴らし方を切り替える。
    pub fn hush(&mut self) -> u8 {
        self.quiet = (self.quiet + 1) % 3;
        self.quiet
    }
    /// 場面に合う曲を流す。
    pub fn follow(&mut self, g: &Game) {
        // 最後の面を越えたら、締めくくりの曲を早めに作り始める
        let last = matches!(g.phase, Phase::Ending | Phase::Win) || g.phase == Phase::Clear && g.b.stage == crate::board::STAGES;
        let song = if g.phase == Phase::Title && g.intro.page() == crate::intro::Page::Story {
            // 物語は、乾いた土地の曲で始める
            (1, false)
        } else if g.phase == Phase::Title {
            (0, false)
        } else if last {
            (music::HOME, false)
        } else {
            (1 + g.b.land(), g.b.stage.is_multiple_of(crate::board::LAND))
        };
        if self.song != Some(song) {
            self.song = Some(song);
            // 曲を作るあいだ、画面を止めない
            let (tx, rx) = std::sync::mpsc::channel();
            self.wait = Some(rx);
            self.mixer.lock().unwrap().tune.next = None;
            std::thread::spawn(move || tx.send(Arc::new(music::render(song.0, song.1))));
        }
        let mut m = self.mixer.lock().unwrap();
        if let Some(pcm) = self.wait.as_ref().and_then(|rx| rx.try_recv().ok()) {
            m.tune.next = Some(pcm);
            self.wait = None;
        }
        // 作るのに数秒かかる端末でも途切れないよう、できるまで前の曲を続ける。結果の画面では控えめに
        m.tune.to = match g.phase {
            _ if self.quiet > 0 => 0.0,
            Phase::Lose => MUSIC * 0.35,
            Phase::Clear | Phase::Win => MUSIC * 0.6,
            _ => MUSIC,
        };
    }
    pub fn play(&self, i: usize, pitch: f32, vol: f32) {
        if self.quiet < 2 {
            self.mixer.lock().unwrap().voices.push(Voice { pcm: self.bank[i].clone(), pos: 0.0, pitch, vol });
        }
    }
    pub fn event(&self, e: Fx) {
        let p = |i, pitch, vol| self.play(i, pitch, vol);
        match e {
            Fx::Start => p(13, 1.0, 0.6),
            Fx::Step(c) => p(2, 1.0 + (c % 2) as f32 * 0.15, 0.8),
            Fx::Eat(_) => p(3, 1.0, 1.0),
            Fx::Warp(_) => p(5, 0.6, 1.0),
            Fx::Thrust => p(5, 1.2, 0.9),
            Fx::Boom(_) | Fx::Slam => p(0, 1.0, 1.2),
            Fx::Crash(_) => p(8, 1.1, 1.1),
            Fx::Yelp(_) => p(6, 1.0, 0.6),
            Fx::Ko(_, n, into) => {
                // 1 手で続けて倒すほど、響きが高くなる
                p(10, 2f32.powf((n - 1) as f32 / 6.0), 0.8);
                if into == Tile::Water {
                    p(14, 1.0, 1.0);
                }
            }
            Fx::Put(_) => p(8, 1.6, 0.6),
            Fx::Fill(_) => p(16, 1.0, 0.9),
            Fx::Splash(_) => p(14, 0.8, 1.0),
            Fx::Shatter(_) => p(8, 0.8, 1.0),
            Fx::Dig(_) => p(3, 0.6, 1.0),
            Fx::Clang(_) => p(7, 1.0, 1.0),
            Fx::Ouch(_) => {
                p(8, 0.7, 1.2);
                p(6, 0.55, 0.7);
            }
            Fx::Rub(up) => p(18, if up { 1.15 } else { 0.9 }, 0.8),
            Fx::Trot(a) => p(2, if a { 1.0 } else { 1.15 }, 0.5),
            Fx::Twinkle => p(1, 1.7, 0.6),
            Fx::Home => p(5, 0.6, 0.8),
            Fx::Miss => p(5, 1.5, 0.5),
            Fx::Swoop => p(9, 0.8, 0.9),
            Fx::Dawn => {
                p(14, 1.8, 0.7);
                p(6, 0.55, 0.6);
            }
            Fx::Soon(n) => p(1, if n == 0 { 0.6 } else { 0.8 }, 0.6),
            Fx::Open => p(1, 1.0, 0.8),
            Fx::Spawn(_) => p(4, 1.0, 0.9),
            Fx::Combo(heal) => {
                p(16, 1.25, 0.9);
                if heal {
                    p(1, 1.5, 0.7);
                }
            }
            Fx::No => p(15, 1.0, 1.0),
            Fx::Pick => p(16, 0.8, 0.9),
            Fx::Undo => p(17, 1.0, 0.7),
            Fx::Clear | Fx::Win => p(11, 1.0, 0.7),
            Fx::Lose => p(12, 1.0, 0.7),
        }
    }
}
