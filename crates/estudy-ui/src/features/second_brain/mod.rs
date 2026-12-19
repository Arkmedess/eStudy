//! Fatia vertical do Segundo Cérebro (`Ideias, notas, referências e links`).

mod state;
mod view;

pub use state::{
    BrainEditorTab, ConnectedNoteSummary, NoteLinkReason, SecondBrainMessage, SecondBrainState,
    compute_note_connections, connected_notes_for,
};
pub use view::{
    graph_screen_to_world, graph_world_to_screen, layout_graph_nodes_for, view_note_editor_modal,
    view_notes_graph_canvas, view_second_brain,
};
