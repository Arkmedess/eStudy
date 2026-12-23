//! Leitura: campo rápido e ligações com Hábitos, Segundo Cérebro e Estudos.
#![allow(clippy::expect_used)]

use chrono::DateTime;
use estudy_domain::{BookStatus, CoverCandidate, CoverQuery, CoverRef, FixedClock};
use estudy_ui::{
    AppMessage, AppRoute, BookshelfMessage, CoverBatch, CoverJob, CoverOption, CoverOutcome,
    EstudyApp, HomeDashboardData, HomeLoadState, StudiesMessage,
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

fn cover_flow() -> (EstudyApp, Vec<CoverJob>) {
    let mut app = make_app();
    let jobs = app.bookshelf_state.take_cover_jobs();
    (app, jobs)
}

#[test]
fn covers_are_asked_in_one_round_with_open_books_first() {
    let (mut app, jobs) = cover_flow();
    let books = &app.bookshelf_state.books;
    assert_eq!(jobs.len(), books.len());
    let first = books.iter().find(|b| b.id == jobs[0].book_id);
    assert_eq!(first.expect("livro").status, BookStatus::Reading);
    assert_eq!(app.bookshelf_state.take_cover_jobs().len(), 0);
}

#[test]
fn a_found_cover_is_linked_saved_and_not_asked_again() {
    let (mut app, jobs) = cover_flow();
    let job = jobs
        .iter()
        .find(|j| j.title == "Duna")
        .expect("Duna")
        .clone();
    let id = job.book_id;
    let outcomes = vec![CoverOutcome {
        job,
        found: Some(CoverRef::Id(13)),
        file: Some("/tmp/id-13.jpg".into()),
    }];
    let batch = CoverBatch {
        outcomes,
        offline: false,
    };
    send(&mut app, BookshelfMessage::CoversLoaded(batch));
    let shelf = &mut app.bookshelf_state;
    let book = shelf.books.iter().find(|b| b.id == id).expect("Duna");
    assert_eq!(book.open_library_key.as_deref(), Some("capa:13"));
    assert!(shelf.cover_handle(id).is_some());
    assert!(shelf.take_dirty().dirty_book_ids.contains(&id));
    let again = shelf.take_cover_jobs();
    assert_eq!(again.len(), shelf.books.len() - 1);
    assert!(again.iter().all(|job| job.book_id != id));
}

#[test]
fn choosing_a_cover_or_the_drawn_one_settles_the_book() {
    let mut app = make_app();
    let id = app.bookshelf_state.active_book().expect("livro").id;
    let key = |app: &EstudyApp| {
        let book = app.bookshelf_state.books.iter().find(|b| b.id == id);
        book.expect("livro").open_library_key.clone()
    };
    send(&mut app, BookshelfMessage::OpenCoverPicker);
    assert!(app.bookshelf_state.take_cover_search().is_some());

    let typed = "9788535902778".to_string();
    send(&mut app, BookshelfMessage::CoverQueryChanged(typed));
    send(&mut app, BookshelfMessage::SearchCover);
    let query = app.bookshelf_state.take_cover_search().expect("busca");
    assert_eq!(query, CoverQuery::Isbn("9788535902778".to_string()));
    let candidate = CoverCandidate {
        cover_id: 77,
        title: "Edição nova".to_string(),
        author: String::new(),
        work: String::new(),
    };
    let option = CoverOption {
        candidate,
        image: vec![1],
    };
    let loaded = |query, found| BookshelfMessage::CoverOptionsLoaded { query, found };
    // Resposta de uma busca que já não está na tela é ignorada.
    let old = CoverQuery::Words("outro".to_string());
    send(&mut app, loaded(old, Some(vec![option.clone()])));
    send(&mut app, loaded(query, Some(vec![option])));
    send(&mut app, BookshelfMessage::ChooseCover(Some(0)));
    assert_eq!(key(&app).as_deref(), Some("capa:77"));

    send(&mut app, BookshelfMessage::OpenCoverPicker);
    send(&mut app, BookshelfMessage::ChooseCover(None));
    assert_eq!(key(&app).as_deref(), Some("desenhada"));
    let jobs = app.bookshelf_state.take_cover_jobs();
    assert!(jobs.iter().all(|job| job.book_id != id));
}

#[test]
fn the_line_of_the_day_joins_the_mood_in_todays_log() {
    let mut app = make_app();
    let line = "Regra dos dois minutos.".to_string();
    send(&mut app, BookshelfMessage::DayNoteChanged(line));
    quick(&mut app, "p. 260");
    send(&mut app, BookshelfMessage::SetMood("fluiu"));
    let comment = |app: &EstudyApp| {
        app.bookshelf_state
            .logs
            .last()
            .expect("log")
            .comment
            .clone()
    };
    assert_eq!(comment(&app), "fluiu · Regra dos dois minutos.");
    assert_eq!(app.bookshelf_state.day_note, "");

    send(&mut app, BookshelfMessage::SetMood("fluiu"));
    assert_eq!(comment(&app), "Regra dos dois minutos.");
}

#[test]
fn reading_again_restarts_the_book() {
    let mut app = make_app();
    let mut books = app.bookshelf_state.books.iter();
    let done = books.find(|b| b.status == BookStatus::Completed);
    let id = done.expect("livro lido").id;
    send(&mut app, BookshelfMessage::Reread(id));
    let book = app.bookshelf_state.books.iter().find(|b| b.id == id);
    let book = book.expect("livro");
    assert_eq!((book.status, book.current_units), (BookStatus::Reading, 0));
    assert_eq!(book.finished_at, None);
}
