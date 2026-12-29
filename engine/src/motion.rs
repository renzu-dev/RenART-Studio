//! Animation uses layer-local pixels, frame numbers and absolute transform keys.
//! The document keeps its original placement. X and Y are offsets in stage pixels.
use crate::{
    composite, project, rows, Blend, Content, Document, Image, Layer, Result, Type, MAX_LAYERS,
};
use std::io::{Read, Write};

pub const MAX_FRAMES: i32 = 3600;
pub const EASES: [&str; 3] = ["Linear", "Ease", "Hold"];
pub const LIMITS: [(i16, i16); 5] = [
    (-12000, 12000),
    (-12000, 12000),
    (1, 800),
    (-3600, 3600),
    (0, 100),
];
pub const REST: [i16; 5] = [0, 0, 100, 0, 100];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key {
    pub frame: i32,
    pub values: [i16; 5],
    pub ease: u8,
}
impl Key {
    pub fn neutral(opacity: u8) -> Self {
        let mut values = REST;
        values[4] = opacity as i16;
        Self {
            frame: 0,
            values,
            ease: 0,
        }
    }
    fn valid(self, frames: i32) -> bool {
        (0..frames).contains(&self.frame)
            && self.ease < 3
            && self
                .values
                .into_iter()
                .zip(LIMITS)
                .all(|(n, (a, b))| (a..=b).contains(&n))
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Motion {
    pub doc: Document,
    pub tracks: Vec<Vec<Key>>,
    pub fps: i32,
    pub frames: i32,
}
impl Motion {
    pub fn new(w: u32, h: u32) -> Result<Self> {
        Ok(Self {
            doc: Document::new(w, h)?,
            tracks: vec![],
            fps: 24,
            frames: 96,
        })
    }
    pub fn add(&mut self, mut l: Layer) -> Result<()> {
        // Preserve source resolution across scale changes. Bake Canvas masks and
        // grading once, never on every scrub. Plain raster layers can share pixels.
        if !matches!(&l.content,Content::Raster(im) if im.w==l.w && im.h==l.h)
            || l.mask.is_some()
            || l.tone != [0; 3]
            || l.grade != [0; 6]
        {
            let im = l.baked(true)?;
            l.content = Content::Raster(im);
            l.mask = None;
            l.tone = [0; 3];
            l.grade = [0; 6];
        }
        let k = Key::neutral(l.opacity);
        self.doc.add(l)?;
        self.tracks.push(vec![k]);
        Ok(())
    }
    pub fn validate(&self) -> Result<()> {
        if !(1..=60).contains(&self.fps)
            || !(2..=MAX_FRAMES).contains(&self.frames)
            || self.doc.layers.len() != self.tracks.len()
            || self.tracks.len() > MAX_LAYERS
            || self.doc.active >= self.tracks.len().max(1)
            || self.doc.layers.iter().any(|l| {
                !matches!(&l.content,Content::Raster(im) if im.w==l.w && im.h==l.h)
                    || l.mask.is_some()
                    || l.tone != [0; 3]
                    || l.grade != [0; 6]
            })
            || self.tracks.iter().any(|t| {
                t.is_empty()
                    || t.len() > self.frames as usize
                    || t.iter().any(|k| !k.valid(self.frames))
                    || t.windows(2).any(|p| p[0].frame >= p[1].frame)
            })
        {
            return Err("Invalid animation, layer count or keyframes.".into());
        }
        Ok(())
    }
    pub fn index(&self, i: usize, f: i32) -> Option<usize> {
        self.tracks
            .get(i)?
            .binary_search_by_key(&f, |k| k.frame)
            .ok()
    }
    fn segment(&self, i: usize, f: i32) -> usize {
        self.tracks[i]
            .partition_point(|k| k.frame <= f)
            .saturating_sub(1)
    }
    pub fn pose(&self, i: usize, f: i32) -> [f32; 5] {
        let j = self.segment(i, f);
        let a = self.tracks[i][j];
        let start = a.values.map(f32::from);
        let Some(b) = self.tracks[i].get(j + 1) else {
            return start;
        };
        if f <= a.frame || a.ease == 2 {
            return start;
        }
        let mut t = (f - a.frame) as f32 / (b.frame - a.frame) as f32;
        if a.ease == 1 {
            t = t * t * (3. - 2. * t)
        }
        std::array::from_fn(|n| start[n] + (f32::from(b.values[n]) - start[n]) * t)
    }
    pub fn key(&self, i: usize, frame: i32) -> Key {
        Key {
            frame,
            values: self.pose(i, frame).map(|n| n.round() as i16),
            ease: self.tracks[i][self.segment(i, frame)].ease,
        }
    }
    pub fn set(&mut self, i: usize, k: Key) -> Result<()> {
        if !k.valid(self.frames) {
            return Err("Key outside the composition or transform range.".into());
        }
        let t = self.tracks.get_mut(i).ok_or("Select a layer first.")?;
        match t.binary_search_by_key(&k.frame, |k| k.frame) {
            Ok(n) => t[n] = k,
            Err(n) => t.insert(n, k),
        }
        Ok(())
    }
    /// Clamp at neighboring keys. Dragging never deletes or crosses another key.
    pub fn retime(&mut self, i: usize, j: usize, target: i32) -> i32 {
        let t = &mut self.tracks[i];
        let lo = if j == 0 { 0 } else { t[j - 1].frame + 1 };
        let hi = t.get(j + 1).map_or(self.frames - 1, |k| k.frame - 1);
        t[j].frame = target.clamp(lo, hi);
        t[j].frame
    }
    pub fn duration(&mut self, frames: i32) -> Result<()> {
        if !(2..=MAX_FRAMES).contains(&frames)
            || self.tracks.iter().flatten().any(|k| k.frame >= frames)
        {
            return Err("Use 2 to 3600 frames and leave room for the last key.".into());
        }
        self.frames = frames;
        Ok(())
    }
    pub fn save(&self, mut w: impl Write) -> Result<()> {
        self.validate()?;
        let mut write = || -> std::io::Result<()> {
            w.write_all(b"RenAnim\x01")?;
            for n in [self.fps, self.frames, self.tracks.len() as i32] {
                w.write_all(&n.to_le_bytes())?
            }
            for t in &self.tracks {
                w.write_all(&(t.len() as i32).to_le_bytes())?;
                for k in t {
                    w.write_all(&k.frame.to_le_bytes())?;
                    for v in k.values {
                        w.write_all(&v.to_le_bytes())?
                    }
                    w.write_all(&[k.ease])?;
                }
            }
            project::write(&self.doc, &mut w)?;
            w.flush()
        };
        write().map_err(|e| e.to_string())
    }
    pub fn load(mut r: impl Read, font: impl Fn(&Type) -> Result<Image>) -> Result<Self> {
        fn bytes<const N: usize>(r: &mut impl Read) -> Result<[u8; N]> {
            let mut b = [0; N];
            r.read_exact(&mut b)
                .map_err(|_| "Incomplete animation project.")?;
            Ok(b)
        }
        fn num(r: &mut impl Read) -> Result<i32> {
            Ok(i32::from_le_bytes(bytes(r)?))
        }
        if &bytes::<8>(&mut r)? != b"RenAnim\x01" {
            return Err("Unknown RenART Animation format.".into());
        }
        let (fps, frames, n) = (num(&mut r)?, num(&mut r)?, num(&mut r)?);
        if !(0..=MAX_LAYERS as i32).contains(&n)
            || !(2..=MAX_FRAMES).contains(&frames)
            || !(1..=60).contains(&fps)
        {
            return Err("Invalid animation header.".into());
        }
        let mut tracks = vec![];
        for _ in 0..n {
            let count = num(&mut r)?;
            if !(1..=frames).contains(&count) {
                return Err("Invalid key count.".into());
            }
            let mut t = vec![];
            for _ in 0..count {
                let frame = num(&mut r)?;
                let mut values = REST;
                for v in &mut values {
                    *v = i16::from_le_bytes(bytes(&mut r)?)
                }
                let ease = bytes::<1>(&mut r)?[0];
                t.push(Key {
                    frame,
                    values,
                    ease,
                });
            }
            tracks.push(t);
        }
        let doc = project::read(r, font)?;
        let a = Self {
            doc,
            tracks,
            fps,
            frames,
        };
        a.validate()?;
        Ok(a)
    }
    pub fn center(&self, i: usize, f: i32) -> (f32, f32) {
        let l = &self.doc.layers[i];
        let v = self.pose(i, f);
        (
            l.x as f32 + l.w as f32 * 0.5 + v[0],
            l.y as f32 + l.h as f32 * 0.5 + v[1],
        )
    }
    fn transform(&self, i: usize, f: i32) -> Transform<'_> {
        let l = &self.doc.layers[i];
        let [_, _, scale, rot, opacity] = self.pose(i, f);
        let (x, y) = self.center(i, f);
        let (sn, cs) = rot.to_radians().sin_cos();
        let sc = scale / 100.;
        Transform {
            im: l.image().expect("Animation sources are raster layers"),
            cx: x,
            cy: y,
            a: cs / sc,
            b: sn / sc,
            rx: (cs.abs() * l.w as f32 + sn.abs() * l.h as f32) * sc * 0.5,
            ry: (sn.abs() * l.w as f32 + cs.abs() * l.h as f32) * sc * 0.5,
            alpha: (opacity * 2.55).round() as u32,
            mode: l.blend,
            tint: None,
        }
    }
    pub fn pick(&self, f: i32, x: f32, y: f32) -> Option<usize> {
        self.doc.layers.iter().enumerate().rev().find_map(|(i, l)| {
            if !l.visible || l.locked {
                return None;
            }
            let t = self.transform(i, f);
            (t.alpha > 0 && t.pixel(x, y) >> 24 > 8).then_some(i)
        })
    }
    pub fn render(&self, frame: i32, width: u32, height: u32, onion: bool) -> Result<Image> {
        let mut im = Image::new(width, height, 0)?;
        let mut items = vec![];
        for (i, l) in self.doc.layers.iter().enumerate() {
            if !l.visible {
                continue;
            }
            if onion && i == self.doc.active {
                for (off, color) in [(-1, 0xf25a65), (1, 0x54e0df)] {
                    if (0..self.frames).contains(&(frame + off)) {
                        let mut t = self.transform(i, frame + off);
                        t.tint = Some(color);
                        t.mode = Blend::Normal;
                        t.alpha /= 3;
                        items.push(t);
                    }
                }
            }
            items.push(self.transform(i, frame));
        }
        let sx = width as f32 / self.doc.w as f32;
        let sy = height as f32 / self.doc.h as f32;
        rows::process(im.data(), width as usize, |start, dest| {
            for t in &items {
                t.draw(dest, width, start as i32, sx, sy)
            }
        });
        Ok(im)
    }
    pub fn full(&self, f: i32) -> Result<Image> {
        self.render(f, self.doc.w, self.doc.h, false)
    }
    /// Transformed raster layers clipped to the composition for PSD and OpenRaster.
    pub fn snapshot(&self, f: i32) -> Result<Document> {
        let mut doc = Document::new(self.doc.w, self.doc.h)?;
        for (i, l) in self.doc.layers.iter().enumerate() {
            let mut t = self.transform(i, f);
            let left = ((t.cx - t.rx).floor() as i32).clamp(0, doc.w as i32 - 1);
            let top = ((t.cy - t.ry).floor() as i32).clamp(0, doc.h as i32 - 1);
            let w = (((t.cx + t.rx).ceil() as i32).min(doc.w as i32) - left).max(1) as u32;
            let h = (((t.cy + t.ry).ceil() as i32).min(doc.h as i32) - top).max(1) as u32;
            let mut im = Image::new(w, h, 0)?;
            t.cx -= left as f32;
            t.cy -= top as f32;
            t.mode = Blend::Normal;
            t.alpha = 255;
            t.draw(im.data(), w, 0, 1., 1.);
            let mut baked = Layer::new(&l.name, Content::Raster(im)).at(left, top);
            baked.opacity = self.key(i, f).values[4] as u8;
            baked.visible = l.visible;
            baked.blend = l.blend;
            doc.add(baked)?;
        }
        Ok(doc)
    }
}
struct Transform<'a> {
    im: &'a Image,
    cx: f32,
    cy: f32,
    a: f32,
    b: f32,
    rx: f32,
    ry: f32,
    alpha: u32,
    mode: Blend,
    tint: Option<u32>,
}
impl Transform<'_> {
    #[inline]
    fn pixel(&self, x: f32, y: f32) -> u32 {
        let (dx, dy) = (x - self.cx, y - self.cy);
        let im = self.im;
        let u = self.a * dx + self.b * dy + im.w as f32 * 0.5;
        let v = self.a * dy - self.b * dx + im.h as f32 * 0.5;
        if u < 0. || v < 0. || u >= im.w as f32 || v >= im.h as f32 {
            return 0;
        }
        let (x, y) = ((u - 0.5).max(0.), (v - 0.5).max(0.));
        let (i, j) = (x as u32, y as u32);
        let (fx, fy) = (
            ((x - i as f32) * 256.) as u32,
            ((y - j as f32) * 256.) as u32,
        );
        let p = |x, y| im.pixels[(y * im.w + x) as usize];
        let a = p(i, j);
        if fx | fy == 0 {
            return a;
        }
        let (r, b) = ((i + 1).min(im.w - 1), (j + 1).min(im.h - 1));
        let vals = [a, p(r, j), p(i, b), p(r, b)];
        if vals.iter().all(|v| *v == a) {
            return a;
        }
        let weights = [
            (256 - fx) * (256 - fy),
            fx * (256 - fy),
            (256 - fx) * fy,
            fx * fy,
        ];
        let weighted = std::array::from_fn::<_, 4, _>(|k| weights[k] * (vals[k] >> 24));
        let alpha = weighted.iter().sum::<u32>();
        if alpha == 0 {
            return 0;
        }
        let channel = |shift: u32| {
            let mut acc = 0;
            for k in 0..4 {
                acc += ((vals[k] >> shift) & 255) * weighted[k]
            }
            (acc + alpha / 2) / alpha
        };
        (((alpha + 32768) >> 16) << 24) | (channel(16) << 16) | (channel(8) << 8) | channel(0)
    }
    fn draw(&self, dest: &mut [u32], width: u32, start: i32, sx: f32, sy: f32) {
        if self.alpha == 0 {
            return;
        }
        let left = (((self.cx - self.rx) * sx).floor() as i32).max(0);
        let right = (((self.cx + self.rx) * sx).ceil() as i32).min(width as i32);
        let top = (((self.cy - self.ry) * sy).floor() as i32).max(start);
        let bottom = (((self.cy + self.ry) * sy).ceil() as i32)
            .min(start + (dest.len() / width as usize) as i32);
        if left >= right {
            return;
        }
        for y in top..bottom {
            let dy = (y as f32 + 0.5) / sy;
            let k = ((y - start) as usize) * width as usize;
            let row = &mut dest[k + left as usize..k + right as usize];
            for (x, p) in (left..).zip(row) {
                let mut c = self.pixel((x as f32 + 0.5) / sx, dy);
                if c >> 24 == 0 {
                    continue;
                }
                if let Some(tint) = self.tint {
                    c = (c & 0xff000000) | tint
                }
                *p = if c >> 24 == 255 && self.alpha == 255 && self.mode == Blend::Normal {
                    c
                } else {
                    composite(*p, c, self.alpha, self.mode)
                }
            }
        }
    }
}

impl Motion {
    /// Embedded image layers with center anchors. One outgoing temporal curve
    /// drives each property, matching the stage's cubic smoothstep and holds.
    pub fn lottie(
        &self,
        mut w: impl Write,
        mut png: impl FnMut(&Image) -> std::io::Result<Vec<u8>>,
    ) -> std::io::Result<()> {
        use crate::exchange::{data, json};
        self.validate().map_err(std::io::Error::other)?;
        write!(
            w,
            r#"{{"v":"5.12.2","nm":"RenART Animation","ddd":0,"fr":{},"ip":0,"op":{},"w":{},"h":{},"assets":["#,
            self.fps, self.frames, self.doc.w, self.doc.h
        )?;
        for (i, l) in self.doc.layers.iter().enumerate() {
            if i > 0 {
                write!(w, ",")?
            }
            write!(
                w,
                r#"{{"id":"a{i}","w":{},"h":{},"e":1,"u":"","p":""#,
                l.w, l.h
            )?;
            data(&mut w, &png(l.image().unwrap())?)?;
            write!(w, "\"}}")?
        }
        write!(w, "],\"layers\":[")?;
        for (i, l) in self.doc.layers.iter().enumerate().rev() {
            let track = &self.tracks[i];
            if i + 1 != self.tracks.len() {
                write!(w, ",")?
            }
            let bm = [0, 1, 2, 3, 4, 5, 10, 11, 8, 16, 0, 0][l.blend as usize];
            let (x, y) = (l.w as f32 / 2., l.h as f32 / 2.);
            write!(
                w,
                r#"{{"ind":{},"ddd":0,"ty":2,"nm":"{}","refId":"a{i}","hd":{},"bm":{bm},"ip":0,"op":{},"sr":1,"st":0,"ks":{{"a":{{"a":0,"k":[{x},{y},0]}}"#,
                i + 1,
                json(&l.name),
                !l.visible,
                self.frames
            )?;
            for prop in ["p", "s", "r", "o"] {
                let value = |k: &Key| {
                    let [dx, dy, sc, rot, alpha] = k.values;
                    match prop {
                        "p" => format!(
                            "{},{},0",
                            l.x as f32 + x + dx as f32,
                            l.y as f32 + y + dy as f32
                        ),
                        "s" => format!("{sc},{sc},100"),
                        "r" => rot.to_string(),
                        _ => alpha.to_string(),
                    }
                };
                write!(w, ",\"{prop}\":")?;
                if track.len() == 1 {
                    let v = value(&track[0]);
                    let v = if prop == "p" || prop == "s" {
                        format!("[{v}]")
                    } else {
                        v
                    };
                    write!(w, r#"{{"a":0,"k":{v}}}"#)?;
                    continue;
                }
                write!(w, r#"{{"a":1,"k":["#)?;
                for (j, k) in track.iter().enumerate() {
                    if j > 0 {
                        write!(w, ",")?
                    }
                    write!(w, r#"{{"t":{},"s":[{}]"#, k.frame, value(k))?;
                    if let Some(next) = track.get(j + 1) {
                        if k.ease == 2 {
                            write!(w, r#","h":1"#)?
                        } else {
                            let (a, b) = if k.ease == 1 {
                                (0., 1.)
                            } else {
                                (1. / 3., 2. / 3.)
                            };
                            write!(
                                w,
                                r#","e":[{}],"o":{{"x":0.33333333,"y":{a}}},"i":{{"x":0.66666667,"y":{b}}}"#,
                                value(next)
                            )?
                        }
                    }
                    write!(w, "}}")?
                }
                write!(w, "]}}")?
            }
            write!(w, "}}}}")?
        }
        writeln!(w, "]}}")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Motion {
        let mut a = Motion::new(24, 16).unwrap();
        a.add(
            Layer::new(
                "Tile",
                Content::Raster(Image::new(4, 2, 0xffee5533).unwrap()),
            )
            .at(3, 4),
        )
        .unwrap();
        a.set(
            0,
            Key {
                frame: 8,
                values: [8, 4, 100, 90, 50],
                ease: 0,
            },
        )
        .unwrap();
        a
    }
    #[test]
    fn curves_and_retiming() {
        let mut a = scene();
        assert_eq!(a.pose(0, 4), [4., 2., 100., 45., 75.]);
        a.tracks[0][0].ease = 1;
        assert_eq!(a.pose(0, 2)[0], 1.25);
        a.tracks[0][0].ease = 2;
        assert_eq!(a.pose(0, 7)[0], 0.);
        assert_eq!(a.pose(0, 8)[0], 8.);
        let k = a.key(0, 5);
        a.set(0, k).unwrap();
        assert_eq!(a.retime(0, 1, 80), 7);
        assert_eq!(a.retime(0, 1, -2), 1);
        assert!(a.duration(8).is_err());
        assert!(a.duration(9).is_ok());
    }
    #[test]
    fn rotation_hit_testing_and_alpha() {
        let mut a = scene();
        assert_eq!(a.full(0).unwrap(), a.doc.render());
        let im = a.full(8).unwrap();
        assert_eq!(im.pixels.iter().filter(|v| **v >> 24 > 0).count(), 8);
        assert_eq!(im.pixels[7 * 24 + 12] >> 24, 128);
        assert_eq!(a.pick(8, 12.5, 7.5), Some(0));
        assert_eq!(a.pick(8, 11.5, 8.5), None);
        assert_eq!(a.snapshot(8).unwrap().render(), im);
        a.doc.layers[0].visible = false;
        assert_eq!(a.pick(0, 4., 5.), None);
        assert!(a.full(0).unwrap().pixels.iter().all(|p| *p == 0));
    }
    #[test]
    fn round_trip_and_invalid_data() {
        let a = scene();
        let mut data = Vec::new();
        a.save(&mut data).unwrap();
        let read = |s: &[u8]| Motion::load(s, |_| unreachable!());
        assert_eq!(read(&data).unwrap(), a);
        for n in [0, 8, 24, data.len() - 1] {
            assert!(read(&data[..n]).is_err())
        }
        data[38] = 4;
        assert!(read(&data).is_err());
    }
}
