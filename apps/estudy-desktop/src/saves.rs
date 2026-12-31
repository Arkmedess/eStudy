//! Contagem do que entrou no banco e do que não entrou: falha nunca passa calada.

use estudy_storage::StorageError;

/// Resultado de uma rodada de gravação ou de leitura.
#[derive(Debug, Default)]
pub struct Tally {
    pub done: usize,
    pub failed: usize,
}

impl Tally {
    /// Conta uma gravação. `what` diz o tipo do item, nunca o conteúdo dele.
    pub fn save<T>(&mut self, what: &'static str, result: Result<T, StorageError>) -> Option<T> {
        self.count(what, "não gravado", result)
    }

    /// Conta uma leitura; o que não abriu volta vazio.
    pub fn load<T: Default>(&mut self, what: &'static str, result: Result<T, StorageError>) -> T {
        self.count(what, "não carregado", result)
            .unwrap_or_default()
    }

    fn count<T>(
        &mut self,
        what: &'static str,
        problem: &'static str,
        result: Result<T, StorageError>,
    ) -> Option<T> {
        match result {
            Ok(value) => {
                self.done += 1;
                Some(value)
            }
            Err(err) => {
                self.failed += 1;
                tracing::error!(target: "estudy.desktop", what, error = %err, "{problem}");
                None
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::ShellMessage;
    use crate::data_desk::tests::sandbox_shell;
    use estudy_ui::{AppMessage, ProjectsMessage};

    #[test]
    fn the_person_is_told_when_the_database_refuses_a_task() {
        let (dir, mut shell) = sandbox_shell();
        let refuse = "CREATE TRIGGER cheio BEFORE INSERT ON tasks
                      BEGIN SELECT RAISE(ABORT, 'disco cheio'); END";
        shell.conn.as_ref().unwrap().execute_batch(refuse).unwrap();
        for message in [
            ProjectsMessage::QuickTaskTitleChanged("Ler capítulo 3".to_string()),
            ProjectsMessage::CreateQuickTask,
        ] {
            let _ = shell.update(ShellMessage::App(AppMessage::Projects(message)));
        }
        shell.app.projects_state.flush_deferred();
        shell.persist_dirty_changes();
        assert_eq!(shell.app.status_banner.as_deref(), Some(crate::NOT_SAVED),);
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_person_is_told_when_a_table_does_not_open() {
        let (dir, shell) = sandbox_shell();
        let hide = "ALTER TABLE habits RENAME TO habits_fora";
        shell.conn.as_ref().unwrap().execute_batch(hide).unwrap();
        drop(shell);
        let shell = crate::DesktopShell::boot_from(Some(&dir), None);
        assert_eq!(shell.app.status_banner.as_deref(), Some(crate::NOT_LOADED));
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }
}
