//! Módulo de Estudos.

use chrono::NaiveDate;
use estudy_domain::current_cycle_subject;
use estudy_storage::{SqliteStudiesRepository, StorageError};
use rusqlite::Connection;
use serde::Serialize;

/// Matéria da vez no ciclo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SubjectProgress {
    /// Nome da matéria.
    pub name: String,
    /// Minutos feitos neste giro.
    pub completed_minutes: u16,
    /// Meta de minutos do giro.
    pub target_minutes: u16,
}

/// Revisão vencida ou que vence hoje.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DueReview {
    /// Tópico a revisar.
    pub topic: String,
    /// Matéria do tópico.
    pub subject: String,
    /// Data de vencimento (`AAAA-MM-DD`).
    pub due_date: String,
}

/// Situação atual dos estudos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StudiesSummary {
    /// Matéria da vez, quando há ciclo.
    pub current_subject: Option<SubjectProgress>,
    /// Revisões pendentes até hoje.
    pub due_reviews: Vec<DueReview>,
}

/// Consultas do módulo de Estudos.
pub struct StudiesService;

impl StudiesService {
    /// Matéria da vez e revisões pendentes.
    pub fn summary(conn: &Connection, today: NaiveDate) -> Result<StudiesSummary, StorageError> {
        let data = SqliteStudiesRepository::load_all(conn)?;
        let current_subject =
            current_cycle_subject(&data.subjects).map(|subject| SubjectProgress {
                name: subject.name.clone(),
                completed_minutes: subject.completed_minutes,
                target_minutes: subject.target_minutes,
            });
        let due_reviews = data
            .reviews
            .iter()
            .filter(|review| review.due_date <= today)
            .map(|review| DueReview {
                topic: review.topic_title.clone(),
                subject: data
                    .subjects
                    .iter()
                    .find(|subject| subject.id == review.subject_id)
                    .map(|subject| subject.name.clone())
                    .unwrap_or_default(),
                due_date: review.due_date.to_string(),
            })
            .collect();
        Ok(StudiesSummary {
            current_subject,
            due_reviews,
        })
    }
}
