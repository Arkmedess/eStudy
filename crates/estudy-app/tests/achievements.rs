//! Conquistas lidas do banco, para quem não tem as telas do computador.
#![allow(clippy::unwrap_used)]

use chrono::{DateTime, Days, TimeZone, Utc};
use estudy_app::{
    AchievementsService, AppError, AppPaths, Connection, FocusService, HabitsService, NewHabit,
    NewTask, Profile, TasksService, open,
};
use estudy_domain::{
    AchievementLog, EntityId, FocusModality, FocusSessionDraft, Headwear, Medal, Prize, Species,
    TaskPriority, TaskStatus,
};
use estudy_storage::{SqlitePreferencesRepository, SqliteProjectRepository};

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 28, 12, 0, 0).unwrap()
}

fn phone() -> (tempfile::TempDir, Connection, Profile) {
    let root = tempfile::tempdir().unwrap();
    let paths = AppPaths::from_sandbox_root(root.path());
    paths.ensure_dirs().unwrap();
    let (conn, profile) = open(&paths, now()).unwrap();
    (root, conn, profile)
}

fn block(conn: &mut Connection, profile: &EntityId, ended_at: DateTime<Utc>) {
    let draft = FocusSessionDraft {
        id: EntityId::new_v7(),
        modality: FocusModality::Theory,
        duration_minutes: 30,
        questions_total: 0,
        questions_right: 0,
        note_capture: None,
        task_id: None,
        subject_id: None,
        started_at: ended_at - chrono::Duration::milliseconds(30 * 60 * 1000 - 1),
        ended_at,
        title: None,
        interrupted: false,
        species: Species::Daisy,
    };
    FocusService::record(conn, profile, draft).unwrap();
}

/// Tarefa de hoje já concluída, com o prazo pedido.
fn finished_task(conn: &mut Connection, title: &str, deadline_in: Option<u64>) -> EntityId {
    let new = NewTask {
        title: title.to_string(),
        notes_md: String::new(),
        priority: TaskPriority::Medium,
        day: Some(now().date_naive()),
    };
    let saved = TasksService::create(conn, &new, now()).unwrap();
    let mut tasks = TasksService::list(conn).unwrap();
    let task = tasks
        .iter_mut()
        .find(|t| t.id.to_string() == saved.id)
        .unwrap();
    task.status = TaskStatus::Done;
    task.set_deadline(deadline_in.map(|days| now().date_naive() + Days::new(days)));
    SqliteProjectRepository::save_task(conn, task, None).unwrap();
    task.id
}

fn stored(conn: &Connection) -> String {
    let text = SqlitePreferencesRepository::get(conn, "achievements").unwrap();
    text.unwrap_or_default()
}

#[test]
fn a_medal_is_given_once_and_kept() {
    let (_root, mut conn, profile) = phone();
    block(&mut conn, &profile.id, now());

    let (first, new) = AchievementsService::review(&conn, now()).unwrap();
    let (again, none) = AchievementsService::review(&conn, now()).unwrap();

    assert_eq!(new, [Medal::FirstBlock]);
    assert_eq!(none, []);
    assert!(first.has(Medal::FirstBlock) && again.has(Medal::FirstBlock));
    assert_eq!(
        (first.done(Medal::TenBlocks), first.done(Medal::FirstBlock)),
        (1, 1)
    );
    let log = AchievementLog::from_text(&stored(&conn));
    assert_eq!(
        log.earned.get(&Medal::FirstBlock),
        Some(&now().date_naive())
    );
    assert_eq!(AchievementsService::log(&conn).unwrap(), log);
}

#[test]
fn a_dropping_count_does_not_take_the_medal_back() {
    let (_root, mut conn, _) = phone();
    let task = finished_task(&mut conn, "Lista", None);
    AchievementsService::note_task_done(&conn, task, now()).unwrap();
    AchievementsService::review(&conn, now()).unwrap();

    TasksService::delete(&mut conn, &task.to_string(), now()).unwrap();
    let (after, _) = AchievementsService::review(&conn, now()).unwrap();

    assert!(after.has(Medal::RoundDay));
    assert_eq!(after.done(Medal::RoundDay), 1);
}

#[test]
fn focus_blocks_and_habits_keep_the_streak() {
    let (_root, mut conn, profile) = phone();
    block(&mut conn, &profile.id, now() - chrono::Duration::days(1));
    let habit = NewHabit {
        title: "Ler".to_string(),
        detail: String::new(),
        weekly_goal: 7,
        color_index: 0,
    };
    let habit = HabitsService::create(&mut conn, &habit, now()).unwrap().id;
    let today = now().date_naive();
    HabitsService::mark(&mut conn, &habit, (today, true), now()).unwrap();

    let (seen, _) = AchievementsService::review(&conn, now()).unwrap();

    assert_eq!(seen.active.len(), 2);
    assert_eq!(seen.streak.current, 2);
    assert_eq!(seen.done(Medal::OneWeek), 2);
}

#[test]
fn a_task_done_before_its_deadline_counts_and_an_answer_marks_the_day() {
    let (_root, mut conn, _) = phone();
    let early = finished_task(&mut conn, "Antes", Some(3));
    let on_time = finished_task(&mut conn, "No dia", Some(0));
    AchievementsService::note_task_done(&conn, early, now()).unwrap();
    AchievementsService::note_task_done(&conn, on_time, now()).unwrap();
    AchievementsService::note_answer(&conn, now() + chrono::Duration::days(1)).unwrap();

    let (seen, _) = AchievementsService::review(&conn, now()).unwrap();

    assert_eq!(seen.done(Medal::NoRush), 1);
    assert_eq!(seen.log.days.len(), 2);
}

#[test]
fn a_day_with_everything_done_is_round_but_an_open_task_is_not() {
    let (_root, mut conn, _) = phone();
    let done = finished_task(&mut conn, "Feita", None);
    let other = NewTask {
        title: "Aberta".to_string(),
        notes_md: String::new(),
        priority: TaskPriority::Low,
        day: Some(now().date_naive()),
    };
    let other = TasksService::create(&mut conn, &other, now()).unwrap().id;

    AchievementsService::note_task_done(&conn, done, now()).unwrap();
    assert!(!AchievementsService::log(&conn).unwrap().round_day);

    TasksService::delete(&mut conn, &other, now()).unwrap();
    AchievementsService::note_task_done(&conn, done, now()).unwrap();
    let (_, new) = AchievementsService::review(&conn, now()).unwrap();
    assert_eq!(new, [Medal::RoundDay]);
}

#[test]
fn only_an_earned_prize_can_be_used() {
    let (_root, conn, _) = phone();
    let flower = Prize::Pet(Headwear::Flower);

    let refused = AchievementsService::toggle(&conn, flower, now());
    assert!(matches!(refused, Err(AppError::Invalid(_))));
    assert_eq!(stored(&conn), "");

    let mut log = AchievementLog::default();
    log.earned.insert(Medal::TenBlocks, now().date_naive());
    SqlitePreferencesRepository::set(&conn, "achievements", &log.to_text(), now()).unwrap();
    AchievementsService::toggle(&conn, flower, now()).unwrap();
    assert!(AchievementsService::log(&conn).unwrap().uses(flower));
    AchievementsService::toggle(&conn, flower, now()).unwrap();
    assert!(!AchievementsService::log(&conn).unwrap().uses(flower));
}

#[test]
fn reviewing_without_news_writes_nothing() {
    let (_root, mut conn, profile) = phone();
    AchievementsService::review(&conn, now()).unwrap();
    assert_eq!(stored(&conn), "");

    block(&mut conn, &profile.id, now());
    AchievementsService::review(&conn, now()).unwrap();
    let before = conn.total_changes();
    AchievementsService::review(&conn, now()).unwrap();
    assert_eq!(conn.total_changes(), before);
}
