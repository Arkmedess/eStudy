//! Mostrador circular de foco (Pomodoro) desenhado em `Canvas` com cache.

use std::cell::Cell;
use std::f32::consts::{FRAC_PI_2, TAU};

use estudy_ui_kit::{CategoryColor, ClockFace, EstudyTheme, ThemeMode, ThemePreset};
use iced::widget::Canvas;
use iced::widget::canvas::{self, Frame, Geometry, LineCap, Path, Stroke};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Theme};

use crate::shared::clock_face::Dial;

const TICK_COUNT: u32 = 60;
const MAJOR_TICK_STEP: u32 = 5;

/// Limita o progresso ao intervalo `[0.0, 1.0]`, tratando `NaN` como `0.0`.
#[must_use]
pub(crate) fn clamp_progress(progress: f32) -> f32 {
    if progress.is_nan() {
        0.0
    } else {
        progress.clamp(0.0, 1.0)
    }
}

/// Converte o progresso (`0..=1`) em ângulo em radianos, iniciando no topo em sentido horário.
#[must_use]
pub(crate) fn progress_angle(progress: f32) -> f32 {
    -FRAC_PI_2 + clamp_progress(progress) * TAU
}

/// Calcula a posição de um ponto sobre a circunferência dado o centro, o raio e o ângulo.
#[must_use]
pub(crate) fn point_on_circle(center: Point, radius: f32, angle: f32) -> Point {
    Point::new(
        center.x + radius * angle.cos(),
        center.y + radius * angle.sin(),
    )
}

/// Calcula a posição do botão marcador na ponta do arco de progresso.
#[must_use]
pub(crate) fn knob_position(center: Point, radius: f32, progress: f32) -> Point {
    point_on_circle(center, radius, progress_angle(progress))
}

/// Indica se a marca de índice `0..60` já foi percorrida pelo progresso atual.
#[must_use]
pub(crate) fn is_tick_elapsed(index: u32, progress: f32) -> bool {
    let p = clamp_progress(progress);
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    let elapsed_count = (p * TICK_COUNT as f32).round() as u32;
    index < elapsed_count
}

fn blend(base: Color, over: Color, amount: f32) -> Color {
    let t = amount.clamp(0.0, 1.0);
    Color {
        r: base.r + (over.r - base.r) * t,
        g: base.g + (over.g - base.g) * t,
        b: base.b + (over.b - base.b) * t,
        a: 1.0,
    }
}

const fn with_alpha(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

/// Programa `Canvas` que desenha o mostrador quadrado sem texto nem planta central.
pub(crate) struct HomeDialProgram {
    progress: f32,
    running: bool,
    theme: EstudyTheme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DialCacheKey {
    progress_milli: u32,
    running: bool,
    clock: ClockFace,
    preset: ThemePreset,
    mode: ThemeMode,
    width: u32,
    height: u32,
}

/// Cache de geometria do [`HomeDialProgram`], invalidado apenas quando o estado visual muda.
#[derive(Default)]
pub(crate) struct HomeDialCache {
    cache: canvas::Cache,
    key: Cell<Option<DialCacheKey>>,
}

impl<Message> canvas::Program<Message> for HomeDialProgram {
    type State = HomeDialCache;

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let clamped = clamp_progress(self.progress);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let key = DialCacheKey {
            progress_milli: (clamped * 1000.0).round() as u32,
            running: self.running,
            clock: self.theme.clock,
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
            draw_dial(frame, bounds, clamped, self.running, self.theme);
        });
        vec![geometry]
    }
}

/// Cria o elemento quadrado do mostrador de foco; o centro fica livre para sobreposição.
#[must_use]
pub(crate) fn view_dial<'a, Message: 'a>(
    progress: f32,
    running: bool,
    size: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    Canvas::new(HomeDialProgram {
        progress: clamp_progress(progress),
        running,
        theme,
    })
    .width(Length::Fixed(size))
    .height(Length::Fixed(size))
    .into()
}

struct DialMetrics {
    center: Point,
    side: f32,
    tick_outer_r: f32,
    major_tick_len: f32,
    minor_tick_len: f32,
    track_stroke: f32,
    ring_r: f32,
    inner_r: f32,
    knob_r: f32,
}

impl DialMetrics {
    fn from_bounds(bounds: Rectangle) -> Self {
        let side = bounds.width.min(bounds.height);
        let center = Point::new(bounds.width * 0.5, bounds.height * 0.5);
        let outer_pad = (side * 0.03).clamp(3.0, 8.0);
        let tick_outer_r = (side * 0.5 - outer_pad).max(16.0);
        let major_tick_len = (side * 0.055).clamp(5.0, 12.0);
        let minor_tick_len = major_tick_len * 0.52;
        let ring_gap = (side * 0.045).clamp(4.0, 12.0);
        let track_stroke = (side * 0.072).clamp(8.0, 22.0);
        let ring_r = (tick_outer_r - major_tick_len - ring_gap - track_stroke * 0.5).max(14.0);
        let inner_gap = (side * 0.018).clamp(2.0, 6.0);
        let inner_r = (ring_r - track_stroke * 0.5 - inner_gap).max(8.0);
        let knob_r = (track_stroke * 0.62).clamp(5.5, 14.0);

        Self {
            center,
            side,
            tick_outer_r,
            major_tick_len,
            minor_tick_len,
            track_stroke,
            ring_r,
            inner_r,
            knob_r,
        }
    }
}

fn draw_dial(
    frame: &mut Frame,
    bounds: Rectangle,
    progress: f32,
    running: bool,
    theme: EstudyTheme,
) {
    let m = DialMetrics::from_bounds(bounds);
    let is_dark = theme.mode == ThemeMode::Dark;
    let vivid = theme.vivid();
    let accent = if running {
        vivid
    } else {
        blend(vivid, theme.text_muted, 0.28)
    };
    if theme.clock != ClockFace::Marks {
        let dial = Dial {
            face: theme.clock,
            center: m.center,
            half: m.side * 0.5,
            progress,
            color: accent,
        };
        return dial.draw(frame, theme);
    }

    draw_core(frame, &m, theme, is_dark);
    draw_ticks(frame, &m, progress, running, accent, theme);
    draw_track_and_arc(frame, &m, progress, running, accent, theme, is_dark);
    draw_knob(frame, &m, progress, accent, theme, is_dark);
}

fn draw_core(frame: &mut Frame, m: &DialMetrics, theme: EstudyTheme, is_dark: bool) {
    let ochre = CategoryColor::Ochre.solid(theme);
    let core_fill = blend(theme.card, ochre, if is_dark { 0.06 } else { 0.05 });
    let core_path = Path::circle(m.center, m.inner_r);
    frame.fill(&core_path, core_fill);
    frame.stroke(
        &core_path,
        Stroke::default()
            .with_color(with_alpha(theme.border_subtle, 0.35))
            .with_width(1.0),
    );
}

fn draw_ticks(
    frame: &mut Frame,
    m: &DialMetrics,
    progress: f32,
    running: bool,
    accent: Color,
    theme: EstudyTheme,
) {
    let major_width = (m.side * 0.011).clamp(1.6, 2.8);
    let minor_width = (m.side * 0.0065).clamp(1.0, 1.6);

    for i in 0..TICK_COUNT {
        let is_major = i % MAJOR_TICK_STEP == 0;
        let elapsed = is_tick_elapsed(i, progress);
        let len = if is_major {
            m.major_tick_len
        } else {
            m.minor_tick_len
        };
        let width = if is_major { major_width } else { minor_width };
        let color = if elapsed {
            if running {
                accent
            } else {
                with_alpha(accent, 0.72)
            }
        } else if is_major {
            with_alpha(theme.text_muted, 0.52)
        } else {
            with_alpha(theme.text_muted, 0.26)
        };

        #[allow(clippy::cast_precision_loss)]
        let angle = -FRAC_PI_2 + (i as f32 / TICK_COUNT as f32) * TAU;
        let outer = point_on_circle(m.center, m.tick_outer_r, angle);
        let inner = point_on_circle(m.center, m.tick_outer_r - len, angle);
        frame.stroke(
            &Path::line(inner, outer),
            Stroke::default()
                .with_color(color)
                .with_width(width)
                .with_line_cap(LineCap::Round),
        );
    }
}

fn draw_track_and_arc(
    frame: &mut Frame,
    m: &DialMetrics,
    progress: f32,
    running: bool,
    accent: Color,
    theme: EstudyTheme,
    is_dark: bool,
) {
    let track_color = if is_dark {
        blend(theme.panel, theme.text_muted, 0.20)
    } else {
        blend(theme.card, CategoryColor::Ochre.solid(theme), 0.16)
    };
    frame.stroke(
        &Path::circle(m.center, m.ring_r),
        Stroke::default()
            .with_color(track_color)
            .with_width(m.track_stroke),
    );

    if progress <= f32::EPSILON {
        return;
    }

    let start = iced::Radians(-FRAC_PI_2);
    let end = iced::Radians(progress_angle(progress));
    let arc = Path::new(|builder| {
        builder.arc(canvas::path::Arc {
            center: m.center,
            radius: m.ring_r,
            start_angle: start,
            end_angle: end,
        });
    });

    if running {
        frame.stroke(
            &arc,
            Stroke::default()
                .with_color(with_alpha(accent, 0.15))
                .with_width(m.track_stroke + 6.0)
                .with_line_cap(LineCap::Round),
        );
    }

    frame.stroke(
        &arc,
        Stroke::default()
            .with_color(accent)
            .with_width(m.track_stroke)
            .with_line_cap(LineCap::Round),
    );
}

fn draw_knob(
    frame: &mut Frame,
    m: &DialMetrics,
    progress: f32,
    accent: Color,
    theme: EstudyTheme,
    is_dark: bool,
) {
    let pos = knob_position(m.center, m.ring_r, progress);
    let shadow_alpha = if is_dark { 0.34 } else { 0.16 };
    frame.fill(
        &Path::circle(Point::new(pos.x, pos.y + 1.5), m.knob_r + 1.5),
        with_alpha(theme.text_primary, shadow_alpha),
    );

    let ring_width = (m.knob_r * 0.34).clamp(2.0, 4.0);
    let knob_path = Path::circle(pos, m.knob_r);
    frame.fill(&knob_path, theme.card);
    frame.stroke(
        &knob_path,
        Stroke::default().with_color(accent).with_width(ring_width),
    );

    let dot_r = (m.knob_r * 0.30).clamp(1.8, 4.2);
    frame.fill(&Path::circle(pos, dot_r), accent);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-4;

    #[test]
    fn clamp_progress_limits_range_and_handles_nan() {
        assert_eq!(clamp_progress(-0.25), 0.0);
        assert_eq!(clamp_progress(0.0), 0.0);
        assert!((clamp_progress(0.42) - 0.42).abs() < EPS);
        assert_eq!(clamp_progress(1.0), 1.0);
        assert_eq!(clamp_progress(1.8), 1.0);
        assert_eq!(clamp_progress(f32::NAN), 0.0);
    }

    #[test]
    fn progress_angle_starts_at_top_and_runs_clockwise() {
        assert!((progress_angle(0.0) - (-FRAC_PI_2)).abs() < EPS);
        assert!((progress_angle(0.25) - 0.0).abs() < EPS);
        assert!((progress_angle(0.5) - FRAC_PI_2).abs() < EPS);
        assert!((progress_angle(1.0) - (3.0 * FRAC_PI_2)).abs() < EPS);
    }

    #[test]
    fn knob_position_matches_cardinal_points() {
        let center = Point::new(100.0, 100.0);
        let radius = 50.0;

        let top = knob_position(center, radius, 0.0);
        assert!((top.x - 100.0).abs() < EPS);
        assert!((top.y - 50.0).abs() < EPS);

        let right = knob_position(center, radius, 0.25);
        assert!((right.x - 150.0).abs() < EPS);
        assert!((right.y - 100.0).abs() < EPS);

        let bottom = knob_position(center, radius, 0.5);
        assert!((bottom.x - 100.0).abs() < EPS);
        assert!((bottom.y - 150.0).abs() < EPS);

        let left = knob_position(center, radius, 0.75);
        assert!((left.x - 50.0).abs() < EPS);
        assert!((left.y - 100.0).abs() < EPS);

        let full = knob_position(center, radius, 1.5);
        assert!((full.x - 100.0).abs() < EPS);
        assert!((full.y - 50.0).abs() < EPS);
    }

    #[test]
    fn is_tick_elapsed_tracks_sixty_ticks() {
        assert!(!is_tick_elapsed(0, 0.0));
        assert!(is_tick_elapsed(0, 0.5));
        assert!(is_tick_elapsed(29, 0.5));
        assert!(!is_tick_elapsed(30, 0.5));
        assert!(is_tick_elapsed(59, 1.0));
    }
}
