//! O que o app de celular precisa fazer sem a interface do computador.
#![allow(clippy::unwrap_used)]

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use estudy_app::{
    AppError, AppPaths, BooksService, Connection, CopiesService, FinanceService, FocusOn,
    FocusService, FocusTimer, GardenService, HabitsService, NewHabit, NewNote, NewTask,
    NotesService, Profile, StudiesService, TasksService, WalletService, open,
};
use estudy_domain::{
    Book, BookFormat, BookStatus, EntityId, FocusModality, FocusSessionDraft, GardenStats,
    ProgressUnit, RecallRating, Species, StudySubject, TaskPriority,
};
use estudy_storage::{SqliteBookshelfRepository, SqliteStudiesRepository};

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 28, 12, 0, 0).unwrap()
}

/// Banco novo em uma pasta só, como a que o Android dá ao app.
fn phone() -> (tempfile::TempDir, Connection, Profile) {
    let root = tempfile::tempdir().unwrap();
    let paths = AppPaths::from_sandbox_root(root.path());
    paths.ensure_dirs().unwrap();
    let (conn, profile) = open(&paths, now()).unwrap();
    (root, conn, profile)
}

fn subject(conn: &Connection, name: &str, position: u32) -> EntityId {
    let subject = StudySubject {
        id: EntityId::new_v7(),
        name: name.to_string(),
        color_index: 0,
        cycle_position: position,
        target_minutes: 60,
        completed_minutes: 0,
        active_in_cycle: true,
        exam_date: None,
        book_ids: Vec::new(),
        task_ids: Vec::new(),
    };
    SqliteStudiesRepository::save_subject(conn, &subject, now()).unwrap();
    subject.id
}

fn block(subject_id: EntityId, minutes: u32) -> FocusSessionDraft {
    FocusSessionDraft {
        id: EntityId::new_v7(),
        modality: FocusModality::Theory,
        duration_minutes: minutes,
        questions_total: 0,
        questions_right: 0,
        note_capture: None,
        task_id: None,
        subject_id: Some(subject_id),
        started_at: now() - chrono::Duration::minutes(i64::from(minutes)),
        ended_at: now(),
        title: None,
        interrupted: false,
        species: Species::Daisy,
    }
}

fn book() -> Book {
    Book {
        id: EntityId::new_v7(),
        title: "Duna".to_string(),
        author: "Frank Herbert".to_string(),
        format: BookFormat::Physical,
        status: BookStatus::Reading,
        progress_unit: ProgressUnit::Pages,
        total_units: 600,
        current_units: 0,
        rating_half_stars: None,
        genre: String::new(),
        open_library_key: None,
        color_index: 0,
        shelf_ids: Vec::new(),
        quotes: Vec::new(),
        started_at: None,
        finished_at: None,
    }
}

fn minutes_of(conn: &Connection) -> Vec<u16> {
    let data = StudiesService::everything(conn).unwrap();
    data.subjects.iter().map(|s| s.completed_minutes).collect()
}

#[test]
fn opening_twice_keeps_the_same_person() {
    let (root, conn, profile) = phone();
    drop(conn);
    let (_, again) = open(&AppPaths::from_sandbox_root(root.path()), now()).unwrap();
    assert_eq!(again, profile);
}

#[test]
fn a_block_pays_once_and_counts_for_the_subject_once() {
    let (_root, mut conn, profile) = phone();
    let calculus = subject(&conn, "Cálculo", 0);
    subject(&conn, "Física", 1);
    let block = block(calculus, 50);

    let first = FocusService::record(&mut conn, &profile.id, block.clone()).unwrap();
    let again = FocusService::record(&mut conn, &profile.id, block).unwrap();

    assert!(first.awarded_coins > 0);
    assert_eq!(first, again);
    let day = now().date_naive();
    assert_eq!(FocusService::minutes_on(&conn, day).unwrap(), 50);
    assert_eq!(minutes_of(&conn), [50, 0]);
    let wallet = WalletService::book(&conn, &profile.id).unwrap();
    assert_eq!(wallet.balance, first.awarded_coins);
}

#[test]
fn finishing_the_lap_restarts_every_subject() {
    let (_root, mut conn, profile) = phone();
    let ids = [subject(&conn, "Cálculo", 0), subject(&conn, "Física", 1)];
    for id in ids {
        FocusService::record(&mut conn, &profile.id, block(id, 60)).unwrap();
    }
    assert_eq!(minutes_of(&conn), [0, 0]);
}

#[test]
fn check_in_pays_once_a_day() {
    let (_root, mut conn, profile) = phone();
    assert!(WalletService::check_in(&mut conn, &profile.id, now()).unwrap() > 0);
    assert_eq!(
        WalletService::check_in(&mut conn, &profile.id, now()).unwrap(),
        0
    );
}

#[test]
fn rating_moves_the_review_and_the_card_and_counts_in_the_topic() {
    let (_root, conn, _) = phone();
    subject(&conn, "Cálculo", 0);
    let today = now().date_naive();
    let review = StudiesService::add_review(&conn, "Cálculo", "Limites", today, now()).unwrap();
    let cards = [("O que é limite?".to_string(), "Um valor".to_string())];
    StudiesService::add_cards(&conn, "Cálculo", &cards, now()).unwrap();
    let card = StudiesService::everything(&conn).unwrap().flashcards[0].id;

    let good = RecallRating::Good;
    let next = StudiesService::rate_review(&conn, &review.id, good, now()).unwrap();
    StudiesService::rate_review(&conn, &review.id, RecallRating::Again, now()).unwrap();
    let card_next = StudiesService::rate_card(&conn, &card.to_string(), good, now()).unwrap();

    assert!(next > today && card_next > today);
    let topics = StudiesService::everything(&conn).unwrap().topics;
    assert_eq!(topics.len(), 1);
    assert_eq!((topics[0].recalled, topics[0].forgot), (1, 1));
}

#[test]
fn deleted_items_are_gone_and_unknown_ones_are_reported() {
    let (_root, mut conn, _) = phone();
    let task = NewTask {
        title: "Lista 3".to_string(),
        notes_md: String::new(),
        priority: TaskPriority::High,
        day: None,
    };
    let habit = NewHabit {
        title: "Correr".to_string(),
        detail: String::new(),
        weekly_goal: 3,
        color_index: 0,
    };
    let task = TasksService::create(&mut conn, &task, now()).unwrap().id;
    let habit = HabitsService::create(&mut conn, &habit, now()).unwrap().id;

    TasksService::delete(&mut conn, &task, now()).unwrap();
    HabitsService::delete(&conn, &habit, now()).unwrap();

    assert_eq!(TasksService::list(&conn).unwrap(), []);
    assert_eq!(HabitsService::list(&conn).unwrap(), []);
    let again = TasksService::delete(&mut conn, &task, now());
    assert!(matches!(again, Err(AppError::NotFound(_))));
}

#[test]
fn a_note_can_be_read_changed_and_deleted() {
    let (_root, conn, _) = phone();
    let text = |body: &str| NewNote {
        title: "Aula".to_string(),
        body_md: body.to_string(),
        tags: vec!["#faculdade".to_string()],
    };
    let id = NotesService::create(&conn, &text("um"), now()).unwrap().id;
    NotesService::update(&conn, &id, &text("dois"), now()).unwrap();
    let notes = NotesService::list(&conn).unwrap();
    assert_eq!((notes.len(), notes[0].body_md.as_str()), (1, "dois"));
    NotesService::delete(&conn, &id, now()).unwrap();
    assert_eq!(NotesService::list(&conn).unwrap(), []);
}

#[test]
fn stopping_at_a_page_leaves_a_log_only_when_it_advances() {
    let (_root, mut conn, _) = phone();
    let book = book();
    SqliteBookshelfRepository::save_book(&mut conn, &book, now()).unwrap();
    let id = book.id.to_string();

    let log = BooksService::stop_at(&mut conn, &id, 40, "bom", now()).unwrap();
    assert_eq!(log.unwrap().delta_units, 40);
    let back = BooksService::stop_at(&mut conn, &id, 30, "", now()).unwrap();
    assert!(back.is_none());

    let shelf = BooksService::shelf(&conn, now()).unwrap();
    assert_eq!(shelf.books[0].current_units, 30);
    assert_eq!(shelf.logs.len(), 1);
    assert_eq!(
        shelf.logs[0].logged_at.date_naive(),
        NaiveDate::from_ymd_opt(2026, 12, 28).unwrap()
    );
}

#[test]
fn the_seed_chosen_is_the_one_planted_and_a_locked_one_is_refused() {
    let (_root, mut conn, profile) = phone();
    assert_eq!(GardenService::seed(&conn).unwrap(), Species::Daisy);
    let locked = GardenService::choose_seed(&conn, Species::Constellation, now());
    assert!(matches!(locked, Err(AppError::Invalid(_))));

    let start = now();
    let stop = start + chrono::Duration::minutes(25);
    FocusTimer::start(&conn, 25, FocusOn::Free, start).unwrap();
    FocusTimer::finish(&mut conn, &profile.id, stop).unwrap();
    let stats = GardenStats::of(&GardenService::blocks(&conn).unwrap(), stop.date_naive());
    let second = Species::ALL
        .into_iter()
        .find(|species| *species != Species::Daisy && stats.progress(*species).earned());
    if let Some(species) = second {
        GardenService::choose_seed(&conn, species, stop).unwrap();
        FocusTimer::start(&conn, 25, FocusOn::Free, stop).unwrap();
        FocusTimer::finish(&mut conn, &profile.id, stop + chrono::Duration::minutes(25)).unwrap();
        let planted: Vec<_> = GardenService::blocks(&conn).unwrap();
        assert_eq!(planted.last().unwrap().species, species);
    }
}

#[test]
fn a_block_on_a_subject_counts_in_its_cycle() {
    let (_root, mut conn, profile) = phone();
    let saved = StudiesService::add_subject(&conn, "  Cálculo ", now()).unwrap();
    assert!(
        !StudiesService::add_subject(&conn, "cálculo", now())
            .unwrap()
            .created
    );
    FocusTimer::start(&conn, 25, FocusOn::Subject(&saved.id), now()).unwrap();
    let running = FocusTimer::running(&conn).unwrap().unwrap();
    assert_eq!(running.title.as_deref(), Some("Cálculo"));
    let stop = now() + chrono::Duration::minutes(25);
    FocusTimer::finish(&mut conn, &profile.id, stop).unwrap();
    let subjects = StudiesService::everything(&conn).unwrap().subjects;
    assert_eq!(subjects[0].completed_minutes, 25);
}

#[test]
fn a_copy_a_day_and_going_back_to_one() {
    let (root, mut conn, _) = phone();
    let paths = AppPaths::from_sandbox_root(root.path());
    assert!(CopiesService::daily(&conn, &paths, now()).unwrap());
    assert!(!CopiesService::daily(&conn, &paths, now()).unwrap());
    let copy = CopiesService::now(&conn, &paths, now()).unwrap();
    StudiesService::add_subject(&conn, "Física", now()).unwrap();
    let person = CopiesService::restore(&mut conn, &paths, &copy, now()).unwrap();
    let studies = StudiesService::everything(&conn).unwrap();
    assert_eq!(studies.subjects.len(), 0);
    assert_eq!(person.name, "Estudante");
}

#[test]
fn a_typed_line_becomes_an_entry() {
    let (_root, mut conn, _) = phone();
    let entry = FinanceService::add_line(&mut conn, "mercado 35,50", now()).unwrap();
    assert_eq!((entry.title.as_str(), entry.cents), ("mercado", 3550));
    assert_eq!(
        FinanceService::month(&conn, now().date_naive())
            .unwrap()
            .out,
        3550
    );
    assert!(FinanceService::add_line(&mut conn, "mercado", now()).is_err());
    assert!(FinanceService::add_line(&mut conn, "aluguel 900 todo mês", now()).is_err());
}

#[test]
fn a_block_and_the_time_of_its_subject_enter_together_or_not_at_all() {
    let (_root, mut conn, profile) = phone();
    // Duas matérias: com uma só, fechar a volta zeraria os minutos dela.
    let work = block(subject(&conn, "Física", 0), 25);
    subject(&conn, "Cálculo", 1);
    conn.execute_batch(
        "CREATE TRIGGER cheio BEFORE UPDATE ON study_subjects
         BEGIN SELECT RAISE(ABORT, 'disco cheio'); END",
    )
    .unwrap();
    assert!(FocusService::record(&mut conn, &profile.id, work.clone()).is_err());
    conn.execute_batch("DROP TRIGGER cheio").unwrap();

    FocusService::record(&mut conn, &profile.id, work).unwrap();
    assert_eq!(minutes_of(&conn), [25, 0]);
}
