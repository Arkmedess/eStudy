//! Visão `Mês`: a antiga Agenda, com compromissos e tarefas na grade e o dia escolhido ao lado.

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use estudy_domain::{
    CalendarEvent, CalendarOccurrence, DAY_WINDOW_START, RoutineKind, Task, TaskStatus,
    busy_blocks, expand_calendar_items,
};
use estudy_ui_kit::widgets::{icon_svg, radio_check_circle, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_SEMIBOLD, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS,
    INSET_BLOCK, INSET_CARD, INSET_CHIP, Icon, RADIUS_CHIP, RADIUS_CONTROL, RADIUS_PILL, SPACE_1,
    SPACE_2, SPACE_3,
};
use iced::mouse::Interaction;
use iced::widget::tooltip::Position;
use iced::widget::{button, column, container, mouse_area, row, scrollable};
use iced::{Alignment, Border, Color, Element, Length, Padding};

use super::state::{ProjectsMessage, ProjectsState};
use super::week::{
    category_of, chip_style, clock, hours, label, occupation_bar, panel_style, short_clock,
    shorten, strong, total_free,
};
use crate::shared::hover::{Summary, hover_card, lift};
use crate::shared::{month_name_pt, weekday_full_pt};

/// Linhas de texto que cabem em uma célula antes do `+n`.
const CELL_LINES: usize = 3;
/// Letras por linha de célula.
const CELL_TITLE: usize = 16;

struct Month<'a, F> {
    state: &'a ProjectsState,
    events: &'a [CalendarEvent],
    occurrences: Vec<CalendarOccurrence>,
    today: NaiveDate,
    theme: EstudyTheme,
    map: F,
}

pub(super) fn view_month<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    events: &'a [CalendarEvent],
    now: DateTime<Utc>,
    window_width: f32,
    theme: EstudyTheme,
    map: impl Fn(ProjectsMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let first = NaiveDate::from_ymd_opt(state.calendar_year, state.calendar_month, 1)
        .unwrap_or_else(|| now.date_naive());
    let start = first - Duration::days(i64::from(first.weekday().num_days_from_monday()));
    let weeks = weeks_in_grid(first);
    let end = start + Duration::days(weeks * 7 - 1);
    let month = Month {
        state,
        events,
        occurrences: expand_calendar_items(events, &[], start, end),
        today: now.date_naive(),
        theme,
        map,
    };
    let side_width = if window_width < 1500.0 { 260.0 } else { 320.0 };
    row![month.grid(start, weeks), month.day_panel(side_width)]
        .spacing(SPACE_3)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Semanas necessárias para mostrar o mês inteiro, começando na segunda-feira.
fn weeks_in_grid(first: NaiveDate) -> i64 {
    let lead = i64::from(first.weekday().num_days_from_monday());
    let next = first
        .checked_add_months(chrono::Months::new(1))
        .unwrap_or(first);
    let days = (next - first).num_days();
    (lead + days + 6) / 7
}

impl<'a, Message, F> Month<'a, F>
where
    Message: Clone + 'a,
    F: Fn(ProjectsMessage) -> Message + Clone + 'a,
{
    fn send(&self, message: ProjectsMessage) -> Message {
        (self.map)(message)
    }

    fn tasks_on(&self, date: NaiveDate) -> Vec<&'a Task> {
        self.state
            .filtered_tasks()
            .into_iter()
            .filter(|task| task.planned_day() == Some(date))
            .collect()
    }

    /// Compromissos do dia fora da rotina; a rotina aparece na barra de ocupação.
    fn appointments_on(&self, date: NaiveDate) -> impl Iterator<Item = &CalendarOccurrence> {
        self.occurrences
            .iter()
            .filter(move |item| item.date == date && RoutineKind::from_tags(&item.tags).is_none())
    }

    fn grid(&self, start: NaiveDate, weeks: i64) -> Element<'a, Message> {
        let theme = self.theme;
        let mut names = row![].spacing(SPACE_1);
        for name in ["Seg", "Ter", "Qua", "Qui", "Sex", "Sáb", "Dom"] {
            names = names.push(
                container(strong(name, theme.fs(FONT_SIZE_XS), theme.text_muted))
                    .center_x(Length::Fill),
            );
        }
        let mut grid = column![names].spacing(SPACE_1);
        for week in 0..weeks {
            let mut line = row![].spacing(SPACE_1).height(Length::Fill);
            for weekday in 0..7 {
                line = line.push(self.cell(start + Duration::days(week * 7 + weekday)));
            }
            grid = grid.push(line);
        }
        grid.width(Length::Fill).height(Length::Fill).into()
    }

    fn cell(&self, date: NaiveDate) -> Element<'a, Message> {
        let theme = self.theme;
        let in_month = date.month() == self.state.calendar_month;
        let is_today = date == self.today;
        let selected = date == self.state.selected_day;

        let number = container(strong(
            date.day().to_string(),
            theme.fs(FONT_SIZE_SM),
            if is_today {
                theme.on_accent
            } else if in_month {
                theme.text_primary
            } else {
                theme.text_muted
            },
        ))
        .padding([1.0, SPACE_2])
        .style(move |_| container::Style {
            background: is_today.then(|| CategoryColor::Terracotta.solid(theme).into()),
            border: Border {
                radius: RADIUS_PILL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });

        let mut lines: Vec<(String, CategoryColor)> = self
            .appointments_on(date)
            .map(|item| {
                let title = if item.all_day {
                    item.title.clone()
                } else {
                    format!("{} {}", short_clock(item.start_minute), item.title)
                };
                (title, category_of(None))
            })
            .collect();
        lines.extend(
            self.tasks_on(date)
                .into_iter()
                .map(|task| (task.title.clone(), CategoryColor::Sage)),
        );
        let due = self.state.filtered_tasks().into_iter().filter(|task| {
            task.status != TaskStatus::Done
                && task.deadline() == Some(date)
                && task.planned_day() != Some(date)
        });
        lines.extend(due.map(|task| (format!("Prazo: {}", task.title), CategoryColor::Terracotta)));

        let mut body = column![number].spacing(2.0);
        for (title, category) in lines.iter().take(CELL_LINES) {
            body = body.push(
                container(label(
                    shorten(title, CELL_TITLE),
                    theme.fs(FONT_SIZE_XS),
                    theme.text_primary,
                ))
                .padding([1.0, SPACE_2])
                .width(Length::Fill)
                .style({
                    let tint = category.chip(theme);
                    move |_| chip_style(tint)
                }),
            );
        }
        if lines.len() > CELL_LINES {
            body = body.push(
                container(label(
                    format!("+{}", lines.len() - CELL_LINES),
                    theme.fs(FONT_SIZE_XS),
                    theme.text_muted,
                ))
                .padding([0.0, SPACE_2]),
            );
        }

        let surface = Color {
            a: if in_month { 1.0 } else { 0.4 },
            ..theme.card
        };
        let face = container(body)
            .padding(SPACE_1)
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true)
            .style(move |_| container::Style {
                background: Some(surface.into()),
                border: Border {
                    color: if selected {
                        theme.accent
                    } else {
                        theme.border_subtle
                    },
                    width: if selected { 2.0 } else { 1.0 },
                    radius: RADIUS_CONTROL.into(),
                },
                ..container::Style::default()
            });
        let target = mouse_area(lift(face, RADIUS_CONTROL, theme))
            .on_press(self.send(ProjectsMessage::SelectCalendarDay(date)))
            .interaction(Interaction::Pointer);
        hover_card(target, self.summary_of(date), side_for(date), theme)
    }

    fn summary_of(&self, date: NaiveDate) -> Summary {
        let blocks = busy_blocks(self.events, date);
        let tasks = self.tasks_on(date);
        let commitments = blocks
            .iter()
            .map(|block| format!("{} {}", short_clock(block.start), block.title))
            .collect::<Vec<_>>()
            .join(", ");
        let names = tasks
            .iter()
            .map(|task| task.title.clone())
            .collect::<Vec<_>>()
            .join(", ");
        Summary {
            icon: Icon::Calendar,
            category: CategoryColor::Slate,
            title: long_date(date),
            rows: vec![
                (Icon::Clock, commitments),
                (Icon::CheckSquare, names),
                (
                    Icon::Timer,
                    format!("{} livres", hours(total_free(&blocks, DAY_WINDOW_START))),
                ),
            ],
            progress: None,
            hint: "Clique para ver o dia ao lado",
        }
    }

    fn day_panel(&self, width: f32) -> Element<'a, Message> {
        let theme = self.theme;
        let date = self.state.selected_day;
        let blocks = busy_blocks(self.events, date);

        let action = |text: &'static str, message: Message| {
            button(shaped_text(
                text,
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ))
            .on_press(message)
            .padding(INSET_CHIP)
            .style(move |_, status| theme.pill_button_style(false, status))
        };

        let mut list = column![].spacing(SPACE_2);
        for item in self.occurrences.iter().filter(|item| item.date == date) {
            list = list.push(self.appointment_row(item));
        }
        let tasks = self.tasks_on(date);
        if !tasks.is_empty() {
            list = list.push(strong("Tarefas", theme.fs(FONT_SIZE_XS), theme.text_muted));
            for task in tasks {
                list = list.push(self.task_row(task));
            }
        }

        let body = column![
            strong(long_date(date), theme.fs(FONT_SIZE_MD), theme.text_primary),
            occupation_bar(&blocks, theme),
            strong(
                format!("{} livres", hours(total_free(&blocks, DAY_WINDOW_START))),
                theme.fs(FONT_SIZE_XS),
                CategoryColor::Sage.solid(theme)
            ),
            row![
                action(
                    "+ Compromisso",
                    self.send(ProjectsMessage::NewAppointment(date))
                ),
                action(
                    "+ Tarefa",
                    self.send(ProjectsMessage::OpenCreateTaskModal {
                        date: Some(date),
                        turn: estudy_domain::TaskTurn::Anytime,
                    })
                ),
            ]
            .spacing(SPACE_2),
            scrollable(container(list).padding(Padding::ZERO.right(SPACE_3)))
                .direction(scrollable::Direction::Vertical(
                    scrollable::Scrollbar::new().width(4).scroller_width(4),
                ))
                .style(move |_, status| theme.subtle_scrollbar_style(status))
                .height(Length::Fill),
        ]
        .spacing(SPACE_3);

        container(body)
            .padding(INSET_BLOCK)
            .width(Length::Fixed(width))
            .height(Length::Fill)
            .style(move |_| panel_style(theme, theme.card))
            .into()
    }

    /// Compromisso do dia escolhido: clique edita, a lixeira apaga.
    fn appointment_row(&self, item: &CalendarOccurrence) -> Element<'a, Message> {
        let theme = self.theme;
        let category = category_of(RoutineKind::from_tags(&item.tags));
        let time = if item.all_day {
            "Dia todo".to_string()
        } else {
            format!("{} – {}", clock(item.start_minute), clock(item.end_minute))
        };
        let face = container(
            row![
                column![
                    strong(
                        item.title.clone(),
                        theme.fs(FONT_SIZE_SM),
                        category.solid(theme)
                    ),
                    label(time, theme.fs(FONT_SIZE_XS), category.solid(theme)),
                ]
                .width(Length::Fill),
                button(icon_svg(Icon::Trash2, 13.0, category.solid(theme)))
                    .on_press(self.send(ProjectsMessage::DeleteAppointment(item.source_id)))
                    .padding(SPACE_1)
                    .style(move |_, status| theme.subtle_button_style(status)),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        )
        .padding(INSET_CHIP)
        .style(move |_| chip_style(category.chip(theme)));
        mouse_area(lift(face, RADIUS_CHIP, theme))
            .on_press(self.send(ProjectsMessage::EditAppointment(item.source_id)))
            .interaction(Interaction::Pointer)
            .into()
    }

    fn task_row(&self, task: &'a Task) -> Element<'a, Message> {
        let theme = self.theme;
        let done = task.status == TaskStatus::Done;
        let face = container(
            row![
                radio_check_circle(
                    done,
                    CategoryColor::Sage.solid(theme),
                    18.0,
                    self.send(ProjectsMessage::ToggleTaskDone(task.id)),
                    theme,
                ),
                container(label(
                    task.title.clone(),
                    theme.fs(FONT_SIZE_SM),
                    if done {
                        theme.text_muted
                    } else {
                        theme.text_primary
                    },
                ))
                .width(Length::Fill),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        )
        .padding(INSET_CARD)
        .style(move |_| container::Style {
            border: Border {
                color: theme.border_subtle,
                width: 1.0,
                radius: RADIUS_CONTROL.into(),
            },
            ..container::Style::default()
        });
        mouse_area(lift(face, RADIUS_CONTROL, theme))
            .on_press(self.send(ProjectsMessage::OpenEditTaskModal(task.id)))
            .interaction(Interaction::Pointer)
            .into()
    }
}

/// O resumo abre para a esquerda na metade direita da semana.
fn side_for(date: NaiveDate) -> Position {
    if date.weekday().num_days_from_monday() < 4 {
        Position::Right
    } else {
        Position::Left
    }
}

/// `Terça-feira, 22 de dezembro`.
fn long_date(date: NaiveDate) -> String {
    format!(
        "{}, {} de {}",
        weekday_full_pt(date.weekday()),
        date.day(),
        month_name_pt(date.month())
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_has_as_many_weeks_as_the_month_needs() {
        let weeks = |year, month| {
            weeks_in_grid(NaiveDate::from_ymd_opt(year, month, 1).unwrap_or_default())
        };
        // Fevereiro de 2027 começa na segunda; dezembro de 2026, na terça; maio de 2027, no sábado.
        assert_eq!((weeks(2027, 2), weeks(2026, 12), weeks(2027, 5)), (4, 5, 6));
    }
}
