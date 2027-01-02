//! Desenhos do **eStudy** em SVG: pets, plantas, jardim e paisagens.
//!
//! Tudo aqui é texto SVG puro, sem biblioteca de tela. O computador entrega o texto ao Iced e o
//! celular, ao Flutter; o desenho é o mesmo nos dois.

mod garden;
mod mode;
mod moment;
mod motion;
mod ornaments;
mod pet;
mod pet_prefs;
mod plants;
mod portrait;
mod rare_plants;
mod scene;

pub use garden::{
    GardenLight, Iso, PLANT_FRAME, Plot, Soil, airborne, bed, horizon, lone_ornament, lone_plant,
    next_spot, nursery_center, ornament_scene, patio, scenery, tag,
};
pub use mode::ThemeMode;
pub use moment::{Lids, Moment, alone, flair, petted};
pub use motion::{Actor, Motion, Offset};
pub use pet::{Companion, Neckwear, PetCoat, PetLook, PetPlace, PetPose, pet_svg};
pub use pet_prefs::{PetMessage, PetPrefs};
pub use plants::{Pen, at, mix};
pub use portrait::portrait;
pub use scene::{SCENE_HEIGHT, Scene, StagedScene, covered_corners, scene_svg, staged_scene};
