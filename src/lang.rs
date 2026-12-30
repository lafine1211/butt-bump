//! 表示の言葉。日本語・英語・中国語(簡体字)。
use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};

static NOW: AtomicU8 = AtomicU8::new(0);
const CODES: [&str; 3] = ["ja", "en", "zh"];

pub fn now() -> usize {
    NOW.load(Ordering::Relaxed) as usize
}
pub fn set(i: usize) {
    NOW.store(i as u8 % 3, Ordering::Relaxed);
}
/// いまの言葉の文を選ぶ。
pub fn l(ja: &'static str, en: &'static str, zh: &'static str) -> &'static str {
    [ja, en, zh][now()]
}
/// 文の中の {} を、順に埋める。
pub fn fill(s: &str, with: &[&dyn std::fmt::Display]) -> String {
    let mut out = s.to_string();
    for w in with {
        out = out.replacen("{}", &w.to_string(), 1);
    }
    out
}
fn path() -> PathBuf {
    std::path::Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(".config/butt-bump/lang")
}
/// 前に選んだ言葉。なければ、本体の設定に合わせる。
pub fn load() {
    let saved = std::fs::read_to_string(path()).ok().and_then(|s| CODES.iter().position(|c| s.trim() == *c));
    set(saved.unwrap_or_else(|| pick(&system())));
}
/// 本体の言葉("ja_JP.UTF-8"、"zh-Hans-JP" など)から選ぶ。日本語と中国語のほかは、すべて英語。
fn pick(name: &str) -> usize {
    match name.split(['_', '-', '.', '@']).next() {
        Some("ja") => 0,
        Some("zh") => 2,
        _ => 1,
    }
}
/// 本体の言葉。Mac では、いちばん上に置いた言語。
#[cfg(target_os = "macos")]
fn system() -> String {
    let out = std::process::Command::new("/usr/bin/defaults").args(["read", "-g", "AppleLanguages"]).output();
    // ("ja-JP", "en-JP") の形で返る
    let text = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    text.trim_matches(|c: char| !c.is_ascii_alphabetic()).to_string()
}
#[cfg(not(target_os = "macos"))]
fn system() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty())).unwrap_or_default()
}
/// 次の言葉に切り替えて、覚えておく。
pub fn next() {
    set(now() + 1);
    let p = path();
    let _ = std::fs::create_dir_all(p.parent().unwrap()).and_then(|_| std::fs::write(&p, CODES[now()]));
}

#[cfg(test)]
mod tests {
    #[test]
    fn follows_the_system_language() {
        for (name, want) in [
            ("ja_JP.UTF-8", 0),
            ("ja-JP\",\n    \"en-JP", 0),
            ("zh_CN.UTF-8", 2),
            ("zh-Hant-TW", 2),
            ("en_US.UTF-8", 1),
            ("fr_FR.UTF-8", 1),
            ("ko-KR", 1),
            ("C.UTF-8", 1),
            ("POSIX", 1),
            ("", 1),
        ] {
            assert_eq!(super::pick(name), want, "{name}");
        }
        #[cfg(target_os = "macos")]
        assert!(super::system().starts_with(|c: char| c.is_ascii_lowercase()));
    }
}
