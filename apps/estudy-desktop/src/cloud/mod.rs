//! Vínculo com o celular pela pasta do eStudy no Google Drive.
//!
//! Tudo roda em segundo plano, por outra conexão com o banco. Sem internet o app funciona
//! igual: a troca espera a próxima vez.

mod drive;
mod google;
mod web;

use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::{DateTime, Local, Utc};
use estudy_app::{
    AppError, AppPaths, Connection, Merged, Profile, RecoveryCode, SyncIdentity, SyncService,
    open_existing,
};
use estudy_ui::{CloudStage, EstudyApp};

use crate::app_prefs::{self, AppPrefs};
use crate::{DesktopShell, ShellMessage, data_desk, finance_desk, outside, wallet_desk};
use drive::Drive;
use google::{Account, Client};
use web::Refusal;

/// Intervalo entre as trocas com o app aberto.
pub const EVERY: Duration = Duration::from_secs(300);
/// Depois de abrir, para não disputar com a primeira tela.
const AFTER_OPENING: Duration = Duration::from_secs(4);
/// Nome deste aparelho. O do sistema costuma ter o nome da pessoa.
const NAME: &str = "Computador";

/// O que uma ida à nuvem devolve para a tela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Trocou os dados; diz se algo mudou aqui.
    Synced { changed: bool },
    /// A conta já tem dados, e este aparelho não tem a chave.
    NeedsCode,
    /// A chave digitada não serve.
    WrongCode(String),
    /// Não deu certo.
    Failed(String),
}

/// Onde ficam a autorização e a chave, fora do banco.
#[derive(Debug, Clone)]
struct Places {
    account: PathBuf,
    identity: PathBuf,
    db: PathBuf,
    scratch: PathBuf,
}

impl Places {
    fn of(paths: &AppPaths) -> Self {
        Self {
            account: paths.data_dir.join("google.json"),
            identity: paths.data_dir.join("sync.json"),
            db: paths.db_path(),
            scratch: paths.data_dir.clone(),
        }
    }
}

/// Problema em palavras para a tela. Quem está sem internet não precisa de detalhe.
#[derive(Debug, PartialEq, Eq)]
struct Problem(String);

impl From<Refusal> for Problem {
    fn from(refusal: Refusal) -> Self {
        Self(refusal.to_string())
    }
}

impl From<AppError> for Problem {
    fn from(err: AppError) -> Self {
        Self(err.to_string())
    }
}

impl From<estudy_storage::StorageError> for Problem {
    fn from(err: estudy_storage::StorageError) -> Self {
        Self(err.to_string())
    }
}

/// Uma troca completa: lê os outros aparelhos e publica este.
fn exchange(
    conn: &mut Connection,
    me: &SyncIdentity,
    drive: &Drive<'_>,
    now: DateTime<Utc>,
) -> Result<Merged, Problem> {
    let files = drive.list()?;
    let mut total = Merged::default();
    for file in SyncService::news(conn, me, &files)? {
        let content = drive.download(&file.id)?;
        // Um aparelho com problema não impede a troca com os outros.
        match SyncService::receive(conn, me, &file, &content, now) {
            Ok(merged) => {
                total.updated += merged.updated;
                total.removed += merged.removed;
                total.coins += merged.coins;
                total.skipped += merged.skipped;
            }
            Err(err) => {
                tracing::warn!(target: "estudy.cloud", error = %err, "arquivo de outro aparelho não lido");
                if files.len() <= 2 {
                    return Err(err.into());
                }
            }
        }
    }
    let mine = files.iter().find(|file| file.name == me.file_name());
    if let Some(outgoing) = SyncService::outgoing(conn, me, mine.is_none(), now)? {
        let id = mine.map(|file| file.id.as_str());
        drive.upload(id, &me.file_name(), &outgoing.content)?;
        SyncService::sent(conn, &outgoing, now)?;
    }
    if total.changed() || total.skipped > 0 {
        tracing::info!(
            target: "estudy.cloud",
            updated = total.updated,
            removed = total.removed,
            coins = total.coins,
            skipped = total.skipped,
            "dados de outro aparelho"
        );
    }
    Ok(total)
}

/// Entra na conta e começa a sincronizar, ou pede a chave se já há dados lá.
fn connect(places: &Places, client: &Client) -> Result<Outcome, Problem> {
    let account =
        google::sign_in(client, |url| data_desk::open(url.as_ref()).is_ok()).map_err(Problem)?;
    account.save(&places.account).map_err(Problem)?;
    start(places, client, None)
}

/// Primeira troca, com a chave digitada ou uma nova.
fn start(places: &Places, client: &Client, code: Option<RecoveryCode>) -> Result<Outcome, Problem> {
    if SyncIdentity::load(&places.identity)?.is_none() {
        let drive = open_drive(places, client)?;
        let files = drive.list()?;
        let code = match (files.first(), code) {
            (None, code) => code.unwrap_or_else(RecoveryCode::generate),
            (Some(_), None) => return Ok(Outcome::NeedsCode),
            (Some(file), Some(code)) => {
                if let Err(err) = SyncService::opens(&code, &drive.download(&file.id)?) {
                    return Ok(Outcome::WrongCode(err.to_string()));
                }
                code
            }
        };
        SyncService::forget(&open_existing(&places.db)?, Utc::now())?;
        SyncIdentity::new(NAME, code).save(&places.identity)?;
    }
    sync(places, client)
}

fn open_drive<'a>(places: &'a Places, client: &Client) -> Result<Drive<'a>, Problem> {
    let account = Account::load(&places.account).ok_or(Refusal::SignedOut)?;
    Ok(Drive::new(account.token(client)?, &places.scratch))
}

fn sync(places: &Places, client: &Client) -> Result<Outcome, Problem> {
    let Some(me) = SyncIdentity::load(&places.identity)? else {
        return Ok(Outcome::NeedsCode);
    };
    let mut conn = open_existing(&places.db)?;
    // Antes da rede: mesmo sem internet, a hora do que mudou aqui fica certa.
    SyncService::note(&mut conn, &me, Utc::now())?;
    let drive = open_drive(places, client)?;
    let merged = exchange(&mut conn, &me, &drive, Utc::now())?;
    Ok(Outcome::Synced {
        changed: merged.changed(),
    })
}

fn told(result: Result<Outcome, Problem>) -> ShellMessage {
    ShellMessage::Cloud(result.unwrap_or_else(|problem| Outcome::Failed(problem.0)))
}

/// Mostra em Ajustes se este computador está vinculado.
pub fn refresh(app: &mut EstudyApp, paths: &AppPaths) {
    let places = Places::of(paths);
    let cloud = &mut app.settings_state.cloud;
    cloud.available = Client::find(&paths.config_dir).is_some();
    cloud.linked = places.identity.is_file();
    if cloud.linked && cloud.stage == CloudStage::Off {
        cloud.stage = CloudStage::On("Ainda não sincronizei hoje".to_string());
    }
}

impl DesktopShell {
    /// Anota a hora do que mudou antes de fechar: sem isso, a próxima abertura daria a hora dela
    /// a uma edição de dias atrás, que venceria a mais nova feita no celular.
    pub(crate) fn note_for_cloud(&mut self) {
        let (Some(paths), Some(conn)) = (&self.app_paths, &mut self.conn) else {
            return;
        };
        let noted = SyncIdentity::load(&Places::of(paths).identity)
            .and_then(|me| me.map_or(Ok(()), |me| SyncService::note(conn, &me, Utc::now())));
        if let Err(err) = noted {
            tracing::warn!(target: "estudy.desktop", error = %err, "mudanças não anotadas ao fechar");
        }
    }

    fn cloud(&self) -> Option<(Places, Client)> {
        let paths = self.app_paths.as_ref()?;
        Some((Places::of(paths), Client::find(&paths.config_dir)?))
    }

    fn run_cloud(
        &mut self,
        stage: CloudStage,
        work: impl FnOnce(&Places, &Client) -> Result<Outcome, Problem> + Send + 'static,
    ) -> iced::Task<ShellMessage> {
        let Some((places, client)) = self.cloud() else {
            return iced::Task::none();
        };
        self.app.settings_state.cloud.stage = stage;
        self.persist_dirty_changes();
        iced::Task::perform(async move { work(&places, &client) }, told)
    }

    /// Entra na conta Google pelo navegador.
    pub(crate) fn cloud_connect(&mut self) -> iced::Task<ShellMessage> {
        self.run_cloud(CloudStage::Waiting, connect)
    }

    /// Usa a chave digitada em Ajustes.
    pub(crate) fn cloud_use_code(&mut self) -> iced::Task<ShellMessage> {
        match RecoveryCode::parse(&self.app.settings_state.cloud.code_draft) {
            Ok(code) => self.run_cloud(CloudStage::Working, move |places, client| {
                start(places, client, Some(code))
            }),
            Err(err) => {
                self.app.status_banner = Some(err.to_string());
                iced::Task::none()
            }
        }
    }

    /// Troca os dados agora, se já não está trocando.
    pub(crate) fn cloud_sync(&mut self) -> iced::Task<ShellMessage> {
        let cloud = &self.app.settings_state.cloud;
        if !cloud.linked || cloud.stage == CloudStage::Working {
            return iced::Task::none();
        }
        self.run_cloud(CloudStage::Working, sync)
    }

    /// Repete o passo que falhou.
    pub(crate) fn cloud_retry(&mut self) -> iced::Task<ShellMessage> {
        let signed_out = self.app.settings_state.cloud.stage
            == CloudStage::Failed(Refusal::SignedOut.to_string());
        if self.app.settings_state.cloud.linked && !signed_out {
            self.cloud_sync()
        } else {
            self.cloud_connect()
        }
    }

    /// Primeira troca depois de abrir.
    pub(crate) fn cloud_after_opening(&self) -> iced::Task<ShellMessage> {
        if !self.app.settings_state.cloud.linked {
            return iced::Task::none();
        }
        iced::Task::perform(crate::sleep_background(AFTER_OPENING), |()| {
            ShellMessage::CloudTick
        })
    }

    pub(crate) fn cloud_show_code(&mut self) {
        let Some((places, _)) = self.cloud() else {
            return;
        };
        let cloud = &mut self.app.settings_state.cloud;
        cloud.code = match cloud.code {
            Some(_) => None,
            None => SyncIdentity::load(&places.identity)
                .ok()
                .flatten()
                .map(|me| me.code.to_string()),
        };
    }

    /// Esquece a conta e a chave neste computador.
    pub(crate) fn cloud_leave(&mut self) {
        let Some((places, _)) = self.cloud() else {
            return;
        };
        for file in [&places.account, &places.identity] {
            remove(file);
        }
        self.app.settings_state.cloud = estudy_ui::CloudState {
            available: true,
            ..estudy_ui::CloudState::default()
        };
    }

    /// Resultado de uma ida à nuvem.
    pub(crate) fn cloud_answered(&mut self, outcome: Outcome) {
        let linked = self
            .cloud()
            .is_some_and(|(places, _)| places.identity.is_file());
        let cloud = &mut self.app.settings_state.cloud;
        cloud.linked = linked;
        match outcome {
            Outcome::Synced { changed } => {
                let at = Local::now().format("%H:%M");
                cloud.stage = CloudStage::On(format!("Em dia desde {at}"));
                cloud.code_draft.clear();
                if changed {
                    self.show_synced();
                }
            }
            Outcome::NeedsCode => cloud.stage = CloudStage::NeedsCode,
            Outcome::WrongCode(why) => {
                cloud.stage = CloudStage::NeedsCode;
                self.app.status_banner = Some(why);
            }
            Outcome::Failed(why) => {
                tracing::warn!(target: "estudy.cloud", problem = why, "sincronização falhou");
                cloud.stage = CloudStage::Failed(why);
            }
        }
    }

    /// Traz para a tela o que veio do celular, sem tirar a pessoa de onde ela está.
    fn show_synced(&mut self) {
        self.show_outside_changes();
        let (Some(conn), Some(paths)) = (&self.conn, &self.app_paths) else {
            return;
        };
        let profile = match Profile::load(conn, Utc::now()) {
            Ok(profile) => profile,
            Err(err) => {
                tracing::warn!(target: "estudy.cloud", error = %err, "perfil não carregado");
                return;
            }
        };
        self.profile_id = Some(profile.id);
        self.app.set_display_name(profile.name);
        outside::reload_rest(conn, &mut self.app);
        self.app.finance_state.book = finance_desk::read(conn).book;
        let route = self.app.route;
        app_prefs::load(conn, paths, &mut self.app);
        self.app.route = route;
        self.app.set_wallet(wallet_desk::read(conn, &profile.id));
        if self.saved_prefs.is_some() {
            self.saved_prefs = Some(AppPrefs::of(&self.app));
        }
    }
}

fn remove(file: &Path) {
    if let Err(err) = std::fs::remove_file(file)
        && err.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(target: "estudy.cloud", error = %err, "vínculo não apagado");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::data_desk::tests::sandbox_shell;
    use estudy_app::{NewTask, TasksService};
    use estudy_domain::TaskPriority;

    #[test]
    fn what_the_phone_sends_shows_up_on_the_open_screen() {
        let server = drive::fake::Server::start();
        let code = RecoveryCode::generate();
        let now = Utc::now();
        let task = |title: &str| NewTask {
            title: title.to_string(),
            notes_md: String::new(),
            priority: TaskPriority::Medium,
            day: Some(now.date_naive()),
        };

        let phone_dir = tempfile_dir();
        let phone_paths = AppPaths::from_sandbox_root(&phone_dir);
        phone_paths.ensure_dirs().unwrap();
        let (mut phone, _) = estudy_app::open(&phone_paths, now).unwrap();
        TasksService::create(&mut phone, &task("Do celular"), now).unwrap();
        let phone_id = SyncIdentity::new("Celular", code.clone());
        exchange(&mut phone, &phone_id, &server.drive(&phone_dir), now).unwrap();

        let (dir, mut shell) = sandbox_shell();
        let paths = shell.app_paths.clone().unwrap();
        let mut conn = open_existing(&paths.db_path()).unwrap();
        TasksService::create(&mut conn, &task("Do computador"), now).unwrap();
        let me = SyncIdentity::new(NAME, code);
        let merged = exchange(&mut conn, &me, &server.drive(&dir), now).unwrap();
        assert!(merged.changed());
        shell.cloud_answered(Outcome::Synced { changed: true });
        let mut titles: Vec<&str> = shell
            .app
            .projects_state
            .tasks
            .iter()
            .map(|task| task.title.as_str())
            .collect();
        titles.sort_unstable();
        assert_eq!(titles, ["Do celular", "Do computador"]);

        exchange(&mut phone, &phone_id, &server.drive(&phone_dir), now).unwrap();
        assert_eq!(TasksService::open(&phone).unwrap().len(), 2);
        assert_eq!(server.files.lock().unwrap().len(), 2);
        assert!(!dir.join("envio.bin").exists());
        drop(shell);
        for dir in [dir, phone_dir] {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    fn tempfile_dir() -> PathBuf {
        std::env::temp_dir().join(format!("estudy_phone_{}", uuid::Uuid::new_v4()))
    }
}
