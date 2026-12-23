//! Módulo de Tarefas.

use chrono::{DateTime, NaiveDate, Utc};
use estudy_domain::{EntityId, Task, TaskPriority, TaskStatus, same_topic};
use estudy_storage::{SqliteProjectRepository, StorageError};
use rusqlite::Connection;
use serde::Serialize;

use crate::Saved;
use crate::error::{AppError, body, id, title};

/// Tarefa ainda não concluída.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpenTask {
    /// Identificador.
    pub id: String,
    /// Título da tarefa.
    pub title: String,
    /// Situação no quadro.
    pub status: &'static str,
    /// Prioridade.
    pub priority: &'static str,
    /// Dia de fazer, com a hora quando a pessoa a escolheu.
    pub day: Option<String>,
    /// Prazo de entrega, quando houver.
    pub deadline: Option<String>,
}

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
    /// Todas as tarefas abertas.
    pub fn open_tasks(conn: &Connection) -> Result<Vec<OpenTask>, StorageError> {
        Ok(SqliteProjectRepository::list_tasks(conn)?
            .into_iter()
            .filter(|task| task.status != TaskStatus::Done)
            .map(|task| OpenTask {
                id: task.id.to_string(),
                day: task.planned_stamp().map(str::to_string),
                deadline: task.deadline().map(|day| day.to_string()),
                title: task.title,
                status: task.status.label(),
                priority: task.priority.label(),
            })
            .collect())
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
        let wanted = id(task_id)?;
        let mut task = SqliteProjectRepository::list_tasks(conn)?
            .into_iter()
            .find(|task| task.id == wanted)
            .ok_or_else(|| AppError::NotFound("tarefa não encontrada".to_string()))?;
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
