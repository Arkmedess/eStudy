//! Fundo do jardim: céu, colinas, cerca, gramado e flores.

use std::cell::Cell;

use estudy_ui_kit::{CategoryColor, EstudyTheme, RADIUS_CARD, ThemeMode, ThemePreset};
use iced::widget::Canvas;
use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke, gradient};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

use super::scenery::{draw_cloud, draw_orb, draw_stars};
use super::wallpaper::clamped_corner_radius;

/// Distância entre as estacas da cerca.
const POST_GAP: f32 = 26.0;
/// Onde começa o gramado, em fração da altura.
const GROUND: f32 = 0.74;
/// Flores: posição em frações da cena e cor.
const FLOWERS: [(f32, f32, CategoryColor); 7] = [
    (0.05, 0.86, CategoryColor::Coral),
    (0.11, 0.93, CategoryColor::Ochre),
    (0.22, 0.89, CategoryColor::Lavender),
    (0.48, 0.95, CategoryColor::Coral),
    (0.74, 0.91, CategoryColor::Ochre),
    (0.86, 0.95, CategoryColor::Lavender),
    (0.94, 0.85, CategoryColor::Coral),
];

/// Abscissas das estacas, centralizadas na largura.
fn fence_posts(width: f32) -> Vec<f32> {
    let mut posts = Vec::new();
    if width <= POST_GAP {
        return posts;
    }
    let mut x = width.rem_euclid(POST_GAP) / 2.0 + POST_GAP / 2.0;
    while x < width {
        posts.push(x);
        x += POST_GAP;
    }
    posts
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SceneKey {
    preset: ThemePreset,
    mode: ThemeMode,
    width: u32,
    height: u32,
}

/// Cache de geometria da cena, invalidado por tema e tamanho.
#[derive(Default)]
pub(crate) struct SceneCache {
    cache: canvas::Cache,
    key: Cell<Option<SceneKey>>,
}

struct SceneProgram {
    theme: EstudyTheme,
}

impl<Message> canvas::Program<Message> for SceneProgram {
    type State = SceneCache;

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let key = SceneKey {
            preset: self.theme.preset,
            mode: self.theme.mode,
            width: bounds.width.round().to_bits(),
            height: bounds.height.round().to_bits(),
        };
        if state.key.get() != Some(key) {
            state.cache.clear();
            state.key.set(Some(key));
        }
        let geometry = state.cache.draw(renderer, bounds.size(), |frame| {
            draw_scene(frame, bounds.size(), self.theme);
        });
        vec![geometry]
    }
}

/// Cena do jardim na largura disponível.
pub(super) fn view_garden_backdrop<'a, Message: 'a>(
    height: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    Canvas::new(SceneProgram { theme })
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .into()
}

fn draw_scene(frame: &mut Frame, size: Size, theme: EstudyTheme) {
    let (w, h) = (size.width, size.height);
    let radius = clamped_corner_radius(w, h, RADIUS_CARD);
    let colors = theme.landscape();
    let card = Path::rounded_rectangle(Point::ORIGIN, size, radius.into());
    let sky = gradient::Linear::new(Point::ORIGIN, Point::new(0.0, h))
        .add_stop(0.0, colors.sky)
        .add_stop(1.0, theme.card);
    frame.fill(&card, sky);

    draw_stars(frame, w, h * 0.7, theme);
    draw_orb(frame, Point::new(w * 0.83, h * 0.22), h * 0.10, theme);
    draw_cloud(frame, Point::new(w * 0.20, h * 0.18), h * 0.065, theme);
    draw_cloud(frame, Point::new(w * 0.55, h * 0.11), h * 0.045, theme);

    draw_hill(frame, size, (0.62, 0.30, 0.56), colors.far);
    draw_fence(frame, size, theme);
    draw_ground(frame, size, radius, theme);
    for (x, y, category) in FLOWERS {
        draw_flower(
            frame,
            Point::new(w * x, h * y),
            category.solid(theme),
            theme,
        );
    }
}

/// Morro em uma curva: alturas (esquerda, pico, direita) em frações da cena.
fn draw_hill(frame: &mut Frame, size: Size, (left, peak, right): (f32, f32, f32), color: Color) {
    let (w, h) = (size.width, size.height);
    let hill = Path::new(|path| {
        path.move_to(Point::new(0.0, h * left));
        path.bezier_curve_to(
            Point::new(w * 0.28, h * peak),
            Point::new(w * 0.62, h * 0.80),
            Point::new(w, h * right),
        );
        path.line_to(Point::new(w, h * 0.85));
        path.line_to(Point::new(0.0, h * 0.85));
        path.close();
    });
    frame.fill(&hill, color);
}

fn draw_fence(frame: &mut Frame, size: Size, theme: EstudyTheme) {
    let wood = Color {
        a: 0.75,
        ..theme.landscape().wood
    };
    let (w, h) = (size.width, size.height);
    let top = h * (GROUND - 0.15);
    for y in [h * (GROUND - 0.11), h * (GROUND - 0.04)] {
        frame.stroke(
            &Path::line(Point::new(0.0, y), Point::new(w, y)),
            Stroke::default().with_color(wood).with_width(3.0),
        );
    }
    for x in fence_posts(w) {
        let post = Path::new(|path| {
            path.move_to(Point::new(x - 3.0, h * GROUND));
            path.line_to(Point::new(x - 3.0, top));
            path.line_to(Point::new(x, top - 5.0));
            path.line_to(Point::new(x + 3.0, top));
            path.line_to(Point::new(x + 3.0, h * GROUND));
            path.close();
        });
        frame.fill(&post, wood);
    }
}

fn draw_ground(frame: &mut Frame, size: Size, radius: f32, theme: EstudyTheme) {
    let (w, h) = (size.width, size.height);
    let ground = Path::new(|path| {
        path.move_to(Point::new(0.0, h * GROUND));
        path.quadratic_curve_to(
            Point::new(w * 0.5, h * (GROUND - 0.07)),
            Point::new(w, h * GROUND),
        );
        path.line_to(Point::new(w, h - radius));
        path.quadratic_curve_to(Point::new(w, h), Point::new(w - radius, h));
        path.line_to(Point::new(radius, h));
        path.quadratic_curve_to(Point::new(0.0, h), Point::new(0.0, h - radius));
        path.close();
    });
    frame.fill(&ground, theme.landscape().near);
}

fn draw_flower(frame: &mut Frame, center: Point, color: Color, theme: EstudyTheme) {
    let stem = Path::line(center, Point::new(center.x, center.y + 7.0));
    frame.stroke(
        &stem,
        Stroke::default()
            .with_color(theme.landscape().leaf)
            .with_width(1.5),
    );
    for (dx, dy) in [(-2.6, 0.0), (2.6, 0.0), (0.0, -2.6), (0.0, 2.6)] {
        let petal = Point::new(center.x + dx, center.y + dy);
        frame.fill(&Path::circle(petal, 2.4), color);
    }
    frame.fill(&Path::circle(center, 1.8), theme.sun_color());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fence_posts_stay_inside_and_centered() {
        let posts = fence_posts(300.0);
        assert!(posts.len() >= 10);
        let first = posts.first().copied().unwrap_or_default();
        let last = posts.last().copied().unwrap_or_default();
        assert!(first > 0.0 && last < 300.0);
        assert!((first - (300.0 - last)).abs() < 1e-3);
        assert_eq!(fence_posts(10.0), [] as [f32; 0]);
    }
}
