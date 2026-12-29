//! Paisagem da faixa superior: céu, duas serras, mata, lago, colinas e arvoredo.

use estudy_ui_kit::{CategoryColor, EstudyTheme, RADIUS_CARD, ThemeMode};
use iced::widget::canvas::{Frame, Path, Stroke, gradient};
use iced::{Color, Point, Size};

use super::scenery::{
    blend, draw_cloud, draw_orb, draw_pine, draw_round_tree, draw_stars, scatter,
};
use super::wallpaper::{clamped_corner_radius, sun_center, sun_radius};

/// Contornos em frações da faixa: `(x, altura)`.
const BACK_RANGE: [(f32, f32); 9] = [
    (0.0, 0.62),
    (0.12, 0.50),
    (0.22, 0.58),
    (0.36, 0.36),
    (0.49, 0.57),
    (0.60, 0.46),
    (0.72, 0.56),
    (0.87, 0.34),
    (1.0, 0.52),
];
const FRONT_RANGE: [(f32, f32); 7] = [
    (0.0, 0.70),
    (0.16, 0.60),
    (0.29, 0.69),
    (0.44, 0.50),
    (0.58, 0.68),
    (0.77, 0.49),
    (1.0, 0.66),
];
const FAR: [(f32, f32); 6] = [
    (0.0, 0.69),
    (0.18, 0.64),
    (0.38, 0.73),
    (0.60, 0.70),
    (0.80, 0.63),
    (1.0, 0.68),
];
const NEAR: [(f32, f32); 7] = [
    (0.0, 0.83),
    (0.16, 0.78),
    (0.32, 0.88),
    (0.50, 0.95),
    (0.68, 0.85),
    (0.84, 0.81),
    (1.0, 0.76),
];
/// Segmentos usados para desenhar cada colina.
const STEPS: u16 = 96;
/// Distância entre os pinheiros da mata ao longe.
const WOOD_GAP: f32 = 11.0;
/// Trechos cobertos de mata no relevo distante.
const WOODS: [(f32, f32); 3] = [(0.02, 0.20), (0.62, 0.79), (0.90, 1.0)];

#[derive(Clone, Copy)]
enum Tree {
    Round,
    Pine,
}

/// Arvoredo da frente: `(x, porte, tipo)`.
const GROVE: [(f32, f32, Tree); 13] = [
    (0.262, 0.060, Tree::Pine),
    (0.282, 0.082, Tree::Pine),
    (0.303, 0.050, Tree::Round),
    (0.622, 0.052, Tree::Round),
    (0.648, 0.096, Tree::Pine),
    (0.667, 0.070, Tree::Pine),
    (0.692, 0.078, Tree::Round),
    (0.792, 0.060, Tree::Pine),
    (0.880, 0.062, Tree::Round),
    (0.905, 0.100, Tree::Pine),
    (0.924, 0.072, Tree::Pine),
    (0.958, 0.066, Tree::Round),
    (0.015, 0.058, Tree::Pine),
];
/// Canteiros: `(x, cor)`.
const FLOWERS: [(f32, CategoryColor); 9] = [
    (0.225, CategoryColor::Ochre),
    (0.330, CategoryColor::Coral),
    (0.392, CategoryColor::Lavender),
    (0.575, CategoryColor::Ochre),
    (0.722, CategoryColor::Coral),
    (0.755, CategoryColor::Lavender),
    (0.835, CategoryColor::Ochre),
    (0.935, CategoryColor::Coral),
    (0.108, CategoryColor::Lavender),
];
/// Pássaros: `(x, y, envergadura)`.
const BIRDS: [(f32, f32, f32); 4] = [
    (0.312, 0.21, 9.0),
    (0.336, 0.29, 6.0),
    (0.355, 0.17, 5.0),
    (0.705, 0.31, 7.0),
];
/// Nuvens: `(x, y, porte)`.
const CLOUDS: [(f32, f32, f32); 5] = [
    (0.395, 0.19, 0.078),
    (0.545, 0.11, 0.046),
    (0.760, 0.12, 0.040),
    (0.225, 0.12, 0.032),
    (0.945, 0.10, 0.052),
];

/// Altura do relevo em `x`, com transição suave entre os pontos de controle.
fn ridge(points: &[(f32, f32)], x: f32) -> f32 {
    let mut previous = points.first().copied().unwrap_or_default();
    for &(px, py) in points {
        if x <= px {
            let span = px - previous.0;
            if span <= 0.0 {
                return py;
            }
            let t = ((x - previous.0) / span).clamp(0.0, 1.0);
            let eased = t * t * (3.0 - 2.0 * t);
            return previous.1 + (py - previous.1) * eased;
        }
        previous = (px, py);
    }
    previous.1
}

/// Fecha um contorno até a base arredondada da faixa.
fn close_base(path: &mut iced::widget::canvas::path::Builder, size: Size, radius: f32) {
    let (w, h) = (size.width, size.height);
    path.line_to(Point::new(w, h - radius));
    path.quadratic_curve_to(Point::new(w, h), Point::new(w - radius, h));
    path.line_to(Point::new(radius, h));
    path.quadratic_curve_to(Point::new(0.0, h), Point::new(0.0, h - radius));
    path.close();
}

fn ridge_path(points: &[(f32, f32)], size: Size, radius: f32) -> Path {
    let (w, h) = (size.width, size.height);
    Path::new(|path| {
        path.move_to(Point::new(0.0, h * ridge(points, 0.0)));
        for step in 1..=STEPS {
            let x = f32::from(step) / f32::from(STEPS);
            path.line_to(Point::new(w * x, h * ridge(points, x)));
        }
        close_base(path, size, radius);
    })
}

/// Serra de picos retos.
fn range_path(points: &[(f32, f32)], size: Size, radius: f32) -> Path {
    let (w, h) = (size.width, size.height);
    Path::new(|path| {
        for (index, &(x, y)) in points.iter().enumerate() {
            let point = Point::new(w * x, h * y);
            if index == 0 {
                path.move_to(point);
            } else {
                path.line_to(point);
            }
        }
        close_base(path, size, radius);
    })
}

/// Degradê vertical entre duas alturas.
fn vertical(from: f32, to: f32, top: Color, bottom: Color) -> gradient::Linear {
    gradient::Linear::new(Point::new(0.0, from), Point::new(0.0, to))
        .add_stop(0.0, top)
        .add_stop(1.0, bottom)
}

/// Desenha a paisagem completa da faixa.
pub(super) fn draw_hills(frame: &mut Frame, size: Size, theme: EstudyTheme) {
    let (w, h) = (size.width, size.height);
    let radius = clamped_corner_radius(w, h, RADIUS_CARD);
    let card = Path::rounded_rectangle(Point::ORIGIN, size, radius.into());
    draw_sky(frame, size, &card, theme);
    draw_ranges(frame, size, radius, theme);
    draw_far_hill(frame, size, radius, theme);
    draw_lake(frame, size, theme);
    draw_foreground(frame, size, radius, theme);
    frame.stroke(
        &card,
        Stroke::default()
            .with_color(theme.border_subtle)
            .with_width(1.0),
    );
}

/// Cor do céu rente ao horizonte, aquecida pelo sol.
fn horizon(theme: EstudyTheme) -> Color {
    blend(theme.landscape().sky, theme.sun_color(), 0.28)
}

fn draw_sky(frame: &mut Frame, size: Size, card: &Path, theme: EstudyTheme) {
    let (w, h) = (size.width, size.height);
    let sky = theme.landscape().sky;
    frame.fill(card, vertical(0.0, h * 0.68, sky, horizon(theme)));
    draw_stars(frame, w, h, theme);
    draw_orb(frame, sun_center(w, h), sun_radius(h), theme);
}

/// Nuvens e pássaros, a camada que se move: `drift` é quanto já andaram, em larguras.
pub(super) fn draw_air(frame: &mut Frame, size: Size, drift: f32, theme: EstudyTheme) {
    let (w, h) = (size.width, size.height);
    for (x, y, scale) in CLOUDS {
        let center = Point::new(w * carried(x, drift), h * y);
        draw_cloud(frame, center, h * scale, theme);
    }
    draw_birds(frame, size, drift, theme);
}

/// Anda para a direita e volta pela esquerda, já fora da vista.
fn carried(x: f32, drift: f32) -> f32 {
    (x + drift + 0.1).rem_euclid(1.2) - 0.1
}

fn draw_birds(frame: &mut Frame, size: Size, drift: f32, theme: EstudyTheme) {
    let (w, h) = (size.width, size.height);
    let ink = blend(theme.landscape().sky, theme.text_muted, 0.70);
    for (x, y, span) in BIRDS {
        let bob = (drift * 260.0 + x * 40.0).sin() - (x * 40.0).sin();
        let center = Point::new(w * carried(x, drift * 1.8), h * y + bob * 2.0);
        let wings = Path::new(|path| {
            path.move_to(Point::new(center.x - span, center.y));
            path.quadratic_curve_to(
                Point::new(center.x - span * 0.45, center.y - span * 0.75),
                center,
            );
            path.quadratic_curve_to(
                Point::new(center.x + span * 0.45, center.y - span * 0.75),
                Point::new(center.x + span, center.y),
            );
        });
        frame.stroke(&wings, Stroke::default().with_color(ink).with_width(1.5));
    }
}

/// Duas serras com perspectiva aérea e neve nos picos mais altos.
fn draw_ranges(frame: &mut Frame, size: Size, radius: f32, theme: EstudyTheme) {
    let h = size.height;
    let colors = theme.landscape();
    let haze = horizon(theme);
    let slate = blend(colors.sky, CategoryColor::Slate.solid(theme), 0.55);
    let back = blend(haze, slate, 0.82);
    // De noite a ardósia é mais clara que a serra: a sombra vem do céu.
    let shadow = if theme.mode == ThemeMode::Dark {
        colors.sky
    } else {
        slate
    };
    frame.fill(
        &range_path(&BACK_RANGE, size, radius),
        vertical(h * 0.34, h * 0.70, back, haze),
    );
    let (snow, lit) = moonlit(theme);
    draw_snow(frame, size, &BACK_RANGE, blend(back, snow, lit));
    draw_shaded_slopes(frame, size, &BACK_RANGE, shadow);
    let front = blend(slate, colors.leaf, 0.22);
    frame.fill(
        &range_path(&FRONT_RANGE, size, radius),
        vertical(h * 0.48, h * 0.76, front, blend(front, haze, 0.65)),
    );
    draw_snow(frame, size, &FRONT_RANGE, blend(front, snow, lit * 0.87));
    draw_shaded_slopes(frame, size, &FRONT_RANGE, shadow);
}

/// Branco da neve e do brilho na água, e quanto dele aparece: no tema escuro o cartão é quase
/// preto, então a luz vem da cor do texto.
fn moonlit(theme: EstudyTheme) -> (Color, f32) {
    if theme.mode == ThemeMode::Dark {
        (theme.text_primary, 0.42)
    } else {
        (theme.card, 0.92)
    }
}

/// Encosta direita de cada pico na sombra, que se desfaz na névoa do vale.
fn draw_shaded_slopes(frame: &mut Frame, size: Size, points: &[(f32, f32)], ink: Color) {
    let (w, h) = (size.width, size.height);
    for slopes in points.windows(3) {
        let [left, peak, right] = [slopes[0], slopes[1], slopes[2]];
        if peak.1 >= left.1 || peak.1 >= right.1 {
            continue;
        }
        let (top, foot) = (h * peak.1, h * right.1);
        let run = w * (right.0 - peak.0);
        let slope = Path::new(|path| {
            path.move_to(Point::new(w * peak.0, top));
            path.line_to(Point::new(w * right.0, foot));
            path.line_to(Point::new(run.mul_add(0.22, w * peak.0), foot));
            path.line_to(Point::new(
                run.mul_add(0.05, w * peak.0),
                f32::midpoint(top, foot),
            ));
            path.close();
        });
        let shade = |a: f32| Color { a, ..ink };
        frame.fill(&slope, vertical(top, foot, shade(0.30), shade(0.0)));
    }
}

/// Capa de neve e face iluminada em cada pico interno.
fn draw_snow(frame: &mut Frame, size: Size, points: &[(f32, f32)], color: Color) {
    let (w, h) = (size.width, size.height);
    for slopes in points.windows(3) {
        let [left, peak, right] = [slopes[0], slopes[1], slopes[2]];
        if peak.1 >= left.1 || peak.1 >= right.1 {
            continue;
        }
        let at = |(x, y): (f32, f32)| Point::new(w * x, h * y);
        let toward = |end: (f32, f32), share: f32| {
            at((
                peak.0 + (end.0 - peak.0) * share,
                peak.1 + (end.1 - peak.1) * share,
            ))
        };
        let cap = Path::new(|path| {
            path.move_to(at(peak));
            path.line_to(toward(right, 0.42));
            let base = toward(right, 0.42).y;
            path.line_to(Point::new(w * peak.0 + 7.0, base - 6.0));
            path.line_to(Point::new(w * peak.0, base + 2.0));
            path.line_to(Point::new(w * peak.0 - 8.0, base - 7.0));
            path.line_to(toward(left, 0.42));
            path.close();
        });
        frame.fill(&cap, color);
    }
}

/// Colina distante coberta de mata em alguns trechos.
fn draw_far_hill(frame: &mut Frame, size: Size, radius: f32, theme: EstudyTheme) {
    let (w, h) = (size.width, size.height);
    let colors = theme.landscape();
    let top = blend(colors.far, horizon(theme), 0.30);
    frame.fill(
        &ridge_path(&FAR, size, radius),
        vertical(h * 0.62, h, top, colors.far),
    );
    let wood = blend(colors.far, colors.leaf, 0.45);
    let mut index = 0_u16;
    let mut x = WOOD_GAP;
    while x < w {
        let share = x / w;
        if WOODS
            .iter()
            .any(|(from, to)| share >= *from && share <= *to)
        {
            let tall = h * (0.020 + 0.022 * scatter(index));
            let base = Point::new(x, h * ridge(&FAR, share) + 5.0 + 5.0 * scatter(index + 7));
            draw_pine(frame, base, tall, wood, theme);
        }
        x += WOOD_GAP;
        index = index.wrapping_add(1);
    }
}

/// Lago no vale, com o reflexo do sol.
fn draw_lake(frame: &mut Frame, size: Size, theme: EstudyTheme) {
    let (w, h) = (size.width, size.height);
    let colors = theme.landscape();
    let water = blend(colors.sky, CategoryColor::Slate.solid(theme), 0.36);
    let lake = Path::new(|path| {
        path.move_to(Point::new(w * 0.30, h * 0.86));
        path.bezier_curve_to(
            Point::new(w * 0.38, h * 0.76),
            Point::new(w * 0.62, h * 0.76),
            Point::new(w * 0.72, h * 0.86),
        );
        path.bezier_curve_to(
            Point::new(w * 0.62, h * 1.0),
            Point::new(w * 0.40, h * 1.0),
            Point::new(w * 0.30, h * 0.86),
        );
        path.close();
    });
    frame.fill(&lake, vertical(h * 0.78, h, horizon(theme), water));
    let sun = sun_center(w, h).x;
    let glint = blend(water, theme.sun_color(), 0.75);
    for (row, half) in [(0.815, 15.0), (0.845, 24.0), (0.878, 13.0), (0.912, 19.0)] {
        frame.stroke(
            &Path::line(
                Point::new(sun - half, h * row),
                Point::new(sun + half, h * row),
            ),
            Stroke::default().with_color(glint).with_width(1.6),
        );
    }
    let (shine, lit) = moonlit(theme);
    let ripple = blend(water, shine, lit * 0.76);
    for (x, row, len) in [
        (0.385, 0.87, 34.0),
        (0.450, 0.83, 22.0),
        (0.520, 0.91, 40.0),
        (0.575, 0.85, 18.0),
    ] {
        frame.stroke(
            &Path::line(Point::new(w * x, h * row), Point::new(w * x + len, h * row)),
            Stroke::default().with_color(ripple).with_width(1.2),
        );
    }
}

/// Colina da frente com arvoredo, tufos de capim e flores.
fn draw_foreground(frame: &mut Frame, size: Size, radius: f32, theme: EstudyTheme) {
    let (w, h) = (size.width, size.height);
    let colors = theme.landscape();
    let near = ridge_path(&NEAR, size, radius);
    let bottom = blend(colors.near, colors.leaf, 0.50);
    frame.fill(&near, vertical(h * 0.76, h, colors.near, bottom));
    // Fio de luz no alto da colina.
    let rim = Path::new(|path| {
        path.move_to(Point::new(0.0, h * ridge(&NEAR, 0.0)));
        for step in 1..=STEPS {
            let x = f32::from(step) / f32::from(STEPS);
            path.line_to(Point::new(w * x, h * ridge(&NEAR, x)));
        }
    });
    let light = blend(colors.near, theme.sun_color(), 0.35);
    frame.stroke(&rim, Stroke::default().with_color(light).with_width(1.5));
    for (x, scale, tree) in GROVE {
        let base = Point::new(w * x, h * (ridge(&NEAR, x) + 0.055));
        draw_shadow(frame, base, h * scale, theme);
        match tree {
            Tree::Round => draw_round_tree(frame, base, h * scale, theme),
            Tree::Pine => draw_pine(frame, base, h * scale, colors.leaf, theme),
        }
    }
    draw_grass(frame, size, theme);
    draw_flowers(frame, size, theme);
}

fn draw_grass(frame: &mut Frame, size: Size, theme: EstudyTheme) {
    let (w, h) = (size.width, size.height);
    let colors = theme.landscape();
    let blade = blend(colors.near, colors.leaf, 0.80);
    let stroke = Stroke::default().with_color(blade).with_width(1.3);
    for index in 0..46_u16 {
        let share = (f32::from(index) + scatter(index)) / 46.0;
        let depth = 0.06 + 0.10 * scatter(index + 101);
        let foot = Point::new(w * share, h * (ridge(&NEAR, share) + depth).min(0.97));
        for (dx, dy) in [(-3.0, -5.0), (0.0, -7.0), (3.0, -5.0)] {
            frame.stroke(
                &Path::line(foot, Point::new(foot.x + dx, foot.y + dy)),
                stroke,
            );
        }
    }
    if theme.mode == ThemeMode::Dark {
        for index in 0..14_u16 {
            let share = scatter(index + 31);
            let fly = Point::new(w * share, h * (0.66 + 0.26 * scatter(index + 57)));
            let glow = theme.sun_color();
            frame.fill(&Path::circle(fly, 3.5), Color { a: 0.18, ..glow });
            frame.fill(&Path::circle(fly, 1.3), glow);
        }
    }
}

fn draw_flowers(frame: &mut Frame, size: Size, theme: EstudyTheme) {
    let (w, h) = (size.width, size.height);
    for (index, (x, category)) in (0_u16..).zip(FLOWERS) {
        let tint = category.solid(theme);
        for bloom in 0..3_u16 {
            let dx = f32::from(bloom) * 9.0 - 9.0;
            let drop = 0.075 + 0.05 * scatter(index * 3 + bloom);
            let center = Point::new(w * x + dx, h * (ridge(&NEAR, x) + drop).min(0.96));
            frame.fill(&Path::circle(center, 2.6), tint);
            frame.fill(&Path::circle(center, 1.0), theme.sun_color());
        }
    }
}

/// Sombra achatada sob uma árvore.
fn draw_shadow(frame: &mut Frame, base: Point, size: f32, theme: EstudyTheme) {
    let shade = blend(theme.landscape().near, theme.landscape().leaf, 0.55);
    let oval = Path::new(|path| {
        path.move_to(Point::new(base.x - size, base.y));
        path.quadratic_curve_to(
            Point::new(base.x, base.y - size * 0.35),
            Point::new(base.x + size * 1.5, base.y),
        );
        path.quadratic_curve_to(
            Point::new(base.x, base.y + size * 0.35),
            Point::new(base.x - size, base.y),
        );
        path.close();
    });
    frame.fill(&oval, shade);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ridge_passes_through_control_points_and_stays_between_them() {
        for (x, y) in NEAR {
            assert!((ridge(&NEAR, x) - y).abs() < 1e-5);
        }
        let middle = ridge(&NEAR, 0.08);
        assert!(middle < 0.83 && middle > 0.78);
        assert!((ridge(&NEAR, 2.0) - 0.76).abs() < 1e-5);
    }
}
