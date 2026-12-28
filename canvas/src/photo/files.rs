//! Catalogs store references and instructions only. Export always claims a new file.
use crate::{
    io,
    wic::{self, Frame},
    win::*,
};
use renart_core::{
    develop::{resize, Edit},
    Content, Document, Image, Layer, Result,
};
use std::{
    collections::HashSet,
    ffi::OsString,
    fs,
    io::Read,
    mem::zeroed,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
};
pub const LIMIT: usize = 10000;
const PATTERN:&str="*.jpg;*.jpeg;*.png;*.tif;*.tiff;*.bmp;*.psd;*.lyr;*.dng;*.cr2;*.cr3;*.nef;*.arw;*.orf;*.rw2;*.raf;*.heic;*.webp";
pub fn name(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
pub fn choose(h: H) -> Vec<PathBuf> {
    let filter = wide(format!(
        "Photographs and artwork\0{PATTERN}\0All files\0*.*\0"
    ));
    let mut buf = vec![0u16; 262144];
    unsafe {
        let mut d: Dialog = zeroed();
        d.size = size_of::<Dialog>() as u32;
        d.owner = h;
        d.filter = filter.as_ptr();
        d.index = 1;
        d.file = buf.as_mut_ptr();
        d.max = buf.len() as u32;
        d.flags = 0x800 | 8 | 0x80000 | 0x1000 | 0x200;
        if GetOpenFileNameW(&mut d) == 0 {
            return vec![];
        }
    }
    let mut items = buf
        .split(|c| *c == 0)
        .take_while(|s| !s.is_empty())
        .map(|s| PathBuf::from(OsString::from_wide(s)));
    let Some(first) = items.next() else {
        return vec![];
    };
    let files: Vec<_> = items.map(|p| first.join(p)).collect();
    if files.is_empty() {
        vec![first]
    } else {
        files
    }
}
#[repr(C)]
struct Browse {
    owner: H,
    root: H,
    display: *mut u16,
    title: P,
    flags: u32,
    callback: H,
    param: H,
    image: i32,
}
#[link(name = "shell32")]
extern "system" {
    fn SHBrowseForFolderW(info: *const Browse) -> H;
    fn SHGetPathFromIDListW(id: H, buf: *mut u16) -> i32;
}
#[link(name = "ole32")]
extern "system" {
    fn CoTaskMemFree(ptr: H);
}
pub fn folder(h: H, label: &str) -> Option<PathBuf> {
    let mut buf = [0u16; 32768];
    let mut display = [0u16; 260];
    let title = wide(label);
    unsafe {
        let id = SHBrowseForFolderW(&Browse {
            owner: h,
            root: 0,
            display: display.as_mut_ptr(),
            title: title.as_ptr(),
            flags: 0x51,
            callback: 0,
            param: 0,
            image: 0,
        });
        if id == 0 {
            return None;
        }
        let ok = SHGetPathFromIDListW(id, buf.as_mut_ptr());
        CoTaskMemFree(id);
        if ok == 0 {
            return None;
        }
    }
    Some(PathBuf::from(OsString::from_wide(
        &buf[..buf.iter().position(|c| *c == 0)?],
    )))
}
pub fn dropped(d: H) -> Vec<PathBuf> {
    let mut list = vec![];
    unsafe {
        let count = DragQueryFileW(d, u32::MAX, std::ptr::null_mut(), 0);
        let mut buf = vec![0u16; 32768];
        for i in 0..count.min(LIMIT as u32 + 1) {
            let n = DragQueryFileW(d, i, buf.as_mut_ptr(), buf.len() as u32);
            if n > 0 && n < buf.len() as u32 {
                list.push(PathBuf::from(OsString::from_wide(&buf[..n as usize])))
            }
        }
        DragFinish(d);
    }
    list
}
fn supported(p: &Path) -> bool {
    let ext = io::extension(p);
    PATTERN.split(';').any(|s| s[2..] == ext)
}
pub fn expand(paths: Vec<PathBuf>, existing: &[Item]) -> Result<Vec<Item>> {
    let mut seen: HashSet<_> = existing
        .iter()
        .map(|i| i.path.to_string_lossy().to_lowercase())
        .collect();
    let mut items = vec![];
    let mut add = |p: PathBuf| -> Result<()> {
        if supported(&p) && p.is_file() && seen.insert(p.to_string_lossy().to_lowercase()) {
            if seen.len() > LIMIT {
                return Err(format!("A catalog holds up to {LIMIT} photos."));
            }
            items.push(Item {
                path: p,
                edit: Edit::default(),
            })
        }
        Ok(())
    };
    for path in paths {
        let p = std::path::absolute(path).map_err(|e| e.to_string())?;
        if p.is_dir() {
            for file in fs::read_dir(p).map_err(|e| e.to_string())? {
                add(file.map_err(|e| e.to_string())?.path())?
            }
        } else {
            add(p)?
        }
    }
    if items.is_empty() {
        return Err(
            "No new supported photos. Choose other images or a folder containing photos.".into(),
        );
    }
    items.sort_by_cached_key(|i| name(&i.path).to_lowercase());
    Ok(items)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub path: PathBuf,
    pub edit: Edit,
}
pub fn read_text(p: &Path, max: u64) -> Result<String> {
    let mut data = String::new();
    fs::File::open(p)
        .and_then(|f| f.take(max + 1).read_to_string(&mut data))
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > max {
        return Err("This settings file is too large.".into());
    }
    Ok(data)
}
pub fn write(p: &Path, data: &str, ext: &str) -> Result<()> {
    if io::extension(p) != ext {
        return Err(format!("Choose a .{ext} filename."));
    }
    io::atomic(p, |tmp| fs::write(tmp, data).map_err(|e| e.to_string()))
}
pub fn save(p: &Path, items: &[Item], current: usize) -> Result<()> {
    let mut data = format!("RenART Photo 1\t{current}\n");
    for i in items {
        let path = i
            .path
            .to_str()
            .ok_or("This path cannot be represented in UTF-8.")?;
        if path.contains(['\t', '\n', '\r']) {
            return Err("Unsupported path.".into());
        }
        data.push_str(&format!("{}\t{path}\n", i.edit.encode()));
    }
    if data.len() > 16 << 20 {
        return Err("This catalog exceeds 16 MiB.".into());
    }
    write(p, &data, "rphoto")
}
pub fn load(p: &Path) -> Result<(Vec<Item>, usize)> {
    let text = read_text(p, 16 << 20)?;
    let mut lines = text.lines();
    let current = lines
        .next()
        .and_then(|l| l.strip_prefix("RenART Photo 1\t"))
        .and_then(|n| n.parse::<usize>().ok())
        .ok_or("Unknown catalog version.")?;
    let mut items = vec![];
    for line in lines {
        let (edit, path) = line.split_once('\t').ok_or("Missing catalog path.")?;
        let path = PathBuf::from(path);
        if !path.is_absolute() || !supported(&path) || items.len() >= LIMIT || line.contains('\0') {
            return Err("Invalid catalog entry.".into());
        }
        items.push(Item {
            path,
            edit: Edit::decode(edit)?,
        })
    }
    if current >= items.len() {
        return Err("Invalid catalog position.".into());
    }
    Ok((items, current))
}
pub fn recent_path() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("RenART/Photo/recent.txt"))
}
pub fn recent() -> Vec<PathBuf> {
    recent_path()
        .and_then(|p| read_text(&p, 1 << 20).ok())
        .unwrap_or_default()
        .lines()
        .map(PathBuf::from)
        .filter(|p| io::extension(p) == "rphoto")
        .take(7)
        .collect()
}
pub fn remember(recents: &mut Vec<PathBuf>, p: &Path) {
    recents.retain(|i| i != p);
    recents.insert(0, p.to_owned());
    recents.truncate(7);
    if let Some(path) = recent_path() {
        let _ = fs::create_dir_all(path.parent().unwrap());
        let text = recents
            .iter()
            .map(|p| p.to_string_lossy())
            .collect::<Vec<_>>()
            .join("\n");
        let _ = write(&path, &text, "txt");
    }
}
pub fn decode(path: &Path, edge: u32) -> Result<Frame> {
    let doc = match io::extension(path).as_str() {
        "psd" => {
            io::read_psd(path, true)
                .or_else(|_| io::read_psd(path, false))?
                .doc
        }
        "lyr" => io::open(path)?,
        _ => return wic::read(path, edge),
    };
    let size = (doc.w, doc.h);
    let img = doc.render();
    drop(doc);
    Ok(Frame {
        size,
        image: resize(&img, edge),
    })
}
pub const FORMATS: [&str; 6] = [
    "JPEG   /   Full size",
    "JPEG   /   2048 px long edge",
    "PNG   /   Full size",
    "TIFF   /   Full size",
    "PSD   /   Single layer",
    "XMP   /   Settings",
];
pub fn export(item: &Item, folder: &Path, format: usize) -> Result<PathBuf> {
    output(item, folder, format, &mut None)
}
pub fn output(
    item: &Item,
    folder: &Path,
    format: usize,
    cache: &mut Option<Result<Image>>,
) -> Result<PathBuf> {
    let ext = ["jpg", "jpg", "png", "tif", "psd", "xmp"][format];
    let base = item.path.file_stem().unwrap_or_default().to_string_lossy();
    let pic = if format == 5 {
        None
    } else {
        let mut data = cache
            .get_or_insert_with(|| {
                let src = decode(&item.path, 0)?.image;
                let r = item.edit.recipe;
                let data = r.geometry(&src);
                drop(src);
                Ok(r.grade(data))
            })
            .clone()?;
        if format == 1 {
            data = resize(&data, 2048)
        }
        Some(data)
    };
    for n in 0..10000 {
        let suffix = if n == 0 {
            String::new()
        } else {
            format!("-{n}")
        };
        let size = if format == 1 { "-2048" } else { "" };
        let dest = folder.join(format!("{base}-RenART{size}{suffix}.{ext}"));
        match fs::File::create_new(&dest) {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
            Ok(f) => drop(f),
        }
        let result = match pic {
            None => write(&dest, &item.edit.xmp(), ext),
            Some(img) if format == 4 => write_psd(img, &dest),
            Some(img) => io::export(&img, &dest),
        };
        if result.is_err() {
            let _ = fs::remove_file(&dest);
        }
        return result.map(|_| dest);
    }
    Err("Too many matching output names.".into())
}
fn write_psd(img: Image, path: &Path) -> Result<()> {
    let mut doc = Document::new(img.w, img.h)?;
    doc.add(Layer::new("Photo", Content::Raster(img)))?;
    io::save(&doc, path)
}
