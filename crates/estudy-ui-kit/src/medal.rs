//! Medalha de Conquistas e escudo da sequência protegida.

use std::f32::consts::{PI, TAU};
use std::fmt::Write as _;

use estudy_art::mix;
use iced::widget::svg;
use iced::{Element, Length};

use crate::garden_view::drawn;
use crate::icons::Icon;
use crate::scene::hex;
use crate::theme::{CategoryColor, EstudyTheme};
use crate::widgets::clamp_progress;

/// Raio do anel de andamento num quadro de 100.
const RING: f32 = 45.0;
const SCALLOPS: u8 = 12;
/// Quanto o desenho da medalha que falta se aproxima do fundo.
const FADED: f32 = 0.4;

/// O que uma medalha mostra.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MedalFace {
    /// Desenho do meio.
    pub icon: Icon,
    /// Cor da área.
    pub category: CategoryColor,
    /// Andamento, de 0 a 1.
    pub ratio: f32,
    /// Já foi ganha: aparece colorida.
    pub earned: bool,
}

fn medal_svg(face: MedalFace, theme: EstudyTheme) -> String {
    let (disc, ink) = if face.earned {
        (face.category.chip(theme), face.category.solid(theme))
    } else {
        (theme.panel, theme.text_muted)
    };
    let (disc, mut ink) = (hex(disc), hex(ink));
    if !face.earned {
        ink = mix(&ink, &disc, FADED);
    }
    let paper = hex(theme.card);
    let (track, arc) = (hex(theme.panel), hex(face.category.solid(theme)));
    let length = TAU * RING;
    let run = length * clamp_progress(face.ratio);
    let mut art = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><rect width="100" height="100" fill="{paper}"/><circle cx="50" cy="50" r="{RING}" fill="none" stroke="{track}" stroke-width="4"/>"#
    );
    // Traço de tamanho zero com ponta redonda ainda desenha um ponto.
    if run > 0.0 {
        let _ = write!(
            art,
            r#"<circle cx="50" cy="50" r="{RING}" fill="none" stroke="{arc}" stroke-width="4" stroke-linecap="round" stroke-dasharray="{run:.1} {length:.1}" transform="rotate(-90 50 50)"/>"#
        );
    }
    for n in 0..SCALLOPS {
        let (sin, cos) = (f32::from(n) * PI / 6.0).sin_cos();
        let (x, y) = (50.0 + cos * 31.0, 50.0 + sin * 31.0);
        let _ = write!(
            art,
            r#"<circle cx="{x:.1}" cy="{y:.1}" r="9.5" fill="{disc}"/>"#
        );
    }
    let _ = write!(
        art,
        r#"<circle cx="50" cy="50" r="32" fill="{disc}"/><circle cx="50" cy="50" r="27" fill="none" stroke="{ink}" stroke-width="1.6" stroke-dasharray="0.1 5" stroke-linecap="round"/><g transform="translate(33 33) scale(1.42)" fill="none" stroke="{ink}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">{}</g></svg>"#,
        face.icon.geometry()
    );
    art
}

/// Uma medalha: cinza com o anel andando, ou na cor da área quando ganha.
///
/// Vai sobre um cartão: a cor dele entra no desenho, senão a borda suavizada escurece.
#[must_use]
pub fn view_medal<'a, Message: 'a>(
    face: MedalFace,
    side: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let colors = [
        theme.card,
        theme.panel,
        theme.text_muted,
        face.category.chip(theme),
        face.category.solid(theme),
    ];
    let key = (
        "medal",
        face.icon,
        face.earned,
        face.ratio.to_bits(),
        colors.map(hex),
    );
    svg(drawn(key, || medal_svg(face, theme)))
        .width(Length::Fixed(side))
        .height(Length::Fixed(side))
        .into()
}

/// Uma proteção da sequência: escudo cheio quando guardada, tracejado quando não.
#[must_use]
pub fn view_shield<'a, Message: 'a>(
    kept: bool,
    height: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let (fill, line) = if kept {
        (
            hex(CategoryColor::Slate.chip(theme)),
            hex(CategoryColor::Slate.solid(theme)),
        )
    } else {
        ("none".to_string(), hex(theme.text_muted))
    };
    let mark = if kept {
        r#"<path d="M8 13l3 3 5-6"/>"#
    } else {
        ""
    };
    let dash = if kept { "none" } else { "2 2.4" };
    let art = drawn(("shield", kept, &fill, &line), || {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 26" fill="none" stroke="{line}" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2l9 3.4v7c0 6-4.5 9.6-9 11-4.5-1.4-9-5-9-11v-7z" fill="{fill}" stroke-dasharray="{dash}"/>{mark}</svg>"#
        )
    });
    svg(art)
        .width(Length::Fixed(height * 24.0 / 26.0))
        .height(Length::Fixed(height))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ThemePreset;
    use estudy_art::ThemeMode;

    #[test]
    fn the_ring_only_appears_once_there_is_progress() {
        let theme = EstudyTheme::resolve(ThemePreset::OlivaOrganico, ThemeMode::Light);
        let face = |ratio, earned| MedalFace {
            icon: Icon::Sun,
            category: CategoryColor::Slate,
            ratio,
            earned,
        };
        let rings = |face| medal_svg(face, theme).matches("rotate(-90").count();
        assert_eq!(rings(face(0.0, false)), 0);
        assert_eq!(rings(face(0.4, false)), 1);
        let chip = hex(CategoryColor::Slate.chip(theme));
        assert!(!medal_svg(face(0.9, false), theme).contains(&chip));
        assert!(medal_svg(face(1.0, true), theme).contains(&chip));
    }
}
