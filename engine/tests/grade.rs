use renart_core::{color, project, psd, Content, Document, Image, Layer, Mask};
#[test]
fn colors() {
    for c in [
        0xff001628, 0xff00ffff, 0xff81e3a4, 0xff000000, 0xffeeeeee, 0xffff003a, 0xff479feb,
    ] {
        assert_eq!(color::rgb(color::hsv(c)), c)
    }
    let mut l = Layer::new("a", Content::Rect(0xb9827398));
    for i in 0..9 {
        l.adjust(i, 60);
        assert_eq!(l.adjustment(i), 60);
        let value = l.tone_pixel(0xb9827398);
        assert_ne!(value, 0xb9827398, "{}", color::LABELS[i]);
        assert_eq!(value >> 24, 0xb9);
        l.adjust(i, 0)
    }
    l.neutralize(0xffc8af8c);
    assert_eq!(l.tone_pixel(0xffc8af8c) & 0xffffff, 0xababab);
}
#[test]
fn layer_appearance_survives_psd() {
    let mut d = Document::new(8, 4).unwrap();
    let mut l = Layer::new(
        "ink",
        Content::Raster(Image::new(8, 4, 0xffc83122).unwrap()),
    );
    l.grade = [-12, 15, 30, 10, -25, 8];
    l.tone = [4, -10, 26];
    let mut m = Mask::new(8, 4, 255).unwrap();
    m.edit()[0] = 0;
    m.feather(1);
    assert!((1..255).contains(&m.get(0, 0)));
    l.mask = Some(m);
    l.mask_density = 63;
    d.add(l).unwrap();
    let mut ps = vec![];
    psd::write(&mut ps, &d).unwrap();
    let other = psd::read(std::io::Cursor::new(ps), false).unwrap().doc;
    assert_eq!(other.render(), d.render());
    assert_eq!(other.layers[0].grade, [0; 6]);
}
#[test]
fn legacy_v2_with_mask() {
    let mut b = b"LYRFILE\x02".to_vec();
    for n in [1u32, 1, 1, 0, 0, 0, 0, 1, 1] {
        b.extend(n.to_le_bytes())
    }
    b.extend([
        100, 1, 0, 0, 100, 100, 100, 1, 0, 0, 0, 1, 0, 0, 0, 150, 0, 0, 0, 0, 10, 20, 30, 255,
    ]);
    let d = project::read(b.as_slice(), |_| unreachable!()).unwrap();
    assert_eq!(d.layers[0].sample(0, 0), 0x961e140a);
    assert_eq!(d.layers[0].grade, [0; 6]);
}
