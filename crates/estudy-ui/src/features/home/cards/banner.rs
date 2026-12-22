//! Faixa superior: saudação, hábitos, captura rápida, clima e o painel "Personalizar".

use chrono::{Datelike, NaiveDate};
use estudy_ui_kit::widgets::{icon_svg, radio_check_circle, segmented_switch, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM,
    FONT_SIZE_2XL, FONT_SIZE_BASE, FONT_SIZE_SM, FONT_SIZE_TIMER, FONT_SIZE_XL, FONT_SIZE_XS, Icon,
    RADIUS_CARD, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3, SPACE_4, action_button,
};
use iced::widget::{Row, Space, column, container, row, stack, text_input, tooltip};
use iced::{Alignment, Border, Color, Element, Length};

use super::{HomeDeskEvent, text_link};
use crate::features::habits::HabitsMessage;
use crate::features::home::layout::{HomeBlock, LayoutMessage, Wallpaper};
use crate::features::home::state::{HomeDashboardData, HomeMessage, QuickCaptureKind};
use crate::features::home::view::HomeViewProps;
use crate::features::home::wallpaper::view_wallpaper;
use crate::shared::month_name_pt;

/// Altura da faixa superior.
pub(in crate::features::home) const BANNER: f32 = 192.0;
const HABITS: usize = 6;
/// Largura da folhinha da data.
const DATE_LEAF: f32 = 52.0;

pub(in crate::features::home) fn view_banner<'a>(
    data: &'a HomeDashboardData,
    props: &HomeViewProps<'a>,
    narrow: bool,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let greeting = view_greeting(data, props, theme);
    let capture = view_capture(data, theme);
    let tools = column![
        view_weather(props, theme),
        container(action_button(
            if props.prefs.editing {
                "Pronto"
            } else {
                "Personalizar"
            },
            None,
            ActionKind::Quiet,
            HomeDeskEvent::Layout(LayoutMessage::ToggleEditing),
            theme,
        ))
        .style(move |_| pill(theme)),
    ]
    .spacing(SPACE_1)
    .align_x(Alignment::End);

    if narrow {
        return column![
            row![container(greeting).width(Length::Fill), tools].spacing(SPACE_3),
            capture
        ]
        .spacing(SPACE_3)
        .into();
    }
    let content = row![greeting, container(capture).center_x(Length::Fill), tools,]
        .spacing(SPACE_4)
        .align_y(Alignment::Center);

    stack![
        view_wallpaper(props.prefs.wallpaper, BANNER, theme),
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
        format!("{done} de {total} hábitos"),
        theme.fs(FONT_SIZE_XS),
        FONT_SANS,
        theme.text_muted,
    ));

    let weekday = column![
        shaped_text(
            weekday_pt(today.weekday()),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
        habits,
    ]
    .spacing(SPACE_1);

    column![
        shaped_text(
            format!("{}, {}", props.greeting, data.profile.display_name),
            theme.fs(FONT_SIZE_TIMER),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
        row![
            date_leaf(today, theme),
            container(weekday)
                .padding([0.0, SPACE_3])
                .center_y(Length::Fixed(DATE_LEAF))
                .style(move |_| glass(theme)),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    ]
    .spacing(SPACE_2)
    .into()
}

/// Folhinha de calendário: mês sobre o número do dia.
fn date_leaf<'a>(today: NaiveDate, theme: EstudyTheme) -> Element<'a, HomeDeskEvent> {
    let month: String = month_name_pt(today.month()).chars().take(3).collect();
    let body = column![
        shaped_text(
            month.to_lowercase(),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_SEMIBOLD,
            CategoryColor::Terracotta.solid(theme),
        ),
        shaped_text(
            today.day().to_string(),
            theme.fs(FONT_SIZE_XL),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
    ]
    .align_x(Alignment::Center);
    container(body)
        .center_x(Length::Fixed(DATE_LEAF))
        .center_y(Length::Fixed(DATE_LEAF))
        .style(move |_| glass(theme))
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
            style.border.radius = RADIUS_CARD.into();
            style
        });

    let mut line = column![input].spacing(SPACE_2).max_width(440.0);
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

/// Cápsula dos hábitos, legível sobre as colinas.
fn pill(theme: EstudyTheme) -> container::Style {
    let mut style = glass(theme);
    style.border.radius = RADIUS_PILL.into();
    style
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
            radius: RADIUS_CARD.into(),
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
        _ if props.prefs.city.is_empty() => {
            return text_link(
                "Ativar clima",
                HomeDeskEvent::Layout(LayoutMessage::ToggleEditing),
                theme,
            );
        }
        None => message("Buscando o clima…".to_string()).into(),
        Some(Err(err)) => message(err.clone()).into(),
        Some(Ok(snapshot)) => {
            let mut line = row![
                icon_svg(weather_icon(snapshot.code), 40.0, theme.sun_color()),
                column![
                    shaped_text(
                        format!("{}°", snapshot.temp_c),
                        theme.fs(FONT_SIZE_2XL),
                        FONT_SERIF_MEDIUM,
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

/// Opções visíveis no modo "Personalizar".
pub(in crate::features::home) fn view_customize<'a>(
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let label = |content: &'static str| {
        shaped_text(content, theme.fs(FONT_SIZE_SM), FONT_SANS, theme.text_muted)
    };
    let choice = |content: String, selected: bool, message: LayoutMessage| {
        let kind = if selected {
            ActionKind::Secondary
        } else {
            ActionKind::Quiet
        };
        action_button(content, None, kind, HomeDeskEvent::Layout(message), theme)
    };

    let mut walls = row![label("Fundo do topo")]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
    for wallpaper in Wallpaper::ALL {
        walls = walls.push(choice(
            wallpaper.label().to_string(),
            props.prefs.wallpaper == wallpaper,
            LayoutMessage::SetWallpaper(wallpaper),
        ));
    }
    let mut blocks = row![label("Blocos")]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
    for block in HomeBlock::ALL {
        let shown = props.prefs.shows(block);
        let mark = if shown { "✓" } else { "+" };
        blocks = blocks.push(choice(
            format!("{mark} {}", block.label()),
            shown,
            LayoutMessage::ToggleBlock(block),
        ));
    }
    let city = row![
        label("Cidade do clima"),
        text_input("Ex.: Recife (vazio desliga)", &props.prefs.city_draft)
            .on_input(|v| HomeDeskEvent::Layout(LayoutMessage::CityChanged(v)))
            .on_submit(HomeDeskEvent::Layout(LayoutMessage::SubmitCity))
            .padding([SPACE_2, SPACE_3])
            .size(theme.fs(FONT_SIZE_SM))
            .width(Length::Fixed(260.0))
            .style(move |_, status| theme.soft_input_style(status)),
        choice("Salvar".to_string(), false, LayoutMessage::SubmitCity),
        label("Buscar o clima usa a internet."),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    container(column![walls.wrap(), blocks.wrap(), city.wrap()].spacing(SPACE_2))
        .padding(SPACE_3)
        .width(Length::Fill)
        .style(move |_| theme.card_style())
        .into()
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
