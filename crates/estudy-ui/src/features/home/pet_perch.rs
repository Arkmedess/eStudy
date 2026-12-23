//! O pet sentado na beira da faixa da Início, com a fala que aparece ao clicar nele.

use chrono::Timelike;
use estudy_domain::FocusPhase;
use estudy_ui_kit::widgets::shaped_text;
use estudy_ui_kit::{
    EstudyTheme, FONT_SANS_MEDIUM, FONT_SIZE_SM, INSET_CARD, PetPlace, PetPose, view_pet,
};
use iced::widget::{container, mouse_area, stack};
use iced::{Alignment, Element, Length, Padding, mouse};

use super::cards::{HomeDeskEvent, banner::BANNER};
use super::layout::Wallpaper;
use super::view::{HomeViewProps, home_width};

const PET: f32 = 84.0;
/// Deitado o corpo é mais baixo; a largura maior mantém o tamanho da cabeça.
const PET_ASLEEP: f32 = 108.0;
const SPEECH: f32 = 236.0;
/// Metade do campo de captura, no centro da faixa.
const CAPTURE_EDGE: f32 = 210.0;
/// Abaixo desta largura o cartão do clima ocupa o lugar do pet.
const ROOM_WITH_WEATHER: f32 = 1500.0;
/// Abaixo desta largura a faixa não tem fundo nem borda onde sentar.
const ROOM: f32 = 1040.0;

/// Se há beira livre na faixa; sem ela, o pet fica no banco do jardim.
pub(super) fn has_perch(props: &HomeViewProps<'_>, theme: EstudyTheme) -> bool {
    let width = home_width(props.content_width);
    let room = if props.prefs.city.is_empty() {
        ROOM
    } else {
        ROOM_WITH_WEATHER
    };
    theme.companion.at(PetPlace::Home).is_some()
        && props.prefs.wallpaper != Wallpaper::Plain
        && width >= room
}

fn pose(props: &HomeViewProps<'_>) -> PetPose {
    let hour = props.now_utc.hour();
    if props.pet_speech.is_some() {
        PetPose::LedgeLook
    } else if props.focus.timer.phase == FocusPhase::Focusing {
        PetPose::Sleep
    } else if !(5..23).contains(&hour) {
        PetPose::Yawn
    } else {
        PetPose::Ledge
    }
}

/// Põe o pet sobre a página, sentado na borda de baixo da faixa.
pub(super) fn with_pet<'a>(
    page: Element<'a, HomeDeskEvent>,
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let Some(look) = theme
        .companion
        .at(PetPlace::Home)
        .filter(|_| has_perch(props, theme))
    else {
        return page;
    };
    let half = home_width(props.content_width) / 2.0;
    let center = half + CAPTURE_EDGE + (half - CAPTURE_EDGE) * 0.26;
    let pose = pose(props);
    let width = if pose == PetPose::Sleep {
        PET_ASLEEP
    } else {
        PET
    };
    let top = BANNER - pose.above_ledge(width);
    let pet = mouse_area(view_pet(look, pose, width))
        .on_press(HomeDeskEvent::PokePet)
        .interaction(mouse::Interaction::Pointer);
    let seat = container(pet).padding(Padding::ZERO.top(top).left(center - width / 2.0));
    let Some(line) = &props.pet_speech else {
        return stack![page, seat].into();
    };
    let speech = container(
        shaped_text(
            line.clone(),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_MEDIUM,
            theme.text_primary,
        )
        .align_x(Alignment::Center),
    )
    .padding(INSET_CARD)
    .style(move |_| theme.floating_menu_style());
    let speech = container(speech)
        .center_x(Length::Fixed(SPEECH))
        .align_bottom(Length::Fixed(top - 2.0));
    let speech = container(speech).padding(Padding::ZERO.left(center - SPEECH / 2.0));
    stack![page, seat, speech].into()
}
