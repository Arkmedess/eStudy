//! Caderno: Estudos e Segundo Cérebro no mesmo lugar.

#![allow(clippy::expect_used)]

use std::sync::Arc;

use chrono::DateTime;
use estudy_domain::{FixedClock, NoteKind};
use estudy_ui::features::second_brain::{BrainEditorTab, SecondBrainMessage};
use estudy_ui::features::studies::{NotebookPlace, StudiesMessage, StudiesTab, TopicMessage};
use estudy_ui::{AppMessage, AppRoute, EstudyApp, HomeDashboardData, HomeLoadState};
use iced::widget::text_editor;

fn app() -> EstudyApp {
    let clock = FixedClock::new(DateTime::from_timestamp(1_798_000_000, 0).expect("timestamp"));
    let mut app = EstudyApp::new(
        Arc::new(clock),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Ana"))),
    );
    app.update(AppMessage::Navigate(AppRoute::Studies));
    app
}

fn topic(app: &mut EstudyApp, message: TopicMessage) {
    app.update(AppMessage::Studies(StudiesMessage::Topic(message)));
}

fn open_title(app: &EstudyApp) -> Option<String> {
    app.second_brain_state
        .selected_note()
        .map(|n| n.title.clone())
}

fn mark(app: &mut EstudyApp, title: &str) {
    let subject = app.studies_state.active_subject().expect("matéria").id;
    app.update(AppMessage::Studies(StudiesMessage::SelectTopic(
        subject,
        title.to_string(),
    )));
}

#[test]
fn the_old_second_brain_route_opens_the_loose_notes_of_the_notebook() {
    let mut app = app();
    app.update(AppMessage::Navigate(AppRoute::SecondBrain));
    assert_eq!(app.route, AppRoute::Studies);
    assert_eq!(app.studies_state.notebook, NotebookPlace::Inbox);
    assert!(!EstudyApp::primary_nav_routes().contains(&AppRoute::SecondBrain));
}

#[test]
fn each_topic_opens_its_own_page() {
    let mut app = app();
    mark(&mut app, "Tries");
    topic(
        &mut app,
        TopicMessage::StartPage("Tries".into(), "Prefixos".into()),
    );
    mark(&mut app, "Heaps");
    topic(
        &mut app,
        TopicMessage::StartPage("Heaps".into(), String::new()),
    );
    assert_eq!(open_title(&app).as_deref(), Some("Heaps"));

    mark(&mut app, "Tries");

    assert_eq!(open_title(&app).as_deref(), Some("Tries"));
    let body = app
        .second_brain_state
        .selected_note()
        .map(|n| n.body_md.clone());
    assert_eq!(body.as_deref(), Some("Prefixos"));
}

#[test]
fn a_loose_note_can_be_filed_into_a_subject_and_becomes_a_topic() {
    let mut app = app();
    let subject = app.studies_state.subjects[1].id;
    app.update(AppMessage::Navigate(AppRoute::SecondBrain));
    let note = app.second_brain_state.selected_note().expect("solta").id;
    let title = open_title(&app).expect("título");

    topic(&mut app, TopicMessage::FileNote(note, subject));

    assert_eq!(app.studies_state.notebook, NotebookPlace::Topic);
    let entry = app.studies_state.topic(subject, &title).expect("assunto");
    assert_eq!(entry.note_ids, [note]);
    assert_eq!(open_title(&app), Some(title));
}

#[test]
fn a_selected_excerpt_becomes_a_card_of_the_subject() {
    let mut app = app();
    let subject = app.studies_state.active_subject().expect("matéria").id;
    mark(&mut app, "Tries");
    topic(
        &mut app,
        TopicMessage::StartPage("Tries".into(), "raiz vazia".into()),
    );
    let before = app.studies_state.flashcards.len();

    topic(&mut app, TopicMessage::CardFromSelection("Tries".into()));
    assert_eq!(app.studies_state.flashcards.len(), before);

    app.update(AppMessage::SecondBrain(
        SecondBrainMessage::BodyEditorAction(text_editor::Action::SelectAll),
    ));
    topic(&mut app, TopicMessage::CardFromSelection("Tries".into()));

    let card = &app.studies_state.flashcards[0];
    assert_eq!(card.subject_id, subject);
    assert_eq!(
        (card.front_md.as_str(), card.back_md.as_str()),
        ("Tries", "raiz vazia")
    );
}

#[test]
fn an_idea_in_the_top_field_stays_loose_and_study_time_is_still_logged() {
    let mut app = app();
    let sessions = app.studies_state.sessions.len();
    let notes = app.second_brain_state.notes.len();
    let send = |app: &mut EstudyApp, line: &str| {
        app.update(AppMessage::Studies(StudiesMessage::QuickEntryChanged(
            line.into(),
        )));
        app.update(AppMessage::Studies(StudiesMessage::SubmitQuickEntry));
    };

    send(&mut app, "um botão que monta a semana de prova");
    send(&mut app, "https://example.org/arvores");

    assert_eq!(app.second_brain_state.notes.len(), notes + 2);
    assert_eq!(app.studies_state.sessions.len(), sessions);
    assert_eq!(app.studies_state.notebook, NotebookPlace::Inbox);
    let link = app.second_brain_state.selected_note().expect("solta");
    assert_eq!(link.kind, NoteKind::Link);

    send(&mut app, "40min cálculo");
    assert_eq!(app.studies_state.sessions.len(), sessions + 1);
}

#[test]
fn opening_the_loose_notes_leaves_the_subject_editor() {
    let mut app = app();
    let subject = app.studies_state.active_subject().expect("matéria").id;
    app.update(AppMessage::Studies(StudiesMessage::EditSubject(Some(
        subject,
    ))));

    topic(&mut app, TopicMessage::OpenInbox);

    assert_eq!(app.studies_state.editing_subject_id, None);
}

#[test]
fn switching_tabs_animates_like_switching_modules() {
    let mut app = app();
    app.snap_animations();

    app.update(AppMessage::Studies(StudiesMessage::SetTab(
        StudiesTab::Analytics,
    )));

    assert!(app.is_animating());
}

fn brain(app: &mut EstudyApp, message: SecondBrainMessage) {
    app.update(AppMessage::SecondBrain(message));
}

/// Abre um assunto em branco e deixa `body` na página dele.
fn write_page(app: &mut EstudyApp, title: &str, body: &str) {
    mark(app, title);
    topic(app, TopicMessage::StartPage(title.into(), body.into()));
}

#[test]
fn a_link_opens_the_cited_page_and_the_other_side_knows_it() {
    let mut app = app();
    write_page(&mut app, "Tries", "Parecida com [[Heaps]]");
    write_page(&mut app, "Heaps", "vetor");
    brain(&mut app, SecondBrainMessage::OpenLink("tries".into()));
    assert_eq!(open_title(&app).as_deref(), Some("Tries"));
    assert_eq!(app.second_brain_state.editor_tab, BrainEditorTab::Preview);
}

#[test]
fn a_link_to_nothing_creates_a_loose_page() {
    let mut app = app();
    brain(
        &mut app,
        SecondBrainMessage::OpenLink("Assunto novo".into()),
    );
    assert_eq!(open_title(&app).as_deref(), Some("Assunto novo"));
    assert_eq!(app.studies_state.notebook, NotebookPlace::Inbox);
    assert_eq!(app.second_brain_state.editor_tab, BrainEditorTab::Write);
}

#[test]
fn an_item_with_a_day_becomes_one_task_when_writing_ends() {
    let mut app = app();
    let before = app.projects_state.tasks.len();
    write_page(&mut app, "Tries", "- [ ] Resolver a lista 9 @sexta");
    for tab in [
        BrainEditorTab::Preview,
        BrainEditorTab::Write,
        BrainEditorTab::Preview,
    ] {
        brain(&mut app, SecondBrainMessage::SetEditorTab(tab));
    }
    assert_eq!(app.projects_state.tasks.len(), before + 1);
    let task = app.projects_state.tasks.last().expect("tarefa");
    assert_eq!(task.title, "Resolver a lista 9");
    assert!(task.start_at.is_some());
}

#[test]
fn ticking_an_item_changes_the_saved_note() {
    let mut app = app();
    write_page(&mut app, "Tries", "- [ ] um\n- [ ] dois");
    brain(&mut app, SecondBrainMessage::ToggleTask(1));
    let note = app.second_brain_state.selected_note().expect("nota");
    assert_eq!(note.body_md, "- [ ] um\n- [x] dois");
}

#[test]
fn leaving_the_studies_keeps_what_the_note_asked() {
    let mut app = app();
    let before = app.projects_state.tasks.len();
    write_page(&mut app, "Tries", "- [ ] Devolver o livro @sexta");
    app.update(AppMessage::Navigate(AppRoute::Projects));
    assert_eq!(app.projects_state.tasks.len(), before + 1);
}
