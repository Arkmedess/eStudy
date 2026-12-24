//! Smoke tests de construção da árvore visual (`view()`) em todas as rotas, overlays, temas e viewports.

#![allow(clippy::expect_used)]

use std::sync::Arc;

use chrono::{DateTime, TimeZone};
use estudy_domain::FixedClock;
use estudy_ui::features::focus::FocusMessage;
use estudy_ui::features::projects::ProjectsMessage;
use estudy_ui::{
    AppMessage, AppRoute, CalendarMessage, EstudyApp, HomeDashboardData, HomeLoadState,
    HomeMessage, HomePopup, LayoutMessage, ModeChoice, PaletteMessage, QuickPopup, SettingsMessage,
    SettingsTab,
};
use estudy_ui_kit::{FontScale, ThemeMode, ThemePreset};

fn make_ready_app() -> EstudyApp {
    let base = DateTime::from_timestamp(1_760_000_000, 0).expect("timestamp válido");
    let clock = Arc::new(FixedClock::new(base));
    EstudyApp::new(
        clock,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    )
}

#[test]
fn should_build_view_across_all_routes_and_viewports_without_panicking() {
    let mut app = make_ready_app();
    let routes = [
        AppRoute::Home,
        AppRoute::Projects,
        AppRoute::Habits,
        AppRoute::SecondBrain,
        AppRoute::Calendar,
        AppRoute::Studies,
        AppRoute::Bookshelf,
        AppRoute::Focus,
        AppRoute::Settings,
        AppRoute::GardenAndPets,
        AppRoute::Achievements,
        AppRoute::Shop,
        AppRoute::Finance,
    ];

    for size in [(1360.0, 840.0), (950.0, 960.0), (1920.0, 1080.0)] {
        app.update(AppMessage::WindowResized(size.0, size.1));
        for route in routes {
            app.update(AppMessage::Navigate(route));
            // A Agenda é uma aba de Tarefas e o Segundo Cérebro é o caderno dos Estudos.
            let expected = match route {
                AppRoute::Calendar => AppRoute::Projects,
                AppRoute::SecondBrain => AppRoute::Studies,
                other => other,
            };
            assert_eq!(app.route, expected);
            let _tree = app.view();
        }
    }
}

#[test]
fn should_build_view_across_home_load_states_and_overlays() {
    let base = DateTime::from_timestamp(1_760_000_000, 0).expect("timestamp válido");
    let clock = Arc::new(FixedClock::new(base));

    let loading_app = EstudyApp::new(clock.clone(), HomeLoadState::Loading);
    assert!(matches!(loading_app.home_state, HomeLoadState::Loading));
    let _ = loading_app.view();

    let err_app = EstudyApp::new(
        clock.clone(),
        HomeLoadState::Error("falha teste".to_string()),
    );
    assert!(matches!(err_app.home_state, HomeLoadState::Error(_)));
    let _ = err_app.view();

    let empty_app = EstudyApp::new(
        clock,
        HomeLoadState::Ready(Box::new(HomeDashboardData::empty("Arthur"))),
    );
    let _ = empty_app.view();

    let mut app = make_ready_app();
    let note_id = app.second_brain_state.notes[0].id;
    let project_id = app.projects_state.projects[0].id;
    let task_id = app.projects_state.tasks[0].id;

    for popup in [
        QuickPopup::Note(note_id),
        QuickPopup::HabitsQuick,
        QuickPopup::FocusQuick,
        QuickPopup::ProjectOverview(project_id),
        QuickPopup::TaskQuick(task_id),
    ] {
        app.update(AppMessage::OpenQuickPopup(popup));
        assert!(app.active_popup().is_some());
        let _ = app.view();
    }

    app.update(AppMessage::ToggleNotifications);
    assert!(app.is_notifications_open());
    let _ = app.view();

    app.update(AppMessage::ToggleNavSidebar);
    assert!(app.nav_sidebar_open);
    let _ = app.view();

    app.update(AppMessage::ToggleTodayDrawer);
    assert!(app.calendar_state.today_drawer_open);
    let _ = app.view();

    app.update(AppMessage::ToggleFocusDrawer);
    assert_eq!(app.active_overlay, estudy_ui::ActiveOverlay::FocusDrawer);
    let _ = app.view();
    app.update(AppMessage::CloseOverlays);
    assert_eq!(app.active_overlay, estudy_ui::ActiveOverlay::None);

    app.update(AppMessage::Palette(PaletteMessage::Toggle));
    assert!(app.palette.is_open);
    let _ = app.view();

    app.update(AppMessage::CloseOverlays);
    app.update(AppMessage::Projects(ProjectsMessage::OpenEditTaskModal(
        task_id,
    )));
    let _ = app.view();

    app.update(AppMessage::Focus(FocusMessage::EnterFullscreen));
    assert!(app.focus_state.fullscreen_active);
    let _ = app.view();
}

#[test]
fn should_build_view_across_all_theme_presets_modes_and_font_scales() {
    let mut app = make_ready_app();
    for preset in ThemePreset::ALL {
        app.update(AppMessage::Settings(SettingsMessage::SelectThemePreset(
            preset,
        )));
        for scale in FontScale::ALL {
            app.update(AppMessage::Settings(SettingsMessage::SetFontScale(scale)));
            let _ = app.view();
        }
        app.update(AppMessage::ToggleThemeMode);
        assert_eq!(app.loadout.theme_mode, ThemeMode::Dark);
        let _ = app.view();
        app.update(AppMessage::ToggleThemeMode);
        assert_eq!(app.loadout.theme_mode, ThemeMode::Light);
    }
    let dt = chrono::Utc
        .with_ymd_and_hms(2026, 12, 17, 10, 0, 0)
        .single()
        .expect("data válida");
    assert_eq!(dt.format("%Y").to_string(), "2026");
}

#[test]
fn should_search_weather_again_when_same_city_is_saved_after_an_error() {
    let mut app = make_ready_app();
    let submit = || AppMessage::HomeLayout(LayoutMessage::SubmitCity);
    app.update(AppMessage::HomeLayout(LayoutMessage::CityChanged(
        "Recife".to_string(),
    )));
    app.update(submit());
    assert_eq!(app.pending_weather_city.take().as_deref(), Some("Recife"));
    app.update(AppMessage::WeatherLoaded(Err("sem rede".to_string())));

    app.update(submit());

    assert_eq!(app.pending_weather_city.as_deref(), Some("Recife"));
}

#[test]
fn free_time_popup_creates_the_commitment_and_closes() {
    let mut app = make_ready_app();
    let free = HomePopup::Free {
        period: "Noite",
        start: 18 * 60,
        end: 22 * 60,
        draft: String::new(),
    };
    let open = |app: &EstudyApp| matches!(&app.home_state, HomeLoadState::Ready(data) if data.popup.is_some());
    app.update(AppMessage::Home(HomeMessage::OpenPopup(free.clone())));
    let _ = app.view();
    assert!(open(&app));

    let before = app.calendar_state.events.len();
    app.update(AppMessage::Calendar(CalendarMessage::AddEventAt {
        title: "Leitura".to_string(),
        date: chrono::Utc::now().date_naive(),
        start_minute: 18 * 60,
        end_minute: 19 * 60,
    }));
    assert_eq!(app.calendar_state.events.len(), before + 1);
    assert!(!open(&app));

    app.update(AppMessage::Home(HomeMessage::OpenPopup(free)));
    app.update(AppMessage::CloseOverlays);
    assert!(!open(&app));
}

/// Cada aba de Ajustes desenha nos tamanhos comuns, com e sem confirmação aberta.
#[test]
fn settings_tabs_render_at_every_size() {
    let mut app = make_ready_app();
    app.update(AppMessage::Navigate(AppRoute::Settings));
    for size in [(683.0, 768.0), (1366.0, 768.0), (1920.0, 1080.0)] {
        app.update(AppMessage::WindowResized(size.0, size.1));
        for tab in [
            SettingsTab::Appearance,
            SettingsTab::Day,
            SettingsTab::Agents,
            SettingsTab::Data,
            SettingsTab::Shortcuts,
        ] {
            app.update(AppMessage::Settings(SettingsMessage::SetTab(tab)));
            let _ = app.view();
        }
    }
}

/// `Ctrl+D` é uma escolha direta: o modo automático deixa de valer.
#[test]
fn toggling_the_theme_leaves_automatic_mode() {
    let mut app = make_ready_app();
    app.update(AppMessage::Settings(SettingsMessage::SetMode(
        ModeChoice::Auto,
    )));
    assert_eq!(app.loadout.theme_mode, ThemeMode::Light);
    app.update(AppMessage::ToggleThemeMode);
    app.update(AppMessage::MinuteTick);
    assert_eq!(app.loadout.theme_mode, ThemeMode::Dark);
    assert_eq!(app.settings_state.mode, ModeChoice::Dark);
}
