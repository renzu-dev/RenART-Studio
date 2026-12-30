use super::*;
#[path = "raster.rs"]
mod raster;
use raster::Projection;

#[derive(Clone, Copy, Default)]
pub struct View {
    pub selected: Option<usize>,
    pub others: Selection,
    pub face: Option<usize>,
    pub wire: bool,
    pub grid: bool,
    pub transparent: bool,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Quality {
    Draft,
    Studio,
    Final,
}

#[derive(Clone, Copy)]
struct Ray {
    origin: V,
    dir: V,
    inv: V,
}
impl Ray {
    fn new(origin: V, dir: V) -> Self {
        let inv = |x: f32| if x.abs() < 1e-14 { 1e14 } else { 1. / x };
        Self {
            origin,
            dir,
            inv: V(inv(dir.0), inv(dir.1), inv(dir.2)),
        }
    }
    fn camera(cam: Camera, x: f32, y: f32, aspect: f32) -> Self {
        let [right, up, back] = cam.axes();
        let d = (right * ((x - 0.5) * aspect) + up * (0.5 - y)) * cam.height();
        if cam.ortho {
            Self::new(cam.eye() + d, -back)
        } else {
            Self::new(cam.eye(), (d - back * cam.distance).unit())
        }
    }
}
#[derive(Clone)]
struct Tri {
    a: V,
    e: V,
    f: V,
    n: [V; 3],
    uv: [[f32; 2]; 3],
    object: usize,
    face: usize,
    diagonal: u8,
}
impl Tri {
    fn centroid(&self) -> V {
        self.a + (self.e + self.f) * (1. / 3.)
    }
    fn hit(&self, r: Ray, max: f32) -> Option<(f32, f32, f32)> {
        let p = r.dir.cross(self.f);
        let det = self.e.dot(p);
        if det.abs() < 1e-14 {
            return None;
        }
        let t = r.origin - self.a;
        let u = t.dot(p) / det;
        if !(0.0..=1.).contains(&u) {
            return None;
        }
        let q = t.cross(self.e);
        let v = r.dir.dot(q) / det;
        if v < 0. || u + v > 1. {
            return None;
        }
        let d = self.f.dot(q) / det;
        (d > 1e-5 && d < max).then_some((d, u, v))
    }
}
struct Node {
    lo: V,
    hi: V,
    range: std::ops::Range<usize>,
    children: Option<[usize; 2]>,
}
struct World {
    scene: Scene,
    tris: Vec<Tri>,
    nodes: Vec<Node>,
    light: V,
}
#[derive(Clone, Copy)]
struct Hit {
    idx: usize,
    d: f32,
    u: f32,
    v: f32,
}
impl Node {
    fn test(&self, r: Ray, max: f32) -> bool {
        let a = (self.lo - r.origin) * r.inv;
        let b = (self.hi - r.origin) * r.inv;
        let l = a.min(b);
        let h = a.max(b);
        l.0.max(l.1).max(l.2).max(0.) <= h.0.min(h.1).min(h.2).min(max)
    }
}

pub(super) fn normals(o: &Object) -> Vec<[V; 4]> {
    let m = &o.mesh;
    let p: Vec<_> = m
        .points
        .iter()
        .map(|&v| (v * o.scale).rotate(o.rotation))
        .collect();
    let mut avg = vec![ZERO; p.len()];
    let normals: Vec<_> = m
        .faces
        .iter()
        .map(|f| {
            let [a, b, c, d] = f.ids.map(|i| p[i]);
            let n = (c - a).cross(d - b).unit();
            for &i in f.vertices() {
                avg[i] = avg[i] + n
            }
            n
        })
        .collect();
    m.faces
        .iter()
        .zip(normals)
        .map(|(f, n)| {
            f.ids.map(|i| {
                let smooth = avg[i].unit();
                if o.smooth && smooth.dot(n) > 0.75 {
                    smooth
                } else {
                    n
                }
            })
        })
        .collect()
}

impl World {
    fn new(scene: &Scene, accel: bool) -> Self {
        let mut tris = vec![];
        for (object, o) in scene.objects.iter().enumerate().filter(|(_, o)| o.visible) {
            let p: Vec<_> = o.mesh.points.iter().map(|&a| o.world(a)).collect();
            let ns = normals(o);
            for (face, f) in o.mesh.faces.iter().enumerate() {
                let a = p[f.ids[0]];
                for i in 1..f.count() - 1 {
                    let corners = [0, i, i + 1];
                    tris.push(Tri {
                        a,
                        e: p[f.ids[i]] - a,
                        f: p[f.ids[i + 1]] - a,
                        n: corners.map(|c| ns[face][c]),
                        uv: corners.map(|c| f.uv[c]),
                        object,
                        face,
                        diagonal: if f.count() == 3 { 0 } else { i as u8 },
                    })
                }
            }
        }
        let mut w = Self {
            scene: scene.clone(),
            tris,
            nodes: vec![],
            light: direction(scene.sun, scene.elevation),
        };
        if accel && !w.tris.is_empty() {
            w.split(0, w.tris.len());
        }
        w
    }
    fn split(&mut self, a: usize, b: usize) -> usize {
        let id = self.nodes.len();
        let mut lo = ONE * 1e14;
        let mut hi = -lo;
        for t in &self.tris[a..b] {
            for p in [t.a, t.a + t.e, t.a + t.f] {
                lo = lo.min(p);
                hi = hi.max(p)
            }
        }
        self.nodes.push(Node {
            lo: lo - ONE * 0.00001,
            hi: hi + ONE * 0.00001,
            range: a..b,
            children: None,
        });
        if b - a > 6 {
            let s = hi - lo;
            let axis = if s.0 > s.1 && s.0 > s.2 {
                0
            } else if s.1 > s.2 {
                1
            } else {
                2
            };
            let mid = (a + b) / 2;
            self.tris[a..b].select_nth_unstable_by(mid - a, |l, r| {
                l.centroid().get(axis).total_cmp(&r.centroid().get(axis))
            });
            self.nodes[id].children = Some([self.split(a, mid), self.split(mid, b)]);
        }
        id
    }
    fn visit(&self, id: usize, r: Ray, h: &mut Hit, any: bool) -> bool {
        let node = &self.nodes[id];
        if !node.test(r, h.d) {
            return false;
        }
        if let Some([a, b]) = node.children {
            let hit = self.visit(a, r, h, any);
            if hit && any {
                return true;
            }
            return self.visit(b, r, h, any) || hit;
        }
        let mut found = false;
        for i in node.range.clone() {
            if let Some((d, u, v)) = self.tris[i].hit(r, h.d) {
                *h = Hit { idx: i, d, u, v };
                found = true;
                if any {
                    break;
                }
            }
        }
        found
    }
    fn trace(&self, r: Ray, limit: f32, shadow: bool) -> Option<Hit> {
        let mut h = Hit {
            idx: 0,
            d: limit,
            u: 0.,
            v: 0.,
        };
        (!self.nodes.is_empty() && self.visit(0, r, &mut h, shadow)).then_some(h)
    }
    fn albedo(&self, t: &Tri, hit: Hit) -> V {
        let o = &self.scene.objects[t.object];
        let base = V::rgb(o.mesh.faces[t.face].color.unwrap_or(o.color));
        let Some(im) = o.texture.as_ref() else {
            return base;
        };
        // Sample four texels with wrapping at UV seams. Composite transparent
        // pixels over the base before interpolation to avoid dark edge halos.
        let axis = |i: usize, size: u32| {
            let uv = t.uv[0][i] * (1. - hit.u - hit.v) + t.uv[1][i] * hit.u + t.uv[2][i] * hit.v;
            let p = uv.rem_euclid(1.) * size as f32 - 0.5;
            let index = (p.floor() as i32).rem_euclid(size as i32) as u32;
            (index, (index + 1) % size, p - p.floor())
        };
        let (x, x1, u) = axis(0, im.w);
        let (y, y1, v) = axis(1, im.h);
        let texel = |x: u32, y: u32| {
            let px = im.pixels[(y * im.w + x) as usize];
            let a = (px >> 24) as f32 / 255.;
            base * (1. - a) + V::rgb(px) * a
        };
        let row = |j| texel(x, j) * (1. - u) + texel(x1, j) * u;
        row(y) * (1. - v) + row(y1) * v
    }
    fn reflection(&self, p: V, n: V, dir: V) -> V {
        let scene = &self.scene;
        if let Some(h) = self.trace(Ray::new(p + n * 0.00035, dir), 1e7, false) {
            let t = &self.tris[h.idx];
            let color = self.albedo(t, h);
            let diffuse = t.e.cross(t.f).unit().dot(self.light).abs();
            return color * color * (scene.ambient * 0.7 + scene.power * diffuse * 0.48);
        }
        let horizon = 1. - dir.1.abs();
        let studio = if dir.1 < 0. && scene.floor {
            0.33 + 0.48 * dir.1.abs()
        } else {
            0.16 + 0.85 * dir.1.max(0.)
        };
        let sky = V::rgb(scene.background);
        (ONE * studio + sky * sky * (horizon * 0.55)) * scene.ambient
    }
    fn sample(
        &self,
        r: Ray,
        view: View,
        q: Quality,
        jitter: V,
        primary: Option<Hit>,
    ) -> (V, usize) {
        let scene = &self.scene;
        let bg = V::rgb(scene.background);
        let l = (self.light + jitter * 0.05).unit();
        let shadow = |p, n: V| {
            if q != Quality::Draft
                && self
                    .trace(Ray::new(p + n * 0.00025, l), 1e7, true)
                    .is_some()
            {
                0.1
            } else {
                1.
            }
        };
        let Some(hit) = primary else {
            if view.transparent {
                return (ZERO, usize::MAX);
            }
            let mut c = bg * (1.08 - r.dir.1 * 0.33);
            if (scene.floor || view.grid) && r.dir.1 < -0.0001 && r.origin.1 > scene.floor_y {
                let d = (scene.floor_y - r.origin.1) / r.dir.1;
                let p = r.origin + r.dir * d;
                let falloff = 1. / (1. + (p - scene.camera.target).len() / scene.camera.distance);
                if scene.floor {
                    let vis = if self.light.1 > 0. && scene.power > 0. {
                        shadow(p, Y)
                    } else {
                        1.
                    };
                    let radial = (p - scene.camera.target).len() / scene.camera.height();
                    let grad = 0.64 + 0.86 / (1. + radial * radial * 1.95);
                    // Fade the floor gently into the horizon.
                    let fade = (falloff * 3.5).min(1.);
                    let level = 1. - (1. - vis) * 0.71 * (scene.power / 1.25).min(1.);
                    c = c * ((1. - fade) + fade * grad * level);
                    if q != Quality::Draft && radial < 1.45 {
                        let dir = (Y + jitter * 0.38).unit();
                        let radius = 0.42;
                        if let Some(h) = self.trace(Ray::new(p + Y * 0.0004, dir), radius, false) {
                            c = c * (0.35 + 0.65 * (h.d / radius).sqrt())
                        }
                    }
                }
                if view.grid {
                    let k = (scene.camera.height().log10() - 1.).round().clamp(-3., 4.);
                    let size = 10f32.powf(k);
                    let t = 0.002
                        * scene.camera.height()
                        * if scene.camera.ortho {
                            1.
                        } else {
                            d / scene.camera.distance
                        };
                    let line = |v: f32| ((v / size).round() * size - v).abs() < t * 0.38;
                    if p.0.abs() < t {
                        c = V(0.33, 0.57, 0.88)
                    } else if p.2.abs() < t {
                        c = V(0.94, 0.36, 0.3)
                    } else if line(p.0) || line(p.2) {
                        c = c + ONE * (0.15 * falloff)
                    }
                }
            }
            return (c, 0);
        };
        let t = &self.tris[hit.idx];
        let o = &scene.objects[t.object];

        let u = hit.u;
        let v = hit.v;
        let a = 1. - u - v;
        let p = r.origin + r.dir * hit.d;
        let mut n = (t.n[0] * a + t.n[1] * u + t.n[2] * v).unit();
        if n.dot(r.dir) > 0. {
            n = -n
        }
        let color = self.albedo(t, hit);
        let diffuse = n.dot(l).max(0.);
        let vis = if diffuse > 0. { shadow(p, n) } else { 0. };
        let refl = r.dir - n * (2. * r.dir.dot(n));
        let fresnel = (1. + n.dot(r.dir)).max(0.).powi(4);
        let shiny = 1. - o.rough;
        let glint = refl.dot(l).max(0.).powf(4. + shiny.powi(4) * 290.);
        let strip = |d: V| ((1. - (refl - d.unit()).len() * 1.85).max(0.)).powf(0.5 + o.rough * 2.);
        let panel = strip(V(0.85, 0.6, 0.2)) + strip(V(-0.75, 0.52, -0.42));
        let rim = n.dot(V(0.35, 0.6, -0.72)).max(0.).powi(3);
        let base = color * color;
        let env = scene.ambient * (0.36 + 0.46 * (1. + n.1)) * (1. - 0.48 * o.metal);
        let spec = scene.power
            * (glint * vis * (0.045 + 0.85 * shiny.powi(4))
                + panel * shiny.powi(2) * (0.26 + o.metal * 0.75));
        let mut lin = base * (env + scene.power * diffuse * vis * (0.74 - 0.38 * o.metal))
            + (ONE * (1. - o.metal) + base * o.metal) * spec
            + V(0.55, 0.76, 1.) * ((rim * 0.35 + fresnel * 0.14) * scene.ambient * 2.);
        if q != Quality::Draft {
            let reflective = (o.metal * 0.7 + 0.09 * fresnel) * shiny * shiny;
            if reflective > 0.025 {
                let reflected = self.reflection(p, n, refl);
                lin = lin * (1. - reflective * 0.67)
                    + reflected * (base * o.metal + ONE * (1. - o.metal)) * reflective
            }
            // A nearby surface blocks part of the indirect light.
            let axis = if n.1.abs() < 0.86 { Y } else { X };
            let tangent = n.cross(axis).unit();
            let side = n.cross(tangent);
            let probe = (n + tangent * (jitter.0 * 2.7) + side * (jitter.1 * 2.7)).unit();
            let limit = 0.13;
            if let Some(h) = self.trace(Ray::new(p + n * 0.0004, probe), limit, false) {
                lin = lin * (0.73 + 0.27 * (h.d / limit).sqrt())
            }
        }
        let tone = |x: f32| {
            let y = x.max(0.) * scene.exposure;
            (y / (1. + 0.24 * y)).sqrt()
        };
        let mut c = V(tone(lin.0), tone(lin.1), tone(lin.2));
        let selected = view.selected == Some(t.object) || view.others.contains(t.object);
        if view.selected == Some(t.object) && view.face == Some(t.face) {
            c = c * 0.53 + V(1., 0.64, 0.1) * 0.47
        }
        if view.wire
            && (a < 0.018 || (t.diagonal != 1 && u < 0.018) || (t.diagonal != 2 && v < 0.018))
        {
            c = if selected {
                V(1., 0.79, 0.3)
            } else {
                V(0.03, 0.05, 0.09)
            }
        }
        (c, if selected { 1 } else { 0 })
    }
}

pub fn pick(scene: &Scene, x: f32, y: f32, aspect: f32) -> Option<(usize, usize)> {
    scene.validate().ok()?;
    let w = World::new(scene, true);
    let h = w.trace(Ray::camera(scene.camera, x, y, aspect), 1e7, false)?;
    let t = &w.tris[h.idx];
    Some((t.object, t.face))
}
pub fn render(scene: &Scene, w: u32, h: u32, view: View, quality: Quality) -> Result<Image> {
    render_until(
        scene,
        w,
        h,
        view,
        quality,
        &std::sync::atomic::AtomicBool::new(false),
    )
}
/// Stop a superseded preview at the next scanline. The caller discards cancelled frames.
pub fn render_until(
    scene: &Scene,
    w: u32,
    h: u32,
    view: View,
    quality: Quality,
    stale: &std::sync::atomic::AtomicBool,
) -> Result<Image> {
    Renderer::default().frame(scene, w, h, view, quality, stale)
}

/// One per preview worker. Arc identity detects copy-on-write mesh edits.
#[derive(Default)]
pub struct Renderer {
    world: Option<World>,
}
impl Renderer {
    pub fn frame(
        &mut self,
        scene: &Scene,
        w: u32,
        h: u32,
        view: View,
        quality: Quality,
        stale: &std::sync::atomic::AtomicBool,
    ) -> Result<Image> {
        scene.validate()?;
        let mut image = Image::new(w, h, 0)?;
        let draft = quality == Quality::Draft;
        let projection = Projection::new(scene.camera, w, h);
        let same = self.world.as_ref().is_some_and(|old| {
            let prev = &old.scene.objects;
            prev.len() == scene.objects.len()
                && prev.iter().zip(&scene.objects).all(|(a, b)| {
                    a.visible == b.visible
                        && a.smooth == b.smooth
                        && a.pos == b.pos
                        && a.rotation == b.rotation
                        && a.scale == b.scale
                        && Arc::ptr_eq(&a.mesh, &b.mesh)
                })
        });
        if !same {
            self.world = Some(World::new(scene, !draft))
        }
        let world = self.world.as_mut().unwrap();
        if same {
            world.scene = scene.clone();
            world.light = direction(scene.sun, scene.elevation)
        }
        let pixels = if draft && image.pixels.len() <= 1_000_000 {
            projection.buffer(&world.tris)
        } else {
            None
        };
        if pixels.is_none() && world.nodes.is_empty() && !world.tris.is_empty() {
            world.split(0, world.tris.len());
        }
        let world = &*world;
        let back = scene.camera.axes()[2];
        let projection = &projection;
        let pixels = pixels.as_deref();
        let n = std::thread::available_parallelism()
            .map_or(2, usize::from)
            .min(12);
        let mut selected = vec![false; image.pixels.len()];
        let chunk = (h as usize).div_ceil(n) * w as usize;
        std::thread::scope(|s| {
            for (j, (dst, mask)) in image
                .data()
                .chunks_mut(chunk)
                .zip(selected.chunks_mut(chunk))
                .enumerate()
            {
                s.spawn(move || {
                    let count = if quality == Quality::Draft { 1 } else { 4 };
                    for (k, px) in dst.iter_mut().enumerate() {
                        if k.is_multiple_of(w as usize)
                            && stale.load(std::sync::atomic::Ordering::Relaxed)
                        {
                            return;
                        }
                        let i = k + j * chunk;
                        let x = (i % w as usize) as f32;
                        let y = (i / w as usize) as f32;
                        let mut c = ZERO;
                        let mut hits = 0;
                        for z in 0..count {
                            let (dx, dy) = if count == 1 {
                                (0.5, 0.5)
                            } else {
                                [
                                    (0.125, 0.375),
                                    (0.375, 0.875),
                                    (0.625, 0.125),
                                    (0.875, 0.625),
                                ][z]
                            };
                            let ray = projection.ray(x + dx, y + dy);
                            let primary = if let Some(buf) = pixels {
                                let mut hit = buf[i];
                                hit.d /= (-ray.dir.dot(back)).max(1e-6);
                                (hit.idx != usize::MAX).then_some(hit)
                            } else {
                                world.trace(ray, 1e7, false)
                            };
                            let (rgb, id) = world.sample(
                                ray,
                                view,
                                quality,
                                V(dx - 0.5, dy - 0.5, 0.),
                                primary,
                            );
                            if id != usize::MAX {
                                hits += 1;
                                c = c + rgb;
                                mask[k] |= id == 1
                            }
                        }
                        if hits > 0 {
                            *px = (c * (1. / hits as f32)).pack() & 0xffffff
                                | ((hits * 255 / count) as u32) << 24
                        }
                    }
                });
            }
        });
        if stale.load(std::sync::atomic::Ordering::Relaxed) {
            return Err("Superseded frame".into());
        }
        if view.selected.is_some() {
            let stride = w as usize;
            for (i, p) in image.data().iter_mut().enumerate() {
                if !selected[i]
                    && ((!i.is_multiple_of(stride) && selected[i - 1])
                        || (!(i + 1).is_multiple_of(stride) && selected[i + 1])
                        || (i >= stride && selected[i - stride])
                        || (i + stride < selected.len() && selected[i + stride]))
                {
                    *p = 0xffffca46
                }
            }
        }
        Ok(image)
    }
}
