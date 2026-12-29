//! Procedural backdrop for the launcher, splash and editable Orbit example.
use renart_core::{Image, Result};
fn noise(x: u32, y: u32) -> f32 {
    let mut n = x.wrapping_mul(73856093) ^ y.wrapping_mul(19349663);
    n = (n ^ (n >> 13)).wrapping_mul(0x85ebca6b);
    (n ^ (n >> 16)) as f32 / u32::MAX as f32
}
pub fn rgb(r: f32, g: f32, b: f32) -> u32 {
    let channel = |v: f32| v.clamp(0., 255.) as u32;
    0xff000000 | (channel(r) << 16) | (channel(g) << 8) | channel(b)
}
pub fn sky() -> Result<Image> {
    let mut im = Image::new(960, 540, 0)?;
    for (i, p) in im.data().iter_mut().enumerate() {
        let (x, y) = ((i % 960) as f32, (i / 960) as f32);
        let (u, v) = (x - 655., y - 270.);
        let d = (u * u + v * v).sqrt();
        let haze = (-((d - 165.) / 116.).abs()).exp();
        let dust = noise(x as u32, y as u32);
        let star = if dust > 0.9987 {
            145. * noise(1, i as u32)
        } else {
            0.
        };
        let g = (0.9 - (v + u * 0.31).abs() / 210.).max(0.).powi(2);
        let lit = star + dust * 4.;
        let c = haze * (0.82 + 0.18 * (v / 140.).clamp(-1., 1.));
        *p = rgb(
            6. + c * 78. + g * 7. + lit,
            10. + haze * 18. + g * 24. + lit,
            23. + haze * 13. + g * 35. + lit,
        )
    }
    Ok(im)
}
fn ring(u: f32, v: f32) -> f32 {
    let x = u * 0.932 - v * 0.362;
    let y = u * 0.362 + v * 0.932;
    (x * x + y * y * 14.).sqrt()
}
pub fn planet() -> Result<Image> {
    let mut im = Image::new(640, 490, 0)?;
    for (i, p) in im.data().iter_mut().enumerate() {
        let (u, v) = ((i % 640) as f32 - 320., (i / 640) as f32 - 245.);
        let radius = (u * u + v * v).sqrt();
        let r = radius / 160.;
        let f = ring(u, v);
        let near = u * 0.362 + v * 0.932 > 0.;
        let grain = noise(i as u32, 73);
        let mut color = if r <= 1. {
            let z = (1. - r * r).max(0.).sqrt();
            let k = ((-u * 0.78 - v * 0.57) / 160. - z * 0.41).clamp(0., 1.);
            let band = 0.78
                + 0.07 * (v * 0.33 + u * 0.145 + z * 11.).sin()
                + 0.05 * (v * 0.17 + u * 0.061).cos()
                + 0.1 * grain;
            let light = (k * band).powf(0.72);
            let rim = (1. - z).powi(5);
            let edge = (1. - k) * rim;
            rgb(
                12. + light * 370. + rim * 130.,
                12. + light * 138. + rim * 90. + edge * 58.,
                30. + light * 18. + rim * 44. + edge * 177.,
            )
        } else {
            let intensity =
                ((-0.125 * (radius - 160.)).exp() * 195. * (1. - (u + v) / 300.)).min(255.);
            ((intensity as u32) << 24) | 0xff8940
        };
        if (r > 1. || near) && (183.0..310.0).contains(&f) {
            let lines = 0.5 + 0.5 * (f * 1.71).sin();
            let boost = (1. - (f - 212.).abs() / 34.).clamp(0., 1.);
            let t = if (239.0..246.0).contains(&f) {
                0.02
            } else if (257.0..260.0).contains(&f) || (301.0..303.0).contains(&f) {
                1.
            } else {
                (lines * 0.32 + grain * 0.18 + boost * 0.66) * (1. - (f - 210.).abs() / 115.)
            };
            let glow = if u < 0. { 1. } else { 0.8 };
            let paint = rgb(255., (136. + 89. * boost) * glow, 84. + boost * 57.);
            color = if r <= 1. {
                crate::draw::mix(color, paint, (t * 230.) as u32) | 0xff000000
            } else {
                ((t * 230.) as u32).min(255) << 24 | (paint & 0xffffff)
            }
        }
        *p = color;
    }
    Ok(im)
}
pub fn eclipse() -> Result<Image> {
    let mut im = sky()?;
    let disk = planet()?;
    for (i, p) in disk.pixels.iter().enumerate() {
        let k = (i / 640 + 25) * 960 + 335 + i % 640;
        if i % 640 + 335 < 960 && p >> 24 > 0 {
            im.data()[k] = 0xff000000 | crate::draw::mix(im.pixels[k], *p, *p >> 24)
        }
    }
    Ok(im)
}
