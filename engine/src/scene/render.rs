use super::*;

#[derive(Clone, Copy, Default)]
pub struct View {
    pub selected: Option<usize>,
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
struct World<'a> {
    scene: &'a Scene,
    tris: Vec<Tri>,
    nodes: Vec<Node>,
    light: V,
}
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

impl<'a> World<'a> {
    fn new(scene: &'a Scene) -> Self {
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
            scene,
            tris,
            nodes: vec![],
            light: direction(scene.sun, scene.elevation),
        };
        if !w.tris.is_empty() {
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
    fn sample(&self, r: Ray, view: View, q: Quality, jitter: V) -> (V, usize) {
        let scene = self.scene;
        let bg = V::rgb(scene.background);
        let l = (self.light + jitter * 0.085).unit();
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
        let Some(hit) = self.trace(r, 1e7, false) else {
            if view.transparent {
                return (ZERO, usize::MAX);
            }
            let mut c = bg * (1.08 - r.dir.1 * 0.33);
            if (scene.floor || view.grid) && r.dir.1 < -0.0001 && r.origin.1 > scene.floor_y {
                let d = (scene.floor_y - r.origin.1) / r.dir.1;
                let p = r.origin + r.dir * d;
                let falloff = 1. / (1. + (p - scene.camera.target).len() / scene.camera.distance);
                if scene.floor {
                    c = c * (0.86 + 0.58 * falloff) * (0.41 + 0.59 * shadow(p, Y))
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
        let f = &o.mesh.faces[t.face];
        let u = hit.u;
        let v = hit.v;
        let a = 1. - u - v;
        let p = r.origin + r.dir * hit.d;
        let mut n = (t.n[0] * a + t.n[1] * u + t.n[2] * v).unit();
        if n.dot(r.dir) > 0. {
            n = -n
        }
        let mut color = V::rgb(f.color.unwrap_or(o.color));
        if let Some(tex) = &o.texture {
            let axis = |i: usize, size: u32| {
                let uv = t.uv[0][i] * a + t.uv[1][i] * u + t.uv[2][i] * v;
                ((uv.rem_euclid(1.) * size as f32) as u32).min(size - 1)
            };
            let px = tex.pixels[(axis(1, tex.h) * tex.w + axis(0, tex.w)) as usize];
            let k = (px >> 24) as f32 / 255.;
            color = color * (1. - k) + V::rgb(px) * k
        }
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
        let lin = base * (env + scene.power * diffuse * vis * (0.74 - 0.38 * o.metal))
            + (ONE * (1. - o.metal) + base * o.metal) * spec
            + V(0.55, 0.76, 1.) * ((rim * 0.35 + fresnel * 0.14) * scene.ambient * 2.);
        let tone = |x: f32| {
            let y = x.max(0.) * scene.exposure;
            (y / (1. + 0.24 * y)).sqrt()
        };
        let mut c = V(tone(lin.0), tone(lin.1), tone(lin.2));
        let selected = view.selected == Some(t.object);
        if selected && view.face == Some(t.face) {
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
    let w = World::new(scene);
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
    scene.validate()?;
    let mut image = Image::new(w, h, 0)?;
    let world = World::new(scene);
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
            let world = &world;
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
                        let ray = Ray::camera(
                            scene.camera,
                            (x + dx) / w as f32,
                            (y + dy) / h as f32,
                            w as f32 / h as f32,
                        );
                        let (rgb, id) = world.sample(ray, view, quality, V(dx - 0.5, dy - 0.5, 0.));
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
