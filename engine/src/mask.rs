use crate::{
    tools::{coverage, Point, Stroke},
    Layer, Mask, Result,
};

impl Mask {
    /// A separable blur with edge replication. The caller keeps the original in undo history.
    pub fn feather(&mut self, radius: u32) {
        if radius == 0 {
            return;
        }
        let r = radius.min(128) as usize;
        let (w, h) = (self.w as usize, self.h as usize);
        let mut temp = vec![0; w * h];
        fn pass(src: &[u8], dst: &mut [u8], w: usize, h: usize, r: usize) {
            let n = (r * 2 + 1) as u32;
            for y in 0..h {
                let row = &src[y * w..(y + 1) * w];
                let mut sum = row[0] as u32 * r as u32
                    + (0..=r).map(|i| row[i.min(w - 1)] as u32).sum::<u32>();
                for x in 0..w {
                    dst[x * h + y] = ((sum + n / 2) / n) as u8;
                    sum += row[(x + r + 1).min(w - 1)] as u32;
                    sum -= row[x.saturating_sub(r)] as u32;
                }
            }
        }
        let data = self.edit();
        for _ in 0..2 {
            pass(data, &mut temp, w, h, r);
            pass(&temp, data, h, w, r)
        }
    }
}
impl Layer {
    pub fn mask_selection(&self, w: u32, h: u32) -> Result<Mask> {
        let m = self.mask.as_ref().ok_or("Create a layer mask first.")?;
        let mut out = Mask::new(w, h, 0)?;
        for (i, v) in out.edit().iter_mut().enumerate() {
            let (u, t) = ((i as u32 % w) as i32, (i as u32 / w) as i32);
            if self.contains(u, t) {
                *v = m.get(
                    (u - self.x) as u32 * m.w / self.w,
                    (t - self.y) as u32 * m.h / self.h,
                )
            }
        }
        Ok(out)
    }
}
impl Stroke<'_> {
    pub fn mask(&self, l: &mut Layer, a: Point, b: Point, reveal: bool) {
        let Some(m) = l.mask.as_mut() else { return };
        let (w, h) = (m.w, m.h);
        let (sx, sy) = (l.w as f32 / w as f32, l.h as f32 / h as f32);
        let (ax, ay) = ((a.0 - l.x) as f32 + 0.5, (a.1 - l.y) as f32 + 0.5);
        let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
        let r = self.radius.max(1) as f32;
        let range = |a: f32, d: f32, s: f32, n: u32| {
            ((a + d.min(0.) - r) / s) as u32..(((a + d.max(0.) + r) / s).ceil() as u32).min(n)
        };
        let data = m.edit();
        for y in range(ay, dy, sy, h) {
            for x in range(ax, dx, sx, w) {
                let (px, py) = ((x as f32 + 0.5) * sx, (y as f32 + 0.5) * sy);
                let (u, v) = (px - ax, py - ay);
                let t = ((u * dx + v * dy) / (dx * dx + dy * dy).max(0.01)).clamp(0., 1.);
                let dist = ((u - dx * t).powi(2) + (v - dy * t).powi(2)).sqrt();
                if dist > r {
                    continue;
                }
                let edge = if self.hardness == 100 {
                    1.
                } else {
                    ((r - dist) / (r * (1. - self.hardness as f32 / 100.))).clamp(0., 1.)
                };
                let amount = coverage(self.selection, l.x + px as i32, l.y + py as i32) as f32
                    / 255.
                    * self.opacity as f32
                    / 100.
                    * edge;
                let v = &mut data[(y * w + x) as usize];
                let target = if reveal { 255. } else { 0. };
                *v = (*v as f32 * (1. - amount) + target * amount).round() as u8;
            }
        }
    }
}
