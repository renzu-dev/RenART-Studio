use crate::{draw::Surface, win::*};
use renart_core::{composite, layout::*, Blend, Image, Result};
use std::collections::HashMap;
#[cfg_attr(windows, link(name = "gdi32"))]
extern "system" {
    fn GetTextExtentPoint32W(dc: H, text: P, n: i32, out: *mut Pt) -> i32;
    fn ExtTextOutW(
        dc: H,
        x: i32,
        y: i32,
        opts: u32,
        clip: *const R,
        text: P,
        len: u32,
        dx: *const i32,
    ) -> i32;
    fn SetTextAlign(dc: H, align: u32) -> u32;
}
pub struct Metrics {
    dc: Surface,
    fonts: [H; 6],
    widths: HashMap<(usize, char), f32>,
}
impl Drop for Metrics {
    fn drop(&mut self) {
        for f in self.fonts {
            unsafe {
                DeleteObject(f);
            }
        }
    }
}
impl Metrics {
    pub fn new() -> Result<Self> {
        let dc = Surface::new(1, 1)?;
        Ok(Self {
            dc,
            fonts: std::array::from_fn(|i| {
                font(FONTS[i / 2], 1000, if i % 2 == 1 { 700 } else { 400 })
            }),
            widths: HashMap::new(),
        })
    }
    pub fn advance(&mut self, s: Style, c: char) -> f32 {
        let i = s.face as usize * 2 + usize::from(s.bold);
        let dc = self.dc.dc;
        *self.widths.entry((i, c)).or_insert_with(|| unsafe {
            let mut buf = [0; 2];
            let t = c.encode_utf16(&mut buf);
            let old = SelectObject(dc, self.fonts[i]);
            let mut size = Pt { x: 0, y: 0 };
            GetTextExtentPoint32W(dc, t.as_ptr(), t.len() as i32, &mut size);
            SelectObject(dc, old);
            size.x.max(1) as f32 / 1000.
        })
    }
    pub fn flow(&mut self, b: &Book) -> Flow {
        b.compose(|s, c| self.advance(s, c))
    }
    fn line(&mut self, s: &Surface, run: (&str, Style, u32), origin: (f32, f32), k: f32, clip: R) {
        let (text, style, ink) = run;
        if text.is_empty() {
            return;
        }
        let mut steps = Vec::with_capacity(text.len());
        let mut pen = 0f32;
        for ch in text.chars() {
            let next = pen + self.advance(style, ch) * style.size * k;
            steps.push(next.round() as i32 - pen.round() as i32);
            if ch.len_utf16() > 1 {
                steps.push(0)
            }
            pen = next
        }
        let t = wide(text);
        unsafe {
            let f = font(
                FONTS[style.face as usize],
                (style.size * k).round().max(1.) as i32,
                if style.bold { 700 } else { 400 },
            );
            let old = SelectObject(s.dc, f);
            let align = SetTextAlign(s.dc, 24);
            SetTextColor(s.dc, rgb(ink));
            ExtTextOutW(
                s.dc,
                (origin.0 * k).round() as i32,
                (origin.1 * k).round() as i32,
                4,
                &clip,
                t.as_ptr(),
                steps.len() as u32,
                steps.as_ptr(),
            );
            SetTextAlign(s.dc, align);
            SelectObject(s.dc, old);
            DeleteObject(f);
        }
    }
    pub fn page(&mut self, b: &Book, p: usize, flow: &Flow, k: f32) -> Result<Image> {
        let w = (b.w * k).round().max(1.) as u32;
        let h = (b.h * k).round().max(1.) as u32;
        renart_core::area(w, h)?;
        let mut s = Surface::new(w as i32, h as i32)?;
        let full = rect(0, 0, s.w, s.h);
        s.fill(full, 0xffffff);
        for f in &b.pages[p] {
            let r = f.rect;
            let clip = R {
                l: (r.x * k).round() as i32,
                t: (r.y * k).round() as i32,
                r: ((r.x + r.w) * k).round() as i32,
                b: ((r.y + r.h) * k).round() as i32,
            };
            if clip.w() <= 0 || clip.h() <= 0 {
                continue;
            }
            match &f.content {
                Content::Block => s.fill(clip, f.ink),
                Content::Photo { .. } => {
                    let (d, im) = f.image_rect().unwrap();
                    let image = rect(
                        (d.x * k).round() as i32,
                        (d.y * k).round() as i32,
                        (d.w * k).round().max(1.) as i32,
                        (d.h * k).round().max(1.) as i32,
                    );
                    let cut = R {
                        l: clip.l.max(image.l),
                        t: clip.t.max(image.t),
                        r: clip.r.min(image.r),
                        b: clip.b.min(image.b),
                    };
                    s.shade(cut, |x, y, bg| {
                        let c = im.scaled(
                            (x + cut.l - image.l) as u32,
                            (y + cut.t - image.t) as u32,
                            image.w() as u32,
                            image.h() as u32,
                        );
                        if c >> 24 == 255 {
                            c
                        } else {
                            composite(bg | 0xff000000, c, 255, Blend::Normal)
                        }
                    })
                }
                Content::Text { story, style } => {
                    let body = &b.stories[story];
                    for line in &flow.frames[&f.id].lines {
                        self.line(
                            &s,
                            (&body[line.range.clone()], *style, f.ink),
                            (line.x, line.y),
                            k,
                            clip,
                        )
                    }
                }
            }
        }
        if b.numbers {
            self.line(
                &s,
                (
                    &format!("{:02}", p + 1),
                    Style {
                        size: 10.,
                        ..Style::default()
                    },
                    0x383838,
                ),
                (b.w - 34., b.h - 14.),
                k,
                full,
            )
        }
        s.capture()
    }
}
