//! Publication geometry, composition and cross-page stories in PostScript points.
use crate::{Image, Result};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::Arc,
};
mod file;
pub mod idml;
mod pdf;
#[cfg(test)]
mod tests;
pub const MAX_PAGES: usize = 128;
pub const MAX_FRAMES: usize = 1500;
pub const BAD: &str = "Invalid or unsupported publication.";
pub const LIMIT: &str = "Use up to 128 pages, 1,500 frames, 1 MiB of text and 96 MiB of artwork.";
pub const FONTS: [&str; 3] = ["Arial", "Times New Roman", "Courier New"];
pub const PRESETS: [(&str, f32, f32); 5] = [
    ("A4", 595.28, 841.89),
    ("US Letter", 612., 792.),
    ("A5", 419.53, 595.28),
    ("Square", 720., 720.),
    ("Landscape", 960., 540.),
];
pub const BLACK: u32 = 0x132127;
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    pub face: u8,
    pub bold: bool,
    pub size: f32,
    pub leading: f32,
    pub align: u8,
    pub columns: u8,
    pub gap: f32,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            face: 0,
            bold: false,
            size: 14.,
            leading: 125.,
            align: 0,
            columns: 1,
            gap: 14.,
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    Block,
    Photo {
        image: Image,
        fill: bool,
        pan: [f32; 2],
    },
    Text {
        story: u32,
        style: Style,
    },
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoxPt {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
pub fn bounds(x: f32, y: f32, w: f32, h: f32) -> BoxPt {
    BoxPt { x, y, w, h }
}
impl BoxPt {
    pub fn has(self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x <= self.x + self.w && y <= self.y + self.h
    }
    pub fn fit(self, im: &Image, fill: bool, pan: [f32; 2]) -> Self {
        let x = self.w / im.w as f32;
        let y = self.h / im.h as f32;
        let k = if fill { x.max(y) } else { x.min(y) };
        let (w, h) = (im.w as f32 * k, im.h as f32 * k);
        bounds(
            self.x + (self.w - w) * pan[0] / 100.,
            self.y + (self.h - h) * pan[1] / 100.,
            w,
            h,
        )
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub id: u32,
    pub rect: BoxPt,
    pub ink: u32,
    pub locked: bool,
    pub content: Content,
}
impl Frame {
    pub fn story(&self) -> Option<u32> {
        if let Content::Text { story, .. } = self.content {
            Some(story)
        } else {
            None
        }
    }
    pub fn label(&self) -> &'static str {
        match self.content {
            Content::Text { .. } => "Text",
            Content::Block => "Rectangle",
            Content::Photo { .. } => "Picture",
        }
    }
    pub fn image_rect(&self) -> Option<(BoxPt, &Image)> {
        if let Content::Photo { image, fill, pan } = &self.content {
            Some((self.rect.fit(image, *fill, *pan), image))
        } else {
            None
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    pub w: f32,
    pub h: f32,
    pub margin: f32,
    pub bleed: f32,
    pub columns: u8,
    pub numbers: bool,
    pub pages: Vec<Vec<Frame>>,
    pub stories: BTreeMap<u32, Arc<str>>,
}
pub fn clean(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\t', "    ")
        .chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .collect()
}
impl Book {
    pub fn new(w: f32, h: f32) -> Self {
        Self {
            w,
            h,
            margin: 36.,
            bleed: 0.,
            columns: 1,
            numbers: false,
            pages: vec![vec![]],
            stories: BTreeMap::new(),
        }
    }
    pub fn items(&self) -> impl Iterator<Item = &Frame> {
        self.pages.iter().flatten()
    }
    pub fn next(&self) -> u32 {
        self.items()
            .map(|f| f.id)
            .chain(self.stories.keys().copied())
            .max()
            .unwrap_or(0)
            + 1
    }
    pub fn add(&mut self, pg: usize, rect: BoxPt, ink: u32, content: Content) -> usize {
        let id = self.next();
        self.pages[pg].push(Frame {
            id,
            rect,
            ink,
            locked: false,
            content,
        });
        self.pages[pg].len() - 1
    }
    pub fn text(&mut self, pg: usize, r: BoxPt, ink: u32, style: Style, value: &str) -> usize {
        let story = self.next();
        let i = self.add(pg, r, ink, Content::Text { story, style });
        self.stories.insert(story, clean(value).into());
        i
    }
    pub fn prune(&mut self) {
        let used: HashSet<_> = self.items().filter_map(Frame::story).collect();
        self.stories.retain(|k, _| used.contains(k));
    }
    pub fn duplicate(&mut self, p: usize, i: usize) -> usize {
        let mut f = self.pages[p][i].clone();
        f.rect.x += 12.;
        f.rect.y += 12.;
        f.locked = false;
        f.id = self.next();
        if let Content::Text { ref mut story, .. } = f.content {
            self.stories.insert(f.id, self.stories[story].clone());
            *story = f.id;
        }
        self.pages[p].push(f);
        self.pages[p].len() - 1
    }
    pub fn duplicate_page(&mut self, p: usize) {
        let mut page = self.pages[p].clone();
        let next = self.next();
        let mut remap = HashMap::new();
        let mut ids: Vec<_> = page.iter().map(|f| f.id).collect();
        ids.sort_unstable();
        for f in &mut page {
            f.id = next + ids.binary_search(&f.id).unwrap() as u32;
            if let Content::Text { ref mut story, .. } = f.content {
                let new = *remap.entry(*story).or_insert(f.id);
                self.stories.insert(new, self.stories[story].clone());
                *story = new;
            }
        }
        self.pages.insert(p + 1, page);
    }
    pub fn validate(&self) -> Result<()> {
        if self.pages.is_empty()
            || self.pages.len() > MAX_PAGES
            || self.items().count() > MAX_FRAMES
            || self.stories.len() > MAX_FRAMES
        {
            return Err(LIMIT.into());
        }
        if !(144. ..=2592.).contains(&self.w)
            || !(144. ..=2592.).contains(&self.h)
            || !(0. ..=self.w.min(self.h) * 0.45).contains(&self.margin)
            || !(0. ..=36.).contains(&self.bleed)
            || !(1..=8).contains(&self.columns)
        {
            return Err(BAD.into());
        }
        let mut ids = HashSet::new();
        let mut images = HashSet::new();
        let mut bytes = 0;
        for f in self.items() {
            let r = f.rect;
            if !ids.insert(f.id)
                || f.id == 0
                || f.id > 10_000_000
                || !(r.x.abs() <= 5184. && r.y.abs() <= 5184.)
                || !(0.25..=5184.).contains(&r.w)
                || !(0.25..=5184.).contains(&r.h)
                || f.ink > 0xffffff
            {
                return Err(BAD.into());
            }
            match &f.content {
                Content::Text { story, style: s } => {
                    if !self.stories.contains_key(story)
                        || s.face >= 3
                        || s.align > 2
                        || !(3. ..=400.).contains(&s.size)
                        || !(90. ..=300.).contains(&s.leading)
                        || !(1..=6).contains(&s.columns)
                        || !(0. ..=100.).contains(&s.gap)
                    {
                        return Err(BAD.into());
                    }
                }
                Content::Photo { image, pan, .. } => {
                    if crate::area(image.w, image.h)? != image.pixels.len()
                        || !pan.iter().all(|v| (0. ..=100.).contains(v))
                    {
                        return Err(BAD.into());
                    }
                    if images.insert(Arc::as_ptr(&image.pixels)) {
                        bytes += image.bytes()
                    }
                }
                _ => {}
            }
        }
        if bytes > 96 << 20 || self.stories.values().map(|s| s.len()).sum::<usize>() > 1 << 20 {
            return Err(LIMIT.into());
        }
        for (k, s) in &self.stories {
            if *k == 0 || *k > 10_000_000 || s.len() > 32760 || s.contains('\0') {
                return Err(
                    "A story must contain at most 32,760 UTF-8 bytes and no null characters."
                        .into(),
                );
            }
        }
        Ok(())
    }
    /// Reading order follows pages, then frame creation order, independent of paint order.
    pub fn compose(&self, mut advance: impl FnMut(Style, char) -> f32) -> Flow {
        let mut flow = Flow::default();
        let mut offsets = HashMap::new();
        let mut tails = BTreeMap::new();
        for (p, page) in self.pages.iter().enumerate() {
            let mut frames: Vec<_> = page.iter().filter(|f| f.story().is_some()).collect();
            frames.sort_by_key(|f| f.id);
            for f in frames {
                let Content::Text { story, style: s } = f.content else {
                    continue;
                };
                let Some(text) = self.stories.get(&story) else {
                    continue;
                };
                let at = offsets.entry(story).or_insert(0usize);
                let r = f.rect;
                let cw = (r.w + s.gap) / s.columns as f32 - s.gap;
                let leap = s.size * s.leading / 100.;
                let run = flow.frames.entry(f.id).or_default();
                run.start = *at;
                'cols: for col in 0..s.columns {
                    let mut y = 0.;
                    while y + s.size <= r.h + 0.001 && *at < text.len() {
                        let mut width = 0.;
                        let mut end = *at;
                        let mut next = *at;
                        let mut space = None;
                        for (i, ch) in text[*at..].char_indices() {
                            let j = *at + i;
                            if ch == '\n' {
                                next = j + 1;
                                break;
                            }
                            if ch == ' ' && j > *at {
                                space = Some((j, j + 1, width))
                            }
                            let dx = advance(s, ch) * s.size;
                            if width + dx > cw + 0.001 {
                                if let Some((stop, resume, w)) = space {
                                    end = stop;
                                    next = resume;
                                    width = w;
                                }
                                break;
                            }
                            width += dx;
                            end = j + ch.len_utf8();
                            next = end;
                        }
                        if next == *at {
                            break 'cols;
                        }
                        let align = [0., 0.5, 1.][s.align as usize];
                        let line = &text[*at..end];
                        if !run.non_latin && line.chars().any(|c| pdf::byte(c).is_none()) {
                            run.non_latin = true
                        }
                        run.lines.push(Line {
                            x: r.x + (cw + s.gap) * col as f32 + (cw - width) * align,
                            y: r.y + y + s.size * 0.8,
                            range: *at..end,
                        });
                        *at = next;
                        y += leap;
                    }
                }
                run.end = *at;
                tails.insert(story, (p, f.id));
            }
        }
        for (id, (p, f)) in tails {
            if offsets[&id] < self.stories[&id].len() {
                flow.overflow.push((p, f));
            }
        }
        flow
    }
}
#[derive(Debug)]
pub struct Line {
    pub x: f32,
    pub y: f32,
    pub range: std::ops::Range<usize>,
}
#[derive(Default, Debug)]
pub struct Run {
    pub lines: Vec<Line>,
    pub start: usize,
    pub end: usize,
    pub non_latin: bool,
}
#[derive(Default, Debug)]
pub struct Flow {
    pub frames: HashMap<u32, Run>,
    pub overflow: Vec<(usize, u32)>,
}
impl Flow {
    pub fn checks(&self, book: &Book) -> Vec<(usize, u32, &'static str)> {
        let mut list: Vec<_> = self
            .overflow
            .iter()
            .map(|&(p, id)| (p, id, "Overset text"))
            .collect();
        for (p, page) in book.pages.iter().enumerate() {
            for f in page {
                if self.frames.get(&f.id).is_some_and(|r| r.non_latin) {
                    list.push((p, f.id, "Outside PDF Latin set"))
                }
                if let Some((r, im)) = f.image_rect() {
                    if im.w as f32 * 72. / r.w < 144. {
                        list.push((p, f.id, "Image below 144 ppi"))
                    }
                }
                let r = f.rect;
                if r.x + r.w <= 0. || r.y + r.h <= 0. || r.x >= book.w || r.y >= book.h {
                    list.push((p, f.id, "Frame outside trim"))
                }
            }
        }
        list
    }
}
