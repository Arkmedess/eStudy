//! Meta semanal de estudo, gravada ao lado do banco.

use estudy_storage::AppPaths;
use std::fs;
use std::path::PathBuf;

fn goal_path(paths: &AppPaths) -> PathBuf {
    paths.db_path().with_file_name("weekly_study_goal.txt")
}

/// Horas por semana escolhidas; `None` se a pessoa nunca mudou.
pub fn load_weekly_goal(paths: &AppPaths) -> Option<u8> {
    fs::read_to_string(goal_path(paths))
        .ok()?
        .trim()
        .parse()
        .ok()
}

/// Grava a meta semanal.
pub fn save_weekly_goal(paths: &AppPaths, hours: u8) {
    let _ = fs::write(goal_path(paths), hours.to_string());
}
