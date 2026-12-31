//! O que sai na pasta exportada.

#![allow(clippy::unwrap_used)]

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use estudy_app::{
    Connection, ExportService, ExportedFile, HabitsService, NewHabit, NewNote, NotesService,
};
use estudy_domain::{
    CalendarEvent, EntityId, MoneyCategory, MoneyChange, MoneyEntry, MoneyPlace, RecurrenceRule,
};
use estudy_storage::{SqliteCalendarRepository, SqliteFinanceRepository};

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 31, 1, 30, 0).unwrap()
}

fn database() -> Connection {
    let mut conn = estudy_storage::open_in_memory().unwrap();
    estudy_storage::apply_migrations(&mut conn, None, now()).unwrap();
    conn
}

fn text<'a>(files: &'a [ExportedFile], path: &str) -> &'a str {
    files
        .iter()
        .find(|file| file.path == path)
        .map_or("", |file| &file.text)
}

#[test]
fn an_empty_profile_has_nothing_to_export() {
    assert_eq!(ExportService::files(&database()).unwrap(), []);
}

#[test]
fn money_goes_to_columns_that_can_be_summed() {
    let mut conn = database();
    let entry = |title: &str, cents, category, day, to| {
        MoneyChange::SaveEntry(MoneyEntry {
            id: EntityId::new_v7(),
            title: title.to_string(),
            cents,
            category,
            place: MoneyPlace::Bank,
            day: NaiveDate::from_ymd_opt(2026, 12, day).unwrap(),
            group: None,
            part: None,
            due: None,
            to,
        })
    };
    let changes = [
        entry("Mercado; feira", 123_490, MoneyCategory::Food, 22, None),
        entry("Bolsa", 120_000, MoneyCategory::Scholarship, 5, None),
        entry(
            "Troco",
            1_000,
            MoneyCategory::Transfer,
            23,
            Some(MoneyPlace::Cash),
        ),
    ];
    SqliteFinanceRepository::save(&mut conn, &changes, now()).unwrap();

    let files = ExportService::files(&conn).unwrap();
    let sheet = text(&files, "financas.csv");
    assert!(sheet.starts_with('\u{feff}'));
    let lines: Vec<&str> = sheet.lines().collect();
    assert_eq!(lines.len(), 4);
    assert!(lines[1].starts_with("05/12/2026;Bolsa;1200,00;;;Bolsa;"));
    assert!(lines[2].starts_with("22/12/2026;\"Mercado; feira\";;1234,90;;Comida;"));
    assert!(lines[3].starts_with("23/12/2026;Troco;;;10,00;Entre contas;"));
}

#[test]
fn times_come_out_as_the_clock_showed() {
    let mut conn = database();
    let event = CalendarEvent {
        id: EntityId::new_v7(),
        title: "Aula".to_string(),
        description: String::new(),
        project_id: None,
        starts_at: now(),
        ends_at: now() + chrono::Duration::hours(1),
        all_day: false,
        recurrence: Some(RecurrenceRule::Weekly),
        color_token: "sky".to_string(),
        tags: vec!["faculdade".to_string()],
        created_at: now(),
        updated_at: now(),
    };
    SqliteCalendarRepository::save_event(&mut conn, &event, None).unwrap();

    let files = ExportService::files(&conn).unwrap();
    let line = text(&files, "agenda.csv").lines().nth(1).unwrap();
    assert_eq!(line, "Aula;31/12/2026;01:30;02:30;;toda semana;faculdade;");
}

#[test]
fn habits_and_notes_come_out_readable() {
    let mut conn = database();
    let habit = NewHabit {
        title: "Ler".to_string(),
        detail: String::new(),
        weekly_goal: 7,
        color_index: 0,
    };
    let saved = HabitsService::create(&mut conn, &habit, now()).unwrap();
    let day = NaiveDate::from_ymd_opt(2026, 12, 30).unwrap();
    HabitsService::mark(&mut conn, &saved.id, (day, true), now()).unwrap();
    let note = NewNote {
        title: "Resumo: \"grafos\"".to_string(),
        body_md: "# Um\n\ntexto".to_string(),
        tags: vec!["cálculo".to_string()],
    };
    NotesService::create(&conn, &note, now()).unwrap();

    let files = ExportService::files(&conn).unwrap();
    assert!(text(&files, "habitos.csv").contains("Ler;"));
    assert!(text(&files, "habitos-dias.csv").contains("30/12/2026;Ler"));
    let note = text(&files, "notas/Resumo grafos.md");
    assert!(note.starts_with("---\ntitle: \"Resumo: \\\"grafos\\\"\"\n"));
    assert!(note.contains("tags: [\"cálculo\"]"));
    assert!(note.ends_with("---\n\n# Um\n\ntexto\n"));
}
