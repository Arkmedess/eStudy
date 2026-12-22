//! Confirmação antes de o foco começar: o play de uma tarefa só pergunta a duração.

use estudy_domain::{EntityId, PomodoroPreset};
use estudy_ui_kit::widgets::{icon_svg, modal_surface, shaped_text};
use estudy_ui_kit::{
    EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_SM,
    FONT_SIZE_XS, INSET_CARD, Icon, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{button, column, container, row};
use iced::{Alignment, Element, Length};

use super::state::{ProjectsMessage, ProjectsState};

const CHOICES: [(PomodoroPreset, &str, &str); 3] = [
    (PomodoroPreset::Sprint15_3, "15 min", "pausa de 3"),
    (PomodoroPreset::Classic25_5, "25 min", "pausa de 5"),
    (PomodoroPreset::Deep50_10, "50 min", "pausa de 10"),
];

/// Janela de escolha da duração; `replaces` avisa que já há um cronômetro aberto.
#[must_use]
pub fn view_focus_request<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    task_id: EntityId,
    replaces: bool,
    theme: EstudyTheme,
    map: impl Fn(ProjectsMessage) -> Message + 'a,
) -> Element<'a, Message> {
    let title = state
        .tasks
        .iter()
        .find(|task| task.id == task_id)
        .map_or("Tarefa", |task| task.title.as_str());

    let close = button(icon_svg(Icon::X, 14.0, theme.text_muted))
        .on_press(map(ProjectsMessage::CancelFocus))
        .padding(SPACE_1)
        .style(move |_, status| theme.subtle_button_style(status));
    let header = row![
        container(shaped_text(
            "Focar nesta tarefa",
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
                .on_press(map(ProjectsMessage::ConfirmFocus(preset)))
                .padding(INSET_CARD)
                .width(Length::Fill)
                .style(move |_, status| theme.ghost_button_style(status)),
        );
    }

    let hint = if replaces {
        "Escolher a duração substitui o cronômetro atual."
    } else {
        "O cronômetro e o som começam ao escolher a duração."
    };
    modal_surface(
        column![
            header,
            shaped_text(
                title,
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
            choices,
            shaped_text(hint, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
        ]
        .spacing(SPACE_3),
        380.0,
        map(ProjectsMessage::CancelFocus),
        theme,
    )
}
