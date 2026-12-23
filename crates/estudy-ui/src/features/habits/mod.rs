//! Fatia vertical do módulo de Hábitos: hoje, a semana, o mês e o ritmo.

mod history;
mod popup;
mod side;
mod state;
mod view;
mod week;

pub use popup::{HabitsPopupEvent, view_habits_popup};
pub use state::{HabitsMessage, HabitsState, HabitsTab};
pub use view::view_habits;
