use super::*;
use std::collections::HashMap;

/// Fixed-size mask for the scene's 256 object slots. Selection is editor state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection([u64; 4]);
impl Selection {
    pub fn contains(self, i: usize) -> bool {
        i < MAX_OBJECTS && self.0[i / 64] & (1 << (i % 64)) != 0
    }
    pub fn toggle(&mut self, i: usize) {
        if i < MAX_OBJECTS {
            self.0[i / 64] ^= 1 << (i % 64)
        }
    }
    pub fn indices(self) -> impl Iterator<Item = usize> {
        (0..MAX_OBJECTS).filter(move |&i| self.contains(i))
    }
    pub fn count(self) -> usize {
        self.0.iter().map(|v| v.count_ones() as usize).sum()
    }
}
impl FromIterator<usize> for Selection {
    fn from_iter<T: IntoIterator<Item = usize>>(iter: T) -> Self {
        let mut out = Self::default();
        for i in iter {
            if !out.contains(i) {
                out.toggle(i)
            }
        }
        out
    }
}

#[derive(Default)]
struct Edge {
    index: usize,
    faces: usize,
    sum: V,
}
#[derive(Default, Clone)]
struct Ring {
    faces: usize,
    centers: V,
    mids: V,
    border: V,
    boundary: usize,
}
fn key(a: usize, b: usize) -> (usize, usize) {
    (a.min(b), a.max(b))
}
fn mid(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}
impl Mesh {
    /// Split each face into quads. Edges share one geometric point, but each
    /// face interpolates its own UVs so a texture seam stays a seam.
    pub fn subdivided(&self, smooth: bool) -> Result<Self> {
        let corners = self.faces.iter().map(Face::count).sum::<usize>();
        if self.points.len() > MAX_VERTICES || corners > MAX_TRIS / 2 {
            return Err(LIMIT.into());
        }
        let mut edges = HashMap::<(usize, usize), Edge>::new();
        let mut rings = vec![Ring::default(); self.points.len()];
        let mut points = self.points.clone();
        let start = points.len();
        for (i, f) in self.faces.iter().enumerate() {
            let ids = f.vertices();
            need(ids.iter().all(|&j| j < start))?;
            let c = self.center(i);
            points.push(c);
            for (k, &a) in ids.iter().enumerate() {
                let b = ids[(k + 1) % ids.len()];
                if a == b {
                    return Err("Remove collapsed edges before subdividing.".into());
                }
                let e = edges.entry(key(a, b)).or_default();
                e.faces += 1;
                if e.faces > 2 {
                    return Err("An edge has more than two adjacent faces. Split the mesh before subdividing.".into());
                }
                e.sum = e.sum + c;
                rings[a].faces += 1;
                rings[a].centers = rings[a].centers + c;
            }
        }
        if points.len() + edges.len() > MAX_VERTICES {
            return Err(LIMIT.into());
        }
        // Visit in face order for reproducible indices, including after undo.
        for f in &self.faces {
            let ids = f.vertices();
            for (j, &a) in ids.iter().enumerate() {
                let b = ids[(j + 1) % ids.len()];
                let e = edges.get_mut(&key(a, b)).unwrap();
                if e.index != 0 {
                    continue;
                }
                e.index = points.len();
                let midpoint = (self.points[a] + self.points[b]) * 0.5;
                points.push(if smooth && e.faces == 2 {
                    midpoint * 0.5 + e.sum * 0.25
                } else {
                    midpoint
                });
                for (p, q) in [(a, b), (b, a)] {
                    let ring = &mut rings[p];
                    ring.mids = ring.mids + midpoint;
                    if e.faces == 1 {
                        ring.boundary += 1;
                        ring.border = ring.border + self.points[q]
                    }
                }
            }
        }
        if smooth {
            for (i, r) in rings.iter().enumerate() {
                let p = self.points[i];
                let n = r.faces as f32;
                points[i] = match r.boundary {
                    2 => p * 0.75 + r.border * 0.125,
                    0 if r.faces >= 3 => {
                        ((r.centers + r.mids * 2.) * (1. / n) + p * (n - 3.)) * (1. / n)
                    }
                    _ => p,
                }
            }
        }
        let mut faces = Vec::with_capacity(corners);
        for (i, f) in self.faces.iter().enumerate() {
            let ids = f.vertices();
            let n = ids.len();
            let mut uv = [0.; 2];
            for p in &f.uv[..n] {
                uv[0] += p[0] / n as f32;
                uv[1] += p[1] / n as f32
            }
            for (k, &a) in ids.iter().enumerate() {
                let next = (k + 1) % n;
                let prev = (k + n - 1) % n;
                faces.push(Face {
                    ids: [
                        a,
                        edges[&key(a, ids[next])].index,
                        start + i,
                        edges[&key(a, ids[prev])].index,
                    ],
                    uv: [
                        f.uv[k],
                        mid(f.uv[k], f.uv[next]),
                        uv,
                        mid(f.uv[prev], f.uv[k]),
                    ],
                    color: f.color,
                })
            }
        }
        Ok(Self { points, faces })
    }
    pub fn mirror(&mut self, axis: usize) {
        if axis >= 3 {
            return;
        }
        for v in &mut self.points {
            v.set(axis, -v.get(axis))
        }
        for f in &mut self.faces {
            f.reverse()
        }
    }
}
impl Face {
    pub fn reverse(&mut self) {
        let n = self.count();
        self.ids[..n].reverse();
        self.uv[..n].reverse();
        if n == 3 {
            self.ids[3] = self.ids[2];
            self.uv[3] = self.uv[2]
        }
    }
}
impl V {
    /// Append a world rotation to the XYZ angles stored in an R3D object.
    pub fn rotated_basis(self, delta: V) -> V {
        let x = X.rotate(self).rotate(delta);
        let y = Y.rotate(self).rotate(delta);
        let z = Z.rotate(self).rotate(delta);
        let c = x.0.hypot(x.1);
        let (rx, rz) = if c > 1e-5 {
            (y.2.atan2(z.2), x.1.atan2(x.0))
        } else {
            ((-z.1).atan2(y.1), 0.)
        };
        V(
            rx.to_degrees(),
            (-x.2).atan2(c).to_degrees(),
            rz.to_degrees(),
        )
    }
}
