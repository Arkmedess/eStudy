//! Aba das medalhas: a grade, a escolhida e as que estão quase lá.

use estudy_domain::{Medal, Prize};
use estudy_ui_kit::widgets::{icon_svg, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_SANS, FONT_SERIF_MEDIUM, FONT_SIZE_2XL,
    FONT_SIZE_BASE, FONT_SIZE_SM, Icon, RADIUS_CONTROL, RADIUS_PANEL, RADIUS_PILL, SPACE_1,
    SPACE_2, SPACE_3, SPACE_4, SPACE_5, action_button, empty_state, view_medal,
};
use iced::widget::{Column, Row, Space, button, column, container, responsive, row, stack};
use iced::{Alignment, Length};

use super::parts::{View, color_of, headed, prize_art, quiet, ring, sheet, strong};
use super::state::{AchievementsMessage, AchievementsTab};
use super::view::{AchievementsProps, split};
use crate::shared::cards::filled;
use crate::shared::day_month;
use crate::shared::page::{spare_scroll, thin_scroll};

/// Largura mínima de um cartão e o maior número deles por linha.
const CARD_WIDTH: f32 = 164.0;
const MOST_COLUMNS: usize = 5;
/// Linhas da grade completa em cinco colunas.
const ROWS: f32 = 4.0;
const GIFT: f32 = 24.0;
/// Quantas aparecem em "Quase lá".
const NEAR: usize = 3;

pub(super) fn view(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    let side = if props.is_stacked() {
        row![detail(props, theme), nearest(props, theme)]
            .spacing(SPACE_3)
            .into()
    } else {
        let side = column![detail(props, theme), nearest(props, theme)].spacing(SPACE_3);
        spare_scroll(side, theme)
    };
    let main = if props.is_stacked() {
        grid(props, least_height(props, theme), theme)
    } else {
        responsive(move |size| {
            let least = least_height(props, theme);
            let share = (size.height - (ROWS - 1.0) * SPACE_3) / ROWS;
            if share >= least {
                grid(props, share.floor(), theme)
            } else {
                thin_scroll(grid(props, least, theme), theme)
            }
        })
        .into()
    };
    split(props, main, side, theme)
}

fn medal_side(props: AchievementsProps<'_>) -> f32 {
    if props.is_small() { 78.0 } else { 104.0 }
}

/// Medalha, duas linhas de texto e o respiro.
fn least_height(props: AchievementsProps<'_>, theme: EstudyTheme) -> f32 {
    medal_side(props) + theme.fs(FONT_SIZE_BASE + FONT_SIZE_SM) * 1.4 + 2.0 * SPACE_3
}

fn grid(props: AchievementsProps<'_>, height: f32, theme: EstudyTheme) -> View<'_> {
    let shown = props.state.shown();
    if shown.is_empty() {
        return empty_state(Icon::Trophy, "Nenhuma medalha aqui ainda.", theme);
    }
    let columns = (2..=MOST_COLUMNS)
        .rev()
        .find(|n| props.main_width() >= CARD_WIDTH * f32::from(u8::try_from(*n).unwrap_or(1)))
        .unwrap_or(2);
    let rows = shown.chunks(columns).map(|medals| {
        let mut line = Row::new().spacing(SPACE_3);
        for medal in medals {
            line = line.push(card(props, *medal, height, theme));
        }
        for _ in medals.len()..columns {
            line = line.push(Space::new().width(Length::Fill));
        }
        line.into()
    });
    Column::with_children(rows).spacing(SPACE_3).into()
}

fn card(props: AchievementsProps<'_>, medal: Medal, height: f32, theme: EstudyTheme) -> View<'_> {
    let state = props.state;
    let on = state.current() == medal;
    let below = state
        .log
        .earned
        .get(&medal)
        .map_or_else(|| state.count(medal), |day| day_month(*day));
    let body = column![
        view_medal(state.face(medal), medal_side(props), theme),
        strong(medal.label(), theme),
        quiet(below, theme),
    ]
    .spacing(2.0)
    .align_x(Alignment::Center);
    let body = container(body).center(Length::Fill);
    let body: View<'_> = if medal.prize().is_some() {
        stack![body, gift(medal, theme)].into()
    } else {
        body.into()
    };
    button(body)
        .on_press(AchievementsMessage::Select(medal))
        .padding(0.0)
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .style(move |_, status| {
            let style = theme.interactive_card_style(status);
            let still = matches!(status, button::Status::Active);
            button::Style {
                background: Some(theme.card.into()),
                border: if on || still {
                    ring(on, theme)
                } else {
                    style.border
                },
                ..style
            }
        })
        .into()
}

/// Selo de presente no canto: esta medalha rende um item.
fn gift<'a>(medal: Medal, theme: EstudyTheme) -> View<'a> {
    let color = color_of(medal.area());
    let seal = container(icon_svg(Icon::Gift, 13.0, color.solid(theme)))
        .center(Length::Fixed(GIFT))
        .style(move |_| filled(color.chip(theme), RADIUS_PILL));
    container(seal)
        .align_right(Length::Fill)
        .padding(SPACE_3)
        .into()
}

fn detail(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    let state = props.state;
    let medal = state.current();
    let status = match state.log.earned.get(&medal) {
        Some(day) => format!("Ganha em {}", day_month(*day)),
        None => match medal.needed() - state.done(medal) {
            1 => "Falta 1".to_string(),
            left => format!("Faltam {left}"),
        },
    };
    let side = if props.is_small() { 116.0 } else { 150.0 };
    let mut body = column![
        view_medal(state.face(medal), side, theme),
        Space::new().height(SPACE_2),
        shaped_text(
            medal.label(),
            theme.fs(FONT_SIZE_2XL),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        )
        .center(),
        quiet(medal.ask(), theme).center(),
        shaped_text(
            status,
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS,
            theme.text_primary,
        ),
    ]
    .spacing(SPACE_1)
    .width(Length::Fill)
    .align_x(Alignment::Center);
    if let Some(prize) = medal.prize() {
        body = body.push(Space::new().height(SPACE_2)).push(reward(
            props,
            prize,
            state.has(medal),
            theme,
        ));
    }
    sheet(body, theme).padding([SPACE_5, SPACE_4]).into()
}

/// O item que a medalha rende.
fn reward(
    props: AchievementsProps<'_>,
    prize: Prize,
    earned: bool,
    theme: EstudyTheme,
) -> View<'_> {
    let (verb, last): (_, View<'_>) = if earned {
        let see = action_button(
            "Ver nos itens",
            None,
            ActionKind::Secondary,
            AchievementsMessage::SetTab(AchievementsTab::Items),
            theme,
        );
        ("Você ganhou", see)
    } else {
        let place = match prize {
            Prize::Pet(_) => "para o pet",
            Prize::Garden(_) => "para o jardim",
        };
        ("Você ganha", quiet(place, theme).into())
    };
    let words = column![quiet(verb, theme), strong(prize.label(), theme), last].spacing(2.0);
    let art = container(prize_art(prize, props.look, 68.0, true)).center_x(Length::Fixed(84.0));
    container(row![art, words].spacing(SPACE_3).align_y(Alignment::Center))
        .padding([SPACE_2, SPACE_3])
        .width(Length::Fill)
        .style(move |_| filled(theme.surface_soft, RADIUS_PANEL))
        .into()
}

fn nearest(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    let state = props.state;
    let mut body = column![headed(
        Icon::Star,
        CategoryColor::Ochre,
        "Quase lá",
        "",
        theme
    )]
    .spacing(SPACE_1);
    let missing = state.missing();
    if missing.is_empty() {
        body = body.push(quiet("Você já ganhou todas.", theme));
    }
    for medal in missing.into_iter().take(NEAR) {
        let line = column![
            row![
                container(shaped_text(
                    medal.label(),
                    theme.fs(FONT_SIZE_BASE),
                    FONT_SANS,
                    theme.text_primary,
                ))
                .width(Length::Fill),
                quiet(state.count(medal), theme),
            ]
            .align_y(Alignment::Center),
            state.bar(medal, theme),
        ]
        .spacing(2.0);
        body = body.push(
            button(line)
                .on_press(AchievementsMessage::Select(medal))
                .padding(SPACE_1)
                .width(Length::Fill)
                .style(move |_, status| {
                    let style = theme.subtle_button_style(status);
                    button::Style {
                        border: iced::Border {
                            radius: RADIUS_CONTROL.into(),
                            ..style.border
                        },
                        ..style
                    }
                }),
        );
    }
    sheet(body, theme).into()
}
