//! Sair do foco: pela barra lateral, pelo botão e pelo `Esc`.

#![allow(clippy::expect_used)]

use std::sync::Arc;

use chrono::DateTime;
use estudy_domain::FixedClock;
use estudy_ui::features::focus::FocusMessage;
use estudy_ui::{AppMessage, AppRoute, EstudyApp, HomeDashboardData, HomeLoadState};

fn app() -> EstudyApp {
    let clock = FixedClock::new(DateTime::from_timestamp(1_798_000_000, 0).expect("timestamp"));
    EstudyApp::new(
        Arc::new(clock),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Ana"))),
    )
}

#[test]
fn choosing_a_module_leaves_the_fullscreen_focus() {
    let mut app = app();
    app.update(AppMessage::Focus(FocusMessage::EnterFullscreen));

    app.update(AppMessage::Navigate(AppRoute::Bookshelf));

    assert!(!app.focus_state.fullscreen_active);
    assert_eq!(app.route, AppRoute::Bookshelf);
}

#[test]
fn the_exit_button_of_the_focus_screen_goes_back_to_where_you_were() {
    let mut app = app();
    app.update(AppMessage::Navigate(AppRoute::Studies));
    app.update(AppMessage::Navigate(AppRoute::Focus));

    app.update(AppMessage::Focus(FocusMessage::ExitFullscreen));

    assert_eq!(app.route, AppRoute::Studies);
}

#[test]
fn escape_also_leaves_the_focus_screen() {
    let mut app = app();
    app.update(AppMessage::Navigate(AppRoute::Focus));

    app.update(AppMessage::CloseOverlays);

    assert_eq!(app.route, AppRoute::Home);
}
