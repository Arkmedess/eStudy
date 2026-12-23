//! Acabamento da estante: encadernação das lombadas, sombras de apoio e veios da madeira.

use estudy_ui_kit::{EstudyTheme, RADIUS_CHIP};
use iced::widget::canvas::{Frame, Path, Stroke};
use iced::{Color, Point, Rectangle, Size, Vector};

/// Jeito de encadernar; o mesmo livro sai sempre igual.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Binding {
    /// Dois pares de filetes dourados.
    Bands,
    /// Etiqueta escura atrás do título.
    Label,
    /// Filete no alto e um losango no pé.
    Emblem,
}

impl Binding {
    pub(super) fn of(title: &str) -> Self {
        match title.bytes().map(usize::from).sum::<usize>() % 3 {
            0 => Self::Bands,
            1 => Self::Label,
            _ => Self::Emblem,
        }
    }
}

/// A mesma cor mais escura (`factor < 1`).
pub(super) fn shade(color: Color, factor: f32) -> Color {
    Color {
        r: color.r * factor,
        g: color.g * factor,
        b: color.b * factor,
        ..color
    }
}

/// Sombra onde o livro encosta na tábua.
pub(super) fn contact_shadow(frame: &mut Frame, bounds: Rectangle, floor: f32, theme: EstudyTheme) {
    let dark = Color {
        a: 0.28,
        ..shade(theme.landscape().wood, 0.45)
    };
    let at = Point::new(bounds.x - 1.0, floor - 3.0);
    let size = Size::new(bounds.width + 5.0, 3.0);
    frame.fill(&Path::rounded_rectangle(at, size, 1.5.into()), dark);
}

/// Lombada com volume, topo das páginas e os enfeites da encadernação.
pub(super) fn dress_spine(
    frame: &mut Frame,
    bounds: Rectangle,
    cloth: Color,
    binding: Binding,
    theme: EstudyTheme,
) {
    let at = bounds.position();
    let body = Path::rounded_rectangle(at, bounds.size(), RADIUS_CHIP.into());
    frame.fill(&body, cloth);
    round_the_spine(frame, bounds, cloth, theme);
    pages_on_top(frame, bounds, theme);
    let gilt = Color {
        a: 0.85,
        ..theme.sun_color()
    };
    let mut band = |y: f32, thick: f32| {
        let line = Point::new(bounds.x, bounds.y + y);
        frame.fill_rectangle(line, Size::new(bounds.width, thick), gilt);
    };
    let foot = bounds.height;
    match binding {
        Binding::Bands => {
            for y in [8.0, 12.0, foot - 13.0, foot - 9.0] {
                band(y, 1.5);
            }
        }
        Binding::Label => {
            band(8.0, 1.0);
            band(foot - 9.0, 1.0);
            let plate = Point::new(bounds.x + 2.0, bounds.y + 14.0);
            let size = Size::new(bounds.width - 4.0, foot - 28.0);
            let tone = shade(cloth, 0.72);
            frame.fill(&Path::rounded_rectangle(plate, size, 3.0.into()), tone);
        }
        Binding::Emblem => {
            band(10.0, 2.0);
            let centre = Point::new(bounds.center_x(), bounds.y + foot - 10.0);
            let diamond = Path::new(|path| {
                path.move_to(centre + Vector::new(0.0, -4.0));
                path.line_to(centre + Vector::new(3.5, 0.0));
                path.line_to(centre + Vector::new(0.0, 4.0));
                path.line_to(centre + Vector::new(-3.5, 0.0));
                path.close();
            });
            frame.fill(&diamond, gilt);
        }
    }
}

/// Luz na borda esquerda e sombra na direita arredondam a lombada.
fn round_the_spine(frame: &mut Frame, bounds: Rectangle, cloth: Color, theme: EstudyTheme) {
    let light = Color {
        a: 0.16,
        ..theme.book_ink()
    };
    let top = bounds.y + 2.0;
    let height = bounds.height - 4.0;
    frame.fill_rectangle(
        Point::new(bounds.x + 2.0, top),
        Size::new(2.5, height),
        light,
    );
    for (inset, width, factor) in [(7.0, 4.0, 0.86), (3.0, 3.0, 0.72)] {
        let at = Point::new(bounds.x + bounds.width - inset, top);
        frame.fill_rectangle(at, Size::new(width, height), shade(cloth, factor));
    }
}

/// As folhas aparecem por cima da capa.
fn pages_on_top(frame: &mut Frame, bounds: Rectangle, theme: EstudyTheme) {
    let paper = theme.book_ink();
    let at = Point::new(bounds.x + 3.0, bounds.y - 2.5);
    let size = Size::new(bounds.width - 6.0, 3.0);
    frame.fill_rectangle(at, size, shade(paper, 0.88));
    let middle = at + Vector::new(0.0, 1.0);
    frame.fill_rectangle(middle, Size::new(size.width, 0.8), shade(paper, 0.7));
}

/// Veios no fundo e na tábua de um vão, com a quina iluminada.
pub(super) fn wood_grain(frame: &mut Frame, inside: Rectangle, theme: EstudyTheme) {
    let wood = theme.landscape().wood;
    let seam = Stroke::default()
        .with_width(1.0)
        .with_color(Color { a: 0.14, ..wood });
    let mut x = inside.x + 92.0;
    while x < inside.x + inside.width {
        let from = Point::new(x, inside.y + 7.0);
        let to = Point::new(x, inside.y + inside.height);
        frame.stroke(&Path::line(from, to), seam);
        x += 92.0;
    }
    let plank = inside.y + inside.height;
    let lip = Color {
        a: 0.35,
        ..theme.book_ink()
    };
    let edge = Point::new(inside.x - 4.0, plank);
    frame.fill_rectangle(edge, Size::new(inside.width + 8.0, 1.0), lip);
    let grain = Color {
        a: 0.3,
        ..shade(wood, 0.6)
    };
    let mut x = inside.x + 14.0;
    for length in [46.0, 28.0, 62.0, 34.0].into_iter().cycle() {
        if x + length > inside.x + inside.width {
            break;
        }
        let at = Point::new(x, plank + 4.5);
        frame.fill_rectangle(at, Size::new(length, 1.0), grain);
        x += length + 38.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_get_a_stable_binding_and_the_shelf_mixes_the_three() {
        let titles = ["a", "b", "c"];
        let kinds: Vec<Binding> = titles.iter().map(|t| Binding::of(t)).collect();
        assert_eq!(kinds, titles.map(Binding::of));
        for kind in [Binding::Bands, Binding::Label, Binding::Emblem] {
            assert!(kinds.contains(&kind));
        }
    }
}
