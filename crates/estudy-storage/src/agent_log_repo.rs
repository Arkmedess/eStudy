//! O que os agentes de IA pediram para gravar (`mcp_audit_log`).

use chrono::{DateTime, SecondsFormat, Utc};
use estudy_domain::EntityId;
use rusqlite::{Connection, params};

use crate::error::StorageError;

/// Preferência que libera a escrita dos agentes: `on` ou `off`.
pub const AGENT_WRITES: &str = "agent.writes";

/// Registros guardados; os mais antigos saem.
const KEPT: u32 = 500;

/// Como o pedido terminou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentOutcome {
    /// Gravado.
    Done,
    /// Recusado: a pessoa não liberou a escrita.
    Denied,
    /// Pedido inválido ou falha ao gravar.
    Failed,
}

impl AgentOutcome {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Done => "ok",
            Self::Denied => "denied",
            Self::Failed => "error",
        }
    }

    fn parse(raw: &str) -> Self {
        match raw {
            "ok" => Self::Done,
            "denied" => Self::Denied,
            _ => Self::Failed,
        }
    }
}

/// Um pedido de escrita feito por um agente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentAction {
    /// Ferramenta chamada.
    pub tool: String,
    /// Argumentos recebidos, em JSON.
    pub args_json: String,
    /// Como terminou.
    pub outcome: AgentOutcome,
    /// Motivo, quando não gravou.
    pub problem: Option<String>,
    /// Quando.
    pub at: DateTime<Utc>,
}

/// Histórico dos pedidos de escrita.
pub struct SqliteAgentLogRepository;

impl SqliteAgentLogRepository {
    /// Anota um pedido e descarta os que passam do limite.
    pub fn record(conn: &Connection, action: &AgentAction) -> Result<(), StorageError> {
        let mode = match action.outcome {
            AgentOutcome::Denied => "read_only",
            _ => "read_write",
        };
        conn.execute(
            "INSERT INTO mcp_audit_log (id, tool_name, mode, args_json, outcome, error_message, executed_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                EntityId::new_v7().to_string(),
                action.tool,
                mode,
                action.args_json,
                action.outcome.as_str(),
                action.problem,
                action.at.to_rfc3339_opts(SecondsFormat::Millis, true),
            ],
        )?;
        conn.execute(
            "DELETE FROM mcp_audit_log WHERE id NOT IN
             (SELECT id FROM mcp_audit_log ORDER BY executed_at DESC, id DESC LIMIT ?1)",
            [KEPT],
        )?;
        Ok(())
    }

    /// Últimos pedidos, do mais novo para o mais antigo.
    pub fn recent(conn: &Connection, limit: u32) -> Result<Vec<AgentAction>, StorageError> {
        let mut stmt = conn.prepare(
            "SELECT tool_name, args_json, outcome, error_message, executed_at
             FROM mcp_audit_log ORDER BY executed_at DESC, id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit], |row| {
            let at: String = row.get(4)?;
            Ok(AgentAction {
                tool: row.get(0)?,
                args_json: row.get(1)?,
                outcome: AgentOutcome::parse(&row.get::<_, String>(2)?),
                problem: row.get(3)?,
                at: at.parse().unwrap_or_default(),
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}
