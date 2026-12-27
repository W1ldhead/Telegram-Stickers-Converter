#![windows_subsystem = "windows"]
#![forbid(unsafe_code)]
mod bundle;
mod jobs;
mod row;
mod settings;
use eframe::egui::*;
use jobs::{Event as JobEvent, Job, Workers};
use row::{Row, State};
use settings::Settings;
use std::{path::PathBuf, process::Command};
use stickermaker::{EXTENSIONS, Kind, supported};

const TITLE: &str = "StickerMaker — видео в стикер или эмодзи Telegram";
fn alert(title: &str, message: &str) {
    rfd::MessageDialog::new()
        .set_title(title)
        .set_description(message)
        .set_level(rfd::MessageLevel::Warning)
        .show();
}
fn main() {
    let mut viewport = ViewportBuilder::default()
        .with_title(TITLE)
        .with_inner_size([760., 640.])
        .with_min_inner_size([600., 390.])
        .with_drag_and_drop(true);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    if let Err(e) = eframe::run_native(
        "StickerMaker",
        options,
        Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx)))),
    ) {
        alert("StickerMaker", &format!("Не удалось открыть окно: {e}"));
    }
}
fn style(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let dir = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into()))
        .join("Fonts");
    for (name, file) in [("Segoe", "segoeui.ttf"), ("Semibold", "seguisb.ttf")] {
        if let Ok(bytes) = std::fs::read(dir.join(file)) {
            fonts.font_data.insert(
                name.into(),
                std::sync::Arc::new(FontData::from_owned(bytes)),
            );
            if name == "Segoe" {
                fonts
                    .families
                    .entry(FontFamily::Proportional)
                    .or_default()
                    .insert(0, name.into());
            } else {
                fonts.families.insert(
                    FontFamily::Name(name.into()),
                    vec![name.into(), "Segoe".into()],
                );
            }
        }
    }
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    let semi = fonts
        .families
        .entry(FontFamily::Name("Semibold".into()))
        .or_default();
    semi.retain(|name| fonts.font_data.contains_key(name));
    semi.extend(fallback);
    ctx.set_fonts(fonts);
    for theme in [Theme::Light, Theme::Dark] {
        ctx.style_mut_of(theme, |s| {
            s.spacing.item_spacing = vec2(10., 7.);
            s.spacing.button_padding = vec2(9., 3.);
            s.spacing.interact_size.y = 24.;
            s.spacing.icon_width = 16.;
            for t in [TextStyle::Body, TextStyle::Button] {
                s.text_styles.insert(t, FontId::proportional(12.5));
            }
            let v = &mut s.visuals;
            if theme == Theme::Dark {
                v.panel_fill = Color32::from_gray(31);
                v.faint_bg_color = Color32::from_gray(43);
                v.extreme_bg_color = Color32::from_gray(42);
                v.override_text_color = Some(Color32::from_gray(248));
                v.widgets.inactive.bg_fill = Color32::from_gray(45);
                v.widgets.inactive.weak_bg_fill = Color32::from_gray(45);
                v.widgets.inactive.bg_stroke = Stroke::new(1., Color32::from_gray(56));
                v.selection.bg_fill = Color32::from_rgb(39, 134, 193);
                v.selection.stroke = Stroke::new(2., Color32::from_rgb(88, 194, 249));
            }
        });
    }
}
fn muted(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(148, 157, 168)
    } else {
        Color32::from_rgb(87, 99, 111)
    }
}
fn bold(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(FontId::new(size, FontFamily::Name("Semibold".into())))
}
fn kind_radio(ui: &mut Ui, current: &mut Kind, kind: Kind, text: &str) -> Response {
    let resp = ui.radio_value(current, kind, text);
    let center = pos2(
        resp.rect.left() + ui.spacing().icon_width / 2.,
        resp.rect.center().y,
    );
    let panel = ui.visuals().panel_fill;
    let color = if ui.visuals().dark_mode {
        Color32::from_rgb(77, 193, 248)
    } else {
        Color32::from_rgb(0, 104, 181)
    };
    if *current == kind {
        ui.painter().circle_filled(center, 9., panel);
        ui.painter().circle_filled(center, 7.8, color);
        ui.painter().circle_filled(center, 4.2, panel);
    } else {
        ui.painter().circle_filled(center, 9., panel);
        ui.painter().circle_stroke(
            center,
            7.4,
            Stroke::new(1., if resp.hovered() { color } else { Color32::GRAY }),
        );
    }
    resp
}
struct App {
    rows: Vec<Row>,
    next: u64,
    settings: Settings,
    saved: Settings,
    workers: Workers,
    total: usize,
    finished: usize,
    progress: f32,
    summary: String,
    last: Option<PathBuf>,
}
impl App {
    fn new(ctx: &Context) -> Self {
        style(ctx);
        let settings = Settings::load();
        Self {
            rows: vec![],
            next: 0,
            saved: settings.clone(),
            settings,
            workers: Workers::new(ctx.clone()),
            total: 0,
            finished: 0,
            progress: 0.,
            summary: String::new(),
            last: None,
        }
    }
    fn save_settings(&mut self) {
        if let Err(e) = self.settings.save(&mut self.saved) {
            alert("Не удалось сохранить настройки", &e.to_string());
        }
    }
    fn add(&mut self, paths: impl IntoIterator<Item = PathBuf>) {
        if self.workers.active.is_some() {
            return;
        }
        for path in paths {
            if !supported(&path) {
                continue;
            }
            let key = std::fs::canonicalize(&path)
                .unwrap_or_else(|_| path.clone())
                .to_string_lossy()
                .to_lowercase();
            if self.rows.iter().any(|r| r.key == key) {
                continue;
            }
            self.workers.prepare();
            self.next += 1;
            self.workers.submit(self.next, path.clone());
            self.rows.push(Row::new(self.next, path, key));
        }
        self.last = None;
    }
    fn change_kind(&mut self) {
        for row in &mut self.rows {
            row.reset();
        }
        self.last = None;
        self.save_settings();
    }
    fn start(&mut self) {
        let jobs: Vec<_> = self
            .rows
            .iter()
            .filter(|r| r.ready())
            .filter_map(|row| {
                let info = row.info.clone()?;
                let dir = match self.settings.folder.trim() {
                    "" => info.path.parent()?.to_owned(),
                    s => PathBuf::from(s),
                };
                Some(Job {
                    id: row.id,
                    info,
                    dir,
                    plan: row.plan(self.settings.kind),
                })
            })
            .collect();
        if jobs.is_empty() {
            return;
        }
        self.total = jobs.len();
        self.finished = 0;
        self.progress = 0.;
        self.summary = "0%".into();
        self.last = None;
        self.workers.start(jobs);
    }
    fn events(&mut self, ctx: &Context) {
        while let Ok(event) = self.workers.rx.try_recv() {
            match event {
                JobEvent::Init(Ok(bundle)) => {
                    self.workers.init(bundle);
                    for r in &self.rows {
                        self.workers.submit(r.id, r.path.clone());
                    }
                }
                JobEvent::Init(Err(e)) => {
                    alert(
                        "StickerMaker",
                        &format!("Не удалось распаковать FFmpeg и ffprobe.\n{e}"),
                    );
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                JobEvent::Probed(id, result) => {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.id == id) {
                        match result {
                            Ok(info) => {
                                row.info = Some(info);
                                row.state = State::Queued;
                            }
                            Err(e) => row.state = State::Unreadable(e.to_string()),
                        }
                    }
                }
                JobEvent::Progress(id, f) => {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.id == id) {
                        row.state = State::Processing((f * 100.) as u32);
                        self.progress = ((self.finished as f64 + f) / self.total as f64) as f32;
                        self.summary = format!("{}%", (self.progress * 100.) as u32);
                    }
                }
                JobEvent::Complete(id, result) => {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.id == id) {
                        if let Ok(r) = &result {
                            self.last = r.path.parent().map(|p| p.to_owned());
                        }
                        row.finish(result);
                        if !matches!(row.state, State::Queued) {
                            self.finished += 1;
                            self.progress = self.finished as f32 / self.total as f32;
                        }
                    }
                }
                JobEvent::FolderError(e) => alert("Нельзя сохранить", &e),
                JobEvent::Finished => {
                    self.workers.finish();
                    let done = self
                        .rows
                        .iter()
                        .filter(|r| matches!(r.state, State::Done(..)))
                        .count();
                    let errors = self
                        .rows
                        .iter()
                        .filter(|r| matches!(r.state, State::Error(..)))
                        .count();
                    self.summary = format!("Готово: {done}");
                    if errors > 0 {
                        self.summary += &format!(", ошибок: {errors}");
                    }
                }
            }
        }
    }
    fn header(&mut self, ui: &mut Ui) {
        let busy = self.workers.active.is_some();
        let hover = !busy && ui.input(|i| !i.raw.hovered_files.is_empty());
        let border = if hover {
            ui.visuals().selection.stroke.color
        } else {
            muted(ui)
        };
        let rect = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 116.));
        ui.painter()
            .rect_filled(rect, 9., ui.visuals().faint_bg_color);
        let r = rect.shrink(1.);
        let mut outline = Vec::new();
        for (index, center) in [
            r.right_top() + vec2(-9., 9.),
            r.right_bottom() - vec2(9., 9.),
            r.left_bottom() + vec2(9., -9.),
            r.left_top() + vec2(9., 9.),
        ]
        .iter()
        .enumerate()
        {
            for j in 0..=8 {
                let a = (index as f32 - 1. + j as f32 / 8.) * std::f32::consts::FRAC_PI_2;
                outline.push(*center + Vec2::angled(a) * 9.);
            }
        }
        outline.push(outline[0]);
        ui.painter().extend(Shape::dashed_line(
            &outline,
            Stroke::new(1.7, border),
            8.,
            4.,
        ));
        ui.add_enabled_ui(!busy, |ui| {
            ui.allocate_ui_with_layout(rect.size(), Layout::top_down(Align::Center), |ui| {
                ui.set_min_height(rect.height());
                ui.add_space(19.);
                ui.label(bold("Перетащите видео или фото сюда", 16.));
                ui.colored_label(
                    muted(ui),
                    "mp4, mov, mkv, webm, avi, gif, jpg, png, webp, bmp — можно несколько файлов",
                );
                if ui.button("Добавить файлы").clicked()
                    && let Some(files) = rfd::FileDialog::new()
                        .set_title("Добавить файлы")
                        .add_filter("Видео и фото", EXTENSIONS)
                        .pick_files()
                {
                    self.add(files);
                }
            });
            ui.add_space(3.);
            ui.horizontal(|ui| {
                ui.label("Что сделать:");
                let old = self.settings.kind;
                kind_radio(
                    ui,
                    &mut self.settings.kind,
                    Kind::Sticker,
                    "Стикер (512 px)",
                );
                kind_radio(ui, &mut self.settings.kind, Kind::Emoji, "Эмодзи (100×100)")
                    .on_hover_text("Неквадратное видео вписывается в квадрат, поля прозрачные");
                if old != self.settings.kind {
                    self.change_kind();
                }
            });
        });
    }
    fn footer(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label("Папка сохранения:");
            let width = ui.available_width() - 100.;
            if ui
                .add_sized(
                    [width, 25.],
                    TextEdit::singleline(&mut self.settings.folder)
                        .hint_text("Та же папка, что у исходника"),
                )
                .lost_focus()
            {
                self.save_settings();
            }
            if ui.add_sized([90., 25.], Button::new("Обзор…")).clicked() {
                let mut dialog = rfd::FileDialog::new().set_title("Папка сохранения");
                if !self.settings.folder.is_empty() {
                    dialog = dialog.set_directory(&self.settings.folder);
                } else if let Some(d) = self.rows.first().and_then(|r| r.path.parent()) {
                    dialog = dialog.set_directory(d);
                }
                if let Some(d) = dialog.pick_folder() {
                    self.settings.folder = d.to_string_lossy().into_owned();
                    self.save_settings();
                }
            }
        });
        ui.add_space(4.);
        ui.horizontal(|ui| {
            let busy = self.workers.active.is_some();
            if ui
                .add_enabled(
                    !busy && self.rows.iter().any(Row::ready),
                    Button::new(bold("Конвертировать", 12.5)).min_size(vec2(132., 30.)),
                )
                .clicked()
            {
                self.start();
            }
            let open = !busy && self.last.is_some();
            let w = ui.available_width() - 100. - if open { 125. } else { 0. };
            if self.summary.is_empty() {
                let (bar, _) = ui.allocate_exact_size(vec2(w, 2.), Sense::hover());
                ui.painter().rect_filled(bar, 1., Color32::GRAY);
            } else {
                let h = 20.;
                ui.add(
                    ProgressBar::new(self.progress)
                        .desired_width(w)
                        .desired_height(h)
                        .text(&self.summary),
                );
            }
            if ui
                .add_enabled(
                    self.workers.active.as_ref().is_some_and(|c| !c.stopped()),
                    Button::new("Отмена").min_size(vec2(90., 25.)),
                )
                .clicked()
                && let Some(c) = &self.workers.active
            {
                c.stop();
            }
            if open
                && ui.button("Открыть папку").clicked()
                && let Some(d) = &self.last
                && d.is_dir()
                && let Err(e) = Command::new("explorer.exe").arg(d).spawn()
            {
                alert("Не удалось открыть папку", &e.to_string());
            }
        });
    }
}
impl eframe::App for App {
    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.events(ctx);
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui);
    }
}
impl App {
    fn draw(&mut self, ui: &mut Ui) {
        let files = ui.input(|i| i.raw.dropped_files.clone());
        if !files.is_empty() {
            self.add(files.into_iter().map(|f| f.path().to_owned()));
        }
        let bg = ui.visuals().panel_fill;
        Panel::bottom("out")
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(bg).inner_margin(14))
            .show(ui, |ui| self.footer(ui));
        CentralPanel::default()
            .frame(Frame::new().fill(bg).inner_margin(14))
            .show(ui, |ui| {
                self.header(ui);
                if self.rows.is_empty() {
                    ui.vertical_centered(|ui| ui.colored_label(muted(ui), "Список пуст"));
                }
                let mut remove = None;
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for r in &mut self.rows {
                            ui.push_id(r.id, |ui| {
                                if r.show(ui, self.settings.kind, self.workers.active.is_none()) {
                                    remove = Some(r.id);
                                }
                            });
                        }
                    });
                if let Some(id) = remove {
                    self.rows.retain(|r| r.id != id);
                }
            });
    }
}
impl Drop for App {
    fn drop(&mut self) {
        let _ = self.settings.save(&mut self.saved);
    }
}

#[cfg(test)]
mod ui_tests;
