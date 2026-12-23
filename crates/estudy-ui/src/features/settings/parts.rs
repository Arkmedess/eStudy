//! Peças repetidas nas abas de Ajustes.

use estudy_ui_kit::widgets::{card, hairline_divider, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE,
    FONT_SIZE_SM, FONT_SIZE_XS, INSET_BLOCK, Icon, RADIUS_PANEL, RADIUS_PILL, SPACE_1, SPACE_2,
    SPACE_3, SPACE_4, SPACE_5, view_garnish,
};
use iced::widget::{Column, button, column, container, row, toggler};
use iced::{Alignment, Border, Element, Length, Shadow};

use super::state::SettingsMessage;
use crate::shared::cards::tile_heading;

type View<'a> = Element<'a, SettingsMessage>;

/// Cartão com título, ação opcional à direita e corpo.
pub(super) fn block<'a>(
    (icon, category, title): (Icon, CategoryColor, &'static str),
    action: Option<View<'a>>,
    body: impl Into<View<'a>>,
    theme: EstudyTheme,
) -> container::Container<'a, SettingsMessage> {
    let mut head = row![tile_heading(icon, category, title, None, theme)]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
    head = head.push(action.unwrap_or_else(|| view_garnish(theme)));
    card(column![head, body.into()].spacing(SPACE_3), theme)
        .padding([INSET_BLOCK, SPACE_5])
        .width(Length::Fill)
}

/// Linhas separadas por um fio.
pub(super) fn rows(items: Vec<View<'_>>, theme: EstudyTheme) -> Column<'_, SettingsMessage> {
    let mut list = column![].spacing(SPACE_2);
    for (index, item) in items.into_iter().enumerate() {
        if index > 0 {
            list = list.push(hairline_divider(theme));
        }
        list = list.push(item);
    }
    list
}

/// Nome da opção, explicação curta e o controle à direita.
pub(super) fn setting<'a>(
    title: impl Into<String>,
    hint: Option<String>,
    control: impl Into<View<'a>>,
    theme: EstudyTheme,
) -> View<'a> {
    let mut label = column![shaped_text(
        title.into(),
        theme.fs(FONT_SIZE_BASE),
        FONT_SANS_MEDIUM,
        theme.text_primary,
    )]
    .spacing(1.0)
    .width(Length::Fill);
    if let Some(hint) = hint {
        label = label.push(muted(hint, theme));
    }
    row![label, control.into()]
        .spacing(SPACE_3)
        .align_y(Alignment::Center)
        .into()
}

/// Texto de apoio.
pub(super) fn muted<'a>(content: impl Into<String>, theme: EstudyTheme) -> View<'a> {
    shaped_text(
        content.into(),
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        theme.text_muted,
    )
    .into()
}

/// Chave liga/desliga.
pub(super) fn switch<'a>(
    on: bool,
    message: impl Fn(bool) -> SettingsMessage + 'a,
    theme: EstudyTheme,
) -> View<'a> {
    toggler(on)
        .on_toggle(message)
        .size(theme.fs(22.0))
        .style(move |_, status| {
            let (on, hovered) = match status {
                toggler::Status::Active { is_toggled }
                | toggler::Status::Disabled { is_toggled } => (is_toggled, false),
                toggler::Status::Hovered { is_toggled } => (is_toggled, true),
            };
            let (track, knob) = if on {
                (theme.accent, theme.on_accent)
            } else {
                (theme.panel, theme.text_muted)
            };
            toggler::Style {
                background: track.into(),
                background_border_width: 1.0,
                background_border_color: if hovered {
                    theme.accent
                } else {
                    theme.border_subtle
                },
                foreground: knob.into(),
                foreground_border_width: 0.0,
                foreground_border_color: knob,
                text_color: None,
                border_radius: None,
                padding_ratio: 0.14,
            }
        })
        .into()
}

/// Menos, valor e mais.
pub(super) fn stepper<'a>(
    value: String,
    message: fn(i8) -> SettingsMessage,
    theme: EstudyTheme,
) -> View<'a> {
    let round = |sign: &'static str, step: i8| {
        button(
            container(shaped_text(
                sign,
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ))
            .center(Length::Fill),
        )
        .on_press(message(step))
        .padding(0.0)
        .width(Length::Fixed(28.0))
        .height(Length::Fixed(28.0))
        .style(move |_, status| button::Style {
            border: Border {
                radius: RADIUS_PILL.into(),
                ..Border::default()
            },
            background: Some(
                match status {
                    button::Status::Hovered | button::Status::Pressed => theme.panel,
                    _ => theme.surface_soft,
                }
                .into(),
            ),
            ..button::Style::default()
        })
    };
    row![
        round("−", -1),
        container(shaped_text(
            value,
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ))
        .center_x(Length::Fixed(44.0)),
        round("+", 1),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center)
    .into()
}

/// Botão secundário em pílula.
pub(super) fn pill<'a>(
    label: &'static str,
    strong: bool,
    message: SettingsMessage,
    theme: EstudyTheme,
) -> View<'a> {
    let ink = if strong {
        theme.on_accent
    } else {
        theme.text_primary
    };
    button(shaped_text(
        label,
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_MEDIUM,
        ink,
    ))
    .on_press(message)
    .padding([SPACE_2, SPACE_4])
    .style(move |_, status| theme.pill_button_style(strong, status))
    .into()
}

/// Opção em cartão: contorno no acento quando é a atual.
pub(super) fn option<'a>(
    content: impl Into<View<'a>>,
    active: bool,
    soft: bool,
    message: SettingsMessage,
    theme: EstudyTheme,
) -> View<'a> {
    button(content)
        .on_press(message)
        .padding(SPACE_2)
        .width(Length::Fill)
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(
                    match (soft, hovered) {
                        (true, _) => theme.surface_soft,
                        (false, true) => theme.card_hover,
                        (false, false) => theme.card,
                    }
                    .into(),
                ),
                text_color: theme.text_primary,
                border: Border {
                    color: if active || hovered {
                        theme.accent
                    } else {
                        theme.border_subtle
                    },
                    width: if active { 2.0 } else { 1.0 },
                    radius: RADIUS_PANEL.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        })
        .into()
}
