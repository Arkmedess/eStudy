//! Miniaturas desenhadas: a janela em cada tema, os fundos da Início e os mostradores.

use std::cell::Cell;

use estudy_ui_kit::{
    CategoryColor, ClockFace, EstudyTheme, Scene, ThemeMode, ThemePreset, scene_handle,
};
use iced::border::Radius;
use iced::widget::Canvas;
use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};

use super::view::WallArt;
use crate::shared::clock_face::Dial;

/// Desenho da miniatura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Drawing {
    /// A janela do app no tema dado.
    Window,
    /// Um fundo da Início.
    Wall(WallArt),
    /// Um mostrador do foco.
    Clock(ClockFace),
}

/// Largura em que as cenas são desenhadas antes de encolher, para manter as proporções.
const SCENE_WIDTH: f32 = 480.0;

struct Thumb {
    scene: Drawing,
    theme: EstudyTheme,
}

type Key = (Drawing, ThemePreset, ThemeMode, u32, u32);

#[derive(Default)]
struct ThumbCache {
    cache: canvas::Cache,
    key: Cell<Option<Key>>,
}

/// Miniatura com a altura dada, ocupando a largura.
pub(super) fn thumb<'a, Message: 'a>(
    scene: Drawing,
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
                Drawing::Window => draw_window(frame, &pen, self.theme),
                Drawing::Wall(WallArt::Hills) => {
                    draw_hills(frame, Rectangle::with_size(frame.size()), 8.0, self.theme);
                }
                Drawing::Wall(WallArt::Paper) => draw_paper(frame, self.theme),
                Drawing::Wall(WallArt::Plain) => pen.fill(frame, FULL, 8.0, self.theme.bg),
                Drawing::Wall(WallArt::Scene(scene)) => {
                    draw_scene(
                        frame,
                        Rectangle::with_size(frame.size()),
                        (8.0, self.theme.card),
                        (scene, self.theme),
                    );
                }
                Drawing::Clock(face) => draw_clock(
                    frame,
                    face,
                    frame.center(),
                    frame.size().height * 0.5,
                    self.theme,
                ),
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

    fn fill(
        &self,
        frame: &mut Frame,
        [x, y, w, h]: [f32; 4],
        radius: impl Into<Radius>,
        color: Color,
    ) {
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

/// A cena no retângulo dado.
fn draw_scene(
    frame: &mut Frame,
    area: Rectangle,
    (radius, behind): (f32, Color),
    (scene, theme): (Scene, EstudyTheme),
) {
    let scale = SCENE_WIDTH / area.width.max(1.0);
    let art = scene_handle(
        (scene, theme.mode),
        (SCENE_WIDTH, area.height * scale),
        radius * scale,
        behind,
    );
    frame.draw_svg(area, &art);
}

fn draw_clock(frame: &mut Frame, face: ClockFace, center: Point, half: f32, theme: EstudyTheme) {
    let dial = Dial {
        face,
        center,
        half,
        progress: 0.4,
        color: theme.vivid(),
    };
    dial.draw(frame, theme);
}

fn draw_window(frame: &mut Frame, pen: &Pen, theme: EstudyTheme) {
    let size = frame.size();
    let round = theme.card_radius() * 0.3;
    pen.fill(frame, FULL, 8.0, theme.bg);
    pen.fill(frame, [3.5, 6.0, 6.0, 10.0], 2.5, theme.accent);
    let areas = [
        CategoryColor::Sage,
        CategoryColor::Terracotta,
        CategoryColor::Ochre,
        CategoryColor::Lavender,
    ];
    let tile = theme.tile_radius(size.height * 0.086);
    for (color, y) in areas.into_iter().zip([24.0, 36.0, 48.0, 60.0]) {
        pen.fill(frame, [3.9, y, 5.2, 8.6], tile, color.chip(theme));
    }
    let banner = Rectangle::new(
        Point::new(size.width * 0.13, size.height * 0.06),
        Size::new(size.width * 0.835, size.height * 0.3),
    );
    match theme.preset.scene() {
        Some(scene) => draw_scene(frame, banner, (round, theme.bg), (scene, theme)),
        None => draw_hills(frame, banner, round, theme),
    }
    pen.fill(frame, [16.5, 11.0, 27.0, 4.2], 2.0, theme.text_primary);
    pen.fill(frame, [16.5, 18.5, 16.0, 3.0], 2.0, theme.text_muted);
    pen.fill(frame, [13.0, 41.0, 51.0, 53.0], round, theme.card);
    pen.fill(frame, [16.5, 46.0, 19.0, 4.0], 2.0, theme.text_primary);
    for (y, width) in [(55.0, 27.0), (67.5, 20.0), (80.0, 24.0)] {
        pen.fill(frame, [16.5, y, 44.0, 9.5], 2.5, theme.surface_soft);
        pen.fill(frame, [18.5, y + 3.2, 2.0, 3.4], 2.0, theme.accent);
        pen.fill(frame, [23.0, y + 3.2, width, 3.4], 1.5, theme.text_muted);
    }
    pen.fill(frame, [67.0, 41.0, 29.5, 53.0], round, theme.card);
    let center = Point::new(size.width * 0.8175, size.height * 0.62);
    draw_clock(
        frame,
        theme.preset.clock(),
        center,
        size.height * 0.17,
        theme,
    );
    pen.fill(frame, [73.5, 84.0, 16.5, 6.0], round, theme.accent);
}

fn draw_hills(frame: &mut Frame, area: Rectangle, radius: f32, theme: EstudyTheme) {
    frame.with_save(|frame| {
        frame.translate(Vector::new(area.x, area.y));
        draw_hills_at_origin(frame, area.size(), radius, theme);
    });
}

fn draw_hills_at_origin(frame: &mut Frame, size: Size, radius: f32, theme: EstudyTheme) {
    let Size { width, height } = size;
    let land = theme.landscape();
    Pen::new(size).fill(frame, FULL, radius, land.sky);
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
            path.line_to(Point::new(width, height - radius));
            path.quadratic_curve_to(
                Point::new(width, height),
                Point::new(width - radius, height),
            );
            path.line_to(Point::new(radius, height));
            path.quadratic_curve_to(Point::new(0.0, height), Point::new(0.0, height - radius));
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
