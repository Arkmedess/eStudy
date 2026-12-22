//! Módulo de Tarefas.

use estudy_domain::TaskStatus;
use estudy_storage::{SqliteProjectRepository, StorageError};
use rusqlite::Connection;
use serde::Serialize;

/// Tarefa ainda não concluída.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpenTask {
    /// Título da tarefa.
    pub title: String,
    /// Situação no quadro.
    pub status: &'static str,
    /// Prioridade.
    pub priority: &'static str,
    /// Prazo, quando houver.
    pub due_at: Option<String>,
}

/// Consultas do módulo de Tarefas.
pub struct TasksService;

impl TasksService {
    /// Todas as tarefas abertas.
    pub fn open_tasks(conn: &Connection) -> Result<Vec<OpenTask>, StorageError> {
        Ok(SqliteProjectRepository::list_tasks(conn)?
            .into_iter()
            .filter(|task| task.status != TaskStatus::Done)
            .map(|task| OpenTask {
                title: task.title,
                status: task.status.label(),
                priority: task.priority.label(),
                due_at: task.due_at,
            })
            .collect())
    }
}
