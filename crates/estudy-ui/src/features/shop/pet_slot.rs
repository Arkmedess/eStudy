//! Ponto de encaixe dos pets na vitrine.
//!
//! Pet novo entra em três lugares: `PetCoat` (desenho), a tabela de `piece.rs` e
//! `Availability::Ready` no catálogo. Até lá, a vitrine mostra a silhueta.

use estudy_ui_kit::widgets::icon_svg;
use estudy_ui_kit::{EstudyTheme, Icon, PetLook, PetPose, view_pet};
use iced::Element;

use super::piece::{Piece, piece_of};

/// O pet sentado, ou a silhueta de quem ainda não chegou.
pub(super) fn pet_portrait<'a, Message: 'a>(
    key: &str,
    look: PetLook,
    side: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    match piece_of(key) {
        Some(Piece::Pet(coat)) => view_pet(PetLook { coat, ..look }, PetPose::Sit, side),
        _ => icon_svg(Icon::PawPrint, side * 0.55, theme.text_muted),
    }
}
