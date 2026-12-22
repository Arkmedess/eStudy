//! Textura leve do fundo da janela: folhinhas, brilhos e grãos espalhados.

use std::cell::Cell;

use estudy_ui_kit::{EstudyTheme, ThemeMode, ThemePreset};
use iced::widget::Canvas;
use iced::widget::canvas::{self, Frame, Geometry, Path};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

use crate::features::home::scenery::scatter;

/// Lado da célula que recebe um enfeite.
const CELL: f32 = 58.0;
/// Opacidade dos enfeites; no escuro o mesmo alfa fica chamativo.
const INK_LIGHT: f32 = 0.20;
const INK_DARK: f32 = 0.09;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BackdropKey {
    preset: ThemePreset,
    mode: ThemeMode,
    width: u32,
    height: u32,
}

/// Cache da textura, refeito só quando tema ou tamanho mudam.
#[derive(Default)]
pub(crate) struct BackdropCache {
    cache: canvas::Cache,
    key: Cell<Option<BackdropKey>>,
}

struct Backdrop {
    theme: EstudyTheme,
}

impl<Message> canvas::Program<Message> for Backdrop {
    type State = BackdropCache;

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let key = BackdropKey {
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
            frame.fill_rectangle(Point::ORIGIN, bounds.size(), self.theme.bg);
            draw_motifs(frame, bounds.size(), self.theme);
        });
        vec![geometry]
    }
}

/// Um enfeite por célula, deslocado para não formar grade.
fn draw_motifs(frame: &mut Frame, size: Size, theme: EstudyTheme) {
    let alpha = if theme.mode == ThemeMode::Dark {
        INK_DARK
    } else {
        INK_LIGHT
    };
    let leaf = Color {
        a: alpha,
        ..theme.landscape().leaf
    };
    let spark = Color {
        a: (alpha * 2.2).min(1.0),
        ..theme.sun_color()
    };
    let mut index = 0_u16;
    let mut y = 0.0;
    while y < size.height {
        let mut x = 0.0;
        while x < size.width {
            let center = Point::new(
                x + CELL * (0.15 + 0.7 * scatter(index)),
                y + CELL * (0.15 + 0.7 * scatter(index.wrapping_add(977))),
            );
            let turn = scatter(index.wrapping_add(431)) * std::f32::consts::TAU;
            match index % 5 {
                0 | 3 => frame.fill(&leaf_shape(center, turn), leaf),
                1 => frame.fill(&sparkle(center), spark),
                _ => frame.fill(&Path::circle(center, 1.2), leaf),
            }
            x += CELL;
            index = index.wrapping_add(1);
        }
        y += CELL;
    }
}

/// Folha de duas curvas apontando para `turn` radianos.
fn leaf_shape(center: Point, turn: f32) -> Path {
    let (sin, cos) = turn.sin_cos();
    let at = |along: f32, across: f32| {
        Point::new(
            center.x + along * cos - across * sin,
            center.y + along * sin + across * cos,
        )
    };
    Path::new(|path| {
        path.move_to(at(-5.5, 0.0));
        path.quadratic_curve_to(at(0.0, -4.5), at(5.5, 0.0));
        path.quadratic_curve_to(at(0.0, 4.5), at(-5.5, 0.0));
        path.close();
    })
}

/// Brilho de quatro pontas.
fn sparkle(center: Point) -> Path {
    let at = |dx: f32, dy: f32| Point::new(center.x + dx, center.y + dy);
    Path::new(|path| {
        path.move_to(at(0.0, -4.5));
        path.quadratic_curve_to(at(0.6, -0.6), at(4.5, 0.0));
        path.quadratic_curve_to(at(0.6, 0.6), at(0.0, 4.5));
        path.quadratic_curve_to(at(-0.6, 0.6), at(-4.5, 0.0));
        path.quadratic_curve_to(at(-0.6, -0.6), at(0.0, -4.5));
        path.close();
    })
}

/// Fundo texturizado ocupando a janela.
pub(crate) fn view_backdrop<'a, Message: 'a>(theme: EstudyTheme) -> Element<'a, Message> {
    Canvas::new(Backdrop { theme })
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
