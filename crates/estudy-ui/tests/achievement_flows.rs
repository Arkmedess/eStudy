//! Medalhas, sequência de dias e itens, do que a pessoa faz ao que ela ganha.

#![allow(clippy::expect_used)]

use std::sync::Arc;

use chrono::{DateTime, Days, NaiveDate, Utc};
use estudy_domain::{EntityId, FixedClock, Headwear, Medal, Ornament, Prize, TaskStatus};
use estudy_ui::features::focus::FocusMessage;
use estudy_ui::{
    AchievementsMessage, AchievementsTab, AppMessage, AppRoute, EstudyApp, GardenMessage,
    HomeDashboardData, HomeLoadState, PetMessage, ProjectsMessage, RitualMessage, SettingsMessage,
};
use estudy_ui_kit::PetPlace;

/// App sem hábitos, estudos nem leituras: só o que o teste fizer conta.
fn app() -> EstudyApp {
    let now: DateTime<Utc> = "2026-12-23T08:00:00Z".parse().expect("horário válido");
    let mut app = EstudyApp::new(
        Arc::new(FixedClock::new(now)),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Ana"))),
    );
    app.habits_state.habits.clear();
    app.studies_state.sessions.clear();
    app.studies_state.reviews.clear();
    app.studies_state.flashcards.clear();
    app.bookshelf_state.logs.clear();
    app.bookshelf_state
        .load_from_parts(Vec::new(), Vec::new(), 12, 2026);
    app.start_achievements();
    app.cheer = None;
    app
}

fn today() -> NaiveDate {
    "2026-12-23".parse().expect("hoje")
}

fn finish_block(app: &mut EstudyApp) {
    app.update(AppMessage::Garden(GardenMessage::DraftChanged(
        "Lista 3".to_string(),
    )));
    app.update(AppMessage::Garden(GardenMessage::Plant));
    app.update(AppMessage::Focus(FocusMessage::TickSeconds(25 * 60)));
}

fn toggle(app: &mut EstudyApp, id: EntityId) {
    app.update(AppMessage::Projects(ProjectsMessage::ToggleTaskDone(id)));
}

fn open_tasks(app: &EstudyApp) -> Vec<EntityId> {
    let tasks = app.projects_state.tasks.iter();
    let open = tasks.filter(|task| task.status != TaskStatus::Done);
    open.map(|task| task.id).collect()
}

#[test]
fn the_first_block_earns_its_medal_once_and_the_pet_tells() {
    let mut app = app();
    finish_block(&mut app);
    assert_eq!(
        app.achievements.log.earned.get(&Medal::FirstBlock),
        Some(&today())
    );
    assert_eq!(app.cheer.as_deref(), Some("Medalha: Primeiro bloco"));
    assert_eq!(app.achievements.streak.current, 1);

    app.update(AppMessage::CheerOver);
    app.update(AppMessage::Navigate(AppRoute::Achievements));
    assert_eq!(app.cheer, None);
    assert_eq!(app.achievements.done(Medal::BeforeSunrise), 1);
}

#[test]
fn without_the_pet_the_notice_tells_about_the_medal() {
    let mut app = app();
    app.update(AppMessage::Settings(SettingsMessage::Pet(
        PetMessage::SetPlace(PetPlace::Cheer, false),
    )));
    finish_block(&mut app);
    assert_eq!(
        app.status_banner.as_deref(),
        Some("Medalha: Primeiro bloco")
    );
}

#[test]
fn nothing_is_earned_with_sample_data() {
    let mut app = app();
    assert_eq!(app.achievements.log.earned.len(), 0);
    let now: DateTime<Utc> = "2026-12-23T08:00:00Z".parse().expect("horário válido");
    let mut sample = EstudyApp::new(
        Arc::new(FixedClock::new(now)),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Ana"))),
    );
    sample.update(AppMessage::Navigate(AppRoute::Achievements));
    assert_eq!(sample.achievements.log.earned.len(), 0);

    // Já abrir com tarefas prontas não torna hoje um dia ativo.
    app.update(AppMessage::Navigate(AppRoute::Projects));
    assert_eq!(app.achievements.streak.current, 0);
}

#[test]
fn a_task_makes_the_day_active_and_early_ones_count_once() {
    let mut app = app();
    let id = open_tasks(&app)[0];
    let tasks = &mut app.projects_state.tasks;
    for task in tasks.iter_mut() {
        task.plan(None);
        task.set_deadline((task.id == id).then(|| today() + Days::new(2)));
    }
    toggle(&mut app, id);
    assert!(app.achievements.active.contains(&today()));
    assert_eq!(app.achievements.done(Medal::NoRush), 1);
    assert_eq!(app.achievements.done(Medal::RoundDay), 0);

    toggle(&mut app, id);
    toggle(&mut app, id);
    assert_eq!(app.achievements.done(Medal::NoRush), 1);
}

#[test]
fn the_round_day_waits_for_everything_planned() {
    let mut app = app();
    for task in &mut app.projects_state.tasks {
        task.plan(None);
    }
    let ids: Vec<_> = open_tasks(&app).into_iter().take(2).collect();
    for id in &ids {
        app.update(AppMessage::Projects(ProjectsMessage::PlanDay(
            *id,
            Some(today()),
        )));
    }
    toggle(&mut app, ids[0]);
    assert!(!app.achievements.has(Medal::RoundDay));
    toggle(&mut app, ids[1]);
    assert!(app.achievements.has(Medal::RoundDay));
}

#[test]
fn undoing_a_deletion_is_not_doing_the_task_again() {
    let mut app = app();
    let id = open_tasks(&app)[0];
    toggle(&mut app, id);
    app.achievements.log.days.clear();
    app.update(AppMessage::Projects(ProjectsMessage::DeleteTask(id)));
    app.update(AppMessage::UndoLastAction);
    assert!(app.projects_state.tasks.iter().any(|task| task.id == id));
    assert_eq!(app.achievements.log.days.len(), 0);
}

#[test]
fn closing_days_and_reviewing_weeks_are_counted_by_date() {
    let mut app = app();
    for _ in 0..2 {
        app.update(AppMessage::Ritual(RitualMessage::Accept(
            estudy_ui::Invite::CloseDay,
        )));
        app.update(AppMessage::Ritual(RitualMessage::ConfirmClose));
        app.update(AppMessage::Ritual(RitualMessage::FinishReview));
    }
    assert_eq!(app.achievements.done(Medal::CleanDesk), 1);
    assert_eq!(app.achievements.done(Medal::LookingBack), 1);
}

#[test]
fn what_was_done_before_counts_when_the_app_opens() {
    let mut app = app();
    app.achievements.log.days = (1..=8).map(|back| today() - Days::new(back)).collect();
    app.start_achievements();
    assert!(app.achievements.has(Medal::OneWeek));
    assert_eq!(app.achievements.streak.current, 8);
    assert_eq!(app.achievements.streak.shields, 1);
}

#[test]
fn items_follow_the_pet_and_the_garden_only_after_the_medal() {
    let mut app = app();
    let flower = Prize::Pet(Headwear::Flower);
    let lamp = Prize::Garden(Ornament::Lantern);
    let using = |app: &mut EstudyApp, prize| {
        app.update(AppMessage::Achievements(AchievementsMessage::ToggleItem(
            prize,
        )));
    };
    using(&mut app, flower);
    assert_eq!(app.active_theme().companion.look.head, None);

    for prize in [flower, lamp] {
        app.achievements.log.earned.insert(prize.medal(), today());
        using(&mut app, prize);
    }
    assert_eq!(
        app.active_theme().companion.look.head,
        Some(Headwear::Flower)
    );
    assert_eq!(app.achievements.log.placed, Some(Ornament::Lantern));
}

#[test]
fn every_tab_opens_in_wide_short_and_narrow_windows() {
    let mut app = app();
    app.update(AppMessage::Navigate(AppRoute::Achievements));
    for size in [(1600.0, 1000.0), (1366.0, 768.0), (900.0, 1000.0)] {
        app.update(AppMessage::WindowResized(size.0, size.1));
        for tab in [
            AchievementsTab::Medals,
            AchievementsTab::Streak,
            AchievementsTab::Items,
        ] {
            app.update(AppMessage::Achievements(AchievementsMessage::SetTab(tab)));
            let _tree = app.view();
        }
    }
}
