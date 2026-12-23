//! Estado MVU puro para Pomodoro, captura pós-sessão e controle do motor DSP.

use chrono::{DateTime, Duration, NaiveDate, Utc};
use estudy_domain::{
    DspTrack, EntityId, FocusModality, FocusPhase, FocusSessionDraft, PomodoroPreset, PomodoroTimer,
};

/// Rascunho do cartão de captura rápida exibido ao concluir um bloco de foco.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostSessionCaptureDraft {
    /// Controla visibilidade do formulário pós-sessão.
    pub open: bool,
    /// Modalidade de estudo registrada.
    pub modality: FocusModality,
    /// Nota rápida opcional gravada no `SQLite` / `FTS5`.
    pub note_capture: String,
    /// Quantidade total de questões (texto editável).
    pub questions_total_input: String,
    /// Quantidade de acertos (texto editável).
    pub questions_right_input: String,
    /// Erro de validação exibido ao tentar salvar com dados inválidos.
    pub error: Option<String>,
}

impl Default for PostSessionCaptureDraft {
    fn default() -> Self {
        Self {
            open: false,
            modality: FocusModality::Focus,
            note_capture: String::new(),
            questions_total_input: "0".to_string(),
            questions_right_input: "0".to_string(),
            error: None,
        }
    }
}

/// Opções unificadas de tempo exibidas na bandeja do cabeçalho do Pomodoro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusPresetChoice {
    /// Sprint curto (`15/3`).
    Sprint15_3,
    /// Clássico (`25/5`).
    Classic25_5,
    /// Bloco profundo (`50/10`).
    Deep50_10,
    /// Duração personalizada (`Foco / Pausa`).
    Custom,
}

impl FocusPresetChoice {
    /// Pílulas exibidas no `segmented_switch` único do card Pomodoro.
    pub const ALL: [(Self, &'static str); 4] = [
        (Self::Sprint15_3, "15/3"),
        (Self::Classic25_5, "25/5"),
        (Self::Deep50_10, "50/10"),
        (Self::Custom, "Custom"),
    ];
}

/// Mensagens da fatia Pomodoro & Modo Foco.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FocusMessage {
    /// Entra no Modo Foco em tela cheia com o estado atual.
    EnterFullscreen,
    /// Sai da tela cheia preservando o temporizador ativo.
    ExitFullscreen,
    /// Entra no Modo Foco vinculado a uma tarefa ou meta específica.
    OpenWithTarget {
        /// Título contextual exibido no foco.
        title: String,
        /// Identificador opcional da tarefa vinculada.
        task_id: Option<EntityId>,
        /// Preset inicial aplicado.
        preset: PomodoroPreset,
    },
    /// Seleciona um preset de duração (`25/5`, `50/10`, `15/3` ou `Livre`).
    SelectPreset(PomodoroPreset),
    /// Seleciona uma opção da bandeja única (`15/3`, `25/5`, `50/10` ou `Custom`).
    SelectPresetChoice(FocusPresetChoice),
    /// Inicia o bloco de foco atual.
    Start,
    /// Pausa o foco em andamento.
    Pause,
    /// Retoma o foco pausado.
    Resume,
    /// Conclui o bloco atual antecipadamente abrindo a captura pós-sessão.
    FinishEarly,
    /// Reinicia o ciclo atual para `Idle`.
    Reset,
    /// Inicia o intervalo curto de descanso.
    StartBreak,
    /// Avança o relógio interno em `delta_seconds` monotônicos.
    TickSeconds(u32),
    /// Troca a faixa procedural do motor DSP.
    SelectDspTrack(DspTrack),
    /// Altera o volume (`0..=100`).
    SetVolumePercent(u8),
    /// Alterna mudo rápido no dock de áudio.
    ToggleMute,
    /// Seleciona a modalidade na captura pós-sessão.
    SelectModality(FocusModality),
    /// Atualiza a nota rápida capturada ao final do bloco.
    CaptureNoteChanged(String),
    /// Atualiza o campo numérico de questões feitas.
    QuestionsTotalChanged(String),
    /// Atualiza o campo numérico de acertos.
    QuestionsRightChanged(String),
    /// Valida e enfileira a sessão concluída para persistência transacional.
    SavePostSession,
    /// Descarta a captura atual e volta ao repouso.
    DiscardPostSession,
    /// Alterna o Pomodoro do topo (fora da Home) entre comprimido e expandido.
    ToggleTopPomodoroExpanded,
    /// Alterna o card Pomodoro da Home entre comprimido e expandido.
    ToggleHomePomodoroExpanded,
    /// Alterna a exibição dos campos inline de duração personalizada na Home.
    ToggleCustomTiming,
    /// Atualiza os minutos de foco personalizados (estilo Estuddy).
    SetCustomFocusMinutes(String),
    /// Atualiza os minutos de pausa personalizados (estilo Estuddy).
    SetCustomBreakMinutes(String),
    /// Avança manualmente para a próxima etapa do ciclo (Foco -> Pausa -> Repouso).
    SkipPhase,
}

/// Bloco já registrado, para o resumo do dia e da semana.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusLogEntry {
    /// O que foi focado.
    pub title: String,
    /// Início do bloco.
    pub started_at: DateTime<Utc>,
    /// Duração em minutos.
    pub minutes: u32,
}

/// Nome de um bloco sem tarefa nem matéria.
pub const FREE_BLOCK: &str = "Bloco livre";

/// Estado completo do módulo Pomodoro, Modo Foco e Áudio DSP.
#[derive(Debug, Clone)]
#[allow(clippy::struct_excessive_bools)]
pub struct FocusState {
    /// Indica se o Modo Foco ocupa toda a janela ocultando menus e barra superior.
    pub fullscreen_active: bool,
    /// Controla se o Pomodoro do topo (rotas fora da Home) está expandido.
    pub top_pomodoro_expanded: bool,
    /// Controla se o Pomodoro integrado na Home está expandido.
    pub home_pomodoro_expanded: bool,
    /// Exibe os campos manuais de duração somente quando `Custom` estiver selecionado.
    pub custom_timing_open: bool,
    /// Ciclos concluídos hoje na meta diária do Pomodoro.
    pub completed_cycles_today: u32,
    /// Meta diária de ciclos Pomodoro (padrão `4`).
    pub daily_cycles_goal: u32,
    /// Texto editável do campo `Foco (m)` no card Pomodoro.
    pub custom_focus_input: String,
    /// Texto editável do campo `Pausa (m)` no card Pomodoro.
    pub custom_break_input: String,
    /// Máquina de estados pura do cronômetro Pomodoro.
    pub timer: PomodoroTimer,
    /// Instante UTC de início do bloco corrente.
    pub active_started_at: Option<DateTime<Utc>>,
    /// Título da tarefa ou estudo vinculado ao bloco atual.
    pub active_target_title: Option<String>,
    /// ID da tarefa vinculada (quando houver).
    pub active_task_id: Option<EntityId>,
    /// Matéria do ciclo que recebe os minutos do bloco.
    pub active_subject_id: Option<EntityId>,
    /// Paisagem sonora DSP selecionada.
    pub dsp_track: DspTrack,
    /// Volume em porcentagem (`0..=100`).
    pub volume_percent: u8,
    /// Estado de mudo explícito.
    pub muted: bool,
    /// Indica se o áudio DSP deve estar tocando.
    pub audio_playing: bool,
    /// Rascunho de captura rápida pós-sessão.
    pub capture: PostSessionCaptureDraft,
    /// Minutos focados acumulados hoje (carregados do `SQLite` e somados ao salvar).
    pub today_focused_minutes: u32,
    /// Blocos registrados nesta semana, em ordem.
    pub log: Vec<FocusLogEntry>,
    /// Sessões concluídas aguardando gravação transacional pelo shell desktop.
    pub pending_sessions: Vec<FocusSessionDraft>,
    /// Último feedback informativo exibido na tela de foco.
    pub notice: Option<String>,
}

impl Default for FocusState {
    fn default() -> Self {
        Self {
            fullscreen_active: false,
            top_pomodoro_expanded: false,
            home_pomodoro_expanded: true,
            custom_timing_open: false,
            completed_cycles_today: 0,
            daily_cycles_goal: 4,
            custom_focus_input: "25".to_string(),
            custom_break_input: "5".to_string(),
            timer: PomodoroTimer::new(PomodoroPreset::Classic25_5),
            active_started_at: None,
            active_target_title: None,
            active_task_id: None,
            active_subject_id: None,
            dsp_track: DspTrack::BrownRain,
            volume_percent: 70,
            muted: false,
            audio_playing: false,
            capture: PostSessionCaptureDraft::default(),
            today_focused_minutes: 0,
            log: Vec::new(),
            pending_sessions: Vec::new(),
            notice: None,
        }
    }
}

impl FocusState {
    /// Atualiza o estado MVU do Pomodoro, áudio DSP e captura pós-sessão.
    pub fn update(&mut self, message: FocusMessage, now_utc: DateTime<Utc>) {
        match message {
            FocusMessage::EnterFullscreen => self.fullscreen_active = true,
            FocusMessage::ExitFullscreen => self.fullscreen_active = false,
            FocusMessage::OpenWithTarget {
                title,
                task_id,
                preset,
            } => self.open_with_target(title, task_id, preset),
            FocusMessage::SelectPreset(preset) => {
                if self.timer.phase == FocusPhase::Idle || self.timer.phase == FocusPhase::Completed
                {
                    self.timer.apply_preset(preset);
                    self.custom_focus_input = preset.focus_minutes().to_string();
                    self.custom_break_input = preset.break_minutes().to_string();
                    self.custom_timing_open = matches!(preset, PomodoroPreset::Custom { .. });
                    self.capture.open = false;
                }
            }
            FocusMessage::SelectPresetChoice(choice) => self.select_preset_choice(choice),
            FocusMessage::Start => self.start_timer(now_utc),
            FocusMessage::Pause => {
                self.timer.pause();
                self.audio_playing = false;
            }
            FocusMessage::Resume => {
                self.timer.resume();
                self.audio_playing = self.timer.phase == FocusPhase::Focusing;
            }
            FocusMessage::FinishEarly => {
                self.timer.finish_early();
                self.audio_playing = false;
                if self.timer.phase == FocusPhase::Completed {
                    self.capture.open = true;
                }
            }
            FocusMessage::Reset => {
                self.timer.reset();
                self.active_started_at = None;
                self.audio_playing = false;
                self.capture = PostSessionCaptureDraft::default();
            }
            FocusMessage::StartBreak => {
                self.timer.start_break();
                self.audio_playing = false;
            }
            FocusMessage::TickSeconds(delta) => self.handle_tick(delta),
            FocusMessage::SelectDspTrack(track) => self.dsp_track = track,
            FocusMessage::SetVolumePercent(percent) => {
                self.volume_percent = percent.min(100);
            }
            FocusMessage::ToggleMute => self.muted = !self.muted,
            FocusMessage::SelectModality(modality) => self.capture.modality = modality,
            FocusMessage::CaptureNoteChanged(note) => self.capture.note_capture = note,
            FocusMessage::QuestionsTotalChanged(raw) => {
                self.capture.questions_total_input = raw;
                self.capture.error = None;
            }
            FocusMessage::QuestionsRightChanged(raw) => {
                self.capture.questions_right_input = raw;
                self.capture.error = None;
            }
            FocusMessage::SavePostSession => self.save_post_session(now_utc),
            FocusMessage::DiscardPostSession => {
                self.capture = PostSessionCaptureDraft::default();
                self.timer.reset();
                self.active_started_at = None;
            }
            FocusMessage::ToggleTopPomodoroExpanded => {
                self.top_pomodoro_expanded = !self.top_pomodoro_expanded;
            }
            FocusMessage::ToggleHomePomodoroExpanded => {
                self.home_pomodoro_expanded = !self.home_pomodoro_expanded;
            }
            FocusMessage::ToggleCustomTiming => {
                self.custom_timing_open = !self.custom_timing_open;
            }
            FocusMessage::SetCustomFocusMinutes(raw) => {
                self.custom_timing_open = true;
                self.set_custom_focus_minutes(raw);
            }
            FocusMessage::SetCustomBreakMinutes(raw) => {
                self.custom_timing_open = true;
                self.set_custom_break_minutes(raw);
            }
            FocusMessage::SkipPhase => self.skip_phase(),
        }
    }

    /// Retira sessões concluídas pendentes de gravação no `SQLite`.
    pub fn take_pending_sessions(&mut self) -> Vec<FocusSessionDraft> {
        std::mem::take(&mut self.pending_sessions)
    }

    /// Informa se o temporizador exige ticks de 1 segundo no loop de eventos.
    #[must_use]
    pub const fn needs_ticker(&self) -> bool {
        matches!(
            self.timer.phase,
            FocusPhase::Focusing | FocusPhase::ShortBreak
        )
    }

    /// Retorna a opção ativa exibida na bandeja de tempo do card Pomodoro.
    #[must_use]
    pub const fn active_preset_choice(&self) -> FocusPresetChoice {
        if self.custom_timing_open {
            return FocusPresetChoice::Custom;
        }
        match self.timer.preset {
            PomodoroPreset::Sprint15_3 => FocusPresetChoice::Sprint15_3,
            PomodoroPreset::Classic25_5 => FocusPresetChoice::Classic25_5,
            PomodoroPreset::Deep50_10 => FocusPresetChoice::Deep50_10,
            PomodoroPreset::Custom { .. } => FocusPresetChoice::Custom,
        }
    }

    fn select_preset_choice(&mut self, choice: FocusPresetChoice) {
        let target_preset = match choice {
            FocusPresetChoice::Sprint15_3 => Some(PomodoroPreset::Sprint15_3),
            FocusPresetChoice::Classic25_5 => Some(PomodoroPreset::Classic25_5),
            FocusPresetChoice::Deep50_10 => Some(PomodoroPreset::Deep50_10),
            FocusPresetChoice::Custom => None,
        };
        let Some(preset) = target_preset else {
            self.custom_timing_open = true;
            return;
        };
        self.custom_timing_open = false;
        if self.timer.phase == FocusPhase::Idle || self.timer.phase == FocusPhase::Completed {
            self.timer.apply_preset(preset);
            self.custom_focus_input = preset.focus_minutes().to_string();
            self.custom_break_input = preset.break_minutes().to_string();
            self.capture.open = false;
        }
    }

    fn open_with_target(
        &mut self,
        title: String,
        task_id: Option<EntityId>,
        preset: PomodoroPreset,
    ) {
        self.fullscreen_active = true;
        self.active_target_title = Some(title);
        self.active_task_id = task_id;
        self.active_subject_id = None;
        if self.timer.phase == FocusPhase::Idle {
            self.timer.apply_preset(preset);
        }
    }

    fn start_timer(&mut self, now_utc: DateTime<Utc>) {
        self.capture = PostSessionCaptureDraft::default();
        self.notice = None;
        self.active_started_at = Some(now_utc);
        self.timer.start_focus();
        self.audio_playing = true;
    }

    /// Minutos focados em cada dia da semana que começa em `monday`.
    #[must_use]
    pub fn week_minutes(&self, monday: NaiveDate) -> [u32; 7] {
        let mut days = [0; 7];
        for entry in &self.log {
            let offset = (entry.started_at.date_naive() - monday).num_days();
            if let Some(day) = usize::try_from(offset).ok().and_then(|i| days.get_mut(i)) {
                *day += entry.minutes;
            }
        }
        days
    }

    /// Prepara um alvo sem começar nem sair da tela; ignorado com um bloco em andamento.
    pub(crate) fn suggest(&mut self, title: String, task_id: EntityId) {
        if self.timer.phase == FocusPhase::Idle && self.active_target_title.is_none() {
            self.active_target_title = Some(title);
            self.active_task_id = Some(task_id);
        }
    }

    /// Volta a ser um bloco livre.
    pub(crate) fn release_target(&mut self) {
        self.active_target_title = None;
        self.active_task_id = None;
        self.active_subject_id = None;
    }

    /// Número do ciclo atual exibido (`1..=daily_cycles_goal`).
    #[must_use]
    pub const fn current_cycle_number(&self) -> u32 {
        let goal = if self.daily_cycles_goal == 0 {
            4
        } else {
            self.daily_cycles_goal
        };
        (self.completed_cycles_today % goal) + 1
    }

    fn set_custom_focus_minutes(&mut self, raw: String) {
        self.custom_focus_input = raw;
        if let Ok(minutes) = self.custom_focus_input.trim().parse::<u32>()
            && matches!(self.timer.phase, FocusPhase::Idle | FocusPhase::Completed)
        {
            let focus_minutes = minutes.clamp(5, 120);
            let break_minutes = self.timer.preset.break_minutes();
            self.timer.apply_preset(PomodoroPreset::Custom {
                focus_minutes,
                break_minutes,
            });
        }
    }

    fn set_custom_break_minutes(&mut self, raw: String) {
        self.custom_break_input = raw;
        if let Ok(minutes) = self.custom_break_input.trim().parse::<u32>()
            && matches!(self.timer.phase, FocusPhase::Idle | FocusPhase::Completed)
        {
            let focus_minutes = self.timer.preset.focus_minutes();
            let break_minutes = minutes.clamp(1, 30);
            self.timer.apply_preset(PomodoroPreset::Custom {
                focus_minutes,
                break_minutes,
            });
        }
    }

    fn skip_phase(&mut self) {
        self.audio_playing = false;
        match self.timer.phase {
            FocusPhase::Idle | FocusPhase::Focusing | FocusPhase::Paused => {
                self.completed_cycles_today = self.completed_cycles_today.saturating_add(1);
                self.timer.start_break();
            }
            FocusPhase::ShortBreak | FocusPhase::Completed => {
                self.timer.reset();
                self.active_started_at = None;
                self.capture.open = false;
            }
        }
    }

    fn handle_tick(&mut self, delta_seconds: u32) {
        let prev_phase = self.timer.phase;
        let finished = self.timer.advance_seconds(delta_seconds);
        if finished {
            self.audio_playing = false;
            if prev_phase == FocusPhase::Focusing && self.timer.phase == FocusPhase::Completed {
                self.completed_cycles_today = self.completed_cycles_today.saturating_add(1);
                self.capture.open = true;
                self.fullscreen_active = true;
            }
        }
    }

    fn save_post_session(&mut self, now_utc: DateTime<Utc>) {
        let Ok(questions_total) = self.capture.questions_total_input.trim().parse::<u32>() else {
            self.capture.error = Some("Informe um número válido em total de questões.".to_string());
            return;
        };
        let Ok(questions_right) = self.capture.questions_right_input.trim().parse::<u32>() else {
            self.capture.error = Some("Informe um número válido em acertos.".to_string());
            return;
        };

        let duration_minutes = self.timer.focused_minutes_rounded().max(1);
        let started_at = self
            .active_started_at
            .unwrap_or_else(|| now_utc - Duration::minutes(i64::from(duration_minutes)));

        let draft = FocusSessionDraft {
            id: EntityId::new_v7(),
            modality: self.capture.modality,
            duration_minutes,
            questions_total,
            questions_right,
            note_capture: Some(self.capture.note_capture.clone()),
            task_id: self.active_task_id,
            subject_id: self.active_subject_id,
            started_at,
            ended_at: now_utc,
        };

        match draft.clone().validate() {
            Ok(validated) => {
                self.today_focused_minutes = self
                    .today_focused_minutes
                    .saturating_add(validated.draft.duration_minutes);
                self.log.push(FocusLogEntry {
                    title: self
                        .active_target_title
                        .clone()
                        .unwrap_or_else(|| FREE_BLOCK.to_string()),
                    started_at,
                    minutes: duration_minutes,
                });
                self.pending_sessions.push(validated.draft);
                self.notice = Some(format!(
                    "Sessão de {} min registrada (+{} moedas).",
                    duration_minutes, validated.awarded_coins
                ));
                self.capture = PostSessionCaptureDraft::default();
                self.timer.reset();
                self.active_started_at = None;
            }
            Err(err) => {
                self.capture.error = Some(err.to_string());
            }
        }
    }
}
