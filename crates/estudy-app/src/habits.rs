//! Módulo de Hábitos.

use std::collections::BTreeSet;

use chrono::{DateTime, Datelike, Days, NaiveDate, Utc};
use estudy_domain::{EntityId, Habit, same_topic};
use estudy_storage::{SqliteHabitsRepository, StorageError};
use rusqlite::Connection;
use serde::Serialize;

use crate::Saved;
use crate::error::{AppError, body, id, missing, title};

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

/// Hábito e os sete dias da semana corrente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HabitWeek {
    /// O hábito, com todos os dias marcados.
    pub habit: Habit,
    /// Dias marcados, de segunda a domingo.
    pub days: [bool; 7],
    /// Posição de hoje em `days`.
    pub today_index: usize,
}

impl HabitWeek {
    /// Se já foi marcado hoje.
    #[must_use]
    pub fn done_today(&self) -> bool {
        self.days.get(self.today_index).copied().unwrap_or(false)
    }
}

/// Hábito a criar.
#[derive(Debug, Clone)]
pub struct NewHabit {
    /// Nome.
    pub title: String,
    /// Quando, onde ou quanto.
    pub detail: String,
    /// Dias por semana, de 1 a 7.
    pub weekly_goal: u8,
    /// Posição na paleta de categorias.
    pub color_index: usize,
}

/// Casos de uso de Hábitos.
pub struct HabitsService;

impl HabitsService {
    /// Hábitos com todos os dias marcados.
    pub fn list(conn: &Connection) -> Result<Vec<Habit>, StorageError> {
        SqliteHabitsRepository::list_habits(conn)
    }

    /// Cria um hábito; o mesmo nome não entra duas vezes.
    pub fn create(
        conn: &mut Connection,
        new: &NewHabit,
        now: DateTime<Utc>,
    ) -> Result<Saved, AppError> {
        let title = title(&new.title, "nome")?;
        let subtitle = body(&new.detail, "detalhe")?;
        if !(1..=7).contains(&new.weekly_goal) {
            return Err(AppError::Invalid("meta: de 1 a 7 dias".to_string()));
        }
        let known = Self::list(conn)?
            .into_iter()
            .find(|habit| same_topic(&habit.title, &title));
        if let Some(habit) = known {
            return Ok(Saved::new(habit.id, &habit.title, false));
        }
        let habit = Habit {
            id: EntityId::new_v7(),
            title,
            subtitle,
            color_index: new.color_index,
            weekly_goal: new.weekly_goal,
            completed_dates: BTreeSet::new(),
        };
        SqliteHabitsRepository::save_habit(conn, &habit, now)?;
        Ok(Saved::new(habit.id, &habit.title, true))
    }

    /// Apaga um hábito.
    pub fn delete(conn: &Connection, habit_id: &str, now: DateTime<Utc>) -> Result<(), AppError> {
        let habit = find(conn, habit_id)?;
        Ok(SqliteHabitsRepository::delete_habit(conn, &habit.id, now)?)
    }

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

    /// Hábitos com os dias marcados de segunda a domingo da semana de `today`.
    pub fn week(conn: &Connection, today: NaiveDate) -> Result<Vec<HabitWeek>, StorageError> {
        let today_index = today.weekday().num_days_from_monday();
        let monday = today - Days::new(u64::from(today_index));
        Ok(Self::list(conn)?
            .into_iter()
            .map(|habit| HabitWeek {
                days: [0, 1, 2, 3, 4, 5, 6].map(|day| habit.is_done_on(monday + Days::new(day))),
                today_index: today_index as usize,
                habit,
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
        let mut habit = find(conn, habit_id)?;
        let changed = habit.is_done_on(day) != done;
        if changed {
            habit.toggle_on(day);
            SqliteHabitsRepository::save_habit(conn, &habit, now)?;
        }
        Ok(Saved::new(habit.id, &habit.title, changed))
    }
}

fn find(conn: &Connection, habit_id: &str) -> Result<Habit, AppError> {
    let wanted = id(habit_id)?;
    HabitsService::list(conn)?
        .into_iter()
        .find(|habit| habit.id == wanted)
        .ok_or_else(|| missing("hábito não encontrado"))
}
