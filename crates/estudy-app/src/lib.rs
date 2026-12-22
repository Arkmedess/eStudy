//! Casos de uso do **eStudy** por módulo.
//!
//! A interface e o servidor MCP consultam os dados por estes serviços; nenhum cliente
//! externo escreve no `SQLite` por fora deles. Os serviços devolvem somente o que está
//! gravado, sem dados de exemplo.

mod habits;
mod studies;
mod tasks;

pub use habits::{HabitStatus, HabitsService};
pub use studies::{DueReview, StudiesService, StudiesSummary, SubjectProgress};
pub use tasks::{OpenTask, TasksService};

pub use estudy_storage::{AppPaths, StorageError, open_read_only};
pub use rusqlite::Connection;
