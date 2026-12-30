use super::*;
use std::{collections::HashMap, fmt::Write};
const MAGIC: &[u8] = b"RenART3D\x01";
#[derive(Default)]
struct Writer(Vec<u8>);
impl Writer {
    fn n(&mut self, n: u32) {
        self.0.extend(n.to_le_bytes())
    }
    fn f(&mut self, v: f32) {
        self.n(v.to_bits())
    }
    fn v(&mut self, p: V) {
        for v in p.list() {
            self.f(v)
        }
    }
}
pub fn write(s: &Scene) -> Result<Vec<u8>> {
    s.validate()?;
    let mut w = Writer(MAGIC.into());
    let c = s.camera;
    w.v(c.target);
    for v in [
        c.yaw,
        c.pitch,
        c.distance,
        c.fov,
        s.sun,
        s.elevation,
        s.power,
        s.ambient,
        s.floor_y,
        s.exposure,
    ] {
        w.f(v)
    }
    w.n(c.ortho as u32);
    w.n(s.floor as u32);
    w.n(s.background);
    w.n(s.objects.len() as u32);
    let mut textures = HashMap::new();
    for o in &s.objects {
        w.n(o.name.len() as u32);
        w.0.extend(o.name.as_bytes());
        w.v(o.pos);
        w.v(o.rotation);
        w.v(o.scale);
        w.n(o.visible as u32);
        w.n(o.smooth as u32);
        w.n(o.color);
        w.f(o.rough);
        w.f(o.metal);
        if let Some(im) = &o.texture {
            let key = (Arc::as_ptr(&im.pixels), im.w, im.h);
            if let Some(&id) = textures.get(&key) {
                w.n(id)
            } else {
                let id = textures.len() as u32 + 1;
                textures.insert(key, id);
                w.n(id);
                w.n(im.w);
                w.n(im.h);
                for &px in im.pixels.iter() {
                    w.n(px)
                }
            }
        } else {
            w.n(0)
        }
        w.n(o.mesh.points.len() as u32);
        w.n(o.mesh.faces.len() as u32);
        for &p in &o.mesh.points {
            w.v(p)
        }
        for f in &o.mesh.faces {
            for i in f.ids {
                w.n(i as u32)
            }
            for v in f.uv.iter().flatten() {
                w.f(*v)
            }
            w.n(f.color.is_some() as u32);
            w.n(f.color.unwrap_or(0))
        }
    }
    need(w.0.len() <= 128 << 20)?;
    Ok(w.0)
}
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n).ok_or(BAD)?;
        self.0 = b;
        Ok(a)
    }
    fn n(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn size(&mut self, max: usize) -> Result<usize> {
        let n = self.n()? as usize;
        need(n <= max)?;
        Ok(n)
    }
    fn flag(&mut self) -> Result<bool> {
        Ok(self.size(1)? == 1)
    }
    fn f(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.n()?))
    }
    fn v(&mut self) -> Result<V> {
        Ok(V(self.f()?, self.f()?, self.f()?))
    }
}
pub fn read(bytes: &[u8]) -> Result<Scene> {
    let mut r = Reader(bytes);
    need(bytes.len() <= 128 << 20 && r.take(MAGIC.len())? == MAGIC)?;
    let mut camera = Camera {
        target: r.v()?,
        yaw: r.f()?,
        pitch: r.f()?,
        distance: r.f()?,
        fov: r.f()?,
        ortho: false,
    };
    let (sun, elevation, power, ambient, floor_y, exposure) =
        (r.f()?, r.f()?, r.f()?, r.f()?, r.f()?, r.f()?);
    camera.ortho = r.flag()?;
    let mut s = Scene {
        objects: vec![],
        camera,
        sun,
        elevation,
        power,
        ambient,
        floor_y,
        exposure,
        floor: r.flag()?,
        background: r.n()?,
    };
    let mut textures = Vec::<Image>::new();
    let mut room = MAX_TEXTURES;
    let mut points = MAX_VERTICES;
    let mut tris = MAX_TRIS;
    for _ in 0..r.size(MAX_OBJECTS)? {
        let n = r.size(400)?;
        let name = std::str::from_utf8(r.take(n)?).map_err(|_| BAD)?;
        let mut o = Object::new(name, Mesh::default());
        need(o.name == name)?;
        o.pos = r.v()?;
        o.rotation = r.v()?;
        o.scale = r.v()?;
        o.visible = r.flag()?;
        o.smooth = r.flag()?;
        o.color = r.n()?;
        o.rough = r.f()?;
        o.metal = r.f()?;
        let id = r.size(textures.len() + 1)?;
        if id > 0 {
            if id > textures.len() {
                let (w, h) = (r.n()?, r.n()?);
                let size = crate::area(w, h)? * 4;
                room = room.checked_sub(size).ok_or(LIMIT)?;
                let raw = r.take(size)?;
                let mut im = Image::new(w, h, 0)?;
                for (px, src) in im.data().iter_mut().zip(raw.as_chunks::<4>().0) {
                    *px = u32::from_le_bytes(*src)
                }
                textures.push(im)
            }
            o.texture = Some(textures[id - 1].clone())
        }
        let nv = r.size(points)?;
        points -= nv;
        let nf = r.size(tris)?;
        let mesh = o.edit();
        for _ in 0..nv {
            mesh.points.push(r.v()?)
        }
        for _ in 0..nf {
            let mut f = Face::new([0; 4]);
            for i in &mut f.ids {
                *i = r.size(nv)?
            }
            for v in f.uv.iter_mut().flatten() {
                *v = r.f()?
            }
            f.color = r.flag()?.then_some(r.n()?);
            tris = tris.checked_sub(f.count() - 2).ok_or(LIMIT)?;
            mesh.faces.push(f)
        }
        s.objects.push(o)
    }
    need(r.0.is_empty())?;
    s.validate()?;
    Ok(s)
}
pub fn obj(s: &Scene) -> Result<String> {
    s.validate()?;
    let mut out = String::from("# RenART 3D • Y up\n");
    let mut v = 1;
    let mut uv = 1;
    for o in s.objects.iter().filter(|o| o.visible) {
        writeln!(out, "o {}", o.name.replace('#', "_")).unwrap();
        for &p in &o.mesh.points {
            let V(x, y, z) = o.world(p);
            writeln!(out, "v {x} {y} {z}").unwrap()
        }
        for f in &o.mesh.faces {
            for [u, t] in &f.uv[..f.count()] {
                writeln!(out, "vt {u} {}", 1. - t).unwrap()
            }
            out.push('f');
            for i in f.vertices() {
                write!(out, " {}/{uv}", v + i).unwrap();
                uv += 1
            }
            out.push('\n')
        }
        v += o.mesh.points.len()
    }
    need(v > 1)?;
    Ok(out)
}
fn num(s: Option<&str>) -> Result<f32> {
    s.ok_or(BAD)?.parse().map_err(|_| BAD.into())
}
fn index(s: &str, n: usize) -> Result<usize> {
    let k = s.parse::<i32>().map_err(|_| BAD)? as i64;
    let id = if k < 0 { n as i64 + k } else { k - 1 };
    need(id >= 0 && (id as usize) < n)?;
    Ok(id as usize)
}
pub(super) fn imported(mut objects: Vec<Object>) -> Result<Scene> {
    need(!objects.is_empty())?;
    for o in &mut objects {
        o.center_pivot()
    }
    let mut s = Scene {
        objects,
        ..Scene::default()
    };
    s.validate()?;
    s.frame(None);
    s.floor_y = s
        .objects
        .iter()
        .map(|o| o.bounds().0 .1)
        .fold(f32::INFINITY, f32::min)
        .max(-99999.);
    s.validate()?;
    Ok(s)
}
pub fn from_obj(data: &str) -> Result<Scene> {
    let mut objects = vec![];
    let mut points = vec![];
    let mut tex = vec![];
    let mut mesh = Mesh::default();
    let mut map = HashMap::new();
    let mut name = "Mesh";
    let mut budget = MAX_TRIS;
    let mut verts = MAX_VERTICES;
    for line in data.lines() {
        let line = line.split('#').next().unwrap().trim();
        let mut it = line.split_whitespace();
        match it.next() {
            Some("o" | "g") => {
                if !mesh.faces.is_empty() {
                    objects.push(Object::new(name, std::mem::take(&mut mesh)));
                    map.clear();
                    need(objects.len() < MAX_OBJECTS)?
                }
                name = line[1..].trim()
            }
            Some("v") => {
                need(points.len() < MAX_VERTICES)?;
                points.push(V(num(it.next())?, num(it.next())?, num(it.next())?))
            }
            Some("vt") => {
                need(tex.len() < 3 * MAX_TRIS)?;
                tex.push([num(it.next())?, 1. - num(it.next())?])
            }
            Some("f") => {
                let mut poly = vec![];
                for spec in it {
                    need(poly.len() < 4096)?;
                    let mut attr = spec.split('/');
                    let k = index(attr.next().ok_or(BAD)?, points.len())?;
                    let id = if let Some(&id) = map.get(&k) {
                        id
                    } else {
                        verts = verts.checked_sub(1).ok_or(LIMIT)?;
                        let id = mesh.points.len();
                        mesh.points.push(points[k]);
                        map.insert(k, id);
                        id
                    };
                    let uv = attr
                        .next()
                        .filter(|v| !v.is_empty())
                        .map(|v| index(v, tex.len()).map(|i| tex[i]))
                        .transpose()?;
                    poly.push((id, uv))
                }
                let n = poly.len();
                need(n >= 3)?;
                budget = budget.checked_sub(n - 2).ok_or(LIMIT)?;
                for j in 1..if n == 4 { 2 } else { n - 1 } {
                    let order = [0, j, j + 1, if n == 4 { 3 } else { j + 1 }];
                    let mut f = Face::new(order.map(|i| poly[i].0));
                    for (k, i) in order.iter().enumerate() {
                        if let Some(uv) = poly[*i].1 {
                            f.uv[k] = uv
                        }
                    }
                    mesh.faces.push(f)
                }
            }
            _ => {}
        }
    }
    if !mesh.faces.is_empty() {
        objects.push(Object::new(name, mesh))
    }
    imported(objects)
}
