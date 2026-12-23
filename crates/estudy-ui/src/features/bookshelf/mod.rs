//! Fatia vertical da Leitura: livro aberto, biblioteca, diário, trechos e ritmo.

mod calendar;
mod covers;
mod details;
mod diary;
mod drawings;
mod hero;
mod library;
mod pace;
mod picker;
mod pieces;
mod quotes;
mod side;
pub mod state;
pub mod view;

pub use covers::{CoverBatch, CoverJob, CoverOption, CoverOutcome};
pub use state::{
    BookOrder, BookshelfDirtyBatch, BookshelfFilter, BookshelfMessage, BookshelfState, LibraryView,
    ReadingTab,
};
pub use view::{ReadingLinks, view_bookshelf};
