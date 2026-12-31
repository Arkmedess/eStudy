//! O que outros programas gravam no banco com o app aberto: hoje, os agentes pelo MCP.

use chrono::{Datelike as _, NaiveDate};
use estudy_domain::{ClockPort, SystemClock};
use estudy_storage::{
    AgentAction, AgentOutcome, SqliteAgentLogRepository, SqliteBookshelfRepository,
    SqliteCalendarRepository, SqliteFocusRepository, SqliteHabitsRepository,
    SqliteProjectRepository, SqliteSecondBrainRepository, SqliteStudiesRepository, StorageError,
    data_version, open_read_only,
};
use estudy_ui::{AgentEntry, EstudyApp};
use iced::futures::Stream;
use iced::futures::channel::mpsc;
use rusqlite::Connection;
use serde_json::Value;
use std::path::PathBuf;
use std::time::Duration;

use crate::{DesktopShell, ShellMessage, data_desk};

/// Pedidos mostrados em Ajustes.
const SHOWN: u32 = 3;
const PAUSE: Duration = Duration::from_secs(1);

/// Avisa quando o banco muda. Quem confere é uma linha à parte: parado, o app não redesenha.
pub fn watch(db_path: PathBuf) -> iced::Subscription<ShellMessage> {
    iced::Subscription::run_with(db_path, |path| touches(path.clone()))
}

fn touches(db_path: PathBuf) -> impl Stream<Item = ShellMessage> {
    let (mut sender, receiver) = mpsc::channel(1);
    std::thread::spawn(move || {
        let Ok(conn) = open_read_only(&db_path) else {
            return;
        };
        let mut seen = data_version(&conn).ok();
        while !sender.is_closed() {
            std::thread::sleep(PAUSE);
            let version = data_version(&conn).ok();
            // Aviso que não coube na fila é repetido na volta seguinte.
            if version != seen && sender.try_send(ShellMessage::DatabaseTouched).is_ok() {
                seen = version;
            }
        }
    });
    receiver
}

/// Preenche a lista de pedidos de agentes em Ajustes.
pub fn show_agent_log(conn: &Connection, app: &mut EstudyApp) {
    let today = SystemClock.now().date_naive();
    app.settings_state.agents.log = SqliteAgentLogRepository::recent(conn, SHOWN)
        .unwrap_or_default()
        .iter()
        .map(|action| entry(action, today))
        .collect();
}

fn entry(action: &AgentAction, today: NaiveDate) -> AgentEntry {
    let outcome = match action.outcome {
        AgentOutcome::Done => "Feito",
        AgentOutcome::Denied => "Não liberado",
        AgentOutcome::Failed => "Não deu certo",
    };
    let when = data_desk::when(action.at.naive_utc(), today);
    AgentEntry {
        what: in_words(action),
        detail: format!("{outcome} · {when}"),
    }
}

/// O pedido em uma linha, sem dizer se foi atendido.
fn in_words(action: &AgentAction) -> String {
    let args: Value = serde_json::from_str(&action.args_json).unwrap_or_default();
    let text = |key: &str| args[key].as_str();
    let what = match action.tool.as_str() {
        "tarefa_criar" => "Nova tarefa",
        "tarefa_atualizar" if text("situacao") == Some("concluida") => "Tarefa concluída",
        "tarefa_atualizar" => "Mudança na tarefa",
        "habito_marcar" => "Hábito",
        "compromisso_criar" => "Novo compromisso",
        "revisao_criar" => "Revisão marcada",
        "anotacao_criar" => "Nova anotação",
        "cartoes_criar" => {
            let subject = text("materia").unwrap_or("Estudos");
            return format!("Cartões em {subject}: {}", args["cartoes"]);
        }
        other => other,
    };
    match text("titulo").or_else(|| text("assunto")) {
        Some(title) => format!("{what}: {title}"),
        None => what.to_string(),
    }
}

/// Troca só as listas; o que a pessoa está digitando ou com aberto fica como está.
fn reload_lists(conn: &Connection, app: &mut EstudyApp) -> Result<(), StorageError> {
    let projects = SqliteProjectRepository::list_projects(conn)?;
    let tasks = SqliteProjectRepository::list_tasks(conn)?;
    let events = SqliteCalendarRepository::list_events(conn)?;
    let habits = SqliteHabitsRepository::list_habits(conn)?;
    let notes = SqliteSecondBrainRepository::list_notes(conn)?;
    let studies = SqliteStudiesRepository::load_all(conn)?;

    app.projects_state.projects = projects;
    app.projects_state.tasks = tasks;
    app.calendar_state.events = events;
    app.habits_state.habits = habits;
    app.second_brain_state.refresh_notes(notes);
    let state = &mut app.studies_state;
    state.subjects = studies.subjects;
    state.reviews = studies.reviews;
    state.flashcards = studies.flashcards;
    state.error_notes = studies.error_notes;
    state.sessions = studies.sessions;
    state.load_topics(studies.topics);
    Ok(())
}

/// O que os agentes não mudam, mas outro aparelho muda: estante, foco e jardim.
pub fn reload_rest(conn: &Connection, app: &mut EstudyApp) {
    let today = SystemClock.now().date_naive();
    let shelf = SqliteBookshelfRepository::load_all(conn, today.year());
    let blocks = SqliteFocusRepository::garden_blocks(conn);
    let minutes = SqliteFocusRepository::today_focus_minutes(conn, today);
    match (shelf, blocks, minutes) {
        (Ok(shelf), Ok(blocks), Ok(minutes)) => {
            let state = &mut app.bookshelf_state;
            let open = (state.selected_book_id, state.last_read_book_id);
            state.logs = shelf.logs;
            state.load_from_parts(
                shelf.books,
                shelf.shelves,
                shelf.annual_goal_books,
                today.year(),
            );
            let has = |id| state.books.iter().any(|book| Some(book.id) == id);
            if has(open.0) && has(open.1) {
                (state.selected_book_id, state.last_read_book_id) = open;
            }
            app.garden_state.blocks = blocks;
            app.focus_state.today_focused_minutes = minutes;
        }
        (Err(err), ..) | (_, Err(err), _) | (.., Err(err)) => {
            tracing::warn!(target: "estudy.desktop", error = %err, "mudança externa não carregada");
        }
    }
}

impl DesktopShell {
    /// Traz para a tela o que outro programa gravou.
    pub(crate) fn show_outside_changes(&mut self) {
        let version = self.conn.as_ref().and_then(|conn| data_version(conn).ok());
        // As gravações do próprio app não mudam a versão vista por esta conexão.
        if version.is_none() || version == self.seen_version {
            return;
        }
        self.seen_version = version;
        // O que está na tela e ainda não foi gravado vai antes, para não se perder.
        self.app.projects_state.flush_deferred();
        self.persist_dirty_changes();
        let Some(conn) = &self.conn else {
            return;
        };
        if let Err(err) = reload_lists(conn, &mut self.app) {
            tracing::warn!(target: "estudy.desktop", error = %err, "mudança externa não carregada");
            return;
        }
        let before = self.app.settings_state.agents.log.first().cloned();
        show_agent_log(conn, &mut self.app);
        let newest = SqliteAgentLogRepository::recent(conn, 1).unwrap_or_default();
        if let Some(action) = newest.first()
            && action.outcome == AgentOutcome::Done
            && self.app.settings_state.agents.log.first() != before.as_ref()
        {
            self.app.status_banner = Some(format!("Pelo agente · {}", in_words(action)));
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::data_desk::tests::sandbox_shell;
    use chrono::Utc;
    use estudy_domain::{CalendarEvent, EntityId, Task};
    use estudy_storage::open_existing;
    use estudy_ui::{
        AppMessage, CalendarState, ProjectsMessage, ProjectsState, SecondBrainMessage,
    };
    use iced::futures::StreamExt;

    fn action(tool: &str, args: &str, outcome: AgentOutcome) -> AgentAction {
        AgentAction {
            tool: tool.to_string(),
            args_json: args.to_string(),
            outcome,
            problem: None,
            at: Utc::now(),
        }
    }

    fn sample_task(title: &str) -> Task {
        let now = Utc::now();
        let mut task = ProjectsState::sample(now.date_naive(), now).tasks.remove(0);
        task.id = EntityId::new_v7();
        task.title = title.to_string();
        task.project_links.clear();
        task.checklist.clear();
        task
    }

    #[test]
    fn what_an_agent_writes_appears_without_losing_what_is_being_typed() {
        let (dir, mut shell) = sandbox_shell();
        let mine = sample_task("Minha");
        SqliteProjectRepository::save_task(shell.conn.as_mut().unwrap(), &mine, None).unwrap();
        shell.app.projects_state.tasks = vec![mine.clone()];
        let _ = shell.update(ShellMessage::App(AppMessage::Projects(
            ProjectsMessage::QuickTaskTitleChanged("em digitação".to_string()),
        )));

        // Só o próprio app gravou: nada muda na tela.
        shell.app.projects_state.tasks[0].title = "Só na tela".to_string();
        let _ = shell.update(ShellMessage::DatabaseTouched);
        assert_eq!(shell.app.projects_state.tasks[0].title, "Só na tela");

        let path = shell.app_paths.as_ref().unwrap().db_path();
        let mut agent = open_existing(&path).unwrap();
        let theirs = sample_task("Do agente");
        SqliteProjectRepository::save_task(&mut agent, &theirs, None).unwrap();
        let event = CalendarEvent {
            id: EntityId::new_v7(),
            title: "Dentista".to_string(),
            ..CalendarState::sample(Utc::now().date_naive(), Utc::now(), &[])
                .events
                .remove(0)
        };
        let event = CalendarEvent {
            project_id: None,
            ..event
        };
        SqliteCalendarRepository::save_event(&mut agent, &event, None).unwrap();
        let log = action(
            "tarefa_criar",
            r#"{"titulo":"Do agente"}"#,
            AgentOutcome::Done,
        );
        SqliteAgentLogRepository::record(&agent, &log).unwrap();
        let _ = shell.update(ShellMessage::DatabaseTouched);

        let app = &shell.app;
        let mut titles: Vec<_> = app.projects_state.tasks.iter().map(|t| &t.title).collect();
        titles.sort();
        assert_eq!(titles, ["Do agente", "Minha"]);
        assert_eq!(app.calendar_state.events.len(), 1);
        assert_eq!(app.projects_state.quick_task_title, "em digitação");
        assert_eq!(
            app.status_banner.as_deref(),
            Some("Pelo agente · Nova tarefa: Do agente")
        );
        assert_eq!(app.settings_state.agents.log.len(), 1);
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_open_note_and_an_emptied_list_follow_the_other_device() {
        let (dir, mut shell) = sandbox_shell();
        let send = |shell: &mut DesktopShell, message| {
            let _ = shell.update(ShellMessage::App(AppMessage::SecondBrain(message)));
        };
        send(
            &mut shell,
            SecondBrainMessage::QuickCaptureNote("Resumo".to_string()),
        );
        let task = sample_task("Única");
        SqliteProjectRepository::save_task(shell.conn.as_mut().unwrap(), &task, None).unwrap();
        shell.app.projects_state.tasks = vec![task];

        let path = shell.app_paths.as_ref().unwrap().db_path();
        let phone = open_existing(&path).unwrap();
        phone
            .execute_batch(
                "UPDATE notes SET body_md = 'do celular';
                 UPDATE tasks SET deleted_at = '2026-01-01T00:00:00Z';",
            )
            .unwrap();
        let _ = shell.update(ShellMessage::DatabaseTouched);
        assert_eq!(shell.app.projects_state.tasks.len(), 0);

        // Clicar no texto não pode trazer o antigo de volta.
        let click =
            iced::widget::text_editor::Action::Move(iced::widget::text_editor::Motion::DocumentEnd);
        send(&mut shell, SecondBrainMessage::BodyEditorAction(click));
        let typed =
            iced::widget::text_editor::Action::Edit(iced::widget::text_editor::Edit::Insert('!'));
        send(&mut shell, SecondBrainMessage::BodyEditorAction(typed));
        shell.persist_dirty_changes();
        let body: String = phone
            .query_row("SELECT body_md FROM notes", [], |row| row.get(0))
            .unwrap();
        assert_eq!(body, "do celular!");
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_watcher_speaks_only_after_a_write() {
        let (dir, shell) = sandbox_shell();
        let path = shell.app_paths.as_ref().unwrap().db_path();
        let mut stream = Box::pin(touches(path.clone()));
        std::thread::sleep(PAUSE * 2);
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(stream.as_mut().poll_next(&mut context).is_pending());

        let agent = open_existing(&path).unwrap();
        let log = action("tarefa_criar", "{}", AgentOutcome::Denied);
        SqliteAgentLogRepository::record(&agent, &log).unwrap();
        let heard = iced::futures::executor::block_on(stream.next());
        assert!(matches!(heard, Some(ShellMessage::DatabaseTouched)));
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn requests_are_told_in_words() {
        for (tool, args, words) in [
            (
                "tarefa_atualizar",
                r#"{"id":"x","situacao":"concluida","titulo":"Prova"}"#,
                "Tarefa concluída: Prova",
            ),
            (
                "revisao_criar",
                r#"{"materia":"Cálculo","assunto":"Integrais"}"#,
                "Revisão marcada: Integrais",
            ),
            (
                "cartoes_criar",
                r#"{"materia":"Inglês","cartoes":12}"#,
                "Cartões em Inglês: 12",
            ),
            ("tarefa_criar", "{}", "Nova tarefa"),
        ] {
            assert_eq!(in_words(&action(tool, args, AgentOutcome::Done)), words);
        }
    }
}
