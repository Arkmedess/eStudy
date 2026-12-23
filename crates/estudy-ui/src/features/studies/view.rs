//! Interface do módulo de Estudos em abas: Central, Cartões, Erros e Desempenho.

use chrono::NaiveDate;
use estudy_domain::StudyModality;
use estudy_ui_kit::widgets::{icon_svg, pill_chip, segmented_switch, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM,
    FONT_SIZE_2XL, FONT_SIZE_BASE, FONT_SIZE_XS, Icon, RADIUS_CONTROL, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::{button, column, container, row, scrollable, space, text_input};
use iced::{Alignment, Border, Element, Length, Padding};

use super::blocks::Kit;
use super::cards_view::view_cards;
use super::errors_view::view_errors;
use super::links::StudyLinks;
use super::notebook::NotebookPlace;
use super::notebook_view::NotebookSlot;
use super::state::{StudiesMessage, StudiesState, StudiesTab};
use super::stats_view::view_stats;
use super::today_view::Today;

const TAB_SWITCH_ITEMS: [(StudiesTab, &str); 4] = [
    (StudiesTab::CycleAndReviews, "Caderno"),
    (StudiesTab::Flashcards, "Cartões"),
    (StudiesTab::ErrorNotebook, "Erros"),
    (StudiesTab::Analytics, "Desempenho"),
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
        StudiesTab::CycleAndReviews => {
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
                None if open_book => page.notebook(content_width, slot, details),
                None => page.first_use(),
            }
        }
        StudiesTab::Flashcards => {
            let kit = Kit::new(content_width, theme, map_msg.clone());
            with_subjects(state, theme, map_msg, view_cards(state, today, &kit))
        }
        StudiesTab::ErrorNotebook => view_errors(state, &Kit::new(content_width, theme, map_msg)),
        StudiesTab::Analytics => view_stats(state, today, &Kit::new(content_width, theme, map_msg)),
    };
    // O caderno preenche a janela e cada coluna rola sozinha.
    let body: Element<'a, Message> = if open_book {
        body
    } else {
        scrollable(container(body).padding(Padding::ZERO.right(SPACE_3)))
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(5).scroller_width(5),
            ))
            .style(move |_, status| theme.subtle_scrollbar_style(status))
            .height(Length::Fill)
            .into()
    };
    container(
        column![header, container(body).height(Length::Fill)]
            .spacing(SPACE_3)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .padding([SPACE_3, SPACE_4])
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Mesmo cabeçalho de `Tarefas`: ícone, título, visões, captura e ação principal.
fn view_page_header<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    content_width: f32,
    theme: EstudyTheme,
    map_msg: &(impl Fn(StudiesMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let on_tab = map_msg.clone();
    let tab_switch = segmented_switch(
        &TAB_SWITCH_ITEMS,
        state.active_tab,
        move |tab| on_tab(StudiesMessage::SetTab(tab)),
        theme,
    );
    let ochre = CategoryColor::Ochre;
    let tile = container(icon_svg(Icon::GraduationCap, 21.0, ochre.solid(theme)))
        .center_x(Length::Fixed(34.0))
        .center_y(Length::Fixed(34.0))
        .style(move |_| container::Style {
            background: Some(ochre.chip(theme).into()),
            border: Border {
                radius: RADIUS_CONTROL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });
    let mut line = row![
        tile,
        shaped_text(
            "Estudos",
            theme.fs(FONT_SIZE_2XL),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
        tab_switch,
        space().width(Length::Fill),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center);
    {
        let width = if content_width < 920.0 { 208.0 } else { 320.0 };
        let on_quick = map_msg.clone();
        line = line.push(
            text_input("Ideia, link ou 40min cálculo", &state.quick_entry)
                .on_input(move |v| on_quick(StudiesMessage::QuickEntryChanged(v)))
                .on_submit(map_msg(StudiesMessage::SubmitQuickEntry))
                .padding([8.0, 12.0])
                .size(theme.fs(FONT_SIZE_BASE))
                .width(Length::Fixed(width))
                .style(move |_, status| theme.soft_input_style(status)),
        );
    }
    // Sem matéria não há onde registrar.
    if !state.subjects.is_empty() {
        line = line.push(
            button(
                row![
                    icon_svg(Icon::Plus, 15.0, theme.on_accent),
                    shaped_text(
                        "Registrar",
                        theme.fs(FONT_SIZE_BASE),
                        FONT_SANS_SEMIBOLD,
                        theme.on_accent,
                    ),
                ]
                .spacing(5.0)
                .align_y(Alignment::Center),
            )
            .on_press(map_msg(StudiesMessage::ToggleDetails))
            .padding([8.0, 14.0])
            .style(move |_, status| theme.pill_button_style(true, status)),
        );
    }
    line.into()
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
