use super::*;
use crate::draw::Surface;
fn shot(a: &mut App, w: i32, h: i32, name: &str) -> Result<()> {
    let mut s = Surface::new(w, h)?;
    a.paint(&mut s);
    a.preview.wait();
    a.tick()?;
    a.paint(&mut s);
    for &(r, action) in &a.hits {
        assert!(
            r.l >= 0 && r.t >= 0 && r.r <= w && r.b <= h,
            "{action:?} {r:?} {w}x{h}"
        );
        if !matches!(action, Stage) {
            assert_eq!(
                a.hit((r.l + r.r) / 2, (r.t + r.b) / 2),
                Some(action),
                "{name} {r:?}"
            )
        }
    }
    if let Some(dir) = std::env::var_os("RENART_PREVIEW_DIR") {
        io::export(
            &s.capture()?,
            &PathBuf::from(dir).join(format!("3d-{name}.png")),
        )?
    }
    Ok(())
}
fn click(a: &mut App, action: A) -> Result<()> {
    let r = a
        .hits
        .iter()
        .find(|(_, act)| *act == action)
        .unwrap_or_else(|| panic!("Missing {action:?}"))
        .0;
    a.action(action, (r.l + r.r) / 2, (r.t + r.b) / 2, false)
}
#[test]
fn workspace() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.recents.clear();
    shot(&mut a, 1280, 780, "splash")?;
    a.splash = false;
    shot(&mut a, 1280, 780, "home")?;
    click(&mut a, Demo)?;
    shot(&mut a, 1440, 856, "edit")?;
    if let Some(dir) = std::env::var_os("RENART_PREVIEW_DIR") {
        let dir = PathBuf::from(dir);
        io::export(&cover(880, 500)?, &dir.join("solstice-cover.png"))?;
        for ext in ["r3d", "glb", "gltf", "obj"] {
            let p = dir.join(format!("Solstice.{ext}"));
            output::save(&a.edit.scene, &p, SIZES[0], false)?;
            let back = output::open(&p)?;
            assert_eq!(back.triangle_count(), a.edit.scene.triangle_count());
        }
    }
    click(&mut a, Tab(2))?;
    shot(&mut a, 1008, 644, "studio")?;
    click(&mut a, Mode(true))?;
    shot(&mut a, 1008, 644, "compact")?;
    click(&mut a, Stage)?;
    a.release(false);
    assert!(a.edit.face.is_some());
    shot(&mut a, 1008, 644, "faces")?;
    click(&mut a, Extrude)?;
    shot(&mut a, 1008, 644, "extruded")?;
    click(&mut a, Undo)?;
    assert_eq!(a.edit.scene, solstice());
    Ok(())
}
#[test]
fn edit_and_cancel() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.action(New, 0, 0, false)?;
    shot(&mut a, 1008, 644, "blank")?;
    click(&mut a, Insert(0))?;
    shot(&mut a, 1008, 644, "cube")?;
    let old = a.edit.scene.clone();
    click(&mut a, Slider(0))?;
    a.motion(984, 280);
    assert!(a.edit.obj().unwrap().pos.0 > 0.);
    a.release(true);
    assert_eq!(a.edit.scene, old);
    click(&mut a, Stage)?;
    a.motion(533, 290);
    a.release(false);
    assert_ne!(a.edit.scene, old);
    a.action(Undo, 0, 0, false)?;
    assert_eq!(a.edit.scene, old);
    a.action(Redo, 0, 0, false)?;
    assert_ne!(a.edit.scene, old);
    a.apply_number(99, "Amber")?;
    a.apply_number(8, "1.5")?;
    assert!(a.apply_number(8, "NaN").is_err());
    a.action(Duplicate, 0, 0, false)?;
    assert_eq!(a.edit.scene.objects.len(), 2);
    a.action(Remove, 0, 0, false)?;
    assert_eq!(a.edit.obj().unwrap().name, "Amber");
    Ok(())
}
#[test]
fn textured_exchange() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let root = std::env::temp_dir().join(format!("renart-studio3d-{}", std::process::id()));
    std::fs::create_dir(&root).map_err(|e| e.to_string())?;
    let mut s = Scene {
        objects: vec![primitive(0)],
        ..Scene::default()
    };
    s.objects[0].texture = Some(Image::new(4, 3, 0xff32bbac)?);
    for ext in ["psd", "lyr", "png", "r3d", "glb", "gltf", "obj"] {
        let p = root.join(format!("mesh.{ext}"));
        output::save(&s, &p, (128, 96), true)?;
        if matches!(ext, "psd" | "lyr" | "png") {
            let im = output::texture(&p)?;
            assert_eq!((im.w, im.h), (128, 96));
            assert_eq!(im.pixels[0] >> 24, 0)
        } else {
            let b = output::open(&p)?;
            assert_eq!(b.triangle_count(), 12);
            if ext != "obj" {
                assert_eq!(s.objects[0].texture, b.objects[0].texture)
            }
        }
        std::fs::remove_file(p).map_err(|e| e.to_string())?;
    }
    std::fs::remove_dir(root).map_err(|e| e.to_string())?;
    Ok(())
}

#[test]
fn group_workflow() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.action(New, 0, 0, false)?;
    for (shape, x) in [(0, "-3"), (1, "-1"), (2, "3")] {
        a.action(Insert(shape), 0, 0, false)?;
        a.apply_number(0, x)?
    }
    a.action(All, 0, 0, false)?;
    assert_eq!(a.edit.ids().count(), 3);
    a.edit.select(1, true);
    assert_eq!(a.edit.ids().count(), 2);
    a.edit.select(1, true);
    assert_eq!(a.edit.id, Some(1));
    a.paint(&mut Surface::new(1008, 644)?);
    a.action(Fit, 0, 0, false)?;
    assert!(a.edit.scene.camera.distance < 20.);
    shot(&mut a, 1008, 644, "group")?;
    click(&mut a, Align(0, true))?;
    assert!(a.edit.scene.objects[1].pos.0.abs() < 0.001);
    a.action(Finish(3), 0, 0, false)?;
    assert!(a
        .edit
        .scene
        .objects
        .iter()
        .all(|o| o.color == FINISHES[3].1));
    let old = a.edit.scene.clone();
    a.action(Tool(3), 0, 0, false)?;
    a.action(Axis(1), 150, 140, false)?;
    a.motion(240, 140);
    a.motion(330, 140);
    a.release(false);
    assert!((a.edit.scene.objects[0].pos.2 - 3.).abs() < 0.001);
    a.action(Undo, 0, 0, false)?;
    assert_eq!(old, a.edit.scene);
    a.action(Duplicate, 0, 0, false)?;
    assert_eq!(a.edit.scene.objects.len(), 6);
    a.action(Only, 0, 0, false)?;
    assert_eq!(a.edit.scene.objects.iter().filter(|o| o.visible).count(), 3);
    a.action(Show, 0, 0, false)?;
    a.action(Remove, 0, 0, false)?;
    assert_eq!(a.edit.scene, old);
    a.action(Undo, 0, 0, false)?;
    assert_eq!(a.edit.ids().count(), 3);
    a.action(Store, 0, 0, false)?;
    a.action(Angle(2), 0, 0, false)?;
    a.action(Recall, 0, 0, false)?;
    assert_eq!(a.edit.scene.camera, old.camera);
    Ok(())
}
#[test]
fn edit_shared_corner_and_face() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.action(New, 0, 0, false)?;
    a.action(Insert(0), 0, 0, false)?;
    a.action(Points, 0, 0, false)?;
    shot(&mut a, 1008, 644, "vertex-mode")?;
    click(&mut a, Stage)?;
    a.release(false);
    let i = a.edit.vertex.unwrap();
    let start = a.edit.scene.clone();
    shot(&mut a, 1008, 644, "vertex")?;
    click(&mut a, Handle(i))?;
    let d = a.drag.as_ref().unwrap();
    let end = (d.x + 27, d.y - 28);
    a.motion(end.0, end.1);
    a.release(false);
    let points = &start.objects[0].mesh.points;
    assert_eq!(
        a.edit
            .obj()
            .unwrap()
            .mesh
            .points
            .iter()
            .zip(points)
            .filter(|(p, q)| p != q)
            .count(),
        1
    );
    a.action(Undo, 0, 0, false)?;
    assert_eq!(a.edit.scene, start);
    a.apply_number(24, "1.375")?;
    assert_eq!(a.edit.obj().unwrap().mesh.points[i].1, 1.375);
    a.action(Undo, 0, 0, false)?;
    a.action(Mode(true), 0, 0, false)?;
    a.action(Tool(4), 0, 0, false)?;
    a.action(Stage, 200, 200, false)?;
    a.motion(246, 205);
    a.release(false);
    assert_eq!(
        a.edit
            .obj()
            .unwrap()
            .mesh
            .points
            .iter()
            .zip(points)
            .filter(|(p, q)| p != q)
            .count(),
        4
    );
    a.action(Undo, 0, 0, false)?;
    a.action(Mode(false), 0, 0, false)?;
    a.action(Subdivide(true), 0, 0, false)?;
    a.action(Wire, 0, 0, false)?;
    shot(&mut a, 1008, 644, "rounded")?;
    a.action(Undo, 0, 0, false)?;
    assert_eq!(a.edit.scene, start);
    Ok(())
}

#[test]
fn pointer_zoom_and_lighting() -> Result<()> {
    let _codec = io::Codecs::start()?;
    let mut a = App::new(0)?;
    a.action(New, 0, 0, false)?;
    a.stage = rect(100, 100, 600, 400);
    for ortho in [false, true] {
        a.edit.scene.camera.ortho = ortho;
        let c = a.edit.scene.camera;
        let p = c.target + c.plane(120., -50., 400.);
        a.wheel_at(520, 250, 30);
        assert!(a.edit.scene.camera.distance < c.distance);
        a.wheel_at(520, 250, 90);
        let moved = a.edit.scene.camera;
        assert!((moved.distance - c.distance * 0.88).abs() < 1e-5);
        let (x, y) = moved.project(p, 600., 400.).unwrap();
        assert!((x - 420.).abs() < 0.001 && (y - 150.).abs() < 0.001);
        a.action(Undo, 0, 0, false)?;
        assert_eq!(a.edit.scene.camera, c);
    }
    for (i, preset) in LIGHTS.iter().enumerate() {
        let before = a.edit.scene.clone();
        a.action(Light(i), 0, 0, false)?;
        assert_eq!(a.edit.scene.background, preset.5);
        a.action(Undo, 0, 0, false)?;
        assert_eq!(before, a.edit.scene)
    }
    Ok(())
}
