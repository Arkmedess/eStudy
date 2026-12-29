//! Faixa sob a cena: hoje, a semana, a próxima semente e a conquista mais perto.

use chrono::Days;
use estudy_domain::{GardenStats, Species, Stage};
use estudy_ui_kit::widgets::{progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_MEDIUM, FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_CONTROL,
    SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{Row, Space, button, column, container, row, text};
use iced::{Alignment, Border, Length};

use super::parts::{View, bars, big, headed, quiet, ratio, sprite, strong, tile};
use super::state::{GardenMessage, duration, short_weekday};
use super::view::GardenProps;

pub(super) fn cards<'a>(
    props: &GardenProps<'a>,
    stats: &GardenStats,
    height: f32,
    theme: EstudyTheme,
) -> [View<'a>; 4] {
    [
        today_card(props, height, theme),
        week_card(props, height, theme),
        seeds_card(props, stats, height, theme),
        almost_card(stats, height, theme),
    ]
}

fn today_card<'a>(props: &GardenProps<'a>, height: f32, theme: EstudyTheme) -> View<'a> {
    let today = props.today();
    let plants = props.state.planted_on(today).len();
    let name = if plants == 1 { "planta" } else { "plantas" };
    let (done, goal) = props.cycles;
    let body = column![
        headed((Icon::Timer, CategoryColor::Coral, "Hoje"), None, theme),
        row![
            big(duration(props.state.minutes_on(today)), theme),
            quiet(format!("{plants} {name}"), theme),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
        Space::new().height(Length::Fill),
        progress_track(ratio(done, goal), theme.accent, theme),
        quiet(format!("{done} de {goal} blocos da meta"), theme),
    ]
    .spacing(SPACE_1);
    tile(body, height, theme).into()
}

fn week_card<'a>(props: &GardenProps<'a>, height: f32, theme: EstudyTheme) -> View<'a> {
    let today = props.today();
    let days: Vec<_> = (0..7)
        .rev()
        .map(|back| {
            let day = today - Days::new(back);
            let minutes = props.state.minutes_on(day);
            (short_weekday(day).to_string(), minutes, back == 0)
        })
        .collect();
    let total = days.iter().map(|(_, minutes, _)| minutes).sum();
    let body = column![
        headed(
            (Icon::BarChart3, CategoryColor::Sage, "Últimos 7 dias"),
            Some(duration(total)),
            theme
        ),
        container(bars(&days, height - 86.0, theme)).align_bottom(Length::Fill),
    ]
    .spacing(SPACE_1);
    tile(body, height, theme).into()
}

/// As conquistadas e, se faltarem, as próximas em silhueta; a escolhida sempre aparece.
fn seed_choices(stats: &GardenStats, seed: Species, room: usize) -> Vec<(Species, bool)> {
    let mut choices: Vec<_> = Species::ALL
        .into_iter()
        .map(|species| (species, stats.progress(species).earned()))
        .collect();
    choices.sort_by_key(|(_, earned)| !earned);
    if let Some(at) = choices.iter().position(|(species, _)| *species == seed)
        && at >= room
    {
        choices.swap(at, room - 1);
    }
    choices.truncate(room);
    choices
}

fn seeds_card<'a>(
    props: &GardenProps<'a>,
    stats: &GardenStats,
    height: f32,
    theme: EstudyTheme,
) -> View<'a> {
    let room = if props.is_small() { 4 } else { 5 };
    let mut line = Row::new().spacing(6.0).width(Length::Fill);
    let size = theme.fs(if props.is_small() {
        FONT_SIZE_XS
    } else {
        FONT_SIZE_SM
    });
    for (species, earned) in seed_choices(stats, props.seed, room) {
        line = line.push(seed(
            (species, earned),
            species == props.seed,
            (height - 88.0, size),
            theme,
        ));
    }
    let body = column![
        headed(
            (Icon::Sprout, CategoryColor::Ochre, "Próxima semente"),
            None,
            theme
        ),
        line,
    ]
    .spacing(SPACE_2);
    tile(body, height, theme).into()
}

fn seed<'a>(
    (species, earned): (Species, bool),
    chosen: bool,
    (height, size): (f32, f32),
    theme: EstudyTheme,
) -> View<'a> {
    let message = if earned {
        GardenMessage::ChooseSeed(species)
    } else {
        GardenMessage::OpenSpecies(species)
    };
    let ink = if earned {
        theme.text_primary
    } else {
        theme.text_muted
    };
    // Os nomes compridos não cabem na fileira; a ficha mostra o inteiro.
    let name = match species {
        Species::Ipe => "Ipê",
        Species::Echeveria => "Suculenta",
        Species::Jabuticaba => "Jabuticaba",
        Species::Maple => "Bordo",
        Species::Christmas => "Natal",
        Species::Guardian => "Guardiã",
        Species::Constellation => "Constelação",
        Species::Cosmic => "Cósmica",
        _ => species.label(),
    };
    let name = shaped_text(name, size, FONT_SANS_MEDIUM, ink).wrapping(text::Wrapping::None);
    let face = column![
        sprite((species, Stage::Formed), earned, height, theme),
        name
    ]
    .align_x(Alignment::Center)
    .width(Length::Fill);
    button(face)
        .on_press(message)
        .padding([SPACE_1, 0.0])
        .width(Length::Fill)
        .clip(true)
        .style(move |_, status| choice_style(chosen, status, theme))
        .into()
}

/// Fundo suave; o escolhido ganha contorno.
pub(super) fn choice_style(
    chosen: bool,
    status: button::Status,
    theme: EstudyTheme,
) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let fill = if hovered {
        theme.card_hover
    } else {
        theme.surface_soft
    };
    button::Style {
        background: Some(fill.into()),
        text_color: theme.text_primary,
        border: Border {
            color: theme.accent,
            width: if chosen { 1.5 } else { 0.0 },
            radius: RADIUS_CONTROL.into(),
        },
        ..button::Style::default()
    }
}

/// O que falta, na unidade da regra.
pub(super) fn missing(species: Species, left: u32) -> String {
    let unit = match species {
        Species::Tulip
        | Species::Lavender
        | Species::Sunflower
        | Species::Wisteria
        | Species::Moonflower => "blocos",
        Species::Hydrangea
        | Species::Rose
        | Species::Cherry
        | Species::Christmas
        | Species::Crown => "dias",
        Species::Lemon => "questões",
        Species::Guardian => "sementes",
        Species::Cactus | Species::Pine => return species.rule().to_string(),
        _ => "h de foco",
    };
    let verb = if left == 1 { "falta" } else { "faltam" };
    let unit = match (left, unit) {
        (1, "blocos") => "bloco",
        (1, "dias") => "dia",
        (1, "questões") => "questão",
        (1, "sementes") => "semente",
        _ => unit,
    };
    format!("{verb} {left} {unit}")
}

fn almost_card<'a>(stats: &GardenStats, height: f32, theme: EstudyTheme) -> View<'a> {
    let lavender = CategoryColor::Lavender;
    let body: View<'a> = if let Some((species, progress)) = stats.almost() {
        let facts = column![
            strong(species.label(), theme),
            quiet(missing(species, progress.needed - progress.done), theme),
            progress_track(
                ratio(progress.done, progress.needed),
                lavender.solid(theme),
                theme
            ),
        ]
        .spacing(SPACE_1)
        .width(Length::Fill);
        let picture = sprite((species, Stage::Formed), true, height - 66.0, theme);
        button(
            row![picture, facts]
                .spacing(SPACE_3)
                .align_y(Alignment::Center),
        )
        .on_press(GardenMessage::OpenSpecies(species))
        .padding(0)
        .style(|_, _| button::Style::default())
        .into()
    } else {
        quiet("Você já conquistou todas as espécies.", theme)
    };
    let head = headed((Icon::Star, lavender, "Quase lá"), None, theme);
    let body = column![head, container(body).center_y(Length::Fill)].spacing(SPACE_1);
    tile(body, height, theme).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn the_chosen_seed_is_always_among_the_choices() {
        let mut stats = GardenStats::default();
        stats.finished = 10;
        let choices = seed_choices(&stats, Species::Jabuticaba, 4);
        assert_eq!(choices.len(), 4);
        assert_eq!(choices[3].0, Species::Jabuticaba);
        assert_eq!(
            seed_choices(&stats, Species::Tulip, 4)
                .iter()
                .filter(|(species, _)| *species == Species::Tulip)
                .count(),
            1
        );
    }

    #[test]
    fn what_is_missing_agrees_in_number() {
        assert_eq!(missing(Species::Tulip, 1), "falta 1 bloco");
        assert_eq!(missing(Species::Rose, 2), "faltam 2 dias");
        assert_eq!(missing(Species::Jabuticaba, 54), "faltam 54 h de foco");
    }
}
