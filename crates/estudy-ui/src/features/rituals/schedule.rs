//! Cartão com os horários dos rituais, na aba `Rotina`.

use estudy_ui_kit::widgets::{card, hairline_divider, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_SANS, FONT_SIZE_SM, FONT_SIZE_XS, INSET_BLOCK,
    Icon, SPACE_1, SPACE_3, action_button,
};
use iced::widget::{column, container, row};
use iced::{Alignment, Element, Length};

use super::state::{Invite, RitualMessage, Rituals};
use crate::shared::cards::{stepper, switch, tile_heading};
use crate::shared::short_clock;

const DAYS: [&str; 7] = [
    "segunda", "terça", "quarta", "quinta", "sexta", "sábado", "domingo",
];

/// Liga, desliga e muda a hora de cada ritual.
#[must_use]
pub fn view_schedule<'a>(rituals: &Rituals, theme: EstudyTheme) -> Element<'a, RitualMessage> {
    let quiet = |name: &str, message: RitualMessage| {
        action_button(name, None, ActionKind::Quiet, message, theme)
    };
    let line = |name: &'static str, on: bool, flip: fn(bool) -> RitualMessage| {
        row![
            container(shaped_text(
                name,
                theme.fs(FONT_SIZE_SM),
                FONT_SANS,
                theme.text_primary
            ))
            .width(Length::Fill),
            switch(on, flip, theme),
        ]
        .align_y(Alignment::Center)
    };

    let mut close = column![line(
        "Fechar o dia",
        rituals.close_on,
        RitualMessage::SetCloseDay
    )]
    .spacing(SPACE_1);
    if rituals.close_on {
        close = close.push(
            row![
                stepper(
                    short_clock(rituals.close_at),
                    RitualMessage::ShiftCloseDay,
                    theme
                ),
                container(quiet(
                    "Fechar agora",
                    RitualMessage::Accept(Invite::CloseDay)
                ))
                .width(Length::Fill)
                .align_x(Alignment::End),
            ]
            .align_y(Alignment::Center),
        );
    }
    let mut review = column![line(
        "Revisar a semana",
        rituals.review_on,
        RitualMessage::SetReview
    )]
    .spacing(SPACE_1);
    if rituals.review_on {
        review = review.push(
            row![
                stepper(
                    short_clock(rituals.review_at),
                    RitualMessage::ShiftReview,
                    theme
                ),
                container(quiet(
                    DAYS[usize::from(rituals.review_day.min(6))],
                    RitualMessage::NextReviewDay
                ))
                .width(Length::Fill)
                .align_x(Alignment::End),
            ]
            .align_y(Alignment::Center),
        );
    }
    let hint = shaped_text(
        "Aparecem no Início na hora marcada.",
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        theme.text_muted,
    );
    let body = column![
        tile_heading(Icon::Moon, CategoryColor::Slate, "Rituais", None, theme),
        close,
        hairline_divider(theme),
        review,
        hint,
    ]
    .spacing(SPACE_3);
    card(body, theme)
        .padding(INSET_BLOCK)
        .width(Length::Fill)
        .into()
}
