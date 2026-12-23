//! Testes de integração `SQLite` para `SqliteFocusRepository`.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use chrono::{NaiveDate, TimeZone, Utc};
use estudy_domain::{
    DomainEvent, EntityId, EventBusPort, FocusDetails, FocusModality, FocusSessionDraft,
    GardenBlock, InMemoryEventBus, Species,
};
use estudy_storage::{
    SqliteFocusRepository, SqliteSearchRepository, SqliteWalletRepository, apply_migrations,
    open_in_memory,
};

#[test]
fn should_record_focus_session_quick_note_and_hmac_wallet_credit_in_single_transaction() {
    let mut conn = open_in_memory().expect("abrir sqlite em memória");
    let boot = Utc.with_ymd_and_hms(2026, 11, 23, 8, 0, 0).unwrap();
    apply_migrations(&mut conn, None, boot).expect("aplicar migrações v1");

    let profile_id = EntityId::new_v7();
    conn.execute(
        "INSERT INTO local_profiles (id, display_name, created_at, updated_at)
         VALUES (?1, 'Arthur', '2026-11-23T10:00:00Z', '2026-11-23T10:00:00Z')",
        [profile_id.to_string()],
    )
    .expect("inserir perfil local");

    let secret = b"estudy-test-secret";
    let bus = InMemoryEventBus::new();
    let start = Utc.with_ymd_and_hms(2026, 11, 23, 14, 0, 0).unwrap();
    let end = Utc.with_ymd_and_hms(2026, 11, 23, 14, 25, 0).unwrap();

    let draft = FocusSessionDraft {
        id: EntityId::new_v7(),
        modality: FocusModality::Focus,
        duration_minutes: 25,
        questions_total: 10,
        questions_right: 9,
        note_capture: Some("Resumo de árvores B+ gravado após Pomodoro".to_string()),
        task_id: None,
        subject_id: None,
        started_at: start,
        ended_at: end,
        title: None,
        interrupted: false,
        species: Species::Daisy,
    };

    let outcome = SqliteFocusRepository::record_session(
        &mut conn,
        secret,
        &profile_id,
        draft.clone(),
        Some(&bus as &dyn EventBusPort),
    )
    .expect("registrar sessão de foco");

    assert_eq!(outcome.awarded_coins, 5);
    assert!(outcome.note_id.is_some());

    let balance = SqliteWalletRepository::verify_wallet_balance(&conn, secret, &profile_id)
        .expect("verificar cadeia HMAC da carteira");
    assert_eq!(balance, 5);

    let today_minutes = SqliteFocusRepository::today_focus_minutes(
        &conn,
        NaiveDate::from_ymd_opt(2026, 11, 23).unwrap(),
    )
    .expect("consultar minutos focados hoje");
    assert_eq!(today_minutes, 25);

    let recent = SqliteFocusRepository::list_recent(&conn, 10).expect("listar sessões recentes");
    assert_eq!(recent.len(), 1);
    assert_eq!(recent[0].duration_minutes, 25);

    let fts_hits = SqliteSearchRepository::search_all(&conn, "B+", 10)
        .expect("buscar nota capturada via FTS5");
    assert_ne!(fts_hits, []);

    let events = bus.snapshot();
    assert!(matches!(
        events.as_slice(),
        [
            DomainEvent::WalletEntryRecorded { delta: 5, .. },
            DomainEvent::FocusSessionLogged {
                duration_minutes: 25,
                awarded_coins: 5,
                ..
            }
        ]
    ));

    // Reenvio idempotente com mesmo ID não duplica moedas nem minutos.
    let repeated =
        SqliteFocusRepository::record_session(&mut conn, secret, &profile_id, draft, None)
            .expect("idempotência da sessão");
    assert_eq!(repeated.awarded_coins, 5);
    let total_after = SqliteFocusRepository::today_focus_minutes(
        &conn,
        NaiveDate::from_ymd_opt(2026, 11, 23).unwrap(),
    )
    .unwrap();
    assert_eq!(total_after, 25);
}

#[test]
fn should_skip_wallet_credit_when_session_is_under_15_minutes() {
    let mut conn = open_in_memory().expect("abrir sqlite em memória");
    let boot = Utc.with_ymd_and_hms(2026, 11, 23, 8, 0, 0).unwrap();
    apply_migrations(&mut conn, None, boot).expect("aplicar migrações v1");

    let profile_id = EntityId::new_v7();
    conn.execute(
        "INSERT INTO local_profiles (id, display_name, created_at, updated_at)
         VALUES (?1, 'Arthur', '2026-11-23T10:00:00Z', '2026-11-23T10:00:00Z')",
        [profile_id.to_string()],
    )
    .expect("inserir perfil local");

    let secret = b"estudy-test-secret";
    let start = Utc.with_ymd_and_hms(2026, 11, 23, 15, 0, 0).unwrap();
    let end = Utc.with_ymd_and_hms(2026, 11, 23, 15, 10, 0).unwrap();

    let draft = FocusSessionDraft {
        id: EntityId::new_v7(),
        modality: FocusModality::Reading,
        duration_minutes: 10,
        questions_total: 0,
        questions_right: 0,
        note_capture: None,
        task_id: None,
        subject_id: None,
        started_at: start,
        ended_at: end,
        title: None,
        interrupted: false,
        species: Species::Daisy,
    };

    let outcome =
        SqliteFocusRepository::record_session(&mut conn, secret, &profile_id, draft, None)
            .expect("registrar bloco curto");
    assert_eq!(outcome.awarded_coins, 0);
    assert!(outcome.note_id.is_none());

    let balance =
        SqliteWalletRepository::verify_wallet_balance(&conn, secret, &profile_id).unwrap();
    assert_eq!(balance, 0);
}

#[test]
fn a_block_keeps_its_subject_and_tolerates_a_missing_one() {
    let mut conn = open_in_memory().expect("banco");
    let now = Utc.with_ymd_and_hms(2026, 11, 23, 14, 0, 0).unwrap();
    apply_migrations(&mut conn, None, now).expect("migrações");
    let profile_id = EntityId::new_v7();
    conn.execute(
        "INSERT INTO local_profiles (id, display_name, created_at, updated_at)
         VALUES (?1, 'Ana', '2026-11-23T10:00:00Z', '2026-11-23T10:00:00Z')",
        [profile_id.to_string()],
    )
    .expect("perfil");
    let subject_id = EntityId::new_v7();
    conn.execute(
        "INSERT INTO study_subjects (id, name, cycle_position, target_minutes, created_at, updated_at)
         VALUES (?1, 'Cálculo', 0, 60, '2026-11-23T10:00:00Z', '2026-11-23T10:00:00Z')",
        [subject_id.to_string()],
    )
    .expect("matéria");

    for (subject, expected) in [
        (subject_id, Some(subject_id.to_string())),
        (EntityId::new_v7(), None),
    ] {
        let draft = FocusSessionDraft {
            id: EntityId::new_v7(),
            modality: FocusModality::Theory,
            duration_minutes: 25,
            questions_total: 0,
            questions_right: 0,
            note_capture: None,
            task_id: None,
            subject_id: Some(subject),
            started_at: now,
            ended_at: now + chrono::Duration::minutes(25),
            title: None,
            interrupted: false,
            species: Species::Daisy,
        };
        let id = draft.id;
        SqliteFocusRepository::record_session(&mut conn, b"segredo", &profile_id, draft, None)
            .expect("sessão gravada");
        let stored: Option<String> = conn
            .query_row(
                "SELECT subject_id FROM study_sessions WHERE id = ?1",
                [id.to_string()],
                |row| row.get(0),
            )
            .expect("linha");
        assert_eq!(stored, expected);
    }

    let logged = SqliteFocusRepository::list_since(&conn, now.date_naive()).expect("blocos");
    let mut titles: Vec<_> = logged.iter().map(|b| b.title.as_deref()).collect();
    titles.sort_unstable();
    assert_eq!(titles, [None, Some("Cálculo")]);
    assert_eq!((logged[0].started_at, logged[0].minutes), (now, 25));
    let tomorrow = now.date_naive() + chrono::Days::new(1);
    let later = SqliteFocusRepository::list_since(&conn, tomorrow).expect("blocos");
    assert_eq!(later, []);
}

#[test]
fn an_interrupted_block_keeps_its_minutes_without_coins_and_takes_details_later() {
    let mut conn = open_in_memory().expect("abrir sqlite em memória");
    let start = Utc.with_ymd_and_hms(2026, 11, 23, 14, 0, 0).unwrap();
    apply_migrations(&mut conn, None, start).expect("migrações");
    let profile_id = EntityId::new_v7();
    conn.execute(
        "INSERT INTO local_profiles (id, display_name, created_at, updated_at)
         VALUES (?1, 'Ana', '2026-11-23T10:00:00Z', '2026-11-23T10:00:00Z')",
        [profile_id.to_string()],
    )
    .expect("perfil");
    let id = EntityId::new_v7();
    let draft = FocusSessionDraft {
        id,
        modality: FocusModality::Focus,
        duration_minutes: 20,
        questions_total: 0,
        questions_right: 0,
        note_capture: None,
        task_id: None,
        subject_id: None,
        started_at: start,
        ended_at: start + chrono::Duration::minutes(31),
        title: Some("Leitura · Dom Casmurro".to_string()),
        interrupted: true,
        species: Species::Tulip,
    };
    let outcome =
        SqliteFocusRepository::record_session(&mut conn, b"segredo", &profile_id, draft, None)
            .expect("sessão gravada");
    assert_eq!(outcome.awarded_coins, 0);

    let details = FocusDetails {
        session_id: id,
        modality: FocusModality::Reading,
        questions_total: 4,
        questions_right: 3,
        note: Some("Capítulo dos olhos".to_string()),
    };
    SqliteFocusRepository::save_details(&mut conn, &details, start).expect("detalhes");

    let blocks = SqliteFocusRepository::garden_blocks(&conn).expect("jardim");
    let expected = GardenBlock {
        id,
        title: Some("Leitura · Dom Casmurro".to_string()),
        area: None,
        task_id: None,
        subject_id: None,
        started_at: start,
        minutes: 20,
        interrupted: true,
        reading: true,
        questions: (4, 3),
        note: Some("Capítulo dos olhos".to_string()),
        species: Species::Tulip,
    };
    assert_eq!(blocks, [expected]);
    let logged = SqliteFocusRepository::list_since(&conn, start.date_naive()).expect("blocos");
    assert!(logged[0].interrupted);
}
