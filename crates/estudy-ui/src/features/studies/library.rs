//! Transições de cadastro: cartões, erros, filtros e registros apagados.

use chrono::{DateTime, Utc};
use estudy_domain::{EntityId, Flashcard, join_error_cause, split_error_cause};
use iced::widget::text_editor;

use super::state::{StudiesMessage, StudiesState};

impl StudiesState {
    /// Linhas `pergunta ; resposta` completas da lista colada.
    #[must_use]
    pub fn bulk_card_pairs(&self) -> Vec<(String, String)> {
        self.bulk_cards
            .text()
            .lines()
            .filter_map(|line| {
                let (front, back) = line.split_once(';')?;
                let (front, back) = (front.trim(), back.trim());
                (!front.is_empty() && !back.is_empty())
                    .then(|| (front.to_string(), back.to_string()))
            })
            .collect()
    }

    pub(super) fn update_library(&mut self, message: StudiesMessage, now_utc: DateTime<Utc>) {
        match message {
            StudiesMessage::EditCardFront(id, text) => self.edit_card(id, |c| c.front_md = text),
            StudiesMessage::EditCardBack(id, text) => self.edit_card(id, |c| c.back_md = text),
            StudiesMessage::BulkCardsAction(action) => self.bulk_cards.perform(action),
            StudiesMessage::CreateBulkCards => self.create_bulk_cards(now_utc),
            StudiesMessage::SetErrorFilter(filter) => {
                self.error_filter = filter;
                self.selected_subject_id = filter.or(self.selected_subject_id);
                self.selected_error_id = None;
            }
            StudiesMessage::PickNewCause(cause) => {
                self.new_error_cause = (self.new_error_cause != Some(cause)).then_some(cause);
            }
            StudiesMessage::NewErrorCorrectionChanged(text) => self.new_error_correction = text,
            StudiesMessage::PickCause(cause) => self.pick_cause(cause),
            StudiesMessage::CardFromError(id) => self.card_from_error(id, now_utc),
            StudiesMessage::SetStatsRange(range) => self.stats_range = range,
            StudiesMessage::RemoveSession(id) => self.remove_session(id),
            _ => {}
        }
    }

    fn edit_card(&mut self, id: EntityId, change: impl FnOnce(&mut Flashcard)) {
        if let Some(card) = self.flashcards.iter_mut().find(|f| f.id == id) {
            change(card);
            self.selected_flashcard_id = Some(id);
            self.dirty_flashcard_ids.insert(id);
        }
    }

    fn create_bulk_cards(&mut self, now_utc: DateTime<Utc>) {
        let pairs = self.bulk_card_pairs();
        if pairs.is_empty() || self.active_subject().is_none() {
            return;
        }
        for (front, back) in pairs {
            self.new_flashcard_front = front;
            self.new_flashcard_back = back;
            self.create_flashcard(now_utc.date_naive());
        }
        self.bulk_cards = text_editor::Content::new();
    }

    /// Troca a causa mantendo o detalhe; tocar na causa atual a remove.
    fn pick_cause(&mut self, cause: &'static str) {
        let Some(note) = self.shown_error() else {
            return;
        };
        let (current, detail) = split_error_cause(&note.mistake_reason);
        let next = (current != Some(cause)).then_some(cause);
        let (id, reason) = (note.id, join_error_cause(next, detail));
        self.set_reason(id, reason);
    }

    /// Erro aberto no detalhe: o selecionado ou o primeiro do filtro.
    pub(super) fn shown_error(&self) -> Option<&estudy_domain::ErrorNote> {
        let visible =
            |e: &&estudy_domain::ErrorNote| self.error_filter.is_none_or(|id| e.subject_id == id);
        self.error_notes
            .iter()
            .filter(visible)
            .find(|e| self.selected_error_id == Some(e.id))
            .or_else(|| self.error_notes.iter().find(visible))
    }

    pub(super) fn set_reason(&mut self, id: EntityId, reason: String) {
        if let Some(note) = self.error_notes.iter_mut().find(|e| e.id == id) {
            note.mistake_reason = reason;
            self.selected_error_id = Some(id);
            self.dirty_error_ids.insert(id);
        }
    }

    /// Cartão com a questão na frente e a correção atrás.
    fn card_from_error(&mut self, id: EntityId, now_utc: DateTime<Utc>) {
        let Some(note) = self.error_notes.iter().find(|e| e.id == id) else {
            return;
        };
        if note.correction_md.trim().is_empty() {
            return;
        }
        let (subject, front, back) = (
            note.subject_id,
            note.question_summary.clone(),
            note.correction_md.clone(),
        );
        let exists = self
            .flashcards
            .iter()
            .any(|f| f.subject_id == subject && f.front_md == front);
        if exists {
            return;
        }
        self.selected_subject_id = Some(subject);
        self.new_flashcard_front = front;
        self.new_flashcard_back = back;
        self.create_flashcard(now_utc.date_naive());
    }

    /// Apaga um registro e devolve o tempo que ele tinha somado no ciclo.
    fn remove_session(&mut self, id: EntityId) {
        let Some(index) = self.sessions.iter().position(|s| s.id == id) else {
            return;
        };
        let session = self.sessions.remove(index);
        let subject = self
            .subjects
            .iter_mut()
            .find(|s| s.id == session.subject_id);
        if let Some(subject) = subject {
            subject.completed_minutes = subject
                .completed_minutes
                .saturating_sub(session.duration_minutes);
            self.dirty_subject_ids.insert(subject.id);
        }
        let unsaved = self.pending_sessions.len();
        self.pending_sessions.retain(|s| s.id != id);
        if self.pending_sessions.len() == unsaved {
            self.deleted_session_ids.insert(id);
        }
    }
}
