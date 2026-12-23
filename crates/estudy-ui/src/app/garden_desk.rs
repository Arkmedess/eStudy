//! O que liga o Jardim aos outros módulos.

use estudy_domain::{EntityId, FocusModality, FocusSessionDraft, GardenBlock, TaskStatus};
use iced::Size;

use super::EstudyApp;
use crate::command_palette::{AppRoute, PaletteAction};
use crate::features::focus::FocusMessage;
use crate::features::garden::{GardenMessage, GardenProps, GardenRequest};
use crate::features::studies::StudiesMessage;

impl EstudyApp {
    pub(super) fn handle_garden_message(&mut self, message: GardenMessage) {
        let now = self.clock.now();
        let Some(request) = self.garden_state.update(message, now.date_naive()) else {
            return;
        };
        match request {
            GardenRequest::Seed(species) => {
                self.focus_state
                    .update(FocusMessage::ChooseSeed(species), now);
            }
            // Um bloco em andamento nunca é trocado por outro sem a pessoa pedir.
            GardenRequest::Plant(_) | GardenRequest::FocusAgain(_)
                if self.focus_state.block_running() =>
            {
                self.show_focus();
            }
            GardenRequest::Plant(None) => {
                self.suggest_focus_target();
                self.focus_state.update(FocusMessage::Start, now);
            }
            GardenRequest::Plant(Some(title)) => self.plant_titled(title),
            GardenRequest::FocusAgain(id) => self.focus_again(id),
            GardenRequest::Open(id) => self.open_planted(id),
            GardenRequest::ShowFocus => self.show_focus(),
        }
    }

    fn show_focus(&mut self) {
        self.focus_return = self.route;
        self.route = AppRoute::Focus;
    }

    /// Texto igual ao de uma tarefa aberta foca nela; qualquer outro é só o nome do bloco.
    fn plant_titled(&mut self, title: String) {
        let wanted = title.to_lowercase();
        let task = self
            .projects_state
            .tasks
            .iter()
            .find(|task| task.status != TaskStatus::Done && task.title.to_lowercase() == wanted)
            .map(|task| task.id);
        match task {
            Some(id) => self.focus_on_task(id),
            None => self.focus_on_title(title, None, FocusModality::Focus),
        }
    }

    fn focus_on_task(&mut self, id: EntityId) {
        self.projects_state.focus_request = Some(id);
        self.start_requested_focus(self.focus_state.timer.preset);
    }

    fn focus_on_title(
        &mut self,
        title: String,
        subject: Option<EntityId>,
        modality: FocusModality,
    ) {
        let now = self.clock.now();
        let preset = self.focus_state.timer.preset;
        self.focus_state.update(
            FocusMessage::OpenWithTarget {
                title,
                task_id: None,
                preset,
            },
            now,
        );
        self.focus_state.active_subject_id = subject;
        self.focus_state.active_modality = modality;
        self.focus_state.update(FocusMessage::Start, now);
        self.focus_state.fullscreen_active = false;
    }

    fn planted(&self, id: EntityId) -> Option<GardenBlock> {
        let mut blocks = self.garden_state.blocks.iter();
        blocks.find(|block| block.id == id).cloned()
    }

    fn focus_again(&mut self, id: EntityId) {
        let Some(block) = self.planted(id) else {
            return;
        };
        let tasks = &self.projects_state.tasks;
        let task = block
            .task_id
            .filter(|id| tasks.iter().any(|task| task.id == *id));
        if let Some(id) = task {
            return self.focus_on_task(id);
        }
        let modality = if block.reading {
            FocusModality::Reading
        } else {
            FocusModality::Focus
        };
        if let Some(title) = block.title {
            self.focus_on_title(title, block.subject_id, modality);
        } else {
            self.focus_state.release_target();
            self.focus_state
                .update(FocusMessage::Start, self.clock.now());
        }
    }

    fn open_planted(&mut self, id: EntityId) {
        let Some(block) = self.planted(id) else {
            return;
        };
        match (block.task_id, block.subject_id) {
            (Some(task), _) if self.projects_state.tasks.iter().any(|t| t.id == task) => {
                self.execute_palette_action(PaletteAction::OpenTask(task));
            }
            (Some(_), _) => {
                self.status_banner = Some("Essa tarefa não existe mais.".to_string());
            }
            (None, Some(subject)) if !block.reading => {
                self.route = AppRoute::Studies;
                self.studies_state
                    .update(StudiesMessage::SelectSubject(subject), self.clock.now());
            }
            _ => self.route = AppRoute::Bookshelf,
        }
    }

    /// Planta no Jardim um bloco recém-encerrado.
    pub(super) fn plant_block(&mut self, session: &FocusSessionDraft) {
        let area = session.subject_id.map_or_else(
            || {
                let task = session.task_id?;
                let task = self.projects_state.tasks.iter().find(|t| t.id == task)?;
                let project = self
                    .projects_state
                    .project_title(task.project_links.first()?.project_id)?;
                Some(project.to_string())
            },
            |id| Some(self.studies_state.subject_name(&id).to_string()),
        );
        self.garden_state
            .grow(GardenBlock::from_session(session, area));
    }

    pub(super) fn garden_props(&self, content_width: f32) -> GardenProps<'_> {
        let focus = &self.focus_state;
        GardenProps {
            state: &self.garden_state,
            ornament: self.achievements.log.placed,
            seed: focus.seed,
            running: focus.block_running(),
            cycles: (focus.completed_cycles_today, focus.daily_cycles_goal.max(1)),
            subjects: &self.studies_state.subjects,
            now: self.clock.now(),
            area: Size::new(content_width, self.window_size.1),
            animated: self.settings_state.animations,
        }
    }
}
