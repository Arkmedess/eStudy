//! Fatia vertical do Segundo Cérebro (`Ideias, notas, referências e links`).

mod state;
mod view;

pub use state::{BrainEditorTab, SecondBrainMessage, SecondBrainState, compute_note_connections};
pub use view::{view_note_editor_modal, view_notes_graph_canvas, view_second_brain};
