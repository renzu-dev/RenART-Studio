//! Generate the same original long-exposure ribbon for the launcher and editor.
use renart_core::{Image, Result};
pub fn shutter() -> Result<Image> {
    let mut im = Image::new(1152, 648, 0xff090911)?;
    let mut light = vec![[0f32; 3]; 1152 * 648];
    for band in 0..3 {
        for i in 0..1152 {
            let u = i as f32 / 1152.;
            let x = (u - 0.64) * 6.;
            let f = band as f32;
            let a = (x * 1.35 + f * 1.81).sin();
            let b = (x * 1.65 + f * 1.28).cos();
            let base = 327. + a * 143. + x * 28.;
            for j in 0..315 {
                let t = j as f32 / 315.;
                let z = (t * 3.6 + x + f * 2.).sin();
                let y = base + (t - 0.5) * (300. * b + 60.) + 53. * z;
                let gain = (0.035
                    + 0.22 * (1. - t).powi(6)
                    + 0.49 * (69. * t + x * 0.32).cos().abs().powi(13)
                    + 1.6 * t.powi(70))
                    * (0.55 + 0.45 * z.abs())
                    * u;
                let c = [[0.65, 0.17, 1.55], [0.24, 0.35, 1.1], [1.36, 0.26, 0.64]][band];
                for k in 0..2 {
                    let v = y.floor() as i32 + k;
                    if (0..648).contains(&v) {
                        let p = &mut light[v as usize * 1152 + i];
                        for l in 0..3 {
                            p[l] += gain * c[l] * (1. - (v as f32 - y).abs())
                        }
                    }
                }
            }
        }
    }
    for (i, (p, rgb)) in im.data().iter_mut().zip(light).enumerate() {
        let x = (i % 1152) as f32 / 1152.;
        let y = (i / 1152) as f32 / 648.;
        let bloom = (1. - ((x - 0.74).powi(2) * 1.7 + (y - 0.48).powi(2)))
            .max(0.)
            .powi(6);
        let mut px = 0xff000000;
        for k in 0..3 {
            let l = rgb[k] + bloom * [0.083, 0.029, 0.21][k] + if k == 2 { 0.039 } else { 0.019 };
            px |= ((255. * (1. - (-l).exp())) as u32) << (16 - 8 * k)
        }
        *p = px
    }
    Ok(im)
}
