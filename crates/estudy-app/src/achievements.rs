//! Conquistas lidas do banco, para quem não tem as telas do computador.
//!
//! A conta de cada medalha repete a de `estudy-ui` (`app/achievements_desk.rs`).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Datelike, NaiveDate, Timelike, Utc};
use estudy_domain::{
    AchievementLog, Book, BookStatus, DayStreak, EntityId, GardenBlock, GardenStats, Habit,
    KnowledgeNote, Medal, Prize, ProgressUnit, REDO_PREFIX, Task, TaskStatus, citations, syllabus,
};
use estudy_storage::{
    BookshelfSnapshot, SqliteBookshelfRepository, SqliteHabitsRepository,
    SqlitePreferencesRepository as Prefs, SqliteSecondBrainRepository, StorageError,
    StudiesSnapshot,
};
use rusqlite::Connection;

use crate::error::AppError;
use crate::{GardenService, StudiesService, TasksService};

/// Mesma chave que o computador usa nas preferências.
const KEY: &str = "achievements";
/// Nível de memória a partir do qual um assunto está firme.
const FIRM: u8 = 3;
/// Intervalo mínimo de um erro que já foi refeito com acerto.
const REDONE_DAYS: u16 = 3;

/// Medalhas, andamento e sequência de agora.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Achievements {
    /// O que fica gravado.
    pub log: AchievementLog,
    /// Andamento de cada medalha.
    pub tally: BTreeMap<Medal, u32>,
    /// Sequência de agora.
    pub streak: DayStreak,
    /// Dias com alguma atividade.
    pub active: BTreeSet<NaiveDate>,
}

impl Achievements {
    /// Quanto já foi feito, sem passar do que a medalha pede.
    #[must_use]
    pub fn done(&self, medal: Medal) -> u32 {
        if self.has(medal) {
            return medal.needed();
        }
        let done = self.tally.get(&medal).copied().unwrap_or(0);
        done.min(medal.needed())
    }

    /// Se a medalha já foi ganha.
    #[must_use]
    pub fn has(&self, medal: Medal) -> bool {
        self.log.earned.contains_key(&medal)
    }

    /// Entrega as medalhas que o andamento já alcança e devolve as novas.
    fn award(&mut self, today: NaiveDate) -> Vec<Medal> {
        let reached = |medal: &Medal| self.tally.get(medal).copied() >= Some(medal.needed());
        let new: Vec<_> = Medal::ALL
            .into_iter()
            .filter(|medal| !self.has(*medal) && reached(medal))
            .collect();
        let earned = new.iter().map(|medal| (*medal, today));
        self.log.earned.extend(earned);
        new
    }
}

/// O que as medalhas contam, lido do banco.
struct Records {
    blocks: Vec<GardenBlock>,
    studies: StudiesSnapshot,
    shelf: BookshelfSnapshot,
    habits: Vec<Habit>,
    notes: Vec<KnowledgeNote>,
}

impl Records {
    fn load(conn: &Connection, today: NaiveDate) -> Result<Self, StorageError> {
        Ok(Self {
            blocks: GardenService::blocks(conn)?,
            studies: StudiesService::everything(conn)?,
            shelf: SqliteBookshelfRepository::load_all(conn, today.year())?,
            habits: SqliteHabitsRepository::list_habits(conn)?,
            notes: SqliteSecondBrainRepository::list_notes(conn)?,
        })
    }

    /// Dias com qualquer estudo, leitura, tarefa ou hábito.
    fn active_days(&self, log: &AchievementLog) -> BTreeSet<NaiveDate> {
        let mut days = log.days.clone();
        days.extend(self.studies.sessions.iter().map(|s| s.session_date));
        let grown = self.blocks.iter().filter(|block| block.grew());
        days.extend(grown.map(GardenBlock::day));
        let pages = self.shelf.logs.iter().filter(|log| log.delta_units > 0);
        days.extend(pages.map(|log| log.logged_at.date_naive()));
        for habit in &self.habits {
            days.extend(&habit.completed_dates);
        }
        days
    }

    fn pages_read(&self) -> u32 {
        let paper: BTreeSet<_> = self
            .shelf
            .books
            .iter()
            .filter(|book| book.progress_unit == ProgressUnit::Pages)
            .map(|book| book.id)
            .collect();
        let logs = self.shelf.logs.iter();
        logs.filter(|log| paper.contains(&log.book_id))
            .filter_map(|log| u32::try_from(log.delta_units).ok())
            .sum()
    }

    fn studies_tally(&self) -> [(Medal, u32); 3] {
        let studies = &self.studies;
        let firm = studies
            .subjects
            .iter()
            .flat_map(|subject| syllabus(subject.id, &studies.topics, &studies.reviews))
            .filter(|entry| entry.level >= FIRM);
        let mistakes = studies
            .reviews
            .iter()
            .filter(|r| r.topic_title.starts_with(REDO_PREFIX) && r.interval_days >= REDONE_DAYS);
        let reps = studies.flashcards.iter().map(|card| card.reps).sum();
        [
            (Medal::CardsOnTable, reps),
            (Medal::FirmTopics, count(firm.count())),
            (Medal::LearnedFromErrors, count(mistakes.count())),
        ]
    }

    fn reading_tally(&self) -> [(Medal, u32); 4] {
        let books = &self.shelf.books;
        let completed = |book: &&Book| book.status == BookStatus::Completed;
        let read = count(books.iter().filter(completed).count());
        let quotes = books.iter().map(|book| book.quotes.len()).sum();
        [
            (Medal::FirstBook, read),
            (Medal::FullShelf, read),
            (Medal::ThousandPages, self.pages_read()),
            (Medal::Highlighter, count(quotes)),
        ]
    }

    fn blocks_tally(&self, today: NaiveDate) -> [(Medal, u32); 5] {
        let finished = count(GardenStats::of(&self.blocks, today).finished);
        let early = self
            .blocks
            .iter()
            .filter(|block| !block.interrupted && (4..9).contains(&block.started_at.hour()));
        let grown = self.blocks.iter().filter(|block| block.grew());
        [
            (Medal::FirstBlock, finished),
            (Medal::TenBlocks, finished),
            (Medal::HundredBlocks, finished),
            (Medal::BeforeSunrise, count(early.count())),
            (Medal::HandsInSoil, count(grown.count())),
        ]
    }

    fn tally(
        &self,
        log: &AchievementLog,
        streak: &DayStreak,
        today: NaiveDate,
    ) -> BTreeMap<Medal, u32> {
        let links = self.notes.iter().map(|note| citations(&note.body_md).len());
        let own = [
            (Medal::ConnectedNotes, count(links.sum())),
            (Medal::RoundDay, u32::from(log.round_day)),
            (Medal::CleanDesk, count(log.closed.len())),
            (Medal::LookingBack, count(log.reviewed.len())),
            (Medal::NoRush, count(log.early.len())),
            (Medal::OneWeek, streak.best),
            (Medal::OneMonth, streak.best),
            (Medal::WelcomeBack, streak.comebacks),
        ];
        let mut tally: BTreeMap<_, _> = own.into();
        tally.extend(self.blocks_tally(today));
        tally.extend(self.studies_tally());
        tally.extend(self.reading_tally());
        tally
    }
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Grava o registro só quando difere do que estava guardado.
fn keep(
    conn: &Connection,
    before: &AchievementLog,
    after: &AchievementLog,
    now: DateTime<Utc>,
) -> Result<(), StorageError> {
    if before == after {
        return Ok(());
    }
    Prefs::set(conn, KEY, &after.to_text(), now)
}

/// Entrega antes do prazo e dia com tudo o que estava marcado.
fn note_task(log: &mut AchievementLog, tasks: &[Task], done: &Task, today: NaiveDate) {
    if done.deadline().is_some_and(|deadline| deadline > today) {
        log.early.insert(done.id);
    }
    let mut planned = tasks.iter().filter(|t| t.planned_day() == Some(today));
    log.round_day |=
        done.planned_day() == Some(today) && planned.all(|t| t.status == TaskStatus::Done);
}

/// Casos de uso das Conquistas.
pub struct AchievementsService;

impl AchievementsService {
    /// Lê tudo, entrega (gravando) as medalhas já alcançadas e devolve também as novas.
    pub fn review(
        conn: &Connection,
        now: DateTime<Utc>,
    ) -> Result<(Achievements, Vec<Medal>), StorageError> {
        // As horas do projeto são o relógio local guardado como UTC.
        let today = now.date_naive();
        let records = Records::load(conn, today)?;
        let log = Self::log(conn)?;
        let active = records.active_days(&log);
        let streak = DayStreak::of(&active, today);
        let mut seen = Achievements {
            tally: records.tally(&log, &streak, today),
            log: log.clone(),
            streak,
            active,
        };
        let new = seen.award(today);
        keep(conn, &log, &seen.log, now)?;
        Ok((seen, new))
    }

    /// Só o que está guardado, sem recalcular.
    pub fn log(conn: &Connection) -> Result<AchievementLog, StorageError> {
        let text = Prefs::get(conn, KEY)?.unwrap_or_default();
        Ok(AchievementLog::from_text(&text))
    }

    /// Anota uma tarefa recém-concluída; se ela não está concluída no banco, nada muda.
    pub fn note_task_done(
        conn: &Connection,
        task: EntityId,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let tasks = TasksService::list(conn)?;
        let done = |t: &&Task| t.id == task && t.status == TaskStatus::Done;
        let Some(found) = tasks.iter().find(done) else {
            return Ok(());
        };
        let before = Self::log(conn)?;
        let mut log = before.clone();
        log.days.insert(now.date_naive());
        note_task(&mut log, &tasks, found, now.date_naive());
        keep(conn, &before, &log, now)
    }

    /// Anota que uma resposta de revisão foi dada hoje.
    pub fn note_answer(conn: &Connection, now: DateTime<Utc>) -> Result<(), StorageError> {
        let before = Self::log(conn)?;
        let mut log = before.clone();
        log.days.insert(now.date_naive());
        keep(conn, &before, &log, now)
    }

    /// Usa um prêmio ganho ou o guarda; o que não foi ganho é recusado.
    pub fn toggle(conn: &Connection, prize: Prize, now: DateTime<Utc>) -> Result<(), AppError> {
        let before = Self::log(conn)?;
        if !before.owns(prize) {
            return Err(AppError::Invalid(format!(
                "prêmio: ganhe a medalha “{}” primeiro",
                prize.medal().label()
            )));
        }
        let mut log = before.clone();
        log.toggle(prize);
        Ok(keep(conn, &before, &log, now)?)
    }
}
