//! Contagem do que entrou no banco e do que não entrou: falha nunca passa calada.

use estudy_domain::{EntityId, FocusDetails, FocusSessionDraft};
use estudy_storage::StorageError;
use estudy_ui::{BookshelfDirtyBatch, EstudyApp, StudiesDirtyBatch};

/// Itens mudados e itens apagados.
type Changed = (Vec<EntityId>, Vec<EntityId>);

/// O que mudou na tela e ainda não está no banco.
pub struct Unsaved {
    pub projects: Vec<EntityId>,
    pub tasks: Vec<EntityId>,
    pub deleted_tasks: Vec<EntityId>,
    pub events: Changed,
    pub habits: Changed,
    pub notes: Changed,
    pub studies: StudiesDirtyBatch,
    pub books: BookshelfDirtyBatch,
    pub blocks: Vec<FocusSessionDraft>,
    pub details: Vec<FocusDetails>,
}

impl Unsaved {
    pub fn take(app: &mut EstudyApp) -> Self {
        let (projects, tasks) = app.projects_state.take_dirty();
        Self {
            projects,
            tasks,
            deleted_tasks: app.projects_state.take_deleted_tasks(),
            events: (
                app.calendar_state.take_dirty_events(),
                app.calendar_state.take_deleted_events(),
            ),
            habits: app.habits_state.take_dirty(),
            notes: app.second_brain_state.take_dirty(),
            studies: app.studies_state.take_dirty(),
            books: app.bookshelf_state.take_dirty(),
            blocks: app.focus_state.take_pending_sessions(),
            details: std::mem::take(&mut app.focus_state.pending_details),
        }
    }

    pub fn is_empty(&self) -> bool {
        let none = |(changed, deleted): &Changed| changed.is_empty() && deleted.is_empty();
        self.projects.is_empty()
            && self.tasks.is_empty()
            && self.deleted_tasks.is_empty()
            && none(&self.events)
            && none(&self.habits)
            && none(&self.notes)
            && self.studies.is_empty()
            && self.books.is_empty()
            && self.blocks.is_empty()
            && self.details.is_empty()
    }

    /// Volta para a fila o que o banco recusou, menos o foco. Gravar de novo o que já entrou não
    /// muda nada, então não é preciso separar um do outro.
    pub fn put_back(self, app: &mut EstudyApp) {
        app.projects_state
            .put_back(&self.projects, &self.tasks, &self.deleted_tasks);
        app.calendar_state.put_back(&self.events.0, &self.events.1);
        app.habits_state.put_back(&self.habits.0, &self.habits.1);
        app.second_brain_state
            .put_back(&self.notes.0, &self.notes.1);
        app.studies_state.put_back(self.studies);
        app.bookshelf_state.put_back(self.books);
    }
}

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

        // Com o banco de volta, a tarefa entra na gravação seguinte.
        let conn = shell.conn.as_ref().unwrap();
        conn.execute_batch("DROP TRIGGER cheio").unwrap();
        shell.persist_dirty_changes();
        let conn = shell.conn.as_ref().unwrap();
        let tasks = estudy_storage::SqliteProjectRepository::list_tasks(conn).unwrap();
        assert!(tasks.iter().any(|task| task.title == "Ler capítulo 3"));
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
