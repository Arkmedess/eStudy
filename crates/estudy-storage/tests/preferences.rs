//! Preferências gravadas e cópias de segurança que não mentem.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use chrono::{TimeZone, Utc};
use estudy_domain::EntityId;
use estudy_storage::{
    SqlitePreferencesRepository as Prefs, apply_migrations, export_clean_snapshot, open_in_memory,
};
use rusqlite::Connection;
use tempfile::TempDir;

fn migrated() -> Connection {
    let mut conn = open_in_memory().expect("banco em memória");
    apply_migrations(&mut conn, None, Utc::now()).expect("migração");
    conn
}

#[test]
fn a_preference_is_absent_until_chosen_and_the_last_choice_wins() {
    let conn = migrated();
    let now = Utc.with_ymd_and_hms(2026, 12, 23, 12, 0, 0).unwrap();
    assert_eq!(Prefs::get(&conn, "theme").expect("ler"), None);
    for value in ["menta", "o \"meu\" tema"] {
        Prefs::set(&conn, "theme", value, now).expect("gravar");
        assert_eq!(
            Prefs::get(&conn, "theme").expect("ler").as_deref(),
            Some(value)
        );
    }
}

#[test]
fn renaming_changes_only_the_given_profile() {
    let conn = migrated();
    let ids = [EntityId::new_v7(), EntityId::new_v7()];
    for id in ids {
        conn.execute(
            "INSERT INTO local_profiles (id, display_name, created_at, updated_at) \
             VALUES (?1, 'Estudante', '2026-12-23T00:00:00Z', '2026-12-23T00:00:00Z')",
            [id.to_string()],
        )
        .expect("perfil");
    }
    Prefs::rename_profile(&conn, ids[0], "Bia", Utc::now()).expect("renomear");
    let name = |id: EntityId| -> String {
        conn.query_row(
            "SELECT display_name FROM local_profiles WHERE id = ?1",
            [id.to_string()],
            |row| row.get(0),
        )
        .expect("nome")
    };
    assert_eq!(name(ids[0]), "Bia");
    assert_eq!(name(ids[1]), "Estudante");
}

#[test]
fn a_blocked_copy_fails_and_keeps_the_previous_file() {
    let temp = TempDir::new().expect("pasta");
    let db = temp.path().join("banco.db");
    let source = Connection::open(&db).expect("banco");
    source
        .execute_batch("CREATE TABLE t (x); INSERT INTO t VALUES (1);")
        .expect("dados");
    source
        .busy_timeout(std::time::Duration::ZERO)
        .expect("sem espera");
    let copy = temp.path().join("copia.db");
    export_clean_snapshot(&source, &copy).expect("primeira cópia");
    let before = std::fs::read(&copy).expect("ler cópia");

    let other = Connection::open(&db).expect("outra conexão");
    other.execute_batch("BEGIN EXCLUSIVE").expect("trava");

    assert!(export_clean_snapshot(&source, &copy).is_err());
    assert!(std::fs::read(&copy).expect("ler cópia") == before);
}
