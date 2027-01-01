//! Editable font outlines and per-platform rasterizers.
#[cfg(windows)]
use crate::win::*;
use renart_core::{
    vector::{Pt, *},
    Image, Result,
};
#[cfg(target_os = "linux")]
#[path = "cairo.rs"]
mod cairo;
#[cfg(target_os = "linux")]
pub use cairo::{lettering, render};

#[cfg(windows)]
mod gdip {
    use super::*;
    fn ok(code: i32) -> Result<()> {
        if code == 0 {
            Ok(())
        } else {
            Err(format!(
                "Windows could not draw this object (status {code})."
            ))
        }
    }
    macro_rules! resource {
        ($name:ident,$free:ident) => {
            struct $name(H);
            impl Drop for $name {
                fn drop(&mut self) {
                    if self.0 != 0 {
                        unsafe {
                            $free(self.0);
                        }
                    }
                }
            }
        };
    }
    resource!(Bitmap, GdipDisposeImage);
    resource!(Graphics, GdipDeleteGraphics);
    resource!(Path, GdipDeletePath);
    resource!(Pen, GdipDeletePen);
    resource!(Brush, GdipDeleteBrush);
    resource!(Family, GdipDeleteFontFamily);

    /// Convert a font selection to portable outline curves, including counters.
    pub fn lettering(text: &str, font: &str, size: f32, heavy: bool) -> Result<Object> {
        let mut path = Path(0);
        let mut face = Family(0);
        let mut n = 0;
        unsafe {
            ok(GdipCreatePath(1, &mut path.0))?;
            ok(GdipCreateFontFamilyFromName(
                wide(font).as_ptr(),
                0,
                &mut face.0,
            ))?;
            let layout = [0f32; 4];
            ok(GdipAddPathString(
                path.0,
                wide(text).as_ptr(),
                -1,
                face.0,
                heavy as i32,
                size,
                layout.as_ptr(),
                0,
            ))?;
            ok(GdipGetPointCount(path.0, &mut n))?;
        }
        if !(2..=120000).contains(&n) {
            return Err("Enter a shorter, non-empty title.".into());
        }
        let mut pts = vec![Pt::default(); n as usize];
        let mut kinds = vec![0; n as usize];
        unsafe {
            ok(GdipGetPathPoints(path.0, pts.as_mut_ptr(), n))?;
            ok(GdipGetPathTypes(path.0, kinds.as_mut_ptr(), n))?;
        }
        outlines(text, &pts, &kinds)
    }

    pub fn render(a: &Art, w: u32, h: u32, scale: f32, origin: Pt, bg: u32) -> Result<Image> {
        let mut out = Image::new(w, h, bg)?;
        let mut bmp = Bitmap(0);
        let mut g = Graphics(0);
        let map = |p: Pt| p * scale + origin;
        unsafe {
            ok(GdipCreateBitmapFromScan0(
                w as i32,
                h as i32,
                4 * w as i32,
                0x26200a,
                out.data().as_mut_ptr(),
                &mut bmp.0,
            ))?;
            ok(GdipGetImageGraphicsContext(bmp.0, &mut g.0))?;
            ok(GdipSetSmoothingMode(g.0, 4))?;
            ok(GdipSetInterpolationMode(g.0, 7))?;
            for o in &a.objects {
                let s = o.style;
                if !o.visible || s.alpha == 0 {
                    continue;
                }
                let b = o.bounds();
                let p = map(b.a);
                let q = map(b.b);
                let extra = s.width * scale * 0.5 + 2.;
                if p.0 > w as f32 + extra || p.1 > h as f32 + extra || q.0 < -extra || q.1 < -extra
                {
                    continue;
                }
                let alpha = (s.alpha as u32 * 255 + 50) / 100;
                if let Some(img) = &o.image {
                    let n = &o.paths[0].nodes;
                    let pts = [map(n[0].p), map(n[1].p), map(n[3].p)];
                    if (pts[1] - pts[0]).cross(pts[2] - pts[0]).abs() < 0.001 {
                        continue;
                    }
                    let mut src = img.as_ref().clone();
                    if s.alpha != 100 {
                        for c in src.data() {
                            *c = (*c & 0xffffff) | (((*c >> 24) * alpha / 255) << 24)
                        }
                    }
                    let mut source = Bitmap(0);
                    ok(GdipCreateBitmapFromScan0(
                        src.w as i32,
                        src.h as i32,
                        src.w as i32 * 4,
                        0x26200a,
                        src.pixels.as_ptr(),
                        &mut source.0,
                    ))?;
                    ok(GdipDrawImagePoints(g.0, source.0, pts.as_ptr(), 3))?;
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
                let mut path = Path(0);
                ok(GdipCreatePath2(
                    pts.as_ptr(),
                    kinds.as_ptr(),
                    pts.len() as i32,
                    (!s.even) as i32,
                    &mut path.0,
                ))?;
                let color = |v: u32| v & 0xffffff | (alpha << 24);
                if let Some(fill) = s.fill {
                    let mut brush = Brush(0);
                    if let Some(end) = s.end.filter(|_| q.1 - p.1 > 0.01) {
                        ok(GdipCreateLineBrush(
                            &p,
                            &Pt(p.0, q.1),
                            color(fill),
                            color(end),
                            0,
                            &mut brush.0,
                        ))?;
                    } else {
                        ok(GdipCreateSolidFill(color(fill), &mut brush.0))?
                    }
                    ok(GdipFillPath(g.0, brush.0, path.0))?
                }
                if let Some(st) = s.stroke.filter(|_| s.width > 0.) {
                    let mut pen = Pen(0);
                    ok(GdipCreatePen1(color(st), s.width * scale, 2, &mut pen.0))?;
                    ok(GdipSetPenLineJoin(pen.0, 2))?;
                    ok(GdipSetPenLineCap197819(pen.0, 2, 2, 2))?;
                    ok(GdipDrawPath(g.0, pen.0, path.0))?
                }
            }
        }
        drop(g);
        drop(bmp);
        Ok(out)
    }
}
#[cfg(windows)]
pub use gdip::{lettering, render};

fn outlines(text: &str, pts: &[Pt], kinds: &[u8]) -> Result<Object> {
    let mut o = Object::new(text, Curve::default(), Style::default());
    o.paths.clear();
    let mut i = 0;
    while i < pts.len() {
        let p = pts[i];
        match kinds[i] & 7 {
            0 => o.paths.push(polygon([p], true)),
            1 => o
                .paths
                .last_mut()
                .ok_or("Bad glyph")?
                .nodes
                .push(Node::new(p)),
            3 if i + 2 < pts.len() => {
                let c = o.paths.last_mut().ok_or("Bad glyph")?;
                c.nodes.last_mut().ok_or("Bad glyph")?.right = p;
                let q = pts[i + 2];
                c.nodes.push(Node {
                    p: q,
                    left: pts[i + 1],
                    right: q,
                });
                i += 2
            }
            _ => return Err("Unsupported font outlines.".into()),
        }
        i += 1
    }
    // Font outlines can explicitly repeat the closing point. Keep a single
    // editable anchor there, including the incoming control of the final cubic.
    for c in &mut o.paths {
        if c.nodes.len() > 1 && c.nodes[0].p == c.nodes.last().unwrap().p {
            c.nodes[0].left = c.nodes.pop().unwrap().left;
        }
    }
    o.paths.retain(|c| c.nodes.len() > 1);
    if o.paths.is_empty() {
        return Err("Enter text with visible letters.".into());
    }
    let b = o.bounds();
    o.shift(b.a * (-1.));
    Ok(o)
}
