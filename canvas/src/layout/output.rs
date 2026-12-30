use crate::{io, typeset::Metrics};
use renart_core::{layout::*, Image, Result};
use std::{
    fs,
    io::{BufWriter, Read, Write},
    path::Path,
};
pub fn art() -> Result<Image> {
    io::memory_image(include_bytes!("../../assets/surf.jpg"))
}
pub fn example() -> Result<Book> {
    let mut b = Book::new(612., 792.);
    b.pages.resize(3, vec![]);
    b.margin = 36.;
    b.bleed = 9.;
    let paper = 0xfff7e8;
    let orange = 0xff5333;
    let white = 0xffffff;
    let wave = art()?;
    let photo = |x| Content::Photo {
        image: wave.clone(),
        fill: true,
        pan: [x, 50.],
    };
    let serif = |size| Style {
        size,
        face: 1,
        ..Style::default()
    };
    let sans = |size| Style {
        size,
        bold: true,
        ..Style::default()
    };
    let mono = |size| Style {
        size,
        face: 2,
        bold: true,
        ..Style::default()
    };
    for p in 0..3 {
        b.add(p, bounds(-9., -9., 630., 810.), paper, Content::Block);
    }
    b.add(0, bounds(-9., 168., 630., 633.), 0, photo(77.));
    b.text(
        0,
        bounds(30., 49., 555., 112.),
        BLACK,
        Style {
            bold: true,
            ..serif(107.)
        },
        "TIDELINE",
    );
    b.text(
        0,
        bounds(35., 21., 409., 17.),
        BLACK,
        mono(12.),
        "A FIELD JOURNAL OF COASTAL LIGHT",
    );
    b.text(
        0,
        bounds(474., 21., 115., 17.),
        BLACK,
        mono(12.),
        "VOL. 01 / 06",
    );
    b.add(0, bounds(36., 559., 67., 7.), orange, Content::Block);
    b.text(
        0,
        bounds(36., 584., 526., 76.),
        white,
        serif(66.),
        "Inside the curl",
    );
    b.text(
        0,
        bounds(39., 668., 450., 42.),
        white,
        Style {
            size: 16.,
            ..Style::default()
        },
        "Following the last light through a breaking wave.",
    );
    b.text(
        0,
        bounds(39., 744., 450., 19.),
        white,
        mono(12.),
        "FIELD NOTES    /    PACIFIC COAST",
    );
    b.add(0, bounds(536., 715., 40., 50.), orange, Content::Block);
    b.text(0, bounds(545., 731., 30., 23.), BLACK, sans(18.), "01");
    b.text(
        1,
        bounds(36., 27., 500., 18.),
        BLACK,
        mono(12.),
        "TIDELINE     /     FIELD NOTES                              02",
    );
    b.add(1, bounds(36., 54., 540., 2.), BLACK, Content::Block);
    b.text(
        1,
        bounds(34., 79., 543., 71.),
        BLACK,
        serif(58.),
        "A moving window",
    );
    b.add(1, bounds(36., 163., 540., 280.), 0, photo(50.));
    b.text(
        1,
        bounds(36., 456., 500., 18.),
        BLACK,
        mono(11.),
        "01     /     LIGHT ON THE LIP OF A WAVE",
    );
    let style = Style {
        face: 1,
        size: 15.,
        leading: 128.,
        columns: 2,
        gap: 20.,
        ..Style::default()
    };
    let story="The first wave went by while I was still setting up. I watched the second one from behind the camera, my hand on the focus ring. By the third I knew where to stand.\n\nEvery few seconds the water rose in front of the sun. A narrow band of green appeared at the top of the wave. It lasted just long enough to see the grain in the water, each tiny bubble making its way to the surface.\n\nI put the camera away for a while and watched the pattern repeat. From the beach, the waves looked evenly spaced. Down on the rocks, each one arrived on its own schedule.\n\nA few steps to the west brought the sun into the open part of the curl. The water went dark around it. I made one frame, then another, moving a little farther along the shore each time.\n\nThe picture I kept was taken just as the sun slipped behind a cloud. There was still gold in the spray and a faint blue line along the horizon. A moment later the whole surface turned the color of slate.";
    let i = b.text(1, bounds(36., 504., 540., 232.), BLACK, style, story);
    let mut continuation = b.pages[1][i].content.clone();
    if let Content::Text { style, .. } = &mut continuation {
        style.columns = 1
    }
    b.text(
        2,
        bounds(36., 27., 519., 18.),
        BLACK,
        mono(12.),
        "TIDELINE     /     FIELD NOTES                              03",
    );
    b.add(2, bounds(36., 54., 540., 2.), BLACK, Content::Block);
    b.add(2, bounds(36., 90., 260., 218.), BLACK, continuation);
    b.add(
        2,
        bounds(316., 90., 260., 148.),
        0,
        Content::Photo {
            image: io::memory_image(include_bytes!("../../assets/solstice.png"))?,
            fill: true,
            pan: [50., 50.],
        },
    );
    b.text(
        2,
        bounds(316., 252., 260., 17.),
        BLACK,
        mono(11.),
        "02     /     IN THE FIELD",
    );
    b.text(
        2,
        bounds(316., 278., 260., 34.),
        BLACK,
        serif(23.),
        "Solstice 35",
    );
    b.add(2, bounds(-9., 346., 630., 455.), 0, photo(98.));
    b.add(2, bounds(36., 317., 69., 7.), orange, Content::Block);
    b.validate()?;
    Ok(b)
}
pub fn open(p: &Path) -> Result<Book> {
    let mut bytes = vec![];
    fs::File::open(p)
        .and_then(|f| f.take((128 << 20) + 1).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    if bytes.len() > 128 << 20 {
        return Err("File exceeds 128 MiB.".into());
    }
    match io::extension(p).as_str() {
        "rlayout" => Book::decode(&bytes),
        "idml" => idml::open(&bytes),
        _ => Err("Choose an RLAYOUT or IDML file.".into()),
    }
}
pub fn image(p: &Path) -> Result<Image> {
    match io::extension(p).as_str() {
        "psd" | "lyr" => Ok(io::open(p)?.render()),
        _ => io::load(p),
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Pdf {
    Trim,
    Bleed,
    Raster,
}
pub fn save(b: &Book, p: &Path, index: usize, mode: Pdf) -> Result<()> {
    b.validate()?;
    let ext = io::extension(p);
    if ext == "rlayout" {
        let raw = b.encode()?;
        return io::atomic(p, |t| fs::write(t, &raw).map_err(|e| e.to_string()));
    }
    let mut m = Metrics::new()?;
    let flow = m.flow(b);
    if ext == "pdf" {
        let mut flat = Book::new(b.w, b.h);
        let source = if mode == Pdf::Raster {
            if !flow.overflow.is_empty() {
                return Err("Fix overset text before export.".into());
            }
            let scale = (24_000_000. / (b.w * b.h * b.pages.len() as f32))
                .sqrt()
                .min(2.);
            if scale < 1. {
                return Err("Raster PDF exceeds 24 megapixels. Use the text PDF option.".into());
            }
            flat.pages.resize(b.pages.len(), vec![]);
            for j in 0..b.pages.len() {
                let image = m.page(b, j, &flow, scale)?;
                flat.add(
                    j,
                    bounds(0., 0., b.w, b.h),
                    0,
                    Content::Photo {
                        image,
                        fill: true,
                        pan: [50., 50.],
                    },
                );
            }
            &flat
        } else {
            b
        };
        return io::atomic(p, |tmp| {
            let mut out = BufWriter::new(fs::File::create(tmp).map_err(|e| e.to_string())?);
            source.pdf(&mut out, |s, c| m.advance(s, c), mode == Pdf::Bleed)?;
            out.flush().map_err(|e| e.to_string())
        });
    }
    if index >= b.pages.len() {
        return Err(BAD.into());
    }
    let im = m.page(
        b,
        index,
        &flow,
        2f32.min((16_000_000. / (b.w * b.h)).sqrt()),
    )?;
    match ext.as_str() {
        "jpg" | "png" => io::export(&im, p),
        "lyr" | "psd" => {
            let mut doc = renart_core::Document::new(im.w, im.h)?;
            doc.add(renart_core::Layer::new(
                &format!("Page {}", index + 1),
                renart_core::Content::Raster(im),
            ))?;
            io::save(&doc, p)
        }
        _ => Err("Export PDF, PNG, JPEG (.jpg), PSD or LYR.".into()),
    }
}
pub fn render(input: &Path, out: &Path) -> Result<()> {
    let _codecs = io::Codecs::start()?;
    if out.exists() {
        return Err("Choose a new output file.".into());
    }
    let b = if input == Path::new("--example") {
        example()?
    } else {
        open(input)?
    };
    save(&b, out, 0, Pdf::Trim)
}
