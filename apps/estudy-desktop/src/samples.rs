//! Dados de exemplo e estados de tela das capturas (`--screenshot`, `--subview`).
//!
//! Só existe com a opção `samples`; o pacote publicado é compilado sem ela.

use std::sync::Arc;

use chrono::{DateTime, Days, Utc};
use estudy_domain::{
    AccountKind, CalendarViewMode, ClockPort, DayStreak, EntityId, GardenBlock, Headwear,
    LedgerEntryType, MONTH_BONUSES, Medal, Ornament, PomodoroPreset, Prize, RoutineKind,
    SignedWalletEntry, Species, SystemClock, TaskTurn, WalletBook,
};
use estudy_ui::features::focus::{FocusLogEntry, FocusMessage};
use estudy_ui::{
    AchievementsTab, AgentApp, AgentEntry, AppMessage, AppRoute, BookshelfMessage, BrainEditorTab,
    CalendarMessage, CloudStage, CloudState, CopyEntry, EstudyApp, FinanceMessage, FinanceState,
    FinanceTab, GardenMessage, GardenTab, HabitsMessage, HabitsTab, HomeDashboardData,
    HomeLoadState, HomeMessage, HomePopup, Invite, LibraryView, LockMessage, LockPrompt,
    ModeChoice, NextStep, OwnMessage, PaletteMessage, ProjectsMessage, ReadingTab, Repeat,
    RitualMessage, RoutineMessage, SecondBrainMessage, SettingsMessage, SettingsTab, ShopMessage,
    ShopTab, SliceChange, StudiesTab, TasksViewMode, UpdateStage, WalletView,
};
use estudy_ui_kit::{GardenSpan, GardenTouch};

use crate::screenshot_cli::ScreenshotOptions;
use crate::{COVER_PICKER_DEMO, COVERS_DEMO, DesktopShell};

impl DesktopShell {
    /// Tela de exemplo de uma captura, sem banco.
    pub(crate) fn boot_sample(opts: ScreenshotOptions) -> Self {
        let clock = Arc::new(SystemClock);
        let home = HomeDashboardData::sample_workspace("Estudante".to_string());
        let mut app = EstudyApp::new(clock, HomeLoadState::Ready(Box::new(home)));
        app.set_wallet(wallet(SystemClock.now(), Sample::Usual));
        apply_overrides(&mut app, &opts);
        let mut shell = Self::without_data(app);
        shell.screenshot_opts = Some(opts);
        shell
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

pub fn apply_overrides(app: &mut EstudyApp, opts: &ScreenshotOptions) {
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
        name if name.starts_with("ritual-") => apply_ritual_subview(app, name),
        name if name.starts_with("awards-") => seed_awards(app, name),
        name if name.starts_with("garden-") => seed_garden(app, name),
        name if name.starts_with("tasks-") => seed_deadlines(app, name.ends_with("modal")),
        name if name.starts_with("habits-") => apply_habits_subview(app, name),
        name if name.starts_with("reading-") => apply_reading_subview(app, name),
        name if name.starts_with("settings-") => apply_settings_subview(app, name),
        name if name.starts_with("finance-") => apply_finance_subview(app, name),
        name if name.starts_with("wear:") => wear(app, &name["wear:".len()..]),
        name if name.starts_with("shop-") => apply_shop_subview(app, name),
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
        "studies-today" => {
            send(app, StudiesMessage::EditSubject(None));
            send(app, StudiesMessage::SetTab(StudiesTab::Today));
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

/// Convites, fechamento do dia e revisão (`--subview ritual-*`).
fn apply_ritual_subview(app: &mut EstudyApp, subview: &str) {
    let today = SystemClock.now().date_naive();
    match subview {
        "ritual-close" => seed_close_day(app),
        "ritual-review" => seed_review(app),
        "ritual-invite" => app.rituals.close_at = 0,
        "ritual-closed" => {
            app.rituals.close_at = 0;
            app.update(AppMessage::Ritual(RitualMessage::Accept(Invite::CloseDay)));
            app.update(AppMessage::Ritual(RitualMessage::ConfirmClose));
        }
        "ritual-home" => {
            app.rituals.close_at = 0;
            choose_priorities(app, today - chrono::Duration::days(7));
        }
        _ => {}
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
    let habits: Vec<_> = app
        .habits_state
        .habits
        .iter()
        .take(2)
        .map(|h| h.id)
        .collect();
    for habit_id in habits {
        let message = HabitsMessage::ToggleHabitDate {
            habit_id,
            date: today,
        };
        app.update(AppMessage::Habits(message));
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
                species: Species::ALL[mix as usize * 7 % Species::ALL.len()],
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
        "garden-legends" => send(GardenMessage::OpenSpecies(Species::Constellation)),
        "garden-weeping" => {
            send(GardenMessage::OpenSpecies(Species::Constellation));
            send(GardenMessage::ShowForm(estudy_domain::Stage::Formed));
        }
        "garden-cosmic" => send(GardenMessage::OpenSpecies(Species::Cosmic)),
        "garden-christmas" => send(GardenMessage::OpenSpecies(Species::Christmas)),
        "garden-guardian" => send(GardenMessage::OpenSpecies(Species::Guardian)),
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
        "awards-profile" => AchievementsTab::Profile,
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
        "settings-plain" | "settings-look" | "settings-full" => SettingsTab::Appearance,
        "settings-pet" | "settings-pet-full" => SettingsTab::Pet,
        _ => SettingsTab::Data,
    };
    seed_tasks_demo(app);
    if subview.ends_with("-full") {
        app.set_wallet(wallet(SystemClock.now(), Sample::Full));
    }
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
    // Só na aba que trata da versão: nas outras o aviso no topo rouba a cena.
    state.version.newer = (tab == SettingsTab::Data).then(|| "9.0.0".to_string());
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
    state.cloud = CloudState {
        available: true,
        linked: subview != "settings-cloud-off" && subview != "settings-cloud-code",
        stage: match subview {
            "settings-cloud-off" => CloudStage::Off,
            "settings-cloud-code" => CloudStage::NeedsCode,
            _ => CloudStage::On("hoje, 09:12".to_string()),
        },
        ..CloudState::default()
    };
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
        "habits-history" => app.habits_state.tab = HabitsTab::History,
        "habits-only" => {
            app.habits_state.tab = HabitsTab::History;
            app.habits_state.only = app.habits_state.habits.first().map(|h| h.id);
        }
        "habits-new" => {
            app.update(AppMessage::Habits(HabitsMessage::AddIdea(3)));
        }
        "habits-two" | "habits-two-history" => {
            app.habits_state.habits.truncate(2);
            if subview == "habits-two-history" {
                app.habits_state.tab = HabitsTab::History;
            }
        }
        "habits-many" => {
            for idea in 0..5 {
                app.update(AppMessage::Habits(HabitsMessage::AddIdea(idea)));
            }
        }
        _ => {}
    }
}

fn apply_home_subview(app: &mut EstudyApp, subview: &str) {
    match subview {
        "home-add" => {
            let send = |app: &mut EstudyApp, message| app.update(AppMessage::Projects(message));
            send(
                app,
                ProjectsMessage::OpenInlineKanbanDraft(estudy_domain::TaskStatus::Todo),
            );
            let text = "Resumo do capítulo 3".to_string();
            send(app, ProjectsMessage::InlineKanbanDraftChanged(text));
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

/// Carteira de exemplo mostrada nas capturas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sample {
    /// Duas semanas de uso.
    Usual,
    /// Ninguém ganhou nada ainda.
    Empty,
    /// Há lançamentos que não conferem.
    Locked,
    /// Tudo o que a Loja vende já é da pessoa.
    Full,
}

/// Monta a carteira de exemplo; nenhuma assinatura é real.
fn wallet(now: DateTime<Utc>, kind: Sample) -> WalletView {
    let mut book = WalletBook {
        entries: Vec::new(),
        balance: 0,
        locked: kind == Sample::Locked,
        blocks: std::collections::BTreeMap::new(),
    };
    let mut add = |entry_type, amount, reference_id: String, created_at| {
        book.balance += amount;
        book.entries.push(SignedWalletEntry {
            id: EntityId::new_v7(),
            seq: 0,
            prev_hash: String::new(),
            entry_type,
            amount,
            reference_id,
            idempotency_key: String::new(),
            created_at,
            hmac_sig: String::new(),
        });
    };
    if kind != Sample::Empty {
        let titles = ["Cálculo", "Direito", "Biologia"];
        let mut blocks = Vec::new();
        let mut days = std::collections::BTreeSet::new();
        for back in (1..=16_u64).rev().filter(|back| back % 5 != 0) {
            let day = now - Days::new(back);
            add(
                LedgerEntryType::DailyCheckin,
                5,
                format!("checkin:{}", day.date_naive()),
                day,
            );
            let done = estudy_domain::checkins_in_month(&days, day.date_naive()) + 1;
            days.insert(day.date_naive());
            for (needed, coins) in MONTH_BONUSES.into_iter().filter(|(n, _)| *n == done) {
                let reference = format!("bonus:{}:{needed}", day.format("%Y-%m"));
                add(LedgerEntryType::DailyCheckin, coins, reference, day);
            }
            for (turn, title) in (0..).zip(titles) {
                let block = format!("bloco-{back}-{turn}");
                let at = day + chrono::Duration::minutes(5 + turn);
                add(LedgerEntryType::PomodoroFocus, 10, block.clone(), at);
                blocks.push((block, (50, Some(title.to_string()))));
            }
        }
        let shelf = "tabua_nogueira".to_string();
        let bought_at = now - Days::new(1) + chrono::Duration::minutes(20);
        add(LedgerEntryType::ShopPurchase, -80, shelf, bought_at);
        if kind == Sample::Full {
            for item in estudy_domain::CATALOG {
                let key = item.key.to_string();
                add(LedgerEntryType::ShopPurchase, 0, key, bought_at);
            }
        }
        book.blocks = blocks.into_iter().collect();
    }
    WalletView::Ready(Box::new(book))
}

/// Prova uma peça na tela pedida (`--subview wear:relogio_trem`); no Foco, com o bloco andando.
fn wear(app: &mut EstudyApp, key: &str) {
    let route = app.route;
    apply_shop_subview(app, &format!("shop-try:{key}"));
    app.route = route;
    if route == estudy_ui::AppRoute::Focus {
        app.update(AppMessage::Focus(FocusMessage::Start));
    }
}

/// Estados da Loja para captura (`--subview shop-*`).
fn apply_shop_subview(app: &mut EstudyApp, subview: &str) {
    use estudy_ui::AppMessage::Shop;
    let now = SystemClock.now();
    match subview {
        "shop-inventory" => app.update(Shop(ShopMessage::SetTab(ShopTab::Inventory))),
        "shop-ledger" => app.update(Shop(ShopMessage::SetTab(ShopTab::Ledger))),
        "shop-confirm" => {
            app.update(Shop(ShopMessage::Select("tema_lavanda")));
            app.update(Shop(ShopMessage::AskBuy("tema_lavanda")));
        }
        // `shop-see:raposa` escolhe a peça; `shop-try:raposa` prova no app.
        _ if subview.contains(':') => {
            let (action, wanted) = subview.split_once(':').unwrap_or_default();
            let items = estudy_domain::CATALOG.iter().map(|item| item.key);
            let mut keys = items.chain(estudy_domain::SETS.iter().map(|set| set.key));
            if let Some(key) = keys.find(|key| *key == wanted) {
                app.update(Shop(if action == "shop-try" {
                    ShopMessage::Try(key)
                } else {
                    ShopMessage::Select(key)
                }));
            }
        }
        "shop-trying" => app.update(Shop(ShopMessage::Try("tema_lavanda"))),
        "shop-pet" => app.update(estudy_ui::AppMessage::Settings(
            estudy_ui::SettingsMessage::SeeInShop(estudy_ui_kit::PetCoat::Rabbit),
        )),
        "shop-empty" => {
            app.set_wallet(wallet(now, Sample::Empty));
            app.update(Shop(ShopMessage::SetTab(ShopTab::Ledger)));
        }
        "shop-locked" => {
            app.set_wallet(wallet(now, Sample::Locked));
            app.update(Shop(ShopMessage::SetTab(ShopTab::Ledger)));
        }
        "shop-loading" => app.set_wallet(WalletView::Loading),
        "shop-error" => app.set_wallet(WalletView::Failed("o banco está ocupado".to_string())),
        "shop-hidden" => app.update(Shop(ShopMessage::SetHidden(true))),
        _ => {}
    }
}

/// Contas e temas criados pela pessoa.
fn sample_own_money(state: &mut FinanceState) {
    let day = chrono::Local::now().date_naive();
    let mut send = |message| {
        state.update(FinanceMessage::Own(message), day);
    };
    for (name, kind, balance) in [
        ("Nubank", AccountKind::Checking, "812,40"),
        ("Reserva", AccountKind::Savings, "1.500"),
        ("Vale-refeição", AccountKind::Voucher, "230"),
    ] {
        send(OwnMessage::Account(None));
        send(OwnMessage::AccountName(name.to_string()));
        send(OwnMessage::AccountKind(kind));
        send(OwnMessage::AccountBalance(balance.to_string()));
        send(OwnMessage::SaveAccount);
    }
    for (name, icon) in [("Gatos", "paw"), ("Academia", "dumbbell")] {
        send(OwnMessage::Theme(None));
        send(OwnMessage::ThemeName(name.to_string()));
        send(OwnMessage::ThemeIcon(icon));
        send(OwnMessage::SaveTheme);
    }
    state.update(FinanceMessage::New(false), day);
}

/// Estados de Finanças para captura (`--subview finance-*`).
fn apply_finance_subview(app: &mut EstudyApp, subview: &str) {
    let today = chrono::Local::now().date_naive();
    app.finance_state = FinanceState::sample(today);
    let mut send = |message| app.update(AppMessage::Finance(message));
    match subview {
        "finance-ledger" => {
            send(FinanceMessage::Typed("Padaria 12,40".to_string()));
            send(FinanceMessage::Add);
        }
        "finance-new" => send(FinanceMessage::New(false)),
        "finance-salary" => {
            send(FinanceMessage::New(true));
            send(FinanceMessage::DraftTitle("Salário".to_string()));
            send(FinanceMessage::DraftValue("1.800,00".to_string()));
            send(FinanceMessage::DraftRepeat(Repeat::Monthly));
            send(FinanceMessage::Slice(SliceChange::Two(true)));
            send(FinanceMessage::Slice(SliceChange::Percent(-2)));
        }
        "finance-plan" => send(FinanceMessage::SetTab(FinanceTab::Plan)),
        "finance-account" => send(FinanceMessage::Own(OwnMessage::Account(None))),
        "finance-theme" => {
            send(FinanceMessage::New(false));
            send(FinanceMessage::Own(OwnMessage::Theme(None)));
            send(FinanceMessage::Own(OwnMessage::ThemeName(
                "Gatos".to_string(),
            )));
        }
        "finance-goal" => {
            send(FinanceMessage::Own(OwnMessage::Goal(None)));
            send(FinanceMessage::Own(OwnMessage::GoalTitle(
                "Viagem".to_string(),
            )));
            send(FinanceMessage::Own(OwnMessage::GoalTarget(
                "2.400".to_string(),
            )));
        }
        "finance-fixed" => send(FinanceMessage::NewPlan(false)),
        "finance-parts" => {
            send(FinanceMessage::New(false));
            send(FinanceMessage::DraftTitle("Celular".to_string()));
            send(FinanceMessage::DraftValue("199,90".to_string()));
            send(FinanceMessage::DraftRepeat(Repeat::Parts));
            send(FinanceMessage::DraftEach(true));
        }
        "finance-own" => sample_own_money(&mut app.finance_state),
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
