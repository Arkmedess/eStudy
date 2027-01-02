//! Vínculo com o celular pela pasta do eStudy no Google Drive.
//!
//! Tudo roda em segundo plano, por outra conexão com o banco. Sem internet o app funciona
//! igual: a troca espera a próxima vez.

mod drive;
mod exchange;
mod google;
mod session;
mod web;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use chrono::{Local, Utc};
use estudy_app::{
    AppError, AppPaths, Profile, RecoveryCode, SyncIdentity, SyncPace, SyncService, open_existing,
};
use estudy_ui::{CloudStage, EstudyApp};

use crate::app_prefs::{self, AppPrefs};
use crate::{DesktopShell, ShellMessage, data_desk, finance_desk, outside, wallet_desk};
use drive::Drive;
use exchange::Desk;
use google::{Account, Client};
use session::Session;
use web::Refusal;

/// Depois de abrir, para não disputar com a primeira tela.
const AFTER_OPENING: Duration = Duration::from_secs(4);
/// Nome deste aparelho. O do sistema costuma ter o nome da pessoa.
const NAME: &str = "Computador";

/// O que uma ida à nuvem devolve para a tela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Trocou os dados; diz se algo mudou aqui e se tudo o que havia foi lido.
    Synced { changed: bool, complete: bool },
    /// A conta já tem dados, e este aparelho não tem a chave.
    NeedsCode,
    /// A chave digitada não serve.
    WrongCode(String),
    /// Não deu certo.
    Failed(String),
    /// O vínculo foi apagado deste computador.
    Left,
}

/// O que acontece na janela e interessa à sincronização.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    /// A janela ganhou ou perdeu o foco.
    Front(bool),
    /// Um clique, uma tecla ou a roda do mouse.
    Used,
}

/// Andamento da sincronização enquanto o app está aberto.
pub struct Link {
    /// Uma troca por vez: quem chega depois espera aqui.
    session: Arc<Mutex<Session>>,
    /// Trocas em andamento, à vista ou não.
    running: usize,
    /// O banco mudou desde a última troca.
    touched: bool,
    /// Muda a cada gravação: só o aviso da última começa o envio.
    edit: u64,
    failures: u32,
    in_front: bool,
    last_use: Instant,
}

impl Default for Link {
    fn default() -> Self {
        Self {
            session: Arc::default(),
            running: 0,
            touched: true,
            edit: 0,
            failures: 0,
            in_front: true,
            last_use: Instant::now(),
        }
    }
}

impl Link {
    /// O banco mudou por inteiro, ao voltar uma cópia.
    pub fn touched(&mut self) {
        self.touched = true;
    }

    fn wait(&self) -> Duration {
        SyncPace {
            in_use: self.in_front,
            idle: self.last_use.elapsed(),
            failures: self.failures,
        }
        .wait()
    }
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

/// Entra na conta e começa a sincronizar.
fn connect(places: &Places, client: &Client, session: &mut Session) -> Result<Outcome, Problem> {
    let account =
        google::sign_in(client, |url| data_desk::open(url.as_ref()).is_ok()).map_err(Problem)?;
    account.save(&places.account).map_err(Problem)?;
    session.drop_token();
    sync(places, client, session, true, None)
}

fn open_drive<'a>(
    places: &'a Places,
    client: &Client,
    session: &mut Session,
) -> Result<Drive<'a>, Problem> {
    let account = Account::load(&places.account).ok_or(Refusal::SignedOut)?;
    let token = session.token(Instant::now(), || account.token(client))?;
    Ok(Drive::new(token, &places.scratch))
}

/// Uma troca completa. `touched` diz que o banco mudou desde a última.
fn sync(
    places: &Places,
    client: &Client,
    session: &mut Session,
    touched: bool,
    typed: Option<&RecoveryCode>,
) -> Result<Outcome, Problem> {
    let mut conn = open_existing(&places.db)?;
    // Antes da rede: mesmo sem internet, a hora do que mudou aqui fica certa.
    if touched && let Some(me) = SyncIdentity::load(&places.identity)? {
        let noted = SyncService::note(&mut conn, &me, Utc::now());
        session.owes |= !matches!(noted, Ok(0));
        noted?;
    }
    let mut attempt = |session: &mut Session| {
        let drive = open_drive(places, client, session)?;
        Desk {
            conn: &mut conn,
            identity: &places.identity,
            owes: &mut session.owes,
        }
        .sync(&drive, typed, Utc::now())
    };
    match attempt(session) {
        // O acesso guardado pode ter sido retirado antes de vencer: vale pedir outro uma vez.
        Err(problem) if problem == Refusal::SignedOut.into() && session.drop_token() => {
            attempt(session)
        }
        answer => answer,
    }
}

fn leave(places: &Places, session: &mut Session) -> Outcome {
    for file in [&places.account, &places.identity] {
        remove(file);
    }
    *session = Session::default();
    Outcome::Left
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

/// Gestos da janela que dizem se a pessoa está usando o app.
// Por valor: é a assinatura que `event::listen_with` pede.
#[allow(clippy::needless_pass_by_value)]
fn presence(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<ShellMessage> {
    use iced::{keyboard, mouse, window};
    let seen = match event {
        iced::Event::Window(window::Event::Focused) => Presence::Front(true),
        iced::Event::Window(window::Event::Unfocused) => Presence::Front(false),
        iced::Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::WheelScrolled { .. })
        | iced::Event::Keyboard(keyboard::Event::KeyPressed { .. }) => Presence::Used,
        _ => return None,
    };
    Some(ShellMessage::CloudPresence(seen))
}

impl DesktopShell {
    /// Anota a hora do que mudou antes de fechar: sem isso, a próxima abertura daria a hora dela
    /// a uma edição de dias atrás, que venceria a mais nova feita no celular.
    pub(crate) fn note_for_cloud(&mut self) {
        let (Some(paths), Some(conn)) = (&self.app_paths, &mut self.conn) else {
            return;
        };
        let noted = SyncIdentity::load(&Places::of(paths).identity)
            .and_then(|me| me.map_or(Ok(0), |me| SyncService::note(conn, &me, Utc::now())));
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
        work: impl FnOnce(&Places, &Client, &mut Session) -> Result<Outcome, Problem> + Send + 'static,
    ) -> iced::Task<ShellMessage> {
        let Some((places, client)) = self.cloud() else {
            return iced::Task::none();
        };
        self.persist_dirty_changes();
        self.cloud.running += 1;
        let session = Arc::clone(&self.cloud.session);
        iced::Task::perform(
            async move {
                let mut session = session.lock().unwrap_or_else(PoisonError::into_inner);
                work(&places, &client, &mut session)
            },
            told,
        )
    }

    fn show_cloud(&mut self, stage: CloudStage) {
        self.app.settings_state.cloud.stage = stage;
    }

    /// Entra na conta Google pelo navegador.
    pub(crate) fn cloud_connect(&mut self) -> iced::Task<ShellMessage> {
        self.show_cloud(CloudStage::Waiting);
        self.run_cloud(connect)
    }

    /// Usa a chave digitada em Ajustes.
    pub(crate) fn cloud_use_code(&mut self) -> iced::Task<ShellMessage> {
        match RecoveryCode::parse(&self.app.settings_state.cloud.code_draft) {
            Ok(code) => {
                self.show_cloud(CloudStage::Working);
                self.run_cloud(move |places, client, session| {
                    sync(places, client, session, true, Some(&code))
                })
            }
            Err(err) => {
                self.app.status_banner = Some(err.to_string());
                iced::Task::none()
            }
        }
    }

    /// Troca os dados agora, porque a pessoa pediu.
    pub(crate) fn cloud_sync(&mut self) -> iced::Task<ShellMessage> {
        let cloud = &self.app.settings_state.cloud;
        if !cloud.linked || cloud.stage == CloudStage::Working {
            return iced::Task::none();
        }
        self.show_cloud(CloudStage::Working);
        self.cloud.touched = false;
        self.run_cloud(|places, client, session| sync(places, client, session, true, None))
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

    /// Consulta sem pedido da pessoa: não muda o texto de Ajustes enquanto roda.
    ///
    /// Também espera a chave que o outro aparelho vai publicar, menos com uma em digitação.
    pub(crate) fn cloud_look(&mut self) -> iced::Task<ShellMessage> {
        let cloud = &self.app.settings_state.cloud;
        let waiting = cloud.stage == CloudStage::NeedsCode && cloud.code_draft.is_empty();
        if self.cloud.running > 0 || !(cloud.linked || waiting) {
            return iced::Task::none();
        }
        let touched = std::mem::take(&mut self.cloud.touched);
        self.run_cloud(move |places, client, session| sync(places, client, session, touched, None))
    }

    /// O banco mudou: espera a pessoa terminar e manda.
    pub(crate) fn cloud_touched(&mut self) -> iced::Task<ShellMessage> {
        if !self.app.settings_state.cloud.linked {
            return iced::Task::none();
        }
        self.cloud.touched = true;
        self.cloud.edit += 1;
        if self.cloud.failures > 0 {
            return iced::Task::none();
        }
        let edit = self.cloud.edit;
        iced::Task::perform(crate::sleep_background(SyncPace::AFTER_EDIT), move |()| {
            ShellMessage::CloudEdited(edit)
        })
    }

    /// A pausa depois de uma gravação terminou.
    pub(crate) fn cloud_edited(&mut self, edit: u64) -> iced::Task<ShellMessage> {
        if edit == self.cloud.edit && self.cloud.touched {
            self.cloud_look()
        } else {
            iced::Task::none()
        }
    }

    /// Voltar à janela confere na hora o que chegou.
    pub(crate) fn cloud_presence(&mut self, seen: Presence) -> iced::Task<ShellMessage> {
        self.cloud.last_use = Instant::now();
        let back = seen == Presence::Front(true) && !self.cloud.in_front;
        if let Presence::Front(front) = seen {
            self.cloud.in_front = front;
        }
        if back && self.cloud.failures == 0 {
            self.cloud_look()
        } else {
            iced::Task::none()
        }
    }

    pub(crate) fn cloud_subscription(&self) -> iced::Subscription<ShellMessage> {
        let cloud = &self.app.settings_state.cloud;
        if !cloud.linked && cloud.stage != CloudStage::NeedsCode {
            return iced::Subscription::none();
        }
        iced::Subscription::batch([
            iced::time::every(self.cloud.wait()).map(|_| ShellMessage::CloudTick),
            iced::event::listen_with(presence),
        ])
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

    /// Esquece a conta e a chave neste computador, depois da troca que estiver em andamento.
    pub(crate) fn cloud_leave(&mut self) -> iced::Task<ShellMessage> {
        self.run_cloud(|places, _, session| Ok(leave(places, session)))
    }

    /// Resultado de uma ida à nuvem.
    pub(crate) fn cloud_answered(&mut self, outcome: Outcome) {
        self.cloud.running = self.cloud.running.saturating_sub(1);
        let trouble = matches!(
            outcome,
            Outcome::Failed(_)
                | Outcome::Synced {
                    complete: false,
                    ..
                }
        );
        self.cloud.failures = if trouble { self.cloud.failures + 1 } else { 0 };
        let linked = self
            .cloud()
            .is_some_and(|(places, _)| places.identity.is_file());
        let cloud = &mut self.app.settings_state.cloud;
        cloud.linked = linked;
        match outcome {
            Outcome::Synced { changed, .. } => {
                let at = Local::now().format("%H:%M");
                cloud.stage = CloudStage::On(format!("Em dia às {at}"));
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
                let stage = CloudStage::Failed(why);
                if cloud.stage != stage {
                    tracing::warn!(target: "estudy.cloud", problem = ?stage, "sincronização falhou");
                }
                cloud.stage = stage;
            }
            Outcome::Left => {
                *cloud = estudy_ui::CloudState {
                    available: true,
                    ..estudy_ui::CloudState::default()
                };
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
    use drive::fake::Server;
    use estudy_app::{Connection, KEY_FILE, NewTask, TasksService};
    use estudy_domain::TaskPriority;

    /// O celular dos testes, com o banco e a identidade em uma pasta só dele.
    struct Phone {
        conn: Connection,
        dir: PathBuf,
        owes: bool,
    }

    impl Phone {
        fn new() -> Self {
            let dir = tempfile_dir();
            let paths = AppPaths::from_sandbox_root(&dir);
            paths.ensure_dirs().unwrap();
            let (conn, _) = estudy_app::open(&paths, Utc::now()).unwrap();
            Self {
                conn,
                dir,
                owes: true,
            }
        }

        fn identity(&self) -> PathBuf {
            self.dir.join("sync.json")
        }

        fn code(&self) -> RecoveryCode {
            SyncIdentity::load(&self.identity()).unwrap().unwrap().code
        }

        fn sync(&mut self, server: &Server, typed: Option<&RecoveryCode>) -> Outcome {
            self.try_sync(server, typed).unwrap()
        }

        fn try_sync(
            &mut self,
            server: &Server,
            typed: Option<&RecoveryCode>,
        ) -> Result<Outcome, Problem> {
            let identity = self.identity();
            Desk {
                conn: &mut self.conn,
                identity: &identity,
                owes: &mut self.owes,
            }
            .sync(&server.drive(&self.dir), typed, Utc::now())
        }

        fn add(&mut self, title: &str) {
            add(&mut self.conn, title);
            self.owes = true;
        }

        fn titles(&self) -> Vec<String> {
            let tasks = TasksService::open(&self.conn).unwrap();
            let mut titles: Vec<String> = tasks.into_iter().map(|task| task.title).collect();
            titles.sort_unstable();
            titles
        }
    }

    impl Drop for Phone {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn add(conn: &mut Connection, title: &str) {
        let now = Utc::now();
        let task = NewTask {
            title: title.to_string(),
            notes_md: String::new(),
            priority: TaskPriority::Medium,
            day: Some(now.date_naive()),
        };
        TasksService::create(conn, &task, now).unwrap();
    }

    fn named(server: &Server, name: &str) -> usize {
        let files = server.files.lock().unwrap();
        files.values().filter(|(found, _)| found == name).count()
    }

    #[test]
    fn what_the_phone_sends_shows_up_on_the_open_screen() {
        let server = Server::start();
        let mut phone = Phone::new();
        phone.add("Do celular");
        phone.sync(&server, None);

        let (dir, mut shell) = sandbox_shell();
        let paths = shell.app_paths.clone().unwrap();
        let mut conn = open_existing(&paths.db_path()).unwrap();
        add(&mut conn, "Do computador");
        let places = Places::of(&paths);
        let outcome = Desk {
            conn: &mut conn,
            identity: &places.identity,
            owes: &mut true,
        }
        .sync(&server.drive(&dir), None, Utc::now())
        .unwrap();
        let synced = Outcome::Synced {
            changed: true,
            complete: true,
        };
        assert_eq!(outcome, synced);
        shell.cloud_answered(outcome);
        let mut titles: Vec<&str> = shell
            .app
            .projects_state
            .tasks
            .iter()
            .map(|task| task.title.as_str())
            .collect();
        titles.sort_unstable();
        assert_eq!(titles, ["Do celular", "Do computador"]);

        phone.sync(&server, None);
        assert_eq!(phone.titles(), ["Do celular", "Do computador"]);
        assert_eq!(server.files.lock().unwrap().len(), 3);
        assert!(!dir.join("envio.bin").exists());
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn entering_the_account_is_enough_for_a_new_device() {
        let server = Server::start();
        let (mut first, mut second) = (Phone::new(), Phone::new());
        first.add("Do primeiro");
        first.sync(&server, None);
        second.sync(&server, None);
        assert_eq!(second.titles(), ["Do primeiro"]);
        assert_eq!(first.code(), second.code());
        assert_eq!(named(&server, KEY_FILE), 1);
    }

    #[test]
    fn a_quiet_look_costs_one_request() {
        let server = Server::start();
        let mut phone = Phone::new();
        phone.sync(&server, None);
        server.asked.lock().unwrap().clear();
        phone.sync(&server, None);
        assert_eq!(*server.asked.lock().unwrap(), ["GET"]);
    }

    #[test]
    fn a_device_from_before_waits_and_then_shares_its_key() {
        let server = Server::start();
        let (mut old, mut new) = (Phone::new(), Phone::new());
        let code = RecoveryCode::generate();
        SyncService::link(&old.conn, &old.identity(), "x", code.clone(), Utc::now()).unwrap();
        old.add("Antiga");
        old.sync(&server, None);
        // Como estava a conta antes desta versão: só os arquivos dos aparelhos.
        let without_key = |server: &Server| {
            let mut files = server.files.lock().unwrap();
            files.retain(|_, (name, _)| name != KEY_FILE);
        };
        without_key(&server);

        assert_eq!(new.sync(&server, None), Outcome::NeedsCode);
        let wrong = new.sync(&server, Some(&RecoveryCode::generate()));
        assert!(matches!(wrong, Outcome::WrongCode(_)));
        assert!(!new.identity().is_file());

        old.sync(&server, None);
        assert_eq!(named(&server, KEY_FILE), 1);
        new.sync(&server, None);
        assert_eq!(new.titles(), ["Antiga"]);
        assert_eq!(new.code(), code);

        without_key(&server);
        let mut typed = Phone::new();
        typed.sync(&server, Some(&code));
        assert_eq!(typed.titles(), ["Antiga"]);
        assert_eq!(
            named(&server, KEY_FILE),
            1,
            "quem digitou publica para os próximos"
        );
    }

    #[test]
    fn devices_with_different_keys_settle_on_the_oldest_and_recover() {
        let server = Server::start();
        let (mut first, mut second) = (Phone::new(), Phone::new());
        first.add("Um");
        second.add("Dois");
        first.sync(&server, None);
        // O segundo criou a dele sem ver a do primeiro.
        let stray = RecoveryCode::generate();
        SyncService::link(
            &second.conn,
            &second.identity(),
            "x",
            stray.clone(),
            Utc::now(),
        )
        .unwrap();
        let me = SyncIdentity::load(&second.identity()).unwrap().unwrap();
        let locked = SyncService::export(&mut second.conn, &me, Utc::now()).unwrap();
        let mut files = server.files.lock().unwrap();
        files.insert(
            "id800".to_string(),
            (KEY_FILE.to_string(), stray.to_key_file()),
        );
        files.insert("id900".to_string(), (me.file_name(), locked));
        drop(files);

        // Trancado com a chave que não valeu: o primeiro não abre, mas continua publicando.
        first.add("Três");
        assert!(first.try_sync(&server, None).is_err());
        second.sync(&server, None);
        first.sync(&server, None);
        assert_eq!(first.code(), second.code());
        assert_eq!(first.titles(), ["Dois", "Três", "Um"]);
        assert_eq!(second.titles(), ["Dois", "Três", "Um"]);
    }

    #[test]
    fn only_the_last_edit_starts_a_send_and_failures_slow_it_down() {
        let (dir, mut shell) = sandbox_shell();
        shell.app.settings_state.cloud.linked = true;
        let _ = shell.cloud_touched();
        let _ = shell.cloud_touched();
        assert_eq!(shell.cloud.edit, 2);
        let calm = shell.cloud.wait();
        shell.cloud_answered(Outcome::Failed("Sem internet agora".to_string()));
        assert!(shell.cloud.wait() > calm);
        assert!(shell.cloud.touched, "o que mudou continua esperando");
        shell.cloud_answered(Outcome::NeedsCode);
        assert_eq!(shell.cloud.wait(), calm);
        let _ = shell.cloud_presence(Presence::Front(false));
        assert!(shell.cloud.wait() > calm);
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }

    fn tempfile_dir() -> PathBuf {
        std::env::temp_dir().join(format!("estudy_phone_{}", uuid::Uuid::new_v4()))
    }
}
