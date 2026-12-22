//! Repositório transacional `SQLite` para a Estante de Leituras (sem consultas N+1).

use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use estudy_domain::{
    Book, BookFormat, BookQuote, BookStatus, Bookshelf, EntityId, ProgressUnit, ReadingLog,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::error::StorageError;

#[derive(Debug, Default, Serialize, Deserialize)]
struct BookExtra {
    #[serde(default)]
    color_index: usize,
}

/// Fotografia completa em lote da Estante de Leituras carregada do `SQLite`.
#[derive(Debug, Clone, Default)]
pub struct BookshelfSnapshot {
    /// Livros ativos com prateleiras e citações já associadas.
    pub books: Vec<Book>,
    /// Prateleiras personalizadas ativas ordenadas por `sort_order`.
    pub shelves: Vec<Bookshelf>,
    /// Meta anual de livros concluídos para o ano consultado.
    pub annual_goal_books: u16,
    /// Histórico de avanços, do mais antigo ao mais novo.
    pub logs: Vec<ReadingLog>,
}

/// Operações de persistência da Estante de Leituras em `SQLite`.
pub struct SqliteBookshelfRepository;

impl SqliteBookshelfRepository {
    /// Carrega livros, prateleiras, associações, citações e meta anual sem consultas N+1.
    pub fn load_all(conn: &Connection, year: i32) -> Result<BookshelfSnapshot, StorageError> {
        let shelves = load_shelves(conn)?;
        let mut shelf_map = load_shelf_links(conn)?;
        let mut quotes_map = load_quotes_by_book(conn)?;
        let annual_goal_books = load_annual_goal(conn, year)?;
        let books = load_books(conn, &mut shelf_map, &mut quotes_map)?;

        Ok(BookshelfSnapshot {
            books,
            shelves,
            annual_goal_books,
            logs: load_logs(conn)?,
        })
    }

    /// Salva (upsert) um livro com prateleiras e citações na mesma transação.
    pub fn save_book(
        conn: &mut Connection,
        book: &Book,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let tx = conn.transaction()?;
        upsert_book_row(&tx, book, now)?;
        sync_book_shelves(&tx, book, now)?;
        sync_book_quotes(&tx, book, now)?;
        tx.commit()?;
        Ok(())
    }

    /// Marca um livro como excluído (*soft delete*).
    pub fn delete_book(
        conn: &Connection,
        book_id: &EntityId,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        conn.execute(
            "UPDATE books SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2",
            params![now_iso, book_id.to_string()],
        )?;
        Ok(())
    }

    /// Salva (upsert) uma prateleira personalizada em `bookshelves`.
    pub fn save_shelf(
        conn: &Connection,
        shelf: &Bookshelf,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        conn.execute(
            "INSERT INTO bookshelves (id, name, description, sort_order, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)
             ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                description = excluded.description,
                sort_order = excluded.sort_order,
                updated_at = excluded.updated_at,
                deleted_at = NULL",
            params![
                shelf.id.to_string(),
                shelf.name,
                shelf.description,
                i64::from(shelf.sort_order),
                now_iso,
            ],
        )?;
        Ok(())
    }

    /// Marca uma prateleira como excluída (*soft delete*).
    pub fn delete_shelf(
        conn: &Connection,
        shelf_id: &EntityId,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        conn.execute(
            "UPDATE bookshelves SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2",
            params![now_iso, shelf_id.to_string()],
        )?;
        Ok(())
    }

    /// Registra uma movimentação histórica de páginas/progresso em `book_reading_logs`.
    pub fn insert_reading_log(conn: &Connection, log: &ReadingLog) -> Result<(), StorageError> {
        let logged_iso = log.logged_at.to_rfc3339_opts(SecondsFormat::Secs, true);
        conn.execute(
            "INSERT INTO book_reading_logs (id, book_id, delta_units, current_units, comment, logged_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET comment = excluded.comment",
            params![
                log.id.to_string(),
                log.book_id.to_string(),
                i64::from(log.delta_units),
                i64::from(log.current_units),
                log.comment,
                logged_iso,
            ],
        )?;
        Ok(())
    }

    /// Salva a meta anual de livros para `year` em `reading_goals`.
    pub fn save_annual_goal(
        conn: &Connection,
        year: i32,
        target_books: u16,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        let period_key = year.to_string();
        conn.execute(
            "INSERT INTO reading_goals (
                id, period_type, period_key, target_books, target_pages, created_at, updated_at
             ) VALUES (?1, 'annual', ?2, ?3, 0, ?4, ?4)
             ON CONFLICT(period_type, period_key) DO UPDATE SET
                target_books = excluded.target_books,
                updated_at = excluded.updated_at,
                deleted_at = NULL",
            params![
                EntityId::new_v7().to_string(),
                period_key,
                i64::from(target_books),
                now_iso,
            ],
        )?;
        Ok(())
    }
}

fn upsert_book_row(
    tx: &Transaction<'_>,
    book: &Book,
    now: DateTime<Utc>,
) -> Result<(), StorageError> {
    let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
    let extra_json = serde_json::to_string(&BookExtra {
        color_index: book.color_index,
    })
    .unwrap_or_else(|_| "{}".to_string());
    let rating = book.rating_half_stars.map(i64::from);
    let started = book.started_at.map(|d| d.format("%Y-%m-%d").to_string());
    let finished = book.finished_at.map(|d| d.format("%Y-%m-%d").to_string());

    tx.execute(
        "INSERT INTO books (
            id, title, author, format, status, progress_unit, total_units, current_units,
            rating_half_stars, genre, open_library_key, started_at, finished_at, extra_json,
            created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?15)
         ON CONFLICT(id) DO UPDATE SET
            title = excluded.title,
            author = excluded.author,
            format = excluded.format,
            status = excluded.status,
            progress_unit = excluded.progress_unit,
            total_units = excluded.total_units,
            current_units = excluded.current_units,
            rating_half_stars = excluded.rating_half_stars,
            genre = excluded.genre,
            open_library_key = excluded.open_library_key,
            started_at = excluded.started_at,
            finished_at = excluded.finished_at,
            extra_json = excluded.extra_json,
            updated_at = excluded.updated_at,
            deleted_at = NULL",
        params![
            book.id.to_string(),
            book.title,
            book.author,
            book.format.as_db_str(),
            book.status.as_db_str(),
            book.progress_unit.as_db_str(),
            i64::from(book.total_units),
            i64::from(book.current_units),
            rating,
            book.genre,
            book.open_library_key,
            started,
            finished,
            extra_json,
            now_iso,
        ],
    )?;
    Ok(())
}

fn sync_book_shelves(
    tx: &Transaction<'_>,
    book: &Book,
    now: DateTime<Utc>,
) -> Result<(), StorageError> {
    let book_id = book.id.to_string();
    let now_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
    tx.execute(
        "DELETE FROM bookshelf_items WHERE book_id = ?1",
        params![book_id],
    )?;
    for (idx, shelf_id) in book.shelf_ids.iter().enumerate() {
        let sort_order = i64::try_from(idx).unwrap_or(0);
        tx.execute(
            "INSERT OR IGNORE INTO bookshelf_items (bookshelf_id, book_id, sort_order, added_at)
             SELECT id, ?2, ?3, ?4 FROM bookshelves WHERE id = ?1",
            params![shelf_id.to_string(), book_id, sort_order, now_iso],
        )?;
    }
    Ok(())
}

fn sync_book_quotes(
    tx: &Transaction<'_>,
    book: &Book,
    now: DateTime<Utc>,
) -> Result<(), StorageError> {
    let book_id = book.id.to_string();
    let updated_iso = now.to_rfc3339_opts(SecondsFormat::Secs, true);
    tx.execute(
        "DELETE FROM book_quotes WHERE book_id = ?1",
        params![book_id],
    )?;
    for quote in &book.quotes {
        let created_iso = quote.created_at.to_rfc3339_opts(SecondsFormat::Secs, true);
        tx.execute(
            "INSERT INTO book_quotes (id, book_id, page_ref, quote_text, comment, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                quote.id.to_string(),
                book_id,
                quote.page_ref,
                quote.quote_text,
                quote.comment,
                created_iso,
                updated_iso,
            ],
        )?;
    }
    Ok(())
}

fn load_shelves(conn: &Connection) -> Result<Vec<Bookshelf>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, description, sort_order
         FROM bookshelves
         WHERE deleted_at IS NULL
         ORDER BY sort_order ASC, created_at ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, i64>(3)?,
        ))
    })?;

    let mut shelves = Vec::new();
    for row in rows {
        let (raw_id, name, description, sort_order) = row?;
        shelves.push(Bookshelf {
            id: EntityId::parse(&raw_id)?,
            name,
            description,
            sort_order: i32::try_from(sort_order).unwrap_or(0),
        });
    }
    Ok(shelves)
}

fn load_shelf_links(conn: &Connection) -> Result<HashMap<String, Vec<EntityId>>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT book_id, bookshelf_id FROM bookshelf_items ORDER BY sort_order ASC, added_at ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;

    let mut map: HashMap<String, Vec<EntityId>> = HashMap::new();
    for row in rows {
        let (book_id, shelf_raw) = row?;
        if let Ok(shelf_id) = EntityId::parse(&shelf_raw) {
            map.entry(book_id).or_default().push(shelf_id);
        }
    }
    Ok(map)
}

fn load_quotes_by_book(conn: &Connection) -> Result<HashMap<String, Vec<BookQuote>>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, book_id, page_ref, quote_text, comment, created_at
         FROM book_quotes
         WHERE deleted_at IS NULL
         ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, String>(5)?,
        ))
    })?;

    let mut map: HashMap<String, Vec<BookQuote>> = HashMap::new();
    for row in rows {
        let (raw_id, raw_book, page_ref, quote_text, comment, created_raw) = row?;
        let created_at = DateTime::parse_from_rfc3339(&created_raw)
            .map_or_else(|_| Utc::now(), |dt| dt.with_timezone(&Utc));
        let quote = BookQuote {
            id: EntityId::parse(&raw_id)?,
            book_id: EntityId::parse(&raw_book)?,
            page_ref,
            quote_text,
            comment,
            created_at,
        };
        map.entry(raw_book).or_default().push(quote);
    }
    Ok(map)
}

fn load_logs(conn: &Connection) -> Result<Vec<ReadingLog>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, book_id, delta_units, current_units, comment, logged_at
         FROM book_reading_logs
         ORDER BY logged_at ASC, id ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, i64>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, String>(5)?,
        ))
    })?;

    let mut logs = Vec::new();
    for row in rows {
        let (raw_id, raw_book, delta, current, comment, logged_raw) = row?;
        let Ok(logged_at) = DateTime::parse_from_rfc3339(&logged_raw) else {
            continue;
        };
        logs.push(ReadingLog {
            id: EntityId::parse(&raw_id)?,
            book_id: EntityId::parse(&raw_book)?,
            delta_units: i32::try_from(delta).unwrap_or(0),
            current_units: u32::try_from(current).unwrap_or(0),
            comment,
            logged_at: logged_at.with_timezone(&Utc),
        });
    }
    Ok(logs)
}

fn load_annual_goal(conn: &Connection, year: i32) -> Result<u16, StorageError> {
    let raw: Option<i64> = conn
        .query_row(
            "SELECT target_books FROM reading_goals
             WHERE period_type = 'annual' AND period_key = ?1 AND deleted_at IS NULL
             LIMIT 1",
            [year.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    Ok(raw.map_or(12, |val| u16::try_from(val.max(0)).unwrap_or(12)))
}

fn load_books(
    conn: &Connection,
    shelf_map: &mut HashMap<String, Vec<EntityId>>,
    quotes_map: &mut HashMap<String, Vec<BookQuote>>,
) -> Result<Vec<Book>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, title, author, format, status, progress_unit, total_units, current_units,
                rating_half_stars, genre, open_library_key, started_at, finished_at, extra_json
         FROM books
         WHERE deleted_at IS NULL
         ORDER BY updated_at DESC, created_at DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, i64>(6)?,
            row.get::<_, i64>(7)?,
            row.get::<_, Option<i64>>(8)?,
            row.get::<_, String>(9)?,
            row.get::<_, Option<String>>(10)?,
            row.get::<_, Option<String>>(11)?,
            row.get::<_, Option<String>>(12)?,
            row.get::<_, String>(13)?,
        ))
    })?;

    let mut books = Vec::new();
    for row in rows {
        let (
            raw_id,
            title,
            author,
            format_raw,
            status_raw,
            unit_raw,
            total_u,
            cur_u,
            rating,
            genre,
            ol_key,
            started_raw,
            finished_raw,
            extra_raw,
        ) = row?;
        let extra: BookExtra = serde_json::from_str(&extra_raw).unwrap_or_default();
        let shelf_ids = shelf_map.remove(&raw_id).unwrap_or_default();
        let quotes = quotes_map.remove(&raw_id).unwrap_or_default();

        books.push(Book {
            id: EntityId::parse(&raw_id)?,
            title,
            author,
            format: BookFormat::from_db_str(&format_raw),
            status: BookStatus::from_db_str(&status_raw),
            progress_unit: ProgressUnit::from_db_str(&unit_raw),
            total_units: u32::try_from(total_u.max(0)).unwrap_or(0),
            current_units: u32::try_from(cur_u.max(0)).unwrap_or(0),
            rating_half_stars: rating.and_then(|v| u8::try_from(v).ok()),
            genre,
            open_library_key: ol_key,
            color_index: extra.color_index,
            shelf_ids,
            quotes,
            started_at: started_raw
                .as_deref()
                .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()),
            finished_at: finished_raw
                .as_deref()
                .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()),
        });
    }
    Ok(books)
}
