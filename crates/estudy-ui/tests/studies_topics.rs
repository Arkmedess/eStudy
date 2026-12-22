//! Assuntos do sumário: busca, nome e ordem, ligações e placar.

#![allow(clippy::expect_used)]

use std::sync::Arc;

use chrono::DateTime;
use estudy_domain::{EntityId, FixedClock, RecallRating, topic_score};
use estudy_ui::features::studies::{StudiesMessage, TopicMessage};
use estudy_ui::{AppMessage, EstudyApp, HomeDashboardData, HomeLoadState};

fn app() -> EstudyApp {
    let clock = FixedClock::new(DateTime::from_timestamp(1_798_000_000, 0).expect("data"));
    EstudyApp::new(
        Arc::new(clock),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Ana"))),
    )
}

fn send(app: &mut EstudyApp, message: StudiesMessage) {
    app.update(AppMessage::Studies(message));
}

fn topic(app: &mut EstudyApp, message: TopicMessage) {
    send(app, StudiesMessage::Topic(message));
}

fn subject(app: &EstudyApp) -> EntityId {
    app.studies_state.active_subject().expect("matéria").id
}

fn titles(app: &EstudyApp, part: &str) -> Vec<String> {
    let entries = app.studies_state.syllabus_of(subject(app));
    let in_part = entries.into_iter().filter(|e| e.part == part);
    in_part.map(|e| e.title).collect()
}

#[test]
fn renaming_keeps_the_review_and_moving_swaps_within_the_part() {
    let mut app = app();
    let id = subject(&app);
    send(&mut app, StudiesMessage::MarkTopicSeen("Heaps".to_string()));

    topic(&mut app, TopicMessage::OpenRename("Heaps".to_string()));
    topic(
        &mut app,
        TopicMessage::RenameName("Heaps e filas".to_string()),
    );
    topic(&mut app, TopicMessage::SubmitRename);

    let entries = app.studies_state.syllabus_of(id);
    let renamed = entries.iter().find(|e| e.title == "Heaps e filas");
    assert!(renamed.expect("renomeado").due.is_some());
    assert!(entries.iter().all(|e| e.title != "Heaps"));

    assert_eq!(
        titles(&app, "Grafos"),
        ["Busca em largura", "Caminho mínimo"]
    );
    topic(
        &mut app,
        TopicMessage::Move("Caminho mínimo".to_string(), -1),
    );
    assert_eq!(
        titles(&app, "Grafos"),
        ["Caminho mínimo", "Busca em largura"]
    );
}

#[test]
fn questions_and_reviews_build_the_score_of_the_topic() {
    let mut app = app();
    send(
        &mut app,
        StudiesMessage::QuickEntryChanged("12/15 estruturas Heaps".to_string()),
    );
    send(&mut app, StudiesMessage::SubmitQuickEntry);
    let heaps = app
        .studies_state
        .topics
        .iter()
        .find(|t| t.title.ends_with("Heaps"))
        .expect("assunto");
    assert_eq!(topic_score(heaps.id, &app.studies_state.sessions), (12, 15));

    let review = app.studies_state.reviews[0].clone();
    send(
        &mut app,
        StudiesMessage::RateReview {
            review_id: review.id,
            rating: RecallRating::Again,
        },
    );
    let rated = app
        .studies_state
        .topics
        .iter()
        .find(|t| t.title == review.topic_title)
        .expect("assunto revisado");
    assert_eq!((rated.recalled, rated.forgot), (0, 1));
}

#[test]
fn cards_and_notes_are_linked_to_a_topic_and_topics_are_searchable() {
    let mut app = app();
    let cards = app.studies_state.flashcards.len();
    let heaps = "Heaps".to_string();

    topic(
        &mut app,
        TopicMessage::CardDraft("O que é heap? ; árvore".to_string()),
    );
    topic(&mut app, TopicMessage::CreateCard(heaps.clone()));
    topic(&mut app, TopicMessage::CreateNote(heaps.clone()));

    let stored = app
        .studies_state
        .topics
        .iter()
        .find(|t| t.title == heaps)
        .expect("assunto");
    assert_eq!(app.studies_state.flashcards.len(), cards + 1);
    assert_eq!((stored.card_ids.len(), stored.note_ids.len()), (1, 1));
    let note = stored.note_ids[0];
    assert!(app.second_brain_state.notes.iter().any(|n| n.id == note));

    topic(&mut app, TopicMessage::Search("heap".to_string()));
    assert_eq!(app.studies_state.topic_matches().len(), 1);
}
