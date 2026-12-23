//! Aba dos itens: o que as medalhas rendem para o pet e para o Jardim.

use estudy_domain::Prize;
use estudy_ui_kit::widgets::shaped_text;
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SERIF_MEDIUM, FONT_SIZE_SM, FONT_SIZE_XL, Icon, PetPose,
    RADIUS_PANEL, SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_5, view_ornament_scene, view_pet,
};
use iced::widget::{Column, Row, Space, button, column, container, row, stack};
use iced::{Alignment, Length};

use super::parts::{View, headed, prize_art, quiet, ring, sheet, strong};
use super::state::AchievementsMessage;
use super::view::{AchievementsProps, split};
use crate::shared::cards::filled;
use crate::shared::page::spare_scroll;

/// Cartões por linha; na janela estreita, menos.
const COLUMNS: usize = 5;
const FEW_COLUMNS: usize = 3;
const SCENE: f32 = 212.0;

pub(super) fn view(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    let (pet, garden): (Vec<_>, Vec<_>) = Prize::ALL
        .into_iter()
        .partition(|prize| matches!(prize, Prize::Pet(_)));
    let main = column![
        section(props, "Para o pet", &pet, theme),
        section(props, "Para o jardim", &garden, theme),
    ]
    .spacing(SPACE_3);
    let side = column![now(props, theme), source(theme)].spacing(SPACE_3);
    if props.is_stacked() {
        return split(props, main.into(), side.into(), theme);
    }
    split(
        props,
        spare_scroll(main, theme),
        spare_scroll(side, theme),
        theme,
    )
}

fn section<'a>(
    props: AchievementsProps<'a>,
    title: &'static str,
    prizes: &[Prize],
    theme: EstudyTheme,
) -> Column<'a, AchievementsMessage> {
    let owned = prizes.iter().filter(|prize| props.state.log.owns(**prize));
    let head = row![
        shaped_text(
            title,
            theme.fs(FONT_SIZE_XL),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
        quiet(format!("{} de {}", owned.count(), prizes.len()), theme),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    let columns = if props.is_stacked() {
        FEW_COLUMNS
    } else {
        COLUMNS
    };
    let mut body = column![head].spacing(SPACE_2);
    for prizes in prizes.chunks(columns) {
        let mut line = Row::new().spacing(SPACE_3);
        for prize in prizes {
            line = line.push(card(props, *prize, theme));
        }
        for _ in prizes.len()..columns {
            line = line.push(Space::new().width(Length::Fill));
        }
        body = body.push(line);
    }
    body
}

fn card<'a>(props: AchievementsProps<'a>, prize: Prize, theme: EstudyTheme) -> View<'a> {
    let state = props.state;
    let medal = prize.medal();
    let (owned, used) = (state.log.owns(prize), state.log.uses(prize));
    let color = match prize {
        Prize::Pet(_) => CategoryColor::Ochre,
        Prize::Garden(_) => CategoryColor::Sage,
    };
    let (height, side) = if props.is_small() {
        (104.0, 84.0)
    } else {
        (156.0, 116.0)
    };
    let art = container(prize_art(prize, props.look, side, owned))
        .center_x(Length::Fill)
        .center_y(Length::Fixed(height))
        .style(move |_| filled(color.chip(theme), RADIUS_PANEL));
    let (from, foot): (_, View<'a>) = if owned {
        (
            format!("de “{}”", medal.label()),
            use_button(prize, used, theme),
        )
    } else {
        let progress = column![state.bar(medal, theme), quiet(state.count(medal), theme)]
            .align_x(Alignment::Center)
            .into();
        (medal.ask().to_string(), progress)
    };
    let body = column![
        art,
        Space::new().height(SPACE_1),
        strong(prize.label(), theme),
        quiet(from, theme).center(),
        container(foot).center_y(Length::Fixed(theme.fs(38.0))),
    ]
    .spacing(2.0)
    .align_x(Alignment::Center);
    sheet(body, theme)
        .padding(SPACE_3)
        .style(move |_| container::Style {
            border: ring(used, theme),
            ..theme.card_style()
        })
        .into()
}

fn use_button<'a>(prize: Prize, used: bool, theme: EstudyTheme) -> View<'a> {
    let (label, ink) = if used {
        ("Usando", theme.on_accent)
    } else {
        ("Usar", theme.text_primary)
    };
    button(shaped_text(
        label,
        theme.fs(FONT_SIZE_SM),
        estudy_ui_kit::FONT_SANS_SEMIBOLD,
        ink,
    ))
    .on_press(AchievementsMessage::ToggleItem(prize))
    .padding([SPACE_1 + 2.0, SPACE_4])
    .style(move |_, status| theme.pill_button_style(used, status))
    .into()
}

/// Como o pet e o enfeite estão agora.
fn now(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    let scene = stack![
        view_ornament_scene(props.light, props.state.log.placed, theme.card),
        container(view_pet(props.look, PetPose::Sit, 112.0))
            .padding([SPACE_2, SPACE_5])
            .align_bottom(Length::Fill),
    ]
    .height(Length::Fixed(SCENE));
    let body = column![
        headed(
            Icon::Sprout,
            CategoryColor::Sage,
            "Como está agora",
            "",
            theme
        ),
        scene,
        quiet(
            "O item do pet aparece em todo lugar onde ele está. O do jardim fica na cena do \
             Jardim e no Início.",
            theme
        ),
    ]
    .spacing(SPACE_3);
    sheet(body, theme).into()
}

fn source<'a>(theme: EstudyTheme) -> View<'a> {
    let body = column![
        headed(Icon::Gift, CategoryColor::Ochre, "De onde vêm", "", theme),
        quiet(
            "Cada item é prêmio de uma medalha. Não se compra com moedas.",
            theme
        ),
    ]
    .spacing(SPACE_3);
    sheet(body, theme).into()
}
