//! Moedas: a união dos lançamentos de todos os aparelhos, assinada de novo em cada um.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use estudy_domain::{EntityId, LedgerEntryType, WalletEntryDraft};
use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};

use crate::error::StorageError;
use crate::wallet_repo;

/// Lançamento sem a assinatura, que só vale na carteira de cada aparelho.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coin {
    id: String,
    kind: String,
    amount: i64,
    reference: String,
    key: String,
    /// Como está no banco: RFC 3339 com microssegundos, que se ordena como texto.
    at: String,
}

impl Coin {
    pub(super) fn rename(&mut self, old: &str, new: &str) {
        self.key = self.key.replace(old, new);
        self.reference = self.reference.replace(old, new);
    }

    fn draft(&self) -> Result<WalletEntryDraft, StorageError> {
        Ok(WalletEntryDraft {
            id: EntityId::parse(&self.id)?,
            entry_type: LedgerEntryType::parse(&self.kind)?,
            amount: self.amount,
            reference_id: self.reference.clone(),
            idempotency_key: self.key.clone(),
            created_at: parse_time(&self.at)?,
        })
    }
}

fn parse_time(raw: &str) -> Result<DateTime<Utc>, StorageError> {
    DateTime::parse_from_rfc3339(raw)
        .map(|at| at.with_timezone(&Utc))
        .map_err(|err| StorageError::IntegrityCheckFailed(format!("hora de um lançamento: {err}")))
}

/// Anota os lançamentos deste aparelho que ainda não estão na união.
pub(super) fn note_coins(conn: &Connection) -> Result<usize, StorageError> {
    let mut stmt = conn.prepare(
        "SELECT id, entry_type, amount, reference_id, idempotency_key, created_at
         FROM wallet_ledger w
         WHERE NOT EXISTS (SELECT 1 FROM sync_ledger s WHERE s.idempotency_key = w.idempotency_key)",
    )?;
    let coins: Vec<Coin> = stmt
        .query_map([], |row| {
            Ok(Coin {
                id: row.get(0)?,
                kind: row.get(1)?,
                amount: row.get(2)?,
                reference: row.get(3)?,
                key: row.get(4)?,
                at: row.get(5)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    add(conn, &coins)
}

fn add(conn: &Connection, coins: &[Coin]) -> Result<usize, StorageError> {
    let mut stmt = conn.prepare(
        "INSERT OR IGNORE INTO sync_ledger (idempotency_key, payload_json) VALUES (?1, ?2)",
    )?;
    let mut added = 0;
    for coin in coins {
        added += stmt.execute(params![coin.key, serde_json::json!(coin).to_string()])?;
    }
    Ok(added)
}

pub(super) fn all_coins(conn: &Connection) -> Result<Vec<Coin>, StorageError> {
    let mut stmt = conn.prepare("SELECT payload_json FROM sync_ledger ORDER BY idempotency_key")?;
    let raw: Vec<String> = stmt
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    raw.iter()
        .map(|text| serde_json::from_str(text).map_err(StorageError::from))
        .collect()
}

/// Junta os lançamentos que chegaram e refaz a carteira se algo mudou.
pub(super) fn join(
    tx: &Transaction<'_>,
    app_secret: &[u8],
    coins: &[Coin],
    profile_moved: bool,
) -> Result<usize, StorageError> {
    let added = add(tx, coins)?;
    // Um gasto que esperava saldo não está na carteira, só na união.
    let waiting: bool = tx.query_row(
        "SELECT (SELECT COUNT(*) FROM sync_ledger) > (SELECT COUNT(*) FROM wallet_ledger)",
        [],
        |row| row.get(0),
    )?;
    if !waiting && !profile_moved {
        return Ok(0);
    }
    let profile: String = tx.query_row(
        "SELECT id FROM local_profiles WHERE deleted_at IS NULL ORDER BY created_at ASC LIMIT 1",
        [],
        |row| row.get(0),
    )?;
    let mut drafts = BTreeMap::new();
    for coin in all_coins(tx)? {
        drafts.insert((coin.at.clone(), coin.id.clone()), coin.draft()?);
    }
    let drafts = drafts.into_values().collect();
    wallet_repo::rebuild_in_tx(tx, app_secret, &EntityId::parse(&profile)?, drafts)?;
    Ok(added)
}
