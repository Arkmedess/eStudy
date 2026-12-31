//! Textura leve do fundo da janela: o enfeite do tema, brilhos e grãos espalhados.

use std::cell::Cell;

use estudy_ui_kit::{EstudyTheme, ThemeMode, ThemePreset, draw_motif};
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
            draw_world(frame, bounds.size(), self.theme);
            draw_motifs(frame, bounds.size(), self.theme);
        });
        vec![geometry]
    }
}

/// Só dos temas lendários: a luz da água, as linhas do mapa ou a grade do jogo, atrás dos enfeites.
fn draw_world(frame: &mut Frame, size: Size, theme: EstudyTheme) {
    let strength = if theme.mode == ThemeMode::Dark {
        0.5
    } else {
        1.0
    };
    let ink = |alpha: f32| Color {
        a: alpha * strength,
        ..theme.vivid()
    };
    match theme.preset {
        ThemePreset::Aquario => {
            for ray in 0..7_u16 {
                let left = size.width * (f32::from(ray) + 0.3 * scatter(ray)) / 6.0;
                let wide = 60.0 + 90.0 * scatter(ray + 20);
                let lean = size.height * 0.45;
                let light = Path::new(|path| {
                    path.move_to(Point::new(left, 0.0));
                    path.line_to(Point::new(left + wide, 0.0));
                    path.line_to(Point::new(left + wide - lean, size.height));
                    path.line_to(Point::new(left - lean - 40.0, size.height));
                    path.close();
                });
                frame.fill(&light, ink(0.055));
            }
        }
        ThemePreset::Navegacao => {
            let rose = Point::new(size.width * 0.72, size.height * 0.4);
            let reach = size.width + size.height;
            for ray in 0..32_u8 {
                let (sin, cos) = (f32::from(ray) / 32.0 * std::f32::consts::TAU).sin_cos();
                let end = Point::new(rose.x + reach * cos, rose.y + reach * sin);
                let alpha = if ray % 4 == 0 { 0.2 } else { 0.1 };
                let pen = canvas::Stroke::default().with_color(ink(alpha));
                frame.stroke(&Path::line(rose, end), pen);
            }
            for ring in [90.0, 96.0, 260.0] {
                let pen = canvas::Stroke::default().with_color(ink(0.16));
                frame.stroke(&Path::circle(rose, ring), pen);
            }
        }
        ThemePreset::Fliperama => {
            let mut at = 0.0;
            while at < size.width.max(size.height) {
                let pen = canvas::Stroke::default().with_color(ink(0.1));
                let down = Path::line(Point::new(at, 0.0), Point::new(at, size.height));
                let across = Path::line(Point::new(0.0, at), Point::new(size.width, at));
                frame.stroke(&down, pen);
                frame.stroke(&across, pen);
                at += CELL / 2.0;
            }
        }
        _ => {}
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
        ..theme.vivid()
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
                0 | 3 => draw_motif(
                    frame,
                    theme.preset.motif(),
                    center,
                    5.5,
                    turn,
                    (leaf, theme.bg),
                ),
                1 => frame.fill(&sparkle(center), spark),
                _ => frame.fill(&Path::circle(center, 1.2), leaf),
            }
            x += CELL;
            index = index.wrapping_add(1);
        }
        y += CELL;
    }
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
