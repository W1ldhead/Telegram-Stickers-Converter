use super::*;
use std::{
    fs,
    path::Path,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};
#[derive(Debug)]
struct File(PathBuf);
impl DroppedFile for File {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        fs::read(&self.0).map_err(|e| e.to_string())
    }
}
fn render(app: &mut App, ctx: &Context, events: Vec<Event>, files: Vec<PathBuf>) {
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(760., 640.))),
        events,
        dropped_files: files
            .into_iter()
            .map(|f| Arc::new(File(f)) as DroppedFileHandle)
            .collect(),
        ..Default::default()
    };
    let out = ctx.run_ui(input, |ui| app.draw(ui));
    out.drop_without_applying_deltas();
}
fn click(app: &mut App, ctx: &Context, pos: Pos2) {
    // Repaint worker-driven enabled states before hit testing the next pointer event.
    render(app, ctx, vec![], vec![]);
    for pressed in [true, false] {
        render(
            app,
            ctx,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ],
            vec![],
        );
    }
}
fn until(app: &mut App, ctx: &Context, condition: impl Fn(&App) -> bool) {
    let timeout = Instant::now() + Duration::from_secs(90);
    while !condition(app) {
        assert!(Instant::now() < timeout, "worker timeout");
        thread::sleep(Duration::from_millis(20));
        app.events(ctx);
    }
}
#[test]
fn drop_queue_toggle_convert_cancel_close() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("Фото 1 (тест).PNG");
    let bad = dir.path().join("bad.jpg");
    fs::copy("assets/icon.png", &p).unwrap();
    fs::write(&bad, b"bad").unwrap();
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    app.settings = Settings::default();
    render(&mut app, &ctx, vec![], vec![]);
    render(
        &mut app,
        &ctx,
        vec![],
        vec![p.clone(), p.clone(), bad, "Cargo.toml".into()],
    );
    assert_eq!(app.rows.len(), 2);
    until(&mut app, &ctx, |a| {
        a.rows.iter().all(|r| !matches!(r.state, State::Probing))
    });
    assert!(app.rows[0].ready());
    assert!(matches!(app.rows[1].state, State::Unreadable(_)));
    // Remove the unreadable row without touching the actual file.
    click(&mut app, &ctx, pos2(705., 258.));
    assert_eq!(app.rows.len(), 1);
    assert!(dir.path().join("bad.jpg").is_file());
    click(&mut app, &ctx, pos2(650., 48.));
    assert_eq!(app.settings.kind, Kind::Emoji);
    click(&mut app, &ctx, pos2(650., 592.));
    assert!(app.workers.active.is_some());
    until(&mut app, &ctx, |a| a.workers.active.is_none());
    assert_eq!(app.summary, "Готово: 1");
    assert_eq!(app.progress, 1.);
    assert_eq!(app.last.as_deref(), Some(dir.path()));
    assert!(dir.path().join("Фото 1 (тест)_emoji.webm").is_file());
    click(&mut app, &ctx, pos2(480., 48.));
    assert_eq!(app.settings.kind, Kind::Sticker);
    assert!(app.rows[0].ready());
    assert!(app.last.is_none());
    app.start();
    until(&mut app, &ctx, |a| {
        matches!(a.rows[0].state, State::Processing(_))
    });
    click(&mut app, &ctx, pos2(650., 48.));
    assert_eq!(app.settings.kind, Kind::Sticker);
    thread::sleep(Duration::from_millis(100));
    click(&mut app, &ctx, pos2(650., 592.));
    assert!(app.workers.active.as_ref().unwrap().stopped());
    until(&mut app, &ctx, |a| a.workers.active.is_none());
    assert!(app.rows[0].ready());
    app.start();
    until(&mut app, &ctx, |a| {
        matches!(a.rows[0].state, State::Processing(_))
    });
    thread::sleep(Duration::from_millis(120));
    drop(app);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 3);
    assert_eq!(fs::read(p).unwrap(), include_bytes!("../assets/icon.png"));
}

#[test]
fn illustration_stays_inside_drop_target() {
    let ctx = Context::default();
    let center = pos2(380., 233.);
    for scale in [1.0, 1.25, 1.5, 2.0] {
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(760., 640.))),
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&ViewportId::ROOT)
            .unwrap()
            .native_pixels_per_point = Some(scale);
        let mut output = ctx.run_ui(input, |ui| art::stickers(ui.painter(), center, 1.05));
        let geometry = ctx.tessellate(std::mem::take(&mut output.shapes), output.pixels_per_point);
        output.drop_without_applying_deltas();
        let bounds = Rect::from_center_size(center, vec2(220., 132.));
        assert!(!geometry.is_empty());
        for primitive in geometry {
            if let epaint::Primitive::Mesh(mesh) = primitive.primitive {
                for vertex in mesh.vertices {
                    assert!(bounds.contains(vertex.pos), "{:?} at {scale}", vertex.pos);
                }
            }
        }
    }
}
