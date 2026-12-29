use super::*;
fn sample(s: &str) -> Result<Art> {
    Art::read_svg(s, |_| Err("Unexpected bitmap".into()))
}
#[test]
fn edit_and_roundtrip() -> Result<()> {
    let mut a = sample(
        r##"<svg viewBox="-1 -2 64 32"><g transform="translate(1,2)" fill="#c0a"><path d="M0 0 C0 20 20 20 20 0 L0 0z"/><circle cx="10" cy="10" r="4"/></g></svg>"##,
    )?;
    let c = &mut a.objects[0].paths[0];
    assert_eq!(c.nodes[0].p, Pt(2., 4.));
    let before = c.pair(0);
    c.split(0, 0.35);
    let left = c.pair(0);
    let right = c.pair(1);
    for i in 0..=100 {
        let t = i as f32 / 100.;
        let p = if t < 0.35 {
            eval(left.0, left.1, t / 0.35)
        } else {
            eval(right.0, right.1, (t - 0.35) / 0.65)
        };
        assert!((p - eval(before.0, before.1, t)).len() < 0.0001)
    }
    a.objects[0].style.end = Some(0xeca033);
    a.objects[1].locked = true;
    a.objects[0].name = "Frost & \"dew\"".into();
    let mut data = vec![];
    a.svg(&mut data, |_| unreachable!()).unwrap();
    let copy = sample(std::str::from_utf8(&data).unwrap())?;
    assert_eq!(copy, a);
    assert_eq!(copy.objects[0].style.fill, Some(0xcc00aa));
    assert!((copy.objects[0].bounds().b - Pt(22., 19.)).len() < 0.0001);
    Ok(())
}
#[test]
fn closed_boolean_contours() -> Result<()> {
    let a = sample(
        r#"<svg><rect x="2" y="3" width="20" height="18"/><rect x="10" y="7" width="20" height="18"/></svg>"#,
    )?;
    use Operation::*;
    for (op, expected) in [
        (Union, [true, true, true]),
        (Subtract, [true, false, false]),
        (Intersect, [false, true, false]),
        (Exclude, [true, false, true]),
    ] {
        let out = combine(&a.objects[0], &a.objects[1], op)?;
        assert_eq!([4., 15., 27.].map(|x| out.hit(Pt(x, 12.), 0.01)), expected);
    }
    let b = Object::new(
        "hole",
        ellipse(Bounds::new(Pt(5., 5.), Pt(18., 18.))),
        Style::default(),
    );
    let ring = combine(&a.objects[0], &b, Subtract)?;
    assert!(!ring.hit(Pt(10., 10.), 0.1));
    let mut right = a.objects[0].clone();
    right.shift(Pt(8., 0.));
    let united = combine(&a.objects[0], &right, Union)?;
    assert!(united.hit(Pt(26., 8.), 0.01));
    Ok(())
}
#[test]
fn common_svg_commands_and_limits() {
    let c = path("m 0 0 h4 v2 l1 1 q3 1 2 2 t2 4 s2 1 5 2 a6 7 0 1 0 4 6 z").unwrap();
    assert!(c[0].closed);
    assert!(c[0].nodes.len() > 7);
    for text in [
        "<svg><script/></svg>",
        "<svg><image href='https://example.org' width='5' height='5'/></svg>",
        "<svg><path d='M 2 3 C4'/></svg>",
        "<svg width='1e90'/>",
        "<svg><g></svg>",
        "<svg><path d='M0 0 L2 2' filter='url(#a)'/></svg>",
        "<svg><path d='M0 0 Z 4'/></svg>",
    ] {
        assert!(sample(text).is_err(), "{text}")
    }
}
