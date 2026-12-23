//! Peças pequenas repetidas nas abas de Conquistas.

use estudy_domain::{Medal, MedalArea, Prize};
use estudy_ui_kit::widgets::{progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_SM,
    INSET_BLOCK, Icon, MedalFace, PetLook, RADIUS_CARD, SPACE_2, view_ornament, view_pet_sample,
};
use iced::widget::{Row, container, row};
use iced::{Alignment, Border, Element, Length};

use super::state::{AchievementsMessage, AchievementsState};
use crate::shared::cards::tile_heading;

pub(super) type View<'a> = Element<'a, AchievementsMessage>;

/// Transparência de um item ainda não ganho.
const LOCKED: f32 = 0.4;

pub(super) fn quiet<'a>(content: impl Into<String>, theme: EstudyTheme) -> iced::widget::Text<'a> {
    let size = theme.fs(FONT_SIZE_SM);
    shaped_text(content.into(), size, FONT_SANS, theme.text_muted)
}

pub(super) fn strong<'a>(content: impl Into<String>, theme: EstudyTheme) -> iced::widget::Text<'a> {
    let size = theme.fs(FONT_SIZE_BASE);
    shaped_text(content.into(), size, FONT_SANS_SEMIBOLD, theme.text_primary)
}

pub(super) const fn color_of(area: MedalArea) -> CategoryColor {
    match area {
        MedalArea::Focus => CategoryColor::Slate,
        MedalArea::Studies => CategoryColor::Ochre,
        MedalArea::Reading => CategoryColor::Lavender,
        MedalArea::Tasks => CategoryColor::Terracotta,
        MedalArea::Habits => CategoryColor::Coral,
        MedalArea::Garden => CategoryColor::Sage,
    }
}

const fn icon_of(medal: Medal) -> Icon {
    match medal {
        Medal::BeforeSunrise => Icon::Sun,
        Medal::CleanDesk => Icon::Moon,
        Medal::LearnedFromErrors | Medal::ConnectedNotes | Medal::Highlighter => Icon::Pencil,
        _ => match medal.area() {
            MedalArea::Focus => Icon::Clock,
            MedalArea::Studies => Icon::GraduationCap,
            MedalArea::Reading => Icon::BookOpen,
            MedalArea::Tasks => Icon::CheckSquare,
            MedalArea::Habits => Icon::Flame,
            MedalArea::Garden => Icon::Sprout,
        },
    }
}

impl AchievementsState {
    pub(super) fn face(&self, medal: Medal) -> MedalFace {
        MedalFace {
            icon: icon_of(medal),
            category: color_of(medal.area()),
            ratio: self.ratio(medal),
            earned: self.has(medal),
        }
    }

    /// `64 de 100`.
    pub(super) fn count(&self, medal: Medal) -> String {
        format!("{} de {}", self.done(medal), medal.needed())
    }

    pub(super) fn bar<'a>(&self, medal: Medal, theme: EstudyTheme) -> View<'a> {
        progress_track(
            self.ratio(medal),
            color_of(medal.area()).solid(theme),
            theme,
        )
    }
}

/// O item desenhado; os do pet aparecem nele.
pub(super) fn prize_art<'a>(prize: Prize, look: PetLook, side: f32, owned: bool) -> View<'a> {
    let opacity = if owned { 1.0 } else { LOCKED };
    match prize {
        Prize::Pet(item) => {
            let look = PetLook {
                head: Some(item),
                ..look
            };
            view_pet_sample(look, side, opacity)
        }
        Prize::Garden(item) => view_ornament(item, side, opacity),
    }
}

/// Cartão branco da casa, na altura do conteúdo.
pub(super) fn sheet<'a>(
    body: impl Into<View<'a>>,
    theme: EstudyTheme,
) -> container::Container<'a, AchievementsMessage> {
    container(body)
        .padding(INSET_BLOCK)
        .width(Length::Fill)
        .style(move |_| theme.card_style())
}

/// Contorno do que está escolhido, por cima do estilo do cartão.
pub(super) fn ring(on: bool, theme: EstudyTheme) -> Border {
    Border {
        color: if on {
            theme.accent
        } else {
            theme.border_subtle
        },
        width: if on { 2.0 } else { 1.0 },
        radius: RADIUS_CARD.into(),
    }
}

/// Título de cartão com uma informação curta à direita.
pub(super) fn headed<'a>(
    icon: Icon,
    category: CategoryColor,
    title: &'static str,
    aside: impl Into<String>,
    theme: EstudyTheme,
) -> Row<'a, AchievementsMessage> {
    row![
        tile_heading(icon, category, title, None, theme),
        quiet(aside, theme).wrapping(iced::widget::text::Wrapping::None),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
}
