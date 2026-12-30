#![forbid(unsafe_code)]
//! A small desktop-independent layer stack. Pixels are straight-alpha 0xAARRGGBB.
pub mod audio;
pub mod color;
pub mod develop;
pub mod exchange;
mod inflate;
pub mod layout;
mod mask;
pub mod motion;
pub mod project;
pub mod psd;
mod rows;
pub mod scene;
pub mod timeline;
pub mod tools;
pub mod vector;
use std::{
    collections::{HashSet, VecDeque},
    sync::Arc,
};

pub type Result<T> = std::result::Result<T, String>;
pub const SIDE: u32 = 8192;
pub const MAX_PIXELS: usize = 16_777_216;
pub const MAX_LAYERS: usize = 80;
pub const DOCUMENT_BYTES: usize = 256 << 20;
pub const HISTORY_BYTES: usize = 384 << 20;
pub const MAX_TEXT: usize = 512;

pub fn area(w: u32, h: u32) -> Result<usize> {
    if w == 0 || h == 0 || w > SIDE || h > SIDE || w as usize * h as usize > MAX_PIXELS {
        return Err("Use dimensions up to 8192 per side and 16 megapixels total.".into());
    }
    Ok(w as usize * h as usize)
}
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub w: u32,
    pub h: u32,
    pub pixels: Arc<Vec<u32>>,
}
impl Image {
    pub fn new(w: u32, h: u32, color: u32) -> Result<Self> {
        let count = area(w, h)?;
        Ok(Self {
            w,
            h,
            pixels: Arc::new(vec![color; count]),
        })
    }
    pub fn data(&mut self) -> &mut [u32] {
        Arc::make_mut(&mut self.pixels).as_mut_slice()
    }
    pub fn bytes(&self) -> usize {
        self.pixels.len() * 4
    }
    /// Pixel centers, with alpha-weighted interpolation to prevent fringes on cutouts.
    pub fn scaled(&self, x: u32, y: u32, w: u32, h: u32) -> u32 {
        if self.w == w && self.h == h {
            return self.pixels[(y * w + x) as usize];
        }
        fn axis(p: u32, src: u32, dst: u32) -> (usize, usize, u32) {
            let pos = (((p as u64 * 2 + 1) * src as u64 * 128 / dst as u64).saturating_sub(128)
                as u32)
                .min((src - 1) * 256);
            let first = pos >> 8;
            (first as usize, (first + 1).min(src - 1) as usize, pos & 255)
        }
        let (x0, x1, u) = axis(x, self.w, w);
        let (y0, y1, v) = axis(y, self.h, h);
        let stride = self.w as usize;
        let a = y0 * stride;
        let b = y1 * stride;
        let cs = [
            self.pixels[a + x0],
            self.pixels[a + x1],
            self.pixels[b + x0],
            self.pixels[b + x1],
        ];
        let ws = [(256 - u) * (256 - v), u * (256 - v), (256 - u) * v, u * v];
        let mut sum = 0;
        let mut values = [0; 3];
        for (c, z) in cs.into_iter().zip(ws) {
            let m = (c >> 24) * z;
            sum += m;
            for (k, val) in values.iter_mut().enumerate() {
                *val += ((c >> (k * 8)) & 255) * m;
            }
        }
        if sum < 32768 {
            return 0;
        }
        let mut output = ((sum + 32768) >> 16) << 24;
        for (k, val) in values.into_iter().enumerate() {
            output |= ((val + sum / 2) / sum) << (k * 8);
        }
        output
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Type {
    pub text: String,
    pub face: u8,
    pub size: u32,
    pub color: u32,
    pub outline: u8,
    pub shadow: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    Raster(Image),
    Text(Type, Image),
    Rect(u32),
}
#[repr(u8)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum Blend {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    Difference,
    Exclusion,
    HardLight,
    Add,
    Subtract,
    LinearBurn,
}
impl Blend {
    pub const ALL: [Blend; 12] = [
        Self::Normal,
        Self::Multiply,
        Self::Screen,
        Self::Overlay,
        Self::Darken,
        Self::Lighten,
        Self::Difference,
        Self::Exclusion,
        Self::HardLight,
        Self::Add,
        Self::Subtract,
        Self::LinearBurn,
    ];
    pub const NAMES: [&'static str; 12] = [
        "Normal",
        "Multiply",
        "Screen",
        "Overlay",
        "Darken",
        "Lighten",
        "Difference",
        "Exclusion",
        "Hard light",
        "Linear dodge",
        "Subtract",
        "Linear burn",
    ];
}
#[derive(Clone, Debug, PartialEq)]
pub struct Mask {
    pub w: u32,
    pub h: u32,
    pub values: Arc<Vec<u8>>,
}
impl Mask {
    pub fn new(w: u32, h: u32, value: u8) -> Result<Self> {
        Ok(Self {
            w,
            h,
            values: Arc::new(vec![value; area(w, h)?]),
        })
    }
    pub fn get(&self, x: u32, y: u32) -> u8 {
        if x >= self.w || y >= self.h {
            0
        } else {
            self.values[(y * self.w + x) as usize]
        }
    }
    pub fn edit(&mut self) -> &mut [u8] {
        Arc::make_mut(&mut self.values).as_mut_slice()
    }
    pub fn invert(&mut self) {
        for v in self.edit() {
            *v = 255 - *v
        }
    }
    pub fn bounds(&self) -> Option<(i32, i32, i32, i32)> {
        let (mut x, mut y, mut r, mut b) = (self.w, self.h, 0, 0);
        for (i, &v) in self.values.iter().enumerate() {
            if v > 0 {
                let u = i as u32 % self.w;
                let t = i as u32 / self.w;
                x = x.min(u);
                y = y.min(t);
                r = r.max(u + 1);
                b = b.max(t + 1)
            }
        }
        (r > x && b > y).then_some((x as i32, y as i32, r as i32, b as i32))
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub mask: Option<Mask>,
    /// Brightness, contrast and saturation offsets, each between -100 and 100.
    pub tone: [i16; 3],
    /// Temperature, tint, hue, vibrance, shadows and highlights.
    pub grade: [i16; 6],
    pub mask_density: u8,
    pub mask_enabled: bool,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub opacity: u8,
    pub visible: bool,
    pub locked: bool,
    pub blend: Blend,
    pub content: Content,
}
impl Layer {
    pub fn new(name: &str, content: Content) -> Self {
        let (w, h) = match &content {
            Content::Raster(i) | Content::Text(_, i) => (i.w, i.h),
            Content::Rect(_) => (320, 128),
        };
        Self {
            mask: None,
            name: name.to_string(),
            tone: [0; 3],
            grade: [0; 6],
            mask_density: 100,
            mask_enabled: true,
            x: 0,
            y: 0,
            w,
            h,
            visible: true,
            locked: false,
            blend: Blend::Normal,
            opacity: 100,
            content,
        }
    }
    pub fn image(&self) -> Option<&Image> {
        match &self.content {
            Content::Raster(i) | Content::Text(_, i) => Some(i),
            _ => None,
        }
    }
    pub fn at(mut self, x: i32, y: i32) -> Self {
        self.x = x;
        self.y = y;
        self
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        self.w = w.clamp(1, 32768);
        self.h = h.clamp(1, 32768)
    }
    pub fn fit(&mut self, w: u32, h: u32) {
        let s = (w as f64 / self.w as f64)
            .min(h as f64 / self.h as f64)
            .min(1.0);
        self.resize(
            (self.w as f64 * s).round() as u32,
            (self.h as f64 * s).round() as u32,
        );
        self.x = (w as i32 - self.w as i32) / 2;
        self.y = (h as i32 - self.h as i32) / 2
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w as i32 && y < self.y + self.h as i32
    }
    pub fn bytes(&self) -> usize {
        self.image().map_or(0, Image::bytes) + self.mask.as_ref().map_or(0, |m| m.values.len())
    }
    pub fn mask_at(&self, x: u32, y: u32) -> u8 {
        if !self.mask_enabled {
            return 255;
        }
        self.mask.as_ref().map_or(255, |m| {
            let hidden = 255 - m.get(x * m.w / self.w, y * m.h / self.h) as u32;
            255 - ((hidden * self.mask_density as u32 + 50) / 100).min(255) as u8
        })
    }
    pub fn sample(&self, x: i32, y: i32) -> u32 {
        let c = self.raw(x, y);
        if self.mask.is_none() || c >> 24 == 0 {
            return c;
        }
        let alpha =
            ((c >> 24) * self.mask_at((x - self.x) as u32, (y - self.y) as u32) as u32 + 127) / 255;
        (alpha << 24) | (c & 0xffffff)
    }
    pub fn raw(&self, x: i32, y: i32) -> u32 {
        if !self.contains(x, y) {
            return 0;
        }
        match &self.content {
            Content::Rect(c) => *c,
            Content::Raster(im) | Content::Text(_, im) => {
                im.scaled((x - self.x) as u32, (y - self.y) as u32, self.w, self.h)
            }
        }
    }
    pub fn tone_pixel(&self, c: u32) -> u32 {
        let c = if self.grade != [0; 6] && c >> 24 != 0 {
            color::grade(c, self.grade)
        } else {
            c
        };
        if self.tone == [0; 3] || c >> 24 == 0 {
            return c;
        }
        let [brightness, contrast, sat] = self.tone.map(i32::from);
        let lum = (((c >> 16) & 255) * 54 + ((c >> 8) & 255) * 183 + (c & 255) * 19) as i32 >> 8;
        let mut color = c & 0xff000000;
        for n in [0, 8, 16] {
            let value = ((c >> n) & 255) as i32;
            let chroma = value + (value - lum) * sat / 100;
            let value = 128 + (chroma - 128) * (100 + contrast) / 100 + brightness * 255 / 100;
            color |= (value.clamp(0, 255) as u32) << n
        }
        color
    }
    pub fn paint(&mut self, a: (i32, i32), b: (i32, i32), radius: u32, color: u32) -> bool {
        if self.locked || !self.visible {
            return false;
        }
        let Content::Raster(im) = &mut self.content else {
            return false;
        };
        let sx = im.w as f32 / self.w as f32;
        let sy = im.h as f32 / self.h as f32;
        let r = radius.clamp(1, 512) as f32;
        let (ax, ay) = ((a.0 - self.x) as f32, (a.1 - self.y) as f32);
        let (bx, by) = ((b.0 - self.x) as f32, (b.1 - self.y) as f32);
        let (dx, dy) = (bx - ax, by - ay);
        let d = (dx * dx + dy * dy).max(0.0001);
        let w = im.w;
        let h = im.h;
        let x0 = ((ax.min(bx) - r) * sx) as u32;
        let x1 = (((ax.max(bx) + r) * sx).ceil() as u32).min(w);
        let y0 = ((ay.min(by) - r) * sy) as u32;
        let y1 = (((ay.max(by) + r) * sy).ceil() as u32).min(h);
        if x0 >= x1 || y0 >= y1 {
            return false;
        }
        let px = im.data();
        for y in y0..y1 {
            for x in x0..x1 {
                let u = (x as f32 + 0.5) / sx - ax;
                let v = (y as f32 + 0.5) / sy - ay;
                let t = ((u * dx + v * dy) / d).clamp(0., 1.);
                if (u - t * dx).powi(2) + (v - t * dy).powi(2) <= r * r {
                    px[(y * w + x) as usize] = color
                }
            }
        }
        true
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Document {
    pub w: u32,
    pub h: u32,
    pub layers: Vec<Layer>,
    pub active: usize,
}
impl Document {
    pub fn new(w: u32, h: u32) -> Result<Self> {
        area(w, h)?;
        Ok(Self {
            w,
            h,
            layers: vec![],
            active: 0,
        })
    }
    pub fn current(&self) -> Option<&Layer> {
        self.layers.get(self.active)
    }
    pub fn editable(&mut self) -> Option<&mut Layer> {
        self.layers.get_mut(self.active).filter(|l| !l.locked)
    }
    pub fn pick(&self, x: i32, y: i32) -> Option<usize> {
        self.layers
            .iter()
            .rposition(|l| l.visible && !l.locked && l.opacity > 0 && l.sample(x, y) >> 24 > 8)
    }
    pub fn size(&self) -> usize {
        self.layers.iter().map(Layer::bytes).sum()
    }
    pub fn add(&mut self, layer: Layer) -> Result<()> {
        if self.layers.len() >= MAX_LAYERS || self.size() + layer.bytes() > DOCUMENT_BYTES {
            return Err("Layer limit reached (80 layers or 256 MiB of source pixels).".into());
        }
        self.active = self.layers.len();
        self.layers.push(layer);
        Ok(())
    }
    pub fn remove(&mut self) {
        if self.editable().is_some() {
            self.layers.remove(self.active);
            self.active = self.active.min(self.layers.len().saturating_sub(1));
        }
    }
    pub fn shift(&mut self, by: i32) {
        let next = self.active as i32 + by;
        if next >= 0 && (next as usize) < self.layers.len() && self.editable().is_some() {
            self.layers.swap(self.active, next as usize);
            self.active = next as usize
        }
    }
    pub fn render(&self) -> Image {
        let mut out = Image::new(self.w, self.h, 0).expect("validated document size");
        self.render_into(&mut out);
        out
    }
    pub fn render_into(&self, out: &mut Image) {
        assert_eq!((self.w, self.h), (out.w, out.h));
        let stride = self.w as usize;
        rows::process(out.data(), stride, |start, px| {
            px.fill(0);
            let end = (start + px.len() / stride) as i32;
            for l in self.layers.iter().filter(|l| l.visible && l.opacity > 0) {
                let x0 = l.x.max(0);
                let x1 = (l.x + l.w as i32).min(self.w as i32);
                let y0 = l.y.max(start as i32);
                let y1 = (l.y + l.h as i32).min(end);
                if x0 >= x1 || y0 >= y1 {
                    continue;
                }
                let alpha = (l.opacity as u32 * 255 + 50) / 100;
                for y in y0..y1 {
                    let row = &mut px[(y as usize - start) * stride + x0 as usize
                        ..(y as usize - start) * stride + x1 as usize];
                    if let Content::Rect(col) = l.content {
                        if l.mask.is_none()
                            && l.tone == [0; 3]
                            && l.grade == [0; 6]
                            && alpha == 255
                            && col >> 24 == 255
                            && l.blend == Blend::Normal
                        {
                            row.fill(col);
                            continue;
                        }
                    }
                    for (k, dst) in row.iter_mut().enumerate() {
                        let src = l.tone_pixel(l.sample(x0 + k as i32, y));
                        *dst = composite(*dst, src, alpha, l.blend)
                    }
                }
            }
        });
    }
}
/// Porter-Duff source-over with optional blend mode, using unassociated color.
#[inline]
pub fn composite(dst: u32, src: u32, opacity: u32, mode: Blend) -> u32 {
    let a = ((src >> 24) * opacity + 127) / 255;
    if a == 0 {
        return dst;
    }
    let b = dst >> 24;
    if b == 0 {
        return (a << 24) | (src & 0xffffff);
    }
    if a == 255 && mode == Blend::Normal {
        return src;
    }
    let denominator = a * 255 + b * (255 - a);
    let mut result = ((denominator + 127) / 255) << 24;
    for shift in [0, 8, 16] {
        let s = (src >> shift) & 255;
        let d = (dst >> shift) & 255;
        let m = match mode {
            Blend::Normal => s,
            Blend::Multiply => (s * d + 127) / 255,
            Blend::Screen => 255 - ((255 - s) * (255 - d) + 127) / 255,
            Blend::Darken => d.min(s),
            Blend::Lighten => d.max(s),
            Blend::Difference => d.abs_diff(s),
            Blend::Exclusion => s + d - (2 * s * d + 127) / 255,
            Blend::HardLight => {
                if s < 128 {
                    (2 * d * s + 127) / 255
                } else {
                    255 - (2 * (255 - s) * (255 - d) + 127) / 255
                }
            }
            Blend::Add => (d + s).min(255),
            Blend::Subtract => d.saturating_sub(s),
            Blend::LinearBurn => (s + d).saturating_sub(255),
            Blend::Overlay => {
                if d < 128 {
                    (2 * d * s + 127) / 255
                } else {
                    255 - (2 * (255 - s) * (255 - d) + 127) / 255
                }
            }
        };
        let n = a * ((255 - b) * s + b * m) + b * (255 - a) * d;
        result |= ((n + denominator / 2) / denominator) << shift;
    }
    result
}

#[derive(Default)]
pub struct History {
    past: VecDeque<Document>,
    future: Vec<Document>,
}
impl History {
    pub fn begin(&mut self, doc: &Document) {
        self.future.clear();
        self.past.push_back(doc.clone());
    }
    pub fn bytes(&self, doc: &Document) -> usize {
        let mut seen = HashSet::new();
        let mut masks = HashSet::new();
        let mut bytes = 0;
        for l in self
            .past
            .iter()
            .chain(&self.future)
            .chain(std::iter::once(doc))
            .flat_map(|d| &d.layers)
        {
            if let Some(i) = l.image() {
                if seen.insert(Arc::as_ptr(&i.pixels)) {
                    bytes += i.bytes()
                }
            }
            if let Some(m) = &l.mask {
                if masks.insert(Arc::as_ptr(&m.values)) {
                    bytes += m.values.len()
                }
            }
        }
        bytes
    }
    pub fn prune(&mut self, doc: &Document) {
        while self.past.len() > 60 || (!self.past.is_empty() && self.bytes(doc) > HISTORY_BYTES) {
            self.past.pop_front();
        }
    }
    pub fn undo(&mut self, doc: &mut Document) -> bool {
        if let Some(last) = self.past.pop_back() {
            self.future.push(std::mem::replace(doc, last));
            true
        } else {
            false
        }
    }
    pub fn redo(&mut self, doc: &mut Document) -> bool {
        if let Some(next) = self.future.pop() {
            self.past.push_back(std::mem::replace(doc, next));
            true
        } else {
            false
        }
    }
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
}
