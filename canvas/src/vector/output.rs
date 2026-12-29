use crate::{exchange::TemporaryPng, files, io, render};
use renart_core::{vector::*, Content, Document, Layer, Result};
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};
pub fn open(p: &Path) -> Result<(Art, bool)> {
    let ext = io::extension(p);
    if ext == "svg" {
        let s = files::read_text(p, 128 << 20)?;
        return Ok((
            Art::read_svg(&s, io::memory_image)?,
            s.trim_start().starts_with("<svg ")
                && s.lines()
                    .next()
                    .is_some_and(|line| line.contains("data-renart=\"vector-1\"")),
        ));
    }
    let mut art;
    if matches!(ext.as_str(), "lyr" | "psd") {
        let d = io::open(p)?;
        art = Art::new(d.w, d.h)?;
        for l in d.layers {
            let start = Pt(l.x as f32, l.y as f32);
            let mut o = Object::bitmap(
                &l.name,
                l.baked(true)?,
                Bounds::new(start, start + Pt(l.w as f32, l.h as f32)),
            );
            o.visible = l.visible;
            o.locked = l.locked;
            o.style.alpha = l.opacity;
            art.objects.push(o)
        }
    } else {
        let im = io::load(p)?;
        art = Art::new(im.w, im.h)?;
        art.objects.push(Object::bitmap(
            &files::name(p),
            im,
            Bounds::new(Pt::default(), Pt(art.w as f32, art.h as f32)),
        ))
    }
    art.validate()?;
    Ok((art, false))
}
pub fn save(a: &Art, p: &Path, scale: u32) -> Result<()> {
    a.validate()?;
    let ext = io::extension(p);
    match ext.as_str() {
        "pdf" | "svg" => io::atomic(p, |tmp| {
            let mut w = BufWriter::new(File::create(tmp).map_err(|e| e.to_string())?);
            if ext == "svg" {
                let scratch = TemporaryPng::create().map_err(|e| e.to_string())?;
                a.svg(&mut w, |img| scratch.encode(img))
            } else {
                a.pdf(&mut w)
            }
            .and_then(|_| w.flush())
            .map_err(|e| e.to_string())
        }),
        "png" => io::export(
            &render::render(a, a.w * scale, a.h * scale, scale as f32, Pt::default(), 0)?,
            p,
        ),
        "psd" | "lyr" => {
            let mut d = Document::new(a.w, a.h)?;
            if a.objects.len() > renart_core::MAX_LAYERS {
                return Err("Limit layered exports to 80 objects.".into());
            }
            for src in &a.objects {
                let mut o = src.clone();
                o.visible = true;
                o.style.alpha = 100;
                let b = o.bounds();
                let pad = (o.style.width / 2.).ceil() as i32 + 2;
                let x = (b.a.0.floor() as i32 - pad).max(0);
                let y = (b.a.1.floor() as i32 - pad).max(0);
                let w = (b.b.0.ceil() as i32 + pad).min(a.w as i32) - x;
                let h = (b.b.1.ceil() as i32 + pad).min(a.h as i32) - y;
                if w < 1 || h < 1 {
                    continue;
                }
                let im = render::render(
                    &Art {
                        w: w as u32,
                        h: h as u32,
                        objects: vec![o],
                    },
                    w as u32,
                    h as u32,
                    1.,
                    Pt(-x as f32, -y as f32),
                    0,
                )?;
                let mut layer = Layer::new(&src.name, Content::Raster(im)).at(x, y);
                layer.visible = src.visible;
                layer.opacity = src.style.alpha;
                layer.locked = src.locked;
                d.add(layer)?
            }
            if d.layers.is_empty() {
                return Err("Add artwork to the page before exporting.".into());
            }
            io::save(&d, p)
        }
        _ => Err("Choose SVG, PNG, PDF, LYR or PSD.".into()),
    }
}
pub fn render(input: &Path, out: &Path) -> Result<()> {
    let _codecs = io::Codecs::start()?;
    if out.exists() {
        return Err("Choose a new output path.".into());
    }
    save(&open(input)?.0, out, 1)
}
