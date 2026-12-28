//! Original toolbar geometry in a 24-unit design grid. Antialias once and
//! cache coverage, then tint each glyph for the current tool and hover state.
use crate::{
    draw::{mix, Surface},
    editor::{Action as A, Tool},
    panel::TOOLS,
    win::*,
};
use std::sync::OnceLock;
const SCALE: usize = 6;
const N: usize = 24 * SCALE;
type Pt = (f32, f32);
type Dot = (i32, i32);
type Tile = [u8; 576];
struct Ink(Vec<u8>);
impl Ink {
    fn mark(&mut self, a: Pt, b: Pt, thickness: f32, alpha: u8) {
        let (vx, vy) = (b.0 - a.0, b.1 - a.1);
        let d = (vx * vx + vy * vy).max(0.00001);
        let r = thickness / 2.;
        let bounds = |x: f32, y: f32| {
            ((x.min(y) - r) * SCALE as f32) as usize
                ..(((x.max(y) + r) * SCALE as f32).ceil() as usize).min(N)
        };
        for y in bounds(a.1, b.1) {
            for x in bounds(a.0, b.0) {
                let (dx, dy) = (
                    (x as f32 + 0.5) / SCALE as f32 - a.0,
                    (y as f32 + 0.5) / SCALE as f32 - a.1,
                );
                let t = ((dx * vx + dy * vy) / d).clamp(0., 1.);
                if (dx - t * vx).powi(2) + (dy - t * vy).powi(2) <= r * r {
                    self.0[y * N + x] = alpha
                }
            }
        }
    }
    fn stroke(&mut self, p: &[Dot], w: f32) {
        for ab in p.windows(2) {
            self.mark(point(ab[0]), point(ab[1]), w, 255)
        }
    }
    fn path(&mut self, p: &[Dot]) {
        self.stroke(p, 1.8)
    }
    fn curve(&mut self, a: Dot, b: Dot, c: Dot, d: Dot) {
        let (a, b, c, d) = (point(a), point(b), point(c), point(d));
        let mut last = a;
        for i in 1..=20 {
            let t = i as f32 / 20.;
            let u = 1. - t;
            let eval = |a, b, c, d| {
                u * u * u * a + 3. * u * u * t * b + 3. * u * t * t * c + t * t * t * d
            };
            let next = (eval(a.0, b.0, c.0, d.0), eval(a.1, b.1, c.1, d.1));
            self.mark(last, next, 1.8, 255);
            last = next;
        }
    }
    fn disc(&mut self, p: Dot, diam: f32, a: u8) {
        self.mark(point(p), point(p), diam, a)
    }
    fn oval(&mut self, at: Dot, rx: f32, ry: f32, dash: bool) {
        let pos = |i: i32| {
            let t = i as f32 * std::f32::consts::TAU / 120.;
            (at.0 as f32 + rx * t.cos(), at.1 as f32 + ry * t.sin())
        };
        for k in 0..120 {
            if !dash || k % 10 < 5 {
                self.mark(pos(k), pos(k + 1), if dash { 1.55 } else { 1.8 }, 255)
            }
        }
    }
    fn fill(&mut self, p: &[Dot], v: u8) {
        for y in 0..N {
            let sy = (y as f32 + 0.5) / SCALE as f32;
            let mut cuts = Vec::new();
            for (&a, &b) in p.iter().zip(p.iter().cycle().skip(1)) {
                let (a, b) = (point(a), point(b));
                if (a.1 > sy) != (b.1 > sy) {
                    let u = a.0 + (sy - a.1) * (b.0 - a.0) / (b.1 - a.1);
                    cuts.push(((u * SCALE as f32).round() as usize).min(N));
                }
            }
            cuts.sort_unstable();
            for [a, b] in cuts.as_chunks::<2>().0 {
                self.0[y * N + a..y * N + b].fill(v)
            }
        }
    }
    fn finish(self) -> Tile {
        std::array::from_fn(|i| {
            let (x, y) = (i % 24 * SCALE, i / 24 * SCALE);
            let mut sum = 0;
            for v in y..y + SCALE {
                for u in x..x + SCALE {
                    sum += self.0[v * N + u] as usize
                }
            }
            (sum / (SCALE * SCALE)) as u8
        })
    }
}
fn point((x, y): Dot) -> Pt {
    (x as f32, y as f32)
}
fn render(a: A) -> Tile {
    use Tool::*;
    let mut g = Ink(vec![0; N * N]);
    match a {
        A::Tool(Move) => {
            for (x, y) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                let p = (12 + 9 * x, 12 + 9 * y);
                g.path(&[(12, 12), p]);
                g.fill(
                    &[
                        (p.0 + x, p.1 + y),
                        (12 + 5 * x - 4 * y, 12 + 5 * y + 4 * x),
                        (12 + 5 * x + 4 * y, 12 + 5 * y - 4 * x),
                    ],
                    255,
                );
            }
        }
        A::Tool(Crop) => {
            g.stroke(&[(6, 2), (6, 18), (22, 18)], 2.3);
            g.stroke(&[(2, 6), (18, 6), (18, 22)], 2.3);
            g.stroke(&[(9, 15), (21, 3)], 1.3)
        }
        A::Tool(Marquee) => {
            for y in [5, 19] {
                for x in [3, 8, 13, 18] {
                    g.stroke(&[(x, y), (x + 3, y)], 1.6)
                }
            }
            for x in [3, 21] {
                for y in [5, 11, 17] {
                    g.stroke(&[(x, y), (x, y + 2)], 1.6)
                }
            }
        }
        A::Tool(OvalSelect) => g.oval((12, 12), 9., 7., true),
        A::Tool(Lasso) => {
            g.curve((7, 15), (0, 14), (0, 6), (10, 4));
            g.curve((10, 4), (24, 1), (26, 14), (11, 15));
            g.oval((9, 15), 2.5, 2., false);
            g.curve((8, 17), (9, 19), (14, 18), (13, 22))
        }
        A::Tool(Wand) => {
            g.fill(&[(2, 19), (13, 8), (16, 11), (5, 22)], 255);
            g.stroke(&[(11, 12), (12, 13)], 1.3);
            g.mark((10., 12.), (12., 14.), 1.3, 0);
            for (x, y, r) in [(17, 5, 4), (7, 6, 3), (19, 15, 3)] {
                g.fill(
                    &[
                        (x, y - r),
                        (x + 1, y - 1),
                        (x + r, y),
                        (x + 1, y + 1),
                        (x, y + r),
                        (x - 1, y + 1),
                        (x - r, y),
                        (x - 1, y - 1),
                    ],
                    255,
                )
            }
        }
        A::Tool(Dropper) => {
            g.path(&[
                (11, 9),
                (4, 16),
                (4, 18),
                (3, 21),
                (6, 20),
                (8, 20),
                (15, 13),
            ]);
            g.stroke(&[(10, 7), (17, 14)], 2.3);
            g.stroke(&[(15, 9), (20, 4)], 5.5);
            g.stroke(&[(6, 18), (8, 16)], 1.7)
        }
        A::Tool(Bucket) => {
            g.path(&[(2, 12), (11, 3), (20, 12), (11, 21), (2, 12)]);
            g.fill(&[(2, 12), (20, 12), (11, 21)], 255);
            g.path(&[(5, 2), (12, 9)]);
            g.disc((12, 9), 2.8, 255);
            g.disc((20, 19), 4.5, 255);
            g.fill(&[(18, 19), (20, 15), (22, 19)], 255)
        }
        A::Tool(Brush) => {
            g.curve((8, 13), (11, 9), (19, 0), (21, 3));
            g.curve((21, 3), (24, 5), (13, 14), (11, 16));
            g.curve((8, 13), (4, 13), (6, 18), (2, 20));
            g.curve((2, 20), (7, 22), (11, 20), (11, 16));
            g.path(&[(8, 13), (11, 16)]);
            g.fill(&[(11, 10), (19, 3), (21, 3), (21, 5), (14, 13)], 255)
        }
        A::Tool(Pencil) => {
            g.path(&[
                (3, 21),
                (5, 15),
                (17, 3),
                (19, 3),
                (21, 5),
                (21, 7),
                (9, 19),
                (3, 21),
            ]);
            g.path(&[(5, 15), (9, 19)]);
            g.stroke(&[(15, 6), (18, 9)], 2.);
            g.fill(&[(3, 21), (4, 18), (6, 20)], 255)
        }
        A::Tool(Erase) => {
            g.path(&[(3, 14), (14, 3), (21, 10), (11, 20), (9, 20), (3, 14)]);
            g.fill(&[(9, 8), (14, 3), (21, 10), (16, 15)], 255);
            g.path(&[(8, 20), (21, 20)])
        }
        A::Tool(Clone) => {
            g.curve((10, 12), (10, 9), (5, 3), (12, 3));
            g.curve((12, 3), (19, 3), (14, 9), (14, 12));
            g.path(&[(10, 12), (5, 13), (4, 17), (20, 17), (19, 13), (14, 12)]);
            g.stroke(&[(5, 21), (19, 21)], 2.)
        }
        A::Tool(Blur) => {
            g.curve((12, 2), (9, 7), (5, 11), (5, 15));
            g.curve((5, 15), (5, 23), (19, 23), (19, 15));
            g.curve((19, 15), (19, 11), (15, 7), (12, 2));
            g.curve((8, 14), (8, 15), (8, 17), (11, 18))
        }
        A::Tool(Sharpen) => {
            g.path(&[(12, 3), (21, 20), (3, 20), (12, 3)]);
            g.fill(&[(12, 3), (12, 20), (21, 20)], 255)
        }
        A::Tool(Dodge) => {
            g.disc((15, 9), 13., 255);
            g.stroke(&[(3, 21), (11, 13)], 3.)
        }
        A::Tool(Burn) => {
            g.curve((12, 2), (13, 9), (5, 9), (5, 15));
            g.curve((5, 15), (5, 23), (19, 23), (19, 15));
            g.curve((19, 15), (19, 10), (17, 6), (12, 2));
            g.fill(
                &[(8, 20), (9, 15), (12, 11), (16, 17), (15, 20), (12, 21)],
                255,
            )
        }
        A::Tool(Sponge) => {
            g.curve((4, 10), (1, 16), (5, 20), (11, 19));
            g.curve((11, 19), (22, 19), (24, 14), (18, 8));
            g.curve((18, 8), (12, 1), (8, 4), (4, 10));
            for p in [(11, 9), (8, 14), (16, 13)] {
                g.disc(p, 2.6, 255)
            }
        }
        A::Tool(Gradient | Radial) => {
            for y in 0..N {
                for x in 0..N {
                    let (u, v) = (x as f32 / SCALE as f32 - 12., y as f32 / SCALE as f32 - 12.);
                    let d = if a == A::Tool(Radial) {
                        (u * u + v * v).sqrt() / 9.
                    } else if v.abs() <= 7. {
                        (9. - u) / 18.
                    } else {
                        2.
                    };
                    if (0.0..=1.).contains(&d) {
                        g.0[y * N + x] = (255. - d * 220.) as u8
                    }
                }
            }
            if a == A::Tool(Radial) {
                g.oval((12, 12), 9., 9., false)
            } else {
                g.path(&[(3, 5), (21, 5), (21, 19), (3, 19), (3, 5)])
            }
        }
        A::Type => {
            g.stroke(&[(4, 8), (4, 5), (20, 5), (20, 8)], 2.1);
            g.stroke(&[(12, 5), (12, 20)], 2.8);
            g.path(&[(9, 20), (15, 20)])
        }
        A::Tool(Rectangle) => g.path(&[(3, 5), (21, 5), (21, 19), (3, 19), (3, 5)]),
        A::Tool(Ellipse) => g.oval((12, 12), 9., 7.5, false),
        A::Tool(Triangle) => g.path(&[(12, 4), (22, 20), (2, 20), (12, 4)]),
        A::Tool(Line) => g.stroke(&[(4, 20), (20, 4)], 2.2),
        A::Tool(Pan) => {
            g.curve((4, 14), (1, 11), (4, 8), (8, 13));
            g.path(&[(8, 13), (7, 6)]);
            g.curve((7, 6), (7, 3), (10, 3), (10, 6));
            g.path(&[(10, 6), (11, 10), (11, 4)]);
            g.curve((11, 4), (11, 1), (14, 1), (14, 4));
            g.path(&[(14, 4), (14, 10), (15, 6)]);
            g.curve((15, 6), (15, 3), (18, 3), (18, 6));
            g.path(&[(18, 6), (18, 11), (19, 9)]);
            g.curve((19, 9), (20, 6), (22, 7), (21, 12));
            g.curve((21, 12), (20, 16), (20, 21), (16, 21));
            g.path(&[(16, 21), (10, 21), (4, 14)])
        }
        A::Tool(Zoom) => {
            g.oval((10, 10), 7., 7., false);
            g.stroke(&[(15, 15), (21, 21)], 2.6)
        }
        A::Picture => {
            g.path(&[(3, 5), (21, 5), (21, 19), (3, 19), (3, 5)]);
            g.disc((8, 10), 3., 255);
            g.path(&[(4, 18), (9, 14), (12, 16), (16, 11), (21, 16)])
        }
        _ => {
            g.path(&[(4, 4), (20, 4), (20, 20), (4, 20), (4, 4)]);
            g.path(&[(8, 12), (16, 12)]);
            g.path(&[(12, 8), (12, 16)])
        }
    }
    g.finish()
}
pub fn draw(s: &Surface, r: R, i: usize, c: u32) {
    static ATLAS: OnceLock<Vec<Tile>> = OnceLock::new();
    let glyph = &ATLAS.get_or_init(|| TOOLS.iter().copied().map(render).collect())[i];
    let box_ = rect((r.l + r.r) / 2 - 12, (r.t + r.b) / 2 - 12, 24, 24);
    s.shade(box_, |x, y, old| {
        mix(old, c, glyph[(y * 24 + x) as usize] as u32)
    });
}
