//! Abertura do banco e o perfil da pessoa.

use chrono::{DateTime, SecondsFormat, Utc};
use estudy_domain::EntityId;
use estudy_storage::{
    AppPaths, SqlitePreferencesRepository, StorageError, apply_migrations, open_connection,
};
use rusqlite::{Connection, OptionalExtension, params};

use crate::error::AppError;

/// Nome de quem ainda não escolheu um.
const DEFAULT_NAME: &str = "Estudante";
const MAX_NAME: usize = 40;

/// A pessoa dona deste banco.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    /// Identificador, usado também na carteira.
    pub id: EntityId,
    /// Nome mostrado no app.
    pub name: String,
}

impl Profile {
    /// Perfil do banco, criado na primeira vez.
    pub fn load(conn: &Connection, now: DateTime<Utc>) -> Result<Self, StorageError> {
        let known: Option<(String, String)> = conn
            .query_row(
                "SELECT id, display_name FROM local_profiles
                 WHERE deleted_at IS NULL ORDER BY created_at ASC LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        if let Some((id, name)) = known {
            let id = EntityId::parse(&id)?;
            return Ok(Self { id, name });
        }
        let fresh = Self {
            id: EntityId::new_v7(),
            name: DEFAULT_NAME.to_string(),
        };
        let at = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        conn.execute(
            "INSERT INTO local_profiles (id, display_name, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?3)",
            params![fresh.id.to_string(), fresh.name, at],
        )?;
        Ok(fresh)
    }

    /// Troca o nome mostrado no app.
    pub fn rename(
        &mut self,
        conn: &Connection,
        name: &str,
        now: DateTime<Utc>,
    ) -> Result<(), AppError> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME {
            return Err(AppError::Invalid(format!("nome: de 1 a {MAX_NAME} letras")));
        }
        SqlitePreferencesRepository::rename_profile(conn, self.id, name, now)?;
        self.name = name.to_string();
        Ok(())
    }
}

/// Abre o banco, aplica as migrações pendentes e carrega o perfil.
///
/// No celular, monte os caminhos com [`AppPaths::from_sandbox_root`] e a pasta que o sistema dá
/// ao app; [`AppPaths::resolve`] é para computadores.
pub fn open(paths: &AppPaths, now: DateTime<Utc>) -> Result<(Connection, Profile), StorageError> {
    let mut conn = open_connection(&paths.db_path())?;
    apply_migrations(&mut conn, Some(&paths.backups_dir()), now)?;
    let profile = Profile::load(&conn, now)?;
    Ok((conn, profile))
}
