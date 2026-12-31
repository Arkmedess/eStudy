//! Som de fundo do foco neste aparelho.

use chrono::{DateTime, Utc};
use estudy_domain::DspTrack;
use estudy_storage::{SqlitePreferencesRepository as Prefs, StorageError};
use rusqlite::Connection;

use crate::error::AppError;

/// Só deste celular: a escolha do computador não pode fazer o telefone tocar sozinho.
const TRACK: &str = "phone.sound";
const VOLUME: &str = "phone.volume";
const FIRST_VOLUME: u8 = 60;

/// Casos de uso do som.
pub struct SoundService;

impl SoundService {
    /// Som e volume escolhidos; sem escolha, silêncio.
    pub fn load(conn: &Connection) -> Result<(DspTrack, u8), StorageError> {
        let track = Prefs::get(conn, TRACK)?.and_then(|key| DspTrack::parse(&key).ok());
        let volume = Prefs::get(conn, VOLUME)?.and_then(|raw| raw.parse().ok());
        Ok((
            track.unwrap_or(DspTrack::Silence),
            volume.unwrap_or(FIRST_VOLUME).min(100),
        ))
    }

    /// Guarda som e volume.
    pub fn choose(
        conn: &Connection,
        key: &str,
        volume: u8,
        now: DateTime<Utc>,
    ) -> Result<(), AppError> {
        let track = DspTrack::parse(key).map_err(|err| AppError::Invalid(err.to_string()))?;
        Prefs::set(conn, TRACK, track.as_str(), now)?;
        Ok(Prefs::set(conn, VOLUME, &volume.min(100).to_string(), now)?)
    }
}
