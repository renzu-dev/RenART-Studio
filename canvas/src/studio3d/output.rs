use crate::{exchange::TemporaryPng, io};
use renart_core::{
    scene::{self, *},
    Content, Document, Image, Layer, Result,
};
use std::{fs, io::Read, path::Path};

pub fn open(p: &Path) -> Result<Scene> {
    let mut bytes = Vec::new();
    fs::File::open(p)
        .and_then(|f| f.take((128 << 20) + 1).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    if bytes.len() > 128 << 20 {
        return Err("Use a scene file under 128 MiB.".into());
    }
    match io::extension(p).as_str() {
        "r3d" => scene::read(&bytes),
        "obj" => from_obj(std::str::from_utf8(&bytes).map_err(|_| BAD)?),
        "glb" | "gltf" => gltf::decode(&bytes, io::memory_image),
        _ => Err("Open an R3D, GLB, embedded glTF or OBJ model.".into()),
    }
}
pub fn texture(p: &Path) -> Result<Image> {
    if matches!(io::extension(p).as_str(), "psd" | "lyr") {
        Ok(io::open(p)?.render())
    } else {
        io::load(p)
    }
}
pub fn save(s: &Scene, path: &Path, size: (u32, u32), transparent: bool) -> Result<()> {
    let ext = io::extension(path);
    let bytes = match ext.as_str() {
        "r3d" => scene::write(s)?,
        "glb" | "gltf" => {
            let png = TemporaryPng::create().map_err(|e| e.to_string())?;
            gltf::encode(s, ext == "glb", |im| png.encode(im))?
        }
        "obj" => obj(s)?.into_bytes(),
        "png" | "psd" | "jpg" | "lyr" => {
            let im = scene::render(
                s,
                size.0,
                size.1,
                View {
                    transparent: transparent && ext != "jpg",
                    ..View::default()
                },
                Quality::Final,
            )?;
            if ext == "png" || ext == "jpg" {
                return io::export(&im, path);
            }
            let mut d = Document::new(im.w, im.h)?;
            d.add(Layer::new("Studio render", Content::Raster(im)))?;
            return io::save(&d, path);
        }
        _ => return Err("Use R3D, GLB, glTF, OBJ, PNG, JPEG (.jpg), PSD or LYR.".into()),
    };
    io::atomic(path, |tmp| {
        fs::write(tmp, &bytes).map_err(|e| e.to_string())
    })
}
pub fn render(input: &Path, out: &Path) -> Result<()> {
    let _codec = io::Codecs::start()?;
    if out.exists() {
        return Err("Choose a new output path.".into());
    }
    let s = if input == Path::new("--example") {
        solstice()
    } else {
        open(input)?
    };
    save(&s, out, (1920, 1080), false)
}
