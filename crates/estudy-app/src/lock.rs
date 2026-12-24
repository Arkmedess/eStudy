//! Senha de entrada do app.
//!
//! Protege a tela de olhos curiosos. O banco não é cifrado: quem mexe nos arquivos do computador
//! ainda lê os dados.

use argon2::Argon2;
use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use chrono::{DateTime, Utc};
use estudy_storage::{SqlitePreferencesRepository as Prefs, StorageError};
use rusqlite::Connection;

use crate::error::AppError;

const KEY: &str = "lock.password";
/// Menor senha aceita, em caracteres.
pub const MIN_PASSWORD: usize = 4;

/// Guarda e confere a senha; só o resumo (Argon2id) vai para o banco.
pub struct PasswordLock;

impl PasswordLock {
    /// Se há senha cadastrada.
    pub fn is_set(conn: &Connection) -> Result<bool, StorageError> {
        Ok(Self::digest(conn)?.is_some())
    }

    /// Resumo guardado, para manter a senha ao trocar o banco por uma cópia.
    pub fn digest(conn: &Connection) -> Result<Option<String>, StorageError> {
        Ok(Prefs::get(conn, KEY)?.filter(|digest| !digest.is_empty()))
    }

    /// Repõe um resumo lido antes; `None` deixa sem senha.
    pub fn keep(
        conn: &Connection,
        digest: Option<&str>,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        Prefs::set(conn, KEY, digest.unwrap_or_default(), now)
    }

    /// Cadastra ou troca a senha.
    pub fn set(conn: &Connection, password: &str, now: DateTime<Utc>) -> Result<(), AppError> {
        if password.chars().count() < MIN_PASSWORD {
            return Err(AppError::Invalid(format!(
                "Use pelo menos {MIN_PASSWORD} caracteres."
            )));
        }
        let salt = SaltString::generate(&mut OsRng);
        let digest = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|err| AppError::Invalid(err.to_string()))?;
        Ok(Self::keep(conn, Some(&digest.to_string()), now)?)
    }

    /// Se a senha confere. Sem senha cadastrada, ou com o resumo estragado, não confere.
    pub fn check(conn: &Connection, password: &str) -> Result<bool, StorageError> {
        let digest = Self::digest(conn)?;
        let parsed = digest
            .as_deref()
            .and_then(|digest| PasswordHash::new(digest).ok());
        Ok(parsed.is_some_and(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        }))
    }
}
