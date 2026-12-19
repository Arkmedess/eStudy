//! Fatia vertical do módulo de Hábitos (`Hábitos — O que você repete`).

mod popup;
mod state;
mod view;

pub use popup::{HabitsPopupEvent, view_habits_popup};
pub use state::{HabitsMessage, HabitsState};
pub use view::view_habits;
