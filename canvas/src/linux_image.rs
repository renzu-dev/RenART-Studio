// GdkPixbuf owns the decoder. Copy its rows into the engine's straight-alpha ARGB storage.
extern "C" {
    fn renart_decode(path: P, bytes: *const u8, len: usize, size: *mut u32) -> H;
    fn renart_pixels(handle: H, dst: *mut u32);
    fn renart_release(handle: H);
    fn renart_encode(path: P, src: *const u32, w: u32, h: u32, kind: i32) -> i32;
}

pub fn decode(path: Option<&Path>, bytes: Option<&[u8]>, photo: bool) -> Result<Image> {
    let file = path.map(wide);
    let mut size = [0; 2];
    let handle = unsafe {
        renart_decode(
            file.as_ref().map_or(std::ptr::null(), |v| v.as_ptr()),
            bytes.map_or(std::ptr::null(), |v| v.as_ptr()),
            bytes.map_or(0, |v| v.len()),
            size.as_mut_ptr(),
        )
    };
    if handle == 0 {
        return Err("Could not decode this image. Try a PNG, JPEG or TIFF up to 64 MP.".into());
    }
    let [w, h] = size;
    let result = (|| {
        let count = if photo {
            if w > 16384 || h > 16384 || w == 0 || h == 0 || w as u64 * h as u64 > 64_000_000 {
                return Err("Photo accepts up to 64 MP and 16,384 pixels per side.".into());
            }
            (w * h) as usize
        } else {
            renart_core::area(w, h)?
        };
        let mut data = vec![0; count];
        unsafe { renart_pixels(handle, data.as_mut_ptr()) };
        Ok(Image { w, h, pixels: data.into() })
    })();
    unsafe { renart_release(handle) };
    result
}
pub fn load(path: &Path) -> Result<Image> {
    decode(Some(path), None, false)
}
pub fn memory_image(bytes: &[u8]) -> Result<Image> {
    decode(None, Some(bytes), false)
}
pub fn paste(_hwnd: H) -> Result<Image> {
    decode(None, None, false)
}
fn export_to(image: &Image, file: &Path, jpeg: bool, tiff: bool) -> Result<()> {
    if image.w as u64 * image.h as u64 != image.pixels.len() as u64 {
        return Err("Invalid image dimensions.".into());
    }
    let ok = unsafe {
        renart_encode(wide(file).as_ptr(), image.pixels.as_ptr(), image.w, image.h, jpeg as i32 + 2 * tiff as i32)
    };
    if ok == 0 {
        return Err("Could not encode this file. Check the image format and destination.".into());
    }
    Ok(())
}
