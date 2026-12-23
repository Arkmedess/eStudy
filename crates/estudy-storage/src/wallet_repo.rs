//! Repositório transacional do razão `wallet_ledger` com verificação HMAC-SHA256.

use chrono::{DateTime, SecondsFormat, Utc};
use estudy_domain::{
    CheckinStatus, DomainError, DomainEvent, EntityId, EventBusPort, LedgerEntryType,
    SignedWalletEntry, WalletChain, WalletCheckpoint, WalletEntryDraft, checkin_credits,
    checkin_status, coins_left_on,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::error::StorageError;

/// O que aconteceu com um lançamento pedido.
pub(crate) enum Recorded {
    /// Entrou agora, com o valor já limitado pelo teto do dia.
    New(SignedWalletEntry),
    /// Já estava gravado; nada mudou.
    Repeated(SignedWalletEntry),
    /// O teto do dia não deixou nada a creditar.
    CapReached,
}

/// Persiste e audita lançamentos da carteira no `SQLite` garantindo integridade criptográfica.
pub struct SqliteWalletRepository;

impl SqliteWalletRepository {
    /// Registra um novo lançamento na carteira dentro de uma transação única (idempotente).
    ///
    /// Ganhos recorrentes entram só até o teto do dia: o valor creditado é o do retorno.
    pub fn record_entry(
        conn: &mut Connection,
        app_secret: &[u8],
        profile_id: &EntityId,
        draft: WalletEntryDraft,
        event_bus: Option<&dyn EventBusPort>,
    ) -> Result<SignedWalletEntry, StorageError> {
        let tx = conn.transaction()?;
        let recorded = Self::record_entry_in_tx(&tx, app_secret, profile_id, draft)?;
        tx.commit()?;

        match recorded {
            Recorded::New(signed) => {
                if let Some(bus) = event_bus {
                    bus.publish(DomainEvent::WalletEntryRecorded {
                        profile_id: *profile_id,
                        seq: signed.seq,
                        delta: signed.amount,
                    });
                }
                Ok(signed)
            }
            Recorded::Repeated(signed) => Ok(signed),
            Recorded::CapReached => Err(DomainError::DailyCoinCapReached.into()),
        }
    }

    pub(crate) fn record_entry_in_tx(
        tx: &Transaction<'_>,
        app_secret: &[u8],
        profile_id: &EntityId,
        mut draft: WalletEntryDraft,
    ) -> Result<Recorded, StorageError> {
        if let Some(existing) = find_by_idempotency_key(tx, &draft.idempotency_key)? {
            return Ok(Recorded::Repeated(existing));
        }

        let (entries, current_balance) = verified_entries(tx, app_secret, profile_id)?;
        if draft.amount > 0 {
            if draft.entry_type.counts_toward_daily_cap() {
                let day = draft.created_at.date_naive();
                draft.amount = draft
                    .amount
                    .min(coins_left_on(&entries, day, draft.entry_type));
            }
            if draft.amount == 0 {
                return Ok(Recorded::CapReached);
            }
        }
        let key = WalletChain::derive_profile_key(app_secret, profile_id)?;
        let signed = WalletChain::sign_next_entry(&key, entries.last(), current_balance, draft)?;

        let created_at = signed
            .created_at
            .to_rfc3339_opts(SecondsFormat::Micros, true);
        tx.execute(
            "INSERT INTO wallet_ledger (id, profile_id, seq, prev_hash, entry_type, amount, reference_id, idempotency_key, hmac_sig, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                signed.id.to_string(),
                profile_id.to_string(),
                signed.seq,
                signed.prev_hash,
                signed.entry_type.as_str(),
                signed.amount,
                signed.reference_id,
                signed.idempotency_key,
                signed.hmac_sig,
                created_at,
            ],
        )?;
        tx.execute(
            "INSERT INTO wallet_checkpoints (profile_id, seq, hmac_sig) VALUES (?1, ?2, ?3)
             ON CONFLICT(profile_id) DO UPDATE SET seq = excluded.seq, hmac_sig = excluded.hmac_sig",
            params![profile_id.to_string(), signed.seq, signed.hmac_sig],
        )?;
        Ok(Recorded::New(signed))
    }

    /// Faz o check-in do dia e devolve as moedas que entraram, com os bônus do mês.
    ///
    /// Repetir no mesmo dia devolve zero; relógio atrasado é recusado.
    pub fn check_in(
        conn: &mut Connection,
        app_secret: &[u8],
        profile_id: &EntityId,
        now: DateTime<Utc>,
    ) -> Result<i64, StorageError> {
        let tx = conn.transaction()?;
        let (entries, _) = verified_entries(&tx, app_secret, profile_id)?;
        let today = now.date_naive();
        if let CheckinStatus::ClockBehind(last) = checkin_status(&entries, today) {
            return Err(DomainError::ClockBehind(last).into());
        }
        let mut coins = 0;
        for credit in checkin_credits(&entries, today) {
            let draft = WalletEntryDraft {
                id: EntityId::new_v7(),
                entry_type: LedgerEntryType::DailyCheckin,
                amount: credit.amount,
                idempotency_key: credit.idempotency_key(profile_id),
                reference_id: credit.reference_id,
                created_at: now,
            };
            if let Recorded::New(entry) =
                Self::record_entry_in_tx(&tx, app_secret, profile_id, draft)?
            {
                coins += entry.amount;
            }
        }
        tx.commit()?;
        Ok(coins)
    }

    /// Carrega todas as entradas do perfil em ordem e verifica a cadeia HMAC-SHA256.
    pub fn verify_wallet_balance(
        conn: &Connection,
        app_secret: &[u8],
        profile_id: &EntityId,
    ) -> Result<i64, StorageError> {
        verified_entries(conn, app_secret, profile_id).map(|(_, balance)| balance)
    }
}

/// Lançamentos e saldo, só quando a cadeia inteira confere.
fn verified_entries(
    conn: &Connection,
    app_secret: &[u8],
    profile_id: &EntityId,
) -> Result<(Vec<SignedWalletEntry>, i64), StorageError> {
    let key = WalletChain::derive_profile_key(app_secret, profile_id)?;
    let entries = load_entries_for_profile(conn, profile_id)?;
    let checkpoint = load_checkpoint(conn, profile_id)?;
    let balance = WalletChain::verify_sealed_chain(&key, &entries, checkpoint.as_ref())?;
    Ok((entries, balance))
}

fn find_by_idempotency_key(
    tx: &Transaction<'_>,
    idempotency_key: &str,
) -> Result<Option<SignedWalletEntry>, StorageError> {
    let row = tx
        .query_row(
            "SELECT id, seq, prev_hash, entry_type, amount, reference_id, idempotency_key, created_at, hmac_sig
             FROM wallet_ledger
             WHERE idempotency_key = ?1",
            [idempotency_key],
            map_row,
        )
        .optional()?;

    row.transpose()
}

fn load_checkpoint(
    conn: &Connection,
    profile_id: &EntityId,
) -> Result<Option<WalletCheckpoint>, StorageError> {
    Ok(conn
        .query_row(
            "SELECT seq, hmac_sig FROM wallet_checkpoints WHERE profile_id = ?1",
            [profile_id.to_string()],
            |row| {
                Ok(WalletCheckpoint {
                    seq: row.get(0)?,
                    hmac_sig: row.get(1)?,
                })
            },
        )
        .optional()?)
}

fn load_entries_for_profile(
    conn: &Connection,
    profile_id: &EntityId,
) -> Result<Vec<SignedWalletEntry>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, seq, prev_hash, entry_type, amount, reference_id, idempotency_key, created_at, hmac_sig
         FROM wallet_ledger
         WHERE profile_id = ?1
         ORDER BY seq ASC",
    )?;

    let rows = stmt.query_map([profile_id.to_string()], map_row)?;
    let mut entries = Vec::new();
    for item in rows {
        entries.push(item??);
    }
    Ok(entries)
}

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Result<SignedWalletEntry, StorageError>> {
    let raw_id: String = row.get(0)?;
    let seq: i64 = row.get(1)?;
    let prev_hash: String = row.get(2)?;
    let raw_type: String = row.get(3)?;
    let amount: i64 = row.get(4)?;
    let reference_id: String = row.get(5)?;
    let idempotency_key: String = row.get(6)?;
    let raw_created_at: String = row.get(7)?;
    let hmac_sig: String = row.get(8)?;

    Ok(parse_signed_entry(
        &raw_id,
        seq,
        prev_hash,
        &raw_type,
        amount,
        reference_id,
        idempotency_key,
        &raw_created_at,
        hmac_sig,
    ))
}

#[allow(clippy::too_many_arguments)]
fn parse_signed_entry(
    raw_id: &str,
    seq: i64,
    prev_hash: String,
    raw_type: &str,
    amount: i64,
    reference_id: String,
    idempotency_key: String,
    raw_created_at: &str,
    hmac_sig: String,
) -> Result<SignedWalletEntry, StorageError> {
    let id = EntityId::parse(raw_id)?;
    let entry_type = LedgerEntryType::parse(raw_type)?;
    let created_at = DateTime::parse_from_rfc3339(raw_created_at)
        .map_err(|err| {
            StorageError::Domain(DomainError::WalletChainTampered {
                seq,
                reason: format!("timestamp inválido ({err})"),
            })
        })?
        .with_timezone(&Utc);

    Ok(SignedWalletEntry {
        id,
        seq,
        prev_hash,
        entry_type,
        amount,
        reference_id,
        idempotency_key,
        created_at,
        hmac_sig,
    })
}
