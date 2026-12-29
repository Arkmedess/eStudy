//! Servidor MCP do eStudy por `stdio`, sem porta de rede.
//!
//! Consulta sempre; grava somente se a pessoa liberou em Ajustes › Agentes.

mod connect;
mod protocol;
mod tools;
mod views;

use connect::Order;
use estudy_app::AppPaths;
use estudy_domain::{ClockPort, SystemClock};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const HELP: &str = "\
Uso: estudy-mcp [COMANDO] [--data-dir PASTA]

  conectar             mostra os agentes deste computador
  conectar NOME        liga um agente ao eStudy (ou “todos”)
  desconectar NOME     desliga um agente
  config               mostra o trecho para colar em qualquer outro agente

Sem comando, é o servidor MCP que os agentes abrem: recebe um pedido JSON-RPC por
linha na entrada padrão. Sem --data-dir, usa o mesmo banco do aplicativo.

  --data-dir PASTA     pasta dos dados
  --version            mostra a versão
  --help               mostra esta ajuda";

#[derive(Debug, PartialEq, Eq)]
enum Start {
    Serve(Option<PathBuf>),
    Agents(Order, Option<PathBuf>),
    Print(String),
}

fn parse(args: impl Iterator<Item = String>) -> Result<Start, String> {
    let mut args = args.peekable();
    let mut data_dir = None;
    let mut order = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--data-dir" => {
                let dir = args.next().ok_or("--data-dir precisa de uma pasta")?;
                data_dir = Some(PathBuf::from(dir));
            }
            "--version" | "-V" => {
                return Ok(Start::Print(format!(
                    "estudy-mcp {}",
                    env!("CARGO_PKG_VERSION")
                )));
            }
            "--help" | "-h" => return Ok(Start::Print(HELP.to_string())),
            other => {
                let agent = args.next_if(|next| !next.starts_with('-'));
                let known = Order::parse(other, agent.as_deref()).filter(|_| order.is_none());
                order = Some(known.ok_or_else(|| format!("opção desconhecida: {other}"))??);
            }
        }
    }
    Ok(match order {
        Some(order) => Start::Agents(order, data_dir),
        None => Start::Serve(data_dir),
    })
}

fn serve(data_dir: Option<&Path>) -> Result<(), Box<dyn std::error::Error>> {
    let db_path = AppPaths::resolve(data_dir)?.db_path();
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        if let Some(reply) = protocol::respond(&line?, SystemClock.now(), &db_path) {
            writeln!(out, "{reply}")?;
            out.flush()?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let started = match parse(std::env::args().skip(1)) {
        Ok(Start::Print(text)) => writeln!(std::io::stdout(), "{text}").map_err(Into::into),
        Ok(Start::Agents(order, data_dir)) => order
            .run(data_dir.as_deref())
            .and_then(|text| Ok(writeln!(std::io::stdout(), "{text}")?)),
        Ok(Start::Serve(data_dir)) => serve(data_dir.as_deref()),
        Err(problem) => {
            eprintln!("{problem}\n\n{HELP}");
            return ExitCode::from(2);
        }
    };
    match started {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("estudy-mcp: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_options_are_refused_instead_of_opening_the_real_database() {
        let start = |args: &[&str]| parse(args.iter().map(ToString::to_string));
        assert_eq!(start(&[]), Ok(Start::Serve(None)));
        assert_eq!(
            start(&["--data-dir", "/x"]),
            Ok(Start::Serve(Some(PathBuf::from("/x"))))
        );
        assert!(start(&["--datadir", "/x"]).is_err());
        assert!(start(&["--data-dir"]).is_err());
        assert!(matches!(start(&["--help"]), Ok(Start::Print(_))));
        assert!(start(&["conetar"]).is_err());
        assert_eq!(
            start(&["conectar", "--data-dir", "/x"]),
            Ok(Start::Agents(Order::List, Some(PathBuf::from("/x"))))
        );
    }
}
