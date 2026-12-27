use crate::{Cancel, Failure, Info, Kind, Plan, Rate, Tools, process::run};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
const BUDGET: u64 = 260000;
#[derive(Debug)]
pub struct Outcome {
    pub path: PathBuf,
    pub size: u64,
    pub crf: u8,
    pub fps: Rate,
    pub reduced: bool,
    pub width: u32,
    pub height: u32,
}
pub fn check_folder(folder: &Path) -> Result<(), Failure> {
    if !folder.is_dir() {
        return Err(Failure::Message(format!(
            "Папка не существует: {}",
            folder.display()
        )));
    }
    tempfile::NamedTempFile::new_in(folder)
        .map(drop)
        .map_err(|_| Failure::Message(format!("Нет прав на запись в папку: {}", folder.display())))
}
fn publish(
    path: &Path,
    src: &Path,
    folder: &Path,
    kind: Kind,
    c: &Cancel,
) -> Result<PathBuf, Failure> {
    let mut temp = tempfile::NamedTempFile::new_in(folder)?;
    io::copy(&mut fs::File::open(path)?, &mut temp)?;
    temp.as_file().sync_all()?;
    for n in 1u64.. {
        c.check()?;
        let mut name = src.file_stem().unwrap_or_default().to_owned();
        name.push(format!("_{}", kind.name()));
        if n > 1 {
            name.push(format!("_{n}"));
        }
        name.push(".webm");
        let dst = folder.join(name);
        if dst.try_exists()? {
            continue;
        }
        match temp.persist_noclobber(&dst) {
            Ok(_) => return Ok(dst),
            Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => temp = e.file,
            Err(e) => return Err(e.error.into()),
        }
    }
    Err(Failure::Message("Не удалось выбрать имя файла".into()))
}
fn verify(v: &Info, k: Kind, alpha: bool) -> Result<(), Failure> {
    let mut errors = vec![];
    if !v.format.split(',').any(|s| s == "webm") {
        errors.push(format!("контейнер {}, а нужен WebM", v.format))
    }
    if v.codec != "vp9" {
        errors.push(format!("кодек {}, а нужен VP9", v.codec))
    }
    let (w, h) = (v.width, v.height);
    match k {
        Kind::Emoji if (w, h) != (100, 100) => {
            errors.push(format!("размер {w}×{h}, а у эмодзи нужен 100×100"))
        }
        Kind::Sticker if w.max(h) != 512 => {
            errors.push(format!("размер {w}×{h}, а нужна сторона 512"))
        }
        _ => {}
    }
    if v.duration > 3. {
        errors.push(format!("длительность {:.2} с больше 3 с", v.duration))
    }
    if v.fps.value() > 30.01 {
        errors.push(format!("{:.2} кадров/с больше 30", v.fps.value()))
    }
    if v.audio {
        errors.push("есть звук".into())
    }
    if v.size > 262144 {
        errors.push(format!("размер {} КБ больше 256 КБ", v.size / 1024))
    }
    if alpha && !v.alpha {
        errors.push("пропала прозрачность".into())
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(Failure::Message(format!("Ошибка: {}", errors.join("; "))))
    }
}
fn search(
    base: Rate,
    mut attempt: impl FnMut(u8, Rate) -> Result<(u64, PathBuf), Failure>,
) -> Result<(u8, Rate, PathBuf), Failure> {
    let mut smallest = u64::MAX;
    for fps in std::iter::once(base).chain(
        [24, 20]
            .into_iter()
            .map(Rate::whole)
            .filter(|r| r.value() < base.value()),
    ) {
        let (mut lo, mut hi, mut crf) = (15, 63, 30);
        let mut best = None;
        while lo <= hi {
            let (size, path) = attempt(crf, fps)?;
            smallest = smallest.min(size);
            if size <= BUDGET {
                best = Some((crf, fps, path));
                hi = crf - 1;
            } else {
                lo = crf + 1;
            }
            crf = (lo + hi) / 2;
        }
        if let Some(hit) = best {
            return Ok(hit);
        }
    }
    Err(Failure::Message(format!(
        "Ошибка: не укладывается в 256 КБ (лучшее — {:.0} КБ)",
        smallest as f64 / 1024.
    )))
}
impl Tools {
    pub fn convert(
        &self,
        i: &Info,
        dir: &Path,
        plan: Plan,
        c: &Cancel,
        mut progress: impl FnMut(f64) + Send,
        mut log: impl FnMut(String),
    ) -> Result<Outcome, Failure> {
        c.check()?;
        plan.validate(i)?;
        let base = if i.fps.value() > 30. {
            Rate::whole(30)
        } else {
            i.fps
        };
        let temp = tempfile::Builder::new().prefix("stickermaker_").tempdir()?;
        let mut count = 0;
        let (crf, fps, path) = search(base, |q, rate| {
            let dst = temp.path().join(format!("{count}.webm"));
            let mut cmd = plan.command(self, i, &dst, q, rate);
            let duration = plan.duration(i);
            let mut part = |f: f64| progress(((count as f64 + f) / 6.).min(0.99));
            run(&mut cmd, c, None, |line| {
                if let Some(us) = line
                    .trim()
                    .strip_prefix("out_time_us=")
                    .and_then(|x| x.parse::<i64>().ok())
                {
                    part((us as f64 / 1e6 / duration).clamp(0., 1.));
                }
            })?;
            part(1.);
            count += 1;
            let size = dst.metadata()?.len();
            log(format!(
                "  CRF {q}, {} fps → {:.0} КБ{}",
                rate.label(),
                size as f64 / 1024.,
                if size > BUDGET {
                    " (не влезает)"
                } else {
                    ""
                }
            ));
            if size > BUDGET {
                fs::remove_file(&dst)?;
            }
            Ok((size, dst))
        })?;
        let v = self.probe(&path, c).map_err(|e| {
            if matches!(e, Failure::Cancelled) {
                e
            } else {
                Failure::Message("Ошибка: готовый файл не читается".into())
            }
        })?;
        verify(&v, plan.kind, i.alpha || plan.kind.pad(i))?;
        let path = publish(&path, &i.path, dir, plan.kind, c)?;
        progress(1.);
        Ok(Outcome {
            path,
            size: v.size,
            crf,
            fps,
            reduced: fps != base,
            width: v.width,
            height: v.height,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fallback_and_boundary() {
        let mut first = true;
        let (q, f, _) = search(Rate::whole(30), |q, r| {
            if first {
                assert_eq!(q, 30);
                first = false;
            }
            Ok((
                if r.value() == 20. && q >= 38 {
                    260000
                } else {
                    260001
                },
                PathBuf::new(),
            ))
        })
        .unwrap();
        assert_eq!((q, f), (38, Rate::whole(20)));
        assert!(
            search(Rate::whole(18), |_, r| {
                assert_eq!(r.value(), 18.);
                Ok((300000, PathBuf::new()))
            })
            .is_err()
        );
    }
    #[test]
    fn naming() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("я.png");
        fs::write(&p, b"origin").unwrap();
        for s in ["", "_2", "_3"] {
            let name = publish(&p, &p, t.path(), Kind::Emoji, &Cancel::default()).unwrap();
            assert_eq!(name, t.path().join(format!("я_emoji{s}.webm")));
        }
        assert_eq!(fs::read(&p).unwrap(), b"origin");
    }
}
