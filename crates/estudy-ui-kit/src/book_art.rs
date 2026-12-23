//! Capas de livro: a imagem real ou uma capa desenhada nas cores do sistema.

use std::cell::Cell;

use iced::gradient::Linear;
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke, gradient};
use iced::widget::text::LineHeight;
use iced::widget::{column, container, image, space, stack, text};
use iced::{
    Border, Color, ContentFit, Element, Length, Point, Radians, Rectangle, Renderer, Shadow, Size,
    Theme, Vector, border, mouse,
};

use crate::fonts::{FONT_SANS_MEDIUM, FONT_SERIF_MEDIUM};
use crate::motif::blend;
use crate::theme::{BookPalette, EstudyTheme, RADIUS_CARD};

/// Largura em que os desenhos foram feitos.
const ART_WIDTH: f32 = 120.0;
/// Até onde os desenhos descem; abaixo fica o autor.
const FOOT: f32 = 161.0;
/// Capas menores que isto levam só o desenho.
const TEXT_FROM: f32 = 60.0;
const MOTIFS: usize = 8;
/// Lombada reta à esquerda, corte arredondado à direita.
const CORNERS: border::Radius = border::Radius {
    top_left: 3.0,
    top_right: 7.0,
    bottom_right: 7.0,
    bottom_left: 3.0,
};

/// Desenho de um título; o mesmo livro sai sempre igual.
fn motif_of(title: &str) -> usize {
    title.bytes().fold(7_usize, |sum, byte| {
        sum.wrapping_mul(31).wrapping_add(usize::from(byte))
    }) % MOTIFS
}

/// Capa em proporção `2:3`: a imagem baixada ou, sem ela, a desenhada.
#[must_use]
pub fn book_cover<'a, Message: 'a>(
    title: &'a str,
    author: &'a str,
    color_index: usize,
    width: f32,
    cached_cover: Option<&image::Handle>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let (w, h) = book_cover_dimensions(width);
    let radius = if w < TEXT_FROM {
        border::radius(3.0)
    } else {
        CORNERS
    };
    let face: Element<'a, Message> = match cached_cover {
        Some(handle) => image(handle.clone())
            .width(Length::Fixed(w))
            .height(Length::Fixed(h))
            .content_fit(ContentFit::Fill)
            .border_radius(radius)
            .into(),
        None => drawn_face(title, author, color_index, w, theme),
    };
    container(stack![face, fold(w, h, radius, theme)])
        .width(Length::Fixed(w))
        .height(Length::Fixed(h))
        .style(move |_| container::Style {
            // Enquanto a imagem carrega, o lugar dela já aparece.
            background: Some(theme.book_palette(color_index).paper.into()),
            border: Border {
                radius,
                ..Border::default()
            },
            shadow: Shadow {
                color: theme.scrim(0.28),
                offset: Vector::new(0.0, (w / 30.0).min(5.0)),
                blur_radius: (w / 9.0).min(14.0),
            },
            ..container::Style::default()
        })
        .into()
}

/// Dimensões na proporção editorial `2:3`.
#[must_use]
pub const fn book_cover_dimensions(width: f32) -> (f32, f32) {
    let clamped = if width < 18.0 { 18.0 } else { width };
    (clamped, clamped * 1.5)
}

/// Desenho da capa ampliado e esmaecido, para o fundo do livro aberto.
#[must_use]
pub fn book_art_band<'a, Message: 'a>(
    title: &str,
    color_index: usize,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    Canvas::new(Art {
        motif: motif_of(title),
        palette: theme.book_palette(color_index),
        fade_into: Some((theme.card, theme.bg)),
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Vinco da lombada: sombra, brilho e sombra de novo.
fn fold<'a, Message: 'a>(
    width: f32,
    height: f32,
    radius: border::Radius,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let light = Color {
        a: 0.22,
        ..theme.book_ink()
    };
    let shine = Linear::new(Radians(std::f32::consts::FRAC_PI_2))
        .add_stop(0.0, theme.scrim(0.26))
        .add_stop(0.3, light)
        .add_stop(0.6, theme.scrim(0.13))
        .add_stop(1.0, theme.scrim(0.0));
    container(space())
        .width(Length::Fixed(width * 0.1))
        .height(Length::Fixed(height))
        .style(move |_| container::Style {
            background: Some(iced::Gradient::Linear(shine).into()),
            border: Border {
                radius: radius.right(0.0),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

fn drawn_face<'a, Message: 'a>(
    title: &'a str,
    author: &'a str,
    color_index: usize,
    width: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let palette = theme.book_palette(color_index);
    let art = Canvas::new(Art {
        motif: motif_of(title),
        palette,
        fade_into: None,
    })
    .width(Length::Fill)
    .height(Length::Fill);
    if width < TEXT_FROM {
        return art.into();
    }
    let scale = match title.chars().count() {
        0..=15 => 0.148,
        16..=28 => 0.122,
        29..=48 => 0.098,
        _ => 0.082,
    };
    let line = |content: &'a str, font, size: f32| {
        text(content)
            .font(font)
            .size(size)
            .line_height(LineHeight::Relative(1.08))
            .color(palette.ink)
            .width(Length::Fill)
            .center()
    };
    let words = column![
        line(title, FONT_SERIF_MEDIUM, width * scale),
        space().height(Length::Fill),
        container(
            line(author, FONT_SANS_MEDIUM, (width * 0.066).max(7.0)).wrapping(text::Wrapping::None)
        )
        .clip(true),
    ];
    stack![
        art,
        container(words).padding(iced::Padding {
            top: width * 0.1,
            right: width * 0.07,
            bottom: width * 0.045,
            left: width * 0.09,
        })
    ]
    .into()
}

/// Desenho de uma capa, inteira ou como faixa de fundo.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Art {
    motif: usize,
    palette: BookPalette,
    /// Cor do cartão, em que a faixa some à esquerda, e a do fundo, que arredonda
    /// os cantos da direita. `None` desenha a capa inteira.
    fade_into: Option<(Color, Color)>,
}

/// O desenho só é refeito quando muda.
#[derive(Default)]
struct Kept {
    cache: canvas::Cache,
    of: Cell<Option<Art>>,
}

impl<Message> canvas::Program<Message> for Art {
    type State = Kept;

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        if state.of.replace(Some(*self)) != Some(*self) {
            state.cache.clear();
        }
        vec![state.cache.draw(renderer, bounds.size(), |frame| {
            if let Some((card, page)) = self.fade_into {
                self.band(frame, card, page);
            } else {
                self.cover(frame);
            }
        })]
    }
}

impl Art {
    fn cover(&self, frame: &mut Frame) {
        let scale = frame.width() / ART_WIDTH;
        let radius = if frame.width() < TEXT_FROM {
            border::radius(3.0)
        } else {
            CORNERS
        };
        let paper = Path::rounded_rectangle(Point::ORIGIN, frame.size(), radius);
        frame.fill(&paper, self.palette.paper);
        frame.scale(scale);
        draw_motif(frame, self.motif, self.palette);
    }

    fn band(&self, frame: &mut Frame, card: Color, page: Color) {
        let size = frame.size();
        // Sobre o cartão escuro as mesmas cores chamam mais atenção.
        let share = if card.g < 0.5 { 0.07 } else { 0.26 };
        let faint = |color: Color| fainter(color, share);
        let palette = BookPalette {
            // Misturado já opaco: com transparência o tom puxa para o cinza.
            paper: blend(card, self.palette.paper, share * 0.7),
            motif: faint(self.palette.motif),
            accent: faint(self.palette.accent),
            ink: self.palette.ink,
        };
        frame.fill_rectangle(Point::ORIGIN, size, palette.paper);
        frame.with_save(|frame| {
            let scale = size.width / ART_WIDTH;
            frame.translate(Vector::new(0.0, -78.0 * scale));
            frame.scale(scale);
            draw_motif(frame, self.motif, palette);
        });
        let fade = gradient::Linear::new(Point::ORIGIN, Point::new(size.width * 0.75, 0.0))
            .add_stop(0.0, card)
            .add_stop(1.0, Color { a: 0.0, ..card });
        frame.fill_rectangle(Point::ORIGIN, size, fade);
        // O recorte do `Frame` é só retangular: os cantos são cobertos com o fundo.
        for (y, inward) in [(0.0, 1.0), (size.height, -1.0)] {
            let corner = Path::new(|path| {
                path.move_to(Point::new(size.width, y));
                path.line_to(Point::new(size.width - RADIUS_CARD, y));
                path.quadratic_curve_to(
                    Point::new(
                        size.width - RADIUS_CARD * 0.1,
                        y + inward * RADIUS_CARD * 0.1,
                    ),
                    Point::new(size.width, y + inward * RADIUS_CARD),
                );
                path.close();
            });
            frame.fill(&corner, page);
        }
    }
}

fn fainter(color: Color, share: f32) -> Color {
    Color {
        a: color.a * share,
        ..color
    }
}

fn polygon(points: &[(f32, f32)]) -> Path {
    Path::new(|path| {
        for (i, (x, y)) in points.iter().enumerate() {
            let at = Point::new(*x, *y);
            if i == 0 {
                path.move_to(at);
            } else {
                path.line_to(at);
            }
        }
        path.close();
    })
}

/// Desenha na escala de [`ART_WIDTH`]; o terço de cima fica livre para o título.
fn draw_motif(frame: &mut Frame, motif: usize, palette: BookPalette) {
    match motif {
        0 => hills(frame, palette),
        1 => rings(frame, palette),
        2 => waves(frame, palette),
        3 => leaves(frame, palette),
        4 => tiles(frame, palette),
        5 => stripes(frame, palette),
        6 => planet(frame, palette),
        _ => mountains(frame, palette),
    }
}

fn hills(frame: &mut Frame, p: BookPalette) {
    frame.fill(&Path::circle(Point::new(82.0, 92.0), 19.0), p.accent);
    let far = Path::new(|path| {
        path.move_to(Point::new(0.0, 126.0));
        path.bezier_curve_to(
            Point::new(30.0, 98.0),
            Point::new(58.0, 106.0),
            Point::new(82.0, 120.0),
        );
        path.bezier_curve_to(
            Point::new(106.0, 134.0),
            Point::new(112.0, 122.0),
            Point::new(120.0, 114.0),
        );
        path.line_to(Point::new(120.0, FOOT));
        path.line_to(Point::new(0.0, FOOT));
        path.close();
    });
    frame.fill(&far, fainter(p.motif, 0.6));
    let near = Path::new(|path| {
        path.move_to(Point::new(0.0, 146.0));
        path.bezier_curve_to(
            Point::new(34.0, 122.0),
            Point::new(70.0, 148.0),
            Point::new(120.0, 130.0),
        );
        path.line_to(Point::new(120.0, FOOT));
        path.line_to(Point::new(0.0, FOOT));
        path.close();
    });
    frame.fill(&near, p.motif);
}

fn rings(frame: &mut Frame, p: BookPalette) {
    let centre = Point::new(60.0, 114.0);
    for (radius, color) in [
        (42.0, p.motif),
        (33.0, p.paper),
        (24.0, p.motif),
        (15.0, p.paper),
        (8.0, p.accent),
    ] {
        frame.fill(&Path::circle(centre, radius), color);
    }
}

fn waves(frame: &mut Frame, p: BookPalette) {
    for (row, share) in [0.35, 0.5, 0.65, 0.8, 0.95].into_iter().enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let y = 88.0 + row as f32 * 16.0;
        let wave = Path::new(|path| {
            path.move_to(Point::new(-6.0, y));
            let mut lift = -14.0;
            for step in 0..5_u8 {
                let x = -6.0 + f32::from(step) * 32.0;
                let peak = Point::new(x + 16.0, y + lift);
                path.quadratic_curve_to(peak, Point::new(x + 32.0, y));
                lift = -lift;
            }
            path.line_to(Point::new(154.0, FOOT));
            path.line_to(Point::new(-6.0, FOOT));
            path.close();
        });
        let color = if row == 1 { p.accent } else { p.motif };
        frame.fill(&wave, fainter(color, share));
    }
}

fn leaves(frame: &mut Frame, p: BookPalette) {
    let stem = Path::line(Point::new(60.0, FOOT), Point::new(60.0, 84.0));
    let line = Stroke::default().with_width(3.0).with_color(p.motif);
    frame.stroke(&stem, line);
    let leaf = |y: f32, side: f32| {
        Path::new(|path| {
            path.move_to(Point::new(60.0, y));
            let tip = Point::new(60.0 + 38.0 * side, y - 30.0);
            path.quadratic_curve_to(Point::new(60.0 + 34.0 * side, y - 4.0), tip);
            path.quadratic_curve_to(Point::new(60.0 + 6.0 * side, y - 30.0), Point::new(60.0, y));
            path.close();
        })
    };
    for pair in 0..4_u8 {
        let y = 158.0 - f32::from(pair) * 20.0;
        let color = if pair == 2 { p.accent } else { p.motif };
        frame.fill(&leaf(y, -1.0), color);
        frame.fill(&leaf(y - 8.0, 1.0), fainter(p.motif, 0.75));
    }
}

fn tiles(frame: &mut Frame, p: BookPalette) {
    for row in 0..5_u8 {
        for line in 0..5_u8 {
            let at = Point::new(14.0 + f32::from(line) * 19.0, 78.0 + f32::from(row) * 16.5);
            let radius = if (row * line) % 2 == 1 { 6.0 } else { 2.0 };
            let color = if (row * 3 + line * 2).is_multiple_of(5) {
                p.accent
            } else {
                p.motif
            };
            let share = 0.45 + f32::from((row + line) % 3) * 0.27;
            let tile = Path::rounded_rectangle(at, Size::new(14.0, 12.0), radius.into());
            frame.fill(&tile, fainter(color, share));
        }
    }
}

fn stripes(frame: &mut Frame, p: BookPalette) {
    for stripe in 0..6_u8 {
        let x = f32::from(stripe) * 28.0;
        let shape = polygon(&[
            (x - 6.2, FOOT),
            (x + 50.0, 84.0),
            (x + 64.0, 84.0),
            (x + 7.8, FOOT),
        ]);
        let color = if stripe == 2 { p.accent } else { p.motif };
        frame.fill(
            &shape,
            fainter(color, if stripe % 2 == 1 { 0.6 } else { 1.0 }),
        );
    }
}

fn planet(frame: &mut Frame, p: BookPalette) {
    let centre = Point::new(60.0, 118.0);
    frame.fill(&Path::circle(centre, 24.0), p.accent);
    let orbit = Path::new(|path| {
        path.ellipse(canvas::path::arc::Elliptical {
            center: centre,
            radii: Vector::new(47.0, 13.0),
            rotation: Radians(-20.0_f32.to_radians()),
            start_angle: Radians(0.0),
            end_angle: Radians(std::f32::consts::TAU),
        });
    });
    let line = Stroke::default().with_width(5.0).with_color(p.motif);
    frame.stroke(&orbit, line);
    for (x, y) in [
        (18.0, 84.0),
        (100.0, 90.0),
        (26.0, 153.0),
        (96.0, 151.0),
        (78.0, 78.0),
        (44.0, 80.0),
    ] {
        frame.fill(&Path::circle(Point::new(x, y), 2.2), p.motif);
    }
}

fn mountains(frame: &mut Frame, p: BookPalette) {
    frame.fill(&Path::circle(Point::new(34.0, 92.0), 11.0), p.accent);
    let range = polygon(&[
        (-5.0, FOOT),
        (42.0, 96.0),
        (64.0, 128.0),
        (82.0, 104.0),
        (126.0, FOOT),
    ]);
    frame.fill(&range, p.motif);
    let snow = fainter(p.paper, 0.75);
    let caps: [&[(f32, f32)]; 2] = [
        &[
            (42.0, 96.0),
            (54.0, 113.0),
            (45.0, 117.0),
            (38.0, 112.0),
            (30.0, 113.0),
        ],
        &[
            (82.0, 104.0),
            (94.0, 119.0),
            (85.0, 117.0),
            (78.0, 120.0),
            (73.0, 117.0),
        ],
    ];
    for cap in caps {
        frame.fill(&polygon(cap), snow);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shelf_mixes_the_drawings_and_each_title_keeps_its_own() {
        let titles = [
            "Duna",
            "Dom Casmurro",
            "O Hobbit",
            "Fundação",
            "Refatoração",
            "Sapiens",
            "1984",
            "Vidas Secas",
            "Torto Arado",
            "Código Limpo",
            "Frankenstein",
            "Meditações",
        ];
        let kinds: std::collections::BTreeSet<usize> = titles.iter().map(|t| motif_of(t)).collect();
        assert!(kinds.len() >= 5, "só {} desenhos", kinds.len());
        assert_eq!(motif_of("Duna"), motif_of("Duna"));
    }
}
