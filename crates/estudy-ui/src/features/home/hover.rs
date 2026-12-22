//! Cartão-resumo que aparece quando o ponteiro fica parado sobre um item.

use std::time::Duration;

use estudy_ui_kit::widgets::shaped_text;
use estudy_ui_kit::{
    EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_SM, FONT_SIZE_XS, SPACE_1, SPACE_3,
};
use iced::widget::{column, container, tooltip};
use iced::{Element, Length};

/// Espera antes de o resumo aparecer.
const DWELL: Duration = Duration::from_millis(650);
const WIDTH: f32 = 248.0;

/// Envolve `target` com um resumo de título e linhas (as vazias são ignoradas).
pub(super) fn hover_card<'a, Message: 'a>(
    target: impl Into<Element<'a, Message>>,
    title: String,
    lines: Vec<String>,
    position: tooltip::Position,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let mut body = column![shaped_text(
        title,
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_SEMIBOLD,
        theme.text_primary,
    )]
    .spacing(SPACE_1);
    for line in lines.into_iter().filter(|line| !line.is_empty()) {
        body = body.push(shaped_text(
            line,
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ));
    }
    let card = container(body)
        .padding(SPACE_3)
        .width(Length::Fixed(WIDTH))
        .style(move |_| theme.card_style());
    tooltip(target, card, position)
        .delay(DWELL)
        .gap(SPACE_1)
        .into()
}
