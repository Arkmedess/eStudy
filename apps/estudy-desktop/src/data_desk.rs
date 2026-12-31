//! Cópias, exportação e restauração pedidas em Ajustes.

use chrono::{DateTime, Local, NaiveDate, Utc};
use estudy_app::{Connection, ExportService, PasswordLock};
use estudy_storage::{
    AppPaths, BackupFile, BackupKind, StorageError, auto_backup_due, create_backup, list_backups,
    open_read_only, restore_backup,
};
use estudy_ui::{AutoBackup, CopyEntry, DataRequest, EstudyApp};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{DesktopShell, ShellMessage, agents_desk, updates};

/// Cópias mostradas na tela; as outras continuam na pasta.
const SHOWN: usize = 12;

/// Preenche pasta e cópias.
pub fn refresh(app: &mut EstudyApp, paths: &AppPaths) {
    let today = Local::now().date_naive();
    crate::cloud::refresh(app, paths);
    let state = &mut app.settings_state;
    state.folder = paths.data_dir.display().to_string();
    state.copies = list_backups(&paths.backups_dir())
        .iter()
        .take(SHOWN)
        .map(|file| entry(file, today))
        .collect();
}

fn entry(file: &BackupFile, today: NaiveDate) -> CopyEntry {
    let origin = match file.kind {
        BackupKind::Manual => "feita por você",
        BackupKind::Auto => "automática",
        BackupKind::PreMigration => "antes de atualizar o app",
        BackupKind::PreRestore => "antes de restaurar",
        BackupKind::Brought => "trazida por você",
    };
    CopyEntry {
        path: file.path.display().to_string(),
        when: when(file.taken_at.with_timezone(&Local).naive_local(), today),
        detail: format!("{origin} · {}", size(file.bytes)),
    }
}

pub(crate) fn when(at: chrono::NaiveDateTime, today: NaiveDate) -> String {
    let hour = at.format("%H:%M");
    match (today - at.date()).num_days() {
        0 => format!("Hoje, {hour}"),
        1 => format!("Ontem, {hour}"),
        _ => format!("{}, {hour}", at.format("%d/%m/%Y")),
    }
}

fn size(bytes: u64) -> String {
    const KB: u64 = 1024;
    if bytes < KB * KB {
        return format!("{} KB", bytes.div_ceil(KB));
    }
    let tenths = bytes * 10 / (KB * KB);
    format!("{},{} MB", tenths / 10, tenths % 10)
}

/// Copia em segundo plano, por outra conexão, se já passou o intervalo.
pub fn auto_copy(paths: &AppPaths, every: AutoBackup) -> Option<iced::Task<ShellMessage>> {
    let every = chrono::Duration::days(every.days()?);
    let dir = paths.backups_dir();
    let now = Utc::now();
    if !auto_backup_due(&list_backups(&dir), every, now) {
        return None;
    }
    let db = paths.db_path();
    Some(iced::Task::perform(
        async move { copy_from_file(&db, &dir, now).map_err(|err| err.to_string()) },
        ShellMessage::AutoCopied,
    ))
}

fn copy_from_file(db: &Path, dir: &Path, now: DateTime<Utc>) -> Result<PathBuf, StorageError> {
    create_backup(&open_read_only(db)?, dir, BackupKind::Auto, now)
}

/// `estudy-2026-12-23.db`; se já houver um do dia, o nome leva também a hora.
fn export_path(dir: &Path, now: chrono::NaiveDateTime) -> PathBuf {
    let first = dir.join(format!("estudy-{}.db", now.date()));
    if first.exists() {
        dir.join(format!("estudy-{}.db", now.format("%Y-%m-%d-%Hh%Mm%S")))
    } else {
        first
    }
}

fn documents() -> Result<PathBuf, String> {
    let dirs = directories::UserDirs::new().ok_or("Não encontrei a pasta Documentos.")?;
    Ok(dirs.document_dir().unwrap_or(dirs.home_dir()).to_path_buf())
}

/// Grava as planilhas e as notas em uma pasta nova dentro de `parent`.
fn write_sheets(
    conn: &Connection,
    parent: &Path,
    now: chrono::NaiveDateTime,
) -> Result<PathBuf, String> {
    let files =
        ExportService::files(conn).map_err(|err| format!("Não consegui ler os dados: {err}"))?;
    if files.is_empty() {
        return Err("Ainda não há nada para exportar.".to_string());
    }
    let mut dir = parent.join(format!("eStudy {}", now.date()));
    if dir.exists() {
        dir = parent.join(format!("eStudy {}", now.format("%Y-%m-%d %Hh%Mm%S")));
    }
    let write = |file: &estudy_app::ExportedFile| {
        let path = dir.join(&file.path);
        std::fs::create_dir_all(path.parent().unwrap_or(&dir))?;
        std::fs::write(path, &file.text)
    };
    files
        .iter()
        .try_for_each(write)
        .map_err(|err| format!("Não consegui exportar: {err}"))?;
    Ok(dir)
}

/// Abre uma pasta ou um endereço no programa padrão do sistema.
pub(crate) fn open(target: &OsStr) -> std::io::Result<()> {
    let program = if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut child = Command::new(program).arg(target).spawn()?;
    // Quem abre sai logo; esperar evita um processo zumbi.
    std::thread::spawn(move || child.wait());
    Ok(())
}

impl DesktopShell {
    /// Atende o pedido de Ajustes e conta o resultado na faixa de aviso.
    pub(crate) fn run_data_request(&mut self, request: DataRequest) -> iced::Task<ShellMessage> {
        let Some(paths) = self.app_paths.clone() else {
            return iced::Task::none();
        };
        let outcome = match request {
            DataRequest::CopyNow => self.copy_now(&paths),
            DataRequest::Export => self.export(),
            DataRequest::ExportSheets => self.export_sheets(),
            DataRequest::Restore(path) => self.restore(Path::new(&path), &paths),
            DataRequest::OpenFolder => open(paths.backups_dir().as_os_str())
                .map(|()| None)
                .map_err(|err| format!("Não consegui abrir a pasta: {err}")),
            DataRequest::OpenVersionPage => open(self.version_page().as_ref())
                .map(|()| None)
                .map_err(|err| format!("Não consegui abrir o navegador: {err}")),
            DataRequest::FindAgents => {
                self.find_agents(&paths);
                return iced::Task::none();
            }
            DataRequest::LinkAgent { id, on } => return agents_desk::link_agent(id, on, &paths),
            DataRequest::CopyAgentConfig => return self.copy_agent_config(&paths),
            DataRequest::CloudConnect => return self.cloud_connect(),
            DataRequest::CloudUseCode => return self.cloud_use_code(),
            DataRequest::CloudSync => return self.cloud_sync(),
            DataRequest::CloudRetry => return self.cloud_retry(),
            DataRequest::CloudShowCode => {
                self.cloud_show_code();
                return iced::Task::none();
            }
            DataRequest::CloudLeave => {
                self.cloud_leave();
                return iced::Task::none();
            }
            DataRequest::CheckVersion => return self.check_version(),
            DataRequest::InstallVersion => return self.install_version(),
            DataRequest::Reopen => {
                updates::ask_reopen();
                return iced::window::oldest().and_then(iced::window::close);
            }
        };
        match outcome {
            Ok(None) => {}
            Ok(Some(done)) => self.app.status_banner = Some(done),
            Err(problem) => {
                tracing::warn!(target: "estudy.desktop", problem, "pedido de dados falhou");
                self.app.status_banner = Some(problem);
            }
        }
        refresh(&mut self.app, &paths);
        iced::Task::none()
    }

    fn copy_now(&mut self, paths: &AppPaths) -> Result<Option<String>, String> {
        self.persist_dirty_changes();
        let conn = self.conn.as_ref().ok_or("O banco não está aberto.")?;
        create_backup(conn, &paths.backups_dir(), BackupKind::Manual, Utc::now())
            .map(|_| Some("Cópia guardada.".to_string()))
            .map_err(|err| format!("Não consegui copiar: {err}"))
    }

    fn export(&mut self) -> Result<Option<String>, String> {
        self.persist_dirty_changes();
        let conn = self.conn.as_ref().ok_or("O banco não está aberto.")?;
        let target = export_path(&documents()?, Local::now().naive_local());
        estudy_storage::export_clean_snapshot(conn, &target)
            .map(|path| Some(format!("Exportado para {}", path.display())))
            .map_err(|err| format!("Não consegui exportar: {err}"))
    }

    fn export_sheets(&mut self) -> Result<Option<String>, String> {
        self.persist_dirty_changes();
        let conn = self.conn.as_ref().ok_or("O banco não está aberto.")?;
        write_sheets(conn, &documents()?, Local::now().naive_local())
            .map(|dir| Some(format!("Exportado para {}", dir.display())))
    }

    /// Troca o banco e remonta o app em cima dele, na mesma aba de Ajustes.
    fn restore(&mut self, source: &Path, paths: &AppPaths) -> Result<Option<String>, String> {
        self.persist_dirty_changes();
        let conn = self.conn.as_mut().ok_or("O banco não está aberto.")?;
        let password =
            PasswordLock::digest(conn).map_err(|err| format!("Nada foi trocado: {err}"))?;
        restore_backup(conn, source, &paths.backups_dir(), Utc::now())
            .map_err(|err| format!("Nada foi trocado: {err}"))?;
        // Uma cópia antiga não traz de volta uma senha esquecida nem tira a de hoje.
        PasswordLock::keep(conn, password.as_deref(), Utc::now())
            .map_err(|err| format!("Não consegui manter a senha: {err}"))?;
        self.reload()
            .map(|()| Some("Cópia restaurada.".to_string()))
            .map_err(|err| format!("Reabra o app para ver a cópia: {err}"))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(crate) mod tests {
    use super::*;
    use estudy_domain::EntityId;
    use estudy_ui::{AppMessage, AppRoute, SettingsMessage, SettingsTab};

    /// App aberto em um banco novo, em pasta própria do teste.
    pub(crate) fn sandbox_shell() -> (PathBuf, DesktopShell) {
        let dir = std::env::temp_dir().join(format!("estudy_data_{}", EntityId::new_v7()));
        let shell = DesktopShell::boot_from(Some(&dir), None);
        (dir, shell)
    }

    fn send(shell: &mut DesktopShell, message: SettingsMessage) {
        let _ = shell.update(ShellMessage::App(AppMessage::Settings(message)));
    }

    #[test]
    fn restoring_brings_back_what_was_there_and_keeps_a_way_back() {
        let (dir, mut shell) = sandbox_shell();
        send(&mut shell, SettingsMessage::NameChanged("Bia".to_string()));
        send(&mut shell, SettingsMessage::Data(DataRequest::CopyNow));
        assert_eq!(shell.app.settings_state.copies.len(), 1);

        send(
            &mut shell,
            SettingsMessage::NameChanged("Outra".to_string()),
        );
        let _ = shell.update(ShellMessage::App(AppMessage::Navigate(AppRoute::Settings)));
        send(&mut shell, SettingsMessage::SetTab(SettingsTab::Data));
        send(&mut shell, SettingsMessage::AskRestore(0));
        send(&mut shell, SettingsMessage::ConfirmRestore);

        assert_eq!(shell.app.display_name_draft, "Bia");
        assert_eq!(shell.app.route, AppRoute::Settings);
        assert_eq!(shell.app.settings_state.tab, SettingsTab::Data);
        let details: Vec<&str> = shell
            .app
            .settings_state
            .copies
            .iter()
            .map(|copy| copy.detail.split(" · ").next().unwrap())
            .collect();
        assert!(details.contains(&"antes de restaurar"), "{details:?}");
        drop(shell);

        let shell = DesktopShell::boot_from(Some(&dir), None);
        assert_eq!(shell.app.display_name_draft, "Bia");
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn closing_by_the_system_keeps_the_focused_minutes() {
        use estudy_ui::features::focus::FocusMessage;
        let (dir, mut shell) = sandbox_shell();
        for message in [FocusMessage::Start, FocusMessage::TickSeconds(5 * 60)] {
            shell.app.update(AppMessage::Focus(message));
        }
        // `Alt+F4` encerra o app sem mandar mensagem nenhuma.
        drop(shell);

        let shell = DesktopShell::boot_from(Some(&dir), None);
        assert_eq!(shell.app.focus_state.today_focused_minutes, 5);
        assert_eq!(shell.app.garden_state.blocks.len(), 1);
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_new_database_opens_without_sample_data() {
        let (dir, shell) = sandbox_shell();
        assert_eq!(shell.app.projects_state.tasks.len(), 0);
        assert_eq!(shell.app.projects_state.projects.len(), 0);
        assert_eq!(shell.app.calendar_state.events.len(), 0);
        assert_eq!(shell.app.second_brain_state.notes.len(), 0);
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn sheets_go_to_a_new_folder_each_time() {
        use estudy_app::{NewNote, NotesService};
        let (dir, shell) = sandbox_shell();
        let conn = shell.conn.as_ref().unwrap();
        let now = Local::now().naive_local();
        assert!(write_sheets(conn, &dir, now).is_err());

        let note = NewNote {
            title: "Grafos".to_string(),
            body_md: "texto".to_string(),
            tags: Vec::new(),
        };
        NotesService::create(conn, &note, Utc::now()).unwrap();
        let first = write_sheets(conn, &dir, now).unwrap();
        let second = write_sheets(conn, &dir, now).unwrap();
        assert_ne!(first, second);
        assert!(first.join("notas/Grafos.md").is_file());
        assert!(second.join("notas/Grafos.md").is_file());
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn copies_are_described_in_words() {
        let day = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
        let at = |d: u32| {
            NaiveDate::from_ymd_opt(2026, 12, d)
                .unwrap()
                .and_hms_opt(9, 5, 0)
                .unwrap()
        };
        assert_eq!(when(at(23), day), "Hoje, 09:05");
        assert_eq!(when(at(22), day), "Ontem, 09:05");
        assert_eq!(when(at(1), day), "01/12/2026, 09:05");
        assert_eq!(size(500 * 1024), "500 KB");
        assert_eq!(size(1024 * 1024 * 3 / 2), "1,5 MB");
    }
}
