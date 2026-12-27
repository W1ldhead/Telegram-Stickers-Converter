#![windows_subsystem = "windows"]
#![forbid(unsafe_code)]
mod art;
mod design;
use design::*;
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
struct App {
    logo: Option<TextureHandle>,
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
            logo: eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
                .ok()
                .map(|data| {
                    ctx.load_texture(
                        "StickerMaker",
                        ColorImage::from_rgba_unmultiplied(
                            [data.width as usize, data.height as usize],
                            &data.rgba,
                        ),
                        TextureOptions::LINEAR,
                    )
                }),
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
        let before = self.rows.len();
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
        if before != self.rows.len() {
            self.reset_progress();
        }
    }
    fn change_kind(&mut self) {
        for row in &mut self.rows {
            row.reset();
        }
        self.reset_progress();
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
                    self.refresh_summary();
                }
            }
        }
    }
    fn refresh_summary(&mut self) {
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
    fn pick_files(&mut self) {
        if let Some(paths) = rfd::FileDialog::new()
            .set_title("Добавить файлы")
            .add_filter("Видео и фото", EXTENSIONS)
            .pick_files()
        {
            self.add(paths);
        }
    }

    fn header(&mut self, ui: &mut Ui, area: Rect) {
        let c = Palette::of(ui);
        let y = area.center().y;
        if let Some(logo) = &self.logo {
            let frame = Rect::from_center_size(pos2(area.left() + 17., y), Vec2::splat(35.));
            ui.painter().image(
                logo.id(),
                frame,
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::WHITE,
            );
        }
        ui.painter().text(
            pos2(area.left() + 44., y),
            Align2::LEFT_CENTER,
            "StickerMaker",
            semi(21.),
            c.text,
        );
        let width = if area.width() < 600. { 312. } else { 342. };
        let group = Rect::from_center_size(pos2(area.right() - width / 2., y), vec2(width, 44.));
        ui.painter().rect(
            group,
            13.,
            c.surface,
            Stroke::new(1., c.line),
            StrokeKind::Inside,
        );
        let active = self.workers.active.is_none();
        let mut next = self.settings.kind;
        for (i, (kind, icon_type, title, size)) in [
            (Kind::Sticker, Icon::Sticker, "Стикер", "512 px"),
            (Kind::Emoji, Icon::Emoji, "Эмодзи", "100×100"),
        ]
        .into_iter()
        .enumerate()
        {
            let half = width / 2. - 4.;
            let rect =
                Rect::from_min_size(group.min + vec2(4. + i as f32 * half, 4.), vec2(half, 36.));
            let selected = self.settings.kind == kind;
            let response = ui.interact(
                rect,
                ui.scope_id().with(("format", i)),
                if active {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            response.widget_info(|| {
                WidgetInfo::selected(
                    Role::RadioButton,
                    active,
                    selected,
                    format!("{title} {size}"),
                )
            });
            if active && response.clicked() {
                next = kind;
            }
            let fill = if selected {
                c.tint
            } else if active && response.hovered() {
                c.line
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect(
                rect,
                9.,
                fill,
                Stroke::new(
                    1.,
                    if response.has_focus() {
                        c.accent
                    } else {
                        Color32::TRANSPARENT
                    },
                ),
                StrokeKind::Inside,
            );
            let fg = if selected { c.accent } else { c.muted };
            let text = ui.painter().layout_no_wrap(title.to_owned(), semi(14.), fg);
            let dim = ui
                .painter()
                .layout_no_wrap(size.to_owned(), FontId::proportional(12.5), fg);
            let x = rect.center().x - (text.size().x + dim.size().x + 32.) / 2.;
            icon(ui.painter(), icon_type, pos2(x + 8., y), fg);
            let right = x + 25. + text.size().x + 7.;
            ui.painter()
                .galley(pos2(x + 25., y - text.size().y / 2.), text, fg);
            ui.painter()
                .galley(pos2(right, y - dim.size().y / 2. + 0.5), dim, fg);
            let hint = if kind == Kind::Emoji {
                "Квадрат 100×100 с прозрачными полями"
            } else {
                "Большая сторона 512 пикселей, пропорции сохраняются"
            };
            response
                .on_hover_cursor(if active {
                    CursorIcon::PointingHand
                } else {
                    CursorIcon::Default
                })
                .on_hover_text(hint);
        }
        if next != self.settings.kind {
            self.settings.kind = next;
            self.change_kind();
            ui.ctx().request_repaint();
        }
    }

    fn empty(&mut self, ui: &mut Ui, r: Rect, hover: bool) {
        let c = Palette::of(ui);
        let p = ui.painter().clone();
        p.rect_filled(r, 18., if hover { c.tint } else { c.surface });
        dashed(&p, r.shrink(1.), if hover { c.accent } else { c.edge });
        let center = r.center();
        let compact = r.height() < 265.;
        if !compact {
            let p = p.with_clip_rect(r.shrink(4.));
            // A sparse dot pattern around the artwork fades before the text.
            let origin = center - vec2(0., 73.);
            for j in -5..=4 {
                for i in -12..=12 {
                    let delta = vec2(i as f32 * 18., j as f32 * 18.);
                    let d = (delta / vec2(222., 95.)).length();
                    let point = origin + delta;
                    if d < 1. && r.shrink(12.).contains(point) {
                        p.circle_filled(point, 1., c.muted.gamma_multiply((1. - d) * 0.45));
                    }
                }
            }
            art::stickers(&p, origin, 1.05);
        }
        let title = center + vec2(0., if compact { -49. } else { 12. });
        p.text(
            title,
            Align2::CENTER_CENTER,
            if hover {
                "Отпустите файлы здесь"
            } else {
                "Перетащите фото или видео"
            },
            semi(if compact { 19. } else { 23. }),
            c.text,
        );
        p.text(
            title + vec2(0., 32.),
            Align2::CENTER_CENTER,
            "JPG, JPEG, PNG, WebP, BMP, GIF, MP4, MOV, MKV, WebM, AVI",
            FontId::proportional(13.5),
            c.muted,
        );
        let button = Rect::from_center_size(title + vec2(0., 87.), vec2(181., 43.));
        let drop = ui
            .interact(r, ui.scope_id().with("drop files"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let add = action(
            ui,
            button,
            "Добавить файлы",
            Some(Icon::Plus),
            Action::Primary,
            true,
        );
        if drop.clicked() || add.clicked() {
            self.pick_files();
        }
    }
    fn queue(&mut self, ui: &mut Ui, area: Rect, hover: bool) {
        let c = Palette::of(ui);
        let editable = self.workers.active.is_none();
        let top = area.top() + 17.;
        let header = ui.painter().text(
            pos2(area.left(), top),
            Align2::LEFT_CENTER,
            "Файлы",
            semi(17.),
            c.text,
        );
        ui.painter().text(
            pos2(header.right() + 9., top),
            Align2::LEFT_CENTER,
            self.rows.len(),
            FontId::proportional(15.),
            c.muted,
        );
        let add = Rect::from_center_size(pos2(area.right() - 79., top), vec2(158., 35.));
        if action(
            ui,
            add,
            "Добавить файлы",
            Some(Icon::Plus),
            Action::Secondary,
            editable,
        )
        .clicked()
        {
            self.pick_files();
        }
        let panel = Rect::from_min_max(area.min + vec2(0., 48.), area.max);
        ui.painter().rect(
            panel,
            15.,
            c.surface,
            Stroke::new(1., c.line),
            StrokeKind::Inside,
        );
        let mut list = ui.new_child(
            UiBuilder::new()
                .id_salt("file-list")
                .max_rect(panel.shrink2(vec2(5., 6.)))
                .layout(Layout::top_down(Align::Min)),
        );
        list.spacing_mut().item_spacing.y = 0.;
        let mut remove = None;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(&mut list, |ui| {
                for (index, r) in self.rows.iter_mut().enumerate() {
                    if index > 0 {
                        let start = ui.cursor().min;
                        ui.painter().hline(
                            (start.x + 13.)..=(start.x + ui.available_width() - 13.),
                            start.y,
                            Stroke::new(1., c.line),
                        );
                    }
                    ui.push_id(r.id, |ui| {
                        if r.show(ui, self.settings.kind, editable) {
                            remove = Some(r.id);
                        }
                    });
                }
            });
        if let Some(id) = remove {
            self.rows.retain(|r| r.id != id);
            if self.rows.is_empty() {
                self.reset_progress();
            } else if !self.summary.is_empty() {
                self.refresh_summary();
            }
        }
        if hover {
            ui.painter()
                .rect_filled(panel, 15., c.bg.gamma_multiply(0.94));
            dashed(ui.painter(), panel.shrink(1.), c.accent);
            ui.painter().text(
                panel.center(),
                Align2::CENTER_CENTER,
                "Отпустите файлы здесь",
                semi(20.),
                c.accent,
            );
        }
    }
    fn reset_progress(&mut self) {
        self.progress = 0.;
        self.summary.clear();
        self.last = None;
    }
    fn browse(&mut self) {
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

    fn footer(&mut self, ui: &mut Ui, area: Rect) {
        let c = Palette::of(ui);
        let y = area.bottom() - 22.;
        let busy = self.workers.active.is_some();
        let action_rect = Rect::from_min_size(pos2(area.right() - 188., y - 22.), vec2(188., 44.));
        let folder = Rect::from_min_max(
            pos2(area.left(), y - 22.),
            pos2(action_rect.left() - 16., y + 22.),
        );
        ui.painter().text(
            pos2(folder.left(), folder.top() - 19.),
            Align2::LEFT_CENTER,
            "Папка сохранения",
            semi(13.),
            c.muted,
        );
        ui.painter().rect(
            folder,
            11.,
            c.surface,
            Stroke::new(1., c.line),
            StrokeKind::Inside,
        );
        icon(
            ui.painter(),
            Icon::Folder,
            pos2(folder.left() + 22., y),
            c.muted,
        );
        let edit = Rect::from_min_max(folder.min + vec2(40., 3.), folder.max - vec2(90., 3.));
        let resp = ui.place(
            edit,
            TextEdit::singleline(&mut self.settings.folder)
                .id_salt("folder")
                .frame(Frame::NONE)
                .margin(0)
                .align(Align2::LEFT_CENTER)
                .hint_text("Рядом с исходным файлом")
                .desired_width(edit.width()),
        );
        if resp.has_focus() {
            ui.painter()
                .rect_stroke(folder, 11., Stroke::new(1.3, c.accent), StrokeKind::Inside);
        }
        if resp.lost_focus() {
            self.save_settings();
        }
        if !self.settings.folder.is_empty() {
            resp.on_hover_text(&self.settings.folder);
        }
        let browse = Rect::from_center_size(pos2(folder.right() - 42., y), vec2(76., 36.));
        ui.painter().vline(
            browse.left() - 2.,
            y - 10.0..=y + 10.,
            Stroke::new(1., c.line),
        );
        if action(ui, browse, "Обзор…", None, Action::Quiet, true).clicked() {
            self.browse();
        }
        if let Some(cancel) = &self.workers.active {
            if action(
                ui,
                action_rect,
                if cancel.stopped() {
                    "Отмена…"
                } else {
                    "Отмена"
                },
                Some(Icon::Close),
                Action::Secondary,
                !cancel.stopped(),
            )
            .clicked()
            {
                cancel.stop();
            }
        } else if action(
            ui,
            action_rect,
            "Конвертировать",
            Some(Icon::Arrow),
            Action::Primary,
            self.rows.iter().any(Row::ready),
        )
        .clicked()
        {
            self.start();
        }
        if busy || !self.summary.is_empty() {
            let cy = area.top() + 13.;
            if busy {
                let desc = format!(
                    "Обработка  {} из {}",
                    (self.finished + 1).min(self.total),
                    self.total
                );
                ui.painter().text(
                    pos2(area.left(), cy),
                    Align2::LEFT_CENTER,
                    desc,
                    semi(14.),
                    c.text,
                );
                let track = Rect::from_min_max(
                    pos2(area.left() + 157., cy - 3.),
                    pos2(area.right() - 56., cy + 3.),
                );
                ui.painter().rect_filled(track, 3., c.line);
                let bar = Rect::from_min_size(track.min, vec2(track.width() * self.progress, 6.));
                ui.painter().rect_filled(bar, 3., c.accent);
                ui.painter().text(
                    pos2(area.right(), cy),
                    Align2::RIGHT_CENTER,
                    &self.summary,
                    semi(14.),
                    c.accent,
                );
            } else {
                ui.painter().text(
                    pos2(area.left(), cy),
                    Align2::LEFT_CENTER,
                    &self.summary,
                    semi(14.),
                    c.text,
                );
                if let Some(d) = &self.last
                    && action(
                        ui,
                        Rect::from_center_size(pos2(area.right() - 80., cy), vec2(160., 32.)),
                        "Открыть папку",
                        Some(Icon::Folder),
                        Action::Quiet,
                        true,
                    )
                    .clicked()
                    && d.is_dir()
                    && let Err(e) = Command::new("explorer.exe").arg(d).spawn()
                {
                    alert("Не удалось открыть папку", &e.to_string());
                }
            }
        }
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
        let hover = self.workers.active.is_none() && ui.input(|i| !i.raw.hovered_files.is_empty());
        let screen = ui.max_rect();
        let c = Palette::of(ui);
        ui.painter().rect_filled(screen, 0., c.bg);
        let pad = if screen.height() < 480. { 16. } else { 26. };
        let area = screen.shrink2(vec2(pad, pad));
        let head = Rect::from_min_size(area.min, vec2(area.width(), 44.));
        let status = if self.summary.is_empty() { 0. } else { 42. };
        let footer = Rect::from_min_max(pos2(area.left(), area.bottom() - 72. - status), area.max);
        let content = Rect::from_min_max(
            pos2(area.left(), head.bottom() + pad),
            pos2(area.right(), footer.top() - pad),
        );
        self.header(ui, head);
        if self.rows.is_empty() {
            self.empty(ui, content, hover);
        } else {
            self.queue(ui, content, hover);
        }
        self.footer(ui, footer);
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.settings.save(&mut self.saved);
    }
}

#[cfg(test)]
mod ui_tests;
