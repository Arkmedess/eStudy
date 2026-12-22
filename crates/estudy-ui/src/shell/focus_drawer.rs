//! Painel lateral direito retrátil de foco rápido (`Ctrl+J`), fatiado via APIs internas dos donos.

use chrono::NaiveDate;
use estudy_domain::{FocusPhase, TaskStatus};
use estudy_ui_kit::widgets::{
    hairline_divider, icon_svg, progress_track, radio_check_circle, shaped_text,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_MONO_MEDIUM, FONT_SANS, FONT_SANS_MEDIUM,
    FONT_SANS_SEMIBOLD, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_CONTROL,
    RADIUS_PILL, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::{button, column, container, mouse_area, opaque, row, scrollable, stack, text};
use iced::{Alignment, Border, Element, Length, Padding};

use crate::app::AppMessage;
use crate::command_palette::AppRoute;
use crate::features::focus::{FocusMessage, FocusState};
use crate::features::habits::HabitsState;
use crate::features::projects::{ProjectsMessage, ProjectsState};
use crate::features::second_brain::SecondBrainState;
use crate::features::studies::{StudiesMessage, StudiesState};
use crate::shell::top_bar::BAR_HEIGHT;

const FOCUS_DRAWER_WIDTH: f32 = 324.0;

/// Dados somente leitura consumidos pelo painel direito retrátil via APIs internas.
pub(crate) struct FocusDrawerProps<'a> {
    pub(crate) today: NaiveDate,
    pub(crate) focus: &'a FocusState,
    pub(crate) projects: &'a ProjectsState,
    pub(crate) studies: &'a StudiesState,
    pub(crate) habits: &'a HabitsState,
    pub(crate) brain: &'a SecondBrainState,
}

/// Renderiza o painel lateral direito sobreposto com transição suave de entrada (`progress: 0.0..=1.0`).
pub(crate) fn view_focus_drawer_overlay<'a>(
    props: &FocusDrawerProps<'a>,
    progress: f32,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let t = progress.clamp(0.0, 1.0);
    // Ease-out cúbica para entrada suave e leve sem overshoot.
    let eased = 1.0 - (1.0 - t).powi(3);
    let scrim = mouse_area(
        container(text("").size(1))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(theme.scrim(0.14 * eased).into()),
                ..container::Style::default()
            }),
    )
    .on_press(AppMessage::ToggleFocusDrawer);

    let panel_w = (FOCUS_DRAWER_WIDTH * (0.28 + 0.72 * eased)).round();
    let panel = opaque(
        container(view_focus_drawer_panel(props, theme))
            .width(Length::Fixed(panel_w))
            .height(Length::Fill)
            .clip(true),
    );

    stack![
        scrim,
        container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::End),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn view_focus_drawer_panel<'a>(
    props: &FocusDrawerProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let header = view_drawer_header(theme);
    let pomo_block = view_drawer_pomodoro_block(props.focus, theme);
    let study_block = view_drawer_study_block(props.studies, props.today, theme);
    let tasks_block = view_drawer_tasks_block(props.projects, props.today, theme);
    let habits_block = view_drawer_habits_block(props.habits, props.today, theme);
    let notes_block = view_drawer_notes_block(props.brain, theme);

    let mut content = column![header, hairline_divider(theme), pomo_block]
        .spacing(SPACE_3)
        .width(Length::Fill);

    if let Some(study) = study_block {
        content = content.push(study);
    }

    content = content
        .push(hairline_divider(theme))
        .push(tasks_block)
        .push(hairline_divider(theme))
        .push(habits_block)
        .push(hairline_divider(theme))
        .push(notes_block);

    let body = scrollable(container(content).width(Length::Fill))
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new().width(4).scroller_width(4),
        ))
        .style(move |_, status| theme.subtle_scrollbar_style(status));

    container(body)
        .width(Length::Fixed(FOCUS_DRAWER_WIDTH))
        .height(Length::Fill)
        // O alto fica livre para os botões da janela.
        .padding(Padding {
            top: BAR_HEIGHT,
            right: SPACE_3,
            bottom: SPACE_4,
            left: SPACE_3,
        })
        .style(move |_| container::Style {
            shadow: theme.floating_menu_style().shadow,
            ..theme.sidebar_style()
        })
        .into()
}

fn view_drawer_header<'a>(theme: EstudyTheme) -> Element<'a, AppMessage> {
    row![
        column![
            text("Painel de Foco")
                .size(theme.fs(FONT_SIZE_MD))
                .font(FONT_SANS_SEMIBOLD)
                .color(theme.text_primary)
                .shaping(text::Shaping::Advanced),
            shaped_text(
                "Atalho · Ctrl+J",
                theme.fs(10.5),
                FONT_MONO,
                theme.text_muted
            ),
        ]
        .spacing(1.0)
        .width(Length::Fill),
        button(icon_svg(Icon::X, 15.0, theme.text_muted))
            .on_press(AppMessage::ToggleFocusDrawer)
            .padding(5.0)
            .style(move |_, status| theme.subtle_button_style(status)),
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn view_drawer_pomodoro_block(focus: &FocusState, theme: EstudyTheme) -> Element<'_, AppMessage> {
    let rem = focus.timer.remaining_seconds();
    let clock = format!("{:02}:{:02}", rem / 60, rem % 60);
    let (phase_label, phase_color) = match focus.timer.phase {
        FocusPhase::Focusing => ("FOCO", theme.accent),
        FocusPhase::Paused => ("PAUSADO", theme.warning),
        FocusPhase::ShortBreak => ("PAUSA", theme.success),
        FocusPhase::Completed => ("CONCLUÍDO", theme.success),
        FocusPhase::Idle => ("PRONTO", theme.accent),
    };
    let (play_icon, play_label, play_msg) = match focus.timer.phase {
        FocusPhase::Focusing => (Icon::Pause, "Pausar", FocusMessage::Pause),
        FocusPhase::Paused => (Icon::Play, "Retomar", FocusMessage::Resume),
        _ => (Icon::Play, "Iniciar", FocusMessage::Start),
    };

    let play_btn = button(
        container(
            row![
                icon_svg(play_icon, 13.0, theme.on_accent),
                shaped_text(
                    play_label,
                    theme.fs(FONT_SIZE_XS),
                    FONT_SANS_SEMIBOLD,
                    theme.on_accent,
                ),
            ]
            .spacing(5.0)
            .align_y(Alignment::Center),
        )
        .center_x(Length::Fill)
        .center_y(Length::Fill),
    )
    .on_press(AppMessage::Focus(play_msg))
    .width(Length::Fill)
    .height(Length::Fixed(34.0))
    .style(move |_, status| button::Style {
        border: Border {
            radius: RADIUS_PILL.into(),
            ..theme.primary_button_style(status).border
        },
        ..theme.primary_button_style(status)
    });

    let skip_btn = button(icon_svg(Icon::SkipForward, 14.0, theme.text_primary))
        .on_press(AppMessage::Focus(FocusMessage::SkipPhase))
        .padding([7.0, 9.0])
        .style(move |_, status| theme.ghost_button_style(status));

    let reset_btn = button(icon_svg(Icon::RotateCcw, 14.0, theme.text_muted))
        .on_press(AppMessage::Focus(FocusMessage::Reset))
        .padding([7.0, 9.0])
        .style(move |_, status| theme.subtle_button_style(status));

    container(
        column![
            row![
                shaped_text(phase_label, theme.fs(10.5), FONT_MONO_MEDIUM, phase_color)
                    .width(Length::Fill),
                shaped_text(
                    format!(
                        "Ciclo {}/{}",
                        focus.current_cycle_number(),
                        focus.daily_cycles_goal.clamp(1, 6)
                    ),
                    theme.fs(10.5),
                    FONT_MONO,
                    theme.text_muted,
                ),
            ]
            .align_y(Alignment::Center),
            shaped_text(clock, theme.fs(32.0), FONT_MONO_MEDIUM, theme.text_primary),
            row![play_btn, skip_btn, reset_btn]
                .spacing(6.0)
                .align_y(Alignment::Center),
        ]
        .spacing(SPACE_2)
        .width(Length::Fill),
    )
    .padding(SPACE_3)
    .width(Length::Fill)
    .style(move |_| theme.soft_surface_borderless_style())
    .into()
}

fn view_drawer_study_block(
    studies: &StudiesState,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Option<Element<'_, AppMessage>> {
    let subj = studies.active_cycle_summary(today)?;
    let dot_color = CategoryColor::from_index(subj.color_index).solid(theme);

    Some(
        container(
            row![
                container(text("").size(1))
                    .width(Length::Fixed(7.0))
                    .height(Length::Fixed(7.0))
                    .style(move |_| container::Style {
                        background: Some(dot_color.into()),
                        border: Border {
                            radius: RADIUS_PILL.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }),
                column![
                    shaped_text(
                        subj.name,
                        theme.fs(FONT_SIZE_SM),
                        FONT_SANS_SEMIBOLD,
                        theme.text_primary
                    ),
                    shaped_text(
                        format!(
                            "{}/{}m · {} rev.",
                            subj.completed_minutes, subj.target_minutes, subj.due_reviews
                        ),
                        theme.fs(10.5),
                        FONT_MONO,
                        theme.text_muted,
                    ),
                ]
                .spacing(1.0)
                .width(Length::Fill),
                button(icon_svg(Icon::Play, 12.0, theme.accent))
                    .on_press(AppMessage::Studies(StudiesMessage::StartSubjectFocus(
                        subj.subject_id,
                    )))
                    .padding([5.0, 8.0])
                    .style(move |_, status| theme.soft_pill_button_style(true, status)),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        )
        .padding([SPACE_2, SPACE_3])
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(theme.card.into()),
            border: Border {
                color: theme.border_subtle,
                width: 1.0,
                radius: RADIUS_CONTROL.into(),
            },
            ..container::Style::default()
        })
        .into(),
    )
}

fn view_drawer_tasks_block(
    projects: &ProjectsState,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Element<'_, AppMessage> {
    let open = projects.open_tasks_count();
    let tasks = projects.ordered_action_tasks(today, 4);

    let mut col = column![
        row![
            shaped_text(
                format!("TAREFAS ({open})"),
                theme.fs(10.5),
                FONT_MONO_MEDIUM,
                theme.text_muted,
            )
            .width(Length::Fill),
            button(shaped_text(
                "Quadro ↗",
                theme.fs(11.0),
                FONT_SANS_MEDIUM,
                theme.text_muted
            ))
            .on_press(AppMessage::Navigate(AppRoute::Projects))
            .padding([2.0, 6.0])
            .style(move |_, status| theme.subtle_button_style(status)),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(4.0)
    .width(Length::Fill);

    if tasks.is_empty() {
        col = col.push(shaped_text(
            "Nenhuma tarefa pendente.",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ));
    } else {
        for task in tasks {
            let done = task.status == TaskStatus::Done;
            col = col.push(
                row![
                    radio_check_circle(
                        done,
                        theme.accent,
                        15.0,
                        AppMessage::Projects(ProjectsMessage::ToggleTaskDone(task.id)),
                        theme,
                    ),
                    shaped_text(
                        truncate_drawer_label(&task.title, 28),
                        theme.fs(FONT_SIZE_XS),
                        FONT_SANS_MEDIUM,
                        if done {
                            theme.text_muted
                        } else {
                            theme.text_primary
                        },
                    )
                    .width(Length::Fill),
                    button(icon_svg(Icon::Play, 11.0, theme.text_muted))
                        .on_press(AppMessage::Projects(ProjectsMessage::StartFocusForTask(
                            task.id,
                        )))
                        .padding(3.0)
                        .style(move |_, status| theme.subtle_button_style(status)),
                ]
                .spacing(SPACE_2)
                .align_y(Alignment::Center)
                .width(Length::Fill),
            );
        }
    }

    col.into()
}

fn view_drawer_habits_block(
    habits: &HabitsState,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Element<'_, AppMessage> {
    let (done, total) = habits.today_progress(today);
    #[allow(clippy::cast_precision_loss)]
    let ratio = if total == 0 {
        0.0
    } else {
        (done as f32 / total as f32).clamp(0.0, 1.0)
    };

    column![
        row![
            shaped_text(
                format!("HÁBITOS ({done}/{total})"),
                theme.fs(10.5),
                FONT_MONO_MEDIUM,
                theme.text_muted,
            )
            .width(Length::Fill),
            button(shaped_text(
                "Abrir ↗",
                theme.fs(11.0),
                FONT_SANS_MEDIUM,
                theme.text_muted
            ))
            .on_press(AppMessage::Navigate(AppRoute::Habits))
            .padding([2.0, 6.0])
            .style(move |_, status| theme.subtle_button_style(status)),
        ]
        .align_y(Alignment::Center),
        progress_track(ratio, theme.accent, theme),
    ]
    .spacing(SPACE_2)
    .width(Length::Fill)
    .into()
}

fn view_drawer_notes_block(
    brain: &SecondBrainState,
    theme: EstudyTheme,
) -> Element<'_, AppMessage> {
    let mut col = column![
        row![
            shaped_text(
                "NOTAS RECENTES",
                theme.fs(10.5),
                FONT_MONO_MEDIUM,
                theme.text_muted
            )
            .width(Length::Fill),
            button(shaped_text(
                "Estúdio ↗",
                theme.fs(11.0),
                FONT_SANS_MEDIUM,
                theme.text_muted
            ))
            .on_press(AppMessage::Navigate(AppRoute::SecondBrain))
            .padding([2.0, 6.0])
            .style(move |_, status| theme.subtle_button_style(status)),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(4.0)
    .width(Length::Fill);

    if brain.notes.is_empty() {
        col = col.push(shaped_text(
            "Sem notas registradas.",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ));
    } else {
        for note in brain.notes.iter().take(3) {
            col = col.push(
                button(
                    shaped_text(
                        truncate_drawer_label(&note.title, 32),
                        theme.fs(FONT_SIZE_XS),
                        FONT_SANS_MEDIUM,
                        theme.text_primary,
                    )
                    .width(Length::Fill),
                )
                .on_press(AppMessage::OpenQuickPopup(crate::app::QuickPopup::Note(
                    note.id,
                )))
                .width(Length::Fill)
                .padding([4.0, 6.0])
                .style(move |_, status| theme.subtle_button_style(status)),
            );
        }
    }

    col.into()
}

fn truncate_drawer_label(raw: &str, max_chars: usize) -> String {
    if raw.chars().count() <= max_chars {
        raw.to_string()
    } else {
        let head: String = raw.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{head}…")
    }
}
