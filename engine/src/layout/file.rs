//! RLAYOUT v1. Each shared pixel buffer is stored once. All counts are bounded.
use super::*;
const MAGIC: &[u8] = b"RenARTLayout\x01";
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n).ok_or(BAD)?;
        self.0 = b;
        Ok(a)
    }
    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn flag(&mut self) -> Result<bool> {
        match self.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(BAD.into()),
        }
    }
    fn u(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn f(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.u()?))
    }
    fn count(&mut self, max: usize) -> Result<usize> {
        let n = self.u()? as usize;
        if n > max {
            return Err(LIMIT.into());
        }
        Ok(n)
    }
}
fn put(v: &mut Vec<u8>, n: u32) {
    v.extend(n.to_le_bytes())
}
impl Book {
    pub fn encode(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let mut v = MAGIC.to_vec();
        for n in [self.w, self.h, self.margin, self.bleed] {
            put(&mut v, n.to_bits())
        }
        v.extend([self.columns, self.numbers as u8]);
        put(&mut v, self.stories.len() as u32);
        for (&id, s) in &self.stories {
            put(&mut v, id);
            put(&mut v, s.len() as u32);
            v.extend(s.as_bytes())
        }
        let mut images = HashMap::new();
        put(&mut v, self.pages.len() as u32);
        for page in &self.pages {
            put(&mut v, page.len() as u32);
            for f in page {
                put(&mut v, f.id);
                put(&mut v, f.ink);
                v.push(f.locked as u8);
                let r = f.rect;
                for n in [r.x, r.y, r.w, r.h] {
                    put(&mut v, n.to_bits())
                }
                match &f.content {
                    Content::Block => v.push(0),
                    Content::Text { story, style: s } => {
                        v.extend([1, s.face, s.bold as u8, s.align, s.columns]);
                        put(&mut v, *story);
                        for n in [s.size, s.leading, s.gap] {
                            put(&mut v, n.to_bits())
                        }
                    }
                    Content::Photo { image, fill, pan } => {
                        v.extend([2, *fill as u8]);
                        for n in pan {
                            put(&mut v, n.to_bits())
                        }
                        let k = Arc::as_ptr(&image.pixels);
                        if let Some(&i) = images.get(&k) {
                            put(&mut v, i)
                        } else {
                            let n = images.len() as u32;
                            images.insert(k, n);
                            put(&mut v, n);
                            put(&mut v, image.w);
                            put(&mut v, image.h);
                            for &c in image.pixels.iter() {
                                put(&mut v, c)
                            }
                        }
                    }
                }
            }
        }
        Ok(v)
    }
    pub fn decode(src: &[u8]) -> Result<Self> {
        let mut d = Reader(src);
        if d.take(MAGIC.len())? != MAGIC {
            return Err(BAD.into());
        }
        let mut b = Self::new(d.f()?, d.f()?);
        b.margin = d.f()?;
        b.bleed = d.f()?;
        b.columns = d.byte()?;
        b.numbers = d.flag()?;
        for _ in 0..d.count(MAX_FRAMES)? {
            let id = d.u()?;
            let n = d.count(32760)?;
            let s = std::str::from_utf8(d.take(n)?).map_err(|_| BAD)?;
            if b.stories.insert(id, Arc::from(s)).is_some() {
                return Err(BAD.into());
            }
        }
        b.pages.clear();
        let mut left = MAX_FRAMES;
        let mut bytes = 96 << 20;
        let mut images: Vec<Image> = vec![];
        for _ in 0..d.count(MAX_PAGES)? {
            let n = d.count(left)?;
            left -= n;
            let mut page = vec![];
            for _ in 0..n {
                let id = d.u()?;
                let ink = d.u()?;
                let locked = d.flag()?;
                let rect = bounds(d.f()?, d.f()?, d.f()?, d.f()?);
                let content = match d.byte()? {
                    0 => Content::Block,
                    1 => {
                        let face = d.byte()?;
                        let bold = d.flag()?;
                        let align = d.byte()?;
                        let columns = d.byte()?;
                        let story = d.u()?;
                        Content::Text {
                            story,
                            style: Style {
                                face,
                                bold,
                                align,
                                columns,
                                size: d.f()?,
                                leading: d.f()?,
                                gap: d.f()?,
                            },
                        }
                    }
                    2 => {
                        let fill = d.flag()?;
                        let pan = [d.f()?, d.f()?];
                        let j = d.count(images.len())?;
                        if j == images.len() {
                            let (w, h) = (d.u()?, d.u()?);
                            let n = crate::area(w, h)? * 4;
                            if n > bytes {
                                return Err(LIMIT.into());
                            }
                            bytes -= n;
                            let pixels = d
                                .take(n)?
                                .as_chunks::<4>()
                                .0
                                .iter()
                                .map(|a| u32::from_le_bytes(*a))
                                .collect();
                            images.push(Image {
                                w,
                                h,
                                pixels: Arc::new(pixels),
                            })
                        }
                        Content::Photo {
                            image: images[j].clone(),
                            fill,
                            pan,
                        }
                    }
                    _ => return Err(BAD.into()),
                };
                page.push(Frame {
                    id,
                    ink,
                    locked,
                    rect,
                    content,
                })
            }
            b.pages.push(page)
        }
        if !d.0.is_empty() {
            return Err(BAD.into());
        }
        b.validate()?;
        Ok(b)
    }
}
