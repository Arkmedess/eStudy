//! Estado e regras de interação da fatia Home Pessoal Viva.

use super::popup::HomePopup;
use chrono::{DateTime, NaiveDate, Utc};
use estudy_domain::{CalendarEvent, Task, TimelineSlot, build_today_timeline};
use estudy_ui_kit::{BoardFrameStyle, HeatmapData, Icon};
use iced::widget::image;

/// Dados de exemplo para capturas e testes; ficam fora do programa publicado.
#[cfg(any(test, feature = "samples"))]
mod samples;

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
    /// Paisagem sonora procedural.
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
    /// Mostra ou recolhe as horas do `Seu dia` que já passaram.
    ToggleEarlier,
    /// Simula/dispara recarregamento após erro.
    RetryLoad,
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
            mood_week: blank_mood_week(),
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

fn blank_mood_week() -> Vec<MoodDayEntry> {
    ["Seg", "Ter", "Qua", "Qui", "Sex", "Sáb", "Hoje"]
        .map(|day| MoodDayEntry {
            day_label: day.to_string(),
            level: None,
        })
        .to_vec()
}
