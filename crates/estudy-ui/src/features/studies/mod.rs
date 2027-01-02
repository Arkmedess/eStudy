//! Fatia vertical do módulo de Estudos: ciclo contínuo, revisões espaçadas, flashcards e métricas.

mod blocks;
mod cards_view;
mod desk;
mod errors_view;
mod library;
mod links;
mod map;
mod marker_view;
mod notebook;
mod notebook_view;
mod paper;
pub mod state;
mod stats_view;
mod syllabus;
mod syllabus_view;
mod today;
mod today_view;
mod topics;
pub mod view;

pub use links::{LinkItem, NoteLink, StudyLinks};
pub use notebook::NotebookPlace;
pub use notebook_view::{DaysSlot, NotebookSlot};
pub use state::{StatsRange, StudiesDirtyBatch, StudiesMessage, StudiesState, StudiesTab};
pub use today::{ReviewItem, ReviewSession};
pub use topics::{RenameDraft, TopicMessage};
pub use view::view_studies;
