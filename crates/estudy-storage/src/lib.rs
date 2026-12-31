//! Camada de persistência local-first do **eStudy** baseada em `SQLite` WAL.
//!
//! Fornece resolução XDG de diretórios, abertura configurada do `SQLite`,
//! migrações versionadas com backup prévio, exportação em um arquivo só e
//! repositório auditável da carteira HMAC.

pub mod agent_log_repo;
pub mod backups;
pub mod bookshelf_repo;
pub mod calendar_repo;
pub mod connection;
pub mod error;
pub mod finance_repo;
pub mod focus_repo;
pub mod habits_repo;
pub mod migrations;
pub mod paths;
pub mod preferences_repo;
pub mod project_repo;
pub mod search_repo;
pub mod second_brain_repo;
pub mod snapshot;
pub mod studies_repo;
pub mod sync;
pub mod wallet_repo;

pub use agent_log_repo::{AGENT_WRITES, AgentAction, AgentOutcome, SqliteAgentLogRepository};
pub use backups::{
    BackupFile, BackupKind, MAX_AUTO_BACKUPS, auto_backup_due, create_backup, list_backups,
    restore_backup,
};
pub use bookshelf_repo::{BookshelfSnapshot, SqliteBookshelfRepository};
pub use calendar_repo::SqliteCalendarRepository;
pub use connection::{
    data_version, open_connection, open_existing, open_in_memory, open_read_only,
};
pub use error::StorageError;
pub use finance_repo::{MONEY_HIDDEN, SqliteFinanceRepository};
pub use focus_repo::{
    LoggedFocus, RecordedFocusOutcome, SqliteFocusRepository, StoredFocusSession,
};
pub use habits_repo::SqliteHabitsRepository;
pub use migrations::{LATEST_SCHEMA_VERSION, MigrationReport, apply_migrations};
pub use paths::AppPaths;
pub use preferences_repo::SqlitePreferencesRepository;
pub use project_repo::SqliteProjectRepository;
pub use search_repo::{GlobalSearchHit, SearchEntityKind, SqliteSearchRepository};
pub use second_brain_repo::SqliteSecondBrainRepository;
pub use snapshot::{MAX_PRE_MIGRATION_BACKUPS, create_pre_migration_backup, export_clean_snapshot};
pub use studies_repo::{SqliteStudiesRepository, StudiesSnapshot};
pub use sync::{Here, Merged, Snapshot, SyncStore};
pub use wallet_repo::SqliteWalletRepository;
