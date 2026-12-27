//! Small, resolution-independent illustration for the empty drop target.
use eframe::egui::*;
use std::f32::consts::{FRAC_PI_2, TAU};
fn rounded(center: Pos2, size: Vec2, r: f32, angle: f32) -> Vec<Pos2> {
    let mut out = Vec::with_capacity(36);
    let half = size * 0.5 - Vec2::splat(r);
    let rot = emath::Rot2::from_angle(angle);
    for (i, sign) in [vec2(1., -1.), vec2(1., 1.), vec2(-1., 1.), vec2(-1., -1.)]
        .into_iter()
        .enumerate()
    {
        for j in 0..=8 {
            let a = (i as f32 - 1. + j as f32 / 8.) * FRAC_PI_2;
            out.push(center + rot * (half * sign + Vec2::angled(a) * r));
        }
    }
    out
}
pub fn stickers(p: &Painter, center: Pos2, scale: f32) {
    let at = |x, y| center + scale * vec2(x, y);
    let rgb = Color32::from_rgb;
    let paper = rgb(253, 251, 255);
    let ink = rgb(48, 33, 66);
    let shadow = Color32::from_black_alpha(36);
    let angle = -0.21;
    let photo = at(-19., -3.);
    let polaroid = |w, h, r, dy, c| {
        p.add(Shape::convex_polygon(
            rounded(
                photo + vec2(0., dy * scale),
                vec2(w, h) * scale,
                r * scale,
                angle,
            ),
            c,
            Stroke::NONE,
        ));
    };
    polaroid(91., 81., 17., 5., shadow);
    polaroid(90., 80., 16., 0., paper);
    polaroid(80., 70., 11., 0., rgb(165, 148, 255));
    let xy = |x, y| photo + emath::Rot2::from_angle(angle) * vec2(x, y) * scale;
    p.circle_filled(xy(-19., -15.), 7. * scale, rgb(253, 241, 199));
    // Two ridgelines share the bottom of the print.
    let base = rounded(photo, vec2(80., 70.) * scale, 11. * scale, angle);
    let mut ridge = vec![
        xy(-40., 16.),
        xy(-16., -4.),
        xy(-12., -5.),
        xy(-8., -3.),
        xy(29., 35.),
    ];
    ridge.extend_from_slice(&base[18..27]);
    p.add(Shape::convex_polygon(
        ridge,
        rgb(116, 93, 226),
        Stroke::NONE,
    ));
    // End the polygon at the rounded corner tangent. A second point here creates a backtracking edge.
    let mut front = vec![xy(5., -10.), xy(9., -12.), xy(13., -11.), xy(40., 12.)];
    front.extend_from_slice(&base[9..23]);
    p.add(Shape::convex_polygon(front, rgb(84, 62, 185), Stroke::NONE));
    let face = at(33., 13.);
    let local = |x, y| face + emath::Rot2::from_angle(0.23) * vec2(x, y) * scale;
    p.circle_filled(face + vec2(0., 4. * scale), 36. * scale, shadow);
    p.circle_filled(face, 35. * scale, paper);
    p.circle_filled(face, 30.5 * scale, rgb(255, 199, 71));
    p.circle_filled(local(-1., -1.6), 28.9 * scale, rgb(255, 214, 99));
    let pen = Stroke::new(4.1 * scale, ink);
    p.line_segment([local(-10., -9.), local(-10., -4.)], pen);
    for y in [-9., -4.] {
        p.circle_filled(local(-10., y), pen.width / 2., ink);
    }
    let curve = |x: f32, y: f32, rx: f32, ry: f32, start: f32, end: f32| {
        for a in [start, end] {
            p.circle_filled(
                local(x + rx * a.cos(), y + ry * a.sin()),
                pen.width / 2.,
                ink,
            );
        }
        p.add(Shape::line(
            (0..=20)
                .map(|i| {
                    let a = start + (end - start) * i as f32 / 20.;
                    local(x + rx * a.cos(), y + ry * a.sin())
                })
                .collect(),
            pen,
        ));
    };
    curve(9., -4., 5., 4., 3.3, 6.12);
    curve(0., 2., 14., 12., 0.19, 2.95);
    for x in [-20., 20.] {
        p.circle_filled(local(x, 3.), 3.2 * scale, rgb(255, 163, 91));
    }
    for (x, y, r, c) in [
        (-86., -16., 9., rgb(186, 163, 255)),
        (50., -37., 11., rgb(255, 204, 81)),
        (83., 6., 6., rgb(156, 147, 250)),
        (-57., 43., 5., rgb(255, 203, 104)),
    ] {
        let star = at(x, y);
        for n in 0..4 {
            let axis = Vec2::angled(TAU * n as f32 / 4.) * r * scale;
            p.add(Shape::convex_polygon(
                vec![
                    star + axis,
                    star + axis.rot90() * 0.32,
                    star - axis * 0.1,
                    star - axis.rot90() * 0.32,
                ],
                c,
                Stroke::NONE,
            ));
        }
    }
}
