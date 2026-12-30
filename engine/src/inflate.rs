//! Bounded RFC 1950/1951 decoder for Photoshop ZIP planes.
use crate::Result;
const BAD: &str = "Invalid ZIP channel in PSD.";
struct Input<'a> {
    buf: &'a [u8],
    bit: usize,
}
impl Input<'_> {
    fn read(&mut self, count: usize) -> Result<usize> {
        if self.bit + count > self.buf.len() * 8 {
            return Err(BAD.into());
        }
        let mut n = 0;
        for i in 0..count {
            n |= (((self.buf[self.bit / 8] >> (self.bit % 8)) & 1) as usize) << i;
            self.bit += 1
        }
        Ok(n)
    }
    fn align(&mut self) {
        self.bit = self.bit.div_ceil(8) * 8;
    }
}
struct Codes {
    counts: [usize; 16],
    symbols: Vec<usize>,
}
impl Codes {
    fn new(lens: &[usize]) -> Result<Self> {
        let mut counts = [0; 16];
        let mut symbols = Vec::new();
        let mut left = 1i32;
        for (len, c) in counts.iter_mut().enumerate().skip(1) {
            for (i, &v) in lens.iter().enumerate() {
                if v == len {
                    *c += 1;
                    symbols.push(i)
                }
            }
            left = left * 2 - *c as i32;
            if left < 0 {
                return Err(BAD.into());
            }
        }
        Ok(Self { counts, symbols })
    }
    fn symbol(&self, input: &mut Input) -> Result<usize> {
        let (mut index, mut code) = (0, 0);
        for &n in &self.counts[1..] {
            code = 2 * code + input.read(1)?;
            if code < n {
                return Ok(self.symbols[index + code]);
            }
            code -= n;
            index += n
        }
        Err(BAD.into())
    }
}
fn dynamic(input: &mut Input) -> Result<(Codes, Codes)> {
    let nl = input.read(5)? + 257;
    let nd = input.read(5)? + 1;
    let nc = input.read(4)? + 4;
    let mut sizes = [0; 19];
    for &i in &[
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ][..nc]
    {
        sizes[i] = input.read(3)?
    }
    let tree = Codes::new(&sizes)?;
    let mut lens = vec![];
    while lens.len() < nl + nd {
        let (value, n) = match tree.symbol(input)? {
            16 => (*lens.last().ok_or(BAD)?, input.read(2)? + 3),
            17 => (0, input.read(3)? + 3),
            18 => (0, input.read(7)? + 11),
            x => (x, 1),
        };
        if lens.len() + n > nl + nd {
            return Err(BAD.into());
        }
        lens.resize(lens.len() + n, value);
    }
    if lens[256] == 0 {
        return Err(BAD.into());
    }
    Ok((Codes::new(&lens[..nl])?, Codes::new(&lens[nl..])?))
}
pub fn zlib(src: &[u8], dst: &mut [u8]) -> Result<()> {
    if src.len() < 6
        || src[0] & 15 != 8
        || src[1] & 32 != 0
        || !u16::from_be_bytes([src[0], src[1]]).is_multiple_of(31)
    {
        return Err(BAD.into());
    }
    let n = deflate(&src[2..], dst)?;
    let mut a = 1u32;
    let mut b = 0u32;
    for &v in dst.iter() {
        a = (a + v as u32) % 65521;
        b = (b + a) % 65521
    }
    if src.get(n + 2..n + 6) != Some(((b << 16) | a).to_be_bytes().as_slice()) {
        return Err(BAD.into());
    }
    Ok(())
}

/// Decode one raw deflate stream into a caller-bounded slice.
pub(crate) fn deflate(src: &[u8], dst: &mut [u8]) -> Result<usize> {
    let mut input = Input { buf: src, bit: 0 };
    let mut p = 0;
    loop {
        let last = input.read(1)?;
        let kind = input.read(2)?;
        if kind == 0 {
            input.align();
            let n = input.read(16)?;
            if n ^ input.read(16)? != 65535 {
                return Err(BAD.into());
            }
            let i = input.bit / 8;
            dst.get_mut(p..p + n)
                .ok_or(BAD)?
                .copy_from_slice(input.buf.get(i..i + n).ok_or(BAD)?);
            input.bit += n * 8;
            p += n;
        } else {
            let (lit, dist) = match kind {
                1 => {
                    let mut lengths = [8; 288];
                    lengths[144..256].fill(9);
                    lengths[256..280].fill(7);
                    (Codes::new(&lengths)?, Codes::new(&[5; 32])?)
                }
                2 => dynamic(&mut input)?,
                _ => return Err(BAD.into()),
            };
            loop {
                let k = lit.symbol(&mut input)?;
                if k < 256 {
                    *dst.get_mut(p).ok_or(BAD)? = k as u8;
                    p += 1;
                    continue;
                }
                if k == 256 {
                    break;
                }
                let j = k - 257;
                let base = *[
                    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67,
                    83, 99, 115, 131, 163, 195, 227, 258,
                ]
                .get(j)
                .ok_or(BAD)?;
                let len = base
                    + input.read(if j == 28 {
                        0
                    } else {
                        (j / 4).saturating_sub(1)
                    })?;
                let d = dist.symbol(&mut input)?;
                if d >= 30 {
                    return Err(BAD.into());
                }
                let bits = (d / 2).saturating_sub(1);
                let distance = if d < 4 {
                    d + 1
                } else {
                    1 + ((2 + (d % 2)) << bits) + input.read(bits)?
                };
                if distance > p || len > dst.len() - p {
                    return Err(BAD.into());
                }
                for _ in 0..len {
                    dst[p] = dst[p - distance];
                    p += 1
                }
            }
        }
        if last != 0 {
            break;
        }
    }
    input.align();
    if p != dst.len() {
        return Err(BAD.into());
    }
    Ok(input.bit / 8)
}

#[test]
fn dynamic_reference() {
    let text = b"bright orange blue mint charcoal and white ".repeat(200);
    let hex="789cedcad10980201400c055de6a66a2421988d1fa354203dcf7dd367b6d2bae99462db11d7789b38f15b9a599af74441a7b3cadaf0f555555555555555555555555555555555555555555555555d5fff505928c58dd";
    let raw = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect::<Vec<_>>();
    let mut out = vec![0; text.len()];
    zlib(&raw, &mut out).unwrap();
    assert_eq!(text, out);
    assert!(zlib(&raw, &mut out[..80]).is_err());
}
