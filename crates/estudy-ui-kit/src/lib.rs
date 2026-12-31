//! Design System oficial do **eStudy** em `Iced`.

mod book_art;
mod clock_face;
mod coin;
mod flora;
pub mod fonts;
mod garden_view;
pub mod heatmap;
pub mod icons;
pub mod layout;
mod medal;
mod motif;
mod motion;
mod pet;
mod pet_motion;
mod room;
mod scene;
pub mod sparkline;
pub mod theme;
pub mod widgets;

pub use estudy_art::{
    Companion, GardenLight, Lids, Moment, Neckwear, PetCoat, PetLook, PetMessage, PetPlace,
    PetPose, PetPrefs, Scene, Soil, ThemeMode, pet_svg, scene_svg,
};

pub use clock_face::{draw_clock, view_clock};
pub use coin::view_coin;
pub use flora::FloraMood;
pub use fonts::{
    FONT_MONO, FONT_MONO_MEDIUM, FONT_SANS, FONT_SANS_BOLD, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SERIF, FONT_SERIF_ITALIC, FONT_SERIF_MEDIUM, FONT_SIZE_2XL, FONT_SIZE_BASE,
    FONT_SIZE_DISPLAY, FONT_SIZE_HERO_TIMER, FONT_SIZE_LG, FONT_SIZE_MD, FONT_SIZE_SM,
    FONT_SIZE_TIMER, FONT_SIZE_XL, FONT_SIZE_XS, embedded_fonts,
};
pub use garden_view::{
    BedPlant, GardenBed, GardenSpan, GardenTouch, GardenView, view_garden, view_ornament,
    view_ornament_scene, view_patio, view_plant, view_plant_portrait,
};
pub use heatmap::{HeatmapData, HeatmapGrid};
pub use icons::{Icon, IllustratedIcon};
pub use layout::{
    ActionKind, Density, SectionHeading, action_button, empty_state, list_row, section_card,
};
pub use medal::{MedalFace, view_medal, view_shield};
pub use motif::{Motif, draw_motif, view_garnish};
pub use motion::Breeze;
pub use pet::view_pet_sample;
pub use pet_motion::view_pet;
pub use room::{room_svg, view_room};
pub use scene::{scene_handle, view_scene};
pub use sparkline::{SparklineCanvas, SparklineData};
pub use theme::{
    BoardFrameStyle, BookPalette, CategoryColor, ClockFace, CosmeticLoadout, EstudyTheme,
    FontScale, INSET_BLOCK, INSET_CARD, INSET_CHIP, INSET_COLUMN, Landscape, RADIUS_CARD,
    RADIUS_CHIP, RADIUS_CONTROL, RADIUS_DRAWER, RADIUS_PANEL, RADIUS_PILL, SIDEBAR_COMPACT_WIDTH,
    SIDEBAR_WIDTH, SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_5, SPACE_6, SPACE_8, ShelfWood,
    TOPBAR_HEIGHT, ThemePreset, contrast_ratio, meets_wcag_aa,
};
