//! Shared paint and interaction primitives for the desktop window.
use eframe::egui::*;

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub line: Color32,
    pub edge: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub tint: Color32,
    pub primary: Color32,
    pub over: Color32,
    pub success: Color32,
    pub danger: Color32,
}
impl Palette {
    pub fn new(dark: bool) -> Self {
        let c = |night: u32, day: u32| {
            let [_, r, g, b] = if dark { night } else { day }.to_be_bytes();
            Color32::from_rgb(r, g, b)
        };
        Self {
            bg: c(0x121318, 0xf7f8fc),
            surface: c(0x1b1c23, 0xffffff),
            line: c(0x30313c, 0xe2e3ed),
            edge: c(0x494958, 0xbec1d2),
            text: c(0xf4f4f8, 0x191b29),
            muted: c(0xabaebb, 0x616678),
            accent: c(0xb9acff, 0x6045ce),
            tint: c(0x34304f, 0xebe7ff),
            primary: c(0x7961e9, 0x654ade),
            over: c(0x8b73fd, 0x5438cb),
            success: c(0x6adcb4, 0x117659),
            danger: c(0xff898d, 0xc43249),
        }
    }
    pub fn of(ui: &Ui) -> Self {
        Self::new(ui.visuals().dark_mode)
    }
}
pub fn semi(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Semibold".into()))
}
pub fn style(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let dir = std::path::PathBuf::from(
        std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into()),
    )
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
                fonts
                    .families
                    .insert(FontFamily::Name(name.into()), vec![name.into()]);
            }
        }
    }
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    fonts
        .families
        .entry(FontFamily::Name("Semibold".into()))
        .or_default()
        .extend(fallback);
    ctx.set_fonts(fonts);
    for theme in [Theme::Light, Theme::Dark] {
        ctx.style_mut_of(theme, |s| {
            let p = Palette::new(theme == Theme::Dark);
            s.spacing.item_spacing = vec2(8., 8.);
            s.spacing.button_padding = vec2(10., 5.);
            s.spacing.interact_size.y = 30.;
            s.spacing.icon_width = 16.;
            for t in [TextStyle::Body, TextStyle::Button, TextStyle::Monospace] {
                s.text_styles.insert(t, FontId::proportional(14.));
            }
            let v = &mut s.visuals;
            v.panel_fill = p.bg;
            v.window_fill = p.surface;
            v.window_stroke = Stroke::new(1., p.line);
            v.window_corner_radius = 12.into();
            v.faint_bg_color = p.surface;
            v.extreme_bg_color = p.bg;
            v.override_text_color = Some(p.text);
            v.weak_text_color = Some(p.muted);
            v.selection.bg_fill = p.tint;
            v.selection.stroke = Stroke::new(1.5, p.accent);
            for (w, fill, edge) in [
                (&mut v.widgets.inactive, p.surface, p.line),
                (&mut v.widgets.hovered, p.tint, p.edge),
                (&mut v.widgets.active, p.tint, p.accent),
                (&mut v.widgets.open, p.surface, p.accent),
            ] {
                w.corner_radius = 8.into();
                w.bg_fill = fill;
                w.weak_bg_fill = fill;
                w.bg_stroke = Stroke::new(1., edge);
                w.fg_stroke = Stroke::new(1.5, p.text);
            }
        });
    }
}

#[derive(Clone, Copy)]
pub enum Icon {
    Plus,
    Folder,
    Sticker,
    Emoji,
    Arrow,
    Close,
    Photo,
    Video,
    Check,
    Alert,
}
pub fn icon(p: &Painter, kind: Icon, center: Pos2, color: Color32) {
    let at = |x, y| center + vec2(x, y);
    let pen = Stroke::new(1.55, color);
    let line = |pts: &[(f32, f32)]| {
        p.add(Shape::line(
            pts.iter().map(|&(x, y)| at(x, y)).collect(),
            pen,
        ));
    };
    let arc = |a: f32, b: f32, r: f32| {
        p.add(Shape::line(
            (0..=24)
                .map(|i| center + Vec2::angled(a + (b - a) * i as f32 / 24.) * r)
                .collect(),
            pen,
        ));
    };
    match kind {
        Icon::Plus => {
            line(&[(-6., 0.), (6., 0.)]);
            line(&[(0., -6.), (0., 6.)]);
        }
        Icon::Close => {
            line(&[(-4.5, -4.5), (4.5, 4.5)]);
            line(&[(-4.5, 4.5), (4.5, -4.5)]);
        }
        Icon::Arrow => {
            line(&[(-7., 0.), (6., 0.)]);
            line(&[(1., -5.), (6., 0.), (1., 5.)]);
        }
        Icon::Folder => line(&[
            (-8., -4.5),
            (-7.5, -5.7),
            (-6.5, -6.),
            (-2., -6.),
            (0., -4.),
            (6.5, -4.),
            (8., -2.5),
            (8., 5.),
            (7., 6.),
            (-7., 6.),
            (-8., 5.),
            (-8., -4.5),
        ]),
        Icon::Emoji => {
            p.circle_stroke(center, 7.5, pen);
            for x in [-2.5, 2.5] {
                p.circle_filled(at(x, -1.7), 0.95, color);
            }
            arc(0.65, 2.49, 3.8);
        }
        Icon::Sticker => {
            arc(1.48, 6.38, 7.6);
            line(&[
                (7.55, 0.7),
                (0.7, 7.55),
                (0.7, 4.),
                (1., 2.6),
                (2.6, 1.),
                (4., 0.7),
                (7.55, 0.7),
            ]);
        }
        Icon::Photo | Icon::Video => {
            p.rect_stroke(
                Rect::from_center_size(center, vec2(17., 15.)),
                3.,
                pen,
                StrokeKind::Inside,
            );
            if matches!(kind, Icon::Photo) {
                p.circle_filled(at(-3.2, -2.5), 1.45, color);
                line(&[(-7., 4.5), (-3., 1.), (-0.5, 3.), (3.5, -1.), (7.5, 3.)]);
            } else {
                p.add(Shape::convex_polygon(
                    vec![at(-2., -3.5), at(3.8, 0.), at(-2., 3.5)],
                    color,
                    Stroke::NONE,
                ));
            }
        }
        Icon::Check => line(&[(-6., 0.), (-2., 4.), (6., -5.)]),
        Icon::Alert => {
            p.circle_stroke(center, 7.5, pen);
            line(&[(0., -3.5), (0., 1.)]);
            p.circle_filled(at(0., 3.8), 0.9, color);
        }
    }
}

pub enum Action {
    Primary,
    Secondary,
    Quiet,
}
pub fn action(
    ui: &mut Ui,
    rect: Rect,
    title: &str,
    glyph: Option<Icon>,
    style: Action,
    enabled: bool,
) -> Response {
    let colors = Palette::of(ui);
    let builder = UiBuilder::new().max_rect(rect);
    let child = ui.new_child(if enabled { builder } else { builder.disabled() });
    let resp = child
        .interact(rect, child.scope_id().with(title), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, title));
    let hover = resp.hovered() || resp.has_focus();
    let (bg, fg, border) = match style {
        Action::Primary if !enabled => (colors.line, colors.muted, Color32::TRANSPARENT),
        Action::Primary => (
            if hover { colors.over } else { colors.primary },
            Color32::WHITE,
            Color32::TRANSPARENT,
        ),
        Action::Secondary => (
            if hover { colors.tint } else { colors.surface },
            colors.text,
            colors.line,
        ),
        Action::Quiet => (
            if hover {
                colors.tint
            } else {
                Color32::TRANSPARENT
            },
            if hover { colors.accent } else { colors.muted },
            Color32::TRANSPARENT,
        ),
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        10.,
        bg,
        Stroke::new(
            1.,
            if resp.has_focus() {
                colors.accent
            } else {
                border
            },
        ),
        StrokeKind::Inside,
    );
    let center = rect.center()
        + vec2(
            0.,
            if resp.is_pointer_button_down_on() {
                1.
            } else {
                0.
            },
        );
    let font = semi(14.);
    let label = painter.layout_no_wrap(title.to_owned(), font, fg);
    let gap = if glyph.is_some() { 26. } else { 0. };
    let at_end = matches!(glyph, Some(Icon::Arrow));
    if let Some(k) = glyph {
        let dir = if at_end { 1. } else { -1. };
        icon(
            painter,
            k,
            center + vec2(dir * (label.size().x / 2. + 5.), 0.),
            fg,
        );
    }
    let pos = center - label.size() / 2. + vec2(if at_end { -gap / 2. } else { gap / 2. }, 0.);
    painter.galley(pos, label, fg);
    resp
}

pub fn dashed(p: &Painter, r: Rect, color: Color32) {
    let rad = 17.;
    let mut points = vec![];
    for (n, c) in [
        r.right_top() + vec2(-rad, rad),
        r.right_bottom() - vec2(rad, rad),
        r.left_bottom() + vec2(rad, -rad),
        r.left_top() + vec2(rad, rad),
    ]
    .into_iter()
    .enumerate()
    {
        for j in 0..=10 {
            points.push(
                c + Vec2::angled((n as f32 - 1. + j as f32 / 10.) * std::f32::consts::FRAC_PI_2)
                    * rad,
            );
        }
    }
    points.push(points[0]);
    p.extend(Shape::dashed_line(
        &points,
        Stroke::new(1.25, color),
        6.,
        5.,
    ));
}
