//! Peças de cenário compartilhadas: astro, estrelas, nuvens e árvores.

use estudy_ui_kit::{EstudyTheme, ThemeMode};
use iced::widget::canvas::{Frame, Path};
use iced::{Color, Point, Size};

/// Posições das estrelas, em frações da largura e da altura.
const STARS: [(f32, f32); 9] = [
    (0.08, 0.12),
    (0.21, 0.07),
    (0.37, 0.16),
    (0.46, 0.06),
    (0.55, 0.20),
    (0.71, 0.09),
    (0.79, 0.24),
    (0.88, 0.11),
    (0.95, 0.30),
];

const fn with_alpha(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

/// Sol com halo de dia; lua crescente à noite.
pub(super) fn draw_orb(frame: &mut Frame, center: Point, radius: f32, theme: EstudyTheme) {
    let glow = theme.sun_color();
    let night = theme.mode == ThemeMode::Dark;
    let strength = if night { 0.016 } else { 0.042 };
    // Muitos discos fracos somados: o halo some aos poucos, sem anel marcado.
    for ring in (1..=9_u8).rev() {
        let reach = f32::from(ring).mul_add(0.14, 1.0);
        frame.fill(
            &Path::circle(center, radius * reach),
            with_alpha(glow, strength),
        );
    }
    if night {
        frame.fill(&crescent(center, radius), glow);
        return;
    }
    frame.fill(&Path::circle(center, radius), glow);
}

/// Meia-lua desenhada como forma própria, para não depender da cor do céu.
fn crescent(center: Point, radius: f32) -> Path {
    let at = |dx: f32, dy: f32| Point::new(center.x + radius * dx, center.y + radius * dy);
    Path::new(|path| {
        path.move_to(at(0.25, -1.0));
        path.bezier_curve_to(at(-1.35, -1.0), at(-1.35, 1.0), at(0.25, 1.0));
        path.bezier_curve_to(at(-0.55, 0.55), at(-0.55, -0.55), at(0.25, -1.0));
        path.close();
    })
}

/// Estrelas, só no modo escuro.
pub(super) fn draw_stars(frame: &mut Frame, width: f32, height: f32, theme: EstudyTheme) {
    if theme.mode != ThemeMode::Dark {
        return;
    }
    let color = with_alpha(theme.text_primary, 0.45);
    for (index, (x, y)) in STARS.iter().enumerate() {
        let radius = if index % 3 == 0 { 1.8 } else { 1.1 };
        frame.fill(
            &Path::circle(Point::new(width * x, height * y), radius),
            color,
        );
    }
}

/// Mistura opaca entre duas cores.
pub(super) fn blend(base: Color, over: Color, amount: f32) -> Color {
    let t = amount.clamp(0.0, 1.0);
    Color {
        r: base.r + (over.r - base.r) * t,
        g: base.g + (over.g - base.g) * t,
        b: base.b + (over.b - base.b) * t,
        a: 1.0,
    }
}

/// Valor entre `0` e `1` que parece aleatório e não muda entre quadros.
pub(crate) fn scatter(index: u16) -> f32 {
    let mixed = u32::from(index).wrapping_add(1).wrapping_mul(2_654_435_761);
    f32::from(u16::try_from(mixed >> 16).unwrap_or(0)) / f32::from(u16::MAX)
}

/// Nuvem fofa de base reta, com a barriga sombreada; `scale` é o raio central.
pub(super) fn draw_cloud(frame: &mut Frame, center: Point, scale: f32, theme: EstudyTheme) {
    let dark = theme.mode == ThemeMode::Dark;
    let sky = theme.landscape().sky;
    // Opacas, para as bolhas sobrepostas não marcarem emendas.
    let shade = blend(sky, theme.card, if dark { 0.07 } else { 0.45 });
    let light = blend(sky, theme.card, if dark { 0.14 } else { 0.95 });
    puff(
        frame,
        Point::new(center.x, center.y + scale * 0.22),
        scale,
        shade,
    );
    puff(frame, center, scale * 0.95, light);
}

fn puff(frame: &mut Frame, center: Point, scale: f32, color: Color) {
    let at = |dx: f32, dy: f32| Point::new(center.x + scale * dx, center.y + scale * dy);
    for (dx, dy, radius) in [
        (0.0, 0.0, 1.0),
        (-1.15, 0.38, 0.62),
        (0.95, 0.22, 0.78),
        (1.85, 0.55, 0.45),
        (-2.0, 0.62, 0.36),
    ] {
        frame.fill(&Path::circle(at(dx, dy), scale * radius), color);
    }
    frame.fill(
        &Path::rectangle(at(-2.0, 0.45), Size::new(scale * 3.85, scale * 0.55)),
        color,
    );
}

fn draw_trunk(frame: &mut Frame, base: Point, height: f32, width: f32, theme: EstudyTheme) {
    frame.fill(
        &Path::rounded_rectangle(
            Point::new(base.x - width / 2.0, base.y - height),
            Size::new(width, height),
            (width / 2.0).into(),
        ),
        theme.landscape().wood,
    );
}

/// Árvore de copa fofa em dois tons; `size` é o raio da copa e `base` o pé.
pub(super) fn draw_round_tree(frame: &mut Frame, base: Point, size: f32, theme: EstudyTheme) {
    let colors = theme.landscape();
    let shade = blend(colors.leaf, colors.near, 0.10);
    let light = blend(colors.leaf, colors.near, 0.55);
    draw_trunk(frame, base, size * 1.5, (size * 0.26).max(2.0), theme);
    let at = |dx: f32, dy: f32| Point::new(base.x + size * dx, base.y + size * dy);
    for (dx, dy, radius) in [(-0.68, -1.55, 0.70), (0.68, -1.6, 0.74), (0.0, -2.1, 0.98)] {
        frame.fill(&Path::circle(at(dx, dy), size * radius), shade);
    }
    for (dx, dy, radius) in [
        (-0.62, -1.75, 0.50),
        (-0.18, -2.35, 0.62),
        (0.35, -1.95, 0.40),
    ] {
        frame.fill(&Path::circle(at(dx, dy), size * radius), light);
    }
    frame.fill(
        &Path::circle(at(-0.38, -2.52), size * 0.24),
        blend(light, colors.sky, 0.35),
    );
}

/// Pinheiro de quatro saias, com a metade esquerda iluminada.
pub(super) fn draw_pine(
    frame: &mut Frame,
    base: Point,
    size: f32,
    color: Color,
    theme: EstudyTheme,
) {
    draw_trunk(frame, base, size * 0.7, (size * 0.22).max(1.2), theme);
    let at = |dx: f32, dy: f32| Point::new(base.x + size * dx, base.y + size * dy);
    let lit = blend(color, theme.landscape().near, 0.40);
    for (bottom, half, top) in [
        (-0.50, 1.10, -1.80),
        (-1.10, 0.95, -2.35),
        (-1.70, 0.78, -2.90),
        (-2.30, 0.55, -3.45),
    ] {
        let tier = Path::new(|path| {
            path.move_to(at(0.0, top));
            path.quadratic_curve_to(at(half * 0.40, bottom - 0.40), at(half, bottom));
            path.quadratic_curve_to(at(0.0, bottom + 0.30), at(-half, bottom));
            path.quadratic_curve_to(at(-half * 0.40, bottom - 0.40), at(0.0, top));
            path.close();
        });
        frame.fill(&tier, color);
        let lit_half = Path::new(|path| {
            path.move_to(at(0.0, top));
            path.quadratic_curve_to(at(-half * 0.40, bottom - 0.40), at(-half, bottom));
            path.quadratic_curve_to(at(-half * 0.5, bottom + 0.15), at(0.0, bottom + 0.12));
            path.close();
        });
        frame.fill(&lit_half, lit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scatter_is_stable_bounded_and_spread() {
        assert!((scatter(5) - scatter(5)).abs() < f32::EPSILON);
        assert!((0..500).all(|i| (0.0..=1.0).contains(&scatter(i))));
        assert!((scatter(1) - scatter(2)).abs() > 0.1);
    }
}
