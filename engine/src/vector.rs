//! Resolution independent artwork. Coordinates and control points use stage pixels.
use crate::{Image, Result};
use std::{
    ops::{Add, Mul, Sub},
    sync::Arc,
};
mod boolean;
mod pdf;
mod svg;
pub use boolean::{combine, Operation};
pub use svg::path;
#[cfg(test)]
mod tests;

#[repr(C)]
#[derive(Default, Debug, Copy, Clone, PartialEq)]
pub struct Pt(pub f32, pub f32);
impl Add for Pt {
    type Output = Self;
    fn add(self, p: Pt) -> Pt {
        Pt(self.0 + p.0, self.1 + p.1)
    }
}
impl Sub for Pt {
    type Output = Self;
    fn sub(self, p: Pt) -> Pt {
        Pt(self.0 - p.0, self.1 - p.1)
    }
}
impl Mul<f32> for Pt {
    type Output = Self;
    fn mul(self, s: f32) -> Pt {
        Pt(self.0 * s, self.1 * s)
    }
}
impl Pt {
    pub fn len(self) -> f32 {
        self.0.hypot(self.1)
    }
    pub fn unit(self) -> Self {
        self * (1. / self.len().max(1e-7))
    }
    pub fn cross(self, p: Pt) -> f32 {
        self.0 * p.1 - self.1 * p.0
    }
    pub fn dot(self, p: Pt) -> f32 {
        self.0 * p.0 + self.1 * p.1
    }
    pub fn turn(self, r: f32) -> Pt {
        let (s, c) = r.sin_cos();
        Pt(self.0 * c - self.1 * s, self.0 * s + self.1 * c)
    }
    pub fn mix(self, q: Pt, t: f32) -> Pt {
        self + (q - self) * t
    }
    pub fn scale(self, s: Pt) -> Pt {
        Pt(self.0 * s.0, self.1 * s.1)
    }
    fn valid(self) -> bool {
        self.0.abs() <= 1e6 && self.1.abs() <= 1e6
    }
}
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Bounds {
    pub a: Pt,
    pub b: Pt,
}
impl Bounds {
    pub fn new(p: Pt, q: Pt) -> Self {
        Self {
            a: Pt(p.0.min(q.0), p.1.min(q.1)),
            b: Pt(p.0.max(q.0), p.1.max(q.1)),
        }
    }
    pub fn size(self) -> Pt {
        self.b - self.a
    }
    pub fn mid(self) -> Pt {
        (self.a + self.b) * 0.5
    }
    pub fn corners(self) -> [Pt; 4] {
        [
            self.a,
            Pt(self.b.0, self.a.1),
            self.b,
            Pt(self.a.0, self.b.1),
        ]
    }
    pub fn include(self, p: Pt) -> Self {
        Self {
            a: Self::new(self.a, p).a,
            b: Self::new(self.b, p).b,
        }
    }
    pub fn contains(self, p: Pt, pad: f32) -> bool {
        p.0 >= self.a.0 - pad
            && p.1 >= self.a.1 - pad
            && p.0 <= self.b.0 + pad
            && p.1 <= self.b.1 + pad
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    pub p: Pt,
    pub left: Pt,
    pub right: Pt,
}
impl Node {
    pub fn new(p: Pt) -> Self {
        Self {
            p,
            left: p,
            right: p,
        }
    }
    pub fn map(&mut self, f: impl Fn(Pt) -> Pt) {
        self.p = f(self.p);
        self.left = f(self.left);
        self.right = f(self.right)
    }
    pub fn corner(&mut self) {
        *self = Self::new(self.p)
    }
    pub fn smooth(&mut self, d: Pt) {
        self.left = self.p - d;
        self.right = self.p + d
    }
}
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Curve {
    pub nodes: Vec<Node>,
    pub closed: bool,
}
pub fn polygon(points: impl IntoIterator<Item = Pt>, closed: bool) -> Curve {
    Curve {
        nodes: points.into_iter().map(Node::new).collect(),
        closed,
    }
}
pub fn ellipse(b: Bounds) -> Curve {
    let mut c = Curve {
        closed: true,
        ..Curve::default()
    };
    let h = b.size() * 0.5;
    for v in [Pt(0., -1.), Pt(1., 0.), Pt(0., 1.), Pt(-1., 0.)] {
        let mut n = Node::new(b.mid() + v.scale(h));
        n.smooth(Pt(-v.1, v.0).scale(h) * 0.5522848);
        c.nodes.push(n)
    }
    c
}
pub fn star(b: Bounds, points: usize, ratio: f32) -> Curve {
    polygon(
        (0..points * 2).map(|i| {
            let u = Pt(0., -0.5).turn(i as f32 * std::f32::consts::PI / points as f32);
            b.mid() + u.scale(b.size()) * if i % 2 == 0 { 1. } else { ratio }
        }),
        true,
    )
}
pub fn line_dist(p: Pt, a: Pt, b: Pt) -> (f32, f32) {
    let d = b - a;
    let t = ((p - a).dot(d) / d.dot(d).max(1e-12)).clamp(0., 1.);
    ((p - a.mix(b, t)).len(), t)
}
pub fn eval(a: Node, b: Node, t: f32) -> Pt {
    let u = 1. - t;
    a.p * (u * u * u) + a.right * (3. * u * u * t) + b.left * (3. * u * t * t) + b.p * (t * t * t)
}
impl Curve {
    pub fn count(&self) -> usize {
        self.nodes.len().saturating_sub(usize::from(!self.closed))
    }
    pub fn pair(&self, i: usize) -> (Node, Node) {
        (self.nodes[i], self.nodes[(i + 1) % self.nodes.len()])
    }
    /// de Casteljau subdivision preserves both neighboring tangents.
    pub fn split(&mut self, i: usize, t: f32) {
        let (a, b) = self.pair(i);
        let mid = a.right.mix(b.left, t);
        let r = a.p.mix(a.right, t);
        let l = b.left.mix(b.p, t);
        let j = (i + 1) % self.nodes.len();
        self.nodes[i].right = r;
        self.nodes[j].left = l;
        self.nodes.insert(
            i + 1,
            Node {
                p: eval(a, b, t),
                left: r.mix(mid, t),
                right: mid.mix(l, t),
            },
        );
    }
    pub fn flatten(&self, tol: f32) -> Vec<Pt> {
        let mut v = vec![];
        if let Some(n) = self.nodes.first() {
            v.push(n.p)
        }
        for i in 0..self.count() {
            let (a, b) = self.pair(i);
            let steps = steps(a, b, tol);
            for n in 1..=steps {
                v.push(if n == steps {
                    b.p
                } else {
                    eval(a, b, n as f32 / steps as f32)
                })
            }
        }
        v
    }
    pub fn nearest(&self, p: Pt, tol: f32) -> Option<(usize, f32, f32)> {
        let mut best = None;
        let mut d = tol;
        for i in 0..self.count() {
            let (a, b) = self.pair(i);
            let steps = steps(a, b, tol * 0.1).max(10);
            let mut prev = a.p;
            for j in 0..steps {
                let cur = eval(a, b, (j + 1) as f32 / steps as f32);
                let (dist, t) = line_dist(p, prev, cur);
                if dist < d {
                    best = Some((i, (j as f32 + t) / steps as f32, dist));
                    d = dist
                }
                prev = cur
            }
        }
        best
    }
    pub fn soften(&mut self, i: usize) {
        let len = self.nodes.len();
        if len < 2 {
            return;
        }
        let p = self.nodes[i].p;
        let before = if !self.closed && i == 0 {
            p
        } else {
            self.nodes[(i + len - 1) % len].p
        };
        let after = if !self.closed && i + 1 == len {
            p
        } else {
            self.nodes[(i + 1) % len].p
        };
        let dir = (after - before).unit();
        self.nodes[i].left = p - dir * ((p - before).len() / 3.);
        self.nodes[i].right = p + dir * ((p - after).len() / 3.);
    }
}
fn steps(a: Node, b: Node, tol: f32) -> usize {
    if a.p == a.right && b.left == b.p {
        return 1;
    }
    let m = (a.p - a.right * 2. + b.left)
        .len()
        .max((a.right - b.left * 2. + b.p).len());
    (m / tol.max(0.001)).sqrt().ceil().clamp(2., 128.) as usize
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub fill: Option<u32>,
    pub end: Option<u32>,
    pub stroke: Option<u32>,
    pub width: f32,
    pub alpha: u8,
    pub even: bool,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            fill: Some(0),
            end: None,
            stroke: None,
            width: 1.,
            alpha: 100,
            even: false,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    pub group: u32,
    pub name: String,
    pub paths: Vec<Curve>,
    pub style: Style,
    pub image: Option<Arc<Image>>,
    pub visible: bool,
    pub locked: bool,
}
impl Object {
    pub fn new(name: &str, c: Curve, style: Style) -> Self {
        Self {
            name: name.into(),
            paths: vec![c],
            style,
            image: None,
            visible: true,
            locked: false,
            group: 0,
        }
    }
    pub fn bitmap(name: &str, img: Image, b: Bounds) -> Self {
        let mut o = Self::new(name, polygon(b.corners(), true), Style::default());
        o.image = Some(Arc::new(img));
        o
    }
    pub fn map(&mut self, f: impl Fn(Pt) -> Pt) {
        for n in self.paths.iter_mut().flat_map(|c| &mut c.nodes) {
            n.map(&f)
        }
    }
    pub fn shift(&mut self, v: Pt) {
        self.map(|p| p + v)
    }
    pub fn bounds(&self) -> Bounds {
        let start = self
            .paths
            .iter()
            .find_map(|c| c.nodes.first())
            .map_or(Pt::default(), |n| n.p);
        let mut r = Bounds::new(start, start);
        for c in &self.paths {
            for n in &c.nodes {
                r = r.include(n.p)
            }
            for i in 0..c.count() {
                let (a, b) = c.pair(i);
                if a.right == a.p && b.left == b.p {
                    continue;
                }
                let q = a.right - a.p;
                let u = (b.left - a.right) - q;
                let v = (b.p - b.left) - (b.left - a.right) - u;
                for (a1, b1, c1) in [(v.0, u.0, q.0), (v.1, u.1, q.1)] {
                    let disc = b1 * b1 - a1 * c1;
                    if disc < 0. {
                        continue;
                    }
                    for t in if a1.abs() < 1e-6 {
                        [-c1 / (2. * b1), 0.]
                    } else {
                        [(-b1 + disc.sqrt()) / a1, (-b1 - disc.sqrt()) / a1]
                    } {
                        if t > 0. && t < 1. {
                            r = r.include(eval(a, b, t))
                        }
                    }
                }
            }
        }
        r
    }
    pub fn hit(&self, p: Pt, tol: f32) -> bool {
        if !self.visible || self.locked {
            return false;
        }
        let d = tol
            + if self.style.stroke.is_some() {
                self.style.width * 0.5
            } else {
                0.
            };
        if !self.bounds().contains(p, d) {
            return false;
        }
        let mut winding = 0;
        for c in &self.paths {
            let poly = c.flatten(tol * 0.1);
            if poly.windows(2).any(|a| line_dist(p, a[0], a[1]).0 <= d) {
                return true;
            }
            winding += wind(&poly, p)
        }
        (self.style.fill.is_some() || self.image.is_some()) && inside(winding, self.style.even)
    }
}
fn inside(w: i32, even: bool) -> bool {
    if even {
        w % 2 != 0
    } else {
        w != 0
    }
}
fn wind(poly: &[Pt], p: Pt) -> i32 {
    let mut n = 0;
    for (&a, &b) in poly.iter().zip(poly.iter().cycle().skip(1)) {
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) {
            n += if b.1 > a.1 { 1 } else { -1 }
        }
    }
    n
}
#[derive(Clone, PartialEq, Debug)]
pub struct Art {
    pub w: u32,
    pub h: u32,
    pub objects: Vec<Object>,
}
impl Art {
    /// Give each top-level group a document-local number in paint order.
    pub fn group_ids(&mut self) {
        let mut previous = 0;
        let mut next = 0;
        for o in &mut self.objects {
            if o.group != 0 && o.group != previous {
                next += 1
            }
            previous = o.group;
            if previous != 0 {
                o.group = next
            }
        }
    }
    pub fn append(&mut self, mut objects: Vec<Object>) {
        let offset = self.objects.iter().map(|o| o.group).max().unwrap_or(0);
        for o in &mut objects {
            if o.group != 0 {
                o.group += offset
            }
        }
        self.objects.append(&mut objects);
        self.group_ids()
    }
    pub fn new(w: u32, h: u32) -> Result<Self> {
        crate::area(w, h)?;
        Ok(Self {
            w,
            h,
            objects: vec![],
        })
    }
    pub fn validate(&self) -> Result<()> {
        crate::area(self.w, self.h)?;
        if self.objects.len() > 1024 {
            return Err("Limit the artwork to 1,024 objects.".into());
        }
        let mut size = 0;
        let mut count = 0;
        for o in &self.objects {
            if let Some(img) = &o.image {
                size += img.bytes();
                if o.paths.len() != 1 || o.paths[0].nodes.len() != 4 {
                    return Err("Invalid image placement.".into());
                }
            }
            if o.paths.is_empty()
                || o.style.width < 0.
                || o.style.width > 2048.
                || !o.style.width.is_finite()
                || o.style.alpha > 100
                || o.name.len() > 1024
            {
                return Err("Invalid vector object.".into());
            }
            for c in &o.paths {
                count += c.nodes.len();
                if c.nodes.is_empty()
                    || c.nodes
                        .iter()
                        .any(|n| ![n.left, n.p, n.right].into_iter().all(Pt::valid))
                {
                    return Err("Invalid path coordinates.".into());
                }
            }
        }
        if count > 100_000 || size > crate::DOCUMENT_BYTES {
            return Err("Reduce artwork to 100,000 anchors or 256 MB of images.".into());
        }
        Ok(())
    }
}
