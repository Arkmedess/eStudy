//! Cartão `Plano de Hoje` compondo ciclo de estudos, agenda fixa e ações de tarefas.

use chrono::NaiveDate;
use estudy_domain::{Task, TaskStatus, TimelineSlot, build_today_timeline};
use estudy_ui_kit::widgets::{
    card, dashed_frame, empty_placeholder, hairline_divider, icon_svg, radio_check_circle,
    shaped_text, strikethrough_text,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_MONO_MEDIUM, FONT_SANS, FONT_SANS_MEDIUM,
    FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS, Icon,
    RADIUS_CHIP, RADIUS_CONTROL, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Border, Color, Element, Length};

use super::{HomeDeskEvent, dot_circle, micro_pill, truncate_card_label};
use crate::command_palette::AppRoute;
use crate::features::home::state::{FixedScheduleSlot, HomeMessage, home_fixed_schedule_slots};
use crate::features::home::view::HomeViewProps;
use crate::features::projects::ProjectsMessage;
use crate::features::projects::state::extract_task_date;
use crate::features::studies::StudiesMessage;
use crate::shared::project_color_index;

pub(in crate::features::home) fn view_home_daily_plan_card<'a>(
    props: &HomeViewProps<'a>,
    target_height: Option<f32>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let today = props.now_utc.date_naive();
    let tall_mode = target_height.is_some_and(|h| h >= 430.0);
    let header = row![
        text("Plano de Hoje")
            .size(theme.fs(FONT_SIZE_MD))
            .font(FONT_SANS_SEMIBOLD)
            .color(theme.text_primary)
            .shaping(text::Shaping::Advanced)
            .width(Length::Fill),
        button(shaped_text(
            "Agenda ↗",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            theme.text_muted,
        ))
        .on_press(HomeDeskEvent::Navigate(AppRoute::Calendar))
        .padding([3.0, 7.0])
        .style(move |_, status| theme.subtle_button_style(status)),
        button(shaped_text(
            "Quadro ↗",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            theme.text_muted,
        ))
        .on_press(HomeDeskEvent::Navigate(AppRoute::Projects))
        .padding([3.0, 7.0])
        .style(move |_, status| theme.subtle_button_style(status)),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let study_strip = view_compact_study_turn_bar(props, today, theme);
    let agenda_col = view_daily_fixed_agenda(props, tall_mode, theme);
    let tasks_col = view_daily_action_tasks(props, today, tall_mode, theme);
    let projects_footer = if tall_mode {
        view_daily_projects_summary(props, theme)
    } else {
        None
    };

    let mut content = column![header].spacing(SPACE_2).width(Length::Fill);
    if let Some(study) = study_strip {
        content = content.push(study);
    }
    content = content.push(agenda_col).push(hairline_divider(theme)).push(
        container(tasks_col)
            .width(Length::Fill)
            .height(Length::Fill),
    );

    if let Some(footer) = projects_footer {
        content = content.push(hairline_divider(theme)).push(footer);
    }

    let c = card(content, theme)
        .padding([SPACE_3, SPACE_4])
        .width(Length::Fill);
    if let Some(h) = target_height {
        c.height(Length::Fixed(h)).into()
    } else {
        c.into()
    }
}

fn view_daily_projects_summary<'a>(
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Option<Element<'a, HomeDeskEvent>> {
    let summaries = props.projects.project_summaries(4);
    if summaries.is_empty() {
        return None;
    }
    let mut pills = row![].spacing(6.0).align_y(Alignment::Center);
    for proj in summaries {
        let dot = CategoryColor::from_index(proj.color_index).solid(theme);
        let proj_title = proj.title.to_string();
        pills = pills.push(
            button(
                row![
                    dot_circle(dot, 6.0),
                    shaped_text(
                        truncate_card_label(proj.title, 18),
                        theme.fs(FONT_SIZE_XS),
                        FONT_SANS_MEDIUM,
                        theme.text_muted,
                    ),
                    shaped_text(
                        format!("{}", proj.open_count),
                        theme.fs(10.5),
                        FONT_MONO,
                        theme.text_muted,
                    ),
                ]
                .spacing(5.0)
                .align_y(Alignment::Center),
            )
            .on_press(HomeDeskEvent::Home(HomeMessage::PreviewProject(proj_title)))
            .padding([3.0, 7.0])
            .style(move |_, status| theme.subtle_button_style(status)),
        );
    }

    Some(pills.wrap().vertical_spacing(4.0).into())
}

fn view_compact_study_turn_bar<'a>(
    props: &HomeViewProps<'a>,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Option<Element<'a, HomeDeskEvent>> {
    let subj = props.studies.active_cycle_summary(today)?;
    let color = CategoryColor::from_index(subj.color_index).solid(theme);

    let mut label_row = row![
        dot_circle(color, 6.5),
        shaped_text(
            "Matéria:",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            theme.text_muted,
        ),
        shaped_text(
            truncate_card_label(subj.name, 24),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
        shaped_text(
            format!("{}/{}m", subj.completed_minutes, subj.target_minutes),
            theme.fs(FONT_SIZE_XS),
            FONT_MONO,
            theme.text_muted,
        ),
    ]
    .spacing(5.0)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    if subj.due_reviews > 0 {
        label_row = label_row.push(shaped_text(
            format!("· {} rev.", subj.due_reviews),
            theme.fs(10.5),
            FONT_MONO,
            theme.accent,
        ));
    }

    let pass_btn = button(shaped_text(
        "Passar",
        theme.fs(11.0),
        FONT_SANS_MEDIUM,
        theme.text_muted,
    ))
    .on_press(HomeDeskEvent::Studies(StudiesMessage::AdvanceCycleTurn))
    .padding([3.0, 7.0])
    .style(move |_, status| theme.subtle_button_style(status));

    let focus_btn = button(
        row![
            icon_svg(Icon::Play, 10.5, theme.accent),
            shaped_text("Estudar", theme.fs(11.0), FONT_SANS_SEMIBOLD, theme.accent),
        ]
        .spacing(4.0)
        .align_y(Alignment::Center),
    )
    .on_press(HomeDeskEvent::Studies(StudiesMessage::StartSubjectFocus(
        subj.subject_id,
    )))
    .padding([4.0, 9.0])
    .style(move |_, status| theme.soft_pill_button_style(true, status));

    Some(
        container(
            row![label_row, pass_btn, focus_btn]
                .spacing(SPACE_1)
                .align_y(Alignment::Center)
                .width(Length::Fill),
        )
        .padding([6.0, 9.0])
        .width(Length::Fill)
        .style(move |_| theme.soft_surface_borderless_style())
        .into(),
    )
}

fn view_daily_fixed_agenda<'a>(
    props: &HomeViewProps<'a>,
    tall_mode: bool,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let timeline =
        build_today_timeline(&props.calendar.events, &props.projects.tasks, props.now_utc);
    let fixed_slots =
        home_fixed_schedule_slots(&props.calendar.events, &props.projects.tasks, props.now_utc);

    let mut agenda_col = column![
        row![
            shaped_text(
                "COMPROMISSOS FIXOS",
                theme.fs(10.5),
                FONT_MONO_MEDIUM,
                theme.text_muted,
            )
            .width(Length::Fill),
            button(icon_svg(Icon::Plus, 13.0, theme.text_muted))
                .on_press(HomeDeskEvent::Home(HomeMessage::QuickCreateEvent))
                .padding([2.0, 5.0])
                .style(move |_, status| theme.subtle_button_style(status)),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(if tall_mode { 6.0 } else { 4.0 });

    if tall_mode {
        for occ in timeline
            .unscheduled
            .iter()
            .filter(|occ| !occ.is_task_deadline)
            .take(1)
        {
            agenda_col = agenda_col.push(view_agenda_all_day_strip(occ.title.clone(), theme));
        }
    }

    if fixed_slots.is_empty() {
        agenda_col = agenda_col.push(shaped_text(
            "Sem horários fixos marcados — dia aberto para focar.",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ));
    } else {
        let max_slots = if tall_mode { 4 } else { 2 };
        for (idx, slot) in fixed_slots.iter().take(max_slots).enumerate() {
            agenda_col = agenda_col.push(view_agenda_slot_row(idx, slot, theme));
        }
    }

    if let Some((start_min, end_min, free_mins)) = timeline.slots.iter().find_map(|slot| match slot
    {
        TimelineSlot::Free {
            start_minute,
            end_minute,
            duration_minutes,
            ..
        } if *end_minute > timeline.now_minute && *duration_minutes >= 25 => {
            Some((*start_minute, *end_minute, *duration_minutes))
        }
        _ => None,
    }) {
        agenda_col = agenda_col.push(view_next_free_window_row(
            start_min, end_min, free_mins, theme,
        ));
    }

    agenda_col.into()
}

fn view_daily_action_tasks<'a>(
    props: &HomeViewProps<'a>,
    today: NaiveDate,
    tall_mode: bool,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let open_c = props.projects.open_tasks_count();
    let visible_limit = if tall_mode { 6 } else { 3 };
    let visible = props.projects.ordered_action_tasks(today, visible_limit);

    let mut tasks_col = column![
        row![
            shaped_text(
                format!("AÇÕES PARA FAZER ({open_c})"),
                theme.fs(10.5),
                FONT_MONO_MEDIUM,
                theme.text_muted,
            )
            .width(Length::Fill),
            button(icon_svg(Icon::Plus, 13.0, theme.text_muted))
                .on_press(HomeDeskEvent::Home(HomeMessage::QuickCreateTask))
                .padding([2.0, 5.0])
                .style(move |_, status| theme.subtle_button_style(status)),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(if tall_mode { 8.0 } else { 3.0 });

    if visible.is_empty() {
        tasks_col = tasks_col.push(empty_placeholder(
            Icon::CheckSquare,
            "Nenhuma tarefa pendente",
            "Use a barra acima para anotar o próximo passo.",
            None,
            theme,
        ));
    } else {
        for task in visible {
            let project_info = props.projects.task_project_info(task).map(|(idx, proj)| {
                (
                    proj.title.as_str(),
                    project_color_index(&proj.color_token, idx),
                )
            });
            tasks_col = tasks_col.push(view_home_task_row(task, project_info, today, theme));
        }
    }

    tasks_col.into()
}

fn view_home_task_row<'a>(
    task: &'a Task,
    project_info: Option<(&'a str, usize)>,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let done = task.status == TaskStatus::Done;
    let title_str = truncate_card_label(task.title.as_str(), 44);
    let title_el: Element<'a, HomeDeskEvent> = if done {
        strikethrough_text(
            title_str,
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_MEDIUM,
            theme.text_muted,
        )
    } else {
        shaped_text(
            title_str,
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_MEDIUM,
            theme.text_primary,
        )
        .into()
    };

    let mut meta = row![].spacing(SPACE_2).align_y(Alignment::Center);
    if !done && task.status == TaskStatus::InProgress {
        meta = meta.push(micro_pill("Fazendo", theme.accent, theme));
    } else if !done && extract_task_date(task).is_some_and(|d| d < today) {
        meta = meta.push(micro_pill("Atrasada", theme.danger, theme));
    } else if let Some((proj_title, color_idx)) = project_info {
        let dot = CategoryColor::from_index(color_idx).solid(theme);
        meta = meta.push(
            row![
                dot_circle(dot, 6.0),
                shaped_text(
                    truncate_card_label(proj_title, 18),
                    theme.fs(FONT_SIZE_XS),
                    FONT_SANS_MEDIUM,
                    theme.text_muted,
                ),
            ]
            .spacing(5.0)
            .align_y(Alignment::Center),
        );
    }

    let body_btn = button(
        row![container(title_el).width(Length::Fill), meta]
            .spacing(SPACE_2)
            .align_y(Alignment::Center)
            .width(Length::Fill),
    )
    .on_press(HomeDeskEvent::Projects(ProjectsMessage::OpenEditTaskModal(
        task.id,
    )))
    .width(Length::Fill)
    .padding([4.0, 3.0])
    .style(move |_, status| theme.subtle_button_style(status));

    let mut line = row![
        radio_check_circle(
            done,
            theme.accent,
            18.0,
            HomeDeskEvent::Projects(ProjectsMessage::ToggleTaskDone(task.id)),
            theme,
        ),
        body_btn,
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    if !done {
        line = line.push(view_home_task_focus_btn(
            HomeDeskEvent::Projects(ProjectsMessage::StartFocusForTask(task.id)),
            theme,
        ));
    }

    container(line)
        .padding([1.0, 0.0])
        .width(Length::Fill)
        .into()
}

fn view_home_task_focus_btn<'a>(
    on_press: HomeDeskEvent,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    button(
        container(icon_svg(Icon::Play, 11.5, theme.text_muted))
            .center_x(Length::Fixed(18.0))
            .center_y(Length::Fixed(18.0)),
    )
    .on_press(on_press)
    .padding(3.5)
    .style(move |_, status| theme.subtle_button_style(status))
    .into()
}

fn view_agenda_all_day_strip<'a>(title: String, theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    container(
        row![
            dot_circle(theme.accent, 6.5),
            shaped_text(
                title,
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.accent,
            )
            .width(Length::Fill),
            shaped_text("Dia todo", theme.fs(FONT_SIZE_XS), FONT_MONO, theme.accent),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .padding([5.0, 10.0])
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(theme.accent_subtle.into()),
        border: Border {
            radius: RADIUS_CONTROL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

fn view_agenda_slot_row<'a>(
    idx: usize,
    slot: &FixedScheduleSlot,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let bar_color = if slot.is_completed {
        theme.success
    } else if slot.is_now {
        theme.accent
    } else {
        CategoryColor::from_index(idx + 1).solid(theme)
    };
    let dur = slot.end_minute.saturating_sub(slot.start_minute);
    let compact_range = format!(
        "{:02}:{:02}–{:02}:{:02}",
        slot.start_minute / 60,
        slot.start_minute % 60,
        slot.end_minute / 60,
        slot.end_minute % 60
    );
    let mut title_line = row![shaped_text(
        truncate_card_label(&slot.title, 32),
        theme.fs(FONT_SIZE_SM),
        if slot.is_now {
            FONT_SANS_SEMIBOLD
        } else {
            FONT_SANS_MEDIUM
        },
        if slot.is_completed {
            theme.text_muted
        } else {
            theme.text_primary
        },
    )]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    if slot.is_now {
        title_line = title_line.push(micro_pill("Agora", theme.accent, theme));
    }

    let is_now = slot.is_now;
    container(
        row![
            shaped_text(
                compact_range,
                theme.fs(FONT_SIZE_XS),
                FONT_MONO,
                theme.text_muted,
            )
            .width(Length::Fixed(86.0)),
            container(text("").size(1))
                .width(Length::Fixed(3.0))
                .height(Length::Fixed(18.0))
                .style(move |_| container::Style {
                    background: Some(bar_color.into()),
                    border: Border {
                        radius: RADIUS_PILL.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
            title_line,
            shaped_text(
                format!("{dur}m"),
                theme.fs(FONT_SIZE_XS),
                FONT_MONO,
                theme.text_muted,
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .padding([4.0, 6.0])
    .width(Length::Fill)
    .style(move |_| {
        if is_now {
            container::Style {
                background: Some(theme.accent_subtle.into()),
                border: Border {
                    color: Color {
                        a: 0.22,
                        ..theme.accent
                    },
                    width: 1.0,
                    radius: RADIUS_CONTROL.into(),
                },
                ..container::Style::default()
            }
        } else {
            container::Style::default()
        }
    })
    .into()
}

fn view_next_free_window_row<'a>(
    start_min: u16,
    end_min: u16,
    free_mins: u16,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let hrs = free_mins / 60;
    let mins = free_mins % 60;
    let left_label = if hrs > 0 && mins > 0 {
        format!("Janela livre disponível · {hrs}h{mins:02}")
    } else if hrs > 0 {
        format!("Janela livre disponível · {hrs}h")
    } else {
        format!("Janela livre disponível · {mins}m")
    };
    let range_label = format!(
        "{:02}:{:02}–{:02}:{:02}",
        start_min / 60,
        start_min % 60,
        end_min / 60,
        end_min % 60
    );

    dashed_frame(
        container(
            row![
                shaped_text(left_label, theme.fs(11.0), FONT_SANS, theme.text_muted)
                    .width(Length::Fill),
                shaped_text(range_label, theme.fs(11.0), FONT_MONO, theme.text_muted),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .padding([4.0, 8.0])
        .width(Length::Fill),
        Color {
            a: 0.14,
            ..theme.text_muted
        },
        None,
        RADIUS_CHIP,
    )
}
