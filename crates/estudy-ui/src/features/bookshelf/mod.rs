//! Fatia vertical da Estante de Leituras e *Reader Companion*.

pub mod state;
pub mod view;

pub use state::{BookshelfDirtyBatch, BookshelfFilter, BookshelfMessage, BookshelfState};
pub use view::view_bookshelf;
