use super::{
    geometry::{lathe, rounded},
    *,
};
const INK: u32 = 0x20222a;
const SILVER: u32 = 0xd5d6db;
const GOLD: u32 = 0xffb517;
const GLASS: u32 = 0x073855;
const RED: u32 = 0xff5020;
fn make(name: &str, m: Mesh, pos: V, color: u32) -> Object {
    let mut o = Object::new(name, m);
    o.color = color;
    o.pos = pos;
    o.smooth = true;
    (o.metal, o.rough) = match color {
        GLASS => (0.32, 0.06),
        INK => (0.26, 0.37),
        GOLD => (0.15, 0.39),
        SILVER => (0.79, 0.27),
        _ => (0.4, 0.3),
    };
    o
}
fn panel(name: &str, pos: V, d: V, r: f32, color: u32) -> Object {
    make(name, rounded(d.0, d.1, d.2, r), pos, color)
}
fn dial(name: &str, pos: V, r: f32, h: f32, color: u32) -> Object {
    let b = (r * 0.08).min(h * 0.22);
    let y = h * 0.5;
    let mut o = make(
        name,
        lathe(
            &[
                (0., -y),
                (r - b, -y),
                (r, -y + b),
                (r, y - b),
                (r - b, y),
                (0., y),
            ],
            if r > 0.6 { 80 } else { 36 },
        ),
        pos,
        color,
    );
    o.smooth = false;
    o
}
fn lens(name: &str, pos: V, r: f32, h: f32, color: u32) -> Object {
    let mut o = dial(name, pos, r, h, color);
    o.rotation.0 = 90.;
    o
}
pub fn solstice() -> Scene {
    let mut s = Scene {
        camera: Camera {
            target: V(0.08, 0.12, 0.38),
            yaw: -25.,
            pitch: 16.,
            distance: 9.45,
            fov: 29.,
            ortho: false,
        },
        floor_y: -1.23,
        background: 0x334159,
        ambient: 0.47,
        power: 1.6,
        ..Scene::default()
    };
    s.objects = vec![
        panel("Saffron enamel", ZERO, V(4.1, 2.25, 1.28), 0.24, GOLD),
        panel(
            "Bottom plate",
            V(0., -1.115, 0.),
            V(4.09, 0.23, 1.27),
            0.11,
            INK,
        ),
        panel(
            "Top plate",
            V(0., 0.87, 0.),
            V(4.12, 0.68, 1.31),
            0.14,
            SILVER,
        ),
        panel("Trim", V(0., 0.53, 0.), V(4.1, 0.06, 1.29), 0.028, INK),
        panel(
            "Leather grip",
            V(-1.65, -0.19, 0.63),
            V(0.56, 1.52, 0.32),
            0.17,
            INK,
        ),
        panel(
            "Finder bezel",
            V(1.34, 0.886, 0.66),
            V(0.92, 0.49, 0.1),
            0.093,
            INK,
        ),
        panel(
            "Finder",
            V(1.34, 0.886, 0.723),
            V(0.69, 0.34, 0.05),
            0.059,
            GLASS,
        ),
        panel(
            "Range window",
            V(1.23, 0.9, 0.752),
            V(0.3, 0.21, 0.026),
            0.039,
            0x326085,
        ),
        panel(
            "Flash shoe",
            V(0.16, 1.24, 0.),
            V(0.71, 0.11, 0.6),
            0.038,
            INK,
        ),
        dial("Advance dial", V(1.47, 1.285, 0.), 0.39, 0.17, INK),
        dial("Advance cap", V(1.47, 1.382, 0.), 0.32, 0.05, SILVER),
        dial("Shutter mount", V(-1.44, 1.29, 0.03), 0.33, 0.2, INK),
        dial("Shutter release", V(-1.44, 1.413, 0.03), 0.245, 0.098, RED),
        dial("ISO wheel", V(-0.74, 1.28, 0.), 0.245, 0.19, SILVER),
        lens("Timer", V(-0.997, 0.265, 0.667), 0.117, 0.13, SILVER),
        lens("Timer light", V(-0.997, 0.265, 0.742), 0.077, 0.034, RED),
        lens("Focus assist", V(0.61, 0.885, 0.663), 0.14, 0.08, INK),
        lens("Focus glass", V(0.61, 0.885, 0.708), 0.097, 0.028, GLASS),
    ];
    for (name, z, r, d, color) in [
        ("Bayonet", 0.7, 1.085, 0.28, INK),
        ("Mount", 0.858, 1.03, 0.096, SILVER),
        ("Lens barrel", 1.015, 0.993, 0.27, INK),
        ("Copper ring", 1.163, 0.954, 0.055, RED),
        ("Focus ring", 1.315, 0.986, 0.254, 0x333842),
        ("Filter rim", 1.455, 0.952, 0.072, SILVER),
        ("Name ring", 1.51, 0.92, 0.08, INK),
        ("Inner rim", 1.552, 0.754, 0.021, 0x626574),
        ("Aperture", 1.566, 0.717, 0.062, 0x090f17),
        ("Glass seal", 1.594, 0.609, 0.035, 0x285275),
    ] {
        s.objects.push(lens(name, V(0.245, -0.052, z), r, d, color))
    }
    let mut glass = primitive(1);
    glass.name = "Optical glass".into();
    glass.pos = V(0.245, -0.052, 1.593);
    glass.rotation.0 = 90.;
    glass.scale = V(0.58, 0.24, 0.58);
    glass.color = GLASS;
    glass.rough = 0.057;
    glass.metal = 0.51;
    // A dark central aperture and concentric bands in the optical coating.
    let depths: Vec<_> = glass.mesh.points.iter().map(|p| p.1).collect();
    for f in &mut glass.edit().faces {
        let depth = f.ids.iter().map(|&id| depths[id]).sum::<f32>() * 0.25;
        if depth > 0.87 {
            f.color = Some(0x050f22)
        } else if depth > 0.76 {
            f.color = Some(0x095071)
        }
    }
    s.objects.push(glass);
    for (x, y, r, c) in [
        (-0.18, 0.17, 0.072, 0x4f9bb5),
        (-0.04, 0.265, 0.023, 0x9ecedf),
        (0.22, -0.29, 0.037, 0x3261a1),
    ] {
        let mut o = primitive(1);
        o.pos = V(
            0.245 + x,
            y - 0.052,
            1.593 + 0.24 * f32::sqrt(1. - (x * x + y * y) / 0.3364),
        );
        o.scale = V(r, r * 0.68, 0.007);
        o.rotation = V(-y * 50., x * 50., 0.);
        o.color = c;
        o.name = "Coating".into();
        s.objects.push(o)
    }
    for i in 0..7 {
        s.objects.push(panel(
            "Meter grille",
            V(-1.59 + i as f32 * 0.107, 0.87, 0.663),
            V(0.06, 0.285, 0.023),
            0.027,
            INK,
        ))
    }
    for sign in [-1., 1.] {
        let mut stud = dial("Strap lug", V(sign * 2.11, 0.85, 0.), 0.128, 0.215, INK);
        stud.rotation.2 = 90.;
        s.objects.push(stud)
    }
    for i in 0..3 {
        s.objects.push(panel(
            "Grip ridge",
            V(-1.79 + 0.14 * i as f32, -0.19, 0.79),
            V(0.042, 1.17, 0.03),
            0.02,
            0x46464c,
        ))
    }
    // A single object for the engraved index marks.
    let mut marks = Mesh::default();
    for i in 0..48 {
        let a = i as f32 * 7.5;
        let major = i % 4 == 0;
        let p = V(0., 0.83, 0.).rotate(Z * a) + V(0.245, -0.052, 1.553);
        let b = marks.points.len();
        let size = if major { 0.042 } else { 0.019 };
        for v in [
            V(-0.009, -size, 0.),
            V(0.009, -size, 0.),
            V(0.009, size, 0.),
            V(-0.009, size, 0.),
        ] {
            marks.points.push(p + v.rotate(Z * a))
        }
        let mut f = Face::new([b, b + 1, b + 2, b + 3]);
        if i == 0 {
            f.color = Some(RED)
        }
        marks.faces.push(f)
    }
    s.objects.push(make("Index marks", marks, ZERO, SILVER));
    // Two engraved digits on the top plate.
    let mut logo = Mesh::default();
    for j in 0..2 {
        for (x, y, w, h) in [
            (0., 0.106, 0.136, 0.027),
            (0., 0., 0.136, 0.027),
            (0., -0.106, 0.136, 0.027),
            (if j == 0 { 0.054 } else { -0.054 }, 0.053, 0.028, 0.083),
            (0.054, -0.053, 0.028, 0.083),
        ] {
            let center = V(-0.75 + j as f32 * 0.172 + x, 0.9 + y, 0.659);
            let k = logo.points.len();
            for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                logo.points.push(center + V(w * a * 0.5, h * b * 0.5, 0.))
            }
            logo.faces.push(Face::new([k, k + 1, k + 2, k + 3]))
        }
    }
    s.objects.push(make("Series badge", logo, ZERO, INK));
    s
}
pub fn cover(w: u32, h: u32) -> Result<Image> {
    render(&solstice(), w, h, View::default(), Quality::Studio)
}
