//! Popup rápido contextual de Hábitos de Hoje.

use chrono::NaiveDate;
use estudy_ui_kit::widgets::{
    hairline_divider, icon_svg, modal_surface, radio_check_circle, section_header, shaped_text,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_MD,
    FONT_SIZE_SM, Icon, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{button, column, container, row, text_input};
use iced::{Alignment, Element, Length};

use super::state::{HabitsMessage, HabitsState};

/// Eventos emitidos pelo popup rápido de Hábitos.
#[derive(Debug, Clone)]
pub enum HabitsPopupEvent {
    /// Ação de negócio tratada por [`HabitsState`].
    Habit(HabitsMessage),
    /// Solicitação de fechamento do popup.
    Close,
}

/// Renderiza o checklist rápido de Hábitos de Hoje sobre o palco principal.
#[must_use]
pub fn view_habits_popup(
    state: &HabitsState,
    today: NaiveDate,
    theme: EstudyTheme,
) -> Element<'_, HabitsPopupEvent> {
    let close_btn = button(icon_svg(Icon::X, 16.0, theme.text_muted))
        .on_press(HabitsPopupEvent::Close)
        .padding(SPACE_1)
        .style(move |_, status| theme.subtle_button_style(status));
    let (done, total) = state.today_progress(today);

    let mut list = column![].spacing(SPACE_2);
    if state.habits.is_empty() {
        list = list.push(shaped_text(
            "Nenhum hábito ainda. Escreva o primeiro abaixo.",
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_MEDIUM,
            theme.text_muted,
        ));
    }
    for habit in &state.habits {
        let cat = CategoryColor::from_index(habit.color_index);
        let checked = habit.is_done_on(today);
        list = list.push(
            row![
                radio_check_circle(
                    checked,
                    cat.solid(theme),
                    20.0,
                    HabitsPopupEvent::Habit(HabitsMessage::ToggleHabitDate {
                        habit_id: habit.id,
                        date: today,
                    }),
                    theme,
                ),
                button(shaped_text(
                    habit.title.as_str(),
                    theme.fs(FONT_SIZE_MD),
                    FONT_SANS_MEDIUM,
                    theme.text_primary,
                ))
                .on_press(HabitsPopupEvent::Habit(HabitsMessage::ToggleHabitDate {
                    habit_id: habit.id,
                    date: today,
                }))
                .width(Length::Fill)
                .padding([SPACE_2, SPACE_2])
                .style(move |_, status| theme.subtle_button_style(status)),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }

    let quick_add = row![
        text_input("Novo hábito, como “Academia 3x”", &state.new_title)
            .on_input(|val| HabitsPopupEvent::Habit(HabitsMessage::NewTitleChanged(val)))
            .on_submit(HabitsPopupEvent::Habit(HabitsMessage::CreateHabit))
            .padding([SPACE_2, SPACE_3])
            .size(theme.fs(FONT_SIZE_BASE))
            .width(Length::Fill)
            .style(move |_, status| theme.soft_input_style(status)),
        button(shaped_text(
            "Adicionar",
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.on_accent,
        ))
        .on_press(HabitsPopupEvent::Habit(HabitsMessage::CreateHabit))
        .padding([SPACE_2, SPACE_3])
        .style(move |_, status| theme.primary_button_style(status)),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    modal_surface(
        column![
            row![
                section_header(
                    Icon::Flame,
                    format!("Hábitos de Hoje ({done}/{total})"),
                    theme,
                ),
                container(close_btn)
                    .align_x(Alignment::End)
                    .width(Length::Fill),
            ]
            .align_y(Alignment::Center),
            hairline_divider(theme),
            list,
            hairline_divider(theme),
            quick_add,
        ]
        .spacing(SPACE_3),
        440.0,
        HabitsPopupEvent::Close,
        theme,
    )
}
