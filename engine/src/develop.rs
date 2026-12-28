//! Non-destructive RGB development. Geometry is normalized in the oriented image,
//! so a preview and a full-resolution export can use the same instructions.
use crate::{Content, Image, Layer, Result};
pub const LABELS: [&str; 13] = [
    "Exposure",
    "Contrast",
    "Highlights",
    "Shadows",
    "Whites",
    "Blacks",
    "Temperature",
    "Tint",
    "Vibrance",
    "Saturation",
    "Hue",
    "Vignette",
    "Brightness",
];
pub const FULL: [u16; 4] = [0, 0, 10000, 10000];
pub fn limit(i: usize) -> i16 {
    if i == 0 {
        400
    } else {
        100
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub values: [i16; 13],
    pub turns: u8,
    pub flip: bool,
    pub crop: [u16; 4],
}
impl Default for Recipe {
    fn default() -> Self {
        Self {
            values: [0; 13],
            turns: 0,
            flip: false,
            crop: FULL,
        }
    }
}
pub fn fitted(w: u32, h: u32, max: u32) -> (u32, u32) {
    let m = w.max(h);
    if m <= max || max == 0 {
        (w, h)
    } else {
        (
            ((w * max + m / 2) / m).max(1),
            ((h * max + m / 2) / m).max(1),
        )
    }
}
pub fn resize(src: &Image, max: u32) -> Image {
    let (w, h) = fitted(src.w, src.h, max);
    if (w, h) == (src.w, src.h) {
        return src.clone();
    }
    Image {
        w,
        h,
        pixels: (0..w * h)
            .map(|i| src.scaled(i % w, i / w, w, h))
            .collect::<Vec<_>>()
            .into(),
    }
}
impl Recipe {
    pub fn valid(self) -> bool {
        let [x, y, r, b] = self.crop;
        x < r
            && y < b
            && r <= 10000
            && b <= 10000
            && self.turns < 4
            && self
                .values
                .iter()
                .enumerate()
                .all(|(i, v)| (-limit(i)..=limit(i)).contains(v))
    }
    pub fn rotate(&mut self) {
        let [x, y, r, b] = self.crop;
        self.crop = [10000 - b, x, 10000 - y, r];
        self.turns = (self.turns + if self.flip { 3 } else { 1 }) % 4;
    }
    pub fn mirror(&mut self) {
        let [x, y, r, b] = self.crop;
        self.crop = [10000 - r, y, 10000 - x, b];
        self.flip = !self.flip;
    }
    pub fn oriented(&self, w: u32, h: u32) -> (u32, u32) {
        if self.turns & 1 == 1 {
            (h, w)
        } else {
            (w, h)
        }
    }
    fn bounds(self, w: u32, h: u32) -> (u32, u32, u32, u32) {
        let (w, h) = self.oriented(w, h);
        let [l, t, r, b] = self.crop;
        let p = |n: u16, d: u32| (u32::from(n.min(10000)) * d + 5000) / 10000;
        let x = p(l, w).min(w - 1);
        let y = p(t, h).min(h - 1);
        (x, y, p(r, w).max(x + 1) - x, p(b, h).max(y + 1) - y)
    }
    pub fn geometry(self, src: &Image) -> Image {
        if self.turns == 0 && !self.flip && self.crop == FULL {
            return src.clone();
        }
        let (left, top, w, h) = self.bounds(src.w, src.h);
        let ow = self.oriented(src.w, src.h).0;
        let mut data = Vec::with_capacity((w * h) as usize);
        for y in top..top + h {
            for i in left..left + w {
                let x = if self.flip { ow - 1 - i } else { i };
                let (u, v) = match self.turns % 4 {
                    1 => (y, src.h - 1 - x),
                    2 => (src.w - 1 - x, src.h - 1 - y),
                    3 => (src.w - 1 - y, x),
                    _ => (x, y),
                };
                data.push(src.pixels[(v * src.w + u) as usize])
            }
        }
        Image {
            w,
            h,
            pixels: data.into(),
        }
    }
    pub fn neutralize(&mut self, p: u32) {
        let mut layer = Layer::new("", Content::Rect(0));
        layer.neutralize(p);
        self.values[6] = layer.adjustment(0);
        self.values[7] = layer.adjustment(1);
    }
    pub fn auto(&mut self, src: &Image) {
        let mut n = 0f64;
        let mut sum = 0f64;
        for c in src.pixels.iter().step_by((src.pixels.len() / 80000).max(1)) {
            let [a, r, g, b] = c.to_be_bytes().map(f64::from);
            if a > 0. {
                sum += 0.2126 * r + 0.7152 * g + 0.0722 * b;
                n += 1.;
            }
        }
        if n > 0. {
            self.values[0] = (220. * (112. / (sum / n).max(1.)).log2())
                .clamp(-200., 200.)
                .round() as i16;
        }
    }
    /// Apply once to oriented pixels. Exposure approximates linear gain in gamma 2.2 RGB.
    pub fn grade(self, mut img: Image) -> Image {
        if self.values == [0; 13] {
            return img;
        }
        let mut layer = Layer::new("", Content::Rect(0));
        for (idx, v) in [6, 7, 12, 1, 2, 3, 10, 9, 8].into_iter().enumerate() {
            layer.adjust(idx, self.values[v])
        }
        let gain = (self.values[0] as f32 / 220.).exp2();
        let mut curve = [0u8; 256];
        for (i, v) in curve.iter_mut().enumerate() {
            let p = i as f32 * gain;
            let x = (p / 255.).min(1.);
            *v = (p
                + (self.values[4] as f32 * x.powi(4) + self.values[5] as f32 * (1. - x).powi(4))
                    * 0.75)
                .round() as u8;
        }
        let vig = self.values[11] as f32 / 140.;
        let (w, h) = (img.w as usize, img.h as f32);
        crate::rows::process(img.data(), w, |first, rows| {
            for (y, row) in rows.chunks_exact_mut(w).enumerate() {
                let y = y + first;
                let yy = ((2. * y as f32 + 1.) / h - 1.).powi(2);
                for (x, c) in row.iter_mut().enumerate() {
                    let [a, r, g, b] = c.to_be_bytes();
                    let p = layer.tone_pixel(u32::from_be_bytes([
                        a,
                        curve[r as usize],
                        curve[g as usize],
                        curve[b as usize],
                    ]));
                    *c = if vig == 0. {
                        p
                    } else {
                        let d = (((2. * x as f32 + 1.) / w as f32 - 1.).powi(2) + yy) * 0.5;
                        let f = 1. + vig * d * d;
                        let [_, r, g, b] = p.to_be_bytes().map(|v| (v as f32 * f).round() as u8);
                        u32::from_be_bytes([a, r, g, b])
                    };
                }
            }
        });
        img
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Edit {
    pub recipe: Recipe,
    pub stars: u8,
    pub flag: i8,
}
impl Edit {
    pub fn encode(self) -> String {
        let r = self.recipe;
        let [l, t, x, y] = r.crop;
        let mut s = format!(
            "{} {} {} {} {l} {t} {x} {y}",
            self.stars, self.flag, r.turns, r.flip as u8
        );
        for v in r.values {
            s.push_str(&format!(" {v}"))
        }
        s
    }
    pub fn decode(data: &str) -> Result<Self> {
        let mut it = data.split_ascii_whitespace();
        macro_rules! next {
            () => {
                it.next()
                    .and_then(|s| s.parse().ok())
                    .ok_or("Invalid photo edit")?
            };
        }
        let stars: u8 = next!();
        let flag: i8 = next!();
        let turns = next!();
        let flip: u8 = next!();
        let crop = [next!(), next!(), next!(), next!()];
        let mut values = [0; 13];
        for v in &mut values {
            *v = next!()
        }
        let recipe = Recipe {
            values,
            crop,
            turns,
            flip: flip == 1,
        };
        if !recipe.valid()
            || flip > 1
            || stars > 5
            || !(-1..=1).contains(&flag)
            || it.next().is_some()
        {
            return Err("Invalid photo edit range".into());
        }
        Ok(Self {
            recipe,
            stars,
            flag,
        })
    }
    pub fn xmp(self) -> String {
        let v = self.recipe.values;
        format!(
            r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
<rdf:Description rdf:about="" xmlns:crs="http://ns.adobe.com/camera-raw-settings/1.0/" xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmlns:renart="urn:renart:photo:1"
 xmp:Rating="{}" crs:HasSettings="True" crs:Exposure2012="{:.2}" crs:Contrast2012="{}" crs:Highlights2012="{}" crs:Shadows2012="{}" crs:Whites2012="{}" crs:Blacks2012="{}" crs:Vibrance="{}" crs:Saturation="{}" crs:Brightness="{}" renart:Edit="{}"/>
</rdf:RDF></x:xmpmeta>"#,
            self.stars,
            v[0] as f32 / 100.,
            v[1],
            v[2],
            v[3],
            v[4],
            v[5],
            v[8],
            v[9],
            v[12],
            self.encode()
        )
    }
    /// Numeric subset only. No entity expansion, URL resolution or file references.
    pub fn apply_xmp(self, xml: &str) -> Result<Self> {
        fn attr<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
            let value = xml.split_once(&format!("{name}="))?.1;
            let q = value.chars().next()?;
            if !matches!(q, '"' | '\'') {
                return None;
            }
            Some(value[1..].split_once(q)?.0)
        }
        if let Some(own) = attr(xml, "renart:Edit") {
            return Self::decode(own);
        }
        let mut out = self;
        let mut found = false;
        for (i, key) in [
            (0, "Exposure"),
            (1, "Contrast"),
            (2, "Highlights"),
            (3, "Shadows"),
            (4, "Whites"),
            (5, "Blacks"),
            (8, "Vibrance"),
            (9, "Saturation"),
            (12, "Brightness"),
            (0, "Exposure2012"),
            (1, "Contrast2012"),
            (2, "Highlights2012"),
            (3, "Shadows2012"),
            (4, "Whites2012"),
            (5, "Blacks2012"),
        ] {
            if let Some(v) = attr(xml, &format!("crs:{key}"))
                .and_then(|s| s.parse::<f32>().ok())
                .filter(|v| v.is_finite())
            {
                let n = if i == 0 { v * 100. } else { v };
                out.recipe.values[i] = (n.round() as i16).clamp(-limit(i), limit(i));
                found = true;
            }
        }
        if let Some(v) = attr(xml, "xmp:Rating")
            .and_then(|s| s.parse::<u8>().ok())
            .filter(|v| *v <= 5)
        {
            out.stars = v;
            found = true
        }
        found
            .then_some(out)
            .ok_or_else(|| "No supported XMP settings were found.".into())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry_preserves_source() {
        let mut img = Image::new(3, 2, 0).unwrap();
        img.data().copy_from_slice(&[1, 2, 3, 4, 5, 6]);
        let mut r = Recipe::default();
        r.rotate();
        assert_eq!(&*r.geometry(&img).pixels, &[4, 1, 5, 2, 6, 3]);
        r.mirror();
        assert_eq!(&*r.geometry(&img).pixels, &[1, 4, 2, 5, 3, 6]);
        r.crop = [0, 0, 5000, 10000];
        assert_eq!(&*r.geometry(&img).pixels, &[1, 2, 3]);
        let before = r;
        for _ in 0..4 {
            r.rotate()
        }
        assert_eq!(r, before);
        assert_eq!(r.grade(img.clone()), img)
    }
    #[test]
    fn adjustment_and_catalog_roundtrip() {
        let mut e = Edit::default();
        e.recipe.values[0] = 100;
        e.stars = 4;
        e.flag = -1;
        let src = Image::new(2, 2, 0x80808080).unwrap();
        let p = e.recipe.grade(src.clone()).pixels[0];
        assert_eq!(p >> 24, 128);
        assert!(p > src.pixels[0]);
        assert_eq!(Edit::decode(&e.encode()).unwrap(), e);
        assert_eq!(Edit::default().apply_xmp(&e.xmp()).unwrap(), e);
        assert_eq!(
            e.apply_xmp("crs:Exposure2012='-0.41' crs:Contrast=\"18\"")
                .unwrap()
                .recipe
                .values[..2],
            [-41, 18]
        );
        assert!(Edit::decode("0 0").is_err());
        e.recipe.crop = [0, 10, 0, 10];
        assert!(Edit::decode(&e.encode()).is_err());
    }
}
