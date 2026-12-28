use renart_core::*;
fn doc() -> Document {
    let mut d = Document::new(64, 32).unwrap();
    d.add(Layer::new(
        "base",
        Content::Raster(Image::new(64, 32, 0xff102030).unwrap()),
    ))
    .unwrap();
    d
}
#[test]
fn alpha() {
    assert_eq!(composite(0, 0x80abcdef, 255, Blend::Normal), 0x80abcdef);
    assert_eq!(
        composite(0xff0000ff, 0xffff0000, 128, Blend::Normal),
        0xff80007f
    );
    assert_eq!(
        composite(0xffff0000, 0xff00ff00, 255, Blend::Multiply),
        0xff000000
    );
    assert_eq!(
        composite(0xffff0000, 0xff00ff00, 255, Blend::Screen),
        0xffffff00
    );
    assert_eq!(
        composite(0x80000000, 0x80ffffff, 255, Blend::Normal),
        0xc0aaaaaa
    );
}
#[test]
fn transform_clip_pick() {
    let mut d = doc();
    let mut layer = Layer::new("rect", Content::Rect(0xffabcdef)).at(-10, 5);
    layer.resize(12, 10);
    d.add(layer).unwrap();
    assert_eq!(d.pick(1, 6), Some(1));
    assert_eq!(d.pick(2, 6), Some(0));
    assert_eq!(d.render().pixels[321], 0xffabcdef);
    d.layers[1].visible = false;
    assert_eq!(d.render().pixels[321], 0xff102030);
    d.layers[1].visible = true;
    d.shift(-1);
    assert_eq!(d.render().pixels[321], 0xff102030);
}
#[test]
fn history_is_copy_on_write() {
    let mut d = doc();
    let mut h = History::default();
    let base = d.size();
    for _ in 0..90 {
        h.begin(&d);
        d.layers[0].x += 1;
        h.prune(&d);
    }
    assert_eq!(h.bytes(&d), base);
    h.begin(&d);
    d.layers[0].paint((92, 2), (112, 2), 2, 0);
    assert_eq!(h.bytes(&d), base * 2);
    assert_eq!(d.render().pixels[0], 0);
    h.undo(&mut d);
    assert_eq!(d.layers[0].sample(95, 2), 0xff102030);
    h.redo(&mut d);
    assert_eq!(d.layers[0].sample(95, 2), 0);
    h.undo(&mut d);
    h.begin(&d);
    assert!(!h.can_redo());
}
#[test]
fn save_roundtrip_and_limits() {
    let mut d = doc();
    d.add(Layer::new("α", Content::Rect(0x80ffffff)).at(-33, 22))
        .unwrap();
    d.layers[1].blend = Blend::Overlay;
    let mut bytes = Vec::new();
    project::write(&d, &mut bytes).unwrap();
    assert_eq!(
        project::read(bytes.as_slice(), |_| unreachable!()).unwrap(),
        d
    );
    assert!(project::read(&bytes[..bytes.len() - 1], |_| unreachable!()).is_err());
    bytes[8..12].fill(255);
    assert!(project::read(bytes.as_slice(), |_| unreachable!()).is_err());
    assert!(Image::new(8192, 8192, 0).is_err());
}

#[test]
fn tones_keep_original_and_preserve_alpha() {
    let mut d = doc();
    let original = d.layers[0].image().unwrap().pixels.clone();
    d.layers[0].tone = [0, 0, -100];
    let gray = d.render().pixels[0];
    assert_eq!(gray & 255, (gray >> 8) & 255);
    assert_eq!(gray & 255, (gray >> 16) & 255);
    d.layers[0].tone = [100, 0, 0];
    assert_eq!(d.render().pixels[0], 0xffffffff);
    let mut b = vec![];
    project::write(&d, &mut b).unwrap();
    let mut reloaded = project::read(&b[..], |_| unreachable!()).unwrap();
    assert_eq!(reloaded.layers[0].tone, [100, 0, 0]);
    reloaded.layers[0].tone = [0; 3];
    assert_eq!(reloaded.render().pixels, original);
}
#[test]
fn transparent_neighbors_do_not_bleed() {
    let mut im = Image::new(2, 1, 0xff0000ff).unwrap();
    im.data()[1] = 0x00ff0000;
    assert_eq!(im.scaled(1, 0, 3, 1), 0x800000ff);
    assert_eq!(im.scaled(0, 0, 3, 1), 0xff0000ff);
    assert_eq!(im.scaled(2, 0, 3, 1), 0);
}
#[test]
fn oversized_or_invalid_input_is_rejected() {
    let mut a = doc();
    a.layers[0].x = i32::MIN;
    let mut b = vec![];
    project::write(&a, &mut b).unwrap();
    assert!(project::read(&b[..], |_| unreachable!()).is_err());
    for len in 0..96 {
        assert!(project::read(&b[..len], |_| unreachable!()).is_err());
    }
    assert!(Document::new(0, 1).is_err());
    assert!(Document::new(u32::MAX, u32::MAX).is_err());
}
