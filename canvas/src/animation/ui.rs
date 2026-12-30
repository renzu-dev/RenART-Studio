use super::*;
use crate::draw::{mix, Surface};
const BG: u32 = 0x111216;
const PANEL: u32 = 0x1c1e23;
const RULE: u32 = 0x33363f;
const FG: u32 = 0xeff0f6;
const DIM: u32 = 0xaab0bd;
const ACC: u32 = 0xffb852;
fn label(s: &Surface, r: R, t: &str, col: u32) {
    s.label(r, t, col, 14, 450, 0)
}
fn center(s: &Surface, r: R, t: &str, col: u32) {
    s.label(r, t, col, 14, 500, 1)
}
fn head(s: &Surface, r: R, t: &str) {
    s.label(r, t, FG, 16, 600, 0)
}
fn fitted(r: R, w: i32, h: i32) -> R {
    let k = (r.w() as f64 / w as f64).min(r.h() as f64 / h as f64);
    let (a, b) = ((w as f64 * k) as i32, (h as f64 * k) as i32);
    rect(r.l + (r.w() - a) / 2, r.t + (r.h() - b) / 2, a, b)
}
fn logo(s: &Surface, img: &Image, r: R) {
    s.shade(r, |x, y, c| {
        let v = img.scaled(x as u32, y as u32, r.w() as u32, r.h() as u32);
        mix(c, v, v >> 24)
    })
}
const COLORS: [u32; 6] = [0xffaf4c, 0x58c2c3, 0x9b92f8, 0xe58095, 0x7ebb80, 0x659fe7];
fn diamond(s: &Surface, x: i32, y: i32, c: u32) {
    s.shade(rect(x - 6, y - 6, 13, 13), |i, j, bg| {
        let d = (i - 6).abs() + (j - 6).abs();
        mix(
            bg,
            c,
            if d < 6 {
                255
            } else if d == 6 {
                130
            } else {
                0
            },
        )
    })
}
impl App {
    pub fn status_error(&mut self, e: &str) {
        self.status = e.into();
        if e != "Export cancelled." {
            message(self.h, e, 0x30);
        }
    }
    fn button(&mut self, s: &Surface, r: R, t: &str, a: A, style: u8) {
        let hot = self.over == Some(a);
        let base = match style {
            1 => 0x2b2e35,
            2 => 0x483420,
            3 => 0xffb458,
            _ => 0,
        };
        if hot || base != 0 {
            let bg = if hot {
                if base == 0 {
                    0x31343c
                } else {
                    mix(base, 0xffffff, 28)
                }
            } else {
                base
            };
            s.rounded(r, bg, bg, 8)
        }
        let col = if style == 3 {
            0x120c20
        } else if style == 2 {
            ACC
        } else if style == 0 && !hot {
            0xc7cbd4
        } else {
            FG
        };
        if t.starts_with('\u{e000}')
            || t.chars()
                .next()
                .is_some_and(|c| ('\u{e001}'..='\u{f8ff}').contains(&c))
        {
            s.icon(r, t, col, 16)
        } else {
            s.label(r, t, col, 14, if style > 1 { 600 } else { 450 }, 1)
        }
        self.targets.push((r, a))
    }
    fn start(&mut self, s: &mut Surface) {
        let (w, h) = (s.w, s.h);
        let area = rect(0, 0, w, h);
        s.fill(area, 0x0a0a10);
        if self.splash {
            let r = fitted(area, 16, 9);
            s.blit(&self.cover, r, r);
            let x = w / 11;
            let y = h / 2;
            logo(s, &self.logo, rect(x, y - 126, 68, 68));
            s.label(rect(x, y - 48, 645, 88), "RenART Animation", FG, 62, 650, 0);
            s.label(
                rect(x + 3, y + 54, 415, 30),
                "Motion design     /     0.10.0",
                ACC,
                19,
                500,
                0,
            );
            label(
                s,
                rect(x + 3, h - 70, 440, 30),
                "Opening workspace    •    Click to skip",
                DIM,
            );
            return;
        }
        let ww = (w - 100).min(1160);
        let x = (w - ww) / 2;
        let y = ((h - 620) / 2).max(12);
        logo(s, &self.logo, rect(x, y, 36, 36));
        s.label(rect(x + 48, y, 345, 37), "RenART Animation", FG, 23, 600, 0);
        s.label(
            rect(w - x - 210, y, 210, 37),
            "Windows x64    /    0.10.0",
            DIM,
            14,
            400,
            2,
        );
        let hero = rect(x, y + 63, ww, 246);
        let sw = ww * 3 / 4;
        let sh = sw * 9 / 16;
        let r = rect(hero.r - sw, hero.t + (246 - sh) / 2, sw, sh);
        s.fill(hero, 0x14141b);
        s.blit(&self.cover, r, hero);
        s.shade(rect(r.l, hero.t, sw * 3 / 5, 246), |i, _, c| {
            mix(0x14141b, c, (i * 255 / (sw * 3 / 5)) as u32)
        });
        s.label(
            rect(x + 35, y + 94, 500, 55),
            "Start animating",
            FG,
            38,
            600,
            0,
        );
        s.label(
            rect(x + 37, y + 151, 480, 30),
            "Bring layers to life with keyframes and easing.",
            0xc4c4d4,
            16,
            450,
            0,
        );
        self.button(s, rect(x + 36, y + 216, 147, 41), "New project", New, 3);
        self.button(s, rect(x + 194, y + 216, 148, 41), "Open project…", Open, 1);
        self.button(s, rect(x + 355, y + 216, 151, 41), "Orbit example", Demo, 2);
        head(s, rect(x, y + 336, 200, 31), "Recent projects");
        self.button(
            s,
            rect(w - x - 145, y + 336, 145, 31),
            "Shortcuts    F1",
            Help,
            1,
        );
        if self.recent.is_empty() {
            let panel = rect(x, y + 386, ww, 116);
            s.rounded(panel, 0x17181f, 0x30313a, 12);
            s.label(
                rect(x + 24, panel.t + 20, ww - 45, 30),
                "Your saved timelines will appear here.",
                FG,
                17,
                550,
                0,
            );
            label(
                s,
                rect(x + 24, panel.t + 55, ww - 45, 30),
                "Drop a PSD, Canvas project, image or .ranim file here to get started.",
                DIM,
            )
        } else {
            for (i, p) in self
                .recent
                .iter()
                .take(((h - 65 - y - 376) / 49).max(1) as usize)
                .enumerate()
            {
                let row = rect(x, y + 377 + i as i32 * 49, ww, 47);
                s.fill(
                    row,
                    if self.over == Some(Recent(i)) {
                        0x403329
                    } else {
                        PANEL
                    },
                );
                s.icon(rect(x + 10, row.t, 42, 47), "\u{e8b2}", ACC, 17);
                head(s, rect(x + 65, row.t, ww / 3, 47), &files::name(p));
                label(
                    s,
                    rect(x + ww / 3 + 90, row.t, ww * 2 / 3 - 110, 47),
                    &p.display().to_string(),
                    DIM,
                );
                self.targets.push((row, Recent(i)))
            }
        }

        label(
            s,
            rect(x, h - 58, ww, 33),
            "Project files include artwork    /    Local rendering",
            DIM,
        );
    }
    pub fn paint(&mut self, s: &mut Surface) {
        self.targets.clear();
        let (w, h) = (s.w, s.h);
        s.fill(rect(0, 0, w, h), BG);
        if w < 952 || h < 600 {
            center(s, rect(0, 0, w, h), "Enlarge the window to edit.", FG);
            return;
        }
        if self.home || self.splash {
            self.start(s);
            return;
        }
        let left = (w / 6).clamp(210, 285);
        let right = (w / 5).clamp(242, 314);
        let bottom = (h * 68 / 100).max(408).min(h - 190);
        let mid = w - left - right;
        s.fill(rect(0, 0, w, 49), PANEL);
        logo(s, &self.logo, rect(14, 10, 29, 29));
        s.label(rect(54, 0, 170, 49), "RenART Animation", FG, 18, 620, 0);
        self.button(s, rect(226, 9, 32, 31), "\u{e80f}", Home, 0);
        self.button(s, rect(264, 9, 86, 31), "+  Import", Import, 1);
        let mut name = self
            .path
            .as_deref()
            .map(files::name)
            .unwrap_or_else(|| "Untitled composition".into());
        if self.dirty() {
            name.push_str("  •")
        }
        center(s, rect(360, 0, w - 670, 49), &name, DIM);
        for (n, (t, a)) in [("\u{e7a7}", Undo), ("\u{e7a6}", Redo), ("\u{e897}", Help)]
            .into_iter()
            .enumerate()
        {
            self.button(s, rect(w - 298 + n as i32 * 34, 9, 33, 31), t, a, 0)
        }
        self.button(s, rect(w - 187, 9, 72, 31), "Save", Save, 1);
        if self.exporting.is_some() {
            self.button(s, rect(w - 107, 9, 94, 31), "Cancel", Cancel, 2)
        } else {
            self.button(s, rect(w - 107, 9, 94, 31), "Export…", Export, 3)
        }
        let body = rect(left + 3, 52, mid - 6, bottom - 55);
        s.fill(body, 0x121418);
        s.fill(rect(body.l, 52, body.w(), 36), PANEL);
        let (cw, ch) = (self.edit.a.doc.w as i32, self.edit.a.doc.h as i32);
        self.button(
            s,
            rect(body.l + 8, 56, 139, 28),
            &format!("{cw} × {ch}   ▾"),
            Format,
            0,
        );
        self.button(
            s,
            rect(body.r - 177, 56, 96, 28),
            "Onion skin",
            Onion,
            if self.onion { 2 } else { 0 },
        );
        self.button(
            s,
            rect(body.r - 77, 56, 69, 28),
            "Path",
            PathView,
            if self.paths { 2 } else { 0 },
        );
        self.button(
            s,
            rect(body.r - 255, 56, 76, 28),
            "Handles",
            Handles,
            if self.handles { 2 } else { 0 },
        );
        let panel = fitted(rect(body.l + 16, 103, body.w() - 32, bottom - 166), cw, ch);
        self.stage = rect(panel.l, panel.t, panel.w().max(1), panel.h().max(1));
        s.frame(self.stage.inset(-1), 0x08090b);
        if let Some(im) = &self.monitor {
            s.blit(im, self.stage, self.stage);
            self.targets.push((self.stage, Stage));
            if self.paths && self.start.is_none() && !self.edit.a.tracks.is_empty() {
                self.path_overlay(s)
            }
            if self.handles && self.start.is_none() {
                self.draw_handles(s)
            }
        } else if self.edit.a.tracks.is_empty() {
            s.shade(self.stage, |x, y, _| {
                if (x / 12 + y / 12) % 2 == 0 {
                    0x23262c
                } else {
                    0x292c32
                }
            });
            let mx = (body.l + body.r) / 2;
            let my = (bottom + 40) / 2;
            center(
                s,
                rect(mx - 169, my - 40, 338, 27),
                "Add artwork to your composition",
                FG,
            );
            self.button(s, rect(mx - 84, my, 168, 34), "Import layers…", Import, 2)
        }
        let y = bottom - 40;
        s.fill(rect(body.l, y - 6, body.w(), 43), PANEL);
        let f = self.edit.f;
        let fps = self.edit.a.fps;
        label(
            s,
            rect(body.l + 10, y, 100, 30),
            &format!("{:02}:{:02}:{:02}", f / (fps * 60), f / fps % 60, f % fps),
            ACC,
        );
        for (j, (t, a)) in [
            ("\u{e892}", Jump(-1)),
            ("\u{e76b}", Step(-1)),
            (
                if self.start.is_some() {
                    "\u{e769}"
                } else {
                    "\u{e768}"
                },
                Play,
            ),
            ("\u{e76c}", Step(1)),
            ("\u{e893}", Jump(1)),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(
                s,
                rect(body.l + body.w() / 2 - 88 + 36 * j as i32, y, 32, 30),
                t,
                a,
                if a == Play { 2 } else { 0 },
            )
        }
        self.button(
            s,
            rect(body.r - 66, y, 56, 29),
            "Loop",
            Loop,
            if self.repeat { 2 } else { 0 },
        );
        self.rows = ((h - bottom - 96) / 28)
            .clamp(3, 12)
            .min((bottom - 210) / 34);
        self.scroll = self
            .scroll
            .min((self.edit.a.tracks.len() as i32 - self.rows).max(0));
        self.layers(s, left, bottom);
        self.inspector(s, w - right, right, bottom);
        self.timeline(s, left, bottom);
    }
    fn draw_handles(&mut self, s: &Surface) {
        let a = &self.edit.a;
        let Some(l) = a.doc.current().filter(|l| l.visible && !l.locked) else {
            return;
        };
        let i = self.active();
        let [_, _, scale, angle, _] = a.pose(i, self.edit.f);
        let r = self.stage;
        let sx = r.w() as f32 / a.doc.w as f32;
        let sy = r.h() as f32 / a.doc.h as f32;
        let (x, y) = a.center(i, self.edit.f);
        let (cx, cy) = (r.l as f32 + x * sx, r.t as f32 + y * sy);
        let (sin, cos) = angle.to_radians().sin_cos();
        let w = l.w as f32 * scale / 200.;
        let h = l.h as f32 * scale / 200.;
        let project = |x: f32, y: f32| {
            (
                (cx + (x * cos - y * sin) * sx).round() as i32,
                (cy + (x * sin + y * cos) * sy).round() as i32,
            )
        };
        let corners = [
            project(-w, -h),
            project(w, -h),
            project(w, h),
            project(-w, h),
        ];
        let inside = |p: (i32, i32)| r.inset(-5).has(p.0, p.1);
        for n in 0..4 {
            let (a, b) = (corners[n], corners[(n + 1) % 4]);
            if inside(a) && inside(b) {
                s.line(a, b, ACC, 1)
            }
        }
        let top = project(0., -h);
        let rot = project(0., -h - 22. / sy);
        if inside(rot) && inside(top) {
            s.line(top, rot, ACC, 1);
            s.ring(
                rot.0,
                rot.1,
                6,
                if self.over == Some(Rotate) { FG } else { ACC },
            );
            self.targets
                .push((rect(rot.0 - 8, rot.1 - 8, 17, 17), Rotate))
        }
        if w * sx > 6. && h * sy > 6. {
            for (x, y) in corners.into_iter().filter(|p| inside(*p)) {
                s.fill(rect(x - 4, y - 4, 9, 9), BG);
                s.frame(
                    rect(x - 4, y - 4, 9, 9),
                    if self.over == Some(Scale) { FG } else { ACC },
                );
                self.targets.push((rect(x - 6, y - 6, 13, 13), Scale))
            }
        }
    }
    fn path_overlay(&self, s: &Surface) {
        let a = &self.edit.a;
        let i = self.active();
        if !a.doc.layers[i].visible {
            return;
        }
        let r = self.stage;
        let point = |f| {
            let (x, y) = a.center(i, f);
            (
                r.l + (x * r.w() as f32 / a.doc.w as f32) as i32,
                r.t + (y * r.h() as f32 / a.doc.h as f32) as i32,
            )
        };
        for p in a.tracks[i].windows(2) {
            let (a, b) = (point(p[0].frame), point(p[1].frame));
            if p[0].ease != 2 && r.has(a.0, a.1) && r.has(b.0, b.1) {
                s.line(a, b, ACC, 1)
            }
        }
        for k in &a.tracks[i] {
            let (x, y) = point(k.frame);
            if r.inset(7).has(x, y) {
                diamond(s, x, y, ACC)
            }
        }
        let (x, y) = point(self.edit.f);
        if r.inset(10).has(x, y) {
            s.ring(x, y, 8, FG)
        }
    }
    fn layers(&mut self, s: &Surface, w: i32, b: i32) {
        s.fill(rect(0, 52, w, b - 55), PANEL);
        head(s, rect(14, 52, 96, 37), "Layers");
        let n = self.edit.a.tracks.len() as i32;
        s.label(
            rect(w - 88, 52, 73, 37),
            &format!("{n}  /  80"),
            DIM,
            13,
            400,
            2,
        );
        let start = 92;
        if n == 0 {
            label(s, rect(14, start, w - 25, 33), "No layers yet", DIM)
        }
        for row in 0..self.rows.min(n) {
            let j = (n - 1 - row - self.scroll) as usize;
            let y = start + row * 35;
            let l = &self.edit.a.doc.layers[j];
            let name = l.name.clone();
            let (locked, visible) = (l.locked, l.visible);
            let r = rect(6, y, w - 12, 33);
            if self.active() == j || self.over == Some(LayerRow(j)) {
                s.rounded(
                    r,
                    if self.active() == j {
                        0x3d3228
                    } else {
                        0x292c34
                    },
                    PANEL,
                    7,
                )
            }
            s.fill(rect(9, y + 7, 3, 19), COLORS[j % 6]);
            let glyph = if visible { "\u{e890}" } else { "\u{ed1a}" };
            self.button(s, rect(13, y + 2, 28, 29), glyph, Eye(j), 0);
            let cell = rect(42, y, w - 82, 33);
            label(s, cell, &name, if visible { FG } else { DIM });
            self.targets.push((cell, LayerRow(j)));
            self.button(
                s,
                rect(w - 38, y + 2, 28, 29),
                if locked { "\u{e72e}" } else { "\u{e785}" },
                Lock(j),
                if locked { 2 } else { 0 },
            )
        }
        if n > self.rows {
            let y = start + self.rows * 35;
            self.button(s, rect(10, y, 33, 26), "\u{e70e}", Scroll(-1), 0);
            center(
                s,
                rect(46, y, w - 92, 26),
                &format!("{} – {}  of  {n}", self.scroll + 1, self.scroll + self.rows),
                DIM,
            );
            self.button(s, rect(w - 43, y, 33, 26), "\u{e70d}", Scroll(1), 0)
        }
        let y = b - 127;
        s.fill(rect(11, y, w - 22, 1), RULE);
        let q = (w - 32) / 4;
        for (j, (glyph, a)) in [
            ("\u{e74a}", Shift(1)),
            ("\u{e74b}", Shift(-1)),
            ("\u{e8c8}", Duplicate),
            ("\u{e74d}", Remove),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(s, rect(10 + j as i32 * (q + 4), y + 6, q, 28), glyph, a, 0)
        }
        let y = b - 86;
        self.button(s, rect(12, y, w - 63, 30), "+  Text layer", Field(8), 1);
        let paint = rect(w - 44, y, 32, 30);
        s.rounded(
            paint,
            self.color & 0xffffff,
            if self.over == Some(Color) { FG } else { RULE },
            6,
        );
        self.targets.push((paint, Color));
        let q = (w - 30) / 2;
        self.button(s, rect(12, y + 37, q, 30), "+  Circle", Shape(true), 1);
        self.button(s, rect(q + 18, y + 37, q, 30), "+  Square", Shape(false), 1)
    }

    fn inspector(&mut self, s: &Surface, left: i32, width: i32, b: i32) {
        s.fill(rect(left, 52, width, b - 55), PANEL);
        let x = left + 16;
        let w = width - 32;
        head(s, rect(x, 52, 119, 36), "Transform");
        let i = self.active();
        let Some(l) = self.edit.a.doc.current() else {
            label(s, rect(x, 99, w, 35), "Select a layer to animate.", DIM);
            return;
        };
        let name = l.name.clone();
        if l.locked {
            label(s, rect(x, 95, w, 26), &name, FG);
            self.button(s, rect(x, 131, w, 30), "Unlock layer", Lock(i), 2);
            return;
        }
        let f = self.edit.f;
        let k = self.edit.a.key(i, f);
        self.button(s, rect(x + w - 65, 57, 65, 26), "Reset", Reset, 0);
        self.button(s, rect(x, 90, w, 26), &name, Field(7), 1);
        let step = ((b - 222) / 5).clamp(37, 64);
        let base = 122;
        for n in 0..5 {
            let y = base + step * n as i32;
            label(s, rect(x, y, w - 82, 23), NAMES[n], DIM);
            let unit = [" px", " px", "%", "°", "%"][n];
            self.button(
                s,
                rect(x + w - 81, y, 81, 23),
                &format!("{}{unit}", k.values[n]),
                Field(n),
                2,
            );
            let track = rect(x + 4, y + 23 + (step - 37) / 3, w - 8, 16);
            self.targets.push((track, Slider(n)));
            let slide = self.slider(n).unwrap();
            let pos = slide.position();
            let y = track.t + 8;
            s.fill(rect(track.l, y - 1, track.w(), 3), 0x424650);
            let mid = if matches!(n, 0 | 1 | 3) {
                track.l + track.w() / 2
            } else {
                track.l
            };
            s.fill(rect(mid.min(pos), y - 1, (pos - mid).abs(), 3), ACC);
            crate::controls::thumb(
                s,
                pos,
                y,
                ACC,
                self.over == Some(Slider(n))
                    || self.drag.as_ref().is_some_and(|d| d.action == Slider(n)),
            )
        }
        let y = base + step * 5 + 4;
        let exact = self.edit.a.index(i, f).is_some();
        label(
            s,
            rect(x, y, w, 22),
            if exact {
                "Outgoing easing"
            } else {
                "Easing at new key"
            },
            DIM,
        );
        let q = (w - 8) / 3;
        for (n, t) in EASES.iter().enumerate() {
            self.button(
                s,
                rect(x + n as i32 * (q + 4), y + 25, q, 26),
                t,
                Ease(n as u8),
                if k.ease as usize == n { 2 } else { 1 },
            )
        }
        self.button(
            s,
            rect(x, y + 57, w, 28),
            if exact {
                "Remove keyframe"
            } else {
                "+   Add keyframe"
            },
            if exact { DeleteKey } else { AddKey },
            if exact { 1 } else { 2 },
        )
    }
    fn timeline(&mut self, s: &Surface, left: i32, y: i32) {
        let (w, h) = (s.w, s.h);
        s.fill(rect(0, y, w, h - y - 26), 0x181a20);
        s.fill(rect(0, y, w, 39), PANEL);
        head(s, rect(15, y, 90, 39), "Timeline");
        self.button(s, rect(105, y + 5, 81, 28), "Copy key", CopyKey, 1);
        self.button(s, rect(192, y + 5, 83, 28), "Paste key", PasteKey, 1);
        self.button(s, rect(282, y + 5, 75, 28), "+ Key   K", AddKey, 2);
        let x = (w - 470).clamp(382, 535);
        label(s, rect(x, y, 46, 39), "Frame", DIM);
        self.button(
            s,
            rect(x + 46, y + 5, 55, 28),
            &format!("{:03}", self.edit.f),
            Field(9),
            2,
        );
        center(s, rect(x + 101, y, 18, 39), "/", DIM);
        self.button(
            s,
            rect(x + 119, y + 5, 55, 28),
            &self.edit.a.frames.to_string(),
            Field(5),
            1,
        );
        self.button(
            s,
            rect(x + 188, y + 5, 47, 28),
            &self.edit.a.fps.to_string(),
            Field(6),
            1,
        );
        label(s, rect(x + 241, y, 39, 39), "fps", DIM);
        self.button(s, rect(w - 178, y + 5, 31, 28), "\u{e738}", Zoom(-1), 0);
        center(s, rect(w - 145, y, 45, 39), &format!("{}×", self.zoom), DIM);
        self.button(s, rect(w - 99, y + 5, 31, 28), "\u{e710}", Zoom(1), 0);
        self.button(s, rect(w - 64, y + 5, 53, 28), "Fit", Zoom(0), 1);
        let top = y + 66;
        let lanes = rect(left + 20, y + 40, w - left - 46, h - y - 70);
        self.lanes = lanes;
        self.targets.push((lanes, Seek));
        let span = self.span();
        let start = self.origin;
        let px = |f: i32| {
            lanes.l + ((f - start) as f64 * (lanes.w() - 1) as f64 / span as f64).round() as i32
        };
        let step = [
            1, 2, 4, 5, 8, 10, 12, 15, 20, 24, 30, 48, 60, 90, 120, 180, 240, 360, 480, 600,
        ]
        .into_iter()
        .find(|v| *v * (lanes.w() - 1) >= span * 66)
        .unwrap_or(900);
        let n = self.edit.a.tracks.len() as i32;
        for row in 0..self.rows.min(n) {
            let j = (n - 1 - row - self.scroll) as usize;
            let r = rect(0, top + row * 28, w, 27);
            let active = self.active() == j;
            s.fill(r, if active { 0x302c29 } else { 0x202228 });
            let color = COLORS[j % 6];
            let l = &self.edit.a.doc.layers[j];
            s.fill(rect(14, r.t + 6, 4, 15), color);
            label(
                s,
                rect(28, r.t, left - 39, 27),
                &l.name,
                if l.visible { FG } else { DIM },
            );
            self.targets.push((rect(5, r.t, left - 5, 27), LayerRow(j)));
            let t = &self.edit.a.tracks[j];
            let line = if l.visible {
                mix(0x232327, color, 90)
            } else {
                0x46464b
            };
            let c = r.t + 13;
            let begin = px(t[0].frame).max(lanes.l);
            let end = px(t.last().unwrap().frame).min(lanes.r - 1);
            s.fill(rect(lanes.l, c, lanes.w(), 1), RULE);
            if end > begin {
                s.fill(rect(begin, c - 2, end - begin, 5), line)
            }
            for (idx, key) in t.iter().enumerate() {
                let xx = px(key.frame);
                if !(lanes.l..lanes.r).contains(&xx) {
                    continue;
                }
                let a = Diamond(j, idx);
                let col = if active && key.frame == self.edit.f || self.over == Some(a) {
                    FG
                } else if l.visible {
                    color
                } else {
                    DIM
                };
                if key.ease == 2 {
                    s.fill(rect(xx - 5, c - 5, 10, 10), col)
                } else {
                    diamond(s, xx, c, col)
                }
                self.targets.push((rect(xx - 6, c - 8, 13, 17), a))
            }
        }
        s.fill(rect(left, lanes.t, 1, lanes.h()), RULE);
        label(
            s,
            rect(14, y + 40, left - 19, 26),
            "Layer   /   transform keys",
            DIM,
        );
        for tick in (start..=start + span).filter(|v| v % step == 0) {
            let x = px(tick);
            s.label(
                rect(x - 23, y + 39, 46, 20),
                &format!("{tick}"),
                DIM,
                12,
                450,
                1,
            );
            s.fill(rect(x, top - 7, 1, 5), DIM)
        }
        let play = px(self.edit.f);
        s.fill(rect(play, top - 6, 1, lanes.b - top + 6), 0xff8065);
        for j in 0..7 {
            s.fill(rect(play - 6 + j, top - 8 + j, 13 - 2 * j, 1), 0xff8065)
        }
        s.fill(rect(0, h - 26, w, 26), PANEL);
        let hint=match self.over{
            Some(Slider(_))=>"Shift-drag for precision    •    Ctrl+wheel for a step    •    Double-click to reset",
            Some(Scale)=>"Drag a corner to scale around the layer center",
            Some(Rotate)=>"Drag to rotate    •    Hold Shift to snap to 15°",
            Some(Handles)=>"Toggle scale and rotation handles    •    H",
            Some(Diamond(_,_))=>"Drag to retime    •    Delete removes this key    •    Hold keys are square",
            Some(Shift(1))=>"Move the selected layer up", Some(Shift(_))=>"Move the selected layer down",
            Some(Remove)=>"Remove the layer and its keys    •    Ctrl+Delete", Some(Duplicate)=>"Duplicate layer and keys    •    Ctrl+D",
            Some(Play)=>"Play or pause    •    Space",Some(Jump(_))=>"Jump to an adjacent key on the selected layer",
            Some(Step(_))=>"Step one frame    •    Left / Right", Some(Loop)=>"Repeat playback",
            Some(Eye(_))=>"Toggle visibility",Some(Lock(_))=>"Lock or unlock this layer",
            Some(Color)=>"Choose the color for new shapes and titles",Some(Home)=>"Return to Home",
            Some(Undo)=>"Undo    •    Ctrl+Z",Some(Redo)=>"Redo    •    Ctrl+Y",Some(Help)=>"Keyboard shortcuts    •    F1",
            Some(Field(5))=>"Total frames    •    First frame is 0",Some(Field(6))=>"Frame rate    •    1–60 fps",Some(Field(7))=>"Rename layer    •    F2",
            Some(Ease(_))=>"Set how this pose moves to the next key",Some(Format)=>"Resize the stage around its center",
            _=>&self.status
        };
        label(
            s,
            rect(13, h - 26, w - 300, 26),
            if self.exporting.is_some() {
                &self.status
            } else {
                hint
            },
            DIM,
        );
        s.label(
            rect(w - 285, h - 26, 270, 26),
            &format!(
                "{} layers     /     {} keys     /     {:.2} s",
                n,
                self.edit.a.tracks.iter().map(Vec::len).sum::<usize>(),
                self.edit.a.frames as f32 / self.edit.a.fps as f32
            ),
            DIM,
            13,
            450,
            2,
        )
    }
}
