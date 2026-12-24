//! Painel de exemplo da Início.

use super::{
    BoardFrameStyle, FocusPinItem, GardenPreviewState, HeatmapData, HomeAudioTab,
    HomeDashboardData, MedalBadge, MoodDayEntry, MoodLevel, MoodViewMode, PinboardState,
    ProfileSummary, ProjectCardSummary, QuickCaptureKind, SpotifyCardState, TodayItem,
};

impl HomeDashboardData {
    /// Cria um conjunto inicial realista para preview e onboarding local.
    #[must_use]
    pub fn sample_workspace(display_name: impl Into<String>) -> Self {
        Self {
            profile: ProfileSummary {
                display_name: display_name.into(),
                streak_days: 14,
                coins: 340,
                pinned_medals: vec![
                    MedalBadge {
                        title: "Primeiro Bloco".to_string(),
                        rarity: "Bronze".to_string(),
                    },
                    MedalBadge {
                        title: "Constância 14d".to_string(),
                        rarity: "Prata".to_string(),
                    },
                ],
            },
            today_items: sample_today_items(),
            heatmap: sample_heatmap(),
            pet_badge_label: "Mochi · Focado".to_string(),
            projects: sample_projects(),
            focus_items: sample_focus_items(),
            mood_week: default_mood_week(Some(MoodLevel::Good)),
            mood_view: MoodViewMode::Week,
            mood_year_counts: [48, 64, 31, 14],
            pinboard: PinboardState {
                caption: "Um bloco de foco por vez.".to_string(),
                frame: BoardFrameStyle::Japandi,
            },
            capture_kind: QuickCaptureKind::Task,
            capture_input: String::new(),
            popup: None,
            spotify: SpotifyCardState::default(),
            audio_tab: HomeAudioTab::FocusDsp,
            garden: GardenPreviewState::default(),
        }
    }
}

fn sample_heatmap() -> HeatmapData {
    let mut heatmap = HeatmapData::default();
    for (idx, cell) in heatmap.days.iter_mut().enumerate() {
        let pattern = (idx * 7 + 3) % 13;
        #[allow(clippy::cast_possible_truncation)]
        {
            *cell = if pattern < 4 { 0 } else { (pattern - 3) as u16 };
        }
    }
    heatmap
}

fn sample_today_items() -> Vec<TodayItem> {
    vec![
        TodayItem {
            time_label: "09:00".to_string(),
            title: "Cálculo II · Integrais impróprias".to_string(),
            context: "Estudos".to_string(),
            done: true,
        },
        TodayItem {
            time_label: "14:30".to_string(),
            title: "Revisar wireframes do módulo Projetos".to_string(),
            context: "eStudy".to_string(),
            done: false,
        },
        TodayItem {
            time_label: "19:00".to_string(),
            title: "Leitura · Cap. 4 Clean Architecture".to_string(),
            context: "Estante".to_string(),
            done: false,
        },
    ]
}

fn sample_projects() -> Vec<ProjectCardSummary> {
    vec![
        ProjectCardSummary {
            id: "proj-1".to_string(),
            title: "eStudy Desktop".to_string(),
            status_label: "Em andamento".to_string(),
            todo_count: 4,
            in_progress_count: 2,
            done_count: 8,
        },
        ProjectCardSummary {
            id: "proj-2".to_string(),
            title: "Semestre Engenharia".to_string(),
            status_label: "Em andamento".to_string(),
            todo_count: 6,
            in_progress_count: 1,
            done_count: 5,
        },
        ProjectCardSummary {
            id: "proj-3".to_string(),
            title: "Clube de Leitura".to_string(),
            status_label: "Planejando".to_string(),
            todo_count: 3,
            in_progress_count: 0,
            done_count: 2,
        },
        ProjectCardSummary {
            id: "proj-4".to_string(),
            title: "Notas de Física".to_string(),
            status_label: "Concluído".to_string(),
            todo_count: 0,
            in_progress_count: 0,
            done_count: 12,
        },
    ]
}

fn sample_focus_items() -> Vec<FocusPinItem> {
    vec![
        FocusPinItem {
            id: "pin-1".to_string(),
            title: "Fechar revisão espaçada de Cálculo".to_string(),
            context_label: "Estudos".to_string(),
            completed_pomos: 1,
            estimated_pomos: 2,
        },
        FocusPinItem {
            id: "pin-2".to_string(),
            title: "Implementar grade de projetos".to_string(),
            context_label: "eStudy".to_string(),
            completed_pomos: 2,
            estimated_pomos: 3,
        },
    ]
}

fn default_mood_week(today_mood: Option<MoodLevel>) -> Vec<MoodDayEntry> {
    vec![
        MoodDayEntry {
            day_label: "Seg".to_string(),
            level: Some(MoodLevel::Good),
        },
        MoodDayEntry {
            day_label: "Ter".to_string(),
            level: Some(MoodLevel::Great),
        },
        MoodDayEntry {
            day_label: "Qua".to_string(),
            level: Some(MoodLevel::Steady),
        },
        MoodDayEntry {
            day_label: "Qui".to_string(),
            level: Some(MoodLevel::Good),
        },
        MoodDayEntry {
            day_label: "Sex".to_string(),
            level: Some(MoodLevel::Tired),
        },
        MoodDayEntry {
            day_label: "Sáb".to_string(),
            level: Some(MoodLevel::Great),
        },
        MoodDayEntry {
            day_label: "Hoje".to_string(),
            level: today_mood,
        },
    ]
}
