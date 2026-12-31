//! Aba `Seu dia`: quem é a pessoa, o foco, as metas e a semana que resulta disso.

use estudy_domain::{DAY_WINDOW_END, DAY_WINDOW_START, DspTrack, PomodoroPreset};
use estudy_ui_kit::widgets::{segmented_switch, shaped_text, soft_pill_chip};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE,
    FONT_SIZE_SM, FONT_SIZE_XS, INSET_CHIP, Icon, RADIUS_CHIP, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{column, container, row, slider, space, text_input};
use iced::{Alignment, Element, Length};

use super::parts::{block, muted, pill, rows, setting, stepper};
use super::state::SettingsMessage;
use super::view::{PlanDay, SettingsViewProps};
use crate::shared::cards::filled;
use crate::shared::day_view::DayView;

const PRESETS: [(PomodoroPreset, &str); 3] = [
    (PomodoroPreset::Classic25_5, "25 / 5"),
    (PomodoroPreset::Deep50_10, "50 / 10"),
    (PomodoroPreset::Sprint15_3, "15 / 3"),
];
/// Onde a régua do `Seu dia` começa na Início.
const DAY_VIEWS: [(DayView, &str); 3] = [
    (DayView::Now, "Agora"),
    (DayView::NextEvent, "Próximo"),
    (DayView::Start, "Começo"),
];
const DAY_NAME: f32 = 78.0;
const FREE: f32 = 82.0;
/// Cartões de cima, título e régua de horas da semana.
const ABOVE_WEEK: f32 = 378.0;

pub(super) fn view<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let top: Element<'a, SettingsMessage> = if props.wide() {
        row![
            you_card(props, theme),
            focus_card(props, theme),
            goals_card(props, theme),
        ]
        .spacing(SPACE_3)
        .into()
    } else {
        column![
            you_card(props, theme),
            focus_card(props, theme),
            goals_card(props, theme),
        ]
        .spacing(SPACE_3)
        .into()
    };
    column![top, week_card(props, theme)]
        .spacing(SPACE_3)
        .into()
}

fn field<'a>(
    placeholder: &str,
    value: &str,
    message: fn(String) -> SettingsMessage,
    theme: EstudyTheme,
) -> text_input::TextInput<'a, SettingsMessage> {
    text_input(placeholder, value)
        .on_input(message)
        .padding([SPACE_2, SPACE_3])
        .size(theme.fs(FONT_SIZE_BASE))
        .width(Length::Fixed(160.0))
        .style(move |_, status| theme.soft_input_style(status))
}

type Block<'a> = container::Container<'a, SettingsMessage>;

fn you_card<'a>(props: &SettingsViewProps<'a>, theme: EstudyTheme) -> Block<'a> {
    let list = rows(
        vec![
            setting(
                "Nome",
                Some("Aparece na saudação".to_string()),
                field("Seu nome", props.name, SettingsMessage::NameChanged, theme),
                theme,
            ),
            setting(
                "Cidade",
                Some("Enter busca o clima".to_string()),
                field("Sem clima", props.city, SettingsMessage::CityChanged, theme)
                    .on_submit(SettingsMessage::SubmitCity),
                theme,
            ),
            setting(
                "Abrir o dia em",
                None,
                segmented_switch(
                    &DAY_VIEWS,
                    props.state.day_view,
                    SettingsMessage::SetDayView,
                    theme,
                ),
                theme,
            ),
        ],
        theme,
    );
    block(
        (Icon::Smile, CategoryColor::Ochre, "Você"),
        None,
        list,
        theme,
    )
}

fn focus_card<'a>(props: &SettingsViewProps<'a>, theme: EstudyTheme) -> Block<'a> {
    let mut sounds = row![].spacing(SPACE_1);
    for track in DspTrack::ALL {
        sounds = sounds.push(soft_pill_chip(
            track.label(),
            track == props.track,
            theme.fs(FONT_SIZE_SM),
            [SPACE_1, INSET_CHIP[1]],
            SettingsMessage::SetTrack(track),
            theme,
        ));
    }
    let volume = row![
        slider(0..=100, props.volume, SettingsMessage::SetVolume)
            .width(Length::Fixed(120.0))
            .style(move |_, status| theme.slider_style(status)),
        container(shaped_text(
            format!("{}%", props.volume),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ))
        .align_right(Length::Fixed(44.0)),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    block(
        (Icon::Timer, CategoryColor::Coral, "Foco"),
        Some(segmented_switch(
            &PRESETS,
            props.state.focus_preset,
            SettingsMessage::SetFocusPreset,
            theme,
        )),
        rows(
            vec![
                sounds.wrap().vertical_spacing(SPACE_1).into(),
                setting("Volume", None, volume, theme),
            ],
            theme,
        ),
        theme,
    )
}

fn goals_card<'a>(props: &SettingsViewProps<'a>, theme: EstudyTheme) -> Block<'a> {
    let list = rows(
        vec![
            setting(
                "Blocos de foco por dia",
                None,
                stepper(props.cycles.to_string(), SettingsMessage::StepCycles, theme),
                theme,
            ),
            setting(
                "Estudo por semana",
                None,
                stepper(
                    format!("{}h", props.study_hours),
                    SettingsMessage::StepStudyHours,
                    theme,
                ),
                theme,
            ),
            setting(
                "Livros no ano",
                None,
                stepper(props.books.to_string(), SettingsMessage::StepBooks, theme),
                theme,
            ),
        ],
        theme,
    );
    block(
        (Icon::Target, CategoryColor::Sage, "Metas"),
        None,
        list,
        theme,
    )
}

/// `1h40`, `45 min`.
pub(super) fn duration(minutes: u16) -> String {
    match (minutes / 60, minutes % 60) {
        (0, rest) => format!("{rest} min"),
        (hours, 0) => format!("{hours}h"),
        (hours, rest) => format!("{hours}h{rest:02}"),
    }
}

fn week_card<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let height = ((props.body_height() - ABOVE_WEEK) / 7.0 - SPACE_1).clamp(24.0, 80.0);
    let preset = props.state.focus_preset;
    let cycles = u16::try_from(props.cycles).unwrap_or(1);
    let focus = u16::try_from(preset.focus_minutes())
        .unwrap_or(0)
        .saturating_mul(cycles);
    let mut lanes = column![shaped_text(
        format!(
            "A meta pede {} de foco por dia, no primeiro horário em que cabe com as pausas.",
            duration(focus)
        ),
        theme.fs(FONT_SIZE_XS),
        estudy_ui_kit::FONT_SANS,
        theme.text_muted,
    )]
    .spacing(SPACE_1);
    for day in &props.week {
        lanes = lanes.push(lane(day, height, theme));
    }
    lanes = lanes.push(hours_ruler(theme));
    block(
        (Icon::Calendar, CategoryColor::Slate, "Sua semana"),
        Some(pill(
            "Editar rotina",
            false,
            SettingsMessage::EditRoutine,
            theme,
        )),
        lanes,
        theme,
    )
    .into()
}

fn lane<'a>(day: &PlanDay, height: f32, theme: EstudyTheme) -> Element<'a, SettingsMessage> {
    let mut track = row![].height(Length::Fill);
    let mut cursor = DAY_WINDOW_START;
    for item in &day.blocks {
        if item.start > cursor {
            track = track.push(space().width(Length::FillPortion(item.start - cursor)));
        }
        let category = item.category;
        let wide = item.end - item.start >= 60;
        track = track.push(
            container(
                shaped_text(
                    if wide {
                        item.label.clone()
                    } else {
                        String::new()
                    },
                    theme.fs(FONT_SIZE_XS),
                    FONT_SANS_MEDIUM,
                    category.solid(theme),
                )
                .wrapping(iced::widget::text::Wrapping::None),
            )
            .width(Length::FillPortion(item.end - item.start))
            .center_y(Length::Fill)
            .padding([0.0, SPACE_2])
            .clip(true)
            .style(move |_| filled(category.chip(theme), RADIUS_CHIP)),
        );
        cursor = item.end;
    }
    if cursor < DAY_WINDOW_END {
        track = track.push(space().width(Length::FillPortion(DAY_WINDOW_END - cursor)));
    }
    row![
        shaped_text(
            day.name,
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_MEDIUM,
            theme.text_primary,
        )
        .width(Length::Fixed(DAY_NAME)),
        container(track)
            .width(Length::Fill)
            .height(Length::Fixed(height))
            .clip(true)
            .style(move |_| filled(theme.surface_soft, RADIUS_CHIP)),
        container(muted(format!("{} livres", duration(day.free)), theme))
            .align_right(Length::Fixed(FREE)),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center)
    .into()
}

fn hours_ruler<'a>(theme: EstudyTheme) -> Element<'a, SettingsMessage> {
    let mut marks = row![];
    for hour in (DAY_WINDOW_START / 60..DAY_WINDOW_END / 60).step_by(2) {
        marks = marks.push(
            shaped_text(
                format!("{hour}h"),
                theme.fs(FONT_SIZE_XS),
                FONT_MONO,
                theme.text_muted,
            )
            .width(Length::FillPortion(1)),
        );
    }
    row![
        space().width(Length::Fixed(DAY_NAME)),
        container(marks).width(Length::Fill),
        space().width(Length::Fixed(FREE)),
    ]
    .spacing(SPACE_3)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_read_like_speech() {
        assert_eq!(duration(45), "45 min");
        assert_eq!(duration(120), "2h");
        assert_eq!(duration(100), "1h40");
        assert_eq!(duration(65), "1h05");
    }
}
