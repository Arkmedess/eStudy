//! Procura, liga e desliga os agentes de IA deste computador.

use estudy_app::{Agent, Link, Places, Server};
use estudy_storage::AppPaths;
use estudy_ui::{AgentApp, EstudyApp};
use std::path::Path;

use crate::{DesktopShell, ShellMessage, updates};

/// O servidor MCP que veio junto do app, apontando para os dados em uso.
fn server(paths: &AppPaths) -> Server {
    let name = format!("estudy-mcp{}", std::env::consts::EXE_SUFFIX);
    let beside = updates::app_file()
        .and_then(Path::parent)
        .map(|dir| dir.join(&name))
        .filter(|path| path.is_file());
    let usual = AppPaths::resolve(None).is_ok_and(|usual| usual.data_dir == paths.data_dir);
    let data_dir = std::path::absolute(&paths.data_dir).ok();
    Server::new(
        &beside.unwrap_or_else(|| name.into()),
        data_dir.as_deref().filter(|_| !usual),
    )
}

/// Preenche a lista da aba `Agentes`.
fn look(app: &mut EstudyApp, places: &Places, server: &Server) {
    let agents = &mut app.settings_state.agents;
    (agents.found, agents.missing) = (Vec::new(), Vec::new());
    for agent in Agent::ALL {
        match agent.link(places, server) {
            Link::Missing => agents.missing.push(agent.label()),
            link => agents.found.push(AgentApp {
                id: agent.id(),
                name: agent.label(),
                connected: link == Link::Connected,
            }),
        }
    }
}

/// O programa do agente pode demorar: a troca corre em segundo plano.
pub fn link_agent(id: &str, on: bool, paths: &AppPaths) -> iced::Task<ShellMessage> {
    let (Some(agent), Some(places)) = (Agent::find(id), Places::of_this_computer()) else {
        return iced::Task::none();
    };
    let server = server(paths);
    iced::Task::perform(
        async move {
            let done = if on {
                agent.connect(&places, &server)
            } else {
                agent.disconnect(&places)
            };
            let name = agent.label();
            done.map(|()| {
                if on {
                    format!("{name} conectado. Abra-o de novo para ele achar o eStudy.")
                } else {
                    format!("{name} desconectado.")
                }
            })
            .map_err(|err| format!("Nada mudou: {err}."))
        },
        ShellMessage::AgentLinked,
    )
}

impl DesktopShell {
    pub(crate) fn find_agents(&mut self, paths: &AppPaths) {
        if let Some(places) = Places::of_this_computer() {
            look(&mut self.app, &places, &server(paths));
        }
    }

    pub(crate) fn agent_linked(&mut self, result: Result<String, String>) {
        if let Err(problem) = &result {
            tracing::warn!(target: "estudy.desktop", problem, "agente não foi ligado");
        }
        self.app.status_banner = Some(result.unwrap_or_else(|problem| problem));
        if let Some(paths) = self.app_paths.clone() {
            self.find_agents(&paths);
        }
    }

    pub(crate) fn copy_agent_config(&mut self, paths: &AppPaths) -> iced::Task<ShellMessage> {
        self.app.status_banner =
            Some("Configuração copiada. Cole nos servidores MCP do agente.".to_string());
        iced::clipboard::write(server(paths).config_text())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::data_desk::tests::sandbox_shell;

    #[test]
    fn the_tab_tells_found_agents_from_missing_ones() {
        let (dir, mut shell) = sandbox_shell();
        std::fs::create_dir_all(dir.join(".cursor")).unwrap();
        let places = Places::new(&dir, &dir.join(".config"), Vec::new());
        let server = Server::new(Path::new("/opt/estudy-mcp"), None);
        look(&mut shell.app, &places, &server);
        let agents = &shell.app.settings_state.agents;
        assert_eq!(agents.found.len(), 1);
        assert!(!agents.found[0].connected);
        assert!(agents.missing.contains(&"Antigravity"));

        Agent::Cursor.connect(&places, &server).unwrap();
        look(&mut shell.app, &places, &server);
        assert!(shell.app.settings_state.agents.found[0].connected);
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }
}
