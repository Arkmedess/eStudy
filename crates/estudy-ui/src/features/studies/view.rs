//! Interface do módulo de Estudos em abas: Central, Cartões, Erros e Desempenho.

use crate::shared::page::{entry_field, main_action, page_frame, page_title, thin_scroll};
use chrono::NaiveDate;
use estudy_domain::StudyModality;
use estudy_ui_kit::widgets::{pill_chip, segmented_switch, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_SANS, FONT_SIZE_XS, Icon, SPACE_2, SPACE_3,
    SPACE_4,
};
use iced::widget::{Row, column, container, row, space};
use iced::{Alignment, Element, Length};

use super::blocks::Kit;
use super::cards_view::view_cards;
use super::errors_view::view_errors;
use super::links::StudyLinks;
use super::notebook::NotebookPlace;
use super::notebook_view::NotebookSlot;
use super::state::{StudiesMessage, StudiesState, StudiesTab};
use super::stats_view::view_stats;
use super::today_view::Today;

/// Cartões e erros dividem um lugar: são as duas formas de praticar.
const TAB_SWITCH_ITEMS: [(StudiesTab, &str); 5] = [
    (StudiesTab::Today, "Hoje"),
    (StudiesTab::CycleAndReviews, "Caderno"),
    (StudiesTab::Flashcards, "Praticar"),
    (StudiesTab::Days, "Diário"),
    (StudiesTab::Analytics, "Progresso"),
];

const PRACTICE_ITEMS: [(StudiesTab, &str); 2] = [
    (StudiesTab::Flashcards, "Cartões"),
    (StudiesTab::ErrorNotebook, "Erros"),
];

const MODALITY_SWITCH_ITEMS: [(StudyModality, &str); 3] = [
    (StudyModality::Theory, "Teoria"),
    (StudyModality::Questions, "Questões"),
    (StudyModality::Review, "Revisão"),
];

/// Renderiza a tela de Estudos.
pub fn view_studies<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    links: StudyLinks,
    slot: NotebookSlot<'a, Message>,
    today: NaiveDate,
    content_width: f32,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    if let Some(days) = slot.days {
        let on_tab = map_msg;
        let header = page_tabs(state, theme, on_tab)
            .push(space().width(Length::Fill))
            .push(days.actions);
        return page_frame(header, days.body);
    }
    let mut header =
        column![view_page_header(state, content_width, theme, &map_msg)].spacing(SPACE_2);
    if let Some(preview) = state.entry_preview() {
        header = header.push(
            container(shaped_text(
                preview,
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted,
            ))
            .align_right(Length::Fill),
        );
    }
    let open_book = state.active_tab == StudiesTab::CycleAndReviews
        && state.review.is_none()
        && (state.active_subject().is_some() || state.notebook == NotebookPlace::Inbox);
    let body: Element<'a, Message> = match state.active_tab {
        StudiesTab::Today | StudiesTab::CycleAndReviews => {
            let details = state
                .details_open
                .then(|| view_quick_session_card(state, theme, content_width, map_msg.clone()));
            let page = Today {
                state,
                links,
                date: today,
                theme,
                map: map_msg,
            };
            match &state.review {
                Some(session) => page.review(session),
                None if state.subjects.is_empty() && !open_book => page.first_use(),
                None if state.active_tab == StudiesTab::Today => page.desk(content_width, details),
                None if open_book => page.notebook(content_width, slot, details),
                None => page.first_use(),
            }
        }
        // Sem a página do dia montada pelo aplicativo não há o que desenhar.
        StudiesTab::Days => space().into(),
        StudiesTab::Flashcards => {
            let kit = Kit::new(content_width, theme, map_msg.clone());
            let switch = practice_switch(state, theme, map_msg.clone());
            let cards = view_cards(state, today, &kit);
            column![switch, with_subjects(state, theme, map_msg, cards)]
                .spacing(SPACE_3)
                .into()
        }
        StudiesTab::ErrorNotebook => column![
            practice_switch(state, theme, map_msg.clone()),
            view_errors(state, &Kit::new(content_width, theme, map_msg)),
        ]
        .spacing(SPACE_3)
        .into(),
        StudiesTab::Analytics => view_stats(state, today, &Kit::new(content_width, theme, map_msg)),
    };
    // O caderno preenche a janela e cada coluna rola sozinha.
    let body: Element<'a, Message> = if open_book {
        body
    } else {
        thin_scroll(body, theme)
    };
    page_frame(header, body)
}

fn practice_switch<'a, Message: Clone + 'a>(
    state: &StudiesState,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + 'a,
) -> Element<'a, Message> {
    segmented_switch(
        &PRACTICE_ITEMS,
        state.active_tab,
        move |tab| map_msg(StudiesMessage::SetTab(tab)),
        theme,
    )
}

/// Emblema e abas do módulo.
fn page_tabs<'a, Message: Clone + 'a>(
    state: &StudiesState,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + 'a,
) -> Row<'a, Message> {
    page_title(Icon::GraduationCap, CategoryColor::Ochre, "Estudos", theme).push(segmented_switch(
        &TAB_SWITCH_ITEMS,
        match state.active_tab {
            StudiesTab::ErrorNotebook => StudiesTab::Flashcards,
            tab => tab,
        },
        move |tab| map_msg(StudiesMessage::SetTab(tab)),
        theme,
    ))
}

/// Emblema, visões, captura e ação principal.
fn view_page_header<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    content_width: f32,
    theme: EstudyTheme,
    map_msg: &(impl Fn(StudiesMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let on_quick = map_msg.clone();
    let line = page_tabs(state, theme, map_msg.clone())
        .push(space().width(Length::Fill))
        .push(entry_field(
            "Ideia, link ou 40min cálculo",
            &state.quick_entry,
            content_width,
            move |v| on_quick(StudiesMessage::QuickEntryChanged(v)),
            map_msg(StudiesMessage::SubmitQuickEntry),
            theme,
        ));
    // Sem matéria não há onde registrar.
    if state.subjects.is_empty() {
        return line.into();
    }
    line.push(main_action(
        Icon::Plus,
        "Registrar",
        map_msg(StudiesMessage::ToggleDetails),
        theme,
    ))
    .into()
}

/// Seletor da matéria que recebe o novo cartão ou erro.
fn with_subjects<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
    content: Element<'a, Message>,
) -> Element<'a, Message> {
    let active = state.active_subject().map(|s| s.id);
    let mut chips = row![].spacing(SPACE_2);
    for subject in &state.subjects {
        chips = chips.push(pill_chip(
            subject.name.clone(),
            Some(CategoryColor::from_index(subject.color_index).solid(theme)),
            None,
            active == Some(subject.id),
            map_msg(StudiesMessage::SelectSubject(subject.id)),
            theme,
        ));
    }
    column![chips.wrap(), content].spacing(SPACE_4).into()
}

fn view_quick_session_card<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    theme: EstudyTheme,
    content_width: f32,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let kit = Kit::new(content_width, theme, map_msg.clone());
    let modality_switch = segmented_switch(
        &MODALITY_SWITCH_ITEMS,
        state.session_modality,
        {
            let map = map_msg.clone();
            move |m| map(StudiesMessage::QuickSessionModalityChanged(m))
        },
        theme,
    );

    let mut durations = row![].spacing(SPACE_2).align_y(Alignment::Center);
    for mins in [15_u16, 25, 50, 90] {
        durations = durations.push(pill_chip(
            format!("{mins}m"),
            None,
            None,
            state.session_minutes == mins,
            map_msg(StudiesMessage::QuickSessionDurationChanged(mins)),
            theme,
        ));
    }

    let mut body = column![
        with_subjects(state, theme, map_msg.clone(), modality_switch),
        durations.wrap(),
    ]
    .spacing(SPACE_3);
    if state.session_modality == StudyModality::Questions {
        body = body.push(
            row![
                kit.input(
                    "Certas",
                    &state.session_questions_right,
                    StudiesMessage::QuickQuestionsRightChanged,
                    None,
                ),
                kit.input(
                    "Total",
                    &state.session_questions_total,
                    StudiesMessage::QuickQuestionsTotalChanged,
                    None,
                ),
            ]
            .spacing(SPACE_2),
        );
    }
    body = body.push(
        row![
            container(kit.input(
                "Assunto (vira revisão)",
                &state.session_topic,
                StudiesMessage::SessionTopicChanged,
                Some(StudiesMessage::LogQuickSession),
            ))
            .width(Length::FillPortion(3)),
            container(kit.input(
                "Data dd/mm (hoje)",
                &state.session_date,
                StudiesMessage::SessionDateChanged,
                Some(StudiesMessage::LogQuickSession),
            ))
            .width(Length::FillPortion(2)),
        ]
        .spacing(SPACE_2),
    );
    let save = kit.button(
        "Registrar",
        ActionKind::Primary,
        StudiesMessage::LogQuickSession,
    );
    kit.section(Icon::Clock, "Registro detalhado", vec![save], body)
}
