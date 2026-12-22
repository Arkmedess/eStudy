//! Janela de detalhes da Início: um compromisso ou uma janela livre para planejar.

use estudy_domain::CalendarEvent;
use estudy_ui_kit::widgets::{icon_svg, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_SANS, FONT_SERIF_MEDIUM, FONT_SIZE_BASE,
    FONT_SIZE_SM, FONT_SIZE_XL, FONT_SIZE_XS, Icon, RADIUS_CARD, RADIUS_PILL, SPACE_2, SPACE_3,
    SPACE_4, action_button,
};
use iced::widget::{Space, button, column, container, mouse_area, opaque, row, stack, text_input};
use iced::{Alignment, Border, Color, Element, Length, Shadow, Vector};

use super::cards::{HomeDeskEvent, icon_tile};
use super::day_plan::period_of;
use super::state::HomeMessage;
use super::view::HomeViewProps;
use crate::features::calendar::CalendarMessage;

/// Sugestões de um toque para preencher uma janela livre.
const IDEAS: [&str; 4] = ["Revisão", "Leitura", "Exercício", "Pausa"];
/// Duração padrão de um compromisso criado pela janela.
const BLOCK_MINUTES: u16 = 60;
const WIDTH: f32 = 420.0;

/// Conteúdo aberto na janela de detalhes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HomePopup {
    /// Compromisso de hoje.
    Event {
        /// Título do compromisso.
        title: String,
        /// Minuto de início.
        start: u16,
        /// Minuto de término.
        end: u16,
    },
    /// Janela livre a planejar.
    Free {
        /// Período do dia.
        period: &'static str,
        /// Minuto de início.
        start: u16,
        /// Minuto de término.
        end: u16,
        /// Texto digitado.
        draft: String,
    },
}

/// Minuto do dia como `HH:MM`.
pub(crate) fn clock(minute: u16) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

/// Duração como `45 min`, `2 h` ou `1 h 30`.
pub(crate) fn span_label(start: u16, end: u16) -> String {
    let minutes = end.saturating_sub(start);
    match (minutes / 60, minutes % 60) {
        (0, rest) => format!("{rest} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, rest) => format!("{hours} h {rest:02}"),
    }
}

/// Janela sobre a tela inteira escurecida; fecha no `×`, no `Esc` ou clicando fora.
pub(crate) fn view_popup<'a>(
    popup: &'a HomePopup,
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let (head, body) = match popup {
        HomePopup::Event { title, start, end } => view_event(props, title, (*start, *end), theme),
        HomePopup::Free {
            period,
            start,
            end,
            draft,
        } => view_free(props, period, (*start, *end), draft, theme),
    };
    let card = container(column![head, container(body).padding(SPACE_4)])
        .width(Length::Fixed(WIDTH))
        .style(move |_| container::Style {
            background: Some(theme.card.into()),
            border: Border {
                color: theme.border_subtle,
                width: 1.0,
                radius: RADIUS_CARD.into(),
            },
            shadow: Shadow {
                color: theme.scrim(0.35),
                offset: Vector::new(0.0, 18.0),
                blur_radius: 48.0,
            },
            ..container::Style::default()
        });
    let scrim = mouse_area(
        container(Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(theme.scrim(0.45).into()),
                ..container::Style::default()
            }),
    )
    .on_press(HomeDeskEvent::Home(HomeMessage::ClosePopup));
    opaque(stack![
        scrim,
        container(opaque(card))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    ])
}

/// Faixa tingida com ícone, título e o `×`.
fn header(
    icon: Icon,
    category: CategoryColor,
    title: &str,
    subtitle: String,
    theme: EstudyTheme,
) -> Element<'_, HomeDeskEvent> {
    let close = button(icon_svg(Icon::X, 15.0, theme.text_primary))
        .on_press(HomeDeskEvent::Home(HomeMessage::ClosePopup))
        .padding(SPACE_2)
        .style(move |_, status| {
            let mut style = theme.subtle_button_style(status);
            style.border.radius = RADIUS_PILL.into();
            style
        });
    let line = row![
        icon_tile(icon, category, 40.0, theme),
        column![
            shaped_text(
                title,
                theme.fs(FONT_SIZE_XL),
                FONT_SERIF_MEDIUM,
                theme.text_primary,
            ),
            shaped_text(
                subtitle,
                theme.fs(FONT_SIZE_SM),
                FONT_SANS,
                theme.text_muted
            ),
        ]
        .width(Length::Fill),
        close,
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center);
    container(line)
        .padding(SPACE_4)
        .style(move |_| container::Style {
            background: Some(
                Color {
                    a: 0.55,
                    ..category.chip(theme)
                }
                .into(),
            ),
            border: Border {
                radius: iced::border::top(RADIUS_CARD),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

fn view_event<'a>(
    props: &HomeViewProps<'a>,
    title: &'a str,
    (start, end): (u16, u16),
    theme: EstudyTheme,
) -> (Element<'a, HomeDeskEvent>, Element<'a, HomeDeskEvent>) {
    let event: Option<&CalendarEvent> = props.calendar.events.iter().find(|ev| ev.title == title);
    let when = format!(
        "Hoje, {} às {} · {}",
        clock(start),
        clock(end),
        span_label(start, end)
    );
    let head = header(Icon::Calendar, CategoryColor::Slate, title, when, theme);
    let mut body = column![].spacing(SPACE_3);
    let note = |content: String| {
        shaped_text(
            content,
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS,
            theme.text_primary,
        )
    };
    let mut actions = row![Space::new().width(Length::Fill)];
    if let Some(event) = event {
        if !event.description.is_empty() {
            body = body.push(note(event.description.clone()));
        }
        if !event.tags.is_empty() {
            body = body.push(shaped_text(
                format!("#{}", event.tags.join("  #")),
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted,
            ));
        }
        actions = actions.push(action_button(
            "Editar",
            None,
            ActionKind::Primary,
            HomeDeskEvent::Calendar(CalendarMessage::EditEvent(event.id)),
            theme,
        ));
    }
    (head, body.push(actions).into())
}

fn view_free<'a>(
    props: &HomeViewProps<'a>,
    period: &'a str,
    (start, end): (u16, u16),
    draft: &'a str,
    theme: EstudyTheme,
) -> (Element<'a, HomeDeskEvent>, Element<'a, HomeDeskEvent>) {
    let until = end.min(start.saturating_add(BLOCK_MINUTES));
    let date = props.now_utc.date_naive();
    let add = move |title: String| {
        HomeDeskEvent::Calendar(CalendarMessage::AddEventAt {
            title,
            date,
            start_minute: start,
            end_minute: until,
        })
    };
    let subtitle = format!("Livre das {} às {}", clock(start), clock(end));
    let edited = move |value: String| {
        HomeDeskEvent::Home(HomeMessage::OpenPopup(HomePopup::Free {
            period: period_of(start),
            start,
            end,
            draft: value,
        }))
    };
    let mut input = text_input("O que você quer fazer?", draft)
        .on_input(edited)
        .padding(SPACE_3)
        .size(theme.fs(FONT_SIZE_BASE))
        .style(move |_, status| theme.soft_input_style(status));
    if !draft.trim().is_empty() {
        input = input.on_submit(add(draft.to_string()));
    }
    let mut ideas = row![].spacing(SPACE_2);
    for idea in IDEAS {
        ideas = ideas.push(action_button(
            idea,
            None,
            ActionKind::Secondary,
            add(idea.to_string()),
            theme,
        ));
    }
    let body = column![
        input,
        ideas.wrap(),
        row![
            icon_svg(Icon::Timer, 14.0, theme.text_muted),
            shaped_text(
                format!("Entra na Agenda das {} às {}", clock(start), clock(until)),
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted,
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    ]
    .spacing(SPACE_3);
    let head = header(Icon::Sprout, CategoryColor::Sage, period, subtitle, theme);
    (head, body.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_read_like_a_clock_and_a_duration() {
        assert_eq!(clock(16 * 60 + 5), "16:05");
        assert_eq!(span_label(600, 645), "45 min");
        assert_eq!(span_label(600, 720), "2 h");
        assert_eq!(span_label(990, 1080), "1 h 30");
    }
}
