use crate::{
    commands::Cmd as C,
    draw::{mix, Surface, FACES},
    editor::{Action as A, Editor, Field as F},
    inspector::Control as D,
    ui::DOCK,
    win::*,
};
use renart_core::{
    color::{rgb as hsv_rgb, LABELS},
    Blend, Content, Layer,
};
const FG: u32 = 0xe5e7ea;
const SUB: u32 = 0xbec3cb;
const DIM: u32 = 0x9da4ae;
const PANEL: u32 = 0x282a2e;
const LINE: u32 = 0x3d4045;
const ACTIVE: u32 = 0x8abaff;
const W: i32 = DOCK - 30;
fn label(s: &Surface, r: R, t: &str) {
    s.label(r, t, SUB, 13, 450, 0)
}
fn track(s: &Surface, r: R, t: f32, colors: &[u32], hot: bool) {
    let cy = (r.t + r.b) / 2;
    s.shade(rect(r.l, cy - 2, r.w(), 4), |x, _, _| {
        let p = x as f32 / (r.w() - 1) as f32 * (colors.len() - 1) as f32;
        let idx = (p as usize).min(colors.len() - 2);
        mix(
            colors[idx],
            colors[idx + 1],
            ((p - idx as f32) * 255.) as u32,
        )
    });
    let x = r.l + ((r.w() - 1) as f32 * t).round() as i32;
    crate::controls::thumb(s, x, cy, ACTIVE, hot);
}
fn thumb(s: &Surface, r: R, l: &Layer) {
    s.rounded(r, 0x191a1e, 0x62656c, 5);
    if let Some(m) = &l.mask {
        let area = r.inset(2);
        s.shade(area, |x, y, _| {
            let v = m.get(
                (x as u32 * m.w) / area.w() as u32,
                (y as u32 * m.h) / area.h() as u32,
            );
            v as u32 * 0x010101
        });
        if !l.mask_enabled {
            s.line((r.l, r.b - 1), (r.r, r.t), 0xff5353, 2);
        }
    }
}
impl Editor {
    fn slider_hot(&self, a: A) -> bool {
        if let Some(crate::editor::Drag::Slider(p, _)) = self.drag {
            return Some(p) == crate::adjust::Parameter::from_action(a);
        }
        self.hover == Some(a)
    }
    fn tab(&mut self, s: &Surface, r: R, a: A, t: &str, on: bool) {
        let over = self.hover == Some(a);
        if over {
            s.fill(r, 0x33363c)
        }
        if on {
            s.fill(rect(r.l + 5, r.b - 2, r.w() - 10, 2), ACTIVE)
        }
        s.label(
            r,
            t,
            if on || over { FG } else { DIM },
            14,
            if on { 600 } else { 450 },
            1,
        );
        self.hits.push((r, a));
    }
    fn value(&mut self, s: &Surface, r: R, f: F, t: &str) {
        let a = A::Field(f);
        s.rounded(
            r,
            0x202125,
            if self.hover == Some(a) {
                ACTIVE
            } else {
                0x45484e
            },
            6,
        );
        s.label(r, t, FG, 13, 450, 1);
        self.hits.push((r, a));
    }
    fn colors(&mut self, s: &Surface, x: i32, hh: i32) -> i32 {
        let y = 68;
        let h = (hh * 2 / 5 - 228).clamp(66, 155);
        let header = if hh < 740 { 32 } else { 37 };
        s.fill(rect(x - 14, y, DOCK - 1, header), 0x222428);
        let chips = self.inspector.palette;
        self.tab(
            s,
            rect(x - 4, y, 59, header),
            A::Dock(D::Palette(false)),
            "Color",
            !chips,
        );
        self.tab(
            s,
            rect(x + 59, y, 87, header),
            A::Dock(D::Palette(true)),
            "Swatches",
            chips,
        );
        self.symbol(
            s,
            rect(x + W - 27, y + 3, 30, header - 6),
            A::Dock(D::CollapseColor),
            if self.inspector.fold_color {
                "\u{e70d}"
            } else {
                "\u{e70e}"
            },
            false,
        );
        self.symbol(
            s,
            rect(x + W - 58, y + 3, 30, header - 6),
            A::Dock(D::Store),
            "\u{e710}",
            false,
        );
        if self
            .doc
            .current()
            .is_some_and(|l| !matches!(l.content, Content::Raster(_)))
        {
            self.button(
                s,
                rect(x + W - 164, y + 5, 101, header - 10),
                A::Dock(D::ApplyColor),
                "Apply to layer",
                true,
            )
        }
        if self.inspector.fold_color {
            return y + header + 1;
        }
        let t = y + header + 11;
        self.sync_color();
        if chips {
            let high = (h - 3) / 5;
            for j in 0..5 {
                for i in 0..12 {
                    let v = if j == 4 {
                        self.inspector
                            .chips
                            .get(i as usize)
                            .copied()
                            .unwrap_or_else(|| ((i * 255 / 11) as u32 * 0x010101) | 0xff000000)
                    } else {
                        let (sat, val) =
                            [(0.37, 1.), (0.8, 1.), (0.88, 0.76), (0.7, 0.46)][j as usize];
                        hsv_rgb([i as f32 / 12., sat, val])
                    };
                    let r = rect(
                        x + i * W / 12,
                        t + j * high,
                        (i + 1) * W / 12 - i * W / 12 - 3,
                        high - 3,
                    );
                    let a = A::Dock(D::Chip(v));
                    s.rounded(
                        r,
                        v,
                        if self.hover == Some(a) || v == self.ink {
                            0xffffff
                        } else {
                            v
                        },
                        4,
                    );
                    self.hits.push((r, a))
                }
            }
        } else {
            let field = rect(x, t, W - 33, h);
            let hue = rect(x + W - 19, t, 18, h);
            let [hue_pos, sat, val] = self.inspector.hsv;
            let base = hsv_rgb([hue_pos, 1., 1.]);
            s.shade(field, |i, j, _| {
                mix(
                    mix(0xffffff, base, (i * 256 / (field.w() - 1)) as u32),
                    0,
                    (j * 256 / (h - 1)) as u32,
                )
            });
            s.shade(hue, |_, j, _| hsv_rgb([j as f32 / (h - 1) as f32, 1., 1.]));
            let marker = hue.t + ((h - 1) as f32 * hue_pos).round() as i32;
            s.rounded(
                rect(hue.l - 4, marker - 4, hue.w() + 8, 8),
                0xffffff,
                0x17181a,
                5,
            );
            s.fill(rect(hue.l - 1, marker - 2, hue.w() + 2, 4), base);
            let u = x + ((field.w() - 1) as f32 * sat).round() as i32;
            let v = t + ((h - 1) as f32 * (1. - val)).round() as i32;
            s.ring(u, v, 7, 0x08090c);
            s.ring(u, v, 5, 0x111215);
            s.ring(u, v, 6, 0xffffff);
            self.hits.push((field, A::Dock(D::Picker(false))));
            self.hits.push((
                rect(hue.l - 5, t, hue.w() + 10, h),
                A::Dock(D::Picker(true)),
            ));
        }
        let row = t + h + 10;
        let chip = rect(x, row, 26, 25);
        s.rounded(chip, self.ink, 0x7e838c, 6);
        self.hits.push((chip, A::Ink));
        self.value(
            s,
            rect(x + 33, row, 78, 25),
            F::Hex,
            &format!("#{:06X}", self.ink & 0xffffff),
        );
        for (i, key) in ["R", "G", "B"].into_iter().enumerate() {
            let col = x + 122 + i as i32 * 66;
            label(s, rect(col, row, 15, 25), key);
            self.value(
                s,
                rect(col + 15, row, 47, 25),
                F::Channel(i),
                &self.ink.to_be_bytes()[i + 1].to_string(),
            )
        }
        row + 35
    }
    pub fn dock(&mut self, s: &mut Surface, x: i32, h: i32) {
        s.fill(rect(x, 68, DOCK, h - 98), PANEL);
        s.fill(rect(x, 68, 1, h - 98), 0x131418);
        let left = x + 15;
        let y = self.colors(s, left, h);
        let tabh = if h < 740 { 31 } else { 36 };
        s.fill(rect(x + 1, y, DOCK - 1, tabh), 0x212327);
        for (i, (a, w, name)) in [
            (6, 113, "Adjustments"),
            (124, 96, "Properties"),
            (225, 69, "Masks"),
        ]
        .into_iter()
        .enumerate()
        {
            self.tab(
                s,
                rect(x + a, y, w, tabh),
                A::Dock(D::Tab(i as u8)),
                name,
                self.inspector.tab == i as u8,
            );
        }
        self.symbol(
            s,
            rect(left + W - 27, y + 2, 30, tabh - 4),
            A::Dock(D::CollapseTools),
            if self.inspector.fold_tools {
                "\u{e70d}"
            } else {
                "\u{e70e}"
            },
            false,
        );
        let start = y + tabh;
        if self.inspector.fold_tools {
            self.layers(s, x, start + 1, h);
            return;
        }
        let row = ((h - 710) / 34 + 20).clamp(20, 29);
        let panel_h = 9 * row + if h < 755 { 39 } else { 49 };
        let layer = self.doc.current().cloned();
        if let Some(l) = &layer {
            match self.inspector.tab {
                1 => self.properties(s, left, start, panel_h, l),
                2 => self.masks(s, left, start, panel_h, l),
                _ => self.adjustments(s, left, start, row, l),
            }
        } else {
            label(
                s,
                rect(left, start + 12, W, 26),
                "Add a layer to start editing.",
            );
            self.button(
                s,
                rect(left, start + 54, W, 30),
                A::PaintLayer,
                "New paint layer",
                true,
            );
            self.button(
                s,
                rect(left, start + 92, W, 30),
                A::Picture,
                "Place image...",
                true,
            );
        }
        self.layers(s, x, start + panel_h, h);
    }
    fn adjustments(&mut self, s: &Surface, x: i32, y: i32, row: i32, l: &Layer) {
        let colors: &[&[u32]] = &[
            &[0x518cf8, 0x969ca7, 0xf4bb50],
            &[0x48cda1, 0x99999e, 0xd36dc4],
            &[0x46494d, 0xdce0e7],
            &[0x5d6168, 0xb6c2d4],
            &[0x666970, 0xf5f6fb],
            &[0x43454b, 0x9aa9bd],
            &[
                0xff515f, 0xf0dc4b, 0x45d489, 0x4bceec, 0x5766ff, 0xd763ff, 0xff515f,
            ],
            &[0x696e79, 0xff7659],
            &[0x6a7b88, 0x49c8d7],
        ];
        for (i, name) in LABELS.iter().enumerate() {
            let t = y + 5 + i as i32 * row;
            let value = l.adjustment(i);
            label(s, rect(x, t, 99, row), name);
            let bar = rect(x + 105, t, W - 161, row);
            track(
                s,
                bar,
                (value as f32 + 100.) / 200.,
                colors[i],
                self.slider_hot(A::Tone(i)),
            );
            self.hits.push((bar, A::Tone(i)));
            self.value(
                s,
                rect(x + W - 43, t + 1, 43, (row - 2).min(24)),
                F::Adjust(i),
                &value.to_string(),
            )
        }
        let top = y + row * 9 + 8;
        let h = if s.h < 755 { 25 } else { 29 };
        self.toggle(
            s,
            rect(x, top, 185, h),
            A::Dock(D::Neutral),
            if self.inspector.balance {
                "Click a neutral pixel"
            } else {
                "Sample white balance"
            },
            self.inspector.balance,
        );
        self.button(
            s,
            rect(x + 193, top, W - 193, h),
            A::Reset,
            "Reset all",
            true,
        )
    }
    fn properties(&mut self, s: &Surface, x: i32, y: i32, h: i32, l: &Layer) {
        let step = ((h - 12) / 7).min(36);
        let ht = step - 5;
        let top = y + 8;
        self.entry(s, rect(x, top, W, ht), F::Name, &l.name);
        for (i, (field, key, value)) in [
            (F::X, "X", l.x),
            (F::Y, "Y", l.y),
            (F::W, "W", l.w as i32),
            (F::Height, "H", l.h as i32),
        ]
        .into_iter()
        .enumerate()
        {
            let col = x + 162 * (i as i32 % 2);
            let row = top + step * (1 + i as i32 / 2);
            label(s, rect(col, row, 20, ht), key);
            self.entry(s, rect(col + 23, row, 131, ht), field, &value.to_string());
        }
        let t = top + step * 3;
        match &l.content {
            Content::Text(text, _) => {
                self.entry(s, rect(x, t, W, ht), F::Text, &text.text);
                self.button(
                    s,
                    rect(x, t + step, 186, ht),
                    A::Font,
                    &format!("{}    \u{25be}", FACES[text.face as usize]),
                    true,
                );
                self.entry(
                    s,
                    rect(x + 194, t + step, 87, ht),
                    F::Size,
                    &text.size.to_string(),
                );
                label(s, rect(x + 289, t + step, 26, ht), "px");
                self.swatch(s, rect(x, t + 2 * step, 154, ht), text.color);
                self.toggle(
                    s,
                    rect(x + 162, t + 2 * step, 154, ht),
                    A::Shadow,
                    "Shadow",
                    text.shadow,
                );
                self.toggle(
                    s,
                    rect(x, t + 3 * step, 154, ht),
                    A::Outline,
                    &format!("Outline    {} px", text.outline),
                    text.outline > 0,
                );
                self.button(
                    s,
                    rect(x + 162, t + 3 * step, 154, ht),
                    A::Flatten,
                    "Rasterize",
                    true,
                )
            }
            _ => {
                for (i, (action, title)) in [
                    (A::Fit, "Fit layer"),
                    (A::Center, "Center"),
                    (A::Flip, "Flip horizontal"),
                    (A::Cmd(C::FlipV), "Flip vertical"),
                    (A::Cmd(C::Rotate), "Rotate 90 degrees"),
                    (A::Cmd(C::Raster), "Rasterize"),
                ]
                .into_iter()
                .enumerate()
                {
                    self.button(
                        s,
                        rect(x + i as i32 % 2 * 162, t + i as i32 / 2 * step, 154, ht),
                        action,
                        title,
                        true,
                    )
                }
                if let Content::Rect(c) = l.content {
                    self.swatch(s, rect(x, t + 3 * step, W, ht), c)
                } else {
                    label(
                        s,
                        rect(x, t + 3 * step, W, ht),
                        &format!(
                            "Document     {} x {} px     /     RGB 8",
                            self.doc.w, self.doc.h
                        ),
                    )
                }
            }
        }
    }
    fn masks(&mut self, s: &Surface, x: i32, y: i32, h: i32, l: &Layer) {
        let dy = ((h - 12) / 6).min(41);
        let ht = dy - 6;
        let y = y + 8;
        let selected = self.ws.select.is_some();
        if l.mask.is_none() {
            s.label(rect(x, y, W, dy), "Create a layer mask", FG, 15, 600, 0);
            label(
                s,
                rect(x, y + dy, W, dy),
                "White reveals pixels. Black hides them.",
            );
            self.button(
                s,
                rect(x, y + 2 * dy, 154, ht),
                A::Dock(D::Create(true)),
                "Reveal all",
                true,
            );
            self.button(
                s,
                rect(x + 162, y + 2 * dy, 154, ht),
                A::Dock(D::Create(false)),
                "Hide all",
                true,
            );
            if selected {
                self.button(
                    s,
                    rect(x, y + 3 * dy, W, ht),
                    A::Cmd(C::Mask),
                    "Mask from selection",
                    true,
                )
            } else {
                self.button(
                    s,
                    rect(x, y + 3 * dy, W, ht),
                    A::Tool(crate::editor::Tool::Lasso),
                    "Select with lasso",
                    true,
                )
            }
            return;
        }
        thumb(s, rect(x, y, 42, ht), l);
        s.label(rect(x + 51, y, 145, ht), "Layer mask", FG, 14, 600, 0);
        self.toggle(
            s,
            rect(x + 201, y, 115, ht),
            A::Dock(D::Enable),
            if l.mask_enabled {
                "Enabled"
            } else {
                "Disabled"
            },
            l.mask_enabled,
        );
        label(s, rect(x, y + dy, 86, ht), "Density");
        let bar = rect(x + 89, y + dy, 169, ht);
        track(
            s,
            bar,
            l.mask_density as f32 / 100.,
            &[0x55585c, 0xdfe1e4],
            self.slider_hot(A::Dock(D::Density)),
        );
        self.hits.push((bar, A::Dock(D::Density)));
        s.label(
            rect(x + 263, y + dy, 53, ht),
            &format!("{}%", l.mask_density),
            FG,
            13,
            500,
            2,
        );
        label(s, rect(x, y + 2 * dy, 85, ht), "Feather");
        self.value(
            s,
            rect(x + 84, y + 2 * dy, 57, ht),
            F::Feather,
            &self.inspector.feather.to_string(),
        );
        label(s, rect(x + 149, y + 2 * dy, 24, ht), "px");
        self.button(
            s,
            rect(x + 178, y + 2 * dy, 138, ht),
            A::Dock(D::Soften),
            "Soften edges",
            true,
        );
        for (j, (show, t)) in [(false, "Paint to hide"), (true, "Paint to reveal")]
            .into_iter()
            .enumerate()
        {
            self.toggle(
                s,
                rect(x + j as i32 * 162, y + 3 * dy, 154, ht),
                A::Dock(D::Paint(show)),
                t,
                self.inspector.paint == Some(show),
            )
        }
        self.button(
            s,
            rect(x, y + 4 * dy, 154, ht),
            A::Cmd(C::InvertMask),
            "Invert",
            true,
        );
        self.button(
            s,
            rect(x + 162, y + 4 * dy, 154, ht),
            A::Cmd(C::RemoveMask),
            "Remove",
            true,
        );
        self.button(
            s,
            rect(x, y + 5 * dy, W, ht),
            if selected {
                A::Cmd(C::Mask)
            } else {
                A::Dock(D::Select)
            },
            if selected {
                "Replace mask with selection"
            } else {
                "Load mask as selection"
            },
            true,
        );
    }
    fn layers(&mut self, s: &mut Surface, x: i32, top: i32, h: i32) {
        let left = x + 15;
        let compact = h < 750;
        let head = if compact { 30 } else { 35 };
        s.fill(rect(x + 1, top, DOCK - 1, head), 0x212327);
        s.label(rect(left, top, 55, head), "Layers", FG, 14, 600, 0);
        s.label(
            rect(left + 58, top, 40, head),
            &self.doc.layers.len().to_string(),
            DIM,
            13,
            500,
            0,
        );
        self.symbol(
            s,
            rect(x + 263, top, 33, head),
            A::Scroll(-1),
            "\u{e70e}",
            false,
        );
        self.symbol(
            s,
            rect(x + 299, top, 33, head),
            A::Scroll(1),
            "\u{e70d}",
            false,
        );
        let y = top + head + 5;
        if let Some(l) = self.doc.current().cloned() {
            self.button(
                s,
                rect(left, y, 115, 26),
                A::Blend,
                &format!("{}   \u{25be}", Blend::NAMES[l.blend as usize]),
                true,
            );
            label(s, rect(left + 126, y, 52, 26), "Opacity");
            let slider = rect(left + 183, y, 86, 26);
            track(
                s,
                slider,
                l.opacity as f32 / 100.,
                &[0x535861, 0x85b5e9],
                self.slider_hot(A::Opacity),
            );
            self.hits.push((slider, A::Opacity));
            s.label(
                rect(left + 274, y, 43, 26),
                &format!("{}%", l.opacity),
                FG,
                13,
                500,
                2,
            );
        }
        let top = y + 32;
        let bottom = h - if compact { 67 } else { 74 };
        let row = if bottom - top >= 246 {
            41
        } else if bottom - top < 115 {
            32
        } else {
            36
        };
        let prev = self.rows;
        self.rows = ((bottom - top) / row).max(1) as usize;
        if self.rows != prev {
            self.reveal()
        }
        self.offset = self
            .offset
            .min(self.doc.layers.len().saturating_sub(self.rows));
        self.scrollbox = rect(x, top, DOCK, bottom - top);
        for (i, index) in (0..self.doc.layers.len())
            .rev()
            .skip(self.offset)
            .take(self.rows)
            .enumerate()
        {
            let l = self.doc.layers[index].clone();
            let y = top + i as i32 * row;
            let r = rect(x + 8, y, DOCK - 16, row - 2);
            let active = index == self.doc.active;
            if active {
                s.rounded(r, 0x374d69, 0x436082, 6)
            } else if self.hover == Some(A::Pick(index)) {
                s.rounded(r, 0x35383e, 0x35383e, 6)
            }
            self.symbol(
                s,
                rect(x + 11, y + 1, 31, row - 4),
                A::Visible(index),
                if l.visible { "\u{e7b3}" } else { "\u{ed1a}" },
                false,
            );
            let icon = rect(x + 49, y + (row - 28) / 2, 35, 25);
            s.rounded(icon, 0x191b1f, 0x575b60, 4);
            match &l.content {
                Content::Text(..) => s.label(icon, "T", FG, 17, 600, 1),
                Content::Rect(c) => s.rounded(icon.inset(3), *c, *c, 3),
                Content::Raster(im) => s.blit(im, icon.inset(2), icon.inset(2)),
            }
            let pos = if l.mask.is_some() {
                let mask = rect(icon.r + 5, icon.t, 35, 25);
                thumb(s, mask, &l);
                if active && self.inspector.tab == 2 {
                    s.frame(mask.inset(-1), ACTIVE)
                }
                self.hits.push((mask, A::Dock(D::Edit(index))));
                x + 135
            } else {
                x + 95
            };
            s.label(
                rect(pos, y, x + 292 - pos, row - 2),
                &l.name,
                if !l.visible { DIM } else { FG },
                14,
                if active { 580 } else { 420 },
                0,
            );
            self.hits
                .push((rect(x + 44, y, 249, row - 2), A::Pick(index)));
            self.symbol(
                s,
                rect(x + 298, y + 2, 32, row - 6),
                A::Lock(index),
                if l.locked { "\u{e72e}" } else { "\u{e785}" },
                l.locked,
            );
        }
        if self.doc.layers.len() > self.rows {
            let n = self.doc.layers.len() as i32;
            let height = bottom - top;
            s.fill(
                rect(
                    s.w - 5,
                    top + height * self.offset as i32 / n,
                    3,
                    (height * self.rows as i32 / n).max(5),
                ),
                0x8a8e96,
            )
        }
        s.fill(rect(x, bottom, DOCK, 1), LINE);
        let fh = h - bottom - 31;
        for (i, (a, g)) in [
            (A::PaintLayer, "\u{e710}"),
            (A::Duplicate, "\u{e8c8}"),
            (A::Cmd(C::Mask), ""),
            (A::Shift(1), "\u{e74a}"),
            (A::Shift(-1), "\u{e74b}"),
            (A::Delete, "\u{e74d}"),
        ]
        .into_iter()
        .enumerate()
        {
            let r = rect(x + 12 + i as i32 * 55, bottom + 3, 44, fh - 5);
            if i == 2 {
                if self.hover == Some(a) {
                    s.rounded(r, 0x42464b, 0x42464b, 6)
                }
                let cy = (r.t + r.b) / 2;
                s.rounded(rect(r.l + 13, cy - 7, 18, 14), SUB, SUB, 4);
                s.rounded(rect(r.l + 18, cy - 4, 8, 8), PANEL, PANEL, 8);
                self.hits.push((r, a))
            } else {
                self.symbol(s, r, a, g, false)
            }
        }
    }
}
