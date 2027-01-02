//! Renderização fluida da tela `Tarefas` (`Semana | Calendário | Kanban`), bandeja `SEM DIA` e cartões táteis.

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use estudy_domain::{
    CalendarEvent, Project, Task, TaskPriority, TaskStatus, TaskTurn, week_in_review,
};
use estudy_ui_kit::widgets::{
    color_dot, hairline_divider, icon_svg, illustrated_svg_themed, pill_chip, radio_check_circle,
    segmented_switch, shaped_text, soft_surface, strikethrough_text,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SIZE_BASE, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS, Icon, IllustratedIcon, RADIUS_CARD,
    RADIUS_CONTROL, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3,
};
use iced::mouse::Interaction;
use iced::widget::{
    button, column, container, mouse_area, row, scrollable, space, stack, text_input,
};
use iced::{Alignment, Border, Color, Element, Length};

use super::deadline::deadline_label;
use super::modals::{
    project_tag_inline, task_status_visual, view_create_project_modal, view_drag_ghost,
    view_task_context_menu, view_task_modal,
};
use super::month::view_month;
use super::routine::{RoutineMessage, view_routine};
use super::state::{
    DRAFT_FIELD, DragTarget, ProjectsMessage, ProjectsState, TasksScreen, TasksViewMode,
    project_color_index,
};
use super::week::{label, mini_progress, view_week};
use crate::shared::page::{entry_field, main_action, page_frame, page_title};
use crate::shared::{day_range, month_name_pt};

/// Largura mantida como constante pública de compatibilidade.
pub const CONTEXT_SIDEBAR_WIDTH: f32 = 264.0;

/// O que o app acrescenta à aba aberta: a revisão inteira, ou um cartão ao lado da rotina.
pub struct ProjectsSlot<'a, Message> {
    /// Ação principal do cabeçalho, quando não é a de criar.
    pub action: Option<Element<'a, Message>>,
    /// Conteúdo da aba, ou o cartão extra.
    pub body: Element<'a, Message>,
}

/// Renderiza a tela completa de Tarefas sem segunda sidebar, com captura rápida inline, `Sem dia` recolhível, Drag & Drop e Modais.
pub fn view_projects<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    events: &'a [CalendarEvent],
    slot: Option<ProjectsSlot<'a, Message>>,
    now: DateTime<Utc>,
    window_size: (f32, f32),
    theme: EstudyTheme,
    map_msg: impl Fn(ProjectsMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let today = now.date_naive();
    let (action, extra) = slot.map_or((None, None), |slot| (slot.action, Some(slot.body)));
    let page_header = view_page_header(state, today, window_size.0, theme, &map_msg, action);

    let main_body: Element<'a, Message> = match state.view_mode {
        TasksViewMode::Week => view_week(state, events, now, window_size, theme, map_msg.clone()),
        TasksViewMode::Calendar => {
            view_month(state, events, now, window_size.0, theme, map_msg.clone())
        }
        TasksViewMode::Kanban => {
            view_kanban_board(state, today, window_size.0, theme, map_msg.clone())
        }
        TasksViewMode::Routine => view_routine(state, events, today, extra, theme, map_msg.clone()),
        TasksViewMode::Review => extra.unwrap_or_else(|| space().into()),
    };

    let mut header = column![page_header].spacing(SPACE_3);
    // Rotina e revisão não têm projeto: os filtros não valeriam para nada.
    if state.view_mode.screen() == TasksScreen::List {
        header = header.push(view_controls_bar(state, theme, map_msg.clone()));
    }
    let page = page_frame(header, main_body);

    let base: Element<'a, Message> = if state.dragging_task_id.is_some() {
        mouse_area(page)
            .on_release(map_msg(ProjectsMessage::DropTask))
            .into()
    } else {
        page
    };

    let mut layers: Vec<Element<'a, Message>> = vec![base];

    if let Some(ghost) = view_drag_ghost(state, window_size, theme) {
        layers.push(ghost);
    }
    if let Some(modal) = &state.task_modal {
        layers.push(view_task_modal(
            state,
            modal,
            events,
            (today, window_size.1),
            theme,
            map_msg.clone(),
        ));
    }
    if state.create_project_modal_open {
        layers.push(view_create_project_modal(state, theme, map_msg.clone()));
    }
    if let Some(menu) = &state.context_menu {
        layers.push(view_task_context_menu(
            state,
            menu,
            window_size,
            theme,
            map_msg,
        ));
    }

    stack(layers)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Título, modo de visão, período, captura rápida e nova tarefa.
fn view_page_header<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    today: NaiveDate,
    window_width: f32,
    theme: EstudyTheme,
    map_msg: &(impl Fn(ProjectsMessage) -> Message + Clone + 'a),
    action: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let on_mode = map_msg.clone();
    let mode_switch = segmented_switch(
        &TasksScreen::ALL,
        state.view_mode.screen(),
        move |screen| on_mode(ProjectsMessage::OpenScreen(screen)),
        theme,
    );
    let on_quick = map_msg.clone();
    let title = page_title(
        Icon::CheckSquare,
        CategoryColor::Terracotta,
        "Tarefas",
        theme,
    )
    .push(mode_switch)
    .push(view_period_navigation(state, today, theme, map_msg))
    .push(space().width(Length::Fill));
    if let Some(action) = action {
        return title.push(action).into();
    }
    if state.view_mode == TasksViewMode::Routine {
        let add = map_msg(ProjectsMessage::Routine(RoutineMessage::Add));
        return title
            .push(main_action(Icon::Plus, "Bloco", add, theme))
            .into();
    }
    title
        // A data escrita no fim do texto vale mais que o dia atual.
        .push(entry_field(
            "+ Ex.: Lista 3 quinta, prazo sexta",
            &state.quick_task_title,
            window_width,
            move |v| on_quick(ProjectsMessage::QuickTaskTitleChanged(v)),
            map_msg(ProjectsMessage::CreateQuickTaskInTurn {
                date: today,
                turn: TaskTurn::Anytime,
            }),
            theme,
        ))
        .push(main_action(
            Icon::Plus,
            "Nova",
            map_msg(ProjectsMessage::OpenCreateTaskModal {
                date: Some(today),
                turn: TaskTurn::Anytime,
            }),
            theme,
        ))
        .into()
}

fn view_controls_bar<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    theme: EstudyTheme,
    map_msg: impl Fn(ProjectsMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let mut filters = row![pill_chip(
        "Todos",
        None,
        None,
        state.selected_project_id.is_none(),
        map_msg(ProjectsMessage::SelectProject(None)),
        theme,
    )]
    .spacing(SPACE_1)
    .align_y(Alignment::Center);

    for (idx, proj) in state.projects.iter().enumerate() {
        let active = state.selected_project_id.as_ref() == Some(&proj.id);
        let color_idx = project_color_index(&proj.color_token, idx);
        let tint = CategoryColor::from_index(color_idx).solid(theme);
        filters = filters.push(view_project_chip(
            state,
            proj,
            tint,
            active,
            map_msg(ProjectsMessage::SelectProject(Some(proj.id))),
            theme,
        ));
    }

    filters = filters.push(
        button(
            row![
                icon_svg(Icon::Plus, 13.0, theme.text_muted),
                shaped_text(
                    "Projeto",
                    theme.fs(FONT_SIZE_XS),
                    FONT_SANS_MEDIUM,
                    theme.text_muted
                ),
            ]
            .spacing(4.0)
            .align_y(Alignment::Center),
        )
        .on_press(map_msg(ProjectsMessage::ToggleCreateProjectModal))
        .padding([6.0, 11.0])
        .style(move |_, status| theme.ghost_button_style(status)),
    );

    let filters = container(filters.wrap().vertical_spacing(SPACE_1)).width(Length::Fill);
    row![filters, layout_switch(state, theme, &map_msg)]
        .spacing(SPACE_3)
        .align_y(Alignment::Start)
        .into()
}

/// Tipo de visão das tarefas, no fim da linha dos filtros.
fn layout_switch<'a, Message: Clone + 'a>(
    state: &ProjectsState,
    theme: EstudyTheme,
    map_msg: &impl Fn(ProjectsMessage) -> Message,
) -> Element<'a, Message> {
    let mut options = row![].spacing(2.0).align_y(Alignment::Center);
    for (mode, icon, name) in TasksViewMode::LAYOUTS {
        let active = state.view_mode == mode;
        let ink = if active {
            theme.accent
        } else {
            theme.text_muted
        };
        let size = theme.fs(FONT_SIZE_SM);
        options = options.push(
            button(
                row![
                    icon_svg(icon, 15.0, ink),
                    shaped_text(name, size, FONT_SANS_MEDIUM, ink)
                ]
                .spacing(SPACE_1)
                .align_y(Alignment::Center),
            )
            .on_press_maybe((!active).then(|| map_msg(ProjectsMessage::SetTasksViewMode(mode))))
            .padding([5.0, 10.0])
            .style(move |_, status| layout_style(active, status, theme)),
        );
    }
    options.into()
}

/// Quadradinhos com ícone em vez de bandeja, para não se confundir com o seletor de telas.
fn layout_style(active: bool, status: button::Status, theme: EstudyTheme) -> button::Style {
    let background = if active {
        Some(theme.accent_subtle.into())
    } else if status == button::Status::Hovered {
        Some(theme.card_hover.into())
    } else {
        None
    };
    button::Style {
        background,
        border: Border {
            radius: RADIUS_CONTROL.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

/// Chip do projeto: cor, nome, barra e contagem `feitas/total`.
fn view_project_chip<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    project: &'a Project,
    tint: Color,
    active: bool,
    on_press: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let tasks = state.tasks.iter().filter(|task| {
        task.project_links
            .iter()
            .any(|link| link.project_id == project.id)
    });
    let (mut done, mut total) = (0_u16, 0_u16);
    for task in tasks {
        total = total.saturating_add(1);
        if task.status == TaskStatus::Done {
            done = done.saturating_add(1);
        }
    }
    let (ink, soft) = if active {
        (theme.on_accent, theme.on_accent)
    } else {
        (theme.text_primary, theme.text_muted)
    };
    let body = row![
        color_dot(if active { theme.on_accent } else { tint }),
        shaped_text(
            project.title.as_str(),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_MEDIUM,
            ink
        ),
        mini_progress(f32::from(done) / f32::from(total.max(1)), tint, theme),
        shaped_text(
            format!("{done}/{total}"),
            theme.fs(FONT_SIZE_XS),
            FONT_MONO,
            soft
        ),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    button(body)
        .on_press(on_press)
        .padding([5.0, 11.0])
        .style(move |_, status| theme.pill_button_style(active, status))
        .into()
}

fn view_period_navigation<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    today: NaiveDate,
    theme: EstudyTheme,
    map_msg: &impl Fn(ProjectsMessage) -> Message,
) -> Element<'a, Message> {
    let note = |text: String| label(text, theme.fs(FONT_SIZE_BASE), theme.text_muted);
    match state.view_mode {
        TasksViewMode::Week => {
            let end = state.week_start + Duration::days(6);
            let label = day_range(state.week_start, end);
            let away_from_current = today < state.week_start || today > end;
            let mut items = row![
                nav_arrow_btn(
                    Icon::ChevronLeft,
                    map_msg(ProjectsMessage::ShiftWeek(-1)),
                    theme,
                ),
                shaped_text(
                    label,
                    theme.fs(FONT_SIZE_MD),
                    FONT_SANS_MEDIUM,
                    theme.text_primary
                ),
                nav_arrow_btn(
                    Icon::ChevronRight,
                    map_msg(ProjectsMessage::ShiftWeek(1)),
                    theme,
                ),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center);

            if away_from_current {
                items = items.push(
                    button(shaped_text(
                        "Esta semana",
                        theme.fs(FONT_SIZE_XS),
                        FONT_SANS_SEMIBOLD,
                        theme.accent,
                    ))
                    .on_press(map_msg(ProjectsMessage::JumpToWeekOf(today)))
                    .padding([4.0, 10.0])
                    .style(move |_, status| theme.ghost_button_style(status)),
                );
            }
            items.into()
        }
        TasksViewMode::Calendar => {
            let m_name = month_name_pt(state.calendar_month);
            let mut chars = m_name.chars();
            let cap = chars.next().map_or_else(String::new, |first| {
                format!("{}{}", first.to_uppercase(), chars.as_str())
            });
            let label = format!("{cap} de {}", state.calendar_year);
            let away_from_month =
                today.year() != state.calendar_year || today.month() != state.calendar_month;

            let mut items = row![
                nav_arrow_btn(
                    Icon::ChevronLeft,
                    map_msg(ProjectsMessage::ShiftCalendarMonth(-1)),
                    theme,
                ),
                shaped_text(
                    label,
                    theme.fs(FONT_SIZE_MD),
                    FONT_SANS_MEDIUM,
                    theme.text_primary
                ),
                nav_arrow_btn(
                    Icon::ChevronRight,
                    map_msg(ProjectsMessage::ShiftCalendarMonth(1)),
                    theme,
                ),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center);

            if away_from_month {
                items = items.push(
                    button(shaped_text(
                        "Hoje",
                        theme.fs(FONT_SIZE_XS),
                        FONT_SANS_SEMIBOLD,
                        theme.accent,
                    ))
                    .on_press(map_msg(ProjectsMessage::JumpToWeekOf(today)))
                    .padding([4.0, 10.0])
                    .style(move |_, status| theme.ghost_button_style(status)),
                );
            }
            items.into()
        }
        TasksViewMode::Kanban => note("Quadro por etapa".to_string()),
        TasksViewMode::Routine => note("Vale para toda semana".to_string()),
        TasksViewMode::Review => {
            let monday = week_in_review(today);
            let last = monday + Duration::days(6);
            note(day_range(monday, last))
        }
    }
}

fn nav_arrow_btn<'a, Message: Clone + 'a>(
    icon: Icon,
    on_press: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    button(icon_svg(icon, 16.0, theme.text_primary))
        .on_press(on_press)
        .padding(6.0)
        .style(move |_, status| theme.subtle_button_style(status))
        .into()
}

/// Cartão tátil de tarefa com check circular `○ -> ✓`, foco em 1 clique `▶`, clique direito e Drag & Drop.
pub fn view_task_card<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    task: &'a Task,
    today: NaiveDate,
    theme: EstudyTheme,
    map_msg: &impl Fn(ProjectsMessage) -> Message,
) -> Element<'a, Message> {
    let is_done = task.status == TaskStatus::Done;
    let is_being_dragged = state.dragging_task_id.as_ref() == Some(&task.id);

    let radio_circle = radio_check_circle(
        is_done,
        CategoryColor::Sage.solid(theme),
        18.0,
        map_msg(ProjectsMessage::ToggleTaskDone(task.id)),
        theme,
    );

    let title_el: Element<'a, Message> = if is_done {
        strikethrough_text(
            task.title.as_str(),
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_SEMIBOLD,
            theme.text_muted,
        )
    } else {
        shaped_text(
            task.title.as_str(),
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        )
        .into()
    };

    let title_btn = mouse_area(container(title_el).width(Length::Fill))
        .on_press(map_msg(ProjectsMessage::PointerDownTask(task.id)))
        .on_release(map_msg(ProjectsMessage::ReleaseTitle(task.id)))
        .interaction(Interaction::Pointer);

    let mut top_row = row![radio_circle, title_btn]
        .spacing(SPACE_2)
        .align_y(Alignment::Start);

    if !is_done {
        top_row = top_row.push(
            button(icon_svg(Icon::Play, 13.0, theme.accent))
                .on_press(map_msg(ProjectsMessage::StartFocusForTask(task.id)))
                .padding(3.0)
                .style(move |_, status| theme.subtle_button_style(status)),
        );
    }

    let mut card_col = column![top_row].spacing(6.0);
    if let Some(pills_row) = view_task_card_pills(task, today, theme, map_msg) {
        card_col = card_col.push(pills_row);
    }
    card_col = card_col.push(view_task_card_footer(state, task, today, theme));

    let card_surface = container(card_col)
        .padding([10.0, 12.0])
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(
                Color {
                    a: if is_being_dragged {
                        0.45
                    } else if is_done {
                        0.72
                    } else {
                        1.0
                    },
                    ..theme.card
                }
                .into(),
            ),
            border: Border {
                color: if is_being_dragged {
                    theme.accent
                } else {
                    theme.border_subtle
                },
                width: 1.0,
                radius: RADIUS_CONTROL.into(),
            },
            shadow: theme.card_style().shadow,
            snap: true,
            ..container::Style::default()
        });

    mouse_area(card_surface)
        .on_press(map_msg(ProjectsMessage::PointerDownTask(task.id)))
        .on_release(map_msg(ProjectsMessage::DropTask))
        .on_right_press(map_msg(ProjectsMessage::OpenContextMenu(task.id)))
        .into()
}

fn view_task_card_pills<'a, Message: Clone + 'a>(
    task: &'a Task,
    today: NaiveDate,
    theme: EstudyTheme,
    map_msg: &impl Fn(ProjectsMessage) -> Message,
) -> Option<Element<'a, Message>> {
    let is_done = task.status == TaskStatus::Done;
    let mut pills_row = row![].spacing(5.0).align_y(Alignment::Center);
    let mut has_pill = false;
    if task.status == TaskStatus::InProgress {
        pills_row = pills_row.push(task_status_pill(
            task.status,
            map_msg(ProjectsMessage::CycleTaskStatus(task.id)),
            theme,
        ));
        has_pill = true;
    }

    if !is_done
        && let Some(task_date) = task.planned_day()
        && task_date < today
    {
        let label = if task_date == today - Duration::days(1) {
            "ONTEM"
        } else {
            "ATRASADA"
        };
        pills_row = pills_row.push(overdue_pill(label, theme));
        has_pill = true;
    }

    has_pill.then(|| pills_row.wrap().vertical_spacing(4.0).into())
}

fn view_task_card_footer<'a, Message: 'a>(
    state: &'a ProjectsState,
    task: &'a Task,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let (done_chk, total_chk) = task.checklist_progress();
    let mut footer_row = row![].spacing(6.0).align_y(Alignment::Center);
    if total_chk > 0 {
        footer_row = footer_row.push(
            row![
                icon_svg(Icon::CheckSquare, 12.0, theme.text_muted),
                shaped_text(
                    format!("{done_chk}/{total_chk}"),
                    theme.fs(FONT_SIZE_XS),
                    FONT_MONO,
                    theme.text_muted,
                ),
            ]
            .spacing(3.0)
            .align_y(Alignment::Center),
        );
    }
    if let Some((due, close)) = deadline_label(task, today) {
        let ink = if close {
            CategoryColor::Terracotta.solid(theme)
        } else {
            theme.text_muted
        };
        footer_row = footer_row.push(
            row![
                icon_svg(Icon::Flag, 12.0, ink),
                shaped_text(due, theme.fs(FONT_SIZE_XS), FONT_SANS, ink),
            ]
            .spacing(3.0)
            .align_y(Alignment::Center),
        );
    }
    if let Some(proj_el) = project_tag_inline(state, task, theme) {
        footer_row = footer_row.push(proj_el);
    }
    footer_row = footer_row.push(
        container(illustrated_svg_themed(
            priority_illustrated_icon(task.priority),
            16.0,
            theme,
        ))
        .align_x(Alignment::End)
        .width(Length::Fill),
    );
    footer_row.into()
}

fn overdue_pill<'a, Message: 'a>(label: &'static str, theme: EstudyTheme) -> Element<'a, Message> {
    let tint = CategoryColor::Terracotta.solid(theme);
    container(
        row![
            icon_svg(Icon::Clock, 11.0, tint),
            shaped_text(label, theme.fs(10.5), FONT_SANS_SEMIBOLD, tint),
        ]
        .spacing(4.0)
        .align_y(Alignment::Center),
    )
    .padding([3.0, 7.0])
    .style(move |_| container::Style {
        background: Some(Color { a: 0.14, ..tint }.into()),
        border: Border {
            color: Color { a: 0.30, ..tint },
            width: 1.0,
            radius: RADIUS_PILL.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn task_status_pill<'a, Message: Clone + 'a>(
    status: TaskStatus,
    on_press: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let (status_label, status_tint) = task_status_visual(status, theme);
    button(
        row![
            color_dot(status_tint),
            shaped_text(
                status_label,
                theme.fs(11.0),
                FONT_SANS_SEMIBOLD,
                status_tint
            ),
        ]
        .spacing(5.0)
        .align_y(Alignment::Center),
    )
    .on_press(on_press)
    .padding([3.0, 9.0])
    .style(move |_, btn_status| button::Style {
        background: Some(
            Color {
                a: if matches!(btn_status, button::Status::Hovered) {
                    0.22
                } else {
                    0.13
                },
                ..status_tint
            }
            .into(),
        ),
        text_color: status_tint,
        border: Border {
            radius: RADIUS_PILL.into(),
            ..Border::default()
        },
        ..button::Style::default()
    })
    .into()
}

fn view_kanban_board<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    today: NaiveDate,
    window_width: f32,
    theme: EstudyTheme,
    map_msg: impl Fn(ProjectsMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let tasks = state.filtered_tasks();
    let use_horizontal_scroll = window_width < 1040.0;
    let mut columns_row = row![].spacing(SPACE_3).height(Length::Fill);
    if !use_horizontal_scroll {
        columns_row = columns_row.width(Length::Fill);
    }

    for status in TaskStatus::ALL {
        let col_tasks: Vec<&Task> = tasks
            .iter()
            .copied()
            .filter(|t| t.status == status)
            .collect();
        let target = DragTarget::KanbanStatus(status);
        let is_hovered =
            state.dragging_task_id.is_some() && state.hovered_drop_target == Some(target);
        let (_, status_tint) = task_status_visual(status, theme);

        let mut cards_col = column![].spacing(SPACE_2);
        for task in &col_tasks {
            cards_col = cards_col.push(view_task_card(state, task, today, theme, &map_msg));
        }
        cards_col = cards_col.push(view_kanban_inline_footer(
            state,
            status,
            theme,
            map_msg.clone(),
        ));

        let col_box = soft_surface(
            column![
                row![
                    color_dot(status_tint),
                    shaped_text(
                        status.label(),
                        theme.heading_size(FONT_SIZE_MD),
                        theme.heading_font(),
                        theme.text_primary,
                    ),
                    container(shaped_text(
                        format!("{}", col_tasks.len()),
                        theme.fs(FONT_SIZE_XS),
                        FONT_MONO,
                        theme.text_muted,
                    ))
                    .align_x(Alignment::End)
                    .width(Length::Fill),
                ]
                .spacing(6.0)
                .align_y(Alignment::Center),
                hairline_divider(theme),
                scrollable(cards_col).height(Length::Fill),
            ]
            .spacing(SPACE_2),
            theme,
        )
        .padding(SPACE_3)
        .width(if use_horizontal_scroll {
            Length::Fixed(256.0)
        } else {
            Length::FillPortion(1)
        })
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(
                if is_hovered {
                    theme.accent_subtle
                } else {
                    theme.surface_soft
                }
                .into(),
            ),
            border: Border {
                color: if is_hovered {
                    theme.accent
                } else {
                    theme.border_subtle
                },
                width: if is_hovered { 1.5 } else { 1.0 },
                radius: RADIUS_CARD.into(),
            },
            ..container::Style::default()
        });

        columns_row = columns_row.push(
            mouse_area(col_box)
                .on_enter(map_msg(ProjectsMessage::HoverDropTarget(Some(target))))
                .on_release(map_msg(ProjectsMessage::DropTask)),
        );
    }

    if use_horizontal_scroll {
        scrollable(columns_row)
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(6).scroller_width(6),
            ))
            .style(move |_, status| theme.subtle_scrollbar_style(status))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        columns_row.into()
    }
}

fn view_kanban_inline_footer<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    status: TaskStatus,
    theme: EstudyTheme,
    map_msg: impl Fn(ProjectsMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    if let Some((draft_status, draft_text)) = &state.inline_kanban_draft
        && *draft_status == status
    {
        let on_input = map_msg.clone();
        return row![
            text_input("Nova tarefa... (Enter)", draft_text)
                .id(DRAFT_FIELD)
                .on_input(move |v| on_input(ProjectsMessage::InlineKanbanDraftChanged(v)))
                .on_submit(map_msg(ProjectsMessage::SubmitInlineKanbanDraft))
                .padding([6.0, 9.0])
                .size(theme.fs(FONT_SIZE_SM))
                .width(Length::Fill)
                .style(move |_, s| theme.soft_input_style(s)),
            button(icon_svg(Icon::X, 13.0, theme.text_muted))
                .on_press(map_msg(ProjectsMessage::CloseInlineKanbanDraft))
                .padding(4.0)
                .style(move |_, s| theme.subtle_button_style(s)),
        ]
        .spacing(4.0)
        .align_y(Alignment::Center)
        .into();
    }

    button(
        row![
            icon_svg(Icon::Plus, 14.0, theme.text_muted),
            shaped_text(
                "Adicionar tarefa",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_MEDIUM,
                theme.text_muted,
            ),
        ]
        .spacing(5.0)
        .align_y(Alignment::Center),
    )
    .on_press(map_msg(ProjectsMessage::OpenInlineKanbanDraft(status)))
    .width(Length::Fill)
    .padding([6.0, 8.0])
    .style(move |_, s| theme.subtle_button_style(s))
    .into()
}

/// Ícone ilustrado colorido correspondente ao período do dia.
#[must_use]
pub const fn turn_illustrated_icon(turn: TaskTurn) -> IllustratedIcon {
    match turn {
        TaskTurn::Anytime => IllustratedIcon::TurnAnytime,
        TaskTurn::Morning => IllustratedIcon::TurnMorning,
        TaskTurn::Afternoon => IllustratedIcon::TurnAfternoon,
        TaskTurn::Evening => IllustratedIcon::TurnEvening,
    }
}

/// Ícone ilustrado colorido correspondente à prioridade da tarefa.
#[must_use]
pub const fn priority_illustrated_icon(priority: TaskPriority) -> IllustratedIcon {
    match priority {
        TaskPriority::Low => IllustratedIcon::PriorityLow,
        TaskPriority::Medium => IllustratedIcon::PriorityMedium,
        TaskPriority::High => IllustratedIcon::PriorityHigh,
        TaskPriority::Urgent => IllustratedIcon::PriorityUrgent,
    }
}

pub(super) fn turn_label_color(turn: TaskTurn, theme: EstudyTheme) -> Color {
    match turn {
        TaskTurn::Anytime => theme.text_muted,
        TaskTurn::Morning => CategoryColor::Ochre.solid(theme),
        TaskTurn::Afternoon => CategoryColor::Terracotta.solid(theme),
        TaskTurn::Evening => CategoryColor::Lavender.solid(theme),
    }
}
