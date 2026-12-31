//! Cópias de segurança: criar, listar, apagar as antigas e restaurar.

use chrono::{DateTime, Duration, NaiveDateTime, Utc};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::connection::open_read_only;
use crate::error::StorageError;
use crate::migrations::{LATEST_SCHEMA_VERSION, apply_migrations, read_current_version};
use crate::snapshot::{copy_database, export_clean_snapshot};

const STAMP: &str = "%Y%m%dT%H%M%S";
/// Cópias automáticas guardadas.
pub const MAX_AUTO_BACKUPS: usize = 7;
/// Cópias feitas antes de restaurar outra.
const MAX_SAFETY_BACKUPS: usize = 3;

/// Por que a cópia existe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackupKind {
    /// Pedida pela pessoa; nunca é apagada sozinha.
    Manual,
    /// Feita ao abrir o app.
    Auto,
    /// Feita antes de atualizar o banco.
    PreMigration,
    /// Feita antes de restaurar outra cópia.
    PreRestore,
    /// Arquivo colocado na pasta pela pessoa.
    Brought,
}

impl BackupKind {
    const fn prefix(self) -> &'static str {
        match self {
            Self::Manual => "estudy-manual-",
            Self::Auto => "estudy-auto-",
            Self::PreMigration => "estudy-pre-v",
            Self::PreRestore => "estudy-antes-",
            Self::Brought => "",
        }
    }

    const fn keep(self) -> Option<usize> {
        match self {
            Self::Auto => Some(MAX_AUTO_BACKUPS),
            Self::PreRestore => Some(MAX_SAFETY_BACKUPS),
            Self::Manual | Self::PreMigration | Self::Brought => None,
        }
    }

    fn of(name: &str) -> Self {
        [
            Self::Manual,
            Self::Auto,
            Self::PreMigration,
            Self::PreRestore,
        ]
        .into_iter()
        .find(|kind| name.starts_with(kind.prefix()))
        .unwrap_or(Self::Brought)
    }
}

/// Arquivo da pasta de cópias.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupFile {
    /// Onde está.
    pub path: PathBuf,
    /// Origem.
    pub kind: BackupKind,
    /// Quando foi feita (UTC).
    pub taken_at: DateTime<Utc>,
    /// Tamanho em bytes.
    pub bytes: u64,
}

/// Cópias da pasta, da mais nova para a mais antiga.
#[must_use]
pub fn list_backups(dir: &Path) -> Vec<BackupFile> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<BackupFile> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| read_entry(&entry.path()))
        .collect();
    files.sort_by_key(|file| std::cmp::Reverse(file.taken_at));
    files
}

fn read_entry(path: &Path) -> Option<BackupFile> {
    if path.extension().is_none_or(|ext| ext != "db") {
        return None;
    }
    let meta = std::fs::metadata(path)
        .ok()
        .filter(std::fs::Metadata::is_file)?;
    let stem = path.file_stem()?.to_str()?;
    let taken_at = stem
        .rsplit('-')
        .next()
        .and_then(|raw| NaiveDateTime::parse_from_str(raw, STAMP).ok())
        .map(|at| at.and_utc())
        .or_else(|| meta.modified().ok().map(DateTime::<Utc>::from))
        .unwrap_or_else(|| DateTime::<Utc>::from(SystemTime::UNIX_EPOCH));
    Some(BackupFile {
        path: path.to_path_buf(),
        kind: BackupKind::of(stem),
        taken_at,
        bytes: meta.len(),
    })
}

/// Copia o banco para a pasta e apaga as antigas do mesmo tipo.
pub fn create_backup(
    conn: &Connection,
    dir: &Path,
    kind: BackupKind,
    now: DateTime<Utc>,
) -> Result<PathBuf, StorageError> {
    let name = format!("{}{}.db", kind.prefix(), now.format(STAMP));
    let path = export_clean_snapshot(conn, &dir.join(name))?;
    let Some(keep) = kind.keep() else {
        return Ok(path);
    };
    for old in list_backups(dir)
        .into_iter()
        .filter(|file| file.kind == kind)
        .skip(keep)
    {
        std::fs::remove_file(&old.path).map_err(|source| StorageError::Io {
            path: old.path,
            source,
        })?;
    }
    Ok(path)
}

/// Já passou o intervalo desde a última cópia automática?
#[must_use]
pub fn auto_backup_due(files: &[BackupFile], every: Duration, now: DateTime<Utc>) -> bool {
    files
        .iter()
        .filter(|file| file.kind == BackupKind::Auto)
        .all(|file| now - file.taken_at >= every)
}

/// Troca o conteúdo do banco aberto pelo da cópia, guardando antes o estado atual.
///
/// A cópia é conferida antes; se algo falhar, o banco atual continua como estava.
pub fn restore_backup(
    conn: &mut Connection,
    source: &Path,
    backups_dir: &Path,
    now: DateTime<Utc>,
) -> Result<(), StorageError> {
    let copy = open_read_only(source)?;
    let check: String = copy.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
    if check != "ok" {
        return Err(StorageError::IntegrityCheckFailed(check));
    }
    match read_current_version(&copy)? {
        0 => {
            return Err(StorageError::IntegrityCheckFailed(
                "o arquivo não é um banco do eStudy".to_string(),
            ));
        }
        version if version > LATEST_SCHEMA_VERSION => {
            return Err(StorageError::IntegrityCheckFailed(
                "a cópia veio de uma versão mais nova do eStudy".to_string(),
            ));
        }
        _ => {}
    }
    create_backup(conn, backups_dir, BackupKind::PreRestore, now)?;
    copy_database(&copy, conn)?;
    apply_migrations(conn, None, now)?;
    // Quem volta uma cópia quer ficar com ela: a próxima troca não pode desfazer.
    crate::sync::SyncStore::favor_local(conn)?;
    Ok(())
}
