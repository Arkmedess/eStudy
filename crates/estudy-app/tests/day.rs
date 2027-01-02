//! O resumo do dia, a semana dos hábitos e o relógio de foco que sobrevive ao app fechado.
#![allow(clippy::unwrap_used)]

use chrono::{DateTime, Duration, NaiveDate, NaiveTime, TimeZone, Utc};
use estudy_app::{
    AgendaService, AppPaths, Connection, FocusOn, FocusService, FocusTimer, HabitsService,
    NewEvent, NewHabit, NewTask, Profile, TaskChange, TasksService, TodayService, open,
};
use estudy_domain::{TaskPriority, TaskStatus};

/// Quarta-feira.
fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 30, 12, 0, 0).unwrap()
}

fn after(seconds: i64) -> DateTime<Utc> {
    now() + Duration::seconds(seconds)
}

fn day(offset: i64) -> NaiveDate {
    now().date_naive() + Duration::days(offset)
}

fn phone() -> (tempfile::TempDir, Connection, Profile) {
    let root = tempfile::tempdir().unwrap();
    let paths = AppPaths::from_sandbox_root(root.path());
    paths.ensure_dirs().unwrap();
    let (conn, profile) = open(&paths, now()).unwrap();
    (root, conn, profile)
}

fn task(conn: &mut Connection, title: &str, day: Option<NaiveDate>) -> String {
    let new = NewTask {
        title: title.to_string(),
        notes_md: String::new(),
        priority: TaskPriority::Medium,
        day,
    };
    TasksService::create(conn, &new, now()).unwrap().id
}

fn finish(conn: &mut Connection, id: &str) {
    let done = TaskChange {
        status: Some(TaskStatus::Done),
        ..TaskChange::default()
    };
    TasksService::update(conn, id, &done, now()).unwrap();
}

fn titles(tasks: &[estudy_domain::Task]) -> Vec<&str> {
    tasks.iter().map(|task| task.title.as_str()).collect()
}

#[test]
fn today_separates_what_is_late_from_what_is_for_today() {
    let (_root, mut conn, _) = phone();
    task(&mut conn, "Atrasada", Some(day(-2)));
    let old = task(&mut conn, "Feita ontem", Some(day(-1)));
    finish(&mut conn, &old);
    let done = task(&mut conn, "Feita hoje", Some(day(0)));
    finish(&mut conn, &done);
    task(&mut conn, "Lista 3", Some(day(0)));
    task(&mut conn, "Amanhã", Some(day(1)));
    task(&mut conn, "Sem dia", None);

    let today = TodayService::load(&conn, day(0)).unwrap();

    assert_eq!(titles(&today.late), ["Atrasada"]);
    assert_eq!(titles(&today.tasks), ["Lista 3", "Feita hoje"]);
}

#[test]
fn today_shows_appointments_without_repeating_the_tasks() {
    let (_root, mut conn, _) = phone();
    task(&mut conn, "Lista 3", Some(day(0)));
    let class = NewEvent {
        title: "Aula de Cálculo".to_string(),
        description: String::new(),
        day: day(0),
        start: NaiveTime::from_hms_opt(14, 0, 0),
        end: None,
    };
    AgendaService::create(&mut conn, &class, now()).unwrap();

    let today = TodayService::load(&conn, day(0)).unwrap();

    let events: Vec<_> = today.events.iter().map(|e| e.title.as_str()).collect();
    assert_eq!(events, ["Aula de Cálculo"]);
    assert_eq!(today.events[0].start_minute, 14 * 60);
}

#[test]
fn the_week_of_a_habit_starts_on_monday() {
    let (_root, mut conn, _) = phone();
    let new = NewHabit {
        title: "Correr".to_string(),
        detail: "no parque".to_string(),
        weekly_goal: 2,
        color_index: 3,
    };
    let id = HabitsService::create(&mut conn, &new, now()).unwrap().id;
    for offset in [-3, -2, 0] {
        HabitsService::mark(&mut conn, &id, (day(offset), true), now()).unwrap();
    }

    let week = HabitsService::week(&conn, day(0)).unwrap();

    assert_eq!(week.len(), 1);
    // Domingo ficou na semana passada; segunda e quarta são desta.
    assert_eq!(
        week[0].days,
        [true, false, true, false, false, false, false]
    );
    assert!(week[0].done_today());
    assert_eq!(week[0].habit.weekly_goal, 2);
}

#[test]
fn a_block_left_running_is_recorded_when_the_app_opens_again() {
    let (root, mut conn, _) = phone();
    FocusTimer::start(&conn, 25, FocusOn::Free, now()).unwrap();
    assert_eq!(FocusService::minutes_on(&conn, day(0)).unwrap(), 0);
    drop(conn);

    let (again, profile) = open(&AppPaths::from_sandbox_root(root.path()), after(3600)).unwrap();
    conn = again;
    let running = FocusTimer::running(&conn).unwrap().unwrap();
    assert_eq!(running.remaining_seconds(after(3600)), 0);
    let done = FocusTimer::finish(&mut conn, &profile.id, after(3600)).unwrap();

    let done = done.unwrap();
    assert_eq!((done.minutes, done.coins), (25, 5));
    assert_eq!(FocusService::minutes_on(&conn, day(0)).unwrap(), 25);
    assert!(FocusTimer::running(&conn).unwrap().is_none());
}

#[test]
fn a_block_that_ended_before_midnight_counts_for_that_day() {
    let (_root, mut conn, profile) = phone();
    let late = now() + Duration::hours(11);
    FocusTimer::start(&conn, 50, FocusOn::Free, late).unwrap();
    FocusTimer::finish(&mut conn, &profile.id, late + Duration::hours(9)).unwrap();
    assert_eq!(FocusService::minutes_on(&conn, day(0)).unwrap(), 50);
}

#[test]
fn paused_time_does_not_count() {
    let (_root, mut conn, profile) = phone();
    FocusTimer::start(&conn, 25, FocusOn::Free, now()).unwrap();
    FocusTimer::pause(&conn, after(600)).unwrap();
    // Pausar de novo não pode apagar o começo da pausa.
    FocusTimer::pause(&conn, after(900)).unwrap();
    let paused = FocusTimer::running(&conn).unwrap().unwrap();
    assert!(paused.is_paused());
    assert_eq!(paused.remaining_seconds(after(1200)), 900);

    FocusTimer::resume(&conn, after(1200)).unwrap();
    let done = FocusTimer::finish(&mut conn, &profile.id, after(1500)).unwrap();

    let done = done.unwrap();
    // Parou antes do fim: os minutos contam, as moedas não.
    assert_eq!((done.minutes, done.coins), (15, 0));
}

#[test]
fn less_than_a_minute_leaves_no_record() {
    let (_root, mut conn, profile) = phone();
    FocusTimer::start(&conn, 25, FocusOn::Free, now()).unwrap();
    assert!(
        FocusTimer::finish(&mut conn, &profile.id, after(59))
            .unwrap()
            .is_none()
    );
    assert!(FocusTimer::running(&conn).unwrap().is_none());
    assert_eq!(FocusService::minutes_on(&conn, day(0)).unwrap(), 0);
}

#[test]
fn the_block_keeps_the_task_it_was_for() {
    let (_root, mut conn, profile) = phone();
    let id = task(&mut conn, "Lista | 3", Some(day(0)));
    FocusTimer::start(&conn, 25, FocusOn::Task(&id), now()).unwrap();
    let running = FocusTimer::running(&conn).unwrap().unwrap();
    assert_eq!(running.title.as_deref(), Some("Lista | 3"));
    FocusTimer::finish(&mut conn, &profile.id, after(1500)).unwrap();
    let saved: String = conn
        .query_row("SELECT task_id FROM study_sessions", [], |row| row.get(0))
        .unwrap();
    assert_eq!(saved, id);
}

#[test]
fn only_real_durations_start_and_a_second_start_is_refused() {
    let (_root, conn, _) = phone();
    assert!(FocusTimer::start(&conn, 0, FocusOn::Free, now()).is_err());
    assert!(FocusTimer::start(&conn, 181, FocusOn::Free, now()).is_err());
    FocusTimer::start(&conn, 25, FocusOn::Free, now()).unwrap();
    assert!(FocusTimer::start(&conn, 50, FocusOn::Free, after(60)).is_err());
}

#[test]
fn the_person_changes_their_name_but_not_to_nothing() {
    let (_root, conn, mut profile) = phone();
    profile.rename(&conn, "  Bia ", now()).unwrap();
    assert_eq!(profile.name, "Bia");
    assert_eq!(Profile::load(&conn, now()).unwrap(), profile);
    for refused in ["   ".to_string(), "a".repeat(41)] {
        assert!(profile.rename(&conn, &refused, now()).is_err());
    }
    assert_eq!(Profile::load(&conn, now()).unwrap().name, "Bia");
}
