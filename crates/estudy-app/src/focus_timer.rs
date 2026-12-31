//! Relógio de foco guardado no banco.
//!
//! O Android fecha apps em segundo plano. Por isso o bloco em andamento fica gravado e o tempo sai
//! da hora de início, não de uma contagem na memória.

use chrono::{DateTime, Duration, Utc};
use estudy_domain::{EntityId, FocusModality, FocusSessionDraft, Species};
use estudy_storage::{SqlitePreferencesRepository as Prefs, StorageError};
use rusqlite::Connection;

use crate::error::AppError;
use crate::{FocusService, tasks};

const KEY: &str = "focus.running";
const MAX_MINUTES: u32 = 180;

/// Bloco em andamento, correndo ou em pausa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningBlock {
    /// Duração escolhida, em minutos.
    pub planned_minutes: u32,
    /// Título da tarefa; `None` em bloco livre.
    pub title: Option<String>,
    id: EntityId,
    task_id: Option<EntityId>,
    started_at: DateTime<Utc>,
    paused_at: Option<DateTime<Utc>>,
    paused_seconds: i64,
}

/// Bloco que acabou de ser gravado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FinishedBlock {
    /// Minutos focados.
    pub minutes: u32,
    /// Moedas ganhas.
    pub coins: i64,
}

impl RunningBlock {
    /// Se está em pausa.
    #[must_use]
    pub const fn is_paused(&self) -> bool {
        self.paused_at.is_some()
    }

    /// Segundos que faltam; zero quando o bloco já terminou.
    #[must_use]
    pub fn remaining_seconds(&self, now: DateTime<Utc>) -> u32 {
        u32::try_from(self.planned_seconds() - self.focused_seconds(now)).unwrap_or(0)
    }

    fn planned_seconds(&self) -> i64 {
        i64::from(self.planned_minutes) * 60
    }

    fn focused_seconds(&self, now: DateTime<Utc>) -> i64 {
        let until = self.paused_at.unwrap_or(now);
        let passed = (until - self.started_at).num_seconds() - self.paused_seconds;
        passed.clamp(0, self.planned_seconds())
    }

    fn draft(self, now: DateTime<Utc>) -> FocusSessionDraft {
        let focused = self.focused_seconds(now);
        FocusSessionDraft {
            id: self.id,
            modality: FocusModality::Focus,
            duration_minutes: u32::try_from(focused / 60).unwrap_or(0),
            questions_total: 0,
            questions_right: 0,
            note_capture: None,
            interrupted: focused < self.planned_seconds(),
            task_id: self.task_id,
            subject_id: None,
            started_at: self.started_at,
            // A hora em que terminou, mesmo que o app só tenha sido aberto depois.
            ended_at: self.started_at + Duration::seconds(focused + self.paused_seconds),
            title: self.title,
            species: Species::Daisy,
        }
    }

    fn to_text(&self) -> String {
        let task = self.task_id.map(|id| id.to_string()).unwrap_or_default();
        let paused = self.paused_at.map(|at| at.timestamp().to_string());
        [
            self.id.to_string(),
            self.planned_minutes.to_string(),
            self.started_at.timestamp().to_string(),
            paused.unwrap_or_default(),
            self.paused_seconds.to_string(),
            task,
            self.title.clone().unwrap_or_default(),
        ]
        .join("|")
    }

    /// Texto estragado vale como nenhum bloco: a pessoa pode começar outro.
    fn from_text(text: &str) -> Option<Self> {
        let instant = |raw: &str| DateTime::from_timestamp(raw.parse().ok()?, 0);
        // O título é o último pedaço porque pode ter o separador.
        let mut parts = text.splitn(7, '|');
        Some(Self {
            id: EntityId::parse(parts.next()?).ok()?,
            planned_minutes: parts.next()?.parse().ok()?,
            started_at: instant(parts.next()?)?,
            paused_at: instant(parts.next()?),
            paused_seconds: parts.next()?.parse().ok()?,
            task_id: EntityId::parse(parts.next()?).ok(),
            title: parts.next().filter(|t| !t.is_empty()).map(str::to_string),
        })
    }
}

/// Casos de uso do relógio de foco.
pub struct FocusTimer;

impl FocusTimer {
    /// Bloco em andamento, se houver.
    pub fn running(conn: &Connection) -> Result<Option<RunningBlock>, StorageError> {
        Ok(Prefs::get(conn, KEY)?.and_then(|text| RunningBlock::from_text(&text)))
    }

    /// Começa um bloco, livre ou de uma tarefa.
    pub fn start(
        conn: &Connection,
        minutes: u32,
        task_id: Option<&str>,
        now: DateTime<Utc>,
    ) -> Result<RunningBlock, AppError> {
        if !(1..=MAX_MINUTES).contains(&minutes) {
            return Err(AppError::Invalid(format!(
                "duração: de 1 a {MAX_MINUTES} minutos"
            )));
        }
        if Self::running(conn)?.is_some() {
            return Err(AppError::Invalid(
                "já existe um bloco em andamento".to_string(),
            ));
        }
        let task = task_id.map(|id| tasks::find(conn, id)).transpose()?;
        let block = RunningBlock {
            planned_minutes: minutes,
            id: EntityId::new_v7(),
            task_id: task.as_ref().map(|task| task.id),
            title: task.map(|task| task.title),
            started_at: now,
            paused_at: None,
            paused_seconds: 0,
        };
        keep(conn, &block, now)?;
        Ok(block)
    }

    /// Para de contar; sem bloco, ou já em pausa, não faz nada.
    pub fn pause(conn: &Connection, now: DateTime<Utc>) -> Result<(), StorageError> {
        match Self::running(conn)? {
            Some(mut block) if !block.is_paused() => {
                block.paused_at = Some(now);
                keep(conn, &block, now)
            }
            _ => Ok(()),
        }
    }

    /// Volta a contar de onde parou.
    pub fn resume(conn: &Connection, now: DateTime<Utc>) -> Result<(), StorageError> {
        let Some(mut block) = Self::running(conn)? else {
            return Ok(());
        };
        let Some(paused_at) = block.paused_at.take() else {
            return Ok(());
        };
        block.paused_seconds += (now - paused_at).num_seconds().max(0);
        keep(conn, &block, now)
    }

    /// Encerra e grava o bloco. `None` quando não havia bloco ou não chegou a um minuto.
    pub fn finish(
        conn: &mut Connection,
        profile: &EntityId,
        now: DateTime<Utc>,
    ) -> Result<Option<FinishedBlock>, StorageError> {
        let Some(block) = Self::running(conn)? else {
            return Ok(None);
        };
        let draft = block.draft(now);
        let minutes = draft.duration_minutes;
        // Grava antes de esquecer: se o app cair no meio, repetir o mesmo `id` não conta duas vezes.
        let finished = if minutes == 0 {
            None
        } else {
            let coins = FocusService::record(conn, profile, draft)?.awarded_coins;
            Some(FinishedBlock { minutes, coins })
        };
        Prefs::set(conn, KEY, "", now)?;
        Ok(finished)
    }
}

fn keep(conn: &Connection, block: &RunningBlock, now: DateTime<Utc>) -> Result<(), StorageError> {
    Prefs::set(conn, KEY, &block.to_text(), now)
}
