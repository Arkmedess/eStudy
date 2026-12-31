//! Matérias, cartões e revisões.

use chrono::NaiveDate;
use estudy_app::{AchievementsService, GardenService, StudiesService};
use estudy_domain::{EntityId, RecallRating, StudySubject};

use super::{Core, Failure, wall};

/// Quanto a pessoa lembrou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recall {
    /// Não lembrou.
    Again,
    /// Com esforço.
    Hard,
    /// Bem.
    Good,
    /// Sem esforço.
    Easy,
}

impl From<Recall> for RecallRating {
    fn from(recall: Recall) -> Self {
        match recall {
            Recall::Again => Self::Again,
            Recall::Hard => Self::Hard,
            Recall::Good => Self::Good,
            Recall::Easy => Self::Easy,
        }
    }
}

/// Matéria.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubjectItem {
    /// Identificador.
    pub id: String,
    /// Nome.
    pub name: String,
    /// Posição na paleta de categorias.
    pub color_index: u32,
    /// Minutos feitos nesta volta do ciclo.
    pub done_minutes: u32,
    /// Meta de minutos da volta.
    pub target_minutes: u32,
    /// Dias até a prova.
    pub exam_in_days: Option<i32>,
    /// Cartões no total.
    pub cards: u32,
}

/// Cartão ou assunto para lembrar hoje.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecallItem {
    /// Identificador.
    pub id: String,
    /// Nome da matéria.
    pub subject: String,
    /// Posição da matéria na paleta.
    pub color_index: u32,
    /// Pergunta, ou o nome do assunto.
    pub front: String,
    /// Resposta; vazia em um assunto.
    pub back: String,
    /// Dias até voltar em cada resposta, na ordem de [`Recall`].
    pub next_days: Vec<u32>,
}

/// O que a tela Estudos mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudiesView {
    /// Matérias, com a da vez na frente.
    pub subjects: Vec<SubjectItem>,
    /// Cartões de hoje.
    pub cards: Vec<RecallItem>,
    /// Assuntos para rever hoje.
    pub reviews: Vec<RecallItem>,
    /// Minutos em foco de cada dia da semana, de segunda a domingo.
    pub week: Vec<u32>,
    /// Posição de hoje em `week`.
    pub today_index: u32,
}

impl Core {
    /// Matérias, cartões e revisões de hoje.
    pub fn studies(&self, now: i64) -> Result<StudiesView, Failure> {
        let day = wall(now)?.date_naive();
        let conn = &self.lock().0;
        let data = StudiesService::everything(conn)?;
        let named = |id: EntityId| {
            let subject = data.subjects.iter().find(|subject| subject.id == id);
            subject.map_or_else(
                || (String::new(), 0),
                |subject| (subject.name.clone(), color(subject)),
            )
        };
        let cards = data
            .flashcards
            .iter()
            .filter(|card| card.due_date <= day)
            .map(|card| {
                let (subject, color_index) = named(card.subject_id);
                RecallItem {
                    id: card.id.to_string(),
                    subject,
                    color_index,
                    front: card.front_md.clone(),
                    back: card.back_md.clone(),
                    next_days: next(day, |rating| {
                        let mut card = card.clone();
                        card.apply_rating(rating, day);
                        card.due_date
                    }),
                }
            });
        let reviews = data
            .reviews
            .iter()
            .filter(|review| review.due_date <= day)
            .map(|review| {
                let (subject, color_index) = named(review.subject_id);
                RecallItem {
                    id: review.id.to_string(),
                    subject,
                    color_index,
                    front: review.topic_title.clone(),
                    back: String::new(),
                    next_days: next(day, |rating| {
                        let mut review = review.clone();
                        review.apply_review(rating, day);
                        review.due_date
                    }),
                }
            });
        let mut subjects: Vec<&StudySubject> = data.subjects.iter().collect();
        subjects.sort_by_key(|subject| {
            let done = subject.completed_minutes >= subject.target_minutes.max(1);
            (!subject.active_in_cycle, done, subject.cycle_position)
        });
        let (week, today_index) = super::garden::week(&GardenService::blocks(conn)?, day);
        Ok(StudiesView {
            cards: cards.collect(),
            reviews: reviews.collect(),
            subjects: subjects
                .into_iter()
                .map(|subject| SubjectItem {
                    id: subject.id.to_string(),
                    name: subject.name.clone(),
                    color_index: color(subject),
                    done_minutes: subject.completed_minutes.into(),
                    target_minutes: subject.target_minutes.into(),
                    exam_in_days: subject
                        .exam_date
                        .and_then(|exam| i32::try_from((exam - day).num_days()).ok()),
                    cards: data
                        .flashcards
                        .iter()
                        .filter(|card| card.subject_id == subject.id)
                        .map(|_| 1)
                        .sum(),
                })
                .collect(),
            week,
            today_index,
        })
    }

    /// Cria uma matéria.
    pub fn add_subject(&self, name: String, now: i64) -> Result<(), Failure> {
        StudiesService::add_subject(&self.lock().0, &name, wall(now)?)?;
        Ok(())
    }

    /// Cria um cartão na matéria com este nome.
    pub fn add_card(
        &self,
        subject: String,
        front: String,
        back: String,
        now: i64,
    ) -> Result<(), Failure> {
        StudiesService::add_cards(&self.lock().0, &subject, &[(front, back)], wall(now)?)?;
        Ok(())
    }

    /// Reagenda um cartão.
    pub fn rate_card(&self, id: String, recall: Recall, now: i64) -> Result<(), Failure> {
        let now = wall(now)?;
        let conn = &self.lock().0;
        StudiesService::rate_card(conn, &id, recall.into(), now)?;
        Ok(AchievementsService::note_answer(conn, now)?)
    }

    /// Põe um assunto na fila de revisão, para rever daqui a `in_days` dias.
    pub fn add_review(
        &self,
        subject: String,
        topic: String,
        in_days: u32,
        now: i64,
    ) -> Result<(), Failure> {
        let now = wall(now)?;
        let due = now.date_naive() + chrono::Days::new(in_days.into());
        StudiesService::add_review(&self.lock().0, &subject, &topic, due, now)?;
        Ok(())
    }

    /// Reagenda um assunto.
    pub fn rate_review(&self, id: String, recall: Recall, now: i64) -> Result<(), Failure> {
        let now = wall(now)?;
        let conn = &self.lock().0;
        StudiesService::rate_review(conn, &id, recall.into(), now)?;
        Ok(AchievementsService::note_answer(conn, now)?)
    }
}

fn color(subject: &StudySubject) -> u32 {
    u32::try_from(subject.color_index).unwrap_or(0)
}

fn next(today: NaiveDate, due: impl Fn(RecallRating) -> NaiveDate) -> Vec<u32> {
    RecallRating::ALL
        .into_iter()
        .map(|rating| u32::try_from((due(rating) - today).num_days()).unwrap_or(0))
        .collect()
}
