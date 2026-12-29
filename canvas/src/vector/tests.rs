use super::*;
use crate::draw::Surface;
fn push(a: &mut App, b: A) -> Result<()> {
    a.action(b, 0, 0, false)
}
fn shot(a: &mut App, w: i32, h: i32, name: &str) -> Result<()> {
    let mut s = Surface::new(w, h)?;
    a.paint(&mut s);
    a.preview.wait();
    a.tick()?;
    a.paint(&mut s);
    for &(r, b) in &a.targets {
        assert!(
            r.l >= 0 && r.t >= 0 && r.r <= w && r.b <= h && r.h() > 0 && r.w() > 0,
            "{w}x{h} {r:?} {b:?}"
        );
        if !matches!(b, Field(6)) {
            assert_eq!(
                a.hit((r.l + r.r) / 2, (r.t + r.b) / 2),
                Some(b),
                "{w}x{h} {r:?}"
            )
        }
    }
    if let Some(p) = std::env::var_os("RENART_PREVIEW_DIR") {
        io::export(
            &s.capture()?,
            &PathBuf::from(p).join(format!("vector-{name}.png")),
        )?
    }
    Ok(())
}
#[test]
fn workspace() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.recent.clear();
    shot(&mut a, 1200, 750, "splash")?;
    a.splash = false;
    shot(&mut a, 1200, 750, "home")?;
    push(&mut a, New)?;
    shot(&mut a, 952, 600, "blank")?;
    push(&mut a, Demo)?;
    a.path = Some("Ascent.svg".into());
    a.saved = a.edit.art.clone();
    shot(&mut a, 1450, 920, "edit")?;
    shot(&mut a, 1008, 650, "compact")?;
    shot(&mut a, 952, 600, "small")?;
    push(&mut a, Use(Tool::Nodes))?;
    shot(&mut a, 1366, 768, "nodes")?;
    if let Some(p) = std::env::var_os("RENART_PREVIEW_DIR") {
        for ext in ["svg", "pdf", "png", "psd", "lyr"] {
            let f = PathBuf::from(&p).join(format!("Ascent.{ext}"));
            output::save(&a.edit.art, &f, 1)?;
            if ext == "svg" {
                let (copy, native) = output::open(&f)?;
                assert!(native);
                assert_eq!(copy.objects.len(), a.edit.art.objects.len());
                for (x, y) in copy.objects.iter().zip(&a.edit.art.objects) {
                    assert!(x == y, "Mismatch reopening {}", x.name);
                }
            }
        }
    }
    Ok(())
}

fn drag(a: &mut App, from: (i32, i32), to: (i32, i32), cancel: bool) -> Result<()> {
    a.action(Stage, from.0, from.1, false)?;
    a.motion(to.0, to.1);
    a.release(cancel);
    Ok(())
}
fn blank() -> Result<App> {
    let mut a = App::new(0)?;
    a.splash = false;
    push(&mut a, New)?;
    a.page = rect(0, 0, 1200, 800);
    a.stage = a.page;
    Ok(a)
}
#[test]
fn pen_nodes_and_handles() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let mut a = blank()?;
    push(&mut a, Use(Tool::Pen))?;
    drag(&mut a, (100, 100), (160, 50), false)?;
    a.hover(Some(Stage), 250, 200);
    drag(&mut a, (300, 100), (340, 140), false)?;
    drag(&mut a, (260, 320), (260, 320), false)?;
    drag(&mut a, (100, 100), (100, 100), false)?;
    let initial = a.edit.art.clone();
    let c = &initial.objects[0].paths[0];
    assert!(c.closed);
    assert_eq!(c.nodes[0].right, Pt(160., 50.));
    assert_eq!(c.nodes[1].left, Pt(260., 60.));
    push(&mut a, Use(Tool::Nodes))?;
    drag(&mut a, (300, 100), (320, 110), false)?;
    assert_eq!(a.node()?.0.nodes[1].left, Pt(280., 70.));
    drag(&mut a, (280, 70), (281, 51), false)?;
    assert_eq!(a.node()?.0.nodes[1].left, Pt(281., 51.));
    push(&mut a, NodeKind(false))?;
    assert_eq!(a.node()?.0.nodes[1].left, Pt(320., 110.));
    push(&mut a, NodeKind(true))?;
    assert_ne!(a.node()?.0.nodes[1].left, Pt(320., 110.));
    let ch = &a.edit.art.objects[0].paths[0];
    let (p, q) = ch.pair(2);
    let at = eval(p, q, 0.5);
    a.action(Stage, at.0.round() as i32, at.1.round() as i32, true)?;
    assert_eq!(a.node()?.0.nodes.len(), 4);
    push(&mut a, Remove)?;
    assert_eq!(a.edit.art.objects[0].paths[0].nodes.len(), 3);
    push(&mut a, ClosePath)?;
    assert!(!a.edit.art.objects[0].paths[0].closed);
    push(&mut a, Use(Tool::Pen))?;
    drag(&mut a, (400, 250), (400, 250), false)?;
    push(&mut a, Finish)?;
    assert_eq!(a.edit.art.objects.len(), 1);
    Ok(())
}
#[test]
fn drawing_selection_and_transform() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let mut a = blank()?;
    for (i, t) in [Tool::Rect, Tool::Oval, Tool::Star, Tool::Line, Tool::Pencil]
        .into_iter()
        .enumerate()
    {
        push(&mut a, Use(t))?;
        let x = 70 + 185 * i as i32;
        drag(&mut a, (x, 110), (x + 120, 270), false)?;
        assert_eq!(a.edit.art.objects.len(), i + 1)
    }
    assert_eq!(a.edit.art.objects[2].paths[0].nodes.len(), 10);
    drag(&mut a, (40, 50), (410, 300), false)?;
    assert_eq!(a.edit.sel, vec![0, 1]);
    push(&mut a, Align(0))?;
    push(&mut a, Merge(0))?;
    assert_eq!(a.edit.art.objects.len(), 4);
    push(&mut a, Undo)?;
    push(&mut a, Undo)?;
    push(&mut a, Layer(0))?;
    let old = a.edit.art.clone();
    drag(&mut a, (100, 200), (120, 180), true)?;
    assert_eq!(old, a.edit.art);
    drag(&mut a, (100, 200), (120, 180), false)?;
    assert_eq!(a.edit.bounds().unwrap().a, Pt(90., 90.));
    drag(&mut a, (210, 250), (240, 260), false)?;
    assert_eq!(a.edit.bounds().unwrap().size(), Pt(150., 170.));
    drag(&mut a, (165, 66), (274, 175), false)?;
    assert!((a.edit.bounds().unwrap().size() - Pt(170., 150.)).len() < 0.01);
    push(&mut a, Copy)?;
    push(&mut a, Paste)?;
    push(&mut a, Raise(-1))?;
    push(&mut a, Eye(4))?;
    push(&mut a, Lock(4))?;
    assert!(push(&mut a, Layer(4)).is_err());
    push(&mut a, All)?;
    assert_eq!(a.edit.sel.len(), 5);
    push(&mut a, Align(4))?;
    push(&mut a, Flip(true))?;
    push(&mut a, Rotate)?;
    push(&mut a, Duplicate)?;
    push(&mut a, Cut)?;
    assert_eq!(a.edit.art.objects.len(), 6);
    push(&mut a, Redo)?;
    push(&mut a, Use(Tool::Pan))?;
    drag(&mut a, (40, 90), (88, 90), false)?;
    assert_eq!(a.pan.0, 48.);
    a.wheel_at(50, 50, 120);
    assert!(a.zoom > 1.);
    push(&mut a, Zoom(0))?;
    assert_eq!(a.pan, Pt::default());
    Ok(())
}
#[test]
fn styles_type_and_sliders() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let mut a = blank()?;
    push(&mut a, Use(Tool::Rect))?;
    drag(&mut a, (10, 10), (205, 210), false)?;
    push(&mut a, Target(0))?;
    push(&mut a, Swatch(6))?;
    assert_eq!(a.style().fill, Some(COLORS[6]));
    push(&mut a, Target(1))?;
    push(&mut a, Swatch(11))?;
    push(&mut a, Target(2))?;
    push(&mut a, Swatch(3))?;
    assert_eq!(a.style().end, Some(COLORS[3]));
    push(&mut a, Clear(2))?;
    push(&mut a, Use(Tool::Dropper))?;
    push(&mut a, Target(1))?;
    a.action(Stage, 55, 55, false)?;
    assert_eq!(a.style().stroke, Some(COLORS[6]));
    a.apply_number(7, "Glacier")?;
    a.apply_number(6, "Logo")?;
    assert!(a.edit.art.objects[1].paths.len() > 3);
    assert_eq!(a.edit.art.objects[1].name, "Logo");
    a.apply_number(2, "100")?;
    a.apply_number(4, "350")?;
    assert!((a.edit.bounds().unwrap().size().0 - 350.).abs() < 0.1);
    assert!(a.apply_number(10, "50000").is_err());
    for t in [Tool::Text, Tool::Pen, Tool::Select] {
        push(&mut a, Use(t))?;
        shot(&mut a, 952, 600, &format!("tools-{t:?}"))?
    }
    for i in 0..=1 {
        let old = a.edit.art.clone();
        let track = a.slider(i).unwrap().track;
        a.action(Slider(i), track.r - 2, 0, false)?;
        a.motion(track.l + 5, 0);
        a.release(true);
        assert_eq!(old, a.edit.art);
        let count = a.past.len();
        a.action(Slider(i), track.l + 6, 0, false)?;
        a.motion(track.r - 13, 0);
        a.release(false);
        assert_eq!(a.past.len(), count + 1);
        push(&mut a, Undo)?;
        assert_eq!(old, a.edit.art);
    }
    a.nudge(1, -120)?;
    assert_eq!(a.style().alpha, 99);
    a.action(Slider(1), 0, 0, true)?;
    assert_eq!(a.style().alpha, 100);
    Ok(())
}
#[test]
fn exchange_with_images() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let folder = std::env::temp_dir().join(format!(
        "RenART-vectors-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&folder).unwrap();
    let mut a = Art::new(110, 80)?;
    a.objects.push(Object::bitmap(
        "Sample",
        Image::new(30, 40, 0xff77aa55)?,
        Bounds::new(Pt(8., 5.), Pt(95., 70.)),
    ));
    a.objects.push(Object::new(
        "Spot",
        ellipse(Bounds::new(Pt(40., 20.), Pt(80., 60.))),
        Style {
            fill: Some(0xff1144),
            alpha: 80,
            ..Style::default()
        },
    ));
    for ext in ["lyr", "psd", "svg", "pdf", "png"] {
        let f = folder.join(format!("art.{ext}"));
        output::save(&a, &f, 1)?;
        match ext {
            "png" => {
                let im = io::load(&f)?;
                assert_eq!(im.pixels[0] >> 24, 0);
                assert_eq!(im.pixels[20 * 110 + 20], 0xff77aa55)
            }
            "svg" => {
                let (copy, native) = output::open(&f)?;
                assert!(native);
                assert_eq!(copy, a);
                assert!(output::render(&f, &f).is_err())
            }
            "lyr" | "psd" => {
                let (copy, _) = output::open(&f)?;
                assert_eq!(copy.objects.len(), 2);
                assert!(copy.objects.iter().all(|o| o.image.is_some()));
                let g = folder.join(format!("placed-{ext}.svg"));
                output::save(&copy, &g, 1)?;
                std::fs::remove_file(f).unwrap();
                assert_eq!(output::open(&g)?.0, copy)
            }
            _ => (),
        }
    }
    std::fs::remove_dir_all(&folder).unwrap();
    Ok(())
}
#[test]
fn grouping_and_hex_entry() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let mut a = blank()?;
    for x in [100, 300, 500] {
        push(&mut a, Use(Tool::Oval))?;
        drag(&mut a, (x, 100), (x + 100, 230), false)?
    }
    a.edit.select(vec![0, 2]);
    push(&mut a, Group(true))?;
    assert_eq!(a.edit.sel, vec![1, 2]);
    push(&mut a, Cancel)?;
    drag(&mut a, (130, 140), (145, 150), false)?;
    assert_eq!(a.edit.sel.len(), 2);
    assert_eq!(a.edit.art.objects[2].bounds().a, Pt(515., 110.));
    push(&mut a, Target(0))?;
    a.apply_number(11, "#CE44FF")?;
    assert_eq!(a.edit.art.objects[1].style.fill, Some(0xce44ff));
    assert!(a.apply_number(11, "Oops").is_err());
    push(&mut a, Duplicate)?;
    let objects = &a.edit.art.objects;
    assert_ne!(objects[3].group, objects[1].group);
    assert_eq!(objects[3].group, objects[4].group);
    push(&mut a, Group(false))?;
    assert_eq!(a.edit.art.objects[3].group, 0);
    push(&mut a, Undo)?;
    push(&mut a, Redo)?;
    assert_eq!(a.edit.art.objects[4].group, 0);
    Ok(())
}
