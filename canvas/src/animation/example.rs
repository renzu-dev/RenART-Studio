use crate::{art, draw};
use renart_core::{
    motion::{Key, Motion},
    Content, Image, Layer, Result, Type,
};
pub fn text(t: &str, size: u32, color: u32, face: u8) -> Result<Layer> {
    let im = draw::text_image(&Type {
        text: t.into(),
        size,
        face,
        color,
        shadow: false,
        outline: 0,
    })?;
    Ok(Layer::new(t, Content::Raster(im)))
}
pub fn orbit() -> Result<Motion> {
    let mut m = Motion::new(960, 540)?;
    let mut sky = Layer::new("Star field", Content::Raster(art::sky()?));
    sky.locked = true;
    m.add(sky)?;
    m.add(Layer::new("Gas giant", Content::Raster(art::planet()?)).at(335, 25))?;
    for (f, sc, r) in [(0, 96, -5), (48, 103, 4), (95, 96, -5)] {
        m.set(
            1,
            Key {
                frame: f,
                values: [0, 0, sc, r, 100],
                ease: 1,
            },
        )?
    }
    let mut moon = Image::new(82, 82, 0)?;
    for (i, p) in moon.data().iter_mut().enumerate() {
        let (x, y) = ((i % 82) as f32 - 41., (i / 82) as f32 - 41.);
        let d = x.hypot(y);
        let c = ((1. - d / 23.).max(0.).sqrt() + (-x - y) / 34.).clamp(0., 1.);
        *p = if d < 22. {
            art::rgb(12. + 183. * c, 19. + 206. * c, 36. + 214. * c)
        } else {
            ((115. * ((22. - d) / 5.).exp()) as u32) << 24 | 0x77ccee
        }
    }
    m.add(Layer::new("Ice moon", Content::Raster(moon)).at(614, 229))?;
    for n in 0..=16 {
        let angle = std::f32::consts::TAU * (n as f32 / 16. + 0.43);
        let (u, v) = (266. * angle.cos(), 84. * angle.sin());
        m.set(
            2,
            Key {
                frame: (95 * n + 8) / 16,
                values: [
                    (u * 0.932 + v * 0.362) as i16,
                    (-u * 0.362 + v * 0.932) as i16,
                    (87. + v * 0.45) as i16,
                    0,
                    if v < 0. && u.abs() < 160. { 0 } else { 100 },
                ],
                ease: 0,
            },
        )?
    }
    m.add(text("ORBIT", 124, 0xfffcf7ed, 0)?.at(68, 183))?;
    m.add(text("S O L A R    S T U D Y    /    0 1", 17, 0xffffb35a, 2)?.at(71, 153))?;
    m.doc.layers[4].name = "Solar study".into();
    for i in [3, 4] {
        for (f, x, alpha) in [
            (0, -46, 0),
            (16 + (i as i32 - 3) * 6, 0, 100),
            (75, 0, 100),
            (95, 23, 0),
        ] {
            m.set(
                i,
                Key {
                    frame: f,
                    values: [x, 0, 100, 0, alpha],
                    ease: 1,
                },
            )?
        }
    }
    m.doc.active = 3;
    Ok(m)
}
