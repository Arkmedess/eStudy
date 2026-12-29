//! Módulo de Leitura.

use chrono::{DateTime, Datelike, Utc};
use estudy_domain::{ReadingLog, join_reading_comment};
use estudy_storage::{BookshelfSnapshot, SqliteBookshelfRepository, StorageError};
use rusqlite::Connection;

use crate::error::{AppError, body, id, missing};

/// Casos de uso da Leitura.
pub struct BooksService;

impl BooksService {
    /// Livros, prateleiras, registros e a meta do ano de `now`.
    pub fn shelf(conn: &Connection, now: DateTime<Utc>) -> Result<BookshelfSnapshot, StorageError> {
        SqliteBookshelfRepository::load_all(conn, now.year())
    }

    /// Diz em que página a pessoa parou; devolve o registro quando houve avanço.
    ///
    /// Voltar de página só corrige o livro.
    pub fn stop_at(
        conn: &mut Connection,
        book_id: &str,
        page: u32,
        comment: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<ReadingLog>, AppError> {
        let wanted = id(book_id)?;
        let comment = body(comment, "comentário")?;
        let mut book = Self::shelf(conn, now)?
            .books
            .into_iter()
            .find(|book| book.id == wanted)
            .ok_or_else(|| missing("livro não encontrado"))?;
        let mut log = book.stop_at(page, now.date_naive());
        SqliteBookshelfRepository::save_book(conn, &book, now)?;
        if let Some(log) = &mut log {
            log.logged_at = now;
            log.comment = join_reading_comment(None, &comment);
            SqliteBookshelfRepository::insert_reading_log(conn, log)?;
        }
        Ok(log)
    }
}
