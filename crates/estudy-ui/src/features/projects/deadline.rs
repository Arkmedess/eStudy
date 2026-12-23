//! Prazo das tarefas em palavras, e a escolha do dia de fazer e do prazo.

use chrono::{Datelike, Duration, NaiveDate};
use estudy_domain::{CalendarEvent, DAY_WINDOW_START, Task, TaskStatus, TaskTurn, busy_blocks};
use estudy_ui_kit::widgets::icon_svg;
use estudy_ui_kit::{
    EstudyTheme, FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_CONTROL, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{Column, Row, button, column, container, row};
use iced::{Alignment, Element, Length};

use super::modals::choice_chip;
use super::state::{ProjectsMessage, TaskModalState};
use super::week::{hours, label, strong, total_free};
use crate::shared::cards::filled;
use crate::shared::{month_name_pt, weekday_full_pt};

/// Até quantos dias antes o prazo aparece em destaque.
const CLOSE: i64 = 2;

/// `hoje`, `amanhã`, `sex 25` na semana seguinte e `8 jan` mais longe.
pub(crate) fn short_day(day: NaiveDate, today: NaiveDate) -> String {
    match (day - today).num_days() {
        0 => "hoje".to_string(),
        1 => "amanhã".to_string(),
        2..=7 => {
            let name = weekday_full_pt(day.weekday()).to_lowercase();
            let name: String = name.chars().take(3).collect();
            format!("{name} {}", day.day())
        }
        _ => {
            let month: String = month_name_pt(day.month()).chars().take(3).collect();
            format!("{} {month}", day.day())
        }
    }
}

/// Prazo de uma tarefa aberta e se ele está em cima.
pub(crate) fn deadline_label(task: &Task, today: NaiveDate) -> Option<(String, bool)> {
    let day = task
        .deadline()
        .filter(|_| task.status != TaskStatus::Done)?;
    let name = short_day(day, today);
    let text = if day < today {
        format!("venceu {name}")
    } else {
        format!("prazo {name}")
    };
    // Sem dia de fazer, ou marcada para depois da entrega, também pede atenção.
    let unplanned = task.planned_day().is_none_or(|planned| planned > day);
    Some((text, unplanned || (day - today).num_days() <= CLOSE))
}

/// O que a escolha dos dois dias significa: tempo livre e folga até a entrega.
fn slack(modal: &TaskModalState, events: &[CalendarEvent], today: NaiveDate) -> String {
    let planned = modal.has_date.then_some(modal.date);
    let Some(day) = planned else {
        return match modal.deadline {
            Some(_) => "Sem dia para fazer: ela fica em Sem dia, com o prazo à vista.",
            None => "Sem dia e sem prazo: ela espera em Sem dia.",
        }
        .to_string();
    };
    let free = hours(total_free(&busy_blocks(events, day), DAY_WINDOW_START));
    let room = format!(
        "{} tem {free} fora da rotina.",
        capitalized(&short_day(day, today))
    );
    let Some(deadline) = modal.deadline else {
        return room;
    };
    match (deadline - day).num_days() {
        ..0 => format!("{room} Esse dia já passou do prazo."),
        0 => format!("{room} É o próprio dia da entrega."),
        1 => format!("{room} Sobra 1 dia de folga antes do prazo."),
        days => format!("{room} Sobram {days} dias de folga antes do prazo."),
    }
}

fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// Os dois dias da tarefa lado a lado e o que eles dizem juntos.
pub(super) fn view_modal_days<'a, Message: Clone + 'a>(
    modal: &TaskModalState,
    events: &[CalendarEvent],
    today: NaiveDate,
    theme: EstudyTheme,
    map_msg: &(impl Fn(ProjectsMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let planned = modal.has_date.then_some(modal.date);
    let picker = |chosen: Option<NaiveDate>, set: fn(NaiveDate) -> ProjectsMessage| {
        let mut chips = Vec::new();
        for ahead in 0..3 {
            let day = today + Duration::days(ahead);
            chips.push(choice_chip(
                capitalized(&short_day(day, today)),
                chosen == Some(day),
                map_msg(set(day)),
                theme,
            ));
        }
        let base = chosen.unwrap_or(today);
        let step = |icon, days| {
            button(icon_svg(icon, 14.0, theme.text_muted))
                .on_press(map_msg(set(base + Duration::days(days))))
                .padding(SPACE_1)
                .style(move |_, status| theme.subtle_button_style(status))
        };
        let shown = chosen.map_or_else(
            || "Escolher".to_string(),
            |day| format!("{:02}/{:02}", day.day(), day.month()),
        );
        let stepper = row![
            step(Icon::ChevronLeft, -1),
            strong(shown, theme.fs(FONT_SIZE_XS), theme.text_primary),
            step(Icon::ChevronRight, 1),
        ]
        .align_y(Alignment::Center);
        chips.push(stepper.into());
        chips
    };

    let mut plan = picker(planned, ProjectsMessage::ModalSetDate);
    plan.push(choice_chip(
        "Sem dia",
        planned.is_none(),
        map_msg(ProjectsMessage::ModalClearDate),
        theme,
    ));
    let mut due = vec![choice_chip(
        "Sem prazo",
        modal.deadline.is_none(),
        map_msg(ProjectsMessage::ModalSetDeadline(None)),
        theme,
    )];
    due.extend(picker(modal.deadline, |day| {
        ProjectsMessage::ModalSetDeadline(Some(day))
    }));

    let mut plan = panel(
        "Dia de fazer",
        "Quando ela aparece na sua semana",
        plan,
        theme,
    );
    if planned.is_some() {
        let turns = TaskTurn::ALL.into_iter().map(|turn| {
            choice_chip(
                turn.label(),
                modal.turn == turn,
                map_msg(ProjectsMessage::ModalSetTurn(turn)),
                theme,
            )
        });
        plan = plan.push(
            Row::with_children(turns)
                .spacing(SPACE_1)
                .wrap()
                .vertical_spacing(SPACE_1),
        );
    }
    let due = panel("Prazo", "Quando precisa estar entregue", due, theme);
    let soft = move |content: Column<'a, Message>| {
        container(content)
            .padding(SPACE_3)
            .width(Length::Fill)
            .style(move |_| filled(theme.surface_soft, RADIUS_CONTROL))
    };
    column![
        row![soft(plan), soft(due)].spacing(SPACE_2),
        label(
            slack(modal, events, today),
            theme.fs(FONT_SIZE_SM),
            theme.text_muted
        ),
    ]
    .spacing(SPACE_2)
    .into()
}

fn panel<'a, Message: 'a>(
    title: &'static str,
    detail: &'static str,
    chips: Vec<Element<'a, Message>>,
    theme: EstudyTheme,
) -> Column<'a, Message> {
    column![
        strong(title, theme.fs(FONT_SIZE_SM), theme.text_primary),
        label(detail, theme.fs(FONT_SIZE_XS), theme.text_muted),
        Row::with_children(chips)
            .spacing(SPACE_1)
            .align_y(Alignment::Center)
            .wrap()
            .vertical_spacing(SPACE_1),
    ]
    .spacing(SPACE_1)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn days_are_named_by_how_far_they_are() {
        let day = |month, day| NaiveDate::from_ymd_opt(2026, month, day).unwrap();
        let today = day(12, 23);
        assert_eq!(short_day(today, today), "hoje");
        assert_eq!(short_day(day(12, 24), today), "amanhã");
        assert_eq!(short_day(day(12, 25), today), "sex 25");
        assert_eq!(short_day(day(12, 20), today), "20 dez");
        assert_eq!(short_day(today + Duration::days(16), today), "8 jan");
    }
}
