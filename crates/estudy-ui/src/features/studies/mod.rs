//! Fatia vertical do módulo de Estudos: ciclo contínuo, revisões espaçadas, flashcards e métricas.

mod blocks;
mod cards_view;
mod errors_view;
mod library;
mod links;
mod marker_view;
pub mod state;
mod stats_view;
mod syllabus;
mod syllabus_view;
mod today;
mod today_view;
mod topics;
pub mod view;

pub use links::{LinkItem, NoteLink, StudyLinks};
pub use state::{StatsRange, StudiesDirtyBatch, StudiesMessage, StudiesState, StudiesTab};
pub use today::{ReviewItem, ReviewSession};
pub use topics::{RenameDraft, TopicMessage};
pub use view::view_studies;
