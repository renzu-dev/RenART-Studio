use super::*;
use std::f32::consts::{PI, TAU};

pub const SHAPES: [&str; 7] = [
    "Cube", "Sphere", "Cylinder", "Cone", "Torus", "Plane", "Panel",
];

pub fn primitive(index: usize) -> Object {
    let mesh = match index {
        1 => lathe(
            &(0..=20)
                .map(|i| {
                    let a = PI * (i as f32 / 20. - 0.5);
                    (a.cos().max(0.), a.sin())
                })
                .collect::<Vec<_>>(),
            36,
        ),
        2 => lathe(&[(0., -1.), (1., -1.), (1., 1.), (0., 1.)], 36),
        3 => lathe(&[(0., -1.), (1., -1.), (0., 1.)], 36),
        4 => lathe(
            &(0..=16)
                .map(|i| {
                    let a = TAU * i as f32 / 16.;
                    (0.76 + 0.24 * a.cos(), 0.24 * a.sin())
                })
                .collect::<Vec<_>>(),
            40,
        ),
        5 => Mesh {
            points: vec![
                V(-1., 0., 1.),
                V(1., 0., 1.),
                V(1., 0., -1.),
                V(-1., 0., -1.),
            ],
            faces: vec![Face::new([0, 1, 2, 3])],
        },
        6 => rounded(2., 1.4, 0.45, 0.15),
        _ => Mesh {
            points: vec![
                V(-1., -1., 1.),
                V(1., -1., 1.),
                V(1., 1., 1.),
                V(-1., 1., 1.),
                V(-1., -1., -1.),
                V(1., -1., -1.),
                V(1., 1., -1.),
                V(-1., 1., -1.),
            ],
            faces: [
                [0, 1, 2, 3],
                [5, 4, 7, 6],
                [3, 2, 6, 7],
                [4, 5, 1, 0],
                [1, 5, 6, 2],
                [4, 0, 3, 7],
            ]
            .map(Face::new)
            .into(),
        },
    };
    let mut o = Object::new(SHAPES.get(index).unwrap_or(&"Cube"), mesh);
    o.smooth = matches!(index, 1..=4 | 6);
    o
}

pub(super) fn lathe(profile: &[(f32, f32)], steps: usize) -> Mesh {
    let mut m = Mesh::default();
    let mut rings = vec![];
    for (j, &(r, y)) in profile.iter().enumerate() {
        if j > 0
            && j + 1 == profile.len()
            && (r - profile[0].0).abs() < 1e-6
            && (y - profile[0].1).abs() < 1e-6
        {
            rings.push(0);
            continue;
        }
        rings.push(m.points.len());
        for i in 0..if r < 1e-6 { 1 } else { steps } {
            let (s, c) = (TAU * i as f32 / steps as f32).sin_cos();
            m.points.push(V(c * r, y, s * r));
        }
    }
    for j in 0..profile.len() - 1 {
        let at = |j: usize, i: usize| rings[j] + if profile[j].0 < 1e-6 { 0 } else { i % steps };
        for i in 0..steps {
            let a = at(j, i);
            let b = at(j + 1, i);
            let c = at(j + 1, i + 1);
            let d = at(j, i + 1);
            let uv = |i, j| {
                [
                    1. - i as f32 / steps as f32,
                    1. - j as f32 / (profile.len() - 1) as f32,
                ]
            };
            let mut f = Face::new([a, b, c, d]);
            f.uv = [uv(i, j), uv(i, j + 1), uv(i + 1, j + 1), uv(i + 1, j)];
            if a == d {
                f.ids[3] = c
            }
            if b == c {
                f.ids[2] = d;
                f.uv[2] = f.uv[3]
            }
            m.faces.push(f);
        }
    }
    m
}

// Rounded XY rectangle with a machined bevel at each end.
pub(super) fn rounded(w: f32, h: f32, depth: f32, r: f32) -> Mesh {
    let mut m = Mesh::default();
    let b = (r * 0.55).min(depth * 0.24);
    let z = depth * 0.5;
    const N: usize = 28;
    for (j, (z, cut)) in [
        (-z, b),
        (-z + b * 0.27, b * 0.27),
        (-z + b, 0.),
        (z - b, 0.),
        (z - b * 0.27, b * 0.27),
        (z, b),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..N {
            let q = i / 7;
            let a = (q as f32 + (i % 7) as f32 / 6.) * PI * 0.5;
            let x = (w * 0.5 - r) * if q == 0 || q == 3 { 1. } else { -1. };
            let y = (h * 0.5 - r) * if q < 2 { 1. } else { -1. };
            m.points
                .push(V(x + a.cos() * (r - cut), y + a.sin() * (r - cut), z));
            if j > 0 {
                let a = (j - 1) * N + i;
                let b = (j - 1) * N + (i + 1) % N;
                m.faces.push(Face::new([a, b, b + N, a + N]));
            }
        }
    }
    for j in [0, 5] {
        let c = m.points.len();
        m.points.push(V(0., 0., m.points[j * N].2));
        for i in 0..N {
            let a = j * N + i;
            let b = j * N + (i + 1) % N;
            let mut f = if j == 0 {
                Face::tri(c, b, a)
            } else {
                Face::tri(c, a, b)
            };
            f.uv = f.ids.map(|k| {
                let p = m.points[k];
                [0.5 + p.0 / w, 0.5 - p.1 / h]
            });
            m.faces.push(f);
        }
    }
    m
}
