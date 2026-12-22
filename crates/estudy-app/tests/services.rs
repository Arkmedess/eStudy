//! Contratos dos serviços por módulo sobre um banco real em memória.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use chrono::{NaiveDate, TimeZone, Utc};
use estudy_app::{HabitsService, StudiesService, TasksService};
use estudy_domain::{EntityId, Habit, StudySubject};
use estudy_storage::{
    SqliteHabitsRepository, SqliteStudiesRepository, apply_migrations, open_in_memory,
};

fn database() -> rusqlite::Connection {
    let mut conn = open_in_memory().expect("banco em memória");
    let now = Utc.with_ymd_and_hms(2026, 12, 22, 12, 0, 0).unwrap();
    apply_migrations(&mut conn, None, now).expect("migrações");
    conn
}

#[test]
fn empty_database_reports_nothing_instead_of_sample_data() {
    let conn = database();
    let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();

    let studies = StudiesService::summary(&conn, today).unwrap();
    assert!(studies.current_subject.is_none());
    assert_eq!(studies.due_reviews.len(), 0);
    assert_eq!(TasksService::open_tasks(&conn).unwrap().len(), 0);
    assert_eq!(HabitsService::today(&conn, today).unwrap().len(), 0);
}

#[test]
fn studies_summary_points_to_the_subject_on_turn() {
    let conn = database();
    let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
    let subject = StudySubject {
        id: EntityId::new_v7(),
        name: "Cálculo II".to_string(),
        color_index: 0,
        cycle_position: 0,
        target_minutes: 90,
        completed_minutes: 30,
        active_in_cycle: true,
        exam_date: None,
        book_ids: Vec::new(),
        task_ids: Vec::new(),
    };
    SqliteStudiesRepository::save_subject(&conn, &subject, Utc::now()).unwrap();

    let current = StudiesService::summary(&conn, today)
        .unwrap()
        .current_subject
        .expect("matéria da vez");
    assert_eq!(current.name, "Cálculo II");
    assert_eq!(current.completed_minutes, 30);
    assert_eq!(current.target_minutes, 90);
}

#[test]
fn habits_report_progress_against_the_weekly_goal() {
    let mut conn = database();
    // Terça-feira; a semana começa na segunda, 21/12.
    let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
    let habit = Habit {
        id: EntityId::new_v7(),
        title: "Academia".to_string(),
        subtitle: String::new(),
        color_index: 0,
        weekly_goal: 3,
        completed_dates: [
            NaiveDate::from_ymd_opt(2026, 12, 20).unwrap(),
            NaiveDate::from_ymd_opt(2026, 12, 21).unwrap(),
        ]
        .into(),
    };
    SqliteHabitsRepository::save_habit(&mut conn, &habit, Utc::now()).unwrap();

    let status = &HabitsService::today(&conn, today).unwrap()[0];
    assert!(!status.done_today);
    assert_eq!(status.done_this_week, 1);
    assert_eq!(status.weekly_goal, 3);
}
