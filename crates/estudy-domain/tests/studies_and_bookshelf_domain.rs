//! Testes de regras puras dos módulos de Estudos e Estante de Leituras (`v0.7.0`).

use chrono::{Duration, NaiveDate, TimeZone, Utc};
use estudy_domain::{
    Book, BookFormat, BookStatus, Bookshelf, EntityId, ErrorNote, Flashcard, ProgressUnit,
    RecallRating, ReviewAlgorithm, SpacedReview, StudyModality, StudySessionRecord, StudySubject,
    advance_subject_turn, current_cycle_subject, daily_study_minutes_series, minutes_per_subject,
    overall_question_accuracy, pick_tbr_book, record_cycle_minutes,
};

fn sample_subjects() -> Vec<StudySubject> {
    vec![
        StudySubject {
            id: EntityId::new_v7(),
            name: "Rust & Sistemas".to_string(),
            color_index: 0,
            cycle_position: 0,
            target_minutes: 60,
            completed_minutes: 0,
            active_in_cycle: true,
            exam_date: None,
            book_ids: Vec::new(),
            task_ids: Vec::new(),
        },
        StudySubject {
            id: EntityId::new_v7(),
            name: "Matemática Discreta".to_string(),
            color_index: 2,
            cycle_position: 1,
            target_minutes: 50,
            completed_minutes: 0,
            active_in_cycle: true,
            exam_date: None,
            book_ids: Vec::new(),
            task_ids: Vec::new(),
        },
        StudySubject {
            id: EntityId::new_v7(),
            name: "Pausada".to_string(),
            color_index: 4,
            cycle_position: 2,
            target_minutes: 40,
            completed_minutes: 0,
            active_in_cycle: false,
            exam_date: None,
            book_ids: Vec::new(),
            task_ids: Vec::new(),
        },
    ]
}

#[test]
fn should_rotate_continuous_study_cycle_and_reset_when_lap_finishes() {
    let mut subjects = sample_subjects();
    let first_id = subjects[0].id;
    let second_id = subjects[1].id;

    assert_eq!(
        current_cycle_subject(&subjects).map(|s| &s.id),
        Some(&first_id)
    );

    // Registrar tempo parcial mantém a mesma matéria como "Matéria da Vez".
    let lap_done = record_cycle_minutes(&mut subjects, &first_id, 30);
    assert!(!lap_done);
    assert_eq!(subjects[0].completed_minutes, 30);
    assert_eq!(
        current_cycle_subject(&subjects).map(|s| &s.id),
        Some(&first_id)
    );

    // Completar a meta passa a vez para a segunda matéria ativa (ignorando inativas).
    let lap_done = record_cycle_minutes(&mut subjects, &first_id, 30);
    assert!(!lap_done);
    assert_eq!(
        current_cycle_subject(&subjects).map(|s| &s.id),
        Some(&second_id)
    );

    // Avançar a segunda matéria fecha a volta e zera os minutos das ativas para reiniciar o ciclo.
    advance_subject_turn(&mut subjects, &second_id);
    assert_eq!(subjects[0].completed_minutes, 0);
    assert_eq!(subjects[1].completed_minutes, 0);
    assert_eq!(
        current_cycle_subject(&subjects).map(|s| &s.id),
        Some(&first_id)
    );
}

#[test]
fn should_schedule_fixed_and_fsrs_spaced_reviews_and_flashcards() {
    let today = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap_or_default();
    let subject_id = EntityId::new_v7();

    let mut fixed = SpacedReview {
        id: EntityId::new_v7(),
        subject_id,
        topic_title: "Ownership e Lifetimes".to_string(),
        algorithm: ReviewAlgorithm::Fixed,
        interval_days: 1,
        ease_factor: 2.5,
        stability: 1.0,
        difficulty: 5.0,
        due_date: today,
        completed_at: None,
    };

    // Degraus fixos: 1 -> 7 -> 14 -> 30 -> 60d
    fixed.apply_review(RecallRating::Good, today);
    assert_eq!(fixed.interval_days, 7);
    assert_eq!(fixed.due_date, today + Duration::days(7));

    fixed.apply_review(RecallRating::Easy, today);
    assert_eq!(fixed.interval_days, 30);

    fixed.apply_review(RecallRating::Again, today);
    assert_eq!(fixed.interval_days, 1);
    assert_eq!(fixed.due_date, today + Duration::days(1));

    let mut fsrs = SpacedReview {
        id: EntityId::new_v7(),
        subject_id,
        topic_title: "Grafos e Fluxo Máximo".to_string(),
        algorithm: ReviewAlgorithm::Fsrs,
        interval_days: 3,
        ease_factor: 2.5,
        stability: 3.0,
        difficulty: 5.0,
        due_date: today,
        completed_at: None,
    };
    let prev_stability = fsrs.stability;
    fsrs.apply_review(RecallRating::Good, today);
    assert!(fsrs.stability > prev_stability);
    assert!(fsrs.interval_days > 3);
    assert!(fsrs.difficulty < 5.0);

    let mut card = Flashcard {
        id: EntityId::new_v7(),
        subject_id,
        front_md: "Qual o custo amortizado do `Vec::push`?".to_string(),
        back_md: "`O(1)`".to_string(),
        due_date: today,
        interval_days: 1,
        ease_factor: 2.5,
        reps: 0,
        lapses: 0,
        last_rating: None,
    };
    card.apply_rating(RecallRating::Good, today);
    assert_eq!(card.reps, 1);
    assert_eq!(card.lapses, 0);
    assert!(card.interval_days >= 3);
    assert_eq!(card.last_rating, Some(RecallRating::Good));

    card.apply_rating(RecallRating::Again, today);
    assert_eq!(card.lapses, 1);
    assert_eq!(card.interval_days, 1);
}

#[test]
fn should_compute_study_analytics_series_and_accuracy() {
    let subjects = sample_subjects();
    let s0 = subjects[0].id;
    let s1 = subjects[1].id;
    let today = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap_or_default();

    let _err_note = ErrorNote {
        id: EntityId::new_v7(),
        subject_id: s0,
        question_summary: "Questão de concorrência".to_string(),
        mistake_reason: "Esqueceu Send + Sync".to_string(),
        correction_md: "Usar Arc<Mutex<T>>".to_string(),
        created_at: Utc
            .with_ymd_and_hms(2026, 12, 1, 10, 0, 0)
            .single()
            .unwrap_or_default(),
    };

    let sessions = vec![
        StudySessionRecord {
            id: EntityId::new_v7(),
            subject_id: s0,
            modality: StudyModality::Questions,
            duration_minutes: 45,
            questions_total: 20,
            questions_right: 16,
            session_date: today - Duration::days(1),
            topic_id: None,
        },
        StudySessionRecord {
            id: EntityId::new_v7(),
            subject_id: s1,
            modality: StudyModality::Theory,
            duration_minutes: 30,
            questions_total: 10,
            questions_right: 8,
            session_date: today,
            topic_id: None,
        },
    ];

    assert_eq!(overall_question_accuracy(&sessions), Some(80));
    let per_sub = minutes_per_subject(&subjects, &sessions);
    assert_eq!(
        per_sub.iter().find(|(id, _)| *id == s0).map(|x| x.1),
        Some(45)
    );
    assert_eq!(
        per_sub.iter().find(|(id, _)| *id == s1).map(|x| x.1),
        Some(30)
    );

    let series = daily_study_minutes_series(&sessions, today, 3);
    assert_eq!(series, vec![0.0, 45.0, 30.0]);
}

#[test]
fn should_advance_reading_progress_promote_status_and_pick_tbr_book() {
    let today = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap_or_default();
    let shelf = Bookshelf {
        id: EntityId::new_v7(),
        name: "Engenharia".to_string(),
        description: "Livros técnicos".to_string(),
        sort_order: 0,
    };

    let mut book = Book {
        id: EntityId::new_v7(),
        title: "Designing Data-Intensive Applications".to_string(),
        author: "Martin Kleppmann".to_string(),
        format: BookFormat::Physical,
        status: BookStatus::WantToRead,
        progress_unit: ProgressUnit::Pages,
        total_units: 100,
        current_units: 0,
        rating_half_stars: None,
        genre: "Arquitetura".to_string(),
        open_library_key: Some("9781449373320".to_string()),
        color_index: 1,
        shelf_ids: vec![shelf.id],
        quotes: Vec::new(),
        started_at: None,
        finished_at: None,
    };

    assert_eq!(
        book.open_library_cover_url().as_deref(),
        Some("https://covers.openlibrary.org/b/isbn/9781449373320-M.jpg")
    );

    let log = book.advance_progress(10, today);
    assert_eq!(log.delta_units, 10);
    assert_eq!(book.current_units, 10);
    assert_eq!(book.status, BookStatus::Reading);
    assert_eq!(book.started_at, Some(today));
    assert_eq!(book.progress_pct(), 10);

    book.set_rating_half_stars(Some(9));
    assert_eq!(book.rating_half_stars, Some(9));

    let _ = book.advance_progress(95, today);
    assert_eq!(book.current_units, 100);
    assert_eq!(book.status, BookStatus::Completed);
    assert_eq!(book.finished_at, Some(today));

    let tbr_candidate = Book {
        id: EntityId::new_v7(),
        title: "O Mito do Sísifo".to_string(),
        author: "Albert Camus".to_string(),
        format: BookFormat::Physical,
        status: BookStatus::WantToRead,
        progress_unit: ProgressUnit::Pages,
        total_units: 160,
        current_units: 0,
        rating_half_stars: None,
        genre: "Filosofia".to_string(),
        open_library_key: Some("OL123456M".to_string()),
        color_index: 3,
        shelf_ids: vec![shelf.id],
        quotes: Vec::new(),
        started_at: None,
        finished_at: None,
    };
    assert_eq!(
        tbr_candidate.open_library_cover_url().as_deref(),
        Some("https://covers.openlibrary.org/b/olid/OL123456M-M.jpg")
    );

    let catalog = vec![book, tbr_candidate];
    let picked = pick_tbr_book(&catalog, Some(&shelf.id), 0);
    assert_eq!(picked.map(|b| b.title.as_str()), Some("O Mito do Sísifo"));
}
