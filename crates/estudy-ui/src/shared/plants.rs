//! Plantas do Jardim fora da cena: no relógio, nas listas e nas fichas.

use estudy_ui_kit::{EstudyTheme, GardenLight};
use iced::Color;

/// Luz neutra de meio-dia, para a planta solta num cartão.
pub(crate) fn indoors(theme: EstudyTheme) -> GardenLight {
    GardenLight::at(12, 1, theme.mode)
}

/// Cor da planta que ainda não foi conquistada.
pub(crate) fn silhouette(theme: EstudyTheme) -> Color {
    blend(theme.surface_soft, theme.text_muted, 0.22)
}

/// Mistura opaca de duas cores do tema.
pub(crate) fn blend(base: Color, over: Color, amount: f32) -> Color {
    let mix = |from: f32, to: f32| (to - from).mul_add(amount, from);
    Color {
        a: 1.0,
        r: mix(base.r, over.r),
        g: mix(base.g, over.g),
        b: mix(base.b, over.b),
    }
}
