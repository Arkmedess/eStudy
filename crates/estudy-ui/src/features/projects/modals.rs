//! Modais previsíveis da tela de Tarefas: `Nova/Editar Tarefa` (multi-linha real), `Novo Projeto`, `Card do Dia` e `Menu de Contexto`.

use chrono::{Datelike, Duration, NaiveDate};
use estudy_domain::{Task, TaskPriority, TaskStatus, TaskTurn, classify_task_turn};
use estudy_ui_kit::widgets::{
    color_dot, hairline_divider, icon_svg, illustrated_svg_themed, modal_surface,
    radio_check_circle, shaped_text, soft_surface, strikethrough_text,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SERIF, FONT_SERIF_ITALIC, FONT_SERIF_MEDIUM, FONT_SIZE_2XL, FONT_SIZE_BASE, FONT_SIZE_LG,
    FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XL, FONT_SIZE_XS, Icon, RADIUS_CARD, RADIUS_CONTROL,
    RADIUS_PANEL, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_5,
};
use iced::widget::{
    button, column, container, mouse_area, opaque, row, scrollable, stack, text, text_editor,
    text_input,
};
use iced::{Alignment, Border, Color, Element, Length};

use super::state::{
    ContextSubmenu, ProjectsMessage, ProjectsState, TaskContextMenu, TaskModalMode, TaskModalState,
    extract_task_date, project_color_index,
};
use super::view::{priority_illustrated_icon, turn_illustrated_icon, weekday_full_pt};

/// Renderiza o modal central estruturado de criação/edição de tarefa (com `text_editor` multi-linha real).
#[allow(clippy::too_many_lines)]
pub fn view_task_modal<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    modal: &'a TaskModalState,
    today: NaiveDate,
    theme: EstudyTheme,
    map_msg: impl Fn(ProjectsMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let header_title = match modal.mode {
        TaskModalMode::Create => "Nova tarefa",
        TaskModalMode::Edit(_) => "Editar tarefa",
    };

    let close_btn = button(icon_svg(Icon::X, 16.0, theme.text_muted))
        .on_press(map_msg(ProjectsMessage::CloseTaskModal))
        .padding(SPACE_1)
        .style(move |_, status| theme.subtle_button_style(status));

    let header = row![
        shaped_text(
            header_title,
            FONT_SIZE_LG,
            FONT_SANS_SEMIBOLD,
            theme.text_primary
        ),
        container(close_btn)
            .align_x(Alignment::End)
            .width(Length::Fill),
    ]
    .align_y(Alignment::Center);

    let on_title = map_msg.clone();
    let title_input = text_input("O que precisa ser feito?", &modal.title)
        .on_input(move |v| on_title(ProjectsMessage::ModalTitleChanged(v)))
        .on_submit(map_msg(ProjectsMessage::SaveTaskModal))
        .padding([SPACE_2, SPACE_3])
        .size(FONT_SIZE_XL)
        .font(FONT_SERIF_MEDIUM)
        .style(move |_, status| theme.soft_input_style(status));

    let on_notes = map_msg.clone();
    let notes_box = text_editor(&modal.notes_content)
        .placeholder("Notas: escreva à vontade (o Enter pula linha)")
        .on_action(move |action| on_notes(ProjectsMessage::ModalNotesAction(action)))
        .height(Length::Fixed(96.0))
        .padding(SPACE_3)
        .size(FONT_SIZE_BASE)
        .font(FONT_SANS)
        .style(move |_, status| editor_soft_style(theme, status));

    let checklist_block = view_modal_checklist(modal, theme, map_msg.clone());
    let properties_block = view_modal_properties(state, modal, today, theme, map_msg.clone());

    let mut body = column![
        header,
        hairline_divider(theme),
        title_input,
        notes_box,
        checklist_block,
        hairline_divider(theme),
        properties_block,
    ]
    .spacing(SPACE_3);

    if let Some(notice) = &modal.notice {
        body = body.push(shaped_text(
            notice.as_str(),
            FONT_SIZE_SM,
            FONT_SANS_MEDIUM,
            theme.danger,
        ));
    }

    let cancel_save = row![
        button(shaped_text(
            "Cancelar",
            FONT_SIZE_BASE,
            FONT_SANS_MEDIUM,
            theme.text_primary,
        ))
        .on_press(map_msg(ProjectsMessage::CloseTaskModal))
        .padding([8.0, 16.0])
        .style(move |_, status| theme.ghost_button_style(status)),
        button(shaped_text(
            "Salvar",
            FONT_SIZE_BASE,
            FONT_SANS_SEMIBOLD,
            theme.on_accent,
        ))
        .on_press(map_msg(ProjectsMessage::SaveTaskModal))
        .padding([8.0, 20.0])
        .style(move |_, status| theme.primary_button_style(status)),
    ]
    .spacing(SPACE_2);

    let mut footer_row = row![].spacing(SPACE_2).align_y(Alignment::Center);
    if let TaskModalMode::Edit(task_id) = &modal.mode {
        footer_row = footer_row.push(
            button(
                row![
                    icon_svg(Icon::Trash2, 15.0, theme.danger),
                    shaped_text("Excluir", FONT_SIZE_SM, FONT_SANS_MEDIUM, theme.danger),
                ]
                .spacing(6.0)
                .align_y(Alignment::Center),
            )
            .on_press(map_msg(ProjectsMessage::DeleteTask(task_id.clone())))
            .padding([8.0, 12.0])
            .style(move |_, status| theme.subtle_button_style(status)),
        );
    }
    footer_row = footer_row.push(
        container(cancel_save)
            .align_x(Alignment::End)
            .width(Length::Fill),
    );

    body = body.push(footer_row);
    modal_surface(
        scrollable(body).height(Length::Shrink),
        540.0,
        map_msg(ProjectsMessage::CloseTaskModal),
        theme,
    )
}

/// Modal compacto para criar um novo projeto com nome e cor semântica.
pub fn view_create_project_modal<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    theme: EstudyTheme,
    map_msg: impl Fn(ProjectsMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let close_btn = button(icon_svg(Icon::X, 16.0, theme.text_muted))
        .on_press(map_msg(ProjectsMessage::ToggleCreateProjectModal))
        .padding(SPACE_1)
        .style(move |_, status| theme.subtle_button_style(status));

    let header = row![
        shaped_text(
            "Novo projeto",
            FONT_SIZE_LG,
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
        container(close_btn)
            .align_x(Alignment::End)
            .width(Length::Fill),
    ]
    .align_y(Alignment::Center);

    let on_title = map_msg.clone();
    let title_input = text_input(
        "Nome do projeto (ex.: Concurso, TCC)...",
        &state.new_project_title,
    )
    .on_input(move |val| on_title(ProjectsMessage::NewProjectTitleChanged(val)))
    .on_submit(map_msg(ProjectsMessage::CreateProject))
    .padding([SPACE_2, SPACE_3])
    .size(FONT_SIZE_MD)
    .style(move |_, status| theme.soft_input_style(status));

    let color_row = view_project_color_picker(state.new_project_color_idx, theme, &map_msg);

    let footer = container(
        row![
            button(shaped_text(
                "Cancelar",
                FONT_SIZE_BASE,
                FONT_SANS_MEDIUM,
                theme.text_primary,
            ))
            .on_press(map_msg(ProjectsMessage::ToggleCreateProjectModal))
            .padding([8.0, 14.0])
            .style(move |_, status| theme.ghost_button_style(status)),
            button(shaped_text(
                "Criar projeto",
                FONT_SIZE_BASE,
                FONT_SANS_SEMIBOLD,
                theme.on_accent,
            ))
            .on_press(map_msg(ProjectsMessage::CreateProject))
            .padding([8.0, 18.0])
            .style(move |_, status| theme.primary_button_style(status)),
        ]
        .spacing(SPACE_2),
    )
    .align_x(Alignment::End)
    .width(Length::Fill);

    modal_surface(
        column![
            header,
            hairline_divider(theme),
            title_input,
            column![
                shaped_text(
                    "Cor do projeto",
                    FONT_SIZE_SM,
                    FONT_SANS_MEDIUM,
                    theme.text_muted
                ),
                color_row,
            ]
            .spacing(SPACE_2),
            footer,
        ]
        .spacing(SPACE_3),
        420.0,
        map_msg(ProjectsMessage::ToggleCreateProjectModal),
        theme,
    )
}

fn view_project_color_picker<'a, Message: Clone + 'a>(
    selected_idx: usize,
    theme: EstudyTheme,
    map_msg: &impl Fn(ProjectsMessage) -> Message,
) -> Element<'a, Message> {
    let mut color_row = row![].spacing(SPACE_2).align_y(Alignment::Center);
    for (idx, cat) in CategoryColor::ALL.iter().enumerate() {
        let selected = selected_idx == idx;
        let solid = cat.solid(theme);
        color_row = color_row.push(
            button(if selected {
                icon_svg(Icon::Check, 14.0, theme.on_accent)
            } else {
                container(text("").size(1))
                    .width(Length::Fixed(14.0))
                    .height(Length::Fixed(14.0))
                    .into()
            })
            .on_press(map_msg(ProjectsMessage::NewProjectColorSelected(idx)))
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0))
            .padding(0.0)
            .style(move |_, _| button::Style {
                background: Some(solid.into()),
                border: Border {
                    color: if selected {
                        theme.text_primary
                    } else {
                        Color::TRANSPARENT
                    },
                    width: if selected { 2.0 } else { 0.0 },
                    radius: RADIUS_PILL.into(),
                },
                ..button::Style::default()
            }),
        );
    }
    color_row.into()
}

fn view_modal_checklist<'a, Message: Clone + 'a>(
    modal: &'a TaskModalState,
    theme: EstudyTheme,
    map_msg: impl Fn(ProjectsMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let done_count = modal.checklist.iter().filter(|i| i.done).count();
    let total = modal.checklist.len();

    let top = row![
        shaped_text(
            "Checklist",
            FONT_SIZE_SM,
            FONT_SANS_SEMIBOLD,
            theme.text_primary
        ),
        container(shaped_text(
            format!("{done_count} de {total}"),
            FONT_SIZE_XS,
            FONT_MONO,
            theme.text_muted,
        ))
        .align_x(Alignment::End)
        .width(Length::Fill),
    ]
    .align_y(Alignment::Center);

    let mut items = column![].spacing(4.0);
    for item in &modal.checklist {
        let label_el: Element<'a, Message> = if item.done {
            strikethrough_text(
                item.title.as_str(),
                FONT_SIZE_BASE,
                FONT_SANS,
                theme.text_muted,
            )
        } else {
            shaped_text(
                item.title.as_str(),
                FONT_SIZE_BASE,
                FONT_SANS,
                theme.text_primary,
            )
            .into()
        };

        items = items.push(
            row![
                radio_check_circle(
                    item.done,
                    theme.success,
                    18.0,
                    map_msg(ProjectsMessage::ModalToggleChecklistItem(item.id.clone())),
                    theme,
                ),
                button(label_el)
                    .on_press(map_msg(ProjectsMessage::ModalToggleChecklistItem(
                        item.id.clone(),
                    )))
                    .width(Length::Fill)
                    .padding([4.0, 6.0])
                    .style(move |_, status| theme.subtle_button_style(status)),
                button(icon_svg(Icon::X, 14.0, theme.text_muted))
                    .on_press(map_msg(ProjectsMessage::ModalRemoveChecklistItem(
                        item.id.clone(),
                    )))
                    .padding(4.0)
                    .style(move |_, status| theme.subtle_button_style(status)),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }

    let on_input = map_msg.clone();
    let add_row = row![
        text_input(
            "+ Adicionar item (Enter adiciona)",
            &modal.new_checklist_title
        )
        .on_input(move |v| on_input(ProjectsMessage::ModalChecklistInputChanged(v)))
        .on_submit(map_msg(ProjectsMessage::ModalAddChecklistItem))
        .padding([6.0, 10.0])
        .size(FONT_SIZE_SM)
        .style(move |_, status| theme.soft_input_style(status)),
    ];

    column![top, items, add_row].spacing(6.0).into()
}

#[allow(clippy::too_many_lines)]
fn view_modal_properties<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    modal: &'a TaskModalState,
    today: NaiveDate,
    theme: EstudyTheme,
    map_msg: impl Fn(ProjectsMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let statuses = [
        (TaskStatus::Todo, "Falta fazer"),
        (TaskStatus::InProgress, "Fazendo"),
        (TaskStatus::Done, "Concluído"),
    ];
    let mut status_pills = row![].spacing(6.0);
    for (st, label) in statuses {
        status_pills = status_pills.push(choice_chip(
            label,
            modal.status == st,
            map_msg(ProjectsMessage::ModalSetStatus(st)),
            theme,
        ));
    }

    let priorities = [
        (TaskPriority::Low, "Baixa"),
        (TaskPriority::Medium, "Média"),
        (TaskPriority::High, "Alta"),
        (TaskPriority::Urgent, "Urgente"),
    ];
    let mut prio_pills = row![].spacing(6.0);
    for (p, label) in priorities {
        prio_pills = prio_pills.push(choice_chip(
            label,
            modal.priority == p,
            map_msg(ProjectsMessage::ModalSetPriority(p)),
            theme,
        ));
    }

    let has_date_btn = choice_chip(
        if modal.has_date {
            "Agendada"
        } else {
            "Sem dia"
        },
        modal.has_date,
        map_msg(ProjectsMessage::ModalToggleHasDate),
        theme,
    );

    let mut rows = column![
        prop_row(
            "Status",
            status_pills.wrap().vertical_spacing(6.0).into(),
            theme
        ),
        prop_row(
            "Prioridade",
            prio_pills.wrap().vertical_spacing(6.0).into(),
            theme
        ),
        prop_row("Tem dia", has_date_btn, theme),
    ]
    .spacing(SPACE_2);

    if modal.has_date {
        let date_chips = row![
            button(icon_svg(Icon::ChevronLeft, 14.0, theme.text_muted))
                .on_press(map_msg(ProjectsMessage::ModalShiftDate(-1)))
                .padding(4.0)
                .style(move |_, status| theme.subtle_button_style(status)),
            shaped_text(
                format!(
                    "{:02}/{:02}/{}",
                    modal.date.day(),
                    modal.date.month(),
                    modal.date.year()
                ),
                FONT_SIZE_SM,
                FONT_MONO,
                theme.text_primary,
            ),
            button(icon_svg(Icon::ChevronRight, 14.0, theme.text_muted))
                .on_press(map_msg(ProjectsMessage::ModalShiftDate(1)))
                .padding(4.0)
                .style(move |_, status| theme.subtle_button_style(status)),
            choice_chip(
                "Hoje",
                modal.date == today,
                map_msg(ProjectsMessage::ModalSetDate(today)),
                theme,
            ),
            choice_chip(
                "Amanhã",
                modal.date == today + Duration::days(1),
                map_msg(ProjectsMessage::ModalSetDate(today + Duration::days(1))),
                theme,
            ),
            choice_chip(
                "+1 semana",
                modal.date == today + Duration::days(7),
                map_msg(ProjectsMessage::ModalSetDate(today + Duration::days(7))),
                theme,
            ),
        ]
        .spacing(6.0)
        .align_y(Alignment::Center)
        .wrap()
        .vertical_spacing(6.0);

        let mut turn_pills = row![].spacing(6.0);
        for turn in TaskTurn::ALL {
            turn_pills = turn_pills.push(choice_chip(
                turn.label(),
                modal.turn == turn,
                map_msg(ProjectsMessage::ModalSetTurn(turn)),
                theme,
            ));
        }

        rows = rows
            .push(prop_row("Dia", date_chips.into(), theme))
            .push(prop_row(
                "Período",
                turn_pills.wrap().vertical_spacing(6.0).into(),
                theme,
            ));
    }

    let mut proj_pills = row![choice_chip(
        "Nenhum",
        modal.project_id.is_none(),
        map_msg(ProjectsMessage::ModalSetProject(None)),
        theme,
    )]
    .spacing(6.0);
    for proj in &state.projects {
        let active = modal.project_id.as_ref() == Some(&proj.id);
        proj_pills = proj_pills.push(choice_chip(
            &proj.title,
            active,
            map_msg(ProjectsMessage::ModalSetProject(Some(proj.id.clone()))),
            theme,
        ));
    }
    rows = rows.push(prop_row(
        "Projeto",
        proj_pills.wrap().vertical_spacing(6.0).into(),
        theme,
    ));

    rows.into()
}

fn prop_row<'a, Message: 'a>(
    label: &'static str,
    control: Element<'a, Message>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    row![
        container(shaped_text(
            label,
            FONT_SIZE_SM,
            FONT_SANS_MEDIUM,
            theme.text_muted,
        ))
        .width(Length::Fixed(86.0)),
        container(control)
            .align_x(Alignment::End)
            .width(Length::Fill),
    ]
    .align_y(Alignment::Center)
    .into()
}

fn choice_chip<'a, Message: Clone + 'a>(
    label: &'a str,
    active: bool,
    on_press: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let fg = if active {
        theme.on_accent
    } else {
        theme.text_primary
    };
    button(shaped_text(label, FONT_SIZE_XS, FONT_SANS_MEDIUM, fg))
        .on_press(on_press)
        .padding([5.0, 11.0])
        .style(move |_, status| {
            if active {
                theme.primary_button_style(status)
            } else {
                theme.ghost_button_style(status)
            }
        })
        .into()
}

/// Renderiza o Card do Dia ao clicar em uma célula do modo Calendário.
pub fn view_day_peek_modal<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    date: NaiveDate,
    theme: EstudyTheme,
    map_msg: impl Fn(ProjectsMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let header = view_day_peek_header(date, theme, &map_msg);

    let day_tasks: Vec<&Task> = state
        .filtered_tasks()
        .into_iter()
        .filter(|t| extract_task_date(t) == Some(date))
        .collect();

    let mut groups = column![].spacing(SPACE_3);
    if day_tasks.is_empty() {
        groups = groups.push(
            soft_surface(
                shaped_text(
                    "Nenhuma tarefa marcada para este dia ainda.",
                    FONT_SIZE_BASE,
                    FONT_SANS,
                    theme.text_muted,
                ),
                theme,
            )
            .padding(SPACE_4)
            .width(Length::Fill),
        );
    } else {
        for turn in TaskTurn::ALL {
            let in_turn: Vec<&Task> = day_tasks
                .iter()
                .copied()
                .filter(|t| {
                    classify_task_turn(t.start_at.as_deref(), t.due_at.as_deref(), t.priority)
                        == turn
                })
                .collect();
            if in_turn.is_empty() {
                continue;
            }
            groups = groups.push(view_day_peek_turn_group(turn, &in_turn, theme, &map_msg));
        }
    }

    let add_btn = button(
        container(
            row![
                icon_svg(Icon::Plus, 16.0, theme.text_primary),
                shaped_text(
                    "Nova tarefa neste dia",
                    FONT_SIZE_BASE,
                    FONT_SANS_MEDIUM,
                    theme.text_primary,
                ),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        )
        .center_x(Length::Fill)
        .width(Length::Fill),
    )
    .on_press(map_msg(ProjectsMessage::OpenCreateTaskModal {
        date: Some(date),
        turn: TaskTurn::Anytime,
    }))
    .width(Length::Fill)
    .padding([10.0, SPACE_3])
    .style(move |_, status| theme.ghost_button_style(status));

    modal_surface(
        column![
            header,
            hairline_divider(theme),
            scrollable(groups).height(Length::Shrink),
            add_btn
        ]
        .spacing(SPACE_3),
        460.0,
        map_msg(ProjectsMessage::CloseDayPeek),
        theme,
    )
}

fn view_day_peek_header<'a, Message: Clone + 'a>(
    date: NaiveDate,
    theme: EstudyTheme,
    map_msg: &impl Fn(ProjectsMessage) -> Message,
) -> Element<'a, Message> {
    let close_btn = button(icon_svg(Icon::X, 16.0, theme.text_muted))
        .on_press(map_msg(ProjectsMessage::CloseDayPeek))
        .padding(SPACE_1)
        .style(move |_, status| theme.subtle_button_style(status));

    let weekday_title = weekday_full_pt(date.weekday());
    let full_subtitle = format!(
        "{}, {} de {}",
        weekday_title.to_lowercase(),
        date.day(),
        month_name_pt(date.month())
    );

    row![
        column![
            text(weekday_title)
                .size(FONT_SIZE_2XL)
                .font(FONT_SERIF)
                .color(theme.text_primary)
                .shaping(text::Shaping::Advanced),
            text(full_subtitle)
                .size(FONT_SIZE_BASE)
                .font(FONT_SERIF_ITALIC)
                .color(theme.text_muted)
                .shaping(text::Shaping::Advanced),
        ]
        .spacing(2.0),
        container(close_btn)
            .align_x(Alignment::End)
            .width(Length::Fill),
    ]
    .align_y(Alignment::Start)
    .into()
}

fn view_day_peek_turn_group<'a, Message: Clone + 'a>(
    turn: TaskTurn,
    in_turn: &[&'a Task],
    theme: EstudyTheme,
    map_msg: &impl Fn(ProjectsMessage) -> Message,
) -> Element<'a, Message> {
    let mut turn_col = column![
        row![
            illustrated_svg_themed(turn_illustrated_icon(turn), 16.0, theme),
            shaped_text(
                turn.label().to_uppercase(),
                FONT_SIZE_XS,
                FONT_SANS_SEMIBOLD,
                theme.text_muted,
            ),
        ]
        .spacing(6.0)
        .align_y(Alignment::Center)
    ]
    .spacing(SPACE_2);

    for task in in_turn {
        let done = task.status == TaskStatus::Done;
        let title_el: Element<'a, Message> = if done {
            strikethrough_text(
                task.title.as_str(),
                FONT_SIZE_MD,
                FONT_SANS_MEDIUM,
                theme.text_muted,
            )
        } else {
            shaped_text(
                task.title.as_str(),
                FONT_SIZE_MD,
                FONT_SANS_MEDIUM,
                theme.text_primary,
            )
            .into()
        };

        turn_col = turn_col.push(
            soft_surface(
                row![
                    radio_check_circle(
                        done,
                        theme.success,
                        18.0,
                        map_msg(ProjectsMessage::ToggleTaskDone(task.id.clone())),
                        theme,
                    ),
                    button(title_el)
                        .on_press(map_msg(ProjectsMessage::OpenEditTaskModal(task.id.clone())))
                        .width(Length::Fill)
                        .padding([2.0, 4.0])
                        .style(move |_, status| theme.subtle_button_style(status)),
                    illustrated_svg_themed(priority_illustrated_icon(task.priority), 16.0, theme),
                ]
                .spacing(SPACE_2)
                .align_y(Alignment::Center),
                theme,
            )
            .padding([SPACE_2, SPACE_3]),
        );
    }
    turn_col.into()
}

/// Renderiza o Menu de Contexto flutuante exatamente na coordenada `(x, y)` do clique direito, clampado à janela real.
#[allow(clippy::too_many_lines)]
pub fn view_task_context_menu<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    menu: &'a TaskContextMenu,
    window_size: (f32, f32),
    theme: EstudyTheme,
    map_msg: impl Fn(ProjectsMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let task_id = menu.task_id.clone();
    let is_done = state
        .tasks
        .iter()
        .find(|t| t.id == task_id)
        .is_some_and(|t| t.status == TaskStatus::Done);

    let main_menu = container(
        column![
            ctx_btn(
                "Editar",
                false,
                map_msg(ProjectsMessage::OpenEditTaskModal(task_id.clone())),
                theme,
            ),
            ctx_btn(
                "Duplicar",
                false,
                map_msg(ProjectsMessage::DuplicateTask(task_id.clone())),
                theme,
            ),
            ctx_btn(
                if is_done { "Reabrir" } else { "Concluir" },
                false,
                map_msg(ProjectsMessage::ToggleTaskDone(task_id.clone())),
                theme,
            ),
            ctx_btn(
                "Iniciar foco (25m)",
                false,
                map_msg(ProjectsMessage::StartFocusForTask(task_id.clone())),
                theme,
            ),
            hairline_divider(theme),
            ctx_submenu_trigger(
                "Status",
                menu.submenu == Some(ContextSubmenu::Status),
                map_msg(ProjectsMessage::SetContextSubmenu(Some(
                    ContextSubmenu::Status,
                ))),
                theme,
            ),
            ctx_submenu_trigger(
                "Prioridade",
                menu.submenu == Some(ContextSubmenu::Priority),
                map_msg(ProjectsMessage::SetContextSubmenu(Some(
                    ContextSubmenu::Priority,
                ))),
                theme,
            ),
            ctx_submenu_trigger(
                "Período",
                menu.submenu == Some(ContextSubmenu::Turn),
                map_msg(ProjectsMessage::SetContextSubmenu(Some(
                    ContextSubmenu::Turn,
                ))),
                theme,
            ),
            ctx_submenu_trigger(
                "Dia",
                menu.submenu == Some(ContextSubmenu::Day),
                map_msg(ProjectsMessage::SetContextSubmenu(Some(
                    ContextSubmenu::Day,
                ))),
                theme,
            ),
            hairline_divider(theme),
            ctx_btn(
                "Excluir",
                true,
                map_msg(ProjectsMessage::DeleteTask(task_id.clone())),
                theme,
            ),
        ]
        .spacing(2.0),
    )
    .width(Length::Fixed(190.0))
    .padding(6.0)
    .style(move |_| theme.floating_menu_style());

    let safe_x = menu.x.clamp(16.0, (window_size.0 - 210.0).max(16.0));
    let safe_y = menu.y.clamp(16.0, (window_size.1 - 330.0).max(16.0));
    let open_sub_on_left = menu.submenu.is_some() && safe_x + 360.0 > window_size.0;

    let menu_cluster = if let Some(sub) = menu.submenu {
        let sub_box = view_context_submenu_box(sub, &task_id, theme, &map_msg);
        if open_sub_on_left {
            row![sub_box, main_menu]
                .spacing(6.0)
                .align_y(Alignment::Start)
        } else {
            row![main_menu, sub_box]
                .spacing(6.0)
                .align_y(Alignment::Start)
        }
    } else {
        row![main_menu].spacing(6.0).align_y(Alignment::Start)
    };

    let left_pad = if open_sub_on_left {
        (safe_x - 158.0).max(16.0)
    } else {
        safe_x
    };

    let backdrop = mouse_area(
        container(text("").size(1))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(map_msg(ProjectsMessage::CloseContextMenu))
    .on_right_press(map_msg(ProjectsMessage::CloseContextMenu));

    stack![
        backdrop,
        container(opaque(menu_cluster))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(iced::Padding {
                top: safe_y,
                right: 0.0,
                bottom: 0.0,
                left: left_pad,
            }),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn view_context_submenu_box<'a, Message: Clone + 'a>(
    sub: ContextSubmenu,
    task_id: &estudy_domain::EntityId,
    theme: EstudyTheme,
    map_msg: &impl Fn(ProjectsMessage) -> Message,
) -> Element<'a, Message> {
    let entries: Vec<(&'static str, ProjectsMessage)> = match sub {
        ContextSubmenu::Status => vec![
            (
                "Falta fazer",
                ProjectsMessage::MoveTaskStatus(task_id.clone(), TaskStatus::Todo),
            ),
            (
                "Fazendo",
                ProjectsMessage::MoveTaskStatus(task_id.clone(), TaskStatus::InProgress),
            ),
            (
                "Concluído",
                ProjectsMessage::MoveTaskStatus(task_id.clone(), TaskStatus::Done),
            ),
        ],
        ContextSubmenu::Priority => vec![
            (
                "Baixa",
                ProjectsMessage::ContextSetPriority(task_id.clone(), TaskPriority::Low),
            ),
            (
                "Média",
                ProjectsMessage::ContextSetPriority(task_id.clone(), TaskPriority::Medium),
            ),
            (
                "Alta",
                ProjectsMessage::ContextSetPriority(task_id.clone(), TaskPriority::High),
            ),
            (
                "Urgente",
                ProjectsMessage::ContextSetPriority(task_id.clone(), TaskPriority::Urgent),
            ),
        ],
        ContextSubmenu::Turn => TaskTurn::ALL
            .into_iter()
            .map(|turn| {
                (
                    turn.label(),
                    ProjectsMessage::ContextSetTurn(task_id.clone(), turn),
                )
            })
            .collect(),
        ContextSubmenu::Day => vec![
            (
                "Hoje",
                ProjectsMessage::ContextSetDayOffset(task_id.clone(), Some(0)),
            ),
            (
                "Amanhã",
                ProjectsMessage::ContextSetDayOffset(task_id.clone(), Some(1)),
            ),
            (
                "+1 semana",
                ProjectsMessage::ContextSetDayOffset(task_id.clone(), Some(7)),
            ),
            (
                "Sem dia",
                ProjectsMessage::ContextSetDayOffset(task_id.clone(), None),
            ),
        ],
    };

    let mut col = column![].spacing(2.0);
    for (label, msg) in entries {
        col = col.push(ctx_btn(label, false, map_msg(msg), theme));
    }

    container(col)
        .width(Length::Fixed(152.0))
        .padding(6.0)
        .style(move |_| theme.floating_menu_style())
        .into()
}

fn ctx_btn<'a, Message: Clone + 'a>(
    label: &'static str,
    destructive: bool,
    on_press: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    button(
        text(label)
            .size(FONT_SIZE_BASE)
            .font(FONT_SANS_MEDIUM)
            .shaping(text::Shaping::Advanced),
    )
    .on_press(on_press)
    .width(Length::Fill)
    .padding([6.0, 10.0])
    .style(move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        if hovered {
            button::Style {
                background: Some(
                    if destructive {
                        theme.danger
                    } else {
                        theme.accent
                    }
                    .into(),
                ),
                text_color: theme.on_accent,
                border: Border {
                    radius: 8.0.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            }
        } else {
            button::Style {
                background: None,
                text_color: if destructive {
                    theme.danger
                } else {
                    theme.text_primary
                },
                border: Border {
                    radius: 8.0.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            }
        }
    })
    .into()
}

fn ctx_submenu_trigger<'a, Message: Clone + 'a>(
    label: &'static str,
    open: bool,
    on_enter: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    mouse_area(
        button(
            row![
                text(label)
                    .size(FONT_SIZE_BASE)
                    .font(FONT_SANS_MEDIUM)
                    .shaping(text::Shaping::Advanced)
                    .width(Length::Fill),
                icon_svg(
                    Icon::ChevronRight,
                    14.0,
                    if open {
                        theme.on_accent
                    } else {
                        theme.text_muted
                    },
                ),
            ]
            .align_y(Alignment::Center),
        )
        .on_press(on_enter.clone())
        .width(Length::Fill)
        .padding([6.0, 10.0])
        .style(move |_, status| {
            if open || matches!(status, button::Status::Hovered | button::Status::Pressed) {
                button::Style {
                    background: Some(theme.accent.into()),
                    text_color: theme.on_accent,
                    border: Border {
                        radius: 8.0.into(),
                        ..Border::default()
                    },
                    ..button::Style::default()
                }
            } else {
                theme.subtle_button_style(status)
            }
        }),
    )
    .on_enter(on_enter)
    .into()
}

/// Estilo limpo para `text_editor` multi-linha alinhado aos tokens do tema.
#[must_use]
pub fn editor_soft_style(theme: EstudyTheme, status: text_editor::Status) -> text_editor::Style {
    let border_color = match status {
        text_editor::Status::Focused { .. } => theme.accent,
        text_editor::Status::Hovered => Color {
            a: 0.35,
            ..theme.text_muted
        },
        text_editor::Status::Active | text_editor::Status::Disabled => theme.border_subtle,
    };
    text_editor::Style {
        background: theme.surface_soft.into(),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: RADIUS_CONTROL.into(),
        },
        placeholder: theme.text_muted,
        value: theme.text_primary,
        selection: theme.accent_subtle,
    }
}

/// Nome completo do dia da semana em português a partir de uma data.
#[must_use]
pub fn weekday_full_pt_from_date(date: NaiveDate) -> &'static str {
    weekday_full_pt(date.weekday())
}

/// Nome do mês em português.
#[must_use]
pub const fn month_name_pt(month: u32) -> &'static str {
    match month {
        1 => "janeiro",
        2 => "fevereiro",
        3 => "março",
        4 => "abril",
        5 => "maio",
        6 => "junho",
        7 => "julho",
        8 => "agosto",
        9 => "setembro",
        10 => "outubro",
        11 => "novembro",
        _ => "dezembro",
    }
}

/// Indicador colorido de status de tarefa.
#[must_use]
pub fn task_status_visual(status: TaskStatus, theme: EstudyTheme) -> (&'static str, Color) {
    match status {
        TaskStatus::Backlog | TaskStatus::Todo => {
            ("FALTA FAZER", CategoryColor::Terracotta.solid(theme))
        }
        TaskStatus::InProgress => ("FAZENDO", CategoryColor::Lavender.solid(theme)),
        TaskStatus::Done => ("CONCLUÍDO", CategoryColor::Sage.solid(theme)),
    }
}

/// Auxiliar para exibir ponto colorido + nome do projeto num cartão.
pub fn project_tag_inline<'a, Message: 'a>(
    state: &'a ProjectsState,
    task: &'a Task,
    theme: EstudyTheme,
) -> Option<Element<'a, Message>> {
    let (idx, proj) = state.task_project_info(task)?;
    let color_idx = project_color_index(&proj.color_token, idx);
    let dot_color = CategoryColor::from_index(color_idx).solid(theme);
    Some(
        row![
            color_dot(dot_color),
            shaped_text(
                proj.title.as_str(),
                FONT_SIZE_XS,
                FONT_SANS_MEDIUM,
                theme.text_muted,
            ),
        ]
        .spacing(5.0)
        .align_y(Alignment::Center)
        .into(),
    )
}

/// Superfície de cartão para fantasma de Drag & Drop flutuando sob o cursor.
pub fn view_drag_ghost<'a, Message: 'a>(
    state: &'a ProjectsState,
    window_size: (f32, f32),
    theme: EstudyTheme,
) -> Option<Element<'a, Message>> {
    let drag_id = state.dragging_task_id.as_ref()?;
    let task = state.tasks.iter().find(|t| &t.id == drag_id)?;
    let (x, y) = state.cursor_pos;

    let ghost_card = container(
        row![
            illustrated_svg_themed(priority_illustrated_icon(task.priority), 16.0, theme),
            shaped_text(
                task.title.as_str(),
                FONT_SIZE_BASE,
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .padding([SPACE_2, SPACE_3])
    .max_width(260.0)
    .style(move |_| container::Style {
        background: Some(
            Color {
                a: 0.95,
                ..theme.card
            }
            .into(),
        ),
        border: Border {
            color: theme.accent,
            width: 1.5,
            radius: RADIUS_CARD.into(),
        },
        shadow: theme.floating_menu_style().shadow,
        snap: true,
        ..container::Style::default()
    });

    Some(
        container(ghost_card)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(iced::Padding {
                top: (y + 12.0).clamp(8.0, (window_size.1 - 60.0).max(8.0)),
                right: 0.0,
                bottom: 0.0,
                left: (x + 12.0).clamp(8.0, (window_size.0 - 270.0).max(8.0)),
            })
            .into(),
    )
}

#[allow(dead_code)]
const _: f32 = RADIUS_PANEL + RADIUS_PILL + SPACE_5;
