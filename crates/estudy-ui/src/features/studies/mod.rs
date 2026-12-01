//! Fatia vertical do módulo de Estudos: ciclo contínuo, revisões espaçadas, flashcards e métricas.

pub mod analytics_canvas;
pub mod state;
pub mod view;

pub use analytics_canvas::{SubjectStudyBar, SubjectStudyBarsCanvas};
pub use state::{StudiesDirtyBatch, StudiesMessage, StudiesState, StudiesTab};
pub use view::view_studies;
