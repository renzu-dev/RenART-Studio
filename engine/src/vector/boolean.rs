use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Union,
    Subtract,
    Intersect,
    Exclude,
}
/// Split outlines where the two inputs cross. Keep boundary fragments that
/// separate an included face from an excluded one, oriented toward the same side.
pub fn combine(a: &Object, b: &Object, op: Operation) -> Result<Object> {
    let mut sets = [vec![], vec![]];
    for (i, o) in [a, b].iter().enumerate() {
        if o.image.is_some() || o.paths.iter().any(|c| !c.closed || c.nodes.len() < 2) {
            return Err("Choose two closed vector shapes.".into());
        }
        let mut count = 0;
        for c in &o.paths {
            let p = c.flatten(0.16);
            count += p.len();
            if count > 2000 {
                return Err("Simplify each outline to fewer than 2,000 segments.".into());
            }
            sets[i].push(p)
        }
    }
    let edges = |i: usize| {
        sets[i]
            .iter()
            .flat_map(|c| c.windows(2).map(|p| (p[0], p[1])))
            .collect::<Vec<_>>()
    };
    let sides = [edges(0), edges(1)];
    let test = |q| {
        let has = |i: usize, even| inside(sets[i].iter().map(|p| wind(p, q)).sum(), even);
        let (l, r) = (has(0, a.style.even), has(1, b.style.even));
        match op {
            Operation::Union => l || r,
            Operation::Intersect => l && r,
            Operation::Subtract => l && !r,
            Operation::Exclude => l != r,
        }
    };
    let mut parts: Vec<(Pt, Pt)> = vec![];
    for i in 0..2 {
        for &(p, q) in &sides[i] {
            let d = q - p;
            if d.len() < 0.0001 {
                continue;
            }
            let mut ts = vec![0., 1.];
            for &(u, v) in &sides[1 - i] {
                let f = v - u;
                let det = d.cross(f);
                if det.abs() > 1e-7 {
                    let t = (u - p).cross(f) / det;
                    let s = (u - p).cross(d) / det;
                    if (0.0..=1.).contains(&t) && (-1e-5..=1.00001).contains(&s) {
                        ts.push(t)
                    }
                } else if d.cross(u - p).abs() < 0.001 {
                    for w in [u, v] {
                        ts.push(((w - p).dot(d) / d.dot(d)).clamp(0., 1.))
                    }
                }
            }
            ts.sort_by(f32::total_cmp);
            for pair in ts.windows(2) {
                let (x, y) = (p.mix(q, pair[0]), p.mix(q, pair[1]));
                if (x - y).len() < 0.001 {
                    continue;
                }
                let m = (x + y) * 0.5;
                let n = Pt(-d.1, d.0).unit() * 0.002;
                let (l, r) = (test(m + n), test(m - n));
                if l == r {
                    continue;
                }
                let (x, y) = if l { (x, y) } else { (y, x) };
                if parts.len() > 6000 {
                    return Err("Too many intersections.".into());
                }
                if !parts
                    .iter()
                    .any(|&(a, b)| (a - x).len() < 0.001 && (b - y).len() < 0.001)
                {
                    parts.push((x, y))
                }
            }
        }
    }
    let mut out = a.clone();
    out.name = format!("{op:?}");
    out.paths.clear();
    out.style.even = true;
    while let Some((first, mut end)) = parts.pop() {
        let mut pts = vec![first];
        while (end - first).len() > 0.003 {
            pts.push(end);
            let j = parts
                .iter()
                .position(|(from, _)| (*from - end).len() < 0.003)
                .ok_or("The outlines touch ambiguously. Move one shape slightly.")?;
            end = parts.swap_remove(j).1;
        }
        if pts.len() >= 3 {
            out.paths.push(polygon(pts, true))
        }
    }
    if out.paths.is_empty() {
        return Err("No area remains. Both originals are unchanged.".into());
    }
    Ok(out)
}
