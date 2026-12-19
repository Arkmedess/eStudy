//! Fatia vertical Home Pessoal Viva (Mesa do Dia híbrida B+A com Jardim).

mod cards;
mod garden_canvas;
pub mod state;
pub mod view;

pub use state::{
    BotanicalStage, FixedScheduleSlot, FocusPinItem, GardenOrnament, GardenPreviewState,
    HomeAudioTab, HomeDashboardData, HomeDeskCard, HomeDeskLayoutPlan, HomeLoadState, HomeMessage,
    MAX_FOCUS_PINS, MAX_PINNED_MEDALS, MedalBadge, MoodDayEntry, MoodLevel, MoodViewMode,
    PinboardState, ProfileSummary, ProjectCardSummary, QuickCaptureKind, SpotifyCardState,
    SpotifyTrackInfo, TodayItem, botanical_stage_for_cycles, home_desk_layout_plan,
    home_fixed_schedule_slots,
};
pub use view::{HomeDeskEvent, HomeViewProps, view_home};
