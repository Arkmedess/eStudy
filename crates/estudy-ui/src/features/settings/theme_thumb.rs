//! Miniaturas desenhadas: a janela em cada tema e os fundos da Início.

use std::cell::Cell;

use estudy_ui_kit::{CategoryColor, EstudyTheme, ThemeMode, ThemePreset};
use iced::widget::Canvas;
use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke};
use iced::{Color, Element, Length, Point, Radians, Rectangle, Renderer, Size, Theme, mouse};

/// Desenho da miniatura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Scene {
    /// A janela do app no tema dado.
    Window,
    /// Paisagem.
    Hills,
    /// Papel pautado.
    Paper,
    /// Nada.
    Plain,
}

struct Thumb {
    scene: Scene,
    theme: EstudyTheme,
}

type Key = (Scene, ThemePreset, ThemeMode, u32, u32);

#[derive(Default)]
struct ThumbCache {
    cache: canvas::Cache,
    key: Cell<Option<Key>>,
}

/// Miniatura com a altura dada, ocupando a largura.
pub(super) fn thumb<'a, Message: 'a>(
    scene: Scene,
    height: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    Canvas::new(Thumb { scene, theme })
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .into()
}

impl<Message> canvas::Program<Message> for Thumb {
    type State = ThumbCache;

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let key = (
            self.scene,
            self.theme.preset,
            self.theme.mode,
            bounds.width.to_bits(),
            bounds.height.to_bits(),
        );
        if state.key.get() != Some(key) {
            state.cache.clear();
            state.key.set(Some(key));
        }
        vec![state.cache.draw(renderer, bounds.size(), |frame| {
            let pen = Pen::new(frame.size());
            match self.scene {
                Scene::Window => draw_window(frame, &pen, self.theme),
                Scene::Hills => draw_hills(frame, self.theme),
                Scene::Paper => draw_paper(frame, self.theme),
                Scene::Plain => pen.fill(frame, FULL, 8.0, self.theme.bg),
            }
        })]
    }
}

/// Medidas em centésimos da miniatura.
struct Pen {
    size: Size,
}

const FULL: [f32; 4] = [0.0, 0.0, 100.0, 100.0];

impl Pen {
    const fn new(size: Size) -> Self {
        Self { size }
    }

    fn fill(&self, frame: &mut Frame, [x, y, w, h]: [f32; 4], radius: f32, color: Color) {
        let unit = Size::new(self.size.width / 100.0, self.size.height / 100.0);
        frame.fill(
            &Path::rounded_rectangle(
                Point::new(x * unit.width, y * unit.height),
                Size::new(w * unit.width, h * unit.height),
                radius.into(),
            ),
            color,
        );
    }
}

fn draw_window(frame: &mut Frame, pen: &Pen, theme: EstudyTheme) {
    pen.fill(frame, FULL, 8.0, theme.bg);
    pen.fill(frame, [3.5, 6.0, 6.0, 10.0], 2.5, theme.accent);
    let areas = [
        CategoryColor::Sage,
        CategoryColor::Terracotta,
        CategoryColor::Ochre,
        CategoryColor::Lavender,
    ];
    for (color, y) in areas.into_iter().zip([24.0, 36.0, 48.0, 60.0]) {
        pen.fill(frame, [3.9, y, 5.2, 8.6], 2.0, color.chip(theme));
    }
    pen.fill(frame, [13.0, 6.0, 83.5, 22.0], 4.0, theme.accent);
    pen.fill(frame, [16.5, 12.0, 27.0, 4.2], 2.0, theme.on_accent);
    pen.fill(frame, [16.5, 19.5, 16.0, 3.0], 2.0, theme.on_accent);
    pen.fill(frame, [13.0, 34.0, 51.0, 60.0], 4.0, theme.card);
    pen.fill(frame, [16.5, 40.0, 19.0, 4.0], 2.0, theme.text_primary);
    for (y, width) in [(50.0, 27.0), (63.5, 20.0), (77.0, 24.0)] {
        pen.fill(frame, [16.5, y, 44.0, 10.0], 2.5, theme.surface_soft);
        pen.fill(frame, [18.5, y + 3.4, 2.0, 3.4], 2.0, theme.accent);
        pen.fill(frame, [23.0, y + 3.4, width, 3.4], 1.5, theme.text_muted);
    }
    pen.fill(frame, [67.0, 34.0, 29.5, 60.0], 4.0, theme.card);
    let size = frame.size();
    let center = Point::new(size.width * 0.817, size.height * 0.58);
    let radius = size.height * 0.15;
    let stroke = Stroke::default().with_width(size.height * 0.045);
    frame.stroke(
        &Path::circle(center, radius),
        stroke.with_color(theme.surface_soft),
    );
    let arc = Path::new(|builder| {
        builder.arc(canvas::path::Arc {
            center,
            radius,
            start_angle: Radians(-std::f32::consts::FRAC_PI_2),
            end_angle: Radians(0.4),
        });
    });
    frame.stroke(&arc, stroke.with_color(theme.accent));
    pen.fill(frame, [73.5, 82.0, 16.5, 6.5], 3.0, theme.accent);
}

fn draw_hills(frame: &mut Frame, theme: EstudyTheme) {
    let Size { width, height } = frame.size();
    let land = theme.landscape();
    Pen::new(frame.size()).fill(frame, FULL, 8.0, land.sky);
    frame.fill(
        &Path::circle(
            Point::new(width * 0.72, height * 0.3),
            (height * 0.12).min(14.0),
        ),
        theme.sun_color(),
    );
    for (top, dip, color) in [(0.62, 0.42, land.far), (0.74, 0.62, land.near)] {
        let hill = Path::new(|path| {
            path.move_to(Point::new(0.0, height * top));
            path.bezier_curve_to(
                Point::new(width * 0.3, height * dip),
                Point::new(width * 0.6, height * (top + 0.16)),
                Point::new(width, height * (dip + 0.08)),
            );
            path.line_to(Point::new(width, height - 8.0));
            path.quadratic_curve_to(Point::new(width, height), Point::new(width - 8.0, height));
            path.line_to(Point::new(8.0, height));
            path.quadratic_curve_to(Point::new(0.0, height), Point::new(0.0, height - 8.0));
            path.close();
        });
        frame.fill(&hill, color);
    }
}

fn draw_paper(frame: &mut Frame, theme: EstudyTheme) {
    let Size { width, height } = frame.size();
    Pen::new(frame.size()).fill(frame, FULL, 8.0, theme.card_hover);
    let line = Stroke::default()
        .with_width(1.0)
        .with_color(theme.border_subtle);
    for step in [0.2, 0.36, 0.52, 0.68] {
        let y = height * step;
        frame.stroke(
            &Path::line(Point::new(10.0, y), Point::new(width - 10.0, y)),
            line,
        );
    }
}
