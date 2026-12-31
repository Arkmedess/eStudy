//! Binário desktop principal do **eStudy** (Composition Root).

mod agents_desk;
mod app_prefs;
mod cloud;
mod covers;
mod data_desk;
mod finance_desk;
#[cfg(all(test, feature = "samples"))]
mod flow;
mod load;
mod lock_desk;
mod logs;
mod outside;
#[cfg(feature = "samples")]
mod samples;
mod saves;
mod screenshot_cli;
mod spotify;
mod updates;
mod wallet_desk;
mod weather;

use app_prefs::AppPrefs;
use chrono::{Datelike, Utc};
use estudy_app::{LOCAL_WALLET_SECRET, PasswordLock, Profile};
use estudy_audio::AudioController;
use estudy_domain::{ClockPort, EntityId, FocusDetails, FocusSessionDraft, SystemClock};
use estudy_storage::{
    AppPaths, SearchEntityKind, SqliteBookshelfRepository, SqliteCalendarRepository,
    SqliteFocusRepository, SqliteHabitsRepository, SqliteProjectRepository, SqliteSearchRepository,
    SqliteSecondBrainRepository, SqliteStudiesRepository, StorageError, data_version,
};
use estudy_ui::features::focus::{FREE_BLOCK, FocusLogEntry, FocusMessage};
use estudy_ui::{
    AppMessage, AppRoute, BookshelfDirtyBatch, BookshelfMessage, BookshelfState, EstudyApp,
    HomeDashboardData, HomeLoadState, HomeMessage, LockField, PaletteAction, PaletteCommand,
    PaletteMessage, ProjectsMessage, ProjectsState, StudiesDirtyBatch, StudiesState,
};
use estudy_ui_kit::{FONT_SANS, Icon, embedded_fonts};
use rusqlite::Connection;
use saves::Tally;
use screenshot_cli::{ScreenshotOptions, parse_screenshot_args, save_screenshot_png};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tracing_appender::non_blocking::WorkerGuard;

/// Captura da Leitura com capas reais, baixadas antes em outra captura.
const COVERS_DEMO: &str = "reading-covers";
/// A mesma demonstração com a troca de capa aberta.
const COVER_PICKER_DEMO: &str = "reading-covers-pick";

/// Aviso de que parte do que foi feito não entrou no banco.
const NOT_SAVED: &str = "Não consegui guardar parte do que você fez. O motivo está no registro.";
/// Aviso de que parte do banco não pôde ser lida ao abrir.
const NOT_LOADED: &str = "Parte dos seus dados não abriu. Eles continuam no banco.";

/// Resposta de `--help`. Sem ela, a opção abriria o app com os dados da pessoa.
const HELP: &str = "eStudy: estudos, tarefas, hábitos e finanças no computador.

Uso: estudy-desktop [opções]

  --data-dir <pasta>  usa os dados desta pasta
  --remover-senha     tira a senha do app
  -V, --version       mostra a versão
  -h, --help          mostra esta ajuda

Sem opções, abre o app.";

#[derive(Debug, Clone)]
enum ShellMessage {
    App(AppMessage),
    ScreenshotCaptured(iced::window::Screenshot),
    AutoCopied(Result<PathBuf, String>),
    /// Um agente foi ligado ou desligado.
    AgentLinked(Result<String, String>),
    /// Resposta da procura por versão nova.
    VersionChecked(Result<Option<String>, String>),
    /// A versão nova foi instalada, ou não.
    VersionInstalled(Result<(), String>),
    /// O arquivo do banco mudou, por este app ou por outro programa.
    DatabaseTouched,
    /// Hora de trocar dados com o celular.
    CloudTick,
    /// Resposta da nuvem.
    Cloud(cloud::Outcome),
}

struct DesktopShell {
    app: EstudyApp,
    conn: Option<Connection>,
    profile_id: Option<EntityId>,
    app_paths: Option<AppPaths>,
    audio: Option<AudioController>,
    last_focus_tick: Option<Instant>,
    last_fts_query: Option<String>,
    /// Enquanto existir, o registro em arquivo continua sendo gravado.
    log_guard: Option<WorkerGuard>,
    screenshot_opts: Option<ScreenshotOptions>,
    /// Preferências como estão no banco; `None` quando não há o que gravar.
    saved_prefs: Option<AppPrefs>,
    /// Última versão do banco já mostrada na tela.
    seen_version: Option<i64>,
}

impl Drop for DesktopShell {
    fn drop(&mut self) {
        // `Alt+F4` e o encerramento pelo sistema chegam só aqui. A captura não grava bloco de exemplo.
        if self.conn.is_some() && self.screenshot_opts.is_none() {
            self.app.update(AppMessage::WindowClose);
        }
        self.app.projects_state.flush_deferred();
        self.persist_dirty_changes();
    }
}

/// Lê o tamanho real da janela antes de capturar: o compositor pode ignorar `--size`,
/// e em tela cheia o layout depende do monitor.
fn capture_task(wait: Duration) -> iced::Task<ShellMessage> {
    let relayout = iced::Task::future(sleep_background(wait))
        .then(|()| iced::window::oldest().and_then(iced::window::size))
        .map(|size| ShellMessage::App(AppMessage::WindowResized(size.width, size.height)));
    let capture = iced::Task::future(sleep_background(Duration::from_millis(250)))
        .then(|()| iced::window::oldest().and_then(iced::window::screenshot))
        .map(ShellMessage::ScreenshotCaptured);
    relayout.chain(capture)
}

/// Põe o cursor no campo assim que a janela existir.
fn focus_when_open(field: LockField) -> iced::Task<ShellMessage> {
    iced::Task::future(sleep_background(Duration::from_millis(400)))
        .then(move |()| iced::widget::operation::focus(field.id()))
}

impl DesktopShell {
    /// Casca sem banco: a de uma captura de exemplo ou a de um banco que não abriu.
    fn without_data(app: EstudyApp) -> Self {
        Self {
            app,
            conn: None,
            profile_id: None,
            app_paths: None,
            audio: None,
            last_focus_tick: None,
            last_fts_query: None,
            log_guard: None,
            screenshot_opts: None,
            saved_prefs: None,
            seen_version: None,
        }
    }

    /// Tenta abrir o banco de novo, a pedido da tela de erro.
    fn retry(&mut self, cli_dir: Option<&Path>) {
        if self.conn.is_some() {
            return;
        }
        // O registro em arquivo só pode ser iniciado uma vez; o que existe continua.
        let guard = self.log_guard.take();
        let size = self.app.window_size;
        *self = Self::boot_from(cli_dir, None);
        self.log_guard = guard.or_else(|| self.log_guard.take());
        self.app.window_size = size;
    }

    fn boot_with_task(
        screenshot_opts: Option<ScreenshotOptions>,
    ) -> (Self, iced::Task<ShellMessage>) {
        let capture = screenshot_opts.is_some();
        let mut shell = Self::boot(screenshot_opts);
        let cursor = shell.app.lock.take_focus();
        let task = if capture {
            // Só a captura das capas reais usa a rede.
            let covers = iced::Task::batch(shell.cover_tasks());
            iced::Task::batch([covers, capture_task(shell.capture_wait())])
        } else {
            shell.app.pending_spotify_sync = true;
            let copy = shell.app_paths.as_ref().and_then(|paths| {
                data_desk::auto_copy(paths, shell.app.settings_state.auto_backup)
            });
            let version = if shell.app.settings_state.version.check {
                shell.check_version()
            } else {
                iced::Task::none()
            };
            let load = load::LOAD.map_or_else(Vec::new, load::Load::start);
            let load = load.into_iter().map(ShellMessage::App);
            iced::Task::batch([
                iced::Task::batch(load.map(iced::Task::done)),
                shell.drain_home_background_tasks(),
                copy.unwrap_or_else(iced::Task::none),
                version,
                shell.cloud_after_opening(),
                cursor.map_or_else(iced::Task::none, focus_when_open),
            ])
        };
        (shell, task)
    }

    /// Tempo até a tela da captura ficar pronta.
    fn capture_wait(&self) -> Duration {
        let demo = self.covers_dir().is_some();
        Duration::from_millis(if demo { 45_000 } else { 550 })
    }

    fn boot(screenshot_opts: Option<ScreenshotOptions>) -> Self {
        Self::boot_from(parse_data_dir_arg().as_deref(), screenshot_opts)
    }

    fn boot_from(cli_dir: Option<&Path>, screenshot_opts: Option<ScreenshotOptions>) -> Self {
        let mut shell = Self::open(cli_dir, screenshot_opts);
        shell.lock_if_protected();
        shell
    }

    fn open(cli_dir: Option<&Path>, screenshot_opts: Option<ScreenshotOptions>) -> Self {
        let boot_started = Instant::now();
        let clock = Arc::new(SystemClock);
        #[cfg(feature = "samples")]
        if let Some(opts) = screenshot_opts.as_ref().filter(|_| cli_dir.is_none()) {
            return Self::boot_sample(opts.clone());
        }

        let paths_res = AppPaths::resolve(cli_dir).and_then(|paths| {
            paths.ensure_dirs()?;
            Ok(paths)
        });

        let log_guard = paths_res
            .as_ref()
            .ok()
            .and_then(|paths| logs::start(&paths.logs_dir()));

        match paths_res.and_then(|paths| {
            let db_res = estudy_app::open(&paths, Utc::now())?;
            Ok((paths, db_res))
        }) {
            Ok((paths, (conn, profile))) => Self::boot_loaded_shell(
                clock,
                conn,
                profile.id,
                profile.name,
                paths,
                boot_started,
                log_guard,
                screenshot_opts,
            ),
            Err(err) => {
                tracing::error!(
                    target: "estudy.desktop",
                    error = %err,
                    "falha ao inicializar banco local"
                );
                let app = EstudyApp::empty(clock, HomeLoadState::Error(err.to_string()));
                let mut shell = Self::without_data(app);
                shell.log_guard = log_guard;
                shell.screenshot_opts = screenshot_opts;
                shell
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn boot_loaded_shell(
        clock: Arc<dyn ClockPort>,
        conn: Connection,
        profile_id: EntityId,
        display_name: String,
        app_paths: AppPaths,
        boot_started: Instant,
        log_guard: Option<WorkerGuard>,
        screenshot_opts: Option<ScreenshotOptions>,
    ) -> Self {
        let today = clock.now().date_naive();
        let mut home_data = HomeDashboardData::empty(display_name);
        if let Some(saved_track) = spotify::load_saved_spotify_track(&app_paths) {
            home_data.spotify.set_track(Some(saved_track));
        }
        let mut app = EstudyApp::empty(clock, HomeLoadState::Ready(Box::new(home_data)));
        let mut tally = Tally::default();
        let projects = &mut app.projects_state;
        projects.projects = tally.load("projetos", SqliteProjectRepository::list_projects(&conn));
        projects.tasks = tally.load("tarefas", SqliteProjectRepository::list_tasks(&conn));
        projects.selected_project_id = projects.projects.first().map(|project| project.id);
        app.calendar_state.events =
            tally.load("eventos", SqliteCalendarRepository::list_events(&conn));
        let today_focus = tally.load(
            "foco de hoje",
            SqliteFocusRepository::today_focus_minutes(&conn, today),
        );
        app.habits_state.habits = tally.load("hábitos", SqliteHabitsRepository::list_habits(&conn));
        app.second_brain_state
            .load_notes(tally.load("notas", SqliteSecondBrainRepository::list_notes(&conn)));
        Self::load_library(&mut tally, &conn, &app_paths, &mut app, today);
        app.focus_state.today_focused_minutes = today_focus;
        let monday = today - chrono::Days::new(u64::from(today.weekday().num_days_from_monday()));
        let week = tally.load(
            "blocos da semana",
            SqliteFocusRepository::list_since(&conn, monday),
        );
        let finished_today = week
            .iter()
            .filter(|block| !block.interrupted && block.started_at.date_naive() == today)
            .count();
        app.focus_state.completed_cycles_today = u32::try_from(finished_today).unwrap_or(0);
        app.focus_state.log = week
            .into_iter()
            .map(|block| FocusLogEntry {
                title: block.title.unwrap_or_else(|| FREE_BLOCK.to_string()),
                started_at: block.started_at,
                minutes: block.minutes,
            })
            .collect();
        app.garden_state.blocks = tally.load("jardim", SqliteFocusRepository::garden_blocks(&conn));
        app.finance_state = finance_desk::read(&conn);
        app_prefs::load(&conn, &app_paths, &mut app);
        app.set_wallet(wallet_desk::read(&conn, &profile_id));
        data_desk::refresh(&mut app, &app_paths);
        app.lock.has_password = lock_desk::has_password(PasswordLock::is_set(&conn));
        let saved_prefs = screenshot_opts.is_none().then(|| AppPrefs::of(&app));
        // Depois do retrato: medalha entregue agora ainda precisa ser gravada.
        app.start_achievements();
        // A captura de tela não consulta a rede.
        if screenshot_opts.is_none() {
            app.pending_weather_city =
                Some(app.home_prefs.city.clone()).filter(|city| !city.is_empty());
        }
        if tally.failed > 0 {
            app.status_banner = Some(NOT_LOADED.to_string());
        }
        let boot_ms = u64::try_from(boot_started.elapsed().as_millis()).unwrap_or(u64::MAX);
        tracing::info!(
            target: "estudy.desktop",
            service_version = env!("CARGO_PKG_VERSION"),
            boot_ms,
            renderer = "wgpu",
            "aplicativo desktop inicializado"
        );
        #[cfg(feature = "samples")]
        if let Some(opts) = &screenshot_opts {
            samples::apply_overrides(&mut app, opts);
        }
        outside::show_agent_log(&conn, &mut app);
        let seen_version = data_version(&conn).ok();
        Self {
            app,
            conn: Some(conn),
            profile_id: Some(profile_id),
            app_paths: Some(app_paths),
            audio: None,
            last_focus_tick: None,
            last_fts_query: None,
            log_guard,
            screenshot_opts,
            saved_prefs,
            seen_version,
        }
    }

    /// Matérias e estante, com a faxina das capas que ninguém mais usa.
    fn load_library(
        tally: &mut Tally,
        conn: &Connection,
        app_paths: &AppPaths,
        app: &mut EstudyApp,
        today: chrono::NaiveDate,
    ) {
        if let Some(studies) =
            tally.load("estudos", SqliteStudiesRepository::load_all(conn).map(Some))
        {
            app.studies_state.load_from_parts(
                studies.subjects,
                studies.reviews,
                studies.flashcards,
                studies.error_notes,
                studies.sessions,
            );
            app.studies_state.load_topics(studies.topics);
        }
        if let Some(shelf) = tally.load(
            "estante",
            SqliteBookshelfRepository::load_all(conn, today.year()).map(Some),
        ) {
            app.bookshelf_state.logs = shelf.logs;
            app.bookshelf_state.load_from_parts(
                shelf.books,
                shelf.shelves,
                shelf.annual_goal_books,
                today.year(),
            );
            let books = app.bookshelf_state.books.iter();
            let used: Vec<_> = books.filter_map(estudy_domain::Book::cover_ref).collect();
            // Estante vazia pode ser um banco que não abriu; as capas ficam.
            if !used.is_empty() {
                covers::prune(&app_paths.covers_cache_dir(), &used);
            }
        }
    }

    /// Remonta o app com o que está no banco agora, na mesma tela.
    fn reload(&mut self) -> Result<(), StorageError> {
        let (Some(conn), Some(paths)) = (&self.conn, self.app_paths.clone()) else {
            return Ok(());
        };
        let Profile {
            id: profile_id,
            name,
        } = Profile::load(conn, Utc::now())?;
        // Sem a conexão, descartar o estado antigo não grava nada por cima do restaurado.
        let Some(conn) = self.conn.take() else {
            return Ok(());
        };
        let mut fresh = Self::boot_loaded_shell(
            Arc::new(SystemClock),
            conn,
            profile_id,
            name,
            paths,
            Instant::now(),
            self.log_guard.take(),
            self.screenshot_opts.clone(),
        );
        fresh.app.window_size = self.app.window_size;
        fresh.app.route = self.app.route;
        fresh.app.settings_state.tab = self.app.settings_state.tab;
        fresh
            .app
            .settings_state
            .version
            .clone_from(&self.app.settings_state.version);
        fresh
            .app
            .settings_state
            .cloud
            .clone_from(&self.app.settings_state.cloud);
        *self = fresh;
        Ok(())
    }

    /// O que chega de fora da tela: tarefas em segundo plano e outros programas.
    fn hear_back(&mut self, message: ShellMessage) -> iced::Task<ShellMessage> {
        match message {
            ShellMessage::App(_) => {}
            ShellMessage::ScreenshotCaptured(shot) => {
                if let Some(opts) = &self.screenshot_opts
                    && let Err(err) = save_screenshot_png(&shot, &opts.output_path)
                {
                    eprintln!("erro ao salvar screenshot: {err}");
                }
                return iced::exit();
            }
            ShellMessage::AgentLinked(result) => {
                self.agent_linked(result);
            }
            ShellMessage::VersionChecked(result) => {
                self.version_checked(result);
            }
            ShellMessage::VersionInstalled(result) => {
                self.version_installed(result);
            }
            ShellMessage::CloudTick => return self.cloud_sync(),
            ShellMessage::Cloud(outcome) => self.cloud_answered(outcome),
            ShellMessage::DatabaseTouched => {
                self.show_outside_changes();
            }
            ShellMessage::AutoCopied(result) => {
                if let Err(error) = result {
                    tracing::warn!(target: "estudy.desktop", error, "cópia automática falhou");
                }
                if let Some(paths) = &self.app_paths {
                    data_desk::refresh(&mut self.app, paths);
                }
            }
        }
        iced::Task::none()
    }

    fn update(&mut self, message: ShellMessage) -> iced::Task<ShellMessage> {
        let mut message = match message {
            ShellMessage::App(app_msg) => app_msg,
            other => return self.hear_back(other),
        };

        let window_task = match &message {
            AppMessage::WindowMinimize => {
                Some(iced::window::oldest().and_then(|id| iced::window::minimize(id, true)))
            }
            AppMessage::WindowToggleMaximize => {
                Some(iced::window::oldest().and_then(iced::window::toggle_maximize))
            }
            AppMessage::WindowClose => Some(iced::window::oldest().and_then(iced::window::close)),
            AppMessage::WindowDrag => Some(iced::window::oldest().and_then(iced::window::drag)),
            AppMessage::WindowResize(direction) => {
                let direction = *direction;
                Some(
                    iced::window::oldest()
                        .and_then(move |id| iced::window::drag_resize(id, direction)),
                )
            }
            // Maximizar pelo sistema só aparece aqui como um novo tamanho.
            AppMessage::WindowResized(..) => Some(
                iced::window::oldest()
                    .and_then(iced::window::is_maximized)
                    .map(|on| ShellMessage::App(AppMessage::WindowMaximized(on))),
            ),
            AppMessage::Projects(ProjectsMessage::OpenInlineKanbanDraft(_)) => {
                Some(iced::widget::operation::focus(estudy_ui::DRAFT_FIELD))
            }
            AppMessage::Home(HomeMessage::RetryLoad) => {
                self.retry(parse_data_dir_arg().as_deref());
                return iced::Task::none();
            }
            _ => None,
        };

        if let AppMessage::Focus(FocusMessage::TickSeconds(fallback_secs)) = &message {
            let now_mono = Instant::now();
            let elapsed_secs = self
                .last_focus_tick
                .map_or(*fallback_secs, |prev| {
                    u32::try_from(now_mono.saturating_duration_since(prev).as_secs()).unwrap_or(1)
                })
                .max(1);
            self.last_focus_tick = Some(now_mono);
            message = AppMessage::Focus(FocusMessage::TickSeconds(elapsed_secs));
        } else if !self.app.is_focus_ticking() {
            self.last_focus_tick = None;
        }

        let palette_query = match &message {
            AppMessage::Palette(PaletteMessage::QueryChanged(query)) => Some(query.clone()),
            AppMessage::Palette(PaletteMessage::Close | PaletteMessage::Toggle) => {
                self.last_fts_query = None;
                None
            }
            _ => None,
        };

        // O ponteiro e a animação não mudam escolhas; comparar a cada quadro seria à toa.
        let may_choose = !matches!(
            message,
            AppMessage::AnimationTick | AppMessage::Projects(ProjectsMessage::CursorMoved(_, _))
        );
        let effects = self.update_app(message);
        if may_choose {
            self.persist_preferences();
        }
        if effects.sync_audio {
            self.sync_audio_engine();
        }

        if self.app.is_focus_ticking() && self.last_focus_tick.is_none() {
            self.last_focus_tick = Some(Instant::now());
        } else if !self.app.is_focus_ticking() {
            self.last_focus_tick = None;
        }

        if let Some(query) = palette_query {
            self.run_fts_palette_search(&query);
        }

        if effects.persist_dirty {
            self.persist_dirty_changes();
        }
        if let Some(request) = self.app.pending_data.take() {
            return self.run_data_request(request);
        }
        if let Some(request) = self.app.lock.take_request() {
            self.run_lock_request(&request);
        }
        if let Some(field) = self.app.lock.take_focus() {
            return iced::widget::operation::focus(field.id());
        }
        if let Some(request) = self.app.pending_wallet.take() {
            self.run_wallet_request(request);
        }
        let bg_task = if effects.drain_background {
            self.drain_home_background_tasks()
        } else {
            iced::Task::none()
        };
        match window_task {
            Some(win) => iced::Task::batch([win, bg_task]),
            None => bg_task,
        }
    }

    /// Aplica a mensagem e deixa no registro por onde a pessoa passou.
    fn update_app(&mut self, message: AppMessage) -> estudy_ui::AppEffects {
        let before = self.app.route;
        let effects = self.app.update_with_effects(message);
        if self.app.route != before {
            tracing::info!(target: "estudy.desktop", screen = ?self.app.route, "tela aberta");
        }
        effects
    }

    fn drain_home_background_tasks(&mut self) -> iced::Task<ShellMessage> {
        if let Some(track) = self.app.pending_spotify_persist.take()
            && let Some(paths) = &self.app_paths
        {
            spotify::save_spotify_track(paths, &track);
        }

        let mut tasks: Vec<iced::Task<ShellMessage>> = Vec::new();
        if let Some(city) = self.app.pending_weather_city.take() {
            tasks.push(iced::Task::perform(
                async move { weather::fetch_weather(&city) },
                |result| ShellMessage::App(AppMessage::WeatherLoaded(result)),
            ));
        }
        if self.app.pending_spotify_sync {
            self.app.pending_spotify_sync = false;
            tasks.push(iced::Task::perform(
                async { spotify::fetch_mpris_spotify_track() },
                |res| ShellMessage::App(AppMessage::Home(HomeMessage::SpotifyTrackSynced(res))),
            ));
        }

        if let Some(url) = self.app.pending_spotify_oembed_url.take() {
            tasks.push(iced::Task::perform(
                async move { spotify::fetch_spotify_oembed(&url) },
                |res| ShellMessage::App(AppMessage::Home(HomeMessage::SpotifyTrackSynced(res))),
            ));
        }

        tasks.extend(self.cover_tasks());

        if tasks.is_empty() {
            iced::Task::none()
        } else {
            iced::Task::batch(tasks)
        }
    }

    /// Próxima rodada de capas e a busca da troca manual.
    fn cover_tasks(&mut self) -> Vec<iced::Task<ShellMessage>> {
        let reply = |message| ShellMessage::App(AppMessage::Bookshelf(message));
        let mut tasks = Vec::new();
        let Some(folder) = self.covers_dir() else {
            return tasks;
        };
        let library = &mut self.app.bookshelf_state;
        if let Some(query) = library.take_cover_search() {
            tasks.push(iced::Task::perform(
                async move {
                    let found = covers::options(&query, &covers::curl).ok();
                    (query, found)
                },
                move |(query, found)| reply(BookshelfMessage::CoverOptionsLoaded { query, found }),
            ));
        }
        let online = self.app.settings_state.book_covers && !library.covers_offline();
        let waiting = library.take_cover_jobs();
        if !waiting.is_empty() {
            let today = SystemClock.now().date_naive();
            tasks.push(iced::Task::perform(
                async move { covers::resolve(&folder, waiting, online, today, &covers::curl) },
                move |batch| reply(BookshelfMessage::CoversLoaded(batch)),
            ));
        }
        tasks
    }

    /// Pasta das capas; em captura com dados de exemplo, uma pasta temporária.
    fn covers_dir(&self) -> Option<PathBuf> {
        if let Some(paths) = &self.app_paths {
            return Some(paths.covers_cache_dir());
        }
        let opts = self.screenshot_opts.as_ref()?;
        matches!(
            opts.subview.as_deref(),
            Some(COVERS_DEMO | COVER_PICKER_DEMO)
        )
        .then(|| std::env::temp_dir().join("estudy_capas_demo"))
    }

    fn sync_audio_engine(&mut self) {
        let focus = &self.app.focus_state;
        if focus.audio_playing && self.audio.is_none() {
            self.audio = Some(AudioController::try_start());
        }
        if let Some(audio) = &self.audio {
            audio.apply(
                focus.dsp_track,
                focus.volume_percent,
                focus.muted,
                focus.audio_playing,
            );
        }
    }

    fn persist_habits(
        tally: &mut Tally,
        conn: &mut Connection,
        habits: &[estudy_domain::Habit],
        dirty: &[EntityId],
        deleted: &[EntityId],
    ) {
        let now_utc = SystemClock.now();
        for habit in habits.iter().filter(|habit| dirty.contains(&habit.id)) {
            let saved = SqliteHabitsRepository::save_habit(conn, habit, now_utc);
            tally.save("hábito", saved);
        }
        for habit_id in deleted {
            let gone = SqliteHabitsRepository::delete_habit(conn, habit_id, now_utc);
            tally.save("hábito", gone);
        }
    }

    fn persist_notes(
        tally: &mut Tally,
        conn: &mut Connection,
        notes: &[estudy_domain::KnowledgeNote],
        dirty: &[EntityId],
        deleted: &[EntityId],
    ) {
        for note in notes.iter().filter(|note| dirty.contains(&note.id)) {
            tally.save("nota", SqliteSecondBrainRepository::save_note(conn, note));
        }
        for note_id in deleted {
            let gone = SqliteSecondBrainRepository::delete_note(conn, note_id, SystemClock.now());
            tally.save("nota", gone);
        }
    }

    fn persist_studies_changes(
        tally: &mut Tally,
        conn: &Connection,
        studies: &StudiesState,
        s_batch: &StudiesDirtyBatch,
        now_utc: chrono::DateTime<Utc>,
    ) {
        for sub_id in &s_batch.dirty_subject_ids {
            if let Some(sub) = studies.subjects.iter().find(|s| s.id == *sub_id) {
                tally.save(
                    "matéria",
                    SqliteStudiesRepository::save_subject(conn, sub, now_utc),
                );
            }
        }
        for sub_id in &s_batch.deleted_subject_ids {
            tally.save(
                "matéria",
                SqliteStudiesRepository::delete_subject(conn, sub_id, now_utc),
            );
        }

        let ensure_subject = |tally: &mut Tally, sub_id: &EntityId| {
            if let Some(sub) = studies.subjects.iter().find(|s| &s.id == sub_id) {
                tally.save(
                    "matéria",
                    SqliteStudiesRepository::save_subject(conn, sub, now_utc),
                );
            }
        };

        for rev_id in &s_batch.dirty_review_ids {
            if let Some(rev) = studies.reviews.iter().find(|r| r.id == *rev_id) {
                ensure_subject(tally, &rev.subject_id);
                tally.save(
                    "revisão",
                    SqliteStudiesRepository::save_review(conn, rev, now_utc),
                );
            }
        }
        for rev_id in &s_batch.deleted_review_ids {
            tally.save(
                "revisão",
                SqliteStudiesRepository::delete_review(conn, rev_id, now_utc),
            );
        }

        for fc_id in &s_batch.dirty_flashcard_ids {
            if let Some(fc) = studies.flashcards.iter().find(|f| f.id == *fc_id) {
                ensure_subject(tally, &fc.subject_id);
                tally.save(
                    "cartão",
                    SqliteStudiesRepository::save_flashcard(conn, fc, now_utc),
                );
            }
        }
        for fc_id in &s_batch.deleted_flashcard_ids {
            tally.save(
                "cartão",
                SqliteStudiesRepository::delete_flashcard(conn, fc_id, now_utc),
            );
        }

        for err_id in &s_batch.dirty_error_ids {
            if let Some(err) = studies.error_notes.iter().find(|e| e.id == *err_id) {
                ensure_subject(tally, &err.subject_id);
                tally.save(
                    "erro de estudo",
                    SqliteStudiesRepository::save_error_note(conn, err, now_utc),
                );
            }
        }
        for err_id in &s_batch.deleted_error_ids {
            tally.save(
                "erro de estudo",
                SqliteStudiesRepository::delete_error_note(conn, err_id, now_utc),
            );
        }

        // Apagar antes de salvar: o mesmo nome pode ter sido recriado no mesmo lote.
        for topic_id in &s_batch.deleted_topic_ids {
            tally.save(
                "assunto",
                SqliteStudiesRepository::delete_topic(conn, topic_id, now_utc),
            );
        }
        for topic_id in &s_batch.dirty_topic_ids {
            if let Some(topic) = studies.topics.iter().find(|t| t.id == *topic_id) {
                ensure_subject(tally, &topic.subject_id);
                tally.save(
                    "assunto",
                    SqliteStudiesRepository::save_topic(conn, topic, now_utc),
                );
            }
        }
        for session_id in &s_batch.deleted_session_ids {
            tally.save(
                "sessão de estudo",
                SqliteStudiesRepository::delete_study_session(conn, session_id, now_utc),
            );
        }
        for session in &s_batch.pending_sessions {
            ensure_subject(tally, &session.subject_id);
            tally.save(
                "sessão de estudo",
                SqliteStudiesRepository::insert_study_session(conn, session, now_utc),
            );
        }
    }

    fn persist_bookshelf_changes(
        tally: &mut Tally,
        conn: &mut Connection,
        bookshelf: &BookshelfState,
        b_batch: &BookshelfDirtyBatch,
        now_utc: chrono::DateTime<Utc>,
    ) {
        for shelf_id in &b_batch.dirty_shelf_ids {
            if let Some(shelf) = bookshelf.shelves.iter().find(|s| s.id == *shelf_id) {
                tally.save(
                    "estante",
                    SqliteBookshelfRepository::save_shelf(conn, shelf, now_utc),
                );
            }
        }
        for shelf_id in &b_batch.deleted_shelf_ids {
            tally.save(
                "estante",
                SqliteBookshelfRepository::delete_shelf(conn, shelf_id, now_utc),
            );
        }

        for book_id in &b_batch.dirty_book_ids {
            if let Some(book) = bookshelf.books.iter().find(|b| b.id == *book_id) {
                for shelf_id in &book.shelf_ids {
                    if let Some(shelf) = bookshelf.shelves.iter().find(|s| &s.id == shelf_id) {
                        tally.save(
                            "estante",
                            SqliteBookshelfRepository::save_shelf(conn, shelf, now_utc),
                        );
                    }
                }
                tally.save(
                    "livro",
                    SqliteBookshelfRepository::save_book(conn, book, now_utc),
                );
            }
        }
        for book_id in &b_batch.deleted_book_ids {
            tally.save(
                "livro",
                SqliteBookshelfRepository::delete_book(conn, book_id, now_utc),
            );
        }

        for log in &b_batch.pending_logs {
            if let Some(book) = bookshelf.books.iter().find(|b| b.id == log.book_id) {
                tally.save(
                    "livro",
                    SqliteBookshelfRepository::save_book(conn, book, now_utc),
                );
            }
            tally.save(
                "leitura do dia",
                SqliteBookshelfRepository::insert_reading_log(conn, log),
            );
        }

        if b_batch.annual_goal_dirty {
            tally.save(
                "meta de leitura",
                SqliteBookshelfRepository::save_annual_goal(
                    conn,
                    bookshelf.goal_year,
                    bookshelf.annual_goal_books,
                    now_utc,
                ),
            );
        }
    }

    /// Grava as escolhas assim que mudam.
    fn persist_preferences(&mut self) {
        let (Some(conn), Some(profile_id), Some(saved)) =
            (&self.conn, self.profile_id, &self.saved_prefs)
        else {
            return;
        };
        let current = AppPrefs::of(&self.app);
        if current == *saved {
            return;
        }
        match app_prefs::save(conn, profile_id, saved, &current, SystemClock.now()) {
            Ok(()) => self.saved_prefs = Some(current),
            Err(err) => tracing::warn!(
                target: "estudy.desktop",
                error = %err,
                "falha ao gravar preferências"
            ),
        }
    }

    fn persist_dirty_changes(&mut self) {
        self.persist_money();
        let Some(conn) = &mut self.conn else {
            return;
        };

        let (dirty_projects, dirty_tasks) = self.app.projects_state.take_dirty();
        let deleted_tasks = self.app.projects_state.take_deleted_tasks();
        let dirty_events = self.app.calendar_state.take_dirty_events();
        let deleted_events = self.app.calendar_state.take_deleted_events();
        let (dirty_habits, deleted_habits) = self.app.habits_state.take_dirty();
        let (dirty_notes, deleted_notes) = self.app.second_brain_state.take_dirty();
        let studies_batch = self.app.studies_state.take_dirty();
        let bookshelf_batch = self.app.bookshelf_state.take_dirty();
        let pending_focus = self.app.focus_state.take_pending_sessions();
        let focus_details = std::mem::take(&mut self.app.focus_state.pending_details);
        if dirty_projects.is_empty()
            && dirty_tasks.is_empty()
            && deleted_tasks.is_empty()
            && dirty_events.is_empty()
            && deleted_events.is_empty()
            && dirty_habits.is_empty()
            && deleted_habits.is_empty()
            && dirty_notes.is_empty()
            && deleted_notes.is_empty()
            && studies_batch.is_empty()
            && bookshelf_batch.is_empty()
            && pending_focus.is_empty()
            && focus_details.is_empty()
        {
            return;
        }

        let started = Instant::now();
        let now_del = SystemClock.now();
        let mut tally = Tally::default();
        Self::persist_habits(
            &mut tally,
            conn,
            &self.app.habits_state.habits,
            &dirty_habits,
            &deleted_habits,
        );
        Self::persist_notes(
            &mut tally,
            conn,
            &self.app.second_brain_state.notes,
            &dirty_notes,
            &deleted_notes,
        );
        Self::persist_studies_changes(
            &mut tally,
            conn,
            &self.app.studies_state,
            &studies_batch,
            now_del,
        );
        Self::persist_bookshelf_changes(
            &mut tally,
            conn,
            &self.app.bookshelf_state,
            &bookshelf_batch,
            now_del,
        );
        Self::persist_project_changes(
            &mut tally,
            conn,
            &self.app.projects_state,
            &dirty_projects,
            &dirty_tasks,
            &deleted_tasks,
            now_del,
        );
        Self::persist_calendar_changes(
            &mut tally,
            conn,
            &self.app.calendar_state.events,
            &dirty_events,
            &deleted_events,
            now_del,
        );

        if let Some(profile_id) = &self.profile_id {
            let worked = !pending_focus.is_empty();
            let credits =
                Self::persist_focus(&mut tally, conn, profile_id, pending_focus, &focus_details);
            for (session, coins) in credits {
                self.app.focus_credited(session, coins);
            }
            if worked {
                self.app.set_wallet(wallet_desk::read(conn, profile_id));
            }
        }

        self.report_saves(&tally, started);
    }

    /// Registra a rodada e avisa na tela quando algo ficou de fora.
    fn report_saves(&mut self, tally: &Tally, started: Instant) {
        let elapsed_us = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX);
        tracing::debug!(
            target: "estudy.desktop",
            persisted = tally.done,
            failed = tally.failed,
            elapsed_us,
            "gravação concluída"
        );
        if tally.failed > 0 {
            self.app.status_banner = Some(NOT_SAVED.to_string());
        }
    }

    /// Os detalhes vêm depois: completam blocos que podem ter acabado de entrar.
    /// Devolve as moedas que cada bloco rendeu.
    fn persist_focus(
        tally: &mut Tally,
        conn: &mut Connection,
        profile_id: &EntityId,
        blocks: Vec<FocusSessionDraft>,
        details: &[FocusDetails],
    ) -> Vec<(EntityId, i64)> {
        let mut credits = Vec::new();
        for block in blocks {
            let saved = SqliteFocusRepository::record_session(
                conn,
                LOCAL_WALLET_SECRET,
                profile_id,
                block,
                None,
            );
            if let Some(outcome) = tally.save("bloco de foco", saved) {
                credits.push((outcome.session_id, outcome.awarded_coins));
            }
        }
        for item in details {
            let saved = SqliteFocusRepository::save_details(conn, item, SystemClock.now());
            tally.save("detalhes do bloco de foco", saved);
        }
        credits
    }

    fn persist_project_changes(
        tally: &mut Tally,
        conn: &mut Connection,
        projects_state: &ProjectsState,
        dirty_projects: &[EntityId],
        dirty_tasks: &[EntityId],
        deleted_tasks: &[EntityId],
        now_del: chrono::DateTime<Utc>,
    ) {
        for proj_id in dirty_projects {
            if let Some(project) = projects_state
                .projects
                .iter()
                .find(|item| item.id == *proj_id)
            {
                tally.save(
                    "projeto",
                    SqliteProjectRepository::save_project(conn, project, None),
                );
            }
        }
        for task_id in dirty_tasks {
            if let Some(task) = projects_state.tasks.iter().find(|item| item.id == *task_id) {
                tally.save(
                    "tarefa",
                    SqliteProjectRepository::save_task(conn, task, None),
                );
            }
        }
        for task_id in deleted_tasks {
            tally.save(
                "tarefa",
                SqliteProjectRepository::soft_delete_task(conn, task_id, now_del),
            );
        }
    }

    fn persist_calendar_changes(
        tally: &mut Tally,
        conn: &mut Connection,
        events: &[estudy_domain::CalendarEvent],
        dirty_events: &[EntityId],
        deleted_events: &[EntityId],
        deleted_at: chrono::DateTime<Utc>,
    ) {
        for event_id in dirty_events {
            if let Some(event) = events.iter().find(|item| item.id == *event_id) {
                tally.save(
                    "evento",
                    SqliteCalendarRepository::save_event(conn, event, None),
                );
            }
        }
        for event_id in deleted_events {
            tally.save(
                "evento",
                SqliteCalendarRepository::soft_delete_event(conn, event_id, deleted_at),
            );
        }
    }

    fn run_fts_palette_search(&mut self, query: &str) {
        let trimmed = query.trim();
        if trimmed.starts_with('>') || trimmed.chars().count() < 2 {
            return;
        }
        if self.last_fts_query.as_deref() == Some(trimmed) {
            return;
        }
        let Some(conn) = &self.conn else {
            return;
        };

        self.last_fts_query = Some(trimmed.to_string());
        if let Ok(hits) = SqliteSearchRepository::search_all(conn, trimmed, 15) {
            let fts_entries: Vec<PaletteCommand> = hits
                .into_iter()
                .filter(|hit| {
                    matches!(
                        hit.kind,
                        SearchEntityKind::Note | SearchEntityKind::Subject | SearchEntityKind::Book
                    )
                })
                .map(|hit| {
                    let (icon, route) = match hit.kind {
                        SearchEntityKind::Note => (Icon::Code2, AppRoute::Home),
                        SearchEntityKind::Subject => (Icon::GraduationCap, AppRoute::Studies),
                        SearchEntityKind::Book => (Icon::BookOpen, AppRoute::Bookshelf),
                        SearchEntityKind::Project => (Icon::FolderKanban, AppRoute::Projects),
                        SearchEntityKind::Task => (Icon::CheckSquare, AppRoute::Projects),
                        SearchEntityKind::Event => (Icon::Calendar, AppRoute::Calendar),
                    };
                    PaletteCommand {
                        id: format!("fts:{}", hit.id),
                        label: hit.title,
                        hint: hit.subtitle,
                        shortcut: None,
                        icon,
                        action: PaletteAction::Navigate(route),
                    }
                })
                .collect();

            self.app
                .palette
                .search_entries
                .retain(|entry| !entry.id.starts_with("fts:"));
            self.app.palette.search_entries.extend(fts_entries);
        }
    }

    fn subscription(&self) -> iced::Subscription<ShellMessage> {
        if self.screenshot_opts.is_some() {
            return iced::Subscription::none();
        }
        let base = self.app.subscription().map(ShellMessage::App);
        let mut subs = vec![base];
        if self.app.is_focus_ticking() {
            subs.push(
                iced::time::every(Duration::from_secs(1))
                    .map(|_| ShellMessage::App(AppMessage::Focus(FocusMessage::TickSeconds(1)))),
            );
        }
        if let Some(paths) = self.app_paths.as_ref().filter(|_| self.conn.is_some()) {
            subs.push(outside::watch(paths.db_path()));
            if self.app.settings_state.cloud.linked {
                subs.push(iced::time::every(cloud::EVERY).map(|_| ShellMessage::CloudTick));
            }
        }
        subs.extend(load::LOAD.map(load::Load::subscription));
        iced::Subscription::batch(subs)
    }

    fn view(&self) -> iced::Element<'_, ShellMessage> {
        self.app.view().map(ShellMessage::App)
    }
}

struct SleepState {
    ready: bool,
    waker: Option<std::task::Waker>,
}

struct SleepFuture {
    state: Arc<std::sync::Mutex<SleepState>>,
}

impl std::future::Future for SleepFuture {
    type Output = ();

    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<()> {
        if let Ok(mut guard) = self.state.lock() {
            if guard.ready {
                std::task::Poll::Ready(())
            } else {
                guard.waker = Some(cx.waker().clone());
                std::task::Poll::Pending
            }
        } else {
            std::task::Poll::Ready(())
        }
    }
}

fn sleep_background(duration: Duration) -> SleepFuture {
    let state = Arc::new(std::sync::Mutex::new(SleepState {
        ready: false,
        waker: None,
    }));
    let bg_state = Arc::clone(&state);
    std::thread::spawn(move || {
        std::thread::sleep(duration);
        if let Ok(mut guard) = bg_state.lock() {
            guard.ready = true;
            if let Some(waker) = guard.waker.take() {
                waker.wake();
            }
        }
    });
    SleepFuture { state }
}

fn parse_data_dir_arg() -> Option<PathBuf> {
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--data-dir" {
            return args.next().map(PathBuf::from);
        }
    }
    None
}

/// Ícone entregue junto da janela: no X11 ele aparece mesmo sem o atalho instalado. O Wayland
/// ignora isto e usa o `estudy.desktop`.
fn window_icon() -> Option<iced::window::Icon> {
    let file: &[u8] = include_bytes!("../../../packaging/linux/icones/128.png");
    let mut reader = png::Decoder::new(file).read_info().ok()?;
    let mut pixels = vec![0; reader.output_buffer_size()];
    let frame = reader.next_frame(&mut pixels).ok()?;
    iced::window::icon::from_rgba(pixels, frame.width, frame.height).ok()
}

/// Janela normal, ou a de captura com o tamanho pedido.
fn window_settings(capture: Option<&ScreenshotOptions>) -> iced::window::Settings {
    let mut window = iced::window::Settings {
        size: iced::Size::new(1360.0, 840.0),
        position: iced::window::Position::Centered,
        min_size: Some(iced::Size::new(480.0, 360.0)),
        // A barra do topo é do app; a do sistema apareceria por cima dela.
        decorations: false,
        icon: window_icon(),
        ..iced::window::Settings::default()
    };
    // Mesmo nome do `estudy.desktop`: é assim que o sistema acha o ícone.
    #[cfg(target_os = "linux")]
    {
        window.platform_specific.application_id = "estudy".to_string();
    }
    match capture {
        Some(opts) if opts.fullscreen => window.fullscreen = true,
        Some(opts) => {
            window.size = iced::Size::new(opts.width, opts.height);
            window.min_size = Some(window.size);
            window.max_size = Some(window.size);
            window.resizable = false;
        }
        None => {}
    }
    window
}

fn main() -> iced::Result {
    if std::env::args_os()
        .skip(1)
        .any(|arg| arg == "--version" || arg == "-V")
    {
        println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    if std::env::args_os()
        .skip(1)
        .any(|arg| arg == "--help" || arg == "-h")
    {
        println!("{HELP}");
        return Ok(());
    }

    if std::env::args_os().any(|arg| arg == "--remover-senha") {
        match lock_desk::forget_password(parse_data_dir_arg().as_deref()) {
            Ok(said) => println!("{said}"),
            Err(err) => eprintln!("não consegui tirar a senha: {err}"),
        }
        return Ok(());
    }
    // Lido agora: depois de uma atualização, o caminho não seria mais este.
    let _ = updates::app_file();

    let screenshot_opts = parse_screenshot_args(std::env::args_os().skip(1));
    let boot_opts = screenshot_opts.clone();

    let mut app = iced::application(
        move || DesktopShell::boot_with_task(boot_opts.clone()),
        DesktopShell::update,
        DesktopShell::view,
    )
    .title("eStudy")
    .default_font(FONT_SANS)
    .subscription(DesktopShell::subscription);

    app = app.window(window_settings(screenshot_opts.as_ref()));
    for font_bytes in embedded_fonts() {
        app = app.font(font_bytes);
    }

    app.run()?;
    if let Err(err) = updates::reopen_if_asked() {
        eprintln!("não consegui reabrir o eStudy: {err}");
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn sandbox() -> std::path::PathBuf {
        std::env::temp_dir().join(format!("estudy_boot_{}", EntityId::new_v7()))
    }

    /// Tudo o que a pessoa cadastra, somado.
    fn content_count(shell: &DesktopShell) -> usize {
        let app = &shell.app;
        app.projects_state.projects.len()
            + app.projects_state.tasks.len()
            + app.calendar_state.events.len()
            + app.habits_state.habits.len()
            + app.second_brain_state.notes.len()
            + app.studies_state.subjects.len()
            + app.bookshelf_state.books.len()
            + app.focus_state.log.len()
            + app.garden_state.blocks.len()
    }

    #[test]
    fn a_new_install_opens_empty() {
        let dir = sandbox();
        let shell = DesktopShell::boot_from(Some(&dir), None);

        assert!(shell.conn.is_some());
        assert_eq!(content_count(&shell), 0);
        drop(shell);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn retry_opens_the_database_that_had_failed() {
        let dir = sandbox();
        // Um arquivo no lugar da pasta impede a abertura.
        std::fs::write(&dir, "").unwrap();
        let mut shell = DesktopShell::boot_from(Some(&dir), None);
        shell.app.window_size = (900.0, 700.0);
        assert!(shell.conn.is_none());
        assert_eq!(content_count(&shell), 0);

        shell.retry(Some(&dir));
        assert!(shell.conn.is_none());

        std::fs::remove_file(&dir).unwrap();
        shell.retry(Some(&dir));
        assert!(shell.conn.is_some());
        assert_eq!(content_count(&shell), 0);
        assert!((shell.app.window_size.0 - 900.0).abs() < f32::EPSILON);
        drop(shell);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
