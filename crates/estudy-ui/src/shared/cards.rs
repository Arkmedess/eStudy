//! Peças de cartão usadas por mais de um módulo.

use estudy_domain::Rarity;
use estudy_ui_kit::widgets::{icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE,
    FONT_SIZE_MD, FONT_SIZE_XS, INSET_CHIP, Icon, RADIUS_CARD, RADIUS_PILL, SPACE_1, SPACE_2,
    SPACE_3,
};
use iced::widget::{Space, button, container, row, toggler};
use iced::{Alignment, Border, Color, Element, Length};

use super::hover::icon_tile;

/// Título de cartão no padrão da Início: ícone na cor do assunto, nome e contador.
pub(crate) fn tile_heading<'a, Message: 'a>(
    icon: Icon,
    category: CategoryColor,
    title: &'a str,
    count: Option<usize>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let emblem = icon_tile(icon, category, 30.0, theme);
    let mut line = row![
        emblem,
        container(shaped_text(
            title,
            theme.heading_size(FONT_SIZE_MD),
            theme.heading_font(),
            theme.text_primary,
        ))
        .width(Length::Fill),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    if let Some(count) = count {
        line = line.push(badge(
            count.to_string(),
            theme.text_muted,
            theme.surface_soft,
            theme,
        ));
    }
    line.into()
}

/// Cor da raridade; os comuns não têm.
pub(crate) const fn rarity_ink(rarity: Rarity, theme: EstudyTheme) -> Option<Color> {
    match rarity {
        Rarity::Common => None,
        Rarity::Rare => Some(CategoryColor::Slate.solid(theme)),
        Rarity::Legendary => Some(CategoryColor::Ochre.solid(theme)),
    }
}

/// Título de uma prateleira de raridade: estrelas, nome e quantas já são da pessoa.
pub(crate) fn rarity_heading<'a, Message: 'a>(
    rarity: Rarity,
    (mine, all): (usize, usize),
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let ink = rarity_ink(rarity, theme).unwrap_or(theme.text_muted);
    let mut stars = row![].spacing(1.0).align_y(Alignment::Center);
    for _ in 0..=Rarity::ALL.iter().position(|r| *r == rarity).unwrap_or(0) {
        stars = stars.push(icon_svg(Icon::StarFilled, 12.0, ink));
    }
    let line = container(Space::new().width(Length::Fill).height(1.0))
        .style(move |_| filled(Color { a: 0.25, ..ink }, 0.0));
    row![
        stars,
        shaped_text(
            rarity.plural(),
            theme.heading_size(FONT_SIZE_MD),
            theme.heading_font(),
            theme.text_primary,
        ),
        line,
        shaped_text(
            format!("{mine} de {all}"),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center)
    .into()
}

/// Etiqueta curta e arredondada.
pub(crate) fn badge<'a, Message: 'a>(
    content: String,
    ink: Color,
    paint: Color,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    container(shaped_text(
        content,
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_SEMIBOLD,
        ink,
    ))
    .padding([2.0, SPACE_2])
    .style(move |_| filled(paint, RADIUS_CARD))
    .into()
}

/// Fundo liso de canto arredondado.
pub(crate) fn filled(color: Color, radius: f32) -> container::Style {
    container::Style {
        background: Some(color.into()),
        border: Border {
            radius: radius.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// Chave liga/desliga.
pub(crate) fn switch<'a, Message: Clone + 'a>(
    on: bool,
    message: impl Fn(bool) -> Message + 'a,
    theme: EstudyTheme,
) -> Element<'a, Message> {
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
pub(crate) fn stepper<'a, Message: Clone + 'a>(
    value: String,
    message: fn(i8) -> Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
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
        .center_x(Length::Fixed(theme.fs(46.0))),
        round("+", 1),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center)
    .into()
}

/// Opção curta em pílula, cheia quando escolhida.
pub(crate) fn choice_pill<'a, Message: Clone + 'a>(
    name: &'static str,
    active: bool,
    on_press: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let ink = if active {
        theme.on_accent
    } else {
        theme.text_primary
    };
    button(shaped_text(
        name,
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_MEDIUM,
        ink,
    ))
    .on_press(on_press)
    .padding([SPACE_1 + 2.0, INSET_CHIP[0]])
    .style(move |_, status| theme.pill_button_style(active, status))
    .into()
}
