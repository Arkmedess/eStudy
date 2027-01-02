//! Fatia Tarefas & Projetos (`Semana | Calendário | Kanban`, Drag & Drop, Menu de Contexto e Modais).

pub(crate) mod deadline;
pub mod focus_request;
pub mod modals;
mod month;
pub mod routine;
mod routine_grid;
pub mod state;
pub mod view;
mod week;

pub use focus_request::view_focus_request;
pub use routine::RoutineMessage;
pub use state::{
    ContextSubmenu, DRAFT_FIELD, DescriptionTab, DragTarget, ProjectsMessage, ProjectsState,
    TaskContextMenu, TaskDrawerState, TaskModalMode, TaskModalState, TasksScreen, TasksViewMode,
    UpcomingEventItem, project_color_index,
};
pub use view::{CONTEXT_SIDEBAR_WIDTH, ProjectsSlot, view_projects};
pub(crate) use week::total_free;
