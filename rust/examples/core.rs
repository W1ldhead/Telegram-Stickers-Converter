use std::{path::PathBuf, process::ExitCode};
use stickermaker::*;
fn main() -> ExitCode {
    let mut files = vec![];
    let mut out = None;
    let mut plan = Plan::default();
    let mut info = false;
    let mut args = std::env::args_os().skip(1);
    let usage = || {
        eprintln!(
            "core FILE... [-o DIR] [--mode first|start|speed] [--start SEC] [--info] [--emoji]"
        );
        ExitCode::from(2)
    };
    while let Some(a) = args.next() {
        match a.to_str() {
            Some("--out" | "-o") => {
                let Some(d) = args.next() else { return usage() };
                out = Some(PathBuf::from(d));
            }
            Some("--start") => {
                let Some(x) = args.next().and_then(|v| v.to_str()?.parse().ok()) else {
                    return usage();
                };
                plan.start = x;
            }
            Some("--mode") => {
                plan.mode = match args.next().as_deref().and_then(|v| v.to_str()) {
                    Some("first") => Mode::First,
                    Some("speed") => Mode::Speed,
                    Some("start") => Mode::Start,
                    _ => return usage(),
                }
            }
            Some("--info") => info = true,
            Some("--emoji") => plan.kind = Kind::Emoji,
            Some("-h" | "--help") => {
                let _ = usage();
                return ExitCode::SUCCESS;
            }
            Some(s) if s.starts_with('-') => return usage(),
            _ => files.push(PathBuf::from(a)),
        }
    }
    if files.is_empty() {
        return usage();
    }
    let tools = Tools(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../research/extracted/bin"));
    if let Err(e) = tools.check() {
        eprintln!("{e}");
        return ExitCode::from(2);
    }
    let mut failed = false;
    for f in files {
        let c = Cancel::default();
        let res = tools.probe(&f, &c).and_then(|i| {
            let (w, h) = plan.kind.content(i.width, i.height);
            println!(
                "{} {:.2} с, {} fps{} {}/{} {}{}{}×{} → {w}×{h}, поворот {}°",
                f.display(),
                i.duration,
                i.fps.label(),
                if i.vfr { " (переменная)" } else { "" },
                i.codec,
                i.pix_fmt,
                if i.alpha {
                    "прозрачность, "
                } else {
                    ""
                },
                if i.audio { "звук, " } else { "" },
                i.width,
                i.height,
                i.rotation
            );
            if info {
                return Ok(());
            }
            let dir = out
                .as_deref()
                .unwrap_or_else(|| i.path.parent().unwrap_or(std::path::Path::new(".")));
            check_folder(dir)?;
            let r = tools.convert(&i, dir, plan, &c, |_| {}, |l| println!("{l}"))?;
            println!(
                "Готово, {:.0} КБ, {} fps (CRF {}) → {}",
                r.size as f64 / 1024.,
                r.fps.label(),
                r.crf,
                r.path.display()
            );
            Ok(())
        });
        if let Err(e) = res {
            failed = true;
            eprintln!("{e}");
            if let Failure::Encoder(t) = e {
                eprintln!("{t}")
            }
        }
    }
    ExitCode::from(u8::from(failed))
}
