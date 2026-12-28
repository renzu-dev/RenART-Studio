//! Display-referred RGB controls. All adjustments leave the source buffers intact.
use crate::Layer;

pub const LABELS: [&str; 9] = [
    "Temperature",
    "Tint",
    "Brightness",
    "Contrast",
    "Highlights",
    "Shadows",
    "Hue",
    "Saturation",
    "Vibrance",
];
impl Layer {
    pub fn adjustment(&self, index: usize) -> i16 {
        [
            self.grade[0],
            self.grade[1],
            self.tone[0],
            self.tone[1],
            self.grade[5],
            self.grade[4],
            self.grade[2],
            self.tone[2],
            self.grade[3],
        ][index]
    }
    pub fn adjust(&mut self, index: usize, value: i16) {
        let slot = match index {
            2 => &mut self.tone[0],
            3 => &mut self.tone[1],
            7 => &mut self.tone[2],
            0 => &mut self.grade[0],
            1 => &mut self.grade[1],
            4 => &mut self.grade[5],
            5 => &mut self.grade[4],
            6 => &mut self.grade[2],
            8 => &mut self.grade[3],
            _ => return,
        };
        *slot = value.clamp(-100, 100);
    }
    /// Balance the selected raw pixel. Values are relative RGB offsets rather than Kelvin.
    pub fn neutralize(&mut self, p: u32) {
        let [_, r, g, b] = p.to_be_bytes().map(i16::from);
        self.grade[0] = ((b - r) / 2).clamp(-100, 100);
        self.grade[1] = (g - (r + b) / 2).clamp(-100, 100);
    }
}
pub fn hsv(p: u32) -> [f32; 3] {
    let [_, r, g, b] = p.to_be_bytes().map(|v| v as f32 / 255.);
    let max = r.max(g).max(b);
    let delta = max - r.min(g).min(b);
    if delta == 0. {
        return [0., 0., max];
    }
    let sector = if max == r {
        (g - b) / delta
    } else if max == g {
        2. + (b - r) / delta
    } else {
        4. + (r - g) / delta
    };
    [sector.rem_euclid(6.) / 6., delta / max, max]
}
pub fn rgb([h, s, v]: [f32; 3]) -> u32 {
    let u = h.rem_euclid(1.) * 6.;
    let x = v * (1. - s);
    let a = v * (1. - s * u.fract());
    let b = v * (1. - s * (1. - u.fract()));
    let [r, g, b] = match u as i32 {
        0 => [v, b, x],
        1 => [a, v, x],
        2 => [x, v, b],
        3 => [x, a, v],
        4 => [b, x, v],
        _ => [v, x, a],
    }
    .map(|n| (255. * n).round() as u8);
    u32::from_be_bytes([255, r, g, b])
}
pub(crate) fn grade(c: u32, [temp, tint, hue, vib, dark, light]: [i16; 6]) -> u32 {
    let [alpha, r, g, b] = c.to_be_bytes().map(i32::from);
    let offset = i32::from(tint) / 3;
    let mut channels = [
        r + temp as i32 + offset,
        g - tint as i32 + offset,
        b - temp as i32 + offset,
    ];
    if dark != 0 || light != 0 || vib != 0 {
        let [r, g, b] = channels;
        let y = ((r * 54 + g * 183 + b * 19) >> 8).clamp(0, 255);
        let spread = (r.max(g).max(b) - r.min(g).min(b)).min(255);
        let vibrance = vib as i32 * (255 - spread);
        let lift = (dark as i32 * (255 - y).pow(2) + light as i32 * y * y) / 65025;
        for channel in &mut channels {
            *channel += (*channel - y) * vibrance / 25500 + lift
        }
    }
    let [r, g, b] = channels.map(|u| u.clamp(0, 255) as u8);
    let pixel = u32::from_be_bytes([alpha as u8, r, g, b]);
    if hue == 0 {
        return pixel;
    }
    let [h, s, v] = hsv(pixel);
    (pixel & 0xff000000) | (rgb([h + hue as f32 / 200., s, v]) & 0xffffff)
}
