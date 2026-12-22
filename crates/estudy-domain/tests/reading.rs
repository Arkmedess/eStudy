//! Regras de registro de leitura, ritmo e previsão.
#![allow(clippy::expect_used)]

use chrono::NaiveDate;
use estudy_domain::{
    Book, BookFormat, BookStatus, EntityId, ProgressUnit, ReadingEntry, ReadingLog, days_left,
    pace_per_day, pages_on, parse_reading_entry,
};

fn day(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, d).expect("data")
}

fn book(total: u32, current: u32) -> Book {
    Book {
        id: EntityId::new_v7(),
        title: "Duna".into(),
        author: String::new(),
        format: BookFormat::Physical,
        status: BookStatus::WantToRead,
        progress_unit: ProgressUnit::Pages,
        total_units: total,
        current_units: current,
        rating_half_stars: None,
        genre: String::new(),
        open_library_key: None,
        color_index: 0,
        shelf_ids: Vec::new(),
        quotes: Vec::new(),
        started_at: None,
        finished_at: None,
    }
}

fn log(book: &Book, delta: i32, on: u32) -> ReadingLog {
    let mut copy = book.clone();
    let mut entry = copy.advance_progress(1, day(on));
    entry.delta_units = delta;
    entry
}

#[test]
fn entry_reads_a_page_or_a_new_book() {
    let page = |page, hint: &str| {
        Some(ReadingEntry::Position {
            page,
            hint: hint.into(),
        })
    };
    assert_eq!(parse_reading_entry("p. 260"), page(260, ""));
    assert_eq!(parse_reading_entry("pág 18 duna"), page(18, "duna"));
    assert_eq!(parse_reading_entry("P.40"), page(40, ""));
    let new = |title: &str, author: &str| {
        Some(ReadingEntry::NewBook {
            title: title.into(),
            author: author.into(),
        })
    };
    assert_eq!(
        parse_reading_entry("Duna — Frank Herbert"),
        new("Duna", "Frank Herbert")
    );
    assert_eq!(parse_reading_entry("Pachinko"), new("Pachinko", ""));
    assert_eq!(parse_reading_entry("   "), None);
}

#[test]
fn stopping_on_a_page_logs_only_what_was_read() {
    let mut reading = book(100, 0);
    let entry = reading.stop_at(30, day(1)).expect("registro");
    assert_eq!((entry.delta_units, reading.current_units), (30, 30));
    assert_eq!(reading.status, BookStatus::Reading);
    // Voltar a página corrige a posição sem contar leitura.
    assert!(reading.stop_at(20, day(2)).is_none());
    assert_eq!(reading.current_units, 20);
    reading.stop_at(500, day(3)).expect("fim");
    assert_eq!(
        (reading.status, reading.current_units),
        (BookStatus::Completed, 100)
    );
}

#[test]
fn unknown_length_never_finishes_by_itself() {
    let mut reading = book(0, 0);
    reading.stop_at(900, day(1)).expect("registro");
    assert_eq!(
        (reading.status, reading.progress_pct()),
        (BookStatus::Reading, 0)
    );
}

#[test]
fn pace_and_forecast_come_from_recent_logs() {
    let reading = book(100, 40);
    assert_eq!(pace_per_day(&[], reading.id, day(10)), None);
    let logs = [log(&reading, 20, 9), log(&reading, 10, 10)];
    assert_eq!(pace_per_day(&logs, reading.id, day(10)), Some(15));
    assert_eq!(days_left(&reading, Some(15)), Some(4));
    assert_eq!(days_left(&book(0, 40), Some(15)), None);
    assert_eq!(pages_on(&logs, day(9)), 20);
    assert_eq!(pace_per_day(&logs, reading.id, day(30)), None);
}
