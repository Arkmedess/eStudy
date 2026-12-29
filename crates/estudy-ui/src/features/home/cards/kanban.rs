//! Kanban da Início: três colunas com arrastar e soltar, sobre a mesma lógica de Projetos.

use chrono::{Datelike, NaiveDate};
use estudy_domain::{Task, TaskStatus};
use estudy_ui_kit::widgets::{icon_svg, progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE,
    FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_CARD, RADIUS_CONTROL, RADIUS_PILL, SPACE_1, SPACE_2,
    SPACE_3, SPACE_4, ThemeMode,
};
use iced::widget::{
    Column, Space, button, column, container, mouse_area, rich_text, row, scrollable, span,
    text_input, tooltip,
};
use iced::{Alignment, Border, Color, Element, Length, Padding, Shadow, mouse};

use super::{BlockHead, HomeDeskEvent, block, truncate_card_label};
use crate::features::home::layout::HomeBlock;
use crate::features::home::view::HomeViewProps;
use crate::features::projects::{DRAFT_FIELD, DragTarget, ProjectsMessage};
use crate::shared::hover::{Summary, hover_card, lift};

/// Cartões visíveis em cada coluna; o restante fica em Projetos.
const VISIBLE: usize = 6;
/// Altura da faixa de cor no topo do cartão.
const STRIPE: f32 = 4.0;
/// Lado do ponto ao lado do nome da coluna.
const DOT: f32 = 8.0;

pub(in crate::features::home) fn view_kanban<'a>(
    props: &HomeViewProps<'a>,
    height: Length,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let board = props.projects.home_board();
    let columns = row![
        view_column(
            props,
            "A fazer",
            TaskStatus::Todo,
            &board.todo,
            height,
            theme
        ),
        view_column(
            props,
            "Fazendo",
            TaskStatus::InProgress,
            &board.doing,
            height,
            theme
        ),
        view_column(props, "Feito", TaskStatus::Done, &board.done, height, theme),
    ]
    .spacing(SPACE_2)
    .height(height);

    block(
        BlockHead {
            kind: HomeBlock::Tasks,
            icon: Icon::CheckSquare,
            category: CategoryColor::Sage,
            title: "Tarefas".to_string(),
        },
        columns,
        height,
        theme,
    )
}

fn view_column<'a>(
    props: &HomeViewProps<'a>,
    title: &'static str,
    status: TaskStatus,
    tasks: &[&'a Task],
    height: Length,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let target = DragTarget::KanbanStatus(status);
    let dragging = props.projects.dragging_task_id.is_some();
    let hovered = dragging && props.projects.hovered_drop_target == Some(target);

    let mut cards = Column::new().spacing(SPACE_2).width(Length::Fill);
    for task in tasks.iter().take(VISIBLE) {
        cards = cards.push(view_card(props, task, theme));
    }
    if tasks.len() > VISIBLE {
        cards = cards.push(shaped_text(
            format!("+{} em Projetos", tasks.len() - VISIBLE),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ));
    }
    if hovered {
        cards = cards.push(view_drop_slot(theme));
    } else if tasks.is_empty() {
        cards = cards.push(view_empty_hint(status, dragging, theme));
    }

    let body: Element<'a, HomeDeskEvent> = if height == Length::Shrink {
        cards.into()
    } else {
        scrollable(cards)
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(3).scroller_width(3),
            ))
            .style(move |_, status| theme.subtle_scrollbar_style(status))
            .height(Length::Fill)
            .into()
    };

    let mut content = column![column_header(title, status, tasks.len(), theme)].spacing(SPACE_2);
    if status != TaskStatus::Done {
        content = content.push(view_add(props, status, theme));
    }
    let area = container(content.push(body))
        .padding(SPACE_2)
        .width(Length::Fill)
        .height(height)
        .style(move |_| container::Style {
            background: Some(if hovered {
                Color {
                    a: 0.16,
                    ..theme.accent
                }
                .into()
            } else if status == TaskStatus::InProgress {
                Color {
                    a: if theme.mode == ThemeMode::Dark {
                        0.09
                    } else {
                        0.16
                    },
                    ..theme.vivid()
                }
                .into()
            } else {
                theme.bg.into()
            }),
            border: Border {
                color: if hovered {
                    theme.accent
                } else {
                    Color::TRANSPARENT
                },
                width: 1.5,
                radius: RADIUS_CARD.into(),
            },
            ..container::Style::default()
        });

    mouse_area(area)
        .on_enter(HomeDeskEvent::Projects(ProjectsMessage::HoverDropTarget(
            Some(target),
        )))
        .on_exit(HomeDeskEvent::Projects(ProjectsMessage::HoverDropTarget(
            None,
        )))
        .on_release(HomeDeskEvent::Projects(ProjectsMessage::DropTask))
        .into()
}

/// `Adicionar` vira um campo ali mesmo; Enter grava e já espera a próxima.
fn view_add<'a>(
    props: &HomeViewProps<'a>,
    status: TaskStatus,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let send = HomeDeskEvent::Projects;
    let draft = props.projects.inline_kanban_draft.as_ref();
    if let Some((_, text)) = draft.filter(|(column, _)| *column == status) {
        let field = text_input("O que fazer?", text)
            .id(DRAFT_FIELD)
            .on_input(move |text| send(ProjectsMessage::InlineKanbanDraftChanged(text)))
            .on_submit(send(ProjectsMessage::SubmitInlineKanbanDraft))
            .padding([SPACE_2, SPACE_3])
            .size(theme.fs(FONT_SIZE_SM))
            .style(move |_, status| theme.soft_input_style(status));
        let close = button(icon_svg(Icon::X, 14.0, theme.text_muted))
            .on_press(send(ProjectsMessage::CloseInlineKanbanDraft))
            .padding(SPACE_1)
            .style(move |_, status| theme.subtle_button_style(status));
        return row![field, close]
            .spacing(SPACE_1)
            .align_y(Alignment::Center)
            .into();
    }
    let label = row![
        icon_svg(Icon::Plus, 14.0, theme.text_muted),
        shaped_text(
            "Adicionar",
            theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            theme.text_muted
        ),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    button(label)
        .on_press(send(ProjectsMessage::OpenInlineKanbanDraft(status)))
        .padding([SPACE_1, SPACE_2])
        .width(Length::Fill)
        .style(move |_, status| theme.subtle_button_style(status))
        .into()
}

/// Ponto da cor da coluna, nome e contagem, com respiro em relação à borda.
fn column_header<'a>(
    title: &'static str,
    status: TaskStatus,
    count: usize,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let ink = match status {
        TaskStatus::Backlog | TaskStatus::Todo => CategoryColor::Terracotta.solid(theme),
        TaskStatus::InProgress => theme.vivid(),
        TaskStatus::Done => CategoryColor::Slate.solid(theme),
    };
    let dot = container(Space::new().width(DOT).height(DOT)).style(move |_| container::Style {
        background: Some(ink.into()),
        border: Border {
            radius: RADIUS_PILL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    });
    let badge = container(shaped_text(
        count.to_string(),
        theme.fs(FONT_SIZE_XS),
        FONT_MONO,
        theme.text_muted,
    ))
    .padding([1.0, SPACE_2])
    .style(move |_| container::Style {
        background: Some(theme.card.into()),
        border: Border {
            radius: RADIUS_PILL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    });
    let line = row![
        dot,
        shaped_text(
            title,
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        )
        .width(Length::Fill),
        badge,
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    container(line).padding([SPACE_2, SPACE_2]).into()
}

/// Convite discreto numa coluna sem cartões.
fn view_empty_hint<'a>(
    status: TaskStatus,
    dragging: bool,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    // A instrução de arraste só aparece com um cartão na mão.
    let message = match status {
        TaskStatus::Done if dragging => "Arraste aqui o que terminar",
        TaskStatus::InProgress if dragging => "Arraste aqui o que começar",
        TaskStatus::Done => "Nada concluído",
        TaskStatus::InProgress => "Nada em andamento",
        TaskStatus::Backlog | TaskStatus::Todo => "Nada pendente",
    };
    let body = column![
        icon_svg(Icon::Sprout, 22.0, theme.landscape().leaf),
        shaped_text(message, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
    ]
    .spacing(SPACE_2)
    .align_x(Alignment::Center);
    container(body)
        .center_x(Length::Fill)
        .padding(SPACE_4)
        .into()
}

/// Espaço reservado onde o cartão arrastado vai cair.
fn view_drop_slot<'a>(theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    container(shaped_text(
        "Solte aqui",
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        theme.accent,
    ))
    .center_x(Length::Fill)
    .padding(SPACE_3)
    .style(move |_| container::Style {
        border: Border {
            color: theme.accent,
            width: 1.0,
            radius: RADIUS_CONTROL.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn view_card<'a>(
    props: &HomeViewProps<'a>,
    task: &'a Task,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let lifted = props.projects.dragging_task_id == Some(task.id);
    let done = task.status == TaskStatus::Done;
    let ink = if lifted || done {
        theme.text_muted
    } else {
        theme.text_primary
    };

    let title =
        rich_text([span::<(), _>(truncate_card_label(&task.title, 44)).strikethrough(done)])
            .size(theme.fs(FONT_SIZE_BASE))
            .font(FONT_SANS_SEMIBOLD)
            .color(ink);
    let mut content = column![title].spacing(SPACE_2);
    let mut tint = theme.accent;
    if let Some((name, color)) = props.projects.task_project(task) {
        tint = CategoryColor::from_index(color).solid(theme);
        content = content.push(
            container(shaped_text(
                truncate_card_label(name, 20),
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                tint,
            ))
            .padding([1.0, SPACE_2])
            .style(move |_| container::Style {
                background: Some(Color { a: 0.14, ..tint }.into()),
                border: Border {
                    radius: RADIUS_PILL.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            }),
        );
    }
    if task.estimated_pomos > 0 && !done {
        if task.status == TaskStatus::InProgress {
            let blocks = |count: i32| f32::from(u16::try_from(count).unwrap_or(0));
            let ratio = blocks(task.completed_pomos) / blocks(task.estimated_pomos);
            content = content.push(progress_track(ratio, tint, theme));
        }
        content = content.push(shaped_text(
            format!(
                "{} de {} blocos",
                task.completed_pomos, task.estimated_pomos
            ),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        ));
    }

    let stripe = if done {
        Color { a: 0.45, ..tint }
    } else {
        tint
    };
    let face = container(content.width(Length::Fill))
        .padding(SPACE_3)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(if lifted || done { theme.bg } else { theme.card }.into()),
            border: Border {
                radius: (RADIUS_CONTROL - 2.0).into(),
                ..Border::default()
            },
            ..container::Style::default()
        });
    // A faixa superior é o fundo aparecendo acima do miolo: o Iced não tem borda por lado.
    let card = container(face)
        .padding(Padding::ZERO.top(STRIPE))
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(stripe.into()),
            border: Border {
                radius: RADIUS_CONTROL.into(),
                ..Border::default()
            },
            shadow: if lifted {
                Shadow::default()
            } else {
                theme.card_style().shadow
            },
            ..container::Style::default()
        });

    let target = mouse_area(card)
        .on_press(HomeDeskEvent::Projects(ProjectsMessage::PointerDownTask(
            task.id,
        )))
        .on_release(HomeDeskEvent::Projects(ProjectsMessage::DropTask))
        .on_double_click(HomeDeskEvent::Projects(ProjectsMessage::OpenEditTaskModal(
            task.id,
        )))
        .interaction(if props.projects.dragging_task_id.is_some() {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::Grab
        });
    let target = lift(target, RADIUS_CONTROL, theme);
    with_summary(props, task, target, theme)
}

/// Resumo ao pousar o ponteiro; some enquanto há um cartão sendo arrastado.
fn with_summary<'a>(
    props: &HomeViewProps<'a>,
    task: &'a Task,
    target: Element<'a, HomeDeskEvent>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    if props.projects.dragging_task_id.is_some() {
        return target;
    }
    let project = props
        .projects
        .task_project(task)
        .map(|(name, _)| name.to_string())
        .unwrap_or_default();
    let blocks = |count: i32| f32::from(u16::try_from(count).unwrap_or(0));
    let named = |name: &str, day: Option<NaiveDate>| {
        day.map(|day| format!("{name}: {:02}/{:02}", day.day(), day.month()))
    };
    let due = named("Prazo", task.deadline())
        .or_else(|| named("Dia", task.planned_day()))
        .unwrap_or_default();
    let summary = Summary {
        icon: Icon::CheckSquare,
        category: CategoryColor::Sage,
        title: task.title.clone(),
        rows: vec![
            (Icon::Columns3, project),
            (Icon::Calendar, due),
            (
                Icon::Timer,
                format!(
                    "{} de {} blocos de foco",
                    task.completed_pomos, task.estimated_pomos
                ),
            ),
        ],
        progress: (task.estimated_pomos > 0)
            .then(|| blocks(task.completed_pomos) / blocks(task.estimated_pomos)),
        hint: "Arraste para mover · duplo clique para editar",
    };
    hover_card(target, summary, tooltip::Position::Right, theme)
}
