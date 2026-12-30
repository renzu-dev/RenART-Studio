//! Bounded IDML import for page geometry and simple text stories.
//! No archive entries are extracted, and linked files are never opened.
use super::*;
const ERR: &str = "This IDML package is invalid or outside the supported text and page subset.";
fn u(b: &[u8], p: usize) -> Result<usize> {
    Ok(u16::from_le_bytes(b.get(p..p + 2).ok_or(ERR)?.try_into().unwrap()) as usize)
}
fn d(b: &[u8], p: usize) -> Result<usize> {
    Ok(u32::from_le_bytes(b.get(p..p + 4).ok_or(ERR)?.try_into().unwrap()) as usize)
}
fn archive(src: &[u8]) -> Result<HashMap<String, String>> {
    let end = src
        .windows(4)
        .rposition(|s| s == b"PK\x05\x06")
        .ok_or(ERR)?;
    let n = u(src, end + 10)?;
    if n > 4096 || src.len() > 128 << 20 {
        return Err(ERR.into());
    }
    let mut p = d(src, end + 16)?;
    let mut left = 16 << 20;
    let mut map = HashMap::new();
    for _ in 0..n {
        if src.get(p..p + 4) != Some(b"PK\x01\x02") {
            return Err(ERR.into());
        }
        let (size, out, offset) = (d(src, p + 20)?, d(src, p + 24)?, d(src, p + 42)?);
        let method = u(src, p + 10)?;
        let crc = d(src, p + 16)? as u32;
        let m = p + 46 + u(src, p + 28)?;
        let name = std::str::from_utf8(src.get(p + 46..m).ok_or(ERR)?).map_err(|_| ERR)?;
        p = m + u(src, p + 30)? + u(src, p + 32)?;
        if !(name == "designmap.xml"
            || name.starts_with("Spreads/")
            || name.starts_with("Stories/"))
            || !name.ends_with(".xml")
        {
            continue;
        }
        if out > left || src.get(offset..offset + 4) != Some(b"PK\x03\x04") {
            return Err(ERR.into());
        }
        left -= out;
        let k = offset + 30 + u(src, offset + 26)? + u(src, offset + 28)?;
        let bytes = src.get(k..k + size).ok_or(ERR)?;
        let mut raw = vec![0; out];
        match method {
            0 if size == out => raw.copy_from_slice(bytes),
            8 if crate::inflate::deflate(bytes, &mut raw).map_err(|_| ERR)? == bytes.len() => (),
            _ => return Err(ERR.into()),
        }
        let mut v = !0u32;
        for &b in &raw {
            v ^= b as u32;
            for _ in 0..8 {
                v = (v >> 1) ^ ((v & 1).wrapping_neg() & 0xedb88320)
            }
        }
        if !v != crc
            || map
                .insert(name.to_owned(), String::from_utf8(raw).map_err(|_| ERR)?)
                .is_some()
        {
            return Err(ERR.into());
        }
    }
    Ok(map)
}
fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let value = tag.split_once(&format!(" {name}="))?.1;
    let q = value.chars().next()?;
    if !matches!(q, '\'' | '"') {
        return None;
    }
    value[1..].split_once(q).map(|v| v.0)
}
fn tags<'a>(xml: &'a str, name: &'a str) -> impl Iterator<Item = &'a str> {
    xml.split('<')
        .filter(move |s| {
            s.strip_prefix(name)
                .is_some_and(|tail| tail.starts_with([' ', '\n', '\t', '>', '/']))
        })
        .filter_map(|v| v.split_once('>').map(|r| r.0))
}
fn nums<const N: usize>(s: &str) -> Result<[f32; N]> {
    let mut v = [0.; N];
    let mut parts = s.split_whitespace();
    for n in &mut v {
        *n = parts.next().ok_or(ERR)?.parse::<f32>().map_err(|_| ERR)?;
        if !n.is_finite() {
            return Err(ERR.into());
        }
    }
    Ok(v)
}
fn box_in(tag: &str, inner: &str) -> Result<BoxPt> {
    let [a, b, c, d, x, y] = nums(attr(tag, "ItemTransform").unwrap_or("1 0 0 1 0 0"))?;
    if b != 0. || c != 0. || a <= 0. || d <= 0. {
        return Err("Rotated or sheared IDML frames are outside this importer.".into());
    }
    let [t, l, h, r] = if let Some(v) = attr(tag, "GeometricBounds") {
        nums(v)?
    } else {
        let mut p = [
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        ];
        for point in tags(inner, "PathPointType") {
            let [x, y] = nums(attr(point, "Anchor").ok_or(ERR)?)?;
            p = [p[0].min(y), p[1].min(x), p[2].max(y), p[3].max(x)];
        }
        p
    };
    Ok(bounds(x + a * l, y + d * t, a * (r - l), d * (h - t)))
}
fn decode(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}
pub fn open(src: &[u8]) -> Result<Book> {
    let files = archive(src)?;
    let map = files.get("designmap.xml").ok_or(ERR)?;
    let mut b = Book::new(0., 0.);
    b.pages.clear();
    let mut styles = HashMap::new();
    let mut entries: Vec<_> = files.iter().collect();
    entries.sort_by_key(|(path, _)| *path);
    for (name, xml) in entries {
        if !name.starts_with("Stories/") {
            continue;
        }
        let tag = tags(xml, "Story").next().ok_or(ERR)?;
        let id = attr(tag, "Self").ok_or(ERR)?;
        let key = styles.len() as u32 + 1;
        let mut text = String::new();
        for t in xml.split('<') {
            if let Some(s) = t.strip_prefix("Content>") {
                text += &decode(s)
            }
            if t.starts_with("Br/") || t.starts_with("Br ") {
                text.push('\n')
            }
        }
        let fmt = tags(xml, "CharacterStyleRange").next().unwrap_or("");
        let size = attr(fmt, "PointSize")
            .and_then(|n| n.parse().ok())
            .unwrap_or(12.);
        let style = Style {
            size,
            bold: attr(fmt, "FontStyle").is_some_and(|s| s.contains("Bold")),
            ..Style::default()
        };
        if styles.insert(id, (key, style)).is_some() {
            return Err(ERR.into());
        }
        b.stories.insert(key, clean(&text).into());
    }
    let mut seen = HashSet::new();
    let mut count = 0;
    let mut chain = BTreeMap::new();
    for spread in tags(map, "idPkg:Spread") {
        let path = attr(spread, "src").ok_or(ERR)?;
        if !seen.insert(path) {
            return Err(ERR.into());
        }
        let xml = files.get(path).ok_or(ERR)?;
        let mut pages = vec![];
        for tag in tags(xml, "Page") {
            let r = box_in(tag, "")?;
            if b.pages.is_empty() {
                b.w = r.w;
                b.h = r.h;
            }
            if (b.w - r.w).abs() > 0.1 || (b.h - r.h).abs() > 0.1 || b.pages.len() >= MAX_PAGES {
                return Err(ERR.into());
            }
            pages.push((b.pages.len(), r));
            b.pages.push(vec![]);
        }
        for t in xml.split("<TextFrame ").skip(1) {
            let (tag, inner) = t.split_once('>').ok_or(ERR)?;
            let tag = format!(" {tag}");
            let Some(&(story, style)) = attr(&tag, "ParentStory").and_then(|id| styles.get(id))
            else {
                return Err(ERR.into());
            };
            let mut r = box_in(&tag, inner.split("</TextFrame>").next().unwrap_or(""))?;
            let &(page, base) = pages
                .iter()
                .find(|(_, v)| v.has(r.x + r.w / 2., r.y + r.h / 2.))
                .or_else(|| pages.first())
                .ok_or(ERR)?;
            r.x -= base.x;
            r.y -= base.y;
            count += 1;
            if count > MAX_FRAMES {
                return Err(LIMIT.into());
            }
            let i = b.add(page, r, BLACK, Content::Text { story, style });
            if let Some(id) = attr(&tag, "Self") {
                let next = attr(&tag, "NextTextFrame")
                    .filter(|s| *s != "n")
                    .map(str::to_owned);
                if chain
                    .insert(id.to_owned(), (page, i, story, next))
                    .is_some()
                {
                    return Err(ERR.into());
                }
            }
        }
    }
    if count == 0 {
        return Err("No supported text frames found in this IDML file.".into());
    }
    // IDML paint order can differ from reading order. Only change frame IDs,
    // and keep the original stack intact for the canvas.
    let mut linked = HashSet::new();
    for (_, _, _, next) in chain.values() {
        if let Some(id) = next {
            if !linked.insert(id) {
                return Err(ERR.into());
            }
        }
    }
    let mut visited = HashSet::new();
    for key in chain.keys().filter(|k| !linked.contains(*k)) {
        let mut ids = vec![];
        let mut positions = vec![];
        let mut here = key;
        while let Some((page, i, story, next)) = chain.get(here) {
            if !visited.insert(here)
                || *story != chain[key].2
                || positions.last().is_some_and(|&(p, _)| p > *page)
            {
                return Err(ERR.into());
            }
            positions.push((*page, *i));
            ids.push(b.pages[*page][*i].id);
            let Some(target) = next else { break };
            here = target;
        }
        ids.sort_unstable();
        for ((p, i), id) in positions.into_iter().zip(ids) {
            b.pages[p][i].id = id;
        }
    }
    if visited.len() != chain.len() {
        return Err(ERR.into());
    }
    b.prune();
    b.validate()?;
    Ok(b)
}
