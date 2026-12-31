//! Registro em arquivo: o que o app fez e o que falhou, sem nada do que a pessoa escreveu.

use std::path::Path;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// Só o `eStudy` conta o que faz. Das bibliotecas entram os avisos, menos os repetidos e sem
/// efeito, e a placa de vídeo escolhida, que explica defeito de desenho.
const DEFAULT_FILTER: &str = "warn,estudy=info,iced_wgpu::window::compositor=info,\
     wgpu_hal=error,iced_futures=error,usvg=error,tiny_skia=error";

/// Dias guardados; os mais antigos saem sozinhos.
const KEPT_FILES: usize = 14;

/// Começa a gravar em `logs_dir`. O registro só pode ser iniciado uma vez por processo.
pub fn start(logs_dir: &Path) -> Option<WorkerGuard> {
    let appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("estudy.log")
        .max_log_files(KEPT_FILES)
        .build(logs_dir)
        .ok()?;
    let (writer, guard) = tracing_appender::non_blocking(appender);
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(DEFAULT_FILTER));
    let to_file = tracing_subscriber::fmt::layer()
        .json()
        .with_writer(writer)
        .with_target(true)
        .with_current_span(false);
    tracing_subscriber::registry()
        .with(filter)
        .with(to_file)
        .try_init()
        .ok()?;
    note_panics();
    Some(guard)
}

/// Uma parada inesperada fica no registro, além do aviso normal no terminal.
fn note_panics() {
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let payload = info.payload();
        let said = payload
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
            .unwrap_or("sem mensagem");
        let place = info.location().map(ToString::to_string).unwrap_or_default();
        tracing::error!(target: "estudy.desktop", place, reason = hide_quoted(said), "o app parou");
        usual(info);
    }));
}

/// Tira o que vem entre crases ou aspas: ali o Rust costuma mostrar o texto da pessoa.
fn hide_quoted(text: &str) -> String {
    let mut shown = String::new();
    let mut open: Option<char> = None;
    for ch in text.chars() {
        match open {
            Some(quote) if ch == quote => open = None,
            Some(_) => {}
            None if ch == '`' || ch == '"' => {
                open = Some(ch);
                shown.push('…');
            }
            None => shown.push(ch),
        }
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_person_wrote_never_reaches_the_panic_log() {
        let said = "byte index 3 is not a char boundary; it is inside 'ç' of `faço terapia`";
        let shown = hide_quoted(said);
        assert!(!shown.contains("terapia"), "{shown}");
        assert!(shown.starts_with("byte index 3"), "{shown}");
        assert!(!hide_quoted("falhou: \"diário\" e `sem fim").contains("sem fim"));
    }

    #[test]
    fn the_default_filter_is_valid() {
        assert!(EnvFilter::builder().parse(DEFAULT_FILTER).is_ok());
    }
}
