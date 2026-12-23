//! Fatia vertical do Pomodoro, Modo Foco em tela cheia e controles de áudio DSP.

mod dial;
mod mode;
pub mod popup;
pub mod state;
pub mod view;

pub use mode::{FocusDesk, FocusDeskEvent, NextItem, NextUp, NowItem, view_focus_mode};
pub use popup::{FocusPopupEvent, view_focus_popup};
pub use state::{
    FREE_BLOCK, FocusLogEntry, FocusMessage, FocusPresetChoice, FocusState, PostSessionCaptureDraft,
};
pub use view::view_pomodoro_card;
