//! Mostradores do relógio de foco.
//!
//! O de marcas é desenhado por cada tela no tamanho real; aqui está só a miniatura dele. Os raros
//! e lendários ficam em [`rare`](self::rare) e se mexem com a brisa.

mod rare;

use std::cell::Cell;
use std::f32::consts::{FRAC_PI_2, TAU};

use iced::widget::Canvas;
use iced::widget::canvas::{self, Event, Frame, Geometry, LineCap, Path, Stroke};
use iced::{Color, Element, Length, Point, Radians, Rectangle, Renderer, Size, Theme, mouse};

use crate::motif::{blend as mix, draw_motif};
use crate::motion::Breeze;
use crate::theme::{ClockFace, EstudyTheme, ThemePreset, rgb};
use estudy_art::Scene;
use estudy_art::ThemeMode;

const MINUTES: u16 = 60;
const PETALS: u16 = 12;
const LEAVES: u16 = 24;
const ARMS: u16 = 6;
const CANDLES: u16 = 12;
const PHASES: u16 = 12;

/// Um mostrador num instante. Os raios internos são frações de `half`.
struct Dial {
    face: ClockFace,
    center: Point,
    /// Metade do lado do quadrado em que ele cabe.
    half: f32,
    /// De 0 a 1.
    progress: f32,
    color: Color,
    /// Segundos de brisa, para os mostradores que se mexem.
    time: f32,
}

const fn faded(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

/// Valor entre `0` e `1` que parece aleatório e não muda entre quadros.
fn scatter(index: u16) -> f32 {
    let wave = (f32::from(index) * 12.9898 + 4.1).sin() * 4375.85;
    wave - wave.floor()
}

/// Ângulo de uma fração da volta, a partir do topo.
fn angle(turn: f32) -> f32 {
    turn * TAU - FRAC_PI_2
}

impl Dial {
    /// Desenha trilha e andamento; o miolo fica livre para os números.
    fn draw(&self, frame: &mut Frame, theme: EstudyTheme) {
        match self.face {
            ClockFace::Marks => self.marks(frame, theme),
            ClockFace::Ring => self.ring(frame, theme),
            ClockFace::Orbit => self.orbit(frame, theme),
            ClockFace::Kitchen => self.kitchen(frame, theme),
            ClockFace::Flower => self.flower(frame, theme),
            ClockFace::Leaves => self.leaves(frame, theme),
            ClockFace::Snowflake => self.snowflake(frame, theme),
            ClockFace::Candles => self.candles(frame, theme),
            ClockFace::Vinyl => self.vinyl(frame, theme),
            ClockFace::Moons => self.moons(frame, theme),
            ClockFace::Train => self.train(frame, theme),
            ClockFace::Koi => self.koi(frame, theme),
            ClockFace::Hourglass => self.hourglass(frame, theme),
            ClockFace::Eclipse => self.eclipse(frame),
            ClockFace::Bubbles => self.bubbles(frame, theme),
            ClockFace::Compass => self.compass(frame, theme),
            ClockFace::Coin => self.coin(frame, theme),
        }
    }

    fn at(&self, turn: f32, radius: f32) -> Point {
        let (sin, cos) = angle(turn).sin_cos();
        let reach = radius * self.half;
        Point::new(self.center.x + reach * cos, self.center.y + reach * sin)
    }

    /// Ponto a `along` no sentido dos ponteiros e `out` para fora de um lugar do anel.
    fn spot(&self, (turn, radius): (f32, f32), along: f32, out: f32) -> Point {
        let (sin, cos) = angle(turn).sin_cos();
        let (reach, slide) = ((radius + out) * self.half, along * self.half);
        Point::new(
            self.center.x + reach * cos - slide * sin,
            self.center.y + reach * sin + slide * cos,
        )
    }

    fn polygon(points: impl IntoIterator<Item = Point>) -> Path {
        Path::new(|path| {
            let mut points = points.into_iter();
            if let Some(first) = points.next() {
                path.move_to(first);
            }
            for point in points {
                path.line_to(point);
            }
            path.close();
        })
    }

    /// Quanto da peça `index` de `count` já acendeu.
    fn share(&self, index: u16, count: u16) -> f32 {
        (self.progress * f32::from(count) - f32::from(index)).clamp(0.0, 1.0)
    }

    fn arc(&self, radius: f32, from: f32, to: f32) -> Path {
        Path::new(|path| {
            path.arc(canvas::path::Arc {
                center: self.center,
                radius: radius * self.half,
                start_angle: Radians(angle(from)),
                end_angle: Radians(angle(to)),
            });
        })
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
        frame.stroke(
            &self.arc(radius, 0.0, self.progress),
            self.pen(self.color, width),
        );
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

    /// Bolo visto de cima: uma vela acende a cada doze avos do bloco.
    fn candles(&self, frame: &mut Frame, theme: EstudyTheme) {
        let icing = mix(theme.card, self.color, 0.3);
        for drop in 0..CANDLES * 2 {
            let at = self.at(f32::from(drop) / f32::from(CANDLES * 2), 0.67);
            frame.fill(&Path::circle(at, self.half * 0.075), icing);
        }
        frame.fill(&self.disc(0.65), theme.card);
        let waxes = [self.color, mix(self.color, theme.sun_color(), 0.6)];
        for (candle, wax) in (0..CANDLES).zip(waxes.into_iter().cycle()) {
            let base = (f32::from(candle) / f32::from(CANDLES), 0.7);
            let side = |along, out| self.spot(base, along, out);
            let stick = Self::polygon([
                side(-0.03, 0.0),
                side(0.03, 0.0),
                side(0.03, 0.13),
                side(-0.03, 0.13),
            ]);
            frame.fill(&stick, wax);
            frame.stroke(
                &Path::line(side(-0.02, 0.04), side(0.02, 0.085)),
                self.pen(theme.card, 0.014),
            );
            frame.stroke(
                &Path::line(side(0.0, 0.13), side(0.0, 0.165)),
                self.pen(theme.text_muted, 0.01),
            );
            let lit = self.share(candle, CANDLES);
            if lit <= 0.0 {
                continue;
            }
            let fire = |scale: f32| {
                let reach = scale * (0.5 + 0.5 * lit);
                Path::new(|path| {
                    path.move_to(side(0.0, 0.145));
                    path.quadratic_curve_to(side(reach * 0.8, 0.16), side(0.0, 0.15 + reach * 2.2));
                    path.quadratic_curve_to(side(-reach * 0.8, 0.16), side(0.0, 0.145));
                    path.close();
                })
            };
            frame.fill(
                &Path::circle(side(0.0, 0.19), self.half * 0.06),
                faded(FLAME, 0.25),
            );
            frame.fill(&fire(0.06), FLAME);
            frame.fill(&fire(0.032), FLAME_CORE);
        }
    }

    /// Disco de vinil: o sulco tocado ganha cor e o braço anda para dentro.
    fn vinyl(&self, frame: &mut Frame, theme: EstudyTheme) {
        frame.fill(&self.disc(0.95), VINYL);
        // Fatias uma sobre a outra: o brilho some aos poucos para os lados.
        for (sheen, step) in [0.12, 0.62]
            .into_iter()
            .flat_map(|at| (1..=5_u8).map(move |i| (at, i)))
        {
            let wide = f32::from(step) * 0.012;
            let gloss = Path::new(|path| {
                path.move_to(self.at(sheen, 0.0));
                path.line_to(self.at(sheen - wide, 0.945));
                path.line_to(self.at(sheen, 0.95));
                path.line_to(self.at(sheen + wide, 0.945));
                path.close();
            });
            frame.fill(&gloss, faded(VINYL_SHINE, 0.045));
        }
        for groove in 0..5_u8 {
            let radius = 0.71 + f32::from(groove) * 0.046;
            frame.stroke(&self.disc(radius), self.pen(VINYL_GROOVE, 0.006));
        }
        if self.progress > 0.001 {
            let played = self.arc(0.8, 0.0, self.progress);
            frame.stroke(&played, self.pen(self.color, 0.05));
        }
        frame.fill(&self.disc(0.66), self.color);
        frame.fill(&self.disc(0.62), theme.card);
        let metal = mix(theme.text_muted, theme.card, 0.35);
        let pivot = Point::new(
            self.center.x + self.half * 0.88,
            self.center.y - self.half * 0.84,
        );
        let needle = self.at(0.215, 0.9 - 0.18 * self.progress);
        let elbow = Point::new(
            self.center.x + self.half * 0.97,
            self.center.y - self.half * 0.42,
        );
        let arm = Path::new(|path| {
            path.move_to(pivot);
            path.quadratic_curve_to(elbow, needle);
        });
        frame.stroke(&arm, self.pen(theme.card, 0.062));
        frame.stroke(&arm, self.pen(metal, 0.034));
        frame.fill(&Path::circle(needle, self.half * 0.048), theme.sun_color());
        frame.fill(&Path::circle(pivot, self.half * 0.1), metal);
        frame.fill(&Path::circle(pivot, self.half * 0.045), theme.card);
    }

    /// Doze luas, da nova à cheia e de volta; as que passaram se iluminam.
    fn moons(&self, frame: &mut Frame, theme: EstudyTheme) {
        frame.fill(&self.disc(0.66), theme.card);
        frame.stroke(&self.disc(0.83), self.pen(Self::track(theme), 0.012));
        let radius = 0.115;
        for phase in 0..PHASES {
            let at = self.at(f32::from(phase) / f32::from(PHASES), 0.83);
            let passed = self.share(phase, PHASES);
            let shade = mix(mix(theme.card, theme.text_muted, 0.3), NIGHT_SKY, passed);
            let light = mix(mix(theme.card, theme.text_muted, 0.12), MOONLIGHT, passed);
            frame.fill(&Path::circle(at, self.half * (radius + 0.022)), theme.card);
            frame.fill(&Path::circle(at, self.half * radius), shade);
            frame.fill(&self.lit_side(at, radius, f32::from(phase) / 12.0), light);
        }
    }

    /// Parte iluminada da lua: cresce pela direita até a cheia e míngua pela esquerda.
    fn lit_side(&self, center: Point, radius: f32, cycle: f32) -> Path {
        const ROUND: f32 = 0.5523;
        let reach = radius * self.half;
        let (side, amount) = if cycle <= 0.5 {
            (1.0, cycle * 2.0)
        } else {
            (-1.0, 2.0 - cycle * 2.0)
        };
        // Um fio de luz já na lua nova, para ela não sumir do mostrador.
        let inner = 1.0 - 2.0 * amount.max(0.08);
        let at = |x: f32, y: f32| Point::new(center.x + side * x * reach, center.y + y * reach);
        Path::new(|path| {
            path.move_to(at(0.0, -1.0));
            path.bezier_curve_to(at(ROUND, -1.0), at(1.0, -ROUND), at(1.0, 0.0));
            path.bezier_curve_to(at(1.0, ROUND), at(ROUND, 1.0), at(0.0, 1.0));
            path.bezier_curve_to(at(inner * ROUND, 1.0), at(inner, ROUND), at(inner, 0.0));
            path.bezier_curve_to(at(inner, -ROUND), at(inner * ROUND, -1.0), at(0.0, -1.0));
            path.close();
        })
    }
}

const FLAME: Color = rgb(0x00F5_9A3C);
const FLAME_CORE: Color = rgb(0x00FF_E08A);
const VINYL: Color = rgb(0x0024_2028);
const VINYL_GROOVE: Color = rgb(0x0045_3F4C);
const VINYL_SHINE: Color = rgb(0x00D8_DCF0);
const NIGHT_SKY: Color = rgb(0x0033_3B5E);
const MOONLIGHT: Color = rgb(0x00FF_E7AE);

impl ClockFace {
    /// Se o mostrador se mexe com a brisa.
    const fn moves(self) -> bool {
        matches!(
            self,
            Self::Train
                | Self::Koi
                | Self::Hourglass
                | Self::Eclipse
                | Self::Bubbles
                | Self::Compass
                | Self::Coin
        )
    }
}

impl EstudyTheme {
    /// Quanto o que vai dentro do relógio encolhe: os mostradores ilustrados têm miolo menor.
    #[must_use]
    pub const fn clock_core(self) -> f32 {
        match self.clock {
            ClockFace::Marks
            | ClockFace::Ring
            | ClockFace::Orbit
            | ClockFace::Kitchen
            | ClockFace::Flower
            | ClockFace::Leaves
            | ClockFace::Snowflake => 1.0,
            _ => 0.84,
        }
    }

    /// O tema para escrever no miolo do relógio: o do eclipse é escuro também no modo claro.
    #[must_use]
    pub const fn within_clock(self) -> Self {
        if matches!(self.clock, ClockFace::Eclipse) {
            self.at_night()
        } else {
            self
        }
    }

    /// O tema para escrever por cima da cena dada.
    #[must_use]
    pub fn over_scene(self, scene: Option<Scene>) -> Self {
        if scene.is_some_and(Scene::is_night) {
            self.at_night()
        } else {
            self
        }
    }

    /// As mesmas escolhas com a paleta escura.
    const fn at_night(self) -> Self {
        Self {
            font_scale: self.font_scale,
            clock: self.clock,
            shelf: self.shelf,
            companion: self.companion,
            ..Self::resolve(self.preset, ThemeMode::Dark)
        }
    }
}

/// Um mostrador parado em um desenho maior.
pub fn draw_clock(
    frame: &mut Frame,
    face: ClockFace,
    (center, half): (Point, f32),
    (progress, color): (f32, Color),
    theme: EstudyTheme,
) {
    let dial = Dial {
        face,
        center,
        half,
        progress,
        color,
        time: 0.0,
    };
    dial.draw(frame, theme);
}

struct Clock {
    face: ClockFace,
    progress: f32,
    color: Color,
    theme: EstudyTheme,
}

type ClockKey = (ClockFace, ThemePreset, ThemeMode, [u8; 4], [u32; 4]);

#[derive(Default)]
struct ClockState {
    breeze: Breeze,
    cache: canvas::Cache,
    key: Cell<Option<ClockKey>>,
}

impl<Message> canvas::Program<Message> for Clock {
    type State = ClockState;

    fn update(
        &self,
        state: &mut ClockState,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        (self.face.moves() && !self.theme.companion.look.still)
            .then(|| state.breeze.update(event, bounds, cursor))
            .flatten()
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn draw(
        &self,
        state: &ClockState,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let time = state.breeze.time();
        let key = (
            self.face,
            self.theme.preset,
            self.theme.mode,
            self.color.into_rgba8(),
            [
                (self.progress * 2000.0).round() as u32,
                time.to_bits(),
                bounds.width.to_bits(),
                bounds.height.to_bits(),
            ],
        );
        if state.key.get() != Some(key) {
            state.cache.clear();
            state.key.set(Some(key));
        }
        vec![state.cache.draw(renderer, bounds.size(), |frame| {
            let dial = Dial {
                face: self.face,
                center: frame.center(),
                half: frame.width().min(frame.height()) * 0.5,
                progress: self.progress,
                color: self.color,
                time,
            };
            dial.draw(frame, self.theme);
        })]
    }
}

/// Mostrador quadrado; os raros se mexem ao aparecer e com o ponteiro em cima.
#[must_use]
pub fn view_clock<'a, Message: 'a>(
    face: ClockFace,
    (progress, color): (f32, Color),
    size: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let clock = Clock {
        face,
        progress: progress.clamp(0.0, 1.0),
        color,
        theme,
    };
    Canvas::new(clock)
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .into()
}
