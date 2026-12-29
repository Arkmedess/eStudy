//! Tela de Hábitos: cabeçalho padrão e a composição de cada visão.

use chrono::NaiveDate;
use estudy_domain::{HabitActivity, parse_habit_entry};
use estudy_ui_kit::widgets::{card, icon_svg, segmented_switch, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM, FONT_SIZE_2XL,
    FONT_SIZE_BASE, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_PANEL, RADIUS_PILL,
    SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_5,
};
use iced::widget::{button, column, container, row, space};
use iced::{Alignment, Border, Element, Length, Size};

use super::history::{goals_height, view_calendar, view_day, view_goals, view_weekdays};
use super::ideas::{IDEAS, Idea, icon_for, missing};
use super::sheet::{least_height, sheet_height, view_sheet};
use super::state::{HabitsMessage, HabitsState, HabitsTab};
use super::week::{Fit, HEAD, heading, view_day_list};
use crate::shared::cards::filled;
use crate::shared::hover::{icon_tile, lift};
use crate::shared::page::{
    entry_field, main_action, page_frame, page_title, spare_scroll, thin_scroll,
};

pub(super) type View<'a> = Element<'a, HabitsMessage>;

const TABS: [(HabitsTab, &str); 2] = [
    (HabitsTab::Week, "Marcar"),
    (HabitsTab::History, "Histórico"),
];
/// A partir daqui a coluna lateral fica ao lado.
const TWO_COLUMNS_FROM: f32 = 780.0;
/// Barra da janela, título da tela e margens.
const ABOVE: f32 = 120.0;
/// Linha que diz o que o `Enter` vai criar.
const HINT: f32 = 32.0;
/// Altura mínima do calendário para ele dividir a janela em vez de rolar.
const CALENDAR_FROM: f32 = 480.0;

/// Espaço abaixo do cabeçalho e o dia de hoje.
#[derive(Debug, Clone, Copy)]
pub(super) struct Room {
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) today: NaiveDate,
}

impl Room {
    /// Largura da coluna lateral, quando ela cabe ao lado.
    fn side(self) -> Option<f32> {
        if self.width < TWO_COLUMNS_FROM {
            None
        } else if self.width < 1100.0 {
            Some(310.0)
        } else if self.width < 1350.0 {
            Some(344.0)
        } else {
            Some(400.0)
        }
    }
}

/// Renderiza a tela de Hábitos.
#[must_use]
pub fn view_habits(
    state: &HabitsState,
    today: NaiveDate,
    area: Size,
    theme: EstudyTheme,
) -> View<'_> {
    let typing = !state.new_title.trim().is_empty();
    let room = Room {
        width: area.width - SPACE_4 * 2.0,
        height: area.height - ABOVE - if typing { HINT } else { 0.0 },
        today,
    };
    let body = if state.habits.is_empty() {
        thin_scroll(empty_page(room, theme), theme)
    } else {
        match state.tab {
            HabitsTab::Week => week_tab(state, room, theme),
            HabitsTab::History => history_tab(state, room, theme),
        }
    };
    let mut header = column![page_header(state, area.width, theme)].spacing(SPACE_2);
    if typing {
        header = header.push(entry_hint(state, theme));
    }
    page_frame(header, body)
}

fn page_header(state: &HabitsState, content_width: f32, theme: EstudyTheme) -> View<'_> {
    page_title(Icon::Flame, CategoryColor::Coral, "Hábitos", theme)
        .push(segmented_switch(
            &TABS,
            state.tab,
            HabitsMessage::SetTab,
            theme,
        ))
        .push(space().width(Length::Fill))
        .push(entry_field(
            "Academia 3x",
            &state.new_title,
            content_width,
            HabitsMessage::NewTitleChanged,
            HabitsMessage::CreateHabit,
            theme,
        ))
        .push(main_action(
            Icon::Plus,
            "Criar",
            HabitsMessage::CreateHabit,
            theme,
        ))
        .into()
}

/// Meta por semana em palavras.
pub(super) fn goal_label(goal: u8) -> String {
    if goal >= 7 {
        "todo dia".to_string()
    } else {
        format!("{goal}× por semana")
    }
}

/// O que o `Enter` vai criar.
fn entry_hint(state: &HabitsState, theme: EstudyTheme) -> View<'_> {
    let preview = parse_habit_entry(&state.new_title).map_or_else(
        || "Escreva o nome do hábito".to_string(),
        |entry| {
            let detail = if entry.detail.is_empty() {
                String::new()
            } else {
                format!(", {}", entry.detail)
            };
            let goal = goal_label(entry.weekly_goal);
            format!("Enter cria “{}”{detail}, {goal}", entry.title)
        },
    );
    let said = shaped_text(preview, theme.fs(FONT_SIZE_SM), FONT_SANS, theme.text_muted);
    container(said).align_right(Length::Fill).into()
}

fn week_tab(state: &HabitsState, room: Room, theme: EstudyTheme) -> View<'_> {
    let side = room.side();
    let main = side.map_or(room.width, |side| room.width - side - SPACE_3);
    let fit = Fit::new(state, room.height, theme);
    let list = view_day_list(state, room.today, (main, fit), theme);
    let mut left = column![list].spacing(SPACE_3);
    if fit.with_goals {
        left = left.push(view_goals(state, room.today, theme));
    }
    if side.is_some() && fit.spare >= ideas_height(1, theme) {
        left = left.push(more_ideas(state, fit.spare, theme));
    }
    let Some(side) = side else {
        let sheet = view_sheet(state, room.today, (room.width, 0.0), theme);
        return thin_scroll(column![left, sheet].spacing(SPACE_3), theme);
    };
    let needed = sheet_height(side, theme);
    if !fit.fills || room.height < least_height(side, theme) {
        let sheet = view_sheet(state, room.today, (side, 0.0), theme);
        let pair = row![left.width(Length::Fill), sheet.width(Length::Fixed(side))];
        return thin_scroll(pair.spacing(SPACE_3), theme);
    }
    let sheet = view_sheet(state, room.today, (side, room.height - needed), theme);
    row![
        left.width(Length::Fill),
        sheet
            .width(Length::Fixed(side))
            .height(Length::Fixed(room.height)),
    ]
    .spacing(SPACE_3)
    .into()
}

fn history_tab(state: &HabitsState, room: Room, theme: EstudyTheme) -> View<'_> {
    let mut aside = column![
        view_day(state, room.today, theme),
        view_goals(state, room.today, theme)
    ]
    .spacing(SPACE_3);
    if let Some(weekdays) = view_weekdays(state, room.height, theme) {
        aside = aside.push(weekdays);
    }
    match room.side() {
        Some(side) if room.height >= CALENDAR_FROM => {
            let calendar = view_calendar(state, room.today, Some(room.height), theme);
            row![
                calendar.width(Length::Fill),
                container(spare_scroll(aside, theme)).width(Length::Fixed(side)),
            ]
            .spacing(SPACE_3)
            .into()
        }
        Some(side) => {
            let calendar = view_calendar(state, room.today, None, theme);
            let pair = row![
                calendar.width(Length::Fill),
                aside.width(Length::Fixed(side))
            ];
            thin_scroll(pair.spacing(SPACE_3), theme)
        }
        None => {
            let calendar = view_calendar(state, room.today, None, theme);
            thin_scroll(column![calendar, aside].spacing(SPACE_3), theme)
        }
    }
}

/// De onde o hábito é marcado sozinho, em uma frase.
pub(super) fn follows_note(habit: &estudy_domain::Habit) -> Option<&'static str> {
    if habit.follows(HabitActivity::Reading) {
        Some("Marca sozinho quando você salva páginas em Leitura.")
    } else if habit.follows(HabitActivity::Study("")) {
        Some("Marca sozinho quando você registra um estudo.")
    } else {
        None
    }
}

/// Sem hábitos, a tela oferece oito para começar com um clique.
fn empty_page<'a>(room: Room, theme: EstudyTheme) -> View<'a> {
    let columns = if room.width < 640.0 { 1 } else { 2 };
    #[allow(clippy::cast_precision_loss)]
    let lines = IDEAS.len().div_ceil(columns) as f32;
    let tile = ((room.height - 130.0) / lines - SPACE_3).clamp(theme.fs(84.0), 112.0);
    let mut grid = column![].spacing(SPACE_3);
    for (line, pair) in IDEAS.chunks(columns).enumerate() {
        let mut cells = row![].spacing(SPACE_3);
        for (column, idea) in pair.iter().enumerate() {
            cells = cells.push(idea_tile(line * columns + column, idea, tile, theme));
        }
        grid = grid.push(cells);
    }
    let question = shaped_text(
        "O que você quer repetir?",
        theme.fs(FONT_SIZE_2XL),
        FONT_SERIF_MEDIUM,
        theme.text_primary,
    );
    let about = shaped_text(
        "Escolha um para começar ou escreva o seu no campo do topo. Depois dá para mudar tudo.",
        theme.fs(FONT_SIZE_BASE),
        FONT_SANS,
        theme.text_muted,
    );
    let page = column![column![question, about].spacing(SPACE_1), grid].spacing(SPACE_5);
    card(page, theme).width(Length::Fill).into()
}

fn idea_tile<'a>(index: usize, idea: &Idea, height: f32, theme: EstudyTheme) -> View<'a> {
    let category = CategoryColor::from_index(idea.color_index);
    let mut text = column![
        shaped_text(
            idea.title,
            theme.fs(FONT_SIZE_MD),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
        shaped_text(
            format!("{}, {}", idea.detail, goal_label(idea.weekly_goal)),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            theme.text_muted,
        ),
    ]
    .spacing(2.0)
    .width(Length::Fill);
    let follows = match idea.title {
        "Ler" => Some("marca sozinho quando você salva páginas"),
        "Estudar" => Some("marca sozinho quando você registra um estudo"),
        _ => None,
    };
    if let Some(note) = follows {
        let ink = CategoryColor::Sage.solid(theme);
        text = text.push(
            row![
                icon_svg(Icon::Link2, 13.0, ink),
                shaped_text(note, theme.fs(FONT_SIZE_XS), FONT_SANS, ink),
            ]
            .spacing(SPACE_1)
            .align_y(Alignment::Center),
        );
    }
    let plus = container(icon_svg(Icon::Plus, 16.0, theme.text_primary))
        .center(Length::Fixed(30.0))
        .style(move |_| filled(theme.card, RADIUS_PILL));
    let face = row![
        icon_tile(icon_for(idea.title), category, 34.0, theme),
        text,
        plus
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center);
    let choice = button(container(face).center_y(Length::Fill))
        .on_press(HabitsMessage::AddIdea(index))
        .padding([0.0, SPACE_4])
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .style(move |_, _| button::Style {
            background: Some(theme.surface_soft.into()),
            border: Border {
                radius: RADIUS_PANEL.into(),
                ..Border::default()
            },
            ..button::Style::default()
        });
    container(lift(choice, RADIUS_PANEL, theme))
        .width(Length::FillPortion(1))
        .into()
}

/// Altura de uma sugestão quando sobra espaço na tela.
const IDEA: f32 = 76.0;

/// Altura do cartão de sugestões, com o espaço acima dele.
pub(super) fn ideas_height(lines: u8, theme: EstudyTheme) -> f32 {
    SPACE_5 * 2.0 + theme.fs(HEAD) + f32::from(lines) * (theme.fs(IDEA) + SPACE_3)
}

/// O que ainda dá para acompanhar, em duas colunas.
fn more_ideas<'a>(state: &HabitsState, spare: f32, theme: EstudyTheme) -> Option<View<'a>> {
    let lines = (1..=3).rev().find(|n| ideas_height(*n, theme) <= spare)?;
    let ideas: Vec<_> = missing(state).take(usize::from(lines) * 2).collect();
    if ideas.is_empty() {
        return None;
    }
    let head = heading(
        Icon::Plus,
        CategoryColor::Sage,
        "Para acrescentar",
        space().into(),
        theme,
    );
    let mut grid = column![].spacing(SPACE_3);
    for pair in ideas.chunks(2) {
        let mut line = row![].spacing(SPACE_3);
        for (index, idea) in pair {
            line = line.push(idea_tile(*index, idea, theme.fs(IDEA), theme));
        }
        grid = grid.push(line);
    }
    let body = column![head, grid].spacing(SPACE_3);
    Some(card(body, theme).width(Length::Fill).into())
}

/// Altura que a visão da semana pede para mostrar também a meta do mês.
pub(super) fn extra_for_goals(state: &HabitsState, theme: EstudyTheme) -> f32 {
    goals_height(state.habits.len(), theme) + SPACE_3
}
