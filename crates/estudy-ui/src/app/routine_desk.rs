//! Leva para a Agenda o que muda na aba `Rotina`.

use super::{EstudyApp, UndoAction};
use crate::features::calendar::CalendarMessage;
use crate::features::projects::RoutineMessage;

impl EstudyApp {
    pub(super) fn handle_routine(&mut self, message: RoutineMessage) {
        let now = self.clock.now();
        let deleting = message == RoutineMessage::Delete;
        let change = self
            .projects_state
            .change_routine(message, &self.calendar_state.events, now);
        if deleting && !change.remove.is_empty() {
            let lost: Vec<_> = self
                .calendar_state
                .events
                .iter()
                .filter(|event| change.remove.contains(&event.id))
                .cloned()
                .collect();
            let name = lost.first().map_or("", |event| event.title.as_str());
            self.status_banner = Some(format!("\"{name}\" saiu da rotina."));
            self.undo_action = Some(UndoAction::RestoreRoutine(lost));
        }
        for id in change.remove {
            self.calendar_state
                .update(CalendarMessage::DeleteEvent(id), now);
        }
        for event in change.save {
            self.calendar_state
                .update(CalendarMessage::RestoreEvent(event), now);
        }
    }
}
