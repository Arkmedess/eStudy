//! Módulo de Estudos.

use chrono::{DateTime, NaiveDate, Utc};
use estudy_domain::{
    EntityId, Flashcard, REDO_PREFIX, RecallRating, ReviewAlgorithm, SpacedReview, StudySubject,
    StudyTopic, current_cycle_subject, same_topic,
};
use estudy_storage::{SqliteStudiesRepository, StorageError, StudiesSnapshot};
use rusqlite::Connection;
use serde::Serialize;

use crate::Saved;
use crate::error::{AppError, body, id, missing, title};

const MAX_CARDS: usize = 100;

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

/// Matéria cadastrada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SubjectSummary {
    /// Identificador.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Está no ciclo de estudos.
    pub in_cycle: bool,
    /// Data da prova, quando houver.
    pub exam_date: Option<NaiveDate>,
    /// Cartões da matéria.
    pub cards: usize,
}

/// Revisão vencida ou que vence hoje.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DueReview {
    /// Identificador da revisão.
    pub id: String,
    /// Tópico a revisar.
    pub topic: String,
    /// Matéria do tópico.
    pub subject: String,
    /// Data de vencimento.
    pub due_date: NaiveDate,
}

/// Situação atual dos estudos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StudiesSummary {
    /// Matéria da vez, quando há ciclo.
    pub current_subject: Option<SubjectProgress>,
    /// Revisões pendentes até hoje.
    pub due_reviews: Vec<DueReview>,
}

/// Casos de uso de Estudos.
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
                id: review.id.to_string(),
                topic: review.topic_title.clone(),
                subject: data
                    .subjects
                    .iter()
                    .find(|subject| subject.id == review.subject_id)
                    .map(|subject| subject.name.clone())
                    .unwrap_or_default(),
                due_date: review.due_date,
            })
            .collect();
        Ok(StudiesSummary {
            current_subject,
            due_reviews,
        })
    }

    /// Matérias cadastradas.
    pub fn subjects(conn: &Connection) -> Result<Vec<SubjectSummary>, StorageError> {
        let data = SqliteStudiesRepository::load_all(conn)?;
        let cards_of = |id| {
            data.flashcards
                .iter()
                .filter(|c| c.subject_id == id)
                .count()
        };
        Ok(data
            .subjects
            .iter()
            .map(|subject| SubjectSummary {
                id: subject.id.to_string(),
                name: subject.name.clone(),
                in_cycle: subject.active_in_cycle,
                exam_date: subject.exam_date,
                cards: cards_of(subject.id),
            })
            .collect())
    }

    /// Cria uma matéria no fim do ciclo; o mesmo nome não entra duas vezes.
    pub fn add_subject(
        conn: &Connection,
        name: &str,
        now: DateTime<Utc>,
    ) -> Result<Saved, AppError> {
        let name = title(name, "matéria")?;
        let subjects = SqliteStudiesRepository::load_all(conn)?.subjects;
        if let Some(known) = subjects.iter().find(|s| same_topic(&s.name, &name)) {
            return Ok(Saved::new(known.id, &known.name, false));
        }
        let subject = StudySubject {
            id: EntityId::new_v7(),
            name,
            color_index: subjects.len() % 7,
            cycle_position: u32::try_from(subjects.len()).unwrap_or(u32::MAX),
            target_minutes: 90,
            completed_minutes: 0,
            active_in_cycle: true,
            exam_date: None,
            book_ids: Vec::new(),
            task_ids: Vec::new(),
        };
        SqliteStudiesRepository::save_subject(conn, &subject, now)?;
        Ok(Saved::new(subject.id, &subject.name, true))
    }

    /// Põe um assunto na fila de revisão; se já está nela, só antecipa a data.
    pub fn add_review(
        conn: &Connection,
        subject: &str,
        topic: &str,
        due_date: NaiveDate,
        now: DateTime<Utc>,
    ) -> Result<Saved, AppError> {
        let topic_title = title(topic, "assunto")?;
        let data = SqliteStudiesRepository::load_all(conn)?;
        let subject_id = find_subject(&data.subjects, subject)?.id;
        let known = data.reviews.into_iter().find(|review| {
            review.subject_id == subject_id && same_topic(&review.topic_title, &topic_title)
        });
        if let Some(mut review) = known {
            if due_date < review.due_date {
                review.due_date = due_date;
                SqliteStudiesRepository::save_review(conn, &review, now)?;
            }
            return Ok(Saved::new(review.id, &review.topic_title, false));
        }
        let review = SpacedReview {
            id: EntityId::new_v7(),
            subject_id,
            topic_title,
            algorithm: ReviewAlgorithm::Fsrs,
            interval_days: 1,
            ease_factor: 2.5,
            stability: 1.0,
            difficulty: 5.0,
            due_date,
            completed_at: None,
        };
        SqliteStudiesRepository::save_review(conn, &review, now)?;
        Ok(Saved::new(review.id, &review.topic_title, true))
    }

    /// Matérias, revisões, cartões, erros, sessões e assuntos, como estão gravados.
    pub fn everything(conn: &Connection) -> Result<StudiesSnapshot, StorageError> {
        SqliteStudiesRepository::load_all(conn)
    }

    /// Reagenda uma revisão pelo quanto a pessoa lembrou e conta isso no assunto.
    ///
    /// Devolve o próximo vencimento.
    pub fn rate_review(
        conn: &Connection,
        review_id: &str,
        rating: RecallRating,
        now: DateTime<Utc>,
    ) -> Result<NaiveDate, AppError> {
        let wanted = id(review_id)?;
        let mut data = SqliteStudiesRepository::load_all(conn)?;
        let review = data
            .reviews
            .iter_mut()
            .find(|review| review.id == wanted)
            .ok_or_else(|| missing("revisão não encontrada"))?;
        review.apply_review(rating, now.date_naive());
        let tx = conn.unchecked_transaction().map_err(StorageError::from)?;
        SqliteStudiesRepository::save_review(&tx, review, now)?;
        if !review.topic_title.starts_with(REDO_PREFIX) {
            let mut topic = topic_of(&data.topics, review);
            topic.count_recall(rating);
            SqliteStudiesRepository::save_topic(&tx, &topic, now)?;
        }
        tx.commit().map_err(StorageError::from)?;
        Ok(review.due_date)
    }

    /// Reagenda um cartão pelo quanto a pessoa lembrou e devolve o próximo vencimento.
    pub fn rate_card(
        conn: &Connection,
        card_id: &str,
        rating: RecallRating,
        now: DateTime<Utc>,
    ) -> Result<NaiveDate, AppError> {
        let wanted = id(card_id)?;
        let mut card = SqliteStudiesRepository::load_all(conn)?
            .flashcards
            .into_iter()
            .find(|card| card.id == wanted)
            .ok_or_else(|| missing("cartão não encontrado"))?;
        card.apply_rating(rating, now.date_naive());
        SqliteStudiesRepository::save_flashcard(conn, &card, now)?;
        Ok(card.due_date)
    }

    /// Cria cartões para revisar hoje, todos ou nenhum; devolve quantos entraram.
    ///
    /// Frente que a matéria já tem fica de fora.
    pub fn add_cards(
        conn: &Connection,
        subject: &str,
        cards: &[(String, String)],
        now: DateTime<Utc>,
    ) -> Result<usize, AppError> {
        if cards.is_empty() || cards.len() > MAX_CARDS {
            return Err(AppError::Invalid(format!(
                "cartões: mande de 1 a {MAX_CARDS} por vez"
            )));
        }
        let data = SqliteStudiesRepository::load_all(conn)?;
        let subject_id = find_subject(&data.subjects, subject)?.id;
        let mut fronts: Vec<String> = data
            .flashcards
            .into_iter()
            .filter(|card| card.subject_id == subject_id)
            .map(|card| card.front_md)
            .collect();
        let known = fronts.len();
        let tx = conn.unchecked_transaction().map_err(StorageError::from)?;
        for (front, back) in cards {
            let (front, back) = (body(front, "frente")?, body(back, "verso")?);
            if front.is_empty() || back.is_empty() {
                return Err(AppError::Invalid(
                    "cartões: frente e verso são obrigatórios".to_string(),
                ));
            }
            if fronts.iter().any(|other| same_topic(other, &front)) {
                continue;
            }
            fronts.push(front.clone());
            let card = Flashcard {
                id: EntityId::new_v7(),
                subject_id,
                front_md: front,
                back_md: back,
                due_date: now.date_naive(),
                interval_days: 1,
                ease_factor: 2.5,
                reps: 0,
                lapses: 0,
                last_rating: None,
            };
            SqliteStudiesRepository::save_flashcard(&tx, &card, now)?;
        }
        tx.commit().map_err(StorageError::from)?;
        Ok(fronts.len() - known)
    }
}

/// Assunto da revisão no sumário, ou um novo no fim dele.
fn topic_of(topics: &[StudyTopic], review: &SpacedReview) -> StudyTopic {
    let siblings = || topics.iter().filter(|t| t.subject_id == review.subject_id);
    siblings()
        .find(|topic| same_topic(&topic.title, &review.topic_title))
        .cloned()
        .unwrap_or_else(|| {
            let last = siblings().map(|topic| topic.position + 1).max();
            StudyTopic::new(
                review.subject_id,
                &review.topic_title,
                "",
                last.unwrap_or(0),
            )
        })
}

/// Matéria pelo identificador.
pub(crate) fn subject(conn: &Connection, subject_id: &str) -> Result<StudySubject, AppError> {
    let wanted = id(subject_id)?;
    SqliteStudiesRepository::load_all(conn)?
        .subjects
        .into_iter()
        .find(|subject| subject.id == wanted)
        .ok_or_else(|| missing("matéria não encontrada"))
}

fn find_subject<'a>(
    subjects: &'a [StudySubject],
    name: &str,
) -> Result<&'a StudySubject, AppError> {
    subjects
        .iter()
        .find(|subject| same_topic(&subject.name, name))
        .ok_or_else(|| {
            let names: Vec<&str> = subjects.iter().map(|s| s.name.as_str()).collect();
            AppError::NotFound(format!(
                "matéria “{name}” não encontrada; existem: {}",
                names.join(", ")
            ))
        })
}
