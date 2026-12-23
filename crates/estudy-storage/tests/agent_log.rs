//! Registro dos pedidos de agentes e abertura do banco por outro processo.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use chrono::{Duration, TimeZone, Utc};
use estudy_storage::{
    AgentAction, AgentOutcome, SqliteAgentLogRepository as Log, SqlitePreferencesRepository,
    StorageError, apply_migrations, data_version, open_connection, open_existing, open_in_memory,
};
use tempfile::TempDir;

#[test]
fn the_log_keeps_only_the_newest_requests() {
    let mut conn = open_in_memory().expect("banco");
    apply_migrations(&mut conn, None, Utc::now()).expect("migração");
    let start = Utc.with_ymd_and_hms(2026, 12, 23, 12, 0, 0).unwrap();
    for n in 0..510 {
        let action = AgentAction {
            tool: "tarefa_criar".to_string(),
            args_json: format!("{{\"titulo\":\"{n}\"}}"),
            outcome: AgentOutcome::Denied,
            problem: Some("sem permissão".to_string()),
            at: start + Duration::seconds(n),
        };
        Log::record(&conn, &action).expect("anotar");
    }
    let all = Log::recent(&conn, 1000).expect("ler");
    assert_eq!(all.len(), 500);
    assert_eq!(all[0].args_json, "{\"titulo\":\"509\"}");
    assert_eq!(all[0].outcome, AgentOutcome::Denied);
    assert_eq!(all[0].at, start + Duration::seconds(509));
}

#[test]
fn another_process_never_creates_nor_migrates_the_database() {
    let dir = TempDir::new().expect("pasta");
    let path = dir.path().join("estudy.db");
    assert!(open_existing(&path).is_err());
    assert!(!path.exists());

    let mut conn = open_connection(&path).expect("criar");
    assert!(matches!(
        open_existing(&path),
        Err(StorageError::OutdatedDatabase { found: 0, .. })
    ));
    apply_migrations(&mut conn, None, Utc::now()).expect("migração");
    assert!(open_existing(&path).is_ok());
}

#[test]
fn only_writes_from_another_connection_are_noticed() {
    let dir = TempDir::new().expect("pasta");
    let path = dir.path().join("estudy.db");
    let mut mine = open_connection(&path).expect("criar");
    apply_migrations(&mut mine, None, Utc::now()).expect("migração");
    let write = |conn: &_, value| {
        SqlitePreferencesRepository::set(conn, "k", value, Utc::now()).expect("gravar");
    };
    let before = data_version(&mine).expect("versão");
    write(&mine, "a");
    assert_eq!(data_version(&mine).expect("versão"), before);

    write(&open_existing(&path).expect("outra"), "b");
    assert_ne!(data_version(&mine).expect("versão"), before);
}
