use renart_core::{develop::resize, Image, Result};
use std::path::Path;

pub struct Apartment;
impl Apartment {
    pub fn init() -> Result<Self> {
        Ok(Self)
    }
}
#[derive(Clone)]
pub struct Frame {
    pub image: Image,
    pub size: (u32, u32),
}
pub fn read(path: &Path, edge: u32) -> Result<Frame> {
    let image = crate::io::decode(Some(path), None, true)?;
    Ok(Frame {
        size: (image.w, image.h),
        image: if edge == 0 {
            image
        } else {
            resize(&image, edge)
        },
    })
}
#[cfg(test)]
#[test]
fn oriented_preview() -> Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/surf.jpg");
    let full = read(&path, 0)?;
    let preview = read(&path, 192)?;
    assert_eq!(preview.image.w, 192);
    assert_eq!(preview.size, (full.image.w, full.image.h));
    Ok(())
}
