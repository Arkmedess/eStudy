//! Pedidos ao Google pelo `curl`.
//!
//! As credenciais vão pela entrada padrão: na linha de comando, qualquer programa as leria.

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

/// Por que um pedido não deu certo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// Sem rede ou servidor fora: tentar depois resolve.
    Offline,
    /// O Google não aceita mais a autorização.
    SignedOut,
    /// Outra resposta, com o código HTTP.
    Status(u16),
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Offline => f.write_str("Sem internet agora"),
            Self::SignedOut => f.write_str("Entre de novo no Google"),
            Self::Status(code) => write!(f, "O Google respondeu com o erro {code}"),
        }
    }
}

/// Um pedido HTTP.
#[derive(Default)]
pub struct Request<'a> {
    pub method: &'a str,
    pub url: &'a str,
    pub token: Option<&'a str>,
    /// Tipo do corpo e o arquivo com ele.
    pub body: Option<(&'a str, &'a Path)>,
    /// Campos de formulário.
    pub form: &'a [(&'a str, &'a str)],
}

/// Aspas e barras têm significado no arquivo de configuração do `curl`.
fn quoted(text: &str) -> String {
    let safe: String = text.chars().filter(|c| !c.is_control()).collect();
    format!("\"{}\"", safe.replace('\\', "\\\\").replace('"', "\\\""))
}

fn config(request: &Request<'_>) -> String {
    let mut lines = vec![
        format!("url = {}", quoted(request.url)),
        format!("request = {}", quoted(request.method)),
        "silent".to_string(),
        "max-time = 60".to_string(),
        "connect-timeout = 10".to_string(),
        "max-filesize = 100000000".to_string(),
        "write-out = \"%{http_code}\"".to_string(),
    ];
    if let Some(token) = request.token {
        lines.push(format!(
            "header = {}",
            quoted(&format!("Authorization: Bearer {token}"))
        ));
    }
    if let Some((kind, file)) = request.body {
        lines.push(format!(
            "header = {}",
            quoted(&format!("Content-Type: {kind}"))
        ));
        lines.push(format!(
            "data-binary = {}",
            quoted(&format!("@{}", file.display()))
        ));
    }
    for (name, value) in request.form {
        lines.push(format!(
            "data-urlencode = {}",
            quoted(&format!("{name}={value}"))
        ));
    }
    lines.join("\n")
}

/// Faz o pedido e devolve o corpo da resposta.
pub fn send(request: &Request<'_>) -> Result<Vec<u8>, Refusal> {
    let mut child = Command::new("curl")
        .args(["--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| Refusal::Offline)?;
    if let Some(mut input) = child.stdin.take() {
        input
            .write_all(config(request).as_bytes())
            .map_err(|_| Refusal::Offline)?;
    }
    let output = child.wait_with_output().map_err(|_| Refusal::Offline)?;
    let mut body = output.stdout;
    let code = body.split_off(body.len().saturating_sub(3));
    let code: u16 = std::str::from_utf8(&code)
        .ok()
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    match code {
        200..=299 if output.status.success() => Ok(body),
        0 => Err(Refusal::Offline),
        401 => Err(Refusal::SignedOut),
        code => Err(Refusal::Status(code)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_cannot_add_options_to_the_request() {
        let text = config(&Request {
            method: "POST",
            url: "https://exemplo",
            token: Some("a\"b\nurl = \"https://outro"),
            ..Request::default()
        });
        assert_eq!(
            text.lines().filter(|line| line.starts_with("url")).count(),
            1
        );
        assert!(text.contains("Bearer a\\\"burl = \\\"https://outro"));
    }
}
