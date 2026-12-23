//! Registro de leitura: campo rápido, ritmo e previsão.

use chrono::{Duration, NaiveDate};
use std::collections::BTreeMap;

use crate::bookshelf::{Book, BookStatus, ReadingLog};
use crate::ids::EntityId;

/// Janela, em dias, usada para calcular o ritmo.
const PACE_WINDOW: i64 = 14;

/// Reações possíveis a um dia de leitura, como ficam gravadas no registro.
pub const READING_MOODS: [&str; 3] = ["fluiu", "travou", "marcou"];

/// Entre a reação e a frase do dia, no comentário do registro.
const COMMENT_JOINT: &str = " · ";

/// Separa o comentário de um registro em reação e frase do dia.
#[must_use]
pub fn split_reading_comment(comment: &str) -> (Option<&'static str>, &str) {
    for mood in READING_MOODS {
        if comment == mood {
            return (Some(mood), "");
        }
        let rest = comment.strip_prefix(mood);
        if let Some(line) = rest.and_then(|rest| rest.strip_prefix(COMMENT_JOINT)) {
            return (Some(mood), line);
        }
    }
    (None, comment)
}

/// Junta reação e frase do dia no formato lido por [`split_reading_comment`].
#[must_use]
pub fn join_reading_comment(mood: Option<&str>, line: &str) -> String {
    match (mood, line.trim()) {
        (Some(mood), "") => mood.to_string(),
        (Some(mood), line) => format!("{mood}{COMMENT_JOINT}{line}"),
        (None, line) => line.to_string(),
    }
}

/// O que o campo rápido da Leitura entendeu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadingEntry {
    /// `p. 260`, com um pedaço opcional do título.
    Position {
        /// Página em que a pessoa parou.
        page: u32,
        /// Trecho do título que identifica o livro; vazio usa o livro aberto.
        hint: String,
    },
    /// `Título — Autor`.
    NewBook {
        /// Título informado.
        title: String,
        /// Autoria; vazia quando não informada.
        author: String,
    },
}

/// Interpreta o campo rápido; `None` para texto vazio.
#[must_use]
pub fn parse_reading_entry(input: &str) -> Option<ReadingEntry> {
    let text = input.trim();
    if text.is_empty() {
        return None;
    }
    if let Some(position) = parse_position(text) {
        return Some(position);
    }
    let (title, author) = text
        .split_once(" — ")
        .or_else(|| text.split_once(" - "))
        .unwrap_or((text, ""));
    Some(ReadingEntry::NewBook {
        title: title.trim().to_string(),
        author: author.trim().to_string(),
    })
}

fn parse_position(text: &str) -> Option<ReadingEntry> {
    let lower = text.to_lowercase();
    let rest = ["pág.", "pág", "pag.", "pag", "p.", "p "]
        .iter()
        .find_map(|prefix| lower.strip_prefix(prefix))?
        .trim_start();
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    let page = digits.parse().ok()?;
    Some(ReadingEntry::Position {
        page,
        hint: rest[digits.len()..].trim().to_string(),
    })
}

impl Book {
    /// Move a leitura para `page`. Só gera registro quando houve avanço; voltar apenas corrige.
    pub fn stop_at(&mut self, page: u32, today: NaiveDate) -> Option<ReadingLog> {
        let page = if self.total_units > 0 {
            page.min(self.total_units)
        } else {
            page
        };
        if page > self.current_units {
            return Some(self.advance_progress(page - self.current_units, today));
        }
        if page < self.current_units {
            self.current_units = page;
            if self.status == BookStatus::Completed {
                self.status = BookStatus::Reading;
                self.finished_at = None;
            }
        }
        None
    }
}

/// Páginas registradas em um dia.
#[must_use]
pub fn pages_on(logs: &[ReadingLog], day: NaiveDate) -> u32 {
    logs.iter()
        .filter(|log| log.logged_at.date_naive() == day)
        .map(|log| u32::try_from(log.delta_units).unwrap_or(0))
        .sum()
}

/// Páginas de cada dia com leitura.
#[must_use]
pub fn pages_by_day(logs: &[ReadingLog]) -> BTreeMap<NaiveDate, u32> {
    let mut days = BTreeMap::new();
    for log in logs {
        let pages = u32::try_from(log.delta_units).unwrap_or(0);
        if pages > 0 {
            *days.entry(log.logged_at.date_naive()).or_insert(0) += pages;
        }
    }
    days
}

/// Dias seguidos de leitura até hoje e a maior sequência já feita.
#[must_use]
pub fn reading_streaks(days: &BTreeMap<NaiveDate, u32>, today: NaiveDate) -> (u32, u32) {
    let (mut run, mut best, mut last) = (0, 0, None::<NaiveDate>);
    for day in days.keys().filter(|day| **day <= today) {
        let linked = last.is_some_and(|last| (*day - last).num_days() == 1);
        run = if linked { run + 1 } else { 1 };
        best = best.max(run);
        last = Some(*day);
    }
    let alive = last.is_some_and(|last| (today - last).num_days() <= 1);
    (if alive { run } else { 0 }, best)
}

/// Média diária de um livro desde o primeiro registro dos últimos 14 dias.
#[must_use]
pub fn pace_per_day(logs: &[ReadingLog], book_id: EntityId, today: NaiveDate) -> Option<u32> {
    average(logs.iter().filter(|log| log.book_id == book_id), today)
}

/// Média diária somando todos os livros, na mesma janela.
#[must_use]
pub fn reading_pace(logs: &[ReadingLog], today: NaiveDate) -> Option<u32> {
    average(logs.iter(), today)
}

fn average<'a>(logs: impl Iterator<Item = &'a ReadingLog>, today: NaiveDate) -> Option<u32> {
    let from = today - Duration::days(PACE_WINDOW - 1);
    let (mut total, mut first) = (0_u32, today);
    for log in logs {
        let day = log.logged_at.date_naive();
        if day >= from && day <= today {
            total += u32::try_from(log.delta_units).unwrap_or(0);
            first = first.min(day);
        }
    }
    let days = u32::try_from((today - first).num_days() + 1).unwrap_or(1);
    (total > 0).then(|| (total / days).max(1))
}

/// Trecho previsto de um livro na linha do tempo da leitura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadingSpan {
    /// Livro.
    pub book_id: EntityId,
    /// Dias entre hoje e o começo.
    pub starts_in: u32,
    /// Dias até terminar, contados do começo.
    pub days: u32,
}

/// Quando cada livro termina no ritmo atual: os abertos já, os da fila um depois do outro.
#[must_use]
pub fn reading_plan(books: &[Book], logs: &[ReadingLog], today: NaiveDate) -> Vec<ReadingSpan> {
    let overall = reading_pace(logs, today);
    let mut plan = Vec::new();
    let mut free_from = 0;
    for book in books.iter().filter(|b| b.status == BookStatus::Reading) {
        let pace = pace_per_day(logs, book.id, today).or(overall);
        if let Some(days) = days_left(book, pace) {
            free_from = free_from.max(days);
            plan.push(ReadingSpan {
                book_id: book.id,
                starts_in: 0,
                days,
            });
        }
    }
    for book in books.iter().filter(|b| b.status == BookStatus::WantToRead) {
        if let Some(days) = days_left(book, overall) {
            plan.push(ReadingSpan {
                book_id: book.id,
                starts_in: free_from,
                days,
            });
            free_from += days;
        }
    }
    plan
}

/// Dias até o fim no ritmo informado; `None` sem total, sem ritmo ou já terminado.
#[must_use]
pub fn days_left(book: &Book, pace: Option<u32>) -> Option<u32> {
    let left = book.total_units.saturating_sub(book.current_units);
    let pace = pace.filter(|pace| *pace > 0)?;
    (left > 0).then(|| left.div_ceil(pace))
}
