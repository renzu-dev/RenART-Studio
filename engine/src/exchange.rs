//! One-way handoffs. The host supplies a PNG encoder so these writers can be
//! shared by all the desktop apps without pulling in a native graphics library.
use crate::{Document, Image};
use std::io::{self, Result, Write};
type Encode<'a> = dyn FnMut(&Image) -> Result<Vec<u8>> + 'a;
pub(crate) fn xml(s: &str) -> String {
    s.chars()
        .filter(|ch| !ch.is_control() && !matches!(ch, '\u{fffe}' | '\u{ffff}'))
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
pub(crate) fn json(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
}
pub(crate) fn data(w: &mut impl Write, png: &[u8]) -> Result<()> {
    w.write_all(b"data:image/png;base64,")?;
    base64(w, png)
}
pub(crate) fn base64(w: &mut impl Write, png: &[u8]) -> Result<()> {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut buf = [0; 4096];
    for part in png.chunks(3072) {
        for (bytes, b) in part.chunks(3).zip(buf.chunks_mut(4)) {
            let n = ((bytes[0] as usize) << 16)
                | ((bytes.get(1).copied().unwrap_or(0) as usize) << 8)
                | bytes.get(2).copied().unwrap_or(0) as usize;
            for (i, out) in b.iter_mut().enumerate() {
                *out = if i > bytes.len() {
                    b'='
                } else {
                    TABLE[(n >> (18 - 6 * i)) & 63]
                };
            }
        }
        w.write_all(&buf[..part.len().div_ceil(3) * 4])?
    }
    Ok(())
}
const MODES: [&str; 12] = [
    "normal",
    "multiply",
    "screen",
    "overlay",
    "darken",
    "lighten",
    "difference",
    "exclusion",
    "hard-light",
    "normal",
    "normal",
    "normal",
];
pub fn svg(d: &Document, mut w: impl Write, png: &mut Encode<'_>) -> Result<()> {
    writeln!(
        w,
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{0}" height="{1}" viewBox="0 0 {0} {1}">"#,
        d.w, d.h
    )?;
    for (i, l) in d.layers.iter().enumerate() {
        writeln!(
            w,
            r#"<g id="layer{i}" opacity="{}" style="display:{};mix-blend-mode:{}"><title>{}</title>"#,
            l.opacity as f32 / 100.,
            if l.visible { "inline" } else { "none" },
            MODES[l.blend as usize],
            xml(&l.name)
        )?;
        if let (crate::Content::Rect(color), None) = (&l.content, &l.mask) {
            let c = l.tone_pixel(*color);
            writeln!(
                w,
                r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#{:06x}" fill-opacity="{}"/>"##,
                l.x,
                l.y,
                l.w,
                l.h,
                c & 0xffffff,
                (c >> 24) as f32 / 255.
            )?;
        } else {
            write!(
                w,
                r#"<image x="{}" y="{}" width="{}" height="{}" xlink:href=""#,
                l.x, l.y, l.w, l.h
            )?;
            data(&mut w, &png(&l.baked(true).map_err(io::Error::other)?)?)?;
            writeln!(w, "\"/>")?;
        }
        writeln!(w, "</g>")?;
    }
    writeln!(w, "</svg>")
}
pub fn lottie(d: &Document, mut w: impl Write, png: &mut Encode<'_>) -> Result<()> {
    write!(
        w,
        r#"{{"v":"5.12.2","fr":30,"ip":0,"op":150,"w":{},"h":{},"nm":"RenART Canvas","ddd":0,"assets":["#,
        d.w, d.h
    )?;
    for (i, l) in d.layers.iter().enumerate() {
        if i > 0 {
            write!(w, ",")?
        }
        write!(
            w,
            r#"{{"id":"art{i}","w":{},"h":{},"e":1,"u":"","p":""#,
            l.w, l.h
        )?;
        data(&mut w, &png(&l.baked(true).map_err(io::Error::other)?)?)?;
        write!(w, "\"}}")?
    }
    write!(w, "],\"layers\":[")?;
    for (i, l) in d.layers.iter().enumerate().rev() {
        if i + 1 < d.layers.len() {
            write!(w, ",")?
        }
        let bm = [0, 1, 2, 3, 4, 5, 10, 11, 8, 16, 0, 0][l.blend as usize];
        write!(
            w,
            r#"{{"ddd":0,"ind":{},"ty":2,"nm":"{}","refId":"art{i}","hd":{},"bm":{bm},"sr":1,"ks":{{"o":{{"a":0,"k":{}}},"r":{{"a":0,"k":0}},"p":{{"a":0,"k":[{},{},0]}},"a":{{"a":0,"k":[0,0,0]}},"s":{{"a":0,"k":[100,100,100]}}}},"ip":0,"op":150,"st":0}}"#,
            i + 1,
            json(&l.name),
            !l.visible,
            l.opacity,
            l.x,
            l.y
        )?
    }
    writeln!(w, "]}}")
}
pub fn xmp(d: &Document, mut w: impl Write) -> Result<()> {
    let [b, c, s] = d
        .current()
        .ok_or_else(|| io::Error::other("Select a layer first."))?
        .tone;
    writeln!(
        w,
        r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:crs="http://ns.adobe.com/camera-raw-settings/1.0/" crs:HasSettings="True" crs:Brightness="{b}" crs:Contrast="{c}" crs:Saturation="{s}"/></rdf:RDF></x:xmpmeta>"#
    )
}
pub fn otio(name: &str, mut w: impl Write) -> Result<()> {
    let mut url = String::new();
    for c in name.bytes() {
        if c.is_ascii_alphanumeric() || b"._~-".contains(&c) {
            url.push(c as char)
        } else {
            url.push_str(&format!("%{c:02X}"))
        }
    }
    let range = r#"{"OTIO_SCHEMA":"TimeRange.1","start_time":{"OTIO_SCHEMA":"RationalTime.1","value":0,"rate":30},"duration":{"OTIO_SCHEMA":"RationalTime.1","value":150,"rate":30}}"#;
    writeln!(
        w,
        r#"{{"OTIO_SCHEMA":"Timeline.1","name":"RenART Canvas","tracks":{{"OTIO_SCHEMA":"Stack.1","children":[{{"OTIO_SCHEMA":"Track.1","name":"Titles","kind":"Video","children":[{{"OTIO_SCHEMA":"Clip.2","name":"{}","source_range":{range},"media_references":{{"DEFAULT_MEDIA":{{"OTIO_SCHEMA":"ExternalReference.1","target_url":"{url}","available_range":{range}}}}},"active_media_reference_key":"DEFAULT_MEDIA"}}]}}]}}}}"#,
        json(name)
    )
}

// Minimal ZIP 2.0 STORE writer. The embedded PNGs are already compressed.
struct Archive<W> {
    sink: W,
    offset: u64,
    directory: Vec<u8>,
    count: u16,
}
impl<W: Write> Archive<W> {
    fn offset(&self) -> Result<u32> {
        self.offset
            .try_into()
            .map_err(|_| io::Error::other("The archive exceeds 4 GiB."))
    }
    fn entry(&mut self, name: &str, body: &[u8]) -> Result<()> {
        let offset = self.offset()?;
        let size = u32::try_from(body.len()).map_err(io::Error::other)?;
        let mut crc = !0u32;
        for &v in body {
            crc ^= v as u32;
            for _ in 0..8 {
                crc = (crc >> 1) ^ ((crc & 1).wrapping_neg() & 0xedb88320)
            }
        }
        let mut fields = Vec::new();
        for v in [20u16, 0, 0, 0, 33] {
            fields.extend(v.to_le_bytes())
        }
        for v in [!crc, size, size] {
            fields.extend(v.to_le_bytes())
        }
        fields.extend((name.len() as u16).to_le_bytes());
        fields.extend([0, 0]);
        self.sink.write_all(b"PK\x03\x04")?;
        self.sink.write_all(&fields)?;
        self.sink.write_all(name.as_bytes())?;
        self.sink.write_all(body)?;
        self.offset += 4 + (fields.len() + name.len() + body.len()) as u64;
        self.directory.extend(b"PK\x01\x02\x14\x00");
        self.directory.extend(fields);
        self.directory.extend([0; 10]);
        self.directory.extend(offset.to_le_bytes());
        self.directory.extend(name.as_bytes());
        self.count += 1;
        Ok(())
    }
    fn finish(mut self) -> Result<()> {
        let start = self.offset()?;
        self.sink.write_all(&self.directory)?;
        self.sink.write_all(b"PK\x05\x06\0\0\0\0")?;
        self.sink.write_all(&self.count.to_le_bytes().repeat(2))?;
        self.sink
            .write_all(&(self.directory.len() as u32).to_le_bytes())?;
        self.sink.write_all(&start.to_le_bytes())?;
        self.sink.write_all(&[0, 0])
    }
}
pub fn openraster(d: &Document, sink: impl Write, png: &mut Encode<'_>) -> Result<()> {
    let mut zip = Archive {
        sink,
        offset: 0,
        directory: vec![],
        count: 0,
    };
    zip.entry("mimetype", b"image/openraster")?;
    let mut stack = format!(r#"<image version="0.0.3" w="{}" h="{}"><stack>"#, d.w, d.h);
    for (i, l) in d.layers.iter().enumerate().rev() {
        let path = format!("data/layer{i}.png");
        let mode = match MODES[l.blend as usize] {
            "normal" => "src-over",
            s => s,
        };
        stack.push_str(&format!(r#"<layer name="{}" src="{path}" x="{}" y="{}" opacity="{}" visibility="{}" composite-op="svg:{mode}"/>"#,xml(&l.name),l.x,l.y,l.opacity as f32/100.,if l.visible{"visible"}else{"hidden"}));
        zip.entry(&path, &png(&l.baked(true).map_err(io::Error::other)?)?)?;
    }
    stack.push_str("</stack></image>");
    zip.entry("stack.xml", stack.as_bytes())?;
    let flat = d.render();
    zip.entry("mergedimage.png", &png(&flat)?)?;
    let long = d.w.max(d.h).max(256);
    let (w, h) = ((d.w * 256 / long).max(1), (d.h * 256 / long).max(1));
    let mut small = Image::new(w, h, 0).map_err(io::Error::other)?;
    for (i, q) in small.data().iter_mut().enumerate() {
        *q = flat.scaled(i as u32 % w, i as u32 / w, w, h)
    }
    zip.entry("Thumbnails/thumbnail.png", &png(&small)?)?;
    zip.finish()
}
