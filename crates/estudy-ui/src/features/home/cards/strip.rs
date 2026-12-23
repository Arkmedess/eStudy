//! Faixa sob a paisagem: o convite da hora e o que importa nesta semana.

use estudy_domain::EntityId;
use estudy_ui_kit::widgets::{icon_svg, radio_check_circle, shaped_text, strikethrough_text};
use estudy_ui_kit::{
    ActionKind, EstudyTheme, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_SM, Icon, RADIUS_CARD,
    SPACE_1, SPACE_2, SPACE_4, action_button,
};
use iced::widget::{Space, button, container, row};
use iced::{Alignment, Element, Length};

use super::HomeDeskEvent;
use super::truncate_card_label;
use crate::features::projects::ProjectsMessage;
use crate::shared::cards::filled;

pub(in crate::features::home) const STRIP: f32 = 48.0;
/// Letras de uma prioridade antes das reticências.
const LETTERS: usize = 34;

/// O que a faixa mostra.
pub struct HomeStrip {
    /// Frase do convite e nome do botão.
    pub invite: Option<(&'static str, &'static str)>,
    /// Prioridades da semana: tarefa, título e se já foi feita.
    pub priorities: Vec<(EntityId, String, bool)>,
}

pub(in crate::features::home) fn view_strip<'a>(
    strip: &HomeStrip,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let strong = |text: &'static str| {
        shaped_text(
            text,
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        )
    };
    let mut line = row![].spacing(SPACE_4).align_y(Alignment::Center);
    if !strip.priorities.is_empty() {
        line = line.push(strong("Nesta semana"));
    }
    for (id, title, done) in &strip.priorities {
        let name = truncate_card_label(title, LETTERS);
        let size = theme.fs(FONT_SIZE_SM);
        let name: Element<'a, HomeDeskEvent> = if *done {
            strikethrough_text(name, size, FONT_SANS_MEDIUM, theme.text_muted)
        } else {
            shaped_text(name, size, FONT_SANS_MEDIUM, theme.text_primary).into()
        };
        let send = HomeDeskEvent::Projects;
        line = line.push(
            row![
                radio_check_circle(
                    *done,
                    theme.accent,
                    18.0,
                    send(ProjectsMessage::ToggleTaskDone(*id)),
                    theme
                ),
                button(name)
                    .on_press(send(ProjectsMessage::OpenEditTaskModal(*id)))
                    .padding([SPACE_1, 0.0])
                    .style(move |_, status| theme.subtle_button_style(status)),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    line = line.push(Space::new().width(Length::Fill));
    if let Some((phrase, action)) = strip.invite {
        line = line.push(
            row![
                icon_svg(Icon::Moon, 15.0, theme.accent),
                strong(phrase),
                action_button(
                    action,
                    None,
                    ActionKind::Primary,
                    HomeDeskEvent::AnswerInvite(true),
                    theme
                ),
                action_button(
                    "Hoje não",
                    None,
                    ActionKind::Quiet,
                    HomeDeskEvent::AnswerInvite(false),
                    theme
                ),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    container(line)
        .padding([0.0, SPACE_4])
        .width(Length::Fill)
        .center_y(Length::Fixed(STRIP))
        .style(move |_| filled(theme.card, RADIUS_CARD))
        .into()
}
