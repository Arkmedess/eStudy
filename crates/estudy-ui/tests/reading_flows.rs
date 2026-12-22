//! Leitura: campo rápido e ligações com Hábitos, Segundo Cérebro e Estudos.
#![allow(clippy::expect_used)]

use chrono::DateTime;
use estudy_domain::{BookStatus, FixedClock};
use estudy_ui::{
    AppMessage, AppRoute, BookshelfMessage, EstudyApp, HomeDashboardData, HomeLoadState,
    StudiesMessage,
};
use std::sync::Arc;

fn make_app() -> EstudyApp {
    let base = DateTime::from_timestamp(1_760_000_000, 0).expect("timestamp válido");
    let mut app = EstudyApp::new(
        Arc::new(FixedClock::new(base)),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Ana"))),
    );
    app.update(AppMessage::Navigate(AppRoute::Bookshelf));
    app
}

fn send(app: &mut EstudyApp, message: BookshelfMessage) {
    app.update(AppMessage::Bookshelf(message));
}

fn quick(app: &mut EstudyApp, text: &str) {
    send(
        app,
        BookshelfMessage::QuickBookTitleChanged(text.to_string()),
    );
    send(app, BookshelfMessage::QuickCreateBook);
}

#[test]
fn should_log_the_page_typed_in_the_quick_field() {
    let mut app = make_app();
    let logged = app.bookshelf_state.logs.len();
    let open = app.bookshelf_state.active_book().expect("livro aberto").id;

    quick(&mut app, "p. 260");

    let book = app.bookshelf_state.active_book().expect("livro aberto");
    assert_eq!((book.id, book.current_units), (open, 260));
    assert_eq!(app.bookshelf_state.logs.len(), logged + 1);
    assert_eq!(app.bookshelf_state.take_dirty().pending_logs.len(), 1);
}

#[test]
fn should_add_a_new_book_without_assuming_its_length() {
    let mut app = make_app();
    quick(&mut app, "Pachinko — Min Jin Lee");
    let book = &app.bookshelf_state.books[0];
    assert_eq!((book.title.as_str(), book.total_units), ("Pachinko", 0));
    assert_eq!(book.status, BookStatus::WantToRead);
}

#[test]
fn should_mark_the_reading_habit_when_pages_are_saved() {
    let mut app = make_app();
    let today = DateTime::from_timestamp(1_760_000_000, 0)
        .expect("timestamp válido")
        .date_naive();
    let habit = app.habits_state.habits.first_mut().expect("hábito");
    habit.title = "Leitura".to_string();
    habit.completed_dates.remove(&today);
    let id = habit.id;

    quick(&mut app, "p. 300");

    let habit = app.habits_state.habits.iter().find(|h| h.id == id);
    assert!(habit.expect("hábito").completed_dates.contains(&today));
}

#[test]
fn should_turn_a_quote_into_a_note_and_a_card_of_the_linked_subject() {
    let mut app = make_app();
    let book = app.bookshelf_state.active_book().expect("livro aberto");
    let (book_id, quote_id) = (book.id, book.quotes[0].id);
    let notes = app.second_brain_state.notes.len();
    let cards = app.studies_state.flashcards.len();

    send(
        &mut app,
        BookshelfMessage::QuoteToNote { book_id, quote_id },
    );
    assert_eq!(app.second_brain_state.notes.len(), notes + 1);
    assert!(app.second_brain_state.notes[0].body_md.starts_with("> "));

    send(
        &mut app,
        BookshelfMessage::QuoteToCard { book_id, quote_id },
    );
    assert_eq!(app.studies_state.flashcards.len(), cards);

    let subject = app.studies_state.subjects[0].id;
    app.update(AppMessage::Studies(StudiesMessage::EditSubject(Some(
        subject,
    ))));
    app.update(AppMessage::Studies(StudiesMessage::ToggleBookLink(book_id)));
    send(
        &mut app,
        BookshelfMessage::QuoteToCard { book_id, quote_id },
    );
    assert_eq!(app.studies_state.flashcards.len(), cards + 1);
    assert_eq!(app.studies_state.flashcards[0].subject_id, subject);
}
