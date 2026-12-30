//! During gestures, rasterize primary hits into a depth buffer. Use the same
//! camera, UV interpolation and material shader as the settled ray traced view.
use super::*;

pub(super) struct Projection {
    eye: V,
    right: V,
    up: V,
    back: V,
    scale: f32,
    distance: f32,
    ortho: bool,
    w: f32,
    h: f32,
}
impl Projection {
    pub fn new(cam: Camera, w: u32, h: u32) -> Self {
        let [right, up, back] = cam.axes();
        Self {
            eye: cam.eye(),
            right,
            up,
            back,
            scale: cam.height() / h as f32,
            distance: cam.distance,
            ortho: cam.ortho,
            w: w as f32,
            h: h as f32,
        }
    }
    pub fn ray(&self, x: f32, y: f32) -> Ray {
        let shift = (self.right * (x - self.w * 0.5) + self.up * (self.h * 0.5 - y)) * self.scale;
        if self.ortho {
            Ray::new(self.eye + shift, -self.back)
        } else {
            Ray::new(self.eye, (shift - self.back * self.distance).unit())
        }
    }
    fn project(&self, p: V) -> Option<V> {
        let d = p - self.eye;
        let z = -d.dot(self.back);
        if z <= 0.00001 {
            return None;
        }
        let f = if self.ortho { 1. } else { self.distance / z } / self.scale;
        Some(V(
            self.w * 0.5 + d.dot(self.right) * f,
            self.h * 0.5 - d.dot(self.up) * f,
            z,
        ))
    }
    // For a triangle crossing the eye plane, fall back to ray tests. Never
    // discard part of the mesh while zooming through a close-up.
    pub fn buffer(&self, triangles: &[Tri]) -> Option<Vec<Hit>> {
        let w = self.w as usize;
        let h = self.h as usize;
        let mut out = vec![
            Hit {
                idx: usize::MAX,
                d: f32::INFINITY,
                u: 0.,
                v: 0.
            };
            w * h
        ];
        let mut work = 0u64;
        for (idx, t) in triangles.iter().enumerate() {
            let a = self.project(t.a)?;
            let b = self.project(t.a + t.e)?;
            let c = self.project(t.a + t.f)?;
            let low = a.min(b).min(c);
            let high = a.max(b).max(c);
            let left = (low.0 as usize).min(w);
            let top = (low.1 as usize).min(h);
            let right = (high.0.ceil() as usize).min(w);
            let bottom = (high.1.ceil() as usize).min(h);
            if right <= left || bottom <= top {
                continue;
            }
            let ab = b - a;
            let ac = c - a;
            let det = ab.0 * ac.1 - ab.1 * ac.0;
            if det.abs() < 1e-9 {
                continue;
            }
            work += ((right - left) * (bottom - top)) as u64;
            if work > (w * h * 32) as u64 {
                return None;
            }
            let du = V(ac.1, -ac.0, 0.) * (1. / det);
            let dv = V(-ab.1, ab.0, 0.) * (1. / det);
            for y in top..bottom {
                let py = y as f32 + 0.5 - a.1;
                for x in left..right {
                    let px = x as f32 + 0.5 - a.0;
                    let mut u = px * du.0 + py * du.1;
                    let mut v = px * dv.0 + py * dv.1;
                    if u < -1e-6 || v < -1e-6 || u + v > 1.000001 {
                        continue;
                    }
                    let d = if self.ortho {
                        a.2 + u * ab.2 + v * ac.2
                    } else {
                        let q = (1. - u - v) / a.2;
                        u /= b.2;
                        v /= c.2;
                        let depth = 1. / (q + u + v);
                        u *= depth;
                        v *= depth;
                        depth
                    };
                    let p = &mut out[y * w + x];
                    if d < p.d {
                        *p = Hit { idx, d, u, v }
                    }
                }
            }
        }
        Some(out)
    }
}
