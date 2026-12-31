//! O que é sincronizado e como ler o formato de cada tabela.

use rusqlite::Connection;

use crate::error::StorageError;

/// Tabelas sincronizadas, com as referidas antes das que apontam para elas.
pub(super) const TABLES: &[&str] = &[
    "local_profiles",
    "mood_logs",
    "projects",
    "tasks",
    "project_tasks",
    "task_checklist_items",
    "tags",
    "entity_tags",
    "calendar_events",
    "task_templates",
    "study_subjects",
    "study_topics",
    "spaced_reviews",
    "study_planner_blocks",
    "flashcards",
    "error_notebook",
    "books",
    "bookshelves",
    "bookshelf_items",
    "book_reading_logs",
    "book_quotes",
    "reading_goals",
    "study_sessions",
    "notes",
    "note_revisions",
    "habits",
    "habit_logs",
    "daily_checkins",
    "inventory_items",
    "cosmetic_loadout",
    "garden_plantings",
    "pet_state",
    "achievement_progress",
    "user_preferences",
    "finance_entries",
    "finance_plans",
    "finance_goals",
    "finance_settings",
    "finance_plan_parts",
    "finance_plan_months",
    "finance_accounts",
    "finance_themes",
];

/// Tabelas que ficam só neste aparelho. A carteira viaja por `sync_ledger`.
#[cfg(test)]
pub(super) const LOCAL_TABLES: &[&str] = &[
    "schema_migrations",
    "asset_cache",
    "mcp_audit_log",
    "wallet_ledger",
    "wallet_checkpoints",
    "sync_rows",
    "sync_ledger",
];

/// Preferências que valem em qualquer aparelho. Senha, volume e janela ficam onde estão.
const SHARED_PREFERENCES: &[&str] = &[
    "achievements",
    "appearance.clock",
    "appearance.shelf",
    "appearance.theme",
    "focus.daily_cycles",
    "focus.preset",
    "focus.seed",
    "focus.track",
    "pet",
    "rituals",
    "shop.hidden",
    "studies.weekly_hours",
];

/// A capa é um arquivo do cache deste aparelho.
const LOCAL_COLUMNS: &[(&str, &str)] = &[("books", "cover_cache_key")];

/// Colunas de uma tabela, na ordem do banco.
#[derive(Debug, Clone)]
pub(super) struct Shape {
    pub table: &'static str,
    pub columns: Vec<String>,
    /// Posições da chave primária em `columns`.
    pub key: Vec<usize>,
    /// Coluna com a hora da última mudança, quando existe.
    pub time: Option<usize>,
}

impl Shape {
    pub(super) fn load(conn: &Connection, table: &'static str) -> Result<Self, StorageError> {
        let mut found: Vec<(String, i64)> = conn
            .prepare("SELECT name, pk FROM pragma_table_info(?1) ORDER BY cid")?
            .query_map([table], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<_, _>>()?;
        found.retain(|(name, _)| !LOCAL_COLUMNS.contains(&(table, name.as_str())));
        let mut key: Vec<(i64, usize)> = found
            .iter()
            .enumerate()
            .filter(|(_, (_, pk))| *pk > 0)
            .map(|(at, (_, pk))| (*pk, at))
            .collect();
        key.sort_unstable();
        let place = |wanted: &str| found.iter().position(|(name, _)| name == wanted);
        Ok(Self {
            table,
            key: key.into_iter().map(|(_, at)| at).collect(),
            time: ["updated_at", "created_at", "logged_at", "acquired_at"]
                .into_iter()
                .find_map(place),
            columns: found.into_iter().map(|(name, _)| name).collect(),
        })
    }

    pub(super) fn select(&self) -> String {
        let filter = if self.table == "user_preferences" {
            let keys: Vec<String> = SHARED_PREFERENCES
                .iter()
                .map(|key| format!("'{key}'"))
                .collect();
            format!(" WHERE key IN ({})", keys.join(", "))
        } else {
            String::new()
        };
        format!(
            "SELECT {} FROM {}{filter}",
            self.columns.join(", "),
            self.table
        )
    }

    /// `false` para uma preferência que não deveria ter vindo de outro aparelho.
    pub(super) fn accepts(&self, pk: &str) -> bool {
        self.table != "user_preferences" || SHARED_PREFERENCES.contains(&pk)
    }
}

/// Formatos de todas as tabelas sincronizadas.
pub(super) fn shapes(conn: &Connection) -> Result<Vec<Shape>, StorageError> {
    TABLES
        .iter()
        .map(|table| Shape::load(conn, table))
        .collect()
}
