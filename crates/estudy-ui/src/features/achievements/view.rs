//! Moldura do Perfil: cabeçalho, abas e a divisão em duas colunas.

use chrono::NaiveDate;
use estudy_domain::Medal;
use estudy_ui_kit::widgets::segmented_switch;
use estudy_ui_kit::{CategoryColor, EstudyTheme, GardenLight, Icon, PetLook, SPACE_3, SPACE_4};
use iced::widget::{Space, column, container, row};
use iced::{Element, Length, Size};

use super::parts::{View, quiet};
use super::profile::Built;
use super::state::{AchievementsMessage, AchievementsState, AchievementsTab, MedalFilter};
use super::{items, medals, profile, streak};
use crate::shared::page::{page_frame, page_title, thin_scroll};
use crate::shared::theme_thumb::WallArt;

const TABS: [(AchievementsTab, &str); 4] = [
    (AchievementsTab::Profile, "Resumo"),
    (AchievementsTab::Medals, "Medalhas"),
    (AchievementsTab::Streak, "Sequência"),
    (AchievementsTab::Items, "Itens"),
];
const FILTERS: [(MedalFilter, &str); 3] = [
    (MedalFilter::All, "Todas"),
    (MedalFilter::Earned, "Ganhas"),
    (MedalFilter::Missing, "Faltam"),
];
/// Abaixo disto as colunas viram uma pilha com rolagem.
const TWO_COLUMNS_FROM: f32 = 1060.0;
const ROOMY_FROM: f32 = 1440.0;
const ROOMY_HEIGHT: f32 = 880.0;

/// O que a tela precisa saber do resto do app.
#[derive(Clone, Copy)]
pub struct AchievementsProps<'a> {
    /// Estado da fatia.
    pub state: &'a AchievementsState,
    /// Nome da pessoa.
    pub name: &'a str,
    /// O que já foi construído.
    pub built: Built,
    /// Paisagem da Início.
    pub wall: WallArt,
    /// O pet como ele está agora.
    pub look: PetLook,
    /// Luz da cena.
    pub light: GardenLight,
    /// Hoje.
    pub today: NaiveDate,
    /// Área da tela, com o topo.
    pub area: Size,
}

impl AchievementsProps<'_> {
    pub(super) fn is_small(&self) -> bool {
        self.area.width < ROOMY_FROM || self.area.height < ROOMY_HEIGHT
    }

    pub(super) fn is_stacked(&self) -> bool {
        self.area.width < TWO_COLUMNS_FROM
    }

    pub(super) fn side_width(&self) -> f32 {
        if self.is_small() { 288.0 } else { 330.0 }
    }

    /// Largura da coluna principal.
    pub(super) fn main_width(&self) -> f32 {
        let room = self.area.width - 2.0 * SPACE_4;
        if self.is_stacked() {
            room
        } else {
            room - self.side_width() - SPACE_3
        }
    }
}

/// Renderiza a tela de Perfil.
#[must_use]
pub fn view_achievements<'a, Message: 'a>(
    props: AchievementsProps<'a>,
    theme: EstudyTheme,
    map_msg: impl Fn(AchievementsMessage) -> Message + 'a,
) -> Element<'a, Message> {
    let body = match props.state.tab {
        AchievementsTab::Profile => profile::view(props, theme),
        AchievementsTab::Medals => medals::view(props, theme),
        AchievementsTab::Streak => streak::view(props, theme),
        AchievementsTab::Items => items::view(props, theme),
    };
    page_frame(header(props, theme), body).map(map_msg)
}

fn header(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    let state = props.state;
    let count = format!(
        "{} de {} medalhas",
        state.log.earned.len(),
        Medal::ALL.len()
    );
    let line = page_title(Icon::User, CategoryColor::Ochre, "Perfil", theme).push(
        segmented_switch(&TABS, state.tab, AchievementsMessage::SetTab, theme),
    );
    if state.tab == AchievementsTab::Profile {
        return line.into();
    }
    if state.tab != AchievementsTab::Medals {
        return line.push(quiet(count, theme)).into();
    }
    let filter = segmented_switch(
        &FILTERS,
        state.filter,
        AchievementsMessage::SetFilter,
        theme,
    );
    line.push(quiet(count, theme))
        .push(Space::new().width(Length::Fill))
        .push(filter)
        .into()
}

/// Coluna principal e lateral; na janela estreita, uma embaixo da outra.
pub(super) fn split<'a>(
    props: AchievementsProps<'a>,
    main: View<'a>,
    side: View<'a>,
    theme: EstudyTheme,
) -> View<'a> {
    if props.is_stacked() {
        return thin_scroll(column![side, main].spacing(SPACE_3), theme);
    }
    row![
        container(main).width(Length::Fill),
        container(side).width(Length::Fixed(props.side_width())),
    ]
    .spacing(SPACE_3)
    .into()
}
