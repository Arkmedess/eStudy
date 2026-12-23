//! O caminho do bloco de foco até o canteiro.

#![allow(clippy::expect_used)]

use std::sync::Arc;

use chrono::{TimeZone, Utc};
use estudy_domain::{EntityId, FixedClock, FocusPhase, Species};
use estudy_ui::features::focus::FocusMessage;
use estudy_ui::{
    AppMessage, AppRoute, EstudyApp, GardenMessage, GardenTab, HomeDashboardData, HomeLoadState,
};
use estudy_ui_kit::GardenSpan;

fn app() -> EstudyApp {
    let now = Utc
        .with_ymd_and_hms(2026, 12, 23, 9, 0, 0)
        .single()
        .expect("horário válido");
    EstudyApp::new(
        Arc::new(FixedClock::new(now)),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Ana"))),
    )
}

fn plant(app: &mut EstudyApp, title: &str) {
    app.update(AppMessage::Garden(GardenMessage::DraftChanged(
        title.to_string(),
    )));
    app.update(AppMessage::Garden(GardenMessage::Plant));
}

fn tick(app: &mut EstudyApp, minutes: u32) {
    app.update(AppMessage::Focus(FocusMessage::TickSeconds(minutes * 60)));
}

#[test]
fn a_finished_block_is_planted_with_the_chosen_seed() {
    let mut app = app();
    app.update(AppMessage::Garden(GardenMessage::ChooseSeed(
        Species::Echeveria,
    )));
    plant(&mut app, "Lista 3");
    tick(&mut app, 25);

    let blocks = &app.garden_state.blocks;
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].title.as_deref(), Some("Lista 3"));
    assert_eq!(blocks[0].species, Species::Echeveria);
    assert_eq!(blocks[0].minutes, 25);
    assert_eq!(app.garden_state.nursery().len(), 0);
}

#[test]
fn details_told_after_the_block_reach_its_plant() {
    let mut app = app();
    plant(&mut app, "Lista 3");
    tick(&mut app, 25);
    for message in [
        FocusMessage::CaptureNoteChanged("Rever o sinal".to_string()),
        FocusMessage::QuestionsTotalChanged("8".to_string()),
        FocusMessage::QuestionsRightChanged("6".to_string()),
        FocusMessage::SavePostSession,
    ] {
        app.update(AppMessage::Focus(message));
    }

    let block = &app.garden_state.blocks[0];
    assert_eq!(block.questions, (8, 6));
    assert_eq!(block.note.as_deref(), Some("Rever o sinal"));
}

#[test]
fn an_interrupted_block_waits_in_the_nursery_until_the_next_one_ends() {
    let mut app = app();
    plant(&mut app, "Lista 3");
    tick(&mut app, 12);
    app.update(AppMessage::Focus(FocusMessage::Reset));
    assert_eq!(app.garden_state.nursery().len(), 1);
    assert_eq!(app.garden_state.blocks[0].minutes, 12);
}

#[test]
fn a_title_of_an_open_task_focuses_on_the_task() {
    let mut app = app();
    let task = app.projects_state.tasks[0].clone();
    plant(&mut app, &task.title.to_uppercase());
    assert_eq!(app.focus_state.active_task_id, Some(task.id));
}

#[test]
fn a_running_block_is_never_replaced_from_the_garden() {
    let mut app = app();
    plant(&mut app, "Primeiro");
    tick(&mut app, 10);
    plant(&mut app, "Segundo");

    assert_eq!(app.focus_state.timer.phase, FocusPhase::Focusing);
    assert_eq!(
        app.focus_state.active_target_title.as_deref(),
        Some("Primeiro")
    );
    assert_eq!(app.route, AppRoute::Focus);
    assert_eq!(app.garden_state.blocks.len(), 0);
}

#[test]
fn focusing_again_keeps_the_subject_of_the_block() {
    let mut app = app();
    let subject = app.studies_state.subjects[0].id;
    plant(&mut app, "Lista 3");
    app.focus_state.active_subject_id = Some(subject);
    tick(&mut app, 25);
    app.update(AppMessage::Focus(FocusMessage::SavePostSession));
    let id = app.garden_state.blocks[0].id;

    app.update(AppMessage::Garden(GardenMessage::FocusAgain(id)));

    assert_eq!(app.focus_state.active_subject_id, Some(subject));
    assert_eq!(app.focus_state.timer.phase, FocusPhase::Focusing);
}

#[test]
fn a_block_that_no_longer_exists_is_ignored() {
    let mut app = app();
    app.update(AppMessage::Garden(GardenMessage::FocusAgain(
        EntityId::new_v7(),
    )));
    assert_eq!(app.focus_state.timer.phase, FocusPhase::Idle);
}

#[test]
fn every_tab_and_period_builds_with_and_without_blocks() {
    let mut app = app();
    for blocks in 0..2 {
        if blocks == 1 {
            plant(&mut app, "Lista 3");
            tick(&mut app, 25);
            app.update(AppMessage::Focus(FocusMessage::SavePostSession));
        }
        app.update(AppMessage::Navigate(AppRoute::GardenAndPets));
        for size in [(950.0, 960.0), (1366.0, 768.0), (1920.0, 1080.0)] {
            app.update(AppMessage::WindowResized(size.0, size.1));
            for span in [
                GardenSpan::Day,
                GardenSpan::Week,
                GardenSpan::Month,
                GardenSpan::Year,
            ] {
                app.update(AppMessage::Garden(GardenMessage::SetSpan(span)));
                let _ = app.view();
            }
            for tab in [GardenTab::Herbarium, GardenTab::Rhythm, GardenTab::Garden] {
                app.update(AppMessage::Garden(GardenMessage::SetTab(tab)));
                let _ = app.view();
            }
        }
    }
}
