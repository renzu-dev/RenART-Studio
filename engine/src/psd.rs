//! Photoshop v1 RGB files. Keep the original on disk; unsupported features are never rewritten in place.
use crate::{
    area, Blend, Content, Document, Image, Layer, Mask, Result, DOCUMENT_BYTES, MAX_LAYERS,
};
use std::io::{Read, Seek, SeekFrom, Write};
const KEYS: [[u8; 4]; 12] = [
    *b"norm", *b"mul ", *b"scrn", *b"over", *b"dark", *b"lite", *b"diff", *b"smud", *b"hLit",
    *b"lddg", *b"fsub", *b"lbrn",
];
const BAD: &str = "Invalid or truncated PSD data.";
pub struct Import {
    pub doc: Document,
    pub notice: String,
}
struct Reader<R> {
    src: R,
    pos: u64,
    limit: u64,
}
impl<R: Read + Seek> Reader<R> {
    fn take(&mut self, buf: &mut [u8]) -> Result<()> {
        if self.pos + buf.len() as u64 > self.limit {
            return Err(BAD.into());
        }
        self.src.read_exact(buf).map_err(|_| BAD)?;
        self.pos += buf.len() as u64;
        Ok(())
    }
    fn bytes<const N: usize>(&mut self) -> Result<[u8; N]> {
        let mut b = [0; N];
        self.take(&mut b)?;
        Ok(b)
    }
    fn word(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes(self.bytes()?))
    }
    fn long(&mut self) -> Result<u32> {
        Ok(u32::from_be_bytes(self.bytes()?))
    }
    fn to(&mut self, end: u64) -> Result<()> {
        if end > self.limit {
            return Err(BAD.into());
        }
        self.src.seek(SeekFrom::Start(end)).map_err(|_| BAD)?;
        self.pos = end;
        Ok(())
    }
    fn end(&mut self) -> Result<u64> {
        let len = self.long()?;
        let end = self.pos + len as u64;
        if end > self.limit {
            return Err(BAD.into());
        }
        Ok(end)
    }
    fn skip_block(&mut self) -> Result<()> {
        let end = self.end()?;
        self.to(end)
    }
    fn bounds(&mut self) -> Result<[i32; 4]> {
        let mut r = [0; 4];
        for n in &mut r {
            *n = self.long()? as i32;
            if n.unsigned_abs() > 100_000 {
                return Err("Layer coordinates exceed supported bounds.".into());
            }
        }
        Ok(r)
    }
    fn pixels(&mut self, w: u32, h: u32, channels: u16, kind: u16) -> Result<Vec<u8>> {
        let n = area(w, h)? * channels as usize;
        if n > MAX_PLANE {
            return Err("PSD channels exceed the decode budget.".into());
        }
        let mut out = vec![0; n];
        match kind {
            0 => self.take(&mut out)?,
            1 => {
                let rows = (0..h * channels as u32)
                    .map(|_| self.word())
                    .collect::<Result<Vec<_>>>()?;
                let mut packed = Vec::new();
                for (line, size) in out.chunks_exact_mut(w as usize).zip(rows) {
                    packed.resize(size as usize, 0);
                    self.take(&mut packed)?;
                    unpack(&packed, line)?;
                }
            }
            2 | 3 => {
                let len = self.limit - self.pos;
                if len > n as u64 * 2 + 65536 {
                    return Err(BAD.into());
                }
                let mut data = vec![0; len as usize];
                self.take(&mut data)?;
                crate::inflate::zlib(&data, &mut out)?;
                if kind == 3 {
                    for row in out.chunks_mut(w as usize) {
                        for i in 1..row.len() {
                            row[i] = row[i].wrapping_add(row[i - 1]);
                        }
                    }
                }
            }
            _ => return Err("Unknown PSD compression.".into()),
        }
        Ok(out)
    }
}
const MAX_PLANE: usize = 96 << 20;
fn unpack(mut data: &[u8], row: &mut [u8]) -> Result<()> {
    let mut x = 0;
    while let Some((&tag, rest)) = data.split_first() {
        data = rest;
        if tag == 128 {
            continue;
        }
        let n = if tag < 128 {
            tag as usize + 1
        } else {
            257 - tag as usize
        };
        let dest = row.get_mut(x..x + n).ok_or(BAD)?;
        if tag < 128 {
            dest.copy_from_slice(data.get(..n).ok_or(BAD)?);
            data = &data[n..]
        } else {
            dest.fill(*data.first().ok_or(BAD)?);
            data = &data[1..]
        }
        x += n;
    }
    if x != row.len() {
        return Err(BAD.into());
    }
    Ok(())
}
struct Entry {
    bounds: [i32; 4],
    channels: Vec<(i16, u32)>,
    name: String,
    mode: Blend,
    opacity: u8,
    flags: u8,
    mask: Option<([i32; 4], u8, u8)>,
    skip: bool,
}
fn layers<R: Read + Seek>(r: &mut Reader<R>, d: &mut Document, count: usize) -> Result<bool> {
    if count > MAX_LAYERS {
        return Err("Too many layer records for this version.".into());
    }
    let mut entries = vec![];
    let mut partial = false;
    for _ in 0..count {
        let bounds = r.bounds()?;
        let n = r.word()?;
        if n > 56 {
            return Err(BAD.into());
        }
        let mut channels = Vec::new();
        for _ in 0..n {
            channels.push((r.word()? as i16, r.long()?))
        }
        if &r.bytes::<4>()? != b"8BIM" {
            return Err(BAD.into());
        }
        let key = r.bytes::<4>()?;
        let mode = KEYS
            .iter()
            .position(|v| *v == key)
            .map(|i| Blend::ALL[i])
            .unwrap_or_else(|| {
                partial = true;
                Blend::Normal
            });
        let [opacity, clipping, flags, _] = r.bytes::<4>()?;
        partial |= clipping != 0;
        let end = r.end()?;
        let outer = r.limit;
        r.limit = end;
        let mend = r.end()?;
        let mask = if mend - r.pos >= 18 {
            let b = r.bounds()?;
            let [default, f] = r.bytes::<2>()?;
            Some((b, default, f))
        } else {
            None
        };
        r.to(mend)?;
        r.skip_block()?;
        let len = r.bytes::<1>()?[0] as usize;
        let mut b = vec![0; len];
        r.take(&mut b)?;
        let mut name = String::from_utf8_lossy(&b).to_string();
        r.to(r.pos + ((4 - (len + 1) % 4) % 4) as u64)?;
        let mut skip = flags & 16 != 0;
        while r.pos + 12 <= end {
            let sig = r.bytes::<4>()?;
            if &sig != b"8BIM" && &sig != b"8B64" {
                break;
            }
            let key = r.bytes::<4>()?;
            let block = r.end()?;
            let size = block - r.pos;
            match &key {
                b"luni" if size >= 4 => {
                    let n = r.long()? as usize;
                    if n <= 4096 && n as u64 * 2 + 4 <= size {
                        let units = (0..n).map(|_| r.word()).collect::<Result<Vec<_>>>()?;
                        name = String::from_utf16_lossy(&units);
                    }
                }
                b"lsct" | b"lsdk" if size >= 4 => {
                    if r.long()? != 0 {
                        skip = true;
                        partial = true
                    }
                }
                b"TySh" | b"lfx2" | b"lrFX" | b"SoLd" | b"PlLd" | b"vmsk" | b"vsms" | b"SoCo"
                | b"curv" | b"levl" | b"brit" | b"vibA" | b"hue2" | b"GdFl" => partial = true,
                _ => {}
            }
            r.to((block + size % 2).min(end))?;
        }
        r.limit = outer;
        r.to(end)?;
        name.retain(|c| !c.is_control());
        while name.len() > 512 {
            name.pop();
        }
        if name.is_empty() {
            name = "Layer".into()
        }
        entries.push(Entry {
            bounds,
            channels,
            name,
            mode,
            opacity,
            flags,
            mask,
            skip,
        })
    }
    for e in entries {
        let [top, left, bottom, right] = e.bounds;
        let w = (right - left).max(0) as u32;
        let h = (bottom - top).max(0) as u32;
        if e.skip || w == 0 || h == 0 || !e.channels.iter().any(|(id, _)| *id == 0) {
            partial = true;
            for (_, n) in e.channels {
                r.to(r.pos + n as u64)?
            }
            continue;
        }
        if d.size() + area(w, h)? * 4 > DOCUMENT_BYTES {
            return Err("Layer memory budget exceeded.".into());
        }
        let mut img = Image::new(w, h, 0xff000000)?;
        let mut mask = None;
        let dst = img.data();
        for (id, n) in e.channels {
            let outer = r.limit;
            let end = r.pos + n as u64;
            if end > outer {
                return Err(BAD.into());
            }
            r.limit = end;
            if n >= 2 {
                let kind = r.word()?;
                match id {
                    -1..=2 => {
                        let shift = (2 - id) as u32 * 8;
                        let plane = r.pixels(w, h, 1, kind)?;
                        for (p, v) in dst.iter_mut().zip(plane) {
                            *p = (*p & !(255 << shift)) | ((v as u32) << shift)
                        }
                    }
                    -2 => {
                        if let Some(([mt, ml, mb, mr], default, f)) = e.mask {
                            if f & 2 == 0 && mr > ml && mb > mt {
                                let (mw, mh) = ((mr - ml) as u32, (mb - mt) as u32);
                                let src = r.pixels(mw, mh, 1, kind)?;
                                let mut m = Mask::new(w, h, default)?;
                                let buf = m.edit();
                                for y in 0..h as i32 {
                                    for x in 0..w as i32 {
                                        let (u, v) = (x + left - ml, y + top - mt);
                                        if u >= 0 && u < mw as i32 && v >= 0 && v < mh as i32 {
                                            buf[(y * w as i32 + x) as usize] =
                                                src[(v * mw as i32 + u) as usize]
                                        }
                                    }
                                }
                                if f & 4 != 0 {
                                    m.invert()
                                }
                                mask = Some(m)
                            } else {
                                partial = true
                            }
                        }
                    }
                    _ => partial = true,
                }
            }
            r.limit = outer;
            r.to(end)?;
        }
        let mut l = Layer::new(&e.name, Content::Raster(img)).at(left, top);
        l.mask = mask;
        l.opacity = ((e.opacity as u16 * 100 + 127) / 255) as u8;
        l.visible = e.flags & 2 == 0;
        l.locked = e.flags & 1 != 0;
        l.blend = e.mode;
        d.add(l)?;
    }
    Ok(partial)
}
pub fn read<R: Read + Seek>(mut input: R, merged: bool) -> Result<Import> {
    let limit = input.seek(SeekFrom::End(0)).map_err(|_| BAD)?;
    let mut r = Reader {
        src: input,
        pos: 0,
        limit,
    };
    r.to(0)?;
    if &r.bytes::<4>()? != b"8BPS" || r.word()? != 1 {
        return Err("Expected PSD version 1. PSB files are not supported.".into());
    }
    r.bytes::<6>()?;
    let channels = r.word()?;
    let h = r.long()?;
    let w = r.long()?;
    let depth = r.word()?;
    let color = r.word()?;
    if depth != 8 || color != 3 || !(3..=56).contains(&channels) {
        return Err("Use an 8-bit RGB Photoshop document.".into());
    }
    let mut d = Document::new(w, h)?;
    r.skip_block()?;
    r.skip_block()?;
    let end = r.end()?;
    let mut alpha = false;
    let mut cause = String::new();
    if end >= r.pos + 6 {
        r.limit = end;
        let inner = r.end()?;
        if inner >= r.pos + 2 {
            r.limit = inner;
            let n = r.word()? as i16;
            alpha = n < 0;
            if !merged && n != 0 {
                match layers(&mut r,&mut d,n.unsigned_abs()as usize){
 Ok(partial) if !d.layers.is_empty()=>return Ok(Import{doc:d,notice:if partial{"PSD imported as pixels. Groups, effects, type or special layers may differ. Use Open composite for the saved appearance."}else{"PSD imported as pixel layers. Save as LYR to keep working."}.into()}),
 Ok(_)=>cause="No usable pixel layers".into(),Err(e)=>cause=e
 }
            }
        }
    }
    d.layers.clear();
    d.active = 0;
    r.limit = limit;
    r.to(end)?;
    let kind = r.word()?;
    let bytes = r.pixels(w, h, channels, kind)?;
    let mut i = Image::new(w, h, 0)?;
    let len = i.pixels.len();
    for (n, p) in i.data().iter_mut().enumerate() {
        let a = if channels == 4 || alpha && channels > 3 {
            bytes[n + 3 * len]
        } else {
            255
        };
        *p = u32::from_be_bytes([a, bytes[n], bytes[n + len], bytes[n + len * 2]])
    }
    d.add(Layer::new("PSD composite", Content::Raster(i)))?;
    Ok(Import {
        doc: d,
        notice: if cause.is_empty() {
            "Opened the saved PSD composite as one layer.".into()
        } else {
            format!("Opened only the saved composite. {cause}")
        },
    })
}
fn put(b: &mut Vec<u8>, v: u32) {
    b.extend(v.to_be_bytes())
}
fn short(b: &mut Vec<u8>, v: u16) {
    b.extend(v.to_be_bytes())
}
fn bounds(b: &mut Vec<u8>, l: &Layer) {
    for v in [l.y, l.x, l.y + l.h as i32, l.x + l.w as i32] {
        put(b, v as u32)
    }
}
fn record(records: &mut Vec<u8>, l: &Layer) -> Result<usize> {
    let size = area(l.w, l.h)?;
    let n = 4 + l.mask.is_some() as usize;
    bounds(records, l);
    short(records, n as u16);
    for &ch in &[-1i16, 0, 1, 2, -2][..n] {
        short(records, ch as u16);
        put(records, size as u32 + 2)
    }
    records.extend(b"8BIM");
    records.extend(KEYS[l.blend as usize]);
    records.extend([
        ((l.opacity as u16 * 255 + 50) / 100) as u8,
        0,
        l.locked as u8 | ((!l.visible as u8) << 1),
        0,
    ]);
    let mut extra = vec![];
    if l.mask.is_some() {
        put(&mut extra, 20);
        bounds(&mut extra, l);
        extra.extend([0, 0, 0, 0]);
    } else {
        put(&mut extra, 0)
    }
    put(&mut extra, 0);
    let fallback: Vec<_> = l
        .name
        .chars()
        .take(255)
        .map(|c| if c.is_ascii() { c as u8 } else { b'?' })
        .collect();
    extra.push(fallback.len() as u8);
    extra.extend(fallback);
    while extra.len() % 4 != 0 {
        extra.push(0)
    }
    extra.extend(b"8BIMluni");
    let units: Vec<_> = l.name.encode_utf16().collect();
    put(&mut extra, 4 + units.len() as u32 * 2);
    put(&mut extra, units.len() as u32);
    for unit in units {
        short(&mut extra, unit)
    }
    put(records, extra.len() as u32);
    records.extend(extra);
    Ok((size + 2) * n)
}
pub fn write(mut dest: impl Write, doc: &Document) -> Result<()> {
    let mut head = b"8BPS\0\x01\0\0\0\0\0\0\0\x04".to_vec();
    put(&mut head, doc.h);
    put(&mut head, doc.w);
    short(&mut head, 8);
    short(&mut head, 3);
    put(&mut head, 0);
    put(&mut head, 0);
    let mut records = vec![];
    let mut bytes = 0;
    for layer in &doc.layers {
        bytes += record(&mut records, layer)?;
        if bytes > DOCUMENT_BYTES + 4096 {
            return Err(
                "Displayed PSD layers exceed 256 MiB. Reduce dimensions before export.".into(),
            );
        }
    }
    let len = 2 + records.len() + bytes;
    let pad = len % 2;
    put(&mut head, (len + pad + 8) as u32);
    put(&mut head, (len + pad) as u32);
    short(&mut head, (-(doc.layers.len() as i16)) as u16);
    let mut send = |b: &[u8]| dest.write_all(b).map_err(|e| e.to_string());
    send(&head)?;
    send(&records)?;
    let mut row = vec![];
    for layer in &doc.layers {
        let pixels = layer.baked(false)?;
        row.resize(layer.w as usize, 0);
        for channel in 0..(4 + layer.mask.is_some() as usize) {
            send(&[0, 0])?;
            for (y, chunk) in pixels.pixels.chunks(row.len()).enumerate() {
                for (x, cell) in row.iter_mut().enumerate() {
                    *cell = if channel == 4 {
                        layer.mask_at(x as u32, y as u32)
                    } else {
                        (chunk[x] >> [24, 16, 8, 0][channel]) as u8
                    }
                }
                send(&row)?;
            }
        }
    }
    send(&[0; 5][..4 + pad])?;
    send(&[0, 0])?;
    let flat = doc.render();
    row.resize(doc.w as usize, 0);
    for shift in [16, 8, 0, 24] {
        for line in flat.pixels.chunks(row.len()) {
            for (v, p) in row.iter_mut().zip(line) {
                *v = (p >> shift) as u8
            }
            send(&row)?
        }
    }
    dest.flush().map_err(|e| e.to_string())
}
