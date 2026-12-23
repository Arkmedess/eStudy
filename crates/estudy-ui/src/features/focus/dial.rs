//! Relógio Pomodoro em `Canvas`: anel contínuo compartilhado entre a Início e o Modo Foco.

use std::cell::Cell;
use std::f32::consts::{FRAC_PI_2, TAU};

use estudy_domain::FocusPhase;
use estudy_ui_kit::{ClockFace, EstudyTheme, ThemeMode, ThemePreset};
use iced::widget::canvas::{self, Geometry, LineCap, Path, Stroke};
use iced::{Color, Point, Radians, Rectangle, Renderer, Theme};

use crate::shared::clock_face::Dial;

/// Abaixo deste diâmetro as marcas de minuto viram ruído e são omitidas.
const MIN_SIZE_WITH_TICKS: f32 = 240.0;

/// Marcas do mostrador, como num relógio de parede.
const MARKS: u32 = 60;

/// Fração do anel a pintar: o foco enche, a pausa curta esvazia.
pub(super) fn dial_sweep(phase: FocusPhase, progress: f32) -> f32 {
    let progress = progress.clamp(0.0, 1.0);
    match phase {
        FocusPhase::Idle => 0.0,
        FocusPhase::Focusing | FocusPhase::Paused => progress,
        FocusPhase::ShortBreak => 1.0 - progress,
        FocusPhase::Completed => 1.0,
    }
}

/// Diâmetro do relógio do Modo Foco; com o bloco correndo, ele ocupa a tela.
pub(super) fn focus_dial_size(window_height: f32, running: bool) -> f32 {
    let share = if running { 0.56 } else { 0.44 };
    (window_height * share).clamp(260.0, 600.0)
}

/// Cor que identifica a fase no anel e no rótulo.
pub(super) const fn phase_color(phase: FocusPhase, theme: EstudyTheme) -> Color {
    match phase {
        FocusPhase::Paused => theme.warning,
        FocusPhase::ShortBreak | FocusPhase::Completed => theme.success,
        FocusPhase::Idle | FocusPhase::Focusing => theme.vivid(),
    }
}

/// Cores do mostrador, todas opacas para o anel ter o mesmo tom sobre `bg` e sobre `card`.
fn blend(base: Color, over: Color, amount: f32) -> Color {
    Color {
        r: base.r + (over.r - base.r) * amount,
        g: base.g + (over.g - base.g) * amount,
        b: base.b + (over.b - base.b) * amount,
        a: 1.0,
    }
}

fn track_color(theme: EstudyTheme) -> Color {
    blend(theme.bg, theme.text_muted, 0.13)
}

pub(super) struct PomodoroDial {
    pub phase: FocusPhase,
    pub progress: f32,
    pub theme: EstudyTheme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FaceKey {
    clock: ClockFace,
    /// Só os mostradores de tema: neles o andamento faz parte do desenho guardado.
    progress: Option<(FocusPhase, u32)>,
    preset: ThemePreset,
    mode: ThemeMode,
    size: u32,
}

/// Cache do mostrador (trilha e marcas), que só muda com tema, preset ou tamanho.
#[derive(Default)]
pub(super) struct DialCache {
    face: canvas::Cache,
    key: Cell<Option<FaceKey>>,
}

#[derive(Debug, Clone, Copy)]
struct DialMetrics {
    center: Point,
    radius: f32,
    stroke: f32,
    ticks: bool,
}

impl DialMetrics {
    fn new(bounds: Rectangle) -> Self {
        let size = bounds.width.min(bounds.height);
        let stroke = (size * 0.036).clamp(4.5, 18.0);
        let ticks = size >= MIN_SIZE_WITH_TICKS;
        let margin = if ticks { stroke + 14.0 } else { stroke };
        Self {
            center: Point::new(bounds.width * 0.5, bounds.height * 0.5),
            radius: (size * 0.5 - margin).max(12.0),
            stroke,
            ticks,
        }
    }

    fn point(&self, angle: f32, radius: f32) -> Point {
        Point::new(
            self.center.x + radius * angle.cos(),
            self.center.y + radius * angle.sin(),
        )
    }
}

impl PomodoroDial {
    fn draw_face(&self, frame: &mut canvas::Frame, metrics: DialMetrics) {
        if metrics.ticks {
            frame.fill(
                &Path::circle(metrics.center, metrics.radius),
                self.theme.card,
            );
        }
        frame.stroke(
            &Path::circle(metrics.center, metrics.radius),
            Stroke::default()
                .with_color(track_color(self.theme))
                .with_width(metrics.stroke),
        );
        if metrics.ticks {
            self.draw_minute_ticks(frame, metrics);
        }
    }

    #[allow(clippy::cast_precision_loss)]
    fn draw_minute_ticks(&self, frame: &mut canvas::Frame, metrics: DialMetrics) {
        let inner = metrics.radius + metrics.stroke + 4.0;
        for minute in 0..MARKS {
            let major = minute % 5 == 0;
            let (length, width, alpha) = if major {
                (8.0, 1.6, 0.7)
            } else {
                (4.0, 1.0, 0.4)
            };
            let angle = -FRAC_PI_2 + minute as f32 / MARKS as f32 * TAU;
            frame.stroke(
                &Path::line(
                    metrics.point(angle, inner),
                    metrics.point(angle, inner + length),
                ),
                Stroke::default()
                    .with_color(blend(self.theme.bg, self.theme.text_muted, alpha))
                    .with_width(width)
                    .with_line_cap(LineCap::Round),
            );
        }
    }

    fn draw_progress(&self, frame: &mut canvas::Frame, metrics: DialMetrics) {
        let color = phase_color(self.phase, self.theme);
        let sweep = dial_sweep(self.phase, self.progress);
        let end = -FRAC_PI_2 + sweep * TAU;
        if sweep > 0.001 {
            let arc = Path::new(|builder| {
                builder.arc(canvas::path::Arc {
                    center: metrics.center,
                    radius: metrics.radius,
                    start_angle: Radians(-FRAC_PI_2),
                    end_angle: Radians(end),
                });
            });
            frame.stroke(
                &arc,
                Stroke::default()
                    .with_color(color)
                    .with_width(metrics.stroke)
                    .with_line_cap(LineCap::Round),
            );
        }
        // O ponteiro fica visível mesmo em 0%, para o anel nunca parecer apagado.
        let tip = metrics.point(end, metrics.radius);
        frame.fill(
            &Path::circle(tip, metrics.stroke * 0.85),
            blend(self.theme.card, color, 0.25),
        );
        frame.fill(&Path::circle(tip, metrics.stroke * 0.5), color);
    }
}

impl<Message> canvas::Program<Message> for PomodoroDial {
    type State = DialCache;

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let sweep = dial_sweep(self.phase, self.progress);
        let themed = self.theme.clock != ClockFace::Marks;
        let key = FaceKey {
            clock: self.theme.clock,
            progress: themed.then_some((self.phase, (sweep * 2000.0).round() as u32)),
            preset: self.theme.preset,
            mode: self.theme.mode,
            size: bounds.width.min(bounds.height).max(0.0) as u32,
        };
        if state.key.get() != Some(key) {
            state.face.clear();
            state.key.set(Some(key));
        }
        if themed {
            let dial = Dial {
                face: self.theme.clock,
                center: Rectangle::with_size(bounds.size()).center(),
                half: bounds.width.min(bounds.height) * 0.5,
                progress: sweep,
                color: phase_color(self.phase, self.theme),
            };
            return vec![state.face.draw(renderer, bounds.size(), |frame| {
                dial.draw(frame, self.theme);
            })];
        }
        let metrics = DialMetrics::new(bounds);
        let face = state.face.draw(renderer, bounds.size(), |frame| {
            self.draw_face(frame, metrics);
        });
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        self.draw_progress(&mut frame, metrics);
        vec![face, frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.001
    }

    #[test]
    fn track_is_opaque_and_darker_than_light_background() {
        let theme = EstudyTheme::resolve(ThemePreset::OlivaOrganico, ThemeMode::Light);
        let track = track_color(theme);
        assert!(close(track.a, 1.0));
        assert!(track.r + track.g + track.b < theme.bg.r + theme.bg.g + theme.bg.b);
    }

    #[test]
    fn ready_dial_has_no_fake_progress() {
        assert!(close(dial_sweep(FocusPhase::Idle, 0.4), 0.0));
    }

    #[test]
    fn focus_fills_and_break_empties() {
        assert!(close(dial_sweep(FocusPhase::Focusing, 0.25), 0.25));
        assert!(close(dial_sweep(FocusPhase::Paused, 0.25), 0.25));
        assert!(close(dial_sweep(FocusPhase::ShortBreak, 0.25), 0.75));
        assert!(close(dial_sweep(FocusPhase::Completed, 0.9), 1.0));
    }

    #[test]
    fn focus_dial_grows_with_window_height_within_limits() {
        assert!(close(focus_dial_size(480.0, false), 260.0));
        assert!(close(focus_dial_size(1000.0, false), 440.0));
        assert!(focus_dial_size(1000.0, true) > focus_dial_size(1000.0, false));
        assert!(close(focus_dial_size(2160.0, true), 600.0));
    }
}
