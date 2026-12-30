use crate::win::*;
use renart_core::{area, composite, Blend, Image, Result, Type};
use std::ptr::null_mut;
pub fn mix(a: u32, b: u32, alpha: u32) -> u32 {
    if alpha >= 255 {
        return b;
    }
    let blend = |mask| ((a & mask) * (256 - alpha) + (b & mask) * alpha) >> 8 & mask;
    blend(0xff00ff) | blend(0xff00)
}
pub const FACES: [&str; 5] = ["Impact", "Arial Black", "Segoe UI", "Georgia", "Consolas"];
pub const UI: &str = "Segoe UI";
pub const ICON: &str = "Segoe MDL2 Assets";
/// Owns a top-down 32-bit DIB. Flush GDI before touching the mapping directly.
pub struct Surface {
    pub dc: H,
    bm: H,
    old: H,
    data: *mut u32,
    pub w: i32,
    pub h: i32,
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bm);
            DeleteDC(self.dc);
        }
    }
}
impl Surface {
    pub fn new(w: i32, h: i32) -> Result<Self> {
        unsafe {
            if w <= 0 || h <= 0 || w as i64 * h as i64 > 64 * 1024 * 1024 {
                return Err("Surface is too large.".into());
            }
            let mut ptr = null_mut();
            let dc = CreateCompatibleDC(0);
            if dc == 0 {
                return Err("Unable to create drawing context.".into());
            }
            let info = [40, w, -h, 0x200001, 0, 0, 0, 0, 0, 0, 0];
            let bm = CreateDIBSection(dc, info.as_ptr(), 0, &mut ptr, 0, 0);
            if bm == 0 {
                DeleteDC(dc);
                return Err("Unable to allocate the drawing surface.".into());
            }
            let old = SelectObject(dc, bm);
            SetBkMode(dc, 1);
            Ok(Self {
                dc,
                bm,
                old,
                data: ptr,
                w,
                h,
            })
        }
    }
    pub fn copy_to(&self, dc: H) {
        unsafe {
            BitBlt(dc, 0, 0, self.w, self.h, self.dc, 0, 0, 0xcc0020);
        }
    }
    fn pixels(&mut self) -> &mut [u32] {
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.data, (self.w * self.h) as usize)
        }
    }
    #[allow(dead_code)] // Used by Layout exports and shared workspace tests.
    pub fn capture(&mut self) -> Result<Image> {
        let mut img = Image::new(self.w as u32, self.h as u32, 0)?;
        for (d, s) in img.data().iter_mut().zip(self.pixels()) {
            *d = *s | 0xff000000
        }
        Ok(img)
    }
    pub fn fill(&self, r: R, c: u32) {
        unsafe {
            let b = CreateSolidBrush(rgb(c));
            FillRect(self.dc, &r, b);
            DeleteObject(b);
        }
    }
    // Paint a clipped region of the DIB. Local coordinates keep controls independent of layout.
    pub fn shade(&self, r: R, mut color: impl FnMut(i32, i32, u32) -> u32) {
        unsafe {
            GdiFlush();
        }
        for y in r.t.max(0)..r.b.min(self.h) {
            for x in r.l.max(0)..r.r.min(self.w) {
                // The DIB is owned by this surface and is only used on the UI thread.
                unsafe {
                    let p = self.data.add((y * self.w + x) as usize);
                    *p = color(x - r.l, y - r.t, *p);
                }
            }
        }
    }
    pub fn rounded(&self, r: R, c: u32, edge: u32, rad: i32) {
        let (w, h) = (r.w(), r.h());
        let radius = (rad as f32 * 0.5).min(w.min(h) as f32 / 2.);
        let n = radius.ceil() as i32;
        if n < 2 {
            self.fill(r, c);
            if c != edge {
                self.frame(r, edge)
            }
            return;
        }
        if w > 2 * n {
            self.fill(rect(r.l + n, r.t, w - 2 * n, h), c);
            if c != edge {
                self.fill(rect(r.l + n, r.t, w - 2 * n, 1), edge);
                self.fill(rect(r.l + n, r.b - 1, w - 2 * n, 1), edge);
            }
        }
        for x in [r.l, r.r - n] {
            self.shade(rect(x, r.t, n, h), |u, v, old| {
                let dx = (radius - 0.5 - if x == r.l { u } else { n - u - 1 } as f32).max(0.);
                let dy = (radius - 0.5 - v.min(h - 1 - v) as f32).max(0.);
                let cov = radius + 0.5 - (dx * dx + dy * dy).sqrt();
                let fg = if edge == c {
                    c
                } else {
                    mix(edge, c, ((cov - 1.) * 255.) as u32)
                };
                mix(old, fg, (cov * 255.) as u32)
            });
        }
    }
    pub fn ring(&self, x: i32, y: i32, radius: i32, c: u32) {
        let width = radius * 2 + 1;
        self.shade(rect(x - radius, y - radius, width, width), |u, v, old| {
            let d = (((u - radius).pow(2) + (v - radius).pow(2)) as f32).sqrt();
            mix(
                old,
                c,
                ((1.25 - (radius as f32 - 0.5 - d).abs()) * 255.) as u32,
            )
        })
    }
    pub fn frame(&self, r: R, c: u32) {
        self.fill(rect(r.l, r.t, r.w(), 1), c);
        self.fill(rect(r.l, r.b - 1, r.w(), 1), c);
        self.fill(rect(r.l, r.t, 1, r.h()), c);
        self.fill(rect(r.r - 1, r.t, 1, r.h()), c)
    }
    pub fn line(&self, a: (i32, i32), b: (i32, i32), color: u32, thick: i32) {
        unsafe {
            let p = CreatePen(0, thick, rgb(color));
            let old = SelectObject(self.dc, p);
            MoveToEx(self.dc, a.0, a.1, null_mut());
            LineTo(self.dc, b.0, b.1);
            SelectObject(self.dc, old);
            DeleteObject(p);
        }
    }
    pub fn label(&self, mut r: R, s: &str, c: u32, size: i32, weight: i32, align: u32) {
        self.glyphs(&mut r, s, c, font(UI, size, weight), 0x8824 | align);
    }
    pub fn icon(&self, r: R, glyph: &str, c: u32, size: i32) {
        let mut r = r;
        self.glyphs(&mut r, glyph, c, font(ICON, size, 400), 0x825);
    }
    fn glyphs(&self, r: &mut R, s: &str, c: u32, f: H, flags: u32) {
        unsafe {
            let old = SelectObject(self.dc, f);
            SetTextColor(self.dc, rgb(c));
            DrawTextW(self.dc, wide(s).as_ptr(), -1, r, flags);
            SelectObject(self.dc, old);
            DeleteObject(f);
        }
    }
    pub fn blit(&mut self, img: &Image, r: R, clip: R) {
        if r.w() <= 0 || r.h() <= 0 {
            return;
        }
        let w = self.w;
        let h = self.h;
        let left = r.l.max(0).max(clip.l);
        let right = r.r.min(w).min(clip.r);
        if left >= right {
            return;
        }
        // Precompute subpixel coordinates once per axis. The opaque path
        // interpolates red and blue together with independent 32-bit lanes.
        let axis = |i: i32, src: u32, dst: i32| {
            let p = (((i as u64 * 2 + 1) * src as u64 * 128 / dst as u64).saturating_sub(128)
                as u32)
                .min((src - 1) * 256);
            let a = p >> 8;
            (a as usize, (a + 1).min(src - 1) as usize, p & 255)
        };
        let xs: Vec<_> = (left..right).map(|x| axis(x - r.l, img.w, r.w())).collect();
        let dest = self.pixels();
        for y in r.t.max(0).max(clip.t)..r.b.min(h).min(clip.b) {
            let (a, b, v) = axis(y - r.t, img.h, r.h());
            let stride = img.w as usize;
            let row0 = &img.pixels[a * stride..(a + 1) * stride];
            let row1 = &img.pixels[b * stride..(b + 1) * stride];
            for (x, &(l, h, u)) in (left..right).zip(&xs) {
                let (aa, bb, cc, dd) = (row0[l], row0[h], row1[l], row1[h]);
                let col = if (aa & bb & cc & dd) >> 24 == 255 {
                    let weight = |p: u32, f: u32| {
                        let rb = (((p & 0xff0000) as u64) << 16) | (p & 255) as u64;
                        (rb * f as u64, ((p >> 8) & 255) * f)
                    };
                    let (a0, a1) = weight(aa, (256 - u) * (256 - v));
                    let (b0, b1) = weight(bb, u * (256 - v));
                    let (c0, c1) = weight(cc, (256 - u) * v);
                    let (d0, d1) = weight(dd, u * v);
                    let rb = a0 + b0 + c0 + d0 + 0x00008000_00008000;
                    let g = (a1 + b1 + c1 + d1 + 32768) >> 16;
                    0xff000000
                        | (((rb >> 32) as u32) & 0xff0000)
                        | (g << 8)
                        | ((rb as u32 >> 16) & 255)
                } else {
                    img.scaled(
                        (x - r.l) as u32,
                        (y - r.t) as u32,
                        r.w() as u32,
                        r.h() as u32,
                    )
                };
                let grey = if (((x - r.l) / 10) ^ ((y - r.t) / 10)) & 1 == 0 {
                    0xffb9bbc2
                } else {
                    0xffdddee3
                };
                dest[(y * w + x) as usize] = if col >> 24 == 255 {
                    col
                } else {
                    composite(grey, col, 255, Blend::Normal)
                };
            }
        }
    }
}
pub fn text_image(t: &Type) -> Result<Image> {
    let face = FACES.get(t.face as usize).ok_or("Invalid font")?;
    if t.text.trim().is_empty()
        || t.text.len() > renart_core::MAX_TEXT
        || t.size > 600
        || t.size < 5
    {
        return Err("Enter a shorter title, up to 512 bytes.".into());
    }
    let weight = if t.face == 0 { 400 } else { 700 };
    let mut bounds = R::default();
    let measure = Surface::new(1, 1)?;
    measure.glyphs(
        &mut bounds,
        &t.text,
        0xffffff,
        font(face, t.size as i32, weight),
        0xc20,
    );
    let pad = t.outline as i32 + 6;
    let shadow = if t.shadow {
        (t.size / 20).max(2) as i32
    } else {
        0
    };
    let (w, h) = (bounds.w() + pad * 2 + shadow, bounds.h() + pad * 2 + shadow);
    area(w as u32, h as u32).map_err(|_| {
        "That title is too wide. Try a smaller size or split it into layers.".to_string()
    })?;
    let mut mask = Surface::new(w, h)?;
    mask.fill(rect(0, 0, w, h), 0);
    mask.glyphs(
        &mut rect(pad, pad, w - pad, h - pad),
        &t.text,
        0xffffff,
        font(face, t.size as i32, weight),
        0x820,
    );
    let orig = mask.pixels();
    let mut out = Image::new(w as u32, h as u32, 0)?;
    let px = out.data();
    if shadow > 0 {
        for y in shadow..h {
            for x in shadow..w {
                let a = orig[((y - shadow) * w + x - shadow) as usize] & 255;
                px[(y * w + x) as usize] = ((a * 185 / 255) << 24) | 0x050713;
            }
        }
    }
    if t.outline > 0 {
        let k = t.outline as i32;
        let mut row = vec![0u8; px.len()];
        for y in 0..h {
            for x in 0..w {
                let mut a = 0;
                for j in (x - k).max(0)..=(x + k).min(w - 1) {
                    a = a.max(orig[(y * w + j) as usize] as u8)
                }
                row[(y * w + x) as usize] = a;
            }
        }
        for y in 0..h {
            for x in 0..w {
                let mut a = 0;
                for j in (y - k).max(0)..=(y + k).min(h - 1) {
                    a = a.max(row[(j * w + x) as usize])
                }
                let v = &mut px[(y * w + x) as usize];
                *v = composite(*v, ((a as u32) << 24) | 0x090b14, 255, Blend::Normal)
            }
        }
    }
    for (v, m) in px.iter_mut().zip(orig.iter()) {
        *v = composite(*v, 0xff000000 | t.color, *m & 255, Blend::Normal)
    }
    // Trim the font's line-height padding so transform handles follow visible ink.
    let (mut l, mut top, mut r, mut b) = (w, h, 0, 0);
    for (n, v) in px.iter().enumerate() {
        if *v >> 24 != 0 {
            let x = n as i32 % w;
            let y = n as i32 / w;
            l = l.min(x);
            r = r.max(x + 1);
            top = top.min(y);
            b = b.max(y + 1);
        }
    }
    if l >= r || top >= b {
        return Err("The selected font could not display the text.".into());
    }
    l = (l - 4).max(0);
    top = (top - 4).max(0);
    r = (r + 4).min(w);
    b = (b + 4).min(h);
    let mut trimmed = Image::new((r - l) as u32, (b - top) as u32, 0)?;
    for (y, row) in trimmed.data().chunks_mut((r - l) as usize).enumerate() {
        let i = (top as usize + y) * w as usize + l as usize;
        row.copy_from_slice(&px[i..i + row.len()]);
    }
    Ok(trimmed)
}
