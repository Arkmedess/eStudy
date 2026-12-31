//! Carteira no `SQLite`: teto por dia, ponto de controle e o que acontece quando a cadeia não confere.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use chrono::{DateTime, TimeZone, Utc};
use estudy_domain::{
    DAILY_COIN_CAP, DomainError, EntityId, FocusModality, FocusSessionDraft, LedgerEntryType,
    Species, WalletBook, WalletEntryDraft, purchased_items,
};
use estudy_storage::{
    AppPaths, BackupKind, SqliteFocusRepository, SqliteWalletRepository, StorageError,
    apply_migrations, create_backup, open_connection, open_in_memory, restore_backup,
};
use rusqlite::Connection;

const SECRET: &[u8] = b"carteira-de-teste";

/// Hora do relógio de parede, como o app a entrega.
fn at(day: u32, hour: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, hour, 0, 0).unwrap()
}

fn add_profile(conn: &Connection) -> EntityId {
    let profile = EntityId::new_v7();
    conn.execute(
        "INSERT INTO local_profiles (id, display_name, created_at, updated_at)
         VALUES (?1, 'Bia', '2026-12-01T10:00:00Z', '2026-12-01T10:00:00Z')",
        [profile.to_string()],
    )
    .unwrap();
    profile
}

fn desk() -> (Connection, EntityId) {
    let mut conn = open_in_memory().unwrap();
    apply_migrations(&mut conn, None, at(1, 8)).unwrap();
    let profile = add_profile(&conn);
    (conn, profile)
}

fn record(
    conn: &mut Connection,
    profile: EntityId,
    kind: LedgerEntryType,
    amount: i64,
    when: DateTime<Utc>,
) -> Result<i64, StorageError> {
    let id = EntityId::new_v7();
    let draft = WalletEntryDraft {
        id,
        entry_type: kind,
        amount,
        reference_id: format!("teste:{id}"),
        idempotency_key: id.to_string(),
        created_at: when,
    };
    SqliteWalletRepository::record_entry(conn, SECRET, &profile, draft, None)
        .map(|entry| entry.amount)
}

fn balance(conn: &Connection, profile: EntityId) -> Result<i64, StorageError> {
    SqliteWalletRepository::verify_wallet_balance(conn, SECRET, &profile)
}

fn block(start: DateTime<Utc>, minutes: u32) -> FocusSessionDraft {
    FocusSessionDraft {
        id: EntityId::new_v7(),
        modality: FocusModality::Focus,
        duration_minutes: minutes,
        questions_total: 0,
        questions_right: 0,
        note_capture: None,
        task_id: None,
        subject_id: None,
        started_at: start,
        ended_at: start + chrono::Duration::minutes(i64::from(minutes)),
        title: None,
        interrupted: false,
        species: Species::Daisy,
    }
}

fn is_locked<T>(result: &Result<T, StorageError>) -> bool {
    matches!(
        result,
        Err(StorageError::Domain(
            DomainError::WalletChainTampered { .. }
        ))
    )
}

#[test]
fn the_daily_cap_adds_up_every_recurring_source() {
    use LedgerEntryType::{AchievementReward, PomodoroFocus, RoutineGoal};
    let (mut conn, bia) = desk();

    assert_eq!(
        record(&mut conn, bia, PomodoroFocus, 140, at(23, 22)).unwrap(),
        140
    );
    assert_eq!(
        record(&mut conn, bia, RoutineGoal, 30, at(23, 23)).unwrap(),
        5,
        "só entra o que cabe até {DAILY_COIN_CAP}, guardadas as moedas do check-in"
    );
    assert!(matches!(
        record(&mut conn, bia, PomodoroFocus, 5, at(23, 23)),
        Err(StorageError::Domain(DomainError::DailyCoinCapReached))
    ));
    assert_eq!(
        record(&mut conn, bia, AchievementReward, 40, at(23, 23)).unwrap(),
        40
    );
    assert_eq!(
        record(&mut conn, bia, PomodoroFocus, 5, at(24, 0)).unwrap(),
        5,
        "a meia-noite do computador abre outro dia"
    );
    assert_eq!(balance(&conn, bia).unwrap(), 190);
}

#[test]
fn removing_the_last_entries_is_noticed() {
    let (mut conn, bia) = desk();
    record(
        &mut conn,
        bia,
        LedgerEntryType::PomodoroFocus,
        100,
        at(22, 9),
    )
    .unwrap();
    record(
        &mut conn,
        bia,
        LedgerEntryType::ShopPurchase,
        -80,
        at(22, 10),
    )
    .unwrap();
    assert_eq!(balance(&conn, bia).unwrap(), 20);

    conn.execute("DELETE FROM wallet_ledger WHERE seq = 2", [])
        .unwrap();
    assert!(is_locked(&balance(&conn, bia)));
    assert!(is_locked(&record(
        &mut conn,
        bia,
        LedgerEntryType::PomodoroFocus,
        5,
        at(22, 11)
    )));

    conn.execute("DELETE FROM wallet_ledger", []).unwrap();
    assert!(is_locked(&balance(&conn, bia)));
}

#[test]
fn removing_only_the_checkpoint_is_noticed() {
    let (mut conn, bia) = desk();
    record(
        &mut conn,
        bia,
        LedgerEntryType::PomodoroFocus,
        10,
        at(22, 9),
    )
    .unwrap();
    conn.execute("DELETE FROM wallet_checkpoints", []).unwrap();
    assert!(is_locked(&balance(&conn, bia)));
}

#[test]
fn a_wallet_from_before_the_checkpoint_stays_valid() {
    let (mut conn, bia) = desk();
    for hour in 9..12 {
        record(
            &mut conn,
            bia,
            LedgerEntryType::PomodoroFocus,
            10,
            at(22, hour),
        )
        .unwrap();
    }
    conn.execute_batch(
        "DROP TABLE wallet_checkpoints; DROP TABLE finance_entries; DROP TABLE finance_plans;
         DROP TABLE finance_plan_parts;
         DROP TABLE finance_plan_months; DROP TABLE finance_goals; DROP TABLE finance_settings;
         DROP TABLE finance_accounts; DROP TABLE finance_themes;
         DROP TABLE sync_rows; DROP TABLE sync_ledger;
         DELETE FROM schema_migrations WHERE version >= 3;",
    )
    .unwrap();

    let report = apply_migrations(&mut conn, None, at(23, 8)).unwrap();
    assert_eq!(report.applied_versions, vec![3, 4, 5, 6, 7]);
    assert_eq!(balance(&conn, bia).unwrap(), 30);
    record(&mut conn, bia, LedgerEntryType::PomodoroFocus, 5, at(23, 9)).unwrap();
    assert_eq!(balance(&conn, bia).unwrap(), 35);

    conn.execute("DELETE FROM wallet_ledger WHERE seq = 4", [])
        .unwrap();
    assert!(is_locked(&balance(&conn, bia)));
}

#[test]
fn restoring_a_copy_is_not_fraud() {
    let temp = tempfile::TempDir::new().unwrap();
    let paths = AppPaths::from_sandbox_root(temp.path());
    paths.ensure_dirs().unwrap();
    let mut conn = open_connection(&paths.db_path()).unwrap();
    apply_migrations(&mut conn, None, at(1, 8)).unwrap();
    let bia = add_profile(&conn);
    let earn = |conn: &mut Connection, hour| {
        record(conn, bia, LedgerEntryType::PomodoroFocus, 10, at(22, hour)).unwrap()
    };
    earn(&mut conn, 9);
    let copy = create_backup(&conn, &paths.backups_dir(), BackupKind::Manual, at(22, 10)).unwrap();
    earn(&mut conn, 11);
    assert_eq!(balance(&conn, bia).unwrap(), 20);

    restore_backup(&mut conn, &copy, &paths.backups_dir(), at(22, 12)).unwrap();
    assert_eq!(balance(&conn, bia).unwrap(), 10);
    earn(&mut conn, 13);
    assert_eq!(balance(&conn, bia).unwrap(), 20);
}

#[test]
fn a_block_of_focus_is_kept_even_when_the_wallet_is_locked() {
    let (mut conn, bia) = desk();
    let focus = |conn: &mut Connection, hour| {
        SqliteFocusRepository::record_session(conn, SECRET, &bia, block(at(22, hour), 25), None)
            .unwrap()
            .awarded_coins
    };
    assert_eq!(focus(&mut conn, 9), 5);
    conn.execute("UPDATE wallet_ledger SET amount = 9999", [])
        .unwrap();

    assert_eq!(focus(&mut conn, 10), 0);
    let day = at(22, 0).date_naive();
    assert_eq!(
        SqliteFocusRepository::today_focus_minutes(&conn, day).unwrap(),
        50
    );
}

#[test]
fn focus_reports_what_was_really_credited() {
    let (mut conn, bia) = desk();
    record(
        &mut conn,
        bia,
        LedgerEntryType::PomodoroFocus,
        140,
        at(22, 8),
    )
    .unwrap();
    let mut coins = |hour| {
        SqliteFocusRepository::record_session(
            &mut conn,
            SECRET,
            &bia,
            block(at(22, hour), 25),
            None,
        )
        .unwrap()
        .awarded_coins
    };
    let credited = [coins(9), coins(10), coins(11)];
    assert_eq!(credited, [5, 0, 0], "as últimas 5 são do check-in");
}

#[test]
fn the_checkin_pays_once_a_day_and_survives_a_turned_back_clock() {
    let (mut conn, bia) = desk();
    let mut check_in = |when| SqliteWalletRepository::check_in(&mut conn, SECRET, &bia, when);

    assert_eq!(check_in(at(22, 23)).unwrap(), 5);
    assert_eq!(check_in(at(22, 23)).unwrap(), 0);
    assert_eq!(check_in(at(23, 0)).unwrap(), 5, "outro dia no calendário");
    assert!(matches!(
        check_in(at(21, 12)),
        Err(StorageError::Domain(DomainError::ClockBehind(_)))
    ));
    assert_eq!(check_in(at(24, 9)).unwrap(), 5);
    assert_eq!(check_in(at(26, 9)).unwrap(), 5);
    assert_eq!(check_in(at(27, 9)).unwrap(), 25, "5º dia do mês");
    assert_eq!(balance(&conn, bia).unwrap(), 45);
}

#[test]
fn each_profile_has_its_own_checkin() {
    let (mut conn, bia) = desk();
    let leo = add_profile(&conn);
    for profile in [bia, leo] {
        let coins = SqliteWalletRepository::check_in(&mut conn, SECRET, &profile, at(22, 9));
        assert_eq!(coins.unwrap(), 5);
    }
}

fn buy(conn: &mut Connection, profile: EntityId, offer: &str) -> Result<i64, StorageError> {
    SqliteWalletRepository::purchase(conn, SECRET, &profile, offer, at(23, 12))
}

fn book(conn: &Connection, profile: EntityId) -> WalletBook {
    SqliteWalletRepository::book(conn, SECRET, &profile).unwrap()
}

#[test]
fn buying_twice_charges_once() {
    let (mut conn, bia) = desk();
    record(&mut conn, bia, LedgerEntryType::AdminGrant, 300, at(22, 9)).unwrap();

    assert_eq!(buy(&mut conn, bia, "tema_lavanda").unwrap(), 200);
    assert_eq!(buy(&mut conn, bia, "tema_lavanda").unwrap(), 0);
    let book = book(&conn, bia);
    assert_eq!((book.balance, book.locked), (100, false));
    assert!(purchased_items(&book.entries).contains("tema_lavanda"));
}

#[test]
fn a_purchase_without_enough_coins_changes_nothing() {
    let (mut conn, bia) = desk();
    record(&mut conn, bia, LedgerEntryType::AdminGrant, 50, at(22, 9)).unwrap();
    assert!(matches!(
        buy(&mut conn, bia, "conjunto_cerejeira"),
        Err(StorageError::Domain(DomainError::InsufficientBalance {
            available: 50,
            required: 285
        }))
    ));
    assert_eq!(book(&conn, bia).entries.len(), 1);
}

#[test]
fn a_set_charges_only_the_missing_pieces() {
    let (mut conn, bia) = desk();
    record(&mut conn, bia, LedgerEntryType::AdminGrant, 300, at(22, 9)).unwrap();
    assert_eq!(buy(&mut conn, bia, "conjunto_noite").unwrap(), 180);
    assert_eq!(buy(&mut conn, bia, "conjunto_noite").unwrap(), 0);
    assert_eq!(buy(&mut conn, bia, "tabua_anil").unwrap(), 0);
    assert_eq!(balance(&conn, bia).unwrap(), 120);
}

#[test]
fn an_unsigned_inventory_row_gives_nothing() {
    let (conn, bia) = desk();
    conn.execute(
        "INSERT INTO inventory_items (id, profile_id, item_kind, item_key, acquired_at)
         VALUES ('x', ?1, 'theme', 'tema_lavanda', '2026-12-23T10:00:00Z')",
        [bia.to_string()],
    )
    .unwrap();
    assert!(purchased_items(&book(&conn, bia).entries).is_empty());
}

#[test]
fn a_locked_wallet_keeps_what_it_can_trust_and_refuses_to_spend() {
    let (mut conn, bia) = desk();
    record(&mut conn, bia, LedgerEntryType::AdminGrant, 300, at(20, 9)).unwrap();
    buy(&mut conn, bia, "tabua_anil").unwrap();
    record(
        &mut conn,
        bia,
        LedgerEntryType::PomodoroFocus,
        5,
        at(23, 13),
    )
    .unwrap();
    conn.execute("UPDATE wallet_ledger SET amount = 5000 WHERE seq = 3", [])
        .unwrap();

    let seen = book(&conn, bia);
    assert_eq!(
        (seen.locked, seen.balance, seen.entries.len()),
        (true, 220, 2)
    );
    assert!(purchased_items(&seen.entries).contains("tabua_anil"));
    assert!(is_locked(&buy(&mut conn, bia, "tema_barro")));
    assert!(is_locked(&SqliteWalletRepository::check_in(
        &mut conn,
        SECRET,
        &bia,
        at(24, 9)
    )));
    let kept: i64 = conn
        .query_row("SELECT COUNT(*) FROM wallet_ledger", [], |row| row.get(0))
        .unwrap();
    assert_eq!(kept, 3, "nada é apagado");
}

#[test]
fn the_book_names_the_blocks_of_focus() {
    let (mut conn, bia) = desk();
    let mut session = block(at(22, 9), 50);
    session.title = Some("Cálculo".to_string());
    let id = session.id.to_string();
    SqliteFocusRepository::record_session(&mut conn, SECRET, &bia, session, None).unwrap();
    assert_eq!(
        book(&conn, bia).blocks.get(&id),
        Some(&(50, Some("Cálculo".to_string())))
    );
}
