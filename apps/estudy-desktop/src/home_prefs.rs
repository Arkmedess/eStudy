//! Persistência das preferências de layout da tela Início.

use estudy_storage::AppPaths;
use estudy_ui::HomePrefs;
use std::fs;
use std::path::PathBuf;

fn home_prefs_path(paths: &AppPaths) -> PathBuf {
    paths.db_path().with_file_name("home_prefs.txt")
}

/// Carrega as preferências da tela Início; retorna o padrão se o arquivo não existir.
pub fn load_home_prefs(paths: &AppPaths) -> HomePrefs {
    let Ok(raw) = fs::read_to_string(home_prefs_path(paths)) else {
        return HomePrefs::default();
    };
    HomePrefs::from_text(&raw)
}

/// Grava as preferências da tela Início em `home_prefs.txt` ao lado do banco.
pub fn save_home_prefs(paths: &AppPaths, prefs: &HomePrefs) {
    let _ = fs::write(home_prefs_path(paths), prefs.to_text());
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_paths(label: &str) -> AppPaths {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("estudy_home_prefs_{label}_{nanos}"));
        let paths = AppPaths::from_sandbox_root(&root);
        let _ = std::fs::create_dir_all(&paths.data_dir);
        paths
    }

    #[test]
    fn returns_default_when_file_is_missing() {
        let paths = temp_paths("missing");
        let loaded = load_home_prefs(&paths);
        assert_eq!(loaded, HomePrefs::default());
        let _ = std::fs::remove_dir_all(paths.data_dir.parent().unwrap());
    }

    #[test]
    fn saves_and_loads_prefs_next_to_database() {
        let paths = temp_paths("roundtrip");
        let prefs = HomePrefs {
            city: "Curitiba".to_string(),
            ..HomePrefs::default()
        };

        save_home_prefs(&paths, &prefs);
        assert!(home_prefs_path(&paths).is_file());
        assert_eq!(load_home_prefs(&paths), prefs);

        let _ = std::fs::remove_dir_all(paths.data_dir.parent().unwrap());
    }
}
