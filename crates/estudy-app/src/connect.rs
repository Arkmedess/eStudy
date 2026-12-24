//! Liga o servidor MCP aos agentes de IA instalados, sem mexer no resto da configuração deles.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Map, Value, json};

/// Nome com que o servidor aparece em cada agente.
const NAME: &str = "estudy";
/// Cópia da configuração como estava antes da primeira ligação.
const SAVED_AS: &str = "antes-do-estudy";

/// Agente que o eStudy sabe configurar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Agent {
    /// Antigravity, no editor e no terminal (`agy`).
    Antigravity,
    /// Claude Code.
    ClaudeCode,
    /// Claude no computador.
    ClaudeDesktop,
    /// Codex.
    Codex,
    /// Copilot, no VS Code e no terminal.
    Copilot,
    /// Cursor.
    Cursor,
    /// Devin, antes Windsurf.
    Devin,
    /// Gemini CLI.
    Gemini,
}

/// Como o agente aprende um servidor novo.
enum Way {
    /// Arquivo JSON com `mcpServers`.
    File(PathBuf),
    /// Comando próprio; o arquivo só é lido.
    Program(&'static str, PathBuf),
}

/// Situação de um agente neste computador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    /// Não encontrado.
    Missing,
    /// Encontrado e ainda sem o eStudy.
    Ready,
    /// Já usa este servidor.
    Connected,
}

/// Por que a ligação não foi feita. Nada é gravado em caso de erro.
#[derive(Debug, thiserror::Error)]
pub enum ConnectError {
    /// O agente não está neste computador.
    #[error("{0} não foi encontrado neste computador")]
    Missing(&'static str),
    /// O arquivo tem comentários ou está quebrado: mexer nele poderia estragar.
    #[error("não consegui ler {0}; use “Copiar configuração” e cole lá")]
    Unreadable(String),
    /// Leitura ou gravação recusada.
    #[error("não consegui gravar {0}: {1}")]
    Io(String, std::io::Error),
    /// O programa do agente recusou.
    #[error("{0} recusou: {1}")]
    Refused(&'static str, String),
}

/// Pastas em que os agentes guardam a configuração.
#[derive(Debug, Clone)]
pub struct Places {
    home: PathBuf,
    config: PathBuf,
    programs: Vec<PathBuf>,
}

/// Como abrir o servidor MCP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Server {
    command: String,
    args: Vec<String>,
}

impl Agent {
    /// Todos, em ordem alfabética.
    pub const ALL: [Self; 8] = [
        Self::Antigravity,
        Self::ClaudeCode,
        Self::ClaudeDesktop,
        Self::Codex,
        Self::Copilot,
        Self::Cursor,
        Self::Devin,
        Self::Gemini,
    ];

    /// Nome exibido.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Antigravity => "Antigravity",
            Self::ClaudeCode => "Claude Code",
            Self::ClaudeDesktop => "Claude Desktop",
            Self::Codex => "Codex",
            Self::Copilot => "Copilot",
            Self::Cursor => "Cursor",
            Self::Devin => "Devin",
            Self::Gemini => "Gemini CLI",
        }
    }

    /// Nome usado na linha de comando.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Antigravity => "antigravity",
            Self::ClaudeCode => "claude",
            Self::ClaudeDesktop => "claude-desktop",
            Self::Codex => "codex",
            Self::Copilot => "copilot",
            Self::Cursor => "cursor",
            Self::Devin => "devin",
            Self::Gemini => "gemini",
        }
    }

    /// Agente com este nome de linha de comando.
    #[must_use]
    pub fn find(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|agent| agent.id() == id)
    }

    fn way(self, places: &Places) -> Way {
        let Places { home, config, .. } = places;
        match self {
            Self::Antigravity => Way::File(home.join(".gemini/config/mcp_config.json")),
            Self::ClaudeCode => Way::Program("claude", home.join(".claude.json")),
            Self::ClaudeDesktop => Way::File(config.join("Claude/claude_desktop_config.json")),
            Self::Codex => Way::Program("codex", home.join(".codex/config.toml")),
            Self::Copilot => Way::File(home.join(".copilot/mcp-config.json")),
            Self::Cursor => Way::File(home.join(".cursor/mcp.json")),
            Self::Devin => Way::File(config.join("devin/mcp_config.json")),
            Self::Gemini => Way::File(home.join(".gemini/settings.json")),
        }
    }

    /// Como o agente está neste computador.
    #[must_use]
    pub fn link(self, places: &Places, server: &Server) -> Link {
        let (found, connected) = match self.way(places) {
            Way::File(file) => {
                let folder = file.parent().is_some_and(Path::is_dir);
                // A pasta do Gemini CLI também é a do Antigravity: só o arquivo prova que ele existe.
                let found = file.is_file() || (folder && self != Self::Gemini);
                (found, names_server_in_json(&file, server))
            }
            Way::Program(program, file) => {
                let connected = if self == Self::Codex {
                    names_server_in_toml(&file, server)
                } else {
                    names_server_in_json(&file, server)
                };
                (places.program(program).is_some(), connected)
            }
        };
        match (found, connected) {
            (false, _) => Link::Missing,
            (true, true) => Link::Connected,
            (true, false) => Link::Ready,
        }
    }

    /// Registra o servidor no agente; repetir só acerta o caminho.
    pub fn connect(self, places: &Places, server: &Server) -> Result<(), ConnectError> {
        if self.link(places, server) == Link::Missing {
            return Err(ConnectError::Missing(self.label()));
        }
        match self.way(places) {
            Way::File(file) => edit(&file, |servers| {
                servers.insert(NAME.to_string(), server.entry(self));
            }),
            Way::Program(program, _) => {
                // Registro antigo, com outro caminho, impediria o novo; sem ele, a recusa não importa.
                let _ = self.forget_by_command(places, program);
                let scope: &[&str] = if self == Self::ClaudeCode {
                    &["mcp", "add", "--scope", "user", NAME, "--"]
                } else {
                    &["mcp", "add", NAME, "--"]
                };
                let mut args: Vec<&str> = scope.to_vec();
                args.push(&server.command);
                args.extend(server.args.iter().map(String::as_str));
                self.run(places, program, &args)
            }
        }
    }

    /// Tira o servidor do agente.
    pub fn disconnect(self, places: &Places) -> Result<(), ConnectError> {
        match self.way(places) {
            Way::File(file) if file.is_file() => edit(&file, |servers| {
                servers.shift_remove(NAME);
            }),
            Way::File(_) => Ok(()),
            Way::Program(program, _) => self.forget_by_command(places, program),
        }
    }

    fn forget_by_command(self, places: &Places, program: &'static str) -> Result<(), ConnectError> {
        let args: &[&str] = if self == Self::ClaudeCode {
            &["mcp", "remove", "--scope", "user", NAME]
        } else {
            &["mcp", "remove", NAME]
        };
        self.run(places, program, args)
    }

    fn run(self, places: &Places, program: &str, args: &[&str]) -> Result<(), ConnectError> {
        let label = self.label();
        let path = places
            .program(program)
            .ok_or(ConnectError::Missing(label))?;
        let output = Command::new(path)
            .args(args)
            .current_dir(&places.home)
            .output()
            .map_err(|err| ConnectError::Refused(label, err.to_string()))?;
        if output.status.success() {
            return Ok(());
        }
        let why = String::from_utf8_lossy(&output.stderr);
        let first = why.lines().next().unwrap_or("sem explicação").to_string();
        Err(ConnectError::Refused(label, first))
    }
}

impl Places {
    /// As pastas da pessoa que está usando o computador.
    #[must_use]
    pub fn of_this_computer() -> Option<Self> {
        let dirs = directories::BaseDirs::new()?;
        let path = std::env::var_os("PATH").unwrap_or_default();
        let mut programs: Vec<PathBuf> = std::env::split_paths(&path).collect();
        // Aberto pelo menu do sistema, o app pode não ter esta pasta no PATH.
        programs.push(dirs.home_dir().join(".local/bin"));
        Some(Self::new(dirs.home_dir(), dirs.config_dir(), programs))
    }

    /// Pastas escolhidas, para testes e capturas.
    #[must_use]
    pub fn new(home: &Path, config: &Path, programs: Vec<PathBuf>) -> Self {
        Self {
            home: home.to_path_buf(),
            config: config.to_path_buf(),
            programs,
        }
    }

    fn program(&self, name: &str) -> Option<PathBuf> {
        let names = [
            name.to_string(),
            format!("{name}.exe"),
            format!("{name}.cmd"),
        ];
        let mut files = self
            .programs
            .iter()
            .flat_map(|dir| names.iter().map(move |name| dir.join(name)));
        files.find(|file| file.is_file())
    }
}

impl Server {
    /// Servidor neste caminho; `data_dir` só quando a pasta de dados não é a padrão.
    #[must_use]
    pub fn new(command: &Path, data_dir: Option<&Path>) -> Self {
        let args = data_dir.map_or_else(Vec::new, |dir| {
            vec!["--data-dir".to_string(), dir.display().to_string()]
        });
        Self {
            command: command.display().to_string(),
            args,
        }
    }

    fn entry(&self, agent: Agent) -> Value {
        let mut entry = json!({ "command": self.command, "args": self.args });
        if agent == Agent::Copilot {
            entry["type"] = json!("stdio");
            entry["tools"] = json!(["*"]);
        }
        entry
    }

    /// Trecho de configuração que quase todo agente aceita.
    #[must_use]
    pub fn config_text(&self) -> String {
        let entry = json!({ "command": self.command, "args": self.args });
        let config = json!({ "mcpServers": { NAME: entry } });
        serde_json::to_string_pretty(&config).unwrap_or_default()
    }
}

fn names_server_in_json(file: &Path, server: &Server) -> bool {
    let read = std::fs::read_to_string(file).ok();
    let config = read.and_then(|text| serde_json::from_str::<Value>(&text).ok());
    config.is_some_and(|config| {
        let entry = &config["mcpServers"][NAME];
        entry["command"] == json!(server.command) && entry["disabled"] != json!(true)
    })
}

fn names_server_in_toml(file: &Path, server: &Server) -> bool {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let section = text.split(&format!("[mcp_servers.{NAME}]")).nth(1);
    let body = section.and_then(|rest| rest.split("\n[").next());
    body.is_some_and(|body| body.contains(&json!(server.command).to_string()))
}

/// Muda só `mcpServers`: o resto do arquivo, a ordem e as permissões continuam como estavam.
fn edit(file: &Path, change: impl FnOnce(&mut Map<String, Value>)) -> Result<(), ConnectError> {
    let shown = file.display().to_string();
    let io = |err| ConnectError::Io(shown.clone(), err);
    let unreadable = || ConnectError::Unreadable(shown.clone());
    // Configuração guardada por atalho (dotfiles) continua sendo um atalho.
    let target = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
    let text = match std::fs::read_to_string(&target) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(err) => return Err(io(err)),
    };
    let mut config: Value = if text.trim().is_empty() {
        json!({})
    } else {
        serde_json::from_str(&text).map_err(|_| unreadable())?
    };
    let root = config.as_object_mut().ok_or_else(unreadable)?;
    let servers = root.entry("mcpServers").or_insert_with(|| json!({}));
    change(servers.as_object_mut().ok_or_else(unreadable)?);

    let new = with_suffix(&target, "estudy-novo");
    if !text.is_empty() {
        let saved = with_suffix(&target, SAVED_AS);
        if !saved.exists() {
            std::fs::copy(&target, saved).map_err(io)?;
        }
        // A cópia leva as permissões: o arquivo pode ter chaves de outros servidores.
        std::fs::copy(&target, &new).map_err(io)?;
    }
    let mut text = serde_json::to_string_pretty(&config).map_err(|_| unreadable())?;
    text.push('\n');
    std::fs::write(&new, text).map_err(io)?;
    std::fs::rename(&new, &target).map_err(io)
}

fn with_suffix(file: &Path, suffix: &str) -> PathBuf {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    file.with_file_name(format!("{name}.{suffix}"))
}
