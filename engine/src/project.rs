use crate::*;
use std::io::{Error, ErrorKind, Read, Result as Io, Write};
const MAGIC: &[u8; 8] = b"LYRFILE\x03";
fn bad() -> Error {
    Error::new(
        ErrorKind::InvalidData,
        "Damaged or unsupported layered project.",
    )
}
fn value(w: &mut impl Write, n: u32) -> Io<()> {
    w.write_all(&n.to_le_bytes())
}
fn number(r: &mut impl Read) -> Io<u32> {
    let mut b = [0; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}
fn string(w: &mut impl Write, s: &str) -> Io<()> {
    if s.len() > MAX_TEXT {
        return Err(bad());
    }
    value(w, s.len() as u32)?;
    w.write_all(s.as_bytes())
}
fn read_string(r: &mut impl Read) -> Io<String> {
    let n = number(r)? as usize;
    if n > MAX_TEXT {
        return Err(bad());
    }
    let mut b = vec![0; n];
    r.read_exact(&mut b)?;
    String::from_utf8(b).map_err(|_| bad()).and_then(|s| {
        if s.contains('\0') {
            Err(bad())
        } else {
            Ok(s)
        }
    })
}
pub fn write(doc: &Document, mut w: impl Write) -> Io<()> {
    w.write_all(MAGIC)?;
    for n in [doc.w, doc.h, doc.layers.len() as u32, doc.active as u32] {
        value(&mut w, n)?
    }
    for l in &doc.layers {
        string(&mut w, &l.name)?;
        for n in [l.x as u32, l.y as u32, l.w, l.h] {
            value(&mut w, n)?
        }
        w.write_all(&[l.opacity, l.visible as u8, l.locked as u8, l.blend as u8])?;
        w.write_all(&l.tone.map(|t| (t.clamp(-100, 100) + 100) as u8))?;
        w.write_all(&l.grade.map(|t| (t.clamp(-100, 100) + 100) as u8))?;
        w.write_all(&[l.mask_density, l.mask_enabled as u8])?;
        if let Some(m) = &l.mask {
            value(&mut w, m.w)?;
            value(&mut w, m.h)?;
            w.write_all(m.values.as_slice())?;
        } else {
            value(&mut w, 0)?;
        }
        match &l.content {
            Content::Rect(color) => {
                value(&mut w, 0)?;
                value(&mut w, *color)?
            }
            Content::Text(t, _) => {
                value(&mut w, 1)?;
                string(&mut w, &t.text)?;
                w.write_all(&[t.face, t.outline, t.shadow as u8])?;
                value(&mut w, t.size)?;
                value(&mut w, t.color)?
            }
            Content::Raster(i) => {
                value(&mut w, 2)?;
                value(&mut w, i.w)?;
                value(&mut w, i.h)?;
                for p in i.pixels.iter() {
                    value(&mut w, *p)?
                }
            }
        }
    }
    w.flush()
}
/// Text is rasterised by the host so the engine never depends on OS fonts.
pub fn read(mut r: impl Read, render_type: impl Fn(&Type) -> Result<Image>) -> Result<Document> {
    fn parse(r: &mut impl Read, font: impl Fn(&Type) -> Result<Image>) -> Io<Document> {
        let mut magic = [0; 8];
        r.read_exact(&mut magic)?;
        if magic[..7] != MAGIC[..7] || !matches!(magic[7], 1..=3) {
            return Err(bad());
        }
        let mut doc = Document::new(number(r)?, number(r)?).map_err(|_| bad())?;
        let n = number(r)? as usize;
        let selected = number(r)? as usize;
        if n > MAX_LAYERS || selected >= n.max(1) {
            return Err(bad());
        }
        for _ in 0..n {
            let name = read_string(r)?;
            let x = number(r)? as i32;
            let y = number(r)? as i32;
            let w = number(r)?;
            let h = number(r)?;
            let mut f = [0; 4];
            r.read_exact(&mut f)?;
            if x.unsigned_abs() > 100000
                || y.unsigned_abs() > 100000
                || !(1..=32768).contains(&w)
                || !(1..=32768).contains(&h)
                || f[0] > 100
                || f[1] > 1
                || f[2] > 1
                || f[3] as usize >= Blend::ALL.len()
            {
                return Err(bad());
            }
            let mut tone = [0u8; 3];
            r.read_exact(&mut tone)?;
            if tone.iter().any(|&n| n > 200) {
                return Err(bad());
            }
            let tone = tone.map(|n| n as i16 - 100);
            let mut extra = [100, 100, 100, 100, 100, 100, 100, 1];
            if magic[7] >= 3 {
                r.read_exact(&mut extra)?;
            }
            if extra[..6].iter().any(|&t| t > 200) || extra[6] > 100 || extra[7] > 1 {
                return Err(bad());
            }
            let grade = std::array::from_fn(|i| extra[i] as i16 - 100);
            let mw = if magic[7] >= 2 { number(r)? } else { 0 };
            let mask = if mw != 0 {
                let mh = number(r)?;
                let mut m = Mask::new(mw, mh, 0).map_err(|_| bad())?;
                r.read_exact(m.edit())?;
                Some(m)
            } else {
                None
            };
            let content = match number(r)? {
                0 => Content::Rect(number(r)?),
                1 => {
                    let text = read_string(r)?;
                    let mut flags = [0; 3];
                    r.read_exact(&mut flags)?;
                    let t = Type {
                        text,
                        face: flags[0],
                        outline: flags[1],
                        shadow: flags[2] != 0,
                        size: number(r)?,
                        color: number(r)?,
                    };
                    if t.face >= 5 || t.outline > 16 || !(5..=600).contains(&t.size) || flags[2] > 1
                    {
                        return Err(bad());
                    }
                    let img = font(&t).map_err(|s| Error::new(ErrorKind::InvalidData, s))?;
                    Content::Text(t, img)
                }
                2 => {
                    let iw = number(r)?;
                    let ih = number(r)?;
                    if doc.size() + area(iw, ih).map_err(|_| bad())? * 4 > DOCUMENT_BYTES {
                        return Err(bad());
                    }
                    let mut i = Image::new(iw, ih, 0).map_err(|_| bad())?;
                    for p in i.data() {
                        *p = number(r)?
                    }
                    Content::Raster(i)
                }
                _ => return Err(bad()),
            };
            doc.add(Layer {
                grade,
                mask_density: extra[6],
                mask_enabled: extra[7] != 0,
                mask,
                name,
                x,
                y,
                w,
                h,
                tone,
                opacity: f[0],
                visible: f[1] != 0,
                locked: f[2] != 0,
                blend: Blend::ALL[f[3] as usize],
                content,
            })
            .map_err(|_| bad())?;
        }
        doc.active = selected;
        Ok(doc)
    }
    parse(&mut r, render_type).map_err(|e| e.to_string())
}
