use super::*;
fn fixed(_: Style, _: char) -> f32 {
    0.5
}
#[test]
fn threaded_flow_is_utf8_safe() {
    let mut b = Book::new(420., 600.);
    let style = Style {
        size: 10.,
        ..Style::default()
    };
    b.text(
        0,
        bounds(5., 5., 25., 10.),
        0,
        style,
        "Café au lait\n海辺へ",
    );
    let a = b.compose(fixed);
    assert_eq!(a.overflow, vec![(0, 1)]);
    b.pages.push(vec![]);
    b.add(
        1,
        bounds(10., 10., 35., 60.),
        0,
        b.pages[0][0].content.clone(),
    );
    let a = b.compose(fixed);
    assert!(a.overflow.is_empty());
    let text = &b.stories[&1];
    assert_eq!(&text[a.frames[&1].lines[0].range.clone()], "Café");
    assert_eq!(&text[a.frames[&2].lines[0].range.clone()], "au lait");
    assert!(a.frames[&2].non_latin);
    b.pages[0][0].rect.w = 100.;
    let a = b.compose(fixed);
    assert_eq!(&text[a.frames[&2].lines[0].range.clone()], "海辺へ");
    b.pages.remove(0);
    b.prune();
    assert_eq!(b.stories.len(), 1);
}
#[test]
fn project_and_images() -> Result<()> {
    let mut b = Book::new(600., 800.);
    b.text(
        0,
        bounds(10., 40., 200., 200.),
        0,
        Style::default(),
        "A & B – yes",
    );
    b.add(
        0,
        bounds(0., 0., 300., 200.),
        0,
        Content::Photo {
            image: Image::new(15, 9, 0xffcc9900)?,
            fill: true,
            pan: [40., 67.],
        },
    );
    b.duplicate_page(0);
    assert_ne!(b.pages[0][0].story(), b.pages[1][0].story());
    let raw = b.encode()?;
    let t = Book::decode(&raw)?;
    assert_eq!(b, t);
    assert!(Arc::ptr_eq(
        &t.pages[0][1].image_rect().unwrap().1.pixels,
        &t.pages[1][1].image_rect().unwrap().1.pixels
    ));
    for n in 0..raw.len() {
        assert!(Book::decode(&raw[..n]).is_err())
    }
    b.pages[1][1].rect.h = f32::NAN;
    assert!(b.encode().is_err());
    Ok(())
}
#[test]
fn print_geometry_and_overset() -> Result<()> {
    let mut b = Book::new(600., 800.);
    b.bleed = 9.;
    b.text(
        0,
        bounds(10., 10., 40., 5.),
        0,
        Style::default(),
        "Type (1)",
    );
    assert!(b.pdf(vec![], fixed, true).is_err());
    b.pages[0][0].rect = bounds(10., 10., 160., 105.);
    b.duplicate_page(0);
    let mut out = vec![];
    b.pdf(&mut out, fixed, true)?;
    let s = String::from_utf8_lossy(&out);
    assert!(
        s.contains("/Count 2")
            && s.contains("/TrimBox [9.0000 9.0000 609.0000 809.0000]")
            && s.contains(r"Type \(1\)")
    );
    Ok(())
}
