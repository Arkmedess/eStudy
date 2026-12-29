//! Fatia vertical Home Pessoal Viva (kanban, seu dia, relógio, jardim, leitura e finanças).

mod cards;
pub(crate) mod day_plan;
pub(crate) mod dial;
mod hills;
pub mod layout;
mod pet_perch;
pub(crate) mod popup;
pub(crate) mod scenery;
pub mod state;
pub mod view;
pub(crate) mod wallpaper;
pub mod weather;

pub use cards::strip::{HomeStrip, StripInvite};
pub use layout::{HomeBlock, HomeColumn, HomePrefs, LayoutMessage, Wallpaper};
pub use popup::HomePopup;
pub(crate) use popup::view_popup;
pub use state::{
    FixedScheduleSlot, FocusPinItem, GardenOrnament, GardenPreviewState, HomeAudioTab,
    HomeDashboardData, HomeDeskCard, HomeDeskLayoutPlan, HomeLoadState, HomeMessage,
    MAX_FOCUS_PINS, MAX_PINNED_MEDALS, MedalBadge, MoodDayEntry, MoodLevel, MoodViewMode,
    PinboardState, ProfileSummary, ProjectCardSummary, QuickCaptureKind, SpotifyCardState,
    SpotifyTrackInfo, TodayItem, home_desk_layout_plan, home_fixed_schedule_slots,
};
pub use view::{HomeDeskEvent, HomeMoney, HomeViewProps, view_home};
pub use weather::WeatherSnapshot;
