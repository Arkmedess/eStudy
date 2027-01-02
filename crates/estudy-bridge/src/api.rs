//! O que o app de celular pode pedir ao núcleo.
//!
//! `now` é sempre a hora do relógio da pessoa em segundos, sem fuso: o "14:00" de um compromisso
//! é o que o celular mostra. Quem chama informa a hora, para o núcleo não depender do fuso que o
//! Android entrega ao código nativo.

// O texto que vem do Dart já chega com dono; `&str` só mudaria a assinatura.
#![allow(clippy::needless_pass_by_value)]

pub mod cloud;
pub mod garden;
pub mod journal;
pub mod library;
pub mod medals;
pub mod profile;
pub mod shop;
pub mod sound;
pub mod studies;

use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use chrono::{DateTime, NaiveDate, Utc};
use estudy_app::{
    AchievementsService, AgendaService, AppError, AppPaths, Connection, CopiesService,
    FinanceService, FocusOn, FocusTimer, HabitWeek, HabitsService, NewHabit, NewTask, Profile,
    RunningBlock, ShopService, StorageError, TaskChange, TasksService, TodayService, WalletService,
};
use estudy_domain::{
    CalendarEvent, CalendarOccurrence, EntityId, MoneyChange, MoneyEntry, Rarity, Task,
    TaskPriority, TaskStatus, parse_quick_entry,
};

/// Por que um pedido não foi atendido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureKind {
    /// O pedido veio incompleto ou fora dos limites; a mensagem pode ir para a tela.
    Invalid,
    /// O item não existe mais.
    NotFound,
    /// O banco recusou.
    Storage,
}

/// Erro que o Dart recebe como exceção.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    /// Tipo do erro.
    pub kind: FailureKind,
    /// Explicação em português.
    pub message: String,
}

impl From<AppError> for Failure {
    fn from(err: AppError) -> Self {
        if let AppError::Storage(cause) = &err {
            tracing::warn!(target: "estudy.phone", error = %cause, "o banco recusou um pedido");
        }
        let kind = match err {
            AppError::Invalid(_) => FailureKind::Invalid,
            AppError::NotFound(_) => FailureKind::NotFound,
            AppError::Storage(_) => FailureKind::Storage,
        };
        Self {
            kind,
            message: err.to_string(),
        }
    }
}

impl From<StorageError> for Failure {
    fn from(err: StorageError) -> Self {
        AppError::from(err).into()
    }
}

/// Compromisso do dia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventItem {
    /// Identificador do compromisso, ou da tarefa quando é um prazo.
    pub id: String,
    /// Título.
    pub title: String,
    /// É o prazo de uma tarefa, não um compromisso.
    pub is_deadline: bool,
    /// Ocupa o dia todo.
    pub all_day: bool,
    /// Minuto do dia em que começa.
    pub start_minute: u16,
    /// Minuto do dia em que termina.
    pub end_minute: u16,
}

/// Tarefa em uma lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskItem {
    /// Identificador.
    pub id: String,
    /// Título.
    pub title: String,
    /// Concluída.
    pub done: bool,
    /// Dias entre hoje e o dia de fazer; negativo já passou, vazio é sem dia.
    pub days_from_today: Option<i32>,
}

/// Hábito com a semana corrente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HabitItem {
    /// Identificador.
    pub id: String,
    /// Nome.
    pub title: String,
    /// Quando, onde ou quanto; pode vir vazio.
    pub detail: String,
    /// Posição na paleta de categorias.
    pub color_index: u32,
    /// Meta de dias por semana.
    pub weekly_goal: u8,
    /// Dias marcados, de segunda a domingo.
    pub days: Vec<bool>,
    /// Posição de hoje em `days`.
    pub today_index: u32,
    /// Marcado hoje.
    pub done_today: bool,
}

/// O que a tela Hoje mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayView {
    /// Compromissos, em ordem de horário.
    pub events: Vec<EventItem>,
    /// Tarefas de dias que já passaram.
    pub overdue: Vec<TaskItem>,
    /// Tarefas de hoje.
    pub tasks: Vec<TaskItem>,
    /// Hábitos.
    pub habits: Vec<HabitItem>,
    /// Minutos focados hoje.
    pub focus_minutes: u32,
    /// Moedas; vazio quando a carteira não confere.
    pub coins: Option<i64>,
}

/// Bloco de foco em andamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusView {
    /// Duração escolhida, em minutos.
    pub planned_minutes: u32,
    /// Segundos que faltavam na hora do pedido.
    pub remaining_seconds: u32,
    /// Em pausa.
    pub paused: bool,
    /// Tarefa ou matéria do bloco; vazio em bloco livre.
    pub title: Option<String>,
}

/// Bloco que acabou de ser gravado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusResult {
    /// Minutos focados.
    pub minutes: u32,
    /// Moedas ganhas.
    pub coins: i64,
}

/// O banco aberto e a pessoa dona dele.
pub struct Core {
    open: Mutex<(Connection, Profile)>,
    paths: AppPaths,
    /// A cópia automática de hoje não pôde ser feita.
    daily_copy_failed: bool,
    /// O último item apagado, para o `Desfazer`. Some ao fechar o app.
    deleted: Mutex<Option<Deleted>>,
}

/// O que dá para trazer de volta.
enum Deleted {
    Event(CalendarEvent),
    Money(MoneyEntry),
}

impl Core {
    /// Abre o banco na pasta que o sistema dá ao app, criando o que faltar.
    pub fn open(root: String, now: i64) -> Result<Core, Failure> {
        let paths = AppPaths::from_sandbox_root(Path::new(&root));
        paths.ensure_dirs()?;
        crate::journal::start(&paths.logs_dir());
        let now = wall(now)?;
        let open = estudy_app::open(&paths, now)?;
        // Sem espaço para a cópia do dia, o app abre do mesmo jeito.
        let daily_copy_failed = CopiesService::daily(&open.0, &paths, now)
            .inspect_err(|err| {
                tracing::warn!(target: "estudy.phone", error = %err, "sem a cópia de hoje");
            })
            .is_err();
        tracing::info!(target: "estudy.phone", version = env!("CARGO_PKG_VERSION"), "app aberto");
        Ok(Self {
            open: Mutex::new(open),
            paths,
            daily_copy_failed,
            deleted: Mutex::new(None),
        })
    }

    /// Se a cópia automática de hoje falhou, em geral por falta de espaço.
    #[flutter_rust_bridge::frb(sync)]
    pub fn daily_copy_failed(&self) -> bool {
        self.daily_copy_failed
    }

    /// Agenda, tarefas, hábitos e foco do dia.
    pub fn today(&self, now: i64) -> Result<TodayView, Failure> {
        let day = wall(now)?.date_naive();
        let (conn, profile) = &*self.lock();
        let today = TodayService::load(conn, day)?;
        let wallet = WalletService::book(conn, &profile.id)?;
        let shown = !wallet.locked && !ShopService::hidden(conn)?;
        let coins = shown.then_some(wallet.balance);
        let task = |task: &Task| task_item(task, day);
        Ok(TodayView {
            overdue: today.late.iter().map(task).collect(),
            tasks: today.tasks.iter().map(task).collect(),
            events: today.events.into_iter().map(event_item).collect(),
            habits: today.habits.into_iter().map(habit_item).collect(),
            focus_minutes: today.focus_minutes,
            coins,
        })
    }

    /// Tarefas abertas.
    pub fn open_tasks(&self, now: i64) -> Result<Vec<TaskItem>, Failure> {
        let day = wall(now)?.date_naive();
        let tasks = TasksService::open(&self.lock().0)?;
        Ok(tasks.iter().map(|task| task_item(task, day)).collect())
    }

    /// Cria uma tarefa, daqui a `in_days` dias ou sem dia.
    ///
    /// O dia escrito no fim do texto, como em `Lista 4 sexta`, vale mais que `in_days`.
    /// Devolve a quantos dias de hoje a tarefa ficou, para a tela avisar quando não for hoje.
    pub fn add_task(
        &self,
        title: String,
        in_days: Option<u32>,
        now: i64,
    ) -> Result<Option<i32>, Failure> {
        let now = wall(now)?;
        let typed = parse_quick_entry(&title, now.date_naive());
        let chosen = in_days.map(|days| now.date_naive() + chrono::Days::new(days.into()));
        let day = typed.date.or(chosen);
        let new = NewTask {
            title: if typed.date.is_some() {
                typed.title
            } else {
                title
            },
            notes_md: String::new(),
            priority: TaskPriority::Medium,
            day,
        };
        TasksService::create(&mut self.lock().0, &new, now)?;
        Ok(days_from(now.date_naive(), day))
    }

    /// Conclui ou reabre uma tarefa.
    pub fn set_task_done(&self, id: String, done: bool, now: i64) -> Result<(), Failure> {
        let status = if done {
            TaskStatus::Done
        } else {
            TaskStatus::Todo
        };
        let change = TaskChange {
            status: Some(status),
            ..TaskChange::default()
        };
        let now = wall(now)?;
        let conn = &mut self.lock().0;
        let task = TasksService::update(conn, &id, &change, now)?;
        if done && let Ok(task) = EntityId::parse(&task.id) {
            AchievementsService::note_task_done(conn, task, now)?;
        }
        Ok(())
    }

    /// Hábitos com a semana corrente.
    pub fn habits(&self, now: i64) -> Result<Vec<HabitItem>, Failure> {
        let week = HabitsService::week(&self.lock().0, wall(now)?.date_naive())?;
        Ok(week.into_iter().map(habit_item).collect())
    }

    /// Cria um hábito.
    pub fn add_habit(
        &self,
        title: String,
        weekly_goal: u8,
        color_index: u32,
        now: i64,
    ) -> Result<(), Failure> {
        let new = NewHabit {
            title,
            detail: String::new(),
            weekly_goal,
            color_index: color_index as usize,
        };
        HabitsService::create(&mut self.lock().0, &new, wall(now)?)?;
        Ok(())
    }

    /// Marca ou desmarca o hábito hoje.
    pub fn mark_habit(&self, id: String, done: bool, now: i64) -> Result<(), Failure> {
        let now = wall(now)?;
        let mark = (now.date_naive(), done);
        HabitsService::mark(&mut self.lock().0, &id, mark, now)?;
        Ok(())
    }

    /// Bloco de foco em andamento, se houver.
    pub fn focus(&self, now: i64) -> Result<Option<FocusView>, Failure> {
        let now = wall(now)?;
        let running = FocusTimer::running(&self.lock().0)?;
        Ok(running.map(|block| focus_view(block, now)))
    }

    /// Começa um bloco, livre, de uma tarefa ou de uma matéria.
    pub fn start_focus(
        &self,
        minutes: u32,
        task_id: Option<String>,
        subject_id: Option<String>,
        now: i64,
    ) -> Result<FocusView, Failure> {
        let now = wall(now)?;
        let about = match (&task_id, &subject_id) {
            (Some(task), _) => FocusOn::Task(task),
            (None, Some(subject)) => FocusOn::Subject(subject),
            (None, None) => FocusOn::Free,
        };
        let block = FocusTimer::start(&self.lock().0, minutes, about, now)?;
        Ok(focus_view(block, now))
    }

    /// Pausa o bloco.
    pub fn pause_focus(&self, now: i64) -> Result<(), Failure> {
        Ok(FocusTimer::pause(&self.lock().0, wall(now)?)?)
    }

    /// Continua o bloco pausado.
    pub fn resume_focus(&self, now: i64) -> Result<(), Failure> {
        Ok(FocusTimer::resume(&self.lock().0, wall(now)?)?)
    }

    /// Encerra e grava o bloco; vazio quando não chegou a um minuto.
    pub fn finish_focus(&self, now: i64) -> Result<Option<FocusResult>, Failure> {
        let now = wall(now)?;
        let (conn, profile) = &mut *self.lock();
        let finished = FocusTimer::finish(conn, &profile.id, now)?;
        Ok(finished.map(|block| FocusResult {
            minutes: block.minutes,
            coins: block.coins,
        }))
    }

    /// Traz de volta o último item apagado; `false` quando não há o que desfazer.
    pub fn undo_delete(&self, now: i64) -> Result<bool, Failure> {
        let now = wall(now)?;
        let last = self.deleted().take();
        let conn = &mut self.lock().0;
        match last {
            None => return Ok(false),
            Some(Deleted::Event(event)) => AgendaService::restore(conn, event, now)?,
            Some(Deleted::Money(entry)) => {
                FinanceService::save(conn, &[MoneyChange::SaveEntry(entry)], now)?;
            }
        }
        Ok(true)
    }

    fn deleted(&self) -> MutexGuard<'_, Option<Deleted>> {
        self.deleted.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Um pânico em outro pedido não deixa a conexão pela metade: o `SQLite` desfaz a transação.
    fn lock(&self) -> MutexGuard<'_, (Connection, Profile)> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn wall(seconds: i64) -> Result<DateTime<Utc>, Failure> {
    DateTime::from_timestamp(seconds, 0).ok_or_else(|| Failure {
        kind: FailureKind::Invalid,
        message: "hora: fora dos limites".to_string(),
    })
}

fn event_item(event: CalendarOccurrence) -> EventItem {
    EventItem {
        id: event.source_id.to_string(),
        is_deadline: event.is_task_deadline,
        title: event.title,
        all_day: event.all_day,
        start_minute: event.start_minute,
        end_minute: event.end_minute,
    }
}

fn task_item(task: &Task, today: NaiveDate) -> TaskItem {
    let day = task.planned_day().or_else(|| task.deadline());
    TaskItem {
        id: task.id.to_string(),
        title: task.title.clone(),
        done: task.status == TaskStatus::Done,
        days_from_today: days_from(today, day),
    }
}

fn days_from(today: NaiveDate, day: Option<NaiveDate>) -> Option<i32> {
    day.and_then(|day| i32::try_from((day - today).num_days()).ok())
}

fn habit_item(week: HabitWeek) -> HabitItem {
    HabitItem {
        done_today: week.done_today(),
        id: week.habit.id.to_string(),
        title: week.habit.title,
        detail: week.habit.subtitle,
        color_index: u32::try_from(week.habit.color_index).unwrap_or(0),
        weekly_goal: week.habit.weekly_goal,
        days: week.days.to_vec(),
        today_index: u32::try_from(week.today_index).unwrap_or(0),
    }
}

fn focus_view(block: RunningBlock, now: DateTime<Utc>) -> FocusView {
    FocusView {
        planned_minutes: block.planned_minutes,
        remaining_seconds: block.remaining_seconds(now),
        paused: block.is_paused(),
        title: block.title,
    }
}

fn count(items: usize) -> u32 {
    u32::try_from(items).unwrap_or(u32::MAX)
}

/// Raridade como as telas a recebem.
const fn rank(rarity: Rarity) -> u32 {
    match rarity {
        Rarity::Common => 0,
        Rarity::Rare => 1,
        Rarity::Legendary => 2,
    }
}
