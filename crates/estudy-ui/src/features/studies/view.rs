//! Interface do módulo de Estudos em Split-View (`4fr / 8fr`), revisão espaçada e *Active Recall*.

use chrono::NaiveDate;
use estudy_domain::{
    RecallRating, ReviewAlgorithm, StudyModality, StudySubject, current_cycle_subject,
    daily_study_minutes_series, minutes_per_subject, overall_question_accuracy,
};
use estudy_ui_kit::widgets::{
    card, color_dot, editorial_page_header, empty_placeholder, hairline_divider, icon_svg,
    metric_stat, pill_chip, progress_track, section_header, segmented_switch, shaped_text,
    soft_surface, status_badge,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SERIF, FONT_SERIF_MEDIUM, FONT_SIZE_2XL, FONT_SIZE_LG, FONT_SIZE_MD, FONT_SIZE_SM,
    FONT_SIZE_XL, FONT_SIZE_XS, Icon, RADIUS_CONTROL, SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_5,
    SPACE_6, SparklineCanvas, SparklineData,
};
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Border, Color, Element, Length};
use std::cmp::Ordering;

use super::analytics_canvas::{SubjectStudyBar, SubjectStudyBarsCanvas};
use super::state::{StudiesMessage, StudiesState, StudiesTab};

const TAB_SWITCH_ITEMS: [(StudiesTab, &str); 4] = [
    (StudiesTab::CycleAndReviews, "Ciclo & Revisões"),
    (StudiesTab::Flashcards, "Flashcards"),
    (StudiesTab::ErrorNotebook, "Caderno de Erros"),
    (StudiesTab::Analytics, "Desempenho"),
];

const ALG_SWITCH_ITEMS: [(ReviewAlgorithm, &str); 2] = [
    (ReviewAlgorithm::Fixed, "1/7/14/30d"),
    (ReviewAlgorithm::Fsrs, "FSRS"),
];

const MODALITY_SWITCH_ITEMS: [(StudyModality, &str); 3] = [
    (StudyModality::Theory, "Teoria"),
    (StudyModality::Questions, "Questões"),
    (StudyModality::Review, "Revisão"),
];

/// Renderiza a tela completa de Estudos no padrão editorial calmo e Split-View responsivo.
pub fn view_studies<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    today: NaiveDate,
    content_width: f32,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let tab_switch = segmented_switch(
        &TAB_SWITCH_ITEMS,
        state.active_tab,
        {
            let map = map_msg.clone();
            move |tab| map(StudiesMessage::SetTab(tab))
        },
        theme,
    );

    let header = editorial_page_header(
        "ESTUDY  /  ESTUDOS",
        "Framework de Estudos",
        "Cadência, revisões espaçadas e retenção ativa",
        Some(tab_switch),
        theme,
    );

    let banner = view_framework_banner(state, theme, map_msg.clone());
    let kpi_row = view_framework_kpis(state, today, content_width, theme);

    let left_pane = view_cycle_column(state, theme, map_msg.clone());
    let right_pane = view_workspace_column(state, today, content_width, theme, map_msg);

    let split_body: Element<'a, Message> = if content_width >= 960.0 {
        row![
            container(left_pane).width(Length::FillPortion(4)),
            container(right_pane).width(Length::FillPortion(8)),
        ]
        .spacing(SPACE_4)
        .align_y(Alignment::Start)
        .width(Length::Fill)
        .into()
    } else {
        column![left_pane, right_pane]
            .spacing(SPACE_4)
            .width(Length::Fill)
            .into()
    };

    scrollable(
        container(
            container(
                column![header, banner, kpi_row, split_body]
                    .spacing(SPACE_4)
                    .width(Length::Fill),
            )
            .max_width(1360.0)
            .width(Length::Fill),
        )
        .padding([SPACE_5, SPACE_6])
        .center_x(Length::Fill)
        .width(Length::Fill),
    )
    .direction(scrollable::Direction::Vertical(
        scrollable::Scrollbar::new().width(5).scroller_width(5),
    ))
    .style(move |_, status| theme.subtle_scrollbar_style(status))
    .height(Length::Fill)
    .into()
}

fn view_cycle_column<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let spotlight = view_cycle_spotlight_card(state, theme, map_msg.clone());
    let list_card = view_cycle_list_card(state, theme, map_msg);
    column![spotlight, list_card]
        .spacing(SPACE_4)
        .width(Length::Fill)
        .into()
}

fn view_cycle_spotlight_card<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let Some(current) = current_cycle_subject(&state.subjects) else {
        return card(
            empty_placeholder(
                Icon::GraduationCap,
                "Ciclo vazio",
                "Adicione sua primeira matéria abaixo para começar a rotacionar o foco.",
                None,
                theme,
            ),
            theme,
        )
        .width(Length::Fill)
        .into();
    };

    let cat = CategoryColor::from_index(current.color_index);
    let color = cat.solid(theme);
    let pct = current.progress_pct();
    let ratio = f32::from(pct) / 100.0;
    let actions = view_cycle_spotlight_actions(current, theme, map_msg);

    card(
        column![
            row![
                shaped_text(
                    "MATÉRIA DA VEZ",
                    FONT_SIZE_XS,
                    FONT_SANS_SEMIBOLD,
                    theme.text_muted
                ),
                container(status_badge(format!("{pct}% da meta"), color, theme))
                    .align_x(Alignment::End)
                    .width(Length::Fill),
            ]
            .align_y(Alignment::Center),
            row![
                color_dot(color),
                text(&current.name)
                    .size(FONT_SIZE_XL)
                    .font(FONT_SERIF_MEDIUM)
                    .color(theme.text_primary)
                    .shaping(text::Shaping::Advanced),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
            progress_track(ratio, color, theme),
            shaped_text(
                format!(
                    "{} de {} minutos neste giro do ciclo",
                    current.completed_minutes, current.target_minutes
                ),
                FONT_SIZE_SM,
                FONT_MONO,
                theme.text_muted,
            ),
            actions,
        ]
        .spacing(SPACE_3)
        .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_cycle_spotlight_actions<'a, Message: Clone + 'a>(
    current: &'a StudySubject,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let subject_id = current.id.clone();

    let focus_btn = button(
        row![
            icon_svg(Icon::Play, 14.0, theme.on_accent),
            shaped_text(
                "Focar agora",
                FONT_SIZE_SM,
                FONT_SANS_SEMIBOLD,
                theme.on_accent
            ),
        ]
        .spacing(6.0)
        .align_y(Alignment::Center),
    )
    .on_press(map_msg(StudiesMessage::StartSubjectFocus(
        subject_id.clone(),
    )))
    .padding([7.0, 14.0])
    .style(move |_, status| theme.primary_button_style(status));

    let quick_25 = button(shaped_text(
        "+25m",
        FONT_SIZE_SM,
        FONT_MONO,
        theme.text_primary,
    ))
    .on_press(map_msg(StudiesMessage::RecordCycleMinutes {
        subject_id,
        minutes: 25,
    }))
    .padding([7.0, 12.0])
    .style(move |_, status| theme.ghost_button_style(status));

    let turn_btn = button(
        row![
            icon_svg(Icon::RotateCcw, 13.0, theme.text_muted),
            shaped_text(
                "Passar vez",
                FONT_SIZE_SM,
                FONT_SANS_MEDIUM,
                theme.text_muted
            ),
        ]
        .spacing(5.0)
        .align_y(Alignment::Center),
    )
    .on_press(map_msg(StudiesMessage::AdvanceCycleTurn))
    .padding([7.0, 10.0])
    .style(move |_, status| theme.subtle_button_style(status));

    row![focus_btn, quick_25, turn_btn]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .wrap()
        .into()
}

fn view_cycle_list_card<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let mut rows = column![].spacing(SPACE_2).width(Length::Fill);
    for subject in &state.subjects {
        let is_selected = state.selected_subject_id.as_ref() == Some(&subject.id);
        rows = rows.push(view_subject_row(
            subject,
            is_selected,
            theme,
            map_msg.clone(),
        ));
    }

    let on_input = map_msg.clone();
    let on_submit = map_msg.clone();
    let capture_input = text_input("+ Nova matéria no ciclo...", &state.new_subject_name)
        .on_input(move |v| on_input(StudiesMessage::NewSubjectNameChanged(v)))
        .on_submit(on_submit(StudiesMessage::CreateSubject))
        .padding([8.0, 12.0])
        .size(FONT_SIZE_SM)
        .style(move |_, status| theme.soft_input_style(status))
        .width(Length::Fill);

    let add_btn = button(icon_svg(Icon::Plus, 15.0, theme.on_accent))
        .on_press(map_msg(StudiesMessage::CreateSubject))
        .padding([8.0, 12.0])
        .style(move |_, status| theme.primary_button_style(status));

    card(
        column![
            section_header(Icon::GraduationCap, "Ordem do Ciclo", theme),
            hairline_divider(theme),
            rows,
            row![capture_input, add_btn]
                .spacing(SPACE_2)
                .align_y(Alignment::Center)
                .width(Length::Fill),
        ]
        .spacing(SPACE_3)
        .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_subject_row<'a, Message: Clone + 'a>(
    subject: &'a StudySubject,
    selected: bool,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let color = CategoryColor::from_index(subject.color_index).solid(theme);
    let sub_id = subject.id.clone();

    let dot_btn = button(color_dot(color))
        .on_press(map_msg(StudiesMessage::CycleSubjectColor(sub_id.clone())))
        .padding([6.0, 6.0])
        .style(move |_, status| theme.subtle_button_style(status));

    let select_btn = button(
        column![
            shaped_text(
                &subject.name,
                FONT_SIZE_MD,
                if selected {
                    FONT_SANS_SEMIBOLD
                } else {
                    FONT_SANS_MEDIUM
                },
                theme.text_primary,
            ),
            shaped_text(
                format!("{}/{}m", subject.completed_minutes, subject.target_minutes),
                FONT_SIZE_XS,
                FONT_MONO,
                theme.text_muted,
            ),
        ]
        .spacing(2.0)
        .width(Length::Fill),
    )
    .on_press(map_msg(StudiesMessage::SelectSubject(sub_id.clone())))
    .padding([4.0, 6.0])
    .width(Length::Fill)
    .style(move |_, status| theme.subtle_button_style(status));

    let add_15 = button(shaped_text("+15m", FONT_SIZE_XS, FONT_MONO, theme.accent))
        .on_press(map_msg(StudiesMessage::RecordCycleMinutes {
            subject_id: sub_id.clone(),
            minutes: 15,
        }))
        .padding([5.0, 8.0])
        .style(move |_, status| theme.ghost_button_style(status));

    let del_btn = button(icon_svg(Icon::Trash2, 13.0, theme.text_muted))
        .on_press(map_msg(StudiesMessage::RemoveSubject(sub_id)))
        .padding([5.0, 6.0])
        .style(move |_, status| theme.subtle_button_style(status));

    let row_content = row![dot_btn, select_btn, add_15, del_btn]
        .spacing(SPACE_1)
        .align_y(Alignment::Center)
        .width(Length::Fill);

    container(row_content)
        .padding([SPACE_1, SPACE_2])
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(
                if selected {
                    theme.accent_subtle
                } else {
                    theme.surface_soft
                }
                .into(),
            ),
            border: Border {
                color: if selected {
                    theme.accent
                } else {
                    Color::TRANSPARENT
                },
                width: if selected { 1.0 } else { 0.0 },
                radius: RADIUS_CONTROL.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn view_workspace_column<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    today: NaiveDate,
    content_width: f32,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    match state.active_tab {
        StudiesTab::CycleAndReviews => view_reviews_and_session_tab(state, today, theme, map_msg),
        StudiesTab::Flashcards => view_flashcards_tab(state, today, theme, map_msg),
        StudiesTab::ErrorNotebook => view_error_notebook_tab(state, content_width, theme, map_msg),
        StudiesTab::Analytics => view_analytics_tab(state, today, content_width, theme),
    }
}

fn view_reviews_and_session_tab<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    today: NaiveDate,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let quick_session = view_quick_session_card(state, theme, map_msg.clone());
    let reviews_card = view_spaced_reviews_card(state, today, theme, map_msg);
    column![quick_session, reviews_card]
        .spacing(SPACE_4)
        .width(Length::Fill)
        .into()
}

fn view_quick_session_card<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let subject_label = state
        .active_subject()
        .map_or("Selecione uma matéria", |s| s.name.as_str());

    let modality_switch = segmented_switch(
        &MODALITY_SWITCH_ITEMS,
        state.session_modality,
        {
            let map = map_msg.clone();
            move |m| map(StudiesMessage::QuickSessionModalityChanged(m))
        },
        theme,
    );

    let mut dur_row = row![].spacing(6.0).align_y(Alignment::Center);
    for mins in [15_u16, 25, 50] {
        dur_row = dur_row.push(pill_chip(
            format!("{mins}m"),
            None,
            None,
            state.session_minutes == mins,
            map_msg(StudiesMessage::QuickSessionDurationChanged(mins)),
            theme,
        ));
    }

    let mut controls = row![modality_switch, dur_row]
        .spacing(SPACE_3)
        .align_y(Alignment::Center);

    if state.session_modality == StudyModality::Questions {
        let on_tot = map_msg.clone();
        let on_right = map_msg.clone();
        controls = controls
            .push(
                text_input("Certas", &state.session_questions_right)
                    .on_input(move |v| on_right(StudiesMessage::QuickQuestionsRightChanged(v)))
                    .padding([6.0, 10.0])
                    .width(Length::Fixed(78.0))
                    .size(FONT_SIZE_SM)
                    .style(move |_, status| theme.soft_input_style(status)),
            )
            .push(
                text_input("Total", &state.session_questions_total)
                    .on_input(move |v| on_tot(StudiesMessage::QuickQuestionsTotalChanged(v)))
                    .padding([6.0, 10.0])
                    .width(Length::Fixed(78.0))
                    .size(FONT_SIZE_SM)
                    .style(move |_, status| theme.soft_input_style(status)),
            );
    }

    let save_btn = button(shaped_text(
        "Registrar bloco",
        FONT_SIZE_SM,
        FONT_SANS_SEMIBOLD,
        theme.on_accent,
    ))
    .on_press(map_msg(StudiesMessage::LogQuickSession))
    .padding([7.0, 14.0])
    .style(move |_, status| theme.primary_button_style(status));

    card(
        column![
            row![
                section_header(
                    Icon::Clock,
                    format!("Registro rápido · {subject_label}"),
                    theme
                ),
                container(save_btn)
                    .align_x(Alignment::End)
                    .width(Length::Fill),
            ]
            .align_y(Alignment::Center),
            controls.wrap(),
        ]
        .spacing(SPACE_3)
        .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_spaced_reviews_card<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    today: NaiveDate,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let alg_switch = segmented_switch(
        &ALG_SWITCH_ITEMS,
        state.new_review_algorithm,
        {
            let map = map_msg.clone();
            move |alg| map(StudiesMessage::NewReviewAlgorithmChanged(alg))
        },
        theme,
    );

    let on_topic_input = map_msg.clone();
    let on_topic_submit = map_msg.clone();
    let topic_input = text_input(
        "+ Novo tópico para revisão espaçada...",
        &state.new_review_topic,
    )
    .on_input(move |v| on_topic_input(StudiesMessage::NewReviewTopicChanged(v)))
    .on_submit(on_topic_submit(StudiesMessage::CreateReview))
    .padding([8.0, 12.0])
    .size(FONT_SIZE_SM)
    .style(move |_, status| theme.soft_input_style(status))
    .width(Length::Fill);

    let create_btn = button(icon_svg(Icon::Plus, 15.0, theme.on_accent))
        .on_press(map_msg(StudiesMessage::CreateReview))
        .padding([8.0, 12.0])
        .style(move |_, status| theme.primary_button_style(status));

    let mut list = column![].spacing(SPACE_2).width(Length::Fill);
    if state.reviews.is_empty() {
        list = list.push(empty_placeholder(
            Icon::RotateCcw,
            "Sem revisões na fila",
            "Adicione um tópico estudado hoje para agendar intervalos automáticos.",
            None,
            theme,
        ));
    } else {
        for review in &state.reviews {
            let subject_name = state.subject_name(&review.subject_id);
            list = list.push(view_review_item(
                review,
                subject_name,
                today,
                theme,
                map_msg.clone(),
            ));
        }
    }

    card(
        column![
            row![
                section_header(Icon::RotateCcw, "Revisões Espaçadas", theme),
                container(alg_switch)
                    .align_x(Alignment::End)
                    .width(Length::Fill),
            ]
            .align_y(Alignment::Center),
            row![topic_input, create_btn]
                .spacing(SPACE_2)
                .align_y(Alignment::Center),
            hairline_divider(theme),
            list,
        ]
        .spacing(SPACE_3)
        .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_review_item<'a, Message: Clone + 'a>(
    review: &'a estudy_domain::SpacedReview,
    subject_name: &'a str,
    today: NaiveDate,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let is_due = review.due_date <= today;
    let status_text = match review.due_date.cmp(&today) {
        Ordering::Less => format!("Atrasada ({})", review.due_date.format("%d/%m")),
        Ordering::Equal => "Para hoje".to_string(),
        Ordering::Greater => format!(
            "Em {}d ({})",
            review.interval_days,
            review.due_date.format("%d/%m")
        ),
    };
    let status_color = if is_due { theme.warning } else { theme.success };

    let mut ratings = row![].spacing(6.0).align_y(Alignment::Center);
    for rating in RecallRating::ALL {
        let rev_id = review.id.clone();
        ratings = ratings.push(
            button(shaped_text(
                rating.label(),
                FONT_SIZE_XS,
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ))
            .on_press(map_msg(StudiesMessage::RateReview {
                review_id: rev_id,
                rating,
            }))
            .padding([5.0, 9.0])
            .style(move |_, status| theme.ghost_button_style(status)),
        );
    }

    let rev_id = review.id.clone();
    let del_btn = button(icon_svg(Icon::Trash2, 13.0, theme.text_muted))
        .on_press(map_msg(StudiesMessage::RemoveReview(rev_id)))
        .padding([4.0, 6.0])
        .style(move |_, status| theme.subtle_button_style(status));

    soft_surface(
        column![
            row![
                column![
                    shaped_text(
                        &review.topic_title,
                        FONT_SIZE_MD,
                        FONT_SANS_SEMIBOLD,
                        theme.text_primary,
                    ),
                    shaped_text(
                        format!("{subject_name} · {}", review.algorithm.label()),
                        FONT_SIZE_XS,
                        FONT_SANS,
                        theme.text_muted,
                    ),
                ]
                .spacing(2.0)
                .width(Length::Fill),
                status_badge(status_text, status_color, theme),
                del_btn,
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
            ratings.wrap(),
        ]
        .spacing(SPACE_2)
        .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_flashcards_tab<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    today: NaiveDate,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let recall_card = view_flashcard_stage(state, today, theme, map_msg.clone());
    let create_card = view_new_flashcard_card(state, theme, map_msg);
    column![recall_card, create_card]
        .spacing(SPACE_4)
        .width(Length::Fill)
        .into()
}

fn view_flashcard_stage<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    today: NaiveDate,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let Some(active) = state.active_flashcard(today) else {
        return card(
            empty_placeholder(
                Icon::Brain,
                "Nenhum flashcard criado",
                "Crie seu primeiro par pergunta/resposta logo abaixo para praticar Active Recall.",
                None,
                theme,
            ),
            theme,
        )
        .width(Length::Fill)
        .into();
    };

    let subject_label = state.subject_name(&active.subject_id);
    let pending_cards = state
        .flashcards
        .iter()
        .filter(|f| f.due_date <= today)
        .count();

    let body_section: Element<'a, Message> = if state.flashcard_revealed {
        let mut rate_row = row![].spacing(SPACE_2).align_y(Alignment::Center);
        for rating in RecallRating::ALL {
            let is_good = matches!(rating, RecallRating::Good | RecallRating::Easy);
            rate_row = rate_row.push(
                button(shaped_text(
                    rating.label(),
                    FONT_SIZE_SM,
                    FONT_SANS_SEMIBOLD,
                    if is_good {
                        theme.on_accent
                    } else {
                        theme.text_primary
                    },
                ))
                .on_press(map_msg(StudiesMessage::RateActiveFlashcard(rating)))
                .padding([8.0, 14.0])
                .style(move |_, status| {
                    if is_good {
                        theme.primary_button_style(status)
                    } else {
                        theme.ghost_button_style(status)
                    }
                }),
            );
        }
        column![
            hairline_divider(theme),
            shaped_text("RESPOSTA", FONT_SIZE_XS, FONT_SANS_SEMIBOLD, theme.accent),
            shaped_text(&active.back_md, FONT_SIZE_LG, FONT_SANS, theme.text_primary),
            rate_row.wrap(),
        ]
        .spacing(SPACE_3)
        .into()
    } else {
        button(shaped_text(
            "Virar carta e conferir resposta",
            FONT_SIZE_SM,
            FONT_SANS_SEMIBOLD,
            theme.on_accent,
        ))
        .on_press(map_msg(StudiesMessage::FlipFlashcard))
        .padding([9.0, 18.0])
        .style(move |_, status| theme.primary_button_style(status))
        .into()
    };

    card(
        column![
            row![
                status_badge(
                    format!("{subject_label} · {pending_cards} pendentes"),
                    theme.accent,
                    theme
                ),
                container(shaped_text(
                    format!(
                        "intervalo atual: {}d · {} acertos",
                        active.interval_days, active.reps
                    ),
                    FONT_SIZE_XS,
                    FONT_MONO,
                    theme.text_muted,
                ))
                .align_x(Alignment::End)
                .width(Length::Fill),
            ]
            .align_y(Alignment::Center),
            text(&active.front_md)
                .size(FONT_SIZE_2XL)
                .font(FONT_SERIF)
                .color(theme.text_primary)
                .shaping(text::Shaping::Advanced),
            body_section,
        ]
        .spacing(SPACE_4)
        .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_new_flashcard_card<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let on_front = map_msg.clone();
    let on_back = map_msg.clone();
    card(
        column![
            section_header(Icon::Plus, "Novo flashcard na matéria ativa", theme),
            row![
                text_input("Frente (pergunta)...", &state.new_flashcard_front)
                    .on_input(move |v| on_front(StudiesMessage::NewFlashcardFrontChanged(v)))
                    .padding([8.0, 12.0])
                    .size(FONT_SIZE_SM)
                    .style(move |_, status| theme.soft_input_style(status))
                    .width(Length::Fill),
                text_input("Verso (resposta)...", &state.new_flashcard_back)
                    .on_input(move |v| on_back(StudiesMessage::NewFlashcardBackChanged(v)))
                    .on_submit(map_msg(StudiesMessage::CreateFlashcard))
                    .padding([8.0, 12.0])
                    .size(FONT_SIZE_SM)
                    .style(move |_, status| theme.soft_input_style(status))
                    .width(Length::Fill),
                button(shaped_text(
                    "Adicionar",
                    FONT_SIZE_SM,
                    FONT_SANS_SEMIBOLD,
                    theme.on_accent,
                ))
                .on_press(map_msg(StudiesMessage::CreateFlashcard))
                .padding([8.0, 14.0])
                .style(move |_, status| theme.primary_button_style(status)),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center)
            .wrap(),
        ]
        .spacing(SPACE_3)
        .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_error_notebook_tab<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    content_width: f32,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let on_quick = map_msg.clone();
    let on_submit = map_msg.clone();
    let list_card = card(
        column![
            section_header(Icon::BookX, "Registros de Erro", theme),
            row![
                text_input("+ Registrar erro rápido...", &state.quick_error_summary)
                    .on_input(move |v| on_quick(StudiesMessage::QuickErrorSummaryChanged(v)))
                    .on_submit(on_submit(StudiesMessage::CreateErrorNote))
                    .padding([8.0, 12.0])
                    .size(FONT_SIZE_SM)
                    .style(move |_, status| theme.soft_input_style(status))
                    .width(Length::Fill),
                button(icon_svg(Icon::Plus, 15.0, theme.on_accent))
                    .on_press(map_msg(StudiesMessage::CreateErrorNote))
                    .padding([8.0, 12.0])
                    .style(move |_, status| theme.primary_button_style(status)),
            ]
            .spacing(SPACE_2),
            hairline_divider(theme),
            view_error_list(state, theme, map_msg.clone()),
        ]
        .spacing(SPACE_3)
        .width(Length::Fill),
        theme,
    )
    .width(Length::Fill);

    let editor_card = view_error_detail_card(state, theme, map_msg);

    if content_width >= 1040.0 {
        row![
            container(list_card).width(Length::FillPortion(5)),
            container(editor_card).width(Length::FillPortion(7)),
        ]
        .spacing(SPACE_4)
        .align_y(Alignment::Start)
        .width(Length::Fill)
        .into()
    } else {
        column![list_card, editor_card]
            .spacing(SPACE_4)
            .width(Length::Fill)
            .into()
    }
}

fn view_error_list<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    if state.error_notes.is_empty() {
        return empty_placeholder(
            Icon::BookX,
            "Caderno de erros limpo",
            "Anote aqui questões que você errou para revisar causa e correção.",
            None,
            theme,
        );
    }

    let mut col = column![].spacing(SPACE_2).width(Length::Fill);
    for err in &state.error_notes {
        let selected = state.selected_error_id.as_ref() == Some(&err.id);
        let sub_name = state.subject_name(&err.subject_id);
        let err_id = err.id.clone();
        col = col.push(
            button(
                column![
                    shaped_text(
                        &err.question_summary,
                        FONT_SIZE_SM,
                        if selected {
                            FONT_SANS_SEMIBOLD
                        } else {
                            FONT_SANS_MEDIUM
                        },
                        theme.text_primary,
                    ),
                    shaped_text(
                        format!("{sub_name} · {}", err.created_at.format("%d/%m")),
                        FONT_SIZE_XS,
                        FONT_MONO,
                        theme.text_muted,
                    ),
                ]
                .spacing(2.0)
                .width(Length::Fill),
            )
            .on_press(map_msg(StudiesMessage::SelectErrorNote(err_id)))
            .padding([8.0, 10.0])
            .width(Length::Fill)
            .style(move |_, status| {
                if selected {
                    button::Style {
                        background: Some(theme.accent_subtle.into()),
                        text_color: theme.text_primary,
                        border: Border {
                            color: theme.accent,
                            width: 1.0,
                            radius: RADIUS_CONTROL.into(),
                        },
                        ..button::Style::default()
                    }
                } else {
                    theme.ghost_button_style(status)
                }
            }),
        );
    }
    col.into()
}

fn view_error_detail_card<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let Some(err) = state.active_error_note() else {
        return card(
            empty_placeholder(
                Icon::BookX,
                "Nenhum erro selecionado",
                "Escolha um item à esquerda ou capture um novo erro acima.",
                None,
                theme,
            ),
            theme,
        )
        .width(Length::Fill)
        .into();
    };

    let err_id = err.id.clone();
    let on_q = map_msg.clone();
    let on_r = map_msg.clone();
    let on_c = map_msg.clone();

    card(
        column![
            row![
                shaped_text(
                    state.subject_name(&err.subject_id),
                    FONT_SIZE_XS,
                    FONT_SANS_SEMIBOLD,
                    theme.accent,
                ),
                container(
                    button(icon_svg(Icon::Trash2, 14.0, theme.danger))
                        .on_press(map_msg(StudiesMessage::RemoveErrorNote(err_id)))
                        .padding([4.0, 6.0])
                        .style(move |_, status| theme.subtle_button_style(status)),
                )
                .align_x(Alignment::End)
                .width(Length::Fill),
            ]
            .align_y(Alignment::Center),
            shaped_text(
                "Questão ou contexto",
                FONT_SIZE_XS,
                FONT_SANS_SEMIBOLD,
                theme.text_muted
            ),
            text_input("Resumo da questão...", &err.question_summary)
                .on_input(move |v| on_q(StudiesMessage::ErrorQuestionChanged(v)))
                .padding([8.0, 12.0])
                .size(FONT_SIZE_SM)
                .style(move |_, status| theme.soft_input_style(status))
                .width(Length::Fill),
            shaped_text(
                "Por que errei?",
                FONT_SIZE_XS,
                FONT_SANS_SEMIBOLD,
                theme.text_muted
            ),
            text_input("Causa da falha...", &err.mistake_reason)
                .on_input(move |v| on_r(StudiesMessage::ErrorReasonChanged(v)))
                .padding([8.0, 12.0])
                .size(FONT_SIZE_SM)
                .style(move |_, status| theme.soft_input_style(status))
                .width(Length::Fill),
            shaped_text(
                "Regra / Correção",
                FONT_SIZE_XS,
                FONT_SANS_SEMIBOLD,
                theme.text_muted
            ),
            text_input("Como resolver da próxima vez...", &err.correction_md)
                .on_input(move |v| on_c(StudiesMessage::ErrorCorrectionChanged(v)))
                .padding([8.0, 12.0])
                .size(FONT_SIZE_SM)
                .style(move |_, status| theme.soft_input_style(status))
                .width(Length::Fill),
        ]
        .spacing(SPACE_3)
        .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_analytics_tab<'a, Message: 'a>(
    state: &'a StudiesState,
    today: NaiveDate,
    content_width: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let total_minutes: u32 = state
        .sessions
        .iter()
        .map(|s| u32::from(s.duration_minutes))
        .sum();
    let total_label = if total_minutes >= 60 {
        format!("{}h{:02}m", total_minutes / 60, total_minutes % 60)
    } else {
        format!("{total_minutes}m")
    };
    let accuracy = overall_question_accuracy(&state.sessions)
        .map_or_else(|| "—".to_string(), |pct| format!("{pct}%"));
    let pending_due = state.pending_due_count(today);

    let kpi_row = row![
        container(metric_stat(
            "Tempo acumulado",
            total_label,
            "Total registrado nas matérias",
            theme.accent,
            theme,
        ))
        .width(Length::Fill),
        container(metric_stat(
            "Precisão em questões",
            accuracy,
            "Acertos em baterias resolvidas",
            theme.success,
            theme,
        ))
        .width(Length::Fill),
        container(metric_stat(
            "Revisões pendentes",
            pending_due.to_string(),
            "Itens vencidos até hoje",
            theme.warning,
            theme,
        ))
        .width(Length::Fill),
    ]
    .spacing(SPACE_3)
    .width(Length::Fill);

    let bars_card = view_analytics_bars_card(state, theme);
    let spark_card = view_analytics_spark_card(state, today, theme);

    if content_width >= 1120.0 {
        column![
            kpi_row,
            row![
                container(bars_card).width(Length::FillPortion(6)),
                container(spark_card).width(Length::FillPortion(6)),
            ]
            .spacing(SPACE_4)
            .width(Length::Fill),
        ]
        .spacing(SPACE_4)
        .width(Length::Fill)
        .into()
    } else {
        column![kpi_row, bars_card, spark_card]
            .spacing(SPACE_4)
            .width(Length::Fill)
            .into()
    }
}

fn view_analytics_bars_card<'a, Message: 'a>(
    state: &'a StudiesState,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let totals = minutes_per_subject(&state.subjects, &state.sessions);
    let bars: Vec<SubjectStudyBar> = state
        .subjects
        .iter()
        .map(|sub| {
            let minutes = totals
                .iter()
                .find(|(id, _)| *id == sub.id)
                .map_or(0, |(_, mins)| *mins);
            SubjectStudyBar {
                label: sub.name.clone(),
                minutes,
                color: CategoryColor::from_index(sub.color_index).solid(theme),
            }
        })
        .collect();

    card(
        column![
            section_header(Icon::BarChart3, "Tempo por Matéria", theme),
            hairline_divider(theme),
            container(
                SubjectStudyBarsCanvas {
                    bars,
                    track_color: theme.surface_soft,
                    text_color: theme.text_primary,
                    muted_color: theme.text_muted,
                }
                .into_canvas()
                .width(Length::Fill)
                .height(Length::Fixed(185.0)),
            )
            .width(Length::Fill)
            .height(Length::Fixed(185.0)),
        ]
        .spacing(SPACE_3)
        .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_analytics_spark_card<'a, Message: 'a>(
    state: &'a StudiesState,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let daily = daily_study_minutes_series(&state.sessions, today, 14);
    card(
        column![
            section_header(Icon::Flame, "Ritmo dos Últimos 14 Dias", theme),
            hairline_divider(theme),
            container(
                SparklineCanvas {
                    data: SparklineData::new(daily),
                    stroke_color: theme.accent,
                    fill_color: theme.accent_subtle,
                    grid_color: theme.border_subtle,
                }
                .into_canvas()
                .width(Length::Fill)
                .height(Length::Fixed(150.0)),
            )
            .width(Length::Fill)
            .height(Length::Fixed(150.0)),
        ]
        .spacing(SPACE_3)
        .width(Length::Fill),
        theme,
    )
    .width(Length::Fill)
    .into()
}

/// Banner superior do Framework de Estudos (inspirado no modelo Estuddy).
fn view_framework_banner<'a, Message: Clone + 'a>(
    state: &'a StudiesState,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let active_subject = current_cycle_subject(&state.subjects);
    let subject_count = state.subjects.len();
    let subtitle = if let Some(subj) = active_subject {
        format!(
            "{subject_count} matéria(s) no ciclo · Vez atual: {}",
            subj.name
        )
    } else {
        format!("{subject_count} matéria(s) cadastrada(s) · Meta semanal: 20h")
    };

    let actions_row = view_framework_banner_actions(active_subject, theme, map_msg);

    container(
        row![
            row![
                container(icon_svg(Icon::GraduationCap, 22.0, theme.accent))
                    .padding(SPACE_2)
                    .style(move |_| container::Style {
                        background: Some(theme.accent_subtle.into()),
                        border: Border {
                            color: Color {
                                a: 0.35,
                                ..theme.accent
                            },
                            width: 1.0,
                            radius: RADIUS_CONTROL.into(),
                        },
                        ..container::Style::default()
                    }),
                column![
                    shaped_text(
                        "FRAMEWORK DE ESTUDOS",
                        FONT_SIZE_LG,
                        FONT_SANS_SEMIBOLD,
                        theme.text_primary,
                    ),
                    shaped_text(subtitle, FONT_SIZE_SM, FONT_SANS, theme.text_muted),
                ]
                .spacing(2.0),
            ]
            .spacing(SPACE_3)
            .align_y(Alignment::Center)
            .width(Length::Fill),
            actions_row,
        ]
        .spacing(SPACE_3)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .padding([SPACE_3, SPACE_4])
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(theme.card.into()),
        border: Border {
            color: Color {
                a: 0.35,
                ..theme.accent
            },
            width: 1.0,
            radius: RADIUS_CONTROL.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn view_framework_banner_actions<'a, Message: Clone + 'a>(
    active_subject: Option<&'a StudySubject>,
    theme: EstudyTheme,
    map_msg: impl Fn(StudiesMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let mut actions_row = row![].spacing(SPACE_2).align_y(Alignment::Center);
    let Some(subj) = active_subject else {
        return actions_row.into();
    };
    let sid = subj.id.clone();
    actions_row = actions_row
        .push(
            button(shaped_text(
                "+25m",
                FONT_SIZE_SM,
                FONT_MONO,
                theme.text_primary,
            ))
            .on_press(map_msg(StudiesMessage::RecordCycleMinutes {
                subject_id: sid.clone(),
                minutes: 25,
            }))
            .padding([6.0, 10.0])
            .style(move |_, status| theme.subtle_button_style(status)),
        )
        .push(
            button(shaped_text(
                "Avançar",
                FONT_SIZE_SM,
                FONT_SANS_MEDIUM,
                theme.text_primary,
            ))
            .on_press(map_msg(StudiesMessage::AdvanceCycleTurn))
            .padding([6.0, 10.0])
            .style(move |_, status| theme.subtle_button_style(status)),
        )
        .push(
            button(
                row![
                    icon_svg(Icon::Play, 14.0, theme.on_accent),
                    shaped_text(
                        "Iniciar Foco",
                        FONT_SIZE_SM,
                        FONT_SANS_SEMIBOLD,
                        theme.on_accent,
                    ),
                ]
                .spacing(6.0)
                .align_y(Alignment::Center),
            )
            .on_press(map_msg(StudiesMessage::StartSubjectFocus(sid)))
            .padding([6.0, 12.0])
            .style(move |_, status| theme.primary_button_style(status)),
        );
    actions_row.into()
}

/// Linha de 4 KPIs do Framework de Estudos (Tempo, Questões, Assertividade, Retenção).
fn view_framework_kpis<'a, Message: 'a>(
    state: &'a StudiesState,
    today: NaiveDate,
    content_width: f32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let total_minutes: u32 = state
        .sessions
        .iter()
        .map(|s| u32::from(s.duration_minutes))
        .sum();
    let hours = total_minutes / 60;
    let mins = total_minutes % 60;
    let weekly_goal_minutes = 20_u16 * 60;
    let total_u16 = u16::try_from(total_minutes).unwrap_or(u16::MAX);
    let time_ratio = (f32::from(total_u16) / f32::from(weekly_goal_minutes)).clamp(0.0, 1.0);

    let q_right: u32 = state
        .sessions
        .iter()
        .map(|s| u32::from(s.questions_right))
        .sum();
    let q_total: u32 = state
        .sessions
        .iter()
        .map(|s| u32::from(s.questions_total))
        .sum();
    let accuracy_pct = f32::from(overall_question_accuracy(&state.sessions).unwrap_or(0));
    let q_ratio = (accuracy_pct / 100.0).clamp(0.0, 1.0);

    let due_reviews = state.reviews.iter().filter(|r| r.due_date <= today).count();
    let active_name = current_cycle_subject(&state.subjects).map_or("Nenhuma", |s| s.name.as_str());

    let kpi_time = view_kpi_card(
        Icon::Timer,
        "TEMPO DE FOCO",
        format!("{hours}h{mins:02}m"),
        "Meta semanal: 20h".to_string(),
        time_ratio,
        theme.accent,
        theme,
    );
    let kpi_questions = view_kpi_card(
        Icon::CheckSquare,
        "PLACAR DE QUESTÕES",
        q_total.to_string(),
        format!("{q_right} acertos"),
        q_ratio,
        theme.success,
        theme,
    );
    let kpi_accuracy = view_kpi_card(
        Icon::TrendingUp,
        "ASSERTIVIDADE GERAL",
        format!("{accuracy_pct:.0}%"),
        if q_total == 0 {
            "Registre questões".to_string()
        } else if accuracy_pct >= 75.0 {
            "Excelente fixação".to_string()
        } else {
            "Reforce revisões".to_string()
        },
        q_ratio,
        theme.accent,
        theme,
    );
    let kpi_retention = view_kpi_card(
        Icon::Repeat,
        "RADAR DE RETENÇÃO",
        format!("{due_reviews}"),
        format!("Vez: {active_name}"),
        if due_reviews == 0 { 1.0 } else { 0.4 },
        if due_reviews > 0 {
            theme.warning
        } else {
            theme.success
        },
        theme,
    );

    if content_width >= 860.0 {
        row![kpi_time, kpi_questions, kpi_accuracy, kpi_retention]
            .spacing(SPACE_3)
            .width(Length::Fill)
            .into()
    } else {
        column![
            row![kpi_time, kpi_questions].spacing(SPACE_3),
            row![kpi_accuracy, kpi_retention].spacing(SPACE_3),
        ]
        .spacing(SPACE_3)
        .width(Length::Fill)
        .into()
    }
}

fn view_kpi_card<'a, Message: 'a>(
    icon: Icon,
    label: &'static str,
    value: String,
    caption: String,
    progress: f32,
    accent_color: Color,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    card(
        column![
            row![
                icon_svg(icon, 14.0, accent_color),
                shaped_text(label, FONT_SIZE_XS, FONT_SANS_SEMIBOLD, theme.text_muted),
            ]
            .spacing(6.0)
            .align_y(Alignment::Center),
            shaped_text(value, FONT_SIZE_XL, FONT_MONO, theme.text_primary),
            progress_track(progress, accent_color, theme),
            shaped_text(caption, FONT_SIZE_XS, FONT_SANS, theme.text_muted),
        ]
        .spacing(SPACE_1)
        .width(Length::Fill),
        theme,
    )
    .padding(SPACE_3)
    .width(Length::Fill)
    .into()
}
