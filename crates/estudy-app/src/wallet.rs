//! Moedas: saldo, check-in e compras.

use chrono::{DateTime, Utc};
use estudy_domain::{EntityId, WalletBook};
use estudy_storage::{SqliteWalletRepository, StorageError};
use rusqlite::Connection;

/// Chave que assina os lançamentos da carteira neste banco.
pub const LOCAL_WALLET_SECRET: &[u8] = b"estudy-local-wallet-v1";

/// Casos de uso da carteira.
pub struct WalletService;

impl WalletService {
    /// Lançamentos e saldo. Cadeia que não confere volta travada.
    pub fn book(conn: &Connection, profile: &EntityId) -> Result<WalletBook, StorageError> {
        SqliteWalletRepository::book(conn, LOCAL_WALLET_SECRET, profile)
    }

    /// Faz o check-in do dia e devolve as moedas que entraram.
    pub fn check_in(
        conn: &mut Connection,
        profile: &EntityId,
        now: DateTime<Utc>,
    ) -> Result<i64, StorageError> {
        SqliteWalletRepository::check_in(conn, LOCAL_WALLET_SECRET, profile, now)
    }

    /// Compra um item ou conjunto e devolve as moedas gastas; o que já é da pessoa custa zero.
    pub fn buy(
        conn: &mut Connection,
        profile: &EntityId,
        offer: &str,
        now: DateTime<Utc>,
    ) -> Result<i64, StorageError> {
        SqliteWalletRepository::purchase(conn, LOCAL_WALLET_SECRET, profile, offer, now)
    }
}
