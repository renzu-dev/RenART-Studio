//! The same Win32 surface, text renderer, controls and window conventions as Canvas.
use super::*;
const FG: u32 = 0xe8ebef;
const SUB: u32 = 0xa6acb4;
const DIM: u32 = 0x89919b;
const TEAL: u32 = 0x55dfc4;
const DARK: u32 = 0x131517;
const PANEL: u32 = 0x222529;
const LINE: u32 = 0x35393e;
const ACTIVE: u32 = 0x24433f;
fn label(s: &Surface, r: R, t: &str, c: u32) {
    s.label(r, t, c, 14, 450, 0)
}
fn center(s: &Surface, r: R, t: &str, c: u32) {
    s.label(r, t, c, 13, 500, 1)
}
fn section(s: &Surface, x: i32, y: i32, w: i32, t: &str) {
    s.fill(rect(x, y, w, 1), LINE);
    s.label(rect(x + 16, y + 1, w - 28, 31), t, FG, 14, 600, 0)
}
fn fit(img: &renart_core::Image, r: R) -> R {
    let f = (r.w() as f32 / img.w as f32).min(r.h() as f32 / img.h as f32);
    let w = (img.w as f32 * f).round() as i32;
    let h = (img.h as f32 * f).round() as i32;
    rect(
        r.l + (r.w() - w) / 2,
        r.t + (r.h() - h) / 2,
        w.max(1),
        h.max(1),
    )
}
fn logo(s: &Surface, img: &renart_core::Image, x: i32, y: i32, n: i32) {
    s.shade(rect(x, y, n, n), |u, v, bg| {
        let c = img.scaled(u as u32, v as u32, n as u32, n as u32);
        mix(bg, c, c >> 24)
    })
}
impl App {
    fn button(&mut self, s: &Surface, r: R, t: &str, a: A, style: u8) {
        let hover = self.over == Some(a);
        let color = match style {
            1 => 0x31353a,
            2 => ACTIVE,
            3 => TEAL,
            _ => 0,
        };
        if color != 0 || hover {
            let bg = if hover {
                if color == 0 {
                    0x34383e
                } else {
                    mix(color, 0xffffff, 22)
                }
            } else {
                color
            };
            s.rounded(r, bg, if style == 1 { 0x42474d } else { bg }, 8)
        }
        let c = match style {
            3 => 0x092720,
            2 => TEAL,
            0 if !hover => SUB,
            _ => FG,
        };
        if t.starts_with('\u{e000}')
            || t.chars()
                .next()
                .is_some_and(|ch| ('\u{e001}'..='\u{f8ff}').contains(&ch))
        {
            s.icon(r, t, c, 16)
        } else {
            s.label(
                r,
                t,
                c,
                if r.h() > 33 { 15 } else { 13 },
                if style >= 2 { 600 } else { 500 },
                1,
            )
        }
        self.targets.push((r, a))
    }
    fn home(&mut self, s: &mut Surface) {
        let (w, h) = (s.w, s.h);
        if self.splash {
            let width = (w - 70).min((h - 64) * 3 / 2).min(984);
            let height = width * 2 / 3;
            let (x, y) = ((w - width) / 2, (h - height) / 2);
            let r = rect(x, y, width, height);
            s.blit(&self.art, r, r);
            s.frame(r, LINE);
            logo(s, &self.logo, x + 36, y + 36, 56);
            s.label(
                rect(x + 36, y + height / 2 - 56, 300, 30),
                "R E N A R T     /     S U I T E",
                0xc2d9d7,
                13,
                600,
                0,
            );
            s.label(
                rect(x + 32, y + height / 2 - 30, 320, 68),
                "Photo",
                0xffffff,
                48,
                600,
                0,
            );
            s.fill(rect(x + 36, y + height / 2 + 53, 45, 2), TEAL);
            label(
                s,
                rect(x + 36, r.b - 75, 300, 23),
                "RenART Photo    /    0.11.0",
                FG,
            );
            s.label(
                rect(x + 36, r.b - 52, 300, 23),
                "RenART Suite     ·     Press any key",
                SUB,
                12,
                400,
                0,
            );
            return;
        }
        let width = (w - 130).min(1060);
        let x = (w - width) / 2;
        s.fill(rect(0, 0, w, 70), 0x1d2024);
        logo(s, &self.logo, x, 16, 38);
        s.label(rect(x + 51, 0, 260, 70), "RenART Photo", FG, 20, 600, 0);
        self.button(
            s,
            rect(x + width - 114, 20, 114, 30),
            "Shortcuts   F1",
            Help,
            0,
        );
        let y = (h - 460) / 2 + 34;
        s.label(rect(x, y, 350, 44), "Home", FG, 32, 600, 0);
        let (right, rw) = (x + 310, width - 310);
        s.label(rect(right, y, 380, 44), "Recent catalogs", FG, 23, 600, 0);
        for (i, (t, a)) in [
            ("Import photos", Import),
            ("Import folder", Folder),
            ("Open catalog", Open),
        ]
        .iter()
        .enumerate()
        {
            self.button(
                s,
                rect(x, y + 72 + i as i32 * 55, 240, 42),
                t,
                *a,
                if i == 0 { 3 } else { 1 },
            )
        }
        label(
            s,
            rect(x, y + 267, 280, 24),
            "Drag photos or a folder here.",
            FG,
        );
        for (i, line) in [
            "Your catalog stores edits and ratings.",
            "Keep the originals in place.",
        ]
        .iter()
        .enumerate()
        {
            s.label(
                rect(x, y + 297 + 22 * i as i32, 292, 22),
                line,
                SUB,
                13,
                400,
                0,
            );
        }
        s.fill(rect(x + 273, y + 5, 1, 422), LINE);
        if self.recent.is_empty() {
            let r = rect(right, y + 72, rw, 276);
            s.rounded(r, 0x1b1e21, LINE, 12);
            s.icon(rect(r.l, r.t + 62, rw, 43), "\u{e8b7}", DIM, 34);
            s.label(
                rect(r.l, r.t + 116, rw, 30),
                "No recent catalogs",
                FG,
                18,
                600,
                1,
            );
            center(
                s,
                rect(r.l, r.t + 151, rw, 24),
                "Import photos, then save a catalog to continue here.",
                SUB,
            )
        }
        for (i, p) in self.recent.iter().enumerate() {
            let a = Recent(i);
            let r = rect(right, y + 60 + i as i32 * 56, rw, 54);
            if self.over == Some(a) {
                s.rounded(r, PANEL, PANEL, 6)
            }
            s.icon(rect(r.l, r.t, 48, 54), "\u{e8b7}", TEAL, 18);
            s.label(
                rect(r.l + 50, r.t + 3, rw - 64, 23),
                &files::name(p),
                FG,
                15,
                600,
                0,
            );
            s.label(
                rect(r.l + 50, r.t + 26, rw - 64, 21),
                &p.to_string_lossy(),
                SUB,
                12,
                400,
                0,
            );
            s.fill(rect(r.l, r.b, rw, 1), LINE);
            self.targets.push((r, a))
        }
        s.label(
            rect(x, h - 59, width, 30),
            "RenART Suite     /     Photo 0.11.0",
            DIM,
            13,
            400,
            0,
        )
    }
    fn bar(&mut self, s: &Surface) {
        let w = s.w;
        s.fill(rect(0, 0, w, 54), 0x1d2024);
        s.fill(rect(0, 53, w, 1), LINE);
        logo(s, &self.logo, 16, 11, 32);
        s.label(rect(57, 0, 130, 53), "RenART Photo", FG, 17, 600, 0);
        self.button(s, rect(183, 11, 34, 31), "\u{e80f}", Home, 0);
        s.fill(rect(226, 15, 1, 23), LINE);
        self.button(s, rect(238, 11, 86, 31), "+   Import", Import, 1);
        self.button(s, rect(328, 11, 60, 31), "Folder", Folder, 0);
        let cx = (w / 2 - 95).max(394);
        for (i, t) in ["Library", "Develop"].iter().enumerate() {
            let x = cx + i as i32 * 93;
            let selected = self.library == (i == 0);
            self.button(
                s,
                rect(x, 10, 91, 33),
                t,
                Library(i == 0),
                if selected { 2 } else { 0 },
            );
            if selected {
                s.fill(rect(x + 20, 51, 51, 2), TEAL)
            }
        }
        for (i, t) in ["\u{e7a7}", "\u{e7a6}"].iter().enumerate() {
            let r = rect(w - 340 + i as i32 * 34, 11, 32, 31);
            if (if i == 0 { &self.undo } else { &self.redo }).is_empty() {
                s.icon(r, t, 0x5b6067, 16)
            } else {
                self.button(s, r, t, Undo(i == 1), 0)
            }
        }
        self.button(s, rect(w - 267, 11, 32, 31), "\u{e897}", Help, 0);
        self.button(
            s,
            rect(w - 220, 11, 92, 31),
            if self.dirty { "Save   •" } else { "Save" },
            Save(false),
            1,
        );
        self.button(
            s,
            rect(w - 116, 11, 100, 31),
            if self.batch.is_some() {
                "Cancel job"
            } else {
                "Export…"
            },
            Export,
            3,
        )
    }
    fn left(&mut self, s: &mut Surface, w: i32, bot: i32) {
        s.fill(rect(0, 54, w, bot - 54), PANEL);
        s.fill(rect(w - 1, 54, 1, bot - 54), LINE);
        let step = ((bot - 54 - 252) / 11).clamp(25, 36);
        let mut y = 54;
        section(s, 0, y, w, "Catalog");
        y += 36;
        for (i, t) in FILTERS.iter().enumerate() {
            let a = Filter(i);
            let active = self.filter == i;
            let r = rect(8, y, w - 17, step - 2);
            if active || self.over == Some(a) {
                let c = if active { ACTIVE } else { LINE };
                s.rounded(r, c, c, 6)
            }
            let c = if active { TEAL } else { SUB };
            s.icon(
                rect(13, y, 26, step - 2),
                ["\u{e91b}", "\u{e7c1}", "\u{e735}", "\u{e734}", "\u{e711}"][i],
                c,
                13,
            );
            s.label(
                rect(45, y, w - 90, step - 2),
                t,
                if active { TEAL } else { FG },
                13,
                450,
                0,
            );
            s.label(
                rect(w - 65, y, 46, step - 2),
                &self.list(i).len().to_string(),
                c,
                12,
                450,
                2,
            );
            self.targets.push((r, a));
            y += step
        }
        y += 12;
        section(s, 0, y, w, "Presets");
        y += 37;
        let sample = self.base.as_ref().map(|f| resize(&f.image, 44));
        for (i, (name, v)) in PRESETS.iter().enumerate() {
            let a = Preset(i);
            let active = self.edit().recipe.values == *v;
            let r = rect(8, y, w - 17, step - 1);
            if active || self.over == Some(a) {
                let c = if active { ACTIVE } else { LINE };
                s.rounded(r, c, c, 6)
            }
            if let Some(t) = &sample {
                let im = Recipe {
                    values: *v,
                    ..Recipe::default()
                }
                .grade(t.clone());
                let cell = rect(16, y + 3, 37, step - 7);
                s.blit(&im, fit(&im, cell), cell);
            }
            s.label(
                rect(62, y, w - 70, step - 1),
                name,
                if active { TEAL } else { FG },
                13,
                450,
                0,
            );
            self.targets.push((r, a));
            y += step
        }
        y += 12;
        section(s, 0, y, w, "Settings");
        y += 36;
        let cw = (w - 32) / 2;
        for (i, (t, a)) in [
            ("Copy", Copy),
            ("Paste", Paste),
            ("Sync…", Sync),
            ("Load XMP", Xmp),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(
                s,
                rect(12 + i as i32 % 2 * (cw + 7), y + i as i32 / 2 * 34, cw, 28),
                t,
                a,
                1,
            )
        }
        {
            self.button(
                s,
                rect(12, bot - 46, w - 25, 32),
                "Open in Canvas",
                Canvas,
                1,
            )
        }
    }
    fn histogram(&self, s: &Surface, r: R) {
        s.fill(r, 0x17191c);
        let Some((_, img)) = &self.pair else { return };
        let mut bins = [[0u32; 3]; 128];
        for c in img
            .pixels
            .iter()
            .step_by((img.pixels.len() / 200000).max(1))
        {
            let [a, r, g, b] = c.to_be_bytes();
            if a == 0 {
                continue;
            }
            for (k, v) in [r, g, b].into_iter().enumerate() {
                bins[(v / 2) as usize][k] += 1
            }
        }
        let scale = (r.h() - 6) as f32 / (*bins.iter().flatten().max().unwrap()).max(1) as f32;
        for x in 0..r.w() {
            let b = bins[(x * 128 / r.w()) as usize];
            let mut levels = [0, 1, 2];
            levels.sort_by_key(|i| b[*i]);
            let mut from = r.b;
            let mut color = [0xd04a51, 0x42b46f, 0x4578e2];
            for k in levels {
                let top = r.b
                    - ((b[k] as f32 * scale / (r.h() - 6) as f32).sqrt() * (r.h() - 6) as f32)
                        as i32;
                let mask = (if color[0] != 0 { 4 } else { 0 })
                    + (if color[1] != 0 { 2 } else { 0 })
                    + (if color[2] != 0 { 1 } else { 0 });
                let c = [
                    0, 0x557bd2, 0x55ad79, 0x59b7c9, 0xc95052, 0xb678c7, 0xdcb46e, 0xc8cdd4,
                ][mask];
                if from > top {
                    s.fill(rect(r.l + x, top, 1, from - top), c)
                }
                color[k] = 0;
                from = top
            }
        }
        for i in 1..4 {
            s.shade(rect(r.l + r.w() * i / 4, r.t, 1, r.h()), |_, _, bg| {
                mix(bg, FG, 24)
            })
        }
    }
    fn right(&mut self, s: &Surface, x: i32, bot: i32) {
        let w = s.w - x;
        let a = x + 16;
        let rw = w - 32;
        let avail = bot - 54;
        let hh = ((avail - 480) / 3 + 51).clamp(56, 128);
        let step = ((avail - hh - 181) / 13).clamp(22, 39);
        s.fill(rect(x, 54, w, avail), PANEL);
        section(s, x, 54, w, "Histogram");
        s.label(rect(a, 54, rw, 32), "RGB", DIM, 12, 500, 2);
        self.histogram(s, rect(a, 88, rw, hh));
        let mut y = 98 + hh;
        let tw = (rw - 12) / 3;
        for (i, (t, b)) in [("Crop", Crop), ("Rotate", Rotate), ("Flip", Mirror)]
            .into_iter()
            .enumerate()
        {
            self.button(
                s,
                rect(a + i as i32 * (tw + 6), y, tw, 27),
                t,
                b,
                if i == 0 && self.cropping { 2 } else { 1 },
            )
        }
        y += 37;
        let vals = self.edit().recipe.values;
        for (i, &title) in LABELS.iter().enumerate() {
            if matches!(i, 0 | 6 | 11) {
                section(
                    s,
                    x,
                    y,
                    w,
                    match i {
                        0 => "Light",
                        6 => "Color",
                        _ => "Effects",
                    },
                );
                if i == 0 {
                    self.button(s, rect(s.w - 124, y + 4, 50, 25), "Auto", Auto, 0);
                    self.button(s, rect(s.w - 69, y + 4, 55, 25), "Reset", Reset, 0);
                }
                if i == 6 {
                    self.button(
                        s,
                        rect(s.w - 151, y + 4, 135, 25),
                        "White balance   W",
                        Balance,
                        if self.balance { 2 } else { 0 },
                    )
                }
                y += 33;
            }
            let v = vals[i];
            let cy = y + step / 2;
            let r = rect(a + 87, y + 1, rw - 134, step - 2);
            let active = if let Some(Drag::Value(j, _, _)) = self.drag {
                i == j
            } else {
                self.over == Some(Slider(i))
            };
            s.label(
                rect(a, y, 88, step),
                title,
                if active { TEAL } else { FG },
                13,
                400,
                0,
            );
            let m = limit(i);
            let pos = Slide::new(r, v, -m, m).position();
            let mid = r.l + r.w() / 2;
            if (6..=10).contains(&i) {
                s.shade(rect(r.l, cy - 2, r.w(), 4), |u, _, _| {
                    let f = u as u32 * 255 / r.w() as u32;
                    match i {
                        6 => mix(0x559df2, 0xf7c256, f),
                        7 => mix(0x55c789, 0xe777d3, f),
                        _ => {
                            let hue = renart_core::color::rgb([f as f32 / 255., 0.68, 0.95]);
                            mix(0x929399, hue, if i == 10 { 255 } else { f })
                        }
                    }
                });
            } else {
                s.fill(rect(r.l, cy - 1, r.w(), 3), 0x555b62);
                s.fill(rect(pos.min(mid), cy - 1, (pos - mid).abs(), 3), TEAL)
            }
            s.fill(rect(mid, cy - 4, 1, 9), 0x8e969c);
            controls::thumb(s, pos, cy, TEAL, active);
            let text = if i == 0 {
                format!("{:+.2}", v as f32 / 100.)
            } else if v == 0 {
                "0".into()
            } else {
                format!("{v:+}")
            };
            s.label(
                rect(s.w - 63, y, 47, step),
                &text,
                if v == 0 { SUB } else { TEAL },
                13,
                500,
                2,
            );
            self.targets.push((r, Slider(i)));
            self.targets.push((rect(s.w - 57, y, 52, step), Number(i)));
            y += step;
        }
    }
    fn tile(&mut self, s: &mut Surface, r: R, i: usize, grid: bool) {
        self.visible.push(i);
        let a = Pick(i);
        let active = i == self.current;
        let line = if active {
            TEAL
        } else if self.over == Some(a) {
            SUB
        } else {
            LINE
        };
        s.rounded(r, if active { ACTIVE } else { PANEL }, line, 6);
        let e = self.items[i].edit;
        let slot = rect(
            r.l + 5,
            r.t + 5,
            r.w() - 10,
            r.h() - if grid { 46 } else { 24 },
        );
        match self.thumbs.get(&i) {
            Some(Some(t)) => {
                let entry = self
                    .tiles
                    .entry(i)
                    .or_insert_with(|| (e.recipe, e.recipe.grade(e.recipe.geometry(t))));
                if entry.0 != e.recipe {
                    *entry = (e.recipe, e.recipe.grade(e.recipe.geometry(t)));
                }
                s.blit(&entry.1, fit(&entry.1, slot), slot)
            }
            Some(None) => center(s, slot, "Offline", SUB),
            None => center(s, slot, "…", DIM),
        }
        if grid {
            s.label(
                rect(r.l + 9, r.b - 41, r.w() - 18, 19),
                &files::name(&self.items[i].path),
                FG,
                12,
                450,
                0,
            )
        }
        for j in 0..5 {
            s.icon(
                rect(r.l + 7 + 13 * j, r.b - 20, 13, 17),
                if j < e.stars as i32 {
                    "\u{e735}"
                } else {
                    "\u{e734}"
                },
                if j < e.stars as i32 {
                    0xf9c46c
                } else {
                    0x71787e
                },
                10,
            )
        }
        if e.flag != 0 {
            s.icon(
                rect(r.r - 24, r.b - 20, 19, 17),
                if e.flag > 0 { "\u{e7c1}" } else { "\u{e711}" },
                if e.flag > 0 { TEAL } else { 0xed8b8b },
                12,
            )
        }
        self.targets.push((r, a))
    }
    fn center_area(&mut self, s: &mut Surface, left: i32, right: i32, bot: i32) {
        let width = right - left;
        let list = self.list(self.filter);
        let index = list.iter().position(|i| *i == self.current).unwrap_or(0);
        s.fill(rect(left, 54, width, 40), 0x1b1e21);
        let n = if self.library {
            FILTERS[self.filter].into()
        } else {
            files::name(&self.items[self.current].path)
        };
        s.label(rect(left + 17, 54, width - 235, 40), &n, FG, 14, 500, 0);
        if self.library {
            let cols = (width / 184).max(2);
            self.columns = cols;
            let rows = ((bot - 148) / 154).max(1);
            let cells = (cols * rows) as usize;
            let first = index / cells * cells;
            center(
                s,
                rect(right - 185, 54, 130, 40),
                &format!(
                    "{} – {}   of   {}",
                    first + 1,
                    (first + cells).min(list.len()),
                    list.len()
                ),
                SUB,
            );
            let (w, h) = ((width - 18) / cols, (bot - 150) / rows);
            for (j, &i) in list.iter().skip(first).take(cells).enumerate() {
                self.tile(
                    s,
                    rect(
                        left + 12 + j as i32 % cols * w,
                        104 + j as i32 / cols * h,
                        w - 7,
                        h - 8,
                    ),
                    i,
                    true,
                )
            }
        } else {
            self.columns = 1;
            self.button(
                s,
                rect(right - 220, 60, 61, 27),
                "Before",
                Compare(2),
                if self.compare == 2 { 2 } else { 0 },
            );
            self.button(
                s,
                rect(right - 156, 60, 79, 27),
                "Compare",
                Compare(1),
                if self.compare == 1 { 2 } else { 0 },
            );
            self.button(
                s,
                rect(right - 74, 60, 60, 27),
                if self.zoom { "Fit" } else { "Zoom" },
                Zoom,
                1,
            );
            let strip = if bot > 735 { 116 } else { 90 };
            let v = rect(left, 94, width, bot - 94 - strip - 48);
            self.view = v;
            self.draw_photo(s, v);
            s.fill(rect(left, bot - strip, width, strip), 0x191b1e);
            let slots = ((width - 18) / if strip > 100 { 124 } else { 104 }).max(1) as usize;
            let start = index
                .saturating_sub(slots / 2)
                .min(list.len().saturating_sub(slots));
            let tw = ((width - 18) / slots as i32).min(158);
            for (j, &i) in list.iter().skip(start).take(slots).enumerate() {
                self.tile(
                    s,
                    rect(
                        left + 12 + tw * j as i32,
                        bot - strip + 7,
                        tw - 6,
                        strip - 14,
                    ),
                    i,
                    false,
                )
            }
        }
        let y = if self.library { bot - 48 } else { self.view.b };
        s.fill(rect(left, y, width, 48), 0x1d2024);
        self.button(s, rect(left + 8, y + 9, 30, 30), "\u{e76b}", Step(-1), 0);
        center(
            s,
            rect(left + 38, y, 80, 48),
            &format!("{} / {}", index + 1, list.len()),
            SUB,
        );
        self.button(s, rect(left + 118, y + 9, 30, 30), "\u{e76c}", Step(1), 0);
        let e = self.edit();
        for j in 0..5 {
            let x = left + width / 2 - 65 + j * 26;
            let r = rect(x, y + 9, 26, 30);
            let on = j < e.stars as i32;
            let a = Rate(j as u8 + 1);
            s.icon(
                r,
                if on { "\u{e735}" } else { "\u{e734}" },
                if self.over == Some(a) {
                    FG
                } else if on {
                    0xf7c36b
                } else {
                    DIM
                },
                16,
            );
            self.targets.push((r, a));
        }
        let span = if width >= 600 { 61 } else { 51 };
        for (j, (t, f)) in [("Pick", 1), ("Clear", 0), ("Reject", -1)]
            .into_iter()
            .enumerate()
        {
            self.button(
                s,
                rect(right - 11 - (3 - j as i32) * span, y + 10, span - 3, 28),
                t,
                Flag(f),
                if e.flag == f && f != 0 { 2 } else { 0 },
            )
        }
    }
    fn draw_photo(&mut self, s: &mut Surface, v: R) {
        let Some((before, after)) = &self.pair else {
            center(
                s,
                rect(v.l + 20, v.t + v.h() / 2 - 55, v.w() - 40, 38),
                &self.err,
                SUB,
            );
            self.button(
                s,
                rect(v.l + v.w() / 2 - 81, v.t + v.h() / 2 + 6, 162, 32),
                "Locate original…",
                Relink,
                1,
            );
            return;
        };
        let mut r = fit(before, v.inset(21));
        if self.zoom {
            let dx = ((r.w() * 2 - v.w()) / 2).max(0);
            let dy = ((r.h() * 2 - v.h()) / 2).max(0);
            self.pan = (self.pan.0.clamp(-dx, dx), self.pan.1.clamp(-dy, dy));
            r = rect(
                v.l + v.w() / 2 - r.w() + self.pan.0,
                v.t + v.h() / 2 - r.h() + self.pan.1,
                r.w() * 2,
                r.h() * 2,
            )
        }
        self.photo = r;
        let clip = R {
            l: r.l.max(v.l),
            t: r.t.max(v.t),
            r: r.r.min(v.r),
            b: r.b.min(v.b),
        };
        self.targets.push((clip, Image));
        s.blit(if self.compare == 2 { before } else { after }, r, v);
        if self.compare == 1 {
            let pos = (r.l + (r.w() as f32 * self.divider) as i32).clamp(clip.l, clip.r - 1);
            s.blit(before, r, R { r: pos, ..clip });
            s.fill(rect(pos, clip.t, 1, clip.h()), 0xf1f1f1);
            let h = clip.t + clip.h() / 2;
            s.rounded(rect(pos - 14, h - 14, 28, 28), 0x1b1f23, FG, 28);
            s.icon(rect(pos - 14, h - 14, 28, 28), "\u{e8ab}", FG, 14);
            if clip.w() > 180 {
                for (x, t) in [(clip.l + 12, "Before"), (clip.r - 76, "After")] {
                    let b = rect(x, clip.t + 12, 64, 24);
                    s.rounded(b, 0x1a1c1f, 0x1a1c1f, 6);
                    center(s, b, t, FG)
                }
            }
        }
        if self.cropping {
            let b = if let Some(Drag::Box(x, y, u, v)) = self.drag {
                rect(x.min(u), y.min(v), (x - u).abs(), (y - v).abs())
            } else {
                let [x, y, u, v] = self.edit().recipe.crop.map(i32::from);
                rect(
                    r.l + r.w() * x / 10000,
                    r.t + r.h() * y / 10000,
                    r.w() * (u - x) / 10000,
                    r.h() * (v - y) / 10000,
                )
            };
            s.shade(r, |x, y, bg| {
                if b.has(x + r.l, y + r.t) {
                    bg
                } else {
                    mix(bg, 0, 145)
                }
            });
            s.frame(b, FG);
            for i in 1..3 {
                s.fill(rect(b.l + i * b.w() / 3, b.t, 1, b.h()), FG);
                s.fill(rect(b.l, b.t + b.h() * i / 3, b.w(), 1), FG)
            }
        }
    }
    fn export_panel(&mut self, s: &Surface) {
        self.targets.clear();
        s.shade(rect(0, 0, s.w, s.h), |_, _, c| mix(c, 0x05070a, 180));
        let (x, y) = ((s.w - 584) / 2, (s.h - 422) / 2);
        s.rounded(rect(x, y, 584, 422), PANEL, 0x4b5158, 15);
        s.label(
            rect(x + 28, y + 14, 440, 46),
            "Export copies",
            FG,
            23,
            600,
            0,
        );
        s.label(rect(x + 28, y + 72, 470, 22), "Photos", SUB, 14, 600, 0);
        for (i, t) in ["Current", "Picks", "Filtered", "All photos"]
            .iter()
            .enumerate()
        {
            self.button(
                s,
                rect(x + 28 + 134 * i as i32, y + 102, 126, 32),
                &format!("{}  ({})", t, self.group(i).len()),
                Scope(i),
                if self.scope == i { 2 } else { 1 },
            )
        }
        s.label(
            rect(x + 28, y + 154, 470, 22),
            "Export recipes    /    Choose one or more",
            SUB,
            14,
            600,
            0,
        );
        for (i, t) in files::FORMATS.iter().enumerate() {
            self.button(
                s,
                rect(
                    x + 28 + 268 * (i as i32 % 2),
                    y + 184 + 42 * (i as i32 / 2),
                    260,
                    34,
                ),
                &format!("{}{}", if self.formats[i] { "✓    " } else { "" }, t),
                Format(i),
                if self.formats[i] { 2 } else { 1 },
            )
        }
        s.label(
            rect(x + 28, y + 311, 530, 24),
            "New filenames include -RenART. Existing files are preserved.",
            SUB,
            13,
            450,
            0,
        );
        let count = self.group(self.scope).len() * self.formats.iter().filter(|v| **v).count();
        label(
            s,
            rect(x + 28, y + 361, 220, 35),
            &format!("{count} output file{}", if count == 1 { "" } else { "s" }),
            TEAL,
        );
        self.button(s, rect(x + 260, y + 361, 92, 35), "Cancel", Cancel, 1);
        self.button(
            s,
            rect(x + 364, y + 361, 192, 35),
            "Choose folder…",
            StartExport,
            3,
        )
    }
    pub fn paint(&mut self, s: &mut Surface) {
        if let Some(img) = self.preview.take() {
            if let Some(pair) = &mut self.pair {
                pair.1 = img
            }
        }
        self.targets.clear();
        self.visible.clear();
        s.fill(rect(0, 0, s.w, s.h), DARK);
        if s.w < 920 || s.h < 615 {
            center(
                s,
                rect(0, 0, s.w, s.h),
                "Enlarge the window to edit photos.",
                SUB,
            );
            return;
        }
        if self.splash || self.items.is_empty() {
            self.home(s);
            return;
        }
        self.bar(s);
        let left = (s.w * 15 / 100).clamp(174, 227);
        let right = s.w - (s.w * 22 / 100).clamp(276, 340);
        let bot = s.h - 26;
        self.left(s, left, bot);
        self.right(s, right, bot);
        self.center_area(s, left, right, bot);
        s.fill(rect(0, bot, s.w, 26), 0x191b1e);
        s.fill(rect(0, bot, s.w, 1), LINE);
        let t = if let Some(b) = &self.batch {
            format!(
                "Exporting    {} / {}   ·   {} failed",
                b.ok + b.bad,
                b.total,
                b.bad
            )
        } else if self.sliding() {
            "Shift for fine control    ·    Esc to cancel".into()
        } else if self.balance {
            "Click a neutral gray area to set white balance.    Esc to cancel".into()
        } else if self.cropping {
            "Drag a rectangle on the photo to crop.    Esc to cancel".into()
        } else if let Some(action) = self.over.and_then(|a| match a {
            Number(_) => Some("Click to type a value.    Enter to apply    ·    Esc to cancel"),
            Slider(_) => Some(
                "Shift-drag for precision    ·    Ctrl+wheel to step    ·    Double-click to reset",
            ),
            Home => Some("Close catalog and return home    Ctrl+W"),
            Auto => Some("Estimate exposure from the current crop"),
            Reset => {
                Some("Reset adjustments, orientation and crop    ·    Ratings and flags are kept")
            }
            Compare(1) => Some("Compare before and after    Y"),
            Sync => Some("Apply this photo’s adjustments to a group. Each crop stays in place."),
            Canvas => Some("Save a new PNG and open it in Canvas    Ctrl+D"),
            Undo(true) => Some("Redo    Ctrl+Y"),
            Undo(false) => Some("Undo    Ctrl+Z"),
            _ => None,
        }) {
            action.into()
        } else if !self.status.is_empty() {
            self.status.clone()
        } else if self.compare == 1 {
            "Drag the divider to compare adjustments.    Y to exit".into()
        } else if self.library {
            "Double-click to develop    ·    P to pick    ·    X to reject    ·    0–5 to rate"
                .into()
        } else {
            self.catalog
                .as_deref()
                .map(files::name)
                .unwrap_or_else(|| "Unsaved catalog    ·    Ctrl+S to save".into())
        };
        s.label(rect(15, bot, s.w - 315, 26), &t, SUB, 12, 450, 0);
        if let Some(src) = &self.base {
            let (w, h) = src.size;
            let kind = io::extension(&self.items[self.current].path).to_uppercase();
            s.label(
                rect(s.w - 310, bot, 292, 26),
                &format!("{kind}     /     {w} × {h} px     /     RGB 8"),
                SUB,
                12,
                450,
                2,
            )
        }
        if self.exporting {
            self.export_panel(s)
        }
    }
}
