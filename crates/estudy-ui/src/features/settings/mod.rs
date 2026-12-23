//! Ajustes em quatro abas: aparência, o seu dia, os seus dados e atalhos.

mod appearance;
mod data;
mod day;
mod parts;
mod shortcuts;
mod state;
mod theme_thumb;
mod view;

pub use state::{
    AutoBackup, CopyEntry, DataRequest, ModeChoice, SettingsMessage, SettingsState, SettingsTab,
    StartIn,
};
pub use view::{PlanBlock, PlanDay, Preview, SettingsViewProps, Stored, view_settings};
