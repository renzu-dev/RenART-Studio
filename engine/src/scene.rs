//! Editable Y-up scenes. Positions and pivots use scene units, angles use degrees.
//! Mesh and texture buffers are shared across undo entries until edited.
use crate::{Image, Result};
use std::{
    collections::HashSet,
    ops::{Add, Mul, Neg, Sub},
    sync::Arc,
};
mod geometry;
mod model;
pub use model::Selection;
pub mod gltf;
mod project;
mod render;
mod sample;
pub use geometry::{primitive, SHAPES};
pub use project::{from_obj, obj, read, write};
pub use render::{pick, render, render_until, Quality, Renderer, View};
pub use sample::{cover, solstice};
pub const MAX_OBJECTS: usize = 256;
pub const MAX_VERTICES: usize = 300000;
pub const MAX_TRIS: usize = 200000;
pub const MAX_TEXTURES: usize = 64 << 20;
pub const BAD: &str = "Invalid or unsupported model data.";
pub const LIMIT:&str="Scene limit reached. Use up to 256 objects, 300,000 vertices, 200,000 triangles and 64 MiB of decoded artwork.";
pub(super) fn need(ok: bool) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(BAD.into())
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct V(pub f32, pub f32, pub f32);
pub const X: V = V(1., 0., 0.);
pub const Y: V = V(0., 1., 0.);
pub const Z: V = V(0., 0., 1.);
pub const AXES: [V; 3] = [X, Y, Z];
pub const ZERO: V = V(0., 0., 0.);
pub const ONE: V = V(1., 1., 1.);
impl Add for V {
    type Output = V;
    fn add(self, b: V) -> V {
        V(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, b: V) -> V {
        V(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
}
impl Neg for V {
    type Output = V;
    fn neg(self) -> V {
        V(-self.0, -self.1, -self.2)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, b: f32) -> V {
        V(self.0 * b, self.1 * b, self.2 * b)
    }
}
impl Mul for V {
    type Output = V;
    fn mul(self, b: V) -> V {
        V(self.0 * b.0, self.1 * b.1, self.2 * b.2)
    }
}
impl V {
    pub fn list(self) -> [f32; 3] {
        [self.0, self.1, self.2]
    }
    pub fn get(self, i: usize) -> f32 {
        self.list()[i]
    }
    pub fn set(&mut self, i: usize, v: f32) {
        match i {
            0 => self.0 = v,
            1 => self.1 = v,
            _ => self.2 = v,
        }
    }
    pub fn dot(self, b: V) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    pub fn cross(self, b: V) -> V {
        V(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn unit(self) -> V {
        self * (1. / self.len().max(1e-14))
    }
    fn min(self, b: V) -> V {
        V(self.0.min(b.0), self.1.min(b.1), self.2.min(b.2))
    }
    fn max(self, b: V) -> V {
        V(self.0.max(b.0), self.1.max(b.1), self.2.max(b.2))
    }
    fn valid(self) -> bool {
        self.list().iter().all(|v| v.abs() <= 100000.)
    }
    pub fn rgb(c: u32) -> V {
        V(
            (c >> 16 & 255) as f32,
            (c >> 8 & 255) as f32,
            (c & 255) as f32,
        ) * (1. / 255.)
    }
    pub fn pack(self) -> u32 {
        let c = |n: f32| (n * 255. + 0.5).clamp(0., 255.) as u32;
        0xff000000 | c(self.0) << 16 | c(self.1) << 8 | c(self.2)
    }
    pub fn rotate(self, angles: V) -> V {
        let (a, b) = angles.0.to_radians().sin_cos();
        let p = V(self.0, self.1 * b - self.2 * a, self.1 * a + self.2 * b);
        let (a, b) = angles.1.to_radians().sin_cos();
        let p = V(p.0 * b + p.2 * a, p.1, p.2 * b - p.0 * a);
        let (a, b) = angles.2.to_radians().sin_cos();
        V(p.0 * b - p.1 * a, p.0 * a + p.1 * b, p.2)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub ids: [usize; 4],
    pub uv: [[f32; 2]; 4],
    pub color: Option<u32>,
}
impl Face {
    pub fn new(ids: [usize; 4]) -> Self {
        Self {
            ids,
            uv: [[0., 1.], [1., 1.], [1., 0.], [0., 0.]],
            color: None,
        }
    }
    pub fn tri(i: usize, j: usize, k: usize) -> Self {
        Self::new([i, j, k, k])
    }
    pub fn count(&self) -> usize {
        if self.ids[2] == self.ids[3] {
            3
        } else {
            4
        }
    }
    pub fn vertices(&self) -> &[usize] {
        &self.ids[..self.count()]
    }
}
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Mesh {
    pub points: Vec<V>,
    pub faces: Vec<Face>,
}
impl Mesh {
    pub fn triangles(&self) -> usize {
        self.faces.iter().map(|f| f.count() - 2).sum()
    }
    pub fn normal(&self, i: usize) -> V {
        let f = &self.faces[i];
        let [a, b, c, d] = f.ids.map(|k| self.points[k]);
        (c - a).cross(d - b).unit()
    }
    pub fn center(&self, i: usize) -> V {
        let f = &self.faces[i];
        f.vertices().iter().fold(ZERO, |p, &i| p + self.points[i]) * (1. / f.count() as f32)
    }
    pub fn edit_face(&mut self, i: usize, distance: f32, scale: f32, bridge: bool) -> Result<()> {
        need(i < self.faces.len() && distance.abs() < 1e4 && (0.01..=100.).contains(&scale))?;
        let face = self.faces[i].clone();
        let n = face.count();
        let center = self.center(i);
        let normal = self.normal(i);
        if normal.len() < 0.9 {
            return Err("Choose a face with a nonzero area.".into());
        }
        let base = self.points.len();
        for (j, &k) in face.vertices().iter().enumerate() {
            let p = center + (self.points[k] - center) * scale + normal * distance;
            if bridge {
                self.faces[i].ids[j] = self.points.len();
                self.points.push(p)
            } else {
                self.points[k] = p
            }
        }
        if bridge {
            if n == 3 {
                self.faces[i].ids[3] = base + 2
            }
            for j in 0..n {
                let k = (j + 1) % n;
                let mut side = Face::new([face.ids[j], face.ids[k], base + k, base + j]);
                side.color = face.color;
                self.faces.push(side)
            }
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    pub name: String,
    pub mesh: Arc<Mesh>,
    pub pos: V,
    pub rotation: V,
    pub scale: V,
    pub visible: bool,
    pub smooth: bool,
    pub color: u32,
    pub rough: f32,
    pub metal: f32,
    pub texture: Option<Image>,
}
impl Object {
    pub fn new(name: &str, mesh: Mesh) -> Self {
        Self {
            name: name.chars().filter(|c| !c.is_control()).take(100).collect(),
            mesh: Arc::new(mesh),
            pos: ZERO,
            rotation: ZERO,
            scale: ONE,
            visible: true,
            smooth: false,
            color: 0xc6ccd8,
            rough: 0.48,
            metal: 0.,
            texture: None,
        }
    }
    pub fn world(&self, p: V) -> V {
        (p * self.scale).rotate(self.rotation) + self.pos
    }
    pub fn local_delta(&self, v: V) -> V {
        V(
            v.dot(X.rotate(self.rotation)) / self.scale.0,
            v.dot(Y.rotate(self.rotation)) / self.scale.1,
            v.dot(Z.rotate(self.rotation)) / self.scale.2,
        )
    }
    pub fn edit(&mut self) -> &mut Mesh {
        Arc::make_mut(&mut self.mesh)
    }
    pub fn bounds(&self) -> (V, V) {
        let mut lo = ONE * 1e14;
        let mut hi = -lo;
        for &p in &self.mesh.points {
            let q = self.world(p);
            lo = lo.min(q);
            hi = hi.max(q)
        }
        (lo, hi)
    }
    pub fn center_pivot(&mut self) {
        let (lo, hi) = self.bounds();
        let pivot = (lo + hi) * 0.5;
        let shift = self.local_delta(pivot - self.pos);
        for p in &mut self.edit().points {
            *p = *p - shift
        }
        self.pos = pivot;
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Camera {
    pub target: V,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub fov: f32,
    pub ortho: bool,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            target: ZERO,
            yaw: 32.,
            pitch: 21.,
            distance: 7.,
            fov: 35.,
            ortho: false,
        }
    }
}
pub fn direction(yaw: f32, pitch: f32) -> V {
    let (s, c) = yaw.to_radians().sin_cos();
    let (a, b) = pitch.to_radians().sin_cos();
    V(s * b, a, c * b)
}
impl Camera {
    pub fn axes(self) -> [V; 3] {
        let back = direction(self.yaw, self.pitch);
        let right = direction(self.yaw + 90., 0.);
        [right, back.cross(right), back]
    }
    pub fn height(self) -> f32 {
        self.distance * (self.fov.to_radians() * 0.5).tan() * 2.
    }
    pub fn eye(self) -> V {
        self.target + direction(self.yaw, self.pitch) * self.distance
    }
    pub fn project(self, p: V, w: f32, h: f32) -> Option<(f32, f32)> {
        let [right, up, back] = self.axes();
        let v = p - self.eye();
        let z = -v.dot(back);
        if z < 0.001 {
            return None;
        }
        let k = h / self.height() * if self.ortho { 1. } else { self.distance / z };
        Some((w * 0.5 + k * v.dot(right), h * 0.5 - k * v.dot(up)))
    }
    /// Keep the point under the cursor on the target plane fixed during a dolly.
    pub fn zoom_at(&mut self, dx: f32, dy: f32, height: f32, steps: f32) {
        let distance = (self.distance * 0.88f32.powf(steps)).clamp(0.05, 50000.);
        let target = self.target + self.plane(dx, dy, height) * (1. - distance / self.distance);
        if target.valid() {
            self.target = target;
            self.distance = distance;
        }
    }
    pub fn plane(self, dx: f32, dy: f32, height: f32) -> V {
        let [right, up, _] = self.axes();
        (right * dx - up * dy) * (self.height() / height.max(1.))
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub objects: Vec<Object>,
    pub camera: Camera,
    pub sun: f32,
    pub elevation: f32,
    pub power: f32,
    pub ambient: f32,
    pub background: u32,
    pub floor: bool,
    pub floor_y: f32,
    pub exposure: f32,
}
impl Default for Scene {
    fn default() -> Self {
        Self {
            objects: vec![],
            camera: Camera::default(),
            sun: -38.,
            elevation: 48.,
            power: 1.25,
            ambient: 0.42,
            background: 0x384457,
            floor: true,
            floor_y: -1.,
            exposure: 1.,
        }
    }
}
impl Scene {
    pub fn triangle_count(&self) -> usize {
        self.objects.iter().map(|o| o.mesh.triangles()).sum()
    }
    pub fn validate(&self) -> Result<()> {
        let cam = self.camera;
        need(
            cam.target.valid()
                && cam.yaw.abs() <= 360.
                && cam.pitch.abs() <= 90.
                && (0.05..=50000.).contains(&cam.distance)
                && (10.0..=110.).contains(&cam.fov)
                && self.sun.abs() <= 360.
                && self.elevation.abs() <= 90.
                && self.floor_y.abs() < 100000.
                && [self.power, self.ambient, self.exposure]
                    .iter()
                    .all(|v| (0.0..=10.).contains(v)),
        )?;
        if self.objects.len() > MAX_OBJECTS
            || self
                .objects
                .iter()
                .map(|o| o.mesh.points.len())
                .sum::<usize>()
                > MAX_VERTICES
            || self.triangle_count() > MAX_TRIS
        {
            return Err(LIMIT.into());
        }
        let mut images = HashSet::new();
        let mut bytes = 0;
        for o in &self.objects {
            let m = &o.mesh;
            need(
                o.name.len() <= 400
                    && !o.name.contains(char::is_control)
                    && o.pos.valid()
                    && o.rotation.valid()
                    && o.scale.list().iter().all(|s| (0.001..=10000.).contains(s))
                    && (0.0..=1.).contains(&o.metal)
                    && (0.0..=1.).contains(&o.rough),
            )?;
            need(!m.faces.is_empty() && m.points.iter().all(|p| p.valid() && o.world(*p).valid()))?;
            for f in &m.faces {
                need(
                    f.ids.iter().all(|&id| id < m.points.len())
                        && f.uv.iter().flatten().all(|v| v.abs() <= 100000.),
                )?
            }
            if let Some(im) = &o.texture {
                need(crate::area(im.w, im.h)? == im.pixels.len())?;
                if images.insert(Arc::as_ptr(&im.pixels)) {
                    bytes += im.bytes()
                }
            }
        }
        if bytes > MAX_TEXTURES {
            return Err(LIMIT.into());
        }
        Ok(())
    }
    pub fn frame(&mut self, only: Option<usize>) {
        self.frame_selection(only.into_iter().collect(), 1.)
    }
    pub fn frame_selection(&mut self, selection: Selection, aspect: f32) {
        let all = selection.count() == 0;
        let mut lo = ONE * 1e14;
        let mut hi = -lo;
        for (i, o) in self.objects.iter().enumerate() {
            if o.visible && (all || selection.contains(i)) {
                let (a, b) = o.bounds();
                lo = lo.min(a);
                hi = hi.max(b)
            }
        }
        if hi.0 < lo.0 {
            return;
        }
        self.camera.target = (lo + hi) * 0.5;
        self.camera.distance = ((hi - lo).len() * 0.56
            / (self.camera.fov.to_radians() * 0.5).sin()
            / aspect.clamp(0.05, 1.))
        .clamp(0.1, 50000.);
    }
}
#[cfg(test)]
mod tests;
