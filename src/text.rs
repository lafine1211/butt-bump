//! 文字。同じ文は、描いた形を覚えておいて使い回す。
use crate::lang;
use crate::math::*;
use crate::render::*;
use ab_glyph::{point, Font, FontRef, PxScale, ScaleFont};
use std::cell::RefCell;
use std::collections::HashMap;

/// 描いた文の形。位置は、左上からのずれ。
struct Shape {
    w: usize,
    /// ふちと中身の濃さ
    a: Vec<(u8, u8)>,
}
/// ふちのぶんの余白
const PAD: usize = 4;

pub struct Text {
    /// 言葉ごとの字形。漢字の形が、日本語と中国語で違う
    fonts: [FontRef<'static>; 3],
    seen: RefCell<HashMap<(String, u32, usize), Shape>>,
}

#[cfg(target_os = "linux")]
fn open(p: &str) -> Option<&'static [u8]> {
    use std::os::fd::AsRawFd;
    let f = std::fs::File::open(p).ok()?;
    let n = f.metadata().ok()?.len() as usize;
    // 19 MB を全部は読まず、使う所だけを読み込む
    let m = unsafe { libc::mmap(std::ptr::null_mut(), n, libc::PROT_READ, libc::MAP_PRIVATE, f.as_raw_fd(), 0) };
    (m != libc::MAP_FAILED).then(|| unsafe { std::slice::from_raw_parts(m as *const u8, n) })
}
#[cfg(not(target_os = "linux"))]
fn open(p: &str) -> Option<&'static [u8]> {
    Some(Box::leak(std::fs::read(p).ok()?.into_boxed_slice()))
}

impl Text {
    pub fn load() -> Option<Text> {
        let get = |p: &str, i: u32| FontRef::try_from_slice_and_index(open(p)?, i).ok();
        const NOTO: &str = "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc";
        let ja = get("/System/Library/Fonts/ヒラギノ丸ゴ ProN W4.ttc", 0).or_else(|| get(NOTO, 0))?;
        let zh = get("/System/Library/Fonts/Hiragino Sans GB.ttc", 0).or_else(|| get(NOTO, 2)).unwrap_or(ja.clone());
        Some(Text { fonts: [ja.clone(), ja, zh], seen: Default::default() })
    }
    pub fn width(&self, s: &str, size: f32) -> f32 {
        let font = &self.fonts[lang::now()];
        let f = font.as_scaled(PxScale::from(size));
        s.chars().map(|c| f.h_advance(font.glyph_id(c))).sum()
    }
    fn shape(&self, s: &str, size: f32) -> Shape {
        let font = &self.fonts[lang::now()];
        let f = font.as_scaled(PxScale::from(size));
        let w = self.width(s, size).ceil() as usize + PAD * 2;
        let h = (f.height() * 1.1).ceil() as usize + PAD * 2;
        let mut fill = vec![0.0f32; w * h];
        let mut x = PAD as f32;
        for ch in s.chars() {
            let id = font.glyph_id(ch);
            if let Some(o) = font.outline_glyph(id.with_scale_and_position(size, point(x, PAD as f32 + f.ascent()))) {
                let b = o.px_bounds();
                o.draw(|gx, gy, k| {
                    let (px, py) = (b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32);
                    if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
                        let q = &mut fill[py as usize * w + px as usize];
                        *q = q.max(k.min(1.0));
                    }
                });
            }
            x += f.h_advance(id);
        }
        // まわりの濃さを集めて、ふちにする
        let r = if size > 20.0 { 2i32 } else { 1 };
        let mut a = vec![(0, 0); w * h];
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let mut e = 0.0f32;
                for dy in -r..=r {
                    for dx in -r..=r {
                        let (px, py) = (x + dx, y + dy);
                        if px >= 0 && py >= 0 && px < w as i32 && py < h as i32 {
                            let far = if dx * dx + dy * dy > r * r { 0.6 } else { 1.0 };
                            e = e.max(fill[py as usize * w + px as usize] * far);
                        }
                    }
                }
                let i = y as usize * w + x as usize;
                a[i] = ((e * 235.0) as u8, (fill[i] * 255.0) as u8);
            }
        }
        Shape { w, a }
    }
    /// 黒いふちのついた文字。`align` は 0 が左、0.5 が中央、1 が右。
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, r: &mut Render, x: f32, y: f32, align: f32, s: &str, size: f32, c: V3) {
        let mut seen = self.seen.borrow_mut();
        if seen.len() > 160 {
            seen.clear();
        }
        let m = seen.entry((s.to_string(), size.to_bits(), lang::now())).or_insert_with(|| self.shape(s, size));
        let wide = (m.w - PAD * 2) as f32;
        let (x0, y0) = ((x - wide * align).round() as i32 - PAD as i32, y.round() as i32 - PAD as i32);
        const EDGE: V3 = v(0.03, 0.03, 0.08);
        for (i, (e, f)) in m.a.iter().enumerate() {
            if *e > 0 {
                let (px, py) = (x0 + (i % m.w) as i32, y0 + (i / m.w) as i32);
                r.put(px, py, EDGE, *e as f32 / 255.0);
                r.put(px, py, c, *f as f32 / 255.0);
            }
        }
    }
    /// 幅 `max` に収まる大きさで描く。
    #[allow(clippy::too_many_arguments)]
    pub fn fit(&self, r: &mut Render, x: f32, y: f32, align: f32, s: &str, size: f32, max: f32, c: V3) {
        let k = (max / self.width(s, size)).min(1.0);
        self.draw(r, x, y + size * (1.0 - k) * 0.5, align, s, size * k, c);
    }
}
