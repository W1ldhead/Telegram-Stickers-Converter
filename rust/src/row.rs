use super::design::*;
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
            "Фото · 1,0 с".into()
        } else {
            format!("{:.1} с · {} fps", i.duration, i.fps.label()).replace('.', ",")
        };
        if i.alpha {
            s += " · прозрачность";
        }
        let (w, h) = k.content(i.width, i.height);
        s += &format!(" · {}×{} → {w}×{h}", i.width, i.height);
        if k.pad(i) {
            s += " в 100×100";
        }
        s
    }
    fn options(&mut self, ui: &mut Ui, duration: f64) {
        let old = (self.mode, self.start);
        let modes = [
            (Mode::First, "Первые 3 секунды"),
            (Mode::Start, "Начать с отметки"),
            (Mode::Speed, "Ускорить до 3 секунд"),
        ];
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("Длиннее 3 с")
                    .size(13.)
                    .color(Palette::of(ui).muted),
            );
            ComboBox::from_id_salt("mode")
                .width(182.)
                .selected_text(modes[self.mode as usize].1)
                .show_ui(ui, |ui| {
                    for (m, t) in modes {
                        ui.selectable_value(&mut self.mode, m, t);
                    }
                });
            if self.mode == Mode::Start {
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
        let c = Palette::of(ui);
        let duration = self
            .info
            .as_ref()
            .map(|i| i.duration)
            .filter(|&v| v > TARGET);
        let width = ui.available_width();
        let h = if duration.is_some() { 110. } else { 72. };
        let (r, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
        if !ui.is_rect_visible(r) {
            return false;
        }
        let center = r.left_top() + vec2(32., 36.);
        let image = self.info.as_ref().is_some_and(|i| i.image);
        let invalid = matches!(self.state, State::Unreadable(_) | State::Error(..));
        let (symbol, color) = if invalid {
            (Icon::Alert, c.danger)
        } else if image {
            (Icon::Photo, c.accent)
        } else {
            (
                Icon::Video,
                if ui.visuals().dark_mode {
                    Color32::from_rgb(112, 192, 249)
                } else {
                    Color32::from_rgb(22, 112, 185)
                },
            )
        };
        ui.painter().rect_filled(
            Rect::from_center_size(center, Vec2::splat(38.)),
            10.,
            color.gamma_multiply(0.13),
        );
        icon(ui.painter(), symbol, center, color);

        let close = Rect::from_center_size(pos2(r.right() - 23., center.y), Vec2::splat(28.));
        let del = ui.interact(
            close,
            ui.scope_id().with("remove"),
            if editable {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        del.widget_info(|| WidgetInfo::labeled(Role::Button, editable, "Убрать из списка"));
        if editable && (del.hovered() || del.has_focus()) {
            ui.painter().rect_filled(close, 7., c.line);
        }
        icon(
            ui.painter(),
            Icon::Close,
            close.center(),
            if editable { c.muted } else { c.edge },
        );
        let remove = del
            .on_hover_text("Убрать из списка")
            .on_hover_cursor(if editable {
                CursorIcon::PointingHand
            } else {
                CursorIcon::Default
            })
            .clicked();
        let (text, fg, tip) = match &self.state {
            State::Probing => ("Анализ…".to_owned(), c.muted, ""),
            State::Queued => ("В очереди".into(), c.muted, ""),
            State::Processing(n) => (format!("Обработка {n}%"), c.accent, ""),
            State::Done(s, t) => (s.clone(), c.success, t.as_str()),
            State::Unreadable(s) => ("Не читается".into(), c.danger, s.as_str()),
            State::Error(_, t) => ("Ошибка".into(), c.danger, t.as_str()),
        };
        let status = ui.painter().layout_no_wrap(text, semi(13.), fg);
        let end = pos2(close.left() - 11., center.y);
        let left = end.x - status.size().x;
        let pos = pos2(left - 12., end.y);
        if matches!(self.state, State::Done(..)) {
            icon(ui.painter(), Icon::Check, pos, fg);
        } else {
            ui.painter().circle_filled(pos, 3., fg);
        }
        let status_rect = Rect::from_min_max(pos - vec2(8., 14.), end + vec2(0., 14.));
        ui.painter()
            .galley(pos2(left, center.y - status.size().y / 2.), status, fg);
        if !tip.is_empty() {
            ui.interact(status_rect, ui.scope_id().with("status"), Sense::hover())
                .on_hover_text(tip);
        }
        let name = self.path.file_name().unwrap_or_default().to_string_lossy();
        let details = match &self.state {
            State::Unreadable(s) | State::Error(s, _) => s.clone(),
            State::Probing => "Определяем параметры файла…".to_owned(),
            _ => self.details(k),
        };
        let start = r.left() + 65.;
        let limit = (status_rect.left() - start - 12.).max(60.);
        let mut labels = ui.new_child(
            UiBuilder::new()
                .max_rect(Rect::from_min_size(
                    pos2(start, r.top() + 14.),
                    vec2(limit, 46.),
                ))
                .layout(Layout::top_down(Align::Min)),
        );
        labels.spacing_mut().item_spacing.y = 3.;
        labels
            .add(Label::new(RichText::new(name).font(semi(14.5))).truncate())
            .on_hover_text(self.path.display().to_string());
        labels
            .add(
                Label::new(RichText::new(&details).size(13.).color(if invalid {
                    c.danger
                } else {
                    c.muted
                }))
                .truncate(),
            )
            .on_hover_text(details);
        if let Some(duration) = duration {
            let area = Rect::from_min_max(pos2(start, r.top() + 62.), r.max - vec2(6., 6.));
            let mut opts = ui.new_child(
                UiBuilder::new()
                    .id_salt("trim")
                    .max_rect(area)
                    .layout(Layout::top_down(Align::Min)),
            );
            opts.add_enabled_ui(editable, |ui| {
                ui.spacing_mut().item_spacing = vec2(6., 4.);
                ui.spacing_mut().button_padding = vec2(7., 4.);
                self.options(ui, duration)
            });
        }
        remove
    }
}
