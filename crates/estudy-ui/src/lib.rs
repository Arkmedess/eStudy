//! Camada de interface MVU do **eStudy**.
//!
//! Organizada em fatias verticais testáveis sem GPU, com Barra de Comando (`Ctrl+K`)
//! e Home pessoal em 3 colunas sobre o `estudy-ui-kit`.

pub mod app;
pub mod command_palette;
pub mod features;
pub(crate) mod shared;

pub use shared::day_view::DayView;
pub(crate) mod shell;

pub use app::{
    ActiveOverlay, AppEffects, AppMessage, EstudyApp, QuickPopup, ReviewKey, UndoAction,
    map_shortcut,
};
pub use command_palette::{
    AppRoute, CommandPaletteState, PaletteAction, PaletteCommand, PaletteMessage,
};
pub use features::achievements::{
    AchievementsMessage, AchievementsState, AchievementsTab, MedalFilter,
};
pub use features::bookshelf::{
    BookOrder, BookshelfDirtyBatch, BookshelfFilter, BookshelfMessage, BookshelfState, CoverBatch,
    CoverJob, CoverOption, CoverOutcome, LibraryView, ReadingTab,
};
pub use features::calendar::{CalendarMessage, CalendarState};
pub use features::finance::{
    FinanceMessage, FinanceState, FinanceTab, OwnMessage, Repeat, SliceChange,
};
pub use features::garden::{GardenMessage, GardenState, GardenTab};
pub use features::habits::{HabitsMessage, HabitsState, HabitsTab};
pub use features::home::{
    FocusPinItem, HomeBlock, HomeColumn, HomeDashboardData, HomeLoadState, HomeMessage, HomePopup,
    HomePrefs, LayoutMessage, MAX_FOCUS_PINS, MAX_PINNED_MEDALS, MedalBadge, MoodDayEntry,
    MoodLevel, MoodViewMode, PinboardState, ProfileSummary, ProjectCardSummary, QuickCaptureKind,
    SpotifyCardState, SpotifyTrackInfo, TodayItem, Wallpaper, WeatherSnapshot,
};
pub use features::lock::{
    LockAnswer, LockField, LockMessage, LockPrompt, LockRequest, LockState, Secret,
};
pub use features::projects::{
    CONTEXT_SIDEBAR_WIDTH, ContextSubmenu, DRAFT_FIELD, DescriptionTab, DragTarget,
    ProjectsMessage, ProjectsState, RoutineMessage, TaskContextMenu, TaskDrawerState,
    TaskModalMode, TaskModalState, TasksScreen, TasksViewMode, UpcomingEventItem,
};
pub use features::rituals::{Invite, Mood, NextStep, RitualMessage, Rituals};
pub use features::second_brain::{BrainEditorTab, SecondBrainMessage, SecondBrainState};
pub use features::settings::{
    AgentApp, AgentEntry, AutoBackup, CloudStage, CloudState, CopyEntry, DataRequest, ModeChoice,
    PetMessage, PetPrefs, SettingsMessage, SettingsState, SettingsTab, StartIn, UpdateStage,
};
pub use features::shop::{ShopMessage, ShopState, ShopTab, WalletRequest, WalletView};
pub use features::studies::{StudiesDirtyBatch, StudiesMessage, StudiesState, StudiesTab};
