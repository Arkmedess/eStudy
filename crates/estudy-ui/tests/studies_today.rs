//! Aba Hoje dos Estudos: registro em uma linha, revisão e vínculos com tarefas e leituras.

#![allow(clippy::expect_used)]

use std::sync::Arc;

use chrono::{DateTime, Days, NaiveDate};
use estudy_domain::{ClockPort, FixedClock, PomodoroPreset, RecallRating};
use estudy_ui::features::bookshelf::BookshelfMessage;
use estudy_ui::features::focus::FocusMessage;
use estudy_ui::features::projects::ProjectsMessage;
use estudy_ui::features::studies::{ReviewItem, StudiesMessage};
use estudy_ui::{AppMessage, AppRoute, EstudyApp, HomeDashboardData, HomeLoadState, ReviewKey};
use iced::widget::text_editor;

fn clock() -> FixedClock {
    FixedClock::new(DateTime::from_timestamp(1_798_000_000, 0).expect("timestamp válido"))
}

fn today() -> NaiveDate {
    clock().now().date_naive()
}

fn app() -> EstudyApp {
    EstudyApp::new(
        Arc::new(clock()),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Ana"))),
    )
}

fn send(app: &mut EstudyApp, message: StudiesMessage) {
    app.update(AppMessage::Studies(message));
}

fn register(app: &mut EstudyApp, line: &str) {
    send(app, StudiesMessage::QuickEntryChanged(line.to_string()));
    send(app, StudiesMessage::SubmitQuickEntry);
}

#[test]
fn one_line_logs_time_and_schedules_the_topic_for_tomorrow() {
    let mut app = app();
    let subject = app.studies_state.subjects[1].id;
    let sessions = app.studies_state.sessions.len();

    register(&mut app, "40min cálculo integrais duplas");

    let logged = app.studies_state.sessions.last().expect("sessão");
    assert_eq!(app.studies_state.sessions.len(), sessions + 1);
    assert_eq!((logged.subject_id, logged.duration_minutes), (subject, 40));
    let review = &app.studies_state.reviews[0];
    assert_eq!(review.topic_title, "integrais duplas");
    assert_eq!(review.due_date, today() + Days::new(1));
    assert_eq!(app.studies_state.quick_entry, "");
}

#[test]
fn questions_alone_do_not_invent_study_time() {
    let mut app = app();
    register(&mut app, "12/15 cálculo");
    let logged = app.studies_state.sessions.last().expect("sessão");
    assert_eq!(logged.duration_minutes, 0);
    assert_eq!((logged.questions_right, logged.questions_total), (12, 15));
}

#[test]
fn reviewing_records_no_study_time_and_the_item_returns_when_due() {
    let mut app = app();
    let sessions = app.studies_state.sessions.len();
    let due = app.studies_state.pending_due_count(today());
    let id = app.studies_state.reviews[0].id;

    send(
        &mut app,
        StudiesMessage::RateReview {
            review_id: id,
            rating: RecallRating::Good,
        },
    );
    assert_eq!(app.studies_state.sessions.len(), sessions);
    assert_eq!(app.studies_state.pending_due_count(today()), due - 1);

    let next = app
        .studies_state
        .review_by_id(id)
        .expect("revisão")
        .due_date;
    assert!(
        app.studies_state
            .due_queue(next)
            .contains(&ReviewItem::Topic(id)),
        "uma revisão já avaliada volta no novo vencimento"
    );
}

#[test]
fn keys_walk_the_queue_and_cards_need_the_answer_first() {
    let mut app = app();
    app.update(AppMessage::Navigate(AppRoute::Studies));
    send(&mut app, StudiesMessage::StartReview);
    let queue = app.studies_state.review.clone().expect("revisão").queue;

    for item in &queue {
        if matches!(item, ReviewItem::Card(_)) {
            let before = app.studies_state.review.as_ref().expect("sessão").index;
            app.update(AppMessage::ReviewKey(ReviewKey::Rate(RecallRating::Good)));
            assert_eq!(
                app.studies_state.review.as_ref().expect("sessão").index,
                before
            );
            app.update(AppMessage::ReviewKey(ReviewKey::Reveal));
        }
        app.update(AppMessage::ReviewKey(ReviewKey::Rate(RecallRating::Good)));
    }
    assert!(app.studies_state.review.is_none());
    assert_eq!(app.studies_state.pending_due_count(today()), 0);
}

#[test]
fn an_error_comes_back_as_a_redo_review() {
    let mut app = app();
    send(
        &mut app,
        StudiesMessage::QuickErrorSummaryChanged("Sinal no módulo".to_string()),
    );
    send(&mut app, StudiesMessage::CreateErrorNote);
    assert_eq!(
        app.studies_state.reviews[0].topic_title,
        "Refazer: Sinal no módulo"
    );

    send(
        &mut app,
        StudiesMessage::ErrorQuestionChanged("Sinal em módulo".to_string()),
    );
    assert_eq!(
        app.studies_state.reviews[0].topic_title,
        "Refazer: Sinal em módulo"
    );
}

#[test]
fn focusing_on_a_linked_book_or_task_counts_for_the_subject() {
    let mut app = app();
    let subject = app.studies_state.subjects[1].id;
    let book = app.bookshelf_state.books[0].id;
    let task = app.projects_state.tasks[0].id;
    send(&mut app, StudiesMessage::EditSubject(Some(subject)));
    send(&mut app, StudiesMessage::ToggleBookLink(book));
    send(&mut app, StudiesMessage::ToggleTaskLink(task));

    app.update(AppMessage::Bookshelf(BookshelfMessage::StartReadingFocus(
        book,
    )));
    assert_eq!(app.focus_state.active_subject_id, Some(subject));

    app.update(AppMessage::Focus(FocusMessage::Reset));
    app.update(AppMessage::Projects(ProjectsMessage::StartFocusForTask(
        task,
    )));
    app.update(AppMessage::Projects(ProjectsMessage::ConfirmFocus(
        PomodoroPreset::Classic25_5,
    )));
    assert_eq!(app.focus_state.active_subject_id, Some(subject));
}

#[test]
fn tasks_are_linked_from_the_subject_or_by_hashtag() {
    let mut app = app();
    let subject = app.studies_state.subjects[1].id;
    send(&mut app, StudiesMessage::EditSubject(Some(subject)));
    send(
        &mut app,
        StudiesMessage::SubjectTaskTitleChanged("Lista 4".to_string()),
    );
    send(&mut app, StudiesMessage::CreateSubjectTask);

    app.update(AppMessage::Projects(
        ProjectsMessage::QuickTaskTitleChanged("Refazer prova #calculo".to_string()),
    ));
    app.update(AppMessage::Projects(ProjectsMessage::CreateQuickTask));

    let linked = &app.studies_state.subjects[1].task_ids;
    let titles: Vec<&str> = app
        .projects_state
        .tasks
        .iter()
        .filter(|t| linked.contains(&t.id))
        .map(|t| t.title.as_str())
        .collect();
    assert_eq!(titles, ["Lista 4", "Refazer prova"]);
}

#[test]
fn the_screen_builds_in_every_state() {
    let mut app = app();
    app.update(AppMessage::Navigate(AppRoute::Studies));
    let _ = app.view();
    send(&mut app, StudiesMessage::ToggleDetails);
    let first = app.studies_state.subjects[0].id;
    send(&mut app, StudiesMessage::EditSubject(Some(first)));
    send(&mut app, StudiesMessage::StartSubjectFocus(first));
    let _ = app.view();
    send(&mut app, StudiesMessage::CancelSubjectFocus);
    send(&mut app, StudiesMessage::StartReview);
    let _ = app.view();
    app.update(AppMessage::CloseOverlays);
    assert!(app.studies_state.review.is_none());
    app.studies_state
        .load_from_parts(Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let _ = app.view();
}

#[test]
fn a_topic_typed_by_mistake_can_leave_the_queue() {
    let mut app = app();
    send(&mut app, StudiesMessage::StartReview);
    let first = app.studies_state.review.as_ref().expect("revisão").queue[0];
    let due = app.studies_state.pending_due_count(today());

    send(&mut app, StudiesMessage::DropCurrent);

    assert_eq!(app.studies_state.pending_due_count(today()), due - 1);
    assert!(!app.studies_state.due_queue(today()).contains(&first));
    assert_eq!(app.studies_state.review.as_ref().map(|s| s.index), Some(1));
}

#[test]
fn a_pasted_list_becomes_cards_and_one_can_be_corrected() {
    let mut app = app();
    let before = app.studies_state.flashcards.len();
    send(
        &mut app,
        StudiesMessage::BulkCardsAction(text_editor::Action::Edit(text_editor::Edit::Paste(
            Arc::new("Capital do Peru ; Lima\nlinha sem resposta\n2+2 ; 4".to_string()),
        ))),
    );
    send(&mut app, StudiesMessage::CreateBulkCards);
    assert_eq!(app.studies_state.flashcards.len(), before + 2);
    assert_eq!(app.studies_state.bulk_card_pairs(), []);

    let id = app.studies_state.flashcards[0].id;
    send(
        &mut app,
        StudiesMessage::EditCardBack(id, "quatro".to_string()),
    );
    assert_eq!(
        app.studies_state.card_by_id(id).expect("cartão").back_md,
        "quatro"
    );
}

#[test]
fn an_error_is_saved_with_cause_and_correction_and_can_become_a_card() {
    let mut app = app();
    send(&mut app, StudiesMessage::PickNewCause("Distração"));
    send(
        &mut app,
        StudiesMessage::NewErrorCorrectionChanged("Somar o raio".to_string()),
    );
    send(
        &mut app,
        StudiesMessage::QuickErrorSummaryChanged("Área polar".to_string()),
    );
    send(&mut app, StudiesMessage::CreateErrorNote);
    let note = app.studies_state.error_notes[0].clone();
    assert_eq!(note.mistake_reason, "Distração");
    assert_eq!(note.correction_md, "Somar o raio");

    send(
        &mut app,
        StudiesMessage::ErrorReasonChanged("li depressa".to_string()),
    );
    send(&mut app, StudiesMessage::PickCause("Tempo"));
    assert_eq!(
        app.studies_state.error_notes[0].mistake_reason,
        "Tempo: li depressa"
    );

    let before = app.studies_state.flashcards.len();
    send(&mut app, StudiesMessage::CardFromError(note.id));
    send(&mut app, StudiesMessage::CardFromError(note.id));
    assert_eq!(app.studies_state.flashcards.len(), before + 1);
}

#[test]
fn a_past_block_can_be_registered_and_removed() {
    let mut app = app();
    let subject = app.studies_state.subjects[0].id;
    let done = app.studies_state.subjects[0].completed_minutes;
    let yesterday = today().pred_opt().expect("ontem");
    send(&mut app, StudiesMessage::SelectSubject(subject));
    send(&mut app, StudiesMessage::QuickSessionDurationChanged(25));
    send(
        &mut app,
        StudiesMessage::SessionDateChanged(yesterday.format("%d/%m").to_string()),
    );
    send(
        &mut app,
        StudiesMessage::SessionTopicChanged("Grafos".to_string()),
    );
    send(&mut app, StudiesMessage::LogQuickSession);

    let session = app.studies_state.sessions.last().expect("sessão").clone();
    assert_eq!(session.session_date, yesterday);
    assert_eq!(app.studies_state.reviews[0].topic_title, "Grafos");

    send(&mut app, StudiesMessage::RemoveSession(session.id));
    assert_eq!(app.studies_state.subjects[0].completed_minutes, done);
    let batch = app.studies_state.take_dirty();
    assert!(!batch.pending_sessions.iter().any(|s| s.id == session.id));
}

#[test]
fn every_tab_builds_with_data_and_empty() {
    use estudy_ui::features::studies::StudiesTab;
    let mut app = app();
    app.update(AppMessage::Navigate(AppRoute::Studies));
    for tab in StudiesTab::ALL {
        send(&mut app, StudiesMessage::SetTab(tab));
        let _ = app.view();
    }
    app.studies_state
        .load_from_parts(Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for tab in StudiesTab::ALL {
        send(&mut app, StudiesMessage::SetTab(tab));
        let _ = app.view();
    }
}

#[test]
fn today_opens_first_and_a_subject_leads_to_its_notebook() {
    use estudy_ui::features::studies::StudiesTab;
    let mut app = app();
    app.update(AppMessage::Navigate(AppRoute::Studies));
    assert_eq!(app.studies_state.active_tab, StudiesTab::Today);

    send(&mut app, StudiesMessage::ToggleDetails);
    assert_eq!(app.studies_state.active_tab, StudiesTab::Today);

    let subject = app.studies_state.subjects[1].id;
    send(&mut app, StudiesMessage::SelectSubject(subject));
    assert_eq!(app.studies_state.active_tab, StudiesTab::CycleAndReviews);

    // Nos cartões, a matéria só filtra: a tela continua a mesma.
    send(&mut app, StudiesMessage::SetTab(StudiesTab::Flashcards));
    send(&mut app, StudiesMessage::SelectSubject(subject));
    assert_eq!(app.studies_state.active_tab, StudiesTab::Flashcards);
}

#[test]
fn a_pasted_syllabus_becomes_parts_without_repeating_topics() {
    let mut app = app();
    let subject = app.studies_state.active_subject().expect("matéria").id;
    let before = app.studies_state.syllabus_of(subject).len();

    send(&mut app, StudiesMessage::OpenSyllabus);
    send(
        &mut app,
        StudiesMessage::SyllabusAction(text_editor::Action::Edit(text_editor::Edit::Paste(
            Arc::new("Ordenação:\nMerge sort\nQuick sort\nmerge SORT".to_string()),
        ))),
    );
    send(&mut app, StudiesMessage::SubmitSyllabus);

    let entries = app.studies_state.syllabus_of(subject);
    assert_eq!(entries.len(), before + 2);
    let part = entries.iter().filter(|e| e.part == "Ordenação").count();
    assert_eq!(part, 2);
    assert!(app.studies_state.syllabus_draft.is_none());
    assert!(app.studies_state.take_dirty().dirty_topic_ids.len() >= 2);
}

#[test]
fn a_topic_is_marked_seen_annotated_and_removed_with_its_reviews() {
    let mut app = app();
    let subject = app.studies_state.active_subject().expect("matéria").id;
    let title = "Tries".to_string();

    send(&mut app, StudiesMessage::MarkTopicSeen(title.clone()));
    send(&mut app, StudiesMessage::MarkTopicSeen(title.clone()));
    let note = StudiesMessage::TopicNoteChanged(title.clone(), "prefixos".to_string());
    send(&mut app, note);

    let seen = |app: &EstudyApp| {
        let reviews = app.studies_state.reviews.iter();
        reviews.filter(|r| r.topic_title == "Tries").count()
    };
    assert_eq!(seen(&app), 1);
    assert_eq!(app.studies_state.topic_note(subject, &title), "prefixos");

    send(&mut app, StudiesMessage::RemoveTopic(title.clone()));
    assert_eq!(seen(&app), 0);
    let entries = app.studies_state.syllabus_of(subject);
    assert!(entries.iter().all(|e| e.title != title));
}

#[test]
fn reviewing_one_topic_opens_a_queue_with_only_it() {
    let mut app = app();
    let id = app.studies_state.reviews[0].id;
    send(&mut app, StudiesMessage::ReviewTopic(id));
    let session = app.studies_state.review.as_ref().expect("revisão");
    assert_eq!(session.queue, [ReviewItem::Topic(id)]);
}

#[test]
fn topics_are_typed_one_at_a_time_into_the_chosen_part() {
    let mut app = app();
    let subject = app.studies_state.active_subject().expect("matéria").id;
    let add = |app: &mut EstudyApp, title: &str| {
        send(app, StudiesMessage::TopicDraftChanged(title.to_string()));
        send(app, StudiesMessage::SubmitTopicDraft);
    };
    let part_of = |app: &EstudyApp, title: &str| {
        let entries = app.studies_state.syllabus_of(subject);
        entries
            .into_iter()
            .find(|e| e.title == title)
            .map(|e| e.part)
    };

    send(&mut app, StudiesMessage::NewPart);
    send(
        &mut app,
        StudiesMessage::PartDraftChanged("Grafos".to_string()),
    );
    add(&mut app, "  Dijkstra ");
    add(&mut app, "Kruskal");

    assert_eq!(part_of(&app, "Dijkstra").as_deref(), Some("Grafos"));
    assert_eq!(part_of(&app, "Kruskal").as_deref(), Some("Grafos"));
    assert_eq!(app.studies_state.topic_draft, "");

    send(&mut app, StudiesMessage::PickPart(String::new()));
    add(&mut app, "Tries");
    assert_eq!(part_of(&app, "Tries").as_deref(), Some(""));

    let before = app.studies_state.syllabus_of(subject).len();
    add(&mut app, "   ");
    assert_eq!(app.studies_state.syllabus_of(subject).len(), before);
}
