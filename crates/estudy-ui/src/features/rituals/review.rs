//! Aba `Revisão`: a semana que passou, o que decidir e o que importa na próxima.

use chrono::NaiveDate;
use estudy_domain::EntityId;
use estudy_ui_kit::widgets::{
    card, color_dot, hairline_divider, progress_track, radio_check_circle, shaped_text,
};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SERIF_ITALIC,
    FONT_SIZE_BASE, FONT_SIZE_SM, FONT_SIZE_XS, INSET_BLOCK, INSET_CHIP, Icon, RADIUS_CONTROL,
    SPACE_1, SPACE_2, SPACE_3, action_button,
};
use iced::widget::{Column, Space, button, column, container, row};
use iced::{Alignment, Element, Length};

use super::state::{PRIORITIES, RitualMessage};
use crate::shared::cards::{filled, tile_heading};
use crate::shared::page::{main_action, thin_scroll};
use crate::shared::{day_month, day_range, hours};

/// Abaixo desta largura as três colunas viram duas.
const THREE_COLUMNS: f32 = 1180.0;
const BARS: f32 = 170.0;
const INITIALS: [&str; 7] = ["S", "T", "Q", "Q", "S", "S", "D"];

type View<'a> = Element<'a, RitualMessage>;

/// Meta e feito de uma matéria na semana.
pub struct SubjectWeek {
    /// Nome da matéria.
    pub name: String,
    /// Cor da matéria.
    pub color: CategoryColor,
    /// Minutos estudados.
    pub done: u16,
    /// Parte da meta semanal que cabe à matéria, em minutos.
    pub goal: u16,
}

/// Tarefa que pede uma decisão.
pub struct Undecided {
    /// Identificador da tarefa.
    pub id: EntityId,
    /// Título.
    pub title: String,
    /// Por que está aqui.
    pub why: String,
    /// Ainda não foi dividida em passos.
    pub whole: bool,
}

/// O que a revisão precisa saber dos outros módulos.
pub struct ReviewProps {
    /// Matérias do ciclo.
    pub subjects: Vec<SubjectWeek>,
    /// Matéria abaixo da meta em duas semanas seguidas.
    pub behind: Option<String>,
    /// Primeira linha de cada dia escrito.
    pub written: Vec<String>,
    /// Tarefas adiadas ou sem dia.
    pub undecided: Vec<Undecided>,
    /// Entregas e provas à frente.
    pub deadlines: Vec<(String, CategoryColor, NaiveDate)>,
    /// Aviso sobre a prova mais próxima.
    pub exam: Option<String>,
    /// Tarefas que podem virar prioridade, e as já escolhidas.
    pub candidates: Vec<(EntityId, String, bool)>,
    /// Primeiro dia da próxima semana e o tempo livre de cada dia.
    pub next: (NaiveDate, [u16; 7]),
    /// Largura útil.
    pub width: f32,
}

/// Botão do cabeçalho.
#[must_use]
pub fn view_finish_review<'a>(theme: EstudyTheme) -> View<'a> {
    main_action(
        Icon::Check,
        "Concluir revisão",
        RitualMessage::FinishReview,
        theme,
    )
}

/// Cartões da revisão em colunas.
#[must_use]
pub fn view_review<'a>(props: ReviewProps, theme: EstudyTheme) -> View<'a> {
    let past = vec![
        view_subjects(&props.subjects, props.behind, theme),
        view_written(props.written, theme),
    ];
    let decide = vec![
        view_undecided(props.undecided, theme),
        view_deadlines(props.deadlines, props.exam, theme),
    ];
    let next = vec![
        view_candidates(props.candidates, theme),
        view_free(props.next, theme),
    ];
    let columns = if props.width >= THREE_COLUMNS {
        vec![past, decide, next]
    } else {
        vec![past, decide.into_iter().chain(next).collect()]
    };
    let columns = columns.into_iter().map(|cards| {
        Column::with_children(cards)
            .spacing(SPACE_3)
            .width(Length::Fill)
            .into()
    });
    thin_scroll(row(columns).spacing(SPACE_3), theme)
}

fn text<'a>(content: impl Into<String>, size: f32, theme: EstudyTheme) -> View<'a> {
    shaped_text(
        content.into(),
        theme.fs(size),
        FONT_SANS,
        theme.text_primary,
    )
    .into()
}

fn muted<'a>(content: impl Into<String>, theme: EstudyTheme) -> View<'a> {
    shaped_text(
        content.into(),
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        theme.text_muted,
    )
    .into()
}

/// Cartão com emblema, título e um detalhe à direita.
fn block<'a>(
    (icon, category, title): (Icon, CategoryColor, &'static str),
    detail: String,
    body: impl Into<View<'a>>,
    theme: EstudyTheme,
) -> View<'a> {
    let head = row![
        tile_heading(icon, category, title, None, theme),
        muted(detail, theme)
    ]
    .align_y(Alignment::Center);
    card(column![head, body.into()].spacing(SPACE_3), theme)
        .padding(INSET_BLOCK)
        .width(Length::Fill)
        .into()
}

fn note<'a>(content: String, theme: EstudyTheme) -> View<'a> {
    container(text(content, FONT_SIZE_SM, theme))
        .padding(INSET_CHIP)
        .width(Length::Fill)
        .style(move |_| filled(theme.surface_soft, RADIUS_CONTROL))
        .into()
}

fn view_subjects<'a>(
    subjects: &[SubjectWeek],
    behind: Option<String>,
    theme: EstudyTheme,
) -> View<'a> {
    let mut rows = column![].spacing(SPACE_3);
    for subject in subjects {
        let ratio = f32::from(subject.done) / f32::from(subject.goal.max(1));
        let amount = format!("{} de {}", hours(subject.done), hours(subject.goal));
        rows = rows.push(
            column![
                row![
                    container(text(subject.name.clone(), FONT_SIZE_SM, theme)).width(Length::Fill),
                    muted(amount, theme),
                ]
                .align_y(Alignment::Center),
                progress_track(ratio.min(1.0), subject.color.solid(theme), theme),
            ]
            .spacing(SPACE_1),
        );
    }
    if subjects.is_empty() {
        rows = rows.push(muted("Ligue uma matéria ao ciclo em Estudos.", theme));
    }
    if let Some(name) = behind {
        rows = rows.push(note(
            format!("{name} ficou abaixo da meta por duas semanas."),
            theme,
        ));
    }
    let done: u16 = subjects.iter().map(|subject| subject.done).sum();
    let goal: u16 = subjects.iter().map(|subject| subject.goal).sum();
    let total = if goal == 0 {
        String::new()
    } else {
        format!("{} de {}", hours(done), hours(goal))
    };
    let head = (Icon::BarChart3, CategoryColor::Slate, "Combinado e feito");
    block(head, total, rows, theme)
}

fn view_written<'a>(lines: Vec<String>, theme: EstudyTheme) -> View<'a> {
    let detail = match lines.len() {
        0 => String::new(),
        1 => "1 dia".to_string(),
        days => format!("{days} dias"),
    };
    let mut rows = column![].spacing(SPACE_3);
    if lines.is_empty() {
        rows = rows.push(muted("Nada escrito nesta semana.", theme));
    }
    for line in lines {
        let rule = container(Space::new())
            .width(Length::Fixed(3.0))
            .height(Length::Fixed(theme.fs(20.0)))
            .style(move |_| filled(theme.border_subtle, 0.0));
        let quote = shaped_text(
            line,
            theme.fs(FONT_SIZE_BASE),
            FONT_SERIF_ITALIC,
            theme.text_primary,
        );
        rows = rows.push(row![rule, container(quote).width(Length::Fill)].spacing(SPACE_3));
    }
    rows = rows.push(action_button(
        "Ver os dias",
        None,
        ActionKind::Secondary,
        RitualMessage::SeeDays,
        theme,
    ));
    let head = (Icon::Moon, CategoryColor::Lavender, "O que você escreveu");
    block(head, detail, rows, theme)
}

fn view_undecided<'a>(tasks: Vec<Undecided>, theme: EstudyTheme) -> View<'a> {
    let count = tasks.len();
    let mut rows = column![].spacing(SPACE_3);
    if tasks.is_empty() {
        rows = rows.push(muted("Nada parado: tudo tem dia ou já foi feito.", theme));
    }
    for (index, task) in tasks.into_iter().enumerate() {
        if index > 0 {
            rows = rows.push(hairline_divider(theme));
        }
        let act = |name: &'static str, kind: ActionKind, message: RitualMessage| {
            action_button(name, None, kind, message, theme)
        };
        let open = RitualMessage::OpenTask(task.id);
        let mut actions = row![act("Marcar dia", ActionKind::Secondary, open.clone())];
        if task.whole {
            actions = actions.push(act("Dividir em passos", ActionKind::Secondary, open));
        }
        let drop = RitualMessage::DropTask(task.id);
        actions = actions.push(act("Largar", ActionKind::Quiet, drop));
        rows = rows.push(
            column![
                shaped_text(
                    task.title,
                    theme.fs(FONT_SIZE_BASE),
                    FONT_SANS_MEDIUM,
                    theme.text_primary
                ),
                muted(task.why, theme),
                actions.spacing(SPACE_1).align_y(Alignment::Center),
            ]
            .spacing(SPACE_1),
        );
    }
    let detail = if count == 0 {
        String::new()
    } else {
        count.to_string()
    };
    let head = (Icon::RotateCcw, CategoryColor::Ochre, "Decidir");
    block(head, detail, rows, theme)
}

fn view_deadlines<'a>(
    deadlines: Vec<(String, CategoryColor, NaiveDate)>,
    exam: Option<String>,
    theme: EstudyTheme,
) -> View<'a> {
    let mut rows = column![].spacing(SPACE_2);
    if deadlines.is_empty() {
        rows = rows.push(muted("Nenhuma entrega nas próximas três semanas.", theme));
    }
    for (index, (title, color, day)) in deadlines.into_iter().enumerate() {
        if index > 0 {
            rows = rows.push(hairline_divider(theme));
        }
        rows = rows.push(
            row![
                color_dot(color.solid(theme)),
                container(text(title, FONT_SIZE_SM, theme)).width(Length::Fill),
                muted(day_month(day), theme),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    if let Some(exam) = exam {
        rows = rows.push(note(exam, theme));
    }
    let head = (Icon::Flag, CategoryColor::Terracotta, "Prazos à frente");
    block(head, String::new(), rows, theme)
}

fn view_candidates<'a>(candidates: Vec<(EntityId, String, bool)>, theme: EstudyTheme) -> View<'a> {
    let chosen = candidates.iter().filter(|(_, _, chosen)| *chosen).count();
    let full = chosen >= PRIORITIES;
    let mut rows = column![muted(
        "Escolha até três coisas que importam. Elas ficam no topo do Início.",
        theme
    )]
    .spacing(SPACE_2);
    if candidates.is_empty() {
        rows = rows.push(muted("Crie uma tarefa para escolher aqui.", theme));
    }
    for (id, title, chosen) in candidates {
        let pick = RitualMessage::TogglePriority(id);
        let ink = if full && !chosen {
            theme.text_muted
        } else {
            theme.text_primary
        };
        let name = shaped_text(title, theme.fs(FONT_SIZE_SM), FONT_SANS, ink);
        rows = rows.push(
            row![
                radio_check_circle(chosen, theme.accent, 18.0, pick.clone(), theme),
                button(container(name).width(Length::Fill))
                    .on_press(pick)
                    .padding([SPACE_1, 0.0])
                    .style(move |_, status| theme.subtle_button_style(status)),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    let head = (Icon::CheckSquare, CategoryColor::Sage, "Próxima semana");
    block(head, format!("{chosen} de {PRIORITIES}"), rows, theme)
}

fn view_free<'a>((monday, free): (NaiveDate, [u16; 7]), theme: EstudyTheme) -> View<'a> {
    let most = free.into_iter().max().unwrap_or(0).max(1);
    let mut bars = row![].spacing(SPACE_1).height(Length::Fixed(BARS));
    for (minutes, initial) in free.into_iter().zip(INITIALS) {
        let height = (f32::from(minutes) / f32::from(most) * (BARS - 48.0)).max(3.0);
        let bar = container(Space::new())
            .width(Length::Fill)
            .height(Length::Fixed(height))
            .style(move |_| filled(CategoryColor::Sage.solid(theme), 4.0));
        bars = bars.push(
            column![
                Space::new().height(Length::Fill),
                muted(hours(minutes), theme),
                bar,
                muted(initial, theme),
            ]
            .spacing(SPACE_1)
            .align_x(Alignment::Center)
            .width(Length::Fill),
        );
    }
    let last = monday + chrono::Days::new(6);
    let range = day_range(monday, last);
    let head = (Icon::Calendar, CategoryColor::Slate, "Tempo livre");
    block(head, range, bars, theme)
}
