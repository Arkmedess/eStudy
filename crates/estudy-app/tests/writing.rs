//! Gravações pedidas por agentes sobre um banco real em memória.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use chrono::{DateTime, NaiveDate, NaiveTime, TimeZone, Utc};
use estudy_app::{
    AgendaService, AgentAccess, AppError, HabitsService, NewEvent, NewNote, NewTask, NotesService,
    StudiesService, TaskChange, TasksService,
};
use estudy_domain::{EntityId, Habit, StudySubject, TaskPriority, TaskStatus};
use estudy_storage::{
    AGENT_WRITES, SqliteHabitsRepository, SqlitePreferencesRepository, SqliteProjectRepository,
    SqliteSecondBrainRepository, SqliteStudiesRepository, apply_migrations, open_in_memory,
};
use rusqlite::Connection;

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 23, 12, 0, 0).unwrap()
}

fn day(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
}

fn database() -> Connection {
    let mut conn = open_in_memory().expect("banco em memória");
    apply_migrations(&mut conn, None, now()).expect("migrações");
    conn
}

fn with_subject(name: &str) -> Connection {
    let conn = database();
    let subject = StudySubject {
        id: EntityId::new_v7(),
        name: name.to_string(),
        color_index: 0,
        cycle_position: 0,
        target_minutes: 90,
        completed_minutes: 0,
        active_in_cycle: true,
        exam_date: None,
        book_ids: Vec::new(),
        task_ids: Vec::new(),
    };
    SqliteStudiesRepository::save_subject(&conn, &subject, now()).unwrap();
    conn
}

fn task(title: &str, day: Option<NaiveDate>) -> NewTask {
    NewTask {
        title: title.to_string(),
        notes_md: String::new(),
        priority: TaskPriority::Medium,
        day,
    }
}

#[test]
fn writing_starts_forbidden_and_follows_the_choice() {
    let conn = database();
    assert!(!AgentAccess::may_write(&conn).unwrap());
    for (choice, allowed) in [("on", true), ("off", false)] {
        SqlitePreferencesRepository::set(&conn, AGENT_WRITES, choice, now()).unwrap();
        assert_eq!(AgentAccess::may_write(&conn).unwrap(), allowed);
    }
}

#[test]
fn repeating_a_task_returns_the_one_that_exists() {
    let mut conn = database();
    let first = TasksService::create(&mut conn, &task("Ler  capítulo 3", Some(day(24))), now());
    let first = first.unwrap();
    assert_eq!(
        (first.title.as_str(), first.created),
        ("Ler capítulo 3", true)
    );

    let again = TasksService::create(&mut conn, &task("ler capítulo 3", Some(day(24))), now());
    assert_eq!(again.unwrap().id, first.id);
    let other_day = TasksService::create(&mut conn, &task("Ler capítulo 3", None), now());
    assert!(other_day.unwrap().created);
    assert_eq!(TasksService::open(&conn).unwrap().len(), 2);
}

#[test]
fn changing_the_day_keeps_the_hour_and_the_rest() {
    let mut conn = database();
    let id = TasksService::create(&mut conn, &task("Prova", Some(day(24))), now())
        .unwrap()
        .id;
    let mut stored = SqliteProjectRepository::list_tasks(&conn)
        .unwrap()
        .remove(0);
    stored.start_at = Some("2026-12-24T14:00".to_string());
    stored.due_at.clone_from(&stored.start_at);
    SqliteProjectRepository::save_task(&mut conn, &stored, None).unwrap();

    let mut update = |change: TaskChange| TasksService::update(&mut conn, &id, &change, now());
    assert!(matches!(
        update(TaskChange::default()),
        Err(AppError::Invalid(_))
    ));
    update(TaskChange {
        status: Some(TaskStatus::InProgress),
        day: Some(Some(day(28))),
        ..TaskChange::default()
    })
    .unwrap();
    let missing = TasksService::update(
        &mut conn,
        &EntityId::new_v7().to_string(),
        &TaskChange {
            day: Some(None),
            ..TaskChange::default()
        },
        now(),
    );
    assert!(matches!(missing, Err(AppError::NotFound(_))));

    let changed = SqliteProjectRepository::list_tasks(&conn)
        .unwrap()
        .remove(0);
    assert_eq!(changed.due_at.as_deref(), Some("2026-12-28T14:00"));
    assert_eq!(changed.status, TaskStatus::InProgress);
    assert_eq!(changed.title, "Prova");
}

#[test]
fn habits_are_marked_once_and_never_ahead_of_time() {
    let mut conn = database();
    let habit = Habit {
        id: EntityId::new_v7(),
        title: "Leitura".to_string(),
        subtitle: String::new(),
        color_index: 0,
        weekly_goal: 7,
        completed_dates: [day(20)].into(),
    };
    SqliteHabitsRepository::save_habit(&mut conn, &habit, now()).unwrap();
    let id = habit.id.to_string();
    let mut mark = |d, done| HabitsService::mark(&mut conn, &id, (day(d), done), now());

    assert!(mark(23, true).unwrap().created);
    assert!(!mark(23, true).unwrap().created);
    assert!(matches!(mark(24, true), Err(AppError::Invalid(_))));
    let stored = SqliteHabitsRepository::list_habits(&conn)
        .unwrap()
        .remove(0);
    assert_eq!(stored.completed_dates, [day(20), day(23)].into());
}

#[test]
fn events_show_up_on_their_day_in_order() {
    let mut conn = database();
    let at = |h| NaiveTime::from_hms_opt(h, 0, 0);
    let event = |title: &str, start, end| NewEvent {
        title: title.to_string(),
        description: String::new(),
        day: day(24),
        start,
        end,
    };
    for new in [
        event("Dentista", at(15), None),
        event("Aula", at(8), at(10)),
        event("Feriado", None, None),
        event("aula", at(8), at(9)),
    ] {
        AgendaService::create(&mut conn, &new, now()).unwrap();
    }
    let backwards = AgendaService::create(&mut conn, &event("X", at(10), at(9)), now());
    assert!(matches!(backwards, Err(AppError::Invalid(_))));

    let shown: Vec<_> = AgendaService::between(&conn, day(24), day(24))
        .unwrap()
        .into_iter()
        .map(|item| {
            let hours = (!item.all_day).then_some((item.start_minute / 60, item.end_minute / 60));
            (item.title, hours)
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("Feriado".to_string(), None),
            ("Aula".to_string(), Some((8, 10))),
            ("Dentista".to_string(), Some((15, 16))),
        ]
    );
    assert_eq!(AgendaService::between(&conn, day(25), day(25)).unwrap(), []);
}

#[test]
fn a_known_topic_only_moves_closer() {
    let conn = with_subject("Cálculo II");
    let add = |d| StudiesService::add_review(&conn, "cálculo ii", "Integrais", day(d), now());
    let first = add(27).unwrap();
    assert!(first.created);
    for (asked, due) in [(30, 27), (24, 24)] {
        assert_eq!(add(asked).unwrap().id, first.id);
        let stored = SqliteStudiesRepository::load_all(&conn).unwrap().reviews;
        assert_eq!((stored.len(), stored[0].due_date), (1, day(due)));
    }
    let unknown = StudiesService::add_review(&conn, "Física", "Ondas", day(24), now());
    assert!(matches!(unknown, Err(AppError::NotFound(names)) if names.contains("Cálculo II")));
}

#[test]
fn cards_enter_all_or_none_and_skip_known_fronts() {
    let conn = with_subject("Inglês");
    let card = |front: &str, back: &str| (front.to_string(), back.to_string());
    let add = |cards: &[_]| StudiesService::add_cards(&conn, "Inglês", cards, now());

    assert!(add(&[card("cat", "gato"), card("dog", " ")]).is_err());
    assert_eq!(StudiesService::subjects(&conn).unwrap()[0].cards, 0);
    let batch = [
        card("cat", "gato"),
        card("dog", "cachorro"),
        card("Cat", "x"),
    ];
    assert_eq!(add(&batch).unwrap(), 2);
    assert_eq!(add(&batch).unwrap(), 0);
    assert!(add(&[]).is_err());
    assert_eq!(StudiesService::subjects(&conn).unwrap()[0].cards, 2);
}

#[test]
fn notes_are_not_duplicated_and_have_limits() {
    let conn = database();
    let note = |body: &str| NewNote {
        title: "Resumo".to_string(),
        body_md: body.to_string(),
        tags: vec!["#rust".to_string()],
    };
    assert!(
        NotesService::create(&conn, &note("a"), now())
            .unwrap()
            .created
    );
    assert!(
        !NotesService::create(&conn, &note("a"), now())
            .unwrap()
            .created
    );
    assert!(NotesService::create(&conn, &note(&"a".repeat(20_001)), now()).is_err());
    let stored = SqliteSecondBrainRepository::list_notes(&conn).unwrap();
    assert_eq!((stored.len(), stored[0].tags[0].as_str()), (1, "rust"));
}
