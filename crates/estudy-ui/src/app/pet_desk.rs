//! O que faz o pet comemorar e o laço crescer.

use estudy_domain::{FocusPhase, TaskStatus};

use super::EstudyApp;

/// Pontos do laço por tarefa concluída e por bloco de foco inteiro.
const TASK_POINTS: u32 = 1;
const BLOCK_POINTS: u32 = 3;

/// Retrato do que importa para o pet, comparado antes e depois de cada mensagem.
#[derive(Clone, Copy)]
pub(super) struct Moment {
    tasks_done: usize,
    block_over: bool,
}

impl EstudyApp {
    pub(super) fn moment(&self) -> Moment {
        let tasks = self.projects_state.tasks.iter();
        Moment {
            tasks_done: tasks.filter(|t| t.status == TaskStatus::Done).count(),
            block_over: self.focus_state.timer.phase == FocusPhase::Completed,
        }
    }

    /// Comemora o que acabou de ser concluído.
    pub(super) fn celebrate(&mut self, before: Moment) {
        let now = self.moment();
        if now.block_over && !before.block_over {
            self.pet.warm(BLOCK_POINTS);
            // Na tela de Foco o pet já está ao lado do relógio.
            if !self.in_focus() {
                self.cheer = Some("Bloco concluído!".to_string());
            }
        }
        self.tasks_rewarded = self.tasks_rewarded.max(before.tasks_done);
        if now.tasks_done > self.tasks_rewarded {
            self.tasks_rewarded = now.tasks_done;
            self.pet.warm(TASK_POINTS);
            self.cheer = Some("Tarefa concluída!".to_string());
        }
    }
}
