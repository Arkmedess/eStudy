//! Aba **Erros**: anotar com causa e correção, filtrar, corrigir e ver onde se erra mais.

use estudy_domain::{ERROR_CAUSES, ErrorNote, split_error_cause};
use estudy_ui_kit::widgets::pill_chip;
use estudy_ui_kit::{ActionKind, CategoryColor, INSET_CARD, Icon, SPACE_1, SPACE_2, SPACE_3};
use iced::widget::{button, column, row};
use iced::{Alignment, Element, Length};

use super::blocks::{Kit, ratio};
use super::state::{StudiesMessage, StudiesState};
use super::today::redo_title;

pub(super) fn view_errors<'a, Message, F>(
    state: &'a StudiesState,
    kit: &Kit<F>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    let shown: Vec<&ErrorNote> = state
        .error_notes
        .iter()
        .filter(|e| state.error_filter.is_none_or(|id| e.subject_id == id))
        .collect();
    let selected = state
        .selected_error_id
        .and_then(|id| shown.iter().copied().find(|e| e.id == id))
        .or_else(|| shown.first().copied());

    let mut side = Vec::new();
    if let Some(note) = selected {
        side.push(detail(state, note, kit));
    }
    side.push(by_cause(&shown, kit));
    side.push(by_subject(state, kit));

    let main = vec![new_error(state, kit), list(state, &shown, selected, kit)];
    column![filter(state, kit), kit.split(main, side)]
        .spacing(kit.density.gap())
        .into()
}

fn filter<'a, Message, F>(state: &'a StudiesState, kit: &Kit<F>) -> Element<'a, Message>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    let theme = kit.theme;
    let mut chips = row![pill_chip(
        "Todas",
        None,
        None,
        state.error_filter.is_none(),
        kit.send(StudiesMessage::SetErrorFilter(None)),
        theme,
    )]
    .spacing(SPACE_2);
    for subject in &state.subjects {
        chips = chips.push(pill_chip(
            subject.name.clone(),
            Some(CategoryColor::from_index(subject.color_index).solid(theme)),
            None,
            state.error_filter == Some(subject.id),
            kit.send(StudiesMessage::SetErrorFilter(Some(subject.id))),
            theme,
        ));
    }
    chips.wrap().into()
}

fn cause_chips<'a, Message, F>(
    current: Option<&'static str>,
    pick: fn(&'static str) -> StudiesMessage,
    kit: &Kit<F>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    let mut chips = row![].spacing(SPACE_2);
    for cause in ERROR_CAUSES {
        chips = chips.push(pill_chip(
            cause,
            None,
            None,
            current == Some(cause),
            kit.send(pick(cause)),
            kit.theme,
        ));
    }
    chips.wrap().into()
}

fn new_error<'a, Message, F>(state: &'a StudiesState, kit: &Kit<F>) -> Element<'a, Message>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    let target = state.active_subject().map_or("", |s| s.name.as_str());
    let body = column![
        kit.input(
            "O que você errou?",
            &state.quick_error_summary,
            StudiesMessage::QuickErrorSummaryChanged,
            Some(StudiesMessage::CreateErrorNote),
        ),
        kit.muted("Por que errou? (opcional)"),
        cause_chips(state.new_error_cause, StudiesMessage::PickNewCause, kit),
        kit.input(
            "Como acertar da próxima vez? (opcional)",
            &state.new_error_correction,
            StudiesMessage::NewErrorCorrectionChanged,
            Some(StudiesMessage::CreateErrorNote),
        ),
        kit.muted(format!(
            "Vai para {target} e volta amanhã como \"Refazer\". Troque a matéria pelo filtro acima."
        )),
    ]
    .spacing(SPACE_2);
    let save = kit.button(
        "Salvar erro",
        ActionKind::Primary,
        StudiesMessage::CreateErrorNote,
    );
    kit.section(Icon::Plus, "Anotar erro", vec![save], body)
}

/// Quando a revisão `Refazer` deste erro vence.
fn redo_date(state: &StudiesState, note: &ErrorNote) -> String {
    let title = redo_title(&note.question_summary);
    state
        .reviews
        .iter()
        .find(|r| r.subject_id == note.subject_id && r.topic_title == title)
        .map_or_else(
            || "fora das revisões".to_string(),
            |r| format!("refazer em {}", r.due_date.format("%d/%m")),
        )
}

fn list<'a, Message, F>(
    state: &'a StudiesState,
    shown: &[&'a ErrorNote],
    selected: Option<&ErrorNote>,
    kit: &Kit<F>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    let theme = kit.theme;
    let mut items = column![].spacing(SPACE_1);
    if shown.is_empty() {
        items = items.push(kit.muted("Nenhum erro anotado aqui."));
    }
    for note in shown.iter().copied() {
        let active = selected.is_some_and(|s| s.id == note.id);
        let cause = split_error_cause(&note.mistake_reason)
            .0
            .unwrap_or("sem causa");
        let face = column![
            kit.body(note.question_summary.clone()),
            kit.muted(format!(
                "{} · {cause} · {} · {}",
                state.subject_name(&note.subject_id),
                note.created_at.format("%d/%m"),
                redo_date(state, note)
            )),
        ]
        .spacing(SPACE_1);
        items = items.push(
            button(face)
                .on_press(kit.send(StudiesMessage::SelectErrorNote(note.id)))
                .padding(INSET_CARD)
                .width(Length::Fill)
                .style(move |_, status| {
                    if active {
                        theme.ghost_button_style(status)
                    } else {
                        theme.subtle_button_style(status)
                    }
                }),
        );
    }
    kit.section(Icon::BookX, "Caderno", Vec::new(), items)
}

fn detail<'a, Message, F>(
    state: &'a StudiesState,
    note: &'a ErrorNote,
    kit: &Kit<F>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    let id = note.id;
    let (cause, explanation) = split_error_cause(&note.mistake_reason);
    let body = column![
        kit.muted("Questão ou contexto"),
        kit.input(
            "Resumo da questão",
            &note.question_summary,
            StudiesMessage::ErrorQuestionChanged,
            None,
        ),
        kit.muted("Por que errei?"),
        cause_chips(cause, StudiesMessage::PickCause, kit),
        kit.input(
            "Detalhe da causa",
            explanation,
            StudiesMessage::ErrorReasonChanged,
            None,
        ),
        kit.muted("Regra ou correção"),
        kit.input(
            "Como resolver da próxima vez",
            &note.correction_md,
            StudiesMessage::ErrorCorrectionChanged,
            None,
        ),
        row![
            kit.muted(redo_date(state, note)),
            if note.correction_md.trim().is_empty() {
                kit.muted("Escreva a correção para virar cartão")
            } else {
                kit.button(
                    "Virar cartão",
                    ActionKind::Secondary,
                    StudiesMessage::CardFromError(id),
                )
            },
            kit.trash(StudiesMessage::RemoveErrorNote(id)),
        ]
        .spacing(SPACE_3)
        .align_y(Alignment::Center),
    ]
    .spacing(SPACE_2);
    kit.section(Icon::Pencil, "Erro selecionado", Vec::new(), body)
}

fn by_cause<'a, Message, F>(shown: &[&ErrorNote], kit: &Kit<F>) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let total = u32::try_from(shown.len()).unwrap_or(u32::MAX);
    let mut body = column![].spacing(SPACE_2);
    for cause in ERROR_CAUSES.into_iter().map(Some).chain([None]) {
        let count = shown
            .iter()
            .filter(|e| split_error_cause(&e.mistake_reason).0 == cause)
            .count();
        if count == 0 {
            continue;
        }
        let count = u32::try_from(count).unwrap_or(u32::MAX);
        body = body.push(kit.meter(
            cause.unwrap_or("Sem causa").to_string(),
            count.to_string(),
            ratio(count, total),
            kit.theme.warning,
        ));
    }
    if total == 0 {
        body = body.push(kit.muted("As causas aparecem conforme você anota."));
    }
    kit.section(Icon::BarChart3, "Por que você erra", Vec::new(), body)
}

fn by_subject<'a, Message, F>(state: &'a StudiesState, kit: &Kit<F>) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let total = u32::try_from(state.error_notes.len()).unwrap_or(u32::MAX);
    let mut body = column![].spacing(SPACE_2);
    for subject in &state.subjects {
        let count = state
            .error_notes
            .iter()
            .filter(|e| e.subject_id == subject.id)
            .count();
        let count = u32::try_from(count).unwrap_or(u32::MAX);
        body = body.push(kit.meter(
            subject.name.clone(),
            count.to_string(),
            ratio(count, total),
            CategoryColor::from_index(subject.color_index).solid(kit.theme),
        ));
    }
    kit.section(Icon::GraduationCap, "Por matéria", Vec::new(), body)
}
