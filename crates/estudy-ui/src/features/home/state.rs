//! Estado e regras de interação da fatia Home Pessoal Viva.

use super::popup::HomePopup;
use chrono::{DateTime, NaiveDate, Utc};
use estudy_domain::{CalendarEvent, Task, TimelineSlot, build_today_timeline};
use estudy_ui_kit::{BoardFrameStyle, HeatmapData, Icon};
use iced::widget::image;

/// Limite máximo de itens fixados em "Em foco".
pub const MAX_FOCUS_PINS: usize = 5;

/// Limite máximo de medalhas fixadas na vitrine do perfil.
pub const MAX_PINNED_MEDALS: usize = 3;

/// Blocos oficiais exibidos na Mesa do Dia (`Início` v0.7.1 — Proposta B + A + Jardim).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeDeskCard {
    /// Régua visual horizontal do dia (`08:00..21:00`) no topo da Proposta B.
    DayTimeline,
    /// Check-in compacto de hábitos em pílulas.
    Habits,
    /// Card compacto de Foco / Pomodoro com seletor unificado de áudio (`DSP` / `Música`).
    Pomodoro,
    /// Plano de Hoje unificando compromissos com hora marcada, Matéria da Vez e ações executáveis.
    DailyPlan,
    /// Grafo interativo do Segundo Cérebro estilo Obsidian + painel de leitura legível.
    SecondBrain,
    /// Card do último livro lido na Estante com capa padronizada `2:3`.
    LastBook,
    /// Espaço interativo do futuro jardim botânico e enfeites (estilo Forest / `Snoopy_Vault`).
    GardenPreview,
}

impl GardenPreviewState {
    /// Alterna um enfeite pré-visualizado no canteiro.
    pub fn toggle_ornament(&mut self, ornament: GardenOrnament) {
        if let Some(pos) = self.active_ornaments.iter().position(|o| *o == ornament) {
            self.active_ornaments.remove(pos);
        } else {
            self.active_ornaments.push(ornament);
        }
    }
}

/// Organização oficial da tela `Início` em faixa superior + duas alas assimétricas fluidas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HomeDeskLayoutPlan {
    /// Faixa horizontal superior única (`Proposta B`): Régua do dia e check-in de `Hábitos`.
    pub top_strip: [HomeDeskCard; 2],
    /// Ala esquerda de execução: Pomodoro compacto + Plano de Hoje unificado.
    pub left_wing: [HomeDeskCard; 2],
    /// Ala direita superior: Segundo Cérebro amplo.
    pub right_wing_top: HomeDeskCard,
    /// Ala direita inferior: Leitura (`2:3`) e Jardim & Enfeites.
    pub right_wing_bottom: [HomeDeskCard; 2],
}

/// Retorna a disposição equilibrada oficial da tela `Início`.
#[must_use]
pub const fn home_desk_layout_plan() -> HomeDeskLayoutPlan {
    HomeDeskLayoutPlan {
        top_strip: [HomeDeskCard::DayTimeline, HomeDeskCard::Habits],
        left_wing: [HomeDeskCard::Pomodoro, HomeDeskCard::DailyPlan],
        right_wing_top: HomeDeskCard::SecondBrain,
        right_wing_bottom: [HomeDeskCard::LastBook, HomeDeskCard::GardenPreview],
    }
}

/// Aba ativa do controle unificado de áudio dentro do card Pomodoro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HomeAudioTab {
    /// Paisagem sonora procedural (`-16 LUFS`).
    #[default]
    FocusDsp,
    /// Reprodutor externo conectado via MPRIS / link.
    MusicMpris,
}

impl HomeAudioTab {
    /// Opções exibidas no seletor do player unificado.
    pub const ALL: [(Self, &'static str); 2] = [
        (Self::FocusDsp, "Som de Foco"),
        (Self::MusicMpris, "Música"),
    ];
}

/// Estágio evolutivo da planta do jardim conforme ciclos concluídos hoje (`Snoopy_Vault`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BotanicalStage {
    /// Nível progressivo (`1..=5`).
    pub level: u8,
    /// Nome do estágio botânico.
    pub title: &'static str,
    /// Orientação curta para o usuário.
    pub hint: &'static str,
    /// Ciclos para o próximo nível (`None` no máximo).
    pub next_target_cycles: Option<u32>,
}

/// Calcula o estágio evolutivo da planta do jardim a partir dos ciclos focados hoje.
#[must_use]
pub const fn botanical_stage_for_cycles(cycles: u32) -> BotanicalStage {
    if cycles >= 8 {
        BotanicalStage {
            level: 5,
            title: "Floresta Mágica",
            hint: "Ecossistema completo desbloqueado hoje.",
            next_target_cycles: None,
        }
    } else if cycles >= 6 {
        BotanicalStage {
            level: 4,
            title: "Pinheiro Robusto",
            hint: "Raízes firmes; +2 ciclos para Floresta.",
            next_target_cycles: Some(8),
        }
    } else if cycles >= 4 {
        BotanicalStage {
            level: 3,
            title: "Cerejeira em Flor",
            hint: "Meta diária batida; continue cultivando.",
            next_target_cycles: Some(6),
        }
    } else if cycles >= 2 {
        BotanicalStage {
            level: 2,
            title: "Brotinho Verdejante",
            hint: "Em crescimento; +2 ciclos para Cerejeira.",
            next_target_cycles: Some(4),
        }
    } else if cycles == 1 {
        BotanicalStage {
            level: 1,
            title: "Plântula Ativa",
            hint: "Primeiro ciclo concluído hoje.",
            next_target_cycles: Some(2),
        }
    } else {
        BotanicalStage {
            level: 1,
            title: "Semente Plantada",
            hint: "Inicie um foco para germinar.",
            next_target_cycles: Some(1),
        }
    }
}

/// Enfeites e companhias posicionáveis no canteiro do jardim (`v0.8.0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GardenOrnament {
    /// Mascote gatinho Mochi descansando no canteiro.
    Mochi,
    /// Pedra Zen minimalista.
    ZenStone,
    /// Lanterna de papel japonesa.
    PaperLantern,
    /// Pequenos cogumelos no gramado.
    Mushrooms,
}

impl GardenOrnament {
    /// Todos os enfeites disponíveis para pré-visualização no espaço do jardim.
    pub const ALL: [Self; 4] = [
        Self::Mochi,
        Self::ZenStone,
        Self::PaperLantern,
        Self::Mushrooms,
    ];

    /// Rótulo curto para exibição em chips.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Mochi => "Mochi",
            Self::ZenStone => "Pedra Zen",
            Self::PaperLantern => "Lanterna",
            Self::Mushrooms => "Cogumelos",
        }
    }
}

/// Estado do espaço dedicado ao futuro jardim botânico e enfeites na Home.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GardenPreviewState {
    /// Enfeites visíveis atualmente no canteiro.
    pub active_ornaments: Vec<GardenOrnament>,
}

impl Default for GardenPreviewState {
    fn default() -> Self {
        Self {
            active_ornaments: vec![GardenOrnament::Mochi, GardenOrnament::ZenStone],
        }
    }
}

/// Bloco de compromisso com horário fixo exibido na Agenda sem duplicar tarefas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedScheduleSlot {
    /// Título do compromisso.
    pub title: String,
    /// Minuto de início (`0..1440`).
    pub start_minute: u16,
    /// Minuto de término (`0..1440`).
    pub end_minute: u16,
    /// Indica se é uma tarefa (sempre `false` nos compromissos fixos).
    pub is_task: bool,
    /// Indica se já foi concluído.
    pub is_completed: bool,
    /// Indica se está acontecendo agora.
    pub is_now: bool,
}

/// Retorna apenas compromissos reais de horário fixo (sem duplicar tarefas na Agenda da Home).
#[must_use]
pub fn home_fixed_schedule_slots(
    events: &[CalendarEvent],
    tasks: &[Task],
    now_utc: DateTime<Utc>,
) -> Vec<FixedScheduleSlot> {
    let timeline = build_today_timeline(events, tasks, now_utc);
    timeline
        .slots
        .into_iter()
        .filter_map(|slot| match slot {
            TimelineSlot::Busy {
                title,
                start_minute,
                end_minute,
                is_task: false,
                is_completed,
                ..
            } => Some(FixedScheduleSlot {
                title,
                start_minute,
                end_minute,
                is_task: false,
                is_completed,
                is_now: !is_completed
                    && timeline.now_minute >= start_minute
                    && timeline.now_minute < end_minute,
            }),
            _ => None,
        })
        .collect()
}

/// Estado de carregamento da Home cobrindo os 5 estados obrigatórios de UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HomeLoadState {
    /// Carregamento inicial em andamento.
    Loading,
    /// Falha ao carregar dados com opção de retentativa.
    Error(String),
    /// Dados carregados (pode estar vazio ou populado).
    Ready(Box<HomeDashboardData>),
}

/// Níveis de humor registrados no Diário de Humor (zero emojis, 100% ícones SVG).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MoodLevel {
    /// Ótimo / inspirado.
    Great,
    /// Bom / disposto.
    Good,
    /// Neutro / estável.
    Steady,
    /// Cansado / sobrecarregado.
    Tired,
}

impl MoodLevel {
    /// Todos os níveis selecionáveis na interface.
    pub const ALL: [Self; 4] = [Self::Great, Self::Good, Self::Steady, Self::Tired];

    /// Rótulo legível em português.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Great => "Ótimo",
            Self::Good => "Bom",
            Self::Steady => "Estável",
            Self::Tired => "Cansado",
        }
    }

    /// Ícone SVG correspondente.
    #[must_use]
    pub const fn icon(self) -> Icon {
        match self {
            Self::Great => Icon::Heart,
            Self::Good => Icon::Smile,
            Self::Steady => Icon::Meh,
            Self::Tired => Icon::CloudRain,
        }
    }
}

/// Modo de exibição do Diário de Humor (semana atual ou resumo anual).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoodViewMode {
    /// Últimos 7 dias + seletor rápido de hoje.
    Week,
    /// Resumo acumulado do ano por nível de humor.
    Year,
}

/// Registro diário de humor dos últimos 7 dias.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoodDayEntry {
    /// Abreviação do dia (ex.: `Seg`).
    pub day_label: String,
    /// Humor registrado, se houver.
    pub level: Option<MoodLevel>,
}

/// Medalha exibida na vitrine do Perfil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MedalBadge {
    /// Título curto da conquista.
    pub title: String,
    /// Rótulo de raridade.
    pub rarity: String,
}

/// Resumo do perfil local na coluna esquerda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileSummary {
    /// Nome exibido do usuário.
    pub display_name: String,
    /// Dias seguidos de constância.
    pub streak_days: u32,
    /// Saldo atual de moedas verificado.
    pub coins: i64,
    /// Até 3 medalhas fixadas.
    pub pinned_medals: Vec<MedalBadge>,
}

/// Bloco de horário ou prazo listado no cartão "Hoje".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayItem {
    /// Horário ou prazo curto (ex.: `14:00` ou `Prazo 18h`).
    pub time_label: String,
    /// Título da atividade ou tarefa.
    pub title: String,
    /// Projeto ou disciplina associada.
    pub context: String,
    /// Indica se já foi concluído.
    pub done: bool,
}

/// Resumo de projeto na grade central (2 colunas).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectCardSummary {
    /// Identificador do projeto.
    pub id: String,
    /// Nome do projeto.
    pub title: String,
    /// Status principal único (máximo 1 badge por cartão).
    pub status_label: String,
    /// Contagem em `A fazer`.
    pub todo_count: u16,
    /// Contagem em `Em andamento`.
    pub in_progress_count: u16,
    /// Contagem em `Concluído`.
    pub done_count: u16,
}

/// Item pinado na lista "Em foco" (`X/5`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusPinItem {
    /// Identificador da tarefa ou estudo.
    pub id: String,
    /// Título do item em foco.
    pub title: String,
    /// Origem resumida.
    pub context_label: String,
    /// Pomodoros realizados.
    pub completed_pomos: u16,
    /// Pomodoros estimados.
    pub estimated_pomos: u16,
}

/// Estado do Quadro Personalizável na coluna direita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinboardState {
    /// Título ou legenda exibida no quadro.
    pub caption: String,
    /// Moldura ativa escolhida pelo usuário.
    pub frame: BoardFrameStyle,
}

/// Tipo de item selecionado na barra de captura rápida da Home.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QuickCaptureKind {
    /// Tarefa agendada para hoje.
    #[default]
    Task,
    /// Nota rápida no Segundo Cérebro.
    Note,
    /// Compromisso de hoje na Agenda.
    Event,
}

impl QuickCaptureKind {
    /// Opções exibidas no seletor da barra de captura da Home.
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::Task, "Tarefa"),
        (Self::Note, "Nota"),
        (Self::Event, "Compromisso"),
    ];

    /// Rótulo curto da opção.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Task => "Tarefa",
            Self::Note => "Nota",
            Self::Event => "Compromisso",
        }
    }
}

/// Metadados da última música vinculada/reproduzida no Spotify.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpotifyTrackInfo {
    /// Nome da faixa.
    pub title: String,
    /// Nome do artista ou banda.
    pub artist: String,
    /// URL da capa do álbum (quando disponível via MPRIS ou oEmbed).
    pub cover_url: Option<String>,
    /// Bytes decodificáveis (PNG/JPEG/WebP) da capa do álbum em memória.
    pub cover_bytes: Option<Vec<u8>>,
    /// URL original do Spotify vinculada manualmente, se houver.
    pub track_url: Option<String>,
}

/// Estado do card de Música / Spotify na tela inicial.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SpotifyCardState {
    /// Última faixa sincronizada ou salva pelo usuário.
    pub track: Option<SpotifyTrackInfo>,
    /// Handle reutilizável da capa em cache para evitar decodificação por frame.
    pub cover_handle: Option<image::Handle>,
    /// Indica se o editor inline de link/faixa está aberto.
    pub editing: bool,
    /// Rascunho de URL do Spotify (`open.spotify.com/...`) ou texto livre.
    pub link_input: String,
    /// Rascunho manual do título da faixa.
    pub title_input: String,
    /// Rascunho manual do artista da faixa.
    pub artist_input: String,
    /// Indica se uma sincronização externa está em andamento.
    pub syncing: bool,
    /// Mensagem curta de estado ou aviso (ex.: Spotify fechado).
    pub status_hint: Option<String>,
}

impl SpotifyCardState {
    /// Atualiza a faixa ativa e pré-constrói o `image::Handle` uma única vez quando houver capa.
    pub fn set_track(&mut self, track: Option<SpotifyTrackInfo>) {
        self.cover_handle = track
            .as_ref()
            .and_then(|info| info.cover_bytes.as_ref())
            .filter(|bytes| !bytes.is_empty())
            .map(|bytes| image::Handle::from_bytes(bytes.clone()));
        self.track = track;
    }
}

/// Dados consolidados da tela Home.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomeDashboardData {
    /// Perfil e vitrine de medalhas.
    pub profile: ProfileSummary,
    /// Blocos e prazos do dia ("Hoje").
    pub today_items: Vec<TodayItem>,
    /// Heatmap anual (365 dias).
    pub heatmap: HeatmapData,
    /// Nome e espécie do Pet exibido no canto do Heatmap.
    pub pet_badge_label: String,
    /// Projetos ativos exibidos na grade central.
    pub projects: Vec<ProjectCardSummary>,
    /// Itens fixados em "Em foco" (limitado a 5).
    pub focus_items: Vec<FocusPinItem>,
    /// Últimos 7 dias do Diário de Humor.
    pub mood_week: Vec<MoodDayEntry>,
    /// Modo de visualização ativo no Diário de Humor.
    pub mood_view: MoodViewMode,
    /// Contagem anual acumulada por nível de humor (`[Ótimo, Bom, Estável, Cansado]`).
    pub mood_year_counts: [u16; 4],
    /// Quadro personalizável com moldura.
    pub pinboard: PinboardState,
    /// Tipo alvo selecionado na barra de captura rápida inline.
    pub capture_kind: QuickCaptureKind,
    /// Texto digitado na barra de captura rápida inline.
    pub capture_input: String,
    /// Janela de detalhes aberta.
    pub popup: Option<HomePopup>,
    /// Estado do card da última música do Spotify.
    pub spotify: SpotifyCardState,
    /// Aba ativa do controle unificado de som (`Som de Foco` vs `Música`).
    pub audio_tab: HomeAudioTab,
    /// Estado visual do canteiro e enfeites do futuro jardim botânico.
    pub garden: GardenPreviewState,
}

/// Mensagens da fatia Home.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HomeMessage {
    /// Abre ou atualiza a janela de detalhes da Início.
    OpenPopup(HomePopup),
    /// Fecha a janela de detalhes.
    ClosePopup,
    /// Seleciona o tipo da barra de captura rápida (`Tarefa | Nota | Compromisso`).
    SetCaptureKind(QuickCaptureKind),
    /// Atualiza o texto digitado na barra de captura rápida da Home.
    CaptureInputChanged(String),
    /// Salva o item digitado na barra de captura rápida sem sair da Home.
    SubmitQuickCapture,
    /// Solicita sincronização da faixa atual/última no Spotify desktop (MPRIS).
    RequestSpotifySync,
    /// Recebe o resultado assíncrono da sincronização de faixa do Spotify.
    SpotifyTrackSynced(Result<SpotifyTrackInfo, String>),
    /// Alterna a exibição do editor inline do card Spotify.
    ToggleSpotifyEditor,
    /// Atualiza o campo de URL do Spotify no editor inline.
    SpotifyLinkInputChanged(String),
    /// Atualiza o campo manual de título da música no editor inline.
    SpotifyTitleInputChanged(String),
    /// Atualiza o campo manual de artista da música no editor inline.
    SpotifyArtistInputChanged(String),
    /// Salva o vínculo via link oEmbed do Spotify ou dados manuais digitados.
    SubmitSpotifyManualOrLink,
    /// Alterna entre a trilha DSP de foco e o player de música no card Pomodoro.
    SelectAudioTab(HomeAudioTab),
    /// Alterna um enfeite pré-visualizado no espaço do jardim botânico.
    ToggleGardenOrnament(GardenOrnament),
    /// Armazena os bytes baixados da capa de um livro para exibição na Home.
    BookCoverLoaded {
        /// Identificador do livro (`EntityId::to_string()`).
        book_id: String,
        /// Bytes da imagem da capa.
        bytes: Vec<u8>,
    },
    /// Abre a Estante focando diretamente no último livro lido.
    OpenLastBook,
    /// Seleciona o humor do dia atual (último item da semana).
    SelectTodayMood(MoodLevel),
    /// Alterna entre visão de 7 dias e visão anual do Diário de Humor.
    ToggleMoodViewMode,
    /// Altera a moldura do Quadro Personalizável.
    SelectBoardFrame(BoardFrameStyle),
    /// Alterna conclusão de um item do cartão "Hoje".
    ToggleTodayItem(usize),
    /// Abre o Drawer da Timeline Vertical "Hoje".
    OpenTodayTimeline,
    /// Abre o Calendário diretamente na visão semanal.
    OpenCalendarWeek,
    /// Abre a Agenda já focada e abrindo uma data específica selecionada no mini-calendário.
    OpenCalendarDate(NaiveDate),
    /// Inicia sessão Pomodoro com duração explícita em minutos.
    StartFocusWithMinutes(u16),
    /// Inicia sessão Pomodoro a partir de um item "Em foco".
    StartFocusForPin(String),
    /// Abre popup rápido de visão geral de um projeto sem sair da Home.
    PreviewProject(String),
    /// Abre popup rápido de uma tarefa/item em foco sem sair da Home.
    PreviewFocusPin(String),
    /// Abre diretamente o modal de criação rápida de tarefa a partir do Hero da Home.
    QuickCreateTask,
    /// Navega para Hábitos focando a criação rápida a partir do Hero da Home.
    QuickCreateHabit,
    /// Abre o formulário de novo compromisso na Agenda a partir do Hero da Home.
    QuickCreateEvent,
    /// Cria e abre uma nova nota multi-linha a partir do Hero da Home.
    QuickCreateNote,
    /// Simula/dispara recarregamento após erro.
    RetryLoad,
    /// Cria o primeiro projeto ou tarefa a partir do estado vazio.
    SeedStarterWorkspace,
}

impl HomeDashboardData {
    /// Cria um estado inicial vazio para novos perfis (estado Empty acionável).
    #[must_use]
    pub fn empty(display_name: impl Into<String>) -> Self {
        Self {
            profile: ProfileSummary {
                display_name: display_name.into(),
                streak_days: 0,
                coins: 0,
                pinned_medals: Vec::new(),
            },
            today_items: Vec::new(),
            heatmap: HeatmapData::default(),
            pet_badge_label: "Mochi · Gato Calico".to_string(),
            projects: Vec::new(),
            focus_items: Vec::new(),
            mood_week: default_mood_week(None),
            mood_view: MoodViewMode::Week,
            mood_year_counts: [0; 4],
            pinboard: PinboardState {
                caption: "Seu espaço de inspiração e foco".to_string(),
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

    /// Indica se o usuário ainda não possui projetos, blocos do dia nem itens em foco.
    #[must_use]
    pub fn is_empty_workspace(&self) -> bool {
        self.projects.is_empty() && self.today_items.is_empty() && self.focus_items.is_empty()
    }

    /// Registra o humor do dia atual mantendo os 7 dias da semana.
    pub fn set_today_mood(&mut self, level: MoodLevel) {
        if let Some(today) = self.mood_week.last_mut() {
            today.level = Some(level);
        }
    }

    /// Adiciona um item à lista "Em foco" respeitando o limite máximo de 5 itens.
    pub fn pin_focus_item(&mut self, item: FocusPinItem) -> bool {
        if self.focus_items.len() >= MAX_FOCUS_PINS {
            return false;
        }
        self.focus_items.push(item);
        true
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
