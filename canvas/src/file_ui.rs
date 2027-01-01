//! Common file dialogs, bounded project reads and per-editor recent lists.
#[cfg(windows)]
use std::os::windows::ffi::OsStringExt;
use crate::{io, win::*};
use renart_core::Result;
use std::{
    ffi::OsString,
    fs,
    io::Read,
    mem::zeroed,
    
    path::{Path, PathBuf},
};
pub fn name(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
pub fn choose(h: H, label: &str, pattern: &str) -> Vec<PathBuf> {
    let filter = wide(format!("{label}\0{pattern}\0All files\0*.*\0"));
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
pub fn dropped(d: H) -> Vec<PathBuf> {
    let mut list = vec![];
    unsafe {
        let count = DragQueryFileW(d, u32::MAX, std::ptr::null_mut(), 0);
        let mut buf = vec![0u16; 32768];
        for i in 0..count.min(10000 + 1) {
            let n = DragQueryFileW(d, i, buf.as_mut_ptr(), buf.len() as u32);
            if n > 0 && n < buf.len() as u32 {
                list.push(PathBuf::from(OsString::from_wide(&buf[..n as usize])))
            }
        }
        DragFinish(d);
    }
    list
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
fn recent_path(app: &str) -> Option<PathBuf> {
    Some(PathBuf::from(crate::win::data_root()?).join(format!("RenART/{app}/recent.txt")))
}
pub fn recent(app: &str, ext: &str) -> Vec<PathBuf> {
    recent_path(app)
        .and_then(|p| read_text(&p, 1 << 20).ok())
        .unwrap_or_default()
        .lines()
        .map(PathBuf::from)
        .filter(|p| io::extension(p) == ext)
        .take(7)
        .collect()
}
pub fn remember(app: &str, recents: &mut Vec<PathBuf>, p: &Path) {
    recents.retain(|i| i != p);
    recents.insert(0, p.to_owned());
    recents.truncate(7);
    if let Some(path) = recent_path(app) {
        let _ = fs::create_dir_all(path.parent().unwrap());
        let text = recents
            .iter()
            .map(|p| p.to_string_lossy())
            .collect::<Vec<_>>()
            .join("\n");
        let _ = write(&path, &text, "txt");
    }
}
