//! Um bloco de foco credita a matéria e a tarefa de onde partiu, sem redigitar nada.

#![allow(clippy::expect_used)]

use std::sync::Arc;

use chrono::DateTime;
use estudy_domain::FixedClock;
use estudy_domain::PomodoroPreset;
use estudy_ui::features::focus::FocusMessage;
use estudy_ui::features::projects::ProjectsMessage;
use estudy_ui::features::studies::StudiesMessage;
use estudy_ui::{AppMessage, EstudyApp, HomeDashboardData, HomeLoadState};

fn app() -> EstudyApp {
    let base = DateTime::from_timestamp(1_798_000_000, 0).expect("timestamp válido");
    EstudyApp::new(
        Arc::new(FixedClock::new(base)),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Ana"))),
    )
}

fn finish_block(app: &mut EstudyApp) {
    app.update(AppMessage::Focus(FocusMessage::TickSeconds(25 * 60)));
    app.update(AppMessage::Focus(FocusMessage::SavePostSession));
}

#[test]
fn studying_a_subject_adds_the_block_to_its_cycle_once() {
    let mut app = app();
    let subject = app.studies_state.subjects[1].clone();
    let sessions_before = app.studies_state.sessions.len();

    app.update(AppMessage::Studies(StudiesMessage::StartSubjectFocus(
        subject.id,
    )));
    app.update(AppMessage::Studies(StudiesMessage::ConfirmSubjectFocus(
        PomodoroPreset::Classic25_5,
    )));
    finish_block(&mut app);

    let after = &app.studies_state.subjects[1];
    assert_eq!(after.completed_minutes, subject.completed_minutes + 25);
    assert_eq!(app.studies_state.sessions.len(), sessions_before + 1);
    // A linha do banco é a do foco, já com a matéria: os Estudos não gravam uma segunda.
    let drafts = app.focus_state.take_pending_sessions();
    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0].subject_id, Some(subject.id));
    assert_eq!(app.studies_state.take_dirty().pending_sessions.len(), 0);
}

#[test]
fn focusing_on_a_task_counts_a_pomodoro_and_credits_no_subject() {
    let mut app = app();
    let task = app.projects_state.tasks[0].clone();

    app.update(AppMessage::Projects(ProjectsMessage::StartFocusForTask(
        task.id,
    )));
    app.update(AppMessage::Projects(ProjectsMessage::ConfirmFocus(
        PomodoroPreset::Classic25_5,
    )));
    finish_block(&mut app);

    assert_eq!(
        app.projects_state.tasks[0].completed_pomos,
        task.completed_pomos + 1
    );
    assert_eq!(app.focus_state.take_pending_sessions()[0].subject_id, None);
}
