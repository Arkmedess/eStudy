//! Cópias de segurança neste aparelho.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Duration, Utc};
use estudy_storage::{
    AppPaths, BackupFile, BackupKind, StorageError, auto_backup_due, create_backup, list_backups,
    restore_backup,
};
use rusqlite::Connection;

use crate::Profile;

/// Casos de uso das cópias.
pub struct CopiesService;

impl CopiesService {
    /// Cópias guardadas, da mais nova para a mais antiga.
    #[must_use]
    pub fn list(paths: &AppPaths) -> Vec<BackupFile> {
        list_backups(&paths.backups_dir())
    }

    /// Faz a cópia do dia, se ainda não há; diz se fez.
    pub fn daily(
        conn: &Connection,
        paths: &AppPaths,
        now: DateTime<Utc>,
    ) -> Result<bool, StorageError> {
        let due = auto_backup_due(&Self::list(paths), Duration::days(1), now);
        if due {
            create_backup(conn, &paths.backups_dir(), BackupKind::Auto, now)?;
        }
        Ok(due)
    }

    /// Faz uma cópia agora e diz onde ela ficou.
    pub fn now(
        conn: &Connection,
        paths: &AppPaths,
        now: DateTime<Utc>,
    ) -> Result<PathBuf, StorageError> {
        create_backup(conn, &paths.backups_dir(), BackupKind::Manual, now)
    }

    /// Volta para uma cópia, guardando antes o estado de agora; devolve a pessoa dona dela.
    pub fn restore(
        conn: &mut Connection,
        paths: &AppPaths,
        file: &Path,
        now: DateTime<Utc>,
    ) -> Result<Profile, StorageError> {
        restore_backup(conn, file, &paths.backups_dir(), now)?;
        Profile::load(conn, now)
    }
}
