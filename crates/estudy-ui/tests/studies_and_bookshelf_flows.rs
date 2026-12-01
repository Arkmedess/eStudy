//! Testes comportamentais MVU dos módulos Estudos (`v0.7.0`) e Estante de Leituras.

#![allow(clippy::expect_used)]

use chrono::DateTime;
use estudy_domain::{
    BookStatus, FixedClock, RecallRating, ReviewAlgorithm, StudyModality, current_cycle_subject,
};
use estudy_ui::{
    AppMessage, AppRoute, BookshelfFilter, BookshelfMessage, EstudyApp, HomeDashboardData,
    HomeLoadState, PaletteMessage, StudiesMessage, StudiesTab,
};
use std::sync::Arc;

fn make_app() -> EstudyApp {
    let base = DateTime::from_timestamp(1_760_000_000, 0).expect("timestamp válido");
    let clock = Arc::new(FixedClock::new(base));
    EstudyApp::new(
        clock,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    )
}

#[test]
fn should_navigate_to_studies_and_bookshelf_via_primary_routes() {
    let mut app = make_app();
    let routes = EstudyApp::primary_nav_routes();
    assert!(routes.contains(&AppRoute::Studies));
    assert!(routes.contains(&AppRoute::Bookshelf));

    app.update(AppMessage::Navigate(AppRoute::Studies));
    assert_eq!(app.route, AppRoute::Studies);

    app.update(AppMessage::Navigate(AppRoute::Bookshelf));
    assert_eq!(app.route, AppRoute::Bookshelf);
}

#[test]
fn should_rotate_study_cycle_and_start_pomodoro_on_active_subject() {
    let mut app = make_app();
    let first_id = current_cycle_subject(&app.studies_state.subjects)
        .expect("ciclo inicial")
        .id
        .clone();
    let first_name = current_cycle_subject(&app.studies_state.subjects)
        .expect("ciclo inicial")
        .name
        .clone();
    let before_sessions = app.studies_state.sessions.len();

    app.update(AppMessage::Studies(StudiesMessage::RecordCycleMinutes {
        subject_id: first_id.clone(),
        minutes: 25,
    }));
    assert_eq!(app.studies_state.sessions.len(), before_sessions + 1);
    assert!(
        app.studies_state
            .subjects
            .iter()
            .find(|s| s.id == first_id)
            .expect("matéria")
            .completed_minutes
            >= 25
    );

    app.update(AppMessage::Studies(StudiesMessage::StartSubjectFocus(
        first_id.clone(),
    )));
    assert!(app.is_focus_ticking());
    assert!(
        app.focus_state
            .active_target_title
            .as_deref()
            .unwrap_or("")
            .contains(&first_name)
    );
    assert!(!app.focus_state.fullscreen_active);

    app.update(AppMessage::Studies(StudiesMessage::AdvanceCycleTurn));
    let next_id = current_cycle_subject(&app.studies_state.subjects)
        .expect("próxima matéria")
        .id
        .clone();
    assert_ne!(next_id, first_id);
}

#[test]
fn should_schedule_reviews_with_fixed_and_fsrs_and_log_quick_question_session() {
    let mut app = make_app();
    app.update(AppMessage::Studies(
        StudiesMessage::NewReviewAlgorithmChanged(ReviewAlgorithm::Fixed),
    ));
    app.update(AppMessage::Studies(StudiesMessage::NewReviewTopicChanged(
        "Derivadas parciais".to_string(),
    )));
    app.update(AppMessage::Studies(StudiesMessage::CreateReview));

    let created_id = app.studies_state.reviews[0].id.clone();
    assert_eq!(
        app.studies_state.reviews[0].topic_title,
        "Derivadas parciais"
    );
    assert_eq!(
        app.studies_state.reviews[0].algorithm,
        ReviewAlgorithm::Fixed
    );

    app.update(AppMessage::Studies(StudiesMessage::RateReview {
        review_id: created_id.clone(),
        rating: RecallRating::Good,
    }));
    let updated = app
        .studies_state
        .reviews
        .iter()
        .find(|r| r.id == created_id)
        .expect("revisão avaliada");
    assert_eq!(updated.interval_days, 7);

    app.update(AppMessage::Studies(
        StudiesMessage::QuickSessionModalityChanged(StudyModality::Questions),
    ));
    app.update(AppMessage::Studies(
        StudiesMessage::QuickSessionDurationChanged(50),
    ));
    app.update(AppMessage::Studies(
        StudiesMessage::QuickQuestionsTotalChanged("20".to_string()),
    ));
    app.update(AppMessage::Studies(
        StudiesMessage::QuickQuestionsRightChanged("18".to_string()),
    ));
    app.update(AppMessage::Studies(StudiesMessage::LogQuickSession));

    let last = app.studies_state.sessions.last().expect("última sessão");
    assert_eq!(last.modality, StudyModality::Questions);
    assert_eq!(last.duration_minutes, 50);
    assert_eq!(last.questions_total, 20);
    assert_eq!(last.questions_right, 18);
}

#[test]
fn should_practice_flashcards_and_edit_error_notebook_inline() {
    let mut app = make_app();
    app.update(AppMessage::Studies(StudiesMessage::SetTab(
        StudiesTab::Flashcards,
    )));
    app.update(AppMessage::Studies(
        StudiesMessage::NewFlashcardFrontChanged("O que é FSRS?".to_string()),
    ));
    app.update(AppMessage::Studies(
        StudiesMessage::NewFlashcardBackChanged(
            "Free Spaced Repetition Scheduler baseado em estabilidade e dificuldade.".to_string(),
        ),
    ));
    app.update(AppMessage::Studies(StudiesMessage::CreateFlashcard));

    assert!(!app.studies_state.flashcard_revealed);
    app.update(AppMessage::Studies(StudiesMessage::FlipFlashcard));
    assert!(app.studies_state.flashcard_revealed);

    let rated_id = app.studies_state.flashcards[0].id.clone();
    app.update(AppMessage::Studies(StudiesMessage::RateActiveFlashcard(
        RecallRating::Easy,
    )));
    assert!(!app.studies_state.flashcard_revealed);
    let rated = app
        .studies_state
        .flashcards
        .iter()
        .find(|f| f.id == rated_id)
        .expect("flashcard");
    assert!(rated.reps >= 1);
    assert_eq!(rated.last_rating, Some(RecallRating::Easy));

    app.update(AppMessage::Studies(StudiesMessage::SetTab(
        StudiesTab::ErrorNotebook,
    )));
    app.update(AppMessage::Studies(
        StudiesMessage::QuickErrorSummaryChanged("Erro de sinal em módulo".to_string()),
    ));
    app.update(AppMessage::Studies(StudiesMessage::CreateErrorNote));
    app.update(AppMessage::Studies(StudiesMessage::ErrorCorrectionChanged(
        "Avaliar casos x >= 0 e x < 0 antes de integrar.".to_string(),
    )));

    assert_eq!(
        app.studies_state.error_notes[0].correction_md,
        "Avaliar casos x >= 0 e x < 0 antes de integrar."
    );
}

#[test]
fn should_manage_bookshelf_progress_shelves_quotes_tbr_and_undo() {
    let mut app = make_app();
    app.update(AppMessage::Bookshelf(
        BookshelfMessage::NewShelfNameChanged("Matemática".to_string()),
    ));
    app.update(AppMessage::Bookshelf(BookshelfMessage::CreateShelf));
    assert!(
        app.bookshelf_state
            .shelves
            .iter()
            .any(|s| s.name == "Matemática")
    );

    app.update(AppMessage::Bookshelf(
        BookshelfMessage::QuickBookTitleChanged("O Homem que Calculava — Malba Tahan".to_string()),
    ));
    app.update(AppMessage::Bookshelf(BookshelfMessage::QuickCreateBook));
    let book_id = app.bookshelf_state.books[0].id.clone();
    assert_eq!(app.bookshelf_state.books[0].title, "O Homem que Calculava");
    assert_eq!(app.bookshelf_state.books[0].author, "Malba Tahan");
    assert_eq!(app.bookshelf_state.books[0].status, BookStatus::WantToRead);

    app.update(AppMessage::Bookshelf(BookshelfMessage::AdvanceProgress {
        book_id: book_id.clone(),
        delta: 15,
    }));
    assert_eq!(app.bookshelf_state.books[0].status, BookStatus::Reading);
    assert_eq!(app.bookshelf_state.books[0].current_units, 15);

    app.update(AppMessage::Bookshelf(
        BookshelfMessage::OpenLibraryKeyChanged("9788501001818".to_string()),
    ));
    assert_eq!(
        app.bookshelf_state.books[0]
            .open_library_cover_url()
            .as_deref(),
        Some("https://covers.openlibrary.org/b/isbn/9788501001818-M.jpg")
    );

    app.update(AppMessage::Bookshelf(BookshelfMessage::SetRating {
        book_id: book_id.clone(),
        half_stars: Some(9),
    }));
    assert_eq!(app.bookshelf_state.books[0].rating_half_stars, Some(9));

    app.update(AppMessage::Bookshelf(
        BookshelfMessage::NewQuoteTextChanged(
            "A matemática é a arte de dar o mesmo nome a coisas diferentes.".to_string(),
        ),
    ));
    app.update(AppMessage::Bookshelf(
        BookshelfMessage::NewQuotePageChanged("p. 42".to_string()),
    ));
    app.update(AppMessage::Bookshelf(BookshelfMessage::AddQuote));
    assert_eq!(app.bookshelf_state.books[0].quotes.len(), 1);

    app.update(AppMessage::Bookshelf(BookshelfMessage::SetFilter(
        BookshelfFilter::Reading,
    )));
    assert!(
        app.bookshelf_state
            .filtered_books()
            .iter()
            .all(|b| b.status == BookStatus::Reading)
    );

    // Excluir e desfazer livro via AppMessage::UndoLastAction
    let count_before = app.bookshelf_state.books.len();
    app.update(AppMessage::Bookshelf(BookshelfMessage::RemoveBook(book_id)));
    assert_eq!(app.bookshelf_state.books.len(), count_before - 1);
    assert!(app.undo_action.is_some());

    app.update(AppMessage::UndoLastAction);
    assert_eq!(app.bookshelf_state.books.len(), count_before);

    // Atalho Ctrl+K para sortear TBR e registrar páginas
    app.update(AppMessage::Palette(PaletteMessage::Toggle));
    app.update(AppMessage::Palette(PaletteMessage::QueryChanged(
        "> sortear leitura".to_string(),
    )));
    app.update(AppMessage::Palette(PaletteMessage::ExecuteSelected));
    assert_eq!(app.route, AppRoute::Bookshelf);
    assert!(app.bookshelf_state.last_tbr_pick.is_some());

    let reading_before = app
        .bookshelf_state
        .books
        .iter()
        .find(|b| b.status == BookStatus::Reading)
        .expect("livro em leitura")
        .current_units;
    app.update(AppMessage::Palette(PaletteMessage::Toggle));
    app.update(AppMessage::Palette(PaletteMessage::QueryChanged(
        "> +10p".to_string(),
    )));
    app.update(AppMessage::Palette(PaletteMessage::ExecuteSelected));
    let reading_after = app
        .bookshelf_state
        .books
        .iter()
        .find(|b| b.status == BookStatus::Reading)
        .expect("livro em leitura")
        .current_units;
    assert!(reading_after >= reading_before + 10);
}
