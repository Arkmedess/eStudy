//! Fatia vertical do Segundo Cérebro (`Ideias, notas, referências e links`).

mod state;
mod view;

pub use state::{
    BrainEditorTab, ConnectedNoteSummary, NoteLinkReason, SecondBrainMessage, SecondBrainState,
    compute_note_connections, connected_notes_for,
};
pub use view::{view_note_editor_modal, view_note_page};
