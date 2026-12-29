//! Tela de Hábitos: cabeçalho padrão e a composição de cada visão.

use chrono::NaiveDate;
use estudy_domain::{Habit, parse_habit_entry};
use estudy_ui_kit::widgets::{card, icon_svg, segmented_switch, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM, FONT_SIZE_2XL,
    FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::{Space, button, column, container, row, space};
use iced::{Alignment, Border, Element, Length, Size};

use super::history::{view_constancy, view_month_tab, view_rhythm_tab};
use super::side::{view_links, view_mini_month, view_next};
use super::state::{HabitsMessage, HabitsState, HabitsTab};
use super::week::{Scale, view_today, view_week};
use crate::shared::page::{entry_field, main_action, page_frame, page_title, thin_scroll};

const TABS: [(HabitsTab, &str); 3] = [
    (HabitsTab::Week, "Semana"),
    (HabitsTab::Month, "Mês"),
    (HabitsTab::Rhythm, "Ritmo"),
];
/// A partir daqui a coluna lateral fica ao lado.
const TWO_COLUMNS_FROM: f32 = 840.0;
/// A partir daqui a coluna lateral ganha a largura cheia.
const ROOMY_FROM: f32 = 1150.0;

/// Renderiza a tela de Hábitos.
pub fn view_habits<'a, Message: Clone + 'a>(
    state: &'a HabitsState,
    today: NaiveDate,
    area: Size,
    theme: EstudyTheme,
    map_msg: impl Fn(HabitsMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let inner = area.width - SPACE_4 * 2.0 - SPACE_3;
    let body = if state.habits.is_empty() {
        empty_page(theme)
    } else {
        match state.tab {
            HabitsTab::Week => {
                week_tab(state, today, Size::new(inner, area.height), theme, &map_msg)
            }
            HabitsTab::Month => view_month_tab(state, today, inner, theme, &map_msg),
            HabitsTab::Rhythm => view_rhythm_tab(state, today, inner, theme),
        }
    };
    let mut header = column![page_header(state, area.width, theme, &map_msg)].spacing(SPACE_2);
    if !state.new_title.trim().is_empty() || state.editing.is_some() {
        header = header.push(entry_hint(state, theme, &map_msg));
    }
    page_frame(header, thin_scroll(body, theme))
}

fn page_header<'a, Message: Clone + 'a>(
    state: &'a HabitsState,
    content_width: f32,
    theme: EstudyTheme,
    map_msg: &(impl Fn(HabitsMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let on_tab = map_msg.clone();
    let typed = map_msg.clone();
    let (icon, label) = if state.editing.is_some() {
        (Icon::Check, "Salvar")
    } else {
        (Icon::Plus, "Criar")
    };
    page_title(Icon::Flame, CategoryColor::Coral, "Hábitos", theme)
        .push(segmented_switch(
            &TABS,
            state.tab,
            move |tab| on_tab(HabitsMessage::SetTab(tab)),
            theme,
        ))
        .push(space().width(Length::Fill))
        .push(entry_field(
            "+ “Academia 3x” ou “Ler — 10 páginas”",
            &state.new_title,
            content_width,
            move |v| typed(HabitsMessage::NewTitleChanged(v)),
            map_msg(HabitsMessage::CreateHabit),
            theme,
        ))
        .push(main_action(
            icon,
            label,
            map_msg(HabitsMessage::CreateHabit),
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

/// O que o `Enter` vai gravar; na correção, também a cor e a desistência.
fn entry_hint<'a, Message: Clone + 'a>(
    state: &'a HabitsState,
    theme: EstudyTheme,
    map_msg: &(impl Fn(HabitsMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let verb = if state.editing.is_some() {
        "salva"
    } else {
        "cria"
    };
    let preview = parse_habit_entry(&state.new_title).map_or_else(
        || "Escreva o nome do hábito".to_string(),
        |entry| {
            let detail = if entry.detail.is_empty() {
                String::new()
            } else {
                format!(" · {}", entry.detail)
            };
            format!(
                "Enter {verb}: {}{detail} · {}",
                entry.title,
                goal_label(entry.weekly_goal)
            )
        },
    );
    let mut line = row![
        space().width(Length::Fill),
        shaped_text(preview, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    let edited: Option<&Habit> = state.habits.iter().find(|h| Some(h.id) == state.editing);
    if let Some(habit) = edited {
        for (index, category) in CategoryColor::ALL.iter().enumerate() {
            let paint = category.solid(theme);
            let chosen = habit.color_index % CategoryColor::ALL.len() == index;
            line = line.push(
                button(Space::new())
                    .width(Length::Fixed(18.0))
                    .height(Length::Fixed(18.0))
                    .on_press(map_msg(HabitsMessage::NewColorSelected(index)))
                    .style(move |_, _| button::Style {
                        background: Some(paint.into()),
                        border: Border {
                            color: theme.text_primary,
                            width: if chosen { 2.0 } else { 0.0 },
                            radius: RADIUS_PILL.into(),
                        },
                        ..button::Style::default()
                    }),
            );
        }
        line = line.push(delete_button(
            map_msg(HabitsMessage::RemoveHabit(habit.id)),
            theme,
        ));
        line = line.push(
            button(shaped_text(
                "Cancelar",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ))
            .on_press(map_msg(HabitsMessage::EditHabit(None)))
            .padding([SPACE_2, SPACE_3])
            .style(move |_, status| theme.ghost_button_style(status)),
        );
    }
    card(line, theme)
        .padding([SPACE_2, SPACE_3])
        .width(Length::Fill)
        .into()
}

/// Excluir por extenso; o aviso que aparece depois tem `Desfazer`.
fn delete_button<'a, Message: Clone + 'a>(
    on_press: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    button(
        row![
            icon_svg(Icon::Trash2, 13.0, theme.danger),
            shaped_text(
                "Excluir hábito",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_SEMIBOLD,
                theme.danger,
            ),
        ]
        .spacing(SPACE_1)
        .align_y(Alignment::Center),
    )
    .on_press(on_press)
    .padding([SPACE_2, SPACE_3])
    .style(move |_, status| theme.ghost_button_style(status))
    .into()
}

/// Sem hábitos, a tela pergunta o primeiro.
fn empty_page<'a, Message: 'a>(theme: EstudyTheme) -> Element<'a, Message> {
    let question = column![
        shaped_text(
            "O que você quer repetir?",
            theme.fs(FONT_SIZE_2XL),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
        shaped_text(
            "Escreva no campo acima e aperte Enter. “Meditar” vale todo dia; “Academia 3x”, três vezes por semana; depois de um travessão vai o detalhe.",
            theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            theme.text_muted,
        ),
        shaped_text(
            "Um hábito com “Ler” ou “Leitura” no nome se marca quando você salva páginas; “Estudar”, quando registra um estudo.",
            theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            theme.text_muted,
        ),
    ]
    .spacing(SPACE_2)
    .align_x(Alignment::Center);
    card(container(question).center_x(Length::Fill), theme)
        .width(Length::Fill)
        .into()
}

fn week_tab<'a, Message: Clone + 'a>(
    state: &'a HabitsState,
    today: NaiveDate,
    area: Size,
    theme: EstudyTheme,
    map_msg: &(impl Fn(HabitsMessage) -> Message + Clone + 'a),
) -> Element<'a, Message> {
    let wide = area.width >= TWO_COLUMNS_FROM - SPACE_4 * 3.0;
    let side = if area.width >= ROOMY_FROM {
        310.0
    } else {
        258.0
    };
    let main = if wide {
        area.width - side - SPACE_3
    } else {
        area.width
    };
    let scale = Scale::for_height(area.height, state.habits.len());
    let left = column![
        view_today(state, today, (main, scale), theme, map_msg),
        view_week(state, today, (main, scale), theme, map_msg),
        view_constancy(&state.habits, today, scale.is_roomy(), theme),
    ]
    .spacing(SPACE_3);
    let next = view_next(state, today, theme, map_msg);
    let month = view_mini_month(state, today, theme, map_msg);
    if wide {
        let mut aside = column![next, month].spacing(SPACE_3);
        if let Some(links) = view_links(state, theme) {
            aside = aside.push(links);
        }
        row![left.width(Length::Fill), aside.width(Length::Fixed(side))]
            .spacing(SPACE_3)
            .into()
    } else {
        column![
            row![
                container(next).width(Length::FillPortion(1)),
                container(month).width(Length::FillPortion(1)),
            ]
            .spacing(SPACE_3),
            left,
        ]
        .spacing(SPACE_3)
        .into()
    }
}
