//! Repositório transacional para sessões de foco (`study_sessions`), captura rápida e moedas.

use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use estudy_domain::{
    DomainEvent, EntityId, EventBusPort, FocusDetails, FocusModality, FocusSessionDraft,
    GardenBlock, LedgerEntryType, Species, WalletEntryDraft, species_before_garden,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::error::StorageError;
use crate::wallet_repo::{Recorded, SqliteWalletRepository};

/// Resumo persistido de uma sessão de foco concluída.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredFocusSession {
    /// Identificador único da sessão.
    pub id: EntityId,
    /// Modalidade da sessão (`focus`, `theory`, `questions`, `review`, `reading`).
    pub modality: FocusModality,
    /// Duração efetivamente focada em minutos.
    pub duration_minutes: u32,
    /// Total de questões respondidas.
    pub questions_total: u32,
    /// Total de acertos.
    pub questions_right: u32,
    /// Data calendário (`YYYY-MM-DD`).
    pub session_date: NaiveDate,
    /// Horário de término em UTC.
    pub ended_at: DateTime<Utc>,
}

/// Resultado da gravação atômica de uma sessão de foco concluída.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedFocusOutcome {
    /// Identificador da sessão gravada.
    pub session_id: EntityId,
    /// Identificador da nota criada caso o usuário tenha capturado um resumo rápido.
    pub note_id: Option<EntityId>,
    /// Moedas creditadas após verificação de duração mínima (`15 min`) e teto diário.
    pub awarded_coins: i64,
}

/// Bloco registrado, com o nome do que foi focado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoggedFocus {
    /// Tarefa ou matéria do bloco; `None` em bloco livre.
    pub title: Option<String>,
    /// Início do bloco.
    pub started_at: DateTime<Utc>,
    /// Duração em minutos.
    pub minutes: u32,
    /// Parou antes do fim.
    pub interrupted: bool,
}

/// Persistência de sessões Pomodoro/Foco em transação única `SQLite`.
pub struct SqliteFocusRepository;

impl SqliteFocusRepository {
    /// Grava sessão, nota rápida (`FTS5`) e crédito HMAC na carteira em uma única transação.
    pub fn record_session(
        conn: &mut Connection,
        app_secret: &[u8],
        profile_id: &EntityId,
        draft: FocusSessionDraft,
        event_bus: Option<&dyn EventBusPort>,
    ) -> Result<RecordedFocusOutcome, StorageError> {
        Self::record_session_with(conn, app_secret, profile_id, draft, event_bus, |_| Ok(()))
    }

    /// Como [`Self::record_session`], com `also` na mesma transação quando o bloco é novo:
    /// ou os dois ficam gravados, ou nenhum.
    pub fn record_session_with(
        conn: &mut Connection,
        app_secret: &[u8],
        profile_id: &EntityId,
        draft: FocusSessionDraft,
        event_bus: Option<&dyn EventBusPort>,
        also: impl FnOnce(&Connection) -> Result<(), StorageError>,
    ) -> Result<RecordedFocusOutcome, StorageError> {
        let validated = draft.validate()?;
        let session = validated.draft;
        let session_id = session.id;
        let session_id_str = session_id.to_string();
        let session_date_str = session.ended_at.date_naive().format("%Y-%m-%d").to_string();
        let started_str = session
            .started_at
            .to_rfc3339_opts(SecondsFormat::Micros, true);
        let ended_str = session
            .ended_at
            .to_rfc3339_opts(SecondsFormat::Micros, true);

        let tx = conn.transaction()?;

        if let Some(existing) = find_existing_outcome(&tx, &session_id, &session_id_str)? {
            tx.commit()?;
            return Ok(existing);
        }

        tx.execute(
            "INSERT INTO study_sessions (
                id, task_id, modality, duration_minutes, questions_total, questions_right,
                session_date, started_at, ended_at, created_at, subject_id, extra_json
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10,
                (SELECT id FROM study_subjects WHERE id = ?11),
                json_object('title', ?12, 'interrupted', ?13))",
            params![
                session_id_str,
                session.task_id.as_ref().map(ToString::to_string),
                session.modality.as_str(),
                i64::from(session.duration_minutes),
                i64::from(session.questions_total),
                i64::from(session.questions_right),
                session_date_str,
                started_str,
                ended_str,
                ended_str,
                session.subject_id.as_ref().map(ToString::to_string),
                session.title,
                session.interrupted,
            ],
        )?;
        plant(&tx, profile_id, &session, &session_date_str, &ended_str)?;

        let note_id = insert_quick_capture_note(
            &tx,
            session.note_capture.as_deref(),
            &session_id_str,
            &session_date_str,
            &ended_str,
        )?;

        let (awarded_coins, wallet_seq) = credit_focus_coins_in_tx(
            &tx,
            app_secret,
            profile_id,
            &session_id_str,
            validated.awarded_coins,
            session.ended_at,
        )?;
        also(&tx)?;

        tx.commit()?;

        tracing::info!(
            target: "estudy.storage",
            duration_minutes = session.duration_minutes,
            awarded_coins,
            has_note = note_id.is_some(),
            "sessão de foco registrada no SQLite"
        );

        publish_focus_events(
            event_bus,
            profile_id,
            &session_id,
            session.duration_minutes,
            awarded_coins,
            wallet_seq,
        );

        Ok(RecordedFocusOutcome {
            session_id,
            note_id,
            awarded_coins,
        })
    }

    /// Acrescenta a um bloco já gravado o que a pessoa contou sobre ele.
    pub fn save_details(
        conn: &mut Connection,
        details: &FocusDetails,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let id = details.session_id.to_string();
        let now_iso = now.to_rfc3339_opts(SecondsFormat::Micros, true);
        let tx = conn.transaction()?;
        let changed = tx.execute(
            "UPDATE study_sessions
             SET modality = ?2, questions_total = ?3, questions_right = ?4
             WHERE id = ?1",
            params![
                id,
                details.modality.as_str(),
                i64::from(details.questions_total),
                i64::from(details.questions_right.min(details.questions_total)),
            ],
        )?;
        if changed > 0 {
            let day = now.date_naive().to_string();
            insert_quick_capture_note(&tx, details.note.as_deref(), &id, &day, &now_iso)?;
        }
        Ok(tx.commit()?)
    }

    /// Todos os blocos de foco, em ordem de início, como o Jardim os vê.
    ///
    /// O registro manual de estudo mora na mesma tabela, mas grava o início sem fração de segundo:
    /// é o que o separa dos blocos cronometrados.
    pub fn garden_blocks(conn: &Connection) -> Result<Vec<GardenBlock>, StorageError> {
        let mut stmt = conn.prepare(
            "SELECT s.id,
                    COALESCE(t.title, json_extract(s.extra_json, '$.title'), sub.name),
                    COALESCE(sub.name, (SELECT p.title FROM project_tasks link
                        JOIN projects p ON p.id = link.project_id
                        WHERE link.task_id = t.id ORDER BY link.sort_order LIMIT 1)),
                    s.started_at, s.duration_minutes,
                    COALESCE(json_extract(s.extra_json, '$.interrupted'), 0),
                    s.modality, s.questions_total, s.questions_right,
                    n.body_md, g.plant_skin_key, s.task_id, s.subject_id
             FROM study_sessions s
             LEFT JOIN tasks t ON t.id = s.task_id
             LEFT JOIN study_subjects sub ON sub.id = s.subject_id
             LEFT JOIN notes n ON n.slug = 'focus-' || s.id AND n.deleted_at IS NULL
             LEFT JOIN garden_plantings g ON g.id = s.id
             WHERE s.deleted_at IS NULL AND s.started_at LIKE '%.%'
             ORDER BY s.started_at",
        )?;
        let mut rows = stmt.query([])?;
        let mut blocks = Vec::new();
        while let Some(row) = rows.next()? {
            let id = EntityId::parse(&row.get::<_, String>(0)?)?;
            let modality = parse_modality(&row.get::<_, String>(6)?);
            let species: Option<String> = row.get(10)?;
            blocks.push(GardenBlock {
                id,
                title: row.get(1)?,
                area: row.get(2)?,
                task_id: parse_id(row.get(11)?)?,
                subject_id: parse_id(row.get(12)?)?,
                started_at: parse_start(&row.get::<_, String>(3)?)?,
                minutes: row.get(4)?,
                interrupted: row.get(5)?,
                reading: modality == FocusModality::Reading,
                questions: (row.get(7)?, row.get(8)?),
                note: row.get(9)?,
                species: species
                    .and_then(|key| Species::from_key(&key))
                    .unwrap_or_else(|| species_before_garden(id)),
            });
        }
        Ok(blocks)
    }

    /// Soma os minutos focados registrados na data informada.
    pub fn today_focus_minutes(conn: &Connection, date: NaiveDate) -> Result<u32, StorageError> {
        let date_str = date.format("%Y-%m-%d").to_string();
        let sum: i64 = conn.query_row(
            "SELECT COALESCE(SUM(duration_minutes), 0)
             FROM study_sessions
             WHERE session_date = ?1 AND deleted_at IS NULL",
            [date_str],
            |row| row.get(0),
        )?;
        Ok(u32::try_from(sum.max(0)).unwrap_or(u32::MAX))
    }

    /// Blocos a partir de `from`, em ordem de início.
    pub fn list_since(
        conn: &Connection,
        from: NaiveDate,
    ) -> Result<Vec<LoggedFocus>, StorageError> {
        let mut stmt = conn.prepare(
            "SELECT COALESCE(t.title, json_extract(s.extra_json, '$.title'), sub.name),
                    s.started_at, s.duration_minutes,
                    COALESCE(json_extract(s.extra_json, '$.interrupted'), 0)
             FROM study_sessions s
             LEFT JOIN tasks t ON t.id = s.task_id
             LEFT JOIN study_subjects sub ON sub.id = s.subject_id
             WHERE s.session_date >= ?1 AND s.deleted_at IS NULL
             ORDER BY s.started_at",
        )?;
        let rows = stmt.query_map([from.to_string()], |row| {
            Ok((
                row.get(0)?,
                row.get::<_, String>(1)?,
                row.get(2)?,
                row.get(3)?,
            ))
        })?;
        let mut blocks = Vec::new();
        for row in rows {
            let (title, raw, minutes, interrupted) = row?;
            blocks.push(LoggedFocus {
                title,
                started_at: parse_start(&raw)?,
                minutes,
                interrupted,
            });
        }
        Ok(blocks)
    }

    /// Lista as sessões de foco mais recentes ordenadas por término decrescente.
    pub fn list_recent(
        conn: &Connection,
        limit: usize,
    ) -> Result<Vec<StoredFocusSession>, StorageError> {
        let clamped_limit = i64::try_from(limit.clamp(1, 100)).unwrap_or(20);
        let mut stmt = conn.prepare(
            "SELECT id, modality, duration_minutes, questions_total, questions_right, session_date, ended_at
             FROM study_sessions
             WHERE deleted_at IS NULL
             ORDER BY ended_at DESC, id DESC
             LIMIT ?1",
        )?;

        let rows = stmt.query_map([clamped_limit], |row| {
            let raw_id: String = row.get(0)?;
            let raw_mod: String = row.get(1)?;
            let duration: i64 = row.get(2)?;
            let q_total: i64 = row.get(3)?;
            let q_right: i64 = row.get(4)?;
            let raw_date: String = row.get(5)?;
            let raw_ended: String = row.get(6)?;
            Ok((
                raw_id, raw_mod, duration, q_total, q_right, raw_date, raw_ended,
            ))
        })?;

        let mut sessions = Vec::new();
        for item in rows {
            let (raw_id, raw_mod, duration, q_total, q_right, raw_date, raw_ended) = item?;
            let id = EntityId::parse(&raw_id)?;
            let modality = parse_modality(&raw_mod);
            let session_date = NaiveDate::parse_from_str(&raw_date, "%Y-%m-%d").map_err(|err| {
                StorageError::IntegrityCheckFailed(format!(
                    "data de sessão inválida '{raw_date}': {err}"
                ))
            })?;
            let ended_at = DateTime::parse_from_rfc3339(&raw_ended)
                .map(|dt| dt.with_timezone(&Utc))
                .map_err(|err| {
                    StorageError::IntegrityCheckFailed(format!(
                        "timestamp de sessão inválido: {err}"
                    ))
                })?;

            sessions.push(StoredFocusSession {
                id,
                modality,
                duration_minutes: u32::try_from(duration.max(0)).unwrap_or(0),
                questions_total: u32::try_from(q_total.max(0)).unwrap_or(0),
                questions_right: u32::try_from(q_right.max(0)).unwrap_or(0),
                session_date,
                ended_at,
            });
        }
        Ok(sessions)
    }
}

fn parse_id(raw: Option<String>) -> Result<Option<EntityId>, StorageError> {
    Ok(raw.map(|id| EntityId::parse(&id)).transpose()?)
}

fn parse_start(raw: &str) -> Result<DateTime<Utc>, StorageError> {
    DateTime::parse_from_rfc3339(raw)
        .map(|start| start.with_timezone(&Utc))
        .map_err(|err| {
            StorageError::IntegrityCheckFailed(format!("início de sessão inválido: {err}"))
        })
}

/// A planta tem o mesmo id do bloco: cada bloco planta uma vez.
fn plant(
    tx: &Transaction<'_>,
    profile_id: &EntityId,
    session: &FocusSessionDraft,
    day: &str,
    now_iso: &str,
) -> Result<(), StorageError> {
    tx.execute(
        "INSERT INTO garden_plantings (
            id, profile_id, session_id, plant_skin_key, planted_date,
            grid_x, grid_y, created_at, updated_at
         ) VALUES (?1, ?2, ?1, ?3, ?4, 0, 0, ?5, ?5)",
        params![
            session.id.to_string(),
            profile_id.to_string(),
            session.species.key(),
            day,
            now_iso,
        ],
    )?;
    Ok(())
}

fn insert_quick_capture_note(
    tx: &Transaction<'_>,
    note_capture: Option<&str>,
    session_id: &str,
    session_date: &str,
    now_iso: &str,
) -> Result<Option<EntityId>, StorageError> {
    let Some(content) = note_capture.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };

    let note_id = EntityId::new_v7();
    let slug = format!("focus-{session_id}");
    let title: String = content
        .lines()
        .next()
        .unwrap_or("Captura de Foco")
        .chars()
        .take(60)
        .collect();

    tx.execute(
        "INSERT INTO notes (id, slug, title, kind, summary, body_md, note_date, created_at, updated_at)
         VALUES (?1, ?2, ?3, 'free', ?4, ?5, ?6, ?7, ?8)",
        params![
            note_id.to_string(),
            slug,
            title,
            content.chars().take(120).collect::<String>(),
            content,
            session_date,
            now_iso,
            now_iso,
        ],
    )?;

    Ok(Some(note_id))
}

fn find_existing_outcome(
    tx: &Transaction<'_>,
    session_id: &EntityId,
    session_id_str: &str,
) -> Result<Option<RecordedFocusOutcome>, StorageError> {
    let already_exists: Option<String> = tx
        .query_row(
            "SELECT id FROM study_sessions WHERE id = ?1",
            [session_id_str],
            |row| row.get(0),
        )
        .optional()?;

    if already_exists.is_none() {
        return Ok(None);
    }

    let existing_coins: Option<i64> = tx
        .query_row(
            "SELECT amount FROM wallet_ledger WHERE idempotency_key = ?1",
            [format!("focus_session:{session_id_str}")],
            |row| row.get(0),
        )
        .optional()?;

    Ok(Some(RecordedFocusOutcome {
        session_id: *session_id,
        note_id: None,
        awarded_coins: existing_coins.unwrap_or(0),
    }))
}

/// Credita o bloco e devolve as moedas que entraram de fato.
///
/// Carteira que não confere não recebe moedas, mas o bloco continua: estudo nunca se perde por ela.
fn credit_focus_coins_in_tx(
    tx: &Transaction<'_>,
    app_secret: &[u8],
    profile_id: &EntityId,
    session_id_str: &str,
    base_award: i64,
    ended_at: DateTime<Utc>,
) -> Result<(i64, Option<(i64, i64)>), StorageError> {
    if base_award <= 0 {
        return Ok((0, None));
    }

    let entry_draft = WalletEntryDraft {
        id: EntityId::new_v7(),
        entry_type: LedgerEntryType::PomodoroFocus,
        amount: base_award,
        reference_id: session_id_str.to_string(),
        idempotency_key: format!("focus_session:{session_id_str}"),
        created_at: ended_at,
    };
    match SqliteWalletRepository::record_entry_in_tx(tx, app_secret, profile_id, entry_draft) {
        Ok(Recorded::New(signed)) => Ok((signed.amount, Some((signed.seq, signed.amount)))),
        Ok(Recorded::Repeated(signed)) => Ok((signed.amount, None)),
        Ok(Recorded::CapReached) => Ok((0, None)),
        Err(StorageError::Domain(err)) => {
            tracing::warn!(target: "estudy.storage", error = %err, "bloco gravado sem moedas");
            Ok((0, None))
        }
        Err(err) => Err(err),
    }
}

fn publish_focus_events(
    event_bus: Option<&dyn EventBusPort>,
    profile_id: &EntityId,
    session_id: &EntityId,
    duration_minutes: u32,
    awarded_coins: i64,
    wallet_seq: Option<(i64, i64)>,
) {
    let Some(bus) = event_bus else {
        return;
    };
    if let Some((seq, delta)) = wallet_seq {
        bus.publish(DomainEvent::WalletEntryRecorded {
            profile_id: *profile_id,
            seq,
            delta,
        });
    }
    bus.publish(DomainEvent::FocusSessionLogged {
        session_id: *session_id,
        duration_minutes,
        awarded_coins,
    });
}

fn parse_modality(raw: &str) -> FocusModality {
    match raw.trim() {
        "theory" => FocusModality::Theory,
        "questions" => FocusModality::Questions,
        "review" => FocusModality::Review,
        "reading" => FocusModality::Reading,
        _ => FocusModality::Focus,
    }
}
