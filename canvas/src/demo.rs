use crate::draw::text_image;
use renart_core::{Content, Document, Image, Layer, Result, Type};
fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let mut col = 0xff000000;
    for shift in [0, 8, 16] {
        let v = ((a >> shift) & 255) as f32 * (1. - t) + ((b >> shift) & 255) as f32 * t;
        col |= (v as u32) << shift
    }
    col
}
fn hash(mut n: u32) -> f32 {
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb352d);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846ca68b);
    n ^= n >> 16;
    n as f32 / u32::MAX as f32
}
fn noise(x: f32, seed: u32) -> f32 {
    let a = x.floor() as u32;
    let t = x.fract();
    (1. - t) * hash(a + seed) + t * hash(a + 1 + seed)
}
fn grain(c: u32, d: f32) -> u32 {
    let mut col = 0xff000000;
    for s in [0, 8, 16] {
        col |= ((((c >> s) & 255) as f32 + d).clamp(0., 255.) as u32) << s
    }
    col
}
pub fn title(text: &str, size: u32, face: u8, color: u32) -> Result<Layer> {
    let t = Type {
        text: text.into(),
        size,
        face,
        color: color | 0xff000000,
        outline: 0,
        shadow: false,
    };
    let im = text_image(&t)?;
    Ok(Layer::new(text, Content::Text(t, im)))
}
pub fn sample() -> Result<Document> {
    let mut d = Document::new(1280, 720)?;
    let mut landscape = Image::new(d.w, d.h, 0)?;
    let dst = landscape.data();
    // A seeded screen print. Successive ridges use different octaves of value noise.
    let colors = [0xbe505a, 0x873451, 0x53244b, 0x321c3e, 0x1c1835, 0x101127];
    for x in 0..1280u32 {
        let u = x as f32;
        let mut ridges = [0.; 6];
        for (j, y) in ridges.iter_mut().enumerate() {
            let seed = j as u32 * 1000;
            let n = noise(u / 175., seed) * 114.
                + noise(u / 59., seed + 25) * 44.
                + noise(u / 13., seed + 90) * 16.
                + noise(u / 3., seed + 300) * 6.;
            *y = 305. + j as f32 * 62. + n - ((u - 950.).abs() * 0.30).min(200.);
            if j >= 4 {
                *y -= hash(x + seed) * 16.
            }
        }
        for y in 0..720u32 {
            let v = y as f32;
            let n = hash(x + y * 1280);
            let distance = (u - 937.).hypot(v - 302.);
            let mut c = if v < 260. {
                mix(0x161635, 0xb33e68, v / 260.)
            } else {
                mix(0xb33e68, 0xff844b, (v - 260.) / 180.)
            };
            c = mix(
                c,
                0xff8e47,
                ((460. - distance) / 405.).clamp(0., 1.).powi(2),
            );
            if n > 0.9988 && y < 240 {
                c = mix(c, 0xffecd0, (1. - v / 240.) * 0.8)
            }
            for radius in [181., 203., 260.] {
                if (distance - radius).abs() < 0.62 {
                    c = mix(c, 0xffcb8e, 0.36)
                }
            }
            if distance < 167. {
                c = mix(0xfff5b7, 0xff933b, (v - 145.) / 280.);
            }
            let cloud = noise(v / 6., 13) * 0.55 + noise((u + v * 2.) / 180., 200) * 0.45;
            if cloud > 0.75 && v > 223. && v < 360. {
                c = mix(c, 0xff9064, 0.6)
            }
            for (j, ridge) in ridges.iter().enumerate() {
                if v >= *ridge {
                    c = mix(
                        colors[j],
                        0xf36759,
                        (v - *ridge) / 900. * (5 - j) as f32 * 0.42,
                    )
                }
            }
            c = mix(c, 0x101028, ((775. - u) / 500.).clamp(0., 1.) * 0.88);
            dst[(y * 1280 + x) as usize] = grain(c, (n - 0.5) * 12.);
        }
    }
    let mut bg = Layer::new("Dusk range", Content::Raster(landscape));
    bg.locked = true;
    d.add(bg)?;
    let mut line = Layer::new("Accent", Content::Rect(0xffff754b)).at(85, 122);
    line.resize(66, 6);
    d.add(line)?;
    d.add(title("FIELD NOTES     /     01", 23, 4, 0xffe0bb)?.at(168, 113))?;
    d.add(title("AFTER", 186, 0, 0xfff6e6)?.at(71, 189))?;
    d.add(title("GLOW", 204, 0, 0xff8651)?.at(71, 356))?;
    d.add(title("M O U N T A I N     S E R I E S", 22, 2, 0xfff6e6)?.at(84, 597))?;
    for (l, name) in
        d.layers
            .iter_mut()
            .skip(2)
            .zip(["Issue", "Title / top", "Title / bottom", "Caption"])
    {
        l.name = name.into()
    }
    d.active = 4;
    Ok(d)
}
