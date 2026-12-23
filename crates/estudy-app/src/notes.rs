//! Módulo do Segundo Cérebro.

use chrono::{DateTime, Utc};
use estudy_domain::{EntityId, KnowledgeNote, NoteKind, same_topic};
use estudy_storage::SqliteSecondBrainRepository;
use rusqlite::Connection;

use crate::Saved;
use crate::error::{AppError, body, title};

const MAX_TAGS: usize = 10;

/// Anotação a criar.
#[derive(Debug, Clone)]
pub struct NewNote {
    /// Título.
    pub title: String,
    /// Texto em Markdown.
    pub body_md: String,
    /// Etiquetas.
    pub tags: Vec<String>,
}

/// Casos de uso das anotações.
pub struct NotesService;

impl NotesService {
    /// Cria uma anotação; o mesmo título com o mesmo texto não entra duas vezes.
    pub fn create(conn: &Connection, new: &NewNote, now: DateTime<Utc>) -> Result<Saved, AppError> {
        let title = title(&new.title, "título")?;
        let body_md = body(&new.body_md, "texto")?;
        let tags = tags(&new.tags)?;
        let known = SqliteSecondBrainRepository::list_notes(conn)?
            .into_iter()
            .find(|note| note.body_md == body_md && same_topic(&note.title, &title));
        if let Some(note) = known {
            return Ok(Saved::new(note.id, &note.title, false));
        }
        let note = KnowledgeNote {
            id: EntityId::new_v7(),
            title,
            kind: NoteKind::Note,
            body_md,
            source_url: None,
            tags,
            pinned: false,
            day: None,
            created_at: now,
            updated_at: now,
        };
        SqliteSecondBrainRepository::save_note(conn, &note)?;
        Ok(Saved::new(note.id, &note.title, true))
    }
}

fn tags(raw: &[String]) -> Result<Vec<String>, AppError> {
    if raw.len() > MAX_TAGS {
        return Err(AppError::Invalid(format!(
            "etiquetas: no máximo {MAX_TAGS}"
        )));
    }
    raw.iter()
        .map(|tag| title(tag.trim_start_matches('#'), "etiqueta"))
        .collect()
}
