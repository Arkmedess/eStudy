//! Busca, nome, ordem, ligações e placar dos assuntos.

use chrono::NaiveDate;
use estudy_domain::{
    EntityId, REDO_PREFIX, RecallRating, StudySubject, StudyTopic, SyllabusEntry, same_topic,
};

use super::notebook::NotebookPlace;
use super::state::StudiesState;

/// Novo nome e parte de um assunto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameDraft {
    /// Nome atual.
    pub from: String,
    /// Nome digitado.
    pub name: String,
    /// Parte digitada.
    pub part: String,
}

/// Ações sobre um assunto do sumário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TopicMessage {
    /// Procura assuntos em todas as matérias.
    Search(String),
    /// Abre a edição de nome e parte.
    OpenRename(String),
    /// Digitação do nome.
    RenameName(String),
    /// Digitação da parte.
    RenamePart(String),
    /// Grava o nome e a parte.
    SubmitRename,
    /// Fecha a edição sem gravar.
    CancelRename,
    /// Sobe (`-1`) ou desce (`1`) dentro da parte.
    Move(String, i8),
    /// Abre ou fecha a escolha de ligações de um assunto.
    ToggleLinks(String),
    /// Liga ou desliga um cartão.
    ToggleCard(String, EntityId),
    /// Liga ou desliga um erro.
    ToggleError(String, EntityId),
    /// Liga ou desliga uma nota.
    ToggleNote(String, EntityId),
    /// Digitação do novo cartão.
    CardDraft(String),
    /// Cria o cartão digitado, já ligado ao assunto.
    CreateCard(String),
    /// Cria uma anotação a mais, ligada ao assunto.
    CreateNote(String),
    /// Abre uma anotação na página dela.
    OpenNote(EntityId),
    /// Abre as anotações sem assunto.
    OpenInbox,
    /// Começa a página em branco de um assunto com o texto dado.
    StartPage(String, String),
    /// Guarda uma anotação solta numa matéria.
    FileNote(EntityId, EntityId),
    /// O trecho selecionado na página vira cartão do assunto.
    CardFromSelection(String),
}

impl StudiesState {
    /// Assunto gravado, se houver.
    #[must_use]
    pub fn topic(&self, subject_id: EntityId, title: &str) -> Option<&StudyTopic> {
        self.topics
            .iter()
            .find(|t| t.subject_id == subject_id && same_topic(&t.title, title))
    }

    /// Assuntos de qualquer matéria que contêm o texto buscado.
    #[must_use]
    pub fn topic_matches(&self) -> Vec<(&StudySubject, SyllabusEntry)> {
        let wanted = self.topic_search.trim().to_lowercase();
        if wanted.is_empty() {
            return Vec::new();
        }
        let mut found = Vec::new();
        for subject in &self.subjects {
            let entries = self.syllabus_of(subject.id).into_iter();
            found.extend(
                entries
                    .filter(|e| e.title.to_lowercase().contains(&wanted))
                    .map(|entry| (subject, entry)),
            );
        }
        found
    }

    pub(super) fn count_recall(&mut self, subject_id: EntityId, title: &str, rating: RecallRating) {
        if title.starts_with(REDO_PREFIX) {
            return;
        }
        let id = self.ensure_topic(subject_id, title, "");
        self.edit_topic(id, |topic| {
            if rating == RecallRating::Again {
                topic.forgot += 1;
            } else {
                topic.recalled += 1;
            }
        });
    }

    /// Diz de qual assunto foi o último registro feito.
    pub(super) fn tag_last_session(&mut self, subject_id: EntityId, title: &str) {
        if title.trim().is_empty() {
            return;
        }
        let topic = self.ensure_topic(subject_id, title, "");
        for session in [self.sessions.last_mut(), self.pending_sessions.last_mut()]
            .into_iter()
            .flatten()
        {
            session.topic_id = Some(topic);
        }
    }

    fn edit_topic(&mut self, id: EntityId, change: impl FnOnce(&mut StudyTopic)) {
        if let Some(topic) = self.topics.iter_mut().find(|t| t.id == id) {
            change(topic);
            self.dirty_topic_ids.insert(id);
        }
    }

    pub(super) fn update_topic(&mut self, message: TopicMessage, today: NaiveDate) {
        match message {
            TopicMessage::Search(text) => self.topic_search = text,
            TopicMessage::ToggleLinks(title) => {
                let open = self.linking.as_deref() != Some(title.as_str());
                self.linking = open.then_some(title);
            }
            TopicMessage::CardDraft(text) => self.card_draft = text,
            TopicMessage::CancelRename => self.rename = None,
            TopicMessage::RenameName(text) => {
                if let Some(draft) = &mut self.rename {
                    draft.name = text;
                }
            }
            TopicMessage::RenamePart(text) => {
                if let Some(draft) = &mut self.rename {
                    draft.part = text;
                }
            }
            // A nota é criada pelo aplicativo, que conhece o Segundo Cérebro.
            TopicMessage::OpenInbox => {
                self.notebook = NotebookPlace::Inbox;
                self.editing_subject_id = None;
            }
            TopicMessage::CreateNote(_)
            | TopicMessage::OpenNote(_)
            | TopicMessage::StartPage(..)
            | TopicMessage::FileNote(..)
            | TopicMessage::CardFromSelection(_) => {}
            message => {
                if let Some(subject_id) = self.active_subject().map(|s| s.id) {
                    self.change_topic(subject_id, message, today);
                }
            }
        }
    }

    fn change_topic(&mut self, subject_id: EntityId, message: TopicMessage, today: NaiveDate) {
        match message {
            TopicMessage::OpenRename(title) => {
                let part = self
                    .syllabus_of(subject_id)
                    .into_iter()
                    .find(|e| same_topic(&e.title, &title))
                    .map_or_else(String::new, |e| e.part);
                self.rename = Some(RenameDraft {
                    name: title.clone(),
                    from: title,
                    part,
                });
            }
            TopicMessage::SubmitRename => self.submit_rename(subject_id),
            TopicMessage::Move(title, step) => self.move_topic(subject_id, &title, step),
            TopicMessage::ToggleCard(title, id) => {
                let topic = self.ensure_topic(subject_id, &title, "");
                self.edit_topic(topic, |t| toggle(&mut t.card_ids, id));
            }
            TopicMessage::ToggleError(title, id) => {
                let topic = self.ensure_topic(subject_id, &title, "");
                self.edit_topic(topic, |t| toggle(&mut t.error_ids, id));
            }
            TopicMessage::ToggleNote(title, id) => {
                let topic = self.ensure_topic(subject_id, &title, "");
                self.edit_topic(topic, |t| toggle(&mut t.note_ids, id));
            }
            TopicMessage::CreateCard(title) => self.create_topic_card(subject_id, &title, today),
            _ => {}
        }
    }

    fn submit_rename(&mut self, subject_id: EntityId) {
        let Some(draft) = self.rename.clone() else {
            return;
        };
        let name = draft.name.trim().to_string();
        let taken = !same_topic(&name, &draft.from)
            && self
                .syllabus_of(subject_id)
                .iter()
                .any(|e| same_topic(&e.title, &name));
        if name.is_empty() || taken {
            return;
        }
        let id = self.ensure_topic(subject_id, &draft.from, "");
        let part = draft.part.trim().to_string();
        self.edit_topic(id, |t| {
            t.title.clone_from(&name);
            t.part = part;
        });
        for review in &mut self.reviews {
            if review.subject_id == subject_id && same_topic(&review.topic_title, &draft.from) {
                review.topic_title.clone_from(&name);
                self.dirty_review_ids.insert(review.id);
            }
        }
        self.selected_topic = Some(name);
        self.rename = None;
    }

    /// Troca a posição com o vizinho da mesma parte.
    fn move_topic(&mut self, subject_id: EntityId, title: &str, step: i8) {
        let id = self.ensure_topic(subject_id, title, "");
        let entries = self.syllabus_of(subject_id);
        let Some(index) = entries.iter().position(|e| e.topic_id == Some(id)) else {
            return;
        };
        let neighbor = index
            .checked_add_signed(isize::from(step))
            .and_then(|other| entries.get(other))
            .filter(|other| other.part == entries[index].part)
            .and_then(|other| other.topic_id);
        let position = |wanted: EntityId| {
            let found = self.topics.iter().find(|t| t.id == wanted);
            found.map(|t| t.position)
        };
        if let Some(other) = neighbor
            && let (Some(mine), Some(theirs)) = (position(id), position(other))
        {
            self.edit_topic(id, |t| t.position = theirs);
            self.edit_topic(other, |t| t.position = mine);
        }
        self.selected_topic = Some(title.to_string());
    }

    fn create_topic_card(&mut self, subject_id: EntityId, title: &str, today: NaiveDate) {
        let Some((front, back)) = self.card_draft.split_once(';') else {
            return;
        };
        let (front, back) = (front.trim().to_string(), back.trim().to_string());
        if front.is_empty() || back.is_empty() {
            return;
        }
        let before: Vec<EntityId> = self.flashcards.iter().map(|f| f.id).collect();
        self.new_flashcard_front = front;
        self.new_flashcard_back = back;
        self.create_flashcard(today);
        let created = self.flashcards.iter().find(|f| !before.contains(&f.id));
        if let Some(card) = created.map(|f| f.id) {
            let topic = self.ensure_topic(subject_id, title, "");
            self.edit_topic(topic, |t| t.card_ids.push(card));
            self.card_draft.clear();
        }
    }

    /// Liga ao assunto uma nota que acabou de nascer no Segundo Cérebro.
    pub(crate) fn link_note(&mut self, title: &str, note_id: EntityId) {
        if let Some(subject_id) = self.active_subject().map(|s| s.id) {
            let topic = self.ensure_topic(subject_id, title, "");
            self.edit_topic(topic, |t| t.note_ids.push(note_id));
        }
    }
}

fn toggle(ids: &mut Vec<EntityId>, id: EntityId) {
    if let Some(index) = ids.iter().position(|other| *other == id) {
        ids.remove(index);
    } else {
        ids.push(id);
    }
}
