//! Linux vector output. The native canvas owns its Cairo objects for one render.
use super::*;
use crate::win::{wide, H, P};

extern "C" {
    fn renart_outline(
        text: P,
        font: P,
        weight: i32,
        size: f32,
        points: *mut Pt,
        kinds: *mut u8,
        max: usize,
    ) -> usize;
    fn renart_begin(data: *mut u32, w: u32, h: u32) -> H;
    fn renart_end(ctx: H) -> i32;
    fn renart_path(
        ctx: H,
        pts: *const Pt,
        kinds: *const u8,
        len: usize,
        colors: *const u32,
        style: *const f32,
        even: i32,
    );
    fn renart_place(ctx: H, pts: *const Pt, data: *const u32, w: u32, h: u32, alpha: f64) -> i32;
}
pub fn lettering(text: &str, font: &str, size: f32, heavy: bool) -> Result<Object> {
    let mut pts = vec![Pt::default(); 120000];
    let mut kinds = vec![0; pts.len()];
    let count = unsafe {
        renart_outline(
            wide(text).as_ptr(),
            wide(font).as_ptr(),
            if heavy { 700 } else { 400 },
            size,
            pts.as_mut_ptr(),
            kinds.as_mut_ptr(),
            pts.len(),
        )
    };
    if !(2..=pts.len()).contains(&count) {
        return Err("Enter a shorter, non-empty title.".into());
    }
    outlines(text, &pts[..count], &kinds[..count])
}
pub fn render(a: &Art, w: u32, h: u32, scale: f32, origin: Pt, bg: u32) -> Result<Image> {
    let mut out = Image::new(w, h, bg)?;
    let map = |p: Pt| p * scale + origin;
    let ctx = unsafe { renart_begin(out.data().as_mut_ptr(), w, h) };
    if ctx == 0 {
        return Err("Could not initialize the drawing surface.".into());
    }
    let mut success = true;
    for o in &a.objects {
        let s = o.style;
        if !o.visible || s.alpha == 0 {
            continue;
        }
        let b = o.bounds();
        let p = map(b.a);
        let q = map(b.b);
        let extra = s.width * scale * 0.5 + 2.;
        if p.0 > w as f32 + extra || p.1 > h as f32 + extra || q.0 < -extra || q.1 < -extra {
            continue;
        }
        let alpha = (s.alpha as u32 * 255 + 50) / 100;
        if let Some(img) = &o.image {
            let n = &o.paths[0].nodes;
            let pts = [map(n[0].p), map(n[1].p), map(n[3].p)];
            if (pts[1] - pts[0]).cross(pts[2] - pts[0]).abs() < 0.001 {
                continue;
            }
            if img.w as u64 * img.h as u64 != img.pixels.len() as u64
                || unsafe {
                    renart_place(
                        ctx,
                        pts.as_ptr(),
                        img.pixels.as_ptr(),
                        img.w,
                        img.h,
                        s.alpha as f64 / 100.,
                    )
                } == 0
            {
                success = false;
                break;
            }
            continue;
        }
        let mut pts = vec![];
        let mut kinds = vec![];
        for c in &o.paths {
            if c.nodes.len() < 2 {
                continue;
            }
            pts.push(map(c.nodes[0].p));
            kinds.push(0u8);
            for j in 0..c.count() {
                let (l, r) = c.pair(j);
                if l.p == l.right && r.p == r.left {
                    if j + 1 < c.count() || !c.closed {
                        pts.push(map(r.p));
                        kinds.push(1)
                    }
                } else {
                    pts.extend([map(l.right), map(r.left), map(r.p)]);
                    kinds.extend([3, 3, 3])
                }
            }
            if c.closed {
                *kinds.last_mut().unwrap() |= 128
            }
        }
        if pts.is_empty() {
            continue;
        }
        let color = |v: u32| v & 0xffffff | (alpha << 24);
        let colors = [
            s.fill.map_or(0, color),
            s.end.map_or(0, color),
            s.stroke.map_or(0, color),
        ];
        let style = [p.1, q.1, s.width * scale];
        unsafe {
            renart_path(
                ctx,
                pts.as_ptr(),
                kinds.as_ptr(),
                pts.len(),
                colors.as_ptr(),
                style.as_ptr(),
                s.even as i32,
            );
        }
    }
    if unsafe { renart_end(ctx) } == 0 || !success {
        return Err("Could not rasterize this artwork.".into());
    }
    Ok(out)
}
