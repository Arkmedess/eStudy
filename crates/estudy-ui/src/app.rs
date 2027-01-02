//! Shell principal do aplicativo **eStudy** (MVU puro, sem Topbar global nem segunda sidebar).

mod achievements_desk;
mod day_desk;
mod finance_desk;
mod focus_desk;
mod garden_desk;
mod lock_desk;
mod pet_desk;
mod ritual_desk;
mod routine_desk;
/// Aplicativo preenchido para capturas e testes; fica fora do programa publicado.
#[cfg(any(test, feature = "samples"))]
mod samples;
mod settings_desk;
mod shop_desk;

use crate::features::projects::modals::{view_drag_ghost, view_task_modal};
use chrono::Timelike;
use estudy_domain::{
    BookStatus, ClockPort, EntityId, HabitActivity, NoteKind, PomodoroPreset, RecallRating,
    TaskStatus, TaskTurn, citations, dated_tasks, link_suggestions, parse_quick_entry,
    parse_study_entry, parse_study_tag, same_topic,
};
use estudy_ui_kit::{CosmeticLoadout, EstudyTheme, PetPlace, SIDEBAR_COMPACT_WIDTH, ThemePreset};
use iced::keyboard::{self, Key, Modifiers};
use iced::widget::{column, container, row, stack};
use iced::{Element, Event, Length, Padding, Subscription, mouse};
use std::sync::Arc;

use crate::command_palette::{AppRoute, CommandPaletteState, PaletteAction, PaletteMessage};
use crate::features::achievements::{
    AchievementsMessage, AchievementsState, AchievementsTab, view_achievements,
};
use crate::features::bookshelf::{
    BookshelfMessage, BookshelfState, ReadingLinks, ReadingTab, view_bookshelf,
};
use crate::features::calendar::{
    CalendarMessage, CalendarState, view_create_event_modal, view_today_drawer,
};
use crate::features::days::{DaysMessage, DaysState};
use crate::features::finance::{FinanceMessage, FinanceState, FinanceTab};
use crate::features::focus::{FocusDeskEvent, FocusMessage, FocusState, view_focus_mode};
use crate::features::garden::{GardenMessage, GardenState, GardenTab, view_garden_page};
use crate::features::habits::{HabitsMessage, HabitsState, HabitsTab, view_habits};
use crate::features::home::day_plan::wall_minute;
use crate::features::home::popup::{HomePopup, clock};
use crate::features::home::state::home_fixed_schedule_slots;
use crate::features::home::view_popup;
use crate::features::home::{
    HomeDeskEvent, HomeLoadState, HomeMessage, HomePrefs, HomeViewProps, LayoutMessage,
    MoodViewMode, SpotifyTrackInfo, WeatherSnapshot, view_home,
};
use crate::features::lock::{LockMessage, LockState};
use crate::features::projects::{
    ProjectsMessage, ProjectsState, TasksViewMode, view_focus_request, view_projects,
};
use crate::features::rituals::{Invite, RitualMessage, Rituals};
use crate::features::second_brain::{
    BrainEditorTab, SecondBrainMessage, SecondBrainState, view_note_page,
};
use crate::features::settings::{
    DataRequest, ModeChoice, PetPrefs, SettingsMessage, SettingsState, SettingsTab,
};
use crate::features::shop::{ShopMessage, ShopState, WalletRequest};
use crate::features::studies::{
    LinkItem, NoteLink, NotebookSlot, StudiesMessage, StudiesState, StudiesTab, StudyLinks,
    TopicMessage, view_studies,
};
use crate::shared::day_view::EarlierHours;
use crate::shared::focus_chooser::{ChooserText, view_focus_chooser};
use crate::shell::motion::Motion;
use crate::shell::{backdrop, overlays, sidebar, top_bar, window_frame};

/// Atalhos da revisão em andamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewKey {
    /// `Espaço` mostra a resposta.
    Reveal,
    /// `1` a `4` avaliam.
    Rate(RecallRating),
}

/// Popup rápido contextual sobre a tela ativa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuickPopup {
    /// Leitura e edição rápida multi-linha de uma nota do Segundo Cérebro.
    Note(EntityId),
    /// Checklist rápido de Hábitos de Hoje.
    HabitsQuick,
    /// Controle rápido do Pomodoro sem entrar em tela cheia.
    FocusQuick,
    /// Visão rápida de um Projeto.
    ProjectOverview(EntityId),
    /// Detalhes rápidos de uma tarefa.
    TaskQuick(EntityId),
}

/// Última exclusão reversível armazenada para a ação `Desfazer`.
#[derive(Debug, Clone)]
pub enum UndoAction {
    /// Restaura uma tarefa excluída.
    RestoreTask(estudy_domain::Task),
    /// Restaura um hábito excluído.
    RestoreHabit(estudy_domain::Habit),
    /// Restaura uma nota excluída.
    RestoreNote(estudy_domain::KnowledgeNote),
    /// Restaura um compromisso excluído.
    RestoreEvent(estudy_domain::CalendarEvent),
    /// Restaura os dias de um bloco apagado da rotina.
    RestoreRoutine(Vec<estudy_domain::CalendarEvent>),
    /// Restaura uma matéria excluída do ciclo de estudos.
    RestoreSubject(estudy_domain::StudySubject),
    /// Restaura um livro excluído da estante.
    RestoreBook(estudy_domain::Book),
    /// Refaz o que foi apagado em Finanças.
    RestoreMoney(Vec<estudy_domain::MoneyChange>),
}

/// Mensagens raiz do shell MVU do eStudy.
#[derive(Debug, Clone)]
pub enum AppMessage {
    /// Personalização da `Início`.
    HomeLayout(LayoutMessage),
    /// Resposta da busca de clima feita pelo shell.
    WeatherLoaded(Result<WeatherSnapshot, String>),
    /// Navega para uma rota principal.
    Navigate(AppRoute),
    /// Atualiza as dimensões atuais da janela para layout responsivo real.
    WindowResized(f32, f32),
    /// Solicita minimizar a janela principal (para ambientes sem tiling WM).
    WindowMinimize,
    /// Solicita alternar maximizar/restaurar ("abrir") a janela principal.
    WindowToggleMaximize,
    /// Solicita fechar a janela principal.
    WindowClose,
    /// O botão foi apertado ou solto na faixa do topo.
    WindowBar(window_frame::BarPress),
    /// A faixa do topo foi arrastada: a janela acompanha o ponteiro.
    WindowDrag,
    /// Uma borda foi segurada: a janela muda de tamanho.
    WindowResize(iced::window::Direction),
    /// O sistema maximizou a janela ou a devolveu ao tamanho normal.
    WindowMaximized(bool),
    /// Desfaz a última exclusão registrada no toast de status.
    UndoLastAction,
    /// Mensagem destinada às Conquistas.
    Achievements(AchievementsMessage),
    /// Mensagem destinada ao Jardim.
    Garden(GardenMessage),
    /// Fechar o dia e revisar a semana.
    Ritual(RitualMessage),
    /// Aceita (`true`) ou dispensa o convite que a Início mostra.
    AnswerInvite(bool),
    /// Mensagem destinada à página do dia.
    Days(DaysMessage),
    /// Mensagem destinada a Ajustes.
    Settings(SettingsMessage),
    /// Mensagem destinada à Loja.
    Shop(ShopMessage),
    /// Mensagem destinada a Finanças.
    Finance(FinanceMessage),
    /// Senha do app.
    Lock(LockMessage),
    /// Passou um minuto; só chega com o modo automático ligado.
    MinuteTick,
    /// Dispara o atalho rápido de Foco/Pomodoro em tela cheia.
    QuickFocusShortcut,
    /// Abre ou fecha o popover de notificações e conquistas.
    ToggleNotifications,
    /// Abre ou fecha o menu compacto de módulos.
    ToggleModulesMenu,
    /// Abre ou fecha o painel lateral direito retrátil de foco (`Ctrl+J`).
    ToggleFocusDrawer,
    /// Avança animações transitórias leves (apenas enquanto houver transição em andamento).
    AnimationTick,
    /// Abre ou fecha o balão de fala do pet.
    ToggleMascotBubble,
    /// Fecha menus e overlays abertos uma camada por vez (`Escape`).
    CloseOverlays,
    /// Alterna a barra lateral principal (`216px` <-> `58px`).
    ToggleNavSidebar,
    /// Alterna a barra contextual / principal (`Ctrl+B`).
    ToggleContextSidebar,
    /// Alterna o próximo preset de tema oficial.
    CycleThemePreset,
    /// Alterna entre modo claro e escuro.
    ToggleThemeMode,
    /// Abre ou fecha a Gaveta "Hoje".
    ToggleTodayDrawer,
    /// Tecla da revisão de Estudos.
    ReviewKey(ReviewKey),
    /// Fecha o banner de status transitório.
    DismissBanner,
    /// O pet terminou de comemorar.
    CheerOver,
    /// Um aviso com este texto já ficou na tela tempo suficiente.
    NoticeOver(String),
    /// Abre um popup de visualização rápida sobre a tela atual.
    OpenQuickPopup(QuickPopup),
    /// Fecha o popup de visualização rápida.
    CloseQuickPopup,
    /// Mensagem destinada à Barra de Comando (`Ctrl+K`).
    Palette(PaletteMessage),
    /// Mensagem destinada à fatia Home.
    Home(HomeMessage),
    /// Mensagem destinada à fatia Tarefas / Projetos.
    Projects(ProjectsMessage),
    /// Mensagem destinada à fatia Agenda / Calendário.
    Calendar(CalendarMessage),
    /// Mensagem destinada ao módulo Pomodoro, Modo Foco e Áudio DSP.
    Focus(FocusMessage),
    /// Ação da tela de Foco que envolve outros módulos.
    FocusDesk(FocusDeskEvent),
    /// Mensagem destinada ao módulo de Hábitos.
    Habits(HabitsMessage),
    /// Mensagem destinada ao módulo Segundo Cérebro.
    SecondBrain(SecondBrainMessage),
    /// Mensagem destinada ao módulo de Estudos.
    Studies(StudiesMessage),
    /// Mensagem destinada à Estante de Leituras.
    Bookshelf(BookshelfMessage),
}

/// Estado do balão de fala do pet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MascotBubbleState {
    /// Balão recolhido.
    #[default]
    Closed,
    /// Balão visível junto do pet.
    Open,
}

impl MascotBubbleState {
    /// Informa se o balão está aberto.
    #[must_use]
    pub const fn is_open(self) -> bool {
        matches!(self, Self::Open)
    }

    const fn toggle(self) -> Self {
        match self {
            Self::Closed => Self::Open,
            Self::Open => Self::Closed,
        }
    }
}

/// Efeitos declarativos retornados por [`EstudyApp::update_with_effects`] ao shell hospedeiro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AppEffects {
    /// Indica necessidade de sincronizar mutações pendentes no armazenamento local.
    pub persist_dirty: bool,
    /// Indica possível alteração no estado do motor de áudio DSP.
    pub sync_audio: bool,
    /// Indica possível tarefa em segundo plano (Spotify / busca de capas).
    pub drain_background: bool,
}

/// Camada exclusiva de popover, lançador ou popup rápido aberta sobre o palco principal.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ActiveOverlay {
    /// Nenhuma camada global aberta.
    #[default]
    None,
    /// Popover de notificações e conquistas.
    Notifications,
    /// Menu compacto de módulos.
    ModulesMenu,
    /// Painel lateral direito retrátil de foco (`Ctrl+J`).
    FocusDrawer,
    /// Popup rápido contextual sobre a tela ativa.
    QuickPopup(QuickPopup),
}

/// Quanto um aviso fica na tela; com `Desfazer`, dá mais tempo de decidir.
const NOTICE_TIME: std::time::Duration = std::time::Duration::from_secs(5);
const UNDO_TIME: std::time::Duration = std::time::Duration::from_secs(10);
/// A versão nova continua em Ajustes depois que o aviso do topo sai.
const VERSION_TIME: std::time::Duration = std::time::Duration::from_secs(20);

/// Quanto dura a comemoração do pet.
const CHEER_TIME: std::time::Duration = std::time::Duration::from_secs(4);
/// Avanço por quadro de 16ms: cerca de sete quadros por animação.
const ANIMATION_STEP: f32 = 0.16;

/// Estado completo da interface do eStudy (testável sem janela nem GPU).
pub struct EstudyApp {
    clock: Arc<dyn ClockPort>,
    /// Rota atual exibida no palco principal.
    pub route: AppRoute,
    /// Slots cosméticos e tema ativo.
    pub loadout: CosmeticLoadout,
    /// Estado da Barra de Comando (`Ctrl+K`).
    pub palette: CommandPaletteState,
    /// Camada modal/popover exclusiva ativa no shell.
    pub active_overlay: ActiveOverlay,
    /// Balão de fala do pet na Início.
    pub mascot_bubble: MascotBubbleState,
    /// Indica se a barra lateral está expandida (`216px`) ou em trilho limpo de ícones (`58px`).
    pub nav_sidebar_open: bool,
    /// Estado da fatia Home.
    pub home_state: HomeLoadState,
    /// Estado da fatia Tarefas & Projetos.
    pub projects_state: ProjectsState,
    /// Estado da fatia Agenda & Calendário.
    pub calendar_state: CalendarState,
    /// Estado da fatia Pomodoro, Modo Foco e Áudio DSP.
    pub focus_state: FocusState,
    /// Estado do Jardim.
    pub garden_state: GardenState,
    /// Conquistas: medalhas, sequência e itens.
    pub achievements: AchievementsState,
    known: Option<achievements_desk::Known>,
    /// Estado da fatia Hábitos.
    pub habits_state: HabitsState,
    /// Estado da fatia Segundo Cérebro.
    pub second_brain_state: SecondBrainState,
    /// Estado da fatia Estudos.
    pub studies_state: StudiesState,
    /// Estado da fatia Estante de Leituras.
    pub bookshelf_state: BookshelfState,
    /// Rituais: horários, prioridades e o fechamento do dia em andamento.
    pub rituals: Rituals,
    /// Página do dia: data aberta, mês visto e busca.
    pub days_state: DaysState,
    /// Mensagem de feedback transitório da ação mais recente.
    pub status_banner: Option<String>,
    /// Última ação destrutiva reversível via botão `Desfazer`.
    pub undo_action: Option<UndoAction>,
    /// Dimensões lógicas atuais da janela (`largura, altura`).
    pub window_size: (f32, f32),
    /// Rascunho editável do nome do usuário na tela Ajustes.
    pub display_name_draft: String,
    /// Solicitação pendente para sincronizar a faixa atual/última do Spotify desktop (MPRIS).
    pub pending_spotify_sync: bool,
    /// URL pendente do Spotify (`oembed`) para resolver título, autor e capa em segundo plano.
    pub pending_spotify_oembed_url: Option<String>,
    /// Faixa do Spotify recém-atualizada aguardando persistência local pelo shell desktop.
    pub pending_spotify_persist: Option<SpotifyTrackInfo>,
    /// Personalização da tela `Início`.
    pub home_prefs: HomePrefs,
    /// Estado de Ajustes.
    pub settings_state: SettingsState,
    /// Senha do app.
    pub lock: LockState,
    /// O pet: aparência, lugares e laço.
    pub pet: PetPrefs,
    /// O que o pet está comemorando; some sozinho.
    pub cheer: Option<String>,
    /// Aviso de versão que já foi mostrado no topo.
    seen_version: Option<String>,
    /// Maior número de tarefas concluídas já premiado, para reabrir e concluir não render de novo.
    pub(crate) tasks_rewarded: usize,
    /// Pedido de Ajustes que mexe em arquivos, à espera do shell desktop.
    pub pending_data: Option<DataRequest>,
    /// Estado de Finanças.
    pub finance_state: FinanceState,
    /// Estado da Loja.
    pub shop_state: ShopState,
    /// Pedido da Loja que mexe na carteira, à espera do shell desktop.
    pub pending_wallet: Option<WalletRequest>,
    /// Visual que a pessoa está provando; nunca é gravado.
    trial: Option<shop_desk::Trial>,
    /// Cidade cujo clima o shell desktop deve buscar.
    pub pending_weather_city: Option<String>,
    /// Voltam a se recolher ao sair da Início.
    pub(crate) earlier_hours: EarlierHours,
    /// Último resultado da busca de clima.
    pub weather: Option<Result<WeatherSnapshot, String>>,
    /// Janela maximizada: as bordas deixam de mudar o tamanho.
    maximized: bool,
    /// Aperto na faixa do topo que ainda pode virar arraste.
    bar_press: window_frame::BarPress,
    /// Progresso da transição suave do painel direito (`0.0..=1.0`, `0%` CPU quando em repouso).
    focus_drawer_progress: f32,
    /// Quanto a barra lateral já abriu (`0..=1`).
    sidebar_progress: f32,
    /// Quanto a tela recém-aberta já subiu ao lugar (`0..=1`).
    page_progress: f32,
    page_motion: Motion,
    /// Onde a pessoa estava antes de abrir a tela de Foco.
    focus_return: AppRoute,
}

impl EstudyApp {
    /// Aplicativo sem nenhum dado; quem abre o banco preenche o que houver nele.
    #[must_use]
    pub fn empty(clock: Arc<dyn ClockPort>, home_state: HomeLoadState) -> Self {
        let today = clock.now().date_naive();
        let display_name_draft = match &home_state {
            HomeLoadState::Ready(data) => data.profile.display_name.clone(),
            _ => "Estudante".to_string(),
        };
        Self {
            clock,
            route: AppRoute::Home,
            loadout: CosmeticLoadout::default(),
            palette: CommandPaletteState::new(),
            active_overlay: ActiveOverlay::None,
            mascot_bubble: MascotBubbleState::Closed,
            nav_sidebar_open: false,
            home_state,
            projects_state: ProjectsState::empty(today),
            calendar_state: CalendarState::empty(today),
            focus_state: FocusState::default(),
            garden_state: GardenState::default(),
            achievements: AchievementsState::default(),
            known: None,
            habits_state: HabitsState::empty(today),
            second_brain_state: SecondBrainState::empty(),
            studies_state: StudiesState::empty(),
            bookshelf_state: BookshelfState::empty(today),
            rituals: Rituals::default(),
            days_state: DaysState::default(),
            status_banner: None,
            undo_action: None,
            window_size: (1360.0, 840.0),
            display_name_draft,
            pending_spotify_sync: false,
            pending_spotify_oembed_url: None,
            pending_spotify_persist: None,
            home_prefs: HomePrefs::default(),
            settings_state: SettingsState::default(),
            lock: LockState::default(),
            pet: PetPrefs {
                since: Some(today),
                ..PetPrefs::default()
            },
            cheer: None,
            seen_version: None,
            tasks_rewarded: 0,
            pending_data: None,
            finance_state: FinanceState::default(),
            shop_state: ShopState::default(),
            pending_wallet: None,
            trial: None,
            pending_weather_city: None,
            earlier_hours: EarlierHours::default(),
            weather: None,
            maximized: false,
            bar_press: window_frame::BarPress::Released,
            focus_drawer_progress: 0.0,
            sidebar_progress: 1.0,
            page_progress: 1.0,
            page_motion: Motion::default(),
            focus_return: AppRoute::Home,
        }
    }

    /// Informa se o temporizador Pomodoro precisa de pulso periódico de 1 segundo.
    #[must_use]
    pub const fn is_focus_ticking(&self) -> bool {
        self.focus_state.needs_ticker()
    }

    /// Informa se há pílula flutuante de foco ou aviso transitório ativo.
    #[must_use]
    pub const fn has_active_status_dock(&self) -> bool {
        self.focus_state.needs_ticker() || self.status_banner.is_some()
    }

    /// Lista canônica de rotas funcionais expostas na navegação primária seguindo a ordem da Proposta B.
    #[must_use]
    pub const fn primary_nav_routes() -> &'static [AppRoute] {
        &[
            AppRoute::Home,
            AppRoute::Studies,
            AppRoute::Projects,
            AppRoute::Bookshelf,
            AppRoute::GardenAndPets,
            AppRoute::Habits,
            AppRoute::Finance,
            AppRoute::Achievements,
            AppRoute::Shop,
        ]
    }

    /// Rotas da barra lateral; a Loja, a última, some quando está escondida.
    fn nav_routes(&self) -> &'static [AppRoute] {
        let routes = Self::primary_nav_routes();
        match routes.split_last() {
            Some((AppRoute::Shop, others)) if self.shop_state.hidden => others,
            _ => routes,
        }
    }

    /// Calcula a saudação adequada ao horário fornecido pelo [`ClockPort`].
    #[must_use]
    pub fn greeting(&self) -> &'static str {
        let hour = self.clock.now().hour();
        if hour < 12 {
            "Bom dia"
        } else if hour < 18 {
            "Boa tarde"
        } else {
            "Boa noite"
        }
    }

    /// Informa se o popover de notificações está aberto.
    #[must_use]
    pub const fn is_notifications_open(&self) -> bool {
        matches!(self.active_overlay, ActiveOverlay::Notifications)
    }

    /// Informa se o menu compacto de módulos está aberto.
    #[must_use]
    pub const fn is_modules_menu_open(&self) -> bool {
        matches!(self.active_overlay, ActiveOverlay::ModulesMenu)
    }

    /// Retorna o popup rápido ativo sobre a tela, se houver.
    #[must_use]
    pub const fn active_popup(&self) -> Option<&QuickPopup> {
        match &self.active_overlay {
            ActiveOverlay::QuickPopup(popup) => Some(popup),
            _ => None,
        }
    }

    /// Quantidade de tarefas ainda em aberto para exibir no badge da barra lateral.
    #[must_use]
    pub fn open_tasks_count(&self) -> usize {
        self.projects_state.open_tasks_count()
    }

    /// Fala curta do pet, conforme o que está acontecendo.
    #[must_use]
    pub fn mascot_contextual_message(&self) -> String {
        if self.is_focus_ticking() {
            let mins = self.focus_state.timer.remaining_seconds().div_ceil(60);
            return format!("Shh… faltam {mins} min. Fico quietinho aqui.");
        }
        if !(5..23).contains(&self.clock.now().hour()) {
            return "Já é tarde. Amanhã a gente continua.".to_string();
        }
        match self.open_tasks_count() {
            0 => "Nada pendente. Que tal ler um pouco?".to_string(),
            1 => "Só falta uma tarefa. Vamos nela?".to_string(),
            open => format!("{open} tarefas abertas. Começa por uma leve!"),
        }
    }

    /// Retorna a largura útil da área de conteúdo considerando o trilho fixo (`58px`),
    /// já que a barra lateral expandida atua em camada sobreposta sem causar reflow.
    #[must_use]
    pub fn effective_content_width(&self) -> f32 {
        (self.window_size.0 - SIDEBAR_COMPACT_WIDTH).max(320.0)
    }

    /// Processa uma mensagem MVU atualizando o estado puro do aplicativo.
    pub fn update(&mut self, message: AppMessage) {
        let _ = self.update_with_effects(message);
    }

    /// Processa uma mensagem MVU retornando quais efeitos externos devem rodar no shell.
    pub fn update_with_effects(&mut self, message: AppMessage) -> AppEffects {
        if self.lock.is_locked() && !lock_desk::passes_locked(&message) {
            return AppEffects::default();
        }
        self.habits_state.turn_day(self.clock.now().date_naive());
        let mut effects = Self::effects_for(&message);
        let focus_before = self.focus_unsaved();
        let tasks_before = self.projects_state.tasks.len();
        let screen_before = self.screen();
        let sessions_before = self.studies_state.sessions.len();
        self.end_trial_on(&message);
        // Desfazer uma exclusão devolve tarefas prontas: não é conquista nova.
        let moment = (!matches!(message, AppMessage::UndoLastAction)).then(|| self.moment());
        match message {
            AppMessage::HomeLayout(message) => self.apply_home_layout(message),
            AppMessage::WeatherLoaded(result) => self.weather = Some(result),
            AppMessage::Navigate(route) => self.navigate(route),
            AppMessage::WindowResized(w, h) => {
                self.window_size = (w, h);
            }
            AppMessage::WindowMaximized(on) => self.maximized = on,
            // Quem mexe na janela é o shell desktop.
            AppMessage::WindowMinimize | AppMessage::WindowResize(_) => {}
            // Daqui em diante o sistema fica com o ponteiro, e o app não vê o botão soltar.
            AppMessage::WindowToggleMaximize | AppMessage::WindowDrag => {
                self.bar_press = window_frame::BarPress::Released;
            }
            AppMessage::WindowBar(press) => self.bar_press = press,
            // Fechar no meio do bloco não perde o que já foi focado.
            AppMessage::WindowClose => {
                self.focus_state
                    .update(FocusMessage::Reset, self.clock.now());
            }
            AppMessage::UndoLastAction => self.apply_undo_action(),
            AppMessage::Settings(message) => self.handle_settings_message(message),
            AppMessage::Shop(message) => self.handle_shop_message(message),
            AppMessage::Finance(message) => self.handle_finance_message(message),
            AppMessage::Lock(message) => self.handle_lock_message(message),
            AppMessage::MinuteTick => self.apply_mode(),
            AppMessage::CheerOver => self.cheer = None,
            AppMessage::NoticeOver(text) => self.retire_notice(text),
            AppMessage::QuickFocusShortcut => {
                self.active_overlay = ActiveOverlay::None;
                self.focus_state.fullscreen_active = true;
                self.suggest_focus_target();
            }
            AppMessage::ToggleNotifications
            | AppMessage::ToggleModulesMenu
            | AppMessage::ToggleFocusDrawer
            | AppMessage::AnimationTick
            | AppMessage::ToggleMascotBubble
            | AppMessage::CloseOverlays
            | AppMessage::OpenQuickPopup(_)
            | AppMessage::CloseQuickPopup
            | AppMessage::ToggleNavSidebar
            | AppMessage::ToggleContextSidebar
            | AppMessage::CycleThemePreset
            | AppMessage::ToggleThemeMode
            | AppMessage::ToggleTodayDrawer
            | AppMessage::DismissBanner => self.handle_shell_ui_message(message),
            AppMessage::Palette(msg) => self.handle_palette_message(msg),
            AppMessage::Home(msg) => self.handle_home_message(msg),
            AppMessage::Projects(msg) => self.handle_projects_message(msg),
            AppMessage::Calendar(msg) => self.handle_calendar_message(msg),
            AppMessage::Focus(msg) => self.handle_focus_message(msg),
            AppMessage::FocusDesk(event) => self.handle_focus_desk(event),
            AppMessage::Achievements(msg) => self.achievements.update(msg),
            AppMessage::Garden(msg) => self.handle_garden_message(msg),
            AppMessage::Days(msg) => self.handle_days_message(msg),
            AppMessage::Ritual(msg) => self.handle_ritual(msg),
            AppMessage::AnswerInvite(accepted) => self.answer_invite(accepted),
            AppMessage::Habits(msg) => self.handle_habits_message(msg),
            AppMessage::SecondBrain(msg) => self.handle_second_brain_message(msg),
            AppMessage::Studies(msg) => self.handle_studies_message(msg),
            AppMessage::ReviewKey(key) => self.handle_review_key(key),
            AppMessage::Bookshelf(msg) => self.handle_bookshelf_message(msg),
        }
        self.open_agenda_in_tasks();
        self.open_brain_in_notebook();
        self.sync_notebook_page();
        self.finish_note_when_leaving();
        if self.projects_state.tasks.len() > tasks_before {
            effects.persist_dirty = true;
            self.link_tagged_tasks(tasks_before);
        }
        effects.persist_dirty |= self.credit_focus(focus_before);
        self.mark_study_habits(sessions_before);
        if let Some(before) = moment {
            self.celebrate(before);
        }
        if effects.persist_dirty {
            self.follow_achievements();
        }
        let screen = self.screen();
        if screen != screen_before {
            self.page_motion =
                Motion::between(screen.5 != screen_before.5, screen.0 != screen_before.0);
            self.page_progress = 0.0;
        }
        if !self.settings_state.animations {
            self.snap_animations();
        }
        effects
    }

    fn navigate(&mut self, route: AppRoute) {
        // `Ctrl+0` não abre uma Loja escondida.
        if route == AppRoute::Shop && self.shop_state.hidden {
            return;
        }
        self.projects_state.flush_deferred();
        self.projects_state.context_menu = None;
        self.earlier_hours = EarlierHours::default();
        // A barra continua como a pessoa deixou: ela fecha no `‹`, fora ou com `Esc`.
        if route == AppRoute::Focus && self.route != AppRoute::Focus {
            self.focus_return = self.route;
        }
        if route == AppRoute::Focus {
            self.suggest_focus_target();
        }
        if route == AppRoute::Habits {
            self.habits_state.go_to(self.clock.now().date_naive());
        }
        self.focus_state.fullscreen_active = false;
        self.route = route;
        self.palette.close();
        self.active_overlay = ActiveOverlay::None;
        self.mascot_bubble = MascotBubbleState::Closed;
    }

    /// O Segundo Cérebro mora no caderno dos Estudos: quem pede por ele cai nas soltas.
    fn open_brain_in_notebook(&mut self) {
        if self.route == AppRoute::SecondBrain {
            self.open_studies(StudiesMessage::Topic(TopicMessage::OpenInbox));
        }
    }

    fn open_studies(&mut self, message: StudiesMessage) {
        let now = self.clock.now();
        self.route = AppRoute::Studies;
        self.studies_state
            .update(StudiesMessage::SetTab(StudiesTab::CycleAndReviews), now);
        self.studies_state.update(message, now);
    }

    /// Mantém no editor uma anotação da página que o caderno está mostrando.
    fn sync_notebook_page(&mut self) {
        if self.on_day_page() {
            return self.sync_day_page();
        }
        self.second_brain_state.drop_blank_days(None);
        if self.route != AppRoute::Studies {
            return;
        }
        let notes = self.second_brain_state.notes.iter();
        let existing: Vec<EntityId> = notes.filter(|n| n.day.is_none()).map(|n| n.id).collect();
        let page = self.studies_state.page_notes(&existing);
        let selected = self.second_brain_state.selected_note_id;
        if !selected.is_some_and(|id| page.contains(&id))
            && let Some(first) = page.first()
        {
            self.select_note(*first);
        }
    }

    fn select_note(&mut self, id: EntityId) {
        self.tasks_from_note();
        let now = self.clock.now();
        self.second_brain_state
            .update(SecondBrainMessage::SelectNote(id), now);
    }

    /// Abre a anotação na página onde ela está guardada.
    fn open_note_in_notebook(&mut self, id: EntityId) {
        let mut notes = self.second_brain_state.notes.iter();
        if let Some(day) = notes.find(|n| n.id == id).and_then(|n| n.day) {
            return self.open_day(day);
        }
        self.route = AppRoute::Studies;
        let now = self.clock.now();
        self.studies_state
            .update(StudiesMessage::SetTab(StudiesTab::CycleAndReviews), now);
        self.studies_state.show_note(id);
        self.select_note(id);
    }

    /// Texto sem tempo, questões nem matéria é uma anotação solta.
    fn capture_loose_note(&mut self) -> bool {
        let line = self.studies_state.quick_entry.trim().to_string();
        let entry = parse_study_entry(&line, &self.studies_state.subjects);
        let study = entry.minutes.is_some() || entry.questions.is_some() || entry.subject.is_some();
        if line.is_empty() || study {
            return false;
        }
        let is_url =
            line.starts_with("http://") || line.starts_with("https://") || line.starts_with("www.");
        let title: String = line.chars().take(60).collect();
        let Some(id) = self.add_note(&title) else {
            return false;
        };
        self.select_note(id);
        let now = self.clock.now();
        if is_url {
            self.second_brain_state
                .update(SecondBrainMessage::KindChanged(NoteKind::Link), now);
            self.second_brain_state
                .update(SecondBrainMessage::SourceUrlChanged(line), now);
        } else {
            self.second_brain_state
                .update(SecondBrainMessage::KindChanged(NoteKind::Idea), now);
        }
        self.studies_state.quick_entry.clear();
        self.open_studies(StudiesMessage::Topic(TopicMessage::OpenInbox));
        self.status_banner = Some("Guardado em Soltas.".to_string());
        true
    }

    /// Cria a anotação e devolve o identificador dela.
    fn add_note(&mut self, title: &str) -> Option<EntityId> {
        let now = self.clock.now();
        let before: Vec<EntityId> = self.second_brain_state.notes.iter().map(|n| n.id).collect();
        self.second_brain_state
            .update(SecondBrainMessage::QuickCaptureNote(title.to_string()), now);
        let mut created = self.second_brain_state.notes.iter().map(|n| n.id);
        created.find(|id| !before.contains(id))
    }

    fn card_from_selection(&mut self, title: &str) {
        let excerpt = self.second_brain_state.body_editor.selection();
        let Some(excerpt) = excerpt.filter(|text| !text.trim().is_empty()) else {
            self.status_banner = Some("Selecione um trecho para virar cartão.".to_string());
            return;
        };
        let today = self.clock.now().date_naive();
        self.studies_state
            .card_from_excerpt(title, excerpt.trim().to_string(), today);
        self.status_banner = Some(format!("Cartão criado para \"{title}\"."));
    }

    fn file_loose_note(&mut self, note_id: EntityId, subject_id: EntityId) {
        let notes = self.second_brain_state.notes.iter();
        let Some(title) = notes
            .clone()
            .find(|n| n.id == note_id)
            .map(|n| n.title.clone())
        else {
            return;
        };
        self.studies_state.file_note(subject_id, &title, note_id);
        let subject = self.studies_state.subject_name(&subject_id).to_string();
        self.status_banner = Some(format!("Guardada em {subject}."));
    }

    /// A Agenda não tem mais tela própria: quem pede por ela cai em `Tarefas · Mês`.
    fn open_agenda_in_tasks(&mut self) {
        if self.route != AppRoute::Calendar {
            return;
        }
        self.route = AppRoute::Projects;
        let now = self.clock.now();
        self.projects_state.update(
            ProjectsMessage::SetTasksViewMode(TasksViewMode::Calendar),
            now,
        );
    }

    /// Começa o foco já confirmado, sem tirar a pessoa da tela em que está.
    fn start_requested_focus(&mut self, preset: PomodoroPreset) {
        let Some(task_id) = self.projects_state.focus_request.take() else {
            return;
        };
        let title = self
            .projects_state
            .tasks
            .iter()
            .find(|task| task.id == task_id)
            .map_or_else(|| "Tarefa em foco".to_string(), |task| task.title.clone());
        let now = self.clock.now();
        self.focus_state.update(
            FocusMessage::OpenWithTarget {
                title,
                task_id: Some(task_id),
                preset,
            },
            now,
        );
        self.focus_state.active_subject_id = self.studies_state.subject_of_task(task_id);
        self.focus_state.update(FocusMessage::Start, now);
        self.focus_state.fullscreen_active = false;
        self.undo_action = None;
    }

    fn apply_home_layout(&mut self, message: LayoutMessage) {
        let asked_city = message == LayoutMessage::SubmitCity;
        let changed = self.home_prefs.apply(message);
        // Salvar a mesma cidade depois de um erro serve como "tentar de novo".
        if asked_city && (changed || matches!(self.weather, Some(Err(_)))) {
            self.weather = None;
            self.pending_weather_city =
                Some(self.home_prefs.city.clone()).filter(|city| !city.is_empty());
        }
    }

    fn effects_for(message: &AppMessage) -> AppEffects {
        match message {
            AppMessage::Projects(
                ProjectsMessage::CursorMoved(_, _) | ProjectsMessage::HoverDropTarget(_),
            )
            | AppMessage::WindowResized(_, _)
            | AppMessage::WindowMinimize
            | AppMessage::WindowToggleMaximize
            | AppMessage::WindowClose
            | AppMessage::WindowBar(_)
            | AppMessage::WindowDrag
            | AppMessage::WindowResize(_)
            | AppMessage::WindowMaximized(_)
            | AppMessage::MinuteTick
            | AppMessage::CheerOver
            | AppMessage::NoticeOver(_)
            | AppMessage::QuickFocusShortcut
            | AppMessage::ToggleNotifications
            | AppMessage::ToggleModulesMenu
            | AppMessage::ToggleFocusDrawer
            | AppMessage::AnimationTick
            | AppMessage::ToggleMascotBubble
            | AppMessage::ToggleNavSidebar
            | AppMessage::ToggleContextSidebar
            | AppMessage::CycleThemePreset
            | AppMessage::ToggleThemeMode
            | AppMessage::ToggleTodayDrawer
            | AppMessage::DismissBanner
            | AppMessage::ReviewKey(ReviewKey::Reveal)
            | AppMessage::OpenQuickPopup(_)
            | AppMessage::CloseQuickPopup
            | AppMessage::Palette(
                PaletteMessage::Toggle | PaletteMessage::Close | PaletteMessage::QueryChanged(_),
            ) => AppEffects::default(),
            AppMessage::Navigate(route) => AppEffects {
                persist_dirty: true,
                sync_audio: false,
                drain_background: matches!(route, AppRoute::Home | AppRoute::Bookshelf),
            },
            AppMessage::Focus(FocusMessage::TickSeconds(_)) => AppEffects {
                persist_dirty: false,
                sync_audio: true,
                drain_background: false,
            },
            AppMessage::Focus(_)
            | AppMessage::FocusDesk(_)
            | AppMessage::Garden(_)
            | AppMessage::Home(
                HomeMessage::StartFocusWithMinutes(_) | HomeMessage::StartFocusForPin(_),
            )
            | AppMessage::Studies(StudiesMessage::ConfirmSubjectFocus(_))
            | AppMessage::Projects(ProjectsMessage::ConfirmFocus(_))
            | AppMessage::Bookshelf(BookshelfMessage::StartReadingFocus(_))
            | AppMessage::UndoLastAction
            | AppMessage::Palette(
                PaletteMessage::ExecuteSelected | PaletteMessage::ExecuteIndex(_),
            ) => AppEffects {
                persist_dirty: true,
                sync_audio: true,
                drain_background: false,
            },
            AppMessage::Settings(_) => AppEffects {
                persist_dirty: true,
                sync_audio: true,
                drain_background: true,
            },
            AppMessage::HomeLayout(_)
            | AppMessage::WeatherLoaded(_)
            | AppMessage::Home(
                HomeMessage::RequestSpotifySync
                | HomeMessage::SubmitSpotifyManualOrLink
                | HomeMessage::SpotifyTrackSynced(_),
            ) => AppEffects {
                persist_dirty: false,
                sync_audio: false,
                drain_background: true,
            },
            AppMessage::Bookshelf(_) => AppEffects {
                persist_dirty: true,
                sync_audio: false,
                drain_background: true,
            },
            _ => AppEffects {
                persist_dirty: true,
                sync_audio: false,
                drain_background: false,
            },
        }
    }

    fn handle_shell_ui_message(&mut self, message: AppMessage) {
        match message {
            AppMessage::ToggleNotifications => {
                self.active_overlay = if self.is_notifications_open() {
                    ActiveOverlay::None
                } else {
                    ActiveOverlay::Notifications
                };
            }
            AppMessage::ToggleModulesMenu => {
                self.active_overlay = if self.is_modules_menu_open() {
                    ActiveOverlay::None
                } else {
                    ActiveOverlay::ModulesMenu
                };
            }
            AppMessage::ToggleFocusDrawer => {
                if matches!(self.active_overlay, ActiveOverlay::FocusDrawer) {
                    self.active_overlay = ActiveOverlay::None;
                    self.focus_drawer_progress = 0.0;
                } else {
                    self.active_overlay = ActiveOverlay::FocusDrawer;
                    self.focus_drawer_progress = 0.08;
                }
            }
            AppMessage::AnimationTick => self.advance_animations(),
            AppMessage::ToggleMascotBubble => {
                self.mascot_bubble = self.mascot_bubble.toggle();
            }
            AppMessage::CloseOverlays => self.close_top_overlay(),
            AppMessage::OpenQuickPopup(popup) => {
                self.active_overlay = ActiveOverlay::QuickPopup(popup);
            }
            AppMessage::CloseQuickPopup => {
                if matches!(self.active_overlay, ActiveOverlay::QuickPopup(_)) {
                    self.active_overlay = ActiveOverlay::None;
                }
                self.second_brain_state.note_modal_open = false;
            }
            AppMessage::ToggleNavSidebar => self.toggle_nav_sidebar(),
            AppMessage::ToggleContextSidebar => {
                self.toggle_nav_sidebar();
                if self.route == AppRoute::Projects {
                    self.projects_state
                        .update(ProjectsMessage::ToggleSidebar, self.clock.now());
                }
            }
            AppMessage::CycleThemePreset => {
                self.loadout.theme_preset = self.loadout.theme_preset.next();
            }
            AppMessage::ToggleThemeMode => self.toggle_mode(),
            AppMessage::ToggleTodayDrawer => {
                self.calendar_state.today_drawer_open = !self.calendar_state.today_drawer_open;
                self.active_overlay = ActiveOverlay::None;
            }
            AppMessage::DismissBanner => {
                self.status_banner = None;
                self.undo_action = None;
            }
            _ => {}
        }
    }

    /// Avisos na tela agora e quanto cada um dura.
    fn passing_notices(&self) -> impl Iterator<Item = (String, std::time::Duration)> {
        let banner_time = if self.undo_action.is_some() {
            UNDO_TIME
        } else {
            NOTICE_TIME
        };
        [
            (self.status_banner.clone(), banner_time),
            (self.focus_state.notice.clone(), NOTICE_TIME),
            (self.version_notice(), VERSION_TIME),
        ]
        .into_iter()
        .filter_map(|(text, time)| Some((text?, time)))
    }

    /// Versão nova na barra do topo, até o aviso cumprir o tempo dele.
    fn version_notice(&self) -> Option<String> {
        let notice = self.settings_state.version.notice();
        notice.filter(|text| self.seen_version.as_ref() != Some(text))
    }

    /// Tira o aviso com este texto; um que chegou depois continua.
    fn retire_notice(&mut self, text: String) {
        if self.status_banner.as_ref() == Some(&text) {
            self.status_banner = None;
            self.undo_action = None;
        }
        if self.focus_state.notice.as_ref() == Some(&text) {
            self.focus_state.notice = None;
        }
        if self.version_notice().as_ref() == Some(&text) {
            self.seen_version = Some(text);
        }
    }

    fn apply_undo_action(&mut self) {
        let Some(undo) = self.undo_action.take() else {
            return;
        };
        let now = self.clock.now();
        match undo {
            UndoAction::RestoreTask(task) => {
                self.projects_state
                    .update(ProjectsMessage::RestoreTask(Box::new(task)), now);
            }
            UndoAction::RestoreHabit(habit) => {
                self.habits_state.update(HabitsMessage::RestoreHabit(habit));
            }
            UndoAction::RestoreNote(note) => {
                self.second_brain_state
                    .update(SecondBrainMessage::RestoreNote(note), now);
            }
            UndoAction::RestoreEvent(event) => {
                self.calendar_state
                    .update(CalendarMessage::RestoreEvent(event), now);
            }
            UndoAction::RestoreRoutine(events) => {
                for event in events {
                    self.calendar_state
                        .update(CalendarMessage::RestoreEvent(event), now);
                }
            }
            UndoAction::RestoreSubject(subject) => {
                self.studies_state
                    .update(StudiesMessage::RestoreSubject(Box::new(subject)), now);
            }
            UndoAction::RestoreBook(book) => {
                self.bookshelf_state.update(
                    BookshelfMessage::RestoreBook(Box::new(book)),
                    now.date_naive(),
                );
            }
            UndoAction::RestoreMoney(changes) => {
                for change in changes {
                    self.finance_state.change(change);
                }
            }
        }
        self.status_banner = Some("Ação desfeita.".to_string());
    }

    /// Linha curta da barra do topo: o compromisso em curso ou o próximo de hoje.
    fn next_commitment(&self) -> String {
        let now = self.clock.now();
        let minute = wall_minute(now);
        let next =
            home_fixed_schedule_slots(&self.calendar_state.events, &self.projects_state.tasks, now)
                .into_iter()
                .filter(|slot| slot.end_minute > minute)
                .min_by_key(|slot| slot.start_minute);
        let Some(slot) = next else {
            return "Agenda livre pelo resto do dia".to_string();
        };
        let (lead, at) = if slot.start_minute <= minute {
            ("Agora", format!("até {}", clock(slot.end_minute)))
        } else {
            ("A seguir", format!("às {}", clock(slot.start_minute)))
        };
        format!("{lead}: {} · {at}", slot.title)
    }

    fn set_home_popup(&mut self, popup: Option<HomePopup>) {
        if let HomeLoadState::Ready(data) = &mut self.home_state {
            data.popup = popup;
        }
    }

    fn handle_calendar_message(&mut self, msg: CalendarMessage) {
        if matches!(
            msg,
            CalendarMessage::AddEventAt { .. } | CalendarMessage::EditEvent(_)
        ) {
            self.set_home_popup(None);
        }
        if let CalendarMessage::DeleteEvent(ref id) = msg
            && let Some(ev) = self
                .calendar_state
                .events
                .iter()
                .find(|e| e.id == *id)
                .cloned()
        {
            self.status_banner = Some(format!("Compromisso \"{}\" excluído.", ev.title));
            self.undo_action = Some(UndoAction::RestoreEvent(ev));
        }
        let now = self.clock.now();
        self.calendar_state.update(msg, now);
    }

    fn handle_habits_message(&mut self, msg: HabitsMessage) {
        if let HabitsMessage::RemoveHabit(ref id) = msg
            && let Some(habit) = self
                .habits_state
                .habits
                .iter()
                .find(|h| h.id == *id)
                .cloned()
        {
            self.status_banner = Some(format!("Hábito \"{}\" excluído.", habit.title));
            self.undo_action = Some(UndoAction::RestoreHabit(habit));
        }
        self.habits_state.update(msg);
    }

    fn handle_second_brain_message(&mut self, msg: SecondBrainMessage) {
        let now = self.clock.now();
        match &msg {
            SecondBrainMessage::SelectNote(id) if self.route == AppRoute::Home => {
                self.active_overlay = ActiveOverlay::QuickPopup(QuickPopup::Note(*id));
            }
            SecondBrainMessage::CloseNoteModal => {
                if matches!(
                    self.active_overlay,
                    ActiveOverlay::QuickPopup(QuickPopup::Note(_))
                ) {
                    self.active_overlay = ActiveOverlay::None;
                }
            }
            SecondBrainMessage::DeleteNote(id) => {
                if let Some(note) = self
                    .second_brain_state
                    .notes
                    .iter()
                    .find(|n| n.id == *id)
                    .cloned()
                {
                    self.status_banner = Some(format!("Nota \"{}\" excluída.", note.title));
                    self.undo_action = Some(UndoAction::RestoreNote(note));
                }
                if matches!(
                    self.active_overlay,
                    ActiveOverlay::QuickPopup(QuickPopup::Note(_))
                ) {
                    self.active_overlay = ActiveOverlay::None;
                }
            }
            SecondBrainMessage::SetEditorTab(BrainEditorTab::Preview)
            | SecondBrainMessage::SelectNote(_) => self.tasks_from_note(),
            SecondBrainMessage::OpenLink(name) => self.follow_link(name),
            _ => {}
        }
        self.second_brain_state.update(msg, now);
    }

    /// Item de nota com dia (`- [ ] Lista 3 @sexta`) vira tarefa quando a escrita termina.
    ///
    /// O título é o que liga os dois: com o mesmo nome já em Tarefas, nada é criado.
    fn tasks_from_note(&mut self) {
        if self.second_brain_state.editor_tab != BrainEditorTab::Write {
            return;
        }
        let Some(note) = self.second_brain_state.selected_note() else {
            return;
        };
        let now = self.clock.now();
        let mut created = 0;
        for line in dated_tasks(&note.body_md) {
            let title = parse_quick_entry(&line, now.date_naive()).title;
            let tasks = &self.projects_state.tasks;
            if !tasks.iter().any(|task| same_topic(&task.title, &title))
                && self.projects_state.add_task_titled(&line, now).is_some()
            {
                created += 1;
            }
        }
        if created > 0 {
            let unit = if created == 1 {
                "tarefa criada"
            } else {
                "tarefas criadas"
            };
            self.status_banner = Some(format!("{created} {unit} a partir da nota."));
        }
    }

    /// Sair dos Estudos também termina a escrita.
    fn finish_note_when_leaving(&mut self) {
        let popup = matches!(
            self.active_overlay,
            ActiveOverlay::QuickPopup(QuickPopup::Note(_))
        );
        if self.route != AppRoute::Studies && !popup {
            self.tasks_from_note();
            self.second_brain_state.editor_tab = BrainEditorTab::Preview;
        }
    }

    /// Abre a página citada: a do assunto, a da nota, ou uma nova com esse nome.
    fn follow_link(&mut self, name: &str) {
        let note = self.second_brain_state.notes.iter();
        let note = note
            .clone()
            .find(|n| same_topic(&n.title, name))
            .map(|n| n.id);
        let topic = self.studies_state.topics.iter();
        let topic = topic.clone().find(|t| same_topic(&t.title, name));
        self.active_overlay = ActiveOverlay::None;
        if let Some(id) = note {
            self.open_note_in_notebook(id);
        } else if let Some((subject, title)) = topic.map(|t| (t.subject_id, t.title.clone())) {
            self.open_studies(StudiesMessage::SelectTopic(subject, title));
        } else if let Some(id) = self.add_note(name) {
            self.open_note_in_notebook(id);
            self.status_banner = Some(format!("Página \"{name}\" criada em Soltas."));
        }
    }

    /// Nomes que completam a ligação que está sendo digitada.
    fn link_names(&self) -> Vec<String> {
        const SHOWN: usize = 5;
        let Some(typed) = self.second_brain_state.typed_link() else {
            return Vec::new();
        };
        let notes = self.second_brain_state.notes.iter();
        let notes = notes.filter(|n| n.day.is_none()).map(|n| &n.title);
        let topics = self.studies_state.topics.iter().map(|t| &t.title);
        let names: Vec<String> = notes.chain(topics).cloned().collect();
        link_suggestions(&typed, &names, SHOWN)
    }

    /// Aplica a mensagem de Foco e repassa cada bloco salvo aos módulos de origem.
    /// Há duas formas de estar no Foco: a tela própria e o bloco aberto por cima.
    fn in_focus(&self) -> bool {
        self.focus_state.fullscreen_active || self.route == AppRoute::Focus
    }

    fn leave_focus(&mut self) {
        self.focus_state.fullscreen_active = false;
        if self.route == AppRoute::Focus {
            self.route = self.focus_return;
        }
    }

    fn handle_focus_message(&mut self, msg: FocusMessage) {
        if matches!(msg, FocusMessage::ExitFullscreen) {
            self.leave_focus();
        }
        self.focus_state.update(msg, self.clock.now());
    }

    fn focus_unsaved(&self) -> (usize, usize) {
        (
            self.focus_state.pending_sessions.len(),
            self.focus_state.pending_details.len(),
        )
    }

    /// Leva aos Estudos e às Tarefas os blocos encerrados nesta mensagem, venha ela de onde vier.
    ///
    /// Devolve se há algo novo a gravar.
    fn credit_focus(&mut self, before: (usize, usize)) -> bool {
        let blocks: Vec<_> = self
            .focus_state
            .pending_sessions
            .iter()
            .skip(before.0)
            .cloned()
            .collect();
        for block in &blocks {
            self.studies_state.credit_focus_block(block);
            self.plant_block(block);
            if let Some(task_id) = block.task_id.filter(|_| !block.interrupted) {
                self.projects_state.count_pomodoro(task_id);
            }
        }
        for details in self.focus_state.pending_details.iter().skip(before.1) {
            self.studies_state.describe_focus_block(details);
            let mut planted = self.garden_state.blocks.iter_mut().rev();
            if let Some(block) = planted.find(|block| block.id == details.session_id) {
                block.describe(details);
            }
        }
        self.focus_unsaved() != before
    }

    /// Espaço vira a resposta e `1`–`4` avaliam, só durante uma revisão.
    fn handle_review_key(&mut self, key: ReviewKey) {
        let on_screen = self.route == AppRoute::Studies
            && matches!(
                self.studies_state.active_tab,
                StudiesTab::Today | StudiesTab::CycleAndReviews
            );
        if !on_screen || self.studies_state.review.is_none() || self.palette.is_open {
            return;
        }
        let message = match key {
            ReviewKey::Reveal => StudiesMessage::RevealAnswer,
            ReviewKey::Rate(rating) => StudiesMessage::RateCurrent(rating),
        };
        self.studies_state.update(message, self.clock.now());
    }

    fn handle_studies_message(&mut self, msg: StudiesMessage) {
        let now = self.clock.now();
        match &msg {
            StudiesMessage::ConfirmSubjectFocus(preset) => self.start_subject_focus(*preset),
            StudiesMessage::CreateSubjectTask => self.create_subject_task(),
            StudiesMessage::Topic(TopicMessage::CreateNote(title)) => {
                self.create_topic_note(title, "");
            }
            StudiesMessage::Topic(TopicMessage::StartPage(title, body)) => {
                self.create_topic_note(title, body);
            }
            StudiesMessage::Topic(TopicMessage::CardFromSelection(title)) => {
                self.card_from_selection(title);
            }
            StudiesMessage::Topic(TopicMessage::FileNote(note_id, subject_id)) => {
                self.file_loose_note(*note_id, *subject_id);
            }
            StudiesMessage::SubmitQuickEntry if self.capture_loose_note() => return,
            StudiesMessage::Topic(TopicMessage::OpenNote(id)) => {
                self.open_note_in_notebook(*id);
            }
            StudiesMessage::RemoveSubject(id) => {
                if let Some(subject) = self
                    .studies_state
                    .subjects
                    .iter()
                    .find(|s| &s.id == id)
                    .cloned()
                {
                    self.status_banner = Some(format!("Matéria \"{}\" removida.", subject.name));
                    self.undo_action = Some(UndoAction::RestoreSubject(subject));
                }
            }
            _ => {}
        }
        self.studies_state.update(msg, now);
    }

    /// Cria a anotação com o nome do assunto, liga a ele e a abre.
    fn create_topic_note(&mut self, title: &str, body: &str) {
        let Some(id) = self.add_note(title) else {
            return;
        };
        self.studies_state.link_note(title, id);
        self.select_note(id);
        if !body.is_empty() {
            let now = self.clock.now();
            self.second_brain_state
                .update(SecondBrainMessage::BodyChanged(body.to_string()), now);
        }
        self.second_brain_state.editor_tab = BrainEditorTab::Write;
    }

    /// Começa o foco da matéria que esperava a escolha da duração.
    fn start_subject_focus(&mut self, preset: PomodoroPreset) {
        let Some(id) = self.studies_state.focus_request else {
            return;
        };
        let name = self.studies_state.subject_name(&id).to_string();
        let now = self.clock.now();
        self.focus_state.update(
            FocusMessage::OpenWithTarget {
                title: format!("Estudo · {name}"),
                task_id: None,
                preset,
            },
            now,
        );
        self.focus_state.active_subject_id = Some(id);
        self.focus_state.update(FocusMessage::Start, now);
        self.focus_state.fullscreen_active = false;
    }

    /// Cria em Tarefas o que foi digitado na matéria e liga os dois.
    fn create_subject_task(&mut self) {
        let Some(subject_id) = self.studies_state.editing_subject_id else {
            return;
        };
        let title = self.studies_state.subject_task_draft.clone();
        let now = self.clock.now();
        if let Some(task_id) = self.projects_state.add_task_titled(&title, now) {
            self.studies_state.link_task(subject_id, task_id);
        }
    }

    /// `#matéria` numa tarefa recém-criada liga as duas e sai do título.
    fn link_tagged_tasks(&mut self, first_new: usize) {
        let now = self.clock.now();
        let tagged: Vec<_> = self
            .projects_state
            .tasks
            .iter()
            .skip(first_new)
            .filter_map(|task| {
                let (subject, title) = parse_study_tag(&task.title, &self.studies_state.subjects)?;
                Some((task.id, subject, title))
            })
            .collect();
        for (task_id, subject_id, title) in tagged {
            self.studies_state.link_task(subject_id, task_id);
            self.projects_state.rename_task(task_id, title, now);
        }
    }

    /// Livros e tarefas que a tela de Estudos pode ligar às matérias.
    fn study_links(&self) -> StudyLinks {
        let books = self.bookshelf_state.books.iter().map(|book| LinkItem {
            id: book.id,
            title: book.title.clone(),
            done: book.status == BookStatus::Completed,
        });
        let tasks = self.projects_state.tasks.iter().map(|task| LinkItem {
            id: task.id,
            title: task.title.clone(),
            done: task.status == TaskStatus::Done,
        });
        let mut recent: Vec<_> = self.second_brain_state.notes.iter().collect();
        recent.sort_by_key(|note| std::cmp::Reverse((note.pinned, note.updated_at)));
        let notes = recent.into_iter().map(|note| NoteLink {
            id: note.id,
            title: note.title.clone(),
            kind: note.kind.label(),
            day: note.day.is_some(),
            cites: citations(&note.body_md),
        });
        StudyLinks {
            books: books.collect(),
            tasks: tasks.collect(),
            notes: notes.collect(),
        }
    }

    fn handle_bookshelf_message(&mut self, msg: BookshelfMessage) {
        let now = self.clock.now();
        let today = now.date_naive();
        let show_tbr_banner = matches!(msg, BookshelfMessage::PickRandomTbr);
        match &msg {
            BookshelfMessage::StartReadingFocus(id) => {
                let book_title = self
                    .bookshelf_state
                    .books
                    .iter()
                    .find(|b| &b.id == id)
                    .map_or_else(|| "Leitura".to_string(), |b| b.title.clone());
                self.focus_state.update(
                    FocusMessage::OpenWithTarget {
                        title: format!("Leitura · {book_title}"),
                        task_id: None,
                        preset: PomodoroPreset::Classic25_5,
                    },
                    now,
                );
                self.focus_state.active_subject_id = self.studies_state.subject_of_book(*id);
                self.focus_state.active_modality = estudy_domain::FocusModality::Reading;
                self.focus_state.update(FocusMessage::Start, now);
                self.focus_state.fullscreen_active = false;
                self.status_banner =
                    Some(format!("Bloco de leitura aberto para \"{book_title}\"."));
            }
            BookshelfMessage::RemoveBook(id) => {
                if let Some(book) = self
                    .bookshelf_state
                    .books
                    .iter()
                    .find(|b| &b.id == id)
                    .cloned()
                {
                    self.status_banner = Some(format!("Livro \"{}\" removido.", book.title));
                    self.undo_action = Some(UndoAction::RestoreBook(book));
                }
            }
            _ => {}
        }
        let logged = self.bookshelf_state.logs.len();
        let quote_action = match msg {
            BookshelfMessage::QuoteToNote { book_id, quote_id } => Some((book_id, quote_id, true)),
            BookshelfMessage::QuoteToCard { book_id, quote_id } => Some((book_id, quote_id, false)),
            _ => None,
        };
        self.bookshelf_state.update(msg, today);
        if self.bookshelf_state.logs.len() > logged {
            self.mark_habits(HabitActivity::Reading, today);
        }
        if let Some((book_id, quote_id, as_note)) = quote_action {
            self.promote_quote(book_id, quote_id, as_note);
        }
        if show_tbr_banner {
            self.status_banner = self
                .bookshelf_state
                .last_tbr_pick
                .as_ref()
                .map(|title| format!("TBR sorteado: \"{title}\"."))
                .or_else(|| Some("Sua fila \"Quero ler\" está vazia no momento.".to_string()));
        }
    }

    /// Matéria do livro aberto, para a Leitura mostrar a ligação.
    fn reading_links(&self) -> ReadingLinks {
        let subject = self
            .bookshelf_state
            .active_book()
            .and_then(|book| self.studies_state.subject_of_book(book.id))
            .and_then(|id| self.studies_state.subjects.iter().find(|s| s.id == id))
            .map(|s| (s.name.clone(), s.color_index));
        let mut links = ReadingLinks {
            subject,
            ..ReadingLinks::default()
        };
        if self.bookshelf_state.tab == ReadingTab::Quotes {
            let books = self.bookshelf_state.books.iter();
            for quote in books.flat_map(|book| &book.quotes) {
                let text = quote.quote_text.as_str();
                let notes = &self.second_brain_state.notes;
                let cards = &self.studies_state.flashcards;
                links.quote_notes += usize::from(notes.iter().any(|n| n.body_md.contains(text)));
                links.quote_cards += usize::from(cards.iter().any(|c| c.back_md == text));
            }
        }
        links
    }

    /// Ler ou estudar marca os hábitos do dia que falam disso.
    fn mark_habits(&mut self, activity: HabitActivity<'_>, date: chrono::NaiveDate) {
        let marked = self.habits_state.mark(activity, date);
        if let Some(title) = marked.first() {
            self.status_banner = Some(format!("Hábito \"{title}\" marcado hoje."));
        }
    }

    /// Sessões de hoje salvas agora, em Estudos ou pelo foco, contam para os hábitos.
    fn mark_study_habits(&mut self, first_new: usize) {
        let today = self.clock.now().date_naive();
        let studied: Vec<String> = self
            .studies_state
            .sessions
            .iter()
            .skip(first_new)
            .filter(|session| session.session_date == today)
            .map(|session| {
                self.studies_state
                    .subject_name(&session.subject_id)
                    .to_string()
            })
            .collect();
        for subject in studied {
            self.mark_habits(HabitActivity::Study(&subject), today);
        }
    }

    /// Leva um trecho para o Segundo Cérebro ou para os cartões da matéria do livro.
    fn promote_quote(&mut self, book_id: EntityId, quote_id: EntityId, as_note: bool) {
        let now = self.clock.now();
        let book = self.bookshelf_state.books.iter().find(|b| b.id == book_id);
        let Some((title, page, text)) = book.and_then(|book| {
            let quote = book.quotes.iter().find(|q| q.id == quote_id)?;
            Some((
                book.title.clone(),
                quote.page_ref.clone(),
                quote.quote_text.clone(),
            ))
        }) else {
            return;
        };
        let source = if page.is_empty() {
            title.clone()
        } else {
            format!("{title}, {page}")
        };
        if as_note {
            self.second_brain_state.capture_excerpt(
                &format!("Trecho · {source}"),
                format!("> {text}\n\n— {source}"),
                now,
            );
            self.status_banner = Some("Trecho guardado no Segundo Cérebro.".to_string());
            return;
        }
        let Some(subject) = self.studies_state.subject_of_book(book_id) else {
            self.status_banner =
                Some("Ligue o livro a uma matéria em Estudos para criar cartões.".to_string());
            return;
        };
        self.studies_state.add_card(
            subject,
            format!("O que diz este trecho de {source}?"),
            text,
            now.date_naive(),
        );
        self.status_banner = Some("Cartão criado na matéria do livro.".to_string());
    }

    /// Leva todas as animações ao fim; usado na captura de tela.
    pub fn snap_animations(&mut self) {
        if matches!(self.active_overlay, ActiveOverlay::FocusDrawer) {
            self.focus_drawer_progress = 1.0;
        }
        self.sidebar_progress = 1.0;
        self.page_progress = 1.0;
    }

    /// Há algo se mexendo? Fora disso não há quadros extras.
    #[must_use]
    pub fn is_animating(&self) -> bool {
        let drawer = matches!(self.active_overlay, ActiveOverlay::FocusDrawer)
            && self.focus_drawer_progress < 1.0;
        drawer || self.sidebar_progress < 1.0 || self.page_progress < 1.0
    }

    /// Tela e aba visíveis; quando mudam, o conteúdo sobe de leve.
    fn screen(
        &self,
    ) -> (
        AppRoute,
        StudiesTab,
        ReadingTab,
        TasksViewMode,
        HabitsTab,
        bool,
        GardenTab,
        AchievementsTab,
        FinanceTab,
    ) {
        (
            self.route,
            self.studies_state.active_tab,
            self.bookshelf_state.tab,
            self.projects_state.view_mode,
            self.habits_state.tab,
            self.in_focus(),
            self.garden_state.tab,
            self.achievements.tab,
            self.finance_state.tab,
        )
    }

    fn advance_animations(&mut self) {
        let step = |progress: f32| (progress + ANIMATION_STEP).min(1.0);
        if matches!(self.active_overlay, ActiveOverlay::FocusDrawer) {
            self.focus_drawer_progress = step(self.focus_drawer_progress);
        }
        self.sidebar_progress = step(self.sidebar_progress);
        self.page_progress = (self.page_progress + self.page_motion.step()).min(1.0);
    }

    fn toggle_nav_sidebar(&mut self) {
        self.nav_sidebar_open = !self.nav_sidebar_open;
        // Só a abertura desliza; fechar é imediato.
        self.sidebar_progress = if self.nav_sidebar_open { 0.0 } else { 1.0 };
    }

    /// Fecha exatamente a camada superior ativa na pilha previsível de overlays (`Esc`).
    fn close_top_overlay(&mut self) {
        if self.lock.prompt.is_some() {
            self.handle_lock_message(LockMessage::Cancel);
            return;
        }
        if matches!(&self.home_state, HomeLoadState::Ready(data) if data.popup.is_some()) {
            self.set_home_popup(None);
            return;
        }
        if self.palette.is_open {
            self.palette.close();
        } else if self.rituals.closing.is_some() {
            self.rituals.closing = None;
        } else if self.projects_state.context_menu.is_some() {
            self.projects_state.context_menu = None;
        } else if self.projects_state.dragging_task_id.is_some() {
            self.projects_state.dragging_task_id = None;
            self.projects_state.pending_drag_task = None;
            self.projects_state.hovered_drop_target = None;
        } else if self.projects_state.create_project_modal_open {
            self.projects_state.create_project_modal_open = false;
        } else if self.projects_state.task_modal.is_some() || self.projects_state.drawer.is_some() {
            self.projects_state.flush_deferred();
            self.projects_state.task_modal = None;
            self.projects_state.drawer = None;
        } else if self.projects_state.day_peek_date.is_some() {
            self.projects_state.day_peek_date = None;
        } else if self.projects_state.inline_day_draft.is_some()
            || self.projects_state.inline_kanban_draft.is_some()
        {
            self.projects_state.inline_day_draft = None;
            self.projects_state.inline_kanban_draft = None;
        } else if matches!(self.active_overlay, ActiveOverlay::QuickPopup(_)) {
            self.active_overlay = ActiveOverlay::None;
            self.second_brain_state.note_modal_open = false;
        } else if self.second_brain_state.note_modal_open {
            self.second_brain_state.note_modal_open = false;
        } else if self.projects_state.focus_request.is_some()
            || self.studies_state.focus_request.is_some()
        {
            self.projects_state.focus_request = None;
            self.studies_state.focus_request = None;
        } else if self.route == AppRoute::Studies
            && self.studies_state.review.is_none()
            && self.second_brain_state.editor_tab == BrainEditorTab::Write
        {
            self.handle_second_brain_message(SecondBrainMessage::SetEditorTab(
                BrainEditorTab::Preview,
            ));
        } else if self.route == AppRoute::Studies && self.studies_state.review.is_some() {
            self.studies_state.review = None;
        } else if self.calendar_state.create_draft.open {
            self.calendar_state.create_draft.open = false;
        } else if self.calendar_state.day_peek_open {
            self.calendar_state.day_peek_open = false;
        } else if !matches!(self.active_overlay, ActiveOverlay::None)
            || self.mascot_bubble.is_open()
        {
            self.active_overlay = ActiveOverlay::None;
            self.mascot_bubble = MascotBubbleState::Closed;
        } else if self.calendar_state.today_drawer_open {
            self.calendar_state.today_drawer_open = false;
        } else if self.nav_sidebar_open {
            self.nav_sidebar_open = false;
        } else if self.close_money_draft() {
        } else if self.in_focus() {
            self.leave_focus();
        }
    }

    /// Subscrição de atalhos globais (`Ctrl+K`, `Ctrl+B`, `Esc`) e rastreio leve do cursor para menus/Drag & Drop.
    pub fn subscription(&self) -> Subscription<AppMessage> {
        let keys = keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed { key, modifiers, .. } => map_shortcut(&key, modifiers),
            _ => None,
        });

        let pointer = if matches!(self.route, AppRoute::Projects | AppRoute::Home) {
            iced::event::listen_with(|event, _status, _id| match event {
                Event::Mouse(mouse::Event::CursorMoved { position }) => Some(AppMessage::Projects(
                    ProjectsMessage::CursorMoved(position.x, position.y),
                )),
                Event::Window(iced::window::Event::Resized(size)) => {
                    Some(AppMessage::WindowResized(size.width, size.height))
                }
                _ => None,
            })
        } else {
            iced::event::listen_with(|event, _status, _id| match event {
                Event::Window(iced::window::Event::Resized(size)) => {
                    Some(AppMessage::WindowResized(size.width, size.height))
                }
                _ => None,
            })
        };

        let mut subs = vec![keys, pointer];
        // Os quadros extras existem só enquanto algo se mexe (~110ms); em repouso, CPU zero.
        if self.is_animating() {
            subs.push(
                iced::time::every(std::time::Duration::from_millis(16))
                    .map(|_| AppMessage::AnimationTick),
            );
        }
        for (text, time) in self.passing_notices() {
            // O texto entra na identidade: aviso novo, contagem nova.
            subs.push(
                iced::time::every(time)
                    .with(text)
                    .map(|(text, _)| AppMessage::NoticeOver(text)),
            );
        }
        if self.cheer.is_some() {
            subs.push(iced::time::every(CHEER_TIME).map(|_| AppMessage::CheerOver));
        }
        let invites = self.route == AppRoute::Home && self.rituals.any_on();
        if invites || self.settings_state.mode == ModeChoice::Auto {
            subs.push(
                iced::time::every(std::time::Duration::from_secs(60))
                    .map(|_| AppMessage::MinuteTick),
            );
        }
        Subscription::batch(subs)
    }

    /// Renderiza o shell limpo (Sidebar esquerda `216px <-> 58px` + Palco amplo + Pílula flutuante de Foco ativo).
    #[must_use]
    pub fn view(&self) -> Element<'_, AppMessage> {
        let theme = self.active_theme();
        let sidebar_props = self.sidebar_props();
        let sidebar_rail = sidebar::view_sidebar_panel(&sidebar_props, false, theme);
        let route_stage = self.view_page(theme);

        let shell_row: Element<'_, AppMessage> = row![sidebar_rail, route_stage]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        let base_shell = container(shell_row)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                text_color: Some(theme.text_primary),
                ..container::Style::default()
            });

        // Sem a textura, o fundo ainda precisa da cor do tema; senão aparece o cinza da janela.
        let paper: Element<'_, AppMessage> = if self.settings_state.texture {
            backdrop::view_backdrop(theme)
        } else {
            container(iced::widget::space())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(theme.bg.into()),
                    ..container::Style::default()
                })
                .into()
        };
        if self.lock.is_locked() {
            return self.view_locked(paper, theme);
        }
        let mut layers: Vec<Element<'_, AppMessage>> = vec![
            stack![
                paper,
                window_frame::view_drag_strip(self.bar_press),
                base_shell
            ]
            .into(),
        ];

        if let Some(banner) = &self.status_banner {
            layers.push(overlays::view_status_toast(
                banner,
                self.undo_action.is_some(),
                theme,
            ));
        }

        if self.nav_sidebar_open {
            layers.push(sidebar::view_sidebar_overlay(
                &sidebar_props,
                ease_out(self.sidebar_progress),
                theme,
            ));
        }

        if let (Some(line), Some(look)) = (&self.cheer, theme.companion.at(PetPlace::Cheer)) {
            layers.push(overlays::view_cheer(line, look, theme));
        }

        // A Início já desenha o formulário junto dos próprios popups.
        if self.calendar_state.create_draft.open && self.route == AppRoute::Projects {
            layers.push(view_create_event_modal(
                &self.calendar_state,
                theme,
                AppMessage::Calendar,
            ));
        }

        // Início e Tarefas já desenham o formulário; `Ctrl+N` vale nas outras telas também.
        if let Some(modal) = &self.projects_state.task_modal
            && !matches!(self.route, AppRoute::Projects | AppRoute::Home)
        {
            layers.push(view_task_modal(
                &self.projects_state,
                modal,
                &self.calendar_state.events,
                (self.clock.now().date_naive(), self.window_size.1),
                theme,
                AppMessage::Projects,
            ));
        }

        if self.calendar_state.today_drawer_open {
            layers.push(view_today_drawer(
                &self.calendar_state.events,
                &self.projects_state.tasks,
                self.clock.now(),
                theme,
                AppMessage::Calendar,
            ));
        }

        layers.extend(self.view_trial(theme));
        self.push_active_overlay_layer(&mut layers, theme);
        self.push_home_popup(&mut layers, theme);

        self.push_focus_choosers(&mut layers, theme);
        layers.extend(self.close_day_layer(theme));

        if self.palette.is_open {
            layers.push(self.palette.view(theme, AppMessage::Palette));
        }
        layers.extend(self.lock_layer(theme));
        // Por último: minimizar, maximizar e fechar ficam no mesmo lugar em qualquer tela.
        layers.push(top_bar::view_window_controls(theme));
        layers.extend(self.window_edges());

        stack(layers)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn window_edges<'a>(&self) -> Option<Element<'a, AppMessage>> {
        (!self.maximized).then(window_frame::view_resize_edges)
    }

    /// Janelas de duração pedidas por uma tarefa ou uma matéria.
    fn push_focus_choosers<'a>(
        &'a self,
        layers: &mut Vec<Element<'a, AppMessage>>,
        theme: EstudyTheme,
    ) {
        if let Some(task_id) = self.projects_state.focus_request {
            let running = self.focus_state.timer.phase != estudy_domain::FocusPhase::Idle;
            layers.push(view_focus_request(
                &self.projects_state,
                task_id,
                running,
                theme,
                AppMessage::Projects,
            ));
        }

        if let Some(subject_id) = self.studies_state.focus_request {
            layers.push(view_focus_chooser(
                &ChooserText {
                    eyebrow: "Focar nesta matéria",
                    title: self.studies_state.subject_name(&subject_id),
                    replaces: self.focus_state.timer.phase != estudy_domain::FocusPhase::Idle,
                },
                |preset| AppMessage::Studies(StudiesMessage::ConfirmSubjectFocus(preset)),
                AppMessage::Studies(StudiesMessage::CancelSubjectFocus),
                theme,
            ));
        }
    }

    fn push_active_overlay_layer<'a>(
        &'a self,
        layers: &mut Vec<Element<'a, AppMessage>>,
        theme: EstudyTheme,
    ) {
        match &self.active_overlay {
            ActiveOverlay::None | ActiveOverlay::ModulesMenu => {}
            ActiveOverlay::QuickPopup(popup) => {
                let ctx = overlays::QuickPopupContext {
                    today: self.clock.now().date_naive(),
                    projects: &self.projects_state,
                    habits: &self.habits_state,
                    brain: &self.second_brain_state,
                    focus: &self.focus_state,
                    focus_running: self.is_focus_ticking(),
                };
                layers.push(overlays::view_quick_popup(popup, &ctx, theme));
            }
            ActiveOverlay::Notifications => {
                layers.push(overlays::view_notifications_popover(theme));
            }
            ActiveOverlay::FocusDrawer => {
                let drawer_props = crate::shell::focus_drawer::FocusDrawerProps {
                    today: self.clock.now().date_naive(),
                    focus: &self.focus_state,
                    projects: &self.projects_state,
                    studies: &self.studies_state,
                    habits: &self.habits_state,
                    brain: &self.second_brain_state,
                };
                layers.push(crate::shell::focus_drawer::view_focus_drawer_overlay(
                    &drawer_props,
                    self.focus_drawer_progress,
                    theme,
                ));
            }
        }
    }

    fn sidebar_props(&self) -> sidebar::SidebarProps {
        let today = self.clock.now().date_naive();
        sidebar::SidebarProps {
            active_route: self.route,
            routes: self.nav_routes(),
            badges: sidebar::SidebarBadges {
                tasks: self.projects_state.nav_badge(),
                habits: self.habits_state.nav_badge(today),
                studies: self.studies_state.nav_badge(today),
                bookshelf: self.bookshelf_state.nav_badge(),
            },
            focus_active: self.focus_state.timer.phase == estudy_domain::FocusPhase::Focusing,
            focus: sidebar::SidebarFocus {
                remaining_seconds: self.focus_state.timer.remaining_seconds(),
                phase: self.focus_state.timer.phase,
            },
        }
    }

    fn handle_projects_message(&mut self, msg: ProjectsMessage) {
        if let ProjectsMessage::DeleteTask(ref id) = msg
            && let Some(task) = self
                .projects_state
                .tasks
                .iter()
                .find(|t| t.id == *id)
                .cloned()
        {
            self.status_banner = Some(format!("Tarefa \"{}\" excluída.", task.title));
            self.undo_action = Some(UndoAction::RestoreTask(task));
        }
        if let ProjectsMessage::StartFocusForTask(task_id) = msg {
            self.projects_state.context_menu = None;
            self.projects_state.focus_request = Some(task_id);
            return;
        }
        if let ProjectsMessage::ConfirmFocus(preset) = msg {
            self.start_requested_focus(preset);
            return;
        }
        let now = self.clock.now();
        match msg {
            ProjectsMessage::NewAppointment(date) => {
                self.calendar_state
                    .update(CalendarMessage::SelectDate(date), now);
                self.calendar_state
                    .update(CalendarMessage::ToggleCreateForm, now);
            }
            ProjectsMessage::EditAppointment(id) => {
                self.calendar_state
                    .update(CalendarMessage::EditEvent(id), now);
            }
            ProjectsMessage::DeleteAppointment(id) => {
                self.handle_calendar_message(CalendarMessage::DeleteEvent(id));
            }
            ProjectsMessage::Routine(message) => self.handle_routine(message),
            msg => self.projects_state.update(msg, now),
        }
    }

    fn handle_palette_message(&mut self, message: PaletteMessage) {
        match message {
            PaletteMessage::Toggle => {
                if !self.palette.is_open {
                    self.refresh_palette_search_entries();
                }
                self.palette.toggle();
            }
            PaletteMessage::Close => self.palette.close(),
            PaletteMessage::QueryChanged(query) => {
                if self.palette.search_entries.is_empty() {
                    self.refresh_palette_search_entries();
                }
                self.palette.set_query(query);
            }
            PaletteMessage::SelectPrev => self.palette.select_prev(),
            PaletteMessage::SelectNext => self.palette.select_next(),
            PaletteMessage::ExecuteSelected => {
                if let Some(action) = self.palette.resolve_action(None) {
                    self.execute_palette_action(action);
                }
            }
            PaletteMessage::ExecuteIndex(idx) => {
                if let Some(action) = self.palette.resolve_action(Some(idx)) {
                    self.execute_palette_action(action);
                }
            }
        }
    }

    fn refresh_palette_search_entries(&mut self) {
        let mut entries = Vec::new();
        self.sync_shop_command();
        entries.extend(self.projects_state.search_entries());
        entries.extend(self.calendar_state.search_entries());
        entries.extend(self.second_brain_state.search_entries());
        entries.extend(self.habits_state.search_entries());
        entries.extend(self.studies_state.search_entries());
        entries.extend(self.bookshelf_state.search_entries());
        self.palette.set_search_entries(entries);
    }

    fn execute_palette_action(&mut self, action: PaletteAction) {
        self.palette.close();
        let now = self.clock.now();
        match action {
            PaletteAction::Navigate(route) => self.route = route,
            PaletteAction::CloseDay => {
                self.handle_ritual(RitualMessage::Accept(Invite::CloseDay));
            }
            PaletteAction::OpenTodayTimeline => {
                self.calendar_state.today_drawer_open = true;
            }
            PaletteAction::OpenProject(project_id) => {
                self.route = AppRoute::Projects;
                self.projects_state
                    .update(ProjectsMessage::SelectProject(Some(project_id)), now);
            }
            PaletteAction::OpenTask(task_id) => {
                self.route = AppRoute::Projects;
                self.projects_state
                    .update(ProjectsMessage::OpenTaskDrawer(task_id), now);
            }
            PaletteAction::OpenNote(note_id) => self.open_note_in_notebook(note_id),
            PaletteAction::OpenTopic(subject_id, title) => {
                self.route = AppRoute::Studies;
                self.studies_state
                    .update(StudiesMessage::SetTab(StudiesTab::CycleAndReviews), now);
                self.studies_state
                    .update(StudiesMessage::SelectTopic(subject_id, title), now);
            }
            PaletteAction::OpenPet => {
                self.settings_state.tab = SettingsTab::Pet;
                self.route = AppRoute::Settings;
            }
            PaletteAction::Lock => self.handle_lock_message(LockMessage::Lock),
            PaletteAction::CycleThemePreset => {
                self.loadout.theme_preset = self.loadout.theme_preset.next();
            }
            PaletteAction::ToggleThemeMode => {
                self.loadout.theme_mode = self.loadout.theme_mode.toggle();
            }
            PaletteAction::StartFocus(minutes) => {
                let preset = match minutes {
                    50 => PomodoroPreset::Deep50_10,
                    15 => PomodoroPreset::Sprint15_3,
                    25 => PomodoroPreset::Classic25_5,
                    other => PomodoroPreset::Custom {
                        focus_minutes: u32::from(other),
                        break_minutes: u32::from((other / 5).max(1)),
                    },
                };
                self.focus_state.update(
                    FocusMessage::OpenWithTarget {
                        title: format!("Bloco de foco ({minutes} min)"),
                        task_id: None,
                        preset,
                    },
                    now,
                );
                self.status_banner = Some(format!("Bloco de foco de {minutes} min preparado."));
            }
            PaletteAction::QuickCreateTask(Some(title)) => {
                self.route = AppRoute::Projects;
                self.projects_state
                    .update(ProjectsMessage::QuickTaskTitleChanged(title.clone()), now);
                self.projects_state
                    .update(ProjectsMessage::CreateQuickTask, now);
                self.status_banner = Some(format!("Tarefa '{title}' criada."));
            }
            PaletteAction::QuickCreateTask(None) => {
                self.route = AppRoute::Projects;
                self.projects_state.update(
                    ProjectsMessage::OpenCreateTaskModal {
                        date: Some(now.date_naive()),
                        turn: TaskTurn::Anytime,
                    },
                    now,
                );
            }
            PaletteAction::QuickCreateEvent(Some(title)) => {
                self.route = AppRoute::Calendar;
                self.calendar_state.quick_add_event(&title, now);
                self.status_banner = Some(format!("Evento '{title}' criado no calendário."));
            }
            PaletteAction::QuickCreateEvent(None) => {
                self.route = AppRoute::Calendar;
                self.calendar_state.create_draft.open = true;
            }
            PaletteAction::LogMoodQuick => {
                self.route = AppRoute::Home;
            }
            PaletteAction::RandomTbrBook => {
                self.route = AppRoute::Bookshelf;
                self.handle_bookshelf_message(BookshelfMessage::PickRandomTbr);
            }
            PaletteAction::QuickReadingProgress(pages) => {
                self.execute_quick_reading_progress(pages);
            }
            PaletteAction::ExportData => self.pending_data = Some(DataRequest::Export),
            PaletteAction::ExportSheets => self.pending_data = Some(DataRequest::ExportSheets),
        }
    }

    fn execute_quick_reading_progress(&mut self, pages: u16) {
        self.route = AppRoute::Bookshelf;
        let target_id = self
            .bookshelf_state
            .books
            .iter()
            .find(|b| b.status == estudy_domain::BookStatus::Reading)
            .or_else(|| self.bookshelf_state.active_book())
            .map(|b| b.id);
        if let Some(book_id) = target_id {
            self.handle_bookshelf_message(BookshelfMessage::AdvanceProgress {
                book_id,
                delta: u32::from(pages),
            });
            self.status_banner = Some(format!("+{pages} páginas registradas na leitura."));
        } else {
            self.status_banner = Some("Nenhum livro ativo para somar progresso.".to_string());
        }
    }

    fn handle_home_message(&mut self, message: HomeMessage) {
        let now = self.clock.now();
        match message {
            HomeMessage::OpenPopup(popup) => self.set_home_popup(Some(popup)),
            HomeMessage::ClosePopup => self.set_home_popup(None),
            HomeMessage::SetCaptureKind(kind) => {
                if let HomeLoadState::Ready(data) = &mut self.home_state {
                    data.capture_kind = kind;
                }
            }
            HomeMessage::CaptureInputChanged(val) => {
                if let HomeLoadState::Ready(data) = &mut self.home_state {
                    data.capture_input = val;
                }
            }
            HomeMessage::SubmitQuickCapture => self.submit_home_quick_capture(now),
            HomeMessage::RequestSpotifySync
            | HomeMessage::SpotifyTrackSynced(_)
            | HomeMessage::ToggleSpotifyEditor
            | HomeMessage::SpotifyLinkInputChanged(_)
            | HomeMessage::SpotifyTitleInputChanged(_)
            | HomeMessage::SpotifyArtistInputChanged(_)
            | HomeMessage::SubmitSpotifyManualOrLink => {
                self.handle_home_spotify_message(message);
            }
            HomeMessage::SelectAudioTab(tab) => {
                if let HomeLoadState::Ready(data) = &mut self.home_state {
                    data.audio_tab = tab;
                }
            }
            HomeMessage::ToggleGardenOrnament(ornament) => {
                if let HomeLoadState::Ready(data) = &mut self.home_state {
                    data.garden.toggle_ornament(ornament);
                }
            }
            HomeMessage::OpenLastBook => {
                if let Some(id) = self.bookshelf_state.last_read_book().map(|b| b.id) {
                    self.bookshelf_state.selected_book_id = Some(id);
                }
                self.route = AppRoute::Bookshelf;
            }
            HomeMessage::SelectTodayMood(level) => {
                if let HomeLoadState::Ready(data) = &mut self.home_state {
                    data.set_today_mood(level);
                }
            }
            HomeMessage::ToggleMoodViewMode => {
                if let HomeLoadState::Ready(data) = &mut self.home_state {
                    data.mood_view = match data.mood_view {
                        MoodViewMode::Week => MoodViewMode::Year,
                        MoodViewMode::Year => MoodViewMode::Week,
                    };
                }
            }
            HomeMessage::SelectBoardFrame(frame) => {
                if let HomeLoadState::Ready(data) = &mut self.home_state {
                    data.pinboard.frame = frame;
                }
                self.loadout.board_frame = frame;
            }
            HomeMessage::ToggleTodayItem(idx) => {
                if let HomeLoadState::Ready(data) = &mut self.home_state
                    && let Some(item) = data.today_items.get_mut(idx)
                {
                    item.done = !item.done;
                }
            }
            HomeMessage::OpenTodayTimeline => {
                self.calendar_state.today_drawer_open = true;
            }
            HomeMessage::OpenCalendarWeek => {
                self.route = AppRoute::Projects;
                self.projects_state
                    .update(ProjectsMessage::SetTasksViewMode(TasksViewMode::Week), now);
            }
            HomeMessage::OpenCalendarDate(date) => {
                self.route = AppRoute::Calendar;
                self.projects_state
                    .update(ProjectsMessage::JumpToWeekOf(date), now);
            }
            HomeMessage::StartFocusWithMinutes(_)
            | HomeMessage::StartFocusForPin(_)
            | HomeMessage::PreviewProject(_)
            | HomeMessage::PreviewFocusPin(_) => self.handle_home_preview_or_focus(&message, now),
            HomeMessage::QuickCreateTask
            | HomeMessage::QuickCreateHabit
            | HomeMessage::QuickCreateEvent
            | HomeMessage::QuickCreateNote => self.handle_home_quick_create(&message, now),
            HomeMessage::ToggleEarlier => self.earlier_hours = self.earlier_hours.toggled(),
            // Quem reabre o banco é o shell desktop.
            HomeMessage::RetryLoad => {}
        }
    }

    fn handle_home_spotify_message(&mut self, message: HomeMessage) {
        if matches!(message, HomeMessage::RequestSpotifySync) {
            if let HomeLoadState::Ready(data) = &mut self.home_state {
                data.spotify.syncing = true;
                data.spotify.status_hint = None;
            }
            self.pending_spotify_sync = true;
            return;
        }

        let HomeLoadState::Ready(data) = &mut self.home_state else {
            return;
        };

        match message {
            HomeMessage::SpotifyTrackSynced(Ok(info)) => {
                data.spotify.syncing = false;
                data.spotify.title_input.clone_from(&info.title);
                data.spotify.artist_input.clone_from(&info.artist);
                data.spotify.link_input = info.track_url.clone().unwrap_or_default();
                data.spotify.set_track(Some(info.clone()));
                data.spotify.editing = false;
                data.spotify.status_hint = None;
                self.pending_spotify_persist = Some(info);
            }
            HomeMessage::SpotifyTrackSynced(Err(err)) => {
                data.spotify.syncing = false;
                data.spotify.status_hint = Some(err);
            }
            HomeMessage::ToggleSpotifyEditor => {
                data.spotify.editing = !data.spotify.editing;
                data.spotify.status_hint = None;
                if data.spotify.editing
                    && let Some(track) = &data.spotify.track
                {
                    if data.spotify.title_input.is_empty() {
                        data.spotify.title_input.clone_from(&track.title);
                    }
                    if data.spotify.artist_input.is_empty() {
                        data.spotify.artist_input.clone_from(&track.artist);
                    }
                }
            }
            HomeMessage::SpotifyLinkInputChanged(val) => data.spotify.link_input = val,
            HomeMessage::SpotifyTitleInputChanged(val) => data.spotify.title_input = val,
            HomeMessage::SpotifyArtistInputChanged(val) => data.spotify.artist_input = val,
            HomeMessage::SubmitSpotifyManualOrLink => {
                let link = data.spotify.link_input.trim().to_string();
                if link.contains("open.spotify.com/") || link.starts_with("spotify:") {
                    data.spotify.syncing = true;
                    data.spotify.status_hint = None;
                    self.pending_spotify_oembed_url = Some(link);
                    return;
                }
                let title = data.spotify.title_input.trim().to_string();
                if title.is_empty() {
                    data.spotify.status_hint =
                        Some("Informe o link do Spotify ou o título.".to_string());
                    return;
                }
                let artist = data.spotify.artist_input.trim().to_string();
                let info = SpotifyTrackInfo {
                    title,
                    artist: if artist.is_empty() {
                        "Spotify".to_string()
                    } else {
                        artist
                    },
                    cover_url: None,
                    cover_bytes: None,
                    track_url: None,
                };
                data.spotify.set_track(Some(info.clone()));
                data.spotify.editing = false;
                data.spotify.status_hint = None;
                self.pending_spotify_persist = Some(info);
            }
            _ => {}
        }
    }

    fn handle_home_preview_or_focus(
        &mut self,
        message: &HomeMessage,
        now: chrono::DateTime<chrono::Utc>,
    ) {
        match message {
            HomeMessage::StartFocusWithMinutes(minutes) => {
                let preset = match minutes {
                    50 => PomodoroPreset::Deep50_10,
                    15 => PomodoroPreset::Sprint15_3,
                    _ => PomodoroPreset::Classic25_5,
                };
                self.focus_state.update(
                    FocusMessage::OpenWithTarget {
                        title: format!("Bloco de foco ({minutes} min)"),
                        task_id: None,
                        preset,
                    },
                    now,
                );
                self.focus_state.update(FocusMessage::Start, now);
                self.focus_state.fullscreen_active = false;
            }
            HomeMessage::StartFocusForPin(pin_id) => self.start_focus_for_home_pin(pin_id, now),
            HomeMessage::PreviewProject(title) => {
                if let Some(proj) = self
                    .projects_state
                    .projects
                    .iter()
                    .find(|p| p.title.eq_ignore_ascii_case(title))
                    .or_else(|| self.projects_state.projects.first())
                {
                    let target_id = proj.id;
                    self.route = AppRoute::Projects;
                    self.active_overlay = ActiveOverlay::None;
                    self.projects_state
                        .update(ProjectsMessage::SelectProject(Some(target_id)), now);
                }
            }
            HomeMessage::PreviewFocusPin(pin_id) => {
                if let Some(task) = self
                    .projects_state
                    .tasks
                    .iter()
                    .find(|t| t.id.to_string() == *pin_id)
                    .or_else(|| self.projects_state.tasks.first())
                {
                    let task_id = task.id;
                    self.route = AppRoute::Projects;
                    self.projects_state
                        .update(ProjectsMessage::OpenEditTaskModal(task_id), now);
                }
            }
            _ => {}
        }
    }

    fn handle_home_quick_create(
        &mut self,
        message: &HomeMessage,
        now: chrono::DateTime<chrono::Utc>,
    ) {
        if matches!(
            self.active_overlay,
            ActiveOverlay::Notifications | ActiveOverlay::ModulesMenu
        ) {
            self.active_overlay = ActiveOverlay::None;
        }
        match message {
            HomeMessage::QuickCreateTask => {
                self.projects_state.update(
                    ProjectsMessage::OpenCreateTaskModal {
                        date: Some(now.date_naive()),
                        turn: TaskTurn::Anytime,
                    },
                    now,
                );
            }
            HomeMessage::QuickCreateHabit => {
                self.active_overlay = ActiveOverlay::QuickPopup(QuickPopup::HabitsQuick);
            }
            HomeMessage::QuickCreateEvent => {
                self.calendar_state.cursor_date = now.date_naive();
                self.calendar_state.create_draft.open = true;
                self.calendar_state.create_draft.editing_event_id = None;
                self.calendar_state.create_draft.title.clear();
            }
            HomeMessage::QuickCreateNote => {
                self.second_brain_state
                    .update(SecondBrainMessage::CreateNote, now);
                if let Some(note_id) = self.second_brain_state.selected_note_id {
                    self.active_overlay = ActiveOverlay::QuickPopup(QuickPopup::Note(note_id));
                }
            }
            _ => {}
        }
    }

    fn start_focus_for_home_pin(&mut self, pin_id: &str, now: chrono::DateTime<chrono::Utc>) {
        let pin_title = match &self.home_state {
            HomeLoadState::Ready(data) => data
                .focus_items
                .iter()
                .find(|pin| pin.id == pin_id)
                .map_or_else(
                    || "Bloco de foco (25 min)".to_string(),
                    |pin| pin.title.clone(),
                ),
            _ => "Bloco de foco (25 min)".to_string(),
        };
        self.focus_state.update(
            FocusMessage::OpenWithTarget {
                title: pin_title,
                task_id: None,
                preset: PomodoroPreset::Classic25_5,
            },
            now,
        );
        self.focus_state.update(FocusMessage::Start, now);
        self.focus_state.fullscreen_active = false;
    }

    fn submit_home_quick_capture(&mut self, now: chrono::DateTime<chrono::Utc>) {
        let HomeLoadState::Ready(data) = &mut self.home_state else {
            return;
        };
        let title = data.capture_input.trim().to_string();
        if title.is_empty() {
            return;
        }
        let kind = data.capture_kind;
        data.capture_input.clear();
        let today = now.date_naive();
        self.undo_action = None;

        match kind {
            crate::features::home::QuickCaptureKind::Task => {
                let day = parse_quick_entry(&title, today).date.unwrap_or(today);
                self.projects_state
                    .update(ProjectsMessage::QuickTaskTitleChanged(title), now);
                self.projects_state.update(
                    ProjectsMessage::CreateQuickTaskInTurn {
                        date: today,
                        turn: TaskTurn::Anytime,
                    },
                    now,
                );
                self.status_banner = Some(if day == today {
                    "Tarefa adicionada para hoje.".to_string()
                } else {
                    format!("Tarefa adicionada para {}.", day.format("%d/%m"))
                });
            }
            crate::features::home::QuickCaptureKind::Note => {
                self.second_brain_state
                    .update(SecondBrainMessage::QuickCaptureNote(title), now);
                self.status_banner = Some("Nota salva no Segundo cérebro.".to_string());
            }
            crate::features::home::QuickCaptureKind::Event => {
                self.calendar_state.cursor_date = today;
                self.calendar_state.quick_add_event(&title, now);
                self.status_banner = Some("Compromisso adicionado para hoje.".to_string());
            }
        }
    }

    /// A tela atual com o movimento de entrada. O véu existe sempre, para a árvore de
    /// widgets não mudar e a rolagem e o texto digitado continuarem onde estavam.
    fn view_page(&self, theme: EstudyTheme) -> Element<'_, AppMessage> {
        let body = container(self.view_route_body(theme))
            .padding(Padding::ZERO.top(self.page_motion.rise(self.page_progress)))
            .width(Length::Fill)
            .height(Length::Fill);
        let color = iced::Color {
            a: self.page_motion.veil(self.page_progress),
            ..theme.bg
        };
        let veil = container(iced::widget::space())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(color.into()),
                ..container::Style::default()
            });
        stack![body, veil]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_route_body(&self, theme: EstudyTheme) -> Element<'_, AppMessage> {
        let today = self.clock.now().date_naive();
        let content_width = self.effective_content_width();

        if self.in_focus() {
            return view_focus_mode(&self.focus_state, &self.focus_desk(content_width), theme)
                .map(AppMessage::FocusDesk);
        }

        let route_body: Element<'_, AppMessage> = match self.route {
            // O Foco já saiu acima, com a tela dele.
            AppRoute::Home | AppRoute::Focus => self.view_home_route(today, content_width, theme),
            AppRoute::Habits => view_habits(
                &self.habits_state,
                today,
                iced::Size::new(content_width, self.window_size.1),
                theme,
            )
            .map(AppMessage::Habits),
            // A Agenda vive em `Tarefas · Mês`; `open_agenda_in_tasks` troca a rota.
            AppRoute::Calendar | AppRoute::Projects => view_projects(
                &self.projects_state,
                &self.calendar_state.events,
                self.ritual_slot(content_width, theme),
                self.clock.now(),
                self.window_size,
                theme,
                AppMessage::Projects,
            ),
            // O Segundo Cérebro é o caderno; `open_brain_in_notebook` troca a rota.
            AppRoute::SecondBrain | AppRoute::Studies => view_studies(
                &self.studies_state,
                self.study_links(),
                NotebookSlot {
                    note: view_note_page(
                        &self.second_brain_state,
                        self.link_names(),
                        theme,
                        AppMessage::SecondBrain,
                    ),
                    open: self.second_brain_state.selected_note_id,
                    days: self
                        .on_day_page()
                        .then(|| self.day_slot(content_width, theme)),
                },
                today,
                content_width,
                theme,
                AppMessage::Studies,
            ),
            AppRoute::Bookshelf => view_bookshelf(
                &self.bookshelf_state,
                &self.reading_links(),
                self.clock.now().date_naive(),
                iced::Size::new(content_width, self.window_size.1),
                theme,
                AppMessage::Bookshelf,
            ),
            AppRoute::GardenAndPets => {
                view_garden_page(&self.garden_props(content_width), theme, AppMessage::Garden)
            }
            AppRoute::Achievements => view_achievements(
                self.achievements_props(content_width, theme),
                theme,
                AppMessage::Achievements,
            ),
            AppRoute::Settings => self.view_settings_route(content_width, theme),
            AppRoute::Finance => self.view_finance_route(content_width, theme),
            AppRoute::Shop => self.view_shop_route(content_width, theme),
        };

        let top_bar = top_bar::view_top_shell_bar(
            self.route,
            &self.focus_state,
            Some(self.next_commitment()),
            self.wallet_glance(),
            self.version_notice(),
            theme,
        );
        column![top_bar, route_body]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn home_props(&self, content_width: f32) -> HomeViewProps<'_> {
        HomeViewProps {
            state: &self.home_state,
            projects: &self.projects_state,
            habits: &self.habits_state,
            brain: &self.second_brain_state,
            calendar: &self.calendar_state,
            focus: &self.focus_state,
            garden: &self.garden_state,
            ornament: self.achievements.log.placed,
            studies: &self.studies_state,
            bookshelf: &self.bookshelf_state,
            now_utc: self.clock.now(),
            greeting: self.greeting(),
            day_view: self.settings_state.day_view,
            earlier_hours: self.earlier_hours,
            content_width,
            content_height: self.window_size.1 - top_bar::BAR_HEIGHT,
            prefs: self.shown_home_prefs(),
            breeze: self.settings_state.animations,
            weather: self.weather.as_ref(),
            strip: self.home_strip(),
            money: self.home_money(),
            pet_speech: self
                .mascot_bubble
                .is_open()
                .then(|| self.mascot_contextual_message()),
        }
    }

    /// Janela de detalhes da `Início`, por cima de tudo (barra lateral e topo incluídos).
    fn push_home_popup<'a>(
        &'a self,
        layers: &mut Vec<Element<'a, AppMessage>>,
        theme: EstudyTheme,
    ) {
        let HomeLoadState::Ready(data) = &self.home_state else {
            return;
        };
        if let Some(popup) = data.popup.as_ref().filter(|_| self.route == AppRoute::Home) {
            let props = self.home_props(self.window_size.0);
            layers.push(view_popup(popup, &props, theme).map(home_event));
        }
    }

    fn view_home_route(
        &self,
        today: chrono::NaiveDate,
        content_width: f32,
        theme: EstudyTheme,
    ) -> Element<'_, AppMessage> {
        let props = self.home_props(content_width);
        let base_home = view_home(&props, theme).map(home_event);
        let base_home: Element<'_, AppMessage> =
            match view_drag_ghost(&self.projects_state, self.window_size, theme) {
                Some(ghost) => stack![base_home, ghost].into(),
                None => base_home,
            };
        if let Some(modal) = &self.projects_state.task_modal {
            stack![
                base_home,
                view_task_modal(
                    &self.projects_state,
                    modal,
                    &self.calendar_state.events,
                    (today, self.window_size.1),
                    theme,
                    AppMessage::Projects,
                )
            ]
            .into()
        } else if self.calendar_state.create_draft.open {
            stack![
                base_home,
                view_create_event_modal(&self.calendar_state, theme, AppMessage::Calendar,)
            ]
            .into()
        } else {
            base_home
        }
    }
}

fn ease_out(progress: f32) -> f32 {
    let rest = 1.0 - progress;
    1.0 - rest * rest
}

/// Atalho de uma tecla que nenhum widget usou. Público para o robô de roteiros, que entrega
/// teclas sem a `Subscription` do Iced.
#[must_use]
pub fn map_shortcut(key: &Key, modifiers: Modifiers) -> Option<AppMessage> {
    if modifiers.command()
        && let Key::Character(ch) = key
    {
        if ch.eq_ignore_ascii_case("k") {
            return Some(AppMessage::Palette(PaletteMessage::Toggle));
        }
        if ch.eq_ignore_ascii_case("b") {
            return Some(AppMessage::ToggleContextSidebar);
        }
        if ch.eq_ignore_ascii_case("n") {
            return Some(AppMessage::Home(HomeMessage::QuickCreateTask));
        }
        if ch.eq_ignore_ascii_case("t") {
            return Some(AppMessage::ToggleTodayDrawer);
        }
        if ch.eq_ignore_ascii_case("d") {
            return Some(AppMessage::ToggleThemeMode);
        }
        if ch.eq_ignore_ascii_case("l") {
            return Some(AppMessage::Lock(LockMessage::Lock));
        }
        if ch.eq_ignore_ascii_case("j") {
            return Some(AppMessage::ToggleFocusDrawer);
        }
        match ch.as_str() {
            "1" => return Some(AppMessage::Navigate(AppRoute::Home)),
            "2" => return Some(AppMessage::Navigate(AppRoute::Projects)),
            "3" => return Some(AppMessage::Navigate(AppRoute::Habits)),
            "4" => return Some(AppMessage::Navigate(AppRoute::SecondBrain)),
            "5" => return Some(AppMessage::Navigate(AppRoute::Calendar)),
            "6" => return Some(AppMessage::Navigate(AppRoute::Studies)),
            "7" => return Some(AppMessage::Navigate(AppRoute::Bookshelf)),
            "8" => return Some(AppMessage::Navigate(AppRoute::GardenAndPets)),
            "9" => return Some(AppMessage::Navigate(AppRoute::Achievements)),
            "0" => return Some(AppMessage::Navigate(AppRoute::Shop)),
            _ => {}
        }
    }
    if matches!(key, Key::Named(keyboard::key::Named::Escape)) {
        return Some(AppMessage::CloseOverlays);
    }
    // Teclas soltas só chegam aqui quando nenhum campo de texto as usou.
    if matches!(key, Key::Named(keyboard::key::Named::Space)) {
        return Some(AppMessage::ReviewKey(ReviewKey::Reveal));
    }
    if modifiers.is_empty()
        && let Key::Character(ch) = key
        && let Ok(number @ 1..=4) = ch.parse::<usize>()
    {
        return Some(AppMessage::ReviewKey(ReviewKey::Rate(
            RecallRating::ALL[number - 1],
        )));
    }
    None
}

/// Helper para alternar entre presets de forma explícita na inicialização.
#[must_use]
pub const fn default_preset() -> ThemePreset {
    ThemePreset::OlivaOrganico
}

/// Converte os eventos da fatia `Início` nas mensagens do shell.
fn home_event(event: HomeDeskEvent) -> AppMessage {
    match event {
        HomeDeskEvent::Layout(m) => AppMessage::HomeLayout(m),
        HomeDeskEvent::Home(m) => AppMessage::Home(m),
        HomeDeskEvent::Projects(m) => AppMessage::Projects(m),
        HomeDeskEvent::Habits(m) => AppMessage::Habits(m),
        HomeDeskEvent::SecondBrain(m) => AppMessage::SecondBrain(m),
        HomeDeskEvent::Focus(m) => AppMessage::Focus(m),
        HomeDeskEvent::Studies(m) => AppMessage::Studies(m),
        HomeDeskEvent::Bookshelf(m) => AppMessage::Bookshelf(m),
        HomeDeskEvent::Navigate(r) => AppMessage::Navigate(r),
        HomeDeskEvent::OpenFocusPopup => AppMessage::OpenQuickPopup(QuickPopup::FocusQuick),
        HomeDeskEvent::OpenFocusFullscreen => AppMessage::QuickFocusShortcut,
        HomeDeskEvent::OpenPalette => AppMessage::Palette(PaletteMessage::Toggle),
        HomeDeskEvent::PokePet => AppMessage::ToggleMascotBubble,
        HomeDeskEvent::AnswerInvite(accepted) => AppMessage::AnswerInvite(accepted),
        HomeDeskEvent::CloseDay => AppMessage::Ritual(RitualMessage::Accept(Invite::CloseDay)),
        HomeDeskEvent::SeeDay => AppMessage::Ritual(RitualMessage::SeeDays),
        HomeDeskEvent::ToggleMoney => AppMessage::Finance(FinanceMessage::ToggleValues),
        HomeDeskEvent::Calendar(m) => AppMessage::Calendar(m),
    }
}
