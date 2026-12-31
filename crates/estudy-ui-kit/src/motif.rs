//! O enfeite de cada tema e os lugares pequenos em que ele entra: títulos e barras.

use std::cell::Cell;
use std::f32::consts::TAU;

use iced::widget::Canvas;
use iced::widget::canvas::{self, Frame, Geometry, LineCap, Path, Stroke};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, mouse};

use crate::theme::{EstudyTheme, ThemePreset};
use crate::widgets::clamp_progress;
use estudy_art::ThemeMode;

/// Largura e altura do enfeite de título.
const GARNISH: Size = Size::new(58.0, 24.0);
/// Espessura da barra de progresso.
const BAR: f32 = 6.0;
/// Altura da barra contando o enfeite da ponta.
const TRACK: f32 = 12.0;

/// Forma que se repete no tema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Motif {
    /// Folha.
    Leaf,
    /// Onda.
    Wave,
    /// Estrela.
    Star,
    /// Grão de café.
    Bean,
    /// Pétala de cerejeira.
    Petal,
    /// Bolha.
    Bubble,
    /// Rosa dos ventos.
    Rose,
    /// Coração de pontos.
    Pixel,
}

impl ThemePreset {
    /// Enfeite do tema.
    #[must_use]
    pub const fn motif(self) -> Motif {
        match self {
            Self::OlivaOrganico | Self::Barro => Motif::Leaf,
            Self::EstudyMenta => Motif::Wave,
            Self::CyberMinimalist => Motif::Star,
            Self::SolarAmber => Motif::Bean,
            Self::VelvetSakura | Self::Lavanda => Motif::Petal,
            Self::Aquario => Motif::Bubble,
            Self::Navegacao => Motif::Rose,
            Self::Fliperama => Motif::Pixel,
        }
    }
}

/// Gira e desloca um ponto do desenho.
fn placed(center: Point, turn: f32, along: f32, across: f32) -> Point {
    let (sin, cos) = turn.sin_cos();
    Point::new(
        center.x + along * cos - across * sin,
        center.y + along * sin + across * cos,
    )
}

/// Desenha o enfeite com `r` do centro à ponta; `paper` é a cor por trás dele.
pub fn draw_motif(
    frame: &mut Frame,
    motif: Motif,
    center: Point,
    r: f32,
    turn: f32,
    (ink, paper): (Color, Color),
) {
    let at = |along: f32, across: f32| placed(center, turn, r * along, r * across);
    let thin = |color: Color| {
        Stroke::default()
            .with_color(color)
            .with_width((r * 0.22).clamp(0.8, 2.0))
            .with_line_cap(LineCap::Round)
    };
    match motif {
        Motif::Leaf => {
            let leaf = Path::new(|path| {
                path.move_to(at(-1.0, 0.0));
                path.quadratic_curve_to(at(0.0, -0.95), at(1.0, 0.0));
                path.quadratic_curve_to(at(0.0, 0.95), at(-1.0, 0.0));
                path.close();
            });
            frame.fill(&leaf, ink);
            if r > 4.0 {
                frame.stroke(&Path::line(at(-0.7, 0.0), at(0.55, 0.0)), thin(paper));
            }
        }
        Motif::Wave => {
            let crest = Path::new(|path| {
                path.move_to(at(-1.2, 0.35));
                path.bezier_curve_to(at(-0.7, -0.75), at(-0.25, -0.55), at(0.0, 0.1));
                path.bezier_curve_to(at(0.3, 0.75), at(0.75, 0.55), at(1.2, -0.35));
            });
            frame.stroke(
                &crest,
                Stroke::default()
                    .with_color(ink)
                    .with_width((r * 0.42).max(1.3))
                    .with_line_cap(LineCap::Round),
            );
        }
        Motif::Star => {
            let star = Path::new(|path| {
                path.move_to(at(0.0, -1.0));
                for (tip, bend) in [
                    ((1.0, 0.0), (0.16, -0.16)),
                    ((0.0, 1.0), (0.16, 0.16)),
                    ((-1.0, 0.0), (-0.16, 0.16)),
                    ((0.0, -1.0), (-0.16, -0.16)),
                ] {
                    path.quadratic_curve_to(at(bend.0, bend.1), at(tip.0, tip.1));
                }
                path.close();
            });
            frame.fill(&star, ink);
        }
        Motif::Bean => {
            let bean = Path::new(|path| {
                path.move_to(at(-1.0, 0.0));
                path.bezier_curve_to(at(-0.95, -0.85), at(0.95, -0.85), at(1.0, 0.0));
                path.bezier_curve_to(at(0.95, 0.85), at(-0.95, 0.85), at(-1.0, 0.0));
                path.close();
            });
            frame.fill(&bean, ink);
            let crease = Path::new(|path| {
                path.move_to(at(-0.85, 0.0));
                path.bezier_curve_to(at(-0.3, -0.35), at(0.3, 0.35), at(0.85, 0.0));
            });
            frame.stroke(&crease, thin(paper));
        }
        Motif::Petal => {
            let petal = Path::new(|path| {
                path.move_to(at(-1.0, 0.0));
                path.bezier_curve_to(at(-0.4, -0.8), at(0.7, -0.85), at(1.0, -0.28));
                path.line_to(at(0.72, 0.0));
                path.line_to(at(1.0, 0.28));
                path.bezier_curve_to(at(0.7, 0.85), at(-0.4, 0.8), at(-1.0, 0.0));
                path.close();
            });
            frame.fill(&petal, ink);
        }
        Motif::Bubble | Motif::Rose | Motif::Pixel => {
            draw_legendary(frame, motif, center, (r, turn), (ink, paper));
        }
    }
}

/// Os enfeites dos temas lendários.
fn draw_legendary(
    frame: &mut Frame,
    motif: Motif,
    center: Point,
    (r, turn): (f32, f32),
    (ink, paper): (Color, Color),
) {
    match motif {
        Motif::Bubble => {
            frame.fill(&Path::circle(center, r), blend_like(ink, paper, 0.55));
            frame.stroke(
                &Path::circle(center, r * 0.88),
                Stroke::default()
                    .with_color(ink)
                    .with_width((r * 0.22).clamp(0.8, 2.0)),
            );
            let gleam = Point::new(center.x - r * 0.34, center.y - r * 0.34);
            frame.fill(&Path::circle(gleam, r * 0.2), paper);
        }
        Motif::Rose => {
            for (quarter, long) in [(0.0, 1.15), (0.25, 1.15), (0.5, 1.15), (0.75, 1.15)] {
                let tip = placed(center, turn + quarter * TAU, r * long, 0.0);
                for (side, tint) in [(0.125, ink), (-0.125, blend_like(ink, paper, 0.5))] {
                    let elbow = placed(center, turn + (quarter + side) * TAU, r * 0.34, 0.0);
                    let blade = Path::new(|path| {
                        path.move_to(center);
                        path.line_to(tip);
                        path.line_to(elbow);
                        path.close();
                    });
                    frame.fill(&blade, tint);
                }
            }
        }
        // Os pontos não giram: sairiam da grade.
        Motif::Pixel => {
            let side = r * 0.4;
            for (row, dots) in (0_u8..).zip([".X.X.", "XXXXX", "XXXXX", ".XXX.", "..X.."]) {
                for (column, _) in (0_u8..).zip(dots.chars()).filter(|(_, dot)| *dot == 'X') {
                    let corner = Point::new(
                        center.x + (f32::from(column) - 2.5) * side,
                        center.y + (f32::from(row) - 2.5) * side,
                    );
                    frame.fill_rectangle(corner, Size::new(side + 0.2, side + 0.2), ink);
                }
            }
        }
        _ => {}
    }
}

/// `ink` puxado para `paper`, com a transparência de `ink`.
fn blend_like(ink: Color, paper: Color, amount: f32) -> Color {
    Color {
        a: ink.a,
        ..blend(ink, paper, amount)
    }
}

/// Mistura opaca: o alfa, sem `web-colors`, muda de tom sobre fundos diferentes.
pub(crate) fn blend(base: Color, over: Color, amount: f32) -> Color {
    Color {
        r: base.r + (over.r - base.r) * amount,
        g: base.g + (over.g - base.g) * amount,
        b: base.b + (over.b - base.b) * amount,
        a: 1.0,
    }
}

type Key = (ThemePreset, ThemeMode, [u32; 6]);

/// Cache refeito só quando tema, tamanho ou andamento mudam.
#[derive(Default)]
struct Drawn {
    cache: canvas::Cache,
    key: Cell<Option<Key>>,
}

impl Drawn {
    fn draw(
        &self,
        renderer: &Renderer,
        size: Size,
        key: Key,
        paint: impl FnOnce(&mut Frame),
    ) -> Vec<Geometry> {
        if self.key.get() != Some(key) {
            self.cache.clear();
            self.key.set(Some(key));
        }
        vec![self.cache.draw(renderer, size, paint)]
    }
}

struct Garnish(EstudyTheme);

impl<Message> canvas::Program<Message> for Garnish {
    type State = Drawn;

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let key = (self.0.preset, self.0.mode, [0; 6]);
        state.draw(renderer, bounds.size(), key, |frame| {
            draw_garnish(frame, self.0);
        })
    }
}

/// Lugar, tamanho e giro de cada forma do enfeite; a última coluna diz se ela é forte.
const fn pieces_of(motif: Motif) -> &'static [(f32, f32, f32, f32, bool)] {
    match motif {
        Motif::Leaf => &[
            (10.0, 16.0, 6.5, 2.7, true),
            (22.0, 7.5, 6.0, -2.3, false),
            (28.0, 17.0, 6.0, 2.1, true),
            (40.0, 5.0, 5.0, -2.5, true),
            (45.0, 13.5, 5.0, 1.9, false),
        ],
        Motif::Petal => &[
            (9.0, 18.0, 4.0, 0.6, false),
            (27.0, 20.0, 3.4, 2.4, false),
            (56.0, 17.0, 3.4, 1.1, false),
        ],
        Motif::Wave => &[],
        Motif::Bubble => &[
            (7.0, 17.0, 3.4, 0.0, false),
            (18.0, 9.0, 5.6, 0.0, true),
            (31.0, 17.0, 4.0, 0.0, false),
            (42.0, 7.0, 3.0, 0.0, true),
            (51.0, 15.0, 5.0, 0.0, true),
        ],
        Motif::Rose => &[(48.0, 11.0, 9.0, 0.0, true)],
        Motif::Pixel => &[
            (10.0, 12.0, 6.0, 0.0, true),
            (29.0, 12.0, 6.0, 0.0, true),
            (48.0, 12.0, 6.0, 0.0, false),
        ],
        Motif::Star => &[
            (10.0, 15.0, 4.0, 0.0, false),
            (24.0, 7.0, 6.0, 0.0, true),
            (36.0, 18.0, 3.2, 0.0, false),
            (49.0, 10.0, 7.5, 0.0, true),
        ],
        Motif::Bean => &[
            (10.0, 14.0, 6.0, 0.5, true),
            (25.0, 9.0, 5.0, -0.7, false),
            (26.0, 19.0, 4.4, 0.2, true),
        ],
    }
}

fn draw_garnish(frame: &mut Frame, theme: EstudyTheme) {
    let motif = theme.preset.motif();
    let strong = blend(theme.card, theme.vivid(), 0.62);
    let soft = blend(theme.card, theme.vivid(), 0.34);
    let line = Stroke::default()
        .with_color(soft)
        .with_width(1.4)
        .with_line_cap(LineCap::Round);
    // Ramo ou fio que liga as formas; as estrelas ficam soltas.
    match motif {
        Motif::Wave => {
            for (left, y, humps, ink) in [
                (14.0, 5.0, 3_u8, soft),
                (4.0, 13.0, 4, strong),
                (24.0, 21.0, 2, soft),
            ] {
                frame.stroke(&swell(Point::new(left, y), humps), line.with_color(ink));
            }
        }
        Motif::Leaf | Motif::Petal => {
            let twig = Path::new(|path| {
                path.move_to(Point::new(56.0, 6.0));
                path.quadratic_curve_to(Point::new(34.0, 8.0), Point::new(8.0, 17.0));
            });
            frame.stroke(&twig, line);
        }
        Motif::Bean => {
            for x in [40.0, 48.0] {
                let steam = Path::new(|path| {
                    path.move_to(Point::new(x, 20.0));
                    path.bezier_curve_to(
                        Point::new(x - 6.0, 14.0),
                        Point::new(x + 6.0, 9.0),
                        Point::new(x, 3.0),
                    );
                });
                frame.stroke(&steam, line);
            }
        }
        Motif::Rose => {
            let route = Path::new(|path| {
                path.move_to(Point::new(4.0, 19.0));
                path.bezier_curve_to(
                    Point::new(14.0, 2.0),
                    Point::new(26.0, 26.0),
                    Point::new(38.0, 12.0),
                );
            });
            let dashes = canvas::LineDash {
                segments: &[3.0, 3.4],
                offset: 0,
            };
            frame.stroke(
                &route,
                Stroke {
                    line_dash: dashes,
                    ..line.with_color(strong)
                },
            );
        }
        Motif::Star | Motif::Bubble | Motif::Pixel => {}
    }
    for &(x, y, r, turn, bold) in pieces_of(motif) {
        let ink = if bold { strong } else { soft };
        draw_motif(frame, motif, Point::new(x, y), r, turn, (ink, theme.card));
    }
    if motif == Motif::Petal {
        for (x, y, r, ink) in [(21.0, 11.0, 6.4, strong), (42.0, 8.0, 7.4, soft)] {
            draw_blossom(frame, Point::new(x, y), r, ink, theme);
        }
    }
}

/// Linha de água com o número de cristas dado.
fn swell(start: Point, humps: u8) -> Path {
    Path::new(|path| {
        path.move_to(start);
        for hump in 0..humps {
            let left = start.x + f32::from(hump) * 12.0;
            path.bezier_curve_to(
                Point::new(left + 4.0, start.y - 5.0),
                Point::new(left + 8.0, start.y + 5.0),
                Point::new(left + 12.0, start.y),
            );
        }
    })
}

/// Flor de cinco pétalas.
fn draw_blossom(frame: &mut Frame, center: Point, r: f32, ink: Color, theme: EstudyTheme) {
    for step in 0..5_u8 {
        let turn = f32::from(step) / 5.0 * TAU - 0.4;
        let petal = placed(center, turn, r * 0.56, 0.0);
        draw_motif(frame, Motif::Petal, petal, r * 0.5, turn, (ink, theme.card));
    }
    frame.fill(&Path::circle(center, r * 0.22), theme.sun_color());
}

/// Raminho, ondas, estrelas ou grãos ao lado de um título.
#[must_use]
pub fn view_garnish<'a, Message: 'a>(theme: EstudyTheme) -> Element<'a, Message> {
    Canvas::new(Garnish(theme))
        .width(Length::Fixed(GARNISH.width))
        .height(Length::Fixed(GARNISH.height))
        .into()
}

struct Track {
    ratio: f32,
    tint: Color,
    theme: EstudyTheme,
}

/// Onde a barra acaba e onde fica o centro do enfeite, em largura.
fn track_tip(ratio: f32, width: f32) -> f32 {
    let margin = TRACK / 2.0;
    (width * clamp_progress(ratio)).clamp(margin, (width - margin).max(margin))
}

impl<Message> canvas::Program<Message> for Track {
    type State = Drawn;

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let size = bounds.size();
        let key = (
            self.theme.preset,
            self.theme.mode,
            [
                self.ratio.to_bits(),
                size.width.to_bits(),
                self.tint.r.to_bits(),
                self.tint.g.to_bits(),
                self.tint.b.to_bits(),
                self.tint.a.to_bits(),
            ],
        );
        state.draw(renderer, size, key, |frame| {
            let top = (size.height - BAR) / 2.0;
            let bar = |width: f32| {
                Path::rounded_rectangle(
                    Point::new(0.0, top),
                    Size::new(width, BAR),
                    (BAR / 2.0).into(),
                )
            };
            frame.fill(&bar(size.width), self.theme.surface_soft);
            if self.ratio <= 0.0 {
                return;
            }
            let tip = track_tip(self.ratio, size.width);
            frame.fill(&bar(tip), self.tint);
            if self.ratio >= 1.0 {
                frame.fill(&bar(size.width), self.tint);
            }
            let center = Point::new(tip, size.height / 2.0);
            frame.fill(&Path::circle(center, TRACK / 2.0), self.theme.card);
            // Nesse tamanho a onda vira um risco; uma bolha se lê melhor.
            if self.theme.preset.motif() == Motif::Wave {
                frame.fill(&Path::circle(center, TRACK * 0.3), self.tint);
                return;
            }
            draw_motif(
                frame,
                self.theme.preset.motif(),
                center,
                4.6,
                -0.5,
                (self.tint, self.theme.card),
            );
        })
    }
}

/// Barra de progresso com o enfeite do tema na ponta.
#[must_use]
pub fn progress_track<'a, Message: 'a>(
    ratio: f32,
    tint: Color,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    Canvas::new(Track {
        ratio: clamp_progress(ratio),
        tint,
        theme,
    })
    .width(Length::Fill)
    .height(Length::Fixed(TRACK))
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tip_never_leaves_the_bar() {
        for ratio in [0.0, 0.01, 0.5, 0.99, 1.0, f32::NAN] {
            let tip = track_tip(ratio, 200.0);
            assert!((6.0..=194.0).contains(&tip), "{ratio}: {tip}");
        }
        assert!((track_tip(0.5, 200.0) - 100.0).abs() < 1e-3);
        assert!((track_tip(0.5, 4.0) - 6.0).abs() < 1e-3);
    }

    #[test]
    fn each_theme_has_its_own_motif() {
        for (index, preset) in ThemePreset::ALL.into_iter().enumerate() {
            for other in ThemePreset::ALL.into_iter().skip(index + 1) {
                assert_ne!(preset.motif(), other.motif());
            }
        }
    }
}
