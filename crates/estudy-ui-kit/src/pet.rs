//! O pet na tela: o desenho de `estudy-art` guardado entre quadros.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};

use estudy_art::{Moment, PetLook, PetPose, pet_svg};
use iced::widget::svg;
use iced::{Element, Length};

/// Desenhos guardados; além disso o cofre recomeça, para trocas de roupa não acumularem memória.
const KEPT: usize = 96;

type Drawn = HashMap<(PetLook, PetPose, Moment), svg::Handle>;

static DRAWN: LazyLock<Mutex<Drawn>> = LazyLock::new(Mutex::default);

pub(crate) fn pet_handle(look: PetLook, pose: PetPose, m: Moment) -> svg::Handle {
    let mut drawn = DRAWN.lock().unwrap_or_else(PoisonError::into_inner);
    if drawn.len() >= KEPT && !drawn.contains_key(&(look, pose, m)) {
        drawn.clear();
    }
    drawn
        .entry((look, pose, m))
        .or_insert_with(|| svg::Handle::from_memory(pet_svg(look, pose, m).into_bytes()))
        .clone()
}

/// O pet espiando, parado; `opacity` menor que um mostra um item ainda não ganho.
#[must_use]
pub fn view_pet_sample<'a, Message: 'a>(
    look: PetLook,
    width: f32,
    opacity: f32,
) -> Element<'a, Message> {
    svg(pet_handle(look, PetPose::Peek, Moment::default()))
        .width(Length::Fixed(width))
        .height(Length::Fixed(PetPose::Peek.height(width)))
        .opacity(opacity)
        .into()
}
