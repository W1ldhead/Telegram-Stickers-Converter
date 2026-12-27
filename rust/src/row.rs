use super::{bold, muted};
use eframe::egui::*;
use std::path::PathBuf;
use stickermaker::*;
pub enum State {
    Probing,
    Unreadable(String),
    Queued,
    Processing(u32),
    Done(String, String),
    Error(String, String),
}
pub struct Row {
    pub id: u64,
    pub path: PathBuf,
    pub key: String,
    pub info: Option<Info>,
    pub state: State,
    mode: Mode,
    start: f64,
}
impl Row {
    pub fn new(id: u64, path: PathBuf, key: String) -> Self {
        Self {
            id,
            path,
            key,
            info: None,
            state: State::Probing,
            mode: Mode::First,
            start: 0.,
        }
    }
    pub fn reset(&mut self) {
        if matches!(self.state, State::Done(..) | State::Error(..)) {
            self.state = State::Queued
        }
    }
    pub fn plan(&self, kind: Kind) -> Plan {
        Plan {
            kind,
            mode: self.mode,
            start: self.start,
        }
    }
    pub fn ready(&self) -> bool {
        matches!(self.state, State::Queued)
            && self
                .info
                .as_ref()
                .is_some_and(|i| self.plan(Kind::Sticker).validate(i).is_ok())
    }
    pub fn finish(&mut self, result: Result<Outcome, Failure>) {
        self.state = match result {
            Ok(r) => {
                let mut text = format!("Готово, {:.0} КБ", r.size as f64 / 1024.);
                if r.reduced {
                    text += &format!(", {} fps", r.fps.label());
                }
                State::Done(text, r.path.display().to_string())
            }
            Err(Failure::Cancelled) => State::Queued,
            Err(e) => {
                let mut text = e.to_string();
                if !text.starts_with("Ошибка") && !text.starts_with("Не удалось") {
                    text = format!("Ошибка: {text}");
                }
                let tip = match e {
                    Failure::Encoder(t) if !t.is_empty() => t,
                    _ => text.clone(),
                };
                State::Error(text, tip)
            }
        }
    }
    fn details(&self, k: Kind) -> String {
        let Some(i) = &self.info else {
            return if matches!(self.state, State::Probing) {
                "Анализ…".into()
            } else {
                String::new()
            };
        };
        let mut s = if i.image {
            "фото → видео 1,0 с".into()
        } else {
            format!("{:.1} с · {} fps", i.duration, i.fps.label()).replace('.', ",")
        };
        if i.alpha {
            s += " · прозрачность";
        }
        let (w, h) = k.content(i.width, i.height);
        s += &format!(" · {}×{} → {w}×{h}", i.width, i.height);
        if k.pad(i) {
            s += " в квадрате 100×100";
        }
        s
    }
    fn options(&mut self, ui: &mut Ui, duration: f64) {
        let old = (self.mode, self.start);
        let modes = [
            (Mode::First, "Первые 3 секунды"),
            (Mode::Start, "Начать с … с"),
            (Mode::Speed, "Ускорить до 3 секунд"),
        ];
        ui.horizontal_wrapped(|ui| {
            ui.label("Длиннее 3 с:");
            ComboBox::from_id_salt("mode")
                .width(166.)
                .selected_text(modes[self.mode as usize].1)
                .show_ui(ui, |ui| {
                    for (m, t) in modes {
                        ui.selectable_value(&mut self.mode, m, t);
                    }
                });
            if self.mode == Mode::Start {
                ui.label("Начать с");
                let max = (duration * 10.).round() / 10.;
                if ui.small_button("−").clicked() {
                    self.start = (self.start - 0.5).max(0.);
                }
                let r = ui.add(
                    DragValue::new(&mut self.start)
                        .range(0.0..=max)
                        .speed(0.1)
                        .fixed_decimals(1)
                        .custom_formatter(|n, _| format!("{n:.1}").replace('.', ","))
                        .custom_parser(|s| {
                            s.replace(',', ".")
                                .parse::<f64>()
                                .ok()
                                .filter(|v| v.is_finite())
                        })
                        .suffix(" с"),
                );
                if ui.small_button("+").clicked() {
                    self.start = (self.start + 0.5).min(max);
                }
                if self.start >= duration {
                    ui.painter().rect_stroke(
                        r.rect,
                        3.,
                        Stroke::new(2., Color32::from_rgb(229, 57, 53)),
                        StrokeKind::Inside,
                    );
                    r.on_hover_text("Начало дальше конца видео");
                }
            }
        });
        if old != (self.mode, self.start) {
            self.reset();
        }
    }
    pub fn show(&mut self, ui: &mut Ui, k: Kind, editable: bool) -> bool {
        let mut remove = false;
        Frame::new()
            .inner_margin(8)
            .corner_radius(5)
            .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    let width = ui.available_width();
                    ui.allocate_ui_with_layout(
                        vec2(width - 218., 36.),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.spacing_mut().item_spacing.y = 2.;
                            let name = self.path.file_name().unwrap_or_default().to_string_lossy();
                            ui.add(Label::new(bold(name, 13.)).truncate())
                                .on_hover_text(self.path.display().to_string());
                            let s = self.details(k);
                            ui.add(Label::new(RichText::new(&s).color(muted(ui))).truncate())
                                .on_hover_text(s);
                        },
                    );
                    let red = Color32::from_rgb(229, 70, 65);
                    let normal = ui.visuals().text_color();
                    let (text, color, tip) = match &self.state {
                        State::Probing => ("Анализ…".into(), normal, ""),
                        State::Queued => ("В очереди".into(), normal, ""),
                        State::Unreadable(t) => (t.clone(), red, t.as_str()),
                        State::Processing(n) => (
                            format!("Обработка {n}%"),
                            Color32::from_rgb(61, 139, 253),
                            "",
                        ),
                        State::Done(s, t) => {
                            (s.clone(), Color32::from_rgb(46, 170, 84), t.as_str())
                        }
                        State::Error(s, t) => (s.clone(), red, t.as_str()),
                    };
                    ui.allocate_ui_with_layout(
                        vec2(172., 30.),
                        Layout::right_to_left(Align::Center),
                        |ui| {
                            let r = ui.add(Label::new(RichText::new(text).color(color)).truncate());
                            if !tip.is_empty() {
                                r.on_hover_text(tip);
                            }
                        },
                    );
                    remove = ui
                        .add_enabled(editable, Button::new("×"))
                        .on_hover_text("Убрать из списка")
                        .clicked();
                });
                if let Some(duration) = self
                    .info
                    .as_ref()
                    .map(|i| i.duration)
                    .filter(|&v| v > TARGET)
                {
                    ui.add_enabled_ui(editable, |ui| self.options(ui, duration));
                }
            });
        remove
    }
}
