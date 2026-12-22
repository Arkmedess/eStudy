//! Confirmação antes de o foco começar: o play de uma tarefa só pergunta a duração.

use estudy_domain::EntityId;
use estudy_ui_kit::EstudyTheme;
use iced::Element;

use super::state::{ProjectsMessage, ProjectsState};
use crate::shared::focus_chooser::{ChooserText, view_focus_chooser};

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
    view_focus_chooser(
        &ChooserText {
            eyebrow: "Focar nesta tarefa",
            title,
            replaces,
        },
        |preset| map(ProjectsMessage::ConfirmFocus(preset)),
        map(ProjectsMessage::CancelFocus),
        theme,
    )
}
