//! Junta os módulos para fechar o dia e revisar a semana.

use chrono::{Days, NaiveDate};
use estudy_domain::{
    DAY_WINDOW_START, EntityId, ProgressUnit, RoutineKind, Task, TaskStatus, busy_blocks,
    monday_of, week_in_review,
};
use estudy_ui_kit::{CategoryColor, EstudyTheme, Icon};
use iced::Element;

use super::day_desk::day_title;
use super::{AppMessage, EstudyApp};
use crate::command_palette::AppRoute;
use crate::features::days::excerpt;
use crate::features::habits::HabitsMessage;
use crate::features::home::{HomeStrip, StripInvite};
use crate::features::projects::deadline::{deadline_label, short_day};
use crate::features::projects::{
    ProjectsMessage, ProjectsSlot, TasksViewMode, project_color_index, total_free,
};
use crate::features::rituals::{
    CloseDayProps, Closing, DayNumber, HabitMark, Invite, Leftover, NextStep, ReviewProps,
    RitualMessage, SubjectWeek, Undecided, day_to_close, view_close_day, view_finish_review,
    view_review, view_schedule,
};
use crate::shared::{hours, short_clock};

/// Adiamentos que levam a tarefa para `Decidir`, e semanas sem dia que fazem o mesmo.
const TOO_LATE: u32 = 2;
const WEEKS_ADRIFT: i64 = 2;
const UNDECIDED: usize = 4;
const CANDIDATES: usize = 6;
/// Hábitos por marcar oferecidos ao fechar o dia.
const HABITS: usize = 6;
/// Alcance e tamanho da lista de prazos da revisão.
const DEADLINE_REACH: i64 = 21;
const DEADLINES: usize = 6;
/// Abaixo desta parte da meta a semana conta como atrasada.
const BEHIND: f32 = 0.7;

impl EstudyApp {
    pub(super) fn handle_ritual(&mut self, message: RitualMessage) {
        let now = self.clock.now();
        let today = now.date_naive();
        match message {
            RitualMessage::Accept(Invite::CloseDay) => {
                let missed = self
                    .habits_state
                    .home_pills(day_to_close(now), usize::MAX)
                    .into_iter()
                    .filter(|habit| !habit.checked)
                    .map(|habit| habit.id)
                    .take(HABITS)
                    .collect();
                self.rituals.closing = Some(Closing::new(missed));
            }
            RitualMessage::ToggleHabit(habit_id) => {
                let date = day_to_close(now);
                self.habits_state
                    .update(HabitsMessage::ToggleHabitDate { habit_id, date });
            }
            RitualMessage::Accept(Invite::ReviewWeek) => {
                self.route = AppRoute::Projects;
                self.projects_state.update(
                    ProjectsMessage::SetTasksViewMode(TasksViewMode::Review),
                    now,
                );
            }
            RitualMessage::Dismiss(Invite::CloseDay) => {
                self.rituals.answer(Invite::CloseDay, day_to_close(now));
            }
            RitualMessage::Dismiss(invite) => self.rituals.answer(invite, today),
            RitualMessage::ConfirmClose => self.close_day(day_to_close(now)),
            RitualMessage::TogglePriority(task) => {
                let next = week_in_review(today) + Days::new(7);
                self.rituals.toggle_priority(task, next);
            }
            RitualMessage::OpenTask(task) => {
                self.projects_state
                    .update(ProjectsMessage::OpenEditTaskModal(task), now);
            }
            RitualMessage::DropTask(task) => {
                self.handle_projects_message(ProjectsMessage::DeleteTask(task));
            }
            RitualMessage::SeeDays => self.open_day(day_to_close(now)),
            RitualMessage::FinishReview => {
                self.rituals.answer(Invite::ReviewWeek, today);
                let week = week_in_review(today);
                self.achievements.log.reviewed.insert(week);
                self.route = AppRoute::Home;
                self.status_banner = Some("Semana revisada.".to_string());
            }
            other => self.rituals.update(&other),
        }
    }

    /// Move as tarefas escolhidas, grava a linha na página do dia e encerra o convite.
    fn close_day(&mut self, today: NaiveDate) {
        let Some(closing) = self.rituals.closing.take() else {
            return;
        };
        let now = self.clock.now();
        for (task, step) in closing.steps() {
            let message = match step {
                NextStep::Done => ProjectsMessage::ToggleTaskDone(task),
                NextStep::Day(day) => ProjectsMessage::PlanDay(task, Some(day)),
                NextStep::NoDay => ProjectsMessage::PlanDay(task, None),
            };
            if step != NextStep::Done {
                self.rituals.postpone(task);
            }
            self.projects_state.update(message, now);
        }
        let tasks = &self.projects_state.tasks;
        self.rituals.keep_postponed(|id| {
            let task = tasks.iter().find(|task| task.id == id);
            task.is_some_and(|task| task.status != TaskStatus::Done)
        });
        if let Some(entry) = closing.entry() {
            self.second_brain_state
                .append_to_day(today, day_title(today), &entry, now);
        }
        self.rituals.answer(Invite::CloseDay, today);
        self.achievements.log.closed.insert(today);
        self.status_banner = Some("Dia fechado. Até amanhã.".to_string());
    }

    /// Faixa da Início: o convite da hora e as prioridades da semana.
    pub(super) fn home_strip(&self) -> Option<HomeStrip> {
        let now = self.clock.now();
        let chosen = self.rituals.priorities_for(monday_of(now.date_naive()));
        let priorities: Vec<_> = chosen
            .iter()
            .filter_map(|id| self.projects_state.tasks.iter().find(|task| task.id == *id))
            .map(|task| (task.id, task.title.clone(), task.status == TaskStatus::Done))
            .collect();
        let day = day_to_close(now);
        let invite = self.rituals.invite(now).map(|invite| match invite {
            Invite::CloseDay => StripInvite {
                phrase: "Hora de fechar o dia",
                detail: self.still_open(day),
                action: "Fechar o dia",
            },
            Invite::ReviewWeek => StripInvite {
                phrase: "Hora de revisar a semana",
                detail: String::new(),
                action: "Revisar",
            },
        });
        let closed = self.achievements.log.closed.contains(&day);
        let closed = (closed && invite.is_none()).then(|| self.day_in_a_line(day));
        let anything = invite.is_some() || closed.is_some() || !priorities.is_empty();
        anything.then_some(HomeStrip {
            invite,
            closed,
            priorities,
        })
    }

    /// `3 tarefas em aberto e 1 hábito por marcar`; vazio quando está tudo resolvido.
    fn still_open(&self, day: NaiveDate) -> String {
        let tasks = self.leftover_tasks(day).len();
        let (kept, habits) = self.habits_state.today_progress(day);
        let parts = [
            (tasks, "tarefa em aberto", "tarefas em aberto"),
            (
                habits.saturating_sub(kept),
                "hábito por marcar",
                "hábitos por marcar",
            ),
        ];
        let parts = parts.into_iter().filter(|(count, ..)| *count > 0);
        let parts: Vec<_> = parts
            .map(|(count, one, many)| format!("{count} {}", if count == 1 { one } else { many }))
            .collect();
        parts.join(" e ")
    }

    /// Números do dia fechado e como o seguinte começa.
    fn day_in_a_line(&self, day: NaiveDate) -> String {
        let numbers: Vec<_> = self
            .day_numbers(day)
            .into_iter()
            .map(|number| format!("{} {}", number.value, number.name))
            .collect();
        let first = busy_blocks(&self.calendar_state.events, day + Days::new(1));
        let next = first.first().map(|block| {
            format!(
                "Amanhã começa às {} com {}",
                short_clock(block.start),
                block.title
            )
        });
        let parts = [
            Some(numbers.join(", ")).filter(|line| !line.is_empty()),
            next,
        ];
        let parts: Vec<_> = parts.into_iter().flatten().collect();
        parts.join(". ")
    }

    /// Tarefas abertas marcadas até este dia.
    fn leftover_tasks(&self, day: NaiveDate) -> Vec<&Task> {
        let mut open = self.open_tasks();
        open.retain(|task| task.planned_day().is_some_and(|planned| planned <= day));
        open
    }

    /// Resposta ao convite que a Início mostra.
    pub(super) fn answer_invite(&mut self, accepted: bool) {
        let Some(invite) = self.rituals.invite(self.clock.now()) else {
            return;
        };
        self.handle_ritual(if accepted {
            RitualMessage::Accept(invite)
        } else {
            RitualMessage::Dismiss(invite)
        });
    }

    /// O que os rituais acrescentam à aba aberta em Tarefas.
    pub(super) fn ritual_slot(
        &self,
        content_width: f32,
        theme: EstudyTheme,
    ) -> Option<ProjectsSlot<'_, AppMessage>> {
        match self.projects_state.view_mode {
            TasksViewMode::Routine => Some(ProjectsSlot {
                action: None,
                body: view_schedule(&self.rituals, theme).map(AppMessage::Ritual),
            }),
            TasksViewMode::Review => Some(ProjectsSlot {
                action: Some(view_finish_review(theme).map(AppMessage::Ritual)),
                body: view_review(self.review_props(content_width), theme).map(AppMessage::Ritual),
            }),
            _ => None,
        }
    }

    pub(super) fn close_day_layer(&self, theme: EstudyTheme) -> Option<Element<'_, AppMessage>> {
        let closing = self.rituals.closing.as_ref()?;
        let today = day_to_close(self.clock.now());
        let tomorrow = today + Days::new(1);
        let blocks = busy_blocks(&self.calendar_state.events, tomorrow);
        let study = blocks
            .iter()
            .filter(|block| block.kind == Some(RoutineKind::Study) && !block.open);
        let study = study.map(|block| block.end - block.start).sum();
        let open = self.open_tasks();
        let goes_tomorrow = |task: &&Task| match closing.step(task.id) {
            Some(step) => step == NextStep::Day(tomorrow),
            None => task.planned_day() == Some(tomorrow),
        };
        let props = CloseDayProps {
            closing,
            today,
            numbers: self.day_numbers(today),
            habits: self
                .habits_state
                .home_pills(today, usize::MAX)
                .into_iter()
                .filter(|habit| closing.missed.contains(&habit.id))
                .map(|habit| HabitMark {
                    id: habit.id,
                    title: habit.title,
                    color: CategoryColor::from_index(habit.color_index),
                    done: habit.checked,
                })
                .collect(),
            leftovers: self
                .leftover_tasks(today)
                .into_iter()
                .map(|task| Leftover {
                    id: task.id,
                    title: task.title.clone(),
                    color: self.task_color(task),
                    note: self.leftover_note(task, today),
                })
                .collect(),
            tomorrow: blocks
                .iter()
                .map(|block| (block.start, block.title.clone()))
                .collect(),
            todo: open
                .iter()
                .copied()
                .filter(goes_tomorrow)
                .map(|task| {
                    let note =
                        deadline_label(task, today).map_or_else(String::new, |(text, _)| text);
                    (task.title.clone(), note)
                })
                .collect(),
            time: (total_free(&blocks, DAY_WINDOW_START), study),
            window: self.window_size,
        };
        Some(view_close_day(props, theme).map(AppMessage::Ritual))
    }

    fn open_tasks(&self) -> Vec<&Task> {
        let tasks = self.projects_state.tasks.iter();
        tasks
            .filter(|task| task.status != TaskStatus::Done)
            .collect()
    }

    fn leftover_note(&self, task: &Task, today: NaiveDate) -> String {
        match (self.rituals.postponed(task.id), deadline_label(task, today)) {
            (_, Some((label, _))) => label,
            (0, None) => "sem prazo".to_string(),
            (1, None) => "adiada 1 vez".to_string(),
            (times, None) => format!("adiada {times} vezes"),
        }
    }

    fn task_color(&self, task: &Task) -> CategoryColor {
        let owner = task.project_links.first().and_then(|link| {
            let projects = self.projects_state.projects.iter().enumerate();
            projects
                .clone()
                .find(|(_, project)| project.id == link.project_id)
        });
        owner.map_or(CategoryColor::Slate, |(index, project)| {
            CategoryColor::from_index(project_color_index(&project.color_token, index))
        })
    }

    /// Foco, tarefas, leitura e hábitos do dia; o que não aconteceu fica de fora.
    fn day_numbers(&self, today: NaiveDate) -> Vec<DayNumber> {
        let focus = self.garden_state.minutes_on(today);
        let focus = u16::try_from(focus).unwrap_or(u16::MAX);
        let done = self
            .projects_state
            .tasks
            .iter()
            .filter(|task| task.status == TaskStatus::Done)
            .filter(|task| task.updated_at.date_naive() == today)
            .count();
        let mut numbers = Vec::new();
        let mut add = |icon, color, value, name| {
            numbers.push(DayNumber {
                icon,
                color,
                value,
                name,
            });
        };
        if focus > 0 {
            add(
                Icon::Timer,
                CategoryColor::Terracotta,
                hours(focus),
                "de foco",
            );
        }
        if done > 0 {
            let name = if done == 1 {
                "tarefa feita"
            } else {
                "tarefas feitas"
            };
            add(
                Icon::CheckSquare,
                CategoryColor::Sage,
                done.to_string(),
                name,
            );
        }
        let library = &self.bookshelf_state;
        let counts_pages = |book: EntityId| {
            let mut books = library.books.iter();
            books.any(|b| b.id == book && b.progress_unit == ProgressUnit::Pages)
        };
        let pages: i32 = library
            .logs
            .iter()
            .filter(|log| log.logged_at.date_naive() == today && counts_pages(log.book_id))
            .map(|log| log.delta_units.max(0))
            .sum();
        if pages > 0 {
            add(
                Icon::BookOpen,
                CategoryColor::Lavender,
                pages.to_string(),
                "páginas",
            );
        }
        let (kept, habits) = self.habits_state.today_progress(today);
        if habits > 0 {
            let value = format!("{kept} de {habits}");
            add(Icon::Flame, CategoryColor::Coral, value, "hábitos");
        }
        numbers
    }

    fn review_props(&self, width: f32) -> ReviewProps {
        let today = self.clock.now().date_naive();
        let monday = week_in_review(today);
        let next = monday + Days::new(7);
        let free = std::array::from_fn(|offset| {
            let day = next + Days::new(offset as u64);
            total_free(
                &busy_blocks(&self.calendar_state.events, day),
                DAY_WINDOW_START,
            )
        });
        ReviewProps {
            subjects: self.subject_week(monday),
            behind: self.behind_twice(monday),
            written: self.written_in(monday),
            undecided: self.undecided(today),
            deadlines: self.deadlines_ahead(today),
            exam: self.next_exam(today),
            candidates: self.candidates(next),
            next: (next, free),
            width,
        }
    }

    /// Minutos de cada matéria do ciclo; a meta da semana é repartida pelo peso de cada uma.
    fn subject_week(&self, monday: NaiveDate) -> Vec<SubjectWeek> {
        let studies = &self.studies_state;
        let active = || studies.subjects.iter().filter(|s| s.active_in_cycle);
        let weight: u32 = active().map(|s| u32::from(s.target_minutes)).sum();
        let goal = u32::from(studies.weekly_goal_hours) * 60;
        let last = monday + Days::new(6);
        let minutes = |value: u32| u16::try_from(value).unwrap_or(u16::MAX);
        active()
            .map(|subject| {
                let mine = studies.sessions.iter().filter(|session| {
                    session.subject_id == subject.id
                        && (monday..=last).contains(&session.session_date)
                });
                let done = mine
                    .map(|session| u32::from(session.duration_minutes))
                    .sum();
                SubjectWeek {
                    name: subject.name.clone(),
                    color: CategoryColor::from_index(subject.color_index),
                    done: minutes(done),
                    goal: minutes(goal * u32::from(subject.target_minutes) / weight.max(1)),
                }
            })
            .collect()
    }

    fn behind_twice(&self, monday: NaiveDate) -> Option<String> {
        let late = |week: &SubjectWeek| f32::from(week.done) < f32::from(week.goal) * BEHIND;
        let before = self.subject_week(monday - Days::new(7));
        // Sem nada na semana anterior o app pode só ser novo: não é atraso.
        if before.iter().all(|week| week.done == 0) {
            return None;
        }
        let now = self.subject_week(monday);
        let share = |week: &SubjectWeek| f32::from(week.done) / f32::from(week.goal.max(1));
        now.into_iter()
            .zip(before)
            .filter(|(now, before)| late(now) && late(before))
            .map(|(now, _)| now)
            .min_by(|a, b| share(a).total_cmp(&share(b)))
            .map(|week| week.name)
    }

    fn written_in(&self, monday: NaiveDate) -> Vec<String> {
        let last = monday + Days::new(6);
        let notes = self.second_brain_state.notes.iter();
        let mut lines: Vec<_> = notes
            .filter_map(|note| Some((note.day?, excerpt(&note.body_md))))
            .filter(|(day, line)| (monday..=last).contains(day) && !line.is_empty())
            .collect();
        lines.sort();
        lines.into_iter().map(|(_, line)| line).collect()
    }

    /// Tarefas adiadas mais de uma vez, com prazo mas sem dia, ou esquecidas sem dia.
    fn undecided(&self, today: NaiveDate) -> Vec<Undecided> {
        let why = |task: &Task| {
            let times = self.rituals.postponed(task.id);
            if times >= TOO_LATE {
                return Some(format!("Adiada {times} vezes"));
            }
            if task.planned_day().is_some() {
                return None;
            }
            if let Some(deadline) = task.deadline() {
                return Some(format!(
                    "Prazo {}, sem dia para fazer",
                    short_day(deadline, today)
                ));
            }
            let weeks = (today - task.created_at.date_naive()).num_weeks();
            (weeks >= WEEKS_ADRIFT).then(|| format!("Sem dia há {weeks} semanas"))
        };
        self.open_tasks()
            .into_iter()
            .filter_map(|task| {
                Some(Undecided {
                    id: task.id,
                    title: task.title.clone(),
                    why: why(task)?,
                    whole: task.checklist.is_empty(),
                })
            })
            .take(UNDECIDED)
            .collect()
    }

    fn deadlines_ahead(&self, today: NaiveDate) -> Vec<(String, CategoryColor, NaiveDate)> {
        let tasks = self
            .open_tasks()
            .into_iter()
            .filter_map(|task| Some((task.title.clone(), self.task_color(task), task.deadline()?)));
        let exams = self.studies_state.subjects.iter().filter_map(|subject| {
            let color = CategoryColor::from_index(subject.color_index);
            Some((
                format!("Prova de {}", subject.name),
                color,
                subject.exam_date?,
            ))
        });
        let mut all: Vec<_> = tasks
            .chain(exams)
            .filter(|(_, _, day)| (0..=DEADLINE_REACH).contains(&(*day - today).num_days()))
            .collect();
        all.sort_by_key(|(_, _, day)| *day);
        all.truncate(DEADLINES);
        all
    }

    fn next_exam(&self, today: NaiveDate) -> Option<String> {
        let subjects = self.studies_state.subjects.iter();
        let (day, subject) = subjects
            .filter_map(|subject| Some((subject.exam_date?, subject)))
            .filter(|(day, _)| (0..=DEADLINE_REACH).contains(&(*day - today).num_days()))
            .min_by_key(|(day, _)| *day)?;
        let when = match (day - today).num_days() {
            0 => "é hoje".to_string(),
            1 => "é amanhã".to_string(),
            days => format!("está a {days} dias"),
        };
        let topics = self.studies_state.topics.iter();
        let unseen = topics
            .filter(|topic| topic.subject_id == subject.id && topic.recalled + topic.forgot == 0)
            .count();
        let rest = match unseen {
            0 => String::new(),
            1 => " Falta revisar 1 assunto.".to_string(),
            count => format!(" Faltam {count} assuntos para revisar."),
        };
        Some(format!("A prova de {} {when}.{rest}", subject.name))
    }

    /// Tarefas abertas, das que vencem antes para as sem prazo. As escolhidas sempre aparecem.
    fn candidates(&self, next: NaiveDate) -> Vec<(EntityId, String, bool)> {
        let chosen = self.rituals.priorities_for(next);
        let mut open = self.open_tasks();
        open.sort_by_key(|task| (task.deadline().is_none(), task.deadline()));
        let mut shown = Vec::new();
        for (index, task) in open.into_iter().enumerate() {
            let picked = chosen.contains(&task.id);
            if index < CANDIDATES || picked {
                shown.push((task.id, task.title.clone(), picked));
            }
        }
        shown
    }
}
