//! Transições do dia: registro em uma linha, fila de revisão e edição de matéria.

use chrono::{Datelike, NaiveDate};
use estudy_domain::{
    EntityId, Flashcard, RecallRating, ReviewAlgorithm, SpacedReview, StudyEntry, StudyModality,
    parse_study_entry,
};

use super::state::{StudiesMessage, StudiesState, StudiesTab};

/// Item da fila de revisão de hoje.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewItem {
    /// Tópico ou erro a refazer.
    Topic(EntityId),
    /// Cartão de memória.
    Card(EntityId),
}

/// Revisão em andamento, um item por vez.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewSession {
    /// Itens que estavam pendentes ao começar.
    pub queue: Vec<ReviewItem>,
    /// Posição do item atual.
    pub index: usize,
    /// Resposta visível.
    pub revealed: bool,
}

/// Título da revisão criada a partir de um erro.
pub(super) fn redo_title(summary: &str) -> String {
    format!("Refazer: {summary}")
}

impl StudiesState {
    /// Tópicos vencidos, do mais atrasado ao de hoje, seguidos dos cartões.
    #[must_use]
    pub fn due_queue(&self, today: NaiveDate) -> Vec<ReviewItem> {
        let mut topics: Vec<&SpacedReview> = self
            .reviews
            .iter()
            .filter(|r| r.due_date <= today)
            .collect();
        topics.sort_by_key(|r| r.due_date);
        let cards = self
            .flashcards
            .iter()
            .filter(|f| f.due_date <= today)
            .map(|f| ReviewItem::Card(f.id));
        topics
            .into_iter()
            .map(|r| ReviewItem::Topic(r.id))
            .chain(cards)
            .collect()
    }

    /// Tópico da revisão, se ainda existir.
    #[must_use]
    pub fn review_by_id(&self, id: EntityId) -> Option<&SpacedReview> {
        self.reviews.iter().find(|r| r.id == id)
    }

    /// Cartão, se ainda existir.
    #[must_use]
    pub fn card_by_id(&self, id: EntityId) -> Option<&Flashcard> {
        self.flashcards.iter().find(|f| f.id == id)
    }

    /// Correção anotada no erro que gerou a revisão.
    #[must_use]
    pub fn redo_correction(&self, review: &SpacedReview) -> Option<&str> {
        self.error_notes
            .iter()
            .find(|e| {
                e.subject_id == review.subject_id
                    && redo_title(&e.question_summary) == review.topic_title
            })
            .map(|e| e.correction_md.as_str())
            .filter(|text| !text.is_empty())
    }

    /// Matéria que receberá o que está na linha rápida: a citada ou a selecionada.
    fn entry_target(&self, entry: &StudyEntry) -> Option<EntityId> {
        entry
            .subject
            .or_else(|| self.active_subject().map(|s| s.id))
    }

    /// Frase que diz, antes do `Enter`, o que a linha rápida vai registrar.
    #[must_use]
    pub fn entry_preview(&self) -> Option<String> {
        if self.quick_entry.trim().is_empty() {
            return None;
        }
        let entry = parse_study_entry(&self.quick_entry, &self.subjects);
        if entry.minutes.is_none() && entry.questions.is_none() && entry.subject.is_none() {
            return Some("Enter guarda em Soltas.".to_string());
        }
        let target = self.entry_target(&entry)?;
        let mut parts = Vec::new();
        if let Some(minutes) = entry.minutes {
            parts.push(format!("{minutes} min"));
        }
        if let Some((right, total)) = entry.questions {
            parts.push(format!("{right} de {total} questões"));
        }
        if let Some(topic) = &entry.topic {
            parts.push(format!("revisar \"{topic}\" amanhã"));
        }
        if parts.is_empty() {
            return Some("Diga o tempo, as questões ou o assunto.".to_string());
        }
        Some(format!(
            "Enter registra em {}: {}",
            self.subject_name(&target),
            parts.join(" · ")
        ))
    }

    fn submit_entry(&mut self, today: NaiveDate) {
        let entry = parse_study_entry(&self.quick_entry, &self.subjects);
        let Some(subject_id) = self.entry_target(&entry) else {
            return;
        };
        if entry.minutes.is_none() && entry.questions.is_none() && entry.topic.is_none() {
            return;
        }
        let (right, total) = entry.questions.unwrap_or((0, 0));
        let modality = if total > 0 {
            StudyModality::Questions
        } else {
            StudyModality::Theory
        };
        let minutes = entry.minutes.unwrap_or(0);
        self.record_minutes_and_session(&subject_id, modality, minutes, total, right, today);
        if (minutes > 0 || total > 0)
            && let Some(topic) = &entry.topic
        {
            self.tag_last_session(subject_id, topic);
        }
        if let (Some(topic), Some(tomorrow)) = (entry.topic, today.succ_opt()) {
            self.schedule_review(subject_id, topic, ReviewAlgorithm::Fsrs, tomorrow);
        }
        self.quick_entry.clear();
    }

    pub(super) fn update_today(&mut self, message: StudiesMessage, today: NaiveDate) {
        match message {
            StudiesMessage::QuickEntryChanged(text) => self.quick_entry = text,
            StudiesMessage::SubmitQuickEntry => self.submit_entry(today),
            StudiesMessage::ToggleDetails => {
                self.details_open = !self.details_open;
                self.active_tab = StudiesTab::CycleAndReviews;
            }
            StudiesMessage::StartReview => {
                let queue = self.due_queue(today);
                self.review = (!queue.is_empty()).then_some(ReviewSession {
                    queue,
                    index: 0,
                    revealed: false,
                });
            }
            StudiesMessage::RevealAnswer => {
                if let Some(session) = &mut self.review {
                    session.revealed = true;
                }
            }
            StudiesMessage::RateCurrent(rating) => self.rate_current(rating, today),
            StudiesMessage::DropCurrent => self.drop_current(),
            StudiesMessage::EndReview => self.review = None,
            _ => {}
        }
    }

    /// Cartão só é avaliado depois de virado; tópico não tem resposta guardada.
    fn rate_current(&mut self, rating: RecallRating, today: NaiveDate) {
        let Some(session) = &self.review else {
            return;
        };
        let Some(item) = session.queue.get(session.index).copied() else {
            return;
        };
        match item {
            ReviewItem::Card(_) if !session.revealed => return,
            ReviewItem::Card(id) => {
                if let Some(card) = self.flashcards.iter_mut().find(|f| f.id == id) {
                    card.apply_rating(rating, today);
                    self.dirty_flashcard_ids.insert(id);
                }
            }
            ReviewItem::Topic(id) => self.rate_review(&id, rating, today),
        }
        self.next_item();
    }

    fn drop_current(&mut self) {
        let current = self
            .review
            .as_ref()
            .and_then(|session| session.queue.get(session.index).copied());
        match current {
            Some(ReviewItem::Topic(id)) => self.remove_review(&id),
            Some(ReviewItem::Card(id)) => self.remove_flashcard(&id),
            None => return,
        }
        self.next_item();
    }

    fn next_item(&mut self) {
        if let Some(session) = &mut self.review {
            session.index += 1;
            session.revealed = false;
            if session.index >= session.queue.len() {
                self.review = None;
            }
        }
    }

    pub(super) fn update_subject(&mut self, message: StudiesMessage, today: NaiveDate) {
        match message {
            StudiesMessage::EditSubject(id) => self.open_editor(id),
            StudiesMessage::SubjectTaskTitleChanged(text) => self.subject_task_draft = text,
            StudiesMessage::CreateSubjectTask => self.subject_task_draft.clear(),
            StudiesMessage::AdjustWeeklyGoal(delta) => {
                let next = self.weekly_goal_hours.saturating_add_signed(delta).min(80);
                self.weekly_goal_dirty |= next != self.weekly_goal_hours;
                self.weekly_goal_hours = next;
            }
            message => self.edit_subject(message, today),
        }
    }

    fn open_editor(&mut self, id: Option<EntityId>) {
        self.editing_subject_id = id;
        self.selected_subject_id = id.or(self.selected_subject_id);
        self.subject_task_draft.clear();
        self.exam_draft = self
            .editing_subject()
            .and_then(|s| s.exam_date)
            .map_or_else(String::new, |date| date.format("%d/%m/%Y").to_string());
    }

    /// Matéria aberta no editor.
    #[must_use]
    pub fn editing_subject(&self) -> Option<&estudy_domain::StudySubject> {
        let id = self.editing_subject_id?;
        self.subjects.iter().find(|s| s.id == id)
    }

    fn edit_subject(&mut self, message: StudiesMessage, today: NaiveDate) {
        let Some(id) = self.editing_subject_id else {
            return;
        };
        let Some(subject) = self.subjects.iter_mut().find(|s| s.id == id) else {
            return;
        };
        match message {
            StudiesMessage::SubjectNameEdited(name) => subject.name = name,
            StudiesMessage::AdjustSubjectTarget(steps) => {
                let delta = i16::from(steps) * 15;
                subject.target_minutes = subject
                    .target_minutes
                    .saturating_add_signed(delta)
                    .clamp(15, 600);
            }
            StudiesMessage::SubjectExamEdited(text) => {
                subject.exam_date = parse_day(&text, today);
                self.exam_draft = text;
            }
            StudiesMessage::ToggleBookLink(book) => toggle(&mut subject.book_ids, book),
            StudiesMessage::ToggleTaskLink(task) => toggle(&mut subject.task_ids, task),
            _ => return,
        }
        self.dirty_subject_ids.insert(id);
    }

    /// Liga uma tarefa criada em outro módulo à matéria.
    pub(crate) fn link_task(&mut self, subject_id: EntityId, task_id: EntityId) {
        if let Some(subject) = self.subjects.iter_mut().find(|s| s.id == subject_id)
            && !subject.task_ids.contains(&task_id)
        {
            subject.task_ids.push(task_id);
            self.dirty_subject_ids.insert(subject_id);
        }
    }

    /// Matéria dona de um livro.
    #[must_use]
    pub(crate) fn subject_of_book(&self, book_id: EntityId) -> Option<EntityId> {
        let owner = self.subjects.iter().find(|s| s.book_ids.contains(&book_id));
        owner.map(|s| s.id)
    }

    /// Matéria dona de uma tarefa.
    #[must_use]
    pub(crate) fn subject_of_task(&self, task_id: EntityId) -> Option<EntityId> {
        let owner = self.subjects.iter().find(|s| s.task_ids.contains(&task_id));
        owner.map(|s| s.id)
    }
}

fn toggle(ids: &mut Vec<EntityId>, id: EntityId) {
    if let Some(index) = ids.iter().position(|other| *other == id) {
        ids.remove(index);
    } else {
        ids.push(id);
    }
}

/// `dd/mm` da última vez que a data caiu; nunca no futuro.
pub(super) fn past_day(text: &str, today: NaiveDate) -> Option<NaiveDate> {
    let (day, month) = text.trim().split_once('/')?;
    let (day, month) = (day.parse().ok()?, month.parse().ok()?);
    NaiveDate::from_ymd_opt(today.year(), month, day)
        .filter(|date| *date <= today)
        .or_else(|| NaiveDate::from_ymd_opt(today.year() - 1, month, day))
}

/// `dd/mm/aaaa`, ou `dd/mm` na próxima vez que a data cair.
fn parse_day(text: &str, today: NaiveDate) -> Option<NaiveDate> {
    let mut parts = text.trim().split('/');
    let day: u32 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    if let Some(year) = parts.next() {
        let year: i32 = year.parse().ok().filter(|year| *year >= 2000)?;
        return NaiveDate::from_ymd_opt(year, month, day);
    }
    NaiveDate::from_ymd_opt(today.year(), month, day)
        .filter(|date| *date >= today)
        .or_else(|| NaiveDate::from_ymd_opt(today.year() + 1, month, day))
}
