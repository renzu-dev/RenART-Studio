use super::*;
fn nearest(v: f32, points: &[f32], tol: f32) -> f32 {
    points
        .iter()
        .copied()
        .filter(|p| (p - v).abs() <= tol)
        .min_by(|a, b| (a - v).abs().total_cmp(&(b - v).abs()))
        .unwrap_or(v)
}
pub(super) fn handles(r: R) -> [(i32, i32, u8); 8] {
    let x = (r.l + r.r) / 2;
    let y = (r.t + r.b) / 2;
    [
        (r.l, r.t, 5),
        (r.r, r.t, 6),
        (r.l, r.b, 9),
        (r.r, r.b, 10),
        (x, r.t, 4),
        (x, r.b, 8),
        (r.l, y, 1),
        (r.r, y, 2),
    ]
}
impl App {
    pub fn hit(&self, x: i32, y: i32) -> Option<A> {
        self.hits
            .iter()
            .rev()
            .find(|(r, _)| r.has(x, y))
            .map(|v| v.1)
    }
    pub fn hover(&mut self, a: Option<A>, _: i32, _: i32) -> bool {
        let diff = self.hot != a;
        self.hot = a;
        diff
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    pub(super) fn screen(&self, r: BoxPt) -> R {
        rect(
            self.page.l + (r.x * self.z).round() as i32,
            self.page.t + (r.y * self.z).round() as i32,
            (r.w * self.z).round() as i32,
            (r.h * self.z).round() as i32,
        )
    }
    fn point(&self, x: i32, y: i32) -> (f32, f32) {
        (
            (x - self.page.l) as f32 / self.z,
            (y - self.page.t) as f32 / self.z,
        )
    }
    fn handle(&self, x: i32, y: i32) -> Option<u8> {
        let f = self.st.frame()?;
        if f.locked || self.proof || self.tool != 0 {
            return None;
        }
        handles(self.screen(f.rect))
            .into_iter()
            .find(|(u, v, _)| (x - u).abs() <= 5 && (y - v).abs() <= 5)
            .map(|p| p.2)
    }
    pub fn cursor(&self, x: i32, y: i32) -> usize {
        match self.handle(x, y) {
            Some(5 | 10) => 32642,
            Some(6 | 9) => 32643,
            Some(1 | 2) => 32644,
            Some(_) => 32645,
            _ => match self.tool {
                1 | 2 => 32515,
                3 => 32646,
                _ => 32512,
            },
        }
    }
    pub(super) fn zoom(&mut self, x: i32, y: i32, steps: f32) {
        let mag = (self.mag * 1.18f32.powf(steps)).clamp(0.35, 6.);
        let ratio = mag / self.mag;
        for (d, mid) in [
            (0, x - (self.stage.l + self.stage.r) / 2),
            (1, y - (self.stage.t + self.stage.b) / 2),
        ] {
            self.pan[d] = mid as f32 + (self.pan[d] - mid as f32) * ratio
        }
        self.mag = mag;
        self.preview = None
    }
    pub fn wheel_at(&mut self, x: i32, y: i32, d: i16) {
        if self.home {
            return;
        }
        if self.list.has(x, y) {
            let n = self.wheel.ticks(80, d);
            self.top = self
                .top
                .saturating_add_signed(-(n as isize))
                .min(self.st.b.pages.len().saturating_sub(self.rows))
        } else if self.stage.has(x, y) {
            self.zoom(x, y, f32::from(d) / 120.)
        }
    }
    pub(super) fn begin(&mut self, x: i32, y: i32, double: bool) -> Result<()> {
        let (a, b) = self.point(x, y);
        let mut before = self.st.clone();
        let kind = if self.tool == 3 || key(32) || self.proof {
            Kind::Pan(self.pan)
        } else if self.tool == 1 || self.tool == 2 {
            if !self.page.has(x, y) {
                return Ok(());
            }
            let r = bounds(a, b, 1., 1.);
            let p = self.st.p;
            let book = &mut self.st.b;
            let i = if self.tool == 2 {
                book.add(p, r, 0xeb5648, Content::Block)
            } else if let Some((story, style, ink)) = self.thread {
                if !book.stories.contains_key(&story) {
                    return Err("Select a story again.".into());
                }
                book.add(p, r, ink, Content::Text { story, style })
            } else {
                book.text(p, r, BLACK, Style::default(), "Double-click to edit")
            };
            self.st.sel = Some(i);
            self.doc = false;
            self.invalidate();
            Kind::Draw
        } else if let Some(mask) = self.handle(x, y) {
            Kind::Resize(mask)
        } else {
            let page = &self.st.b.pages[self.st.p];
            self.st.sel = page
                .iter()
                .rposition(|f| !f.locked && f.rect.has(a, b))
                .or_else(|| page.iter().rposition(|f| f.rect.has(a, b)));
            self.doc = self.st.sel.is_none();
            let Some(f) = self.st.frame() else {
                return Ok(());
            };
            if f.locked {
                self.status = "Frame locked. Click Unlock to edit.".into();
                return Ok(());
            }
            if double && f.story().is_some() {
                return self.edit_story();
            }
            if double && matches!(f.content, Content::Photo { .. }) {
                return self.action(Replace, x, y, false);
            }
            before = self.st.clone();
            Kind::Move
        };
        self.drag = Some(Drag { before, kind, x, y });
        Ok(())
    }
    pub fn motion(&mut self, x: i32, y: i32) {
        let Some(d) = &mut self.drag else { return };
        if let Kind::Slide(i, slider) = &mut d.kind {
            let i = *i;
            let n = slider.update(x, key(16));
            if n == slider.original {
                self.st = d.before.clone();
                self.invalidate()
            } else {
                let _ = self.set(i, n as f32 / Self::factor(i));
            }
            return;
        }
        let dx = (x - d.x) as f32;
        let dy = (y - d.y) as f32;
        if matches!(d.kind, Kind::Resize(_) | Kind::Move) && dx.abs() + dy.abs() < 3. {
            self.st = d.before.clone();
            self.invalidate();
            return;
        }
        if let Kind::Pan(start) = d.kind {
            self.pan = [start[0] + dx, start[1] + dy];
            return;
        }
        let b = &d.before.b;
        let m = b.margin;
        let w = b.w;
        let h = b.h;
        let mut xs = vec![0., m, w / 2., w - m, w];
        let mut ys = vec![0., m, h / 2., h - m, h];
        for i in 1..b.columns {
            xs.push(m + (w - 2. * m) * i as f32 / b.columns as f32)
        }
        for (j, f) in b.pages[d.before.p].iter().enumerate() {
            if Some(j) != self.st.sel {
                xs.extend([f.rect.x, f.rect.x + f.rect.w]);
                ys.extend([f.rect.y, f.rect.y + f.rect.h])
            }
        }
        let tol = if self.snap && !key(16) {
            5. / self.z
        } else {
            0.
        };
        let (u, v) = (
            (x - self.page.l) as f32 / self.z,
            (y - self.page.t) as f32 / self.z,
        );
        let (sx, sy) = (nearest(u, &xs, tol), nearest(v, &ys, tol));
        let mut r = d
            .before
            .frame()
            .map(|f| f.rect)
            .unwrap_or(bounds(0., 0., 1., 1.));
        match d.kind {
            Kind::Draw => {
                let a = nearest((d.x - self.page.l) as f32 / self.z, &xs, tol);
                let b = nearest((d.y - self.page.t) as f32 / self.z, &ys, tol);
                r = bounds(
                    a.min(sx),
                    b.min(sy),
                    (sx - a).abs().max(1.),
                    (sy - b).abs().max(1.),
                )
            }
            Kind::Move => {
                if dx != 0. || dy != 0. {
                    let snap = |pos: f32, len: f32, points: &[f32]| {
                        for add in [0., len, len * 0.5] {
                            let s = nearest(pos + add, points, tol);
                            if s != pos + add {
                                return s - add;
                            }
                        }
                        pos
                    };
                    r.x = snap(r.x + dx / self.z, r.w, &xs);
                    r.y = snap(r.y + dy / self.z, r.h, &ys)
                }
            }
            Kind::Resize(mask) => {
                if mask & 1 != 0 {
                    let end = r.x + r.w;
                    r.x = sx.min(end - 1.);
                    r.w = end - r.x
                }
                if mask & 2 != 0 {
                    r.w = (sx - r.x).max(1.)
                }
                if mask & 4 != 0 {
                    let end = r.y + r.h;
                    r.y = sy.min(end - 1.);
                    r.h = end - r.y
                }
                if mask & 8 != 0 {
                    r.h = (sy - r.y).max(1.)
                }
            }
            _ => return,
        }
        if let Ok(f) = self.st.current() {
            if f.rect != r {
                f.rect = r;
                self.invalidate()
            }
        }
    }
    pub fn release(&mut self, cancel: bool) {
        let Some(d) = self.drag.take() else { return };
        if let Kind::Pan(start) = d.kind {
            if cancel {
                self.pan = start
            }
            return;
        }
        if cancel {
            self.st = d.before;
            self.invalidate();
            self.reveal();
            return;
        }
        if matches!(d.kind, Kind::Draw) {
            let f = self.st.current().unwrap();
            if f.rect.w < 5. && f.rect.h < 5. {
                f.rect.w = 190.;
                f.rect.h = if f.story().is_some() { 70. } else { 110. }
            }
            self.tool = 0;
            self.thread = None
        }
        if let Err(e) = self.finish(d.before) {
            self.status = e
        }
        self.doc = self.st.sel.is_none() || matches!(d.kind, Kind::Slide(10..=14, _));
    }
    pub(super) fn factor(i: usize) -> f32 {
        if matches!(i, 6 | 14) {
            1.
        } else {
            10.
        }
    }
    pub(super) fn range(&self, i: usize) -> Option<(f32, f32, f32)> {
        let b = &self.st.b;
        Some(match i {
            10 => (b.w, 144., 2592.),
            11 => (b.h, 144., 2592.),
            12 => (b.margin, 0., (b.w.min(b.h) * 0.45).floor()),
            13 => (b.bleed, 0., 36.),
            14 => (b.columns as f32, 1., 8.),
            _ => {
                let f = self.st.frame()?;
                let r = f.rect;
                match i {
                    0 => (r.x, -b.w, b.w),
                    1 => (r.y, -b.h, b.h),
                    2 => (r.w, 1., (b.w * 1.4).min(3000.)),
                    3 => (r.h, 1., (b.h * 1.4).min(3000.)),
                    _ => match f.content {
                        Content::Text { style: s, .. } => match i {
                            4 => (s.size, 3., 240.),
                            5 => (s.leading, 90., 300.),
                            6 => (s.columns as f32, 1., 6.),
                            7 => (s.gap, 0., 100.),
                            _ => return None,
                        },
                        Content::Photo { pan, .. } if i == 8 || i == 9 => (pan[i - 8], 0., 100.),
                        _ => return None,
                    },
                }
            }
        })
    }
    pub(super) fn track(&self, i: usize, r: R) -> Option<Slide> {
        let (v, a, b) = self.range(i)?;
        let k = Self::factor(i);
        Some(Slide::new(
            r,
            (v.clamp(a, b) * k).round() as i16,
            (a * k) as i16,
            (b * k) as i16,
        ))
    }
    fn set(&mut self, i: usize, v: f32) -> Result<()> {
        if i < 10 {
            self.unlocked()?;
        }
        let s = &mut self.st;
        match i {
            0 => s.current()?.rect.x = v,
            1 => s.current()?.rect.y = v,
            2 => s.current()?.rect.w = v,
            3 => s.current()?.rect.h = v,
            4 => s.style()?.size = v,
            5 => s.style()?.leading = v,
            6 => s.style()?.columns = v.round() as u8,
            7 => s.style()?.gap = v,
            8 | 9 => {
                if let Content::Photo { ref mut pan, .. } = s.current()?.content {
                    pan[i - 8] = v
                }
            }
            10 => s.b.w = v,
            11 => s.b.h = v,
            12 => s.b.margin = v,
            13 => s.b.bleed = v,
            14 => s.b.columns = v.round() as u8,
            _ => return Err(BAD.into()),
        }
        if matches!(i, 10 | 11) {
            s.b.margin = s.b.margin.min(s.b.w.min(s.b.h) * 0.45);
            self.fit()
        }
        self.invalidate();
        Ok(())
    }
    pub fn apply_number(&mut self, i: usize, text: &str) -> Result<()> {
        if i == usize::MAX {
            let story = self.unlocked()?.story().ok_or(BAD)?;
            self.change(|s| {
                s.b.stories.insert(story, clean(text).into());
                Ok(())
            })?;
            self.status = "Story updated.".into();
            return Ok(());
        }
        let value = text.trim().parse::<f32>().map_err(|_| "Enter a number.")?;
        let (_, mut min, mut max) = self.range(i).ok_or(BAD)?;
        if i < 2 {
            min = -5184.;
            max = 5184.
        } else if i <= 3 {
            min = 0.25;
            max = 5184.
        } else if i == 4 {
            max = 400.
        }
        if !(min..=max).contains(&value) {
            return Err(format!("Use a value from {min} to {max}."));
        }
        let before = self.st.clone();
        self.set(i, value)?;
        self.finish(before)
    }
    pub fn nudge(&mut self, i: usize, d: i16) -> Result<()> {
        let n = self.wheel.ticks(i, d);
        if n == 0 {
            return Ok(());
        }
        let (v, a, b) = self.range(i).ok_or(BAD)?;
        self.apply_number(i, &(v + n as f32).clamp(a, b).to_string())
    }
    pub(super) fn start_slider(&mut self, a: A, i: usize, x: i32, double: bool) -> Result<()> {
        let r = self.hits.iter().find(|(_, t)| *t == a).ok_or(BAD)?.0;
        if i < 10 {
            self.unlocked()?;
        }
        if a == Value(i) {
            self.field = Some((i, r, self.range(i).ok_or(BAD)?.0.to_string()));
            return Ok(());
        }
        if double {
            let v = [
                "0", "0", "150", "80", "14", "125", "1", "14", "50", "50", "612", "792", "36", "0",
                "1",
            ][i];
            return self.apply_number(i, v);
        }
        let mut slider = self.track(i, r).ok_or(BAD)?;
        let v = slider.update(x, key(16));
        let before = self.st.clone();
        if v != slider.original {
            self.set(i, v as f32 / Self::factor(i))?
        }
        self.drag = Some(Drag {
            before,
            kind: Kind::Slide(i, slider),
            x,
            y: 0,
        });
        Ok(())
    }
}
