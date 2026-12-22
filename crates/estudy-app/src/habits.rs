//! Módulo de Hábitos.

use chrono::NaiveDate;
use estudy_storage::{SqliteHabitsRepository, StorageError};
use rusqlite::Connection;
use serde::Serialize;

/// Situação de um hábito na semana corrente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HabitStatus {
    /// Nome do hábito.
    pub title: String,
    /// Marcado hoje.
    pub done_today: bool,
    /// Dias marcados desde segunda-feira.
    pub done_this_week: u8,
    /// Meta de dias por semana.
    pub weekly_goal: u8,
}

/// Consultas do módulo de Hábitos.
pub struct HabitsService;

impl HabitsService {
    /// Hábitos com o andamento de hoje e da semana.
    pub fn today(conn: &Connection, today: NaiveDate) -> Result<Vec<HabitStatus>, StorageError> {
        Ok(SqliteHabitsRepository::list_habits(conn)?
            .into_iter()
            .map(|habit| HabitStatus {
                done_today: habit.is_done_on(today),
                done_this_week: habit.completions_in_week(today),
                weekly_goal: habit.weekly_goal,
                title: habit.title,
            })
            .collect())
    }
}
