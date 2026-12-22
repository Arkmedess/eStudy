//! Barra lateral e animações do shell.

#![allow(clippy::expect_used)]

use chrono::DateTime;
use estudy_domain::FixedClock;
use estudy_ui::{AppMessage, AppRoute, EstudyApp, HomeDashboardData, HomeLoadState};
use std::sync::Arc;

fn make_app() -> EstudyApp {
    let now = DateTime::from_timestamp(1_760_000_000, 0).expect("timestamp válido");
    EstudyApp::new(
        Arc::new(FixedClock::new(now)),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    )
}

#[test]
fn sidebar_stays_open_after_picking_a_module() {
    let mut app = make_app();
    app.update(AppMessage::ToggleNavSidebar);
    app.update(AppMessage::Navigate(AppRoute::Studies));
    assert_eq!(app.route, AppRoute::Studies);
    assert!(app.nav_sidebar_open);

    app.update(AppMessage::ToggleNavSidebar);
    assert_eq!(app.route, AppRoute::Studies);
    assert!(!app.nav_sidebar_open);
}

#[test]
fn animations_run_only_until_they_finish() {
    let mut app = make_app();
    assert!(!app.is_animating());

    app.update(AppMessage::Navigate(AppRoute::Studies));
    assert!(app.is_animating());
    for _ in 0..10 {
        app.update(AppMessage::AnimationTick);
    }
    assert!(!app.is_animating());

    app.update(AppMessage::ToggleNavSidebar);
    assert!(app.is_animating());
    app.snap_animations();
    assert!(!app.is_animating());
}
