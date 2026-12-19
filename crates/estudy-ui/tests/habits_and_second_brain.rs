//! Testes comportamentais MVU para Hábitos, Segundo Cérebro e ações inline na Home.

#![allow(clippy::expect_used)]

use chrono::DateTime;
use estudy_domain::{FixedClock, NoteKind};
use estudy_ui::{
    AppMessage, AppRoute, BrainEditorTab, EstudyApp, HabitsMessage, HomeDashboardData,
    HomeLoadState, QuickPopup, SecondBrainMessage,
};
use std::sync::Arc;

fn make_app() -> EstudyApp {
    let base = DateTime::from_timestamp(1_760_000_000, 0).expect("timestamp válido");
    let clock = Arc::new(FixedClock::new(base));
    EstudyApp::new(
        clock,
        HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Arthur"))),
    )
}

#[test]
fn should_toggle_habits_create_new_habit_and_shift_week_month() {
    let mut app = make_app();
    let today = app.habits_state.week_start;
    let initial_count = app.habits_state.habits.len();
    let first_id = app.habits_state.habits[0].id;
    let was_done = app.habits_state.habits[0].is_done_on(today);

    app.update(AppMessage::Habits(HabitsMessage::ToggleHabitDate {
        habit_id: first_id,
        date: today,
    }));
    assert_eq!(app.habits_state.habits[0].is_done_on(today), !was_done);

    app.update(AppMessage::Habits(HabitsMessage::NewTitleChanged(
        "Meditar 10m".to_string(),
    )));
    app.update(AppMessage::Habits(HabitsMessage::CreateHabit));
    assert_eq!(app.habits_state.habits.len(), initial_count + 1);
    assert_eq!(
        app.habits_state.habits.last().map(|h| h.title.as_str()),
        Some("Meditar 10m")
    );

    let prev_month = app.habits_state.view_month;
    app.update(AppMessage::Habits(HabitsMessage::ShiftMonth(1)));
    assert_ne!(app.habits_state.view_month, prev_month);
}

#[test]
fn should_create_filter_edit_and_open_second_brain_notes_from_home() {
    let mut app = make_app();
    let initial_notes = app.second_brain_state.notes.len();

    // Selecionar nota direto da Home abre o Popup de leitura rápida sem sair da Home
    let first_note_id = app.second_brain_state.notes[0].id;
    assert_eq!(app.route, AppRoute::Home);
    app.update(AppMessage::SecondBrain(SecondBrainMessage::SelectNote(
        first_note_id,
    )));
    assert_eq!(app.route, AppRoute::Home);
    assert_eq!(app.active_popup(), Some(&QuickPopup::Note(first_note_id)));

    // Abrir outros popups rápidos e fechar com CloseOverlays
    app.update(AppMessage::OpenQuickPopup(QuickPopup::HabitsQuick));
    assert_eq!(app.active_popup(), Some(&QuickPopup::HabitsQuick));
    app.update(AppMessage::CloseOverlays);
    assert_eq!(app.active_popup(), None);

    app.update(AppMessage::Navigate(AppRoute::SecondBrain));
    assert_eq!(app.route, AppRoute::SecondBrain);

    // Criar nova nota abre em modo escrita e permite editar título, corpo, tipo e tags
    app.update(AppMessage::SecondBrain(SecondBrainMessage::CreateNote));
    assert_eq!(app.second_brain_state.notes.len(), initial_notes + 1);
    assert_eq!(app.second_brain_state.editor_tab, BrainEditorTab::Write);

    app.update(AppMessage::SecondBrain(SecondBrainMessage::TitleChanged(
        "Resumo de Rust".to_string(),
    )));
    app.update(AppMessage::SecondBrain(SecondBrainMessage::KindChanged(
        NoteKind::Idea,
    )));
    app.update(AppMessage::SecondBrain(
        SecondBrainMessage::NewTagInputChanged("#sistemas".to_string()),
    ));
    app.update(AppMessage::SecondBrain(SecondBrainMessage::AddTag));

    let selected = app
        .second_brain_state
        .selected_note()
        .expect("nota selecionada");
    assert_eq!(selected.title, "Resumo de Rust");
    assert_eq!(selected.kind, NoteKind::Idea);
    assert!(selected.tags.iter().any(|t| t == "sistemas"));

    app.update(AppMessage::SecondBrain(SecondBrainMessage::SetKindFilter(
        Some(NoteKind::Idea),
    )));
    assert!(
        app.second_brain_state
            .filtered_notes()
            .iter()
            .all(|n| n.kind == NoteKind::Idea)
    );
}

#[test]
fn should_sync_body_editor_when_loading_deleting_or_restoring_notes() {
    let mut app = make_app();
    let sample_notes = app.second_brain_state.notes.clone();
    assert!(sample_notes.len() >= 2);
    let first = sample_notes[0].clone();
    let second = sample_notes[1].clone();

    app.second_brain_state.body_editor = iced::widget::text_editor::Content::new();
    app.second_brain_state.load_notes(sample_notes);
    assert_eq!(
        app.second_brain_state
            .body_editor
            .text()
            .trim_end_matches('\n'),
        first.body_md
    );

    app.update(AppMessage::SecondBrain(SecondBrainMessage::DeleteNote(
        first.id,
    )));
    assert_eq!(
        app.second_brain_state
            .body_editor
            .text()
            .trim_end_matches('\n'),
        second.body_md
    );

    app.update(AppMessage::SecondBrain(SecondBrainMessage::RestoreNote(
        first.clone(),
    )));
    assert_eq!(
        app.second_brain_state
            .body_editor
            .text()
            .trim_end_matches('\n'),
        first.body_md
    );
}

#[test]
fn should_compute_obsidian_note_connections_and_switch_to_graph_tab() {
    use estudy_ui::features::second_brain::{BrainEditorTab, compute_note_connections};

    let mut app = make_app();
    app.update(AppMessage::SecondBrain(SecondBrainMessage::SetEditorTab(
        BrainEditorTab::Graph,
    )));
    assert_eq!(app.second_brain_state.editor_tab, BrainEditorTab::Graph);

    // Garante vínculo explícito por [[wikilink]] e por tag compartilhada.
    app.update(AppMessage::SecondBrain(
        SecondBrainMessage::QuickCaptureNote("Arquitetura Hexagonal".to_string()),
    ));
    let first_id = app.second_brain_state.notes[0].id;
    app.update(AppMessage::SecondBrain(SecondBrainMessage::SelectNote(
        first_id,
    )));
    app.update(AppMessage::SecondBrain(SecondBrainMessage::BodyChanged(
        "Relacionado com [[Arquitetura Hexagonal]].".to_string(),
    )));

    let edges = compute_note_connections(&app.second_brain_state.notes);
    assert!(
        !edges.is_empty(),
        "deve detectar conexões entre notas por wikilink ou tags"
    );
}

#[test]
fn should_list_connected_notes_with_reason_and_keep_graph_nodes_bounded_and_clustered() {
    use estudy_ui::features::second_brain::{
        NoteLinkReason, compute_note_connections, connected_notes_for, layout_graph_nodes_for,
    };
    use iced::Size;

    let mut app = make_app();
    app.update(AppMessage::SecondBrain(
        SecondBrainMessage::QuickCaptureNote("Rust Async".to_string()),
    ));
    let target_id = app.second_brain_state.notes[1].id;
    app.update(AppMessage::SecondBrain(SecondBrainMessage::SelectNote(
        target_id,
    )));
    app.update(AppMessage::SecondBrain(SecondBrainMessage::BodyChanged(
        "Veja também [[Rust Async]].".to_string(),
    )));

    let links = connected_notes_for(&app.second_brain_state.notes, &target_id);
    assert!(
        links
            .iter()
            .any(|item| item.title == "Rust Async" && item.reason == NoteLinkReason::Wikilink),
        "deve expor backlinks/conexões por wikilink na nota selecionada"
    );

    let size = Size::new(640.0, 380.0);
    let edges = compute_note_connections(&app.second_brain_state.notes);
    let points = layout_graph_nodes_for(&app.second_brain_state.notes, &edges, size);
    assert_eq!(points.len(), app.second_brain_state.notes.len());
    for pt in &points {
        assert!(pt.x >= 36.0 && pt.x <= size.width - 36.0);
        assert!(pt.y >= 24.0 && pt.y <= size.height - 28.0);
    }
}

#[test]
fn should_round_trip_obsidian_graph_pan_and_zoom_coordinates() {
    use estudy_ui::features::second_brain::{graph_screen_to_world, graph_world_to_screen};
    use iced::{Point, Size, Vector};

    let size = Size::new(600.0, 400.0);
    let pan = Vector::new(42.0, -18.5);
    let zoom = 1.4;
    let world = Point::new(210.0, 155.0);

    let screen = graph_world_to_screen(world, size, pan, zoom);
    let back = graph_screen_to_world(screen, size, pan, zoom);
    assert!((back.x - world.x).abs() < 1e-3);
    assert!((back.y - world.y).abs() < 1e-3);
}
