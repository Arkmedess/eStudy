//! Qual página do caderno está aberta: a de um assunto ou a das anotações soltas.

use estudy_domain::{EntityId, same_topic};

use super::state::StudiesState;

/// Onde o caderno está aberto.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NotebookPlace {
    /// Na página de um assunto da matéria escolhida.
    #[default]
    Topic,
    /// Nas anotações que ainda não têm assunto.
    Inbox,
}

impl StudiesState {
    /// Assunto aberto: o clicado; sem clique, o que vence primeiro.
    #[must_use]
    pub fn current_topic(&self) -> Option<String> {
        let entries = self.syllabus_of(self.active_subject()?.id);
        let chosen = self
            .selected_topic
            .as_deref()
            .and_then(|title| entries.iter().find(|e| same_topic(&e.title, title)));
        chosen
            .or_else(|| {
                entries
                    .iter()
                    .filter(|e| e.due.is_some())
                    .min_by_key(|e| e.due)
                    .or_else(|| entries.first())
            })
            .map(|e| e.title.clone())
    }

    /// Indica se a anotação não pertence a nenhum assunto.
    #[must_use]
    pub fn is_loose(&self, note_id: EntityId) -> bool {
        !self.topics.iter().any(|t| t.note_ids.contains(&note_id))
    }

    /// Das anotações existentes, as que cabem na página aberta, na ordem recebida.
    #[must_use]
    pub fn page_notes(&self, existing: &[EntityId]) -> Vec<EntityId> {
        let existing = existing.iter().copied();
        if self.notebook == NotebookPlace::Inbox {
            return existing.filter(|id| self.is_loose(*id)).collect();
        }
        let Some((subject, title)) = self.active_subject().zip(self.current_topic()) else {
            return Vec::new();
        };
        let Some(topic) = self.topic(subject.id, &title) else {
            return Vec::new();
        };
        existing.filter(|id| topic.note_ids.contains(id)).collect()
    }

    /// Abre o caderno onde a anotação está guardada.
    pub(crate) fn show_note(&mut self, note_id: EntityId) {
        let owner = self.topics.iter().find(|t| t.note_ids.contains(&note_id));
        match owner.map(|t| (t.subject_id, t.title.clone())) {
            Some((subject_id, title)) => {
                self.select_subject(subject_id);
                self.selected_topic = Some(title);
            }
            None => self.notebook = NotebookPlace::Inbox,
        }
    }

    /// Guarda a anotação solta num assunto com o nome dela, na matéria escolhida.
    pub(crate) fn file_note(&mut self, subject_id: EntityId, title: &str, note_id: EntityId) {
        self.select_subject(subject_id);
        let part = self.target_part(subject_id);
        let id = self.ensure_topic(subject_id, title, &part);
        if let Some(topic) = self.topics.iter_mut().find(|t| t.id == id) {
            topic.note_ids.push(note_id);
            self.dirty_topic_ids.insert(id);
        }
        self.selected_topic = Some(title.to_string());
    }

    /// Cria o cartão do trecho e o liga ao assunto.
    pub(crate) fn card_from_excerpt(
        &mut self,
        title: &str,
        excerpt: String,
        today: chrono::NaiveDate,
    ) {
        let Some(subject_id) = self.active_subject().map(|s| s.id) else {
            return;
        };
        let card = self.add_card(subject_id, title.to_string(), excerpt, today);
        let id = self.ensure_topic(subject_id, title, "");
        if let Some(topic) = self.topics.iter_mut().find(|t| t.id == id) {
            topic.card_ids.push(card);
            self.dirty_topic_ids.insert(id);
        }
    }
}
