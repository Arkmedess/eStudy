//! Kanban da Início: três colunas com arrastar e soltar, sobre a mesma lógica de Projetos.

use estudy_domain::{Task, TaskStatus};
use estudy_ui_kit::widgets::{icon_svg, progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE,
    FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_CARD, RADIUS_CONTROL, RADIUS_PILL, SPACE_2, SPACE_3,
    SPACE_4, ThemeMode,
};
use iced::widget::{
    Column, Space, column, container, mouse_area, rich_text, row, scrollable, span, tooltip,
};
use iced::{Alignment, Border, Color, Element, Length, Padding, Shadow, mouse};

use super::{BlockHead, HomeDeskEvent, block, truncate_card_label};
use crate::features::home::layout::HomeBlock;
use crate::features::home::view::HomeViewProps;
use crate::features::projects::{DragTarget, ProjectsMessage};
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
        props.prefs.editing,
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

    let header = column_header(title, status, tasks.len(), theme);

    let area = container(column![header, body].spacing(SPACE_3))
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
                    ..theme.landscape().leaf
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

/// Ponto da cor da coluna, nome e contagem, com respiro em relação à borda.
fn column_header<'a>(
    title: &'static str,
    status: TaskStatus,
    count: usize,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let ink = match status {
        TaskStatus::Backlog | TaskStatus::Todo => CategoryColor::Terracotta.solid(theme),
        TaskStatus::InProgress => theme.landscape().leaf,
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

/// `AAAA-MM-DD…` vira `DD/MM`; o que não for data passa como veio.
fn day_month(raw: &str) -> String {
    raw.get(..10)
        .and_then(|date| chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").ok())
        .map_or_else(|| raw.to_string(), |date| date.format("%d/%m").to_string())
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
    let due = task
        .due_at
        .as_deref()
        .map(|due| format!("Prazo: {}", day_month(due)))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_month_shortens_dates_and_keeps_other_text() {
        assert_eq!(day_month("2026-12-23T10:00"), "23/12");
        assert_eq!(day_month("amanhã"), "amanhã");
    }
}
