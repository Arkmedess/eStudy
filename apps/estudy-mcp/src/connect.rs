//! `conectar`, `desconectar` e `config`: ligam este servidor aos agentes do computador.

use estudy_app::{Agent, Link, Places, Server};
use std::fmt::Write as _;
use std::path::Path;

/// O que fazer com os agentes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// Mostrar o que há no computador.
    List,
    /// Mostrar o trecho para colar em qualquer agente.
    Config,
    /// Ligar um agente.
    Connect(Agent),
    /// Ligar todos os encontrados.
    ConnectAll,
    /// Desligar um agente.
    Disconnect(Agent),
}

impl Order {
    /// Lê o comando e o agente; `None` se não for um comando daqui.
    pub fn parse(command: &str, agent: Option<&str>) -> Option<Result<Self, String>> {
        let find = |id: &str| Agent::find(id).ok_or_else(|| unknown(id));
        Some(match (command, agent) {
            ("conectar", None) => Ok(Self::List),
            ("conectar", Some("todos")) => Ok(Self::ConnectAll),
            ("conectar", Some(id)) => find(id).map(Self::Connect),
            ("desconectar", Some(id)) => find(id).map(Self::Disconnect),
            ("desconectar", None) => Err("diga qual agente desconectar".to_string()),
            ("config", None) => Ok(Self::Config),
            ("config", Some(extra)) => Err(format!("opção desconhecida: {extra}")),
            _ => return None,
        })
    }

    /// Cumpre a ordem e devolve o que mostrar.
    pub fn run(self, data_dir: Option<&Path>) -> Result<String, Box<dyn std::error::Error>> {
        let places = Places::of_this_computer().ok_or("não encontrei a sua pasta pessoal")?;
        // O agente pode abrir o servidor de outra pasta: o caminho vai inteiro.
        let data_dir = data_dir.map(std::path::absolute).transpose()?;
        let server = Server::new(&std::env::current_exe()?, data_dir.as_deref());
        self.apply(&places, &server)
    }

    fn apply(self, places: &Places, server: &Server) -> Result<String, Box<dyn std::error::Error>> {
        match self {
            Self::List => Ok(list(places, server)),
            Self::Config => Ok(server.config_text()),
            Self::Connect(agent) => {
                agent.connect(places, server)?;
                Ok(format!(
                    "{} conectado. Abra o agente de novo para ele achar o eStudy.",
                    agent.label()
                ))
            }
            Self::ConnectAll => connect_all(places, server),
            Self::Disconnect(agent) => {
                agent.disconnect(places)?;
                Ok(format!("{} desconectado.", agent.label()))
            }
        }
    }
}

fn unknown(id: &str) -> String {
    let known: Vec<&str> = Agent::ALL.iter().map(|agent| agent.id()).collect();
    format!("agente desconhecido: {id}. Conheço: {}", known.join(", "))
}

fn list(places: &Places, server: &Server) -> String {
    let mut text = String::new();
    for agent in Agent::ALL {
        let state = match agent.link(places, server) {
            Link::Missing => "não encontrado",
            Link::Ready => "pronto para conectar",
            Link::Connected => "conectado",
        };
        let _ = writeln!(text, "  {:<16}{:<16}{state}", agent.id(), agent.label());
    }
    text.push_str("\nPara ligar: estudy-mcp conectar NOME (ou “todos”)\n");
    text.push_str("Outro agente: estudy-mcp config mostra o trecho para colar");
    text
}

/// Um agente que recusa não impede os outros; no fim, a recusa ainda conta como erro.
fn connect_all(places: &Places, server: &Server) -> Result<String, Box<dyn std::error::Error>> {
    let found: Vec<Agent> = Agent::ALL
        .into_iter()
        .filter(|agent| agent.link(places, server) != Link::Missing)
        .collect();
    if found.is_empty() {
        return Err("nenhum agente encontrado; use “estudy-mcp config” e cole no seu".into());
    }
    let (mut done, mut problems) = (Vec::new(), Vec::new());
    for agent in found {
        match agent.connect(places, server) {
            Ok(()) => done.push(agent.label()),
            Err(err) => problems.push(format!("{}: {err}", agent.label())),
        }
    }
    let done = format!("Conectados: {}", done.join(", "));
    if problems.is_empty() {
        return Ok(format!("{done}. Abra cada agente de novo."));
    }
    Err(format!("{done}\n{}", problems.join("\n")).into())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn commands_are_read_and_wrong_names_explained() {
        let parse = |command, agent| Order::parse(command, agent);
        assert_eq!(parse("conectar", None), Some(Ok(Order::List)));
        assert_eq!(
            parse("conectar", Some("antigravity")),
            Some(Ok(Order::Connect(Agent::Antigravity)))
        );
        assert_eq!(
            parse("conectar", Some("todos")),
            Some(Ok(Order::ConnectAll))
        );
        assert!(matches!(parse("desconectar", None), Some(Err(_))));
        let wrong = parse("conectar", Some("nada")).unwrap().unwrap_err();
        assert!(wrong.contains("antigravity"));
        assert_eq!(parse("--data-dir", None), None);
    }

    #[test]
    fn connecting_everything_only_touches_the_agents_found() {
        let home = std::env::temp_dir().join(format!("estudy_conectar_{}", std::process::id()));
        std::fs::create_dir_all(home.join(".gemini/config")).unwrap();
        let places = Places::new(&home, &home.join(".config"), Vec::new());
        let server = Server::new(Path::new("/opt/estudy-mcp"), None);
        let done = Order::ConnectAll.apply(&places, &server).unwrap();
        assert!(done.contains("Antigravity") && !done.contains("Cursor"));
        assert!(!home.join(".cursor").exists());
        let listed = Order::List.apply(&places, &server).unwrap();
        assert!(listed.lines().next().unwrap().ends_with(" conectado"));
        std::fs::remove_dir_all(home).unwrap();
    }
}
