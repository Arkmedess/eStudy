//! Sumário de uma matéria: assuntos, partes e o quanto cada um está na memória.

use chrono::NaiveDate;

use crate::ids::EntityId;
use crate::studies::{RecallRating, SpacedReview, StudySessionRecord};

/// Começo do título das revisões criadas a partir de um erro.
pub const REDO_PREFIX: &str = "Refazer: ";

/// Assunto guardado no sumário de uma matéria.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudyTopic {
    /// Identificador cronológico (`UUIDv7`).
    pub id: EntityId,
    /// Matéria dona do assunto.
    pub subject_id: EntityId,
    /// Nome do assunto.
    pub title: String,
    /// Parte do sumário; vazia quando não há divisão.
    pub part: String,
    /// Anotação curta da pessoa.
    pub note: String,
    /// Ordem dentro da matéria.
    pub position: u32,
    /// Revisões em que a pessoa lembrou.
    pub recalled: u32,
    /// Revisões em que esqueceu.
    pub forgot: u32,
    /// Cartões ligados ao assunto.
    pub card_ids: Vec<EntityId>,
    /// Erros ligados ao assunto.
    pub error_ids: Vec<EntityId>,
    /// Notas do Segundo Cérebro ligadas ao assunto.
    pub note_ids: Vec<EntityId>,
}

impl StudyTopic {
    /// Assunto novo, ainda sem histórico nem ligações.
    #[must_use]
    pub fn new(subject_id: EntityId, title: &str, part: &str, position: u32) -> Self {
        Self {
            id: EntityId::new_v7(),
            subject_id,
            title: title.trim().to_string(),
            part: part.to_string(),
            note: String::new(),
            position,
            recalled: 0,
            forgot: 0,
            card_ids: Vec::new(),
            error_ids: Vec::new(),
            note_ids: Vec::new(),
        }
    }

    /// Conta uma revisão: lembrou ou esqueceu.
    pub const fn count_recall(&mut self, rating: RecallRating) {
        match rating {
            RecallRating::Again => self.forgot += 1,
            RecallRating::Hard | RecallRating::Good | RecallRating::Easy => self.recalled += 1,
        }
    }
}

/// Questões certas e feitas registradas em um assunto.
#[must_use]
pub fn topic_score(topic_id: EntityId, sessions: &[StudySessionRecord]) -> (u32, u32) {
    sessions
        .iter()
        .filter(|s| s.topic_id == Some(topic_id))
        .fold((0, 0), |(right, total), s| {
            (
                right + u32::from(s.questions_right),
                total + u32::from(s.questions_total),
            )
        })
}

/// Uma linha do sumário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyllabusEntry {
    /// Nome do assunto.
    pub title: String,
    /// Parte do sumário; vazia quando não há divisão.
    pub part: String,
    /// Assunto gravado, quando existe.
    pub topic_id: Option<EntityId>,
    /// Revisão que vence primeiro.
    pub review_id: Option<EntityId>,
    /// Memória de `0` (não visto) a `5`.
    pub level: u8,
    /// Próxima revisão.
    pub due: Option<NaiveDate>,
}

/// Memória de `1` a `5` conforme o intervalo que a revisão já alcançou.
#[must_use]
pub const fn memory_level(review: &SpacedReview) -> u8 {
    match review.interval_days {
        0..7 => 1,
        7..14 => 2,
        14..30 => 3,
        30..60 => 4,
        _ => 5,
    }
}

/// Lê uma ementa colada: um assunto por linha; linha terminada em `:` abre uma parte.
#[must_use]
pub fn parse_syllabus(text: &str) -> Vec<(String, String)> {
    let mut part = String::new();
    let mut entries = Vec::new();
    for line in text.lines() {
        let line = line.trim().trim_start_matches(['-', '•', '*']).trim();
        if let Some(name) = line.strip_suffix(':') {
            part = name.trim().to_string();
        } else if !line.is_empty() {
            entries.push((part.clone(), line.to_string()));
        }
    }
    entries
}

/// Indica se dois nomes são o mesmo assunto.
#[must_use]
pub fn same_topic(left: &str, right: &str) -> bool {
    left.trim().to_lowercase() == right.trim().to_lowercase()
}

/// Sumário da matéria: os assuntos gravados e os que só existem nas revisões.
///
/// Os sem parte vêm primeiro; as partes seguem a ordem em que apareceram.
#[must_use]
pub fn syllabus(
    subject_id: EntityId,
    topics: &[StudyTopic],
    reviews: &[SpacedReview],
) -> Vec<SyllabusEntry> {
    let mut stored: Vec<&StudyTopic> = topics
        .iter()
        .filter(|t| t.subject_id == subject_id)
        .collect();
    stored.sort_by_key(|t| t.position);
    let mut entries: Vec<SyllabusEntry> = stored
        .iter()
        .map(|t| SyllabusEntry {
            title: t.title.clone(),
            part: t.part.clone(),
            topic_id: Some(t.id),
            review_id: None,
            level: 0,
            due: None,
        })
        .collect();

    let mut own: Vec<&SpacedReview> = reviews
        .iter()
        .filter(|r| r.subject_id == subject_id && !r.topic_title.starts_with(REDO_PREFIX))
        .collect();
    // Os que só existem nas revisões ficam na ordem em que nasceram, que não muda ao revisar.
    own.sort_by_key(|r| r.id);
    for review in &own {
        if !entries
            .iter()
            .any(|e| same_topic(&e.title, &review.topic_title))
        {
            entries.push(SyllabusEntry {
                title: review.topic_title.trim().to_string(),
                part: String::new(),
                topic_id: None,
                review_id: None,
                level: 0,
                due: None,
            });
        }
    }
    own.sort_by_key(|r| r.due_date);
    for entry in &mut entries {
        let first = own
            .iter()
            .find(|r| same_topic(&entry.title, &r.topic_title));
        if let Some(review) = first {
            attach(entry, review);
        }
    }

    let mut parts: Vec<String> = vec![String::new()];
    for entry in &entries {
        if !parts.contains(&entry.part) {
            parts.push(entry.part.clone());
        }
    }
    entries.sort_by_key(|e| parts.iter().position(|p| *p == e.part));
    entries
}

fn attach(entry: &mut SyllabusEntry, review: &SpacedReview) {
    entry.review_id = Some(review.id);
    entry.level = memory_level(review);
    entry.due = Some(review.due_date);
}
