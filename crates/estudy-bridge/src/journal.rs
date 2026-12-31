//! Registro em arquivo, no mesmo formato do computador: `scripts/app_logs.py` lê os dois.
//!
//! Nada do que a pessoa escreveu entra aqui.

use std::path::Path;

use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// Dias guardados; os mais antigos saem sozinhos.
const KEPT_FILES: usize = 14;

/// Começa a gravar em `folder`. Só a primeira chamada do processo vale; sem espaço, o app segue
/// sem registro.
pub(crate) fn start(folder: &Path) {
    let file = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("estudy.log")
        .max_log_files(KEPT_FILES)
        .build(folder);
    let Ok(file) = file else { return };
    let lines = tracing_subscriber::fmt::layer()
        .json()
        .with_writer(std::sync::Mutex::new(file))
        .with_current_span(false);
    let only_ours = Targets::new()
        .with_target("estudy", LevelFilter::INFO)
        .with_default(LevelFilter::WARN);
    let started = tracing_subscriber::registry()
        .with(only_ours)
        .with(lines)
        .try_init();
    if started.is_ok() {
        note_panics();
    }
}

/// Só o lugar: a mensagem de um pânico pode trazer o texto da pessoa.
fn note_panics() {
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let place = info.location().map(ToString::to_string).unwrap_or_default();
        tracing::error!(target: "estudy.phone", place, "o núcleo parou");
        usual(info);
    }));
}

/// Junta os dias guardados, do mais antigo ao mais novo.
pub(crate) fn text(folder: &Path) -> std::io::Result<String> {
    let mut files: Vec<_> = std::fs::read_dir(folder)?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("estudy.log."))
        })
        .collect();
    files.sort();
    files.iter().map(std::fs::read_to_string).collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn the_days_come_together_from_the_oldest_and_other_files_stay_out() {
        let folder = tempfile::tempdir().unwrap();
        for (name, line) in [
            ("estudy.log.2026-12-31", "hoje\n"),
            ("estudy.log.2026-12-30", "ontem\n"),
            ("estudy-registro.txt", "outro\n"),
        ] {
            std::fs::write(folder.path().join(name), line).unwrap();
        }
        assert_eq!(text(folder.path()).unwrap(), "ontem\nhoje\n");
    }
}
