//! Compromissos da Agenda (mostrados em `Tarefas · Mês`) e o Drawer "Hoje".

pub mod event_modal;
pub mod state;
pub mod today_drawer;

pub use event_modal::view_create_event_modal;
pub use state::{CalendarMessage, CalendarState};
pub use today_drawer::view_today_drawer;
