//! Ajustes em cinco abas: aparência, pet, o seu dia, os seus dados e atalhos.

mod appearance;
mod data;
mod day;
mod parts;
mod pet;
mod pet_tab;
mod shortcuts;
mod state;
mod view;

pub use pet::{PetMessage, PetPrefs};
pub use state::{
    AgentEntry, AutoBackup, CopyEntry, DataRequest, ModeChoice, SettingsMessage, SettingsState,
    SettingsTab, StartIn,
};
pub use view::{PlanBlock, PlanDay, Preview, SettingsViewProps, Stored, WallOption, view_settings};
