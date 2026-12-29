use super::*;
use std::{
    collections::BTreeMap,
    io::{self, Write},
};
const BAD: &str = "Malformed or unsupported SVG. Use plain paths, simple shapes and embedded PNGs.";
type Attr = BTreeMap<String, String>;
struct Scan<'a>(&'a str);
impl Scan<'_> {
    fn peek(&mut self) -> Option<u8> {
        self.0 = self
            .0
            .trim_start_matches(|c: char| c.is_ascii_whitespace() || c == ',');
        self.0.bytes().next()
    }
    fn num(&mut self) -> Result<f32> {
        self.peek();
        let b = self.0.as_bytes();
        let mut i = usize::from(matches!(b.first(), Some(b'+' | b'-')));
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1
        }
        if b.get(i) == Some(&b'.') {
            i += 1;
            while b.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1
            }
        }
        if matches!(b.get(i), Some(b'e' | b'E')) {
            i += 1;
            if matches!(b.get(i), Some(b'+' | b'-')) {
                i += 1
            }
            while b.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1
            }
        }
        let n = self.0[..i].parse::<f32>().map_err(|_| BAD)?;
        self.0 = &self.0[i..];
        if n.abs() <= 1e6 {
            Ok(n)
        } else {
            Err(BAD.into())
        }
    }
    fn pt(&mut self) -> Result<Pt> {
        Ok(Pt(self.num()?, self.num()?))
    }
    fn flag(&mut self) -> Result<bool> {
        let n = self.peek().ok_or(BAD)?;
        if n != 48 && n != 49 {
            return Err(BAD.into());
        }
        self.0 = &self.0[1..];
        Ok(n == 49)
    }
    fn list(&mut self) -> Result<Vec<f32>> {
        let mut v = vec![];
        while self.peek().is_some() {
            if v.len() > 200000 {
                return Err(BAD.into());
            }
            v.push(self.num()?)
        }
        Ok(v)
    }
}
fn cubic(c: &mut Curve, r: Pt, l: Pt, p: Pt) -> Result<()> {
    c.nodes.last_mut().ok_or(BAD)?.right = r;
    c.nodes.push(Node {
        p,
        left: l,
        right: p,
    });
    Ok(())
}
fn arc(c: &mut Curve, mut rad: Pt, phi: f32, large: bool, sweep: bool, p: Pt) -> Result<()> {
    let start = c.nodes.last().ok_or(BAD)?.p;
    if start == p {
        return Ok(());
    }
    rad = Pt(rad.0.abs(), rad.1.abs());
    if rad.0 == 0. || rad.1 == 0. {
        c.nodes.push(Node::new(p));
        return Ok(());
    }
    let inv = |d: Pt| Pt(1. / d.0, 1. / d.1);
    let a = ((start - p) * 0.5).turn(-phi).scale(inv(rad));
    let h = a.len().max(1.);
    let a = a * (1. / h);
    rad = rad * h;
    let center = Pt(a.1, -a.0)
        * (if large == sweep { -1. } else { 1. } * (1. / a.dot(a) - 1.).max(0.).sqrt());
    let u = a - center;
    let v = a * (-1.) - center;
    let mut delta = u.cross(v).atan2(u.dot(v));
    if sweep && delta < 0. {
        delta += std::f32::consts::TAU
    } else if !sweep && delta > 0. {
        delta -= std::f32::consts::TAU
    }
    let n = (delta.abs() / std::f32::consts::FRAC_PI_2).ceil().max(1.) as usize;
    let angle = delta / n as f32;
    let k = (angle / 4.).tan() * 4. / 3.;
    let map = |q: Pt| (start + p) * 0.5 + (center + q).scale(rad).turn(phi);
    for i in 0..n {
        let s = u.turn(angle * i as f32);
        let e = s.turn(angle);
        cubic(
            c,
            map(s + Pt(-s.1, s.0) * k),
            map(e - Pt(-e.1, e.0) * k),
            if i + 1 == n { p } else { map(e) },
        )?
    }
    Ok(())
}
pub fn path(d: &str) -> Result<Vec<Curve>> {
    let mut s = Scan(d);
    let mut paths = vec![];
    let mut c = Curve::default();
    let mut cmd = 0;
    let mut prev = 0;
    let mut p = Pt::default();
    let mut quad = p;
    let mut count = 0;
    while let Some(b) = s.peek() {
        count += 1;
        if count > 100000 {
            return Err(BAD.into());
        }
        if b.is_ascii_alphabetic() {
            cmd = b;
            s.0 = &s.0[1..]
        }
        let a = cmd.to_ascii_uppercase();
        let off = if cmd.is_ascii_lowercase() {
            p
        } else {
            Pt::default()
        };
        if a != b'M' && c.nodes.is_empty() {
            return Err(BAD.into());
        }
        match a {
            b'M' => {
                if !c.nodes.is_empty() {
                    paths.push(std::mem::take(&mut c))
                }
                c.nodes.push(Node::new(s.pt()? + off));
                cmd = if cmd == b'm' { b'l' } else { b'L' }
            }
            b'L' => c.nodes.push(Node::new(s.pt()? + off)),
            b'H' => c.nodes.push(Node::new(Pt(s.num()? + off.0, p.1))),
            b'V' => c.nodes.push(Node::new(Pt(p.0, s.num()? + off.1))),
            b'C' | b'S' => {
                let r = if a == b'C' {
                    s.pt()? + off
                } else if matches!(prev, b'C' | b'S') {
                    p * 2. - c.nodes.last().unwrap().left
                } else {
                    p
                };
                cubic(&mut c, r, s.pt()? + off, s.pt()? + off)?
            }
            b'Q' | b'T' => {
                quad = if a == b'Q' {
                    s.pt()? + off
                } else if matches!(prev, b'Q' | b'T') {
                    p * 2. - quad
                } else {
                    p
                };
                let e = s.pt()? + off;
                cubic(&mut c, p.mix(quad, 2. / 3.), e.mix(quad, 2. / 3.), e)?
            }
            b'A' => arc(
                &mut c,
                s.pt()?,
                s.num()?.to_radians(),
                s.flag()?,
                s.flag()?,
                s.pt()? + off,
            )?,
            b'Z' => {
                p = c.nodes[0].p;
                if c.nodes.len() > 1 && c.nodes.last().unwrap().p == p {
                    c.nodes[0].left = c.nodes.pop().unwrap().left
                }
                c.closed = true;
                paths.push(std::mem::take(&mut c));
                cmd = 0;
                prev = a;
                continue;
            }
            _ => return Err(BAD.into()),
        }
        p = c.nodes.last().ok_or(BAD)?.p;
        prev = a;
    }
    if !c.nodes.is_empty() {
        paths.push(c)
    }
    if paths.is_empty() {
        Err(BAD.into())
    } else {
        Ok(paths)
    }
}
#[derive(Clone, Copy)]
struct Matrix(Pt, Pt, Pt);
impl Matrix {
    fn id() -> Self {
        Self(Pt(1., 0.), Pt(0., 1.), Pt::default())
    }
    fn apply(self, p: Pt) -> Pt {
        self.2 + self.0 * p.0 + self.1 * p.1
    }
    fn then(self, t: Self) -> Self {
        Self(
            self.0 * t.0 .0 + self.1 * t.0 .1,
            self.0 * t.1 .0 + self.1 * t.1 .1,
            self.apply(t.2),
        )
    }
    fn parse(mut self, mut s: &str) -> Result<Self> {
        while !s.trim().is_empty() {
            let (name, r) = s.split_once('(').ok_or(BAD)?;
            let (n, r) = r.split_once(')').ok_or(BAD)?;
            let a = Scan(n).list()?;
            let mut t = Self::id();
            match (name.trim().trim_start_matches(',').trim(), a.as_slice()) {
                ("matrix", &[a, b, c, d, x, y]) => t = Self(Pt(a, b), Pt(c, d), Pt(x, y)),
                ("translate", [x] | [x, _]) => t.2 = Pt(*x, a.get(1).copied().unwrap_or(0.)),
                ("scale", [x] | [x, _]) => {
                    t.0 .0 = *x;
                    t.1 .1 = a.get(1).copied().unwrap_or(*x)
                }
                ("rotate", [deg] | [deg, _, _]) => {
                    let r = deg.to_radians();
                    t.0 = t.0.turn(r);
                    t.1 = t.1.turn(r);
                    if a.len() == 3 {
                        let p = Pt(a[1], a[2]);
                        t.2 = p - p.turn(r)
                    }
                }
                _ => return Err(BAD.into()),
            }
            self = self.then(t);
            s = r;
        }
        Ok(self)
    }
}
fn attrs(mut s: &str) -> Result<Attr> {
    let mut m = Attr::new();
    while !s.trim().is_empty() {
        let (key, rest) = s.trim_start().split_once('=').ok_or(BAD)?;
        let r = rest.trim_start();
        let q = r.chars().next().ok_or(BAD)?;
        if q != '"' && q != '\'' || key.trim().starts_with("on") {
            return Err(BAD.into());
        }
        let (v, r) = r[1..].split_once(q).ok_or(BAD)?;
        m.insert(
            key.trim().into(),
            v.replace("&quot;", "\"")
                .replace("&apos;", "'")
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&amp;", "&"),
        );
        s = r;
    }
    if let Some(css) = m.remove("style") {
        for pair in css.split(';').filter(|s| !s.trim().is_empty()) {
            let (k, v) = pair.split_once(':').ok_or(BAD)?;
            m.insert(k.trim().into(), v.trim().into());
        }
    }
    for key in [
        "clip-path",
        "mask",
        "filter",
        "stroke-dasharray",
        "class",
        "fill-opacity",
        "stroke-opacity",
        "mix-blend-mode",
        "marker-end",
        "marker-start",
        "vector-effect",
    ] {
        if m.get(key)
            .is_some_and(|v| !matches!(v.as_str(), "none" | "normal" | "1"))
        {
            return Err(format!(
                "Unsupported SVG property {key}. Convert effects to simple paths first."
            ));
        }
    }
    Ok(m)
}
fn get<'a>(a: &'a Attr, k: &str) -> &'a str {
    a.get(k).map_or("", String::as_str)
}
fn val(a: &Attr, k: &str, default: f32) -> Result<f32> {
    let Some(s) = a.get(k) else {
        return Ok(default);
    };
    let v = s
        .trim()
        .trim_end_matches("px")
        .parse::<f32>()
        .map_err(|_| BAD)?;
    if v.abs() <= 1e6 {
        Ok(v)
    } else {
        Err(BAD.into())
    }
}
fn paint(s: &str) -> Result<Option<u32>> {
    let c = match s.trim().to_ascii_lowercase().as_str() {
        "none" => return Ok(None),
        "black" => 0,
        "white" => 0xffffff,
        "red" => 0xff0000,
        "blue" => 255,
        "green" => 0x008000,
        "yellow" => 0xffff00,
        "gray" | "grey" => 0x808080,
        s if s.starts_with('#')
            && matches!(s.len(), 4 | 7)
            && s[1..].bytes().all(|b| b.is_ascii_hexdigit()) =>
        {
            let n = u32::from_str_radix(&s[1..], 16).map_err(|_| BAD)?;
            if s.len() == 4 {
                ((n & 15) | ((n & 240) << 4) | ((n & 3840) << 8)) * 17
            } else {
                n
            }
        }
        s if s.starts_with("rgb(") && s.ends_with(')') => {
            let x = Scan(&s[4..s.len() - 1]).list()?;
            if x.len() != 3 {
                return Err(BAD.into());
            }
            x.into_iter()
                .fold(0, |n, x| (n << 8) | x.clamp(0., 255.) as u32)
        }
        _ => return Err("Use hex or RGB colors and two-stop vertical gradients.".into()),
    };
    Ok(Some(c))
}
fn decode(url: &str) -> Result<Vec<u8>> {
    let b = url
        .strip_prefix("data:image/png;base64,")
        .ok_or("Only embedded PNG images are supported. Place external images separately.")?;
    let mut v = Vec::new();
    let mut rem = 0u32;
    let mut n = 0;
    for c in b.bytes() {
        let k = match c {
            b'A'..=b'Z' => c - 65,
            b'a'..=b'z' => c - 97 + 26,
            b'0'..=b'9' => c - 48 + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            c if c.is_ascii_whitespace() => continue,
            _ => return Err(BAD.into()),
        };
        rem = (rem << 6) | k as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            v.push((rem >> n) as u8)
        }
    }
    if !v.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(BAD.into());
    }
    Ok(v)
}

fn shape(tag: &str, a: &Attr) -> Result<Vec<Curve>> {
    let p = |x, y| Ok::<_, String>(Pt(val(a, x, 0.)?, val(a, y, 0.)?));
    let c = match tag {
        "path" => return path(get(a, "d")),
        "ellipse" | "circle" => {
            let c = p("cx", "cy")?;
            let r = if tag == "circle" {
                let r = val(a, "r", 0.)?;
                Pt(r, r)
            } else {
                p("rx", "ry")?
            };
            ellipse(Bounds::new(c - r, c + r))
        }
        "rect" | "image" => {
            let start = p("x", "y")?;
            let size = p("width", "height")?;
            if size.0 <= 0. || size.1 <= 0. {
                return Err(BAD.into());
            }
            let rx = val(a, "rx", val(a, "ry", 0.)?)?.clamp(0., size.0 / 2.);
            let ry = val(a, "ry", rx)?.clamp(0., size.1 / 2.);
            if tag == "rect" && rx * ry > 0. {
                let w = size.0 - 2. * rx;
                let h = size.1 - 2. * ry;
                return path(&format!("M {} {} h {w} a {rx} {ry} 0 0 1 {rx} {ry} v {h} a {rx} {ry} 0 0 1 -{rx} {ry} h -{w} a {rx} {ry} 0 0 1 -{rx} -{ry} v -{h} a {rx} {ry} 0 0 1 {rx} -{ry} Z",start.0+rx,start.1));
            }
            polygon(Bounds::new(start, start + size).corners(), true)
        }
        "line" => polygon([p("x1", "y1")?, p("x2", "y2")?], false),
        "polygon" | "polyline" => {
            let mut s = Scan(get(a, "points"));
            let mut v = vec![];
            while s.peek().is_some() {
                v.push(s.pt()?);
                if v.len() > 100000 {
                    return Err(BAD.into());
                }
            }
            polygon(v, tag == "polygon")
        }
        _ => {
            return Err(format!(
            "Unsupported SVG element <{tag}>. Expand symbols and outline text before importing."
        ))
        }
    };
    Ok(vec![c])
}
#[derive(Clone, Copy)]
struct Context {
    group: u32,
    style: Style,
    m: Matrix,
    show: bool,
}
impl Art {
    pub fn read_svg(mut s: &str, mut png: impl FnMut(&[u8]) -> Result<Image>) -> Result<Self> {
        if s.len() > 128 << 20 {
            return Err(BAD.into());
        }
        let mut ctx = Context {
            group: 0,
            style: Style::default(),
            m: Matrix::id(),
            show: true,
        };
        let mut stack = vec![];
        let mut scene = None;
        let mut grad = BTreeMap::<String, Vec<u32>>::new();
        let mut id = String::new();
        let mut cost = 0usize;
        let mut anchors = 0;
        let mut groups = 0;
        while !s.trim().is_empty() {
            let (_, r) = s.split_once('<').ok_or(BAD)?;
            if r.starts_with("!--") {
                s = r.split_once("-->").ok_or(BAD)?.1;
                continue;
            }
            let (tag, r) = r.split_once('>').ok_or(BAD)?;
            s = r;
            let tag = tag.trim();
            if tag.starts_with("?xml") {
                continue;
            }
            if let Some(end) = tag.strip_prefix('/') {
                let (expected, old) = stack.pop().ok_or(BAD)?;
                if end != expected {
                    return Err(BAD.into());
                }
                ctx = old;
                continue;
            }
            let single = tag.ends_with('/');
            let t = tag.trim_end_matches('/').trim_end();
            let (name, raw) = t.split_once(char::is_whitespace).unwrap_or((t, ""));
            let a = attrs(raw)?;
            let parent = ctx;
            if !single {
                if stack.len() > 64 {
                    return Err(BAD.into());
                }
                stack.push((name, ctx))
            }
            match name {
                "svg" => {
                    if scene.is_some() || stack.len() > 1 {
                        return Err(BAD.into());
                    }
                    let (w, h) = if let Some(v) = a.get("viewBox") {
                        let n = Scan(v).list()?;
                        if n.len() != 4 {
                            return Err(BAD.into());
                        }
                        ctx.m.2 = Pt(-n[0], -n[1]);
                        (n[2], n[3])
                    } else {
                        (val(&a, "width", 300.)?, val(&a, "height", 150.)?)
                    };
                    scene = Some(Self::new(w.round() as u32, h.round() as u32)?);
                }
                _ if scene.is_none() || stack.is_empty() => return Err(BAD.into()),
                "defs" | "title" | "desc" => continue,
                "linearGradient" => {
                    id = get(&a, "id").to_string();
                    if id.is_empty()
                        || !matches!(get(&a, "x2"), "0" | "0%")
                        || !matches!(get(&a, "y2"), "1" | "100%")
                        || a.contains_key("gradientTransform")
                        || a.contains_key("gradientUnits")
                    {
                        return Err(BAD.into());
                    }
                    grad.insert(id.clone(), vec![]);
                    continue;
                }
                "stop" => {
                    let colors = grad.get_mut(&id).ok_or(BAD)?;
                    if val(&a, "stop-opacity", 1.)? != 1.
                        || !(if colors.is_empty() {
                            matches!(get(&a, "offset"), "0" | "0%")
                        } else {
                            matches!(get(&a, "offset"), "1" | "100%")
                        })
                    {
                        return Err(BAD.into());
                    }
                    colors.push(paint(get(&a, "stop-color"))?.ok_or(BAD)?);
                    continue;
                }
                _ => (),
            }
            ctx.m = ctx.m.parse(get(&a, "transform"))?;
            if let Some(s) = a.get("fill") {
                if let Some(key) = s.strip_prefix("url(#").and_then(|v| v.strip_suffix(')')) {
                    let colors = grad.get(key).ok_or(BAD)?;
                    if colors.len() != 2 {
                        return Err(BAD.into());
                    }
                    ctx.style.fill = Some(colors[0]);
                    ctx.style.end = Some(colors[1])
                } else {
                    ctx.style.fill = paint(s)?;
                    ctx.style.end = None
                }
            }
            if let Some(s) = a.get("stroke") {
                ctx.style.stroke = paint(s)?
            }
            ctx.style.width = val(&a, "stroke-width", ctx.style.width)?;
            if a.contains_key("fill-rule") {
                ctx.style.even = get(&a, "fill-rule") == "evenodd"
            }
            ctx.style.alpha =
                (ctx.style.alpha as f32 * val(&a, "opacity", 1.)?.clamp(0., 1.)).round() as u8;
            ctx.show &= get(&a, "display") != "none" && get(&a, "visibility") != "hidden";
            if name == "g" && ctx.group == 0 {
                groups += 1;
                ctx.group = groups;
            }
            if name != "g" && name != "svg" {
                if stack.iter().any(|(t, _)| *t == "defs") {
                    return Err(BAD.into());
                }
                let paths = shape(name, &a)?;
                anchors += paths.iter().map(|c| c.nodes.len()).sum::<usize>();
                if anchors > 100000 {
                    return Err(BAD.into());
                }
                let image = if name == "image" {
                    let bytes = decode(a.get("href").or_else(|| a.get("xlink:href")).ok_or(BAD)?)?;
                    let img = png(&bytes)?;
                    cost += img.bytes();
                    if cost > crate::DOCUMENT_BYTES {
                        return Err(BAD.into());
                    }
                    Some(Arc::new(img))
                } else {
                    None
                };
                let mut o = Object {
                    group: ctx.group,
                    name: a
                        .get("data-name")
                        .or_else(|| a.get("id"))
                        .cloned()
                        .unwrap_or_else(|| name.to_owned()),
                    style: ctx.style,
                    visible: ctx.show,
                    locked: get(&a, "data-locked") == "1",
                    paths,
                    image,
                };
                if o.image.is_none() {
                    o.style.width *= ctx.m.0.cross(ctx.m.1).abs().sqrt();
                }
                o.map(|p| ctx.m.apply(p));
                let art = scene.as_mut().ok_or(BAD)?;
                if art.objects.len() >= 1024 {
                    return Err(BAD.into());
                }
                art.objects.push(o)
            }
            if single {
                ctx = parent
            }
        }
        if !stack.is_empty() {
            return Err(BAD.into());
        }
        let mut scene = scene.ok_or(BAD)?;
        scene.group_ids();
        scene.validate()?;
        Ok(scene)
    }
    pub fn svg(
        &self,
        mut w: impl Write,
        mut png: impl FnMut(&Image) -> io::Result<Vec<u8>>,
    ) -> io::Result<()> {
        self.validate().map_err(io::Error::other)?;
        writeln!(
            w,
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{0}" height="{1}" viewBox="0 0 {0} {1}" data-renart="vector-1">"#,
            self.w, self.h
        )?;
        writeln!(w, "<defs>")?;
        for (i, o) in self.objects.iter().enumerate() {
            if let (Some(a), Some(b)) = (o.style.fill, o.style.end) {
                writeln!(
                    w,
                    r##"<linearGradient id="v{i}" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stop-color="#{a:06x}"/><stop offset="1" stop-color="#{b:06x}"/></linearGradient>"##
                )?;
            }
        }
        writeln!(w, "</defs>")?;
        let mut current = 0;
        let color = |c: Option<u32>| c.map_or_else(|| "none".into(), |n| format!("#{n:06x}"));
        for (i, o) in self.objects.iter().enumerate() {
            if current != o.group {
                if current != 0 {
                    writeln!(w, "</g>")?
                }
                current = o.group;
                if current != 0 {
                    writeln!(w, "<g>")?
                }
            }
            let s = o.style;
            let attr = format!(
                r#"data-name="{}" data-locked="{}" display="{}" opacity="{}""#,
                crate::exchange::xml(&o.name),
                u8::from(o.locked),
                if o.visible { "inline" } else { "none" },
                s.alpha as f32 / 100.
            );
            if let Some(img) = &o.image {
                let n = &o.paths[0].nodes;
                let a = n[0].p;
                let b = n[1].p - a;
                let c = n[3].p - a;
                write!(w,"<image {attr} width=\"1\" height=\"1\" preserveAspectRatio=\"none\" transform=\"matrix({} {} {} {} {} {})\" xlink:href=\"",b.0,b.1,c.0,c.1,a.0,a.1)?;
                crate::exchange::data(&mut w, &png(img)?)?;
                writeln!(w, "\"/>")?;
                continue;
            }
            let fill = if s.end.is_some() && s.fill.is_some() {
                format!("url(#v{i})")
            } else {
                color(s.fill)
            };
            write!(w,"<path {attr} fill=\"{fill}\" fill-rule=\"{}\" stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"round\" stroke-linecap=\"round\" d=\"",if s.even{"evenodd"}else{"nonzero"},color(s.stroke),s.width)?;
            for c in &o.paths {
                let p = c.nodes[0].p;
                write!(w, "M{} {} ", p.0, p.1)?;
                for j in 0..c.count() {
                    let (a, b) = c.pair(j);
                    if a.right == a.p && b.left == b.p {
                        if !c.closed || j + 1 < c.count() {
                            write!(w, "L{} {} ", b.p.0, b.p.1)?
                        }
                    } else {
                        write!(
                            w,
                            "C{} {} {} {} {} {} ",
                            a.right.0, a.right.1, b.left.0, b.left.1, b.p.0, b.p.1
                        )?
                    }
                }
                if c.closed {
                    write!(w, "Z ")?
                }
            }
            writeln!(w, "\"/>")?
        }
        if current != 0 {
            writeln!(w, "</g>")?
        }
        writeln!(w, "</svg>")
    }
}
