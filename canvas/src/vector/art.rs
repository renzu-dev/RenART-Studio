use crate::render;
use renart_core::{vector::*, Image, Result};
fn fill(c: u32, end: Option<u32>) -> Style {
    Style {
        fill: Some(c),
        end,
        ..Style::default()
    }
}
fn layer(a: &mut Art, name: &str, d: &str, c: u32, end: Option<u32>) -> Result<()> {
    let mut o = Object::new(name, Curve::default(), fill(c, end));
    o.paths = path(d)?;
    a.objects.push(o);
    Ok(())
}
fn disk(a: &mut Art, name: &str, x: f32, y: f32, r: f32, style: Style) {
    a.objects.push(Object::new(
        name,
        ellipse(Bounds::new(Pt(x - r, y - r), Pt(x + r, y + r))),
        style,
    ))
}
pub fn summit() -> Result<Art> {
    let mut a = Art::new(1200, 750)?;
    layer(
        &mut a,
        "Afterglow",
        "M0 0H1200V750H0Z",
        0x321355,
        Some(0xf85586),
    )?;
    a.objects[0].locked = true;
    let mut stars = Object::new("Constellation", Curve::default(), fill(0xffd6cb, None));
    stars.paths.clear();
    for i in 1..=78 {
        let x = (i * 97 % 1180 + 10) as f32;
        let y = (i * i * 7 % 257 + 15) as f32;
        if x < 564. && y < 250. {
            continue;
        }
        let r = if i % 7 == 0 { 4. } else { 1.3 };
        let c = Pt(x, y);
        let v = Pt(r, r);
        stars.paths.push(star(Bounds::new(c - v, c + v), 4, 0.33))
    }
    a.objects.push(stars);
    for (r, alpha) in [(296., 8), (253., 12), (217., 15)] {
        disk(
            &mut a,
            "Halo",
            809.,
            313.,
            r,
            Style {
                alpha,
                ..fill(0xff9293, None)
            },
        )
    }
    disk(
        &mut a,
        "Sun",
        809.,
        313.,
        190.,
        fill(0xfff1aa, Some(0xff574a)),
    );
    layer(&mut a,"High clouds","M0 297 C90 273 120 285 219 281 Q305 276 356 299 H0 Z M965 268Q1030 252 1124 260L1200 242V268Z M482 247Q571 228 713 247Z M709 295Q802 286 931 295Z",0xffabba,None)?;
    layer(
        &mut a,
        "Distant hills",
        "M0 337 L238 305 356 331 490 295 624 348 703 308 763 344 940 292 1050 325 1200 236V750H0Z",
        0xeb5a88,
        Some(0xfa9e78),
    )?;
    layer(
        &mut a,
        "West ridge",
        "M0 286L132 329 170 320 312 385 413 340 502 391 584 414 782 471 1200 412V750H0Z",
        0x943577,
        Some(0xf65b71),
    )?;
    layer(&mut a,"Violet summit","M220 500L412 410 496 384 581 312 626 334 751 200 786 239 806 237 906 336 968 298 1038 331 1200 274V750H220Z",0x3b1b5f,Some(0xf44480))?;
    layer(&mut a,"Sunlit face","M751 200L786 239 806 237 906 336 940 383 847 341 864 369 811 314 796 341 774 293 767 303 749 249 716 266Z M581 312L626 334 639 389 592 347 566 365Z M968 298L1038 331 1107 411 996 358Z",0xffc088,Some(0xf04d77))?;
    layer(&mut a,"Shadow","M749 249L671 364 702 346 677 398 735 337 725 364 774 293 767 303Z M806 237L857 297 818 270 806 282 777 250Z",0x622375,None)?;
    layer(
        &mut a,
        "Alpine lake",
        "M0 461H1200V750H0Z",
        0xffad81,
        Some(0xed366e),
    )?;
    let mut reflections = Object::new("Reflections", Curve::default(), fill(0xffede1, None));
    reflections.paths.clear();
    for i in 0..33 {
        let x = 792. + ((i * 373 % 157) as f32 - 78.) * (1. + i as f32 * 0.018);
        let y = 468. + (i * 49 % 121) as f32;
        let size = Pt((i * 7 % 36 + 6) as f32, 1.3);
        reflections
            .paths
            .push(ellipse(Bounds::new(Pt(x, y) - size, Pt(x, y) + size)))
    }
    a.objects.push(reflections);
    layer(
        &mut a,
        "Island",
        "M1200 329L1088 379 1002 403 974 430 812 464 1200 464Z",
        0x803068,
        None,
    )?;
    layer(
        &mut a,
        "East forest",
        "M1200 339L1084 411 999 441 958 467 885 482 1200 482Z",
        0x3a1f55,
        None,
    )?;
    layer(
        &mut a,
        "Headland",
        "M0 348C175 376 270 432 448 454L534 481 651 502H0Z",
        0x4a205d,
        Some(0x251544),
    )?;
    layer(
        &mut a,
        "Shore",
        "M0 421L182 453 316 526 552 544 653 581 1197 600 1200 750H0Z",
        0x301747,
        None,
    )?;
    layer(
        &mut a,
        "Pine ridge",
        "M0 584Q350 650 685 598T1200 430V750H0Z",
        0x17112f,
        None,
    )?;
    let mut trees = Object::new("Pines", Curve::default(), fill(0x17112f, None));
    trees.paths.clear();
    for i in 0..75 {
        let x = i as f32 * 16. + 4.;
        let y = if x < 430. {
            599. + x * 0.17
        } else if x > 940. {
            630. - (x - 940.) * 0.42
        } else {
            655.
        };
        let h = (i * 17 % 53 + 18) as f32 + (x - 560.).abs().powi(3) * 0.00000055;
        let mut pts = vec![Pt(x, y - h)];
        for n in 1..=5 {
            let t = n as f32 / 5.;
            pts.push(Pt(x + h * 0.19 * t, y - h + h * 0.86 * t));
            pts.push(Pt(x + h * 0.095 * t, y - h + h * 0.82 * t))
        }
        pts.push(Pt(x + h * 0.22, y));
        pts.push(Pt(x - h * 0.22, y));
        for n in (1..=5).rev() {
            let t = n as f32 / 5.;
            pts.push(Pt(x - h * 0.095 * t, y - h + h * 0.82 * t));
            pts.push(Pt(x - h * 0.19 * t, y - h + h * 0.86 * t))
        }
        trees.paths.push(polygon(pts, true))
    }
    a.objects.push(trees);
    layer(&mut a,"Swifts","M429 245 Q454 242 463 253 Q481 228 509 230 Q482 236 463 264 Q451 248 429 245Z M365 220Q378 218 386 226 Q396 209 413 210 Q396 216 387 232 Q375 222 365 220Z",0x311447,None)?;
    for (text, size, x, y) in [
        ("A L P I N E     S E R I E S     /     0 1", 19., 83., 79.),
        ("ASCENT", 107., 75., 122.),
        (
            "4 6 °   3 1 ′   N      /      1 2 °   0 3 ′   E",
            16.,
            81.,
            673.,
        ),
    ] {
        let mut t = render::lettering(text, "Segoe UI", size, true)?;
        t.shift(Pt(x, y));
        t.style = fill(0xffefd8, None);
        a.objects.push(t)
    }
    let mut line = Object::new(
        "Traverse",
        Curve::default(),
        Style {
            fill: None,
            stroke: Some(0xffbb98),
            width: 2.,
            ..Style::default()
        },
    );
    line.paths =
        path("M971 691L997 654 1012 676 1022 662 1042 691 Z M1055 691H1120 M1068 680H1120")?;
    a.objects.push(line);
    a.validate()?;
    Ok(a)
}
pub fn cover() -> Result<Image> {
    let mut a = summit()?;
    a.objects.truncate(a.objects.len() - 4);
    let mut img = render::render(&a, 1056, 594, 0.88, Pt(0., -36.), 0xff15141a)?;
    for (i, p) in img.data().iter_mut().enumerate() {
        let u = ((i % 1056) as f32 / 570.).clamp(0., 1.);
        let v = u * u * (3. - 2. * u);
        *p = crate::draw::mix(0x0b0916, *p, (v * 255.) as u32) | 0xff000000
    }
    Ok(img)
}
