//! Aparência escolhida pela pessoa, como foi gravada.

use estudy_storage::{SqlitePreferencesRepository as Prefs, StorageError};
use rusqlite::Connection;

/// Textos da aparência; quem desenha sabe o que eles querem dizer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Look {
    /// O pet, no formato de `estudy_art::PetPrefs`.
    pub pet: String,
    /// Nome curto do tema.
    pub theme: String,
}

impl Look {
    /// O que está gravado; vazio quando a pessoa nunca escolheu.
    pub fn load(conn: &Connection) -> Result<Self, StorageError> {
        let read = |key| Prefs::get(conn, key).map(Option::unwrap_or_default);
        Ok(Self {
            pet: read("pet")?,
            theme: read("appearance.theme")?,
        })
    }
}
