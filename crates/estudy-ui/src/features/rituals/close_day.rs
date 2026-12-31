//! Janela `Fechar o dia`: o que rendeu, para onde vai o que sobrou e como fica amanhã.

use chrono::{Datelike, Days, NaiveDate, Weekday};
use estudy_domain::EntityId;
use estudy_ui_kit::widgets::{
    color_dot, hairline_divider, icon_svg, radio_check_circle, shaped_text,
};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_SEMIBOLD,
    FONT_SIZE_2XL, FONT_SIZE_BASE, FONT_SIZE_LG, FONT_SIZE_SM, FONT_SIZE_XS, INSET_CHIP, Icon,
    RADIUS_CONTROL, SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_5, SPACE_6, action_button,
};
use iced::border::Radius;
use iced::widget::{
    Space, button, column, container, mouse_area, opaque, row, scrollable, stack, text_input,
};
use iced::{Alignment, Border, Color, Element, Length};

use super::state::{Closing, Mood, NextStep, RitualMessage};
use crate::shared::cards::{choice_pill, filled};
use crate::shared::hover::icon_tile;
use crate::shared::{hours, month_name_pt, short_clock, weekday_full_pt};

const WIDTH: f32 = 1040.0;
const TOMORROW: f32 = 300.0;
/// Altura do que não rola na janela, para a lista de sobras caber em telas baixas.
const FRAME: f32 = 392.0;
/// Hábitos por marcar, com o título.
const HABITS: f32 = 72.0;
const LEFTOVER: f32 = 58.0;
/// Itens de amanhã à vista.
const SHOWN: usize = 6;

/// Tarefa aberta que ficou para trás.
pub struct Leftover {
    /// Identificador da tarefa.
    pub id: EntityId,
    /// Título.
    pub title: String,
    /// Cor do projeto.
    pub color: CategoryColor,
    /// Prazo ou adiamentos.
    pub note: String,
}

/// Um número do dia.
pub struct DayNumber {
    /// Ícone do assunto.
    pub icon: Icon,
    /// Cor do assunto.
    pub color: CategoryColor,
    /// Valor pronto para mostrar.
    pub value: String,
    /// O que foi contado.
    pub name: &'static str,
}

/// Hábito que estava sem marcar quando a janela abriu.
pub struct HabitMark<'a> {
    /// Identificador.
    pub id: EntityId,
    /// Nome.
    pub title: &'a str,
    /// Cor.
    pub color: CategoryColor,
    /// Se já foi marcado.
    pub done: bool,
}

/// O que a janela precisa saber dos outros módulos.
pub struct CloseDayProps<'a> {
    /// Respostas em andamento.
    pub closing: &'a Closing,
    /// Hoje.
    pub today: NaiveDate,
    /// Números do dia.
    pub numbers: Vec<DayNumber>,
    /// Hábitos que faltava marcar.
    pub habits: Vec<HabitMark<'a>>,
    /// Tarefas que sobraram.
    pub leftovers: Vec<Leftover>,
    /// Compromissos de amanhã: minuto e nome.
    pub tomorrow: Vec<(u16, String)>,
    /// Tarefas de amanhã, já com as escolhidas aqui: nome e prazo.
    pub todo: Vec<(String, String)>,
    /// Tempo livre e de estudo marcado amanhã, em minutos.
    pub time: (u16, u16),
    /// Dimensões da janela do app.
    pub window: (f32, f32),
}

/// Data mais distante oferecida: sábado, ou segunda quando o sábado já chegou.
fn later(today: NaiveDate) -> NaiveDate {
    let target = match today.weekday() {
        Weekday::Fri | Weekday::Sat => Weekday::Mon,
        _ => Weekday::Sat,
    };
    (1..=7)
        .map(|days| today + Days::new(days))
        .find(|day| day.weekday() == target)
        .unwrap_or(today)
}

/// Janela por cima da tela, com o resto escurecido.
#[must_use]
pub fn view_close_day(props: CloseDayProps<'_>, theme: EstudyTheme) -> Element<'_, RitualMessage> {
    let width = WIDTH.min(props.window.0 - SPACE_6 * 2.0);
    let radius = theme.card_radius();
    let sheet = container(row![
        container(view_today(&props, theme))
            .padding([SPACE_5, SPACE_6])
            .width(Length::Fill),
        container(view_tomorrow(props, theme))
            .padding(SPACE_5)
            .width(Length::Fixed(TOMORROW))
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(CategoryColor::Slate.chip(theme).into()),
                border: Border {
                    radius: Radius::new(0.0).right(radius),
                    ..Border::default()
                },
                ..container::Style::default()
            }),
    ])
    .width(Length::Fixed(width))
    .height(Length::Shrink)
    .style(move |_| theme.modal_surface_style());

    let scrim = mouse_area(
        container(Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| filled(theme.scrim(0.45), 0.0)),
    )
    .on_press(RitualMessage::CancelClose);
    opaque(stack![scrim, container(opaque(sheet)).center(Length::Fill)])
}

fn small<'a>(
    text: impl Into<String>,
    ink: Color,
    theme: EstudyTheme,
) -> Element<'a, RitualMessage> {
    shaped_text(text.into(), theme.fs(FONT_SIZE_XS), FONT_SANS, ink).into()
}

fn strong<'a>(
    text: impl Into<String>,
    ink: Color,
    theme: EstudyTheme,
) -> Element<'a, RitualMessage> {
    shaped_text(text.into(), theme.fs(FONT_SIZE_SM), FONT_SANS_SEMIBOLD, ink).into()
}

fn view_today<'a>(props: &CloseDayProps<'a>, theme: EstudyTheme) -> Element<'a, RitualMessage> {
    let today = props.today;
    let date = format!(
        "{}, {} de {}",
        weekday_full_pt(today.weekday()),
        today.day(),
        month_name_pt(today.month())
    );
    let title = column![
        small(date, theme.text_muted, theme),
        shaped_text(
            "Fechar o dia",
            theme.title_size(FONT_SIZE_2XL),
            theme.title_font(),
            theme.text_primary
        ),
    ]
    .spacing(SPACE_1);

    let line = text_input("Opcional. Vai para a página do dia", &props.closing.line)
        .on_input(RitualMessage::LineChanged)
        .on_submit(RitualMessage::ConfirmClose)
        .padding(INSET_CHIP)
        .size(theme.fs(FONT_SIZE_BASE))
        .style(move |_, status| theme.soft_input_style(status));
    let mut moods = row![].spacing(SPACE_2);
    for (mood, icon, color) in [
        (Mood::Good, Icon::Smile, CategoryColor::Sage),
        (Mood::Plain, Icon::Meh, CategoryColor::Ochre),
        (Mood::Heavy, Icon::CloudRain, CategoryColor::Slate),
    ] {
        let active = props.closing.mood == Some(mood);
        moods = moods.push(view_mood((mood, icon, color), active, theme));
    }

    let actions = row![
        action_button(
            "Agora não",
            None,
            ActionKind::Secondary,
            RitualMessage::CancelClose,
            theme
        ),
        Space::new().width(Length::Fill),
        action_button(
            "Fechar o dia",
            None,
            ActionKind::Primary,
            RitualMessage::ConfirmClose,
            theme
        ),
    ]
    .align_y(Alignment::Center);

    let mut page = column![title, view_numbers(&props.numbers, theme)].spacing(SPACE_4);
    if !props.habits.is_empty() {
        page = page.push(view_habits(&props.habits, theme));
    }
    page.push(view_leftovers(props, theme))
        .push(
            column![
                strong("Como foi?", theme.text_primary, theme),
                row![line, moods]
                    .spacing(SPACE_3)
                    .align_y(Alignment::Center),
            ]
            .spacing(SPACE_2),
        )
        .push(actions)
        .into()
}

fn view_mood<'a>(
    (mood, icon, color): (Mood, Icon, CategoryColor),
    active: bool,
    theme: EstudyTheme,
) -> Element<'a, RitualMessage> {
    let ink = if active {
        color.solid(theme)
    } else {
        theme.text_muted
    };
    let name = shaped_text(
        mood.label(),
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_SEMIBOLD,
        ink,
    );
    let face = row![icon_svg(icon, 18.0, ink), name]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
    button(face)
        .on_press(RitualMessage::SetMood(mood))
        .padding(INSET_CHIP)
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let ground = if active || hovered {
                color.chip(theme)
            } else {
                theme.surface_soft
            };
            button::Style {
                background: Some(ground.into()),
                text_color: ink,
                border: Border {
                    radius: RADIUS_CONTROL.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            }
        })
        .into()
}

/// O que rendeu, cada número com o ícone do assunto.
fn view_numbers<'a>(numbers: &[DayNumber], theme: EstudyTheme) -> Element<'a, RitualMessage> {
    if numbers.is_empty() {
        let text = "Nada registrado hoje. Descansar também conta.";
        return small(text, theme.text_muted, theme);
    }
    let mut line = row![].spacing(SPACE_5);
    for number in numbers {
        let value = shaped_text(
            number.value.clone(),
            theme.heading_size(FONT_SIZE_LG),
            theme.heading_font(),
            theme.text_primary,
        );
        line = line.push(
            row![
                icon_tile(number.icon, number.color, 36.0, theme),
                column![value, small(number.name, theme.text_muted, theme)],
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    line.into()
}

/// Última chance de marcar o que foi feito e esquecido.
fn view_habits<'a>(habits: &[HabitMark<'a>], theme: EstudyTheme) -> Element<'a, RitualMessage> {
    let mut line = row![].spacing(SPACE_4);
    for habit in habits {
        let message = RitualMessage::ToggleHabit(habit.id);
        let name = shaped_text(
            habit.title,
            theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            theme.text_primary,
        );
        let circle = radio_check_circle(
            habit.done,
            habit.color.solid(theme),
            20.0,
            message.clone(),
            theme,
        );
        line = line.push(
            row![
                circle,
                button(name)
                    .on_press(message)
                    .padding([SPACE_1, 0.0])
                    .style(move |_, status| theme.subtle_button_style(status)),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    column![
        strong(
            "Esqueceu de marcar algum hábito?",
            theme.text_primary,
            theme
        ),
        line.wrap().vertical_spacing(SPACE_1),
    ]
    .spacing(SPACE_2)
    .into()
}

fn view_leftovers<'a>(props: &CloseDayProps<'a>, theme: EstudyTheme) -> Element<'a, RitualMessage> {
    let count = props.leftovers.len();
    let title = match count {
        0 => "Nada ficou para trás.".to_string(),
        1 => "Ficou 1 tarefa. Para onde vai?".to_string(),
        _ => format!("Ficaram {count} tarefas. Para onde vão?"),
    };
    let mut rows = column![].spacing(SPACE_2);
    for (index, task) in props.leftovers.iter().enumerate() {
        if index > 0 {
            rows = rows.push(hairline_divider(theme));
        }
        rows = rows.push(view_leftover(props, task, theme));
    }
    let habits = if props.habits.is_empty() { 0.0 } else { HABITS };
    let room = (props.window.1 - FRAME - habits).max(LEFTOVER * 2.0);
    let fits = f32::from(u16::try_from(count).unwrap_or(u16::MAX)) * LEFTOVER <= room;
    let list: Element<'a, RitualMessage> = if fits {
        rows.into()
    } else {
        scrollable(container(rows).padding(iced::Padding::ZERO.right(SPACE_3)))
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(5).scroller_width(5),
            ))
            .style(move |_, status| theme.subtle_scrollbar_style(status))
            .height(Length::Fixed(room))
            .into()
    };
    let undecided: Vec<_> = props
        .leftovers
        .iter()
        .map(|task| task.id)
        .filter(|id| props.closing.step(*id).is_none())
        .collect();
    let mut head = row![container(strong(title, theme.text_primary, theme)).width(Length::Fill)]
        .align_y(Alignment::Center);
    if undecided.len() > 1 {
        let tomorrow = NextStep::Day(props.today + Days::new(1));
        head = head.push(action_button(
            "Tudo para amanhã",
            Some(Icon::ChevronRight),
            ActionKind::Quiet,
            RitualMessage::DecideAll(undecided, tomorrow),
            theme,
        ));
    }
    column![head, list].spacing(SPACE_2).into()
}

fn view_leftover<'a>(
    props: &CloseDayProps<'a>,
    task: &Leftover,
    theme: EstudyTheme,
) -> Element<'a, RitualMessage> {
    let far = later(props.today);
    let chosen = props.closing.step(task.id);
    let mut steps = row![].spacing(SPACE_1);
    for (name, step) in [
        ("Feita", NextStep::Done),
        ("Amanhã", NextStep::Day(props.today + Days::new(1))),
        (weekday_full_pt(far.weekday()), NextStep::Day(far)),
        ("Sem dia", NextStep::NoDay),
    ] {
        let message = RitualMessage::Decide(task.id, step);
        steps = steps.push(choice_pill(name, chosen == Some(step), message, theme));
    }
    let name = column![
        shaped_text(
            task.title.clone(),
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS,
            theme.text_primary
        ),
        small(task.note.clone(), theme.text_muted, theme),
    ]
    .width(Length::Fill);
    row![color_dot(task.color.solid(theme)), name, steps]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .into()
}

fn view_tomorrow<'a>(props: CloseDayProps<'a>, theme: EstudyTheme) -> Element<'a, RitualMessage> {
    let ink = CategoryColor::Slate.solid(theme);
    let tomorrow = props.today + Days::new(1);
    let mut side = column![
        column![
            small("Amanhã", ink, theme),
            shaped_text(
                format!(
                    "{}, {}",
                    weekday_full_pt(tomorrow.weekday()),
                    tomorrow.day()
                ),
                theme.title_size(FONT_SIZE_2XL),
                theme.title_font(),
                ink
            ),
        ]
        .spacing(SPACE_1)
    ]
    .spacing(SPACE_4)
    .height(Length::Fill);

    let plate = Color {
        a: 0.6,
        ..theme.card
    };
    let slip = |lines: Element<'a, RitualMessage>| {
        container(lines)
            .padding(INSET_CHIP)
            .width(Length::Fill)
            .style(move |_| filled(plate, RADIUS_CONTROL))
    };
    let mut fixed = column![].spacing(SPACE_2);
    for (minute, title) in props.tomorrow.into_iter().take(SHOWN) {
        let name = shaped_text(title, theme.fs(FONT_SIZE_SM), FONT_SANS, ink);
        let hour = shaped_text(short_clock(minute), theme.fs(FONT_SIZE_XS), FONT_MONO, ink);
        fixed = fixed.push(
            row![
                container(hour).width(Length::Fixed(theme.fs(40.0))),
                slip(name.into())
            ]
            .align_y(Alignment::Center),
        );
    }
    side = side.push(fixed);
    if !props.todo.is_empty() {
        let mut list = column![strong("Para fazer", ink, theme)].spacing(SPACE_2);
        for (title, note) in props.todo.into_iter().take(SHOWN) {
            let mut lines = column![shaped_text(title, theme.fs(FONT_SIZE_SM), FONT_SANS, ink)];
            if !note.is_empty() {
                lines = lines.push(small(note, ink, theme));
            }
            list = list.push(slip(lines.into()));
        }
        side = side.push(list);
    }
    let (free, study) = props.time;
    let mut summary = format!("Você tem {} livres", hours(free));
    if study > 0 {
        summary = format!("{summary} e {} de estudo marcadas", hours(study));
    }
    side.push(Space::new().height(Length::Fill))
        .push(small(format!("{summary}."), ink, theme))
        .into()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn the_far_option_never_repeats_tomorrow() {
        let monday: NaiveDate = "2026-12-21".parse().unwrap();
        let names: Vec<_> = (0..7)
            .map(|day| later(monday + Days::new(day)).weekday())
            .collect();
        assert_eq!(
            names,
            [
                Weekday::Sat,
                Weekday::Sat,
                Weekday::Sat,
                Weekday::Sat,
                Weekday::Mon,
                Weekday::Mon,
                Weekday::Sat
            ]
        );
    }
}
