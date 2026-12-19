//! Fatia vertical do Pomodoro, Modo Foco em tela cheia e controles de áudio DSP.

pub mod popup;
pub mod state;
pub mod view;

pub use popup::{FocusPopupEvent, view_focus_popup};
pub use state::{FocusMessage, FocusPresetChoice, FocusState, PostSessionCaptureDraft};
pub use view::{
    view_focus_mode, view_home_pomodoro_card, view_home_pomodoro_card_with_audio,
    view_pomodoro_card,
};
