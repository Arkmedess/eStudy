//! Aplicativo com dados de exemplo.

use std::sync::Arc;

use estudy_domain::ClockPort;

use super::EstudyApp;
use crate::features::bookshelf::BookshelfState;
use crate::features::calendar::CalendarState;
use crate::features::finance::FinanceState;
use crate::features::habits::HabitsState;
use crate::features::home::HomeLoadState;
use crate::features::projects::ProjectsState;
use crate::features::second_brain::SecondBrainState;
use crate::features::studies::StudiesState;

impl EstudyApp {
    /// Todas as telas com dados de exemplo, na data do relógio.
    #[must_use]
    pub fn new(clock: Arc<dyn ClockPort>, home_state: HomeLoadState) -> Self {
        let now = clock.now();
        let today = now.date_naive();
        let projects_state = ProjectsState::sample(today, now);
        Self {
            calendar_state: CalendarState::sample(today, now, &projects_state.projects),
            projects_state,
            habits_state: HabitsState::sample(today),
            second_brain_state: SecondBrainState::sample(now),
            studies_state: StudiesState::sample(today, now),
            bookshelf_state: BookshelfState::sample(today),
            finance_state: FinanceState::sample(today),
            ..Self::empty(clock, home_state)
        }
    }
}
