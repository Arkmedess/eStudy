//! Peças de cartão usadas por mais de um módulo.

use estudy_ui_kit::widgets::{icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_SEMIBOLD, FONT_SIZE_MD, FONT_SIZE_XS, Icon, RADIUS_CARD,
    RADIUS_CONTROL, SPACE_2,
};
use iced::widget::{container, row};
use iced::{Alignment, Border, Color, Element, Length};

/// Título de cartão no padrão da Início: ícone na cor do assunto, nome e contador.
pub(crate) fn tile_heading<'a, Message: 'a>(
    icon: Icon,
    category: CategoryColor,
    title: &'static str,
    count: Option<usize>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let emblem = container(icon_svg(icon, 17.0, category.solid(theme)))
        .center_x(Length::Fixed(30.0))
        .center_y(Length::Fixed(30.0))
        .style(move |_| filled(category.chip(theme), RADIUS_CONTROL));
    let mut line = row![
        emblem,
        container(shaped_text(
            title,
            theme.fs(FONT_SIZE_MD),
            FONT_SANS_SEMIBOLD,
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
