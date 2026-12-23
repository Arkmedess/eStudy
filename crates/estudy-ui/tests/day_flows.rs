//! Página do dia: escrita livre e o que o aplicativo registrou.

#![allow(clippy::expect_used)]

use std::sync::Arc;

use chrono::{DateTime, Duration, NaiveDate};
use estudy_domain::{ClockPort, FixedClock, TaskStatus};
use estudy_ui::features::days::DaysMessage;
use estudy_ui::features::projects::ProjectsMessage;
use estudy_ui::features::second_brain::SecondBrainMessage;
use estudy_ui::features::studies::{StudiesMessage, StudiesTab, TopicMessage};
use estudy_ui::{AppMessage, AppRoute, EstudyApp, HomeDashboardData, HomeLoadState};

fn clock() -> FixedClock {
    FixedClock::new(DateTime::from_timestamp(1_798_000_000, 0).expect("timestamp"))
}

fn today() -> NaiveDate {
    clock().now().date_naive()
}

fn app() -> EstudyApp {
    let mut app = EstudyApp::new(
        Arc::new(clock()),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Ana"))),
    );
    app.update(AppMessage::Navigate(AppRoute::Studies));
    tab(&mut app, StudiesTab::Days);
    app
}

fn tab(app: &mut EstudyApp, tab: StudiesTab) {
    app.update(AppMessage::Studies(StudiesMessage::SetTab(tab)));
}

fn write(app: &mut EstudyApp, text: &str) {
    app.update(AppMessage::SecondBrain(SecondBrainMessage::BodyChanged(
        text.to_string(),
    )));
}

fn open(app: &mut EstudyApp, day: NaiveDate) {
    app.update(AppMessage::Days(DaysMessage::Open(day)));
}

fn open_body(app: &EstudyApp) -> Option<(NaiveDate, String)> {
    let note = app.second_brain_state.selected_note()?;
    Some((note.day?, note.body_md.clone()))
}

fn days_kept(app: &EstudyApp) -> usize {
    let notes = app.second_brain_state.notes.iter();
    notes.filter(|note| note.day.is_some()).count()
}

#[test]
fn each_day_keeps_its_own_text() {
    let mut app = app();
    let yesterday = today() - Duration::days(1);
    write(&mut app, "Dia bom.");
    open(&mut app, yesterday);
    assert_eq!(open_body(&app), Some((yesterday, String::new())));
    write(&mut app, "Ontem.");
    open(&mut app, today());
    assert_eq!(open_body(&app), Some((today(), "Dia bom.".to_string())));
    assert_eq!(days_kept(&app), 2);
}

#[test]
fn looking_at_a_day_leaves_nothing_behind() {
    let mut app = app();
    let _ = app.second_brain_state.take_dirty();
    open(&mut app, today() - Duration::days(9));
    assert_eq!(app.second_brain_state.take_dirty().0, []);
    tab(&mut app, StudiesTab::CycleAndReviews);
    assert_eq!(days_kept(&app), 0);
    let _ = app.view();
}

#[test]
fn a_day_is_never_a_loose_note() {
    let mut app = app();
    write(&mut app, "Dia bom.");
    app.update(AppMessage::Studies(StudiesMessage::Topic(
        TopicMessage::OpenInbox,
    )));
    tab(&mut app, StudiesTab::CycleAndReviews);
    let open = app.second_brain_state.selected_note().expect("nota");
    assert_eq!(open.day, None);
    assert_eq!(days_kept(&app), 1);
}

#[test]
fn a_note_can_link_to_a_day() {
    let mut app = app();
    write(&mut app, "Dia bom.");
    let title = app
        .second_brain_state
        .selected_note()
        .expect("dia")
        .title
        .clone();
    app.update(AppMessage::Navigate(AppRoute::Home));
    app.update(AppMessage::SecondBrain(SecondBrainMessage::OpenLink(title)));
    assert_eq!(app.studies_state.active_tab, StudiesTab::Days);
    assert_eq!(open_body(&app), Some((today(), "Dia bom.".to_string())));
}

#[test]
fn the_day_lists_what_was_done_in_it() {
    let mut app = app();
    let task = &mut app.projects_state.tasks[0];
    task.title = "Kanban 4 colunas".to_string();
    task.status = TaskStatus::Todo;
    let id = task.id;
    app.update(AppMessage::Projects(ProjectsMessage::ToggleTaskDone(id)));
    let texts = |app: &EstudyApp, day| -> Vec<String> {
        app.day_facts(day)
            .into_iter()
            .map(|fact| fact.text)
            .collect()
    };
    let done = "Terminou “Kanban 4 colunas”".to_string();
    assert!(texts(&app, today()).contains(&done));
    assert!(!texts(&app, today() - Duration::days(1)).contains(&done));
}
