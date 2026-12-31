//! Repositório transacional do razão `wallet_ledger` com verificação HMAC-SHA256.

use std::collections::BTreeMap;

use chrono::{DateTime, SecondsFormat, Utc};
use estudy_domain::{
    CheckinStatus, DomainError, DomainEvent, EntityId, EventBusPort, LedgerEntryType,
    SignedWalletEntry, WalletBook, WalletChain, WalletCheckpoint, WalletEntryDraft,
    checkin_credits, checkin_status, coins_left_on, purchase_lines, purchased_items,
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

        insert_signed(tx, profile_id, &signed)?;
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

    /// Compra o item ou o conjunto e devolve as moedas gastas.
    ///
    /// Saldo, posse e lançamentos são conferidos na mesma transação. O que já é da pessoa não é
    /// cobrado: repetir a compra devolve zero.
    pub fn purchase(
        conn: &mut Connection,
        app_secret: &[u8],
        profile_id: &EntityId,
        offer: &str,
        now: DateTime<Utc>,
    ) -> Result<i64, StorageError> {
        let tx = conn.transaction()?;
        let (entries, available) = verified_entries(&tx, app_secret, profile_id)?;
        let lines = purchase_lines(offer, &purchased_items(&entries))?;
        let required = lines.iter().map(|line| line.coins).sum();
        if required > available {
            return Err(DomainError::InsufficientBalance {
                available,
                required,
            }
            .into());
        }
        for line in lines {
            let draft = WalletEntryDraft {
                id: EntityId::new_v7(),
                entry_type: LedgerEntryType::ShopPurchase,
                amount: -line.coins,
                reference_id: line.key.to_string(),
                idempotency_key: line.idempotency_key(profile_id),
                created_at: now,
            };
            Self::record_entry_in_tx(&tx, app_secret, profile_id, draft)?;
        }
        tx.commit()?;
        Ok(required)
    }

    /// A carteira para mostrar. Cadeia que não confere volta travada, com o trecho que confere.
    pub fn book(
        conn: &Connection,
        app_secret: &[u8],
        profile_id: &EntityId,
    ) -> Result<WalletBook, StorageError> {
        let (entries, balance, locked) = match verified_entries(conn, app_secret, profile_id) {
            Ok((entries, balance)) => (entries, balance, false),
            Err(StorageError::Domain(err)) => {
                tracing::warn!(target: "estudy.storage", error = %err, "carteira travada");
                let entries = trusted_entries(conn, app_secret, profile_id)?;
                let balance = entries.iter().map(|entry| entry.amount).sum();
                (entries, balance, true)
            }
            Err(err) => return Err(err),
        };
        Ok(WalletBook {
            entries,
            balance,
            locked,
            blocks: block_names(conn, profile_id)?,
        })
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

/// Se a carteira de todos os perfis confere.
pub(crate) fn all_chains_verify(
    conn: &Connection,
    app_secret: &[u8],
) -> Result<bool, StorageError> {
    let profiles: Vec<String> = conn
        .prepare("SELECT DISTINCT profile_id FROM wallet_ledger UNION SELECT profile_id FROM wallet_checkpoints")?
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    for raw in profiles {
        match verified_entries(conn, app_secret, &EntityId::parse(&raw)?) {
            Ok(_) => {}
            Err(StorageError::Domain(_)) => return Ok(false),
            Err(err) => return Err(err),
        }
    }
    Ok(true)
}

/// Refaz a carteira com estes lançamentos, em ordem de data.
///
/// Dois aparelhos sem internet podem gastar as mesmas moedas. O gasto que o saldo ainda não
/// cobre espera a próxima vez em que couber; a carteira nunca passa por saldo negativo.
pub(crate) fn rebuild_in_tx(
    tx: &Transaction<'_>,
    app_secret: &[u8],
    profile_id: &EntityId,
    drafts: Vec<WalletEntryDraft>,
) -> Result<(), StorageError> {
    tx.execute("DELETE FROM wallet_ledger", [])?;
    tx.execute("DELETE FROM wallet_checkpoints", [])?;
    let key = WalletChain::derive_profile_key(app_secret, profile_id)?;
    let mut last: Option<SignedWalletEntry> = None;
    let mut balance = 0_i64;
    let mut waiting = drafts;
    loop {
        let before = waiting.len();
        let mut still = Vec::new();
        for draft in waiting {
            if balance + draft.amount < 0 {
                still.push(draft);
                continue;
            }
            let signed = WalletChain::sign_next_entry(&key, last.as_ref(), balance, draft)?;
            insert_signed(tx, profile_id, &signed)?;
            balance += signed.amount;
            last = Some(signed);
        }
        if still.is_empty() || still.len() == before {
            break;
        }
        waiting = still;
    }
    Ok(())
}

/// Grava o lançamento e avança o ponto de controle.
fn insert_signed(
    tx: &Transaction<'_>,
    profile_id: &EntityId,
    signed: &SignedWalletEntry,
) -> Result<(), StorageError> {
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
    Ok(())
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

/// O começo da cadeia que ainda confere. Linha ilegível conta como cadeia vazia.
fn trusted_entries(
    conn: &Connection,
    app_secret: &[u8],
    profile_id: &EntityId,
) -> Result<Vec<SignedWalletEntry>, StorageError> {
    let mut entries = match load_entries_for_profile(conn, profile_id) {
        Err(StorageError::Domain(_)) => return Ok(Vec::new()),
        loaded => loaded?,
    };
    let key = WalletChain::derive_profile_key(app_secret, profile_id)?;
    entries.truncate(WalletChain::trusted_len(&key, &entries));
    Ok(entries)
}

/// Minutos e nome de cada bloco de foco que rendeu moedas.
fn block_names(
    conn: &Connection,
    profile_id: &EntityId,
) -> Result<BTreeMap<String, (u32, Option<String>)>, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT s.id, s.duration_minutes,
                COALESCE(t.title, json_extract(s.extra_json, '$.title'), sub.name)
         FROM wallet_ledger w
         JOIN study_sessions s ON s.id = w.reference_id
         LEFT JOIN tasks t ON t.id = s.task_id
         LEFT JOIN study_subjects sub ON sub.id = s.subject_id
         WHERE w.profile_id = ?1 AND w.entry_type = 'pomodoro_focus'",
    )?;
    let rows = stmt.query_map([profile_id.to_string()], |row| {
        Ok((row.get(0)?, (row.get(1)?, row.get(2)?)))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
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
