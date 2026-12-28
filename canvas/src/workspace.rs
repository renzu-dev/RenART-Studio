use crate::{
    editor::{Editor, Field, Tool},
    io,
    win::*,
};
use renart_core::{tools::Point, Document, Image, Mask, Result};
use std::{
    fs,
    path::{Path, PathBuf},
};
pub const PRESETS: [(&str, u32, u32); 5] = [
    ("Thumbnail", 1280, 720),
    ("Full HD", 1920, 1080),
    ("Square", 1080, 1080),
    ("Portrait", 1080, 1350),
    ("Vertical", 1080, 1920),
];
pub const PRESET_MENU: [&str; 6] = [
    "Thumbnail        1280 x 720",
    "Full HD             1920 x 1080",
    "Square             1080 x 1080",
    "Portrait             1080 x 1350",
    "Vertical             1080 x 1920",
    "Custom size...",
];
pub struct Workspace {
    pub home: bool,
    pub opened: bool,
    pub splash: Option<Image>,
    pub recent: Vec<PathBuf>,
    pub db: Option<PathBuf>,
    pub custom: R,
    pub select: Option<Mask>,
    pub path: Vec<Point>,
    pub bg: u32,
    pub strength: u8,
    pub hard: u8,
    pub tolerance: u8,
    pub clone_from: Option<Point>,
    pub offset: Point,
    pub source: Option<Image>,
    pub rulers: bool,
    pub guides: bool,
    pub edge: Vec<Point>,
}
impl Workspace {
    pub fn new(h: H) -> Self {
        let db = if h == 0 || cfg!(test) {
            None
        } else {
            std::env::var_os("LOCALAPPDATA")
                .map(|v| PathBuf::from(v).join("RenART/Canvas/recent.txt"))
        };
        let mut ws = Self {
            home: true,
            opened: false,
            splash: None,
            recent: vec![],
            db,
            custom: R::default(),
            select: None,
            path: vec![],
            bg: 0xffffffff,
            strength: 100,
            hard: 80,
            tolerance: 24,
            clone_from: None,
            offset: (0, 0),
            source: None,
            rulers: true,
            guides: false,
            edge: vec![],
        };
        ws.reload();
        ws
    }
    pub fn reload(&mut self) {
        if let Some(ref f) = self.db {
            if let Ok(data) = fs::read_to_string(f) {
                self.recent = data
                    .lines()
                    .filter(|s| !s.is_empty())
                    .take(8)
                    .map(PathBuf::from)
                    .collect()
            }
        }
    }
    fn persist(&self) {
        if let Some(path) = &self.db {
            if let Some(dir) = path.parent() {
                let _ = fs::create_dir_all(dir);
            }
            let buf = self
                .recent
                .iter()
                .map(|p| p.to_string_lossy())
                .collect::<Vec<_>>()
                .join("\n");
            let _ = io::atomic(path, |tmp| {
                fs::write(tmp, buf.as_bytes()).map_err(|e| e.to_string())
            });
        }
    }
    pub fn remember(&mut self, p: &Path) {
        let p = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
        self.recent.retain(|q| {
            !q.to_string_lossy()
                .eq_ignore_ascii_case(&p.to_string_lossy())
        });
        self.recent.insert(0, p);
        self.recent.truncate(8);
        self.persist();
    }
    pub fn clear(&mut self) {
        self.recent.clear();
        self.persist()
    }
    pub fn reset(&mut self) {
        self.home = false;
        self.opened = true;
        self.splash = None;
        self.clone_from = None;
        self.source = None;
        self.deselect();
    }
    pub fn deselect(&mut self) {
        self.select = None;
        self.path.clear();
        self.edge.clear();
    }
    pub fn set(&mut self, m: Mask) {
        self.deselect();
        let mut step = 1;
        let mut idx = 0;
        for (i, &v) in m.values.iter().enumerate() {
            if v == 0 {
                continue;
            }
            let x = i as u32 % m.w;
            let y = i as u32 / m.w;
            if x == 0
                || y == 0
                || m.get(x + 1, y) == 0
                || m.get(x, y + 1) == 0
                || m.get(x - 1, y) == 0
                || m.get(x, y - 1) == 0
            {
                if idx % step == 0 {
                    self.edge.push((x as i32, y as i32));
                }
                idx += 1;
                if self.edge.len() > 65536 {
                    self.edge = self.edge.iter().step_by(2).copied().collect();
                    step *= 2
                }
            }
        }
        self.select = Some(m)
    }
}
impl Editor {
    pub fn blank(&mut self, mut d: Document) -> Result<()> {
        let pixels = Image::new(d.w, d.h, 0)?;
        d.add(renart_core::Layer::new(
            "Layer 1",
            renart_core::Content::Raster(pixels),
        ))?;
        self.replace(d, None, "Untitled".into());
        Ok(())
    }
    pub fn preset(&mut self, i: usize) -> Result<()> {
        if let Some(&(_, w, h)) = PRESETS.get(i) {
            if self.confirm()? {
                self.blank(Document::new(w, h)?)?;
                self.tool = Tool::Move;
            }
        } else {
            self.enter(Field::Custom)?
        }
        Ok(())
    }
}
