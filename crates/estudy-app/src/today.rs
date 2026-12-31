//! O dia da pessoa em uma leitura só.

use chrono::NaiveDate;
use estudy_domain::{CalendarOccurrence, Task, TaskStatus};
use estudy_storage::StorageError;
use rusqlite::Connection;

use crate::{AgendaService, FocusService, HabitWeek, HabitsService, TasksService};

/// O que a tela Hoje mostra.
#[derive(Debug, Clone)]
pub struct Today {
    /// Compromissos do dia, em ordem de horário.
    pub events: Vec<CalendarOccurrence>,
    /// Tarefas abertas de dias que já passaram.
    pub late: Vec<Task>,
    /// Tarefas de hoje, com as concluídas no fim.
    pub tasks: Vec<Task>,
    /// Hábitos com a semana corrente.
    pub habits: Vec<HabitWeek>,
    /// Minutos focados hoje.
    pub focus_minutes: u32,
}

/// Casos de uso da tela Hoje.
pub struct TodayService;

impl TodayService {
    /// Lê o dia: agenda, tarefas, hábitos e foco.
    pub fn load(conn: &Connection, today: NaiveDate) -> Result<Today, StorageError> {
        let mut events = AgendaService::between(conn, today, today)?;
        // A agenda também devolve as tarefas; aqui elas têm lista própria.
        events.retain(|event| !event.is_task_deadline);

        let (mut late, mut tasks) = (Vec::new(), Vec::new());
        for task in TasksService::list(conn)? {
            if is_for(&task, today) {
                tasks.push(task);
            } else if is_late(&task, today) {
                late.push(task);
            }
        }
        tasks.sort_by_key(|task| task.status == TaskStatus::Done);
        late.sort_by_key(Task::planned_day);

        Ok(Today {
            events,
            late,
            tasks,
            habits: HabitsService::week(conn, today)?,
            focus_minutes: FocusService::minutes_on(conn, today)?,
        })
    }
}

fn is_for(task: &Task, day: NaiveDate) -> bool {
    task.planned_day() == Some(day) || task.deadline() == Some(day)
}

fn is_late(task: &Task, today: NaiveDate) -> bool {
    task.status != TaskStatus::Done && task.planned_day().is_some_and(|day| day < today)
}
