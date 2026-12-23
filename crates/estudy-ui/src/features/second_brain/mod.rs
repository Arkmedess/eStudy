//! Fatia vertical do Segundo Cérebro (`Ideias, notas, referências e links`).

mod editing;
mod state;
mod text_view;
mod view;

pub use editing::NoteMark;
pub use state::{BrainEditorTab, SecondBrainMessage, SecondBrainState};
pub use view::{view_note_body, view_note_editor_modal, view_note_page};
