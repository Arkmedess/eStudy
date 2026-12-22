//! Escolha da duração antes de o foco começar, igual para tarefas e matérias.

use estudy_domain::PomodoroPreset;
use estudy_ui_kit::widgets::{icon_svg, modal_surface, shaped_text};
use estudy_ui_kit::{
    EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_SM,
    FONT_SIZE_XS, INSET_CARD, Icon, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{button, column, container, row};
use iced::{Alignment, Element, Length};

const CHOICES: [(PomodoroPreset, &str, &str); 3] = [
    (PomodoroPreset::Sprint15_3, "15 min", "pausa de 3"),
    (PomodoroPreset::Classic25_5, "25 min", "pausa de 5"),
    (PomodoroPreset::Deep50_10, "50 min", "pausa de 10"),
];

/// Textos da janela.
pub struct ChooserText<'a> {
    /// Linha pequena no topo.
    pub eyebrow: &'static str,
    /// Nome do que receberá o foco.
    pub title: &'a str,
    /// Já existe um cronômetro aberto.
    pub replaces: bool,
}

/// Janela com as três durações.
pub fn view_focus_chooser<'a, Message: Clone + 'a>(
    content: &ChooserText<'a>,
    on_choose: impl Fn(PomodoroPreset) -> Message,
    on_cancel: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let close = button(icon_svg(Icon::X, 14.0, theme.text_muted))
        .on_press(on_cancel.clone())
        .padding(SPACE_1)
        .style(move |_, status| theme.subtle_button_style(status));
    let header = row![
        container(shaped_text(
            content.eyebrow,
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            theme.text_muted,
        ))
        .width(Length::Fill),
        close,
    ]
    .align_y(Alignment::Center);

    let mut choices = row![].spacing(SPACE_2);
    for (preset, minutes, rest) in CHOICES {
        let face = column![
            shaped_text(
                minutes,
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
            shaped_text(rest, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
        ]
        .width(Length::Fill)
        .align_x(Alignment::Center);
        choices = choices.push(
            button(face)
                .on_press(on_choose(preset))
                .padding(INSET_CARD)
                .width(Length::Fill)
                .style(move |_, status| theme.ghost_button_style(status)),
        );
    }

    let hint = if content.replaces {
        "Escolher a duração substitui o cronômetro atual."
    } else {
        "O cronômetro e o som começam ao escolher a duração."
    };
    modal_surface(
        column![
            header,
            shaped_text(
                content.title,
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
            choices,
            shaped_text(hint, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
        ]
        .spacing(SPACE_3),
        380.0,
        on_cancel,
        theme,
    )
}
