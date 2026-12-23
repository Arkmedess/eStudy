//! Fatia vertical da Leitura: livro aberto, estante, diário, trechos e ritmo.

mod binding;
mod bookcase;
mod details;
mod drawings;
mod hero;
mod pages;
mod side;
pub mod state;
pub mod view;

pub use state::{
    BookshelfDirtyBatch, BookshelfFilter, BookshelfMessage, BookshelfState, ReadingTab,
};
pub use view::{ReadingLinks, view_bookshelf};
