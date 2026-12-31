//! Estado MVU puro para Pomodoro, captura pós-sessão e controle do motor DSP.

use chrono::{DateTime, Duration, NaiveDate, Utc};
use estudy_domain::{
    DspTrack, EntityId, FocusDetails, FocusModality, FocusPhase, FocusSessionDraft, PomodoroPreset,
    PomodoroTimer, Species, Stage,
};

/// Rascunho do cartão de captura rápida exibido ao concluir um bloco de foco.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostSessionCaptureDraft {
    /// Bloco já registrado que está sendo descrito.
    pub session_id: Option<EntityId>,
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
            session_id: None,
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
    /// Encerra o bloco antes do fim, valendo os minutos focados.
    FinishEarly,
    /// Volta ao repouso; um bloco em andamento fica registrado como interrompido.
    Reset,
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
    /// Guarda os detalhes do bloco e para por aqui.
    SavePostSession,
    /// Descansa e segue para o próximo bloco.
    Continue,
    /// Começa o próximo bloco agora, sem pausa.
    SkipBreak,
    /// Seguir de um bloco para o outro sem perguntar.
    SetAutoContinue(bool),
    /// Escolhe a semente do próximo bloco.
    ChooseSeed(Species),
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

/// Blocos seguidos sem nenhum toque antes de voltar a perguntar.
const UNATTENDED_BLOCKS: u32 = 4;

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
    /// Modalidade com que o bloco é registrado, até a pessoa trocar.
    pub active_modality: FocusModality,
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
    /// Detalhes contados depois do bloco, aguardando gravação.
    pub pending_details: Vec<FocusDetails>,
    /// Seguir direto para a pausa e o próximo bloco, sem perguntar.
    pub auto_continue: bool,
    /// Semente do próximo bloco.
    pub seed: Species,
    /// O próximo bloco começa sozinho quando a pausa acabar.
    pub continue_after_break: bool,
    /// Blocos completos desde o último toque da pessoa.
    unattended: u32,
    /// Último feedback informativo exibido na tela de foco.
    pub notice: Option<String>,
    /// Bloco de que fala o aviso, à espera das moedas.
    last_block: Option<EntityId>,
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
            active_modality: FocusModality::Focus,
            dsp_track: DspTrack::Rain,
            volume_percent: 70,
            muted: false,
            audio_playing: false,
            capture: PostSessionCaptureDraft::default(),
            today_focused_minutes: 0,
            log: Vec::new(),
            pending_sessions: Vec::new(),
            pending_details: Vec::new(),
            auto_continue: false,
            seed: Species::Daisy,
            continue_after_break: false,
            unattended: 0,
            notice: None,
            last_block: None,
        }
    }
}

impl FocusState {
    /// Atualiza o estado MVU do Pomodoro, áudio DSP e captura pós-sessão.
    pub fn update(&mut self, message: FocusMessage, now_utc: DateTime<Utc>) {
        if !matches!(message, FocusMessage::TickSeconds(_)) {
            self.unattended = 0;
        }
        match message {
            FocusMessage::EnterFullscreen => self.fullscreen_active = true,
            FocusMessage::ExitFullscreen => self.fullscreen_active = false,
            FocusMessage::OpenWithTarget {
                title,
                task_id,
                preset,
            } => self.open_with_target(title, task_id, preset, now_utc),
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
            FocusMessage::FinishEarly => self.finish_early(now_utc),
            FocusMessage::Reset | FocusMessage::SavePostSession => {
                if self.save_details() {
                    self.interrupt(now_utc);
                }
            }
            FocusMessage::Continue => {
                if self.save_details() {
                    self.rest_then_continue();
                }
            }
            FocusMessage::SkipBreak => {
                if self.save_details() {
                    self.start_timer(now_utc);
                }
            }
            FocusMessage::SetAutoContinue(on) => self.auto_continue = on,
            FocusMessage::ChooseSeed(species) => self.seed = species,
            FocusMessage::TickSeconds(delta) => self.handle_tick(delta, now_utc),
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
            FocusMessage::SkipPhase => self.skip_phase(now_utc),
        }
    }

    /// Retira sessões concluídas pendentes de gravação no `SQLite`.
    pub fn take_pending_sessions(&mut self) -> Vec<FocusSessionDraft> {
        std::mem::take(&mut self.pending_sessions)
    }

    /// Devolve à fila blocos que o banco recusou. Repetir um já gravado não conta de novo.
    pub fn put_back(&mut self, blocks: Vec<FocusSessionDraft>, details: Vec<FocusDetails>) {
        self.pending_sessions.extend(blocks);
        self.pending_details.extend(details);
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
        now_utc: DateTime<Utc>,
    ) {
        // O que já foi focado pertence ao alvo anterior.
        self.save_details();
        self.interrupt(now_utc);
        self.fullscreen_active = true;
        self.active_target_title = Some(title);
        self.active_task_id = task_id;
        self.active_subject_id = None;
        self.active_modality = FocusModality::Focus;
        self.timer.apply_preset(preset);
    }

    fn start_timer(&mut self, now_utc: DateTime<Utc>) {
        self.save_details();
        self.interrupt(now_utc);
        self.notice = None;
        self.capture.modality = self.active_modality;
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
        self.active_modality = FocusModality::Focus;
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

    fn skip_phase(&mut self, now_utc: DateTime<Utc>) {
        match self.timer.phase {
            FocusPhase::Idle | FocusPhase::Focusing | FocusPhase::Paused => {
                self.interrupt(now_utc);
                self.timer.start_break();
            }
            FocusPhase::ShortBreak if self.continue_after_break => self.start_timer(now_utc),
            FocusPhase::ShortBreak | FocusPhase::Completed => {
                self.save_details();
                self.interrupt(now_utc);
            }
        }
    }

    fn handle_tick(&mut self, delta_seconds: u32, now_utc: DateTime<Utc>) {
        if !self.timer.advance_seconds(delta_seconds) {
            return;
        }
        if self.timer.phase == FocusPhase::Completed {
            self.end_block(now_utc, false);
            self.capture.open = true;
            self.unattended += 1;
            if self.auto_continue && self.unattended < UNATTENDED_BLOCKS {
                self.rest_then_continue();
            } else {
                self.fullscreen_active = true;
            }
        } else if self.continue_after_break {
            self.start_timer(now_utc);
        }
    }

    /// Registra os minutos focados. Bloco com menos de um minuto não deixa registro.
    fn end_block(&mut self, now_utc: DateTime<Utc>, interrupted: bool) {
        self.audio_playing = false;
        let minutes = self.timer.focused_minutes_rounded();
        let started_at = self
            .active_started_at
            .take()
            .unwrap_or_else(|| now_utc - Duration::minutes(i64::from(minutes)));
        let draft = FocusSessionDraft {
            id: EntityId::new_v7(),
            modality: self.capture.modality,
            duration_minutes: minutes,
            questions_total: 0,
            questions_right: 0,
            note_capture: None,
            task_id: self.active_task_id,
            subject_id: self.active_subject_id,
            started_at,
            ended_at: now_utc.max(started_at),
            title: self.active_target_title.clone(),
            interrupted,
            species: self.seed,
        };
        let Ok(block) = draft.validate() else {
            self.notice = Some("Menos de um minuto focado: nada foi registrado.".to_string());
            return;
        };
        self.today_focused_minutes = self.today_focused_minutes.saturating_add(minutes);
        self.completed_cycles_today += u32::from(!interrupted);
        self.log.push(FocusLogEntry {
            title: self
                .active_target_title
                .clone()
                .unwrap_or_else(|| FREE_BLOCK.to_string()),
            started_at,
            minutes,
        });
        self.notice = Some(format!("{minutes} min registrados."));
        self.last_block = Some(block.draft.id);
        self.capture.session_id = Some(block.draft.id);
        self.pending_sessions.push(block.draft);
    }

    /// Completa o aviso com as moedas que entraram na carteira, já com o teto do dia.
    pub(crate) fn credited(&mut self, session: EntityId, coins: i64) {
        if coins > 0
            && self.last_block == Some(session)
            && let Some(notice) = &mut self.notice
        {
            self.last_block = None;
            let unit = if coins == 1 { "moeda" } else { "moedas" };
            *notice = format!("{} (+{coins} {unit}).", notice.trim_end_matches('.'));
        }
    }

    /// Encerra o bloco em andamento, se houver, e deixa o relógio parado.
    fn interrupt(&mut self, now_utc: DateTime<Utc>) {
        if self.block_running() {
            self.end_block(now_utc, true);
        }
        self.timer.reset();
        self.active_started_at = None;
        self.audio_playing = false;
        self.continue_after_break = false;
        self.capture = PostSessionCaptureDraft::default();
    }

    /// Tamanho da planta do bloco, pelos minutos já focados.
    #[must_use]
    pub const fn plant_stage(&self) -> Stage {
        Stage::of(self.timer.focused_minutes_rounded())
    }

    /// Há um bloco começado, correndo ou em pausa.
    #[must_use]
    pub const fn block_running(&self) -> bool {
        matches!(self.timer.phase, FocusPhase::Focusing | FocusPhase::Paused)
    }

    fn finish_early(&mut self, now_utc: DateTime<Utc>) {
        if !self.block_running() {
            return;
        }
        self.end_block(now_utc, true);
        if self.capture.session_id.is_some() {
            self.timer.finish_early();
            self.capture.open = true;
        } else {
            self.timer.reset();
        }
    }

    /// Pausa curta e, ao fim dela, o próximo bloco começa sozinho.
    fn rest_then_continue(&mut self) {
        self.timer.start_break();
        self.audio_playing = false;
        self.continue_after_break = true;
    }

    /// Guarda o que foi contado sobre o bloco. Devolve `false` se há um número inválido.
    fn save_details(&mut self) -> bool {
        let Some(session_id) = self.capture.session_id else {
            return true;
        };
        let parse = |raw: &str| match raw.trim() {
            "" => Some(0),
            raw => raw.parse::<u32>().ok(),
        };
        let total = parse(&self.capture.questions_total_input);
        let right = parse(&self.capture.questions_right_input);
        let (Some(questions_total), Some(questions_right)) = (total, right) else {
            self.capture.error = Some("Use só números em questões e acertos.".to_string());
            return false;
        };
        if questions_right > questions_total {
            self.capture.error = Some("Os acertos não podem passar das questões.".to_string());
            return false;
        }
        let note = self.capture.note_capture.trim();
        let details = FocusDetails {
            session_id,
            modality: self.capture.modality,
            questions_total,
            questions_right,
            note: (!note.is_empty()).then(|| note.to_string()),
        };
        self.pending_details.push(details);
        self.capture = PostSessionCaptureDraft::default();
        true
    }
}
