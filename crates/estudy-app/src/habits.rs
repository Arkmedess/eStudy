//! Módulo de Hábitos.

use chrono::{DateTime, NaiveDate, Utc};
use estudy_storage::{SqliteHabitsRepository, StorageError};
use rusqlite::Connection;
use serde::Serialize;

use crate::Saved;
use crate::error::{AppError, id};

/// Situação de um hábito na semana corrente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HabitStatus {
    /// Identificador.
    pub id: String,
    /// Nome do hábito.
    pub title: String,
    /// Marcado hoje.
    pub done_today: bool,
    /// Dias marcados desde segunda-feira.
    pub done_this_week: u8,
    /// Meta de dias por semana.
    pub weekly_goal: u8,
}

/// Casos de uso de Hábitos.
pub struct HabitsService;

impl HabitsService {
    /// Hábitos com o andamento de hoje e da semana.
    pub fn today(conn: &Connection, today: NaiveDate) -> Result<Vec<HabitStatus>, StorageError> {
        Ok(SqliteHabitsRepository::list_habits(conn)?
            .into_iter()
            .map(|habit| HabitStatus {
                id: habit.id.to_string(),
                done_today: habit.is_done_on(today),
                done_this_week: habit.completions_in_week(today),
                weekly_goal: habit.weekly_goal,
                title: habit.title,
            })
            .collect())
    }

    /// Marca ou desmarca um dia; `created` diz se algo mudou.
    pub fn mark(
        conn: &mut Connection,
        habit_id: &str,
        (day, done): (NaiveDate, bool),
        now: DateTime<Utc>,
    ) -> Result<Saved, AppError> {
        if day > now.date_naive() {
            return Err(AppError::Invalid("dia: ainda não chegou".to_string()));
        }
        let wanted = id(habit_id)?;
        let mut habit = SqliteHabitsRepository::list_habits(conn)?
            .into_iter()
            .find(|habit| habit.id == wanted)
            .ok_or_else(|| AppError::NotFound("hábito não encontrado".to_string()))?;
        let changed = habit.is_done_on(day) != done;
        if changed {
            habit.toggle_on(day);
            SqliteHabitsRepository::save_habit(conn, &habit, now)?;
        }
        Ok(Saved::new(habit.id, &habit.title, changed))
    }
}
