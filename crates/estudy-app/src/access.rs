//! Permissão de escrita dos agentes e registro do que eles pediram.

use estudy_storage::{
    AGENT_WRITES, AgentAction, SqliteAgentLogRepository, SqlitePreferencesRepository, StorageError,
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

    /// Anota um pedido, atendido ou não.
    pub fn record(conn: &Connection, action: &AgentAction) -> Result<(), StorageError> {
        SqliteAgentLogRepository::record(conn, action)
    }
}
