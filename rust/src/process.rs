use crate::Failure;
use std::{
    io::{BufRead, BufReader},
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Default)]
pub struct Cancel(Arc<AtomicBool>);
impl Cancel {
    pub fn stop(&self) {
        self.0.store(true, Ordering::Release)
    }
    pub fn stopped(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
    pub fn check(&self) -> Result<(), Failure> {
        if self.stopped() {
            Err(Failure::Cancelled)
        } else {
            Ok(())
        }
    }
}
#[derive(Clone)]
pub struct Tools(pub PathBuf);
impl Tools {
    pub fn check(&self) -> Result<(), Failure> {
        let missing: Vec<_> = ["ffmpeg.exe", "ffprobe.exe"]
            .into_iter()
            .filter(|n| !self.0.join(n).is_file())
            .collect();
        if missing.is_empty() {
            Ok(())
        } else {
            Err(Failure::Message(format!(
                "Не найдены {} в папке {}",
                missing.join(", "),
                self.0.display()
            )))
        }
    }
    pub(crate) fn command(&self, prog: &str) -> Command {
        let mut c = Command::new(self.0.join(prog));
        c.creation_flags(0x08000000)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        c
    }
}

// Drain both pipes concurrently. The owner polls the child even if it emits no progress.
pub(crate) fn run(
    cmd: &mut Command,
    token: &Cancel,
    timeout: Option<u64>,
    mut line: impl FnMut(&str) + Send,
) -> Result<(), Failure> {
    token.check()?;
    let mut child = cmd.spawn().map_err(|e| Failure::Encoder(e.to_string()))?;
    let start = Instant::now();
    let out = child.stdout.take();
    let err = child.stderr.take();
    thread::scope(|s| {
        let reader = s.spawn(move || {
            if let Some(pipe) = out {
                let mut buf = Vec::new();
                let mut r = BufReader::new(pipe);
                while let Ok(1..) = r.read_until(b'\n', &mut buf) {
                    line(&String::from_utf8_lossy(&buf));
                    buf.clear();
                }
            }
        });
        let log = s.spawn(move || {
            let mut tail = std::collections::VecDeque::new();
            if let Some(pipe) = err {
                for l in BufReader::new(pipe).split(b'\n').map_while(Result::ok) {
                    let t = String::from_utf8_lossy(&l);
                    if !t.trim().is_empty() {
                        if tail.len() == 12 {
                            tail.pop_front();
                        }
                        tail.push_back(t.trim_end().to_owned());
                    }
                }
            }
            tail.into_iter().collect::<Vec<_>>().join("\n")
        });
        let result = loop {
            if token.stopped() || timeout.is_some_and(|t| start.elapsed() >= Duration::from_secs(t))
            {
                let _ = child.kill();
                let _ = child.wait();
                break Err(if token.stopped() {
                    Failure::Cancelled
                } else {
                    Failure::Message("Превышено время ожидания".into())
                });
            }
            match child.try_wait() {
                Ok(Some(s)) => break Ok(s),
                Ok(None) => thread::sleep(Duration::from_millis(8)),
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(e.into());
                }
            }
        };
        reader
            .join()
            .map_err(|_| Failure::Encoder("Ошибка чтения stdout".into()))?;
        let tail = log.join().unwrap_or_default();
        token.check()?;
        if result?.success() {
            Ok(())
        } else {
            Err(Failure::Encoder(tail))
        }
    })
}
