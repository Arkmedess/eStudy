//! Confere e guarda a senha pedida pelo app.

use chrono::Utc;
use estudy_app::{AppError, PasswordLock};
use estudy_storage::{AppPaths, StorageError, open_existing};
use estudy_ui::{AppMessage, LockAnswer, LockMessage, LockPrompt, LockRequest};
use rusqlite::Connection;
use std::path::Path;

use crate::DesktopShell;

fn answer(conn: &Connection, request: &LockRequest) -> Result<LockAnswer, AppError> {
    let now = Utc::now();
    let knows = PasswordLock::check(conn, request.current.reveal())?;
    match request.prompt {
        // Criar por cima de uma senha existente seria trocá-la sem saber a atual.
        LockPrompt::Create if PasswordLock::is_set(conn)? => return Ok(LockAnswer::Wrong),
        LockPrompt::Create => {}
        _ if !knows => return Ok(LockAnswer::Wrong),
        LockPrompt::Open
        | LockPrompt::AllowWrites
        | LockPrompt::RevealValues
        | LockPrompt::Change => {}
        LockPrompt::Remove => PasswordLock::keep(conn, None, now)?,
    }
    if matches!(request.prompt, LockPrompt::Create | LockPrompt::Change) {
        PasswordLock::set(conn, request.new.reveal(), now)?;
    }
    Ok(LockAnswer::Accepted)
}

/// Na dúvida, há senha: um erro de leitura não pode abrir o que ela protege.
pub fn has_password(read: Result<bool, StorageError>) -> bool {
    read.unwrap_or_else(|err| {
        tracing::error!(target: "estudy.lock", error = %err, "não deu para saber se há senha");
        true
    })
}

impl DesktopShell {
    pub(crate) fn run_lock_request(&mut self, request: &LockRequest) {
        let answer = match self.conn.as_ref().map(|conn| answer(conn, request)) {
            Some(Ok(answer)) => answer,
            Some(Err(AppError::Invalid(why))) => LockAnswer::Failed(why),
            Some(Err(err)) => LockAnswer::Failed(format!("Não consegui conferir: {err}")),
            None => LockAnswer::Failed("O banco não está aberto.".to_string()),
        };
        self.app
            .update(AppMessage::Lock(LockMessage::Answered(answer)));
        self.persist_preferences();
    }

    /// Com senha cadastrada, o app abre coberto.
    pub(crate) fn lock_if_protected(&mut self) {
        let lock = &self.app.lock;
        if lock.has_password && lock.prompt.is_none() {
            self.app.update(AppMessage::Lock(LockMessage::Lock));
        }
    }
}

/// Saída para quem esqueceu: tira a senha sem mexer nos dados.
pub fn forget_password(data_dir: Option<&Path>) -> Result<&'static str, StorageError> {
    let conn = open_existing(&AppPaths::resolve(data_dir)?.db_path())?;
    if !PasswordLock::is_set(&conn)? {
        return Ok("Não há senha cadastrada.");
    }
    PasswordLock::keep(&conn, None, Utc::now())?;
    Ok("Senha removida. Seus dados continuam como estavam.")
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::ShellMessage;
    use crate::data_desk::tests::sandbox_shell;
    use estudy_ui::{AppRoute, LockField, Secret, SettingsMessage};

    #[test]
    fn an_unreadable_password_keeps_the_app_covered() {
        assert!(has_password(Err(StorageError::UnavailableProjectDirs)));
        assert!(!has_password(Ok(false)));
    }

    fn send(shell: &mut DesktopShell, message: AppMessage) {
        let _ = shell.update(ShellMessage::App(message));
    }

    fn fill(shell: &mut DesktopShell, texts: &[(LockField, &str)]) {
        for (field, text) in texts {
            let text = Secret::new((*text).to_string());
            send(shell, AppMessage::Lock(LockMessage::Typed(*field, text)));
        }
        send(shell, AppMessage::Lock(LockMessage::Confirm));
    }

    #[test]
    fn the_password_covers_the_app_and_guards_what_it_protects() {
        let (dir, mut shell) = sandbox_shell();
        send(
            &mut shell,
            AppMessage::Settings(SettingsMessage::CreatePassword),
        );
        fill(
            &mut shell,
            &[(LockField::New, "abc"), (LockField::Again, "abc")],
        );
        assert!(shell.app.lock.problem.is_some(), "curta demais");
        fill(
            &mut shell,
            &[(LockField::New, "abacate"), (LockField::Again, "abacate")],
        );
        assert!(shell.app.lock.has_password && shell.app.lock.prompt.is_none());

        let writes = |on| AppMessage::Settings(SettingsMessage::SetAgentWrites(on));
        send(&mut shell, writes(true));
        assert!(!shell.app.settings_state.agents.may_write);
        fill(&mut shell, &[(LockField::Current, "errada")]);
        assert!(!shell.app.settings_state.agents.may_write);
        fill(&mut shell, &[(LockField::Current, "abacate")]);
        assert!(shell.app.settings_state.agents.may_write);
        send(&mut shell, writes(false));
        assert!(!shell.app.settings_state.agents.may_write);
        drop(shell);

        let mut shell = DesktopShell::boot_from(Some(&dir), None);
        assert!(shell.app.lock.is_locked());
        send(&mut shell, AppMessage::Navigate(AppRoute::Studies));
        assert_eq!(shell.app.route, AppRoute::Home);
        fill(&mut shell, &[(LockField::Current, "abacate")]);
        assert!(!shell.app.lock.is_locked());
        drop(shell);

        assert!(forget_password(Some(&dir)).unwrap().contains("removida"));
        let shell = DesktopShell::boot_from(Some(&dir), None);
        assert!(!shell.app.lock.is_locked());
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn restoring_a_copy_keeps_the_password_of_today() {
        use estudy_ui::DataRequest;
        let (dir, mut shell) = sandbox_shell();
        let data = |request| AppMessage::Settings(SettingsMessage::Data(request));
        send(&mut shell, data(DataRequest::CopyNow));
        send(&mut shell, AppMessage::Lock(LockMessage::Lock));
        fill(
            &mut shell,
            &[(LockField::New, "abacate"), (LockField::Again, "abacate")],
        );
        let copy = shell.app.settings_state.copies[0].path.clone();
        send(&mut shell, data(DataRequest::Restore(copy)));
        assert!(shell.app.lock.has_password && !shell.app.lock.is_locked());
        drop(shell);
        let shell = DesktopShell::boot_from(Some(&dir), None);
        assert!(shell.app.lock.is_locked());
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }
}
