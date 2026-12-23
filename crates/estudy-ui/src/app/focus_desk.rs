//! O que a tela de Foco mostra e muda nos outros módulos.

use estudy_domain::{BookStatus, Task, TaskStatus};
use iced::Size;

use super::EstudyApp;
use crate::features::bookshelf::BookshelfMessage;
use crate::features::focus::{FocusDesk, FocusDeskEvent, NextItem, NextUp, NowItem};

/// Tarefas no começo da lista, antes das revisões e do livro.
const TASKS_FIRST: usize = 2;

impl EstudyApp {
    pub(super) fn handle_focus_desk(&mut self, event: FocusDeskEvent) {
        match event {
            FocusDeskEvent::Focus(message) => self.handle_focus_message(message),
            FocusDeskEvent::Begin(target) => self.begin_block(target),
            FocusDeskEvent::ToggleStep(step) => {
                if let Some(task) = self.focus_state.active_task_id {
                    self.projects_state.toggle_step(task, step);
                }
            }
            FocusDeskEvent::Release => self.focus_state.release_target(),
        }
    }

    /// Começa o bloco com a duração escolhida, sem sair da tela de Foco.
    fn begin_block(&mut self, target: NextUp) {
        let covering = self.focus_state.fullscreen_active;
        let preset = self.focus_state.timer.preset;
        match target {
            NextUp::Task(id) => {
                self.projects_state.focus_request = Some(id);
                self.start_requested_focus(preset);
            }
            NextUp::Subject(id) => {
                self.studies_state.focus_request = Some(id);
                self.start_subject_focus(preset);
                self.studies_state.focus_request = None;
            }
            NextUp::Book(id) => {
                self.handle_bookshelf_message(BookshelfMessage::StartReadingFocus(id));
            }
        }
        self.focus_state.fullscreen_active = covering;
    }

    /// Ao abrir a tela parada, a primeira tarefa aberta já vem escolhida.
    pub(super) fn suggest_focus_target(&mut self) {
        let first = self.open_tasks_by_need().first().copied();
        if let Some((title, id)) = first.map(|task| (task.title.clone(), task.id)) {
            self.focus_state.suggest(title, id);
        }
    }

    /// Fixadas primeiro; depois, as de prazo mais próximo.
    fn open_tasks_by_need(&self) -> Vec<&Task> {
        let mut open: Vec<&Task> = self
            .projects_state
            .tasks
            .iter()
            .filter(|task| task.status != TaskStatus::Done)
            .collect();
        open.sort_by_key(|task| (!task.pinned_focus, task.due_at.is_none(), &task.due_at));
        open
    }

    pub(super) fn focus_desk(&self, content_width: f32) -> FocusDesk {
        let area = Size::new(content_width, self.window_size.1);
        let now = self.focus_now();
        // Em tela baixa, os passos da tarefa tomam o lugar de parte da lista.
        let steps = now.as_ref().map_or(0, |item| item.steps.len());
        let shown = if area.height >= 1000.0 {
            7
        } else {
            4_usize.saturating_sub(steps / 2).max(2)
        };
        FocusDesk {
            now,
            next: self.focus_next(shown),
            today: self.clock.now().date_naive(),
            area,
        }
    }

    fn focus_now(&self) -> Option<NowItem> {
        let title = self.focus_state.active_target_title.clone()?;
        let task = self
            .focus_state
            .active_task_id
            .and_then(|id| self.projects_state.tasks.iter().find(|task| task.id == id));
        Some(NowItem {
            title,
            detail: task.map(|task| self.task_detail(task)).unwrap_or_default(),
            steps: task
                .map(|task| {
                    task.checklist
                        .iter()
                        .map(|item| (item.id, item.title.clone(), item.done))
                        .collect()
                })
                .unwrap_or_default(),
        })
    }

    /// `Semestre · 1 de 2 blocos`.
    fn task_detail(&self, task: &Task) -> String {
        let project = task
            .project_links
            .first()
            .and_then(|link| self.projects_state.project_title(link.project_id));
        let blocks = (task.estimated_pomos > 0).then(|| {
            format!(
                "{} de {} blocos",
                task.completed_pomos, task.estimated_pomos
            )
        });
        let parts: Vec<String> = project
            .map(str::to_string)
            .into_iter()
            .chain(blocks)
            .collect();
        parts.join(" · ")
    }

    /// Duas tarefas, as revisões de hoje, o livro aberto e o resto das tarefas.
    fn focus_next(&self, shown: usize) -> Vec<NextItem> {
        let current = self.focus_state.active_task_id;
        let mut tasks = self
            .open_tasks_by_need()
            .into_iter()
            .filter(|task| Some(task.id) != current)
            .map(|task| NextItem {
                target: NextUp::Task(task.id),
                title: task.title.clone(),
                detail: self.task_detail(task),
            });
        let mut items: Vec<NextItem> = tasks.by_ref().take(TASKS_FIRST).collect();
        let today = self.clock.now().date_naive();
        for review in &self.studies_state.reviews {
            let target = NextUp::Subject(review.subject_id);
            if review.due_date <= today && items.iter().all(|item| item.target != target) {
                items.push(NextItem {
                    target,
                    title: review.topic_title.clone(),
                    detail: "revisar hoje".to_string(),
                });
            }
        }
        let mut books = self.bookshelf_state.books.iter();
        if let Some(book) = books.find(|book| book.status == BookStatus::Reading) {
            items.truncate(shown.saturating_sub(1));
            items.push(NextItem {
                target: NextUp::Book(book.id),
                title: book.title.clone(),
                detail: format!("leitura · {}%", book.progress_pct()),
            });
        }
        items.extend(tasks);
        items.truncate(shown);
        items
    }
}
