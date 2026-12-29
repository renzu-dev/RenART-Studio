//! The splash is a stack of antialiased, phase-shifted waveforms.
use crate::draw::mix;
use renart_core::{Image, Result};
pub fn cover() -> Result<Image> {
    let w = 1280;
    let h = 660;
    let mut im = Image::new(w, h, 0)?;
    let pixels = im.data();
    for (n, p) in pixels.iter_mut().enumerate() {
        let u = (n % w as usize) as f32 / w as f32;
        let v = (n / w as usize) as f32 / h as f32;
        let d = ((u - 0.635).powi(2) * 3.76 + (v - 0.425).powi(2)).sqrt();
        let glow = (-3.8 * d).exp();
        let a = mix(0x061019, 0x137776, (glow * 260.) as u32);
        let b = mix(a, 0xeaff87, ((0.35 - d) * 450.).max(0.) as u32);
        let sun = mix(0xfbfcb0, 0x88f568, ((v - 0.18) * 630.) as u32);
        *p = 0xff000000 | mix(b, sun, ((0.199 - d) * 660. * 255.) as u32);
    }
    for i in 0..124 {
        let z = i as f32 / 123.;
        for x in 0..w as usize {
            let u = x as f32 / w as f32;
            let crest = |c: f32, k: f32| (-((u - c) * k).powi(2)).exp();
            let a = (14. * u - 3.8 * z).sin();
            let b = (26. * u + z * 4.3).sin();
            let y = (0.445 + 0.48 * z + 0.086 * a + 0.034 * b
                - 0.25 * crest(0.27 + 0.19 * z, 11.)
                - 0.23 * crest(0.81 + 0.09 * z, 9.)
                + 0.048 * (u * 46. - z * 8.).cos())
                * h as f32;
            let c = mix(
                0x22e7de,
                0xe2ff76,
                ((0.5 + 0.5 * (10. * u - 4. * z).cos()) * 255.) as u32,
            );
            let tint = mix(c, 0x1475ef, (z * z * 233.) as u32);
            for j in 0..12 {
                let row = y as usize + j;
                if row >= h as usize {
                    break;
                }
                let p = &mut pixels[row * w as usize + x];
                let f = (1.12 - (j as f32 - y.fract()).abs()).clamp(0., 1.);
                let bg = mix(*p, 0x06101d, if i == 0 { 190 } else { 70 });
                *p = 0xff000000 | mix(bg, tint, (f * (162. + 80. * a.abs())) as u32);
            }
        }
    }
    Ok(im)
}
