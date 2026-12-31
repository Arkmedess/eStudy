//! A API que o Dart usa, chamada direto de Rust.
#![allow(clippy::unwrap_used)]

use estudy_bridge::api::{Core, FailureKind};

/// 30/12/2026, quarta-feira, 12:00 no relógio da pessoa.
const NOW: i64 = 1_798_632_000;

fn core() -> (tempfile::TempDir, Core) {
    let root = tempfile::tempdir().unwrap();
    let core = Core::open(root.path().display().to_string(), NOW).unwrap();
    (root, core)
}

#[test]
fn a_task_goes_from_created_to_done_and_back() {
    let (_root, core) = core();
    core.add_task("Lista 3".to_string(), Some(0), NOW).unwrap();
    core.add_task("Ler artigo".to_string(), None, NOW).unwrap();
    core.add_task("Prova".to_string(), Some(2), NOW).unwrap();

    let days: Vec<_> = core.open_tasks(NOW).unwrap();
    let days: Vec<_> = days
        .iter()
        .map(|t| (t.title.as_str(), t.days_from_today))
        .collect();
    assert_eq!(days.len(), 3);
    assert!(days.contains(&("Lista 3", Some(0))));
    assert!(days.contains(&("Ler artigo", None)));
    assert!(days.contains(&("Prova", Some(2))));

    let today = core.today(NOW).unwrap().tasks;
    assert_eq!(today.len(), 1);
    let id = today[0].id.clone();
    core.set_task_done(id.clone(), true, NOW).unwrap();
    assert_eq!(core.open_tasks(NOW).unwrap().len(), 2);
    assert!(core.today(NOW).unwrap().tasks[0].done);
    core.set_task_done(id, false, NOW).unwrap();
    assert_eq!(core.open_tasks(NOW).unwrap().len(), 3);
}

#[test]
fn a_habit_is_marked_and_unmarked_today() {
    let (_root, core) = core();
    core.add_habit("Correr".to_string(), 3, 1, NOW).unwrap();
    let id = core.habits(NOW).unwrap()[0].id.clone();
    core.mark_habit(id.clone(), true, NOW).unwrap();
    let habit = core.today(NOW).unwrap().habits[0].clone();
    assert!(habit.done_today);
    assert_eq!((habit.today_index, habit.days[2]), (2, true));
    core.mark_habit(id, false, NOW).unwrap();
    assert!(!core.habits(NOW).unwrap()[0].done_today);
}

#[test]
fn a_block_runs_pauses_and_is_recorded() {
    let (root, core) = core();
    assert_eq!(core.focus(NOW).unwrap(), None);
    core.start_focus(25, None, NOW).unwrap();
    core.pause_focus(NOW + 60).unwrap();
    core.resume_focus(NOW + 120).unwrap();
    drop(core);

    let core = Core::open(root.path().display().to_string(), NOW + 180).unwrap();
    let running = core.focus(NOW + 180).unwrap().unwrap();
    assert_eq!(
        (running.remaining_seconds, running.paused),
        (23 * 60, false)
    );
    let done = core.finish_focus(NOW + 3600).unwrap().unwrap();
    assert_eq!((done.minutes, done.coins), (25, 5));
    assert_eq!(core.today(NOW).unwrap().focus_minutes, 25);
}

#[test]
fn refused_requests_say_why() {
    let (_root, core) = core();
    let empty = core.add_task("  ".to_string(), None, NOW).unwrap_err();
    assert_eq!(empty.kind, FailureKind::Invalid);
    assert!(empty.message.contains("vazio"));
    let gone = "0190a3c0-0000-7000-8000-000000000000".to_string();
    let missing = core.set_task_done(gone, true, NOW).unwrap_err();
    assert_eq!(missing.kind, FailureKind::NotFound);
    assert_eq!(core.today(i64::MAX).unwrap_err().kind, FailureKind::Invalid);
}

#[test]
fn a_folder_that_cannot_be_used_is_reported() {
    let file = tempfile::NamedTempFile::new().unwrap();
    let refused = Core::open(file.path().display().to_string(), NOW).err();
    assert_eq!(refused.unwrap().kind, FailureKind::Storage);
}
