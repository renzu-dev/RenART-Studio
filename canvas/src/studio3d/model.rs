use super::*;

impl Edit {
    pub(super) fn ids(&self) -> Selection {
        let mut all = self.others;
        if let Some(i) = self.id {
            if !all.contains(i) {
                all.toggle(i)
            }
        }
        all
    }
    pub(super) fn focus(&mut self, id: Option<usize>) {
        self.id = id;
        self.others = Selection::default();
        self.face = None;
        self.vertex = None;
    }
    pub(super) fn select(&mut self, i: usize, toggle: bool) {
        if i >= self.scene.objects.len() {
            return;
        }
        if !toggle {
            self.focus(Some(i));
            return;
        }
        let mut ids = self.ids();
        ids.toggle(i);
        let active = if ids.contains(i) {
            Some(i)
        } else {
            self.id
                .filter(|&id| ids.contains(id))
                .or_else(|| ids.indices().last())
        };
        self.focus(active);
        if let Some(id) = active {
            ids.toggle(id)
        }
        self.others = ids
    }
    pub(super) fn many(&mut self, mut apply: impl FnMut(&mut Object)) -> Result<()> {
        if self.id.is_none() {
            return Err("Select at least one object.".into());
        }
        for id in self.ids().indices() {
            apply(&mut self.scene.objects[id])
        }
        Ok(())
    }
    pub(super) fn pivot(&self, face: bool, vertex: bool) -> Option<V> {
        let o = self.obj()?;
        if vertex {
            return Some(o.world(*o.mesh.points.get(self.vertex?)?));
        }
        if face {
            return Some(o.world(o.mesh.center(self.face?)));
        }
        let ids = self.ids();
        Some(
            ids.indices()
                .fold(ZERO, |p, i| p + self.scene.objects[i].pos)
                * (1. / ids.count() as f32),
        )
    }
    pub(super) fn duplicate(&mut self) -> Result<()> {
        let ids = self.ids();
        if ids.count() + self.scene.objects.len() > MAX_OBJECTS {
            return Err(LIMIT.into());
        }
        if ids.count() == 0 {
            return Err("Select an object to duplicate.".into());
        }
        let base = self.scene.objects.len();
        for i in ids.indices() {
            let mut o = self.scene.objects[i].clone();
            o.name = format!("{} copy", o.name.chars().take(94).collect::<String>());
            o.pos.0 += 0.4;
            self.scene.objects.push(o)
        }
        self.focus(Some(base));
        self.others = (base + 1..self.scene.objects.len()).collect();
        Ok(())
    }
    pub(super) fn delete(&mut self) {
        let ids = self.ids();
        let mut i = 0;
        self.scene.objects.retain(|_| {
            let keep = !ids.contains(i);
            i += 1;
            keep
        });
        let next = self
            .id
            .and_then(|i| self.scene.objects.len().checked_sub(1).map(|j| j.min(i)));
        self.focus(next)
    }
    pub(super) fn divide(&mut self, smooth: bool) -> Result<()> {
        let ids = self.ids();
        if ids.count() == 0 {
            return Err("Choose a mesh to subdivide.".into());
        }
        let total: usize = self
            .scene
            .objects
            .iter()
            .enumerate()
            .map(|(i, o)| {
                if ids.contains(i) {
                    o.mesh.faces.iter().map(|f| f.count() * 2).sum()
                } else {
                    o.mesh.triangles()
                }
            })
            .sum();
        if total > MAX_TRIS {
            return Err(LIMIT.into());
        }
        for id in ids.indices() {
            let o = &mut self.scene.objects[id];
            o.mesh = Arc::new(o.mesh.subdivided(smooth)?);
            o.smooth |= smooth
        }
        self.face = None;
        self.vertex = None;
        Ok(())
    }
    pub(super) fn align(&mut self, axis: usize, space: bool) -> Result<()> {
        let mut bounds: Vec<_> = self
            .ids()
            .indices()
            .map(|i| {
                let (a, b) = self.scene.objects[i].bounds();
                (i, (a.get(axis) + b.get(axis)) * 0.5)
            })
            .collect();
        if bounds.len() < if space { 3 } else { 2 } {
            return Err("Align at least two objects or distribute at least three.".into());
        }
        bounds.sort_by(|a, b| a.1.total_cmp(&b.1));
        let start = bounds[0].1;
        let end = bounds.last().unwrap().1;
        let target = bounds.iter().find(|(i, _)| Some(*i) == self.id).unwrap().1;
        for (k, &(i, v)) in bounds.iter().enumerate() {
            let to = if space {
                start + (end - start) * k as f32 / (bounds.len() - 1) as f32
            } else {
                target
            };
            let p = &mut self.scene.objects[i].pos;
            p.set(axis, p.get(axis) + (to - v))
        }
        Ok(())
    }
}
/// The drag is always evaluated from the mouse-down snapshot. Scaling a
/// selection changes spacing around the shared pivot and each local scale.
impl Drag {
    pub(super) fn transform(
        &self,
        edit: &mut Edit,
        face: bool,
        vertex: bool,
        height: f32,
        delta: (f32, f32),
    ) {
        let Some(pivot) = self.start.pivot(face, vertex) else {
            return;
        };
        let cam = self.start.scene.camera;
        let (dx, dy) = delta;
        let axis = self.axis.or_else(|| (0..3).find(|&i| key(88 + i as i32)));
        let [right, up, back] = cam.axes();
        let depth = if cam.ortho {
            1.
        } else {
            ((cam.eye() - pivot).dot(back) / cam.distance).max(0.01)
        };
        let mut translate = ZERO;
        let mut angles = ZERO;
        let mut scale = ONE;
        let snap = key(17);
        match self.kind {
            2 => {
                let v = cam.plane(dx, dy, height) * depth;
                translate = if let Some(i) = axis {
                    let a = AXES[i];
                    let k = a.dot(right).powi(2) + a.dot(up).powi(2);
                    if k > 0.02 {
                        a * (a.dot(v) / k)
                    } else {
                        a * (-dy * cam.height() * depth / height.max(1.))
                    }
                } else {
                    v
                };
                if snap {
                    for i in 0..3 {
                        if axis.is_none_or(|j| j == i) {
                            translate.set(
                                i,
                                ((pivot.get(i) + translate.get(i)) * 10.).round() * 0.1
                                    - pivot.get(i),
                            )
                        }
                    }
                }
            }
            3 => {
                let n = (dx - dy) * 0.5;
                angles = AXES[axis.unwrap_or(1)] * if snap { (n / 15.).round() * 15. } else { n }
            }
            _ => {
                let factor = ((dx - dy) * 0.009).exp().clamp(0.001, 1000.);
                if let Some(i) = axis {
                    scale.set(i, factor)
                } else {
                    scale = ONE * factor
                }
            }
        }
        let update = |p: V| pivot + ((p - pivot) * scale).rotate(angles) + translate;
        if face || vertex {
            let o = self.start.obj().unwrap();
            let dest = edit.selected().unwrap();
            let m = dest.edit();
            let mut set = |i: usize| {
                let p = o.mesh.points[i];
                let v = o.world(p);
                m.points[i] = p + o.local_delta(update(v) - v)
            };
            if vertex {
                set(self.start.vertex.unwrap())
            } else {
                for &i in o.mesh.faces[self.start.face.unwrap()].vertices() {
                    set(i)
                }
            }
        } else {
            for i in self.start.ids().indices() {
                let src = &self.start.scene.objects[i];
                let o = &mut edit.scene.objects[i];
                o.pos = update(src.pos);
                o.rotation = if angles == ZERO {
                    src.rotation
                } else {
                    src.rotation.rotated_basis(angles)
                };
                o.scale = src.scale * scale;
                for j in 0..3 {
                    o.scale.set(j, o.scale.get(j).clamp(0.001, 10000.))
                }
            }
        }
    }
}
impl App {
    pub(super) fn pick_at(&mut self, x: i32, y: i32, toggle: bool) {
        let r = self.stage;
        let result = pick(
            &self.edit.scene,
            (x - r.l) as f32 / r.w() as f32,
            (y - r.t) as f32 / r.h() as f32,
            r.w() as f32 / r.h() as f32,
        );
        if let Some((i, f)) = result {
            let multi = toggle && !self.face_mode && !self.points;
            self.edit.select(i, multi);
            if !multi {
                self.edit.face = Some(f)
            }
            self.reveal();
            if self.face_mode || self.points {
                self.tab = 0
            }
            if self.points {
                let o = &self.edit.scene.objects[i];
                let c = self.edit.scene.camera;
                self.edit.vertex = o.mesh.faces[f]
                    .vertices()
                    .iter()
                    .copied()
                    .filter_map(|v| {
                        let (a, b) =
                            c.project(o.world(o.mesh.points[v]), r.w() as f32, r.h() as f32)?;
                        Some((v, (a - (x - r.l) as f32).hypot(b - (y - r.t) as f32)))
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|p| p.0)
            }
        } else if !toggle {
            self.edit.focus(None)
        }
    }
}
