//! Cenários do benchmark (`--medir foco|movimento|recife|carta|fliperama|aurora`): põem o app em uso sem ninguém na frente.

use std::ffi::OsString;
use std::sync::LazyLock;
use std::time::Duration;

use estudy_ui::features::focus::FocusMessage;
use estudy_ui::{AppMessage, ProjectsMessage, ShopMessage};

use crate::ShellMessage;

/// Baixo o bastante para medir o som sem incomodar.
const QUIET: u8 = 1;

/// Cenário desta execução, lido uma vez.
pub static LOAD: LazyLock<Option<Load>> = LazyLock::new(|| requested(std::env::args_os()));

/// O que o app faz sozinho enquanto é medido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Load {
    /// Bloco de foco correndo, com som.
    Focus,
    /// Ponteiro andando sem parar: a tela inteira é refeita a cada quadro.
    Pointer,
    /// Início com um conjunto da Loja em prova: a paisagem se mexe nos primeiros 5 segundos.
    Scene(&'static str),
}

/// Cenário pedido. Exige `--data-dir`: medir não pode mexer nos dados da pessoa.
fn requested(args: impl IntoIterator<Item = OsString>) -> Option<Load> {
    let args: Vec<_> = args.into_iter().collect();
    if !args.iter().any(|arg| arg == "--data-dir") {
        return None;
    }
    let at = args.iter().position(|arg| arg == "--medir")?;
    match args.get(at + 1)?.to_str()? {
        "foco" => Some(Load::Focus),
        "movimento" => Some(Load::Pointer),
        "recife" => Some(Load::Scene("conjunto_aquario")),
        "carta" => Some(Load::Scene("conjunto_navegacao")),
        "fliperama" => Some(Load::Scene("conjunto_fliperama")),
        "aurora" => Some(Load::Scene("conjunto_boreal")),
        _ => None,
    }
}

impl Load {
    /// Mensagens enviadas ao abrir.
    pub fn start(self) -> Vec<AppMessage> {
        match self {
            Self::Focus => vec![
                AppMessage::Focus(FocusMessage::SetVolumePercent(QUIET)),
                AppMessage::Focus(FocusMessage::Start),
            ],
            Self::Pointer => Vec::new(),
            Self::Scene(set) => vec![AppMessage::Shop(ShopMessage::Try(set))],
        }
    }

    /// Mensagens que se repetem durante a medição.
    pub fn subscription(self) -> iced::Subscription<ShellMessage> {
        match self {
            Self::Focus | Self::Scene(_) => iced::Subscription::none(),
            Self::Pointer => iced::time::every(Duration::from_millis(16)).map(|_| {
                ShellMessage::App(AppMessage::Projects(ProjectsMessage::CursorMoved(
                    400.0, 400.0,
                )))
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(args: &[&str]) -> Option<Load> {
        requested(args.iter().map(OsString::from))
    }

    #[test]
    fn a_measure_never_runs_on_the_real_data() {
        assert_eq!(ask(&["--medir", "foco"]), None);
        assert_eq!(
            ask(&["--data-dir", "/x", "--medir", "foco"]),
            Some(Load::Focus)
        );
        assert_eq!(ask(&["--data-dir", "/x", "--medir"]), None);
    }

    #[test]
    fn every_measured_scene_is_a_set_of_the_shop() {
        for name in ["recife", "carta", "fliperama", "aurora"] {
            let load = ask(&["--data-dir", "/x", "--medir", name]);
            let known = |key| estudy_domain::SETS.iter().any(|set| set.key == key);
            assert!(
                matches!(load, Some(Load::Scene(key)) if known(key)),
                "{name}"
            );
        }
    }
}
