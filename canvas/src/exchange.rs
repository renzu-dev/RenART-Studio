use crate::io;
use renart_core::{exchange, Document, Image, Result};
use std::{
    fs,
    io::{self as stdio, BufWriter, Write},
    path::{Path, PathBuf},
};
pub(crate) struct TemporaryPng(PathBuf);
impl Drop for TemporaryPng {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
        if let Some(dir) = self.0.parent() {
            let _ = fs::remove_dir(dir);
        }
    }
}
impl TemporaryPng {
    pub(crate) fn create() -> stdio::Result<Self> {
        let id = std::process::id();
        for n in 0..128 {
            let dir = std::env::temp_dir().join(format!("renart-export-{id}-{n}"));
            match fs::create_dir(&dir) {
                Ok(()) => return Ok(Self(dir.join("layer.png"))),
                Err(e) if e.kind() == stdio::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(stdio::Error::other("Could not create a temporary folder."))
    }
    pub(crate) fn encode(&self, im: &Image) -> stdio::Result<Vec<u8>> {
        io::export(im, &self.0).map_err(stdio::Error::other)?;
        fs::read(&self.0)
    }
}
fn encode(d: &Document, p: &Path, tmp: &Path) -> stdio::Result<()> {
    let mut w = BufWriter::new(fs::File::create(tmp)?);
    match io::extension(p).as_str() {
        "xmp" => exchange::xmp(d, &mut w)?,
        "otio" => {
            let asset = p.with_extension("otio.png");
            let name = asset.file_name().unwrap_or_default().to_string_lossy();
            exchange::otio(&name, &mut w)?;
            w.flush()?;
            let scratch = TemporaryPng::create()?;
            let bytes = scratch.encode(&d.render())?;
            let mut file = fs::File::create_new(&asset).map_err(|e| {
                if e.kind() == stdio::ErrorKind::AlreadyExists {
                    stdio::Error::other(
                        "The companion .otio.png file already exists. Choose a different name.",
                    )
                } else {
                    e
                }
            })?;
            if let Err(e) = file.write_all(&bytes) {
                drop(file);
                let _ = fs::remove_file(asset);
                return Err(e);
            }
        }
        ext => {
            let scratch = TemporaryPng::create()?;
            let mut png = |im: &Image| scratch.encode(im);
            match ext {
                "ora" => exchange::openraster(d, &mut w, &mut png)?,
                "svg" => exchange::svg(d, &mut w, &mut png)?,
                "json" => exchange::lottie(d, &mut w, &mut png)?,
                _ => return Err(stdio::Error::other("Unknown exchange format.")),
            }
        }
    }
    w.flush()
}
pub fn write(d: &Document, p: &Path) -> Result<()> {
    if io::extension(p) == "xmp" && p.exists() {
        return Err("Choose a new name to protect existing XMP metadata.".into());
    }
    io::atomic(p, |tmp| encode(d, p, tmp).map_err(|e| e.to_string()))
}
