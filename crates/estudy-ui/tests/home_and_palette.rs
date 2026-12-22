//! Testes comportamentais MVU da Home em 3 colunas e Barra de Comando (`Ctrl+K`).

#![allow(clippy::expect_used)]

use chrono::{DateTime, TimeZone};
use estudy_domain::FixedClock;
use estudy_ui::{
    AppMessage, AppRoute, CommandPaletteState, EstudyApp, FocusPinItem, HomeDashboardData,
    HomeLoadState, HomeMessage, MAX_FOCUS_PINS, MoodLevel, MoodViewMode, PaletteMessage,
};
use estudy_ui_kit::{BoardFrameStyle, ThemeMode, ThemePreset};
use std::sync::Arc;

fn make_app(hour_utc: i64, state: HomeLoadState) -> EstudyApp {
    let base = DateTime::from_timestamp(1_760_000_000, 0).expect("timestamp válido");
    let day_start = base - chrono::Duration::seconds(base.timestamp().rem_euclid(86_400));
    let clock = Arc::new(FixedClock::new(
        day_start + chrono::Duration::hours(hour_utc),
    ));
    EstudyApp::new(clock, state)
}

#[test]
fn should_greet_according_to_injected_clock_without_reading_system_time() {
    let morning = make_app(9, HomeLoadState::Loading);
    assert_eq!(morning.greeting(), "Bom dia");

    let afternoon = make_app(15, HomeLoadState::Loading);
    assert_eq!(afternoon.greeting(), "Boa tarde");

    let night = make_app(21, HomeLoadState::Loading);
    assert_eq!(night.greeting(), "Boa noite");
}

#[test]
fn should_filter_and_execute_command_palette_actions() {
    let mut app = make_app(
        10,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    );

    assert!(!app.palette.is_open);
    app.update(AppMessage::Palette(PaletteMessage::Toggle));
    assert!(app.palette.is_open);

    app.update(AppMessage::Palette(PaletteMessage::QueryChanged(
        "focar 25m".to_string(),
    )));
    assert_eq!(app.palette.filtered_commands().len(), 1);

    app.update(AppMessage::Palette(PaletteMessage::ExecuteSelected));
    assert!(!app.palette.is_open);
    assert!(
        app.status_banner
            .as_deref()
            .is_some_and(|banner| banner.contains("25 min"))
    );

    app.update(AppMessage::Palette(PaletteMessage::Toggle));
    app.update(AppMessage::Palette(PaletteMessage::QueryChanged(
        "estudos".to_string(),
    )));
    app.update(AppMessage::Palette(PaletteMessage::ExecuteSelected));
    assert_eq!(app.route, AppRoute::Studies);
}

#[test]
fn should_wrap_command_palette_selection_and_handle_empty_matches() {
    let mut palette = CommandPaletteState::new();
    palette.open();

    let total = palette.filtered_commands().len();
    assert!(total >= 10);

    palette.select_prev();
    assert_eq!(palette.selected_index, total - 1);

    palette.select_next();
    assert_eq!(palette.selected_index, 0);

    palette.set_query("termo-inexistente-xyz".to_string());
    assert_eq!(palette.filtered_commands(), []);
    palette.select_next();
    assert_eq!(palette.selected_index, 0);
}

#[test]
fn should_enforce_max_5_focus_pins_and_update_mood_and_frame() {
    let mut data = HomeDashboardData::empty("Arthur");
    assert!(data.is_empty_workspace());

    for idx in 0..MAX_FOCUS_PINS {
        let added = data.pin_focus_item(FocusPinItem {
            id: format!("pin-{idx}"),
            title: format!("Item {idx}"),
            context_label: "Projeto".to_string(),
            completed_pomos: 0,
            estimated_pomos: 1,
        });
        assert!(added);
    }
    let overflow = data.pin_focus_item(FocusPinItem {
        id: "pin-extra".to_string(),
        title: "Excedente".to_string(),
        context_label: "Projeto".to_string(),
        completed_pomos: 0,
        estimated_pomos: 1,
    });
    assert!(!overflow);
    assert_eq!(data.focus_items.len(), MAX_FOCUS_PINS);

    let mut app = make_app(14, HomeLoadState::Ready(Box::new(data)));
    app.update(AppMessage::Home(HomeMessage::SelectTodayMood(
        MoodLevel::Great,
    )));
    app.update(AppMessage::Home(HomeMessage::SelectBoardFrame(
        BoardFrameStyle::Polaroid,
    )));
    app.update(AppMessage::CycleThemePreset);
    app.update(AppMessage::ToggleThemeMode);

    assert_eq!(app.loadout.board_frame, BoardFrameStyle::Polaroid);
    assert_eq!(app.loadout.theme_preset, ThemePreset::EstudyMenta);
    assert_eq!(app.loadout.theme_mode, ThemeMode::Dark);
    assert!(matches!(
        &app.home_state,
        HomeLoadState::Ready(home)
            if home.mood_week.last().and_then(|day| day.level) == Some(MoodLevel::Great)
    ));
}

#[test]
fn should_recover_from_error_state_and_seed_from_empty_state() {
    let mut err_app = make_app(10, HomeLoadState::Error("Falha simulada".to_string()));
    err_app.update(AppMessage::Home(HomeMessage::RetryLoad));
    assert!(matches!(err_app.home_state, HomeLoadState::Ready(_)));

    let mut empty_app = make_app(
        10,
        HomeLoadState::Ready(Box::new(HomeDashboardData::empty("Arthur"))),
    );
    empty_app.update(AppMessage::Home(HomeMessage::SeedStarterWorkspace));
    assert!(matches!(
        &empty_app.home_state,
        HomeLoadState::Ready(home) if !home.is_empty_workspace()
    ));
}

#[test]
fn should_toggle_modules_menu_notifications_and_mood_year_view() {
    let mut app = make_app(
        10,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    );

    assert!(!app.is_modules_menu_open());
    assert!(!app.is_notifications_open());

    app.update(AppMessage::ToggleModulesMenu);
    assert!(app.is_modules_menu_open());
    assert!(!app.is_notifications_open());

    app.update(AppMessage::ToggleNotifications);
    assert!(app.is_notifications_open());
    assert!(!app.is_modules_menu_open());

    app.update(AppMessage::Navigate(AppRoute::Shop));
    assert_eq!(app.route, AppRoute::Shop);
    assert!(!app.is_notifications_open());

    app.update(AppMessage::Home(HomeMessage::ToggleMoodViewMode));
    assert!(matches!(
        &app.home_state,
        HomeLoadState::Ready(home) if home.mood_view == MoodViewMode::Year
    ));

    app.update(AppMessage::Palette(PaletteMessage::Toggle));
    app.update(AppMessage::Palette(PaletteMessage::QueryChanged(
        "+10p".to_string(),
    )));
    assert_eq!(app.palette.filtered_commands().len(), 1);
}

#[test]
fn should_toggle_nav_sidebar_navigate_new_modules_and_compute_mascot_message() {
    let mut app = make_app(
        10,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    );

    assert!(!app.nav_sidebar_open);
    app.update(AppMessage::ToggleNavSidebar);
    assert!(app.nav_sidebar_open);
    app.update(AppMessage::ToggleNavSidebar);
    assert!(!app.nav_sidebar_open);

    for route in [
        AppRoute::Habits,
        AppRoute::SecondBrain,
        AppRoute::Finance,
        AppRoute::Focus,
    ] {
        app.update(AppMessage::Navigate(route));
        assert_eq!(app.route, route);
        assert_ne!(route.label(), "");
    }

    let mascot_msg = app.mascot_contextual_message();
    assert_ne!(mascot_msg, "");
}

#[test]
fn should_overlay_sidebar_without_changing_content_width_and_close_on_esc() {
    let mut app = make_app(
        10,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    );
    app.update(AppMessage::WindowResized(1360.0, 840.0));

    let base_width = app.effective_content_width();
    assert!((base_width - (1360.0 - estudy_ui_kit::SIDEBAR_COMPACT_WIDTH)).abs() < 0.01);

    app.update(AppMessage::ToggleNavSidebar);
    assert!(app.nav_sidebar_open);
    assert!(
        (app.effective_content_width() - base_width).abs() < 0.01,
        "barra lateral em overlay não deve encolher a largura útil da tela"
    );

    app.update(AppMessage::CloseOverlays);
    assert!(!app.nav_sidebar_open);

    app.update(AppMessage::ToggleNavSidebar);
    assert!(app.nav_sidebar_open);
    app.update(AppMessage::Navigate(AppRoute::SecondBrain));
    assert!(app.nav_sidebar_open, "navegar não recolhe a barra");
    assert_eq!(app.route, AppRoute::SecondBrain);
    app.update(AppMessage::CloseOverlays);
    assert!(!app.nav_sidebar_open);
}

#[test]
fn should_balance_home_columns_with_two_zone_editorial_grid() {
    use estudy_ui::features::home::{HomeDeskCard, home_desk_layout_plan};

    let plan = home_desk_layout_plan();
    assert_eq!(
        plan.top_strip,
        [HomeDeskCard::DayTimeline, HomeDeskCard::Habits]
    );
    assert_eq!(
        plan.left_wing,
        [HomeDeskCard::Pomodoro, HomeDeskCard::DailyPlan]
    );
    assert_eq!(plan.right_wing_top, HomeDeskCard::SecondBrain);
    assert_eq!(
        plan.right_wing_bottom,
        [HomeDeskCard::LastBook, HomeDeskCard::GardenPreview]
    );
}

#[test]
fn should_manage_spotify_track_and_last_read_book_state_on_home() {
    use estudy_ui::{BookshelfMessage, SpotifyTrackInfo};

    let mut app = make_app(
        10,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    );

    // Vínculo manual e por link oEmbed do Spotify
    app.update(AppMessage::Home(HomeMessage::ToggleSpotifyEditor));
    app.update(AppMessage::Home(HomeMessage::SpotifyTitleInputChanged(
        "Feather".to_string(),
    )));
    app.update(AppMessage::Home(HomeMessage::SpotifyArtistInputChanged(
        "Nujabes".to_string(),
    )));
    app.update(AppMessage::Home(HomeMessage::SubmitSpotifyManualOrLink));
    let saved = app
        .pending_spotify_persist
        .take()
        .expect("faixa persistida");
    assert_eq!(saved.title, "Feather");
    assert_eq!(saved.artist, "Nujabes");

    // Link Spotify dispara pendência de consulta oEmbed
    app.update(AppMessage::Home(HomeMessage::ToggleSpotifyEditor));
    app.update(AppMessage::Home(HomeMessage::SpotifyLinkInputChanged(
        "https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC".to_string(),
    )));
    app.update(AppMessage::Home(HomeMessage::SubmitSpotifyManualOrLink));
    assert_eq!(
        app.pending_spotify_oembed_url.as_deref(),
        Some("https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC")
    );

    // Retorno assíncrono preenche o card e fecha o editor
    app.update(AppMessage::Home(HomeMessage::SpotifyTrackSynced(Ok(
        SpotifyTrackInfo {
            title: "Luv(sic) pt3".to_string(),
            artist: "Nujabes, Shing02".to_string(),
            cover_url: Some("https://example.com/cover.jpg".to_string()),
            cover_bytes: Some(vec![1, 2, 3]),
            track_url: Some("https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC".to_string()),
        },
    ))));
    assert!(matches!(&app.home_state, HomeLoadState::Ready(_)));
    if let HomeLoadState::Ready(data) = &app.home_state {
        assert!(!data.spotify.editing);
        assert_eq!(
            data.spotify.track.as_ref().map(|t| t.title.as_str()),
            Some("Luv(sic) pt3")
        );
    }

    // Último livro lido atualiza e incrementa páginas quando o botão +10 p. é acionado
    let second_book_id = app.bookshelf_state.books[1].id;
    let before_units = app.bookshelf_state.books[1].current_units;
    app.update(AppMessage::Bookshelf(BookshelfMessage::AdvanceProgress {
        book_id: second_book_id,
        delta: 10,
    }));
    let active_book = app
        .bookshelf_state
        .last_read_book()
        .expect("livro ativo atualizado");
    assert_eq!(active_book.id, second_book_id);
    assert!(active_book.current_units >= before_units);
}

#[test]
fn should_toggle_radial_module_launcher_and_close_on_esc_or_navigate() {
    let mut app = make_app(
        10,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    );

    assert!(!app.is_radial_launcher_open());
    app.update(AppMessage::ToggleRadialLauncher);
    assert!(app.is_radial_launcher_open());

    app.update(AppMessage::CloseOverlays);
    assert!(!app.is_radial_launcher_open());

    app.update(AppMessage::ToggleRadialLauncher);
    assert!(app.is_radial_launcher_open());
    app.update(AppMessage::Navigate(AppRoute::Studies));
    assert!(!app.is_radial_launcher_open());
    assert_eq!(app.route, AppRoute::Studies);
}

#[test]
fn should_update_font_scale_from_settings_message() {
    use estudy_ui_kit::FontScale;

    let mut app = make_app(
        10,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    );
    assert_eq!(app.loadout.font_scale, FontScale::Comfortable);
    assert!((app.active_theme().font_scale - 1.0).abs() < f32::EPSILON);

    app.update(AppMessage::SetFontScale(FontScale::Large));
    assert_eq!(app.loadout.font_scale, FontScale::Large);
    assert!((app.active_theme().font_scale - FontScale::Large.multiplier()).abs() < f32::EPSILON);
    assert!(app.active_theme().fs(14.5) > 15.0);
}

#[test]
fn should_advance_botanical_garden_stage_with_focus_cycles_and_toggle_ornaments() {
    use estudy_ui::features::home::{GardenOrnament, HomeAudioTab, botanical_stage_for_cycles};

    assert_eq!(botanical_stage_for_cycles(0).title, "Semente Plantada");
    assert_eq!(botanical_stage_for_cycles(1).title, "Plântula Ativa");
    assert_eq!(botanical_stage_for_cycles(2).title, "Brotinho Verdejante");
    assert_eq!(botanical_stage_for_cycles(4).title, "Cerejeira em Flor");
    assert_eq!(botanical_stage_for_cycles(6).title, "Pinheiro Robusto");
    assert_eq!(botanical_stage_for_cycles(8).title, "Floresta Mágica");

    let mut app = make_app(
        10,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    );

    if let HomeLoadState::Ready(data) = &app.home_state {
        assert_eq!(data.audio_tab, HomeAudioTab::FocusDsp);
        assert!(
            data.garden
                .active_ornaments
                .contains(&GardenOrnament::Mochi)
        );
    }

    app.update(AppMessage::Home(HomeMessage::SelectAudioTab(
        HomeAudioTab::MusicMpris,
    )));
    app.update(AppMessage::Home(HomeMessage::ToggleGardenOrnament(
        GardenOrnament::PaperLantern,
    )));
    app.update(AppMessage::Home(HomeMessage::ToggleGardenOrnament(
        GardenOrnament::Mochi,
    )));

    if let HomeLoadState::Ready(data) = &app.home_state {
        assert_eq!(data.audio_tab, HomeAudioTab::MusicMpris);
        assert!(
            data.garden
                .active_ornaments
                .contains(&GardenOrnament::PaperLantern)
        );
        assert!(
            !data
                .garden
                .active_ornaments
                .contains(&GardenOrnament::Mochi)
        );
    }
}

#[test]
fn should_fetch_covers_for_all_books_and_exclude_tasks_from_home_fixed_schedule() {
    use estudy_ui::features::home::home_fixed_schedule_slots;

    let mut app = make_app(
        10,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    );

    let first = app.take_pending_book_cover_fetch();
    let second = app.take_pending_book_cover_fetch();
    assert!(first.is_some());
    assert!(second.is_some());
    assert_ne!(
        first.as_ref().map(|(id, _)| id),
        second.as_ref().map(|(id, _)| id)
    );

    let slots = home_fixed_schedule_slots(
        &app.calendar_state.events,
        &app.projects_state.tasks,
        chrono::Utc
            .with_ymd_and_hms(2026, 12, 11, 14, 0, 0)
            .single()
            .expect("data válida"),
    );
    assert!(slots.iter().all(|slot| !slot.is_task));
}
