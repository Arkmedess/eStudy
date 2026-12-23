//! Fatia da página do dia: uma folha por data, com o que aconteceu nela ao lado.

mod state;
mod view;

pub use state::{DaysMessage, DaysState};
pub(crate) use view::excerpt;
pub use view::{DayFact, DayPage, DaysProps, TouchedNote, view_days, view_days_actions};
