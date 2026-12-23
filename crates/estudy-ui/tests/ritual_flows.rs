//! Fechar o dia e revisar a semana, do convite na Início ao que fica gravado.

#![allow(clippy::expect_used)]

use std::sync::Arc;

use chrono::{DateTime, Days, NaiveDate, Utc};
use estudy_domain::{EntityId, FixedClock, TaskStatus};
use estudy_ui::{
    AppMessage, AppRoute, EstudyApp, HomeDashboardData, HomeLoadState, Mood, NextStep,
    ProjectsMessage, RitualMessage, TasksViewMode,
};

fn app(now: &str) -> EstudyApp {
    let now: DateTime<Utc> = now.parse().expect("data de exemplo");
    EstudyApp::new(
        Arc::new(FixedClock::new(now)),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Ana"))),
    )
}

fn send(app: &mut EstudyApp, message: RitualMessage) {
    app.update(AppMessage::Ritual(message));
}

fn planned(app: &EstudyApp, id: EntityId) -> Option<NaiveDate> {
    let mut tasks = app.projects_state.tasks.iter();
    tasks.find(|task| task.id == id)?.planned_day()
}

#[test]
fn closing_the_day_moves_the_leftovers_and_keeps_the_line() {
    let mut app = app("2026-12-23T22:00:00Z");
    let today: NaiveDate = "2026-12-23".parse().expect("hoje");
    let ids: Vec<_> = app
        .projects_state
        .tasks
        .iter()
        .take(2)
        .map(|t| t.id)
        .collect();
    for id in &ids {
        app.update(AppMessage::Projects(ProjectsMessage::PlanDay(
            *id,
            Some(today),
        )));
    }
    let selected = app.second_brain_state.selected_note_id;

    app.update(AppMessage::AnswerInvite(true));
    let tomorrow = today + Days::new(1);
    send(
        &mut app,
        RitualMessage::Decide(ids[0], NextStep::Day(tomorrow)),
    );
    send(&mut app, RitualMessage::Decide(ids[1], NextStep::Done));
    send(&mut app, RitualMessage::SetMood(Mood::Good));
    send(&mut app, RitualMessage::LineChanged("Manhã boa.".into()));
    assert_eq!(planned(&app, ids[0]), Some(today));
    send(&mut app, RitualMessage::ConfirmClose);

    assert_eq!(planned(&app, ids[0]), Some(tomorrow));
    let done = app
        .projects_state
        .tasks
        .iter()
        .find(|task| task.id == ids[1]);
    assert_eq!(done.map(|task| task.status), Some(TaskStatus::Done));
    let notes = app.second_brain_state.notes.iter();
    let page = notes.clone().find(|note| note.day == Some(today));
    assert_eq!(
        page.map(|note| note.body_md.as_str()),
        Some("**Rendeu.** Manhã boa.")
    );
    assert_eq!(app.second_brain_state.selected_note_id, selected);
    // O convite já foi atendido: responder de novo não abre nada.
    app.update(AppMessage::AnswerInvite(true));
    assert!(app.rituals.closing.is_none());
}

#[test]
fn the_sunday_review_picks_what_next_week_starts_with() {
    let mut app = app("2026-12-27T18:00:00Z");
    app.update(AppMessage::AnswerInvite(true));
    assert_eq!(app.route, AppRoute::Projects);
    assert_eq!(app.projects_state.view_mode, TasksViewMode::Review);

    let task = app.projects_state.tasks[0].id;
    send(&mut app, RitualMessage::TogglePriority(task));
    let next: NaiveDate = "2026-12-28".parse().expect("segunda");
    assert_eq!(app.rituals.priorities_for(next), [task]);
    send(&mut app, RitualMessage::FinishReview);
    assert_eq!(app.route, AppRoute::Home);
    let _ = app.view();
}
