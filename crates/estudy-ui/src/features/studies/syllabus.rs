//! Transições do sumário: assunto marcado, ementa colada, anotação e remoção.

use chrono::NaiveDate;
use estudy_domain::{
    EntityId, ReviewAlgorithm, StudyTopic, SyllabusEntry, parse_syllabus, same_topic, syllabus,
};
use iced::widget::text_editor;

use super::notebook::NotebookPlace;
use super::state::{PartChoice, StudiesMessage, StudiesState};
use super::today::{ReviewItem, ReviewSession};

impl StudiesState {
    /// Sumário de uma matéria.
    #[must_use]
    pub fn syllabus_of(&self, subject_id: EntityId) -> Vec<SyllabusEntry> {
        syllabus(subject_id, &self.topics, &self.reviews)
    }

    /// Anotação do assunto, vazia quando não há.
    #[must_use]
    pub fn topic_note(&self, subject_id: EntityId, title: &str) -> &str {
        self.topic(subject_id, title)
            .map_or("", |t| t.note.as_str())
    }

    pub(super) fn select_subject(&mut self, id: EntityId) {
        self.notebook = NotebookPlace::Topic;
        if self.selected_subject_id != Some(id) {
            self.rename = None;
            self.selected_topic = None;
            self.clear_syllabus_drafts();
        }
        self.selected_subject_id = Some(id);
    }

    pub(super) fn clear_syllabus_drafts(&mut self) {
        self.topic_draft.clear();
        self.part_choice = PartChoice::Last;
        self.syllabus_draft = None;
    }

    /// Parte que recebe o próximo assunto digitado.
    pub(super) fn target_part(&self, subject_id: EntityId) -> String {
        match &self.part_choice {
            PartChoice::Existing(name) | PartChoice::Naming(name) => name.clone(),
            PartChoice::Last => {
                let mut entries = self.syllabus_of(subject_id);
                entries.pop().map(|e| e.part).unwrap_or_default()
            }
        }
    }

    pub(super) fn update_syllabus(&mut self, message: StudiesMessage, today: NaiveDate) {
        match message {
            StudiesMessage::SelectTopic(subject_id, title) => {
                self.select_subject(subject_id);
                self.selected_topic = Some(title);
                self.rename = None;
                self.card_draft.clear();
                self.topic_search.clear();
            }
            StudiesMessage::ReviewTopic(id) => {
                self.review = Some(ReviewSession {
                    queue: vec![ReviewItem::Topic(id)],
                    index: 0,
                    revealed: false,
                });
            }
            message => self.edit_syllabus(message, today),
        }
    }

    fn edit_syllabus(&mut self, message: StudiesMessage, today: NaiveDate) {
        let Some(subject_id) = self.active_subject().map(|s| s.id) else {
            return;
        };
        match message {
            StudiesMessage::TopicDraftChanged(text) => self.topic_draft = text,
            StudiesMessage::SubmitTopicDraft => self.submit_topic_draft(subject_id),
            StudiesMessage::PickPart(part) => self.part_choice = PartChoice::Existing(part),
            StudiesMessage::NewPart => self.part_choice = PartChoice::Naming(String::new()),
            StudiesMessage::PartDraftChanged(name) => {
                self.part_choice = PartChoice::Naming(name);
            }
            StudiesMessage::OpenSyllabus => {
                self.syllabus_draft = Some(text_editor::Content::new());
            }
            StudiesMessage::SyllabusAction(action) => {
                if let Some(draft) = &mut self.syllabus_draft {
                    draft.perform(action);
                }
            }
            StudiesMessage::CancelSyllabus => self.syllabus_draft = None,
            StudiesMessage::SubmitSyllabus => self.submit_syllabus(subject_id),
            StudiesMessage::TopicNoteChanged(title, note) => {
                let id = self.ensure_topic(subject_id, &title, "");
                if let Some(topic) = self.topics.iter_mut().find(|t| t.id == id) {
                    topic.note = note;
                    self.dirty_topic_ids.insert(id);
                }
            }
            StudiesMessage::MarkTopicSeen(title) => {
                if let Some(tomorrow) = today.succ_opt() {
                    self.selected_topic = Some(title.clone());
                    self.schedule_review(subject_id, title, ReviewAlgorithm::Fsrs, tomorrow);
                }
            }
            StudiesMessage::RemoveTopic(title) => self.remove_topic(subject_id, &title),
            _ => {}
        }
    }

    /// Devolve o assunto gravado, criando-o no fim do sumário se preciso.
    pub(super) fn ensure_topic(
        &mut self,
        subject_id: EntityId,
        title: &str,
        part: &str,
    ) -> EntityId {
        if let Some(topic) = self.topic(subject_id, title) {
            return topic.id;
        }
        // Grava antes os que só existem nas revisões, para a ordem na tela não mudar.
        for entry in self.syllabus_of(subject_id) {
            if entry.topic_id.is_none() {
                self.push_topic(subject_id, &entry.title, "");
            }
        }
        match self.topic(subject_id, title) {
            Some(topic) => topic.id,
            None => self.push_topic(subject_id, title, part),
        }
    }

    fn push_topic(&mut self, subject_id: EntityId, title: &str, part: &str) -> EntityId {
        let position = self
            .topics
            .iter()
            .filter(|t| t.subject_id == subject_id)
            .map(|t| t.position + 1)
            .max()
            .unwrap_or(0);
        let topic = StudyTopic::new(subject_id, title, part, position);
        let id = topic.id;
        self.topics.push(topic);
        self.dirty_topic_ids.insert(id);
        id
    }

    fn submit_syllabus(&mut self, subject_id: EntityId) {
        let Some(draft) = self.syllabus_draft.take() else {
            return;
        };
        for (part, title) in parse_syllabus(&draft.text()) {
            self.add_topic(subject_id, &title, &part);
        }
    }

    fn submit_topic_draft(&mut self, subject_id: EntityId) {
        let title = self.topic_draft.trim().to_string();
        if title.is_empty() {
            return;
        }
        let part = self.target_part(subject_id).trim().to_string();
        self.add_topic(subject_id, &title, &part);
        self.part_choice = PartChoice::Existing(part);
        self.topic_draft.clear();
    }

    /// Grava o assunto na parte; um nome repetido só muda de parte.
    fn add_topic(&mut self, subject_id: EntityId, title: &str, part: &str) {
        let id = self.ensure_topic(subject_id, title, part);
        let moved = self
            .topics
            .iter_mut()
            .find(|t| t.id == id && !part.is_empty() && t.part != part);
        if let Some(topic) = moved {
            topic.part = part.to_string();
            self.dirty_topic_ids.insert(id);
        }
    }

    fn remove_topic(&mut self, subject_id: EntityId, title: &str) {
        if let Some(id) = self.topic(subject_id, title).map(|t| t.id) {
            self.topics.retain(|t| t.id != id);
            self.dirty_topic_ids.remove(&id);
            self.deleted_topic_ids.insert(id);
        }
        let reviews: Vec<EntityId> = self
            .reviews
            .iter()
            .filter(|r| r.subject_id == subject_id && same_topic(&r.topic_title, title))
            .map(|r| r.id)
            .collect();
        for id in reviews {
            self.remove_review(&id);
        }
        self.selected_topic = None;
    }
}
