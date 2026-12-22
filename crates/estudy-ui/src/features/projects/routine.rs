//! `Minha rotina`: cadastro dos horários fixos que entram no cálculo do tempo livre.

use chrono::{DateTime, Datelike, Days, NaiveTime, Utc};
use estudy_domain::{CalendarEvent, ROUTINE_TAG, RoutineKind, routine_events};
use estudy_ui_kit::widgets::{hairline_divider, icon_svg, modal_surface, shaped_text};
use estudy_ui_kit::{
    EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_LG,
    FONT_SIZE_SM, FONT_SIZE_XS, INSET_CHIP, Icon, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{button, column, container, row, text_input};
use iced::{Alignment, Element, Length};

use super::state::{ProjectsMessage, ProjectsState};

const WEEKDAY_INITIALS: [&str; 7] = ["S", "T", "Q", "Q", "S", "S", "D"];

/// Formulário de um novo horário fixo.
#[derive(Debug, Clone)]
pub struct RoutineDraft {
    title: String,
    kind: RoutineKind,
    weekdays: [bool; 7],
    start: String,
    end: String,
    notice: Option<&'static str>,
}

impl Default for RoutineDraft {
    fn default() -> Self {
        Self {
            title: String::new(),
            kind: RoutineKind::College,
            weekdays: [false; 7],
            start: "08:00".to_string(),
            end: "12:00".to_string(),
            notice: None,
        }
    }
}

/// Ações do painel `Minha rotina`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoutineMessage {
    /// Abre o painel.
    Open,
    /// Fecha o painel.
    Close,
    /// Nome do horário.
    Title(String),
    /// Faculdade, trabalho ou estudo.
    Kind(RoutineKind),
    /// Marca ou desmarca um dia (`0` = segunda).
    ToggleDay(usize),
    /// Hora de início.
    Start(String),
    /// Hora de fim.
    End(String),
    /// Grava o formulário na Agenda (tratado pelo app).
    Save,
    /// Remove da Agenda os horários com este nome (tratado pelo app).
    Remove(String),
}

impl ProjectsState {
    /// Aplica as ações que só mexem no formulário.
    pub(super) fn update_routine(&mut self, message: RoutineMessage) {
        match message {
            RoutineMessage::Open => self.routine_draft = Some(RoutineDraft::default()),
            RoutineMessage::Close => self.routine_draft = None,
            message => {
                if let Some(draft) = &mut self.routine_draft {
                    draft.apply(message);
                }
            }
        }
    }

    /// Valida o formulário e devolve os eventos semanais a gravar.
    pub fn take_routine_events(&mut self, now: DateTime<Utc>) -> Option<Vec<CalendarEvent>> {
        let draft = self.routine_draft.as_mut()?;
        let (Some(start), Some(end)) = (parse_time(&draft.start), parse_time(&draft.end)) else {
            draft.notice = Some("Use horários como 08:00 ou 13h30.");
            return None;
        };
        if end <= start {
            draft.notice = Some("O fim precisa ser depois do início.");
            return None;
        }
        if !draft.weekdays.contains(&true) {
            draft.notice = Some("Marque ao menos um dia da semana.");
            return None;
        }
        let today = now.date_naive();
        let monday =
            today.checked_sub_days(Days::new(today.weekday().num_days_from_monday().into()))?;
        let title = match draft.title.trim() {
            "" => draft.kind.label(),
            title => title,
        };
        let events = routine_events(draft.kind, title, draft.weekdays, (start, end), monday, now);
        *draft = RoutineDraft::default();
        Some(events)
    }
}

impl RoutineDraft {
    fn apply(&mut self, message: RoutineMessage) {
        self.notice = None;
        match message {
            RoutineMessage::Title(title) => self.title = title,
            RoutineMessage::Kind(kind) => self.kind = kind,
            RoutineMessage::ToggleDay(day) => {
                if let Some(selected) = self.weekdays.get_mut(day) {
                    *selected = !*selected;
                }
            }
            RoutineMessage::Start(start) => self.start = start,
            RoutineMessage::End(end) => self.end = end,
            RoutineMessage::Open
            | RoutineMessage::Close
            | RoutineMessage::Save
            | RoutineMessage::Remove(_) => {}
        }
    }
}

/// Aceita `8`, `8:30`, `08h` e `13h30`.
fn parse_time(raw: &str) -> Option<NaiveTime> {
    let clean = raw.trim().replace(['h', 'H'], ":");
    let (hour, minute) = clean.split_once(':').unwrap_or((&clean, ""));
    let minute = if minute.is_empty() { "0" } else { minute };
    NaiveTime::from_hms_opt(hour.parse().ok()?, minute.parse().ok()?, 0)
}

/// Horário já cadastrado, com os dias em que se repete.
struct Entry<'a> {
    title: &'a str,
    hours: String,
    weekdays: [bool; 7],
}

fn entries(events: &[CalendarEvent]) -> Vec<Entry<'_>> {
    let mut list: Vec<Entry<'_>> = Vec::new();
    for event in events {
        if !event.tags.iter().any(|tag| tag == ROUTINE_TAG) {
            continue;
        }
        let hours = format!(
            "{} – {}",
            event.starts_at.format("%H:%M"),
            event.ends_at.format("%H:%M")
        );
        let day = event.starts_at.weekday().num_days_from_monday() as usize;
        let known = list
            .iter()
            .position(|entry| entry.title == event.title && entry.hours == hours);
        let index = known.unwrap_or_else(|| {
            list.push(Entry {
                title: &event.title,
                hours,
                weekdays: [false; 7],
            });
            list.len() - 1
        });
        list[index].weekdays[day] = true;
    }
    list
}

/// Painel sobreposto com os horários fixos e o formulário.
pub(super) fn view_routine_modal<'a, Message: Clone + 'a>(
    draft: &'a RoutineDraft,
    events: &'a [CalendarEvent],
    theme: EstudyTheme,
    map_msg: impl Fn(ProjectsMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let send = move |message| map_msg(ProjectsMessage::Routine(message));
    let close = send(RoutineMessage::Close);

    let header = row![
        shaped_text(
            "Minha rotina",
            theme.fs(FONT_SIZE_LG),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
        container(
            button(icon_svg(Icon::X, 16.0, theme.text_muted))
                .on_press(close.clone())
                .padding(SPACE_1)
                .style(move |_, status| theme.subtle_button_style(status))
        )
        .align_x(Alignment::End)
        .width(Length::Fill),
    ]
    .align_y(Alignment::Center);

    let mut list = column![].spacing(SPACE_1);
    for entry in entries(events) {
        list = list.push(view_entry(&entry, theme, &send));
    }

    let body = column![
        header,
        list,
        hairline_divider(theme),
        view_form(draft, theme, send),
        shaped_text(
            "O tempo livre é contado das 07:00 às 23:00.",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ),
    ]
    .spacing(SPACE_3);

    modal_surface(body, 520.0, close, theme)
}

fn view_entry<'a, Message: Clone + 'a>(
    entry: &Entry<'a>,
    theme: EstudyTheme,
    send: &impl Fn(RoutineMessage) -> Message,
) -> Element<'a, Message> {
    let days: String = entry
        .weekdays
        .iter()
        .zip(["seg", "ter", "qua", "qui", "sex", "sáb", "dom"])
        .filter_map(|(on, name)| on.then_some(name))
        .collect::<Vec<_>>()
        .join(", ");
    row![
        column![
            shaped_text(
                entry.title,
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_SEMIBOLD,
                theme.text_primary
            ),
            shaped_text(
                format!("{days} · {}", entry.hours),
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted
            ),
        ]
        .width(Length::Fill),
        button(icon_svg(Icon::Trash2, 14.0, theme.text_muted))
            .on_press(send(RoutineMessage::Remove(entry.title.to_string())))
            .padding(SPACE_1)
            .style(move |_, status| theme.subtle_button_style(status)),
    ]
    .align_y(Alignment::Center)
    .into()
}

fn view_form<'a, Message: Clone + 'a>(
    draft: &'a RoutineDraft,
    theme: EstudyTheme,
    send: impl Fn(RoutineMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let choice = |label: &'static str, active: bool, message: Message| {
        button(shaped_text(
            label,
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_MEDIUM,
            if active {
                theme.on_accent
            } else {
                theme.text_primary
            },
        ))
        .on_press(message)
        .padding(INSET_CHIP)
        .style(move |_, status| theme.pill_button_style(active, status))
    };
    let field = |hint: &'static str, value: &'a str, wrap: fn(String) -> RoutineMessage| {
        let send = send.clone();
        text_input(hint, value)
            .on_input(move |typed| send(wrap(typed)))
            .padding(INSET_CHIP)
            .size(theme.fs(FONT_SIZE_BASE))
            .style(move |_, status| theme.soft_input_style(status))
    };

    let mut kinds = row![].spacing(SPACE_1);
    for kind in RoutineKind::ALL {
        kinds = kinds.push(choice(
            kind.label(),
            draft.kind == kind,
            send(RoutineMessage::Kind(kind)),
        ));
    }
    let mut days = row![].spacing(SPACE_1);
    for (day, initial) in WEEKDAY_INITIALS.into_iter().enumerate() {
        days = days.push(choice(
            initial,
            draft.weekdays[day],
            send(RoutineMessage::ToggleDay(day)),
        ));
    }

    let mut form = column![
        kinds,
        field("Nome (opcional)", &draft.title, RoutineMessage::Title),
        days,
        row![
            field("Início", &draft.start, RoutineMessage::Start).width(Length::Fixed(110.0)),
            field("Fim", &draft.end, RoutineMessage::End).width(Length::Fixed(110.0)),
            container(choice(
                "Adicionar horário",
                true,
                send(RoutineMessage::Save)
            ))
            .align_x(Alignment::End)
            .width(Length::Fill),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    ]
    .spacing(SPACE_2);
    if let Some(notice) = draft.notice {
        form = form.push(shaped_text(
            notice,
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_MEDIUM,
            theme.accent,
        ));
    }
    form.into()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn saving_the_form_creates_one_weekly_event_per_day() {
        let now = "2026-12-22T15:00:00Z".parse().unwrap();
        let mut state = ProjectsState::sample("2026-12-22".parse().unwrap(), now);
        state.update_routine(RoutineMessage::Open);
        assert!(state.take_routine_events(now).is_none());

        state.update_routine(RoutineMessage::ToggleDay(0));
        state.update_routine(RoutineMessage::ToggleDay(2));
        state.update_routine(RoutineMessage::Start("13h30".into()));
        state.update_routine(RoutineMessage::End("17".into()));
        let events = state.take_routine_events(now).unwrap();

        let starts: Vec<String> = events
            .iter()
            .map(|event| event.starts_at.format("%d %H:%M").to_string())
            .collect();
        assert_eq!(starts, ["21 13:30", "23 13:30"]);
        assert_eq!(events[0].title, "Faculdade");
    }
}
