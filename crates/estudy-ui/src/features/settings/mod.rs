//! Ajustes em seis abas: aparência, pet, o seu dia, agentes, os seus dados e atalhos.

mod agents;
mod appearance;
mod cloud;
mod data;
mod day;
mod parts;
mod pet_tab;
mod shortcuts;
mod state;
mod view;

pub use estudy_ui_kit::{PetMessage, PetPrefs};
pub use state::{
    AgentApp, AgentEntry, AutoBackup, CloudStage, CloudState, CopyEntry, DataRequest, ModeChoice,
    SettingsMessage, SettingsState, SettingsTab, StartIn, UpdateStage,
};
pub use view::{PlanBlock, PlanDay, Preview, SettingsViewProps, Stored, WallOption, view_settings};
