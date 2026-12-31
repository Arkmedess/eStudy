//! O cantinho do pet: parede, janela com a cena do tema, prateleira e tapete.

use std::fmt::Write as _;

use iced::widget::svg;
use iced::{Color, Element, Length};

use crate::scene::hex;
use crate::theme::EstudyTheme;
use estudy_art::ThemeMode;
use estudy_art::{covered_corners, scene_svg};

/// Altura do chão, contada do alto, como fração da cena.
const FLOOR: f32 = 0.72;
/// Lombadas da prateleira: altura e cor.
const BOOKS: [(f32, &str); 6] = [
    (30.0, "#b2564c"),
    (36.0, "#5f8a62"),
    (27.0, "#d9a441"),
    (34.0, "#4e6d94"),
    (31.0, "#8a6a9c"),
    (25.0, "#c97b52"),
];

fn mix(base: Color, over: Color, amount: f32) -> Color {
    Color {
        r: base.r + (over.r - base.r) * amount,
        g: base.g + (over.g - base.g) * amount,
        b: base.b + (over.b - base.b) * amount,
        a: 1.0,
    }
}

/// Vista da janela: a cena do tema ou, no tema das colinas, um campo com sol.
fn view_outside(theme: EstudyTheme, width: f32, height: f32) -> String {
    if let Some(scene) = theme.preset.scene() {
        return scene_svg((scene, theme.mode), (width, height), 0.0, &hex(theme.card));
    }
    let land = theme.landscape();
    format!(
        "<rect width=\"{width}\" height=\"{height}\" fill=\"{}\"/><circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\"/><ellipse cx=\"{}\" cy=\"{height}\" rx=\"{}\" ry=\"{}\" fill=\"{}\"/><ellipse cx=\"{}\" cy=\"{height}\" rx=\"{}\" ry=\"{}\" fill=\"{}\"/>",
        hex(land.sky),
        width * 0.7,
        height * 0.3,
        height * 0.11,
        hex(theme.sun_color()),
        width * 0.25,
        width * 0.6,
        height * 0.46,
        hex(land.far),
        width * 0.85,
        width * 0.6,
        height * 0.36,
        hex(land.near),
    )
}

/// Documento SVG do cômodo no tamanho dado.
#[must_use]
pub fn room_svg(theme: EstudyTheme, width: f32, height: f32) -> String {
    let floor = height * FLOOR;
    let vivid = theme.vivid();
    let dark = theme.mode == ThemeMode::Dark;
    let wall = mix(theme.card, vivid, if dark { 0.12 } else { 0.16 });
    let wood = theme.landscape().wood;
    let (win_w, win_h) = (width * 0.34, height * 0.42);
    let (win_x, win_y) = (width * 0.07, height * 0.13);
    let frame = hex(mix(wood, theme.card, 0.25));
    let mut books = String::new();
    let shelf = (width * 0.68, height * 0.36, width * 0.25);
    let spine = (shelf.2 / 9.0).min(15.0);
    for ((tall, color), slot) in BOOKS.iter().zip(0_u8..) {
        let left = shelf.0 + 8.0 + f32::from(slot) * (spine + 2.0);
        let top = shelf.1 - tall;
        let _ = write!(
            books,
            "<rect x=\"{left}\" y=\"{top}\" width=\"{spine}\" height=\"{tall}\" rx=\"2\" fill=\"{color}\"/>"
        );
    }
    let outside = view_outside(theme, win_w, win_h);
    let rug = |scale: f32, tint: f32| {
        format!(
            "<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"{}\"/>",
            width * 0.5,
            height * 0.88,
            width * 0.3 * scale,
            height * 0.09 * scale,
            hex(mix(theme.card, vivid, tint)),
        )
    };
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\"><defs><clipPath id=\"glass\"><rect width=\"{win_w}\" height=\"{win_h}\" rx=\"6\"/></clipPath></defs><rect width=\"{width}\" height=\"{height}\" fill=\"{}\"/><rect y=\"{floor}\" width=\"{width}\" height=\"{height}\" fill=\"{}\"/><rect y=\"{}\" width=\"{width}\" height=\"6\" fill=\"{}\"/><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"10\" fill=\"{frame}\"/><g transform=\"translate({win_x} {win_y})\"><g clip-path=\"url(#glass)\">{outside}</g><rect x=\"{}\" width=\"4\" height=\"{win_h}\" fill=\"{frame}\"/></g>{books}<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"6\" rx=\"3\" fill=\"{}\"/>{}{}{}</svg>",
        hex(wall),
        hex(mix(wood, theme.card, if dark { 0.1 } else { 0.35 })),
        floor - 6.0,
        hex(mix(wall, theme.card, 0.5)),
        win_x - 7.0,
        win_y - 7.0,
        win_w + 14.0,
        win_h + 14.0,
        win_w * 0.5 - 2.0,
        shelf.0,
        shelf.1,
        shelf.2,
        hex(wood),
        rug(1.0, 0.55),
        rug(0.82, 0.38),
        covered_corners((width, height), theme.card_radius(), &hex(theme.card)),
    )
}

/// O cômodo desenhado no tamanho dado.
#[must_use]
pub fn view_room<'a, Message: 'a>(
    theme: EstudyTheme,
    width: f32,
    height: f32,
) -> Element<'a, Message> {
    let (width, height) = (width.round(), height.round());
    // O texto igual gera o mesmo identificador: o desenho pronto é reaproveitado entre quadros.
    svg(svg::Handle::from_memory(
        room_svg(theme, width, height).into_bytes(),
    ))
    .width(Length::Fixed(width))
    .height(Length::Fixed(height))
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ThemePreset;

    #[test]
    fn every_theme_has_a_balanced_room() {
        for preset in ThemePreset::ALL {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let art = room_svg(EstudyTheme::resolve(preset, mode), 460.0, 300.0);
                assert_eq!(
                    art.matches("<g").count(),
                    art.matches("</g>").count(),
                    "{preset:?} {mode:?}"
                );
                assert!(!art.contains("NaN"), "{preset:?} {mode:?}");
            }
        }
    }
}
