//! Faixa sob a paisagem: o convite da hora e o que importa nesta semana.

use estudy_domain::EntityId;
use estudy_ui_kit::widgets::{radio_check_circle, shaped_text, strikethrough_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SIZE_SM, Icon, RADIUS_CARD, SPACE_1, SPACE_2, SPACE_4, action_button,
};
use iced::widget::{Space, button, container, row};
use iced::{Alignment, Element, Length};

use super::{HomeDeskEvent, icon_tile, truncate_card_label};
use crate::features::projects::ProjectsMessage;
use crate::shared::cards::filled;

pub(in crate::features::home) const STRIP: f32 = 48.0;
/// Letras de uma prioridade antes das reticências.
const LETTERS: usize = 34;

/// Convite para um ritual.
pub struct StripInvite {
    /// Frase do convite.
    pub phrase: &'static str,
    /// O que está em aberto; vazio não aparece.
    pub detail: String,
    /// Nome do botão.
    pub action: &'static str,
}

/// O que a faixa mostra.
pub struct HomeStrip {
    /// Convite da hora.
    pub invite: Option<StripInvite>,
    /// Resumo do dia que já foi fechado.
    pub closed: Option<String>,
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
    let alone = strip.priorities.is_empty();
    let news = strip.invite.as_ref().map_or_else(
        || {
            let closed = strip.closed.as_deref()?;
            Some(("Dia fechado", closed))
        },
        |invite| Some((invite.phrase, invite.detail.as_str())),
    );
    if let (true, Some((phrase, detail))) = (alone, news) {
        line = line.push(news_line(phrase, detail, theme));
    }
    line = line.push(Space::new().width(Length::Fill));
    if let (false, Some((phrase, _))) = (alone, news) {
        line = line.push(news_line(phrase, "", theme));
    }
    if let Some(invite) = &strip.invite {
        line = line.push(
            row![
                action_button(
                    "Hoje não",
                    None,
                    ActionKind::Quiet,
                    HomeDeskEvent::AnswerInvite(false),
                    theme
                ),
                action_button(
                    invite.action,
                    None,
                    ActionKind::Primary,
                    HomeDeskEvent::AnswerInvite(true),
                    theme
                ),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    } else if strip.closed.is_some() {
        line = line.push(action_button(
            "Ver a página do dia",
            None,
            ActionKind::Quiet,
            HomeDeskEvent::SeeDay,
            theme,
        ));
    }
    container(line)
        .padding([0.0, SPACE_4])
        .width(Length::Fill)
        .center_y(Length::Fixed(STRIP))
        .style(move |_| filled(theme.card, RADIUS_CARD))
        .into()
}

/// Lua, frase e o que está em aberto.
fn news_line<'a>(
    phrase: &'static str,
    detail: &str,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let phrase = shaped_text(
        phrase,
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_SEMIBOLD,
        theme.text_primary,
    );
    let mut line = row![
        icon_tile(Icon::Moon, CategoryColor::Lavender, 28.0, theme),
        phrase
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    if !detail.is_empty() {
        line = line.push(shaped_text(
            detail.to_string(),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            theme.text_muted,
        ));
    }
    line.into()
}
