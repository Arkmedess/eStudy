//! Fatia do Jardim: cada bloco de foco vira uma planta.

mod details;
mod herbarium;
mod parts;
mod rhythm;
mod state;
mod strip;
mod view;

pub use state::{GardenMessage, GardenRequest, GardenState, GardenTab, HerbariumShelf};
pub use view::{GardenProps, view_garden_page};
