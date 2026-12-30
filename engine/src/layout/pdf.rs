//! RGB print geometry with live WinAnsi text and reusable, clipped image XObjects.
use super::*;
use std::io::Write;
pub(super) fn byte(c: char) -> Option<u8> {
    if (' '..='~').contains(&c) || ('\u{a0}'..='\u{ff}').contains(&c) {
        return Some(c as u8);
    }
    "€\0‚ƒ„…†‡ˆ‰Š‹Œ\0Ž\0\0‘’“”•–—˜™š›œ\0žŸ"
        .chars()
        .position(|v| v == c && c != '\0')
        .map(|i| 128 + i as u8)
}
fn rgb(c: u32) -> String {
    format!(
        "{:.5} {:.5} {:.5}",
        (c >> 16 & 255) as f32 / 255.,
        (c >> 8 & 255) as f32 / 255.,
        (c & 255) as f32 / 255.
    )
}
fn stream(dict: &str, data: &[u8]) -> Vec<u8> {
    let mut v = format!("<< {dict} /Length {} >>\nstream\n", data.len()).into_bytes();
    v.extend(data);
    v.extend(b"\nendstream");
    v
}
fn rect(r: BoxPt) -> String {
    format!("{:.4} {:.4} {:.4} {:.4} re", r.x, r.y, r.w, r.h)
}
fn literal(s: &str) -> String {
    let mut out = String::new();
    for b in s.chars().filter_map(byte) {
        match b {
            b'(' | b')' | b'\\' => {
                out.push('\\');
                out.push(b as char)
            }
            32..=126 => out.push(b as char),
            _ => out += &format!("\\{b:03o}"),
        }
    }
    out
}
impl Book {
    pub fn pdf(
        &self,
        mut w: impl Write,
        advance: impl FnMut(Style, char) -> f32,
        with_bleed: bool,
    ) -> Result<()> {
        self.validate()?;
        let flow = self.compose(advance);
        if let Some(&(p, _)) = flow.overflow.first() {
            return Err(format!(
                "Text overflows on page {}. Enlarge the frame or continue the story.",
                p + 1
            ));
        }
        if flow.frames.values().any(|r| r.non_latin) {
            return Err("This PDF uses Western European text. Use a raster PDF to preserve other characters.".into());
        }
        let mut objects = vec![b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(), vec![]];
        let mut fonts = String::new();
        for (i, name) in [
            "Helvetica",
            "Helvetica-Bold",
            "Times-Roman",
            "Times-Bold",
            "Courier",
            "Courier-Bold",
        ]
        .iter()
        .enumerate()
        {
            objects.push(format!("<< /Type /Font /Subtype /Type1 /Encoding /WinAnsiEncoding /BaseFont /{name} >>").into_bytes());
            fonts += &format!("/F{i} {} 0 R ", objects.len());
        }
        let mut kids = String::new();
        let mut images = HashMap::new();
        let bleed = if with_bleed { self.bleed } else { 0. };
        for (p, page) in self.pages.iter().enumerate() {
            let mut resources = String::new();
            let mut content = format!("q 1 0 0 -1 {bleed:.4} {:.4} cm\n", self.h + bleed);
            for f in page {
                let r = f.rect;
                let ink = rgb(f.ink);
                match &f.content {
                    Content::Block => content += &format!("{ink} rg {} f\n", rect(r)),
                    Content::Text { story, style: s } => {
                        content += &format!(
                            "q {} W n {ink} rg BT /F{} {:.4} Tf\n",
                            rect(r),
                            2 * s.face + u8::from(s.bold),
                            s.size
                        );
                        for l in &flow.frames[&f.id].lines {
                            let text = literal(&self.stories[story][l.range.clone()]);
                            content += &format!("1 0 0 -1 {:.4} {:.4} Tm ({text}) Tj\n", l.x, l.y);
                        }
                        content += "ET Q\n";
                    }
                    Content::Photo { image: im, .. } => {
                        let key = Arc::as_ptr(&im.pixels);
                        let index=*images.entry(key).or_insert_with(||{
 let mut dict=format!("/Type /XObject /Subtype /Image /Width {} /Height {} /BitsPerComponent 8",im.w,im.h);
 if im.pixels.iter().any(|px|px>>24!=255){
 let mask:Vec<_>=im.pixels.iter().map(|c|(c>>24) as u8).collect();
 objects.push(stream(&format!("{dict} /ColorSpace /DeviceGray"),&mask));
 dict+=&format!(" /SMask {} 0 R",objects.len())
 }
 let data:Vec<_>=im.pixels.iter().flat_map(|p|[(p>>16) as u8,(p>>8) as u8,*p as u8]).collect();
 objects.push(stream(&format!("{dict} /ColorSpace /DeviceRGB"),&data));objects.len()
 });
                        let a = f.image_rect().unwrap().0;
                        resources += &format!("/I{} {index} 0 R ", f.id);
                        content += &format!(
                            "q {} W n {:.5} 0 0 {:.5} {:.5} {:.5} cm /I{} Do Q\n",
                            rect(r),
                            a.w,
                            -a.h,
                            a.x,
                            a.y + a.h,
                            f.id
                        );
                    }
                }
            }
            if self.numbers {
                content += &format!(
                    "0.22 g BT /F0 10 Tf 1 0 0 -1 {:.3} {:.3} Tm ({:02}) Tj ET\n",
                    self.w - 34.,
                    self.h - 14.,
                    p + 1
                )
            }
            content += "Q\n";
            objects.push(stream("", content.as_bytes()));
            let (w, h) = (self.w + bleed * 2., self.h + bleed * 2.);
            let area = format!("[0 0 {w:.4} {h:.4}]");
            objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox {area} /TrimBox [{bleed:.4} {bleed:.4} {:.4} {:.4}] /BleedBox {area} /Contents {} 0 R /Resources << /Font << {fonts} >> /XObject << {resources} >> >> >>",self.w+bleed,self.h+bleed,objects.len()).into_bytes());
            kids += &format!("{} 0 R ", objects.len())
        }
        objects[1] = format!(
            "<< /Type /Pages /Count {} /Kids [{kids}] >>",
            self.pages.len()
        )
        .into_bytes();
        let header = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n";
        let mut pos = header.len();
        let count = objects.len() + 1;
        let mut table = format!("xref\n0 {count}\n0000000000 65535 f \n");
        let err = |e: std::io::Error| e.to_string();
        w.write_all(header).map_err(err)?;
        for (i, obj) in objects.into_iter().enumerate() {
            let line = format!("{} 0 obj\n", i + 1);
            table += &format!("{pos:010} 00000 n \n");
            w.write_all(line.as_bytes())
                .and_then(|_| w.write_all(&obj))
                .and_then(|_| w.write_all(b"\nendobj\n"))
                .map_err(err)?;
            pos += line.len() + obj.len() + 8
        }
        write!(
            w,
            "{table}trailer\n<< /Size {count} /Root 1 0 R >>\nstartxref\n{pos}\n%%EOF\n"
        )
        .map_err(err)
    }
}
