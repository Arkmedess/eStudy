//! Coluna da direita: a planta escolhida e as outras do mesmo dia.

use estudy_domain::{GardenBlock, GardenStats, Species};
use estudy_ui_kit::widgets::{hairline_divider, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_MONO, FONT_SERIF_ITALIC, FONT_SERIF_MEDIUM,
    FONT_SIZE_2XL, FONT_SIZE_BASE, FONT_SIZE_SM, INSET_CARD, Icon, RADIUS_CHIP, RADIUS_CONTROL,
    SPACE_1, SPACE_2, SPACE_3, ThemeMode, action_button, view_plant_portrait,
};
use iced::widget::{Column, button, column, container, row};
use iced::{Alignment, Length};

use super::parts::{View, category_of, headed, one_line, quiet, sprite, tile, wide_action};
use super::state::{GardenMessage, area_of, end_of, title_of, when};
use super::strip::choice_style;
use super::view::GardenProps;
use crate::shared::cards::{badge, filled};
use crate::shared::hover::icon_tile;

const NOTE_LETTERS: usize = 110;

pub(super) fn selected<'a>(
    props: &GardenProps<'a>,
    stats: &GardenStats,
    theme: EstudyTheme,
) -> View<'a> {
    let body = props.state.current().map_or_else(
        || first_plant(props, stats, theme),
        |block| plant_card(props, block, stats, theme),
    );
    tile(body, Length::Fill, theme).into()
}

/// Sem nenhum bloco ainda: o que vai nascer aqui.
fn first_plant<'a>(props: &GardenProps<'a>, stats: &GardenStats, theme: EstudyTheme) -> View<'a> {
    let look = (props.seed, estudy_domain::Stage::Sprout);
    column![
        view_plant_portrait(
            props.light(theme),
            look,
            props.mood(props.seed, stats),
            theme.card
        ),
        title("Seu primeiro broto", theme),
        quiet(
            "Cada bloco de foco vira uma planta. Quanto mais minutos, maior ela cresce.",
            theme
        ),
    ]
    .spacing(SPACE_2)
    .into()
}

fn title<'a>(name: &'static str, theme: EstudyTheme) -> View<'a> {
    let size = theme.fs(FONT_SIZE_2XL);
    shaped_text(name, size, FONT_SERIF_MEDIUM, theme.text_primary).into()
}

fn plant_card<'a>(
    props: &GardenProps<'a>,
    block: &'a GardenBlock,
    stats: &GardenStats,
    theme: EstudyTheme,
) -> View<'a> {
    let category = category_of(block, props.subjects);
    let waiting = props.state.nursery().iter().any(|b| b.id == block.id);
    let stage = if waiting {
        "Muda"
    } else {
        block.stage().label()
    };
    let name = row![
        container(title(block.species.label(), theme)).width(Length::Fill),
        badge(
            stage.to_string(),
            category.solid(theme),
            category.chip(theme),
            theme
        ),
    ]
    .align_y(Alignment::Center);
    let time = format!(
        "{} · {} – {}",
        when(block.day(), props.today()),
        block.started_at.format("%H:%M"),
        end_of(block).format("%H:%M")
    );
    let result = match block.questions {
        _ if block.interrupted => "bloco interrompido".to_string(),
        (0, _) => "bloco concluído".to_string(),
        (done, right) => format!("{done} questões · {right} acertos"),
    };
    let minutes = format!("{} min em foco", block.minutes);
    let subject = if block.reading {
        Icon::BookOpen
    } else {
        Icon::CheckSquare
    };
    let room = props.side_room() - 30.0 - SPACE_3;
    let mut body = column![
        view_plant_portrait(
            props.light(theme),
            (block.species, block.stage()),
            props.mood(block.species, stats),
            theme.card
        ),
        column![name, quiet(time, theme)],
        fact(
            (subject, category),
            (title_of(block), area_of(block)),
            room,
            theme
        ),
        hairline_divider(theme),
        fact(
            (Icon::Timer, CategoryColor::Slate),
            (&minutes, &result),
            room,
            theme
        ),
    ]
    .spacing(SPACE_2);
    if waiting {
        body = body.push(quiet(
            "Guardada no viveiro. O próximo bloco concluído a leva para o canteiro.",
            theme,
        ));
    } else if let Some(note) = block.note.as_deref().filter(|_| !props.is_small()) {
        body = body.push(quote(note, theme));
    }
    body.push(actions(props, block, waiting, theme)).into()
}

fn quote<'a>(note: &str, theme: EstudyTheme) -> View<'a> {
    let mut text: String = note.chars().take(NOTE_LETTERS).collect();
    if text.len() < note.len() {
        text = format!("{}…", text.trim_end());
    }
    container(shaped_text(
        format!("“{text}”"),
        theme.fs(FONT_SIZE_BASE),
        FONT_SERIF_ITALIC,
        theme.text_primary,
    ))
    .padding(INSET_CARD)
    .width(Length::Fill)
    .style(move |_| filled(theme.surface_soft, RADIUS_CONTROL))
    .into()
}

fn actions<'a>(
    props: &GardenProps<'a>,
    block: &GardenBlock,
    waiting: bool,
    theme: EstudyTheme,
) -> View<'a> {
    let label = if waiting { "Retomar" } else { "Focar de novo" };
    // Com um bloco correndo, começar outro o interromperia sem aviso.
    let again = (!props.running).then_some(GardenMessage::FocusAgain(block.id));
    let mut line = row![wide_action(Some(Icon::Play), label, again, theme)]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
    if block.task_id.is_some() || block.subject_id.is_some() || block.reading {
        line = line.push(action_button(
            "Abrir",
            None,
            ActionKind::Secondary,
            GardenMessage::Open(block.id),
            theme,
        ));
    }
    line.into()
}

fn fact<'a>(
    (icon, category): (Icon, CategoryColor),
    (name, detail): (&str, &str),
    room: f32,
    theme: EstudyTheme,
) -> View<'a> {
    let lines = column![
        one_line(
            name,
            room,
            theme.fs(FONT_SIZE_BASE),
            theme.text_primary,
            true
        ),
        one_line(
            detail,
            room,
            theme.fs(FONT_SIZE_SM),
            theme.text_muted,
            false
        ),
    ];
    row![icon_tile(icon, category, 30.0, theme), lines]
        .spacing(SPACE_3)
        .align_y(Alignment::Center)
        .into()
}

/// As plantas do dia da escolhida, com as mais novas embaixo.
pub(super) fn same_day<'a>(props: &GardenProps<'a>, theme: EstudyTheme) -> View<'a> {
    let today = props.today();
    let current = props.state.current();
    let day = current.map_or(today, GardenBlock::day);
    let name = if day == today {
        "Plantadas hoje"
    } else {
        "Desse dia"
    };
    let plants = props.state.planted_on(day);
    let count = plants.len();
    let mut list = Column::new().spacing(2.0);
    if plants.is_empty() {
        list = list.push(quiet("Nada plantado ainda.", theme));
    }
    let room = if props.is_small() { 3 } else { 5 };
    for block in plants.into_iter().skip(count.saturating_sub(room)) {
        let chosen = current.is_some_and(|b| b.id == block.id);
        list = list.push(day_row(block, chosen, props.side_room() - 98.0, theme));
    }
    let head = headed(
        (Icon::Calendar, CategoryColor::Slate, name),
        Some(count.to_string()),
        theme,
    );
    tile(column![head, list].spacing(SPACE_2), Length::Shrink, theme).into()
}

fn day_row<'a>(block: &GardenBlock, chosen: bool, room: f32, theme: EstudyTheme) -> View<'a> {
    // No escuro, planta verde sobre azulejo verde some.
    let ground = if theme.mode == ThemeMode::Dark {
        theme.panel
    } else {
        CategoryColor::Sage.chip(theme)
    };
    let look: (Species, _) = (block.species, block.stage());
    let line = row![
        container(sprite(look, true, 28.0, theme))
            .center_x(30.0)
            .style(move |_| filled(ground, RADIUS_CHIP)),
        one_line(
            title_of(block),
            room,
            theme.fs(FONT_SIZE_BASE),
            theme.text_primary,
            chosen
        ),
        shaped_text(
            block.started_at.format("%H:%M").to_string(),
            theme.fs(FONT_SIZE_SM),
            FONT_MONO,
            theme.text_muted
        ),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    button(line)
        .on_press(GardenMessage::Select(block.id))
        .padding([2.0, SPACE_1])
        .width(Length::Fill)
        .style(move |_, status| row_style(chosen, status, theme))
        .into()
}

/// Sem contorno: a linha só ganha fundo quando escolhida ou sob o mouse.
fn row_style(chosen: bool, status: button::Status, theme: EstudyTheme) -> button::Style {
    let mut style = choice_style(false, status, theme);
    if !chosen && matches!(status, button::Status::Active) {
        style.background = None;
    }
    style
}
