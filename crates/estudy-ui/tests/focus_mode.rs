//! Testes de fluxo MVU para Pomodoro, Modo Foco em tela cheia, captura pós-sessão e DSP.

#![allow(clippy::expect_used)]

use chrono::{TimeZone, Utc};
use estudy_domain::{DspTrack, EntityId, FixedClock, FocusModality, FocusPhase, PomodoroPreset};
use estudy_ui::command_palette::PaletteMessage;
use estudy_ui::features::focus::{FocusDeskEvent, FocusMessage, NextUp};
use estudy_ui::features::home::{HomeDashboardData, HomeLoadState};
use estudy_ui::{AppMessage, AppRoute, EstudyApp};
use std::sync::Arc;

#[test]
fn should_run_pomodoro_lifecycle_fullscreen_esc_and_post_session_capture() {
    let clock = Arc::new(FixedClock::new(
        Utc.with_ymd_and_hms(2026, 11, 23, 14, 0, 0)
            .single()
            .expect("horário válido"),
    ));
    let mut app = EstudyApp::new(
        clock,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    );

    assert!(!app.focus_state.fullscreen_active);
    assert!(!app.is_focus_ticking());

    // Entrada rápida pela barra superior abre Modo Foco em tela cheia.
    app.update(AppMessage::QuickFocusShortcut);
    assert!(app.focus_state.fullscreen_active);

    // Esc sai da tela cheia sem descartar o estado do timer.
    app.update(AppMessage::Focus(FocusMessage::Start));
    assert_eq!(app.focus_state.timer.phase, FocusPhase::Focusing);
    assert!(app.is_focus_ticking());
    assert!(app.focus_state.audio_playing);

    app.update(AppMessage::CloseOverlays);
    assert!(!app.focus_state.fullscreen_active);
    assert!(app.is_focus_ticking());

    // Comando > focar 50m seleciona bloco de 50 minutos e entra em Modo Foco.
    app.update(AppMessage::Palette(PaletteMessage::Toggle));
    app.update(AppMessage::Palette(PaletteMessage::QueryChanged(
        "> focar 50m".to_string(),
    )));
    app.update(AppMessage::Palette(PaletteMessage::ExecuteSelected));
    assert!(app.focus_state.fullscreen_active);
    assert_eq!(app.focus_state.timer.preset, PomodoroPreset::Deep50_10);

    // Seleção de faixa DSP e volume sem erro.
    app.update(AppMessage::Focus(FocusMessage::SelectDspTrack(
        DspTrack::Sea,
    )));
    app.update(AppMessage::Focus(FocusMessage::SetVolumePercent(45)));
    assert_eq!(app.focus_state.dsp_track, DspTrack::Sea);
    assert_eq!(app.focus_state.volume_percent, 45);

    // Avança os 50 minutos até completar e abrir captura pós-sessão.
    app.update(AppMessage::Focus(FocusMessage::Start));
    app.update(AppMessage::Focus(FocusMessage::TickSeconds(50 * 60)));
    assert_eq!(app.focus_state.timer.phase, FocusPhase::Completed);
    assert!(!app.focus_state.audio_playing);
    assert!(app.focus_state.capture.open);

    app.update(AppMessage::Focus(FocusMessage::SelectModality(
        FocusModality::Questions,
    )));
    app.update(AppMessage::Focus(FocusMessage::CaptureNoteChanged(
        "Revisado algoritmo de Dijkstra".to_string(),
    )));
    app.update(AppMessage::Focus(FocusMessage::QuestionsTotalChanged(
        "10".to_string(),
    )));
    app.update(AppMessage::Focus(FocusMessage::QuestionsRightChanged(
        "8".to_string(),
    )));
    app.update(AppMessage::Focus(FocusMessage::SavePostSession));

    assert_eq!(app.focus_state.pending_sessions.len(), 1);
    let saved = &app.focus_state.pending_sessions[0];
    assert_eq!(saved.duration_minutes, 50);
    let details = &app.focus_state.pending_details[0];
    assert_eq!(details.session_id, saved.id);
    assert_eq!(details.modality, FocusModality::Questions);
    assert_eq!((details.questions_total, details.questions_right), (10, 8));
    assert_eq!(app.focus_state.today_focused_minutes, 50);
    assert!(!app.focus_state.capture.open);
}

#[test]
fn should_start_focus_linked_to_pin_from_home() {
    let clock = Arc::new(FixedClock::new(
        Utc.with_ymd_and_hms(2026, 11, 23, 14, 0, 0)
            .single()
            .expect("horário válido"),
    ));
    let mut app = EstudyApp::new(
        clock,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    );
    let task_id = EntityId::new_v7();
    app.update(AppMessage::Focus(FocusMessage::OpenWithTarget {
        title: "Estudar Sistemas".to_string(),
        task_id: Some(task_id),
        preset: PomodoroPreset::Classic25_5,
    }));

    assert!(app.focus_state.fullscreen_active);
    assert_eq!(
        app.focus_state.active_target_title.as_deref(),
        Some("Estudar Sistemas")
    );
    assert_eq!(app.focus_state.active_task_id, Some(task_id));
}

#[test]
fn should_toggle_collapsible_pomodoro_and_custom_cycle_controls() {
    let clock = Arc::new(FixedClock::new(
        Utc.with_ymd_and_hms(2026, 11, 23, 14, 0, 0)
            .single()
            .expect("horário válido"),
    ));
    let mut app = EstudyApp::new(
        clock,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    );

    assert!(!app.focus_state.top_pomodoro_expanded);
    assert!(app.focus_state.home_pomodoro_expanded);
    assert_eq!(app.focus_state.completed_cycles_today, 0);
    assert_eq!(app.focus_state.daily_cycles_goal, 4);

    app.update(AppMessage::Focus(FocusMessage::ToggleTopPomodoroExpanded));
    assert!(app.focus_state.top_pomodoro_expanded);

    app.update(AppMessage::Focus(FocusMessage::ToggleHomePomodoroExpanded));
    assert!(!app.focus_state.home_pomodoro_expanded);

    app.update(AppMessage::Focus(FocusMessage::SetCustomFocusMinutes(
        "40".to_string(),
    )));
    app.update(AppMessage::Focus(FocusMessage::SetCustomBreakMinutes(
        "8".to_string(),
    )));
    assert_eq!(
        app.focus_state.timer.preset,
        PomodoroPreset::Custom {
            focus_minutes: 40,
            break_minutes: 8,
        }
    );
    assert_eq!(app.focus_state.timer.remaining_seconds(), 40 * 60);

    app.update(AppMessage::Focus(FocusMessage::Start));
    app.update(AppMessage::Focus(FocusMessage::SkipPhase));
    assert_eq!(app.focus_state.timer.phase, FocusPhase::ShortBreak);
    assert_eq!(app.focus_state.completed_cycles_today, 0);

    app.update(AppMessage::Focus(FocusMessage::SkipPhase));
    assert_eq!(app.focus_state.timer.phase, FocusPhase::Idle);

    // Mensagens de controle da janela (minimizar, maximizar/abrir, fechar) são aceitas sem erro.
    app.update(AppMessage::WindowMinimize);
    app.update(AppMessage::WindowToggleMaximize);
    app.update(AppMessage::WindowClose);
}

#[test]
fn should_control_presets_and_dsp_sounds_directly_for_home_pomodoro_card() {
    let clock = Arc::new(FixedClock::new(
        Utc.with_ymd_and_hms(2026, 11, 23, 14, 0, 0)
            .single()
            .expect("horário válido"),
    ));
    let mut app = EstudyApp::new(
        clock,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    );

    assert_eq!(DspTrack::ALL.len(), 6);
    app.update(AppMessage::Focus(FocusMessage::SelectPreset(
        PomodoroPreset::Sprint15_3,
    )));
    assert_eq!(app.focus_state.timer.remaining_seconds(), 15 * 60);

    app.update(AppMessage::Focus(FocusMessage::SelectDspTrack(
        DspTrack::BrownNoise,
    )));
    app.update(AppMessage::Focus(FocusMessage::SetVolumePercent(40)));
    assert_eq!(app.focus_state.dsp_track, DspTrack::BrownNoise);
    assert_eq!(app.focus_state.volume_percent, 40);

    app.update(AppMessage::Focus(FocusMessage::ToggleMute));
    assert!(app.focus_state.muted);

    // Alternar compressão do card na Home preserva preset e som configurados.
    app.update(AppMessage::Focus(FocusMessage::ToggleHomePomodoroExpanded));
    assert!(!app.focus_state.home_pomodoro_expanded);
    assert_eq!(app.focus_state.dsp_track, DspTrack::BrownNoise);
    assert_eq!(app.focus_state.timer.preset, PomodoroPreset::Sprint15_3);
}

#[test]
fn should_toggle_custom_preset_mode_without_duplicating_standard_presets() {
    use estudy_ui::features::focus::FocusPresetChoice;

    let clock = Arc::new(FixedClock::new(
        Utc.with_ymd_and_hms(2026, 11, 23, 14, 0, 0)
            .single()
            .expect("horário válido"),
    ));
    let mut app = EstudyApp::new(
        clock,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    );

    assert!(!app.focus_state.custom_timing_open);
    assert_eq!(
        app.focus_state.active_preset_choice(),
        FocusPresetChoice::Classic25_5
    );

    app.update(AppMessage::Focus(FocusMessage::SelectPresetChoice(
        FocusPresetChoice::Custom,
    )));
    assert!(app.focus_state.custom_timing_open);
    assert_eq!(
        app.focus_state.active_preset_choice(),
        FocusPresetChoice::Custom
    );

    app.update(AppMessage::Focus(FocusMessage::SelectPresetChoice(
        FocusPresetChoice::Deep50_10,
    )));
    assert!(!app.focus_state.custom_timing_open);
    assert_eq!(app.focus_state.timer.preset, PomodoroPreset::Deep50_10);

    app.update(AppMessage::Focus(FocusMessage::ToggleCustomTiming));
    assert!(app.focus_state.custom_timing_open);
    app.update(AppMessage::Focus(FocusMessage::ToggleCustomTiming));
    assert!(!app.focus_state.custom_timing_open);
}

#[test]
fn the_focus_screen_suggests_a_task_and_logs_the_block() {
    let now = Utc
        .with_ymd_and_hms(2026, 11, 25, 14, 0, 0)
        .single()
        .expect("horário válido");
    let mut app = EstudyApp::new(
        Arc::new(FixedClock::new(now)),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Ana"))),
    );
    let desk = |app: &mut EstudyApp, event| app.update(AppMessage::FocusDesk(event));

    app.update(AppMessage::Navigate(AppRoute::Focus));
    assert!(app.focus_state.active_task_id.is_some());
    desk(&mut app, FocusDeskEvent::Release);
    assert_eq!(app.focus_state.active_target_title, None);

    let task = &mut app.projects_state.tasks[0];
    task.add_checklist_item("Primeira parte").expect("passo");
    let last = task.checklist.len() - 1;
    let (task_id, step) = (task.id, task.checklist[last].id);
    desk(&mut app, FocusDeskEvent::Begin(NextUp::Task(task_id)));
    assert_eq!(app.route, AppRoute::Focus);
    assert_eq!(app.focus_state.timer.phase, FocusPhase::Focusing);
    assert_eq!(app.focus_state.active_task_id, Some(task_id));

    desk(&mut app, FocusDeskEvent::ToggleStep(step));
    assert!(app.projects_state.tasks[0].checklist[last].done);
    let (_, dirty) = app.projects_state.take_dirty();
    assert!(dirty.contains(&task_id));

    app.update(AppMessage::Focus(FocusMessage::TickSeconds(12 * 60)));
    app.update(AppMessage::Focus(FocusMessage::FinishEarly));
    app.update(AppMessage::Focus(FocusMessage::SavePostSession));
    let entry = &app.focus_state.log[0];
    assert_eq!(entry.title, app.projects_state.tasks[0].title);
    let monday = now.date_naive() - chrono::Days::new(2);
    assert_eq!(app.focus_state.week_minutes(monday)[2], entry.minutes);
}

fn desk() -> EstudyApp {
    let now = Utc
        .with_ymd_and_hms(2026, 11, 25, 14, 0, 0)
        .single()
        .expect("horário válido");
    EstudyApp::new(
        Arc::new(FixedClock::new(now)),
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Ana"))),
    )
}

fn focus(app: &mut EstudyApp, message: FocusMessage) {
    app.update(AppMessage::Focus(message));
}

const BLOCK: FocusMessage = FocusMessage::TickSeconds(25 * 60);
const BREAK: FocusMessage = FocusMessage::TickSeconds(5 * 60);

#[test]
fn a_finished_block_is_recorded_at_once_and_asks_what_comes_next() {
    let mut app = desk();
    focus(&mut app, FocusMessage::Start);
    let effects = app.update_with_effects(AppMessage::Focus(BLOCK));

    assert!(effects.persist_dirty);
    assert_eq!(app.focus_state.pending_sessions.len(), 1);
    assert!(!app.focus_state.pending_sessions[0].interrupted);
    assert_eq!(app.focus_state.completed_cycles_today, 1);
    assert!(app.focus_state.capture.open);

    focus(&mut app, FocusMessage::Continue);
    assert_eq!(app.focus_state.timer.phase, FocusPhase::ShortBreak);
    focus(&mut app, BREAK);
    assert_eq!(app.focus_state.timer.phase, FocusPhase::Focusing);

    focus(&mut app, BLOCK);
    focus(&mut app, FocusMessage::SkipBreak);
    assert_eq!(app.focus_state.timer.phase, FocusPhase::Focusing);
    assert_eq!(app.focus_state.pending_sessions.len(), 2);
}

#[test]
fn an_interrupted_block_counts_only_the_focused_minutes() {
    let ways: [fn(&mut EstudyApp); 5] = [
        |app| focus(app, FocusMessage::Reset),
        |app| focus(app, FocusMessage::SkipPhase),
        |app| focus(app, FocusMessage::FinishEarly),
        |app| focus(app, FocusMessage::Start),
        |app| app.update(AppMessage::WindowClose),
    ];
    for stop in ways {
        let mut app = desk();
        focus(&mut app, FocusMessage::Start);
        focus(&mut app, FocusMessage::TickSeconds(7 * 60 + 30));
        focus(&mut app, FocusMessage::Pause);
        focus(&mut app, FocusMessage::TickSeconds(40 * 60));
        stop(&mut app);

        let blocks = &app.focus_state.pending_sessions;
        assert_eq!(blocks.len(), 1);
        assert_eq!(
            (blocks[0].duration_minutes, blocks[0].interrupted),
            (7, true)
        );
        assert_eq!(app.focus_state.today_focused_minutes, 7);
        assert_eq!(app.focus_state.completed_cycles_today, 0);
    }
}

#[test]
fn less_than_a_minute_leaves_no_record() {
    let mut app = desk();
    focus(&mut app, FocusMessage::Start);
    focus(&mut app, FocusMessage::TickSeconds(40));
    focus(&mut app, FocusMessage::FinishEarly);
    assert_eq!(app.focus_state.pending_sessions, []);
    assert!(!app.focus_state.capture.open);
    assert_eq!(app.focus_state.timer.phase, FocusPhase::Idle);
}

#[test]
fn switching_target_credits_the_previous_one() {
    let mut app = desk();
    let old = app.projects_state.tasks[0].id;
    let open = |title: &str, task_id| FocusMessage::OpenWithTarget {
        title: title.to_string(),
        task_id,
        preset: PomodoroPreset::Deep50_10,
    };
    focus(&mut app, open("Antiga", Some(old)));
    focus(&mut app, FocusMessage::Start);
    focus(&mut app, FocusMessage::TickSeconds(10 * 60));
    focus(&mut app, open("Nova", None));

    let block = &app.focus_state.pending_sessions[0];
    assert_eq!(block.task_id, Some(old));
    assert_eq!(block.title.as_deref(), Some("Antiga"));
    assert_eq!(app.focus_state.active_target_title.as_deref(), Some("Nova"));
}

#[test]
fn going_straight_on_asks_again_after_four_unattended_blocks() {
    let mut app = desk();
    focus(&mut app, FocusMessage::SetAutoContinue(true));
    focus(&mut app, FocusMessage::Start);
    for _ in 0..3 {
        focus(&mut app, BLOCK);
        assert_eq!(app.focus_state.timer.phase, FocusPhase::ShortBreak);
        assert!(!app.focus_state.fullscreen_active);
        focus(&mut app, BREAK);
        assert_eq!(app.focus_state.timer.phase, FocusPhase::Focusing);
    }
    focus(&mut app, BLOCK);
    assert_eq!(app.focus_state.timer.phase, FocusPhase::Completed);
    assert!(app.focus_state.capture.open);
    assert_eq!(app.focus_state.pending_sessions.len(), 4);
}

#[test]
fn invalid_numbers_keep_the_panel_open() {
    let mut app = desk();
    focus(&mut app, FocusMessage::Start);
    focus(&mut app, BLOCK);
    focus(
        &mut app,
        FocusMessage::QuestionsRightChanged("3".to_string()),
    );
    focus(&mut app, FocusMessage::Continue);
    assert!(app.focus_state.capture.error.is_some());
    assert_eq!(app.focus_state.timer.phase, FocusPhase::Completed);
}
