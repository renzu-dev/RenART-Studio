//! Static glTF 2.0 interchange with self-contained buffers and images.
//! No network or file access is performed by the decoder.
use super::*;
use crate::exchange::{base64, json};
use std::collections::{BTreeMap, HashMap};
#[derive(Default)]
struct Buffer {
    bin: Vec<u8>,
    views: Vec<String>,
    access: Vec<String>,
}
impl Buffer {
    fn view(&mut self, data: &[u8]) -> usize {
        let id = self.views.len();
        let start = self.bin.len();
        let size = data.len();
        self.views.push(format!(
            r#"{{"buffer":0,"byteOffset":{start},"byteLength":{size}}}"#
        ));
        self.bin.extend(data);
        self.bin.resize(self.bin.len().next_multiple_of(4), 0);
        id
    }
    fn floats<const N: usize>(&mut self, data: &[[f32; N]], bounds: &str) -> usize {
        let raw: Vec<u8> = data
            .iter()
            .flatten()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        let view = self.view(&raw);
        let n = data.len();
        let id = self.access.len();
        self.access.push(format!(
            r#"{{"bufferView":{view},"componentType":5126,"count":{n},"type":"VEC{N}"{bounds}}}"#
        ));
        id
    }
}
pub fn encode(
    s: &Scene,
    binary: bool,
    mut png: impl FnMut(&Image) -> std::io::Result<Vec<u8>>,
) -> Result<Vec<u8>> {
    s.validate()?;
    let mut b = Buffer::default();
    let (mut nodes, mut meshes, mut mats, mut images, mut textures) =
        (vec![], vec![], vec![], vec![], vec![]);
    let mut ids = HashMap::new();
    let mut tri = 0;
    for o in s.objects.iter().filter(|o| o.visible) {
        let tex = if let Some(im) = &o.texture {
            let key = (Arc::as_ptr(&im.pixels), im.w, im.h);
            let id = if let Some(&id) = ids.get(&key) {
                id
            } else {
                let id = images.len();
                let view = b.view(&png(im).map_err(|e| e.to_string())?);
                images.push(format!(r#"{{"bufferView":{view},"mimeType":"image/png"}}"#));
                textures.push(format!(r#"{{"source":{id}}}"#));
                ids.insert(key, id);
                id
            };
            format!(r#","baseColorTexture":{{"index":{id}}}"#)
        } else {
            String::new()
        };
        let mut groups = BTreeMap::<u32, Vec<usize>>::new();
        for (i, f) in o.mesh.faces.iter().enumerate() {
            groups
                .entry(f.color.unwrap_or(o.color))
                .or_default()
                .push(i)
        }
        let ns = render::normals(o);
        let mut prims = vec![];
        for (c, group) in groups {
            need(mats.len() < 4096)?;
            let mut pos = vec![];
            let mut normals = vec![];
            let mut uv = vec![];
            let mut lo = ONE * 1e14;
            let mut hi = -lo;
            for i in group {
                let f = &o.mesh.faces[i];
                for k in 1..f.count() - 1 {
                    for corner in [0, k, k + 1] {
                        let p = o.world(o.mesh.points[f.ids[corner]]);
                        lo = lo.min(p);
                        hi = hi.max(p);
                        pos.push(p.list());
                        let n = ns[i][corner];
                        normals.push(if n.len() > 0.9 { n } else { Y }.list());
                        uv.push(f.uv[corner])
                    }
                    tri += 1;
                }
            }
            let p = b.floats(
                &pos,
                &format!(r#","min":{:?},"max":{:?}"#, lo.list(), hi.list()),
            );
            let n = b.floats(&normals, "");
            let u = b.floats(&uv, "");
            let mat = mats.len();
            let V(r, g, bl) = if tex.is_empty() { V::rgb(c) } else { ONE };
            let color = [r.powf(2.2), g.powf(2.2), bl.powf(2.2), 1.];
            mats.push(format!(r#"{{"doubleSided":true,"pbrMetallicRoughness":{{"baseColorFactor":{color:?},"metallicFactor":{},"roughnessFactor":{}{tex}}}}}"#,o.metal,o.rough));
            prims.push(format!(r#"{{"attributes":{{"POSITION":{p},"NORMAL":{n},"TEXCOORD_0":{u}}},"material":{mat}}}"#));
        }
        let id = nodes.len();
        nodes.push(format!(r#"{{"mesh":{id},"name":"{}"}}"#, json(&o.name)));
        meshes.push(format!(r#"{{"primitives":[{}]}}"#, prims.join(",")));
    }
    need(tri > 0)?;
    let roots = (0..nodes.len()).collect::<Vec<_>>();
    let extra = if images.is_empty() {
        String::new()
    } else {
        format!(
            r#","images":[{}],"textures":[{}]"#,
            images.join(","),
            textures.join(",")
        )
    };
    let mut header=format!(r#"{{"asset":{{"version":"2.0","generator":"RenART 3D"}},"scene":0,"scenes":[{{"nodes":{roots:?}}}],"nodes":[{}],"meshes":[{}],"materials":[{}],"accessors":[{}],"bufferViews":[{}]{extra},"buffers":[{{"byteLength":{}"#,nodes.join(","),meshes.join(","),mats.join(","),b.access.join(","),b.views.join(","),b.bin.len()).into_bytes();
    if !binary {
        header.extend(br#","uri":"data:application/octet-stream;base64,"#);
        base64(&mut header, &b.bin).map_err(|e| e.to_string())?;
        header.push(b'"')
    }
    header.extend(b"}]}");
    if !binary {
        return Ok(header);
    }
    header.resize(header.len().next_multiple_of(4), b' ');
    let mut out = Vec::new();
    for x in [
        0x46546c67,
        2,
        (28 + header.len() + b.bin.len()) as u32,
        header.len() as u32,
        0x4e4f534a,
    ] {
        out.extend(x.to_le_bytes())
    }
    out.extend(header);
    out.extend((b.bin.len() as u32).to_le_bytes());
    out.extend(b"BIN\0");
    out.extend(b.bin);
    Ok(out)
}

enum J {
    Map(BTreeMap<String, J>),
    List(Vec<J>),
    Text(String),
    Num(f64),
    Other,
}
impl J {
    fn get(&self, k: &str) -> Option<&Self> {
        if let J::Map(m) = self {
            m.get(k)
        } else {
            None
        }
    }
    fn key(&self, k: &str) -> Result<&Self> {
        self.get(k).ok_or(BAD.into())
    }
    fn text(&self) -> Result<&str> {
        if let J::Text(s) = self {
            Ok(s)
        } else {
            Err(BAD.into())
        }
    }
    fn list(&self) -> Result<&[J]> {
        if let J::List(a) = self {
            Ok(a)
        } else {
            Err(BAD.into())
        }
    }
    fn at(&self, key: &str, i: usize) -> Result<&Self> {
        self.key(key)?.list()?.get(i).ok_or(BAD.into())
    }
    fn num(&self) -> Result<f64> {
        if let J::Num(f) = self {
            Ok(*f)
        } else {
            Err(BAD.into())
        }
    }
    fn usize(&self) -> Result<usize> {
        let f = self.num()?;
        need(f >= 0. && f <= u32::MAX as f64 && f.fract() == 0.)?;
        Ok(f as usize)
    }
    fn int(&self, k: &str, d: usize) -> Result<usize> {
        self.get(k)
            .map(J::usize)
            .transpose()
            .map(|i| i.unwrap_or(d))
    }
    fn vec<const N: usize>(&self, k: &str, mut d: [f32; N]) -> Result<[f32; N]> {
        if let Some(v) = self.get(k) {
            let l = v.list()?;
            need(l.len() == N)?;
            for (x, j) in d.iter_mut().zip(l) {
                *x = j.num()? as f32
            }
        }
        Ok(d)
    }
}
struct Parser<'a> {
    data: &'a str,
    budget: usize,
}
impl Parser<'_> {
    fn pop(&mut self) -> Result<char> {
        let c = self.data.chars().next().ok_or(BAD)?;
        self.data = &self.data[c.len_utf8()..];
        Ok(c)
    }
    fn take(&mut self, k: &str) -> bool {
        self.data = self.data.trim_start();
        if let Some(s) = self.data.strip_prefix(k) {
            self.data = s;
            true
        } else {
            false
        }
    }
    fn string(&mut self) -> Result<String> {
        need(self.take("\""))?;
        let mut s = String::new();
        loop {
            let c = self.pop()?;
            match c {
                '"' => return Ok(s),
                '\\' => match self.pop()? {
                    'u' => {
                        let n = u32::from_str_radix(self.data.get(..4).ok_or(BAD)?, 16)
                            .map_err(|_| BAD)?;
                        s.push(char::from_u32(n).unwrap_or('�'));
                        self.data = &self.data[4..]
                    }
                    c @ ('"' | '\\' | '/') => s.push(c),
                    'n' | 'b' | 'r' | 'f' | 't' => s.push(' '),
                    _ => return Err(BAD.into()),
                },
                c if c >= ' ' => s.push(c),
                _ => return Err(BAD.into()),
            }
        }
    }
    fn parse(&mut self, d: usize) -> Result<J> {
        need(d < 48 && self.budget > 0)?;
        self.budget -= 1;
        if self.take("{") {
            let mut m = BTreeMap::new();
            if !self.take("}") {
                loop {
                    let k = self.string()?;
                    need(self.take(":"))?;
                    m.insert(k, self.parse(d + 1)?);
                    if self.take("}") {
                        break;
                    }
                    need(self.take(","))?
                }
            }
            Ok(J::Map(m))
        } else if self.take("[") {
            let mut a = vec![];
            if !self.take("]") {
                loop {
                    a.push(self.parse(d + 1)?);
                    if self.take("]") {
                        break;
                    }
                    need(self.take(","))?
                }
            }
            Ok(J::List(a))
        } else if self.data.starts_with('"') {
            Ok(J::Text(self.string()?))
        } else if self.take("true") || self.take("false") || self.take("null") {
            Ok(J::Other)
        } else {
            let n = self
                .data
                .bytes()
                .take_while(|b| b"0123456789+-.eE".contains(b))
                .count();
            let f = self.data[..n].parse::<f64>().map_err(|_| BAD)?;
            self.data = &self.data[n..];
            need(f.is_finite())?;
            Ok(J::Num(f))
        }
    }
}
fn decode64(uri: &str) -> Result<Vec<u8>> {
    let (prefix, s) = uri
        .split_once(";base64,")
        .ok_or("Use a GLB or glTF with embedded data.")?;
    need(prefix.starts_with("data:"))?;
    let mut v = Vec::new();
    let mut acc = 0u32;
    let mut bits = 0;
    for b in s.trim_end_matches('=').bytes() {
        let n = match b {
            b'A'..=b'Z' => b - 65,
            b'a'..=b'z' => b - 71,
            b'0'..=b'9' => b + 4,
            b'+' => 62,
            b'/' => 63,
            _ => return Err(BAD.into()),
        };
        acc = (acc << 6) | n as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            v.push((acc >> bits) as u8)
        }
    }
    Ok(v)
}

fn u32_at(b: &[u8], i: usize) -> Result<usize> {
    Ok(u32::from_le_bytes(b.get(i..i + 4).ok_or(BAD)?.try_into().unwrap()) as usize)
}
fn slice<'a>(root: &J, bin: &'a [u8], id: usize) -> Result<(&'a [u8], usize)> {
    let v = root.at("bufferViews", id)?;
    need(v.int("buffer", 0)? == 0)?;
    let start = v.int("byteOffset", 0)?;
    let size = v.key("byteLength")?.usize()?;
    Ok((
        bin.get(start..start + size).ok_or(BAD)?,
        v.int("byteStride", 0)?,
    ))
}
fn values(root: &J, bin: &[u8], id: usize, dims: usize, limit: usize) -> Result<Vec<f32>> {
    let a = root.at("accessors", id)?;
    need(
        a.get("sparse").is_none() && a.key("type")?.text()? == ["", "SCALAR", "VEC2", "VEC3"][dims],
    )?;
    let count = a.key("count")?.usize()?;
    need(count > 0 && count <= limit)?;
    let component = a.key("componentType")?.usize()?;
    let size = match (component, dims) {
        (5121, 1) => 1,
        (5123, 1) => 2,
        (5125, 1) | (5126, 2 | 3) => 4,
        _ => return Err(BAD.into()),
    };
    let (data, stride) = slice(root, bin, a.key("bufferView")?.usize()?)?;
    let step = if stride == 0 { size * dims } else { stride };
    need(step >= size * dims && step <= 252)?;
    let start = a.int("byteOffset", 0)?;
    need(start + (count - 1) * step + dims * size <= data.len())?;
    let mut out = Vec::with_capacity(count * dims);
    for i in 0..count {
        for j in 0..dims {
            let k = start + i * step + j * size;
            out.push(match size {
                1 => data[k] as f32,
                2 => u16::from_le_bytes([data[k], data[k + 1]]) as f32,
                _ if component == 5126 => f32::from_bits(u32_at(data, k)? as u32),
                _ => u32_at(data, k)? as f32,
            })
        }
    }
    Ok(out)
}
#[derive(Clone, Copy)]
struct Basis(V, V, V, V);
impl Basis {
    fn apply(self, p: V) -> V {
        self.0 * p.0 + self.1 * p.1 + self.2 * p.2 + self.3
    }
    fn child(self, node: &J) -> Result<Self> {
        let v = |s: &[f32]| V(s[0], s[1], s[2]);
        let m = if node.get("matrix").is_some() {
            let a = node.vec("matrix", [0.; 16])?;
            Self(v(&a), v(&a[4..]), v(&a[8..]), v(&a[12..]))
        } else {
            let [x, y, z, w] = node.vec("rotation", [0., 0., 0., 1.])?;
            let q = V(x, y, z);
            need((q.dot(q) + w * w - 1.).abs() < 0.01)?;
            let rot = |p: V| p + q.cross(q.cross(p) + p * w) * 2.;
            let [a, b, c] = node.vec("scale", [1.; 3])?;
            Self(
                rot(X) * a,
                rot(Y) * b,
                rot(Z) * c,
                v(&node.vec("translation", [0.; 3])?),
            )
        };
        let dir = |p| self.apply(p) - self.3;
        Ok(Self(dir(m.0), dir(m.1), dir(m.2), self.apply(m.3)))
    }
}
pub fn decode(data: &[u8], mut image: impl FnMut(&[u8]) -> Result<Image>) -> Result<Scene> {
    need(data.len() <= 128 << 20)?;
    let (json, blob) = if data.starts_with(b"glTF") {
        need(
            u32_at(data, 4)? == 2
                && u32_at(data, 8)? == data.len()
                && u32_at(data, 16)? == 0x4e4f534a,
        )?;
        let off = 20 + u32_at(data, 12)?;
        need(u32_at(data, off + 4)? == 0x004e4942 && off + 8 + u32_at(data, off)? == data.len())?;
        (&data[20..off], Some(&data[off + 8..]))
    } else {
        (data, None)
    };
    let mut p = Parser {
        data: std::str::from_utf8(json).map_err(|_| BAD)?,
        budget: 400000,
    };
    let root = p.parse(0)?;
    let r = &root;
    need(
        p.data.trim().is_empty()
            && r.key("asset")?.key("version")?.text()? == "2.0"
            && r.key("buffers")?.list()?.len() == 1,
    )?;
    if let Some(ext) = r.get("extensionsRequired") {
        need(ext.list()?.is_empty())?
    }
    let buf = r.at("buffers", 0)?;
    let raw;
    let bytes = if let Some(b) = blob {
        b
    } else {
        raw = decode64(buf.key("uri")?.text()?)?;
        &raw
    };
    let bin = bytes.get(..buf.key("byteLength")?.usize()?).ok_or(BAD)?;
    let mut todo = vec![];
    let mut seen = HashSet::new();
    let identity = Basis(X, Y, Z, ZERO);
    if r.get("scenes").is_some() {
        for j in r.at("scenes", r.int("scene", 0)?)?.key("nodes")?.list()? {
            todo.push((j.usize()?, identity))
        }
    } else {
        let nodes = r.key("nodes")?.list()?;
        let mut kids = HashSet::new();
        for n in nodes {
            if let Some(a) = n.get("children") {
                for k in a.list()? {
                    kids.insert(k.usize()?);
                }
            }
        }
        for i in 0..nodes.len() {
            if !kids.contains(&i) {
                todo.push((i, identity))
            }
        }
    }
    let mut textures = HashMap::<usize, Image>::new();
    let mut room = MAX_TEXTURES;
    let mut objects = vec![];
    let mut budget = MAX_TRIS;
    let mut verts = MAX_VERTICES;
    while let Some((id, parent)) = todo.pop() {
        need(seen.insert(id))?;
        let node = r.at("nodes", id)?;
        let m = parent.child(node)?;
        if let Some(children) = node.get("children") {
            for j in children.list()? {
                todo.push((j.usize()?, m))
            }
        }
        let Some(mesh) = node.get("mesh") else {
            continue;
        };
        let mesh = r.at("meshes", mesh.usize()?)?;
        let name = node
            .get("name")
            .or_else(|| mesh.get("name"))
            .map(J::text)
            .transpose()?
            .unwrap_or("Mesh");
        for prim in mesh.key("primitives")?.list()? {
            need(objects.len() < MAX_OBJECTS && prim.int("mode", 4)? == 4)?;
            let attr = prim.key("attributes")?;
            let pos = values(r, bin, attr.key("POSITION")?.usize()?, 3, MAX_TRIS * 3)?;
            let n = pos.len() / 3;
            let uv = attr
                .get("TEXCOORD_0")
                .map(|a| values(r, bin, a.usize()?, 2, n))
                .transpose()?;
            if let Some(uv) = &uv {
                need(uv.len() == 2 * n)?
            }
            let mut order = if let Some(ids) = prim.get("indices") {
                values(r, bin, ids.usize()?, 1, budget * 3)?
                    .into_iter()
                    .map(|v| v as usize)
                    .collect::<Vec<_>>()
            } else {
                (0..n).collect()
            };
            need(order.len().is_multiple_of(3) && order.len() / 3 <= budget)?;
            budget -= order.len() / 3;
            let mut geom = Mesh::default();
            let mut unique = HashMap::new();
            for ids in order.as_chunks_mut::<3>().0 {
                if m.0.cross(m.1).dot(m.2) < 0. {
                    ids.swap(0, 2)
                }
                let mut f = Face::tri(0, 0, 0);
                for (j, &i) in ids.iter().enumerate() {
                    need(i < n)?;
                    let v = V(pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2]);
                    need(v.valid())?;
                    let key = if prim.get("indices").is_some() {
                        [i as u32, 0, 0]
                    } else {
                        v.list().map(f32::to_bits)
                    };
                    let id = *unique.entry(key).or_insert_with(|| {
                        geom.points.push(m.apply(v));
                        geom.points.len() - 1
                    });
                    f.ids[j] = id;
                    if let Some(ref t) = uv {
                        f.uv[j] = [t[2 * i], t[2 * i + 1]]
                    }
                }
                f.ids[3] = f.ids[2];
                geom.faces.push(f)
            }
            verts = verts.checked_sub(geom.points.len()).ok_or(LIMIT)?;
            let mut o = Object::new(name, geom);
            o.smooth = attr.get("NORMAL").is_some();
            if let Some(mat) = prim.get("material") {
                let mat = r.at("materials", mat.usize()?)?;
                if let Some(p) = mat.get("pbrMetallicRoughness") {
                    let [a, b, c, _] = p.vec("baseColorFactor", [1.; 4])?;
                    o.color =
                        V(a.powf(1. / 2.2), b.powf(1. / 2.2), c.powf(1. / 2.2)).pack() & 0xffffff;
                    o.metal = p
                        .get("metallicFactor")
                        .map(J::num)
                        .transpose()?
                        .unwrap_or(1.) as f32;
                    o.rough = p
                        .get("roughnessFactor")
                        .map(J::num)
                        .transpose()?
                        .unwrap_or(1.) as f32;
                    if let Some(tex) = p.get("baseColorTexture") {
                        let src = r
                            .at("textures", tex.key("index")?.usize()?)?
                            .key("source")?
                            .usize()?;
                        if let std::collections::hash_map::Entry::Vacant(entry) =
                            textures.entry(src)
                        {
                            let im = r.at("images", src)?;
                            let pic = if let Some(u) = im.get("uri") {
                                image(&decode64(u.text()?)?)?
                            } else {
                                image(slice(r, bin, im.key("bufferView")?.usize()?)?.0)?
                            };
                            room = room.checked_sub(pic.bytes()).ok_or(LIMIT)?;
                            entry.insert(pic);
                        }
                        o.texture = Some(textures[&src].clone())
                    }
                }
            }
            objects.push(o)
        }
    }
    project::imported(objects)
}
