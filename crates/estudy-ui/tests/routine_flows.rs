//! Rotina: o que muda na grade aparece na Agenda e volta com `Desfazer`.

#![allow(clippy::expect_used)]

use std::sync::Arc;

use estudy_domain::{FixedClock, routine_blocks};
use estudy_ui::{
    AppMessage, EstudyApp, HomeDashboardData, HomeLoadState, ProjectsMessage, RoutineMessage,
    TasksViewMode,
};

fn send(app: &mut EstudyApp, message: RoutineMessage) {
    app.update(AppMessage::Projects(ProjectsMessage::Routine(message)));
}

#[test]
fn a_block_changes_in_place_and_deleting_it_can_be_undone() {
    let now = "2026-12-22T15:00:00Z".parse().expect("data de exemplo");
    let mut app = EstudyApp::new(
        Arc::new(FixedClock::new(now)),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Ana"))),
    );
    let before = app.calendar_state.events.len();
    send(&mut app, RoutineMessage::Open(None));
    assert_eq!(app.projects_state.view_mode, TasksViewMode::Routine);

    send(
        &mut app,
        RoutineMessage::Draw {
            day: 1,
            start: 480,
            end: 600,
        },
    );
    send(&mut app, RoutineMessage::ToggleDay(3));
    send(&mut app, RoutineMessage::End("11:00".into()));
    let blocks = routine_blocks(&app.calendar_state.events);
    assert_eq!(app.calendar_state.events.len(), before + 2);
    assert!(blocks.iter().any(|block| block.end == 660));

    send(&mut app, RoutineMessage::Delete);
    assert_eq!(app.calendar_state.events.len(), before);
    app.update(AppMessage::UndoLastAction);
    assert_eq!(app.calendar_state.events.len(), before + 2);
}
