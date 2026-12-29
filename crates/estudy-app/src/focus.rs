//! Módulo de Foco: blocos concluídos, moedas e o tempo da matéria.

use chrono::{DateTime, NaiveDate, Utc};
use estudy_domain::{EntityId, FocusDetails, FocusSessionDraft, record_cycle_minutes};
use estudy_storage::{
    RecordedFocusOutcome, SqliteFocusRepository, SqliteStudiesRepository, StorageError,
};
use rusqlite::Connection;

use crate::wallet::LOCAL_WALLET_SECRET;

/// Casos de uso do Foco.
pub struct FocusService;

impl FocusService {
    /// Minutos focados em um dia.
    pub fn minutes_on(conn: &Connection, day: NaiveDate) -> Result<u32, StorageError> {
        SqliteFocusRepository::today_focus_minutes(conn, day)
    }

    /// Grava um bloco, credita as moedas e soma o tempo na matéria da vez.
    ///
    /// Repetir o mesmo `id` devolve o que já foi gravado, sem contar de novo.
    pub fn record(
        conn: &mut Connection,
        profile: &EntityId,
        block: FocusSessionDraft,
    ) -> Result<RecordedFocusOutcome, StorageError> {
        let repeated = SqliteFocusRepository::is_recorded(conn, &block.id)?;
        let (subject, minutes, at) = (block.subject_id, block.duration_minutes, block.ended_at);
        let outcome =
            SqliteFocusRepository::record_session(conn, LOCAL_WALLET_SECRET, profile, block, None)?;
        if let Some(subject) = subject
            && !repeated
        {
            credit_subject(conn, &subject, minutes, at)?;
        }
        Ok(outcome)
    }

    /// Acrescenta ao bloco o que a pessoa contou depois.
    pub fn describe(
        conn: &mut Connection,
        details: &FocusDetails,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        SqliteFocusRepository::save_details(conn, details, now)
    }
}

/// Fechar a volta zera as outras matérias do ciclo, por isso grava todas as que mudaram.
fn credit_subject(
    conn: &Connection,
    subject: &EntityId,
    minutes: u32,
    at: DateTime<Utc>,
) -> Result<(), StorageError> {
    let before = SqliteStudiesRepository::load_all(conn)?.subjects;
    let mut after = before.clone();
    record_cycle_minutes(
        &mut after,
        subject,
        u16::try_from(minutes).unwrap_or(u16::MAX),
    );
    let tx = conn.unchecked_transaction()?;
    for (changed, _) in after.iter().zip(&before).filter(|(new, old)| new != old) {
        SqliteStudiesRepository::save_subject(&tx, changed, at)?;
    }
    Ok(tx.commit()?)
}
