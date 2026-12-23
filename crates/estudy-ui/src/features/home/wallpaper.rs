//! Papel de parede suave da faixa superior da Início (`Colinas`, `Papel` ou `Sem fundo`).

use std::cell::Cell;

use estudy_ui_kit::{CategoryColor, EstudyTheme, RADIUS_CARD, ThemeMode, ThemePreset};
use iced::time::{Duration, Instant};
use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke};
use iced::widget::{Canvas, Space};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, mouse, window};

use super::hills::{draw_air, draw_hills};
use super::layout::Wallpaper;
use super::scenery::blend;

const PAPER_LINE_GAP: f32 = 24.0;
const PAPER_FIRST_LINE_Y: f32 = 28.0;
const PAPER_BOTTOM_MARGIN: f32 = 14.0;
const PAPER_HORIZONTAL_PADDING: f32 = 20.0;
const PAPER_MARGIN_X: f32 = 56.0;
const MIN_WIDTH_FOR_MARGIN_LINE: f32 = 180.0;

/// Limita o raio dos cantos para não ultrapassar metade da largura ou altura.
#[must_use]
pub(crate) fn clamped_corner_radius(width: f32, height: f32, radius: f32) -> f32 {
    radius
        .max(0.0)
        .min(width.max(0.0) * 0.5)
        .min(height.max(0.0) * 0.5)
}

/// Calcula o centro do sol no papel de parede de colinas.
#[must_use]
pub(crate) fn sun_center(width: f32, height: f32) -> Point {
    Point::new(width * 0.66, height * 0.23)
}

/// Calcula o raio do sol proporcional à altura da faixa.
#[must_use]
pub(crate) fn sun_radius(height: f32) -> f32 {
    (height * 0.12).clamp(14.0, 24.0)
}

/// Retorna as ordenadas das linhas de pauta dentro da altura informada.
#[must_use]
pub(crate) fn ruled_line_ys(height: f32, start_y: f32, gap: f32, bottom_margin: f32) -> Vec<f32> {
    if gap <= 0.0 || height <= start_y + bottom_margin {
        return Vec::new();
    }
    let limit = height - bottom_margin;
    let mut ys = Vec::new();
    let mut y = start_y;
    while y <= limit {
        ys.push(y);
        y += gap;
    }
    ys
}

const fn with_alpha(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

/// Programa `Canvas` que desenha o fundo suave (`Hills` ou `Paper`).
pub(crate) struct WallpaperProgram {
    kind: Wallpaper,
    breeze: bool,
    theme: EstudyTheme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WallpaperCacheKey {
    kind: u8,
    preset: ThemePreset,
    mode: ThemeMode,
    width: u32,
    height: u32,
}

/// Larguras que as nuvens andam por segundo.
const WIND: f32 = 0.012;
/// Quadros da brisa: 30 por segundo bastam para um movimento lento.
const BREEZE_FRAME: Duration = Duration::from_millis(33);

/// Vento sobre a paisagem: só sopra com o ponteiro em cima dela.
#[derive(Default)]
struct Breeze {
    over: bool,
    drift: f32,
    last: Option<Instant>,
}

impl Breeze {
    /// Avança até `now`; devolve quando pedir o próximo quadro, se ainda houver vento.
    fn blow(&mut self, now: Instant) -> Option<Instant> {
        if !self.over {
            self.last = None;
            return None;
        }
        let elapsed = self.last.map_or(Duration::ZERO, |last| now - last);
        self.drift = (self.drift + elapsed.as_secs_f32().min(0.1) * WIND).rem_euclid(1.2);
        self.last = Some(now);
        Some(now + BREEZE_FRAME)
    }
}

/// Cache de geometria do [`WallpaperProgram`], invalidado por variante, tema e tamanho.
#[derive(Default)]
pub(crate) struct WallpaperCache {
    cache: canvas::Cache,
    key: Cell<Option<WallpaperCacheKey>>,
    breeze: Breeze,
}

const fn wallpaper_key_id(kind: Wallpaper) -> u8 {
    match kind {
        Wallpaper::Hills => 0,
        Wallpaper::Paper => 1,
        Wallpaper::Plain => 2,
    }
}

impl<Message> canvas::Program<Message> for WallpaperProgram {
    type State = WallpaperCache;

    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        if self.kind != Wallpaper::Hills || !self.breeze {
            return None;
        }
        match event {
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft) => {
                let over = cursor.is_over(bounds);
                let arrived = over && !state.breeze.over;
                state.breeze.over = over;
                arrived.then(canvas::Action::request_redraw)
            }
            canvas::Event::Window(window::Event::RedrawRequested(now)) => state
                .breeze
                .blow(*now)
                .map(canvas::Action::request_redraw_at),
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let key = WallpaperCacheKey {
            kind: wallpaper_key_id(self.kind),
            preset: self.theme.preset,
            mode: self.theme.mode,
            width: bounds.width.round().to_bits(),
            height: bounds.height.round().to_bits(),
        };
        if state.key.get() != Some(key) {
            state.cache.clear();
            state.key.set(Some(key));
        }

        let geometry = state
            .cache
            .draw(renderer, bounds.size(), |frame| match self.kind {
                Wallpaper::Hills => draw_hills(frame, bounds.size(), self.theme),
                Wallpaper::Paper => draw_paper(frame, bounds.size(), self.theme),
                Wallpaper::Plain => {}
            });
        let mut layers = vec![geometry];
        if self.kind == Wallpaper::Hills {
            let mut air = Frame::new(renderer, bounds.size());
            draw_air(&mut air, bounds.size(), state.breeze.drift, self.theme);
            layers.push(air.into_geometry());
        }
        layers
    }
}

/// Renderiza o papel de parede escolhido na largura disponível e cantos arredondados.
#[must_use]
pub(crate) fn view_wallpaper<'a, Message: 'a>(
    kind: Wallpaper,
    breeze: bool,
    height: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    if kind == Wallpaper::Plain {
        return Space::new()
            .width(Length::Fill)
            .height(Length::Fixed(height))
            .into();
    }

    Canvas::new(WallpaperProgram {
        kind,
        breeze,
        theme,
    })
    .width(Length::Fill)
    .height(Length::Fixed(height))
    .into()
}

fn draw_paper(frame: &mut Frame, size: Size, theme: EstudyTheme) {
    let w = size.width;
    let h = size.height;
    let r = clamped_corner_radius(w, h, RADIUS_CARD);
    let is_dark = theme.mode == ThemeMode::Dark;

    let paper_bg = if is_dark {
        blend(theme.card, theme.panel, 0.25)
    } else {
        blend(theme.card, theme.bg, 0.35)
    };
    let card_path = Path::rounded_rectangle(Point::ORIGIN, size, r.into());
    frame.fill(&card_path, paper_bg);

    let line_color = with_alpha(theme.text_muted, if is_dark { 0.14 } else { 0.16 });
    let line_stroke = Stroke::default().with_color(line_color).with_width(1.0);
    let x_start = PAPER_HORIZONTAL_PADDING.min(w * 0.5);
    let x_end = (w - PAPER_HORIZONTAL_PADDING).max(x_start);
    for y in ruled_line_ys(h, PAPER_FIRST_LINE_Y, PAPER_LINE_GAP, PAPER_BOTTOM_MARGIN) {
        frame.stroke(
            &Path::line(Point::new(x_start, y), Point::new(x_end, y)),
            line_stroke,
        );
    }

    if w > MIN_WIDTH_FOR_MARGIN_LINE {
        let terracotta = CategoryColor::Terracotta.solid(theme);
        let margin_color = with_alpha(terracotta, if is_dark { 0.16 } else { 0.14 });
        frame.stroke(
            &Path::line(
                Point::new(PAPER_MARGIN_X, 1.0),
                Point::new(PAPER_MARGIN_X, (h - 1.0).max(1.0)),
            ),
            Stroke::default().with_color(margin_color).with_width(1.0),
        );
    }

    frame.stroke(
        &card_path,
        Stroke::default()
            .with_color(theme.border_subtle)
            .with_width(1.0),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_breeze_only_blows_with_the_pointer_over_the_banner() {
        let mut breeze = Breeze::default();
        let start = Instant::now();
        assert!(breeze.blow(start).is_none());

        breeze.over = true;
        assert!(breeze.blow(start).is_some());
        assert!(breeze.blow(start + BREEZE_FRAME).is_some());
        assert!(breeze.drift > 0.0);

        breeze.over = false;
        let parked = breeze.drift;
        assert!(breeze.blow(start + BREEZE_FRAME * 2).is_none());
        assert!((breeze.drift - parked).abs() < EPS);
    }

    const EPS: f32 = 1e-4;

    #[test]
    fn clamped_corner_radius_respects_half_dimensions() {
        assert!((clamped_corner_radius(200.0, 120.0, 16.0) - 16.0).abs() < EPS);
        assert!((clamped_corner_radius(20.0, 120.0, 16.0) - 10.0).abs() < EPS);
        assert!((clamped_corner_radius(200.0, 12.0, 16.0) - 6.0).abs() < EPS);
        assert_eq!(clamped_corner_radius(100.0, 100.0, -4.0), 0.0);
    }

    #[test]
    fn ruled_line_ys_generates_expected_positions() {
        assert_eq!(
            ruled_line_ys(100.0, 28.0, 24.0, 14.0),
            vec![28.0, 52.0, 76.0]
        );
        assert_eq!(ruled_line_ys(30.0, 28.0, 24.0, 14.0), [] as [f32; 0]);
        assert_eq!(ruled_line_ys(100.0, 28.0, 0.0, 14.0), [] as [f32; 0]);
    }

    #[test]
    fn sun_geometry_stays_inside_upper_right() {
        let center = sun_center(600.0, 160.0);
        let radius = sun_radius(160.0);
        assert!((center.x - 396.0).abs() < EPS);
        assert!((center.y - 36.8).abs() < EPS);
        assert!((radius - 19.2).abs() < EPS);
        assert_eq!(sun_radius(40.0), 14.0);
        assert_eq!(sun_radius(400.0), 24.0);
    }
}
