//! Aba Herbário: as espécies, a regra de cada uma e a ficha da escolhida.

use chrono::Datelike;
use estudy_domain::{GardenBlock, GardenStats, Progress, Rarity, Species, Stage};
use estudy_ui_kit::widgets::{pill_chip, progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_SEMIBOLD, FONT_SIZE_2XL, FONT_SIZE_BASE, FONT_SIZE_SM,
    FloraMood, GardenLight, Icon, RADIUS_CONTROL, SPACE_1, SPACE_2, SPACE_3, SPACE_4, ThemeMode,
    view_plant_portrait,
};
use iced::widget::{Column, Row, Space, button, column, container, row};
use iced::{Alignment, Color, Length, Padding};

use super::parts::{View, headed, one_line, quiet, ratio, sprite, strong, tile, wide_action};
use super::state::{GardenMessage, capital, duration, short_month};
use super::strip::{choice_style, missing};
use super::view::GardenProps;
use crate::shared::cards::{filled, rarity_heading, rarity_ink};
use crate::shared::page::thin_scroll;

const STACKED_SHEET: f32 = 620.0;
/// Ordem das prateleiras.
const BY_RARITY: [Rarity; 3] = [Rarity::Legendary, Rarity::Rare, Rarity::Common];

pub(super) fn view<'a>(
    props: &GardenProps<'a>,
    stats: &GardenStats,
    theme: EstudyTheme,
) -> View<'a> {
    if props.is_stacked() {
        let body = column![
            filters(props, stats, theme),
            shelves(props, stats, theme),
            container(sheet(props, stats, theme)).height(STACKED_SHEET),
        ]
        .spacing(SPACE_3);
        return thin_scroll(body, theme);
    }
    row![
        column![
            filters(props, stats, theme),
            thin_scroll(shelves(props, stats, theme), theme)
        ]
        .spacing(SPACE_3)
        .width(Length::Fill),
        container(sheet(props, stats, theme)).width(props.side_width()),
    ]
    .spacing(SPACE_3)
    .into()
}

/// As espécies de uma raridade e quantas delas já são da pessoa.
fn of_rarity(rarity: Rarity, stats: &GardenStats) -> (Vec<(Species, Progress)>, usize) {
    let mut species: Vec<_> = Species::ALL
        .into_iter()
        .filter(|species| species.rarity() == rarity)
        .map(|species| (species, stats.progress(species)))
        .collect();
    species.sort_by_key(|(_, progress)| !progress.earned());
    let mine = species.iter().filter(|(_, p)| p.earned()).count();
    (species, mine)
}

/// Todas ou uma raridade só, com o tamanho da coleção no fim da linha.
fn filters<'a>(props: &GardenProps<'a>, stats: &GardenStats, theme: EstudyTheme) -> View<'a> {
    let open = props.state.shelf;
    let chip = |label, rarity: Option<Rarity>| {
        let message = GardenMessage::OpenShelf(rarity);
        pill_chip(label, None, None, open == rarity, message, theme)
    };
    let mut line = row![chip("Todas", None)]
        .spacing(SPACE_1)
        .align_y(Alignment::Center);
    for rarity in BY_RARITY {
        line = line.push(chip(rarity.plural(), Some(rarity)));
    }
    let mine = Species::ALL
        .iter()
        .filter(|species| stats.progress(**species).earned())
        .count();
    line.push(Space::new().width(Length::Fill))
        .push(strong(
            format!("{mine} de {} sementes", Species::ALL.len()),
            theme,
        ))
        .into()
}

/// Uma prateleira por raridade, das mais raras às comuns.
fn shelves<'a>(props: &GardenProps<'a>, stats: &GardenStats, theme: EstudyTheme) -> View<'a> {
    let mut body = Column::new().spacing(SPACE_4).width(Length::Fill);
    for rarity in BY_RARITY {
        if props.state.shelf.is_some_and(|open| open != rarity) {
            continue;
        }
        let (species, mine) = of_rarity(rarity, stats);
        let spare = (rarity == Rarity::Rare)
            .then(|| nearest_card(props, stats, theme))
            .flatten();
        body = body.push(
            column![
                rarity_heading(rarity, (mine, species.len()), theme),
                grid(props, &species, layout(props, rarity), spare, theme),
            ]
            .spacing(SPACE_2),
        );
    }
    body.into()
}

/// Colunas e altura dos cartões: quanto mais rara, mais alto o retrato.
fn layout(props: &GardenProps<'_>, rarity: Rarity) -> (usize, f32) {
    let small = props.is_small();
    match rarity {
        _ if props.is_stacked() => (3, 230.0),
        Rarity::Common => (5, if small { 196.0 } else { 236.0 }),
        Rarity::Rare => (5, if small { 246.0 } else { 300.0 }),
        Rarity::Legendary => (5, if small { 268.0 } else { 330.0 }),
    }
}

fn chosen(props: &GardenProps<'_>) -> Species {
    props.state.species.unwrap_or(props.seed)
}

/// Cartões em fileiras; nas raras, a sobra da fileira mostra a semente mais perto.
fn grid<'a>(
    props: &GardenProps<'a>,
    species: &[(Species, Progress)],
    (columns, height): (usize, f32),
    spare: Option<View<'a>>,
    theme: EstudyTheme,
) -> View<'a> {
    let side = if props.is_stacked() {
        0.0
    } else {
        props.side_width() + SPACE_3
    };
    let count = |n: usize| f32::from(u16::try_from(n).unwrap_or(1));
    let wide = props.area.width - 2.0 * SPACE_4 - side - SPACE_3;
    let width = (wide - SPACE_3 * count(columns - 1)) / count(columns);
    let mut rows = Column::new().spacing(SPACE_3).width(Length::Fill);
    let mut spare = spare;
    for group in species.chunks(columns) {
        let mut line = Row::new().spacing(SPACE_3).height(height);
        for (species, progress) in group {
            let room = width - 2.0 * SPACE_2;
            let card = species_card(props, (*species, *progress), room, theme);
            line = line.push(container(card).width(width));
        }
        if group.len() < columns
            && let Some(extra) = spare.take()
        {
            line = line.push(extra);
        }
        rows = rows.push(line);
    }
    rows.into()
}

/// A semente que falta com a maior parte do caminho andada.
fn nearest(stats: &GardenStats) -> Option<(Species, Progress)> {
    Species::ALL
        .into_iter()
        .map(|species| (species, stats.progress(species)))
        .filter(|(_, progress)| !progress.earned())
        .max_by(|a, b| {
            let walked = |p: &Progress| ratio(p.done, p.needed);
            walked(&a.1).total_cmp(&walked(&b.1))
        })
}

fn nearest_card<'a>(
    props: &GardenProps<'a>,
    stats: &GardenStats,
    theme: EstudyTheme,
) -> Option<View<'a>> {
    let (species, progress) = nearest(stats)?;
    let height = if props.is_small() { 92.0 } else { 130.0 };
    let body = column![
        headed(
            (Icon::Star, CategoryColor::Lavender, "A mais perto"),
            None,
            theme
        ),
        container(sprite((species, Stage::Full), true, height, theme))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
        strong(species.label(), theme),
        quiet(missing(species, progress.needed - progress.done), theme),
        progress_track(
            ratio(progress.done, progress.needed),
            CategoryColor::Lavender.solid(theme),
            theme
        ),
    ]
    .spacing(SPACE_1);
    Some(tile(body, Length::Fill, theme).into())
}

/// Na vitrine é sempre dia: à noite as cores das comuns sumiriam ao lado das raras.
fn daylight() -> GardenLight {
    GardenLight::at(12, 1, ThemeMode::Light)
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
            daylight(),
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
        match count {
            0 => "nova".to_string(),
            _ if props.is_small() => format!("×{count}"),
            _ => format!("{count} no jardim"),
        }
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
    let ring = rarity_ink(species.rarity(), theme);
    button(body)
        .on_press(GardenMessage::OpenSpecies(species))
        .padding(SPACE_2)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_, status| {
            let mut style = choice_style(is_open, status, theme);
            if matches!(status, button::Status::Active) {
                style.background = Some(theme.card.into());
                if let Some(ink) = ring.filter(|_| !is_open) {
                    style.border.color = Color { a: 0.45, ..ink };
                    style.border.width = 1.0;
                }
            }
            style.border.radius = theme.card_radius().into();
            style.shadow = theme.card_style().shadow;
            style
        })
        .into()
}

fn sheet<'a>(props: &GardenProps<'a>, stats: &GardenStats, theme: EstudyTheme) -> View<'a> {
    let species = chosen(props);
    let progress = stats.progress(species);
    let earned = progress.earned();
    let name = shaped_text(
        species.label(),
        theme.title_size(FONT_SIZE_2XL),
        theme.title_font(),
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
