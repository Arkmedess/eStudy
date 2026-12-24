//! Ligação com os agentes de IA em pastas de mentira.

#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use estudy_app::{Agent, ConnectError, Link, Places, Server};
use serde_json::{Value, json};

struct Computer {
    dir: tempfile::TempDir,
}

impl Computer {
    fn new() -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
        }
    }

    fn places(&self) -> Places {
        let home = self.dir.path();
        Places::new(home, &home.join(".config"), vec![home.join("bin")])
    }

    fn write(&self, file: &str, text: &str) -> PathBuf {
        let path = self.dir.path().join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        path
    }
}

fn server() -> Server {
    Server::new(Path::new("/opt/estudy/estudy-mcp"), None)
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn connecting_keeps_everything_else_in_the_file() {
    let computer = Computer::new();
    let before = r#"{"zeta":1,"mcpServers":{"github":{"command":"gh","env":{"T":"x"}}},"alfa":2}"#;
    let file = computer.write(".gemini/config/mcp_config.json", before);
    let places = computer.places();
    let agent = Agent::Antigravity;
    assert_eq!(agent.link(&places, &server()), Link::Ready);

    agent.connect(&places, &server()).unwrap();
    agent.connect(&places, &server()).unwrap();
    assert_eq!(agent.link(&places, &server()), Link::Connected);
    let after = read(&file);
    assert_eq!(after["mcpServers"]["github"]["env"]["T"], "x");
    assert_eq!(
        after["mcpServers"]["estudy"],
        json!({"command": "/opt/estudy/estudy-mcp", "args": []})
    );
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.find("zeta") < text.find("alfa"), "a ordem mudou");
    let saved = file.with_file_name("mcp_config.json.antes-do-estudy");
    assert_eq!(std::fs::read_to_string(saved).unwrap(), before);

    agent.disconnect(&places).unwrap();
    assert_eq!(read(&file), serde_json::from_str::<Value>(before).unwrap());
}

#[test]
fn an_agent_without_a_file_yet_gets_one() {
    let computer = Computer::new();
    let places = computer.places();
    let refused = Agent::Cursor.connect(&places, &server());
    assert!(matches!(refused, Err(ConnectError::Missing("Cursor"))));

    std::fs::create_dir_all(computer.dir.path().join(".cursor")).unwrap();
    let custom = Server::new(Path::new("/x/estudy-mcp"), Some(Path::new("/dados")));
    Agent::Cursor.connect(&places, &custom).unwrap();
    let entry = &read(&computer.dir.path().join(".cursor/mcp.json"))["mcpServers"]["estudy"];
    assert_eq!(entry["args"], json!(["--data-dir", "/dados"]));
}

#[test]
fn a_file_with_comments_is_left_alone() {
    let computer = Computer::new();
    let before = "{ // meus servidores\n \"mcpServers\": {} }";
    let file = computer.write(".copilot/mcp-config.json", before);
    let refused = Agent::Copilot.connect(&computer.places(), &server());
    assert!(matches!(refused, Err(ConnectError::Unreadable(_))));
    assert_eq!(std::fs::read_to_string(file).unwrap(), before);
}

#[test]
fn the_antigravity_folder_does_not_count_as_gemini_cli() {
    let computer = Computer::new();
    computer.write(".gemini/config/mcp_config.json", "{}");
    let places = computer.places();
    assert_eq!(Agent::Gemini.link(&places, &server()), Link::Missing);
    computer.write(".gemini/settings.json", "{}");
    assert_eq!(Agent::Gemini.link(&places, &server()), Link::Ready);
}

#[cfg(unix)]
#[test]
fn secrets_stay_private_and_shortcuts_stay_shortcuts() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let computer = Computer::new();
    let real = computer.write("dotfiles/mcp.json", r#"{"mcpServers":{}}"#);
    std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o600)).unwrap();
    let link = computer.dir.path().join(".cursor/mcp.json");
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    symlink(&real, &link).unwrap();

    Agent::Cursor
        .connect(&computer.places(), &server())
        .unwrap();
    assert!(link.is_symlink());
    let mode = std::fs::metadata(&real).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[cfg(unix)]
#[test]
fn agents_with_their_own_command_are_asked_through_it() {
    use std::os::unix::fs::PermissionsExt;
    let computer = Computer::new();
    let log = computer.dir.path().join("pedidos");
    let script = format!("#!/bin/sh\necho \"$@\" >> {}\n", log.display());
    for name in ["bin/claude", "bin/codex"] {
        let program = computer.write(name, &script);
        std::fs::set_permissions(program, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let places = computer.places();
    Agent::ClaudeCode.connect(&places, &server()).unwrap();
    Agent::Codex.connect(&places, &server()).unwrap();
    let asked = std::fs::read_to_string(log).unwrap();
    assert!(asked.contains("mcp add --scope user estudy -- /opt/estudy/estudy-mcp\n"));
    assert!(asked.contains("mcp add estudy -- /opt/estudy/estudy-mcp\n"));

    computer.write(
        ".codex/config.toml",
        "[mcp_servers.estudy]\ncommand = \"/opt/estudy/estudy-mcp\"\n[outro]\nx = 1\n",
    );
    assert_eq!(Agent::Codex.link(&places, &server()), Link::Connected);
}

#[test]
fn every_agent_has_a_command_line_name() {
    for agent in Agent::ALL {
        assert_eq!(Agent::find(agent.id()), Some(agent));
    }
    assert!(server().config_text().contains("\"mcpServers\""));
}
