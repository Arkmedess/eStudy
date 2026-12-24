//! Casos de uso do **eStudy** por módulo.
//!
//! O servidor MCP consulta e grava por estes serviços; nenhum cliente externo escreve no
//! `SQLite` por fora deles. Os serviços devolvem somente o que está gravado, sem dados de
//! exemplo, e repetir um pedido de criação devolve o item que já existe.

mod access;
mod agenda;
mod connect;
mod error;
mod finance;
mod habits;
mod lock;
mod notes;
mod studies;
mod tasks;

pub use access::AgentAccess;
pub use agenda::{AgendaItem, AgendaService, NewEvent};
pub use connect::{Agent, ConnectError, Link, Places, Server};
pub use error::AppError;
pub use finance::{CategorySpending, Due, FinanceService, MonthSummary};
pub use habits::{HabitStatus, HabitsService};
pub use lock::{MIN_PASSWORD, PasswordLock};
pub use notes::{NewNote, NotesService};
pub use studies::{DueReview, StudiesService, StudiesSummary, SubjectProgress, SubjectSummary};
pub use tasks::{NewTask, OpenTask, TaskChange, TasksService};

pub use estudy_storage::{
    AgentAction, AgentOutcome, AppPaths, StorageError, open_existing, open_read_only,
};
pub use rusqlite::Connection;

use estudy_domain::EntityId;
use serde::Serialize;

/// Item gravado, ou o que já existia com o mesmo conteúdo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Saved {
    /// Identificador do item.
    pub id: String,
    /// Título do item.
    pub title: String,
    /// `false` quando o item já existia.
    pub created: bool,
}

impl Saved {
    fn new(id: EntityId, title: &str, created: bool) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            created,
        }
    }
}
