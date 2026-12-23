//! Copiar, listar, girar e restaurar.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use chrono::{DateTime, Duration, TimeZone, Utc};
use estudy_storage::{
    AppPaths, BackupKind, MAX_AUTO_BACKUPS, SqlitePreferencesRepository as Prefs, apply_migrations,
    auto_backup_due, create_backup, list_backups, open_connection, restore_backup,
};
use rusqlite::Connection;
use tempfile::TempDir;

struct Desk {
    paths: AppPaths,
    conn: Connection,
    _temp: TempDir,
}

fn at(minutes: i64) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 23, 12, 0, 0).unwrap() + Duration::minutes(minutes)
}

fn desk() -> Desk {
    let temp = TempDir::new().expect("pasta");
    let paths = AppPaths::from_sandbox_root(temp.path());
    paths.ensure_dirs().expect("pastas");
    let mut conn = open_connection(&paths.db_path()).expect("banco");
    apply_migrations(&mut conn, None, at(0)).expect("migração");
    Desk {
        paths,
        conn,
        _temp: temp,
    }
}

fn city(conn: &Connection) -> Option<String> {
    Prefs::get(conn, "city").expect("ler")
}

#[test]
fn restoring_brings_the_old_data_back_and_keeps_a_way_home() {
    let mut desk = desk();
    let dir = desk.paths.backups_dir();
    Prefs::set(&desk.conn, "city", "Recife", at(0)).expect("gravar");
    let copy = create_backup(&desk.conn, &dir, BackupKind::Manual, at(1)).expect("copiar");
    Prefs::set(&desk.conn, "city", "Olinda", at(2)).expect("gravar");

    restore_backup(&mut desk.conn, &copy, &dir, at(3)).expect("restaurar");
    assert_eq!(city(&desk.conn).as_deref(), Some("Recife"));

    let safety = list_backups(&dir)
        .into_iter()
        .find(|file| file.kind == BackupKind::PreRestore)
        .expect("cópia de antes");
    restore_backup(&mut desk.conn, &safety.path, &dir, at(4)).expect("voltar");
    assert_eq!(city(&desk.conn).as_deref(), Some("Olinda"));

    // O que foi restaurado está no arquivo, não só nesta conexão.
    let fresh = open_connection(&desk.paths.db_path()).expect("reabrir");
    assert_eq!(city(&fresh).as_deref(), Some("Olinda"));
}

#[test]
fn a_file_that_cannot_be_used_leaves_everything_in_place() {
    let mut desk = desk();
    let dir = desk.paths.backups_dir();
    Prefs::set(&desk.conn, "city", "Recife", at(0)).expect("gravar");
    let foreign = dir.join("outro.db");
    Connection::open(&foreign)
        .expect("criar")
        .execute_batch("CREATE TABLE t (x);")
        .expect("tabela");
    let broken = dir.join("quebrado.db");
    std::fs::write(&broken, b"isto nao e um banco").expect("escrever");
    let newer = create_backup(&desk.conn, &dir, BackupKind::Manual, at(1)).expect("copiar");
    Connection::open(&newer)
        .expect("abrir")
        .execute_batch(
            "INSERT INTO schema_migrations (version, name, checksum_sha256, applied_at) \
             VALUES (99, 'futuro', 'x', '2030-01-01T00:00:00Z')",
        )
        .expect("versão");

    for file in [foreign, broken, newer, dir.join("sumiu.db")] {
        assert!(restore_backup(&mut desk.conn, &file, &dir, at(2)).is_err());
        assert_eq!(city(&desk.conn).as_deref(), Some("Recife"));
    }
}

#[test]
fn only_automatic_copies_are_discarded() {
    let desk = desk();
    let dir = desk.paths.backups_dir();
    create_backup(&desk.conn, &dir, BackupKind::Manual, at(0)).expect("manual");
    for step in 1..=10 {
        create_backup(&desk.conn, &dir, BackupKind::Auto, at(step)).expect("automática");
    }
    let files = list_backups(&dir);
    let count = |kind| files.iter().filter(|file| file.kind == kind).count();
    assert_eq!(count(BackupKind::Auto), MAX_AUTO_BACKUPS);
    assert_eq!(count(BackupKind::Manual), 1);
    assert_eq!(files[0].taken_at, at(10));

    let day = Duration::days(1);
    assert!(!auto_backup_due(&files, day, at(20)));
    assert!(auto_backup_due(&files, day, at(10) + day));
    assert!(auto_backup_due(&[], day, at(0)));
}
