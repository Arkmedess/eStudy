//! Binário desktop principal do **eStudy** (Composition Root).

mod agents_desk;
mod app_prefs;
mod covers;
mod data_desk;
mod finance_desk;
mod load;
mod lock_desk;
mod outside;
mod screenshot_cli;
mod spotify;
mod updates;
mod wallet_desk;
mod weather;

use app_prefs::AppPrefs;
use chrono::{Datelike, SecondsFormat, Utc};
use estudy_app::PasswordLock;
use estudy_audio::AudioController;
use estudy_domain::{
    CalendarViewMode, ClockPort, DayStreak, EntityId, FocusDetails, FocusSessionDraft, GardenBlock,
    Headwear, Medal, Ornament, PomodoroPreset, Prize, RoutineKind, Species, SystemClock, TaskTurn,
};
use estudy_storage::{
    AppPaths, SearchEntityKind, SqliteBookshelfRepository, SqliteCalendarRepository,
    SqliteFocusRepository, SqliteHabitsRepository, SqliteProjectRepository, SqliteSearchRepository,
    SqliteSecondBrainRepository, SqliteStudiesRepository, StorageError, apply_migrations,
    data_version, open_connection,
};
use estudy_ui::features::focus::{FREE_BLOCK, FocusLogEntry, FocusMessage};
use estudy_ui::{
    AchievementsTab, AgentApp, AgentEntry, AppMessage, AppRoute, BookshelfDirtyBatch,
    BookshelfMessage, BookshelfState, BrainEditorTab, CalendarMessage, CalendarState, CopyEntry,
    EstudyApp, GardenMessage, GardenTab, HabitsMessage, HabitsTab, HomeDashboardData,
    HomeLoadState, HomeMessage, HomePopup, Invite, LayoutMessage, LibraryView, LockField,
    LockMessage, LockPrompt, ModeChoice, NextStep, PaletteAction, PaletteCommand, PaletteMessage,
    ProjectsMessage, ProjectsState, ReadingTab, RitualMessage, RoutineMessage, SecondBrainMessage,
    SettingsMessage, SettingsTab, StudiesDirtyBatch, StudiesState, StudiesTab, TasksViewMode,
    UpdateStage,
};
use estudy_ui_kit::{FONT_SANS, GardenSpan, GardenTouch, Icon, embedded_fonts};
use rusqlite::Connection;
use screenshot_cli::{ScreenshotOptions, parse_screenshot_args, save_screenshot_png};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// Captura da Leitura com capas reais, baixadas antes em outra captura.
const COVERS_DEMO: &str = "reading-covers";
/// A mesma demonstração com a troca de capa aberta.
const COVER_PICKER_DEMO: &str = "reading-covers-pick";
const LOCAL_WALLET_SECRET: &[u8] = b"estudy-local-wallet-v1";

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

/// Semana com rotina cadastrada e o painel fechado.
fn seed_tasks_demo(app: &mut EstudyApp) {
    seed_routine(app);
    app.update(AppMessage::Projects(ProjectsMessage::SetTasksViewMode(
        TasksViewMode::Week,
    )));
}

/// Preenche a semana de exemplo e deixa a aba `Rotina` aberta para a captura.
fn seed_routine(app: &mut EstudyApp) {
    let mut send = |message| app.update(AppMessage::Projects(ProjectsMessage::Routine(message)));
    for (kind, start, end, days) in [
        (RoutineKind::Exercise, 18, 19, vec![0, 2, 4]),
        (RoutineKind::Study, 19, 21, vec![0, 1, 3]),
        (RoutineKind::Work, 13, 17, vec![0, 1, 2, 3]),
        (RoutineKind::College, 8, 12, vec![0, 1, 2, 3]),
    ] {
        send(RoutineMessage::Draw {
            day: days[0],
            start: start * 60,
            end: end * 60,
        });
        send(RoutineMessage::Kind(kind));
        for day in &days[1..] {
            send(RoutineMessage::ToggleDay(*day));
        }
    }
    send(RoutineMessage::Open(None));
}

fn show_tasks(app: &mut EstudyApp, mode: TasksViewMode) {
    let message = ProjectsMessage::SetTasksViewMode(mode);
    app.projects_state.update(message, SystemClock.now());
}

fn apply_screenshot_overrides(app: &mut EstudyApp, opts: &ScreenshotOptions) {
    app.update(AppMessage::Navigate(opts.route));
    // A captura mostra a tela já parada.
    app.snap_animations();
    app.loadout.theme_preset = opts.preset;
    app.settings_state.mode = ModeChoice::fixed(opts.mode);
    app.apply_mode();
    app.loadout.font_scale = opts.font_scale;
    app.nav_sidebar_open = opts.sidebar_open;
    app.window_size = (opts.width, opts.height);

    let Some(subview) = opts.subview.as_deref() else {
        return;
    };

    let now = SystemClock.now();
    let today = now.date_naive();
    match subview {
        "week" => show_tasks(app, TasksViewMode::Week),
        "calendar" => match opts.route {
            AppRoute::Projects => show_tasks(app, TasksViewMode::Calendar),
            AppRoute::Calendar => app
                .calendar_state
                .update(CalendarMessage::SetViewMode(CalendarViewMode::Month), now),
            _ => {}
        },
        "kanban" => show_tasks(app, TasksViewMode::Kanban),
        "list" => {
            app.calendar_state
                .update(CalendarMessage::SetViewMode(CalendarViewMode::Day), now);
        }
        "task-modal" => {
            let msg = app.projects_state.tasks.first().map_or(
                ProjectsMessage::OpenCreateTaskModal {
                    date: Some(today),
                    turn: TaskTurn::Morning,
                },
                |task| ProjectsMessage::OpenEditTaskModal(task.id),
            );
            app.projects_state.update(msg, now);
        }
        "routine" | "rotina" => seed_routine(app),
        "tasks-demo" => seed_tasks_demo(app),
        "note-modal" => {
            let msg = app
                .second_brain_state
                .notes
                .first()
                .map_or(SecondBrainMessage::CreateNote, |note| {
                    SecondBrainMessage::SelectNote(note.id)
                });
            app.update(AppMessage::SecondBrain(msg));
        }
        "today-drawer" => {
            app.calendar_state.today_drawer_open = true;
        }
        "focus-drawer" => {
            app.update(AppMessage::ToggleFocusDrawer);
            app.snap_animations();
        }
        "palette" => {
            app.update(AppMessage::Palette(PaletteMessage::Toggle));
        }
        "focus-day" | "focus-capture" => seed_focus_day(app, subview == "focus-capture"),
        "focus-running" => {
            app.update(AppMessage::Focus(FocusMessage::SelectPreset(
                PomodoroPreset::Classic25_5,
            )));
            app.update(AppMessage::Focus(FocusMessage::Start));
        }
        "flashcards" => {
            app.studies_state.active_tab = StudiesTab::Flashcards;
            app.studies_state.flashcard_revealed = true;
        }
        "errors" => {
            app.studies_state.active_tab = StudiesTab::ErrorNotebook;
        }
        "analytics" => {
            app.studies_state.active_tab = StudiesTab::Analytics;
        }
        "month-event" => {
            app.update(AppMessage::Projects(ProjectsMessage::NewAppointment(today)));
        }
        "ritual-close" => seed_close_day(app),
        "ritual-review" => seed_review(app),
        "ritual-home" => {
            app.rituals.close_at = 0;
            choose_priorities(app, today - chrono::Duration::days(7));
        }
        name if name.starts_with("awards-") => seed_awards(app, name),
        name if name.starts_with("garden-") => seed_garden(app, name),
        name if name.starts_with("tasks-") => seed_deadlines(app, name.ends_with("modal")),
        name if name.starts_with("habits-") => apply_habits_subview(app, name),
        name if name.starts_with("reading-") => apply_reading_subview(app, name),
        name if name.starts_with("settings-") => apply_settings_subview(app, name),
        name if name.starts_with("finance-") => finance_desk::apply_subview(app, name),
        name if name.starts_with("shop-") => wallet_desk::apply_subview(app, name),
        name if name.starts_with("studies-") => seed_studies(app, name),
        "focus-request" | "focus-capsule" => seed_focus_request(app, subview),
        other => apply_home_subview(app, other),
    }
    app.snap_animations();
}

/// Estados da tela de Estudos, já com um livro e uma tarefa ligados à matéria da vez.
fn seed_studies(app: &mut EstudyApp, subview: &str) {
    use estudy_ui::features::studies::StudiesMessage;

    let Some(subject) = app.studies_state.subjects.first().map(|s| s.id) else {
        return;
    };
    let send = |app: &mut EstudyApp, message| app.update(AppMessage::Studies(message));
    send(app, StudiesMessage::EditSubject(Some(subject)));
    send(
        app,
        StudiesMessage::SubjectExamEdited("20/01/2027".to_string()),
    );
    if let Some(book) = app.bookshelf_state.books.first().map(|b| b.id) {
        send(app, StudiesMessage::ToggleBookLink(book));
    }
    if let Some(task) = app.projects_state.tasks.first().map(|t| t.id) {
        send(app, StudiesMessage::ToggleTaskLink(task));
    }
    match subview {
        "studies-edit" => {}
        "studies-syllabus" => {
            send(app, StudiesMessage::EditSubject(None));
            send(app, StudiesMessage::OpenSyllabus);
        }
        "studies-day" => seed_days(app),
        "studies-note" | "studies-cited" => {
            use estudy_ui::features::studies::TopicMessage;
            send(app, StudiesMessage::EditSubject(None));
            let Some(title) = app.studies_state.current_topic() else {
                return;
            };
            let body = "Só as folhas guardam os dados; os nós internos guardam **chaves**.\n\n\
                        ## Por que as folhas são ligadas\n\
                        A busca por intervalo *não volta à raiz*.\n\n\
                        > Uma árvore de ordem 100 acha um registro entre um milhão em 3 leituras.\n\n\
                        ## Balanceamento\n\
                        1. Inserir na folha certa\n\
                        2. Se passar do limite, dividir ao meio\n\
                        3. Subir a chave do meio para o pai\n\n\
                        - [x] Refazer a inserção no papel\n\
                        - [ ] Comparar com [[Heaps]]\n\
                        - [ ] Resolver a lista 3 @sexta\n\n\
                        `altura = log(n) / log(ordem)`";
            let page = TopicMessage::StartPage(title, body.to_string());
            send(app, StudiesMessage::Topic(page));
            if subview == "studies-cited" {
                let vector = "Árvore guardada em **vetor**.".to_string();
                send(
                    app,
                    StudiesMessage::SelectTopic(subject, "Heaps".to_string()),
                );
                let page = TopicMessage::StartPage("Heaps".to_string(), vector);
                send(app, StudiesMessage::Topic(page));
            }
            // O editor sai vazio nas capturas; a leitura mostra o texto.
            app.second_brain_state.editor_tab = BrainEditorTab::Preview;
        }
        "studies-inbox" => app.update(AppMessage::Navigate(AppRoute::SecondBrain)),
        "studies-review" => {
            send(app, StudiesMessage::EditSubject(None));
            send(app, StudiesMessage::StartReview);
            send(app, StudiesMessage::RevealAnswer);
        }
        "studies-focus" => {
            send(app, StudiesMessage::EditSubject(None));
            send(app, StudiesMessage::StartSubjectFocus(subject));
        }
        _ => app.studies_state.load_from_parts(
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    }
}

/// Semana com blocos registrados e passos na tarefa atual.
fn seed_focus_day(app: &mut EstudyApp, capture: bool) {
    let now = SystemClock.now();
    let focus = &mut app.focus_state;
    for (days, hour, title, minutes) in [
        (2, 9, "Integrais múltiplas", 75),
        (1, 10, "Árvores B+ e AVL", 100),
        (0, 9, "Integrais múltiplas", 25),
        (0, 10, "Inglês Técnico", 25),
    ] {
        let date = now.date_naive() - chrono::Days::new(days);
        if let Some(start) = date.and_hms_opt(hour, 5, 0) {
            focus.log.push(FocusLogEntry {
                title: title.to_string(),
                started_at: start.and_utc(),
                minutes,
            });
        }
    }
    focus.completed_cycles_today = 2;
    focus.today_focused_minutes = 50;
    if let Some(task) = app.projects_state.tasks.first_mut() {
        for step in ["Exercícios 1 a 4", "Exercícios 5 a 8", "Conferir gabarito"] {
            let _ = task.add_checklist_item(step);
        }
    }
    if capture {
        app.update(AppMessage::Focus(FocusMessage::Start));
        app.update(AppMessage::Focus(FocusMessage::TickSeconds(25 * 60)));
    }
}

/// Tarefas com dia de fazer e prazo para as capturas.
fn seed_deadlines(app: &mut EstudyApp, open_modal: bool) {
    let send = |app: &mut EstudyApp, message| app.update(AppMessage::Projects(message));
    for text in [
        "Lista 3 de Cálculo amanhã, prazo sexta",
        "Ler capítulo 4 hoje, prazo sábado",
        "Resumo de Redes sexta, prazo segunda",
        "Trabalho final de Redes, prazo 08/01",
    ] {
        send(
            app,
            ProjectsMessage::QuickTaskTitleChanged(text.to_string()),
        );
        send(app, ProjectsMessage::CreateQuickTask);
    }
    let first = app.projects_state.tasks.iter().rev().nth(3).map(|t| t.id);
    if let Some(id) = first.filter(|_| open_modal) {
        send(app, ProjectsMessage::OpenEditTaskModal(id));
    }
}

/// Tarefas com dia e prazo, a rotina e a janela de fechar o dia aberta.
fn seed_close_day(app: &mut EstudyApp) {
    seed_deadlines(app, false);
    seed_routine(app);
    let today = SystemClock.now().date_naive();
    let ids: Vec<_> = app
        .projects_state
        .tasks
        .iter()
        .take(3)
        .map(|t| t.id)
        .collect();
    for id in &ids {
        app.update(AppMessage::Projects(ProjectsMessage::PlanDay(
            *id,
            Some(today),
        )));
    }
    app.update(AppMessage::Navigate(AppRoute::Home));
    app.update(AppMessage::Ritual(RitualMessage::Accept(Invite::CloseDay)));
    let tomorrow = NextStep::Day(today + chrono::Duration::days(1));
    app.update(AppMessage::Ritual(RitualMessage::Decide(ids[0], tomorrow)));
}

/// Semana com textos, prazos, adiamentos e uma prova à frente.
fn seed_review(app: &mut EstudyApp) {
    let today = SystemClock.now().date_naive();
    seed_deadlines(app, false);
    seed_routine(app);
    app.update(AppMessage::Navigate(AppRoute::Studies));
    seed_days(app);
    if let Some(subject) = app.studies_state.subjects.first_mut() {
        subject.exam_date = Some(today + chrono::Duration::days(11));
    }
    if let Some(task) = app.projects_state.tasks.first() {
        for _ in 0..4 {
            app.rituals.postpone(task.id);
        }
    }
    choose_priorities(app, today);
    app.update(AppMessage::Ritual(RitualMessage::Accept(
        Invite::ReviewWeek,
    )));
}

/// Escolhe duas prioridades para a semana seguinte à de `day`.
fn choose_priorities(app: &mut EstudyApp, day: chrono::NaiveDate) {
    let next = estudy_domain::week_in_review(day) + chrono::Duration::days(7);
    for task in app.projects_state.tasks.iter().take(2) {
        app.rituals.toggle_priority(task.id, next);
    }
}

/// Páginas de dias para as capturas.
fn seed_days(app: &mut EstudyApp) {
    use estudy_ui::features::days::DaysMessage;
    use estudy_ui::features::studies::StudiesMessage;
    let send = |app: &mut EstudyApp, message| app.update(AppMessage::Studies(message));
    let write = |app: &mut EstudyApp, day: chrono::NaiveDate, body: &str| {
        app.update(AppMessage::Days(DaysMessage::Open(day)));
        app.update(AppMessage::SecondBrain(SecondBrainMessage::BodyChanged(
            body.to_string(),
        )));
    };
    let today = SystemClock.now().date_naive();
    send(app, StudiesMessage::EditSubject(None));
    send(app, StudiesMessage::SetTab(StudiesTab::Days));
    let past = [
        (31, "Primeira prova. Fui melhor do que achava."),
        (6, "Li deitado e dormi no meio do capítulo."),
        (2, "Entendi o **porquê** das folhas ligadas"),
        (1, "Cálculo, simulado de jacobiano"),
    ];
    for (back, body) in past {
        write(app, today - chrono::Duration::days(back), body);
    }
    write(
        app,
        today,
        "Dia bom. A parte de dividir o nó finalmente fez sentido depois de desenhar.\n\
         Ver [[Heaps]].\n\n\
         ## Para não esquecer\n\
         - [ ] Perguntar ao professor sobre a prova\n\
         - [ ] Devolver o livro na biblioteca @sexta\n\
         - [x] Mandar o trabalho\n\n\
         > Estudar de manhã rendeu mais do que ontem à noite.",
    );
    app.second_brain_state.editor_tab = BrainEditorTab::Preview;
}

/// Um ano de blocos inventados, os de hoje com nome e anotação, e a aba ou o período pedidos.
fn seed_garden(app: &mut EstudyApp, subview: &str) {
    let now = SystemClock.now();
    let subjects: Vec<_> = app
        .studies_state
        .subjects
        .iter()
        .map(|subject| (subject.id, subject.name.clone()))
        .collect();
    let days = (0_u32..360).rev();
    app.garden_state.blocks = days
        .flat_map(|back| {
            let count = if back == 0 { 7 } else { (back * 7 + 3) % 5 };
            (0..count).map(move |n| (back, n))
        })
        .filter_map(|(back, n)| {
            let mix = (back * 31 + n * 17) % 97;
            let date = now.date_naive() - chrono::Days::new(u64::from(back));
            let start = date.and_hms_opt(8 + n * 2 + mix % 2, (mix % 12) * 5, 0)?;
            let subject = subjects.get(mix as usize % (subjects.len() + 1));
            Some(GardenBlock {
                id: EntityId::new_v7(),
                title: subject.map(|(_, name)| format!("Lista {} · {name}", 1 + mix % 9)),
                area: subject.map(|(_, name)| name.clone()),
                task_id: None,
                subject_id: subject.map(|(id, _)| *id),
                started_at: start.and_utc(),
                minutes: [25, 50, 15, 25, 25, 50, 20, 12][mix as usize % 8],
                interrupted: mix % 8 == 7 || (back, n) == (0, 6),
                reading: mix % 11 == 0,
                questions: if mix % 3 == 0 { (12, 10) } else { (0, 0) },
                note: (mix % 2 == 0)
                    .then(|| "Fechei os exercícios 4 a 7. Falta revisar o sinal.".to_string()),
                species: Species::ALL[mix as usize % 11],
            })
        })
        .collect();
    let today = now.date_naive();
    app.achievements.log.earned.insert(Medal::FirstBook, today);
    app.achievements
        .log
        .toggle(Prize::Garden(Ornament::Lantern));
    let mut send = |message| app.update(AppMessage::Garden(message));
    match subview {
        "garden-week" => send(GardenMessage::SetSpan(GardenSpan::Week)),
        "garden-month" => send(GardenMessage::SetSpan(GardenSpan::Month)),
        "garden-year" => send(GardenMessage::SetSpan(GardenSpan::Year)),
        "garden-herbarium" => send(GardenMessage::OpenSpecies(Species::Ipe)),
        "garden-rhythm" => send(GardenMessage::SetTab(GardenTab::Rhythm)),
        "garden-nursery" => send(GardenMessage::Touch(GardenTouch::Nursery)),
        _ => {}
    }
    app.focus_state.seed = Species::Ipe;
    app.focus_state.completed_cycles_today = 6;
    app.focus_state.daily_cycles_goal = 8;
}

/// Conquistas no meio do caminho; em `awards-missed`, com uma proteção usada ontem.
fn seed_awards(app: &mut EstudyApp, subview: &str) {
    let today = SystemClock.now().date_naive();
    let back = |days: u64| today - chrono::Days::new(days);
    let state = &mut app.achievements;
    state.tally = [
        (Medal::HundredBlocks, 64),
        (Medal::FirmTopics, 8),
        (Medal::LearnedFromErrors, 6),
        (Medal::ConnectedNotes, 11),
        (Medal::FullShelf, 2),
        (Medal::ThousandPages, 742),
        (Medal::Highlighter, 9),
        (Medal::CleanDesk, 4),
        (Medal::LookingBack, 1),
        (Medal::NoRush, 7),
        (Medal::HandsInSoil, 38),
    ]
    .into();
    state.log.earned = [
        (Medal::FirstBlock, back(21)),
        (Medal::TenBlocks, back(14)),
        (Medal::BeforeSunrise, back(11)),
        (Medal::CardsOnTable, back(8)),
        (Medal::FirstBook, back(5)),
        (Medal::RoundDay, back(19)),
        (Medal::OneWeek, back(10)),
        (Medal::WelcomeBack, back(17)),
    ]
    .into();
    state.log.toggle(Prize::Pet(Headwear::Flower));
    state.log.toggle(Prize::Garden(Ornament::Lantern));
    let blank = [12, 30, 31, 32];
    let missed = subview == "awards-missed";
    state.active = (0..45)
        .filter(|days| !blank.contains(days) && (!missed || *days != 1))
        .map(back)
        .collect();
    state.streak = DayStreak::of(&state.active, today);
    state.tally.insert(Medal::OneMonth, state.streak.best);
    state.tab = match subview {
        "awards-streak" | "awards-missed" => AchievementsTab::Streak,
        "awards-items" => AchievementsTab::Items,
        _ => AchievementsTab::Medals,
    };
}

/// Play numa tarefa: a escolha da duração ou, em `focus-capsule`, o foco já em andamento.
fn seed_focus_request(app: &mut EstudyApp, subview: &str) {
    seed_tasks_demo(app);
    let Some(task_id) = app.projects_state.tasks.first().map(|task| task.id) else {
        return;
    };
    app.update(AppMessage::Projects(ProjectsMessage::StartFocusForTask(
        task_id,
    )));
    if subview == "focus-capsule" {
        app.update(AppMessage::Projects(ProjectsMessage::ConfirmFocus(
            estudy_domain::PomodoroPreset::Classic25_5,
        )));
    }
}

/// Abas e estados da Leitura para a captura.
fn apply_reading_subview(app: &mut EstudyApp, subview: &str) {
    let tab = match subview {
        "reading-diary" => ReadingTab::Diary,
        "reading-quotes" => ReadingTab::Quotes,
        "reading-pace" => ReadingTab::Pace,
        "reading-list" => {
            app.update(AppMessage::Bookshelf(BookshelfMessage::SetLibraryView(
                LibraryView::List,
            )));
            return;
        }
        COVERS_DEMO => return,
        COVER_PICKER_DEMO => {
            app.update(AppMessage::Bookshelf(BookshelfMessage::OpenCoverPicker));
            return;
        }
        "reading-empty" => {
            app.bookshelf_state.logs.clear();
            app.bookshelf_state
                .load_from_parts(Vec::new(), Vec::new(), 12, 2026);
            return;
        }
        _ => {
            app.update(AppMessage::Bookshelf(BookshelfMessage::ToggleDetails));
            return;
        }
    };
    app.update(AppMessage::Bookshelf(BookshelfMessage::SetTab(tab)));
}

/// Abas de Ajustes, com rotina e cópias de exemplo.
fn apply_settings_subview(app: &mut EstudyApp, subview: &str) {
    let tab = match subview {
        "settings-day" => SettingsTab::Day,
        "settings-agents" => SettingsTab::Agents,
        "settings-shortcuts" => SettingsTab::Shortcuts,
        "settings-plain" | "settings-look" => SettingsTab::Appearance,
        "settings-pet" => SettingsTab::Pet,
        _ => SettingsTab::Data,
    };
    seed_tasks_demo(app);
    app.update(AppMessage::Settings(SettingsMessage::SetTab(tab)));
    let state = &mut app.settings_state;
    state.folder = "/home/voce/.local/share/estudy".to_string();
    state.copies = ["Hoje, 09:12", "Ontem, 08:47", "Anteontem, 10:05"]
        .map(|when| CopyEntry {
            path: String::new(),
            when: when.to_string(),
            detail: "automática · 500 KB".to_string(),
        })
        .to_vec();
    state.agents.found = [
        ("antigravity", "Antigravity", true),
        ("claude", "Claude Code", true),
        ("cursor", "Cursor", false),
    ]
    .map(|(id, name, connected)| AgentApp {
        id,
        name,
        connected,
    })
    .to_vec();
    state.agents.missing = vec!["Codex", "Copilot", "Devin", "Gemini CLI"];
    state.version.newer = Some("0.13.0".to_string());
    state.version.can_install = true;
    state.version.stage = UpdateStage::Found;
    state.agents.may_write = true;
    state.agents.log = [
        ("Nova tarefa: Ler capítulo 3", "Feito · Hoje, 09:12"),
        ("Cartões em Inglês: 12", "Feito · Hoje, 09:10"),
        ("Novo compromisso: Dentista", "Não liberado · Ontem, 18:40"),
    ]
    .map(|(what, detail)| AgentEntry {
        what: what.to_string(),
        detail: detail.to_string(),
    })
    .to_vec();
    state.restoring = (subview == "settings-restore").then_some(1);
    state.texture = subview != "settings-plain";
    let prompt = match subview {
        "settings-lock" => LockMessage::Lock,
        "settings-password" => LockMessage::Ask(LockPrompt::Change),
        "settings-allow" => LockMessage::Ask(LockPrompt::AllowWrites),
        _ => return,
    };
    app.lock.has_password = true;
    app.update(AppMessage::Lock(prompt));
}

/// Estados da tela de Hábitos.
fn apply_habits_subview(app: &mut EstudyApp, subview: &str) {
    match subview {
        "habits-empty" => app.habits_state.habits.clear(),
        "habits-month" => app.habits_state.tab = HabitsTab::Month,
        "habits-rhythm" => app.habits_state.tab = HabitsTab::Rhythm,
        "habits-edit" => {
            if let Some(id) = app.habits_state.habits.first().map(|h| h.id) {
                app.update(AppMessage::Habits(HabitsMessage::EditHabit(Some(id))));
            }
        }
        _ => {}
    }
}

fn apply_home_subview(app: &mut EstudyApp, subview: &str) {
    match subview {
        "home-edit" => {
            app.update(AppMessage::HomeLayout(LayoutMessage::ToggleEditing));
        }
        "home-demo" => {
            seed_garden(app, "garden-demo");
            app.home_prefs.city = "Recife".to_string();
            app.update(AppMessage::WeatherLoaded(Ok(estudy_ui::WeatherSnapshot {
                temp_c: 26,
                code: 2,
                hours: vec![(16, 27), (18, 24), (20, 21)],
            })));
            app.update(AppMessage::Focus(FocusMessage::Start));
            app.update(AppMessage::Focus(FocusMessage::TickSeconds(558)));
            app.focus_state.completed_cycles_today = 2;
            app.focus_state.today_focused_minutes = 50;
            apply_home_subview(app, "home-pending");
        }
        "home-plan" => {
            apply_home_subview(app, "home-demo");
            app.update(AppMessage::Home(HomeMessage::OpenPopup(HomePopup::Free {
                period: "Noite",
                start: 18 * 60,
                end: 22 * 60,
                draft: String::new(),
            })));
        }
        "home-event" => {
            apply_home_subview(app, "home-demo");
            app.update(AppMessage::Home(HomeMessage::OpenPopup(HomePopup::Event {
                title: "Bloco de revisão diária".to_string(),
                start: 9 * 60,
                end: 10 * 60,
            })));
        }
        "home-pet" => app.update(AppMessage::ToggleMascotBubble),
        "home-cheer" => app.cheer = Some("Tarefa concluída!".to_string()),
        "home-pending" => {
            if let Some(task) = app.projects_state.tasks.first_mut() {
                let late = SystemClock.now().date_naive() - chrono::Days::new(2);
                task.start_at = Some(late.to_string());
                task.due_at = Some(late.to_string());
            }
        }
        _ => {}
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
    fn boot_sample_screenshot(
        clock: Arc<dyn ClockPort>,
        projects_state: ProjectsState,
        calendar_state: CalendarState,
        opts: ScreenshotOptions,
    ) -> Self {
        let home_state = HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace(
            "Estudante".to_string(),
        )));
        let mut app = EstudyApp::with_state(clock, home_state, projects_state, calendar_state);
        app.set_wallet(wallet_desk::sample(
            SystemClock.now(),
            wallet_desk::Sample::Usual,
        ));
        apply_screenshot_overrides(&mut app, &opts);
        Self {
            app,
            conn: None,
            profile_id: None,
            app_paths: None,
            audio: None,
            last_focus_tick: None,
            last_fts_query: None,
            log_guard: None,
            screenshot_opts: Some(opts),
            saved_prefs: None,
            seen_version: None,
        }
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
        let now = SystemClock.now();
        let projects_state = ProjectsState::sample(now.date_naive(), now);
        let calendar_state = CalendarState::sample(now.date_naive(), now, &projects_state.projects);

        if let Some(opts) = screenshot_opts.as_ref().filter(|_| cli_dir.is_none()) {
            return Self::boot_sample_screenshot(
                clock,
                projects_state,
                calendar_state,
                opts.clone(),
            );
        }

        let paths_res = AppPaths::resolve(cli_dir).and_then(|paths| {
            paths.ensure_dirs()?;
            Ok(paths)
        });

        let log_guard = paths_res
            .as_ref()
            .ok()
            .and_then(|paths| init_structured_logging(&paths.logs_dir()));

        match paths_res.and_then(|paths| {
            let db_res = open_and_migrate_with_paths(&paths)?;
            Ok((paths, db_res))
        }) {
            Ok((paths, (conn, profile_id, display_name))) => Self::boot_loaded_shell(
                clock,
                projects_state,
                calendar_state,
                conn,
                profile_id,
                display_name,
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
                let mut app = EstudyApp::with_state(
                    clock,
                    HomeLoadState::Error(err.to_string()),
                    projects_state,
                    calendar_state,
                );
                // Dinheiro de exemplo não pode passar por dinheiro da pessoa.
                app.finance_state = estudy_ui::FinanceState::default();
                if let Some(opts) = &screenshot_opts {
                    apply_screenshot_overrides(&mut app, opts);
                }
                Self {
                    app,
                    conn: None,
                    profile_id: None,
                    app_paths: None,
                    audio: None,
                    last_focus_tick: None,
                    last_fts_query: None,
                    log_guard,
                    screenshot_opts,
                    saved_prefs: None,
                    seen_version: None,
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn boot_loaded_shell(
        clock: Arc<dyn ClockPort>,
        mut projects_state: ProjectsState,
        mut calendar_state: CalendarState,
        conn: Connection,
        profile_id: EntityId,
        display_name: String,
        app_paths: AppPaths,
        boot_started: Instant,
        log_guard: Option<WorkerGuard>,
        screenshot_opts: Option<ScreenshotOptions>,
    ) -> Self {
        let today = clock.now().date_naive();
        // Banco vazio abre vazio: tarefas, compromissos e notas de exemplo não são de ninguém.
        projects_state.projects = SqliteProjectRepository::list_projects(&conn).unwrap_or_default();
        projects_state.tasks = SqliteProjectRepository::list_tasks(&conn).unwrap_or_default();
        projects_state.weekly_focus_ids.clear();
        projects_state.selected_project_id = projects_state.projects.first().map(|proj| proj.id);
        calendar_state.events = SqliteCalendarRepository::list_events(&conn).unwrap_or_default();
        let today_focus = SqliteFocusRepository::today_focus_minutes(&conn, today).unwrap_or(0);
        let mut home_data = HomeDashboardData::sample_workspace(display_name);
        if let Some(saved_track) = spotify::load_saved_spotify_track(&app_paths) {
            home_data.spotify.set_track(Some(saved_track));
        }
        let home_state = HomeLoadState::Ready(Box::new(home_data));
        let mut app = EstudyApp::with_state(clock, home_state, projects_state, calendar_state);
        // Banco vazio abre sem hábitos: os de exemplo não são de ninguém.
        app.habits_state.habits = SqliteHabitsRepository::list_habits(&conn).unwrap_or_default();
        app.second_brain_state
            .load_notes(SqliteSecondBrainRepository::list_notes(&conn).unwrap_or_default());
        // Sem matérias, a tela abre vazia: dados de exemplo não se misturam aos da pessoa.
        if let Ok(studies) = SqliteStudiesRepository::load_all(&conn) {
            app.studies_state.load_from_parts(
                studies.subjects,
                studies.reviews,
                studies.flashcards,
                studies.error_notes,
                studies.sessions,
            );
            app.studies_state.load_topics(studies.topics);
        }
        // Banco vazio abre a estante vazia: livros de exemplo não são de ninguém.
        if let Ok(shelf) = SqliteBookshelfRepository::load_all(&conn, today.year()) {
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
        app.focus_state.today_focused_minutes = today_focus;
        let monday = today - chrono::Days::new(u64::from(today.weekday().num_days_from_monday()));
        let week = SqliteFocusRepository::list_since(&conn, monday).unwrap_or_default();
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
        app.garden_state.blocks =
            SqliteFocusRepository::garden_blocks(&conn).unwrap_or_else(|err| {
                tracing::warn!(target: "estudy.desktop", error = %err, "jardim não carregado");
                Vec::new()
            });
        app.finance_state = finance_desk::read(&conn);
        app_prefs::load(&conn, &app_paths, &mut app);
        app.set_wallet(wallet_desk::read(&conn, &profile_id));
        data_desk::refresh(&mut app, &app_paths);
        app.lock.has_password = PasswordLock::is_set(&conn).unwrap_or(false);
        let saved_prefs = screenshot_opts.is_none().then(|| AppPrefs::of(&app));
        // Depois do retrato: medalha entregue agora ainda precisa ser gravada.
        app.start_achievements();
        // A captura de tela não consulta a rede.
        if screenshot_opts.is_none() {
            app.pending_weather_city =
                Some(app.home_prefs.city.clone()).filter(|city| !city.is_empty());
        }
        let boot_ms = u64::try_from(boot_started.elapsed().as_millis()).unwrap_or(u64::MAX);
        tracing::info!(
            target: "estudy.desktop",
            service_version = env!("CARGO_PKG_VERSION"),
            boot_ms,
            renderer = "wgpu",
            "aplicativo desktop inicializado"
        );
        if let Some(opts) = &screenshot_opts {
            apply_screenshot_overrides(&mut app, opts);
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

    /// Remonta o app com o que está no banco agora, na mesma tela.
    fn reload(&mut self) -> Result<(), StorageError> {
        let (Some(conn), Some(paths)) = (&self.conn, self.app_paths.clone()) else {
            return Ok(());
        };
        let (profile_id, name) = ensure_default_profile(conn)?;
        // Sem a conexão, descartar o estado antigo não grava nada por cima do restaurado.
        let Some(conn) = self.conn.take() else {
            return Ok(());
        };
        let now = SystemClock.now();
        let projects = ProjectsState::sample(now.date_naive(), now);
        let calendar = CalendarState::sample(now.date_naive(), now, &projects.projects);
        let mut fresh = Self::boot_loaded_shell(
            Arc::new(SystemClock),
            projects,
            calendar,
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
        let effects = self.app.update_with_effects(message);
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

    fn persist_habits_and_notes(
        conn: &mut Connection,
        habits: &[estudy_domain::Habit],
        notes: &[estudy_domain::KnowledgeNote],
        dirty_habits: &[EntityId],
        deleted_habits: &[EntityId],
        dirty_notes: &[EntityId],
        deleted_notes: &[EntityId],
    ) -> usize {
        let now_utc = SystemClock.now();
        let mut persisted = 0_usize;
        for habit_id in dirty_habits {
            if let Some(habit) = habits.iter().find(|item| item.id == *habit_id)
                && SqliteHabitsRepository::save_habit(conn, habit, now_utc).is_ok()
            {
                persisted += 1;
            }
        }
        for habit_id in deleted_habits {
            if SqliteHabitsRepository::delete_habit(conn, habit_id, now_utc).is_ok() {
                persisted += 1;
            }
        }
        for note_id in dirty_notes {
            if let Some(note) = notes.iter().find(|item| item.id == *note_id)
                && SqliteSecondBrainRepository::save_note(conn, note).is_ok()
            {
                persisted += 1;
            }
        }
        for note_id in deleted_notes {
            if SqliteSecondBrainRepository::delete_note(conn, note_id, now_utc).is_ok() {
                persisted += 1;
            }
        }
        persisted
    }

    fn persist_studies_changes(
        conn: &Connection,
        studies: &StudiesState,
        s_batch: &StudiesDirtyBatch,
        now_utc: chrono::DateTime<Utc>,
    ) -> usize {
        let mut persisted = 0_usize;
        for sub_id in &s_batch.dirty_subject_ids {
            if let Some(sub) = studies.subjects.iter().find(|s| s.id == *sub_id)
                && SqliteStudiesRepository::save_subject(conn, sub, now_utc).is_ok()
            {
                persisted += 1;
            }
        }
        for sub_id in &s_batch.deleted_subject_ids {
            if SqliteStudiesRepository::delete_subject(conn, sub_id, now_utc).is_ok() {
                persisted += 1;
            }
        }

        let ensure_subject = |sub_id: &EntityId| {
            if let Some(sub) = studies.subjects.iter().find(|s| &s.id == sub_id) {
                let _ = SqliteStudiesRepository::save_subject(conn, sub, now_utc);
            }
        };

        for rev_id in &s_batch.dirty_review_ids {
            if let Some(rev) = studies.reviews.iter().find(|r| r.id == *rev_id) {
                ensure_subject(&rev.subject_id);
                if SqliteStudiesRepository::save_review(conn, rev, now_utc).is_ok() {
                    persisted += 1;
                }
            }
        }
        for rev_id in &s_batch.deleted_review_ids {
            if SqliteStudiesRepository::delete_review(conn, rev_id, now_utc).is_ok() {
                persisted += 1;
            }
        }

        for fc_id in &s_batch.dirty_flashcard_ids {
            if let Some(fc) = studies.flashcards.iter().find(|f| f.id == *fc_id) {
                ensure_subject(&fc.subject_id);
                if SqliteStudiesRepository::save_flashcard(conn, fc, now_utc).is_ok() {
                    persisted += 1;
                }
            }
        }
        for fc_id in &s_batch.deleted_flashcard_ids {
            if SqliteStudiesRepository::delete_flashcard(conn, fc_id, now_utc).is_ok() {
                persisted += 1;
            }
        }

        for err_id in &s_batch.dirty_error_ids {
            if let Some(err) = studies.error_notes.iter().find(|e| e.id == *err_id) {
                ensure_subject(&err.subject_id);
                if SqliteStudiesRepository::save_error_note(conn, err, now_utc).is_ok() {
                    persisted += 1;
                }
            }
        }
        for err_id in &s_batch.deleted_error_ids {
            if SqliteStudiesRepository::delete_error_note(conn, err_id, now_utc).is_ok() {
                persisted += 1;
            }
        }

        // Apagar antes de salvar: o mesmo nome pode ter sido recriado no mesmo lote.
        for topic_id in &s_batch.deleted_topic_ids {
            if SqliteStudiesRepository::delete_topic(conn, topic_id, now_utc).is_ok() {
                persisted += 1;
            }
        }
        for topic_id in &s_batch.dirty_topic_ids {
            if let Some(topic) = studies.topics.iter().find(|t| t.id == *topic_id) {
                ensure_subject(&topic.subject_id);
                if SqliteStudiesRepository::save_topic(conn, topic, now_utc).is_ok() {
                    persisted += 1;
                }
            }
        }
        for session_id in &s_batch.deleted_session_ids {
            if SqliteStudiesRepository::delete_study_session(conn, session_id, now_utc).is_ok() {
                persisted += 1;
            }
        }
        for session in &s_batch.pending_sessions {
            ensure_subject(&session.subject_id);
            if SqliteStudiesRepository::insert_study_session(conn, session, now_utc).is_ok() {
                persisted += 1;
            }
        }

        persisted
    }

    fn persist_bookshelf_changes(
        conn: &mut Connection,
        bookshelf: &BookshelfState,
        b_batch: &BookshelfDirtyBatch,
        now_utc: chrono::DateTime<Utc>,
    ) -> usize {
        let mut persisted = 0_usize;
        for shelf_id in &b_batch.dirty_shelf_ids {
            if let Some(shelf) = bookshelf.shelves.iter().find(|s| s.id == *shelf_id)
                && SqliteBookshelfRepository::save_shelf(conn, shelf, now_utc).is_ok()
            {
                persisted += 1;
            }
        }
        for shelf_id in &b_batch.deleted_shelf_ids {
            if SqliteBookshelfRepository::delete_shelf(conn, shelf_id, now_utc).is_ok() {
                persisted += 1;
            }
        }

        for book_id in &b_batch.dirty_book_ids {
            if let Some(book) = bookshelf.books.iter().find(|b| b.id == *book_id) {
                for shelf_id in &book.shelf_ids {
                    if let Some(shelf) = bookshelf.shelves.iter().find(|s| &s.id == shelf_id) {
                        let _ = SqliteBookshelfRepository::save_shelf(conn, shelf, now_utc);
                    }
                }
                if SqliteBookshelfRepository::save_book(conn, book, now_utc).is_ok() {
                    persisted += 1;
                }
            }
        }
        for book_id in &b_batch.deleted_book_ids {
            if SqliteBookshelfRepository::delete_book(conn, book_id, now_utc).is_ok() {
                persisted += 1;
            }
        }

        for log in &b_batch.pending_logs {
            if let Some(book) = bookshelf.books.iter().find(|b| b.id == log.book_id) {
                let _ = SqliteBookshelfRepository::save_book(conn, book, now_utc);
            }
            if SqliteBookshelfRepository::insert_reading_log(conn, log).is_ok() {
                persisted += 1;
            }
        }

        if b_batch.annual_goal_dirty
            && SqliteBookshelfRepository::save_annual_goal(
                conn,
                bookshelf.goal_year,
                bookshelf.annual_goal_books,
                now_utc,
            )
            .is_ok()
        {
            persisted += 1;
        }

        persisted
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
        let mut persisted = Self::persist_habits_and_notes(
            conn,
            &self.app.habits_state.habits,
            &self.app.second_brain_state.notes,
            &dirty_habits,
            &deleted_habits,
            &dirty_notes,
            &deleted_notes,
        );
        persisted +=
            Self::persist_studies_changes(conn, &self.app.studies_state, &studies_batch, now_del);
        persisted += Self::persist_bookshelf_changes(
            conn,
            &self.app.bookshelf_state,
            &bookshelf_batch,
            now_del,
        );
        persisted += Self::persist_project_changes(
            conn,
            &self.app.projects_state,
            &dirty_projects,
            &dirty_tasks,
            &deleted_tasks,
            now_del,
        );
        persisted += Self::persist_calendar_changes(
            conn,
            &self.app.calendar_state.events,
            &dirty_events,
            &deleted_events,
            now_del,
        );

        if let Some(profile_id) = &self.profile_id {
            let worked = !pending_focus.is_empty();
            let (saved, credits) =
                Self::persist_focus(conn, profile_id, pending_focus, &focus_details);
            persisted += saved;
            for (session, coins) in credits {
                self.app.focus_credited(session, coins);
            }
            if worked {
                self.app.set_wallet(wallet_desk::read(conn, profile_id));
            }
        }

        let elapsed_us = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX);
        tracing::debug!(
            target: "estudy.desktop",
            dirty_projects = dirty_projects.len(),
            dirty_tasks = dirty_tasks.len(),
            dirty_events = dirty_events.len(),
            persisted,
            elapsed_us,
            "persistência seletiva concluída"
        );
    }

    /// Os detalhes vêm depois: completam blocos que podem ter acabado de entrar.
    /// Devolve também as moedas que cada bloco rendeu.
    fn persist_focus(
        conn: &mut Connection,
        profile_id: &EntityId,
        blocks: Vec<FocusSessionDraft>,
        details: &[FocusDetails],
    ) -> (usize, Vec<(EntityId, i64)>) {
        let mut persisted = 0;
        let mut credits = Vec::new();
        for block in blocks {
            match SqliteFocusRepository::record_session(
                conn,
                LOCAL_WALLET_SECRET,
                profile_id,
                block,
                None,
            ) {
                Ok(outcome) => {
                    persisted += 1;
                    credits.push((outcome.session_id, outcome.awarded_coins));
                }
                Err(err) => {
                    tracing::warn!(target: "estudy.desktop", error = %err, "bloco de foco não gravado");
                }
            }
        }
        for item in details {
            match SqliteFocusRepository::save_details(conn, item, SystemClock.now()) {
                Ok(()) => persisted += 1,
                Err(err) => {
                    tracing::warn!(target: "estudy.desktop", error = %err, "detalhes do bloco não gravados");
                }
            }
        }
        (persisted, credits)
    }

    fn persist_project_changes(
        conn: &mut Connection,
        projects_state: &ProjectsState,
        dirty_projects: &[EntityId],
        dirty_tasks: &[EntityId],
        deleted_tasks: &[EntityId],
        now_del: chrono::DateTime<Utc>,
    ) -> usize {
        let mut persisted = 0_usize;
        for proj_id in dirty_projects {
            if let Some(project) = projects_state
                .projects
                .iter()
                .find(|item| item.id == *proj_id)
                && SqliteProjectRepository::save_project(conn, project, None).is_ok()
            {
                persisted += 1;
            }
        }
        for task_id in dirty_tasks {
            if let Some(task) = projects_state.tasks.iter().find(|item| item.id == *task_id)
                && SqliteProjectRepository::save_task(conn, task, None).is_ok()
            {
                persisted += 1;
            }
        }
        for task_id in deleted_tasks {
            if SqliteProjectRepository::soft_delete_task(conn, task_id, now_del).is_ok() {
                persisted += 1;
            }
        }
        persisted
    }

    fn persist_calendar_changes(
        conn: &mut Connection,
        events: &[estudy_domain::CalendarEvent],
        dirty_events: &[EntityId],
        deleted_events: &[EntityId],
        deleted_at: chrono::DateTime<Utc>,
    ) -> usize {
        let mut count = 0usize;
        for event_id in dirty_events {
            if let Some(event) = events.iter().find(|item| item.id == *event_id)
                && SqliteCalendarRepository::save_event(conn, event, None).is_ok()
            {
                count += 1;
            }
        }
        for event_id in deleted_events {
            if SqliteCalendarRepository::soft_delete_event(conn, event_id, deleted_at).is_ok() {
                count += 1;
            }
        }
        count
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

fn init_structured_logging(logs_dir: &Path) -> Option<WorkerGuard> {
    let appender = tracing_appender::rolling::daily(logs_dir, "estudy.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(appender);
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    let file_layer = tracing_subscriber::fmt::layer()
        .json()
        .with_writer(non_blocking)
        .with_target(true)
        .with_current_span(false);

    if tracing_subscriber::registry()
        .with(filter)
        .with(file_layer)
        .try_init()
        .is_ok()
    {
        Some(guard)
    } else {
        None
    }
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

fn open_and_migrate_with_paths(
    paths: &AppPaths,
) -> Result<(Connection, EntityId, String), StorageError> {
    let mut conn = open_connection(&paths.db_path())?;
    apply_migrations(&mut conn, Some(&paths.backups_dir()), Utc::now())?;
    let (profile_id, name) = ensure_default_profile(&conn)?;
    Ok((conn, profile_id, name))
}

fn ensure_default_profile(conn: &Connection) -> Result<(EntityId, String), StorageError> {
    let existing: Option<(String, String)> = conn
        .query_row(
            "SELECT id, display_name FROM local_profiles WHERE deleted_at IS NULL ORDER BY created_at ASC LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .ok();

    if let Some((raw_id, name)) = existing
        && let Ok(parsed_id) = EntityId::parse(&raw_id)
    {
        return Ok((parsed_id, name));
    }

    let entity_id = EntityId::new_v7();
    let now = Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true);
    let default_name = "Estudante".to_string();
    conn.execute(
        "INSERT INTO local_profiles (id, display_name, created_at, updated_at) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![entity_id.to_string(), default_name, now, now],
    )?;
    Ok((entity_id, default_name))
}

/// Janela normal, ou a de captura com o tamanho pedido.
fn window_settings(capture: Option<&ScreenshotOptions>) -> iced::window::Settings {
    let mut window = iced::window::Settings {
        size: iced::Size::new(1360.0, 840.0),
        position: iced::window::Position::Centered,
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
