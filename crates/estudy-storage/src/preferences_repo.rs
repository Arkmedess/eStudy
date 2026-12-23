//! Preferências da pessoa (`user_preferences`) e nome do perfil local.

use chrono::{DateTime, SecondsFormat, Utc};
use estudy_domain::EntityId;
use rusqlite::{Connection, OptionalExtension, params};

use crate::error::StorageError;

/// Leitura e gravação das preferências por chave.
pub struct SqlitePreferencesRepository;

impl SqlitePreferencesRepository {
    /// Texto gravado na chave; `None` se a pessoa nunca escolheu.
    pub fn get(conn: &Connection, key: &str) -> Result<Option<String>, StorageError> {
        Ok(conn
            .query_row(
                "SELECT json_extract(value_json, '$') FROM user_preferences WHERE key = ?1",
                [key],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// Grava o texto da chave, trocando o anterior.
    pub fn set(
        conn: &Connection,
        key: &str,
        value: &str,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        conn.execute(
            "INSERT INTO user_preferences (key, value_json, updated_at) VALUES (?1, json_quote(?2), ?3) \
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
            params![key, value, now.to_rfc3339_opts(SecondsFormat::Secs, true)],
        )?;
        Ok(())
    }

    /// Troca o nome exibido na saudação.
    pub fn rename_profile(
        conn: &Connection,
        profile_id: EntityId,
        display_name: &str,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        conn.execute(
            "UPDATE local_profiles SET display_name = ?2, updated_at = ?3 WHERE id = ?1",
            params![
                profile_id.to_string(),
                display_name,
                now.to_rfc3339_opts(SecondsFormat::Secs, true)
            ],
        )?;
        Ok(())
    }
}
