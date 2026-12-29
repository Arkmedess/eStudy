//! Mostradores do relógio de foco que mudam com o tema.
//!
//! O de marcas é desenhado por cada tela no tamanho real; aqui está só a miniatura dele.

use std::f32::consts::{FRAC_PI_2, TAU};

use estudy_ui_kit::{ClockFace, EstudyTheme, draw_motif};
use iced::widget::canvas::{self, Frame, LineCap, Path, Stroke};
use iced::{Color, Point, Radians, Size};

const MINUTES: u16 = 60;
const PETALS: u16 = 12;
const LEAVES: u16 = 24;
const ARMS: u16 = 6;

/// Um mostrador num instante. Os raios internos são frações de `half`.
pub(crate) struct Dial {
    pub(crate) face: ClockFace,
    pub(crate) center: Point,
    /// Metade do lado do quadrado em que ele cabe.
    pub(crate) half: f32,
    /// De 0 a 1.
    pub(crate) progress: f32,
    pub(crate) color: Color,
}

fn mix(base: Color, over: Color, amount: f32) -> Color {
    Color {
        r: base.r + (over.r - base.r) * amount,
        g: base.g + (over.g - base.g) * amount,
        b: base.b + (over.b - base.b) * amount,
        a: 1.0,
    }
}

const fn faded(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

/// Ângulo de uma fração da volta, a partir do topo.
fn angle(turn: f32) -> f32 {
    turn * TAU - FRAC_PI_2
}

impl Dial {
    /// Desenha trilha e andamento; o miolo fica livre para os números.
    pub(crate) fn draw(&self, frame: &mut Frame, theme: EstudyTheme) {
        match self.face {
            ClockFace::Marks => self.marks(frame, theme),
            ClockFace::Ring => self.ring(frame, theme),
            ClockFace::Orbit => self.orbit(frame, theme),
            ClockFace::Kitchen => self.kitchen(frame, theme),
            ClockFace::Flower => self.flower(frame, theme),
            ClockFace::Leaves => self.leaves(frame, theme),
            ClockFace::Snowflake => self.snowflake(frame, theme),
        }
    }

    fn at(&self, turn: f32, radius: f32) -> Point {
        let (sin, cos) = angle(turn).sin_cos();
        let reach = radius * self.half;
        Point::new(self.center.x + reach * cos, self.center.y + reach * sin)
    }

    fn disc(&self, radius: f32) -> Path {
        Path::circle(self.center, radius * self.half)
    }

    fn pen(&self, color: Color, width: f32) -> Stroke<'static> {
        Stroke::default()
            .with_color(color)
            .with_width((width * self.half).max(1.0))
            .with_line_cap(LineCap::Round)
    }

    fn track(theme: EstudyTheme) -> Color {
        mix(theme.card, theme.text_muted, 0.2)
    }

    /// Trilha e arco do andamento no raio dado.
    fn band(&self, frame: &mut Frame, radius: f32, width: f32, theme: EstudyTheme) {
        frame.stroke(&self.disc(radius), self.pen(Self::track(theme), width));
        if self.progress <= 0.001 {
            return;
        }
        let arc = Path::new(|path| {
            path.arc(canvas::path::Arc {
                center: self.center,
                radius: radius * self.half,
                start_angle: Radians(angle(0.0)),
                end_angle: Radians(angle(self.progress)),
            });
        });
        frame.stroke(&arc, self.pen(self.color, width));
    }

    /// Anel com marcas em volta.
    fn marks(&self, frame: &mut Frame, theme: EstudyTheme) {
        frame.fill(&self.disc(0.66), theme.card);
        self.band(frame, 0.68, 0.15, theme);
        for mark in 0..24_u16 {
            let turn = f32::from(mark) / 24.0;
            let ink = if turn < self.progress {
                self.color
            } else {
                Self::track(theme)
            };
            let line = Path::line(self.at(turn, 0.88), self.at(turn, 0.97));
            frame.stroke(&line, self.pen(ink, 0.035));
        }
    }

    /// Anel liso com o enfeite do tema na ponta.
    fn ring(&self, frame: &mut Frame, theme: EstudyTheme) {
        frame.fill(&self.disc(0.8), theme.card);
        self.band(frame, 0.84, 0.13, theme);
        let tip = self.at(self.progress, 0.84);
        frame.fill(&Path::circle(tip, self.half * 0.125), theme.card);
        frame.stroke(
            &Path::circle(tip, self.half * 0.125),
            self.pen(self.color, 0.028),
        );
        let ink = (self.color, theme.card);
        draw_motif(
            frame,
            theme.preset.motif(),
            tip,
            self.half * 0.078,
            0.0,
            ink,
        );
    }

    /// Um ponto por minuto e uma lua que dá a volta.
    fn orbit(&self, frame: &mut Frame, theme: EstudyTheme) {
        frame.fill(&self.disc(0.73), mix(theme.card, self.color, 0.05));
        frame.stroke(&self.disc(0.73), self.pen(Self::track(theme), 0.012));
        for minute in 0..MINUTES {
            let turn = f32::from(minute) / f32::from(MINUTES);
            let done = turn < self.progress;
            let ink = if done { self.color } else { Self::track(theme) };
            let size = if minute % 5 == 0 { 0.026 } else { 0.015 };
            let dot = Path::circle(self.at(turn, 0.86), (size * self.half).max(1.0));
            frame.fill(&dot, ink);
        }
        let moon = self.at(self.progress, 0.86);
        frame.fill(
            &Path::circle(moon, self.half * 0.135),
            faded(self.color, 0.22),
        );
        frame.fill(&Path::circle(moon, self.half * 0.088), self.color);
        let crater = Point::new(moon.x - self.half * 0.026, moon.y - self.half * 0.022);
        frame.fill(
            &Path::circle(crater, self.half * 0.026),
            mix(self.color, theme.card, 0.45),
        );
        let ink = (faded(self.color, 0.55), theme.card);
        for (x, y, size) in [
            (-0.86, -0.82, 0.07),
            (0.9, -0.78, 0.045),
            (0.84, 0.86, 0.065),
            (-0.9, 0.8, 0.04),
        ] {
            let star = Point::new(self.center.x + x * self.half, self.center.y + y * self.half);
            draw_motif(
                frame,
                theme.preset.motif(),
                star,
                size * self.half,
                0.0,
                ink,
            );
        }
    }

    /// Temporizador de cozinha: corpo esmaltado, marcas e o botão no alto.
    fn kitchen(&self, frame: &mut Frame, theme: EstudyTheme) {
        let half = self.half;
        let enamel = mix(self.color, theme.card, 0.22);
        frame.fill(
            &Path::rounded_rectangle(
                Point::new(self.center.x - half * 0.1, self.center.y - half * 0.99),
                Size::new(half * 0.2, half * 0.2),
                (half * 0.05).into(),
            ),
            mix(self.color, theme.text_primary, 0.25),
        );
        frame.fill(&self.disc(0.93), enamel);
        frame.fill(&self.disc(0.83), theme.card);
        for minute in 0..MINUTES {
            let turn = f32::from(minute) / f32::from(MINUTES);
            let major = minute % 5 == 0;
            if !major && half < 100.0 {
                continue;
            }
            let (from, width, ink) = if major {
                (0.755, 0.02, theme.text_muted)
            } else {
                (0.78, 0.009, Self::track(theme))
            };
            frame.stroke(
                &Path::line(self.at(turn, from), self.at(turn, 0.8)),
                self.pen(ink, width),
            );
        }
        self.band(frame, 0.69, 0.07, theme);
        let tip = self.at(self.progress, 0.69);
        frame.fill(&Path::circle(tip, half * 0.062), self.color);
        frame.fill(&Path::circle(tip, half * 0.026), theme.card);
    }

    /// Uma pétala a cada doze avos do bloco; a da vez vai ganhando cor.
    fn flower(&self, frame: &mut Frame, theme: EstudyTheme) {
        let pale = mix(theme.card, self.color, 0.2);
        for petal in 0..PETALS {
            let turn = f32::from(petal) / f32::from(PETALS);
            let filled = (self.progress * f32::from(PETALS) - f32::from(petal)).clamp(0.0, 1.0);
            let shape = Path::new(|path| {
                path.move_to(self.at(turn, 0.5));
                path.bezier_curve_to(
                    self.at(turn - 0.045, 0.66),
                    self.at(turn - 0.04, 0.96),
                    self.at(turn - 0.008, 0.97),
                );
                path.line_to(self.at(turn, 0.92));
                path.line_to(self.at(turn + 0.008, 0.97));
                path.bezier_curve_to(
                    self.at(turn + 0.04, 0.96),
                    self.at(turn + 0.045, 0.66),
                    self.at(turn, 0.5),
                );
                path.close();
            });
            frame.fill(&shape, mix(pale, self.color, filled));
        }
        frame.fill(&self.disc(0.63), theme.card);
        frame.stroke(&self.disc(0.63), self.pen(pale, 0.02));
    }

    /// Folhas de um lado e do outro do ramo, que ganham cor uma a uma.
    fn leaves(&self, frame: &mut Frame, theme: EstudyTheme) {
        let pale = mix(theme.card, self.color, 0.24);
        frame.fill(&self.disc(0.7), theme.card);
        frame.stroke(&self.disc(0.8), self.pen(pale, 0.025));
        for leaf in 0..LEAVES {
            let share = f32::from(leaf);
            let turn = share / f32::from(LEAVES);
            let filled = (self.progress * f32::from(LEAVES) - share).clamp(0.0, 1.0);
            // Para fora e para dentro do ramo, sempre apontando adiante.
            let (tip, spine) = if leaf % 2 == 0 {
                (0.97, 0.82)
            } else {
                (0.66, 0.79)
            };
            let outline = Path::new(|path| {
                path.move_to(self.at(turn, 0.8));
                path.quadratic_curve_to(self.at(turn + 0.005, tip), self.at(turn + 0.058, tip));
                path.quadratic_curve_to(self.at(turn + 0.05, spine), self.at(turn, 0.8));
                path.close();
            });
            frame.fill(&outline, mix(pale, self.color, filled));
        }
    }

    /// Anel fino com seis braços de gelo; cada um acende quando o andamento passa por ele.
    fn snowflake(&self, frame: &mut Frame, theme: EstudyTheme) {
        frame.fill(&self.disc(0.62), theme.card);
        self.band(frame, 0.62, 0.06, theme);
        for arm in 0..ARMS {
            let turn = f32::from(arm) / f32::from(ARMS);
            let ink = if turn < self.progress {
                self.color
            } else {
                mix(theme.card, self.color, 0.3)
            };
            let branches = [
                (0.0, 0.7, 0.0, 0.97),
                (0.0, 0.76, 0.035, 0.86),
                (0.0, 0.76, -0.035, 0.86),
                (0.0, 0.85, 0.028, 0.94),
                (0.0, 0.85, -0.028, 0.94),
            ];
            for (from, near, to, far) in branches {
                let line = Path::line(self.at(turn + from, near), self.at(turn + to, far));
                frame.stroke(&line, self.pen(ink, 0.034));
            }
            let between = self.at(turn + 0.5 / f32::from(ARMS), 0.8);
            frame.fill(&Path::circle(between, self.half * 0.03), ink);
        }
    }
}
