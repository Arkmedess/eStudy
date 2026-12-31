//! Guarda o registro do app durante um roteiro e separa o que pede atenção.

use std::io::Write;
use std::sync::{Arc, Mutex, PoisonError};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;

/// Tudo do `eStudy`, inclusive o que fica fora do registro normal, e os avisos das bibliotecas.
const FILTER: &str = "warn,estudy=debug";

#[derive(Clone, Default)]
struct Pages(Arc<Mutex<Vec<u8>>>);

impl Pages {
    fn text(&self) -> String {
        let pages = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&pages).into_owned()
    }
}

impl Write for Pages {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let mut pages = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        pages.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Pages {
    type Writer = Self;

    fn make_writer(&'a self) -> Self {
        self.clone()
    }
}

/// Registro da linha de execução do roteiro; para de gravar quando é solto.
pub struct Logbook {
    pages: Pages,
    allowed: Vec<String>,
    read: std::cell::Cell<usize>,
    _guard: tracing::subscriber::DefaultGuard,
}

impl Logbook {
    pub fn start(allowed: &[String]) -> Self {
        let pages = Pages::default();
        let layer = tracing_subscriber::fmt::layer()
            .json()
            .with_writer(pages.clone());
        let subscriber = tracing_subscriber::registry()
            .with(EnvFilter::new(FILTER))
            .with(layer);
        Self {
            pages,
            allowed: allowed.to_vec(),
            read: std::cell::Cell::new(0),
            _guard: tracing::subscriber::set_default(subscriber),
        }
    }

    pub fn everything(&self) -> String {
        self.pages.text()
    }

    /// Avisos e erros do `eStudy` desde a última leitura, menos os esperados.
    pub fn problems(&self) -> Vec<String> {
        let text = self.pages.text();
        let start = self.read.replace(text.len());
        text[start..]
            .lines()
            .filter_map(problem)
            .filter(|line| !self.allowed.iter().any(|part| line.contains(part)))
            .collect()
    }

    pub fn fail_on_problems(&self) -> Result<(), String> {
        let problems = self.problems();
        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems.join("; "))
        }
    }
}

/// `ERROR não gravado (what=tarefa, error=…)`, ou nada quando a linha não pede atenção.
fn problem(line: &str) -> Option<String> {
    let entry: serde_json::Value = serde_json::from_str(line).ok()?;
    let level = entry["level"].as_str()?;
    if !matches!(level, "WARN" | "ERROR") || !entry["target"].as_str()?.starts_with("estudy") {
        return None;
    }
    let fields = entry["fields"].as_object()?;
    let details: Vec<String> = fields
        .iter()
        .filter(|(name, _)| *name != "message")
        .map(|(name, value)| match value.as_str() {
            Some(text) => format!("{name}={text}"),
            None => format!("{name}={value}"),
        })
        .collect();
    let message = entry["fields"]["message"].as_str().unwrap_or_default();
    Some(format!("{level} {message} ({})", details.join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_unexpected_problems_of_the_app_are_reported_and_only_once() {
        let book = Logbook::start(&["saldo insuficiente".to_string()]);
        tracing::info!(target: "estudy.desktop", "tela aberta");
        tracing::warn!(target: "wgpu_hal", "extensão ausente");
        tracing::warn!(target: "estudy.desktop", error = "saldo insuficiente", "recusado");
        tracing::error!(target: "estudy.desktop", what = "tarefa", "não gravado");
        assert_eq!(book.problems(), ["ERROR não gravado (what=tarefa)"]);
        assert_eq!(book.problems(), Vec::<String>::new());
        assert!(book.everything().contains("tela aberta"));
    }
}
