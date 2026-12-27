use std::{fs, path::PathBuf};
use stickermaker::*;
fn tools() -> Tools {
    let t = Tools(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../research/extracted/bin"));
    t.check()
        .expect("Run scripts/extract.py before integration tests");
    t
}
#[test]
fn invalid_inputs_and_cancellation() {
    let dir = tempfile::tempdir().unwrap();
    assert!(Tools(dir.path().into()).check().is_err());
    assert!(check_folder(&dir.path().join("missing")).is_err());
    let p = dir.path().join("битый.MOV");
    fs::write(&p, b"bad").unwrap();
    assert!(supported(&p));
    let c = Cancel::default();
    assert_eq!(
        tools().probe(&p, &c).unwrap_err().to_string(),
        "Не удалось прочитать файл"
    );
    c.stop();
    assert!(matches!(tools().probe(&p, &c), Err(Failure::Cancelled)));
}
#[test]
fn photo_emoji_and_sticker_round_trip() {
    let tools = tools();
    let c = Cancel::default();
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("полупрозрачный файл.png");
    fs::copy("assets/icon.png", &p).unwrap();
    let i = tools.probe(&p, &c).unwrap();
    assert!(i.image && i.alpha && !i.audio);
    for start in [-1., 1., f64::NAN, f64::INFINITY] {
        assert!(
            Plan {
                mode: Mode::Start,
                start,
                ..Default::default()
            }
            .validate(&i)
            .is_err()
        );
    }
    for kind in [Kind::Emoji, Kind::Sticker] {
        let mut prev = 0.;
        let mut passes = vec![];
        let r = tools
            .convert(
                &i,
                t.path(),
                Plan {
                    kind,
                    ..Default::default()
                },
                &c,
                |v| {
                    assert!((prev..=1.).contains(&v));
                    prev = v;
                },
                |s| passes.push(s),
            )
            .unwrap();
        assert_eq!(prev, 1.);
        assert_eq!(r.crf, 15);
        assert!(passes[0].contains("CRF 30,"));
        let v = tools.probe(&r.path, &c).unwrap();
        assert_eq!((v.width, v.height), (kind.side(), kind.side()));
        assert_eq!(v.duration, 1.);
        assert_eq!(v.fps, Rate::whole(30));
        assert!(v.alpha && !v.audio && v.size <= 260000 && v.codec == "vp9");
    }
}
