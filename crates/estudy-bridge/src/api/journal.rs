//! Registro do app: o que a parte em Dart conta e o arquivo para mandar a quem ajuda.

use super::{Core, Failure, FailureKind};

/// Maior texto aceito em um registro.
const LONGEST: usize = 600;

impl Core {
    /// Anota a tela aberta.
    pub fn note_screen(&self, screen: String) {
        tracing::info!(target: "estudy.phone", screen = short(&screen), "tela aberta");
    }

    /// Anota uma falha da parte em Dart: o tipo do erro e onde foi, nunca a mensagem, que pode
    /// trazer o texto da pessoa.
    pub fn note_failure(&self, kind: String, place: String) {
        tracing::error!(target: "estudy.phone", kind = short(&kind), place = short(&place), "falha na tela");
    }

    /// Junta o registro dos últimos dias em um arquivo e diz onde ele ficou.
    pub fn journal_file(&self) -> Result<String, Failure> {
        let folder = self.paths.logs_dir();
        let file = folder.join("estudy-registro.txt");
        crate::journal::text(&folder)
            .and_then(|text| std::fs::write(&file, text))
            .map_err(|err| Failure {
                kind: FailureKind::Storage,
                message: format!("registro: {err}"),
            })?;
        Ok(file.to_string_lossy().into_owned())
    }
}

fn short(text: &str) -> String {
    text.chars().take(LONGEST).collect()
}
