//! Leitura e gravação das finanças, e os estados da tela para captura.

use chrono::Utc;
use estudy_storage::SqliteFinanceRepository;
use estudy_ui::{AppMessage, EstudyApp, FinanceMessage, FinanceState, FinanceTab};
use rusqlite::Connection;

use crate::DesktopShell;

/// O que está no banco; um banco que não responde abre a tela vazia, sem gravar nada por cima.
pub fn read(conn: &Connection) -> FinanceState {
    let book = SqliteFinanceRepository::load(conn).unwrap_or_else(|err| {
        tracing::warn!(target: "estudy.desktop", error = %err, "finanças não carregadas");
        estudy_domain::MoneyBook::default()
    });
    FinanceState::with_book(book)
}

impl DesktopShell {
    /// O que não coube agora volta para a fila e tenta de novo na próxima mudança.
    pub(crate) fn persist_money(&mut self) {
        let changes = self.app.finance_state.take_changes();
        let Some(conn) = self.conn.as_mut().filter(|_| !changes.is_empty()) else {
            return;
        };
        if let Err(err) = SqliteFinanceRepository::save(conn, &changes, Utc::now()) {
            tracing::warn!(target: "estudy.desktop", error = %err, "finanças não gravadas");
            self.app.finance_state.put_back(changes);
            self.app.status_banner = Some("Não consegui gravar o lançamento.".to_string());
        }
    }
}

/// Estados de Finanças para captura (`--subview finance-*`).
pub fn apply_subview(app: &mut EstudyApp, subview: &str) {
    let today = chrono::Local::now().date_naive();
    app.finance_state = FinanceState::sample(today);
    let mut send = |message| app.update(AppMessage::Finance(message));
    match subview {
        "finance-ledger" => {
            send(FinanceMessage::Typed("Padaria 12,40".to_string()));
            send(FinanceMessage::Add);
        }
        "finance-new" => send(FinanceMessage::Add),
        "finance-plan" => send(FinanceMessage::SetTab(FinanceTab::Plan)),
        "finance-past" => send(FinanceMessage::StepMonth(-1)),
        "finance-hidden" => send(FinanceMessage::ToggleValues),
        "finance-password" => {
            app.lock.has_password = true;
            app.finance_state.hidden = true;
            app.update(AppMessage::Finance(FinanceMessage::ToggleValues));
        }
        "finance-empty" => app.finance_state = FinanceState::default(),
        _ => {}
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::ShellMessage;
    use crate::data_desk::tests::sandbox_shell;
    use estudy_ui::{LockField, LockMessage, Secret};

    fn send(shell: &mut DesktopShell, message: FinanceMessage) {
        let _ = shell.update(ShellMessage::App(AppMessage::Finance(message)));
    }

    fn lock(shell: &mut DesktopShell, message: LockMessage) {
        let _ = shell.update(ShellMessage::App(AppMessage::Lock(message)));
    }

    fn typed(shell: &mut DesktopShell, field: LockField, text: &str) {
        lock(
            shell,
            LockMessage::Typed(field, Secret::new(text.to_string())),
        );
    }

    #[test]
    fn entries_and_the_closed_eye_survive_reopening() {
        let (dir, mut shell) = sandbox_shell();
        assert!(shell.app.finance_state.book.is_empty());
        send(&mut shell, FinanceMessage::Typed("Mercado 84,90".into()));
        send(&mut shell, FinanceMessage::Add);
        send(&mut shell, FinanceMessage::ToggleValues);
        let book = shell.app.finance_state.book.clone();
        drop(shell);

        let mut shell = DesktopShell::boot_from(Some(&dir), None);
        assert_eq!(shell.app.finance_state.book, book);
        assert!(shell.app.finance_state.hidden);

        let id = book.entries[0].id;
        send(&mut shell, FinanceMessage::Select(id));
        send(&mut shell, FinanceMessage::DeleteDraft);
        let undo = ShellMessage::App(AppMessage::UndoLastAction);
        let _ = shell.update(undo);
        drop(shell);
        let shell = DesktopShell::boot_from(Some(&dir), None);
        assert_eq!(shell.app.finance_state.book, book);
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn hiding_is_free_and_showing_asks_for_the_password() {
        let (dir, mut shell) = sandbox_shell();
        send(&mut shell, FinanceMessage::ToggleValues);
        send(&mut shell, FinanceMessage::ToggleValues);
        assert!(!shell.app.finance_state.hidden, "sem senha, abre direto");

        lock(&mut shell, LockMessage::Lock);
        typed(&mut shell, LockField::New, "abacate");
        typed(&mut shell, LockField::Again, "abacate");
        lock(&mut shell, LockMessage::Confirm);
        send(&mut shell, FinanceMessage::ToggleValues);
        assert!(shell.app.finance_state.hidden && shell.app.lock.prompt.is_none());

        send(&mut shell, FinanceMessage::ToggleValues);
        typed(&mut shell, LockField::Current, "errada");
        lock(&mut shell, LockMessage::Confirm);
        assert!(shell.app.finance_state.hidden);
        typed(&mut shell, LockField::Current, "abacate");
        lock(&mut shell, LockMessage::Confirm);
        assert!(!shell.app.finance_state.hidden);
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }
}
