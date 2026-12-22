//! Testes de integração `SQLite` sem N+1 para Estudos, Estante e busca global (`v0.7.0`).

use chrono::{Duration, NaiveDate, TimeZone, Utc};
use estudy_domain::{
    Book, BookFormat, BookQuote, BookStatus, Bookshelf, EntityId, ErrorNote, Flashcard,
    ProgressUnit, RecallRating, ReviewAlgorithm, SpacedReview, StudyModality, StudySessionRecord,
    StudySubject, StudyTopic,
};
use estudy_storage::{
    SqliteBookshelfRepository, SqliteSearchRepository, SqliteStudiesRepository, StorageError,
    apply_migrations, open_in_memory,
};

fn fixed_now() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 1, 10, 0, 0)
        .single()
        .unwrap_or_default()
}

#[test]
fn should_persist_and_soft_delete_studies_entities_and_search_subjects() -> Result<(), StorageError>
{
    let mut conn = open_in_memory()?;
    let now = fixed_now();
    let _report = apply_migrations(&mut conn, None, now)?;

    let today = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap_or_default();
    let subject = StudySubject {
        id: EntityId::new_v7(),
        name: "Arquitetura de Compiladores".to_string(),
        color_index: 3,
        cycle_position: 0,
        target_minutes: 60,
        completed_minutes: 25,
        active_in_cycle: true,
        exam_date: NaiveDate::from_ymd_opt(2027, 1, 20),
        book_ids: vec![EntityId::new_v7()],
        task_ids: vec![EntityId::new_v7()],
    };
    SqliteStudiesRepository::save_subject(&conn, &subject, now)?;

    let mut review = SpacedReview {
        id: EntityId::new_v7(),
        subject_id: subject.id,
        topic_title: "Análise Léxica".to_string(),
        algorithm: ReviewAlgorithm::Fsrs,
        interval_days: 7,
        ease_factor: 2.5,
        stability: 6.5,
        difficulty: 4.2,
        due_date: today + Duration::days(7),
        completed_at: Some(now),
    };
    review.apply_review(RecallRating::Good, today);
    SqliteStudiesRepository::save_review(&conn, &review, now)?;

    let card = Flashcard {
        id: EntityId::new_v7(),
        subject_id: subject.id,
        front_md: "Para que serve o autômato finito?".to_string(),
        back_md: "Reconhecer tokens e expressões regulares.".to_string(),
        due_date: today,
        interval_days: 1,
        ease_factor: 2.5,
        reps: 1,
        lapses: 0,
        last_rating: Some(RecallRating::Good),
    };
    SqliteStudiesRepository::save_flashcard(&conn, &card, now)?;

    let error_note = ErrorNote {
        id: EntityId::new_v7(),
        subject_id: subject.id,
        question_summary: "Conflito shift-reduce".to_string(),
        mistake_reason: "Precedência ambígua".to_string(),
        correction_md: "Associatividade explícita à esquerda".to_string(),
        created_at: now,
    };
    SqliteStudiesRepository::save_error_note(&conn, &error_note, now)?;

    let session = StudySessionRecord {
        id: EntityId::new_v7(),
        subject_id: subject.id,
        modality: StudyModality::Questions,
        duration_minutes: 25,
        questions_total: 10,
        questions_right: 8,
        session_date: today,
        topic_id: None,
    };
    SqliteStudiesRepository::insert_study_session(&conn, &session, now)?;

    let snap = SqliteStudiesRepository::load_all(&conn)?;
    assert_eq!(snap.subjects, std::slice::from_ref(&subject));
    assert_eq!(snap.reviews.len(), 1);
    assert_eq!(snap.reviews[0].algorithm, ReviewAlgorithm::Fsrs);
    assert_eq!(snap.flashcards.len(), 1);
    assert_eq!(snap.error_notes.len(), 1);
    assert_eq!(snap.sessions.len(), 1);
    assert_eq!(snap.sessions[0].questions_right, 8);

    let hits = SqliteSearchRepository::search_all(&conn, "Compiladores", 10)?;
    assert!(hits.iter().any(|h| h.title.contains("Compiladores")));

    SqliteStudiesRepository::delete_flashcard(&conn, &card.id, now)?;
    SqliteStudiesRepository::delete_error_note(&conn, &error_note.id, now)?;
    SqliteStudiesRepository::delete_review(&conn, &review.id, now)?;
    SqliteStudiesRepository::delete_subject(&conn, &subject.id, now)?;

    let after = SqliteStudiesRepository::load_all(&conn)?;
    assert_eq!(after.subjects, []);
    assert_eq!(after.reviews, []);
    assert_eq!(after.flashcards, []);
    assert_eq!(after.error_notes, []);
    Ok(())
}

#[test]
fn should_persist_books_shelves_quotes_goals_logs_and_search_books() -> Result<(), StorageError> {
    let mut conn = open_in_memory()?;
    let now = fixed_now();
    let _report = apply_migrations(&mut conn, None, now)?;

    let today = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap_or_default();
    let shelf = Bookshelf {
        id: EntityId::new_v7(),
        name: "Favoritos".to_string(),
        description: "Leituras de cabeceira".to_string(),
        sort_order: 1,
    };
    SqliteBookshelfRepository::save_shelf(&conn, &shelf, now)?;
    SqliteBookshelfRepository::save_annual_goal(&conn, 2026, 18, now)?;

    let book_id = EntityId::new_v7();
    let mut book = Book {
        id: book_id,
        title: "O Nome da Rosa".to_string(),
        author: "Umberto Eco".to_string(),
        format: BookFormat::Physical,
        status: BookStatus::WantToRead,
        progress_unit: ProgressUnit::Pages,
        total_units: 500,
        current_units: 0,
        rating_half_stars: Some(9),
        genre: "Romance Histórico".to_string(),
        open_library_key: Some("9788501025067".to_string()),
        color_index: 5,
        shelf_ids: vec![shelf.id],
        quotes: vec![BookQuote {
            id: EntityId::new_v7(),
            book_id,
            page_ref: "p. 42".to_string(),
            quote_text: "Os livros não foram feitos para que acreditemos neles, mas para serem submetidos a investigação.".to_string(),
            comment: "Clássico".to_string(),
            created_at: now,
        }],
        started_at: None,
        finished_at: None,
    };

    let log = book.advance_progress(15, today);
    SqliteBookshelfRepository::save_book(&mut conn, &book, now)?;
    SqliteBookshelfRepository::insert_reading_log(&conn, &log)?;

    let snap = SqliteBookshelfRepository::load_all(&conn, 2026)?;
    assert_eq!(snap.annual_goal_books, 18);
    assert_eq!(snap.shelves.len(), 1);
    assert_eq!(snap.books.len(), 1);
    assert_eq!(snap.books[0].current_units, 15);
    assert_eq!(snap.books[0].status, BookStatus::Reading);
    assert_eq!(snap.books[0].shelf_ids, vec![shelf.id]);
    assert_eq!(snap.books[0].quotes.len(), 1);

    assert_eq!(snap.logs, vec![log.clone()]);
    let mut moody = log;
    moody.comment = "fluiu".to_string();
    SqliteBookshelfRepository::insert_reading_log(&conn, &moody)?;
    let snap = SqliteBookshelfRepository::load_all(&conn, 2026)?;
    assert_eq!(snap.logs, vec![moody]);

    let hits = SqliteSearchRepository::search_all(&conn, "Umberto", 10)?;
    assert!(hits.iter().any(|h| h.title == "O Nome da Rosa"));

    SqliteBookshelfRepository::delete_book(&conn, &book.id, now)?;
    let after = SqliteBookshelfRepository::load_all(&conn, 2026)?;
    assert_eq!(after.books, []);
    Ok(())
}

#[test]
fn should_persist_topics_and_reuse_a_deleted_name() -> Result<(), StorageError> {
    let now = fixed_now();
    let mut conn = open_in_memory()?;
    let _report = apply_migrations(&mut conn, None, now)?;
    let subject = StudySubject {
        id: EntityId::new_v7(),
        name: "Estruturas".to_string(),
        color_index: 0,
        cycle_position: 0,
        target_minutes: 60,
        completed_minutes: 0,
        active_in_cycle: true,
        exam_date: None,
        book_ids: Vec::new(),
        task_ids: Vec::new(),
    };
    SqliteStudiesRepository::save_subject(&conn, &subject, now)?;
    let mut topic = StudyTopic {
        id: EntityId::new_v7(),
        subject_id: subject.id,
        title: "AVL".to_string(),
        part: "Árvores".to_string(),
        note: "Rever rotação dupla".to_string(),
        position: 3,
        recalled: 4,
        forgot: 1,
        card_ids: vec![EntityId::new_v7()],
        error_ids: Vec::new(),
        note_ids: vec![EntityId::new_v7()],
    };
    SqliteStudiesRepository::save_topic(&conn, &topic, now)?;
    assert_eq!(
        SqliteStudiesRepository::load_all(&conn)?.topics,
        [topic.clone()]
    );

    SqliteStudiesRepository::delete_topic(&conn, &topic.id, now)?;
    assert_eq!(SqliteStudiesRepository::load_all(&conn)?.topics, []);

    topic.id = EntityId::new_v7();
    SqliteStudiesRepository::save_topic(&conn, &topic, now)?;
    assert_eq!(SqliteStudiesRepository::load_all(&conn)?.topics.len(), 1);
    Ok(())
}
