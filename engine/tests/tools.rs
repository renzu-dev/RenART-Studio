use renart_core::{tools::*, *};
#[test]
fn wand_bucket_selection_and_filter() -> Result<()> {
    let mut im = Image::new(5, 3, 0xff305070)?;
    for y in 0..3 {
        im.data()[y * 5 + 2] = 0xff005070
    }
    im.data()[0] = 0xff315271;
    let m = flood(&im, (1, 1), 5, None)?;
    assert_eq!(m.bounds(), Some((0, 0, 2, 3)));
    assert_eq!(m.get(3, 1), 0);
    let mut l = Layer::new("fill", Content::Raster(im));
    apply(&mut l, Some(&m), Filter::Fill(0xff001122))?;
    apply(&mut l, Some(&m), Filter::Invert)?;
    assert_eq!(l.sample(1, 1), 0xffffeedd);
    assert_eq!(l.sample(3, 1), 0xff305070);
    let outline = selection(
        5,
        3,
        (0, 0),
        (3, 2),
        Tool::Lasso,
        &[(1, 0), (3, 0), (3, 2), (1, 2)],
    )?;
    assert_eq!(outline.bounds(), Some((1, 0, 3, 2)));
    assert_eq!(outline.get(0, 1), 0);
    Ok(())
}
#[test]
fn masked_stroke_and_clone_use_separate_source() -> Result<()> {
    let mut im = Image::new(7, 3, 0xff305070)?;
    im.data()[7] = 0xffff00ff;
    let mut l = Layer::new("stamp", Content::Raster(im.clone()));
    let mask = selection(7, 3, (3, 1), (4, 1), Tool::Marquee, &[])?;
    let mut s = Stroke {
        tool: Tool::Clone,
        color: 0xff00ffff,
        radius: 2,
        opacity: 100,
        hardness: 100,
        selection: Some(&mask),
        source: Some(&im),
        offset: (-3, 0),
    };
    s.draw(&mut l, (3, 1), (3, 1));
    assert_eq!(l.sample(3, 1), 0xffff00ff);
    assert_eq!(im.pixels[10], 0xff305070);
    s.tool = Tool::Pencil;
    s.draw(&mut l, (1, 1), (6, 1));
    assert_eq!(l.sample(2, 1), 0xff305070);
    assert_eq!(l.sample(3, 1), s.color);
    s.tool = Tool::Erase;
    s.draw(&mut l, (3, 1), (3, 1));
    assert_eq!(l.sample(3, 1), 0);
    Ok(())
}
#[test]
fn transforms_preserve_masks_and_sources() -> Result<()> {
    let mut d = Document::new(6, 4)?;
    let mut l = Layer::new("badge", Content::Raster(Image::new(3, 2, 0xff882200)?));
    let mut m = Mask::new(3, 2, 0)?;
    m.edit()[0] = 255;
    l.mask = Some(m);
    l.tone = [20, 40, 10];
    let start = l.clone();
    transform(&mut l, Transform::Clockwise)?;
    assert_eq!((l.w, l.h), (2, 3));
    assert_eq!(l.mask_at(1, 0), 255);
    for _ in 0..3 {
        transform(&mut l, Transform::Clockwise)?
    }
    assert_eq!(l, start);
    transform(&mut l, Transform::FlipH)?;
    assert_eq!(l.mask_at(2, 0), 255);
    d.add(l)?;
    resize(&mut d, 12, 8, true)?;
    assert_eq!(d.layers[0].w, 6);
    assert_eq!(d.layers[0].image().unwrap().w, 3);
    assert_eq!(d.layers[0].mask_at(5, 0), 255);
    resize(&mut d, 16, 10, false)?;
    assert_eq!((d.layers[0].x, d.layers[0].y), (2, 1));
    assert!(resize(&mut d, 0, 128, false).is_err());
    assert_eq!(d.w, 16);
    Ok(())
}
#[test]
fn reads_first_release_project() {
    let mut buf = b"LYRFILE\x01".to_vec();
    for val in [2u32, 1, 1, 0, 0, 0, 0, 2, 1] {
        buf.extend(val.to_le_bytes())
    }
    buf.extend([100, 1, 0, 0, 100, 100, 100]);
    buf.extend([0; 4]);
    buf.extend(0xff669922u32.to_le_bytes());
    let d = project::read(&buf[..], |_| unreachable!()).unwrap();
    assert_eq!(&*d.render().pixels, &[0xff669922, 0xff669922]);
}
