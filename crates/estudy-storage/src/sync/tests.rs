use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use rusqlite::Connection;

use super::tables::{LOCAL_TABLES, TABLES};
use super::{Here, Merged, Snapshot, SyncStore};
use crate::{SqliteWalletRepository, StorageError, apply_migrations, open_in_memory};
use estudy_domain::{EntityId, LedgerEntryType, WalletEntryDraft};

const SECRET: &[u8] = b"teste";

struct Device {
    conn: Connection,
    name: &'static str,
}

impl Device {
    fn new(name: &'static str, profile: &str) -> Self {
        let mut conn = open_in_memory().unwrap();
        apply_migrations(&mut conn, None, at(0)).unwrap();
        conn.execute(
            "INSERT INTO local_profiles (id, display_name, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)",
            [profile, name, "2026-01-01T00:00:00Z"],
        )
        .unwrap();
        Self { conn, name }
    }

    fn here(&self, now: i64) -> Here<'static> {
        Here {
            device: self.name,
            now: at(now).timestamp_millis(),
        }
    }

    fn send(&mut self, now: i64) -> Snapshot {
        let here = self.here(now);
        let snapshot = SyncStore::snapshot(&mut self.conn, here).unwrap();
        serde_json::from_str(&serde_json::to_string(&snapshot).unwrap()).unwrap()
    }

    fn note(&mut self, now: i64) {
        let here = self.here(now);
        SyncStore::note(&mut self.conn, here).unwrap();
    }

    fn receive(&mut self, now: i64, from: Snapshot) -> Merged {
        let here = self.here(now);
        SyncStore::merge(&mut self.conn, SECRET, here, from).unwrap()
    }

    fn run(&self, sql: &str) {
        self.conn.execute_batch(sql).unwrap();
    }

    fn text(&self, sql: &str) -> String {
        self.conn
            .query_row(sql, [], |row| row.get::<_, Option<String>>(0))
            .unwrap()
            .unwrap_or_default()
    }

    fn count(&self, table: &str) -> i64 {
        self.conn
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap()
    }

    fn task(&self, id: &str, title: &str) {
        self.run(&format!(
            "INSERT INTO tasks (id, title, created_at, updated_at)
             VALUES ('{id}', '{title}', '2026-01-02T00:00:00Z', '2026-01-02T00:00:00Z')"
        ));
    }

    fn earn(&mut self, coins: i64, key: &str, now: i64) -> Result<(), StorageError> {
        let draft = WalletEntryDraft {
            id: EntityId::new_v7(),
            entry_type: if coins > 0 {
                LedgerEntryType::AdminGrant
            } else {
                LedgerEntryType::ShopPurchase
            },
            amount: coins,
            reference_id: key.to_string(),
            idempotency_key: key.to_string(),
            created_at: at(now),
        };
        let profile = self.profile();
        SqliteWalletRepository::record_entry(&mut self.conn, SECRET, &profile, draft, None)?;
        Ok(())
    }

    fn profile(&self) -> EntityId {
        EntityId::parse(&self.text("SELECT id FROM local_profiles")).unwrap()
    }

    fn balance(&self) -> i64 {
        SqliteWalletRepository::verify_wallet_balance(&self.conn, SECRET, &self.profile()).unwrap()
    }
}

/// Segundos depois de 1º de fevereiro de 2026.
fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_769_904_000 + seconds, 0).unwrap()
}

const PC: &str = "01900000-0000-7000-8000-000000000001";
const PHONE: &str = "01900000-0000-7000-8000-000000000002";
const T1: &str = "01900000-0000-7000-8000-0000000000a1";
const T2: &str = "01900000-0000-7000-8000-0000000000a2";

fn pair() -> (Device, Device) {
    (Device::new("pc", PC), Device::new("phone", PHONE))
}

/// Uma troca de cada lado.
fn swap(a: &mut Device, b: &mut Device, now: i64) {
    let from_a = a.send(now);
    b.receive(now, from_a);
    let from_b = b.send(now);
    a.receive(now, from_b);
}

#[test]
fn every_table_is_either_shared_or_kept_here() {
    let (pc, _) = pair();
    let found: BTreeSet<String> = pc
        .conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'notes_fts%' AND name NOT LIKE 'sqlite_%'")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let known: BTreeSet<String> = TABLES
        .iter()
        .chain(LOCAL_TABLES)
        .map(ToString::to_string)
        .collect();
    assert_eq!(found, known);
}

#[test]
fn both_sides_end_with_the_same_rows() {
    let (mut pc, mut phone) = pair();
    pc.task(T1, "Do computador");
    phone.task(T2, "Do celular");
    swap(&mut pc, &mut phone, 10);
    assert_eq!((pc.count("tasks"), phone.count("tasks")), (2, 2));
    // O perfil criado em cada aparelho vira um só.
    assert_eq!(pc.profile(), phone.profile());
    assert_eq!(phone.count("local_profiles"), 1);
    // Repetir a troca não muda nada.
    let again = pc.send(20);
    assert!(!phone.receive(20, again).changed());
}

#[test]
fn the_newest_change_wins_and_deletions_travel() {
    let (mut pc, mut phone) = pair();
    pc.task(T1, "Original");
    pc.run(&format!(
        "INSERT INTO habits (id, title, created_at, updated_at) VALUES ('{T2}', 'Ler', '2026-01-02T00:00:00Z', '2026-01-02T00:00:00Z');
         INSERT INTO habit_logs VALUES ('{T2}', '2026-02-01', '2026-02-01T10:00:00Z');"
    ));
    swap(&mut pc, &mut phone, 10);

    pc.run("UPDATE tasks SET title = 'Do computador'");
    pc.note(20);
    phone.run("UPDATE tasks SET title = 'Do celular'; DELETE FROM habit_logs;");
    phone.note(30);
    swap(&mut pc, &mut phone, 40);

    for device in [&pc, &phone] {
        assert_eq!(device.text("SELECT title FROM tasks"), "Do celular");
        assert_eq!(device.count("habit_logs"), 0);
    }
}

#[test]
fn a_fresh_phone_does_not_rename_the_person() {
    let (mut pc, mut phone) = pair();
    pc.run("UPDATE local_profiles SET display_name = 'Ana', updated_at = '2026-01-20T00:00:00Z'");
    let from_phone = phone.send(10);
    pc.receive(10, from_phone);
    assert_eq!(pc.text("SELECT display_name FROM local_profiles"), "Ana");
}

#[test]
fn same_name_created_apart_becomes_one_item() {
    let (mut pc, mut phone) = pair();
    let subject = |id: &str, card: &str| {
        format!(
            "INSERT INTO study_subjects (id, name, created_at, updated_at) VALUES ('{id}', 'Cálculo', '2026-01-02T00:00:00Z', '2026-01-02T00:00:00Z');
             INSERT INTO flashcards (id, subject_id, front_md, back_md, due_at, created_at, updated_at)
             VALUES ('{card}', '{id}', 'f', 'v', '2026-02-01', '2026-01-02T00:00:00Z', '2026-01-02T00:00:00Z');"
        )
    };
    pc.run(&subject(T2, "01900000-0000-7000-8000-0000000000c1"));
    phone.run(&subject(T1, "01900000-0000-7000-8000-0000000000c2"));
    swap(&mut pc, &mut phone, 10);
    swap(&mut pc, &mut phone, 20);
    for device in [&pc, &phone] {
        assert_eq!(
            device.text("SELECT group_concat(id) FROM study_subjects"),
            T1
        );
        assert_eq!(device.count("flashcards"), 2);
        assert_eq!(device.count("pragma_foreign_key_check"), 0);
    }
}

#[test]
fn coins_of_both_devices_add_up_once() {
    let (mut pc, mut phone) = pair();
    pc.earn(100, "a", 1).unwrap();
    phone.earn(30, "b", 2).unwrap();
    phone.earn(30, "mesmo-dia", 3).unwrap();
    pc.earn(30, "mesmo-dia", 4).unwrap();
    swap(&mut pc, &mut phone, 10);
    swap(&mut pc, &mut phone, 20);
    assert_eq!((pc.balance(), phone.balance()), (160, 160));

    // Os dois gastam as mesmas moedas sem internet: o segundo gasto espera, ninguém trava.
    pc.earn(-150, "item-1", 30).unwrap();
    phone.earn(-150, "item-2", 31).unwrap();
    swap(&mut pc, &mut phone, 40);
    assert_eq!((pc.balance(), phone.balance()), (10, 10));
    pc.earn(200, "c", 50).unwrap();
    swap(&mut pc, &mut phone, 60);
    assert_eq!((pc.balance(), phone.balance()), (60, 60));
}

#[test]
fn an_overwritten_note_keeps_the_old_text() {
    let (mut pc, mut phone) = pair();
    let daily = |id: &str, body: &str, day: u8| {
        format!(
            "INSERT INTO notes (id, slug, title, kind, body_md, note_date, created_at, updated_at)
             VALUES ('{id}', '2026-02-01', 'Dia', 'daily', '{body}', '2026-02-01', '2026-01-0{day}T00:00:00Z', '2026-01-0{day}T00:00:00Z')"
        )
    };
    pc.run(&daily(T1, "do computador", 2));
    phone.run(&daily(T2, "do celular", 3));
    swap(&mut pc, &mut phone, 10);
    assert_eq!(pc.text("SELECT body_md FROM notes"), "do celular");
    assert_eq!(
        pc.text("SELECT body_md FROM note_revisions"),
        "do computador"
    );
    assert_eq!(phone.count("notes"), 1);
}

#[test]
fn notes_with_the_same_address_stay_apart() {
    let (mut pc, mut phone) = pair();
    let note = |id: &str, body: &str| {
        format!(
            "INSERT INTO notes (id, slug, title, body_md, created_at, updated_at)
             VALUES ('{id}', 'ideias', 'Ideias', '{body}', '2026-01-02T00:00:00Z', '2026-01-02T00:00:00Z')"
        )
    };
    pc.run(&note(T1, "um"));
    phone.run(&note(T2, "dois"));
    swap(&mut pc, &mut phone, 10);
    swap(&mut pc, &mut phone, 20);
    let bodies = "SELECT group_concat(slug || body_md) FROM (SELECT * FROM notes ORDER BY id)";
    assert_eq!(pc.text(bodies), "ideiasum,ideias-0000a2dois");
    assert_eq!(pc.text(bodies), phone.text(bodies));
}

#[test]
fn a_child_of_a_deleted_item_does_not_break_the_exchange() {
    let (mut pc, mut phone) = pair();
    pc.task(T1, "Pai");
    swap(&mut pc, &mut phone, 10);
    pc.run("DELETE FROM tasks");
    phone.run(&format!(
        "INSERT INTO task_checklist_items (id, task_id, title, created_at, updated_at)
         VALUES ('{T2}', '{T1}', 'Filho', '2026-02-01T00:00:00Z', '2026-02-01T00:00:00Z')"
    ));
    swap(&mut pc, &mut phone, 20);
    swap(&mut pc, &mut phone, 30);
    for device in [&pc, &phone] {
        assert_eq!(device.count("task_checklist_items"), 0);
        assert_eq!(device.count("pragma_foreign_key_check"), 0);
    }
}

#[test]
fn secrets_and_device_settings_stay_here() {
    let (mut pc, _) = pair();
    pc.run(
        "INSERT INTO user_preferences VALUES ('lock.password', '\"segredo\"', '2026-01-01T00:00:00Z'),
             ('pet', '\"gato\"', '2026-01-01T00:00:00Z')",
    );
    let sent = serde_json::to_string(&pc.send(10)).unwrap();
    assert!(sent.contains("gato") && !sent.contains("segredo"));
}

#[test]
fn a_restored_copy_is_not_undone_by_the_next_exchange() {
    let (mut pc, mut phone) = pair();
    pc.task(T1, "Certo");
    swap(&mut pc, &mut phone, 10);
    phone.run("UPDATE tasks SET title = 'Errado'");
    swap(&mut pc, &mut phone, 20);
    pc.run("UPDATE tasks SET title = 'Certo'");
    SyncStore::favor_local(&pc.conn).unwrap();
    swap(&mut pc, &mut phone, 30);
    assert_eq!(phone.text("SELECT title FROM tasks"), "Certo");
}

#[test]
fn a_copy_from_before_linking_is_not_undone_either() {
    let (mut pc, mut phone) = pair();
    pc.task(T1, "Certo");
    swap(&mut pc, &mut phone, 10);
    phone.run("DELETE FROM tasks");
    swap(&mut pc, &mut phone, 20);
    // A cópia não conhece a sincronização.
    pc.run("DELETE FROM sync_rows");
    pc.task(T1, "Certo");
    SyncStore::favor_local(&pc.conn).unwrap();
    swap(&mut pc, &mut phone, 30);
    assert_eq!((pc.count("tasks"), phone.count("tasks")), (1, 1));
}

#[test]
fn a_new_empty_column_does_not_look_like_an_edit() {
    let (mut pc, _) = pair();
    pc.task(T1, "x");
    pc.note(10);
    pc.run("ALTER TABLE tasks ADD COLUMN novidade TEXT");
    let here = pc.here(20);
    assert_eq!(SyncStore::note(&mut pc.conn, here).unwrap(), 0);
}

#[test]
fn a_plan_that_comes_back_brings_its_parts() {
    let (mut pc, mut phone) = pair();
    pc.run(&format!(
        "INSERT INTO finance_plans VALUES ('{T1}', 'Aluguel', 1000, 'casa', 'conta', '2026-01-01', '2026-01-02T00:00:00Z');
         INSERT INTO finance_plan_parts VALUES ('{T1}', 1, 5, 40), ('{T1}', 2, 20, 60);"
    ));
    swap(&mut pc, &mut phone, 10);
    // Uma parte tirada antes, por vontade da pessoa, não volta.
    pc.run("DELETE FROM finance_plan_parts WHERE seq = 2");
    pc.note(15);
    pc.run("DELETE FROM finance_plans; DELETE FROM finance_plan_parts;");
    pc.note(20);
    phone.run("UPDATE finance_plans SET title = 'Casa'");
    phone.note(30);
    swap(&mut pc, &mut phone, 40);
    swap(&mut pc, &mut phone, 50);
    for device in [&pc, &phone] {
        assert_eq!(device.text("SELECT title FROM finance_plans"), "Casa");
        assert_eq!(device.count("finance_plan_parts"), 1);
    }
}

#[test]
fn a_newer_database_is_refused_without_changes() {
    let (mut pc, mut phone) = pair();
    phone.task(T1, "x");
    let mut future = phone.send(10);
    future.schema = 99;
    let here = pc.here(10);
    let refused = SyncStore::merge(&mut pc.conn, SECRET, here, future);
    assert!(matches!(refused, Err(StorageError::NewerPeer)));
    assert_eq!(pc.count("tasks"), 0);
}
