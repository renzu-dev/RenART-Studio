use renart_core::*;
use std::io::Cursor;
fn sample() -> Document {
    let mut d = Document::new(5, 3).unwrap();
    let mut bg = Layer::new("White", Content::Rect(0xfffefefe));
    bg.resize(5, 3);
    d.add(bg).unwrap();
    let mut top = Layer::new(
        "Color ★",
        Content::Raster(Image::new(3, 3, 0xff4080c0).unwrap()),
    )
    .at(1, 0);
    top.mask = Some(Mask::new(3, 3, 255).unwrap());
    top.mask.as_mut().unwrap().edit()[3] = 0;
    top.opacity = 67;
    top.blend = Blend::Multiply;
    d.add(top).unwrap();
    let mut hide = Layer::new(
        "hidden",
        Content::Raster(Image::new(2, 2, 0xffff0000).unwrap()),
    )
    .at(-1, 2);
    hide.locked = true;
    hide.visible = false;
    d.add(hide).unwrap();
    d
}
#[test]
fn photoshop_round_trip() {
    let d = sample();
    let mut b = vec![];
    psd::write(&mut b, &d).unwrap();
    if let Some(path) = std::env::var_os("RENART_PREVIEW_DIR") {
        std::fs::write(std::path::PathBuf::from(path).join("layers.psd"), &b).unwrap()
    }
    let i = psd::read(Cursor::new(&b), false).unwrap();
    assert_eq!(i.doc.layers.len(), 3);
    assert_eq!(i.doc.layers[1].name, "Color ★");
    assert_eq!(i.doc.layers[1].opacity, 67);
    assert_eq!(i.doc.layers[1].mask, d.layers[1].mask);
    assert!(i.doc.layers[2].locked && !i.doc.layers[2].visible);
    assert_eq!(i.doc.layers[2].x, -1);
    assert_eq!(d.render(), i.doc.render());
    assert_eq!(
        d.render(),
        psd::read(Cursor::new(&b), true).unwrap().doc.render()
    );
    for n in 0..50 {
        assert!(psd::read(Cursor::new(&b[..n]), false).is_err())
    }
}
#[test]
fn compressed_flat() {
    let mut b = b"8BPS\0\x01\0\0\0\0\0\0\0\x03\0\0\0\x01\0\0\0\x03\0\x08\0\x03".to_vec();
    b.extend([0; 12]);
    b.extend([0, 1, 0, 2, 0, 4, 0, 2, 254, 48, 2, 100, 128, 150, 254, 0]);
    let i = psd::read(Cursor::new(&b), false).unwrap();
    assert_eq!(
        &*i.doc.render().pixels,
        &[0xff306400, 0xff308000, 0xff309600]
    );
    b.pop();
    assert!(psd::read(Cursor::new(&b), false).is_err());
}

#[test]
fn zip_and_prediction() {
    // Reference streams produced outside this crate with zlib.
    for (kind, hex) in [
        (2, "789c333030486998c6c0c000000bb9020b"),
        (3, "789c336060489111636060000004f500c7"),
    ] {
        let mut b = b"8BPS\0\x01\0\0\0\0\0\0\0\x03\0\0\0\x01\0\0\0\x03\0\x08\0\x03".to_vec();
        b.extend([0; 13]);
        b.push(kind);
        for i in (0..hex.len()).step_by(2) {
            b.push(u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        }
        assert_eq!(
            &*psd::read(Cursor::new(&b), false)
                .unwrap()
                .doc
                .render()
                .pixels,
            &[0xff306400, 0xff308000, 0xff309600]
        );
        *b.last_mut().unwrap() ^= 1;
        assert!(psd::read(Cursor::new(b), false).is_err());
    }
}
