//! Single page PDF. Only deliberately placed pixel images become XObjects.
use super::*;
use std::io::{self, Write};
fn stream(dict: &str, data: &[u8]) -> Vec<u8> {
    let mut v = format!("<< {dict} /Length {} >>\nstream\n", data.len()).into_bytes();
    v.extend_from_slice(data);
    v.extend_from_slice(b"\nendstream");
    v
}
fn rgb(c: u32) -> String {
    format!(
        "{:.6} {:.6} {:.6}",
        (c >> 16 & 255) as f32 / 255.,
        (c >> 8 & 255) as f32 / 255.,
        (c & 255) as f32 / 255.
    )
}
impl Art {
    pub fn pdf(&self, mut out: impl Write) -> io::Result<()> {
        self.validate().map_err(io::Error::other)?;
        let mut objects = vec![
            b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
            b"<< /Type /Pages /Count 1 /Kids [3 0 R] >>".to_vec(),
            vec![],
            vec![],
        ];
        let mut states = String::new();
        let mut images = String::new();
        let mut shades = String::new();
        let mut buf =
            format!("q 0.75 0 0 -0.75 0 {} cm 1 J 1 j\n", self.h as f32 * 0.75).into_bytes();
        for (i, o) in self.objects.iter().enumerate().filter(|(_, o)| o.visible) {
            let s = o.style;
            let alpha = s.alpha as f32 / 100.;
            states += &format!("/O{i} << /ca {alpha} /CA {alpha} >> ");
            writeln!(buf, "q /O{i} gs")?;
            if let Some(img) = &o.image {
                let dict = format!(
                    "/Type /XObject /Subtype /Image /Width {} /Height {} /BitsPerComponent 8",
                    img.w, img.h
                );
                let mask: Vec<_> = img.pixels.iter().map(|p| (p >> 24) as u8).collect();
                let data: Vec<_> = img
                    .pixels
                    .iter()
                    .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
                    .collect();
                objects.push(stream(&format!("{dict} /ColorSpace /DeviceGray"), &mask));
                objects.push(stream(
                    &format!("{dict} /ColorSpace /DeviceRGB /SMask {} 0 R", objects.len()),
                    &data,
                ));
                images += &format!("/I{i} {} 0 R ", objects.len());
                let n = &o.paths[0].nodes;
                let x = n[1].p - n[0].p;
                let y = n[0].p - n[3].p;
                writeln!(
                    buf,
                    "{} {} {} {} {} {} cm /I{i} Do Q",
                    x.0, x.1, y.0, y.1, n[3].p.0, n[3].p.1
                )?;
                continue;
            }
            let mut path = vec![];
            for c in &o.paths {
                let p = c.nodes[0].p;
                writeln!(path, "{} {} m", p.0, p.1)?;
                for j in 0..c.count() {
                    let (a, b) = c.pair(j);
                    if a.p == a.right && b.left == b.p {
                        writeln!(path, "{} {} l", b.p.0, b.p.1)?
                    } else {
                        writeln!(
                            path,
                            "{} {} {} {} {} {} c",
                            a.right.0, a.right.1, b.left.0, b.left.1, b.p.0, b.p.1
                        )?
                    }
                }
                if c.closed {
                    writeln!(path, "h")?
                }
            }
            let rule = if s.even { "*" } else { "" };
            if let Some(fill) = s.fill {
                let b = o.bounds();
                if let Some(end) = s.end.filter(|_| b.size().1 > 0.) {
                    shades+=&format!("/G{i} << /ShadingType 2 /ColorSpace /DeviceRGB /Coords [0 {} 0 {}] /Function << /FunctionType 2 /Domain [0 1] /C0 [{}] /C1 [{}] /N 1 >> /Extend [true true] >> ",b.a.1,b.b.1,rgb(fill),rgb(end));
                    writeln!(buf, "q")?;
                    buf.extend_from_slice(&path);
                    writeln!(buf, "W{rule} n /G{i} sh Q")?
                } else {
                    writeln!(buf, "{} rg", rgb(fill))?;
                    buf.extend_from_slice(&path);
                    writeln!(buf, "f{rule}")?
                }
            }
            if let Some(st) = s.stroke.filter(|_| s.width > 0.) {
                writeln!(buf, "{} RG {} w", rgb(st), s.width)?;
                buf.extend_from_slice(&path);
                writeln!(buf, "S")?
            }
            writeln!(buf, "Q")?
        }
        writeln!(buf, "Q")?;
        objects[2]=format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Contents 4 0 R /Resources << /ExtGState << {states} >> /Shading << {shades} >> /XObject << {images} >> >> >>",self.w as f32*0.75,self.h as f32*0.75).into_bytes();
        objects[3] = stream("", &buf);
        let header = b"%PDF-1.4\n%\x92\x93\x94\x95\n";
        out.write_all(header)?;
        let mut pos = header.len();
        let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
        let count = objects.len() + 1;
        for (i, data) in objects.into_iter().enumerate() {
            let line = format!("{} 0 obj\n", i + 1);
            table += &format!("{pos:010} 00000 n \n");
            out.write_all(line.as_bytes())?;
            out.write_all(&data)?;
            out.write_all(b"\nendobj\n")?;
            pos += line.len() + data.len() + 8
        }
        write!(
            out,
            "{table}trailer\n<< /Size {count} /Root 1 0 R >>\nstartxref\n{pos}\n%%EOF\n"
        )
    }
}
