use crate::bundle::Bundle;
use eframe::egui::Context;
use std::{
    collections::BTreeSet,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, JoinHandle},
};
use stickermaker::*;

pub struct Job {
    pub id: u64,
    pub info: Info,
    pub plan: Plan,
    pub dir: PathBuf,
}
pub enum Event {
    Init(Result<Bundle, String>),
    Probed(u64, Result<Info, Failure>),
    Progress(u64, f64),
    Complete(u64, Result<Outcome, Failure>),
    FolderError(String),
    Finished,
}
#[derive(Clone)]
struct Sink(Sender<Event>, Context);
impl Sink {
    fn send(&self, event: Event) {
        if self.0.send(event).is_ok() {
            self.1.request_repaint();
        }
    }
}
pub struct Workers {
    sink: Sink,
    pub rx: Receiver<Event>,
    probe_tx: Option<Sender<(u64, PathBuf)>>,
    threads: Vec<JoinHandle<()>>,
    shutdown: Cancel,
    pub active: Option<Cancel>,
    batch: Option<JoinHandle<()>>,
    bundle: Option<Bundle>,
}
impl Workers {
    pub fn new(ctx: Context) -> Self {
        let (tx, rx) = mpsc::channel();
        let sink = Sink(tx, ctx);
        let shutdown = Cancel::default();
        Self {
            sink,
            rx,
            probe_tx: None,
            threads: vec![],
            shutdown,
            active: None,
            batch: None,
            bundle: None,
        }
    }
    // Only touch the compressed media payload when there is work to do.
    pub fn prepare(&mut self) {
        if !self.threads.is_empty() {
            return;
        }
        let stop = self.shutdown.clone();
        let channel = self.sink.clone();
        let init = thread::spawn(move || {
            channel.send(Event::Init(
                Bundle::unpack(&stop).map_err(|e| e.to_string()),
            ))
        });
        self.threads.push(init);
    }
    pub fn init(&mut self, bundle: Bundle) {
        let (tx, rx) = mpsc::channel::<(u64, PathBuf)>();
        let rx = Arc::new(Mutex::new(rx));
        self.probe_tx = Some(tx);
        for _ in 0..2 {
            let (rx, tools, sink, c) = (
                rx.clone(),
                bundle.tools.clone(),
                self.sink.clone(),
                self.shutdown.clone(),
            );
            self.threads.push(thread::spawn(move || {
                loop {
                    let Ok(guard) = rx.lock() else { break };
                    let item = guard.recv();
                    drop(guard);
                    let Ok((id, path)) = item else { break };
                    if c.stopped() {
                        break;
                    }
                    sink.send(Event::Probed(id, tools.probe(&path, &c)));
                }
            }));
        }
        self.bundle = Some(bundle);
    }
    pub fn submit(&self, id: u64, path: PathBuf) {
        if let Some(tx) = &self.probe_tx {
            let _ = tx.send((id, path));
        }
    }
    pub fn start(&mut self, jobs: Vec<Job>) {
        let Some(b) = &self.bundle else { return };
        if jobs.is_empty() || self.active.is_some() {
            return;
        }
        let tools = b.tools.clone();
        let c = Cancel::default();
        self.active = Some(c.clone());
        let sink = self.sink.clone();
        self.batch = Some(thread::spawn(move || {
            let dirs: BTreeSet<_> = jobs.iter().map(|j| &j.dir).collect();
            let errors: Vec<_> = dirs
                .into_iter()
                .filter_map(|d| check_folder(d).err().map(|e| e.to_string()))
                .collect();
            if errors.is_empty() {
                for Job {
                    id,
                    info,
                    plan,
                    dir,
                } in jobs
                {
                    if c.stopped() {
                        break;
                    }
                    sink.send(Event::Progress(id, 0.));
                    let res = tools.convert(
                        &info,
                        &dir,
                        plan,
                        &c,
                        |v| sink.send(Event::Progress(id, v)),
                        |_| {},
                    );
                    sink.send(Event::Complete(id, res));
                }
            } else {
                sink.send(Event::FolderError(errors.join("\n")));
            }
            sink.send(Event::Finished);
        }));
    }
    pub fn finish(&mut self) {
        if let Some(t) = self.batch.take() {
            let _ = t.join();
        }
        self.active = None;
    }
}
impl Drop for Workers {
    fn drop(&mut self) {
        self.shutdown.stop();
        if let Some(c) = &self.active {
            c.stop()
        }
        self.probe_tx.take();
        self.finish();
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}
