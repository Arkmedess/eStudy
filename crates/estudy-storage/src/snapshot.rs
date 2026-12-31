//! Backups automáticos pré-migração e exportação dos dados em um arquivo só.

use chrono::{DateTime, Utc};
use rusqlite::{
    Connection,
    backup::{Backup, StepResult},
};
use std::path::{Path, PathBuf};

use crate::error::StorageError;

/// Quantidade máxima de backups pré-migração mantidos em rotação.
pub const MAX_PRE_MIGRATION_BACKUPS: usize = 5;

/// Gera um backup consistente antes de aplicar migrações usando a Online Backup API do `SQLite`.
pub fn create_pre_migration_backup(
    conn: &Connection,
    backups_dir: &Path,
    target_version: u32,
    now: DateTime<Utc>,
    max_keep: usize,
) -> Result<PathBuf, StorageError> {
    std::fs::create_dir_all(backups_dir).map_err(|source| StorageError::Io {
        path: backups_dir.to_path_buf(),
        source,
    })?;

    let stamp = now.format("%Y%m%dT%H%M%S");
    let filename = format!("estudy-pre-v{target_version}-{stamp}.db");
    let dest_path = backups_dir.join(filename);

    run_online_backup(conn, &dest_path)?;
    rotate_old_backups(backups_dir, max_keep)?;

    Ok(dest_path)
}

/// Exporta um arquivo `.db` único e consolidado (sem `-wal`/`-shm`) no caminho pedido.
pub fn export_clean_snapshot(
    conn: &Connection,
    destination_file: &Path,
) -> Result<PathBuf, StorageError> {
    if let Some(parent) = destination_file.parent() {
        std::fs::create_dir_all(parent).map_err(|source| StorageError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }

    let temp_path = destination_file.with_extension("db.tmp");
    if temp_path.exists() {
        std::fs::remove_file(&temp_path).map_err(|source| StorageError::Io {
            path: temp_path.clone(),
            source,
        })?;
    }

    run_online_backup(conn, &temp_path)?;
    forget_password(&temp_path)?;
    std::fs::rename(&temp_path, destination_file).map_err(|source| StorageError::Io {
        path: destination_file.to_path_buf(),
        source,
    })?;

    Ok(destination_file.to_path_buf())
}

fn run_online_backup(source: &Connection, dest_path: &Path) -> Result<(), StorageError> {
    let mut dest_conn = Connection::open(dest_path)?;
    dest_conn.execute_batch("PRAGMA journal_mode = DELETE;")?;
    copy_database(source, &mut dest_conn)?;
    let check: String = dest_conn.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
    if check != "ok" {
        return Err(StorageError::IntegrityCheckFailed(check));
    }
    Ok(())
}

/// Copia todas as páginas de `source` para `dest` de uma vez, ou falha sem mexer no destino.
pub(crate) fn copy_database(
    source: &Connection,
    dest: &mut Connection,
) -> Result<(), StorageError> {
    // Banco ocupado volta como `Ok(Busy | Locked)`: só `Done` é uma cópia inteira.
    match Backup::new(source, dest)?.step(-1)? {
        StepResult::Done => Ok(()),
        step => Err(StorageError::IntegrityCheckFailed(format!(
            "cópia incompleta ({step:?})"
        ))),
    }
}

/// O arquivo sai do computador sem trava: levar o resumo da senha só ajudaria a descobri-la.
fn forget_password(file: &Path) -> Result<(), StorageError> {
    let copy = Connection::open(file)?;
    if !copy.table_exists(None, "user_preferences")? {
        return Ok(());
    }
    copy.execute_batch(
        "PRAGMA journal_mode = DELETE; PRAGMA secure_delete = ON;
         DELETE FROM user_preferences WHERE key = 'lock.password';",
    )?;
    Ok(())
}

fn moment_in(name: &str) -> &str {
    name.rsplit('-').next().unwrap_or(name)
}

fn rotate_old_backups(backups_dir: &Path, max_keep: usize) -> Result<(), StorageError> {
    if max_keep == 0 {
        return Ok(());
    }

    let mut files: Vec<(String, PathBuf)> = std::fs::read_dir(backups_dir)
        .map_err(|source| StorageError::Io {
            path: backups_dir.to_path_buf(),
            source,
        })?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let path = entry.path();
            let is_db = path.extension().is_some_and(|ext| ext == "db");
            let name = path.file_name()?.to_str()?.to_string();
            (is_db && name.starts_with("estudy-pre-v")).then_some((name, path))
        })
        .collect();

    if files.len() <= max_keep {
        return Ok(());
    }

    // Pela data no fim do nome: em ordem alfabética, `v10` viria antes de `v6`.
    files.sort_by(|(a, _), (b, _)| moment_in(a).cmp(moment_in(b)));
    let excess = files.len() - max_keep;
    for (_, old_path) in files.into_iter().take(excess) {
        std::fs::remove_file(&old_path).map_err(|source| StorageError::Io {
            path: old_path,
            source,
        })?;
    }
    Ok(())
}
