//! De onde sai o andamento das medalhas e quando elas são entregues.

use std::collections::BTreeSet;

use chrono::{Datelike, NaiveDate, Timelike};
use estudy_domain::{
    BookStatus, DayStreak, EntityId, GardenBlock, GardenStats, Medal, ProgressUnit, REDO_PREFIX,
    Species, TaskStatus, citations,
};
use estudy_ui_kit::{EstudyTheme, GardenLight, PetPlace};
use iced::Size;

use super::EstudyApp;
use super::settings_desk::wall_art;
use crate::command_palette::AppRoute;
use crate::features::achievements::{AchievementsProps, Built, Tally};
use crate::features::home::HomeLoadState;

/// Nível de memória a partir do qual um assunto está firme.
const FIRM: u8 = 3;
/// Intervalo mínimo de um erro que já foi refeito com acerto.
const REDONE_DAYS: u16 = 3;

/// O que já estava feito, para perceber o que acabou de acontecer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Known {
    done: BTreeSet<EntityId>,
    answers: u64,
    pulse: Pulse,
}

/// Contagens baratas: enquanto não mudam, as medalhas não são recalculadas.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Pulse {
    today: NaiveDate,
    place: Option<(AppRoute, Option<EntityId>)>,
    counts: [u64; 9],
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

impl EstudyApp {
    /// Liga as Conquistas: o que já existe conta, mas não como feito agora.
    ///
    /// Sem esta chamada nada é entregue; dados de exemplo não rendem medalha.
    pub fn start_achievements(&mut self) {
        self.known = Some(Known {
            done: self.done_tasks(),
            answers: self.answers(),
            pulse: self.pulse(),
        });
        self.review_achievements();
    }

    /// Percebe o que a última mensagem concluiu e entrega as medalhas alcançadas.
    pub(super) fn follow_achievements(&mut self) {
        let Some(mut known) = self.known.take() else {
            return;
        };
        let today = self.clock.now().date_naive();
        let done = self.done_tasks();
        let new: Vec<_> = done.difference(&known.done).copied().collect();
        let answers = self.answers();
        if !new.is_empty() || answers > known.answers {
            self.achievements.log.days.insert(today);
        }
        self.note_tasks(&new, today);
        // Tarefa apagada continua conhecida: desfazer a exclusão não é concluir de novo.
        let tasks = &self.projects_state.tasks;
        known.done.retain(|id| !tasks.iter().any(|t| t.id == *id));
        known.done.extend(done);
        known.answers = answers;
        let pulse = self.pulse();
        let moved = known.pulse != pulse;
        known.pulse = pulse;
        self.known = Some(known);
        if moved {
            self.review_achievements();
        }
    }

    /// Guarda as entregas antes do prazo e o dia com tudo feito.
    fn note_tasks(&mut self, new: &[EntityId], today: NaiveDate) {
        let tasks = &self.projects_state.tasks;
        let log = &mut self.achievements.log;
        let mut planned_done = false;
        for task in tasks.iter().filter(|task| new.contains(&task.id)) {
            if task.deadline().is_some_and(|deadline| deadline > today) {
                log.early.insert(task.id);
            }
            planned_done |= task.planned_day() == Some(today);
        }
        let mut planned = tasks.iter().filter(|t| t.planned_day() == Some(today));
        log.round_day |= planned_done && planned.all(|t| t.status == TaskStatus::Done);
    }

    /// Recalcula sequência e andamento e entrega o que faltava.
    fn review_achievements(&mut self) {
        let today = self.clock.now().date_naive();
        self.achievements.active = self.active_days();
        self.achievements.streak = DayStreak::of(&self.achievements.active, today);
        self.achievements.tally = self.tally(today);
        let new = self.achievements.award(today);
        let line = match new.as_slice() {
            [] => return,
            [medal] => format!("Medalha: {}", medal.label()),
            many => format!("{} medalhas novas", many.len()),
        };
        // Sem o pet para comemorar, o aviso comum dá a notícia.
        if self.active_theme().companion.at(PetPlace::Cheer).is_some() {
            self.cheer = Some(line);
        } else if self.undo_action.is_none() {
            self.status_banner = Some(line);
        }
    }

    fn done_tasks(&self) -> BTreeSet<EntityId> {
        let tasks = self.projects_state.tasks.iter();
        let done = tasks.filter(|task| task.status == TaskStatus::Done);
        done.map(|task| task.id).collect()
    }

    /// Respostas dadas em revisões, que só crescem.
    fn answers(&self) -> u64 {
        let studies = &self.studies_state;
        let cards = studies.flashcards.iter().map(|card| u64::from(card.reps));
        let topics = studies.topics.iter();
        let topics = topics.map(|topic| u64::from(topic.recalled) + u64::from(topic.forgot));
        cards.sum::<u64>() + topics.sum::<u64>()
    }

    fn pulse(&self) -> Pulse {
        let habits = self.habits_state.habits.iter();
        let books = &self.bookshelf_state.books;
        let read = books.iter().filter(|b| b.status == BookStatus::Completed);
        let reviews = self.studies_state.reviews.iter();
        let log = &self.achievements.log;
        let counts = [
            habits.map(|habit| habit.completed_dates.len()).sum(),
            read.count(),
            books.iter().map(|book| book.quotes.len()).sum(),
            self.garden_state.blocks.len(),
            self.studies_state.sessions.len(),
            self.bookshelf_state.logs.len(),
            log.days.len() + log.closed.len() + log.reviewed.len(),
            log.early.len() + usize::from(log.round_day),
        ];
        let mut all = [0; 9];
        for (slot, count) in all.iter_mut().zip(counts) {
            *slot = count as u64;
        }
        all[8] = self.answers() + reviews.map(|r| u64::from(r.interval_days)).sum::<u64>();
        Pulse {
            today: self.clock.now().date_naive(),
            // Sair da nota ou trocar de tela refaz a conta das ligações.
            place: Some((self.route, self.second_brain_state.selected_note_id)),
            counts: all,
        }
    }

    /// Dias com qualquer estudo, leitura, tarefa ou hábito.
    fn active_days(&self) -> BTreeSet<NaiveDate> {
        let mut days = self.achievements.log.days.clone();
        days.extend(self.studies_state.sessions.iter().map(|s| s.session_date));
        let blocks = self.garden_state.blocks.iter();
        days.extend(blocks.filter(|b| b.grew()).map(GardenBlock::day));
        let pages = self.bookshelf_state.logs.iter();
        let pages = pages.filter(|log| log.delta_units > 0);
        days.extend(pages.map(|log| log.logged_at.date_naive()));
        for habit in &self.habits_state.habits {
            days.extend(&habit.completed_dates);
        }
        days
    }

    fn pages_read(&self) -> u32 {
        let library = &self.bookshelf_state;
        let paper: BTreeSet<_> = library
            .books
            .iter()
            .filter(|book| book.progress_unit == ProgressUnit::Pages)
            .map(|book| book.id)
            .collect();
        let logs = library
            .logs
            .iter()
            .filter(|log| paper.contains(&log.book_id));
        logs.filter_map(|log| u32::try_from(log.delta_units).ok())
            .sum()
    }

    fn tally(&self, today: NaiveDate) -> Tally {
        let studies = &self.studies_state;
        let blocks = &self.garden_state.blocks;
        let books = &self.bookshelf_state.books;
        let stats = GardenStats::of(blocks, today);
        let early_blocks = blocks
            .iter()
            .filter(|block| !block.interrupted && (4..9).contains(&block.started_at.hour()));
        let firm = studies
            .subjects
            .iter()
            .flat_map(|subject| studies.syllabus_of(subject.id))
            .filter(|entry| entry.level >= FIRM);
        let mistakes = studies
            .reviews
            .iter()
            .filter(|r| r.topic_title.starts_with(REDO_PREFIX) && r.interval_days >= REDONE_DAYS);
        let notes = self.second_brain_state.notes.iter();
        let links = notes.map(|note| citations(&note.body_md).len()).sum();
        let read = books.iter().filter(|b| b.status == BookStatus::Completed);
        let read = count(read.count());
        let quotes = books.iter().map(|book| book.quotes.len()).sum();
        let own = &self.achievements;
        let finished = count(stats.finished);
        [
            (Medal::FirstBlock, finished),
            (Medal::TenBlocks, finished),
            (Medal::HundredBlocks, finished),
            (Medal::BeforeSunrise, count(early_blocks.count())),
            (
                Medal::CardsOnTable,
                studies.flashcards.iter().map(|card| card.reps).sum(),
            ),
            (Medal::FirmTopics, count(firm.count())),
            (Medal::LearnedFromErrors, count(mistakes.count())),
            (Medal::ConnectedNotes, count(links)),
            (Medal::FirstBook, read),
            (Medal::FullShelf, read),
            (Medal::ThousandPages, self.pages_read()),
            (Medal::Highlighter, count(quotes)),
            (Medal::RoundDay, u32::from(own.log.round_day)),
            (Medal::CleanDesk, count(own.log.closed.len())),
            (Medal::LookingBack, count(own.log.reviewed.len())),
            (Medal::NoRush, count(own.log.early.len())),
            (Medal::OneWeek, own.streak.best),
            (Medal::OneMonth, own.streak.best),
            (Medal::WelcomeBack, own.streak.comebacks),
            (
                Medal::HandsInSoil,
                count(blocks.iter().filter(|block| block.grew()).count()),
            ),
        ]
        .into()
    }

    /// Números do histórico mostrados no resumo do Perfil.
    fn built(&self, today: NaiveDate) -> Built {
        let blocks = &self.garden_state.blocks;
        let stats = GardenStats::of(blocks, today);
        let earned = |species: &Species| stats.progress(*species).earned();
        Built {
            focus_minutes: blocks.iter().map(|block| block.minutes).sum(),
            blocks: count(blocks.iter().filter(|block| !block.interrupted).count()),
            pages: self.pages_read(),
            seeds: (
                Species::ALL.iter().filter(|s| earned(s)).count(),
                Species::ALL.len(),
            ),
            since: self.achievements.active.first().copied(),
        }
    }

    pub(super) fn achievements_props(
        &self,
        content_width: f32,
        theme: EstudyTheme,
    ) -> AchievementsProps<'_> {
        let now = self.clock.now();
        AchievementsProps {
            state: &self.achievements,
            name: match &self.home_state {
                HomeLoadState::Ready(data) => data.profile.display_name.as_str(),
                _ => "Estudante",
            },
            built: self.built(now.date_naive()),
            wall: wall_art(self.home_prefs.wallpaper, self.loadout.theme_preset),
            look: theme.companion.look,
            light: GardenLight::at(now.hour(), now.month(), theme.mode),
            today: now.date_naive(),
            area: Size::new(content_width, self.window_size.1),
        }
    }
}
