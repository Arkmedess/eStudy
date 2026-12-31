//! Formulário de compromisso, aberto a partir de `Tarefas · Mês`.

use chrono::Datelike;
use estudy_domain::RecurrenceRule;
use estudy_ui_kit::widgets::{hairline_divider, icon_svg, modal_surface, pill_chip, shaped_text};
use estudy_ui_kit::{
    EstudyTheme, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_LG, FONT_SIZE_MD,
    FONT_SIZE_XS, Icon, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{button, column, container, row, text_input};
use iced::{Alignment, Element, Length};

use super::state::{AGENDA_CATEGORIES, CalendarMessage, CalendarState};

/// Modal de criação ou edição de compromisso da Agenda com fechamento ao clicar fora.
pub fn view_create_event_modal<'a, Message: Clone + 'a>(
    state: &'a CalendarState,
    theme: EstudyTheme,
    map_msg: impl Fn(CalendarMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let is_editing = state.create_draft.editing_event_id.is_some();
    let modal_title = if is_editing {
        "Editar compromisso"
    } else {
        "Novo compromisso"
    };

    let close_btn = button(icon_svg(Icon::X, 16.0, theme.text_muted))
        .on_press(map_msg(CalendarMessage::ToggleCreateForm))
        .padding(SPACE_1)
        .style(move |_, status| theme.subtle_button_style(status));

    let title_input = text_input("Nome do compromisso...", &state.create_draft.title)
        .on_input({
            let map_msg = map_msg.clone();
            move |val| map_msg(CalendarMessage::NewTitleChanged(val))
        })
        .on_submit(map_msg(CalendarMessage::CreateEvent))
        .padding([SPACE_2, SPACE_3])
        .size(theme.fs(FONT_SIZE_MD))
        .style(move |_, status| theme.soft_input_style(status));

    let all_day_btn = pill_chip(
        "Dia todo",
        None,
        Some(Icon::Clock),
        state.create_draft.all_day,
        map_msg(CalendarMessage::ToggleNewAllDay),
        theme,
    );

    let time_row: Element<'a, Message> = if state.create_draft.all_day {
        row![all_day_btn].into()
    } else {
        let start_input = text_input("Início HH:MM", &state.create_draft.start_hhmm)
            .on_input({
                let map_msg = map_msg.clone();
                move |val| map_msg(CalendarMessage::NewStartChanged(val))
            })
            .padding(SPACE_2)
            .size(theme.fs(FONT_SIZE_BASE))
            .style(move |_, status| theme.soft_input_style(status));

        let end_input = text_input("Fim HH:MM", &state.create_draft.end_hhmm)
            .on_input({
                let map_msg = map_msg.clone();
                move |val| map_msg(CalendarMessage::NewEndChanged(val))
            })
            .padding(SPACE_2)
            .size(theme.fs(FONT_SIZE_BASE))
            .style(move |_, status| theme.soft_input_style(status));

        row![start_input, end_input, all_day_btn]
            .spacing(SPACE_2)
            .align_y(Alignment::Center)
            .into()
    };

    let mut cat_row = row![].spacing(SPACE_1);
    for (idx, (name, _, cat)) in AGENDA_CATEGORIES.iter().enumerate() {
        cat_row = cat_row.push(pill_chip(
            *name,
            Some(cat.solid(theme)),
            None,
            state.create_draft.category_idx == idx,
            map_msg(CalendarMessage::SetNewCategory(idx)),
            theme,
        ));
    }

    let rec_row = view_recurrence_selector(state.create_draft.recurrence, theme, &map_msg);
    let footer_actions = view_event_modal_actions(theme, &map_msg);

    let body = column![
        row![
            shaped_text(
                format!(
                    "{modal_title} · {:02}/{:02}/{}",
                    state.cursor_date.day(),
                    state.cursor_date.month(),
                    state.cursor_date.year()
                ),
                theme.heading_size(FONT_SIZE_LG),
                theme.heading_font(),
                theme.text_primary,
            ),
            container(close_btn)
                .align_x(Alignment::End)
                .width(Length::Fill),
        ]
        .align_y(Alignment::Center),
        hairline_divider(theme),
        title_input,
        time_row,
        cat_row.wrap().vertical_spacing(SPACE_1),
        rec_row,
        footer_actions,
    ]
    .spacing(SPACE_3);

    modal_surface(
        body,
        480.0,
        map_msg(CalendarMessage::ToggleCreateForm),
        theme,
    )
}

fn view_recurrence_selector<'a, Message: Clone + 'a>(
    active_rule: Option<RecurrenceRule>,
    theme: EstudyTheme,
    map_msg: &impl Fn(CalendarMessage) -> Message,
) -> Element<'a, Message> {
    let rec_options = [
        (None, "Único"),
        (Some(RecurrenceRule::Daily), "Diário"),
        (Some(RecurrenceRule::Weekly), "Semanal"),
        (Some(RecurrenceRule::Monthly), "Mensal"),
    ];
    let mut rec_row = row![].spacing(6.0);
    for (opt, label) in rec_options {
        let active = active_rule == opt;
        rec_row = rec_row.push(
            button(shaped_text(
                label,
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_MEDIUM,
                if active {
                    theme.on_accent
                } else {
                    theme.text_primary
                },
            ))
            .on_press(map_msg(CalendarMessage::SetNewRecurrence(opt)))
            .padding([5.0, 11.0])
            .style(move |_, status| {
                if active {
                    theme.primary_button_style(status)
                } else {
                    theme.ghost_button_style(status)
                }
            }),
        );
    }
    rec_row.into()
}

fn view_event_modal_actions<'a, Message: Clone + 'a>(
    theme: EstudyTheme,
    map_msg: &impl Fn(CalendarMessage) -> Message,
) -> Element<'a, Message> {
    container(
        row![
            button(shaped_text(
                "Cancelar",
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_MEDIUM,
                theme.text_primary,
            ))
            .on_press(map_msg(CalendarMessage::ToggleCreateForm))
            .padding([8.0, 14.0])
            .style(move |_, status| theme.ghost_button_style(status)),
            button(shaped_text(
                "Salvar compromisso",
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_SEMIBOLD,
                theme.on_accent,
            ))
            .on_press(map_msg(CalendarMessage::CreateEvent))
            .padding([8.0, 18.0])
            .style(move |_, status| theme.primary_button_style(status)),
        ]
        .spacing(SPACE_2),
    )
    .align_x(Alignment::End)
    .width(Length::Fill)
    .into()
}
