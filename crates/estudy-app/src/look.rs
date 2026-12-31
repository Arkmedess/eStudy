//! Aparência escolhida pela pessoa, como foi gravada.

use estudy_storage::{SqlitePreferencesRepository as Prefs, StorageError};
use rusqlite::Connection;

pub(crate) const PET: &str = "pet";
pub(crate) const THEME: &str = "appearance.theme";
pub(crate) const CLOCK: &str = "appearance.clock";
/// Só deste celular: o fundo do computador mora com a disposição da Início dele.
pub(crate) const BANNER: &str = "phone.banner";

/// Textos da aparência; quem desenha sabe o que eles querem dizer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Look {
    /// O pet, no formato de `estudy_art::PetPrefs`.
    pub pet: String,
    theme: String,
    clock: String,
    banner: String,
}

impl Look {
    /// O que está gravado; vazio quando a pessoa nunca escolheu.
    pub fn load(conn: &Connection) -> Result<Self, StorageError> {
        let read = |key| Prefs::get(conn, key).map(Option::unwrap_or_default);
        Ok(Self {
            pet: read(PET)?,
            theme: read(THEME)?,
            clock: read(CLOCK)?,
            banner: read(BANNER)?,
        })
    }

    /// Nome curto do tema.
    #[must_use]
    pub fn theme(&self) -> &str {
        if self.theme.is_empty() {
            "oliva"
        } else {
            &self.theme
        }
    }

    /// Mostrador do foco; sem escolha, o que combina com o tema.
    #[must_use]
    pub fn clock(&self) -> &str {
        if !matches!(self.clock.as_str(), "" | "theme") {
            return &self.clock;
        }
        match self.theme() {
            "menta" | "lavanda" => "ring",
            "cyber" => "orbit",
            "amber" => "kitchen",
            "sakura" => "flower",
            "aquario" => "bubbles",
            "navegacao" => "compass",
            "fliperama" => "coin",
            _ => "marks",
        }
    }

    /// Item da Loja que dá o fundo de Hoje no celular.
    #[must_use]
    pub fn banner(&self) -> &str {
        if self.banner.is_empty() {
            "fundo_tema"
        } else {
            &self.banner
        }
    }
}
