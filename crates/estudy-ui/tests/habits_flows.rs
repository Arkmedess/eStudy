//! Fluxos da tela de Hábitos: cadastro em uma linha, correção e ligações com Estudos.

#![allow(clippy::expect_used)]

use chrono::DateTime;
use estudy_domain::{FixedClock, HabitActivity};
use estudy_ui::{AppMessage, EstudyApp, HabitsMessage, HomeDashboardData, HomeLoadState};
use std::sync::Arc;

fn make_app() -> EstudyApp {
    let base = DateTime::from_timestamp(1_760_000_000, 0).expect("timestamp válido");
    let mut app = EstudyApp::new(
        Arc::new(FixedClock::new(base)),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    );
    app.habits_state.habits.clear();
    app
}

fn submit(app: &mut EstudyApp, line: &str) {
    app.update(AppMessage::Habits(HabitsMessage::NewTitleChanged(
        line.to_string(),
    )));
    app.update(AppMessage::Habits(HabitsMessage::CreateHabit));
}

#[test]
fn should_create_a_habit_from_one_line() {
    let mut app = make_app();
    submit(&mut app, "Correr — 5 km 3x");
    let habit = app.habits_state.habits.first().expect("hábito");
    assert_eq!(
        (
            habit.title.as_str(),
            habit.subtitle.as_str(),
            habit.weekly_goal
        ),
        ("Correr", "5 km", 3)
    );
    assert_eq!(app.habits_state.new_title, "");
    assert_eq!(
        app.habits_state.take_dirty().0,
        [app.habits_state.habits[0].id]
    );
}

#[test]
fn should_edit_a_habit_in_the_same_field_keeping_its_history() {
    let mut app = make_app();
    submit(&mut app, "Corer 3x");
    let id = app.habits_state.habits[0].id;
    let date = app.habits_state.week_start;
    app.update(AppMessage::Habits(HabitsMessage::ToggleHabitDate {
        habit_id: id,
        date,
    }));

    app.update(AppMessage::Habits(HabitsMessage::EditHabit(Some(id))));
    assert_eq!(app.habits_state.new_title, "Corer 3x");
    submit(&mut app, "Correr 4x");

    assert_eq!(app.habits_state.habits.len(), 1);
    let habit = &app.habits_state.habits[0];
    assert_eq!((habit.title.as_str(), habit.weekly_goal), ("Correr", 4));
    assert!(habit.is_done_on(date));
    assert_eq!(app.habits_state.editing, None);
}

#[test]
fn should_mark_only_the_habits_that_follow_an_activity() {
    let mut app = make_app();
    submit(&mut app, "Estudar");
    submit(&mut app, "Academia");
    let date = app.habits_state.week_start;

    let marked = app.habits_state.mark(HabitActivity::Study("Cálculo"), date);
    let again = app.habits_state.mark(HabitActivity::Study("Cálculo"), date);

    assert_eq!(marked, ["Estudar"]);
    assert_eq!(again, Vec::<String>::new());
    assert!(!app.habits_state.habits[1].is_done_on(date));
}

#[test]
fn should_mark_the_study_habit_when_a_study_session_is_saved() {
    use estudy_ui::StudiesMessage;

    let mut app = make_app();
    submit(&mut app, "Estudar");
    let subject = app.studies_state.subjects[0].name.clone();
    let today = DateTime::from_timestamp(1_760_000_000, 0)
        .expect("timestamp válido")
        .date_naive();

    app.update(AppMessage::Studies(StudiesMessage::QuickEntryChanged(
        format!("40min {subject}"),
    )));
    app.update(AppMessage::Studies(StudiesMessage::SubmitQuickEntry));

    assert!(app.habits_state.habits[0].is_done_on(today));
}

#[test]
fn a_notice_leaves_on_its_own_but_never_takes_a_newer_one_along() {
    let mut app = make_app();
    submit(&mut app, "Correr 3x");
    let id = app.habits_state.habits[0].id;
    app.update(AppMessage::Habits(HabitsMessage::RemoveHabit(id)));
    let said = app.status_banner.clone().expect("aviso da exclusão");

    app.update(AppMessage::NoticeOver("outro aviso".to_string()));
    assert_eq!(app.status_banner.as_ref(), Some(&said));

    app.update(AppMessage::NoticeOver(said));
    assert_eq!(app.status_banner, None);
    app.update(AppMessage::UndoLastAction);
    assert_eq!(app.habits_state.habits.len(), 0);
}
