//! Jardim: o que cada bloco de foco plantou e a semente da vez.

use chrono::{DateTime, NaiveDate, Utc};
use estudy_domain::{GardenBlock, GardenStats, Species};
use estudy_storage::{SqliteFocusRepository, SqlitePreferencesRepository as Prefs, StorageError};
use rusqlite::Connection;

use crate::error::AppError;

const SEED: &str = "focus.seed";

/// Casos de uso do Jardim.
pub struct GardenService;

impl GardenService {
    /// Todos os blocos de foco, do mais antigo ao mais novo.
    pub fn blocks(conn: &Connection) -> Result<Vec<GardenBlock>, StorageError> {
        SqliteFocusRepository::garden_blocks(conn)
    }

    /// Espécie que o próximo bloco planta.
    pub fn seed(conn: &Connection) -> Result<Species, StorageError> {
        let saved = Prefs::get(conn, SEED)?;
        Ok(saved
            .and_then(|key| Species::from_key(&key))
            .unwrap_or(Species::Daisy))
    }

    /// Escolhe a próxima semente entre as já conquistadas.
    pub fn choose_seed(
        conn: &Connection,
        species: Species,
        now: DateTime<Utc>,
    ) -> Result<(), AppError> {
        let today: NaiveDate = now.date_naive();
        let stats = GardenStats::of(&Self::blocks(conn)?, today);
        if !stats.progress(species).earned() {
            return Err(AppError::Invalid(format!(
                "semente: {}",
                species.rule().to_lowercase()
            )));
        }
        Ok(Prefs::set(conn, SEED, species.key(), now)?)
    }
}
