//! Faixa superior: saudação, hábitos, captura rápida e clima.

use chrono::Datelike;
use estudy_ui_kit::widgets::{icon_svg, radio_check_circle, segmented_switch, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_2XL, FONT_SIZE_BASE,
    FONT_SIZE_SM, FONT_SIZE_TIMER, FONT_SIZE_XS, Icon, SPACE_1, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::{Row, Space, column, container, row, stack, text_input, tooltip};
use iced::{Alignment, Border, Color, Element, Length};

use super::HomeDeskEvent;
use crate::features::habits::HabitsMessage;
use crate::features::home::state::{HomeDashboardData, HomeMessage, QuickCaptureKind};
use crate::features::home::view::{HomeViewProps, home_width};
use crate::features::home::wallpaper::view_wallpaper;
use crate::shared::month_name_pt;

/// Altura da faixa superior.
pub(in crate::features::home) const BANNER: f32 = 192.0;
const HABITS: usize = 6;
/// Largura da caixa de captura.
const CAPTURE: f32 = 420.0;

pub(in crate::features::home) fn view_banner<'a>(
    data: &'a HomeDashboardData,
    props: &HomeViewProps<'a>,
    narrow: bool,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    // Sem a faixa, os blocos ficam sobre o fundo do app.
    let over = if narrow {
        theme
    } else {
        theme.over_scene(props.prefs.wallpaper.scene(theme.preset))
    };
    let greeting = view_greeting(data, props, over);
    let capture = view_capture(data, over);
    let tools = view_weather(props, over);

    if narrow {
        return column![
            row![container(greeting).width(Length::Fill), tools].spacing(SPACE_3),
            capture
        ]
        .spacing(SPACE_3)
        .into();
    }
    // Laterais de mesma largura deixam a captura no centro da faixa, não do espaço que sobra.
    let content = row![
        container(greeting).width(Length::Fill),
        container(capture).width(Length::Fixed(CAPTURE)),
        container(tools).width(Length::Fill).align_x(Alignment::End),
    ]
    .spacing(SPACE_4)
    .align_y(Alignment::Center);

    stack![
        view_wallpaper(
            props.prefs.wallpaper,
            props.breeze,
            (home_width(props.content_width), BANNER),
            theme
        ),
        container(content)
            .padding([0.0, SPACE_4])
            .width(Length::Fill)
            .center_y(Length::Fixed(BANNER)),
    ]
    .into()
}

fn view_greeting<'a>(
    data: &'a HomeDashboardData,
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let today = props.now_utc.date_naive();
    let mut habits = Row::new().spacing(SPACE_2).align_y(Alignment::Center);
    for habit in props.habits.home_pills(today, HABITS) {
        let tint = CategoryColor::from_index(habit.color_index).solid(theme);
        let toggle = radio_check_circle(
            habit.checked,
            tint,
            20.0,
            HomeDeskEvent::Habits(HabitsMessage::ToggleHabitDate {
                habit_id: habit.id,
                date: today,
            }),
            theme,
        );
        let name = container(shaped_text(
            habit.title,
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_primary,
        ))
        .padding([SPACE_1, SPACE_2])
        .style(move |_| glass(theme));
        habits = habits.push(tooltip(toggle, name, tooltip::Position::Bottom));
    }
    let (done, total) = props.habits.today_progress(today);
    habits = habits.push(shaped_text(
        if total == 0 {
            "Nenhum hábito ainda".to_string()
        } else {
            format!("{done} de {total} hábitos")
        },
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        theme.text_muted,
    ));

    let heading = format!(
        "{} de {} de {}, {}",
        today.day(),
        month_name_pt(today.month()),
        today.year(),
        weekday_pt(today.weekday()),
    );
    let agenda = column![
        shaped_text(
            heading,
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
        habits,
    ]
    .spacing(SPACE_2);

    column![
        shaped_text(
            format!("{}, {}", props.greeting, data.profile.display_name),
            theme.title_size(FONT_SIZE_TIMER),
            theme.title_font(),
            theme.text_primary,
        ),
        container(agenda)
            .padding([SPACE_2, SPACE_3])
            .style(move |_| glass(theme)),
    ]
    .spacing(SPACE_2)
    .into()
}

/// Uma linha de captura; o tipo só aparece depois que há algo digitado.
fn view_capture(data: &HomeDashboardData, theme: EstudyTheme) -> Element<'_, HomeDeskEvent> {
    let input = text_input("+  Anotar tarefa, nota ou compromisso", &data.capture_input)
        .on_input(|val| HomeDeskEvent::Home(HomeMessage::CaptureInputChanged(val)))
        .on_submit(HomeDeskEvent::Home(HomeMessage::SubmitQuickCapture))
        .padding([SPACE_3, SPACE_4])
        .size(theme.fs(FONT_SIZE_BASE))
        .width(Length::Fill)
        .style(move |_, status| {
            let mut style = theme.soft_input_style(status);
            style.background = glass(theme).background.unwrap_or(style.background);
            style.border.color = Color::TRANSPARENT;
            style.border.radius = theme.card_radius().into();
            style
        });

    let mut line = column![input].spacing(SPACE_2).max_width(CAPTURE);
    if !data.capture_input.is_empty() {
        line = line.push(segmented_switch(
            &QuickCaptureKind::ALL,
            data.capture_kind,
            |kind| HomeDeskEvent::Home(HomeMessage::SetCaptureKind(kind)),
            theme,
        ));
    }
    line.into()
}

/// Cartão translúcido sobre o papel de parede.
fn glass(theme: EstudyTheme) -> container::Style {
    container::Style {
        background: Some(
            Color {
                a: 0.88,
                ..theme.card
            }
            .into(),
        ),
        border: Border {
            radius: theme.card_radius().into(),
            ..Border::default()
        },
        shadow: theme.card_style().shadow,
        ..container::Style::default()
    }
}

fn view_weather<'a>(props: &HomeViewProps<'a>, theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    let message =
        |content: String| shaped_text(content, theme.fs(FONT_SIZE_SM), FONT_SANS, theme.text_muted);
    let body: Element<'a, HomeDeskEvent> = match props.weather {
        // Sem cidade não há clima; ela se informa em Ajustes › Seu dia.
        _ if props.prefs.city.is_empty() => return Space::new().into(),
        None => message("Buscando o clima…".to_string()).into(),
        Some(Err(err)) => message(err.clone()).into(),
        Some(Ok(snapshot)) => {
            let mut line = row![
                icon_svg(weather_icon(snapshot.code), 40.0, theme.sun_color()),
                column![
                    shaped_text(
                        format!("{}°", snapshot.temp_c),
                        theme.title_size(FONT_SIZE_2XL),
                        theme.title_font(),
                        theme.text_primary,
                    ),
                    message(format!("{} · {}", snapshot.label(), props.prefs.city)),
                ],
                container(Space::new().width(1.0).height(34.0)).style(move |_| divider(theme)),
            ]
            .spacing(SPACE_3)
            .align_y(Alignment::Center);
            for (hour, temp) in &snapshot.hours {
                line = line.push(
                    column![
                        message(format!("{hour}h")),
                        shaped_text(
                            format!("{temp}°"),
                            theme.fs(FONT_SIZE_SM),
                            FONT_SANS_SEMIBOLD,
                            theme.text_primary,
                        ),
                    ]
                    .align_x(Alignment::Center),
                );
            }
            line.into()
        }
    };
    container(body)
        .padding([SPACE_2, SPACE_3])
        .style(move |_| glass(theme))
        .into()
}

const fn weather_icon(code: u8) -> Icon {
    match code {
        71..=77 | 85 | 86 => Icon::Snowflake,
        45..=67 | 80..=82 | 95..=99 => Icon::CloudRain,
        _ => Icon::Sun,
    }
}

fn divider(theme: EstudyTheme) -> container::Style {
    container::Style {
        background: Some(theme.border_subtle.into()),
        ..container::Style::default()
    }
}

const fn weekday_pt(weekday: chrono::Weekday) -> &'static str {
    match weekday {
        chrono::Weekday::Mon => "Segunda-feira",
        chrono::Weekday::Tue => "Terça-feira",
        chrono::Weekday::Wed => "Quarta-feira",
        chrono::Weekday::Thu => "Quinta-feira",
        chrono::Weekday::Fri => "Sexta-feira",
        chrono::Weekday::Sat => "Sábado",
        chrono::Weekday::Sun => "Domingo",
    }
}
