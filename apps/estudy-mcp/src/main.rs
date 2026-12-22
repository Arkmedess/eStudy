//! Servidor MCP do eStudy por `stdio`: somente leitura, sem porta de rede.
//!
//! Uso: `estudy-mcp [--data-dir PASTA]`. Sem a opção, lê o mesmo banco do aplicativo.

mod protocol;

use estudy_domain::{ClockPort, SystemClock};
use std::io::{BufRead, Write};
use std::path::PathBuf;

use estudy_app::{AppPaths, open_read_only};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let data_dir = match args.next().as_deref() {
        Some("--data-dir") => args.next().map(PathBuf::from),
        _ => None,
    };
    let db_path = AppPaths::resolve(data_dir.as_deref())?.db_path();
    let open = || open_read_only(&db_path);

    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let today = SystemClock.now().date_naive();
        if let Some(reply) = protocol::respond(&line?, today, &open) {
            writeln!(out, "{reply}")?;
            out.flush()?;
        }
    }
    Ok(())
}
