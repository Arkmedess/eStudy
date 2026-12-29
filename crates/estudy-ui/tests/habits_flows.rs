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

fn send(app: &mut EstudyApp, message: HabitsMessage) {
    app.update(AppMessage::Habits(message));
}

#[test]
fn the_sheet_changes_the_open_habit_and_keeps_its_history() {
    let mut app = make_app();
    submit(&mut app, "Meditar");
    submit(&mut app, "Corer 3x");
    let id = app.habits_state.habits[1].id;
    let date = app.habits_state.week_start;
    send(
        &mut app,
        HabitsMessage::ToggleHabitDate { habit_id: id, date },
    );
    // Um hábito novo já nasce aberto na ficha.
    assert_eq!(app.habits_state.open_habit().map(|h| h.id), Some(id));

    send(&mut app, HabitsMessage::Rename("Correr".to_string()));
    send(&mut app, HabitsMessage::Describe("5 km".to_string()));
    send(&mut app, HabitsMessage::StepGoal(1));
    send(&mut app, HabitsMessage::NewColorSelected(5));

    let habit = &app.habits_state.habits[1];
    assert_eq!(
        (habit.title.as_str(), habit.subtitle.as_str()),
        ("Correr", "5 km")
    );
    assert_eq!((habit.weekly_goal, habit.color_index), (4, 5));
    assert!(habit.is_done_on(date));
    assert_eq!(app.habits_state.habits[0].title, "Meditar");
}

#[test]
fn an_empty_name_is_never_saved_and_the_goal_stays_within_a_week() {
    let mut app = make_app();
    submit(&mut app, "Correr");
    send(&mut app, HabitsMessage::Rename(String::new()));
    assert_eq!(app.habits_state.habits[0].title, "Correr");
    send(&mut app, HabitsMessage::StepGoal(1));
    assert_eq!(app.habits_state.habits[0].weekly_goal, 7);
    for _ in 0..9 {
        send(&mut app, HabitsMessage::StepGoal(-1));
    }
    assert_eq!(app.habits_state.habits[0].weekly_goal, 1);
}

#[test]
fn a_deleted_habit_comes_back_to_its_place() {
    let mut app = make_app();
    for line in ["Ler", "Correr", "Meditar"] {
        submit(&mut app, line);
    }
    let id = app.habits_state.habits[1].id;
    send(&mut app, HabitsMessage::RemoveHabit(id));
    assert_eq!(app.habits_state.habits.len(), 2);
    app.update(AppMessage::UndoLastAction);
    assert_eq!(app.habits_state.habits[1].id, id);
    assert_eq!(app.habits_state.take_dirty().1, []);
}

#[test]
fn an_idea_becomes_a_habit_in_one_click() {
    let mut app = make_app();
    send(&mut app, HabitsMessage::AddIdea(0));
    let habit = &app.habits_state.habits[0];
    assert_eq!((habit.title.as_str(), habit.weekly_goal), ("Ler", 7));
    assert!(habit.follows(HabitActivity::Reading));
}

#[test]
fn the_open_day_follows_the_month_on_screen() {
    let mut app = make_app();
    let day = chrono::NaiveDate::from_ymd_opt(2025, 3, 31).expect("data");
    app.habits_state.view_year = 2025;
    app.habits_state.view_month = 3;
    send(&mut app, HabitsMessage::OpenDay(day));
    send(&mut app, HabitsMessage::ShiftMonth(-1));
    assert_eq!(app.habits_state.day.to_string(), "2025-02-28");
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
