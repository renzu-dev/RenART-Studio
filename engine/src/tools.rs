//! Selection, painting and filter operations.
use crate::{Image, Layer, Result};
impl Layer {
    pub fn baked(&self, with_mask: bool) -> Result<Image> {
        let mut img = Image::new(self.w, self.h, 0)?;
        for (i, px) in img.data().iter_mut().enumerate() {
            let x = (i as u32 % self.w) as i32 + self.x;
            let y = (i as u32 / self.w) as i32 + self.y;
            *px = self.tone_pixel(if with_mask {
                self.sample(x, y)
            } else {
                self.raw(x, y)
            })
        }
        Ok(img)
    }
}
use crate::{composite, Blend, Content, Document, Mask};
pub type Point = (i32, i32);
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Tool {
    Move,
    Marquee,
    OvalSelect,
    Lasso,
    Wand,
    Crop,
    Dropper,
    Brush,
    Pencil,
    Erase,
    Bucket,
    Gradient,
    Radial,
    Clone,
    Blur,
    Sharpen,
    Dodge,
    Burn,
    Sponge,
    Rectangle,
    Ellipse,
    Triangle,
    Line,
    Pan,
    Zoom,
}
impl Tool {
    pub fn stroke(self) -> bool {
        matches!(
            self,
            Self::Brush
                | Self::Pencil
                | Self::Erase
                | Self::Clone
                | Self::Blur
                | Self::Sharpen
                | Self::Dodge
                | Self::Burn
                | Self::Sponge
        )
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Move => "Move",
            Self::Marquee => "Rectangular marquee",
            Self::OvalSelect => "Elliptical marquee",
            Self::Lasso => "Lasso",
            Self::Wand => "Magic wand",
            Self::Crop => "Crop",
            Self::Dropper => "Eyedropper",
            Self::Brush => "Brush",
            Self::Pencil => "Pencil",
            Self::Erase => "Eraser",
            Self::Bucket => "Paint bucket",
            Self::Gradient => "Linear gradient",
            Self::Radial => "Radial gradient",
            Self::Clone => "Clone stamp",
            Self::Blur => "Blur",
            Self::Sharpen => "Sharpen",
            Self::Dodge => "Dodge",
            Self::Burn => "Burn",
            Self::Sponge => "Desaturate",
            Self::Rectangle => "Rectangle",
            Self::Ellipse => "Ellipse",
            Self::Triangle => "Triangle",
            Self::Line => "Line",
            Self::Pan => "Hand",
            Self::Zoom => "Zoom",
        }
    }
}
pub fn region(w: u32, h: u32, a: Point, b: Point) -> (i32, i32, i32, i32) {
    (
        a.0.min(b.0).clamp(0, w as i32 - 1),
        a.1.min(b.1).clamp(0, h as i32 - 1),
        (a.0.max(b.0) + 1).clamp(1, w as i32),
        (a.1.max(b.1) + 1).clamp(1, h as i32),
    )
}
pub fn selection(w: u32, h: u32, a: Point, b: Point, t: Tool, path: &[Point]) -> Result<Mask> {
    let mut m = Mask::new(w, h, 0)?;
    let data = m.edit();
    if t == Tool::Lasso {
        if path.len() < 3 {
            return Err("Drag a closed outline to select an area.".into());
        }
        let mut xs = vec![];
        for y in 0..h as i32 {
            xs.clear();
            for (&(x1, y1), &(x2, y2)) in path.iter().zip(path.iter().cycle().skip(1)) {
                if (y1 > y) != (y2 > y) {
                    xs.push(
                        (x1 as f64 + (y - y1) as f64 * (x2 - x1) as f64 / (y2 - y1) as f64)
                            .round()
                            .clamp(0., w as f64) as usize,
                    )
                }
            }
            xs.sort_unstable();
            let i = y as usize * w as usize;
            for pair in xs.as_chunks::<2>().0 {
                data[i + pair[0]..i + pair[1]].fill(255)
            }
        }
    } else {
        let (l, u, r, d) = region(w, h, a, b);
        for y in u..d {
            for x in l..r {
                let dx = (2 * x + 1 - l - r) as f32 / (r - l) as f32;
                let dy = (2 * y + 1 - u - d) as f32 / (d - u) as f32;
                if t != Tool::OvalSelect || dx * dx + dy * dy <= 1. {
                    data[(y * w as i32 + x) as usize] = 255
                }
            }
        }
    }
    if !data.iter().any(|&v| v != 0) {
        return Err("Empty selection.".into());
    }
    Ok(m)
}
pub fn flood(im: &Image, start: Point, tol: u8, limit: Option<&Mask>) -> Result<Mask> {
    let (w, h) = (im.w, im.h);
    let mut m = Mask::new(w, h, 0)?;
    let data = m.edit();
    let (sx, sy) = start;
    if sx < 0 || sy < 0 || sx >= w as i32 || sy >= h as i32 {
        return Err("Choose a point on the image.".into());
    }
    let target = im.pixels[(sy * w as i32 + sx) as usize];
    let mut queue = vec![];
    let push = |i: usize, q: &mut Vec<u32>, visited: &mut [u8]| {
        if visited[i] != 0 || limit.is_some_and(|m| m.values[i] == 0) {
            return;
        }
        let c = im.pixels[i];
        if (c >> 24 == 0 && target >> 24 == 0)
            || [0, 8, 16, 24]
                .iter()
                .all(|&s| ((c >> s) & 255u32).abs_diff((target >> s) & 255u32) <= tol as u32)
        {
            visited[i] = 255;
            q.push(i as u32)
        }
    };
    let stride = w as usize;
    push(sy as usize * stride + sx as usize, &mut queue, data);
    while let Some(k) = queue.pop() {
        let i = k as usize;
        if i >= stride {
            push(i - stride, &mut queue, data)
        }
        if i + stride < data.len() {
            push(i + stride, &mut queue, data)
        }
        if !i.is_multiple_of(stride) {
            push(i - 1, &mut queue, data)
        }
        if i % stride + 1 < stride {
            push(i + 1, &mut queue, data)
        }
    }
    Ok(m)
}
pub fn coverage(m: Option<&Mask>, x: i32, y: i32) -> u32 {
    m.map_or(255, |m| m.get(x as u32, y as u32) as u32)
}
pub fn local_mask(l: &Layer, m: &Mask) -> Result<Mask> {
    let mut out = Mask::new(l.w, l.h, 0)?;
    for (n, v) in out.edit().iter_mut().enumerate() {
        let x = (n as u32 % l.w) as i32 + l.x;
        let y = (n as u32 / l.w) as i32 + l.y;
        *v = m.get(x as u32, y as u32)
    }
    Ok(out)
}
pub fn crop(doc: &mut Document, (x, y, r, b): (i32, i32, i32, i32)) -> Result<()> {
    let (w, h) = ((r - x) as u32, (b - y) as u32);
    crate::area(w, h)?;
    if doc
        .layers
        .iter()
        .any(|l| (l.x - x).unsigned_abs() > 100000 || (l.y - y).unsigned_abs() > 100000)
    {
        return Err("Crop would exceed project bounds.".into());
    }
    for layer in &mut doc.layers {
        layer.x -= x;
        layer.y -= y
    }
    doc.w = w;
    doc.h = h;
    Ok(())
}
pub fn gradient(
    doc: &Document,
    mask: Option<&Mask>,
    a: Point,
    b: Point,
    c1: u32,
    c2: u32,
    radial: bool,
) -> Result<Layer> {
    let (x, y) = a;
    let (dx, dy) = ((b.0 - x) as f32, (b.1 - y) as f32);
    let dd = (dx * dx + dy * dy).max(1.);
    let mut im = Image::new(doc.w, doc.h, 0)?;
    for (n, v) in im.data().iter_mut().enumerate() {
        let px = (n as u32 % doc.w) as i32;
        let py = (n as u32 / doc.w) as i32;
        let (u, t) = ((px - x) as f32, (py - y) as f32);
        let s = if radial {
            ((u * u + t * t) / dd).sqrt()
        } else {
            (u * dx + t * dy) / dd
        };
        let val = mix(c1, c2, s.clamp(0., 1.));
        *v = (coverage(mask, px, py) << 24) | (val & 0xffffff);
    }
    Ok(Layer::new(
        if radial {
            "Radial gradient"
        } else {
            "Linear gradient"
        },
        Content::Raster(im),
    ))
}
pub fn shape(doc: &Document, t: Tool, a: Point, b: Point, c: u32, radius: u32) -> Result<Layer> {
    let (mut x, mut y, mut r, mut d) = region(doc.w, doc.h, a, b);
    if t == Tool::Line {
        let rad = radius as i32;
        x = (x - rad).max(0);
        y = (y - rad).max(0);
        r = (r + rad).min(doc.w as i32);
        d = (d + rad).min(doc.h as i32)
    }
    let (w, h) = ((r - x) as u32, (d - y) as u32);
    let mut l = Layer::new(t.title(), Content::Rect(c)).at(x, y);
    l.resize(w, h);
    if t == Tool::Line {
        l.content = Content::Raster(Image::new(w, h, 0)?);
        l.paint(a, b, radius, c);
    } else if t != Tool::Rectangle {
        let mut m = Mask::new(w, h, 0)?;
        for (n, v) in m.edit().iter_mut().enumerate() {
            let u = (n as u32 % w) as f32 + 0.5;
            let z = (n as u32 / w) as f32 + 0.5;
            let px = (u * 2. / w as f32 - 1.).abs();
            let py = z / h as f32;
            let dist = if t == Tool::Ellipse {
                1. - px.hypot(py * 2. - 1.)
            } else {
                py - px
            };
            *v = ((dist * w.min(h) as f32 * 0.5 + 0.5).clamp(0., 1.) * 255.) as u8
        }
        l.mask = Some(m)
    }
    Ok(l)
}
fn rgb(c: u32, f: impl Fn(u32) -> f32) -> u32 {
    let mut dst = c & 0xff000000;
    for s in [0, 8, 16] {
        dst |= (f(s).round().clamp(0., 255.) as u32) << s
    }
    dst
}
fn ch(c: u32, s: u32) -> f32 {
    ((c >> s) & 255) as f32
}
fn gray(c: u32) -> f32 {
    ch(c, 16) * 0.2126 + ch(c, 8) * 0.7152 + ch(c, 0) * 0.0722
}
fn mix(c: u32, d: u32, v: f32) -> u32 {
    rgb(c, |s| ch(c, s) * (1. - v) + ch(d, s) * v)
}
fn blur(src: &Image, x: u32, y: u32) -> u32 {
    let mut total = [0u32; 3];
    let mut sum = 0;
    for v in y.saturating_sub(1)..=(y + 1).min(src.h - 1) {
        for u in x.saturating_sub(1)..=(x + 1).min(src.w - 1) {
            let c = src.pixels[(v * src.w + u) as usize];
            let alpha = c >> 24;
            sum += alpha;
            for (k, z) in total.iter_mut().enumerate() {
                *z += ((c >> (k * 8)) & 255) * alpha
            }
        }
    }
    rgb(src.pixels[(y * src.w + x) as usize], |s| {
        total[(s / 8) as usize] as f32 / sum.max(1) as f32
    })
}
fn effect(t: Tool, c: u32, src: &Image, x: u32, y: u32) -> u32 {
    match t {
        Tool::Blur => blur(src, x, y),
        Tool::Sharpen => mix(c, blur(src, x, y), -1.),
        Tool::Dodge => rgb(c, |s| ch(c, s) * 1.22 + 12.),
        Tool::Burn => rgb(c, |s| ch(c, s) * 0.75),
        Tool::Sponge => rgb(c, |_| gray(c)),
        _ => c,
    }
}
pub struct Stroke<'a> {
    pub tool: Tool,
    pub color: u32,
    pub radius: u32,
    pub opacity: u8,
    pub hardness: u8,
    pub selection: Option<&'a Mask>,
    pub source: Option<&'a Image>,
    pub offset: Point,
}
fn local_to_canvas(p: u32, len: u32, shown: u32, origin: i32) -> i32 {
    origin + (((p * 2 + 1) as u64 * shown as u64) / (2 * len) as u64) as i32
}
impl Stroke<'_> {
    pub fn draw(&self, l: &mut Layer, a: Point, b: Point) {
        let Content::Raster(im) = &mut l.content else {
            return;
        };
        let (w, h) = (im.w, im.h);
        let sx = w as f32 / l.w as f32;
        let sy = h as f32 / l.h as f32;
        let (ax, ay) = ((a.0 - l.x) as f32 + 0.5, (a.1 - l.y) as f32 + 0.5);
        let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
        let r = self.radius as f32;
        let denom = (dx * dx + dy * dy).max(0.01);
        let x0 = ((ax + dx.min(0.) - r) * sx) as u32;
        let x1 = (((ax + dx.max(0.) + r) * sx).ceil() as u32).min(w);
        let y0 = ((ay + dy.min(0.) - r) * sy) as u32;
        let y1 = (((ay + dy.max(0.) + r) * sy).ceil() as u32).min(h);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let dst = im.data();
        for y in y0..y1 {
            for x in x0..x1 {
                let u = (x as f32 + 0.5) / sx - ax;
                let v = (y as f32 + 0.5) / sy - ay;
                let f = ((u * dx + v * dy) / denom).clamp(0., 1.);
                let dist = ((u - dx * f).powi(2) + (v - dy * f).powi(2)).sqrt();
                if dist > r {
                    continue;
                }
                let edge = if self.tool == Tool::Pencil || self.hardness == 100 {
                    1.
                } else {
                    ((r - dist) / (r * (1. - self.hardness as f32 / 100.))).clamp(0., 1.)
                };
                let alpha = coverage(
                    self.selection,
                    local_to_canvas(x, w, l.w, l.x),
                    local_to_canvas(y, h, l.h, l.y),
                ) as f32
                    * edge
                    * self.opacity as f32
                    / 100.;
                let p = &mut dst[(y * w + x) as usize];
                let amt = alpha.round() as u32;
                match self.tool {
                    Tool::Brush | Tool::Pencil => {
                        *p = composite(*p, self.color, amt, Blend::Normal)
                    }
                    Tool::Erase => {
                        let k = (*p >> 24) * (255 - amt) / 255;
                        *p = if k == 0 {
                            0
                        } else {
                            (k << 24) | (*p & 0xffffff)
                        }
                    }
                    Tool::Clone => {
                        if let Some(src) = self.source {
                            let px = x as i32 + (self.offset.0 as f32 * sx).round() as i32;
                            let py = y as i32 + (self.offset.1 as f32 * sy).round() as i32;
                            if px >= 0 && py >= 0 && px < src.w as i32 && py < src.h as i32 {
                                *p = composite(
                                    *p,
                                    src.pixels[(py as u32 * w + px as u32) as usize],
                                    amt,
                                    Blend::Normal,
                                )
                            }
                        }
                    }
                    other => {
                        if let Some(src) = self.source {
                            let original = src.pixels[(y * w + x) as usize];
                            let col = effect(other, original, src, x, y);
                            *p = mix(*p, col, alpha / 255.)
                        }
                    }
                }
            }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    Invert,
    Mono,
    Sepia,
    Threshold,
    Posterize,
    Blur,
    Sharpen,
    Fill(u32),
    Clear,
}
pub fn apply(l: &mut Layer, mask: Option<&Mask>, fx: Filter) -> Result<()> {
    let Content::Raster(img) = &mut l.content else {
        return Err("Select a pixel layer or rasterize the layer first.".into());
    };
    let src = img.clone();
    let (w, h) = (img.w, img.h);
    for (i, v) in img.data().iter_mut().enumerate() {
        let (x, y) = (i as u32 % w, i as u32 / w);
        let a = coverage(
            mask,
            local_to_canvas(x, w, l.w, l.x),
            local_to_canvas(y, h, l.h, l.y),
        );
        if a == 0 {
            continue;
        }
        let c = *v;
        let color = match fx {
            Filter::Fill(val) => {
                *v = composite(c, val, a, Blend::Normal);
                continue;
            }
            Filter::Clear => {
                *v = if a == 255 {
                    0
                } else {
                    (c & 0xffffff) | (((c >> 24) * (255 - a) / 255) << 24)
                };
                continue;
            }
            Filter::Mono => rgb(c, |_| gray(c)),
            Filter::Sepia => rgb(c, |s| gray(c) * [0.77, 1.0, 1.16][s as usize / 8]),
            Filter::Threshold => rgb(c, |_| if gray(c) > 127. { 255. } else { 0. }),
            Filter::Posterize => rgb(c, |s| (ch(c, s) / 51.).round() * 51.),
            Filter::Invert => c ^ 0xffffff,
            Filter::Blur => blur(&src, x, y),
            Filter::Sharpen => mix(c, blur(&src, x, y), -1.),
        };
        *v = mix(c, color, a as f32 / 255.)
    }
    Ok(())
}

/// Adjust the canvas in place, preserving source resolution, masks and editable type.
pub fn resize(d: &mut Document, w: u32, h: u32, scale: bool) -> Result<()> {
    crate::area(w, h)?;
    let mut layers = d.layers.clone();
    for l in &mut layers {
        let axis = |origin: i32, size: u32, old: u32, new: u32| -> Result<(i32, u32)> {
            let (pos, len) = if scale {
                let ratio = new as f64 / old as f64;
                (
                    (origin as f64 * ratio).round() as i32,
                    ((size as f64 * ratio).round() as u32).max(1),
                )
            } else {
                (origin + (new as i32 - old as i32) / 2, size)
            };
            if len > 32768 || pos.unsigned_abs() > 100000 {
                return Err("Resize would exceed the layer bounds.".into());
            }
            Ok((pos, len))
        };
        (l.x, l.w) = axis(l.x, l.w, d.w, w)?;
        (l.y, l.h) = axis(l.y, l.h, d.h, h)?;
    }
    d.w = w;
    d.h = h;
    d.layers = layers;
    Ok(())
}
#[derive(Clone, Copy, PartialEq)]
pub enum Transform {
    FlipH,
    FlipV,
    Clockwise,
}
/// Rotate or reflect the original source and mask independently, retaining tone controls.
pub fn transform(l: &mut Layer, t: Transform) -> Result<()> {
    let transpose = |w, h| {
        if t == Transform::Clockwise {
            (h, w)
        } else {
            (w, h)
        }
    };
    let index = |i: usize, w: u32, h: u32| {
        let i = i as u32;
        (match t {
            Transform::Clockwise => (h - i % h - 1) * w + i / h,
            Transform::FlipH => (i / w) * w + (w - 1 - i % w),
            Transform::FlipV => (h - 1 - i / w) * w + i % w,
        }) as usize
    };
    if let Some(im) = l.image() {
        let (w, h) = transpose(im.w, im.h);
        let mut out = Image::new(w, h, 0)?;
        for (i, c) in out.data().iter_mut().enumerate() {
            *c = im.pixels[index(i, im.w, im.h)]
        }
        l.content = Content::Raster(out)
    }
    if let Some(m) = &l.mask {
        let (w, h) = transpose(m.w, m.h);
        let mut out = Mask::new(w, h, 0)?;
        for (i, c) in out.edit().iter_mut().enumerate() {
            *c = m.values[index(i, m.w, m.h)]
        }
        l.mask = Some(out)
    }
    if t == Transform::Clockwise {
        let delta = (l.w as i32 - l.h as i32) / 2;
        l.x = (l.x + delta).clamp(-100000, 100000);
        l.y = (l.y - delta).clamp(-100000, 100000);
        std::mem::swap(&mut l.w, &mut l.h);
    }
    Ok(())
}
