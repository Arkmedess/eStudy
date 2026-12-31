//! Módulo de Tarefas.

use chrono::{DateTime, NaiveDate, Utc};
use estudy_domain::{EntityId, Task, TaskPriority, TaskStatus, same_topic};
use estudy_storage::{SqliteProjectRepository, StorageError};
use rusqlite::Connection;

use crate::Saved;
use crate::error::{AppError, body, id, missing, title};

/// Tarefa a criar.
#[derive(Debug, Clone)]
pub struct NewTask {
    /// Título.
    pub title: String,
    /// Anotações em Markdown.
    pub notes_md: String,
    /// Prioridade.
    pub priority: TaskPriority,
    /// Dia em que será feita.
    pub day: Option<NaiveDate>,
}

/// O que mudar em uma tarefa; campo ausente fica como está.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskChange {
    /// Novo título.
    pub title: Option<String>,
    /// Nova coluna do quadro.
    pub status: Option<TaskStatus>,
    /// Nova prioridade.
    pub priority: Option<TaskPriority>,
    /// Novo dia; `Some(None)` tira a data.
    pub day: Option<Option<NaiveDate>>,
}

/// Casos de uso de Tarefas.
pub struct TasksService;

impl TasksService {
    /// Todas as tarefas, inclusive as concluídas.
    pub fn list(conn: &Connection) -> Result<Vec<Task>, StorageError> {
        SqliteProjectRepository::list_tasks(conn)
    }

    /// Só as tarefas ainda não concluídas.
    pub fn open(conn: &Connection) -> Result<Vec<Task>, StorageError> {
        let mut tasks = Self::list(conn)?;
        tasks.retain(|task| task.status != TaskStatus::Done);
        Ok(tasks)
    }

    /// Cria uma tarefa; o mesmo título aberto no mesmo dia não entra duas vezes.
    pub fn create(
        conn: &mut Connection,
        new: &NewTask,
        now: DateTime<Utc>,
    ) -> Result<Saved, AppError> {
        let title = title(&new.title, "título")?;
        let description_md = body(&new.notes_md, "anotações")?;
        let stamp = new.day.map(|day| day.to_string());
        let known = SqliteProjectRepository::list_tasks(conn)?
            .into_iter()
            .find(|task| {
                task.status != TaskStatus::Done
                    && same_topic(&task.title, &title)
                    && day_of(task) == stamp.as_deref()
            });
        if let Some(task) = known {
            return Ok(Saved::new(task.id, &task.title, false));
        }
        let task = Task {
            id: EntityId::new_v7(),
            title,
            description_md,
            status: TaskStatus::Todo,
            priority: new.priority,
            eisenhower_quadrant: None,
            pinned_focus: false,
            start_at: stamp.clone(),
            due_at: stamp,
            recurrence: None,
            estimated_pomos: 1,
            completed_pomos: 0,
            project_links: Vec::new(),
            tags: Vec::new(),
            checklist: Vec::new(),
            created_at: now,
            updated_at: now,
        };
        SqliteProjectRepository::save_task(conn, &task, None)?;
        Ok(Saved::new(task.id, &task.title, true))
    }

    /// Muda uma tarefa existente.
    pub fn update(
        conn: &mut Connection,
        task_id: &str,
        change: &TaskChange,
        now: DateTime<Utc>,
    ) -> Result<Saved, AppError> {
        if *change == TaskChange::default() {
            return Err(AppError::Invalid("nada a mudar".to_string()));
        }
        let mut task = find(conn, task_id)?;
        if let Some(raw) = &change.title {
            task.title = title(raw, "título")?;
        }
        task.status = change.status.unwrap_or(task.status);
        task.priority = change.priority.unwrap_or(task.priority);
        if let Some(day) = change.day {
            let stamp = day.map(|day| moved(&task, day));
            task.plan(stamp);
        }
        task.updated_at = now;
        SqliteProjectRepository::save_task(conn, &task, None)?;
        Ok(Saved::new(task.id, &task.title, false))
    }

    /// Apaga uma tarefa.
    pub fn delete(
        conn: &mut Connection,
        task_id: &str,
        now: DateTime<Utc>,
    ) -> Result<(), AppError> {
        let task = find(conn, task_id)?;
        Ok(SqliteProjectRepository::soft_delete_task(
            conn, &task.id, now,
        )?)
    }
}

pub(crate) fn find(conn: &Connection, task_id: &str) -> Result<Task, AppError> {
    let wanted = id(task_id)?;
    TasksService::list(conn)?
        .into_iter()
        .find(|task| task.id == wanted)
        .ok_or_else(|| missing("tarefa não encontrada"))
}

fn day_of(task: &Task) -> Option<&str> {
    let stamp = task.planned_stamp();
    stamp.map(|stamp| stamp.get(..10).unwrap_or(stamp))
}

/// Troca o dia e mantém o horário que a pessoa escolheu.
fn moved(task: &Task, day: NaiveDate) -> String {
    let hour = task.planned_stamp().and_then(|stamp| stamp.get(10..));
    format!("{day}{}", hour.unwrap_or_default())
}
