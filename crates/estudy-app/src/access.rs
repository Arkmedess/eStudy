//! O que os agentes podem ver e gravar, e registro do que eles pediram.

use estudy_storage::{
    AGENT_WRITES, AgentAction, MONEY_HIDDEN, SqliteAgentLogRepository, SqlitePreferencesRepository,
    StorageError,
};
use rusqlite::Connection;

/// Porta de entrada das gravações pedidas por agentes.
pub struct AgentAccess;

impl AgentAccess {
    /// A pessoa liberou a escrita em Ajustes; sem escolha gravada, vale não.
    pub fn may_write(conn: &Connection) -> Result<bool, StorageError> {
        let choice = SqlitePreferencesRepository::get(conn, AGENT_WRITES)?;
        Ok(choice.as_deref() == Some("on"))
    }

    /// A pessoa deixou os valores de Finanças à mostra.
    pub fn may_read_money(conn: &Connection) -> Result<bool, StorageError> {
        let hidden = SqlitePreferencesRepository::get(conn, MONEY_HIDDEN)?;
        Ok(hidden.as_deref() != Some("on"))
    }

    /// Anota um pedido, atendido ou não.
    pub fn record(conn: &Connection, action: &AgentAction) -> Result<(), StorageError> {
        SqliteAgentLogRepository::record(conn, action)
    }
}
