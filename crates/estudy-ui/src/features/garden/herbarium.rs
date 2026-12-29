//! Aba Herbário: as espécies, a regra de cada uma e a ficha da escolhida.

use chrono::Datelike;
use estudy_domain::{GardenBlock, GardenStats, PlantKind, Progress, Rarity, Species, Stage};
use estudy_ui_kit::widgets::{progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM, FONT_SIZE_2XL,
    FONT_SIZE_BASE, FONT_SIZE_SM, FloraMood, Icon, RADIUS_CONTROL, SPACE_1, SPACE_2, SPACE_3,
    SPACE_4, view_plant_portrait,
};
use iced::widget::{Column, Row, Space, button, column, container, row};
use iced::{Alignment, Length, Padding};

use super::parts::{View, headed, one_line, quiet, ratio, sprite, strong, tile, wide_action};
use super::state::{GardenMessage, HerbariumShelf, capital, duration, short_month};
use super::strip::{choice_style, missing};
use super::view::GardenProps;
use crate::shared::cards::filled;
use crate::shared::page::thin_scroll;

/// Altura de cada cartão quando a aba rola.
const STACKED_CARD: f32 = 210.0;
const STACKED_SHEET: f32 = 620.0;

pub(super) fn view<'a>(
    props: &GardenProps<'a>,
    stats: &GardenStats,
    theme: EstudyTheme,
) -> View<'a> {
    if props.is_stacked() {
        let body = column![
            shelves(props, stats, theme),
            grid(props, stats, 3, STACKED_CARD.into(), theme),
            container(sheet(props, stats, theme)).height(STACKED_SHEET),
        ]
        .spacing(SPACE_3);
        return thin_scroll(body, theme);
    }
    // Menos plantas na prateleira especial: cada retrato fica maior.
    let columns = match shelf_of(props) {
        HerbariumShelf::Common => 5,
        HerbariumShelf::Special => 4,
    };
    row![
        column![
            shelves(props, stats, theme),
            grid(props, stats, columns, Length::Fill, theme)
        ]
        .spacing(SPACE_2),
        container(sheet(props, stats, theme)).width(props.side_width()),
    ]
    .spacing(SPACE_3)
    .into()
}

fn shelf_of(props: &GardenProps<'_>) -> HerbariumShelf {
    let state = props.state;
    state
        .shelf
        .unwrap_or_else(|| HerbariumShelf::of(chosen(props)))
}

/// Duas prateleiras, com quantas de cada já são da pessoa.
fn shelves<'a>(props: &GardenProps<'a>, stats: &GardenStats, theme: EstudyTheme) -> View<'a> {
    let open = shelf_of(props);
    let mut line = Row::new().spacing(SPACE_4);
    for shelf in HerbariumShelf::ALL {
        let of_shelf = Species::ALL
            .into_iter()
            .filter(|species| HerbariumShelf::of(*species) == shelf);
        let all = of_shelf.clone().count();
        let mine = of_shelf.filter(|s| stats.progress(*s).earned()).count();
        let ink = if shelf == open {
            theme.text_primary
        } else {
            theme.text_muted
        };
        let line_ink = if shelf == open {
            theme.accent
        } else {
            theme.bg
        };
        let name = shaped_text(
            format!("{} · {mine} de {all}", shelf.label()),
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_SEMIBOLD,
            ink,
        );
        let mark = container(Space::new().width(Length::Fill).height(2.0))
            .style(move |_| filled(line_ink, 1.0));
        line = line.push(
            button(column![name, mark].spacing(2.0).width(Length::Shrink))
                .on_press(GardenMessage::OpenShelf(shelf))
                .padding(0.0)
                .style(move |_, _| button::Style::default()),
        );
    }
    line.into()
}

fn chosen(props: &GardenProps<'_>) -> Species {
    props.state.species.unwrap_or(props.seed)
}

/// Conquistadas primeiro, e o resumo da coleção no espaço que sobra na última fileira.
fn grid<'a>(
    props: &GardenProps<'a>,
    stats: &GardenStats,
    columns: usize,
    height: Length,
    theme: EstudyTheme,
) -> View<'a> {
    // Largura exata de um cartão, para a última fileira alinhar com as de cima.
    let side = if props.is_stacked() {
        0.0
    } else {
        props.side_width() + SPACE_3
    };
    let gaps = SPACE_3 * f32::from(u16::try_from(columns - 1).unwrap_or(0));
    let all = f32::from(u16::try_from(columns).unwrap_or(1));
    let width = (props.area.width - 2.0 * SPACE_4 - side - gaps) / all;
    let shelf = shelf_of(props);
    let mut species: Vec<_> = Species::ALL
        .into_iter()
        .filter(|species| HerbariumShelf::of(*species) == shelf)
        .map(|species| (species, stats.progress(species)))
        .collect();
    if shelf == HerbariumShelf::Common {
        species.sort_by_key(|(_, progress)| !progress.earned());
    }
    let mut rows = Column::new().spacing(SPACE_3).width(Length::Fill);
    for group in species.chunks(columns) {
        let mut line = Row::new().spacing(SPACE_3).height(height);
        for (species, progress) in group {
            line = line.push(species_card(
                props,
                (*species, *progress),
                width - 2.0 * SPACE_2,
                theme,
            ));
        }
        let free = columns - group.len();
        if let Some(portion) = u16::try_from(free).ok().filter(|free| *free > 0) {
            line = line.push(
                container(collection(stats, props.is_small(), theme))
                    .width((width + SPACE_3).mul_add(f32::from(portion), -SPACE_3)),
            );
        }
        rows = rows.push(line);
    }
    rows.into()
}

fn species_card<'a>(
    props: &GardenProps<'a>,
    (species, progress): (Species, Progress),
    room: f32,
    theme: EstudyTheme,
) -> View<'a> {
    let earned = progress.earned();
    // As especiais se mostram antes de conquistadas: é o que dá vontade de chegar lá.
    let special = species.rarity() != Rarity::Common;
    let picture: View<'a> = if earned || special {
        let look = (species, Stage::Full);
        // O retrato recorta os cantos na cor em volta: aqui, a do cartão.
        view_plant_portrait(
            props.light(theme),
            look,
            // O cartão é vitrine: tudo aceso. A contagem real aparece na ficha.
            FloraMood {
                lit: usize::MAX,
                moving: false,
            },
            theme.card,
        )
    } else {
        let ghost = if props.is_small() { 84.0 } else { 150.0 };
        container(sprite((species, Stage::Full), false, ghost, theme))
            .padding(Padding::ZERO.bottom(SPACE_2))
            .center_x(Length::Fill)
            .align_bottom(Length::Fill)
            .clip(true)
            .style(move |_| filled(theme.surface_soft, RADIUS_CONTROL))
            .into()
    };
    let aside = if earned {
        let grown = props.state.blocks.iter();
        let count = grown.filter(|b| b.species == species && b.grew()).count();
        if props.is_small() {
            format!("×{count}")
        } else {
            format!("{count} no jardim")
        }
    } else if special {
        species.rarity().label().to_string()
    } else {
        species.kind().label().to_string()
    };
    let rule = if earned && !props.is_small() {
        format!("{} · {}", species.kind().label(), species.rule())
    } else {
        species.rule().to_string()
    };
    let mut body = column![
        picture,
        row![
            one_line(
                species.label(),
                room - if earned { 36.0 } else { 62.0 },
                theme.fs(FONT_SIZE_BASE),
                theme.text_primary,
                true
            ),
            quiet(aside, theme)
        ]
        .align_y(Alignment::Center),
        one_line(&rule, room, theme.fs(FONT_SIZE_SM), theme.text_muted, false),
    ]
    .spacing(SPACE_1);
    if !earned {
        body = body.push(progress_track(
            ratio(progress.done, progress.needed),
            CategoryColor::Lavender.solid(theme),
            theme,
        ));
    }
    let is_open = chosen(props) == species;
    button(body)
        .on_press(GardenMessage::OpenSpecies(species))
        .padding(SPACE_2)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_, status| {
            let mut style = choice_style(is_open, status, theme);
            if matches!(status, button::Status::Active) {
                style.background = Some(theme.card.into());
            }
            style.border.radius = theme.card_radius().into();
            style.shadow = theme.card_style().shadow;
            style
        })
        .into()
}

fn collection<'a>(stats: &GardenStats, small: bool, theme: EstudyTheme) -> View<'a> {
    let is_earned = |species: &Species| stats.progress(*species).earned();
    let total = Species::ALL.iter().filter(|s| is_earned(s)).count();
    let mut body = column![headed(
        (Icon::Star, CategoryColor::Lavender, "Sua coleção"),
        Some(format!("{total} de {}", Species::ALL.len())),
        theme
    )]
    .spacing(if small { SPACE_1 } else { SPACE_3 });
    for kind in PlantKind::ALL {
        let of_kind = Species::ALL.into_iter().filter(|s| s.kind() == kind);
        let all = of_kind.clone().count();
        let mine = of_kind.filter(is_earned).count();
        let count = |n: usize| u32::try_from(n).unwrap_or(0);
        body = body.push(
            row![
                container(quiet(kind.plural(), theme)).width(84.0),
                progress_track(ratio(count(mine), count(all)), theme.accent, theme),
                quiet(format!("{mine}/{all}"), theme),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    if !small {
        body = body.push(quiet(
            "Semente se conquista estudando. Nada é comprado.",
            theme,
        ));
    }
    tile(container(body).center_y(Length::Fill), Length::Fill, theme).into()
}

fn sheet<'a>(props: &GardenProps<'a>, stats: &GardenStats, theme: EstudyTheme) -> View<'a> {
    let species = chosen(props);
    let progress = stats.progress(species);
    let earned = progress.earned();
    let name = shaped_text(
        species.label(),
        theme.fs(FONT_SIZE_2XL),
        FONT_SERIF_MEDIUM,
        theme.text_primary,
    );
    let height = if props.is_small() { 58.0 } else { 88.0 };
    let shown = shown_form(props, species);
    let mut stages = Row::new().align_y(Alignment::End);
    for stage in Stage::ALL {
        let range = match stage {
            Stage::Sprout => "até 14",
            Stage::Young => "15 a 24",
            Stage::Formed => "25 a 49",
            Stage::Full if props.is_small() => "50 +",
            Stage::Full => "50 ou mais",
        };
        let form = species.form(stage);
        let step = column![
            sprite((species, stage), true, height, theme),
            shaped_text(
                form.unwrap_or(stage.label()),
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.text_primary
            ),
            quiet(range, theme),
        ]
        .align_x(Alignment::Center)
        .width(Length::Fill)
        .clip(true);
        stages = stages.push(match form {
            Some(_) => form_choice(step.into(), stage, stage == shown, theme),
            None => step.into(),
        });
    }
    let action = if !earned {
        wide_action(
            None,
            capital(&missing(species, progress.needed - progress.done)),
            None,
            theme,
        )
    } else if species == props.seed {
        wide_action(None, "É a sua próxima semente", None, theme)
    } else {
        wide_action(
            Some(Icon::Sprout),
            "Usar como próxima semente",
            Some(GardenMessage::ChooseSeed(species)),
            theme,
        )
    };
    let body = column![
        view_plant_portrait(
            props.light(theme),
            (species, shown),
            props.mood(species, stats),
            theme.card
        ),
        column![name, quiet(family(species), theme)],
        Space::new().height(SPACE_1),
        strong(
            if species.form(Stage::Full).is_some() {
                "Tem duas formas, pelos minutos do bloco"
            } else {
                "Cresce com os minutos do bloco"
            },
            theme
        ),
        stages,
        history(props, species, theme),
        action,
    ]
    .spacing(SPACE_2);
    tile(body, Length::Fill, theme).into()
}

/// A forma escolhida na ficha, se a espécie tiver mais de uma.
fn shown_form(props: &GardenProps<'_>, species: Species) -> Stage {
    props
        .state
        .form
        .filter(|stage| species.form(*stage).is_some())
        .unwrap_or(Stage::Full)
}

/// Uma das formas, que troca o retrato de cima ao ser clicada.
fn form_choice(step: View<'_>, stage: Stage, is_shown: bool, theme: EstudyTheme) -> View<'_> {
    button(step)
        .on_press(GardenMessage::ShowForm(stage))
        .padding(Padding::ZERO.bottom(SPACE_1))
        .width(Length::Fill)
        .style(move |_, status| choice_style(is_shown, status, theme))
        .into()
}

/// `Árvore lendária · 100 h de foco somadas`.
fn family(species: Species) -> String {
    let kind = species.kind().label();
    let rule = species.rule();
    match species.rarity() {
        Rarity::Common => format!("{kind} · {rule}"),
        rarity => format!("{kind} {} · {rule}", rarity.label().to_lowercase()),
    }
}

fn history<'a>(props: &GardenProps<'a>, species: Species, theme: EstudyTheme) -> View<'a> {
    let mine: Vec<&GardenBlock> = props
        .state
        .blocks
        .iter()
        .filter(|block| block.species == species && block.grew())
        .collect();
    let Some(first) = mine.first() else {
        return quiet("Ainda não há nenhuma no jardim.", theme);
    };
    let minutes = mine.iter().map(|block| block.minutes).sum();
    let blocks = if mine.len() == 1 { "bloco" } else { "blocos" };
    quiet(
        format!(
            "{} em {} {blocks} · a primeira em {} {}",
            duration(minutes),
            mine.len(),
            first.day().day(),
            short_month(first.day().month())
        ),
        theme,
    )
}
