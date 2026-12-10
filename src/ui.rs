use crate::game::map::WorldMap;
use crate::game::{Game, PLAYER_RADIUS, Projectile, Screen, enemy::EnemyKind};
use macroquad::prelude::*;

fn stage_color(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}
fn stage_rect(r: Rect, c: Color) {
    draw_rectangle(r.x, r.y, r.w, r.h, c);
}
fn stage_label(s: &str, p: Vec2, sz: u16) {
    let w = measure_text(s, None, sz, 1.0).width;
    draw_rectangle(
        p.x - w * 0.5 - 6.0,
        p.y - sz as f32,
        w + 12.0,
        sz as f32 + 7.0,
        Color::new(0.08, 0.10, 0.11, 0.83),
    );
    draw_text(s, p.x - w * 0.5, p.y, sz as f32, WHITE);
}
fn stage_line(a: Vec2, b: Vec2, w: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, w, c);
}
fn stage_clock(p: Vec2, r: f32) {
    draw_circle(p.x, p.y, r, stage_color(38, 37, 36));
    draw_circle(p.x, p.y, r - 3.0, stage_color(247, 239, 219));
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.0;
        let d = vec2(a.cos(), a.sin());
        stage_line(p + d * (r - 6.0), p + d * (r - 3.0), 1.7, DARKGRAY);
    }
    stage_line(p, p + vec2(0.0, -r * 0.65), 2.5, BLACK);
    stage_line(p, p + vec2(r * 0.48, r * 0.15), 3.0, BLACK);
}
fn stage_tree(r: Rect) {
    let p = vec2(r.x + r.w * 0.5, r.y + r.h * 0.67);
    draw_ellipse(
        p.x + 8.0,
        p.y + 12.0,
        r.w * 0.46,
        r.h * 0.22,
        0.0,
        Color::new(0.1, 0.13, 0.09, 0.25),
    );
    draw_rectangle(
        p.x - 4.0,
        p.y - 4.0,
        8.0,
        r.h * 0.31,
        stage_color(103, 70, 39),
    );
    for (dx, dy, size, c) in [
        (-0.20, -0.14, 0.30, (47, 88, 45)),
        (0.18, -0.18, 0.32, (55, 100, 47)),
        (0.0, -0.35, 0.36, (77, 121, 58)),
        (-0.12, -0.40, 0.25, (105, 144, 67)),
    ] {
        draw_circle(
            p.x + dx * r.w,
            p.y + dy * r.h,
            size * r.w,
            stage_color(c.0, c.1, c.2),
        );
    }
}
fn draw_landmark(l: &crate::game::stage::Landmark) {
    use crate::game::stage::Style::*;
    let r = l.bounds;
    let x = r.x;
    let y = r.y;
    let w = r.w;
    let h = r.h;
    let c = vec2(x + w * 0.5, y + h * 0.5);
    if l.style == Tree {
        stage_tree(r);
        return;
    }
    if l.style == Rock {
        draw_ellipse(
            c.x + 6.0,
            c.y + 5.0,
            w * 0.45,
            h * 0.4,
            0.0,
            Color::new(0.1, 0.12, 0.1, 0.28),
        );
        draw_poly(c.x, c.y, 6, w * 0.45, 22.0, GRAY);
        draw_poly(c.x - 5.0, c.y - 5.0, 5, w * 0.32, 18.0, LIGHTGRAY);
        return;
    }
    stage_rect(
        Rect::new(x + 9.0, y + 12.0, w, h),
        Color::new(0.08, 0.09, 0.1, 0.28),
    );
    if l.style == Stadium {
        stage_rect(r, stage_color(97, 101, 106));
        stage_rect(
            Rect::new(x + 12.0, y + 12.0, w - 24.0, h - 24.0),
            stage_color(181, 183, 183),
        );
        let field = Rect::new(x + w * 0.22, y + h * 0.22, w * 0.56, h * 0.56);
        stage_rect(field, stage_color(52, 118, 68));
        for i in 0..10 {
            let stripe = Rect::new(
                field.x + field.w * i as f32 / 10.0,
                field.y,
                field.w / 10.0,
                field.h,
            );
            if i % 2 == 0 {
                stage_rect(stripe, stage_color(63, 133, 74));
            }
            stage_line(
                vec2(stripe.x, stripe.y),
                vec2(stripe.x, stripe.y + stripe.h),
                2.0,
                WHITE,
            );
        }
        draw_rectangle_lines(field.x, field.y, field.w, field.h, 3.0, WHITE);
        stage_rect(
            Rect::new(field.x, field.y, field.w * 0.09, field.h),
            stage_color(151, 25, 46),
        );
        stage_rect(
            Rect::new(field.x + field.w * 0.91, field.y, field.w * 0.09, field.h),
            stage_color(151, 25, 46),
        );
        for i in 0..9 {
            let d = 16.0 + i as f32 * 11.0;
            draw_rectangle_lines(
                x + d,
                y + d,
                w - 2.0 * d,
                h - 2.0 * d,
                3.0,
                if i % 2 == 0 { DARKGRAY } else { LIGHTGRAY },
            );
        }
        for px in [x + 15.0, x + w - 15.0] {
            for py in [y + 15.0, y + h - 15.0] {
                draw_circle(px, py, 9.0, WHITE);
                draw_circle_lines(px, py, 12.0, 3.0, DARKGRAY);
            }
        }

        return;
    }
    if l.style == Silo {
        draw_rectangle(
            x + 5.0,
            y + h * 0.18,
            w - 10.0,
            h * 0.74,
            stage_color(159, 168, 170),
        );
        for i in 1..8 {
            let px = x + 5.0 + (w - 10.0) * i as f32 / 8.0;
            stage_line(vec2(px, y + h * 0.2), vec2(px, y + h * 0.90), 1.6, GRAY);
        }
        draw_ellipse(c.x, y + h * 0.19, w * 0.49, h * 0.20, 0.0, LIGHTGRAY);
        draw_ellipse(c.x, y + h * 0.91, w * 0.42, h * 0.08, 0.0, GRAY);

        return;
    }
    let (wall, roof, trim) = match l.style {
        Barn => (
            stage_color(153, 49, 42),
            stage_color(99, 44, 37),
            stage_color(241, 225, 191),
        ),
        Farmhouse => (
            stage_color(218, 208, 183),
            stage_color(88, 91, 96),
            stage_color(249, 245, 232),
        ),
        ClockTower | Thompson | Academic | Flatiron => (
            stage_color(143, 74, 60),
            stage_color(94, 91, 91),
            stage_color(226, 206, 170),
        ),
        Glass | Visitor => (
            stage_color(135, 146, 145),
            stage_color(77, 99, 113),
            stage_color(222, 222, 206),
        ),
        Library => (
            stage_color(186, 177, 155),
            stage_color(114, 119, 121),
            stage_color(239, 230, 208),
        ),
        Shiki => (
            stage_color(162, 107, 80),
            stage_color(77, 75, 73),
            stage_color(244, 226, 190),
        ),
        _ => (
            stage_color(164, 94, 73),
            stage_color(92, 86, 81),
            stage_color(234, 219, 188),
        ),
    };
    stage_rect(r, wall);
    let roof_h = h * 0.55;
    stage_rect(Rect::new(x + 4.0, y + 4.0, w - 8.0, roof_h), roof);
    if matches!(l.style, Barn | Farmhouse | ClockTower | Thompson) {
        draw_triangle(
            vec2(x + 4.0, y + roof_h),
            vec2(x + w * 0.5, y + 5.0),
            vec2(x + w - 4.0, y + roof_h),
            stage_color(74, 67, 66),
        );
        draw_triangle(
            vec2(x + 4.0, y + roof_h),
            vec2(x + w * 0.5, y + 5.0),
            vec2(x + w * 0.5, y + roof_h),
            roof,
        );
        stage_line(
            vec2(x + w * 0.5, y + 6.0),
            vec2(x + w * 0.5, y + roof_h),
            3.0,
            trim,
        );
    } else {
        stage_rect(
            Rect::new(x + 10.0, y + 10.0, w - 20.0, roof_h - 14.0),
            stage_color(128, 128, 126),
        );
        for i in 0..3 {
            let px = x + w * (0.22 + i as f32 * 0.25);
            stage_rect(Rect::new(px, y + h * 0.16, w * 0.10, h * 0.13), DARKGRAY);
            draw_rectangle_lines(px, y + h * 0.16, w * 0.10, h * 0.13, 2.0, LIGHTGRAY);
        }
    }
    // Roof seams and facade courses make large structures legible at gameplay zoom.
    for row in 1..((roof_h / 12.0) as usize).min(22) {
        let yy = y + row as f32 * 12.0;
        stage_line(
            vec2(x + 7.0, yy),
            vec2(x + w - 7.0, yy),
            1.1,
            Color::new(0.08, 0.07, 0.06, 0.17),
        );
    }
    if matches!(
        l.style,
        ClockTower | Thompson | Academic | Shop | Shiki | Flatiron
    ) {
        for row in 0..((h * 0.45 / 9.0) as usize) {
            let yy = y + roof_h + row as f32 * 9.0;
            stage_line(
                vec2(x + 2.0, yy),
                vec2(x + w - 2.0, yy),
                0.8,
                Color::new(0.83, 0.67, 0.51, 0.19),
            );
            for col in 0..((w / 20.0) as usize) {
                let xx = x + 4.0 + col as f32 * 20.0 + (row % 2) as f32 * 10.0;
                if xx < x + w - 2.0 {
                    stage_line(
                        vec2(xx, yy),
                        vec2(xx, (yy + 9.0).min(y + h)),
                        0.8,
                        Color::new(0.83, 0.67, 0.51, 0.16),
                    );
                }
            }
        }
    }
    if matches!(l.style, Glass | Visitor) {
        stage_rect(
            Rect::new(x + 10.0, y + h * 0.60, w - 20.0, h * 0.35),
            stage_color(57, 85, 105),
        );
        for i in 0..((w / 22.0) as usize) {
            let xx = x + 11.0 + i as f32 * 22.0;
            stage_line(vec2(xx, y + h * 0.60), vec2(xx, y + h * 0.95), 2.0, trim);
        }
    }
    stage_line(vec2(x, y + roof_h), vec2(x + w, y + roof_h), 5.0, trim);
    if matches!(l.style, Barn) {
        let door = Rect::new(x + w * 0.30, y + h * 0.65, w * 0.40, h * 0.35);
        stage_rect(door, stage_color(85, 40, 28));
        draw_rectangle_lines(door.x, door.y, door.w, door.h, 4.0, trim);
        stage_line(
            vec2(door.x, door.y),
            vec2(door.x + door.w, door.y + door.h),
            4.0,
            trim,
        );
        stage_line(
            vec2(door.x + door.w, door.y),
            vec2(door.x, door.y + door.h),
            4.0,
            trim,
        );
    } else {
        let count = ((w / 46.0) as i32).clamp(3, 12);
        let step = w / (count + 1) as f32;
        for i in 1..=count {
            let px = x + step * i as f32;
            let wy = y + h * 0.68;
            let ww = step * 0.55;
            let wh = h * 0.18;
            stage_rect(
                Rect::new(px - ww * 0.5 - 2.0, wy - 2.0, ww + 4.0, wh + 4.0),
                trim,
            );
            stage_rect(
                Rect::new(px - ww * 0.5, wy, ww, wh),
                stage_color(39, 64, 79),
            );
            draw_triangle(
                vec2(px - ww * 0.5, wy),
                vec2(px + ww * 0.5, wy),
                vec2(px - ww * 0.5, wy + wh),
                stage_color(80, 119, 135),
            );
            stage_line(vec2(px, wy), vec2(px, wy + wh), 1.5, trim);
        }
        stage_rect(
            Rect::new(x + w * 0.43, y + h * 0.83, w * 0.14, h * 0.17),
            stage_color(37, 49, 54),
        );
    }
    if l.style == ClockTower {
        let tw = w * 0.24;
        let tx = c.x - tw * 0.5;
        let ty = y + h * 0.02;
        stage_rect(Rect::new(tx, ty, tw, h * 0.64), stage_color(151, 54, 48));
        stage_rect(Rect::new(tx - 6.0, ty, tw + 12.0, h * 0.08), trim);
        stage_rect(Rect::new(tx - 5.0, ty + h * 0.18, tw + 10.0, 5.0), trim);
        stage_clock(vec2(c.x, ty + h * 0.13), tw * 0.34);
        stage_line(vec2(c.x, ty), vec2(c.x, ty - 19.0), 3.0, trim);
    }
    if matches!(l.style, Shop | Shiki | Flatiron) {
        let awning = if l.style == Shiki {
            stage_color(157, 29, 42)
        } else {
            stage_color(49, 108, 91)
        };
        stage_rect(Rect::new(x + 8.0, y + h * 0.59, w - 16.0, h * 0.10), awning);
        for i in 0..((w / 20.0) as usize) {
            if i % 2 == 0 {
                stage_rect(
                    Rect::new(x + 8.0 + i as f32 * 20.0, y + h * 0.59, 10.0, h * 0.10),
                    trim,
                );
            }
        }
    }
    if l.style == Flatiron {
        stage_clock(vec2(c.x, y + h * 0.50), 18.0);
    }
    if l.style == Visitor {
        stage_rect(
            Rect::new(x + 10.0, y + h * 0.05, w * 0.22, h * 0.50),
            stage_color(149, 31, 49),
        );
    }
    if l.style == Visitor {
        // Broad overhanging roof, timber fascia and tall glazing at the Brelsford center.
        stage_rect(
            Rect::new(x - 4.0, y + h * 0.50, w + 8.0, 12.0),
            stage_color(160, 118, 76),
        );
        for i in 0..7 {
            let xx = x + 12.0 + i as f32 * (w - 24.0) / 7.0;
            stage_line(
                vec2(xx, y + h * 0.55),
                vec2(xx, y + h * 0.92),
                3.0,
                stage_color(76, 56, 39),
            );
        }
    }
    if l.name == "CUB / The Bookie" {
        stage_rect(
            Rect::new(x + w * 0.12, y + h * 0.52, w * 0.76, 11.0),
            stage_color(151, 28, 48),
        );
    }
    if l.name == "Rico's / Main Street" {
        stage_rect(
            Rect::new(x + w * 0.12, y + h * 0.56, 17.0, h * 0.35),
            stage_color(43, 40, 33),
        );
        for (i, ch) in ["R", "I", "C", "O", "S"].iter().enumerate() {
            draw_text(
                ch,
                x + w * 0.12 + 3.0,
                y + h * 0.61 + i as f32 * 14.0,
                13.0,
                GOLD,
            );
        }
    }
    if l.style == ClockTower {
        let tip = vec2(c.x, y - 16.0);
        draw_triangle(
            tip,
            vec2(c.x - w * 0.13, y + h * 0.02),
            vec2(c.x + w * 0.13, y + h * 0.02),
            stage_color(77, 69, 63),
        );
    }
    if l.style == Shiki {}
    stage_line(
        vec2(x, y + h),
        vec2(x + w, y + h),
        3.0,
        stage_color(69, 66, 60),
    );
}
fn draw_stage_environment(world: &WorldMap, time: f32, view: Rect) {
    use crate::game::stage::{self, Stage};
    let s = world.stage();
    let size = world.size() / world.layout_scale();
    if s != Stage::Fields {
        crate::geographic_art::draw(s);
        return;
    }
    stage_rect(Rect::new(0., 0., size.x, size.y), stage_color(126, 145, 74));
    {
        let colors = [
            stage_color(117, 142, 65),
            stage_color(199, 162, 72),
            stage_color(95, 128, 56),
            stage_color(206, 171, 80),
            stage_color(130, 150, 70),
        ];
        let edges = [0.0, 210.0, 420.0, 660.0, 910.0, 1200.0];
        let left = ((view.x - 100.).max(0.) / 40.).floor() * 40.;
        let right = (view.x + view.w + 100.).min(size.x);
        for (i, color) in colors.into_iter().enumerate() {
            let mut x = left;
            while x < right {
                let next = (x + 40.).min(size.x);
                let a = stage::field_edge(edges[i], x);
                let b = stage::field_edge(edges[i], next);
                let c = stage::field_edge(edges[i + 1], x);
                let d = stage::field_edge(edges[i + 1], next);
                for band in 0..6 {
                    let t = band as f32 / 6.;
                    let u = (band + 1) as f32 / 6.;
                    let shading = 0.92
                        + 0.12 * (t * std::f32::consts::PI).sin()
                        + 0.04 * (x / 315. + i as f32 * 1.7).sin();
                    let fill =
                        Color::new(color.r * shading, color.g * shading, color.b * shading, 1.);
                    let p = vec2(x, a + (c - a) * t);
                    let q = vec2(next, b + (d - b) * t);
                    let r = vec2(next, b + (d - b) * u);
                    let t = vec2(x, a + (c - a) * u);
                    draw_triangle(p, q, r, fill);
                    draw_triangle(p, r, t, fill);
                }
                x = next;
            }
        }
        for (low, high, color) in [
            (220., 410., Color::new(0.39, 0.28, 0.10, 0.30)),
            (673., 900., Color::new(0.45, 0.33, 0.13, 0.33)),
        ] {
            let mut base = low;
            while base < high {
                let mut x = left;
                while x < right {
                    let next = (x + 40.).min(size.x);
                    let a = vec2(x, stage::field_edge(base, x));
                    let b = vec2(next, stage::field_edge(base, next));
                    if (a.y - stage::field_road(x)).abs() > 74. {
                        stage_line(a, b, 2., color);
                    }
                    x = next;
                }
                base += 9.;
            }
        }
        let mut x = left;
        while x < right {
            let next = (x + 40.).min(size.x);
            let a = vec2(x, stage::field_road(x));
            let b = vec2(next, stage::field_road(next));
            let road_band = |half_width, color| {
                let z = vec2(0., half_width);
                draw_triangle(a - z, b - z, b + z, color);
                draw_triangle(a - z, b + z, a + z, color);
            };
            road_band(70., stage_color(129, 110, 71));
            let shade = ((x / 230.).sin() * 7.) as i32;
            road_band(
                59.,
                stage_color((179 + shade) as u8, (151 + shade) as u8, 105),
            );
            for offset in [-30., 30.] {
                let drift = vec2(0., offset + (x / 205.).sin() * 3.);
                stage_line(a + drift, b + drift, 3., stage_color(144, 118, 80));
            }
            x = next;
        }
        // Decorative livestock in an open farm paddock. These do not affect combat collision.
        let pen = Rect::new(2180.0, 1580.0, 340.0, 285.0);
        stage_rect(pen, stage_color(144, 153, 88));
        for i in 0..6 {
            let p = vec2(
                pen.x + 40.0 + (i % 3) as f32 * 100.0 + (time * 0.6 + i as f32).sin() * 15.0,
                pen.y + 60.0 + (i / 3) as f32 * 125.0,
            );
            draw_ellipse(
                p.x + 3.0,
                p.y + 10.0,
                20.0,
                7.0,
                0.0,
                Color::new(0.1, 0.1, 0.07, 0.24),
            );
            draw_ellipse(p.x, p.y, 20.0, 12.0, 0.0, WHITE);
            draw_circle(p.x - 9.0, p.y, 7.0, DARKGRAY);
            draw_circle(p.x + 15.0, p.y - 4.0, 9.0, WHITE);
            draw_circle(p.x + 19.0, p.y - 2.0, 4.0, PINK);
            for dx in [-11.0, 10.0] {
                stage_line(p + vec2(dx, 6.0), p + vec2(dx, 16.0), 4.0, DARKGRAY);
            }
        }
        for i in 0..7 {
            let p = vec2(
                2560.0 + i as f32 * 20.0,
                1050.0 + (i as f32 + time).sin() * 9.0,
            );
            draw_circle(p.x, p.y, 7.0, WHITE);
            draw_circle(p.x + 5.0, p.y - 5.0, 4.0, WHITE);
            draw_circle(p.x + 5.0, p.y - 9.0, 2.5, RED);
        }
        for side in [0, 1] {
            let y = pen.y + side as f32 * pen.h;
            for i in 0..=10 {
                let x = pen.x + i as f32 * pen.w / 10.0;
                if i == 5 {
                    continue;
                }
                stage_line(
                    vec2(x, y - 10.0),
                    vec2(x, y + 4.0),
                    4.0,
                    stage_color(106, 72, 41),
                );
            }
            for dy in [-7.0, 0.0] {
                stage_line(
                    vec2(pen.x, y + dy),
                    vec2(pen.x + pen.w * 0.43, y + dy),
                    3.0,
                    stage_color(151, 103, 58),
                );
                stage_line(
                    vec2(pen.x + pen.w * 0.57, y + dy),
                    vec2(pen.x + pen.w, y + dy),
                    3.0,
                    stage_color(151, 103, 58),
                );
            }
        }
        stage_label(
            "Farm paddock",
            vec2(pen.x + pen.w * 0.5, pen.y + pen.h + 15.0),
            19,
        );
    }
    let visible = Rect::new(
        view.x - 100.0,
        view.y - 100.0,
        view.w + 200.0,
        view.h + 200.0,
    );
    draw_local_map_detail(visible);
    draw_field_details(visible);
    palouse_ambient_environment(s, visible, time);
    palouse_winter_ground(visible);
    let mut landmarks: Vec<_> = Stage::field_landmarks()
        .iter()
        .filter(|l| stage::intersects(l.bounds, visible))
        .collect();
    landmarks.sort_by(|a, b| (a.bounds.y + a.bounds.h).total_cmp(&(b.bounds.y + b.bounds.h)));
    for l in landmarks {
        draw_landmark(l);
        palouse_building_finish(l, s);
        palouse_snow_roof(l);
        if !l.name.is_empty() {
            let r = l.bounds;
            let label = if l.name.contains("Jordan Schnitzer") {
                "Crimson Cube"
            } else {
                l.name
            };
            let font = if r.w > 250. { 17u16 } else { 13u16 };
            let width = measure_text(label, None, font, 1.).width;
            let fit = (font as f32 * ((r.w - 8.) / width.max(1.)).min(1.)).max(8.) as u16;
            stage_label(label, vec2(r.x + r.w * 0.5, r.y + r.h - 4.), fit);
        }
    }
}

pub fn draw(game: &Game, world: &WorldMap) {
    clear_background(Color::from_rgba(28, 39, 34, 255));

    let center_y = screen_height() * 0.5;
    match game.screen() {
        Screen::Menu => {
            draw_palouse_menu(game, world);
        }
        Screen::Playing | Screen::GameOver => {
            let view = world.follow_rect(
                game.player_position(),
                vec2(screen_width(), screen_height()),
            );
            let mut camera = Camera2D::from_display_rect(view);
            camera.zoom.y = camera.zoom.y.abs();
            camera.target += game.shake_offset();
            camera.target += palouse_landing_shake(game);
            set_camera(&camera);
            let scale = world.layout_scale();
            let layout_view = Rect::new(
                view.x / scale,
                view.y / scale,
                view.w / scale,
                view.h / scale,
            );
            let mut layout_camera = Camera2D::from_display_rect(layout_view);
            layout_camera.zoom.y = layout_camera.zoom.y.abs();
            layout_camera.target = camera.target / scale;
            set_camera(&layout_camera);
            draw_stage_environment(world, game.visual_time(), layout_view);
            set_camera(&camera);
            draw_reactive_grass(game, world, view);
            if let Some((p, r, left)) = game.arsenal().palouse_frost_fx() {
                draw_frost_pulse(p, r, left);
            }
            for enemy in game.enemies() {
                if enemy.palouse_slowed() {
                    let p = enemy.position();
                    draw_ellipse(
                        p.x,
                        p.y + 8.0,
                        enemy.kind().radius() + 4.0,
                        5.0,
                        0.0,
                        Color::new(0.35, 0.82, 1.0, 0.55),
                    );
                }
            }
            for enemy in game.enemies() {
                if let Some((p, r, left)) = enemy.palouse_impact() {
                    if enemy.kind().is_boss() || enemy.kind() == EnemyKind::ScooterRider {
                        draw_rage_impact(p, r, left);
                    } else {
                        draw_close_strike(enemy.kind(), p, r, left);
                    }
                }
            }
            draw_weapon_ground(game);
            if game.screen() != Screen::GameOver {
                palouse_ability_fx(game);
                palouse_ability_detail(game);
            }
            for pack in game.health_packs() {
                draw_health_pack(pack, game.visual_time());
            }
            for gem in game.experience_gems() {
                draw_glowing_gem(gem, game.elapsed());
            }
            for enemy in game.enemies() {
                draw_attack_warning(enemy.as_ref(), game.elapsed());
            }
            let mut visible_enemies: Vec<_> = game.enemies().iter().collect();
            visible_enemies.sort_by(|a, b| a.position().y.total_cmp(&b.position().y));
            for enemy in visible_enemies {
                if !draw_rage_boss(
                    enemy.kind(),
                    enemy.position(),
                    enemy.kind().radius() * 1.25,
                    enemy.visual(),
                    enemy.health().fraction(),
                ) {
                    if !palouse_quadruped(enemy.as_ref())
                        && !palouse_frontback_enemy(enemy.as_ref())
                    {
                        draw_campus_enemy(
                            enemy.kind(),
                            enemy.position(),
                            enemy.kind().radius() * 1.25,
                            enemy.visual(),
                        );
                    }
                }
                draw_enemy_throw_motion(enemy.as_ref());
                palouse_status_fx(enemy.as_ref(), game.elapsed());
                if game.healing_enemy(enemy.identity()) {
                    let p = enemy.position();
                    let r = enemy.kind().radius();
                    let pulse = (game.visual_time() * 5.).sin() * 0.5 + 0.5;
                    draw_circle(
                        p.x,
                        p.y,
                        r + 7.,
                        Color::new(0.05, 0.95, 0.42, 0.13 + pulse * 0.10),
                    );
                    draw_circle_lines(p.x, p.y, r + 8., 3., Color::new(0.20, 1., 0.48, 0.8));
                    let q = p - vec2(0., r + 19.);
                    draw_circle(q.x, q.y, 10., stage_color(20, 100, 66));
                    health_cross(q, 6., WHITE);
                }

                draw_campus_police_weapon(enemy.as_ref(), game.player_position());
                if enemy.kind().is_boss() {
                    let p = enemy.position();
                    let r = enemy.kind().radius();
                    let hp = enemy.health().fraction();
                    let w = 98.;
                    let y = p.y - r * 1.9 - 13.;
                    draw_rectangle(p.x - w / 2., y, w, 7., Color::new(0.06, 0.07, 0.09, 0.9));
                    draw_rectangle(
                        p.x - w / 2.,
                        y,
                        w * hp,
                        7.,
                        if hp <= 0.5 { ORANGE } else { RED },
                    );
                    draw_rectangle_lines(p.x - w / 2., y, w, 7., 1., WHITE);
                }
            }
            for &(p, left) in game.poofs() {
                let t = (1. - left / 0.34).clamp(0., 1.);
                for i in 0..7 {
                    let a = i as f32 * 0.897;
                    let q = p + vec2(a.cos(), a.sin()) * (3. + t * 14.);
                    draw_circle(
                        q.x,
                        q.y,
                        3. + t * 5.,
                        Color::new(0.79, 0.84, 0.88, (1. - t) * 0.42),
                    );
                }
            }
            for shot in game.hostile_shots() {
                draw_motion_hostile_projectile(shot, game.elapsed());
            }
            for shot in game.projectiles() {
                let direction = shot.heading();
                if game.ranger() {
                    let side = vec2(-direction.y, direction.x);
                    let tip = shot.position + direction * 9.;
                    let tail = shot.position - direction * 15.;
                    fx_line(tail, tip, 2.6, stage_color(222, 179, 108));
                    draw_triangle(
                        tip,
                        tip - direction * 7. + side * 3.5,
                        tip - direction * 7. - side * 3.5,
                        WHITE,
                    );
                    for sign in [-1., 1.] {
                        draw_triangle(
                            tail,
                            tail + direction * 6. + side * sign * 4.,
                            tail + direction * 9.,
                            stage_color(144, 200, 238),
                        );
                    }
                    continue;
                }
                fx_line(
                    shot.position - direction * 16.0,
                    shot.position,
                    2.1,
                    Color::new(1.0, 0.84, 0.43, 0.42),
                );
                draw_circle(
                    shot.position.x,
                    shot.position.y,
                    Projectile::RADIUS,
                    stage_color(210, 185, 119),
                );
                draw_circle(shot.position.x - 1.0, shot.position.y - 1.0, 1.5, WHITE);
            }
            for (from, to, t) in game.arsenal().pitchfork_effects() {
                draw_pitchfork(from, to, t);
            }
            if let Some((center, t)) = game.arsenal().scythe_effect() {
                draw_scythe(game, center, t);
            }
            if let Some((pos, dir, trail)) = game.arsenal().boomerang_effect() {
                draw_boomerang(pos, dir, trail, game.elapsed());
            }
            let player = game.player_position();
            draw_active_companion(game);
            if let Some(shot) = game.projectiles().last() {
                let d = (shot.position - player).try_normalize().unwrap_or(Vec2::X);
                let n = fx_normal(d);
                let grip = player + d * 10.0;
                let head = grip + d * 8.0;
                fx_line(grip, head, 3.5, stage_color(113, 68, 37));
                fx_line(
                    head,
                    head + d * 5.0 + n * 5.0,
                    2.8,
                    stage_color(152, 95, 50),
                );
                fx_line(
                    head,
                    head + d * 5.0 - n * 5.0,
                    2.8,
                    stage_color(152, 95, 50),
                );
                fx_line(
                    head + d * 5.0 + n * 5.0,
                    head + d * 5.0 - n * 5.0,
                    1.2,
                    stage_color(220, 170, 85),
                );
            }
            if game.screen() == Screen::GameOver {
                draw_ellipse(
                    player.x,
                    player.y + 3.,
                    18.,
                    8.,
                    15.,
                    Color::new(0.06, 0.07, 0.10, 0.48),
                );
                draw_ellipse(player.x, player.y, 15., 6., 18., stage_color(123, 35, 50));
                draw_circle(
                    player.x + 13.,
                    player.y + 4.,
                    5.,
                    stage_color(215, 180, 147),
                );
            }
            let player_color = if game.player_touching_enemy() {
                RED
            } else {
                SKYBLUE
            };
            if game.screen() != Screen::GameOver {
                draw_player_character(game, player, player_color);
            }
            for number in game.damage_numbers() {
                let opacity =
                    (number.remaining / crate::game::enemy::DamageNumber::DURATION).clamp(0.0, 1.0);
                let text = number.value.to_string();
                let size = if number.boss { 20 } else { 16 };
                let width = measure_text(&text, None, size, 1.0).width;
                let x = number.position.x - width * 0.5;
                let y = number.position.y;
                draw_text(
                    &text,
                    x + 1.0,
                    y + 1.0,
                    size as f32,
                    Color::new(0.08, 0.06, 0.04, opacity),
                );
                draw_text(
                    &text,
                    x,
                    y,
                    size as f32,
                    Color::new(1.0, if number.boss { 0.67 } else { 0.94 }, 0.42, opacity),
                );
            }
            draw_health_feedback(game);
            palouse_world_snow(view, game.visual_time());
            set_default_camera();
            palouse_lighting_overlay();
            if game.screen() == Screen::GameOver {
                draw_death_overlay(game, world);
                return;
            }
            draw_damage_edges(game);
            draw_health_locator(game, &camera);
            draw_equipped_icons(game);
            let fps = format!("{} FPS", get_fps());
            let width = measure_text(&fps, None, 18, 1.).width;
            draw_text(&fps, screen_width() - width - 14., 24., 18., LIGHTGRAY);
            if game.elapsed() >= game.run_seconds() {
                if let Some(e) = game.enemies().iter().min_by(|a, b| {
                    a.position()
                        .distance_squared(game.player_position())
                        .total_cmp(&b.position().distance_squared(game.player_position()))
                }) {
                    let p = camera.world_to_screen(e.position());
                    let center = vec2(screen_width() / 2., screen_height() / 2.);
                    let d = (p - center).normalize_or_zero();
                    if p.x < 0. || p.y < 0. || p.x > screen_width() || p.y > screen_height() {
                        let q = (center + d * (screen_width().min(screen_height()) * 0.42)).clamp(
                            vec2(24., 24.),
                            vec2(screen_width() - 24., screen_height() - 24.),
                        );
                        let n = vec2(-d.y, d.x);
                        draw_triangle(q + d * 13., q - d * 9. + n * 8., q - d * 9. - n * 8., GOLD);
                    }
                }
            }
            let seconds = game.elapsed() as u32;
            let timer = format!(
                "Survived: {:02}:{:02} / {:02}:00",
                seconds / 60,
                seconds % 60,
                game.run_seconds() as u32 / 60
            );
            palouse_text(&timer, 20., 32., 24., WHITE, true);
            let count = format!(
                "Enemies: {}   Defeated: {}",
                game.enemies().len(),
                game.defeated()
            );
            draw_text(&count, 20.0, 56.0, 20.0, WHITE);
            let hp = format!("HP: {}/{}", game.player_health(), game.player_max_health());
            draw_text(&hp, 20.0, 80.0, 20.0, WHITE);
            let fraction =
                (game.player_health() as f32 / game.player_max_health() as f32).clamp(0.0, 1.0);
            let health_color = if fraction > 0.5 {
                LIME
            } else if fraction > 0.25 {
                YELLOW
            } else {
                RED
            };
            draw_rectangle(20.0, 88.0, 180.0, 12.0, DARKGRAY);
            draw_rectangle(20.0, 88.0, 180.0 * fraction, 12.0, health_color);
            draw_rectangle_lines(20.0, 88.0, 180.0, 12.0, 1.0, WHITE);
            let dropped_xp: u32 = game.experience_gems().iter().map(|gem| gem.value).sum();
            let (level, progress, required) = game.level_progress();
            let level_text = format!("Level: {}   XP: {}/{}", level, progress, required);
            draw_text(&level_text, 20.0, 124.0, 20.0, WHITE);
            let xp_fraction = progress as f32 / required as f32;
            draw_rectangle(20.0, 132.0, 180.0, 12.0, DARKGRAY);
            draw_rectangle(20.0, 132.0, 180.0 * xp_fraction, 12.0, SKYBLUE);
            draw_rectangle_lines(20.0, 132.0, 180.0, 12.0, 1.0, WHITE);
            let gems = format!(
                "Total XP: {}   On ground: {}",
                game.experience(),
                dropped_xp
            );
            draw_text(&gems, 20.0, 164.0, 20.0, WHITE);
            let weapons = format!(
                "LOADOUT  /  {}",
                game.palouse_loadout().summary().replacen(
                    "Slingshot",
                    if game.ranger() {
                        "Longbow"
                    } else {
                        "Slingshot"
                    },
                    1
                )
            );
            let scene = format!("{} | {}", world.stage().name(), palouse_lighting_name());
            palouse_text(&scene, 20., 236., 18., GOLD, true);
            if game.companion_kind() != crate::game::CompanionKind::None {
                let st = crate::game::CompanionStats::for_level(
                    game.companion_kind(),
                    game.companion_level(),
                );
                let label = format!(
                    "Ally: {}  Lv.{}  |  {} DMG",
                    game.companion_kind().name(),
                    game.companion_level(),
                    st.damage
                );
                palouse_text(&label, 20., 258., 17., GOLD, false);
            }
            draw_text(&weapons, 20.0, 188.0, 18.0, WHITE);
            let wave = if game.elapsed() >= game.run_seconds() {
                format!(
                    "FINAL CLEAR: {} enemies | {} bosses queued",
                    game.enemies().len(),
                    game.pending_bosses()
                )
            } else {
                format!("Wave: {}/{}", game.wave(), game.run_seconds() as u32 / 60)
            };
            let wave = format!(
                "{} | Wave enemies left: {}",
                wave,
                game.current_wave_alive()
            );
            draw_text(&wave, 20.0, 212.0, 20.0, WHITE);
            if game.bosses_alive() > 0 {
                let bosses = format!("BOSSES ACTIVE: {}", game.bosses_alive());
                centered(&bosses, 32.0, 26, RED);
                if let Some(boss) = game.enemies().iter().find(|e| e.kind().is_boss()) {
                    let w = screen_width().min(400.) * 0.82;
                    let x = (screen_width() - w) * 0.5;
                    draw_rectangle(x, 40., w, 9., DARKGRAY);
                    draw_rectangle(x, 40., w * boss.health().fraction(), 9., RED);
                    draw_rectangle_lines(x, 40., w, 9., 1., WHITE);
                }
                for (i, boss) in game
                    .enemies()
                    .iter()
                    .filter(|e| e.kind().is_boss())
                    .enumerate()
                {
                    let hp = boss.health().fraction();
                    let phase = if hp <= 0.25 {
                        4
                    } else if hp <= 0.5 {
                        3
                    } else if hp <= 0.75 {
                        2
                    } else {
                        1
                    };
                    let text = format!(
                        "{}  {}%  P{}",
                        boss.kind().name(),
                        (hp * 100.0).ceil() as u32,
                        phase
                    );
                    let width = measure_text(&text, None, 17, 1.0).width;
                    draw_text(
                        &text,
                        screen_width() - width - 16.0,
                        56.0 + i as f32 * 20.0,
                        17.0,
                        GOLD,
                    );
                }
            }
            if game.pending_upgrades() > 0 {
                let label = format!(
                    "[ TAB ]  ABILITY SHOP   +{} POINTS",
                    game.pending_upgrades()
                );
                let pulse = 0.75 + 0.25 * (get_time() as f32 * 3.).sin();
                let w = 330_f32.min(screen_width() - 20.);
                let x = (screen_width() - w) * 0.5;
                let y = screen_height() - 70.;
                draw_rectangle(x, y, w, 37., Color::new(0.12, 0.08, 0.09, 0.92));
                draw_rectangle_lines(x, y, w, 37., 2., Color::new(1., 0.75, 0.28, pulse));
                centered(&label, y + 25., 18, GOLD);
            }
            centered(
                "WASD / Arrows: Move   |   Tab: Ability Shop   |   Esc: Pause",
                screen_height() - 18.0,
                20,
                LIGHTGRAY,
            );
        }
        Screen::Paused => {
            centered("Paused", center_y - 10.0, 40, WHITE);
            let timer = format!("Survived: {:.1}s", game.elapsed());
            centered(&timer, center_y + 24.0, 22, WHITE);
            centered(
                "Esc: Resume   |   Enter: Main Menu",
                center_y + 55.0,
                20,
                LIGHTGRAY,
            );
        }
        Screen::UpgradeSelection => {
            palouse_upgrade_panel(game);
        }
        Screen::Victory => {
            if game.screen() == Screen::Victory {
                centered("VICTORY!", center_y - 70.0, 48, GOLD);
            } else {
                centered("Game Over", center_y - 70.0, 48, RED);
            }
            let timer = format!("Survived: {:.1}s", game.elapsed());
            centered(&timer, center_y - 20.0, 26, WHITE);
            let defeated = format!("Enemies defeated: {}", game.defeated());
            centered(&defeated, center_y + 15.0, 26, WHITE);
            if game.can_continue() {
                victory_button(victory_continue_rect(), "CONTINUE +5 MINUTES  [C]", GOLD);
            }
            victory_button(victory_menu_rect(), "BACK TO MENU  [ESC]", LIGHTGRAY);
            centered("Enter: Restart", center_y + 175., 18, LIGHTGRAY);
        }
    }
}

// Procedural campus-themed silhouettes; can be replaced with animated texture assets later.
fn draw_attack_warning(enemy: &dyn crate::game::enemy::Enemy, elapsed: f32) {
    if enemy.kind().is_boss() {
        return;
    }
    use crate::game::enemy_attacks::AttackCue;
    let Some(cue) = enemy.attack_cue() else {
        return;
    };
    let progress = enemy.warning_progress().clamp(0.0, 1.0);
    let pulse = (elapsed * 17.0).sin() * 0.5 + 0.5;
    let color = Color::new(1.0, 0.47, 0.12, 0.26 + pulse * 0.22 + progress * 0.20);
    let pos = enemy.position();
    let r = enemy.kind().radius().max(16.0);
    // A small local tell only. Never display the direction or destination of a dash.
    draw_ellipse(pos.x, pos.y + r * 0.70, r * 0.68, r * 0.16, 0.0, color);
    if let AttackCue::Ring { center, radius } = cue {
        // Preserve the actual area-of-effect warning, not a movement path.
        if progress > 0.45 {
            draw_circle_lines(center.x, center.y, radius, 1.5, color);
        }
    }
}

struct CampusSprite {
    base: Vec2,
    r: f32,
    facing: f32,
}
impl CampusSprite {
    fn p(&self, x: f32, y: f32) -> Vec2 {
        self.base + vec2(x * self.facing, y) * self.r
    }
    fn oval(&self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        let p = self.p(x, y);
        draw_ellipse(p.x, p.y, w * self.r, h * self.r, 0.0, c);
    }
    fn circle(&self, x: f32, y: f32, r: f32, c: Color) {
        let p = self.p(x, y);
        draw_circle(p.x, p.y, r * self.r, c);
    }
    fn line(&self, x: f32, y: f32, xx: f32, yy: f32, w: f32, c: Color) {
        let p = self.p(x, y);
        let q = self.p(xx, yy);
        draw_line(p.x, p.y, q.x, q.y, (w * self.r).max(1.0), c);
    }
    fn tri(&self, a: (f32, f32), b: (f32, f32), c: (f32, f32), color: Color) {
        draw_triangle(self.p(a.0, a.1), self.p(b.0, b.1), self.p(c.0, c.1), color);
    }
}

fn draw_campus_enemy(kind: EnemyKind, pos: Vec2, r: f32, visual: crate::game::enemy::EnemyVisual) {
    let r = r.max(16.0);
    use EnemyKind::*;
    let ink = Color::from_rgba(42, 34, 33, 255);
    let fur = Color::from_rgba(116, 76, 47, 255);
    let light_fur = Color::from_rgba(168, 115, 66, 255);
    let cream = Color::from_rgba(218, 190, 151, 255);
    let steel = Color::from_rgba(88, 101, 112, 255);
    let navy = Color::from_rgba(40, 61, 92, 255);
    let red = Color::from_rgba(167, 39, 50, 255);
    let phase = visual.stride;
    let gait = if visual.moving {
        phase.sin() * 0.25
    } else {
        0.0
    };
    let lift = visual.lift.clamp(0.0, 1.0) * r * 0.8;
    let facing = if visual.facing < 0.0 { -1.0 } else { 1.0 };
    // Contact shadow stays on the ground even during a pounce.
    draw_ellipse(
        pos.x,
        pos.y + r * 0.75,
        r * (0.94 - lift / r * 0.23),
        r * 0.27,
        0.0,
        Color::new(0.09, 0.10, 0.07, 0.33 - lift / r * 0.12),
    );
    if visual.moving && lift < r * 0.1 && phase.sin() > 0.30 {
        for i in 0..3 {
            let a = i as f32;
            draw_circle(
                pos.x - facing * r * (0.82 + a * 0.24),
                pos.y + r * (0.72 + a * 0.06),
                r * (0.10 + a * 0.035),
                Color::new(0.76, 0.66, 0.42, 0.15),
            );
        }
    }
    let s = CampusSprite {
        base: pos - vec2(0.0, lift),
        r,
        facing,
    };
    let animal_legs = |s: &CampusSprite, body: Color, long: bool| {
        let end = if long { 0.81 } else { 0.73 };
        for (x, step) in [(-0.62, -gait), (0.53, gait)] {
            s.line(x, 0.17, x + step, end - 0.1, 0.14, ink);
            s.oval(x + step, end, 0.15, 0.09, ink);
        }
        for (x, step) in [(-0.41, gait), (0.36, -gait)] {
            s.line(x, 0.10, x + step * 0.50, 0.49, 0.25, body);
            s.line(x + step * 0.50, 0.49, x + step, end - 0.07, 0.13, body);
            s.oval(x + step, end, 0.16, 0.10, ink);
        }
    };
    match kind {
        Moose | MooseBoss => {
            animal_legs(&s, fur, true);
            s.oval(-0.26, -0.07, 0.90, 0.50, ink);
            s.oval(-0.26, -0.10, 0.83, 0.43, fur);
            s.oval(-0.37, -0.23, 0.61, 0.20, light_fur);
            s.oval(0.35, -0.26, 0.47, 0.64, ink);
            s.oval(0.34, -0.29, 0.40, 0.57, fur);
            s.oval(0.77, -0.54, 0.50, 0.34, ink);
            s.oval(0.77, -0.55, 0.43, 0.28, light_fur);
            s.oval(1.06, -0.35, 0.26, 0.23, fur);
            s.oval(1.15, -0.37, 0.14, 0.08, ink);
            s.tri((0.45, -0.68), (0.13, -0.99), (0.67, -0.78), fur);
            for dx in [-0.12, 0.18] {
                s.line(0.55 + dx, -0.75, 0.36 + dx, -1.13, 0.10, cream);
                s.line(0.36 + dx, -1.13, 0.07 + dx, -1.41, 0.12, cream);
                s.line(0.36 + dx, -1.13, 0.54 + dx, -1.45, 0.09, cream);
                s.line(0.23 + dx, -1.24, -0.03 + dx, -1.21, 0.09, cream);
                s.line(0.54 + dx, -1.45, 0.70 + dx, -1.53, 0.07, cream);
            }
            s.circle(0.89, -0.62, 0.07, ink);
            s.circle(0.91, -0.64, 0.025, WHITE);
        }
        Bear | BearBoss => {
            let coat = if kind.is_boss() {
                Color::from_rgba(86, 61, 48, 255)
            } else {
                fur
            };
            animal_legs(&s, coat, false);
            s.oval(-0.29, -0.09, 0.87, 0.60, ink);
            s.oval(-0.29, -0.12, 0.80, 0.53, coat);
            s.oval(-0.36, -0.32, 0.56, 0.23, light_fur);
            s.circle(0.46, -0.62, 0.22, ink);
            s.circle(0.46, -0.62, 0.16, light_fur);
            s.circle(0.81, -0.61, 0.18, ink);
            s.oval(0.57, -0.25, 0.51, 0.48, ink);
            s.oval(0.57, -0.27, 0.44, 0.41, coat);
            s.oval(0.86, -0.09, 0.31, 0.23, cream);
            s.circle(1.04, -0.14, 0.13, ink);
            s.circle(0.78, -0.40, 0.065, ink);
            s.circle(0.80, -0.42, 0.025, WHITE);
            s.line(0.15, 0.18, 0.30 + gait, 0.68, 0.28, coat);
            for i in 0..3 {
                s.line(
                    0.18 + i as f32 * 0.10 + gait,
                    0.65,
                    0.22 + i as f32 * 0.10 + gait,
                    0.76,
                    0.04,
                    cream,
                );
            }
        }
        Husky | HuskyBoss => {
            // A bipedal costumed mascot, not a quadruped animal.
            let jersey = Color::from_rgba(92, 48, 140, 255);
            let gold = Color::from_rgba(231, 190, 72, 255);
            let step = gait * 1.6;
            for (x, d) in [(-0.27, step), (0.27, -step)] {
                s.line(x, 0.10, x + d, 0.65, 0.28, steel);
                s.oval(x + d + 0.09, 0.70, 0.23, 0.13, ink);
                s.oval(x + d + 0.09, 0.68, 0.18, 0.07, WHITE);
            }
            let claw_lunge = visual.lift > 0.015;
            if claw_lunge {
                for (x, y) in [(0.86, -0.48), (0.93, -0.04)] {
                    s.line(0.24, -0.35, x, y, 0.28, jersey);
                    s.oval(x, y, 0.22, 0.17, WHITE);
                    for k in 0..3 {
                        let yy = y - 0.13 + k as f32 * 0.12;
                        s.tri(
                            (x + 0.09, yy - 0.04),
                            (x + 0.44, yy - 0.08),
                            (x + 0.10, yy + 0.07),
                            cream,
                        );
                    }
                }
                // Local curved slash marks, only while the mascot is airborne; no destination lines.
                for k in 0..3 {
                    let y = -0.60 + k as f32 * 0.20;
                    s.tri(
                        (0.91, y),
                        (1.55, y + 0.12),
                        (1.13, y + 0.22),
                        Color::new(1.0, 0.88, 0.68, 0.72),
                    );
                }
            } else {
                s.line(-0.42, -0.33, -0.63 - step, 0.02, 0.26, jersey);
                s.circle(-0.63 - step, 0.02, 0.15, WHITE);
                s.line(0.42, -0.33, 0.63 + step, 0.02, 0.26, jersey);
                s.circle(0.63 + step, 0.02, 0.15, WHITE);
            }
            s.oval(0.0, -0.19, 0.52, 0.55, ink);
            s.oval(0.0, -0.20, 0.46, 0.49, jersey);
            s.line(-0.40, 0.12, 0.40, 0.12, 0.08, gold);
            let badge = s.p(0.0, -0.17);
            draw_text("W", badge.x - r * 0.20, badge.y + r * 0.13, r * 0.48, gold);
            s.tri((-0.37, -0.98), (-0.45, -1.55), (-0.05, -1.12), ink);
            s.tri((0.12, -1.12), (0.48, -1.55), (0.49, -0.93), ink);
            s.tri((-0.32, -1.06), (-0.40, -1.36), (-0.13, -1.13), cream);
            s.tri((0.23, -1.12), (0.42, -1.35), (0.41, -1.04), cream);
            s.oval(0.0, -0.91, 0.55, 0.49, ink);
            s.oval(0.0, -0.91, 0.49, 0.43, steel);
            s.oval(-0.19, -0.80, 0.23, 0.25, WHITE);
            s.oval(0.22, -0.80, 0.24, 0.25, WHITE);
            s.oval(0.15, -0.70, 0.29, 0.16, WHITE);
            s.circle(0.32, -0.72, 0.105, ink);
            s.circle(-0.16, -0.91, 0.085, SKYBLUE);
            s.circle(0.19, -0.91, 0.085, SKYBLUE);
            s.circle(-0.13, -0.91, 0.043, ink);
            s.circle(0.22, -0.91, 0.043, ink);
            s.line(-0.10, -0.65, 0.15, -0.61, 0.045, ink);
            if kind.is_boss() {
                s.oval(0.0, -1.36, 0.34, 0.10, gold);
            }
        }
        Squirrel => {
            s.oval(-0.70, -0.42, 0.46, 0.78, ink);
            s.oval(-0.72, -0.43, 0.40, 0.70, light_fur);
            s.oval(-0.77, -0.55, 0.25, 0.45, fur);
            animal_legs(&s, fur, false);
            s.oval(-0.06, 0.02, 0.64, 0.45, ink);
            s.oval(-0.06, 0.0, 0.58, 0.40, light_fur);
            s.oval(0.16, 0.17, 0.36, 0.25, cream);
            s.circle(0.52, -0.49, 0.20, fur);
            s.circle(0.52, -0.49, 0.12, cream);
            s.oval(0.55, -0.22, 0.42, 0.34, ink);
            s.oval(0.55, -0.24, 0.36, 0.29, light_fur);
            s.circle(0.72, -0.29, 0.08, ink);
            s.circle(0.74, -0.31, 0.025, WHITE);
            s.circle(0.90, -0.14, 0.07, ink);
        }
        WsuPolice | FratGuy | Police | ScooterRider | PoliceBoss | ScooterBoss => {
            let scooter = matches!(kind, ScooterRider | ScooterBoss);
            let shirt = if scooter { red } else { navy };
            if scooter {
                for x in [-0.73, 0.78] {
                    s.circle(x, 0.65, 0.22, ink);
                    s.circle(x, 0.65, 0.11, steel);
                    for k in 0..3 {
                        let a = phase * 3. + k as f32 * 2.094;
                        s.line(
                            x,
                            0.65,
                            x + a.cos() * 0.18,
                            0.65 + a.sin() * 0.18,
                            0.025,
                            cream,
                        );
                    }
                }
                s.line(-0.72, 0.53, 0.77, 0.53, 0.13, steel);
                s.line(0.71, 0.55, 0.57, -0.40, 0.09, ink);
                s.line(0.40, -0.40, 0.84, -0.40, 0.11, steel);
            }
            let step = if scooter { 0.0 } else { gait };
            for (x, d) in [(-0.28, step), (0.27, -step)] {
                s.line(x, 0.17, x + d, 0.63, 0.25, navy);
                s.oval(x + d + 0.08, 0.69, 0.20, 0.11, ink);
            }
            s.oval(0.0, -0.15, 0.54, 0.57, ink);
            s.oval(0.0, -0.17, 0.47, 0.49, shirt);
            s.line(-0.35, -0.28, -0.43 + step, 0.16, 0.20, shirt);
            s.line(
                0.34,
                -0.28,
                if scooter { 0.62 } else { 0.42 - step },
                if scooter { -0.39 } else { 0.17 },
                0.20,
                shirt,
            );
            s.circle(0.0, -0.75, 0.37, ink);
            s.circle(0.02, -0.74, 0.31, cream);
            s.circle(0.17, -0.73, 0.045, ink);
            s.oval(0.0, -0.93, 0.37, 0.18, if scooter { steel } else { navy });
            s.line(-0.31, -0.84, 0.42, -0.84, 0.11, ink);
            if !scooter {
                s.circle(0.22, -0.13, 0.10, GOLD);
                s.line(-0.40, 0.18, 0.40, 0.18, 0.09, ink);
            }
        }
        Coyote | WildBoar => {
            let coat = if kind == Coyote {
                stage_color(174, 139, 91)
            } else {
                stage_color(104, 75, 60)
            };
            animal_legs(&s, coat, false);
            s.oval(-0.20, 0.0, 0.84, 0.45, ink);
            s.oval(-0.20, -0.04, 0.78, 0.40, coat);
            s.oval(0.60, -0.27, 0.48, 0.36, coat);
            s.oval(
                0.96,
                -0.12,
                0.32,
                0.19,
                if kind == Coyote { cream } else { PINK },
            );
            s.tri((0.32, -0.52), (0.25, -1.04), (0.62, -0.56), coat);
            s.tri((0.60, -0.55), (0.79, -0.96), (0.89, -0.47), coat);
            s.circle(0.72, -0.34, 0.07, ink);
            s.circle(1.12, -0.13, 0.085, ink);
            s.line(-0.83, -0.04, -1.26, -0.3, 0.18, coat);
            if kind == WildBoar {
                s.tri((0.96, 0.06), (1.16, -0.09), (1.10, 0.16), cream);
            }
        }
        Raven | StreetPigeon => {
            let coat = if kind == Raven {
                stage_color(38, 43, 53)
            } else {
                stage_color(107, 121, 132)
            };
            let flap = (phase * 1.8).sin() * 0.45;
            s.tri((-0.18, -0.15), (-1.15, -0.75 - flap), (-0.55, 0.35), coat);
            s.tri((0.15, -0.12), (0.58, -0.83 + flap), (0.65, 0.25), coat);
            s.oval(0.0, -0.14, 0.56, 0.34, ink);
            s.oval(0.0, -0.16, 0.50, 0.28, coat);
            s.circle(0.50, -0.28, 0.26, coat);
            s.tri((0.64, -0.31), (1.0, -0.23), (0.65, -0.12), GOLD);
            s.circle(0.55, -0.34, 0.055, RED);
        }
        Tumbleweed => {
            s.circle(0.0, 0.0, 0.82, stage_color(155, 118, 63));
            for i in 0..15 {
                let a = i as f32 * 0.419 + phase;
                let b = a + 2.1;
                s.line(
                    a.cos() * 0.88,
                    a.sin() * 0.88,
                    b.cos() * 0.67,
                    b.sin() * 0.67,
                    0.075,
                    cream,
                );
            }
            s.circle(0.16, -0.18, 0.10, ink);
            s.circle(0.45, -0.18, 0.10, ink);
        }
        Scarecrow | RivalMascot | MascotBoss => {
            let coat = if kind == Scarecrow {
                stage_color(146, 108, 52)
            } else {
                stage_color(121, 38, 49)
            };
            s.line(0.0, 0.18, -0.32 + gait, 0.78, 0.24, ink);
            s.line(0.0, 0.18, 0.32 - gait, 0.78, 0.24, ink);
            s.oval(0.0, -0.15, 0.55, 0.57, ink);
            s.oval(0.0, -0.15, 0.47, 0.49, coat);
            s.line(-0.38, -0.3, -0.93, -0.19 - gait, 0.20, coat);
            s.line(0.38, -0.3, 0.93, -0.19 + gait, 0.20, coat);
            s.circle(0.0, -0.77, 0.36, cream);
            s.circle(-0.12, -0.79, 0.07, ink);
            s.circle(0.15, -0.79, 0.07, ink);
            s.line(-0.18, -0.62, 0.18, -0.62, 0.06, ink);
            s.oval(0.0, -1.0, 0.55, 0.12, ink);
            s.oval(0.0, -1.10, 0.30, 0.18, coat);
            if kind == Scarecrow {
                for x in [-0.85, 0.85] {
                    s.line(x, -0.26, x * 1.26, -0.36, 0.09, GOLD);
                }
            }
        }
        RunawayCart | CartBoss | HarvestReaper => {
            let machine = kind == HarvestReaper;
            for x in [-0.66, 0.64] {
                s.circle(x, 0.57, 0.29, ink);
                s.circle(x, 0.57, 0.13, steel);
            }
            s.oval(-0.07, -0.14, 0.92, 0.56, ink);
            s.oval(-0.07, -0.17, 0.84, 0.48, if machine { GOLD } else { steel });
            for i in 0..5 {
                let x = -0.61 + i as f32 * 0.28;
                s.line(x, -0.43, x, 0.25, 0.06, ink);
            }
            s.oval(0.63, -0.43, 0.26, 0.21, RED);
            if machine {
                s.line(0.82, -0.28, 1.13, 0.48, 0.18, steel);
                for i in 0..6 {
                    s.line(
                        1.02,
                        -0.26 + i as f32 * 0.14,
                        1.35,
                        -0.28 + i as f32 * 0.14,
                        0.08,
                        cream,
                    );
                }
            } else {
                s.line(-0.81, -0.31, -1.04, -0.67, 0.10, ink);
            }
        }
        BeerCan | KegKing => {
            let wobble = if visual.moving {
                phase.sin() * 0.08
            } else {
                0.0
            };
            let can = if kind.is_boss() { red } else { GOLD };
            let top = s.p(wobble, -0.79);
            let bottom = s.p(-wobble, 0.67);
            draw_line(top.x, top.y, bottom.x, bottom.y, r * 1.30, ink);
            draw_line(top.x, top.y, bottom.x, bottom.y, r * 1.13, can);
            s.oval(wobble, -0.79, 0.61, 0.19, ink);
            s.oval(wobble, -0.82, 0.55, 0.14, LIGHTGRAY);
            s.oval(wobble, -0.82, 0.18, 0.065, steel);
            s.oval(-wobble, 0.67, 0.58, 0.14, steel);
            s.oval(0.0, 0.02, 0.56, 0.38, cream);
            s.line(
                -0.36,
                -0.28,
                -0.36,
                0.36,
                0.08,
                Color::new(1.0, 1.0, 1.0, 0.42),
            );
            s.line(-0.23, -0.06, -0.03, 0.02, 0.09, ink);
            s.line(0.23, -0.06, 0.03, 0.02, 0.09, ink);
            s.oval(0.0, 0.19, 0.17, 0.07, ink);
            if kind.is_boss() {
                for x in [-0.40, 0.0, 0.40] {
                    s.tri((x - 0.13, -0.9), (x, -1.2), (x + 0.13, -0.9), GOLD);
                }
            }
        }
    }
    if kind.is_boss() {
        draw_ellipse(
            pos.x,
            pos.y + r * 0.79,
            r * 1.07,
            r * 0.34,
            0.0,
            Color::new(0.92, 0.53, 0.12, 0.23),
        );
    }
}

fn fx_line(a: Vec2, b: Vec2, width: f32, color: Color) {
    draw_line(a.x, a.y, b.x, b.y, width, color);
}

fn fx_dir(angle: f32) -> Vec2 {
    vec2(angle.cos(), angle.sin())
}

fn fx_normal(v: Vec2) -> Vec2 {
    vec2(-v.y, v.x)
}

fn fx_segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let v = b - a;
    let t = ((p - a).dot(v) / v.length_squared().max(0.001)).clamp(0.0, 1.0);
    p.distance(a + v * t)
}

fn fx_field_gold(world: &WorldMap, p: Vec2) -> bool {
    crate::game::stage::wheat(world.stage(), p)
}

fn draw_reactive_grass(game: &Game, world: &WorldMap, view: Rect) {
    if world.stage() != crate::game::stage::Stage::Fields {
        return;
    }
    let size = world.size();
    let scenery = world.obstacles();
    let spacing = 25.0;
    let start_x = ((view.x.max(0.0) / spacing).floor() as i32).max(0);
    let start_y = ((view.y.max(0.0) / spacing).floor() as i32).max(0);
    let end_x = (((view.x + view.w).min(size.x) / spacing).ceil() as i32).max(start_x);
    let end_y = (((view.y + view.h).min(size.y) / spacing).ceil() as i32).max(start_y);
    let slash = game.arsenal().scythe_effect();
    let thrust: Vec<_> = game.arsenal().pitchfork_effects().collect();
    let returning = game.arsenal().boomerang_effect();
    let clock = game.elapsed();
    for iy in start_y..end_y {
        for ix in start_x..end_x {
            let seed = (ix as u32).wrapping_mul(374761393) ^ (iy as u32).wrapping_mul(668265263);
            let seed = seed.wrapping_mul(1274126177);
            let p = vec2(
                ix as f32 * spacing + 4.0 + (seed % 17) as f32,
                iy as f32 * spacing + 4.0 + ((seed >> 9) % 17) as f32,
            );
            if p.x >= size.x || p.y >= size.y || !crate::game::stage::field_grass(p) {
                continue;
            }
            if scenery.iter().any(|o| {
                p.x >= o.bounds.x - 3.0
                    && p.x <= o.bounds.x + o.bounds.w + 3.0
                    && p.y >= o.bounds.y - 3.0
                    && p.y <= o.bounds.y + o.bounds.h + 3.0
            }) {
                continue;
            }
            let mut bend = vec2((clock * 1.7 + p.x * 0.04 + p.y * 0.03).sin() * 1.2, 0.0);
            if let Some((center, t)) = slash {
                let d = p - center;
                let wave = 15.0 + 85.0 * t;
                let force = (1.0 - (d.length() - wave).abs() / 27.0).max(0.0) * (1.0 - t);
                bend += (d.normalize_or_zero() + fx_normal(d.normalize_or_zero()) * 0.65)
                    * 13.0
                    * force;
            }
            for &(from, to, t) in &thrust {
                let force = (1.0 - fx_segment_distance(p, from, to) / 26.0).max(0.0) * (1.0 - t);
                bend += (to - from).normalize_or_zero() * 10.0 * force;
            }
            if let Some((pos, dir, trail)) = returning {
                let force = (1.0 - fx_segment_distance(p, pos - dir * trail, pos) / 25.0).max(0.0);
                bend += (dir + fx_normal(dir) * 0.4) * 8.0 * force;
            }
            bend = bend.clamp_length_max(14.0);
            let h = 4.5 + ((seed >> 16) % 5) as f32;
            let gold = fx_field_gold(world, p);
            let dark = if gold {
                Color::new(0.34, 0.26, 0.08, 0.48)
            } else {
                Color::new(0.10, 0.24, 0.08, 0.43)
            };
            let light = if gold {
                Color::new(0.95, 0.80, 0.37, 0.65)
            } else {
                Color::new(0.65, 0.77, 0.31, 0.58)
            };
            for side in [-1.0f32, 1.0] {
                let base = p + vec2(side * 1.7, 0.0);
                let tip = base + vec2(side * 3.0, -h) + bend;
                fx_line(base, tip, 1.3, dark);
                fx_line(base.lerp(tip, 0.48), tip, 0.9, light);
                if gold {
                    draw_ellipse(tip.x, tip.y, 1.25, 2.2, side * 18.0, light);
                }
            }
        }
    }
}

fn draw_weapon_ground(game: &Game) {
    let a = game.arsenal();
    if let Some((center, t)) = a.scythe_effect() {
        let r = 15.0 + 78.0 * t;
        let alpha = (1.0 - t) * 0.27;
        draw_circle_lines(
            center.x,
            center.y,
            r,
            2.2,
            Color::new(0.93, 0.88, 0.61, alpha),
        );
        for i in 0..14 {
            let angle = i as f32 * std::f32::consts::TAU / 14.0 + t * 0.4;
            let d = fx_dir(angle);
            let p = center + d * r;
            fx_line(
                p - d * 6.0,
                p + fx_normal(d) * 7.0,
                1.5,
                Color::new(0.98, 0.85, 0.46, alpha),
            );
        }
    }
    for (from, to, t) in a.pitchfork_effects() {
        let dir = (to - from).try_normalize().unwrap_or(Vec2::X);
        let n = fx_normal(dir);
        let tip = to;
        for side in [-1.0f32, 1.0] {
            fx_line(
                from + n * side * 8.0,
                tip + n * side * 4.0,
                1.8,
                Color::new(0.91, 0.80, 0.53, (1.0 - t) * 0.32),
            );
        }
        for i in 0..5 {
            let p = tip + dir * (i as f32 * 3.0 * t) + n * ((i as f32 - 2.0) * 4.0 * t);
            draw_circle(
                p.x,
                p.y,
                1.0 + (1.0 - t) * 1.5,
                Color::new(0.78, 0.63, 0.36, (1.0 - t) * 0.45),
            );
        }
    }
    if let Some((pos, dir, trail)) = a.boomerang_effect() {
        for i in 0..5 {
            let k = i as f32 / 5.0;
            let p = pos - dir * (trail * k);
            draw_ellipse(
                p.x,
                p.y + 6.0,
                5.0 * (1.0 - k) + 1.0,
                2.0,
                0.0,
                Color::new(0.12, 0.14, 0.06, 0.13 * (1.0 - k)),
            );
        }
    }
}

fn draw_glowing_gem(gem: &crate::game::enemy::ExperienceGem, time: f32) {
    let base = gem.position;
    let phase = base.x * 0.071 + base.y * 0.039;
    let pulse = (time * 5.0 + phase).sin() * 0.5 + 0.5;
    let opacity = if gem.remaining < 5.0 {
        (gem.remaining / 5.0).clamp(0.0, 1.0) * (0.50 + 0.50 * pulse)
    } else {
        1.0
    };
    let lift = 4.0 + 2.4 * (time * 4.6 + phase).sin();
    let pos = base - vec2(0.0, lift);
    let radius = crate::game::enemy::ExperienceGem::RADIUS
        * if gem.value >= 25 {
            1.35
        } else if gem.value > 1 {
            1.1
        } else {
            1.0
        };
    let (r, g, b): (f32, f32, f32) = if gem.value >= 25 {
        (1.0, 0.24, 0.24)
    } else if gem.value > 1 {
        (0.27, 1.0, 0.38)
    } else {
        (0.20, 0.62, 1.0)
    };
    draw_ellipse(
        base.x,
        base.y + 2.0,
        radius * 0.95,
        radius * 0.35,
        0.0,
        Color::new(0.07, 0.09, 0.08, 0.35 * opacity),
    );
    for i in (1..=3).rev() {
        let glow = radius + (i as f32) * 2.8 + pulse * 1.6;
        draw_circle(pos.x, pos.y, glow, Color::new(r, g, b, 0.055 * opacity));
    }
    let top = pos - vec2(0.0, radius * 1.15);
    let left = pos - vec2(radius * 0.80, 0.0);
    let right = pos + vec2(radius * 0.80, 0.0);
    let bottom = pos + vec2(0.0, radius * 1.15);
    draw_triangle(
        top,
        left,
        pos,
        Color::new(
            (r + 0.35).min(1.0),
            (g + 0.35).min(1.0),
            (b + 0.35).min(1.0),
            opacity,
        ),
    );
    draw_triangle(top, pos, right, Color::new(r, g, b, opacity));
    draw_triangle(
        left,
        bottom,
        pos,
        Color::new(r * 0.72, g * 0.72, b * 0.82, opacity),
    );
    draw_triangle(
        pos,
        bottom,
        right,
        Color::new(r * 0.47, g * 0.55, b * 0.70, opacity),
    );
    fx_line(top, left, 0.9, Color::new(0.93, 0.98, 1.0, 0.8 * opacity));
    fx_line(top, right, 0.9, Color::new(0.93, 0.98, 1.0, 0.55 * opacity));
    if pulse > 0.79 {
        let s = pos + vec2(radius * 0.68, -radius * 0.65);
        fx_line(
            s - Vec2::X * 2.0,
            s + Vec2::X * 2.0,
            1.0,
            Color::new(1.0, 1.0, 1.0, opacity),
        );
        fx_line(
            s - Vec2::Y * 2.0,
            s + Vec2::Y * 2.0,
            1.0,
            Color::new(1.0, 1.0, 1.0, opacity),
        );
    }
}

fn draw_scythe(_game: &Game, center: Vec2, t: f32) {
    let angle = -std::f32::consts::FRAC_PI_2 + t * std::f32::consts::TAU;
    let dir = fx_dir(angle);
    let side = fx_normal(dir);
    // Tapered crescent trails around the original damage radius.
    for layer in 0..2 {
        let width = if layer == 0 { 13.0 } else { 4.0 };
        for i in 0..20 {
            let k = i as f32 / 20.0;
            let a = angle - 2.5 * k;
            let b = angle - 2.5 * (k + 0.05);
            let radius = 82.0 + layer as f32 * 6.0;
            let x = center + fx_dir(a) * radius;
            let y = center + fx_dir(b) * radius;
            let alpha = (1.0 - k) * (1.0 - t * 0.72);
            let color = if layer == 0 {
                Color::new(0.73, 0.91, 0.76, alpha * 0.48)
            } else {
                Color::new(0.97, 1.0, 0.89, alpha * 0.92)
            };
            fx_line(x, y, width * (1.0 - k).max(0.15), color);
        }
    }
    let grip = center + dir * 8.0;
    let heel = grip - dir * 7.0;
    let head = grip + dir * 57.0;
    fx_line(
        heel + vec2(1.0, 2.0),
        head + vec2(1.0, 2.0),
        5.0,
        Color::new(0.09, 0.08, 0.04, 0.38),
    );
    fx_line(heel, head, 4.2, Color::from_rgba(86, 55, 29, 255));
    fx_line(
        heel - side,
        head - side,
        1.4,
        Color::from_rgba(206, 156, 82, 255),
    );
    fx_line(
        head - dir * 8.0,
        head + dir * 2.0,
        6.0,
        Color::from_rgba(101, 108, 109, 255),
    );
    let mut outer = head;
    let mut inner = head - dir * 6.0;
    for i in 1..=13 {
        let k = i as f32 / 13.0;
        let o =
            head + dir * (8.0 * (std::f32::consts::PI * k).sin() - 10.0 * k) + side * (29.0 * k);
        let n = o - dir * (8.0 * (1.0 - k));
        draw_triangle(outer, o, n, Color::from_rgba(186, 207, 209, 255));
        draw_triangle(outer, n, inner, Color::from_rgba(106, 135, 140, 255));
        fx_line(outer, o, 1.3, Color::from_rgba(244, 252, 249, 255));
        outer = o;
        inner = n;
    }
}

fn draw_pitchfork(from: Vec2, to: Vec2, t: f32) {
    let dir = (to - from).try_normalize().unwrap_or(Vec2::X);
    let side = fx_normal(dir);
    let fade = (1.0 - t).clamp(0.0, 1.0).max(0.3);
    for i in 0..7 {
        let k = i as f32 / 7.0;
        let a = to - dir * (42.0 * k);
        let b = to - dir * (42.0 * (k + 0.14));
        fx_line(
            a,
            b,
            4.5 * (1.0 - k),
            Color::new(1.0, 0.86, 0.52, 0.45 * (1.0 - k) * fade),
        );
    }
    let head = to - dir * 12.0;
    let heel = to - dir * 49.0;
    let tip = to;
    let metal = stage_color(183, 200, 203);
    draw_ellipse(
        to.x,
        to.y + 8.0,
        21.0,
        3.5,
        0.0,
        Color::new(0.08, 0.10, 0.08, 0.24),
    );
    fx_line(heel, head, 4.6, stage_color(92, 56, 30));
    fx_line(heel - side, head - side, 1.2, stage_color(218, 162, 91));
    fx_line(head - side * 8.0, head + side * 8.0, 3.4, metal);
    for i in [-1.0f32, 0.0, 1.0] {
        let a = head + side * i * 8.0;
        let b = tip + side * i * 8.0;
        fx_line(a, b - dir * 3.0, 2.6, metal);
        draw_triangle(
            b,
            b - dir * 5.0 + side * 1.8,
            b - dir * 5.0 - side * 1.8,
            WHITE,
        );
    }
}

fn draw_boomerang(pos: Vec2, dir: Vec2, trail: f32, time: f32) {
    let n = fx_normal(dir);
    for i in 0..8 {
        let k = i as f32 / 8.0;
        let a = pos - dir * (trail * k) + n * (k * 3.0);
        let b = pos - dir * (trail * (k + 0.125)) + n * ((k + 0.125) * 3.0);
        fx_line(
            a,
            b,
            4.0 * (1.0 - k).max(0.15),
            Color::new(1.0, 0.81, 0.39, 0.50 * (1.0 - k)),
        );
    }
    let angle = time * 19.0;
    let p = pos - vec2(0.0, 6.0);
    let f = fx_dir(angle);
    let s = fx_normal(f);
    let bend = p - f * 3.0;
    let a = p + f * 6.0 + s * 10.0;
    let b = p + f * 6.0 - s * 10.0;
    let inner = p + f * 3.0;
    draw_triangle(bend, a, inner, Color::from_rgba(162, 91, 34, 255));
    draw_triangle(bend, inner, b, Color::from_rgba(125, 61, 26, 255));
    fx_line(bend, a, 3.0, Color::from_rgba(201, 136, 65, 255));
    fx_line(bend, b, 3.0, Color::from_rgba(201, 136, 65, 255));
    fx_line(
        a.lerp(bend, 0.28),
        a,
        2.8,
        Color::from_rgba(241, 211, 140, 255),
    );
    fx_line(
        b.lerp(bend, 0.28),
        b,
        2.8,
        Color::from_rgba(241, 211, 140, 255),
    );
}

fn centered(text: &str, y: f32, size: u16, color: Color) {
    PALOUSE_FONTS.with(|f| {
        let f = f.borrow();
        let font = if size >= 28 {
            f.0.as_ref()
        } else {
            f.1.as_ref()
        };
        let width = macroquad::text::measure_text(text, font, size, 1.).width;
        draw_text_ex(
            text,
            (screen_width() - width) * 0.5,
            y,
            TextParams {
                font,
                font_size: size,
                color,
                ..Default::default()
            },
        );
    });
}

fn draw_campus_hostile_projectile(shot: &crate::game::enemy_attacks::HostileShot, time: f32) {
    use crate::game::enemy_attacks::ShotKind::*;
    let p = shot.position;
    let d = shot.heading();
    let n = vec2(-d.y, d.x);
    let at = |x: f32, y: f32| p + d * x + n * y;
    let line = |a: Vec2, b: Vec2, w: f32, c: Color| draw_line(a.x, a.y, b.x, b.y, w, c);
    let dot = |a: Vec2, r: f32, c: Color| draw_circle(a.x, a.y, r, c);
    let color = |r: u8, g: u8, b: u8| Color::from_rgba(r, g, b, 255);
    line(
        at(-23.0, 0.0),
        at(-8.0, 0.0),
        2.1,
        Color::new(1.0, 0.72, 0.25, 0.35),
    );
    match shot.kind {
        Acorn => {
            line(at(-2.5, 0.0), at(4.5, 0.0), 8.5, color(143, 84, 38));
            draw_triangle(
                at(8.0, 0.0),
                at(3.0, 4.0),
                at(3.0, -4.0),
                color(143, 84, 38),
            );
            line(at(-5.0, -4.0), at(-5.0, 4.0), 4.0, color(76, 48, 27));
            line(at(-7.0, 0.0), at(-10.0, -2.0), 2.0, color(91, 62, 32));
            line(at(-1.0, -2.0), at(3.0, -2.0), 1.5, color(225, 169, 86));
        }
        Wheat => {
            line(at(-17.0, 0.0), at(10.0, 0.0), 2.0, color(173, 113, 38));
            for i in 0..4 {
                let x = i as f32 * 3.4 - 4.0;
                for sign in [-1.0, 1.0] {
                    line(at(x - 3.0, sign * 4.6), at(x + 2.0, 0.0), 3.4, GOLD);
                }
            }
        }
        BappleCan => {
            let angle = time * 12.0 + p.x * 0.012;
            let u = vec2(angle.cos(), angle.sin());
            let v = vec2(-u.y, u.x);
            let a = p - u * 8.0;
            let b = p + u * 8.0;
            draw_triangle(a + v * 6.0, a - v * 6.0, b + v * 6.0, color(178, 31, 45));
            draw_triangle(b + v * 6.0, b - v * 6.0, a - v * 6.0, color(178, 31, 45));
            line(a - v * 6.0, a + v * 6.0, 3.0, LIGHTGRAY);
            line(b - v * 6.0, b + v * 6.0, 3.0, LIGHTGRAY);
            line(
                p - u * 3.7 + v * 1.5,
                p + u * 3.7 + v * 1.5,
                2.4,
                color(251, 223, 175),
            );
            dot(p - v * 2.8, 2.1, color(237, 180, 59));
        }
        Foam => {
            line(at(-15.0, 0.0), at(0.0, 0.0), 5.0, color(209, 142, 40));
            for (x, y, r) in [
                (-3.0, -3.0, 4.5),
                (2.8, -1.0, 4.0),
                (0.0, 3.0, 4.5),
                (4.0, 3.0, 2.7),
            ] {
                dot(at(x, y), r, color(255, 243, 205));
            }
            dot(at(2.0, -3.0), 1.4, WHITE);
        }
        MascotBall => {
            dot(p, 7.5, color(28, 28, 25));
            dot(p, 5.9, color(199, 153, 32));
            let a = time * 12.0;
            let q = vec2(a.cos(), a.sin());
            let v = vec2(-q.y, q.x);
            line(p - q * 5.0, p + q * 5.0, 2.2, BLACK);
            line(p - v * 4.5, p + v * 4.5, 2.2, BLACK);
        }
        CartWheel => {
            dot(p, 8.0, color(36, 38, 41));
            dot(p, 4.8, color(160, 172, 178));
            let a = time * 16.0;
            let q = vec2(a.cos(), a.sin());
            let v = vec2(-q.y, q.x);
            line(p - q * 4.0, p + q * 4.0, 1.8, DARKGRAY);
            line(p - v * 4.0, p + v * 4.0, 1.8, DARKGRAY);
        }
        PoliceRound => {
            line(
                at(-25.0, 0.0),
                at(-6.0, 0.0),
                2.6,
                Color::new(1.0, 0.62, 0.15, 0.68),
            );
            line(at(-4.0, 0.0), at(3.0, 0.0), 5.0, color(224, 172, 64));
            draw_triangle(
                at(8.0, 0.0),
                at(2.0, -2.5),
                at(2.0, 2.5),
                color(230, 224, 198),
            );
            line(at(-4.0, -1.0), at(2.0, -1.0), 1.2, WHITE);
        }
    }
}

fn draw_campus_police_weapon(enemy: &dyn crate::game::enemy::Enemy, player: Vec2) {
    use crate::game::enemy::EnemyKind;
    if enemy.kind() != EnemyKind::WsuPolice {
        return;
    }
    let p = enemy.position();
    let r = enemy.kind().radius() * 1.25;
    let d = (player - p).try_normalize().unwrap_or(Vec2::X);
    let n = vec2(-d.y, d.x);
    let hand = p + vec2(0.0, -r * 0.25) + d * r * 0.65;
    let muzzle = hand + d * r * 0.8;
    draw_line(hand.x, hand.y, muzzle.x, muzzle.y, r * 0.22, DARKGRAY);
    draw_line(
        hand.x,
        hand.y,
        (hand + n * r * 0.3).x,
        (hand + n * r * 0.3).y,
        r * 0.19,
        BLACK,
    );
    draw_line(
        (hand - n * r * 0.06).x,
        (hand - n * r * 0.06).y,
        (muzzle - n * r * 0.06).x,
        (muzzle - n * r * 0.06).y,
        r * 0.05,
        LIGHTGRAY,
    );
}

fn draw_motion_hostile_projectile(shot: &crate::game::enemy_attacks::HostileShot, time: f32) {
    use crate::game::enemy_attacks::ShotKind::*;
    let p = shot.position;
    let d = shot.heading();
    let n = vec2(-d.y, d.x);
    let at = |x: f32, y: f32| p + d * x + n * y;
    let line = |a: Vec2, b: Vec2, w: f32, c: Color| draw_line(a.x, a.y, b.x, b.y, w, c);
    let dot = |a: Vec2, r: f32, c: Color| draw_circle(a.x, a.y, r, c);
    let color = |r: u8, g: u8, b: u8| Color::from_rgba(r, g, b, 255);
    line(
        at(-23.0, 0.0),
        at(-8.0, 0.0),
        2.1,
        Color::new(1.0, 0.72, 0.25, 0.35),
    );
    match shot.kind {
        Acorn => {
            line(at(-2.5, 0.0), at(4.5, 0.0), 8.5, color(143, 84, 38));
            draw_triangle(
                at(8.0, 0.0),
                at(3.0, 4.0),
                at(3.0, -4.0),
                color(143, 84, 38),
            );
            line(at(-5.0, -4.0), at(-5.0, 4.0), 4.0, color(76, 48, 27));
            line(at(-7.0, 0.0), at(-10.0, -2.0), 2.0, color(91, 62, 32));
            line(at(-1.0, -2.0), at(3.0, -2.0), 1.5, color(225, 169, 86));
        }
        Wheat => {
            line(at(-17.0, 0.0), at(10.0, 0.0), 2.0, color(173, 113, 38));
            for i in 0..4 {
                let x = i as f32 * 3.4 - 4.0;
                for sign in [-1.0, 1.0] {
                    line(at(x - 3.0, sign * 4.6), at(x + 2.0, 0.0), 3.4, GOLD);
                }
            }
        }
        BappleCan => {
            let angle = time * 12.0 + p.x * 0.012;
            let u = vec2(angle.cos(), angle.sin());
            let v = vec2(-u.y, u.x);
            let a = p - u * 8.0;
            let b = p + u * 8.0;
            draw_triangle(a + v * 6.0, a - v * 6.0, b + v * 6.0, color(178, 31, 45));
            draw_triangle(b + v * 6.0, b - v * 6.0, a - v * 6.0, color(178, 31, 45));
            line(a - v * 6.0, a + v * 6.0, 3.0, LIGHTGRAY);
            line(b - v * 6.0, b + v * 6.0, 3.0, LIGHTGRAY);
            line(
                p - u * 3.7 + v * 1.5,
                p + u * 3.7 + v * 1.5,
                2.4,
                color(251, 223, 175),
            );
            dot(p - v * 2.8, 2.1, color(237, 180, 59));
        }
        Foam => {
            line(at(-15.0, 0.0), at(0.0, 0.0), 5.0, color(209, 142, 40));
            for (x, y, r) in [
                (-3.0, -3.0, 4.5),
                (2.8, -1.0, 4.0),
                (0.0, 3.0, 4.5),
                (4.0, 3.0, 2.7),
            ] {
                dot(at(x, y), r, color(255, 243, 205));
            }
            dot(at(2.0, -3.0), 1.4, WHITE);
        }
        MascotBall => {
            dot(p, 7.5, color(28, 28, 25));
            dot(p, 5.9, color(199, 153, 32));
            let a = time * 12.0;
            let q = vec2(a.cos(), a.sin());
            let v = vec2(-q.y, q.x);
            line(p - q * 5.0, p + q * 5.0, 2.2, BLACK);
            line(p - v * 4.5, p + v * 4.5, 2.2, BLACK);
        }
        CartWheel => {
            dot(p, 8.0, color(36, 38, 41));
            dot(p, 4.8, color(160, 172, 178));
            let a = time * 16.0;
            let q = vec2(a.cos(), a.sin());
            let v = vec2(-q.y, q.x);
            line(p - q * 4.0, p + q * 4.0, 1.8, DARKGRAY);
            line(p - v * 4.0, p + v * 4.0, 1.8, DARKGRAY);
        }
        PoliceRound => {
            line(
                at(-25.0, 0.0),
                at(-6.0, 0.0),
                2.6,
                Color::new(1.0, 0.62, 0.15, 0.68),
            );
            line(at(-4.0, 0.0), at(3.0, 0.0), 5.0, color(224, 172, 64));
            draw_triangle(
                at(8.0, 0.0),
                at(2.0, -2.5),
                at(2.0, 2.5),
                color(230, 224, 198),
            );
            line(at(-4.0, -1.0), at(2.0, -1.0), 1.2, WHITE);
        }
    }
}
fn draw_enemy_throw_motion(enemy: &dyn crate::game::enemy::Enemy) {
    use crate::game::enemy_attacks::ShotKind;
    let Some((aim, progress, kind)) = enemy.throw_pose() else {
        return;
    };
    let p = enemy.position();
    let r = enemy.kind().radius() * 1.25;
    let d = aim.try_normalize().unwrap_or(Vec2::X);
    let n = vec2(-d.y, d.x);
    let shoulder = p + vec2(0.0, -r * 0.35) + n * r * 0.30;
    let swing = if progress < 1.0 {
        -0.9 + 1.9 * progress
    } else {
        1.0 - 0.55 * (progress - 1.0)
    };
    let hand = shoulder + d * r * swing + n * r * (0.42 - 0.5 * swing);
    let elbow = shoulder + d * r * swing * 0.45 + n * r * 0.52;
    let arm = match kind {
        ShotKind::PoliceRound => Color::from_rgba(34, 53, 82, 255),
        ShotKind::BappleCan => Color::from_rgba(211, 169, 126, 255),
        _ => Color::from_rgba(148, 112, 70, 255),
    };
    draw_line(
        shoulder.x,
        shoulder.y,
        elbow.x,
        elbow.y,
        (r * 0.33).max(2.0),
        arm,
    );
    draw_line(elbow.x, elbow.y, hand.x, hand.y, (r * 0.24).max(2.0), arm);
    if progress < 1.0 {
        match kind {
            ShotKind::PoliceRound => {
                let muzzle = hand + d * r * 0.5;
                draw_line(hand.x, hand.y, muzzle.x, muzzle.y, 4.0, DARKGRAY);
            }
            ShotKind::BappleCan => {
                draw_rectangle(hand.x - 3.5, hand.y - 6.0, 7.0, 12.0, RED);
                draw_line(
                    hand.x - 3.0,
                    hand.y - 6.0,
                    hand.x + 3.0,
                    hand.y - 6.0,
                    2.0,
                    LIGHTGRAY,
                );
            }
            ShotKind::Wheat => {
                let tip = hand + d * 9.0;
                draw_line(hand.x, hand.y, tip.x, tip.y, 2.0, GOLD);
            }
            ShotKind::Acorn => {
                draw_circle(hand.x, hand.y, 4.0, BROWN);
                draw_circle(hand.x, hand.y - 2.0, 3.0, DARKBROWN);
            }
            ShotKind::Foam => {
                draw_circle(hand.x, hand.y, 4.0, WHITE);
            }
            _ => draw_circle(hand.x, hand.y, 3.0, GOLD),
        }
    } else {
        let alpha = (2.0 - progress).clamp(0.0, 1.0);
        let end = hand + d * r * (0.35 + 0.9 * (progress - 1.0));
        draw_line(
            hand.x,
            hand.y,
            end.x,
            end.y,
            2.0,
            Color::new(1.0, 0.84, 0.40, alpha * 0.7),
        );
        for j in 0..3 {
            let q = hand + d * r * (0.3 + j as f32 * 0.25) + n * (j as f32 - 1.0) * 3.0;
            draw_circle(q.x, q.y, 1.8, Color::new(1.0, 0.84, 0.40, alpha));
        }
    }
}

// Animated, mouse-and-keyboard stage selection. All artwork is procedural.
fn menu_rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    let s = (screen_width() / 1000.0)
        .min(screen_height() / 650.0)
        .max(0.01);
    Rect::new(
        (screen_width() - 1000.0 * s) * 0.5 + x * s,
        (screen_height() - 650.0 * s) * 0.5 + y * s,
        w * s,
        h * s,
    )
}
fn menu_card(i: usize) -> Rect {
    menu_rect(40.0 + i as f32 * 310.0, 205.0, 300.0, 184.0)
}
fn menu_start_rect() -> Rect {
    menu_rect(325.0, 552.0, 350.0, 50.0)
}
fn menu_hover(r: Rect) -> bool {
    let (x, y) = mouse_position();
    r.contains(vec2(x, y))
}
pub fn menu_stage_click() -> Option<crate::game::stage::Stage> {
    use crate::game::stage::Stage;
    if !is_mouse_button_pressed(MouseButton::Left) {
        return None;
    }
    [Stage::Fields, Stage::Campus, Stage::Downtown]
        .into_iter()
        .enumerate()
        .find_map(|(i, stage)| menu_hover(menu_card(i)).then_some(stage))
}
pub fn menu_start_clicked() -> bool {
    is_mouse_button_pressed(MouseButton::Left) && menu_hover(menu_start_rect())
}
fn menu_label(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let p = menu_rect(x, y, 0., 0.);
    let scale = (screen_width() / 1000.)
        .min(screen_height() / 650.)
        .max(0.01);
    let size = (size * scale).max(1.);
    let title = size > 24. * scale;
    PALOUSE_FONTS.with(|fonts| {
        let fonts = fonts.borrow();
        let font = if title {
            fonts.0.as_ref()
        } else {
            fonts.1.as_ref()
        };
        let sz = size.round().clamp(1., 65535.) as u16;
        let m = macroquad::text::measure_text(text, font, sz, 1.);
        draw_text_ex(
            text,
            p.x - m.width * 0.5,
            p.y,
            TextParams {
                font,
                font_size: sz,
                color,
                ..Default::default()
            },
        );
    });
}
fn menu_fill(r: Rect, c: Color) {
    draw_rectangle(r.x, r.y, r.w, r.h, c);
}
fn menu_preview(r: Rect, i: usize, t: f32) {
    let c = |x: u8, y: u8, z: u8| Color::from_rgba(x, y, z, 255);
    let p = |x: f32, y: f32| vec2(r.x + x * r.w, r.y + y * r.h);
    let box_at = |x: f32, y: f32, w: f32, h: f32, col: Color| {
        let q = p(x, y);
        draw_rectangle(q.x, q.y, w * r.w, h * r.h, col);
    };
    let tri = |a: (f32, f32), b: (f32, f32), d: (f32, f32), col: Color| {
        draw_triangle(p(a.0, a.1), p(b.0, b.1), p(d.0, d.1), col)
    };
    menu_fill(r, c(112, 158, 175));
    let sun = p(0.79, 0.19);
    draw_circle(sun.x, sun.y, r.h * 0.12, c(250, 213, 137));
    for j in 0..3 {
        let x = (0.1 + j as f32 * 0.31 + (t * 0.025).sin() * 0.035).clamp(0.08, 0.92);
        let q = p(x, 0.18 + j as f32 * 0.06);
        draw_ellipse(
            q.x,
            q.y,
            r.w * 0.075,
            r.h * 0.027,
            0.0,
            Color::new(1.0, 1.0, 1.0, 0.45),
        );
    }
    match i {
        0 => {
            tri((0.0, 0.61), (0.28, 0.29), (0.82, 0.85), c(99, 133, 77));
            tri((0.2, 0.84), (0.70, 0.31), (1.0, 0.61), c(116, 149, 84));
            box_at(0.0, 0.63, 1.0, 0.37, c(193, 150, 67));
            box_at(0.34, 0.45, 0.31, 0.31, c(145, 47, 48));
            tri((0.29, 0.46), (0.50, 0.26), (0.70, 0.46), c(64, 48, 43));
            box_at(0.46, 0.58, 0.10, 0.18, c(80, 46, 36));
            box_at(0.37, 0.49, 0.07, 0.08, c(241, 209, 147));
            for j in 0..25 {
                let x = 0.02 + j as f32 * 0.04;
                let a = p(x, 0.98);
                let b = p(x + 0.012 * (t * 2.0 + j as f32).sin(), 0.80);
                draw_line(a.x, a.y, b.x, b.y, (r.w * 0.009).max(1.0), c(245, 205, 104));
            }
        }
        1 => {
            box_at(0.0, 0.69, 1.0, 0.31, c(90, 128, 78));
            box_at(0.0, 0.83, 1.0, 0.17, c(188, 177, 155));
            box_at(0.06, 0.45, 0.49, 0.28, c(155, 65, 53));
            tri((0.03, 0.45), (0.30, 0.30), (0.58, 0.45), c(74, 50, 49));
            box_at(0.65, 0.20, 0.17, 0.55, c(149, 66, 54));
            tri((0.63, 0.20), (0.735, 0.06), (0.84, 0.20), c(65, 50, 48));
            let q = p(0.735, 0.31);
            draw_circle(q.x, q.y, r.h * 0.065, WHITE);
            draw_line(q.x, q.y, q.x, q.y - r.h * 0.04, 2.0, DARKGRAY);
            draw_line(q.x, q.y, q.x + r.w * 0.021, q.y, 2.0, DARKGRAY);
            for j in 0..5 {
                box_at(0.09 + j as f32 * 0.09, 0.51, 0.05, 0.12, c(218, 202, 161));
            }
            let q = p(0.89, 0.76);
            draw_circle(q.x, q.y, r.h * 0.12, c(49, 99, 58));
        }
        _ => {
            box_at(0.0, 0.68, 1.0, 0.32, c(68, 72, 75));
            for j in 0..4 {
                let x = 0.025 + j as f32 * 0.245;
                let y = 0.27 + (j % 2) as f32 * 0.12;
                let colors = [
                    c(148, 76, 56),
                    c(199, 171, 124),
                    c(135, 143, 126),
                    c(162, 86, 59),
                ];
                box_at(x, y, 0.22, 0.68 - y, colors[j]);
                box_at(x + 0.025, y + 0.075, 0.17, 0.09, c(51, 76, 84));
                box_at(x + 0.025, 0.52, 0.17, 0.15, c(44, 69, 72));
                box_at(x, 0.45, 0.22, 0.07, c(226, 203, 165));
            }
            for j in 0..6 {
                box_at(j as f32 * 0.18, 0.85, 0.08, 0.016, c(237, 204, 106));
            }
            let x = ((t * 0.17).fract() * 0.85).clamp(0.02, 0.84);
            box_at(x, 0.74, 0.13, 0.10, c(141, 27, 52));
            box_at(x + 0.04, 0.70, 0.07, 0.05, c(141, 27, 52));
        }
    }
}
fn draw_palouse_menu(game: &Game, world: &WorldMap) {
    use crate::game::stage::Stage;
    let c = |r: u8, g: u8, b: u8| Color::from_rgba(r, g, b, 255);
    let t = get_time() as f32;
    let w = screen_width();
    let h = screen_height();
    let scale = (w / 1000.0).min(h / 650.0).max(0.01);
    clear_background(c(24, 37, 39));
    for i in 0..32 {
        let f = i as f32 / 32.0;
        draw_rectangle(
            0.0,
            h * f,
            w,
            h / 32.0 + 1.0,
            Color::new(0.10 + 0.15 * f, 0.20 + 0.08 * f, 0.23 - 0.10 * f, 1.0),
        );
    }
    for layer in 0..3 {
        let l = layer as f32;
        let color = Color::new(0.17 + 0.065 * l, 0.28 + 0.045 * l, 0.23 - 0.035 * l, 1.0);
        for i in 0..60 {
            let x = w * i as f32 / 60.0;
            let next = w * (i + 1) as f32 / 60.0;
            let hill =
                |v: f32| h * (0.65 + 0.09 * l + 0.045 * (v * 0.009 + t * 0.06 + l * 2.3).sin());
            draw_triangle(vec2(x, hill(x)), vec2(next, hill(next)), vec2(x, h), color);
            draw_triangle(vec2(next, hill(next)), vec2(next, h), vec2(x, h), color);
        }
    }
    for i in 0..46 {
        let n = i as f32;
        let x = (n * 131.37 + t * (6.0 + n % 5.0)).rem_euclid(w.max(1.0));
        let y = (n * 71.29 + (t * 0.8 + n).sin() * 12.0).rem_euclid(h.max(1.0));
        draw_circle(
            x,
            y,
            (1.0 + n % 3.0) * scale,
            Color::new(1.0, 0.81, 0.36, 0.20),
        );
    }
    menu_label(
        "WSU  /  PALOUSE SURVIVAL",
        500.0,
        55.0,
        20.0,
        c(245, 203, 117),
    );
    let pulse = (t * 2.0).sin() * 0.5 + 0.5;
    let banner = menu_rect(165., 67., 670., 68.);
    draw_rectangle(
        banner.x,
        banner.y,
        banner.w,
        banner.h,
        Color::new(0.03, 0.07, 0.10, 0.60),
    );
    for side in [-1., 1.] {
        let q = menu_rect(500. + side * 350., 105., 0., 0.);
        draw_poly(q.x, q.y, 4, 18. * scale, 45., c(157, 44, 62));
        draw_poly_lines(q.x, q.y, 4, 18. * scale, 45., 2. * scale, GOLD);
    }

    menu_label("PALOUSE PLUNDERS", 502.0, 119.0, 58.0, c(13, 21, 25));
    menu_label("PALOUSE PLUNDERS", 500.0, 116.0, 58.0, c(255, 237, 189));
    let mins = game.run_seconds() as u32 / 60;
    menu_label(
        &format!("{} MINUTES  |  THREE BOSSES  |  ONE SURVIVOR", mins),
        500.0,
        151.0,
        21.0,
        c(230, 225, 205),
    );
    menu_label(
        "Map data © OpenStreetMap contributors",
        155.,
        198.,
        12.,
        c(221, 225, 216),
    );
    menu_label(
        "CHOOSE YOUR BATTLEGROUND",
        500.0,
        194.0,
        22.0,
        c(255, 221, 155),
    );
    let titles = ["Palouse Fields", "WSU Campus", "Downtown Pullman"];
    let descriptions = [
        "Wheat fields & wild creatures",
        "Mascots, scooters & campus chaos",
        "Main Street & runaway mayhem",
    ];
    for (i, stage) in [Stage::Fields, Stage::Campus, Stage::Downtown]
        .into_iter()
        .enumerate()
    {
        let r = menu_card(i);
        let selected = world.stage() == stage;
        let hover = menu_hover(r);
        menu_fill(
            Rect::new(r.x + 5.0 * scale, r.y + 7.0 * scale, r.w, r.h),
            Color::new(0.0, 0.0, 0.0, 0.32),
        );
        menu_fill(
            r,
            if selected {
                c(96, 32, 47)
            } else if hover {
                c(54, 72, 69)
            } else {
                c(36, 49, 49)
            },
        );
        let border = if selected {
            Color::new(1.0, 0.68 + 0.14 * pulse, 0.26, 1.0)
        } else if hover {
            c(235, 218, 170)
        } else {
            c(92, 112, 105)
        };
        draw_rectangle_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            (if selected { 4.0 } else { 2.0 }) * scale,
            border,
        );
        let preview = menu_rect(49.0 + i as f32 * 310.0, 214.0, 282.0, 92.0);
        if stage == Stage::Fields {
            menu_preview(preview, i, t);
        } else {
            crate::geographic_art::preview(stage, preview);
        }
        let x = 190.0 + i as f32 * 310.0;
        menu_label(titles[i], x, 330.0, 24.0, WHITE);
        menu_label(descriptions[i], x, 352.0, 15.0, c(229, 223, 204));
        menu_label(
            &format!(
                "{}  /  {}",
                i + 1,
                if selected {
                    "SELECTED"
                } else if hover {
                    "CLICK TO SELECT"
                } else {
                    "SELECT"
                }
            ),
            x,
            376.0,
            16.0,
            border,
        );
    }
    for (i, minutes) in [5, 10, 15].into_iter().enumerate() {
        let r = menu_duration_rect(i);
        let active = mins == minutes;
        menu_fill(
            r,
            if active {
                c(143, 35, 54)
            } else {
                c(43, 62, 67)
            },
        );
        draw_rectangle_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            2. * scale,
            if active { GOLD } else { LIGHTGRAY },
        );
        menu_label(
            &format!("{} min [{}]", minutes, i + 4),
            335. + i as f32 * 165.,
            417.,
            19.,
            WHITE,
        );
    }
    for (i, label) in ["SCOUT / SLINGSHOT", "RANGER / LONGBOW"].iter().enumerate() {
        let r = character_rect(i);
        let selected = game.ranger() == (i == 1);
        menu_fill(
            r,
            if selected {
                c(99, 39, 59)
            } else if menu_hover(r) {
                c(65, 85, 95)
            } else {
                c(34, 50, 62)
            },
        );
        draw_rectangle_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            2. * scale,
            if selected { GOLD } else { GRAY },
        );
        menu_label(label, if i == 0 { 145. } else { 855. }, 417., 14., WHITE);
    }
    draw_companion_cards(game, t, scale);
    let b = menu_start_rect();
    let hot = menu_hover(b);
    menu_fill(b, if hot { c(199, 53, 74) } else { c(158, 38, 60) });
    draw_rectangle_lines(b.x, b.y, b.w, b.h, 3.0 * scale, c(255, 209, 117));
    for i in 0..3 {
        let px = b.x + 20. * scale + i as f32 * 13. * scale;
        draw_triangle(
            vec2(px, b.y + 12. * scale),
            vec2(px + 10. * scale, b.y + b.h / 2.),
            vec2(px, b.y + b.h - 12. * scale),
            Color::new(1., 0.77, 0.32, 0.5 + 0.4 * pulse),
        );
    }
    menu_label("START SURVIVAL", 500.0, 585.0, 29.0, WHITE);
    palouse_snowfall(t);
    menu_label(
        "Click a map and companion / Enter to play / Esc to quit",
        500.0,
        618.0,
        18.0,
        c(228, 222, 202),
    );
    menu_label(
        "Created by Michael, Yuta, Neto and Travis",
        500.0,
        639.0,
        16.0,
        c(248, 207, 129),
    );
}

// Rage graphics use the same world position and collision radius as the simulation.
fn draw_rage_boss(
    kind: EnemyKind,
    pos: Vec2,
    r: f32,
    visual: crate::game::enemy::EnemyVisual,
    health: f32,
) -> bool {
    if health > 0.5 || !matches!(kind, EnemyKind::HuskyBoss | EnemyKind::ScooterBoss) {
        return false;
    }
    let face = if visual.facing < 0.0 { -1.0 } else { 1.0 };
    let lift = visual.lift.clamp(0.0, 1.0) * r * 0.9;
    let gait = if visual.moving {
        visual.stride.sin() * 0.48
    } else {
        0.0
    };
    let s = CampusSprite {
        base: pos - vec2(0.0, lift),
        r,
        facing: face,
    };
    let ink = Color::from_rgba(36, 27, 44, 255);
    let purple = Color::from_rgba(94, 45, 143, 255);
    let gold = Color::from_rgba(240, 195, 70, 255);
    let steel = Color::from_rgba(117, 126, 141, 255);
    let fire = Color::from_rgba(255, 111, 35, 230);
    let dark = Color::from_rgba(46, 48, 59, 255);
    draw_ellipse(
        pos.x,
        pos.y + r * 0.66,
        r * 1.2,
        r * 0.30,
        0.0,
        Color::new(0.08, 0.05, 0.04, 0.35),
    );
    if kind == EnemyKind::HuskyBoss {
        // The costume actor crawls on hands and knees. Jersey, pads and gloves remain visible.
        for (x, k) in [(-0.67, 1.0), (-0.28, -1.0), (0.38, -1.0), (0.78, 1.0)] {
            let d = gait * k;
            let front = x > 0.0;
            let foot_x = x + d + if front && lift > 0.2 { 0.35 } else { 0.0 };
            s.line(
                x,
                -0.08,
                x + d * 0.4,
                0.32,
                0.25,
                if front { purple } else { steel },
            );
            s.circle(x + d * 0.4, 0.32, 0.14, gold);
            s.line(x + d * 0.4, 0.32, foot_x, 0.62, 0.20, steel);
            s.oval(foot_x, 0.66, 0.22, 0.13, WHITE);
            if front {
                for j in 0..3 {
                    let y = 0.55 + j as f32 * 0.08;
                    s.tri(
                        (foot_x + 0.08, y),
                        (foot_x + 0.37, y - 0.045),
                        (foot_x + 0.10, y + 0.07),
                        gold,
                    );
                }
            }
        }
        s.oval(-0.25, -0.16, 0.86, 0.45, ink);
        s.oval(-0.25, -0.19, 0.79, 0.38, purple);
        s.line(-0.82, -0.02, 0.31, -0.02, 0.10, gold);
        let badge = s.p(-0.31, -0.21);
        draw_text("W", badge.x - r * 0.18, badge.y + r * 0.13, r * 0.48, gold);
        s.tri((0.37, -0.78), (0.30, -1.28), (0.70, -0.80), ink);
        s.tri((0.78, -0.80), (1.05, -1.24), (1.05, -0.67), ink);
        s.oval(0.72, -0.52, 0.53, 0.43, ink);
        s.oval(0.72, -0.52, 0.46, 0.36, steel);
        s.oval(0.93, -0.36, 0.30, 0.19, WHITE);
        s.circle(1.16, -0.42, 0.09, ink);
        s.line(0.53, -0.70, 0.79, -0.61, 0.08, RED);
        s.line(0.87, -0.61, 1.04, -0.70, 0.08, RED);
        s.line(0.76, -0.21, 1.06, -0.18, 0.06, ink);
        if lift > 0.1 {
            for j in 0..3 {
                let y = -0.4 + j as f32 * 0.18;
                s.tri(
                    (1.13, y),
                    (1.85, y + 0.09),
                    (1.36, y + 0.18),
                    Color::new(1.0, 0.75, 0.27, 0.74),
                );
            }
        }
    } else {
        // Reinforced twin-motor scooter, leaning driver and visible exhaust.
        let pulse = 0.5 + 0.5 * (visual.stride * 2.0).sin();
        for x in [-0.92, 0.94] {
            s.circle(x, 0.62, 0.36, ink);
            s.circle(x, 0.62, 0.20, steel);
            s.circle(x, 0.62, 0.09, gold);
            for k in 0..4 {
                let a = visual.stride * 3. + k as f32 * 1.571;
                s.line(
                    x,
                    0.62,
                    x + a.cos() * 0.29,
                    0.62 + a.sin() * 0.29,
                    0.035,
                    gold,
                );
            }
        }
        s.line(-0.92, 0.45, 0.96, 0.45, 0.22, steel);
        s.line(0.88, 0.43, 0.65, -0.54, 0.16, ink);
        s.line(0.39, -0.54, 0.96, -0.54, 0.12, gold);
        for y in [0.14, 0.38] {
            s.oval(-0.85, y, 0.45, 0.19, dark);
            s.circle(-1.15, y, 0.14, fire);
            if visual.moving {
                s.tri(
                    (-1.16, y - 0.12),
                    (-1.95 - pulse * 0.60, y),
                    (-1.16, y + 0.12),
                    fire,
                );
                s.tri(
                    (-1.20, y - 0.06),
                    (-1.67 - pulse * 0.38, y),
                    (-1.20, y + 0.06),
                    YELLOW,
                );
            }
        }
        s.line(-0.20, 0.03, -0.62, 0.39, 0.31, dark);
        s.line(0.05, 0.04, 0.42, 0.39, 0.31, dark);
        s.line(-0.20, -0.11, 0.27, -0.65, 0.65, RED);
        s.line(0.24, -0.58, 0.70, -0.53, 0.22, RED);
        s.circle(0.39, -0.88, 0.40, ink);
        s.circle(0.39, -0.88, 0.34, steel);
        s.oval(0.51, -0.86, 0.24, 0.13, fire);
        s.line(-0.21, -0.37, 0.21, -0.52, 0.13, gold);
    }
    let title = if kind == EnemyKind::HuskyBoss {
        "RAGE"
    } else {
        "OVERDRIVE"
    };
    let w = measure_text(title, None, 18, 1.0).width;
    draw_text(title, pos.x - w * 0.5, pos.y + r * 1.30, 18.0, fire);
    true
}
fn draw_rage_impact(center: Vec2, radius: f32, remaining: f32) {
    let a = (remaining / 0.85).clamp(0.0, 1.0);
    for i in 0..10 {
        let angle = i as f32 * std::f32::consts::TAU / 10.0;
        let d = vec2(angle.cos(), angle.sin());
        let side = vec2(-d.y, d.x);
        let p = center + d * radius * 0.27;
        let q = center + d * radius * 0.58 + side * radius * 0.08 * (i as f32 * 2.2).sin();
        let end = center + d * radius * (0.70 + 0.25 * (i as f32 * 1.7).sin().abs());
        let crack = Color::new(0.17, 0.12, 0.10, 0.85 * a);
        draw_line(p.x, p.y, q.x, q.y, 3.0 * a + 0.5, crack);
        draw_line(q.x, q.y, end.x, end.y, 2.0 * a + 0.5, crack);
        let chip = center + d * radius * (0.3 + (1.0 - a) * 0.7);
        draw_poly(
            chip.x,
            chip.y - 14.0 * (1.0 - a),
            4,
            4.0 * a,
            angle.to_degrees(),
            Color::new(0.90, 0.47, 0.18, a),
        );
    }
    if a > 0.5 {
        draw_circle_lines(
            center.x,
            center.y,
            radius * (0.45 + (1.0 - a) * 1.1),
            3.0,
            Color::new(1.0, 0.58, 0.22, (a - 0.5) * 0.8),
        );
    }
}

fn draw_shattered_ground(p: Vec2, radius: f32, left: f32) {
    let a = (left / 1.1).clamp(0.0, 1.0);
    let t = 1.0 - a;
    for i in 0..9 {
        let angle = i as f32 * std::f32::consts::TAU / 9.0 + (i as f32 * 2.3).sin() * 0.12;
        let d = vec2(angle.cos(), angle.sin());
        let side = vec2(-d.y, d.x);
        let mid = p + d * radius * 0.42 + side * 7.0;
        let end = p + d * radius * (0.67 + 0.22 * (i as f32 * 1.7).sin().abs());
        fx_line(p + d * 9.0, mid, 3.4, Color::new(0.16, 0.12, 0.09, a * 0.9));
        fx_line(mid, end, 2.7, Color::new(0.16, 0.12, 0.09, a * 0.9));
        fx_line(
            mid,
            mid + d * 11.0 + side * 15.0,
            1.8,
            Color::new(0.16, 0.12, 0.09, a),
        );
        let q = p + d * radius * (0.35 + t * 0.65);
        draw_triangle(
            q + side * 4.0,
            q - side * 4.0,
            q + d * 7.0,
            Color::new(0.45, 0.35, 0.25, a),
        );
    }
    if t < 0.38 {
        draw_circle_lines(
            p.x,
            p.y,
            (radius * (0.20 + t * 2.0)).max(1.0),
            3.0,
            Color::new(0.9, 0.8, 0.64, a * 0.7),
        );
    }
}
fn draw_close_strike(kind: EnemyKind, p: Vec2, radius: f32, left: f32) {
    let a = (left / 0.32).clamp(0.0, 1.0);
    let t = 1.0 - a;
    let claws = matches!(kind, EnemyKind::Husky | EnemyKind::Bear | EnemyKind::Coyote);
    if claws {
        for j in 0..3 {
            let offset = (j as f32 - 1.0) * 8.0;
            for i in 0..10 {
                let angle = -1.2 + i as f32 * 0.23 + t * 1.8;
                let next = angle + 0.23;
                let r = radius * 0.8 + offset;
                fx_line(
                    p + vec2(angle.cos(), angle.sin()) * r,
                    p + vec2(next.cos(), next.sin()) * r,
                    3.0,
                    Color::new(1.0, 0.93, 0.75, a),
                );
            }
        }
    } else {
        for i in 0..8 {
            let angle = i as f32 * std::f32::consts::TAU / 8.0;
            let d = vec2(angle.cos(), angle.sin());
            let q = p + d * radius * (0.35 + t * 0.65);
            draw_ellipse(
                q.x,
                q.y,
                9.0,
                4.0,
                angle.to_degrees(),
                Color::new(0.78, 0.65, 0.46, a * 0.65),
            );
        }
    }
}
fn draw_frost_pulse(p: Vec2, r: f32, left: f32) {
    let a = (left / 0.45).clamp(0.0, 1.0);
    let radius = r * (0.30 + 0.70 * (1.0 - a));
    draw_circle_lines(p.x, p.y, radius, 4.0, Color::new(0.55, 0.90, 1.0, a));
    for i in 0..12 {
        let angle = i as f32 * std::f32::consts::TAU / 12.0;
        let d = vec2(angle.cos(), angle.sin());
        let q = p + d * radius;
        let n = vec2(-d.y, d.x);
        draw_triangle(
            q + d * 9.0,
            q + n * 4.0,
            q - n * 4.0,
            Color::new(0.78, 0.96, 1.0, a),
        );
    }
}

// Map-detail layer: preserve existing walkable areas and obstacle footprints.
fn draw_local_map_detail(view: Rect) {
    let inside = |p: Vec2| {
        p.x >= view.x && p.x <= view.x + view.w && p.y >= view.y && p.y <= view.y + view.h
    };

    // Parallel wheel ruts and contour-aligned rows in the rolling Palouse fields.
    for i in 0..80 {
        let x = i as f32 * 40.0;
        let nx = x + 40.0;
        let y = crate::game::stage::field_road(x);
        let ny = crate::game::stage::field_road(nx);
        if !inside(vec2(x, y)) {
            continue;
        }
        for off in [-18.0, 18.0] {
            stage_line(
                vec2(x, y + off),
                vec2(nx, ny + off),
                2.0,
                Color::new(0.39, 0.28, 0.17, 0.35),
            );
        }
        if i % 3 == 0 {
            draw_ellipse(x, y + 43.0, 5.0, 2.0, 0.0, stage_color(117, 93, 65));
        }
    }
}

// PALOUSE_IMPACT_CAMPUS_V015
// Only actual completed impact events contribute. No target/location preview.
fn palouse_landing_strength(left: f32, distance: f32, radius: f32) -> f32 {
    let envelope = ((left - 0.59) / 0.26).clamp(0.0, 1.0);
    let reach = (radius * 3.0).max(340.0);
    let proximity = (1.0 - distance / reach).clamp(0.0, 1.0);
    5.5 * envelope * envelope * proximity
}
pub fn palouse_landing_shake(game: &Game) -> Vec2 {
    let mut result = Vec2::ZERO;
    for enemy in game.enemies().iter().filter(|e| e.kind().is_boss()) {
        if let Some((p, left)) = enemy.palouse_takeoff() {
            let strength = 2.7
                * (left / 0.18).clamp(0.0, 1.0)
                * (1.0 - p.distance(game.player_position()) / 450.0).clamp(0.0, 1.0);
            result += vec2((left * 95.0).sin(), (left * 118.0).cos()) * strength;
        }
        if let Some((p, radius, left)) = enemy.palouse_impact() {
            let strength =
                palouse_landing_strength(left, p.distance(game.player_position()), radius);
            let t = (0.85 - left).max(0.0);
            result += vec2((t * 95.0).sin(), (t * 118.0 + 1.0).cos()) * strength;
        }
    }
    if result.length_squared() > 36.0 {
        result.normalize_or_zero() * 6.0
    } else {
        result
    }
}
// Decorations are intentionally drawn only; the existing navigation/collision map is unchanged.

fn draw_field_details(view: Rect) {
    let visible = |p: Vec2| {
        p.x >= view.x - 80.0
            && p.x <= view.x + view.w + 80.0
            && p.y >= view.y - 80.0
            && p.y <= view.y + view.h + 80.0
    };

    for i in 0..64 {
        let x = 25.0 + i as f32 * 50.0;
        let y = crate::game::stage::field_road(x) + 65.0;
        if !visible(vec2(x, y)) {
            continue;
        }
        for j in 0..3 {
            let p = vec2(
                x + j as f32 * 6.0,
                y + (i as f32 * 1.7 + j as f32).sin() * 5.0,
            );
            stage_line(p, p - vec2(0.0, 6.0), 1.0, stage_color(80, 115, 48));
            draw_circle(p.x, p.y - 6.0, 2.0, if i % 3 == 0 { WHITE } else { GOLD });
        }
    }
}

#[cfg(test)]
mod palouse_landing_shake_v015_tests {
    use super::*;
    #[test]
    fn landing_shake_is_brief_local_and_bounded() {
        assert!(palouse_landing_strength(0.85, 0.0, 100.0) > 5.0);
        assert!(
            palouse_landing_strength(0.70, 0.0, 100.0) < palouse_landing_strength(0.85, 0.0, 100.0)
        );
        assert_eq!(palouse_landing_strength(0.59, 0.0, 100.0), 0.0);
        assert_eq!(palouse_landing_strength(0.85, 1000.0, 100.0), 0.0);
    }
}

// PALOUSE_WINTER_V017
// PALOUSE_WINTER_ART_V017. Effects are cosmetic and do not change collision.
fn palouse_ability_color(id: usize) -> Color {
    match id {
        0 => stage_color(231, 190, 77),
        1 => stage_color(105, 170, 255),
        2 => stage_color(122, 200, 118),
        3 => stage_color(245, 108, 56),
        4 => stage_color(240, 211, 127),
        5 => stage_color(180, 182, 189),
        6 => stage_color(122, 216, 69),
        7 => stage_color(108, 220, 255),
        8 => stage_color(209, 237, 224),
        9 => stage_color(219, 156, 81),
        10 => stage_color(135, 227, 255),
        12 => stage_color(193, 71, 83),
        13 => stage_color(136, 181, 255),
        14 => stage_color(229, 199, 94),
        15 => stage_color(255, 110, 45),
        16 => stage_color(233, 148, 96),
        17 => stage_color(135, 227, 255),
        _ => stage_color(243, 182, 134),
    }
}
fn palouse_ability_fx(game: &Game) {
    for fx in game.palouse_loadout().effects() {
        let c = palouse_ability_color(fx.id);
        let t = fx.progress();
        let p = fx.position();
        let r = fx.radius;
        let shade = |alpha: f32| Color::new(c.r, c.g, c.b, alpha.clamp(0., 1.));
        if fx.phase == 0 {
            let direction = (fx.center - fx.from).normalize_or_zero();
            let side = vec2(-direction.y, direction.x);
            let trail = 18. + 48. * (1. - t);
            for i in 1..7 {
                let q = p - direction * trail * (i as f32 / 7.);
                draw_circle(
                    q.x,
                    q.y,
                    (7. - i as f32 * 0.7).max(1.),
                    shade((1. - i as f32 / 8.) * 0.7),
                );
            }
            match fx.id {
                0 => {
                    draw_ellipse(p.x, p.y, 10., 6., t * 520., c);
                    draw_circle(p.x + 2., p.y - 2., 3., YELLOW);
                }
                2 | 5 | 17 => {
                    fx_line(p - direction * 17., p + direction * 9., 4., c);
                    draw_triangle(
                        p + direction * 14.,
                        p - direction * 3. + side * 6.,
                        p - direction * 3. - side * 6.,
                        WHITE,
                    );
                }
                6 => {
                    draw_ellipse(p.x, p.y, 11., 8., t * 130., c);
                    draw_circle(p.x - 3., p.y - 3., 3., LIME);
                }
                7 => {
                    draw_poly(p.x, p.y, 4, 9., 45. + t * 240., DARKGRAY);
                    draw_circle_lines(p.x, p.y, 9., 2., c);
                }
                _ => {
                    draw_circle(p.x, p.y, 9., shade(0.35));
                    draw_circle(p.x, p.y, 5., c);
                    draw_circle(p.x, p.y, 2., WHITE);
                }
            }
            continue;
        }
        palouse_detail_ability(fx.id, p, r, t, fx.age, c, fx.phase);
        if fx.id == 6 {
            // Stable puddle with irregular lobes, drifting bubbles and glossy wet highlights.
            for i in 0..14 {
                let a = i as f32 * std::f32::consts::TAU / 14.;
                let d = vec2(a.cos(), a.sin());
                let q = p + d * r * (0.47 + 0.12 * (i as f32 * 2.3).sin());
                draw_ellipse(
                    q.x,
                    q.y,
                    r * 0.48,
                    r * 0.34,
                    a.to_degrees(),
                    shade(0.12 * (1. - t * 0.65)),
                );
            }
            draw_circle(p.x, p.y, r * 0.73, shade(0.17 * (1. - t)));
            for i in 0..12 {
                let a = i as f32 * 2.399 + fx.age * 0.24;
                let q = p + vec2(a.cos(), a.sin()) * r * (0.18 + (i % 5) as f32 * 0.13);
                let b = 3. + 2. * (fx.age * 8. + i as f32).sin();
                draw_circle_lines(q.x, q.y, b.max(1.), 1.5, shade(0.7 * (1. - t * 0.6)));
            }
        } else if fx.id == 7 {
            // A pair of low stakes and electrified wire. The bright discharge begins only on a catch.
            let active = fx.phase == 4;
            let alpha = if active { 0.9 * (1. - t * 0.6) } else { 0.65 };
            for x in [-r * 0.75, r * 0.75] {
                let q = p + vec2(x, 0.);
                draw_circle(q.x, q.y, 8., DARKGRAY);
                fx_line(q, q - vec2(0., 15.), 5., LIGHTGRAY);
                draw_circle(q.x, q.y - 15., 3., shade(alpha));
            }
            for j in 0..3 {
                let mut q = p + vec2(-r * 0.75, -8. + j as f32 * 8.);
                for i in 1..=16 {
                    let x = -r * 0.75 + r * 1.5 * i as f32 / 16.;
                    let n = p + vec2(
                        x,
                        -8. + j as f32 * 8.
                            + if active {
                                (i as f32 * 2.2 + fx.age * 39.).sin() * 12.
                            } else {
                                (i as f32 * 2.2).sin() * 2.
                            },
                    );
                    fx_line(q, n, if active { 3. } else { 1.5 }, shade(alpha));
                    q = n;
                }
            }
            if active {
                draw_circle_lines(p.x, p.y, r * (0.7 + 0.3 * t), 3., shade(alpha * 0.7));
            }
        } else if fx.id == 10 {
            // Frost follows the moving player; thin crystalline rim leaves enemies readable.
            draw_circle(p.x, p.y, r, shade(0.055 * (1. - t * 0.5)));
            draw_circle_lines(p.x, p.y, r, 2.5, shade(0.48 * (1. - t * 0.65)));
            for i in 0..18 {
                let a = i as f32 * std::f32::consts::TAU / 18. + fx.age * 0.3;
                let q =
                    p + vec2(a.cos(), a.sin()) * r * (0.63 + 0.22 * (i as f32 * 1.8).sin().abs());
                for d in [Vec2::X, vec2(0.5, 0.866), vec2(-0.5, 0.866)] {
                    fx_line(q - d * 6., q + d * 6., 1.5, shade(0.78 * (1. - t * 0.5)));
                }
            }
        } else if !crate::game::arsenal::PalouseLoadout::is_ranged(fx.id) {
            let eased = 1. - (1. - t) * (1. - t);
            let a = eased * std::f32::consts::TAU;
            if matches!(fx.id, 9 | 12 | 15) {
                for i in 0..3 {
                    draw_circle_lines(
                        p.x,
                        p.y,
                        r * (0.25 + 0.75 * eased) * (1. - i as f32 * 0.13),
                        3.,
                        shade((1. - t) * 0.65),
                    );
                }
            } else {
                let count = if fx.id == 11 { 3 } else { 2 };
                for j in 0..count {
                    let rr = r * (0.87 - j as f32 * 0.13);
                    for i in 0..20 {
                        let a1 = a - i as f32 * 0.12;
                        let a2 = a1 - 0.12;
                        fx_line(
                            p + vec2(a1.cos(), a1.sin()) * rr,
                            p + vec2(a2.cos(), a2.sin()) * rr,
                            4. + j as f32 * 1.5,
                            shade((1. - t) * (1. - i as f32 / 21.)),
                        );
                    }
                }
            }
        } else {
            let eased = 1. - (1. - t) * (1. - t);
            draw_circle(p.x, p.y, r * eased, shade(0.13 * (1. - t)));
            draw_circle_lines(p.x, p.y, r * eased, 3., shade(0.8 * (1. - t)));
            let count = if fx.id == 4 { 24 } else { 12 };
            for i in 0..count {
                let a = i as f32 * 2.399;
                let d = vec2(a.cos(), a.sin());
                let q = p + d * r * eased * (0.45 + 0.55 * (i as f32 * 3.5).sin().abs());
                if fx.id == 1 || fx.id == 4 {
                    fx_line(p + d * r * 0.24, q, 1.8, shade((1. - t) * 0.6));
                } else {
                    draw_circle(q.x, q.y, 3.5 * (1. - t) + 1., shade(1. - t));
                }
            }
        }
    }
}
fn palouse_status_fx(enemy: &dyn crate::game::enemy::Enemy, time: f32) {
    let p = enemy.position();
    let r = enemy.kind().radius().max(12.);
    if enemy.palouse_slowed() && !enemy.palouse_gooed() {
        for j in 0..5 {
            let a = j as f32 * 1.256 + time * 0.7;
            let q = p + vec2(a.cos() * r * 0.9, a.sin() * r * 0.55 - r * 0.28);
            draw_poly(q.x, q.y, 4, 2.8, 45., Color::new(0.65, 0.92, 1., 0.87));
        }
    }
    if enemy.palouse_gooed() {
        draw_ellipse(
            p.x,
            p.y + r * 0.65,
            r * 0.9,
            r * 0.25,
            0.,
            Color::new(0.3, 0.8, 0.12, 0.7),
        );
        for j in 0..3 {
            let a = j as f32 * 2.1 + time;
            draw_circle(p.x + a.sin() * r * 0.7, p.y + a.cos() * r * 0.5, 3., LIME);
        }
    }
    if enemy.palouse_stunned() {
        for j in 0..4 {
            let a = j as f32 * std::f32::consts::FRAC_PI_2 + time * 8.;
            let d = vec2(a.cos(), a.sin());
            let q = p + d * r * 0.9;
            let n = vec2(-d.y, d.x);
            fx_line(q - n * 4., q + d * 8. + n * 4., 2., SKYBLUE);
            fx_line(q + d * 8. + n * 4., q + d * 16. - n * 5., 2., WHITE);
        }
    }
}
fn palouse_upgrade_panel(game: &Game) {
    use crate::game::arsenal::PALOUSE_ABILITIES;
    let (x, top, w, scale, gap) = palouse_upgrade_geometry();
    let load = game.palouse_loadout();
    let cw = (w - 3. * gap) / 4.;
    let has_points = game.pending_upgrades() > 0;
    let panel = Color::new(0.06, 0.10, 0.15, 0.96);
    let dim = stage_color(143, 155, 163);
    draw_rectangle(x - 8., top - 8., w + 16., 630. * scale + 16., panel);
    palouse_text(
        "ABILITY SHOP",
        x,
        top + 28. * scale,
        35. * scale,
        GOLD,
        true,
    );
    let count = format!(
        "RANGED {}/2  |  MELEE {}/1  |  {} choices",
        load.ranged_count(),
        load.melee_count(),
        game.pending_upgrades()
    );
    draw_text(&count, x, top + 51. * scale, 18. * scale, WHITE);
    let stats = [
        format!("1  Damage  {}/3", game.damage_upgrades()),
        format!("2  Base fire rate  {}/3", game.attack_speed_upgrades()),
        format!("3  Move speed  {}/3", game.palouse_movement_upgrades()),
        format!("R  Regen  {}/3", game.regeneration_level()),
    ];
    for (i, s) in stats.iter().enumerate() {
        let xx = x + i as f32 * (cw + gap);
        let r = Rect::new(xx, top + 66. * scale, cw, 38. * scale);
        let capped = !has_points
            || [
                game.damage_upgrades() >= 3,
                game.attack_speed_upgrades() >= 3,
                game.palouse_movement_capped(),
                game.regeneration_level() >= 3,
            ][i];
        draw_rectangle(
            r.x,
            r.y,
            r.w,
            r.h,
            if capped {
                stage_color(34, 40, 48)
            } else if menu_hover(r) {
                stage_color(80, 98, 111)
            } else {
                stage_color(52, 65, 75)
            },
        );
        palouse_text(
            s,
            xx + 8. * scale,
            top + 90. * scale,
            18. * scale,
            if capped { dim } else { WHITE },
            false,
        );
    }
    palouse_text(
        "RANGED AREA ATTACKS  /  TWO SLOTS",
        x,
        top + 129. * scale,
        19. * scale,
        SKYBLUE,
        true,
    );
    for (id, spec) in PALOUSE_ABILITIES.iter().enumerate() {
        let rect = shop_card(id, x, top, w, scale, gap);
        let (xx, yy, cardw, ch) = (rect.x, rect.y, rect.w, rect.h);
        let level = load.level(id);
        let swap = load.can_replace_melee(id);
        let ok = has_points && load.can_choose(id);
        let c = palouse_ability_color(id);
        let hover = ok && menu_hover(rect);
        draw_rectangle(
            xx,
            yy,
            cardw,
            ch,
            if hover {
                stage_color(55, 78, 89)
            } else if ok {
                stage_color(28, 43, 53)
            } else {
                stage_color(35, 39, 45)
            },
        );
        if hover {
            draw_rectangle_lines(xx, yy, cardw, ch, 2. * scale, GOLD);
        }
        draw_rectangle(xx, yy, 4. * scale, ch, if ok { c } else { DARKGRAY });
        if level > 0 {
            draw_rectangle_lines(xx, yy, cardw, ch, 1.5 * scale, c);
        }
        draw_text(
            spec.key,
            xx + 9. * scale,
            yy + 21. * scale,
            22. * scale,
            if ok { c } else { dim },
        );
        palouse_text(
            spec.name,
            xx + 51. * scale,
            yy + 21. * scale,
            16. * scale,
            if ok { WHITE } else { dim },
            true,
        );
        ability_icon(
            id,
            vec2(xx + 36. * scale, yy + 15. * scale),
            10. * scale,
            if ok { c } else { dim },
        );
        palouse_text(
            spec.detail,
            xx + 9. * scale,
            yy + 41. * scale,
            12.5 * scale,
            dim,
            false,
        );
        let stat = format!(
            "{} dmg | {:.1}s",
            spec.damage + (level.saturating_sub(1) as u16) * 3,
            spec.cooldown
        );
        palouse_text(
            &stat,
            xx + 9. * scale,
            yy + 58. * scale,
            12.5 * scale,
            if ok { c } else { dim },
            false,
        );
        for rank in 0..3 {
            draw_rectangle(
                xx + 9. * scale + rank as f32 * 15. * scale,
                yy + 64. * scale,
                11. * scale,
                5. * scale,
                if rank < level { c } else { DARKGRAY },
            );
        }
        if ok {
            let p = vec2(xx + cardw - 15. * scale, yy + 63. * scale);
            draw_circle(p.x, p.y, 8. * scale, stage_color(36, 105, 65));
            draw_circle_lines(p.x, p.y, 8. * scale, 1. * scale, LIME);
            fx_line(
                p - Vec2::X * 4. * scale,
                p + Vec2::X * 4. * scale,
                2. * scale,
                WHITE,
            );
            fx_line(
                p - Vec2::Y * 4. * scale,
                p + Vec2::Y * 4. * scale,
                2. * scale,
                WHITE,
            );
            draw_text(
                if swap {
                    "SWAP"
                } else if level == 0 {
                    "BUY"
                } else {
                    "UPGRADE"
                },
                xx + cardw - 78. * scale,
                yy + 68. * scale,
                11. * scale,
                LIME,
            );
        } else {
            let label = if level == 3 {
                "MAX"
            } else if !has_points {
                "NO POINTS"
            } else {
                "SLOT FULL"
            };
            draw_text(
                label,
                xx + cardw - 66. * scale,
                yy + 70. * scale,
                11. * scale,
                dim,
            );
        }
    }
    palouse_text(
        "MELEE / ONE SLOT  /  SWAP COSTS ONE CHOICE",
        x,
        top + 346. * scale,
        19. * scale,
        stage_color(237, 181, 111),
        true,
    );
    let footer = if has_points {
        "Click a card or press its key. Regen heals 2 HP every 8, 6, or 4 seconds."
    } else {
        "Earn more XP to gain an ability point. Press Tab to resume."
    };
    let skip = palouse_skip_rect();
    draw_rectangle(
        skip.x,
        skip.y,
        skip.w,
        skip.h,
        if menu_hover(skip) {
            stage_color(77, 85, 100)
        } else {
            stage_color(46, 57, 69)
        },
    );
    draw_rectangle_lines(skip.x, skip.y, skip.w, skip.h, 1.5, GRAY);
    palouse_text(
        "RESUME / TAB",
        skip.x + 10. * scale,
        skip.y + 23. * scale,
        16. * scale,
        WHITE,
        true,
    );
    draw_text(footer, x, top + 567. * scale, 15. * scale, dim);
    let pulse = 0.6 + 0.4 * (get_time() as f32 * 3.).sin();
    draw_rectangle(x, top + 577. * scale, w * 0.18 * pulse, 2. * scale, GOLD);
}

fn palouse_winter_ground(view: Rect) {
    let cell = 88.;
    let minx = ((view.x - 80.) / cell).floor().max(0.) as i32;
    let maxx = ((view.x + view.w + 80.) / cell).ceil().min(36.) as i32;
    let miny = ((view.y - 80.) / cell).floor().max(0.) as i32;
    let maxy = ((view.y + view.h + 80.) / cell).ceil().min(27.) as i32;
    for ix in minx..=maxx {
        for iy in miny..=maxy {
            let seed = (ix * 73 + iy * 137 + ix * iy * 11) % 101;
            if seed % 5 > 1 {
                continue;
            }
            let p = vec2(
                ix as f32 * cell + (seed % 39) as f32,
                iy as f32 * cell + (seed % 41) as f32,
            );
            if !crate::game::stage::field_grass(p) {
                continue;
            }
            let span = 15. + (seed % 33) as f32;
            let width = 3.5 + (seed % 8) as f32;
            for i in 0..5 {
                let t = i as f32 / 4.;
                let x = p.x - span * 0.5 + t * span;
                let y = p.y + (t * 4. + seed as f32).sin() * 5.;
                let opacity = 0.15 + (1. - (t - 0.45).abs()) * 0.23;
                draw_ellipse(
                    x,
                    y,
                    span * (0.13 + 0.11 * t),
                    width * (0.5 + 0.6 * t),
                    (seed % 22) as f32 - 11.,
                    Color::new(0.89, 0.93, 0.96, opacity),
                );
            }
        }
    }
}
fn palouse_snow_roof(l: &crate::game::stage::Landmark) {
    use crate::game::stage::Style;
    let r = l.bounds;
    if matches!(l.style, Style::Tree | Style::Rock) {
        return;
    }
    // Snow only on roof edges, not on facade lettering and glass.
    if l.style == Style::Stadium {
        return;
    }
    for i in 0..8 {
        let p = vec2(r.x + 5. + (r.w - 10.) * i as f32 / 7., r.y + 8.);
        draw_ellipse(
            p.x,
            p.y,
            (r.w / 19.).max(4.),
            3.5 + (i % 3) as f32,
            0.,
            Color::new(0.9, 0.95, 1., 0.70),
        );
    }
    stage_line(
        vec2(r.x + 4., r.y + 5.),
        vec2(r.x + r.w - 4., r.y + 5.),
        3.,
        Color::new(0.94, 0.97, 1., 0.8),
    );
}
fn palouse_snowfall(time: f32) {
    let w = screen_width().max(1.);
    let h = screen_height().max(1.);
    let count = ((w * h / 10500.) as usize).clamp(90, 220);
    for i in 0..count {
        let f = i as f32;
        let near = i % 4 == 0;
        let speed = if near { 76. } else { 36. } + (i % 9) as f32 * 2.;
        let x = (f * 197.37 + time * (19. + (i % 5) as f32 * 4.) + (time * 0.8 + f).sin() * 18.)
            .rem_euclid(w);
        let y = (f * 91.79 + time * speed).rem_euclid(h);
        let r = if near { 1.85 } else { 0.85 } + (i % 3) as f32 * 0.25;
        if near {
            draw_line(x - 2.5, y - 7., x, y, 1.1, Color::new(0.9, 0.95, 1., 0.22));
        }
        draw_circle(
            x,
            y,
            r,
            Color::new(0.95, 0.97, 1., if near { 0.55 } else { 0.35 }),
        );
    }
}

fn palouse_frontback_enemy(enemy: &dyn crate::game::enemy::Enemy) -> bool {
    // Use actual world movement, not player position, so wall detours also face the right way.
    let d = enemy.palouse_heading();
    let kind = enemy.kind();
    if kind.is_boss() || d.y.abs() <= d.x.abs() * 1.12 {
        return false;
    }
    use EnemyKind::*;
    if !matches!(
        kind,
        Husky | WsuPolice | Police | FratGuy | RivalMascot | ScooterRider
    ) {
        return false;
    }
    let v = enemy.visual();
    let r = (kind.radius() * 1.25).max(16.);
    let p = enemy.position();
    let back = d.y < 0.;
    let t = v.stride;
    let gait = if v.moving { t.sin() * r * 0.23 } else { 0. };
    let ink = stage_color(40, 42, 46);
    let skin = stage_color(216, 187, 153);
    let shirt = match kind {
        Husky => stage_color(93, 46, 144),
        RivalMascot => stage_color(171, 134, 38),
        ScooterRider | FratGuy => stage_color(162, 53, 54),
        Police | WsuPolice => stage_color(49, 67, 100),
        _ => stage_color(132, 91, 61),
    };
    let animal = matches!(kind, Coyote | WildBoar | Moose | Bear | Squirrel);
    draw_ellipse(
        p.x,
        p.y + r * 0.60,
        r * 0.80,
        r * 0.24,
        0.,
        Color::new(0.08, 0.10, 0.12, 0.3),
    );
    if kind == ScooterRider {
        draw_ellipse(p.x, p.y + r * 0.48, r * 0.22, r * 0.44, 0., ink);
        draw_line(p.x, p.y + r * 0.5, p.x, p.y - r * 0.15, 4., LIGHTGRAY);
    }
    for i in [-1., 1.] {
        let x = p.x + i * r * 0.30;
        let yy = p.y + r * 0.62 + i * gait * if animal { 0.6 } else { 1. };
        fx_line(vec2(x, p.y + r * 0.02), vec2(x, yy), r * 0.22, shirt);
        draw_ellipse(x, yy, r * 0.17, r * 0.13, 0., ink);
    }
    draw_ellipse(p.x, p.y - r * 0.13, r * 0.53, r * 0.51, 0., ink);
    draw_ellipse(p.x, p.y - r * 0.13, r * 0.48, r * 0.46, 0., shirt);
    for side in [-1., 1.] {
        let q = p + vec2(side * r * 0.51, -r * 0.12 + side * gait * 0.75);
        draw_ellipse(q.x, q.y, r * 0.15, r * 0.30, side * 12., shirt);
        draw_circle(
            q.x,
            q.y + r * 0.20,
            r * 0.12,
            if kind == Husky { WHITE } else { skin },
        );
    }
    let head = p - vec2(0., r * 0.74);
    let face = if kind == Husky {
        stage_color(138, 149, 164)
    } else if animal {
        shirt
    } else {
        skin
    };
    if kind == Husky || animal {
        for side in [-1., 1.] {
            draw_triangle(
                head + vec2(side * r * 0.40, -r * 0.12),
                head + vec2(side * r * 0.32, -r * 0.67),
                head + vec2(side * r * 0.07, -r * 0.30),
                ink,
            );
        }
    }
    draw_ellipse(head.x, head.y, r * 0.42, r * 0.37, 0., ink);
    draw_ellipse(head.x, head.y, r * 0.37, r * 0.32, 0., face);
    if !back {
        for side in [-1., 1.] {
            draw_circle(head.x + side * r * 0.13, head.y - r * 0.02, r * 0.045, ink);
        }
        if kind == Husky || animal {
            draw_ellipse(head.x, head.y + r * 0.15, r * 0.19, r * 0.13, 0., WHITE);
            draw_circle(head.x, head.y + r * 0.10, r * 0.07, ink);
        }
        if kind == Husky {
            draw_text("W", p.x - r * 0.15, p.y + r * 0.05, r * 0.44, GOLD);
        }
    } else if kind == Husky {
        draw_text("W", p.x - r * 0.15, p.y + r * 0.05, r * 0.44, GOLD);
    }
    if matches!(kind, Police | WsuPolice | ScooterRider) {
        draw_ellipse(head.x, head.y - r * 0.22, r * 0.39, r * 0.16, 0., shirt);
    }
    if kind == ScooterRider {
        let yy = p.y - r * 0.05;
        fx_line(
            vec2(p.x - r * 0.40, yy),
            vec2(p.x + r * 0.40, yy),
            3.,
            LIGHTGRAY,
        );
        draw_circle(p.x, p.y + r * 0.40, 4., if back { RED } else { YELLOW });
    }
    true
}

fn character_rect(i: usize) -> Rect {
    menu_rect(if i == 0 { 49. } else { 759. }, 395., 192., 32.)
}
pub fn menu_character_click() -> Option<bool> {
    if !is_mouse_button_pressed(MouseButton::Left) {
        return None;
    }
    if menu_hover(character_rect(0)) {
        Some(false)
    } else if menu_hover(character_rect(1)) {
        Some(true)
    } else {
        None
    }
}
fn menu_duration_rect(i: usize) -> Rect {
    menu_rect(260. + i as f32 * 165., 395., 150., 32.)
}
pub fn menu_duration_click() -> Option<u32> {
    if !is_mouse_button_pressed(MouseButton::Left) {
        return None;
    }
    [5, 10, 15]
        .into_iter()
        .enumerate()
        .find_map(|(i, n)| menu_hover(menu_duration_rect(i)).then_some(n))
}

// PALOUSE_V019: optional installed system fonts; portable fallback is macroquad default.
thread_local! {
    static PALOUSE_FONTS:std::cell::RefCell<(Option<Font>,Option<Font>)>=std::cell::RefCell::new((None,None));
    static PALOUSE_SCENERY_SEED:std::cell::Cell<u32>=std::cell::Cell::new(1);
    static PALOUSE_LIGHT:std::cell::Cell<u8>=std::cell::Cell::new(0);
}
pub fn load_palouse_fonts() {
    let title = load_ttf_font_from_bytes(include_bytes!(
        "../assets/fonts/DejaVuSansCondensed-Bold.ttf"
    ))
    .ok();
    let body =
        load_ttf_font_from_bytes(include_bytes!("../assets/fonts/DejaVuSansCondensed.ttf")).ok();
    PALOUSE_FONTS.with(|fonts| *fonts.borrow_mut() = (title, body));
}

pub fn release_palouse_fonts() {
    PALOUSE_FONTS.with(|fonts| *fonts.borrow_mut() = (None, None));
}
fn palouse_text(text: &str, x: f32, y: f32, size: f32, color: Color, title: bool) {
    PALOUSE_FONTS.with(|f| {
        let f = f.borrow();
        let font = if title { f.0.as_ref() } else { f.1.as_ref() };
        draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font,
                font_size: size.round().clamp(1., 65535.) as u16,
                color,
                ..Default::default()
            },
        );
    });
}
pub fn palouse_new_lighting() {
    PALOUSE_LIGHT.with(|l| l.set(macroquad::rand::gen_range(0, 4)));
    PALOUSE_SCENERY_SEED.with(|s| s.set(macroquad::rand::gen_range(1u32, 1000000)));
}
fn palouse_lighting_name() -> &'static str {
    PALOUSE_LIGHT.with(|l| ["Morning", "Dawn", "Sunset", "Night"][l.get() as usize])
}
fn palouse_lighting_overlay() {
    let tint = PALOUSE_LIGHT.with(|l| match l.get() {
        0 => Color::new(0.17, 0.22, 0.28, 0.10),
        1 => Color::new(0.22, 0.24, 0.39, 0.19),
        2 => Color::new(0.37, 0.18, 0.12, 0.20),
        _ => Color::new(0.045, 0.085, 0.19, 0.36),
    });
    draw_rectangle(0., 0., screen_width(), screen_height(), tint);
}
fn palouse_upgrade_geometry() -> (f32, f32, f32, f32, f32) {
    let sw = screen_width();
    let sh = screen_height();
    let scale = ((sw - 32.) / 1100.).min(sh / 680.).clamp(0.22, 1.5);
    let w = (sw - 32.).min(1100. * scale);
    let x = (sw - w) * 0.5;
    let top = (sh - 640. * scale).max(12.) * 0.5;
    (x, top, w, scale, 8. * scale)
}
fn palouse_skip_rect() -> Rect {
    let (x, top, w, scale, _) = palouse_upgrade_geometry();
    Rect::new(
        x + w - 175. * scale,
        top + 595. * scale,
        175. * scale,
        34. * scale,
    )
}
pub fn palouse_skip_click() -> bool {
    is_mouse_button_pressed(MouseButton::Left) && menu_hover(palouse_skip_rect())
}
fn shop_card(id: usize, x: f32, top: f32, width: f32, scale: f32, gap: f32) -> Rect {
    use crate::game::arsenal::PalouseLoadout;
    let (slot, columns, base) = if PalouseLoadout::is_ranged(id) {
        (if id < 8 { id } else { id - 8 }, 5, 146.)
    } else {
        (id - 8, 4, 363.)
    };
    let card_width = (width - (columns - 1) as f32 * gap) / columns as f32;
    Rect::new(
        x + (slot % columns) as f32 * (card_width + gap),
        top + (base + (slot / columns) as f32 * 90.) * scale,
        card_width,
        78. * scale,
    )
}

pub fn palouse_upgrade_click(game: &Game) -> Option<crate::game::Upgrade> {
    use crate::game::Upgrade;
    if game.pending_upgrades() == 0 || !is_mouse_button_pressed(MouseButton::Left) {
        return None;
    }
    let (x, top, w, scale, gap) = palouse_upgrade_geometry();
    let cw = (w - 3. * gap) / 4.;
    for (i, u) in [
        Upgrade::Damage,
        Upgrade::AttackSpeed,
        Upgrade::MovementSpeed,
        Upgrade::Regeneration,
    ]
    .into_iter()
    .enumerate()
    {
        if menu_hover(Rect::new(
            x + i as f32 * (cw + gap),
            top + 66. * scale,
            cw,
            38. * scale,
        )) {
            return Some(u);
        }
    }
    (0..crate::game::arsenal::PALOUSE_ABILITIES.len()).find_map(|id| {
        (game.palouse_loadout().can_choose(id) && menu_hover(shop_card(id, x, top, w, scale, gap)))
            .then_some(Upgrade::PalouseAbility(id as u8))
    })
}

fn palouse_building_finish(l: &crate::game::stage::Landmark, stage: crate::game::stage::Stage) {
    use crate::game::stage::{Stage, Style};
    if l.name.is_empty()
        || matches!(
            l.style,
            Style::Tree | Style::Rock | Style::Stadium | Style::Silo
        )
    {
        return;
    }
    let r = l.bounds;
    let (x, y, w, h) = (r.x, r.y, r.w, r.h);
    let n = l.name;
    let hash = n
        .bytes()
        .fold(17u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let trim = stage_color(211, 202, 183);
    let shade = stage_color(50, 62, 70);
    // Roof hardware, stepped parapets, vents, and separate glazing for each building type.
    if matches!(
        l.style,
        Style::Academic | Style::Library | Style::Shop | Style::Glass | Style::Flatiron
    ) {
        let roof = if l.style == Style::Glass {
            stage_color(116, 130, 136)
        } else {
            stage_color(92, 94, 91)
        };
        for i in 0..(2 + hash % 3) {
            let xx = x + w * (0.12 + i as f32 * 0.17);
            let yy = y + h * (0.12 + 0.06 * (i % 2) as f32);
            let a = (w * 0.09).max(8.);
            let b = (h * 0.08).max(6.);
            stage_rect(
                Rect::new(xx + 3., yy + 4., a, b),
                Color::new(0.04, 0.06, 0.08, 0.3),
            );
            stage_rect(Rect::new(xx, yy, a, b), roof);
            draw_rectangle_lines(xx, yy, a, b, 1.2, trim);
            for j in 1..4 {
                stage_line(
                    vec2(xx + j as f32 * a / 4., yy),
                    vec2(xx + j as f32 * a / 4., yy + b),
                    1.,
                    shade,
                );
            }
        }
        stage_line(vec2(x + 4., y + 4.), vec2(x + w - 4., y + 4.), 3., trim);
    }
    if stage == Stage::Downtown && matches!(l.style, Style::Shop | Style::Shiki | Style::Flatiron) {
        let color = if n.contains("Rico") {
            stage_color(41, 83, 61)
        } else if n.contains("Audian") {
            stage_color(129, 39, 48)
        } else if n.contains("Shiki") {
            stage_color(156, 33, 44)
        } else {
            [
                stage_color(92, 113, 123),
                stage_color(153, 111, 67),
                stage_color(75, 96, 77),
            ][hash as usize % 3]
        };
        for i in 0..5 {
            let xx = x + w * (0.08 + i as f32 * 0.18);
            stage_rect(
                Rect::new(xx, y + h * 0.72, w * 0.14, h * 0.17),
                stage_color(58, 87, 100),
            );
            draw_rectangle_lines(xx, y + h * 0.72, w * 0.14, h * 0.17, 1.8, trim);
            stage_line(
                vec2(xx + w * 0.07, y + h * 0.72),
                vec2(xx + w * 0.07, y + h * 0.89),
                1.,
                trim,
            );
            draw_circle(xx + w * 0.10, y + h * 0.75, 2., GOLD);
        }
        stage_rect(Rect::new(x + 6., y + h * 0.63, w - 12., 6.), color);
    }
    if stage == Stage::Campus
        && (n.contains("Thompson")
            || n.contains("Bryan")
            || n.contains("Honors")
            || n.contains("Stevens"))
    {
        for i in 0..6 {
            let xx = x + w * (0.10 + i as f32 * 0.15);
            let yy = y + h * 0.68;
            draw_circle(xx, yy, 5., trim);
            draw_rectangle(xx - 5., yy, 10., h * 0.15, trim);
            draw_circle(xx, yy, 3.4, shade);
            draw_rectangle(xx - 3.4, yy, 6.8, h * 0.13, shade);
        }
        for frac in [0.58, 0.91] {
            stage_line(
                vec2(x + 3., y + h * frac),
                vec2(x + w - 3., y + h * frac),
                3.,
                trim,
            );
        }
    }
    if n.contains("CUB") {
        for i in 0..9 {
            let xx = x + w * (0.06 + i as f32 * 0.1);
            stage_line(vec2(xx, y + h * 0.67), vec2(xx, y + h * 0.92), 1.6, trim);
        }
        for i in 0..4 {
            stage_line(
                vec2(x + w * 0.34, y + h + 3. + i as f32 * 4.),
                vec2(x + w * 0.66, y + h + 3. + i as f32 * 4.),
                2.,
                GRAY,
            );
        }
    }
    if n.contains("Visitor Center") {
        let q = vec2(x + w * 0.12, y + h * 0.26);
        for i in 0..5 {
            stage_line(
                q + vec2(0., i as f32 * 7.),
                q + vec2(w * 0.13, i as f32 * 7.),
                2.,
                trim,
            );
        }
        stage_line(q, q + vec2(0., -h * 0.12), 4., trim);
    }
    // Snow settles unevenly on outer ledges; occasional warm windows at dusk/night.
    if !matches!(l.style, Style::Barn | Style::Farmhouse) {
        for i in 0..6 {
            let xx = x + w * (0.08 + i as f32 * 0.16);
            let yy = y + h * 0.52;
            draw_ellipse(xx, yy, w * 0.055, 2.5, 0., Color::new(0.89, 0.94, 1., 0.56));
        }
    }
    let dark = PALOUSE_LIGHT.with(|v| v.get() >= 2);
    if dark {
        for i in 0..5 {
            if (hash + i) % 3 == 0 {
                let xx = x + w * (0.12 + i as f32 * 0.18);
                let yy = y + h * 0.78;
                draw_rectangle(xx - 4., yy - 5., 8., 10., Color::new(1., 0.76, 0.38, 0.78));
            }
        }
    }
}
fn palouse_quadruped(e: &dyn crate::game::enemy::Enemy) -> bool {
    use EnemyKind::*;
    let k = e.kind();
    if !matches!(k, Squirrel | Coyote | WildBoar | Moose | Bear) {
        return false;
    }
    let v = e.visual();
    let r = (k.radius() * 1.25).max(16.);
    let p = e.position();
    let d = e.palouse_heading().try_normalize().unwrap_or(Vec2::X);
    let side = vec2(-d.y, d.x);
    let angle = d.y.atan2(d.x).to_degrees();
    let lift = v.lift * r * 0.65;
    if k == Squirrel {
        palouse_squirrel(e, p, d, side, angle, r);
        return true;
    }
    let body = match k {
        Squirrel => stage_color(155, 104, 62),
        Coyote => stage_color(174, 145, 98),
        WildBoar => stage_color(104, 77, 65),
        Moose => stage_color(116, 73, 46),
        _ => stage_color(95, 63, 45),
    };
    let ink = stage_color(45, 34, 28);
    let light = stage_color(211, 182, 139);
    let center = p - vec2(0., lift);
    draw_ellipse(
        p.x,
        p.y + 3.,
        r * 0.85,
        r * 0.37,
        angle,
        Color::new(0.08, 0.08, 0.10, 0.35),
    );
    for (i, along) in [-0.45, 0.46].into_iter().enumerate() {
        for (j, sign) in [-1., 1.].into_iter().enumerate() {
            let stride = if v.moving {
                (v.stride + ((i + j) % 2) as f32 * std::f32::consts::PI).sin() * r * 0.29
            } else {
                0.
            };
            let hip = center + d * r * along + side * sign * r * 0.29;
            let foot = hip + side * sign * r * 0.21 + d * stride + vec2(0., r * 0.26);
            fx_line(hip, foot, r * 0.17, ink);
            draw_ellipse(foot.x, foot.y, r * 0.16, r * 0.10, angle, body);
        }
    }
    if k == Squirrel {
        let q = center - d * r * 0.91;
        draw_ellipse(q.x, q.y, r * 0.62, r * 0.31, angle + 22., ink);
        draw_ellipse(q.x, q.y, r * 0.55, r * 0.25, angle + 22., body);
    } else {
        let a = center - d * r * 0.65;
        fx_line(
            a,
            a - d * r * 0.45 + side * (v.stride.sin() * r * 0.12),
            r * 0.11,
            body,
        );
    }
    draw_ellipse(center.x, center.y, r * 0.80, r * 0.43, angle, ink);
    draw_ellipse(center.x, center.y, r * 0.73, r * 0.37, angle, body);
    let head = center + d * r * 0.73;
    draw_ellipse(head.x, head.y, r * 0.38, r * 0.30, angle, ink);
    draw_ellipse(head.x, head.y, r * 0.32, r * 0.25, angle, body);
    let nose = head + d * r * 0.27;
    draw_ellipse(nose.x, nose.y, r * 0.21, r * 0.16, angle, light);
    draw_circle(
        nose.x + d.x * r * 0.15,
        nose.y + d.y * r * 0.15,
        r * 0.075,
        ink,
    );
    for sign in [-1., 1.] {
        let ear = head - d * r * 0.19 + side * sign * r * 0.23;
        draw_triangle(
            ear,
            ear - d * r * 0.25 + side * sign * r * 0.16,
            ear + d * r * 0.09 + side * sign * r * 0.09,
            ink,
        );
        let eye = head + d * r * 0.09 + side * sign * r * 0.18;
        draw_circle(eye.x, eye.y, r * 0.055, ink);
        if k == Moose {
            let a = ear + side * sign * r * 0.48;
            fx_line(ear, a, 3., light);
            for j in 0..3 {
                fx_line(
                    a - d * r * j as f32 * 0.12,
                    a + side * sign * r * 0.20 - d * r * j as f32 * 0.12,
                    2.,
                    light,
                );
            }
        }
        if k == WildBoar {
            let a = nose + side * sign * r * 0.12;
            draw_triangle(a, a + d * r * 0.2, a + side * sign * r * 0.13, WHITE);
        }
    }
    true
}
fn palouse_ability_detail(game: &Game) {
    for fx in game.palouse_loadout().effects() {
        let p = fx.position();
        let t = fx.progress();
        let c = palouse_ability_color(fx.id);
        let r = fx.radius;
        let alpha = (1. - t).clamp(0., 1.);
        let col = |a: f32| Color::new(c.r, c.g, c.b, a.clamp(0., 1.));
        if fx.phase == 0 {
            let d = (fx.center - fx.from).normalize_or_zero();
            let n = vec2(-d.y, d.x);
            let v = 1. - t;
            for j in 0..5 {
                let a = p - d * (10. + j as f32 * 8.) * (0.5 + v);
                let b = a - n * (3. + j as f32 * 0.8);
                fx_line(a + n * 3., b, 1.4, col(v * 0.60));
            }
            continue;
        }
        let expand = 1. - (1. - t) * (1. - t);
        match fx.id {
            0 | 3 => {
                for j in 0..16 {
                    let a = j as f32 * 2.399;
                    let d = vec2(a.cos(), a.sin());
                    let q = p + d * r * expand * (0.35 + 0.65 * (j % 4) as f32 / 3.);
                    draw_ellipse(
                        q.x,
                        q.y,
                        5. + t * 7.,
                        3. + t * 3.,
                        a.to_degrees(),
                        Color::new(0.50, 0.39, 0.26, alpha * 0.45),
                    );
                    draw_circle(q.x, q.y, 2.5, Color::new(1., 0.72, 0.28, alpha));
                }
            }
            1 | 4 => {
                for j in 0..10 {
                    let a = j as f32 * 0.628;
                    let d = vec2(a.cos(), a.sin());
                    let n = vec2(-d.y, d.x);
                    let q = p + d * r * expand;
                    let m =
                        p + d * r * expand * 0.54 + n * (j as f32 * 2.3 + fx.age * 17.).sin() * 16.;
                    fx_line(p, m, 4., col(alpha * 0.3));
                    fx_line(m, q, 2., col(alpha));
                    fx_line(m, q, 0.7, Color::new(1., 1., 1., alpha));
                }
            }
            2 | 5 => {
                for j in 0..9 {
                    let a = j as f32 * 0.698;
                    let d = vec2(a.cos(), a.sin());
                    let q = p + d * r * expand;
                    let n = vec2(-d.y, d.x);
                    draw_triangle(
                        q + d * 8.,
                        q - d * 6. + n * 4.,
                        q - d * 6. - n * 4.,
                        col(alpha),
                    );
                }
            }
            6 => {
                for j in 0..8 {
                    let a = j as f32 * 0.785;
                    let q = p + vec2(a.cos(), a.sin()) * r * 0.64;
                    draw_ellipse(q.x, q.y, 9., 4., a.to_degrees(), col(0.18 * alpha));
                    draw_circle(q.x - 2., q.y - 2., 2., col(0.7 * alpha));
                }
            }
            7 => {
                if fx.phase == 4 {
                    for j in 0..8 {
                        let a = j as f32 * 0.785 + fx.age * 3.;
                        let q = p + vec2(a.cos(), a.sin()) * r * 0.65;
                        draw_circle(q.x, q.y, 2.5, Color::new(0.9, 0.97, 1., alpha));
                    }
                }
            }
            8 | 11 => {
                let a = expand * std::f32::consts::TAU;
                for j in 0..3 {
                    let th = a - j as f32 * 0.26;
                    let d = vec2(th.cos(), th.sin());
                    let n = vec2(-d.y, d.x);
                    let q = p + d * r * 0.90;
                    draw_triangle(q + n * 19., q + d * 7., q - n * 22., col(alpha * 0.8));
                    draw_triangle(
                        q + n * 14.,
                        q + d * 3.,
                        q - n * 10.,
                        Color::new(1., 0.97, 0.87, alpha * 0.8),
                    );
                }
            }
            9 => {
                for j in 0..12 {
                    let a = j as f32 * 0.524;
                    let d = vec2(a.cos(), a.sin());
                    let q = p + d * r * expand;
                    fx_line(
                        p + d * r * expand * 0.3,
                        q,
                        2.,
                        Color::new(0.36, 0.25, 0.17, alpha),
                    );
                    draw_poly(
                        q.x,
                        q.y,
                        4,
                        4. + alpha * 6.,
                        a.to_degrees(),
                        col(alpha * 0.75),
                    );
                }
            }
            12 | 15 => {
                for j in 0..24 {
                    let a = j as f32 * 0.262;
                    let d = vec2(a.cos(), a.sin());
                    let q = p + d * r * expand;
                    draw_triangle(
                        q + d * (5. + alpha * 10.),
                        q - d * 8. + vec2(-d.y, d.x) * 5.,
                        q - d * 8. - vec2(-d.y, d.x) * 5.,
                        col(alpha),
                    );
                    draw_circle(q.x, q.y, 3. + alpha * 4., col(alpha * 0.7));
                }
            }
            13 => {
                for j in 0..16 {
                    let a = j as f32 * 0.393;
                    let d = vec2(a.cos(), a.sin());
                    let n = vec2(-d.y, d.x);
                    let q = p + d * r * expand;
                    let mid = p + d * r * expand * 0.55 + n * (fx.age * 35. + a).sin() * 16.;
                    fx_line(p, mid, 2., col(alpha));
                    fx_line(mid, q, 3., col(alpha));
                }
            }
            14 => {
                for j in 0..20 {
                    let a = j as f32 * 0.314 + fx.age * 8.;
                    let d = vec2(a.cos(), a.sin());
                    let q = p + d * r * (0.3 + expand * 0.7);
                    draw_ellipse(q.x, q.y, 7., 2., a.to_degrees() + 45., col(alpha));
                }
            }
            10 => {
                for j in 0..16 {
                    let a = j as f32 * 0.393 + fx.age * 0.45;
                    let q = p + vec2(a.cos(), a.sin()) * r * (0.62 + 0.15 * (j % 3) as f32);
                    draw_poly(
                        q.x,
                        q.y,
                        4,
                        4. + 2. * (j % 3) as f32,
                        45.,
                        col(0.55 + alpha * 0.2),
                    );
                    draw_circle(q.x, q.y, 1.5, WHITE);
                }
            }
            _ => {}
        }
    }
}

// COMPANIONS V020: shared portraits and world sprites, with unique silhouettes.
fn companion_card(i: usize) -> Rect {
    menu_rect(84. + i as f32 * 209., 452., 202., 91.)
}
pub fn menu_companion_click() -> Option<crate::game::CompanionKind> {
    use crate::game::CompanionKind::{Butch, CougarCub, CrimsonHawk, Fox};
    if !is_mouse_button_pressed(MouseButton::Left) {
        return None;
    }
    [Fox, Butch, CrimsonHawk, CougarCub]
        .into_iter()
        .enumerate()
        .find_map(|(i, k)| menu_hover(companion_card(i)).then_some(k))
}
fn draw_companion_cards(game: &Game, time: f32, scale: f32) {
    use crate::game::CompanionKind::*;
    menu_label("CHOOSE ONE COMPANION", 500., 445., 18., GOLD);
    for (i, kind) in [Fox, Butch, CrimsonHawk, CougarCub].into_iter().enumerate() {
        let r = companion_card(i);
        let selected = kind == game.companion_kind();
        let hover = menu_hover(r);
        menu_fill(
            r,
            if selected {
                stage_color(102, 37, 53)
            } else if hover {
                stage_color(65, 77, 82)
            } else {
                stage_color(33, 46, 54)
            },
        );
        draw_rectangle_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            if selected { 3. * scale } else { 1.5 * scale },
            if selected { GOLD } else { LIGHTGRAY },
        );
        let center = vec2(r.x + 33. * scale, r.y + 52. * scale);
        draw_companion_portrait(kind, center - vec2(0., 4. * scale), 28. * scale, time);
        let x = 84. + i as f32 * 209. + 133.;
        menu_label(kind.name(), x, 475., 19., WHITE);
        menu_label(
            match kind {
                Fox => "Swift pounce",
                Butch => "Area sweep",
                CrimsonHawk => "Aerial strike",
                CougarCub => "Paw shockwave",
                _ => "",
            },
            x,
            496.,
            13.,
            LIGHTGRAY,
        );
        menu_label(
            if selected { "SELECTED" } else { "CLICK" },
            x,
            523.,
            15.,
            if selected { GOLD } else { WHITE },
        );
    }
}
fn draw_companion_sprite(
    kind: crate::game::CompanionKind,
    p: Vec2,
    heading: Vec2,
    stride: f32,
    moving: bool,
    lift: f32,
    r: f32,
) {
    use crate::game::CompanionKind::*;
    if kind == None {
        return;
    }
    if kind == CrimsonHawk {
        draw_crimson_hawk(p, heading, stride, r * 0.48, 0.);
        return;
    }
    if kind == CougarCub {
        draw_extra_ally(p, heading, stride, r);
        return;
    }
    let d = if heading.length_squared() > 0.1 {
        heading.normalize_or_zero()
    } else {
        Vec2::X
    };
    let n = vec2(-d.y, d.x);
    let a = d.y.atan2(d.x).to_degrees();
    let ink = stage_color(48, 34, 35);
    let cream = stage_color(248, 225, 191);
    let orange = stage_color(209, 111, 46);
    let crimson = stage_color(166, 36, 58);
    let fur = stage_color(172, 135, 94);
    let q = p - vec2(0., lift * r * 0.8);
    let gait = if moving { stride.sin() * r * 0.25 } else { 0. };
    draw_ellipse(
        p.x,
        p.y + r * 0.32,
        r * 0.75,
        r * 0.27,
        0.,
        Color::new(0.04, 0.07, 0.08, 0.35),
    );
    if kind == Fox {
        let tail = q - d * r * 0.93 + n * (stride * 0.6).sin() * r * 0.12;
        let tip = tail - d * r * 0.52;
        draw_ellipse(tail.x, tail.y, r * 0.62, r * 0.23, a, ink);
        draw_ellipse(tail.x, tail.y, r * 0.55, r * 0.19, a, orange);
        draw_ellipse(tip.x, tip.y, r * 0.22, r * 0.16, a, cream);
        for (i, x) in [-0.48, 0.49].into_iter().enumerate() {
            for (j, side) in [-1., 1.].into_iter().enumerate() {
                let hip = q + d * r * x + n * side * r * 0.26;
                let step = if (i + j) % 2 == 0 { gait } else { -gait };
                let foot = hip + d * step + n * side * r * 0.18 + vec2(0., r * 0.18);
                fx_line(hip, foot, r * 0.15, ink);
                draw_ellipse(foot.x, foot.y, r * 0.11, r * 0.08, a, cream);
            }
        }
        draw_ellipse(q.x, q.y, r * 0.79, r * 0.38, a, ink);
        draw_ellipse(q.x, q.y, r * 0.72, r * 0.32, a, orange);
        let h = q + d * r * 0.68;
        draw_ellipse(h.x, h.y, r * 0.35, r * 0.29, a, ink);
        draw_ellipse(h.x, h.y, r * 0.30, r * 0.24, a, orange);
        for side in [-1., 1.] {
            let e = h + n * side * r * 0.21;
            draw_triangle(
                e - d * r * 0.20,
                e - d * r * 0.42 + n * side * r * 0.20,
                e + d * r * 0.12,
                ink,
            );
            draw_triangle(
                e - d * r * 0.15,
                e - d * r * 0.30 + n * side * r * 0.12,
                e + d * r * 0.05,
                orange,
            );
            let eye = h + d * r * 0.10 + n * side * r * 0.16;
            draw_circle(eye.x, eye.y, r * 0.046, ink);
        }
        let nose = h + d * r * 0.29;
        draw_ellipse(nose.x, nose.y, r * 0.22, r * 0.13, a, cream);
        let tip = nose + d * r * 0.17;
        draw_circle(tip.x, tip.y, r * 0.075, ink);
        let scarf = q + d * r * 0.38;
        fx_line(
            scarf + n * r * 0.28,
            scarf - n * r * 0.28,
            r * 0.13,
            crimson,
        );
        let knot = scarf - n * r * 0.30;
        fx_line(knot, knot - d * r * 0.30, r * 0.13, crimson);
    } else {
        // Butch is a bipedal cougar mascot in a crimson jersey, not a wild cougar.
        let facing = if d.x < 0. { -1. } else { 1. };
        let s = CampusSprite { base: q, r, facing };
        let step = gait / r;
        for (x, k) in [(-0.27, step), (0.27, -step)] {
            s.line(x, 0.16, x + k, 0.66, 0.24, fur);
            s.oval(x + k + 0.08, 0.67, 0.22, 0.11, ink);
            s.oval(x + k + 0.08, 0.65, 0.17, 0.075, cream);
        }
        s.line(-0.42, -0.22, -0.65 - step, 0.15, 0.24, fur);
        s.circle(-0.65 - step, 0.15, 0.14, cream);
        s.line(0.42, -0.22, 0.68 + step, 0.13, 0.24, fur);
        s.circle(0.68 + step, 0.13, 0.15, cream);
        s.oval(0., -0.17, 0.52, 0.53, ink);
        s.oval(0., -0.17, 0.46, 0.47, crimson);
        s.line(-0.39, 0.12, 0.39, 0.12, 0.075, cream);
        let badge = s.p(0., -0.12);
        draw_text(
            "WSU",
            badge.x - r * 0.32,
            badge.y + r * 0.11,
            r * 0.33,
            WHITE,
        );
        for x in [-0.36, 0.36] {
            s.circle(x, -1.19, 0.19, ink);
            s.circle(x, -1.19, 0.145, fur);
            s.circle(x, -1.19, 0.074, cream);
        }
        s.oval(0., -0.88, 0.54, 0.45, ink);
        s.oval(0., -0.88, 0.49, 0.40, fur);
        if d.y < -0.6 {
            s.oval(0., -0.84, 0.40, 0.30, fur);
        } else {
            s.oval(0.02, -0.72, 0.31, 0.19, cream);
            s.circle(0.05, -0.79, 0.095, ink);
            for x in [-0.19, 0.19] {
                s.circle(x, -0.95, 0.085, cream);
                s.circle(x, -0.95, 0.044, ink);
            }
            s.line(-0.07, -0.64, 0.15, -0.64, 0.04, ink);
        }
        s.line(-0.35, 0.16, -0.73, 0.05, 0.12, fur);
    }
}
fn draw_active_companion(game: &Game) {
    use crate::game::CompanionKind;
    use crate::game::CompanionKind::Fox;
    let kind = game.companion_kind();
    if kind == CompanionKind::None {
        return;
    }
    let ally = game.companion();
    let p = ally.position();
    let stats = crate::game::CompanionStats::for_level(kind, game.companion_level());
    if kind == CompanionKind::CrimsonHawk {
        if let Some((impact, heading, t)) = ally.attack_effect() {
            let dive = (std::f32::consts::PI * t).sin().max(0.);
            let target = p.lerp(impact, dive);
            let travel = if t < 0.5 { heading } else { -heading };
            draw_crimson_hawk(target, travel, ally.stride(), 11.5, dive);
            for i in -1..=1 {
                let n = vec2(-heading.y, heading.x);
                let start = impact - heading * (8. + t * 20.) + n * (i as f32) * 5.;
                fx_line(
                    start,
                    start + heading * 16.,
                    2.4,
                    Color::new(0.98, 0.80, 0.49, 1. - t),
                );
            }
        } else {
            draw_crimson_hawk(p, ally.heading(), ally.stride(), 11.5, 0.);
        }
        return;
    }
    if let Some((center, dir, t)) = ally.attack_effect() {
        let alpha = 1. - t;
        if kind == Fox {
            let n = vec2(-dir.y, dir.x);
            for i in 0..3 {
                let start = center - dir * 10. + n * (i as f32 - 1.) * 7.;
                let end = start + dir * (23. + t * 10.);
                fx_line(
                    start,
                    end,
                    3. * alpha + 0.5,
                    Color::new(1., 0.75, 0.39, alpha),
                );
            }
        } else {
            let radius = stats.radius * (0.35 + 0.65 * t);
            draw_circle_lines(
                center.x,
                center.y,
                radius,
                4. * alpha + 1.,
                Color::new(0.85, 0.18, 0.28, alpha),
            );
            for i in 0..12 {
                let a = i as f32 * 0.524;
                let q = center + vec2(a.cos(), a.sin()) * radius;
                draw_poly(
                    q.x,
                    q.y,
                    4,
                    3. + alpha * 3.,
                    a.to_degrees(),
                    Color::new(1., 0.78, 0.42, alpha),
                );
            }
        }
    }
    draw_companion_sprite(
        kind,
        p,
        ally.heading(),
        ally.stride(),
        ally.moving(),
        ally.pounce_lift(),
        if kind == Fox { 19. } else { 24. },
    );
    let label = format!("{} Lv.{}", kind.name(), game.companion_level());
    let m = measure_text(&label, std::option::Option::None, 14, 1.);
    let y = p.y - 39.;
    draw_rectangle(
        p.x - m.width * 0.5 - 3.,
        y - 12.,
        m.width + 6.,
        16.,
        Color::new(0.04, 0.07, 0.1, 0.73),
    );
    draw_text(&label, p.x - m.width * 0.5, y, 14., GOLD);
}

// V021: world-space snow has a ground location and an altitude, rather than being a screen overlay.
fn palouse_world_snow(view: Rect, time: f32) {
    let cell = 76.;
    let x0 = ((view.x - 180.) / cell).floor() as i32;
    let x1 = ((view.x + view.w + 180.) / cell).ceil() as i32;
    let y0 = ((view.y - 180.) / cell).floor() as i32;
    let y1 = ((view.y + view.h + 180.) / cell).ceil() as i32;
    for iy in y0..=y1 {
        for ix in x0..=x1 {
            let seed = (ix as u32).wrapping_mul(374761393) ^ (iy as u32).wrapping_mul(668265263);
            let seed = seed.wrapping_mul(1274126177);
            for layer in 0..2 {
                let f = (seed % 1009) as f32 / 1009.;
                let age = (f + time * (0.18 + layer as f32 * 0.05) + layer as f32 * 0.49).fract();
                let base = vec2(
                    ix as f32 * cell + (seed % 57) as f32,
                    iy as f32 * cell + ((seed >> 11) % 57) as f32,
                );
                let height = (1. - age) * (95. + layer as f32 * 55.);
                let p = base + vec2(age * 21. + (time + f * 11.).sin() * 5., -height);
                let opacity = (age * 8.).min(1.) * ((1. - age) * 12.).min(1.);
                let radius = 0.85 + layer as f32 * 0.62;
                if age > 0.78 {
                    draw_ellipse(
                        base.x + 21.,
                        base.y,
                        2.,
                        0.9,
                        0.,
                        Color::new(0.30, 0.37, 0.45, (1. - age) * 0.22),
                    );
                }
                draw_circle(
                    p.x,
                    p.y,
                    radius,
                    Color::new(0.94, 0.98, 1., opacity * (0.48 + layer as f32 * 0.15)),
                );
            }
        }
    }
}

// Distinct facades based on the photographed landmark materials and proportions.

fn palouse_squirrel(
    e: &dyn crate::game::enemy::Enemy,
    p: Vec2,
    d: Vec2,
    side: Vec2,
    angle: f32,
    r: f32,
) {
    let v = e.visual();
    let lift = v.lift * r * 0.55;
    let center = p - vec2(0., lift);
    let ink = stage_color(64, 39, 28);
    let brown = stage_color(155, 93, 51);
    let russet = stage_color(179, 116, 66);
    let cream = stage_color(235, 211, 174);
    let q = |x: f32, y: f32| center + d * (r * x) + side * (r * y);
    draw_ellipse(
        p.x,
        p.y + 4.,
        r * 0.82,
        r * 0.36,
        angle,
        Color::new(0.04, 0.05, 0.06, 0.32),
    );
    // Bushy, lifted curved tail made of layered lobes instead of a flat oval.
    for i in 0..9 {
        let t = i as f32 / 8.;
        let a = q(-0.53 - t * 0.88, 0.18 + (t * 2.7).sin() * 0.38) - vec2(0., r * t * 0.32);
        let rr = r * (0.20 + 0.15 * (t * std::f32::consts::PI).sin());
        draw_circle(a.x, a.y, rr + 1.0, ink);
        draw_circle(a.x, a.y - 1., rr, if i % 3 == 0 { russet } else { brown });
    }
    for i in 0..7 {
        let t = i as f32 / 6.;
        let a = q(-0.65 - t * 0.77, 0.20 + (t * 2.7).sin() * 0.36) - vec2(0., r * t * 0.32 + 2.);
        draw_circle(a.x, a.y, r * 0.11, Color::new(0.78, 0.48, 0.26, 0.78));
    }
    for (i, a) in [-0.36, 0.47].into_iter().enumerate() {
        for (j, b) in [-1., 1.].into_iter().enumerate() {
            let f = if v.moving {
                (v.stride + ((i + j) % 2) as f32 * std::f32::consts::PI).sin() * 0.23
            } else {
                0.
            };
            let hip = q(a, b * 0.23);
            let paw = q(a + f, b * 0.42) + vec2(0., r * 0.12);
            fx_line(hip, paw, r * 0.15, ink);
            draw_ellipse(paw.x, paw.y, r * 0.14, r * 0.075, angle, russet);
        }
    }
    let body = q(-0.04, 0.);
    draw_ellipse(body.x, body.y, r * 0.63, r * 0.38, angle, ink);
    draw_ellipse(body.x, body.y - 0.9, r * 0.59, r * 0.33, angle, brown);
    let belly = q(0.17, 0.04) + vec2(0., 2.);
    draw_ellipse(belly.x, belly.y, r * 0.30, r * 0.19, angle, cream);
    let head = q(0.55, 0.);
    draw_ellipse(head.x, head.y, r * 0.34, r * 0.28, angle, ink);
    draw_ellipse(head.x, head.y - 0.5, r * 0.30, r * 0.24, angle, russet);
    for sign in [-1., 1.] {
        let ear = q(0.42, sign * 0.24) - vec2(0., r * 0.16);
        draw_ellipse(ear.x, ear.y, r * 0.12, r * 0.16, angle, ink);
        draw_circle(ear.x, ear.y, r * 0.074, cream);
        let eye = q(0.66, sign * 0.17);
        draw_circle(eye.x, eye.y, r * 0.075, ink);
        draw_circle(eye.x - 0.8, eye.y - 0.8, r * 0.025, WHITE);
    }
    let nose = q(0.84, 0.);
    draw_ellipse(nose.x, nose.y, r * 0.16, r * 0.12, angle, cream);
    let tip = q(0.98, 0.);
    draw_circle(tip.x, tip.y, r * 0.057, ink);
}
// Cinematic death panel: live world behind it, final score remains fixed.
fn death_button() -> Rect {
    let w = (screen_width() * 0.46).min(300.);
    let h = (screen_height() * 0.075).clamp(35., 56.);
    Rect::new((screen_width() - w) * 0.5, screen_height() * 0.76, w, h)
}
pub fn death_menu_clicked(game: &Game) -> bool {
    game.death_real() >= 2.4
        && is_mouse_button_pressed(MouseButton::Left)
        && menu_hover(death_button())
}
fn draw_death_overlay(game: &Game, world: &WorldMap) {
    let t = game.death_real();
    let w = screen_width();
    let h = screen_height();
    let fade = (t / 0.7).clamp(0., 1.);
    draw_rectangle(
        0.,
        0.,
        w,
        h,
        Color::new(0.015, 0.02, 0.035, 0.23 + fade * 0.30),
    );
    let band = h * 0.10 * fade;
    draw_rectangle(0., 0., w, band, Color::new(0.02, 0.025, 0.035, 0.80));
    draw_rectangle(0., h - band, w, band, Color::new(0.02, 0.025, 0.035, 0.80));
    let title_size = (w * 0.095).min(h * 0.16).clamp(26., 100.) as u16;
    let alpha = ((t - 0.3) / 0.9).clamp(0., 1.);
    let title_y = if t < 2.4 { h * 0.50 } else { h * 0.24 };
    centered(
        "YOU DIED",
        title_y + 3.,
        title_size,
        Color::new(0.08, 0.02, 0.03, alpha * 0.9),
    );
    centered(
        "YOU DIED",
        title_y,
        title_size,
        Color::new(0.91, 0.24, 0.30, alpha),
    );
    if t < 2.4 {
        return;
    }
    let f = ((t - 2.4) / 0.55).clamp(0., 1.);
    let panelw = (w * 0.85).min(650.);
    let panelx = (w - panelw) * 0.5;
    let top = h * 0.31;
    let ph = h * 0.38;
    draw_rectangle(
        panelx,
        top,
        panelw,
        ph,
        Color::new(0.045, 0.065, 0.085, 0.87 * f),
    );
    draw_rectangle_lines(
        panelx,
        top,
        panelw,
        ph,
        2.,
        Color::new(0.68, 0.49, 0.33, 0.9 * f),
    );
    let sec = game.elapsed() as u32;
    let size = (h * 0.038).clamp(12., 25.) as u16;
    let lines = [
        format!(
            "SURVIVED   {:02}:{:02} / {:02}:00",
            sec / 60,
            sec % 60,
            game.run_seconds() as u32 / 60
        ),
        format!("DEFEATED   {}", game.defeated()),
        format!(
            "LEVEL   {}      XP   {}",
            game.level_progress().0,
            game.experience()
        ),
        format!(
            "{}  |  {} L{}",
            world.stage().name(),
            game.companion_kind().name(),
            game.companion_level()
        ),
    ];
    for (i, line) in lines.iter().enumerate() {
        centered(
            line,
            top + ph * (0.20 + i as f32 * 0.21),
            size,
            Color::new(0.95, 0.93, 0.87, f),
        );
    }
    let b = death_button();
    draw_rectangle(
        b.x,
        b.y,
        b.w,
        b.h,
        if menu_hover(b) {
            stage_color(158, 44, 57)
        } else {
            stage_color(105, 31, 44)
        },
    );
    draw_rectangle_lines(b.x, b.y, b.w, b.h, 2., stage_color(227, 184, 100));
    centered("BACK TO MENU", b.y + b.h * 0.68, (b.h * 0.46) as u16, WHITE);
}

// V023: consistent vector icons and a separate portrait rendering for the menu.
fn ability_icon(id: usize, p: Vec2, r: f32, c: Color) {
    let pt = |x: f32, y: f32| p + vec2(x, y) * r;
    let line = |a: Vec2, b: Vec2| fx_line(a, b, (r * 0.15).max(1.), c);
    match id {
        0 => {
            draw_ellipse(p.x, p.y, r * 0.52, r * 0.77, 35., c);
            for i in 0..3 {
                let q = pt(0.45 + i as f32 * 0.16, -0.45 - i as f32 * 0.17);
                draw_circle(q.x, q.y, r * 0.11, c);
            }
        }
        1 => {
            draw_triangle(pt(-0.1, -1.), pt(-0.7, 0.15), pt(0.13, 0.12), c);
            draw_triangle(pt(0.65, -0.18), pt(-0.13, -0.18), pt(-0.12, 1.), c);
        }
        2 => {
            for i in 0..8 {
                let a = -1.3 + i as f32 * 0.32;
                let b = a + 0.32;
                line(
                    pt(a.cos() * 0.8, a.sin() * 0.8),
                    pt(b.cos() * 0.8, b.sin() * 0.8),
                );
            }
            line(pt(0.2, -0.77), pt(0.2, 0.77));
            line(pt(-0.85, 0.), pt(0.9, 0.));
            draw_triangle(pt(1., 0.), pt(0.55, -0.24), pt(0.55, 0.24), c);
        }
        3 => {
            for y in [-0.38, 0.38] {
                let q = pt(0.42, y);
                draw_circle(q.x, q.y, r * 0.26, c);
                line(pt(-0.85, y + 0.25), q);
            }
        }
        4 => {
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.;
                line(
                    p + vec2(a.cos(), a.sin()) * r * 0.28,
                    p + vec2(a.cos(), a.sin()) * r * 0.92,
                );
            }
            draw_circle(p.x, p.y, r * 0.25, c);
        }
        5 => {
            line(pt(0., 0.95), pt(0., -0.55));
            line(pt(-0.5, -0.2), pt(0.5, -0.2));
            for x in [-0.5, 0., 0.5] {
                line(pt(x, -0.2), pt(x, -0.92));
            }
        }
        6 => {
            draw_ellipse(p.x, p.y, r * 0.82, r * 0.43, 0., c);
            for (x, y) in [(-0.5, -0.42), (0.25, -0.65), (0.62, -0.2)] {
                let q = pt(x, y);
                draw_circle(q.x, q.y, r * 0.21, c);
            }
        }
        7 => {
            draw_rectangle_lines(
                p.x - r * 0.75,
                p.y - r * 0.65,
                r * 1.5,
                r * 1.3,
                (r * 0.13).max(1.),
                c,
            );
            line(pt(-0.7, 0.5), pt(0.1, -0.5));
            line(pt(0.1, -0.5), pt(-0.05, 0.2));
            line(pt(-0.05, 0.2), pt(0.7, -0.5));
        }
        8 => {
            line(pt(-0.45, 0.9), pt(0.15, -0.65));
            draw_triangle(pt(0.15, -0.65), pt(0.9, -0.85), pt(0.65, 0.05), c);
        }
        9 => {
            line(pt(-0.55, 0.8), pt(0.25, -0.25));
            draw_rectangle(p.x - r * 0.3, p.y - r * 0.85, r * 1.15, r * 0.62, c);
        }
        10 => {
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.;
                let d = vec2(a.cos(), a.sin());
                let n = vec2(-d.y, d.x);
                let q = p + d * r * 0.58;
                line(p, p + d * r * 0.95);
                line(q, q + d * r * 0.23 + n * r * 0.22);
                line(q, q + d * r * 0.23 - n * r * 0.22);
            }
        }
        12 => {
            line(pt(-0.7, 0.75), pt(0.2, -0.25));
            draw_rectangle(p.x - r * 0.48, p.y - r * 0.8, r * 1.3, r * 0.65, c);
        }
        13 => {
            draw_circle_lines(p.x, p.y, r * 0.83, (r * 0.15).max(1.), c);
            line(pt(-0.08, -0.7), pt(-0.35, 0.1));
            line(pt(-0.35, 0.1), pt(0.36, -0.1));
            line(pt(0.36, -0.1), pt(0.08, 0.7));
        }
        14 => {
            line(pt(-0.55, 0.85), pt(0.42, -0.85));
            for i in 0..4 {
                let f = i as f32 * 0.32;
                line(
                    pt(-0.25 + f * 0.55, 0.35 - f),
                    pt(-0.6 + f * 0.55, 0.10 - f),
                );
            }
        }
        15 => {
            draw_triangle(pt(-0.7, 0.75), pt(0., -0.9), pt(0.75, 0.75), c);
            draw_triangle(pt(-0.3, 0.68), pt(0.15, -0.15), pt(0.38, 0.68), ORANGE);
        }
        _ => {
            for x in [-0.5, 0., 0.5] {
                line(pt(x - 0.22, 0.75), pt(x + 0.22, -0.75));
            }
        }
    }
}
fn draw_equipped_icons(game: &Game) {
    let load = game.palouse_loadout();
    let mut slot = 0;
    let y = (screen_height() - 98.).max(285.);
    for id in 0..crate::game::arsenal::PALOUSE_ABILITIES.len() {
        let level = load.level(id);
        if level == 0 {
            continue;
        }
        let x = 20. + slot as f32 * 54.;
        slot += 1;
        draw_rectangle(x, y, 48., 48., Color::new(0.07, 0.1, 0.15, 0.85));
        draw_rectangle_lines(x, y, 48., 48., 1.5, palouse_ability_color(id));
        ability_icon(id, vec2(x + 24., y + 21.), 13., palouse_ability_color(id));
        let spec = crate::game::arsenal::PALOUSE_ABILITIES[id];
        let cooldown = load.ready_in(id);
        let fraction = (cooldown / spec.cooldown).clamp(0., 1.);
        draw_rectangle(x + 3., y + 42., 42., 3., DARKGRAY);
        draw_rectangle(x + 3., y + 42., 42. * (1. - fraction), 3., GOLD);
        draw_text(&format!("L{}", level), x + 3., y + 12., 12., WHITE);
        if cooldown > 0.05 {
            palouse_text(
                &format!("{:.1}", cooldown),
                x + 27.,
                y + 38.,
                12.,
                WHITE,
                false,
            );
        }
    }
    if game.regeneration_level() > 0 {
        let x = 20. + slot as f32 * 54.;
        draw_rectangle(x, y, 48., 48., Color::new(0.07, 0.1, 0.15, 0.85));
        draw_rectangle_lines(x, y, 48., 48., 1.5, LIME);
        health_cross(vec2(x + 24., y + 24.), 11., LIME);
        palouse_text(
            &format!("L{}", game.regeneration_level()),
            x + 3.,
            y + 12.,
            12.,
            WHITE,
            true,
        );
    }
}
fn health_cross(p: Vec2, r: f32, c: Color) {
    draw_rectangle(p.x - r * 0.25, p.y - r, r * 0.5, r * 2., c);
    draw_rectangle(p.x - r, p.y - r * 0.25, r * 2., r * 0.5, c);
}
fn draw_health_pack(pack: &crate::game::HealthPack, time: f32) {
    let p = pack.position;
    let bob = (time * 3. + p.x * 0.02).sin() * 2.;
    let q = p - vec2(0., bob + 3.);
    let alpha = if pack.remaining < 10. {
        0.45 + 0.5 * (time * 7.).sin().abs()
    } else {
        1.
    };
    draw_ellipse(
        p.x,
        p.y + 7.,
        15.,
        6.,
        0.,
        Color::new(0.03, 0.05, 0.06, 0.4),
    );
    draw_circle_lines(
        p.x,
        p.y,
        20. + (time * 3.).sin() * 2.,
        2.,
        Color::new(0.32, 1., 0.65, 0.48 * alpha),
    );
    draw_rectangle(q.x - 13., q.y - 10., 26., 20., stage_color(28, 43, 40));
    draw_rectangle(
        q.x - 11.,
        q.y - 8.,
        22.,
        16.,
        Color::new(0.94, 0.96, 0.93, alpha),
    );
    draw_rectangle_lines(q.x - 11., q.y - 8., 22., 16., 1.5, stage_color(69, 126, 96));
    health_cross(q, 6., stage_color(203, 51, 63));
    draw_text(
        "+20",
        q.x - 12.,
        q.y - 15.,
        13.,
        Color::new(0.55, 1., 0.73, alpha),
    );
}
fn draw_health_feedback(game: &Game) {
    if let Some(f) = game.health_feedback() {
        let t = (f.remaining / 0.95).clamp(0., 1.);
        let p = game.player_position();
        let c = if f.healing {
            Color::new(0.45, 1., 0.58, t)
        } else {
            Color::new(1., 0.28, 0.25, t)
        };
        let text = format!("{}{}", if f.healing { "+" } else { "-" }, f.amount);
        let width = measure_text(&text, None, 24, 1.).width;
        let q = p + vec2(-width * 0.5, -26. - (1. - t) * 30.);
        draw_text(
            &text,
            q.x + 1.,
            q.y + 1.,
            24.,
            Color::new(0.05, 0.04, 0.05, t),
        );
        draw_text(&text, q.x, q.y, 24., c);
        draw_circle_lines(p.x, p.y, PLAYER_RADIUS + 3. + (1. - t) * 12., 2.5, c);
    }
}
fn draw_damage_edges(game: &Game) {
    if let Some(f) = game.health_feedback() {
        if !f.healing {
            let a = (f.remaining / 0.85).clamp(0., 1.);
            let sw = screen_width();
            let sh = screen_height();
            for i in 0..6 {
                let b = 5. + i as f32 * 5.;
                let c = Color::new(0.85, 0.035, 0.05, a * 0.14 * (1. - i as f32 / 7.));
                draw_rectangle(0., i as f32 * 5., sw, 5., c);
                draw_rectangle(0., sh - b, sw, 5., c);
                draw_rectangle(i as f32 * 5., 0., 5., sh, c);
                draw_rectangle(sw - b, 0., 5., sh, c);
            }
        }
    }
}
fn draw_health_locator(game: &Game, camera: &Camera2D) {
    let target = game
        .health_packs()
        .iter()
        .map(|p| p.position)
        .chain(
            game.enemies()
                .iter()
                .filter(|e| game.healing_enemy(e.identity()))
                .map(|e| e.position()),
        )
        .min_by(|a, b| {
            a.distance_squared(game.player_position())
                .total_cmp(&b.distance_squared(game.player_position()))
        });
    let Some(target) = target else {
        return;
    };
    let p = camera.world_to_screen(target);
    let sw = screen_width();
    let sh = screen_height();
    if p.x >= 28. && p.x <= sw - 28. && p.y >= 28. && p.y <= sh - 28. {
        return;
    }
    let center = vec2(sw * 0.5, sh * 0.5);
    let d = (p - center).normalize_or_zero();
    let tx = (sw * 0.5 - 43.).max(1.) / d.x.abs().max(0.0001);
    let ty = (sh * 0.5 - 56.).max(1.) / d.y.abs().max(0.0001);
    let q = center + d * tx.min(ty);
    let n = vec2(-d.y, d.x);
    draw_triangle(
        q + d * 20.,
        q - d * 5. + n * 10.,
        q - d * 5. - n * 10.,
        stage_color(72, 214, 135),
    );
    draw_circle(q.x, q.y, 12., stage_color(24, 64, 49));
    draw_circle_lines(q.x, q.y, 12., 1.5, LIME);
    health_cross(q, 6., WHITE);
    let label = format!(
        "HEALING {:.0}m",
        target.distance(game.player_position()) / 25.
    );
    let m = measure_text(&label, None, 14, 1.);
    let x = (q.x - m.width * 0.5).clamp(4., (sw - m.width - 4.).max(4.));
    draw_text(&label, x, q.y + 27., 14., LIME);
}
fn victory_continue_rect() -> Rect {
    let w = screen_width().min(370.) * 0.9;
    Rect::new(
        (screen_width() - w) * 0.5,
        screen_height() * 0.5 + 35.,
        w,
        42.,
    )
}
fn victory_menu_rect() -> Rect {
    let w = screen_width().min(370.) * 0.9;
    Rect::new(
        (screen_width() - w) * 0.5,
        screen_height() * 0.5 + 91.,
        w,
        42.,
    )
}
pub fn victory_continue_clicked(game: &Game) -> bool {
    game.can_continue()
        && is_mouse_button_pressed(MouseButton::Left)
        && menu_hover(victory_continue_rect())
}
pub fn victory_menu_clicked() -> bool {
    is_mouse_button_pressed(MouseButton::Left) && menu_hover(victory_menu_rect())
}
fn victory_button(r: Rect, label: &str, c: Color) {
    draw_rectangle(
        r.x,
        r.y,
        r.w,
        r.h,
        if menu_hover(r) {
            stage_color(100, 48, 59)
        } else {
            stage_color(48, 56, 66)
        },
    );
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2., c);
    let m = measure_text(label, None, 20, 1.);
    draw_text(label, r.x + (r.w - m.width) * 0.5, r.y + r.h * 0.65, 20., c);
}
fn draw_companion_portrait(kind: crate::game::CompanionKind, p: Vec2, r: f32, time: f32) {
    if matches!(
        kind,
        crate::game::CompanionKind::CrimsonHawk | crate::game::CompanionKind::CougarCub
    ) {
        draw_circle(p.x, p.y, r, stage_color(43, 55, 69));
        draw_circle_lines(p.x, p.y, r, 2., GOLD);
        if kind == crate::game::CompanionKind::CrimsonHawk {
            draw_crimson_hawk(
                p + vec2(0., r * 0.32),
                vec2(0.85, -0.35),
                time * 2.,
                r * 0.53,
                0.,
            );
        } else {
            draw_extra_ally(p, Vec2::X, time * 4., r * 0.8);
        }
        return;
    }
    use crate::game::CompanionKind;
    let pt = |x: f32, y: f32| p + vec2(x, y) * r;
    let oval = |x: f32, y: f32, rx: f32, ry: f32, a: f32, c: Color| {
        let q = pt(x, y);
        draw_ellipse(q.x, q.y, rx * r, ry * r, a, c);
    };
    let tri = |a: (f32, f32), b: (f32, f32), c: (f32, f32), color: Color| {
        draw_triangle(pt(a.0, a.1), pt(b.0, b.1), pt(c.0, c.1), color)
    };
    let dot = |x: f32, y: f32, s: f32, c: Color| {
        let q = pt(x, y);
        draw_circle(q.x, q.y, s * r, c);
    };
    let ink = stage_color(40, 28, 34);
    let light = stage_color(248, 230, 195);
    let red = stage_color(165, 31, 52);
    dot(0., 0., 0.94, stage_color(16, 25, 35));
    for i in 0..12 {
        let f = i as f32 / 12.;
        dot(
            0.,
            0.,
            0.90 - f * 0.035,
            Color::new(0.14 + f * 0.08, 0.22 + f * 0.09, 0.31 + f * 0.08, 1.),
        );
    }
    if kind == CompanionKind::Fox {
        let dark = stage_color(121, 59, 33);
        let fur = stage_color(212, 112, 45);
        let gold = stage_color(247, 156, 68);
        oval(0., 0.62, 0.59, 0.26, 0., ink);
        oval(0., 0.56, 0.53, 0.27, 0., fur);
        oval(0., 0.57, 0.28, 0.24, 0., light);
        // Long tapered ears and faceted cheek fur.
        for side in [-1., 1.] {
            tri(
                (side * 0.18, -0.28),
                (side * 0.50, -0.88),
                (side * 0.68, -0.19),
                ink,
            );
            tri(
                (side * 0.23, -0.27),
                (side * 0.48, -0.78),
                (side * 0.61, -0.2),
                fur,
            );
            tri(
                (side * 0.32, -0.31),
                (side * 0.48, -0.65),
                (side * 0.54, -0.28),
                stage_color(106, 58, 60),
            );
        }
        oval(0., -0.06, 0.56, 0.45, 0., ink);
        oval(0., -0.09, 0.51, 0.40, 0., fur);
        oval(0., -0.22, 0.37, 0.22, 0., gold);
        for side in [-1., 1.] {
            tri(
                (side * 0.12, -0.02),
                (side * 0.61, -0.02),
                (side * 0.42, 0.34),
                dark,
            );
            tri(
                (side * 0.13, 0.03),
                (side * 0.58, 0.08),
                (side * 0.30, 0.39),
                light,
            );
            oval(side * 0.22, -0.12, 0.12, 0.061, side * 18., ink);
            oval(
                side * 0.22,
                -0.12,
                0.07,
                0.042,
                side * 18.,
                stage_color(250, 192, 81),
            );
            dot(side * 0.21, -0.12, 0.035, ink);
            dot(side * 0.23, -0.145, 0.015, WHITE);
        }
        oval(0., 0.24, 0.23, 0.16, 0., light);
        oval(0., 0.17, 0.12, 0.075, 0., ink);
        dot(-0.036, 0.15, 0.025, GRAY);
        fx_line(pt(-0.12, 0.31), pt(0.12, 0.31), r * 0.027, ink);
        oval(0., 0.42, 0.40, 0.10, 0., red);
        tri((0.18, 0.42), (0.48, 0.51), (0.31, 0.72), red);
    } else {
        let fur = stage_color(171, 135, 91);
        let shade = stage_color(122, 91, 63);
        let hi = stage_color(220, 183, 126);
        oval(0., 0.67, 0.62, 0.26, 0., ink);
        oval(0., 0.64, 0.58, 0.25, 0., red);
        oval(0., 0.43, 0.24, 0.12, 0., light);
        draw_text("WSU", p.x - r * 0.26, p.y + r * 0.74, r * 0.28, WHITE);
        for side in [-1., 1.] {
            dot(side * 0.39, -0.55, 0.22, ink);
            dot(side * 0.39, -0.55, 0.185, fur);
            dot(side * 0.39, -0.55, 0.11, shade);
        }
        oval(0., -0.11, 0.58, 0.52, 0., ink);
        oval(0., -0.14, 0.53, 0.47, 0., fur);
        oval(0., -0.33, 0.40, 0.25, 0., hi);
        for side in [-1., 1.] {
            oval(side * 0.30, 0.04, 0.25, 0.21, side * 20., shade);
            oval(side * 0.25, -0.17, 0.16, 0.13, side * 10., ink);
            oval(side * 0.25, -0.18, 0.13, 0.10, 0., WHITE);
            dot(side * 0.24, -0.17, 0.066, stage_color(75, 103, 96));
            dot(side * 0.24, -0.17, 0.040, ink);
            dot(side * 0.27, -0.21, 0.024, WHITE);
            fx_line(
                pt(side * 0.11, -0.32),
                pt(side * 0.38, -0.35),
                r * 0.055,
                shade,
            );
        }
        oval(0., 0.19, 0.36, 0.23, 0., light);
        oval(-0.14, 0.13, 0.20, 0.14, 0., stage_color(237, 217, 185));
        oval(0.14, 0.13, 0.20, 0.14, 0., stage_color(237, 217, 185));
        oval(0., 0.04, 0.14, 0.10, 0., ink);
        dot(-0.04, 0.01, 0.03, GRAY);
        oval(0., 0.29, 0.21, 0.075, 0., ink);
        oval(0., 0.31, 0.10, 0.035, 0., stage_color(207, 105, 105));
        for side in [-1., 1.] {
            for i in 0..3 {
                dot(
                    side * (0.18 + i as f32 * 0.045),
                    0.15 + i as f32 * 0.025,
                    0.017,
                    shade,
                );
            }
        }
    }
    draw_circle_lines(
        p.x,
        p.y,
        r * 0.92,
        r * 0.04,
        Color::new(0.90, 0.72, 0.40, 0.78 + 0.12 * (time * 2.).sin()),
    );
}

fn draw_text(
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    color: Color,
) -> macroquad::text::TextDimensions {
    PALOUSE_FONTS.with(|f| {
        let f = f.borrow();
        macroquad::text::draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font: f.1.as_ref(),
                font_size: size.round().clamp(1., 65535.) as u16,
                color,
                ..Default::default()
            },
        )
    })
}
fn measure_text(
    text: &str,
    font: Option<&Font>,
    size: u16,
    scale: f32,
) -> macroquad::text::TextDimensions {
    if let Some(font) = font {
        return macroquad::text::measure_text(text, Some(font), size, scale);
    }
    PALOUSE_FONTS.with(|f| {
        let f = f.borrow();
        macroquad::text::measure_text(text, f.1.as_ref(), size, scale)
    })
}

fn palouse_ambient_environment(stage: crate::game::stage::Stage, view: Rect, time: f32) {
    use crate::game::stage::{Stage, contains, field_road};
    let seed = PALOUSE_SCENERY_SEED.with(|s| s.get());
    let hash = |i: u32| {
        let v = seed.wrapping_add(i.wrapping_mul(747796405));
        (v ^ (v >> 16)).wrapping_mul(2891336453)
    };
    let visible = |p: Vec2| {
        contains(
            Rect::new(view.x - 45., view.y - 45., view.w + 90., view.h + 90.),
            p,
        )
    };
    // Flocks cross the world, each wing flaps and casts a ground shadow.
    for i in 0..18u32 {
        let h = hash(i);
        let x = ((h % 3200) as f32 + time * (25. + (h % 19) as f32)) % 3200.;
        let y = ((h >> 12) % 2200) as f32 + 45. * (time * 0.4 + i as f32).sin();
        let p = vec2(x, y);
        if !visible(p) {
            continue;
        }
        let q = p - vec2(18., 52.);
        draw_ellipse(p.x, p.y, 7., 3., 0., Color::new(0.1, 0.12, 0.14, 0.20));
        let flap = 4. + 5. * (time * 7. + i as f32).sin();
        let c = stage_color(53, 59, 65);
        stage_line(q - vec2(9., flap), q, 2.5, c);
        stage_line(q, q + vec2(9., -flap), 2.5, c);
        draw_ellipse(q.x, q.y, 3., 5., 0., c);
    }
    if stage != Stage::Fields {
        return;
    }
    for i in 0..70u32 {
        let h = hash(i + 90);
        let base = vec2(80. + (h % 3040) as f32, 80. + ((h >> 12) % 2240) as f32);
        let p = base
            + vec2(
                (time * 0.22 + i as f32).sin() * 16.,
                (time * 0.19 + i as f32).cos() * 12.,
            );
        if !visible(p) || (p.y - field_road(p.x)).abs() < 100. || !Stage::field_prop_clear(p, 25.) {
            continue;
        }
        match i % 5 {
            0 | 1 => {
                let coat = if i % 2 == 0 {
                    stage_color(222, 217, 200)
                } else {
                    stage_color(137, 92, 59)
                };
                draw_ellipse(
                    p.x,
                    p.y + 7.,
                    14.,
                    5.,
                    0.,
                    Color::new(0.08, 0.08, 0.06, 0.23),
                );
                draw_ellipse(p.x, p.y, 14., 8., 0., coat);
                draw_circle(p.x + 13., p.y - 3., 6., coat);
                draw_circle(p.x + 15., p.y - 4., 1.4, BLACK);
                for dx in [-9., -4., 5., 10.] {
                    stage_line(
                        p + vec2(dx, 4.),
                        p + vec2(dx + 2. * (time * 2. + dx).sin(), 12.),
                        3.,
                        stage_color(75, 61, 48),
                    );
                }
                if i % 2 == 0 {
                    draw_ellipse(p.x - 4., p.y - 1., 5., 6., 0., stage_color(65, 54, 45));
                } else {
                    stage_line(p + vec2(10., -8.), p + vec2(9., -13.), 2., GOLD);
                    stage_line(p + vec2(15., -8.), p + vec2(18., -13.), 2., GOLD);
                }
            }
            2 => {
                draw_ellipse(p.x, p.y, 7., 5., 0., stage_color(222, 204, 170));
                draw_circle(p.x + 6., p.y - 4., 4., WHITE);
                draw_triangle(
                    p + vec2(9., -4.),
                    p + vec2(14., -2.),
                    p + vec2(9., 0.),
                    ORANGE,
                );
                draw_circle(p.x + 6., p.y - 8., 2., RED);
            }
            3 => {
                draw_rectangle(p.x - 13., p.y - 9., 26., 18., stage_color(166, 128, 59));
                draw_rectangle_lines(p.x - 13., p.y - 9., 26., 18., 2., stage_color(114, 86, 42));
                for y in [-5., 1., 6.] {
                    stage_line(p + vec2(-12., y), p + vec2(12., y), 1., GOLD);
                }
            }
            _ => {
                for n in 0..4 {
                    let x = p.x + n as f32 * 7.;
                    stage_line(
                        vec2(x, p.y - 8.),
                        vec2(x, p.y + 8.),
                        3.,
                        stage_color(123, 95, 70),
                    );
                }
                stage_line(
                    p - vec2(1., 4.),
                    p + vec2(23., -4.),
                    2.,
                    stage_color(149, 115, 76),
                );
            }
        }
    }
}

fn draw_player_character(game: &Game, p: Vec2, feedback: Color) {
    let (heading, stride, moving) = game.player_pose();
    let d = if heading.length_squared() > 0.1 {
        heading
    } else {
        Vec2::Y
    };
    let facing = if d.x < 0. { -1. } else { 1. };
    let gait = if moving { stride.sin() * 5. } else { 0. };
    let ink = stage_color(29, 35, 44);
    let jacket = if game.ranger() {
        stage_color(53, 103, 105)
    } else {
        stage_color(164, 37, 58)
    };
    let pants = stage_color(65, 78, 96);
    let skin = stage_color(220, 181, 145);
    let q = p - vec2(0., if moving { stride.sin().abs() * 2. } else { 0. });
    draw_ellipse(
        p.x,
        p.y + 7.,
        13.,
        5.,
        0.,
        Color::new(0.02, 0.04, 0.07, 0.38),
    );
    for side in [-1., 1.] {
        let h = q + vec2(side * 4., 2.);
        let foot = q + vec2(side * 5. + gait * side * facing, 12. + gait * side * 0.5);
        fx_line(h, foot, 5., pants);
        draw_ellipse(foot.x, foot.y, 4., 2.7, 0., ink);
        let hand = q + vec2(side * 10. + gait * side, 0.);
        fx_line(q + vec2(side * 6., -9.), hand, 5., jacket);
        draw_circle(hand.x, hand.y, 2.8, skin);
    }
    draw_ellipse(q.x, q.y - 5., 9.3, 12., 0., ink);
    draw_ellipse(q.x, q.y - 5., 8., 11., 0., jacket);
    if d.y > -0.5 {
        fx_line(
            q - vec2(0., 13.),
            q + vec2(0., 4.),
            1.2,
            stage_color(224, 198, 170),
        );
    } else {
        draw_rectangle(q.x - 4., q.y - 11., 8., 10., stage_color(99, 31, 49));
    }
    draw_circle(q.x, q.y - 18., 7.5, ink);
    draw_circle(q.x, q.y - 18., 6.6, skin);
    draw_ellipse(q.x, q.y - 21., 7., 4., 0., stage_color(63, 40, 42));
    if d.y >= -0.5 {
        for x in [-2.4, 2.4] {
            draw_circle(q.x + x + d.x * 1.1, q.y - 17., 0.8, ink);
        }
    }
    draw_rectangle(q.x - 7., q.y - 12., 14., 2.5, stage_color(239, 209, 157));
    if game.ranger() {
        let arm = q + vec2(12. * facing, -5.);
        let top = arm + vec2(0., -14.);
        let bottom = arm + vec2(0., 14.);
        let middle = arm + vec2(6. * facing, 0.);
        fx_line(top, middle, 2.8, stage_color(211, 156, 90));
        fx_line(middle, bottom, 2.8, stage_color(211, 156, 90));
        fx_line(top, bottom, 1., WHITE);
        draw_ellipse(q.x, q.y - 22., 8., 3., 0., stage_color(56, 83, 86));
    } else {
        let arm = q + vec2(11. * facing, -4.);
        fx_line(arm, arm + vec2(0., -7.), 2.5, stage_color(176, 111, 62));
        for side in [-1., 1.] {
            fx_line(
                arm + vec2(0., -6.),
                arm + vec2(side * 3., -11.),
                2.2,
                stage_color(176, 111, 62),
            );
        }
    }
    if game.player_touching_enemy() {
        draw_circle_lines(p.x, p.y, PLAYER_RADIUS + 4., 2., feedback);
    }
}
fn draw_crimson_hawk(ground: Vec2, heading: Vec2, stride: f32, r: f32, dive: f32) {
    let d = if heading.length_squared() > 0.1 {
        heading.normalize()
    } else {
        Vec2::X
    };
    let side = vec2(-d.y, d.x);
    let time = get_time() as f32;
    let beat = (time * 9.5 + stride * 0.4).sin() * (1. - dive);
    let bank = (time * 4. + stride).sin() * 0.12;
    let lift = r * (1.08 - dive * 0.76 + beat * 0.10);
    let q = ground - vec2(0., lift);
    let pos = |x: f32, y: f32| q + d * r * x + side * r * y;
    let dark = stage_color(44, 34, 37);
    let mantle = stage_color(105, 60, 50);
    let saddle = stage_color(142, 69, 58);
    let cream = stage_color(215, 192, 151);
    let bill = stage_color(225, 176, 83);
    let angle = d.y.atan2(d.x).to_degrees();
    draw_ellipse(
        ground.x + 3.,
        ground.y + 2.,
        r * 0.73,
        r * 0.24,
        angle,
        Color::new(0.10, 0.10, 0.13, 0.25),
    );
    for i in -2..=2 {
        let y = i as f32 * 0.13;
        let tail = pos(-1.08, y);
        draw_triangle(pos(-0.31, y * 0.40), tail, pos(-1.05, y + 0.11), dark);
        fx_line(
            pos(-0.67, y * 0.67),
            pos(-1.01, y + 0.04),
            r * 0.085,
            saddle,
        );
    }
    for sign in [-1., 1.] {
        let span = sign * (0.83 + 0.17 * beat + sign * bank - dive * 0.34);
        let shoulder = pos(0.34, 0.15 * sign);
        let elbow = pos(0.10, 0.63 * span);
        let wrist = pos(-0.24, 1.28 * span);
        let root = pos(-0.53, 0.31 * span);
        draw_triangle(shoulder, elbow, root, dark);
        draw_triangle(elbow, wrist, root, dark);
        draw_triangle(
            shoulder,
            pos(0.10, 0.54 * span),
            pos(-0.39, 0.31 * span),
            mantle,
        );
        for i in 0..7 {
            let f = i as f32 / 6.;
            let a = elbow.lerp(wrist, f);
            let b = pos(-0.65 - f * 0.46 - dive * 0.20, (0.37 + f * 1.16) * span);
            let center = a.lerp(b, 0.58);
            let feather = b - a;
            let edge = vec2(-feather.y, feather.x).normalize_or_zero();
            let shade = if i < 4 { mantle } else { dark };
            draw_triangle(a + edge * r * 0.09, b, a - edge * r * 0.10, shade);
            draw_ellipse(
                center.x,
                center.y,
                feather.length() * 0.48,
                r * 0.076,
                feather.y.atan2(feather.x).to_degrees(),
                shade,
            );
            if i < 4 {
                fx_line(a.lerp(b, 0.18), a.lerp(b, 0.75), r * 0.043, saddle);
            }
        }
    }
    draw_ellipse(q.x, q.y, r * 0.56, r * 0.24, angle, dark);
    draw_ellipse(q.x, q.y, r * 0.49, r * 0.19, angle, mantle);
    let h = pos(0.42, 0.);
    draw_ellipse(h.x, h.y, r * 0.23, r * 0.17, angle, cream);
    draw_triangle(pos(0.55, -0.086), pos(0.55, 0.086), pos(0.79, 0.), bill);
    draw_triangle(pos(0.79, 0.), pos(0.69, 0.08), pos(0.68, 0.), dark);
    for y in [-0.10, 0.10] {
        let eye = pos(0.48, y);
        draw_circle(eye.x, eye.y, r * 0.05, dark);
    }
}

fn draw_extra_ally(p: Vec2, heading: Vec2, stride: f32, r: f32) {
    let d = if heading.length_squared() > 0.1 {
        heading.normalize_or_zero()
    } else {
        Vec2::X
    };
    let n = vec2(-d.y, d.x);
    let ink = stage_color(46, 34, 40);
    let crimson = stage_color(164, 37, 58);
    let gold = stage_color(230, 183, 83);
    let cream = stage_color(224, 212, 184);
    draw_ellipse(
        p.x,
        p.y + r * 0.35,
        r * 0.7,
        r * 0.23,
        0.,
        Color::new(0.06, 0.06, 0.08, 0.32),
    );
    let angle = d.y.atan2(d.x).to_degrees();
    for along in [-0.40, 0.4] {
        for side in [-1., 1.] {
            let hip = p + d * r * along + n * side * r * 0.24;
            let foot =
                hip + d * r * 0.20 * (stride + along * 4. + side * 2.).sin() + vec2(0., r * 0.32);
            fx_line(hip, foot, r * 0.14, ink);
        }
    }
    draw_ellipse(p.x, p.y, r * 0.73, r * 0.42, angle, ink);
    draw_ellipse(p.x, p.y, r * 0.65, r * 0.35, angle, gold);
    let tail = p - d * r * 0.70;
    fx_line(tail, tail - d * r * 0.42 + n * r * 0.20, 4., gold);
    fx_line(
        tail - d * r * 0.42 + n * r * 0.20,
        tail - d * r * 0.52 + n * r * 0.38,
        4.,
        ink,
    );
    let h = p + d * r * 0.65;
    draw_circle(h.x, h.y, r * 0.32, gold);
    for side in [-1., 1.] {
        let ear = h - d * r * 0.19 + n * side * r * 0.27;
        draw_circle(ear.x, ear.y, r * 0.15, ink);
        draw_circle(ear.x, ear.y, r * 0.10, cream);
        let eye = h + d * r * 0.08 + n * side * r * 0.15;
        draw_circle(eye.x, eye.y, r * 0.04, ink);
    }
    let muzzle = h + d * r * 0.21;
    draw_ellipse(muzzle.x, muzzle.y, r * 0.16, r * 0.12, angle, cream);
    draw_circle(
        muzzle.x + d.x * r * 0.10,
        muzzle.y + d.y * r * 0.10,
        r * 0.065,
        ink,
    );
    fx_line(
        p + d * r * 0.33 - n * r * 0.3,
        p + d * r * 0.33 + n * r * 0.3,
        r * 0.13,
        crimson,
    );
}

// Deterministic particles are derived from the effect age; no random frame flicker.
fn palouse_detail_ability(id: usize, p: Vec2, r: f32, t: f32, age: f32, c: Color, phase: u8) {
    if phase == 0 || (id == 7 && phase != 4) {
        return;
    }
    let fade = (1. - t).clamp(0., 1.);
    let ease = 1. - fade * fade;
    let alpha = |a: f32| Color::new(c.r, c.g, c.b, a.clamp(0., 1.));
    let bright = Color::new(1., 0.96, 0.85, fade * 0.8);
    for i in 0..18 {
        let k = i as f32;
        let a = k * 2.399
            + if matches!(id, 8 | 11 | 14) {
                age * 6.
            } else {
                0.
            };
        let d = vec2(a.cos(), a.sin());
        let n = vec2(-d.y, d.x);
        let q = p + d * r * (0.25 + 0.70 * ease) * (0.5 + 0.5 * (k * 3.6).sin().abs());
        let sz = (3. + k % 4.) * (0.4 + fade);
        match id {
            0 | 3 | 9 | 12 => {
                let tail = q - d * (12. + 18. * fade);
                fx_line(tail, q, sz * 0.65, alpha(fade * 0.48));
                draw_triangle(
                    q + d * sz,
                    q - d * sz + n * sz * 0.6,
                    q - d * sz - n * sz * 0.6,
                    alpha(fade),
                );
                draw_circle(q.x, q.y, sz * 0.27, bright);
            }
            1 | 4 | 7 | 13 => {
                let end = p + d * r * (0.55 + 0.4 * ease);
                let mut prev = p + d * r * 0.18;
                for j in 1..=5 {
                    let f = j as f32 / 5.;
                    let v =
                        p.lerp(end, f) + n * (age * 33. + k * 1.7 + j as f32 * 3.).sin() * r * 0.07;
                    fx_line(prev, v, 3., alpha(fade * 0.55));
                    fx_line(prev, v, 0.9, bright);
                    prev = v;
                }
            }
            2 | 5 => {
                let tail = q - d * sz * 3.;
                fx_line(tail, q, 1.8, alpha(fade * 0.85));
                draw_triangle(
                    q + d * sz,
                    q - d * sz + n * sz * 0.55,
                    q - d * sz - n * sz * 0.55,
                    bright,
                );
            }
            6 => {
                let q = p + d * r * (0.28 + 0.55 * (k * 4.2).sin().abs());
                let size = sz * (0.8 + 0.3 * (age * 5. + k).sin());
                draw_ellipse(
                    q.x,
                    q.y,
                    size * 1.6,
                    size * 0.9,
                    a.to_degrees(),
                    alpha(0.18 + fade * 0.2),
                );
                draw_circle(
                    q.x - size * 0.3,
                    q.y - size * 0.4,
                    size * 0.22,
                    Color::new(0.85, 1., 0.7, fade * 0.7),
                );
            }
            10 | 17 => {
                let q = p + d * r * (0.3 + 0.66 * (k * 1.9).sin().abs());
                let long = sz * 2.7;
                draw_triangle(
                    q + d * long,
                    q + n * sz * 0.65,
                    q - d * long,
                    alpha(0.30 + 0.45 * fade),
                );
                draw_triangle(
                    q + d * long,
                    q - n * sz * 0.65,
                    q - d * long,
                    Color::new(0.75, 0.96, 1., 0.22 + fade * 0.52),
                );
                fx_line(
                    q - d * long,
                    q + d * long,
                    0.85,
                    Color::new(1., 1., 1., 0.15 + fade * 0.60),
                );
            }
            8 | 11 | 14 => {
                let tip = q + n * sz * 2.8;
                draw_triangle(q - d * sz * 1.8, tip, q + d * sz, alpha(fade * 0.8));
                fx_line(q - d * sz, tip, 1.2, bright);
            }
            15 => {
                let flame = q - vec2(0., sz * 2.6);
                draw_triangle(flame, q + n * sz, q - n * sz, alpha(fade));
                draw_triangle(
                    q - vec2(0., sz * 1.3),
                    q + n * sz * 0.35,
                    q - n * sz * 0.35,
                    Color::new(1., 0.85, 0.25, fade),
                );
            }
            _ => {}
        }
    }
}
