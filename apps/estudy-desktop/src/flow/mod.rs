//! Robô de roteiros: clica, digita e captura o app real sem abrir janela, e lê o registro dele.
//!
//! Só existe na compilação de testes. O banco é sempre temporário, dentro da pasta de saída.
//! Chamado por `scripts/run_flows.py` e pelo MCP `run_ui_flow`; ver `scripts/flows/README.md`.

mod driver;
mod logbook;
mod spec;

use spec::FlowSpec;
use std::path::{Path, PathBuf};

/// Variável com o roteiro em JSON, ou com uma pasta de roteiros.
const SPEC_ENV: &str = "ESTUDY_FLOW_SPEC";
/// Variável com a pasta de saída: uma subpasta por roteiro, com capturas, relatório e banco.
const OUT_ENV: &str = "ESTUDY_FLOW_OUT";

#[test]
#[ignore = "robô de roteiros: chamado com ESTUDY_FLOW_SPEC e ESTUDY_FLOW_OUT"]
fn run_from_env() -> Result<(), String> {
    let spec = std::env::var(SPEC_ENV).map_err(|err| format!("{SPEC_ENV}: {err}"))?;
    let out = std::env::var(OUT_ENV).map_err(|err| format!("{OUT_ENV}: {err}"))?;
    for file in flows(Path::new(&spec))? {
        let name = file.file_stem().unwrap_or_default();
        run_file(&file, &Path::new(&out).join(name))?;
    }
    Ok(())
}

fn flows(spec: &Path) -> Result<Vec<PathBuf>, String> {
    if !spec.is_dir() {
        return Ok(vec![spec.to_path_buf()]);
    }
    let entries = std::fs::read_dir(spec).map_err(|err| err.to_string())?;
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|kind| kind == "json"))
        .collect();
    files.sort();
    Ok(files)
}

fn run_file(file: &Path, out: &Path) -> Result<(), String> {
    let place = file.display();
    let raw = std::fs::read_to_string(file).map_err(|err| format!("{place}: {err}"))?;
    let spec = FlowSpec::parse(&raw).map_err(|err| format!("{place}: {err}"))?;
    let report = driver::run(&spec, out).map_err(|err| format!("{place}: {err}"))?;
    let json = serde_json::to_string_pretty(&report).map_err(|err| err.to_string())?;
    std::fs::write(out.join("report.json"), json).map_err(|err| err.to_string())
}
