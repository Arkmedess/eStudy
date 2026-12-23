//! Aba da sequência: o mês, os dias seguidos e as proteções.

use chrono::{Datelike, Days, NaiveDate};
use estudy_domain::{DAYS_PER_SHIELD, MAX_SHIELDS};
use estudy_ui_kit::widgets::{icon_svg, progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_MEDIUM, FONT_SERIF_MEDIUM, FONT_SIZE_BASE,
    FONT_SIZE_HERO_TIMER, Icon, PetPose, RADIUS_PANEL, SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_6,
    view_pet, view_shield,
};
use iced::widget::{Column, Space, column, container, row};
use iced::{Alignment, Color, Length};

use super::parts::{View, headed, quiet, sheet, strong};
use super::view::AchievementsProps;
use crate::shared::cards::filled;
use crate::shared::page::{spare_scroll, thin_scroll};

const WEEK: [&str; 7] = ["Seg", "Ter", "Qua", "Qui", "Sex", "Sáb", "Dom"];
const MONTHS: [&str; 12] = [
    "Janeiro",
    "Fevereiro",
    "Março",
    "Abril",
    "Maio",
    "Junho",
    "Julho",
    "Agosto",
    "Setembro",
    "Outubro",
    "Novembro",
    "Dezembro",
];
/// Altura de cada semana na pilha, onde não há janela para dividir.
const STACKED_WEEK: f32 = 64.0;

pub(super) fn view(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    let side = column![
        total(props, theme),
        shields(props, theme),
        rules(props, theme)
    ]
    .spacing(SPACE_3);
    if props.is_stacked() {
        let month = month(props, Length::Fixed(STACKED_WEEK), theme);
        return thin_scroll(column![side, month].spacing(SPACE_3), theme);
    }
    let side = spare_scroll(side, theme);
    row![
        container(month(props, Length::Fill, theme)).width(Length::FillPortion(23)),
        container(side).width(Length::FillPortion(20)),
    ]
    .spacing(SPACE_3)
    .into()
}

/// Dias do mês de `today`, com os vazios que completam as semanas.
fn weeks_of(today: NaiveDate) -> Vec<[Option<NaiveDate>; 7]> {
    let first = today.with_day(1).unwrap_or(today);
    let monday = first - Days::new(u64::from(first.weekday().num_days_from_monday()));
    monday
        .iter_weeks()
        .take_while(|start| *start <= first || start.month() == today.month())
        .map(|start| {
            std::array::from_fn(|n| {
                let day = start + Days::new(n as u64);
                (day.month() == today.month()).then_some(day)
            })
        })
        .collect()
}

fn month(props: AchievementsProps<'_>, week: Length, theme: EstudyTheme) -> View<'_> {
    let title = MONTHS[props.today.month0() as usize];
    let hint = if props.is_small() {
        ""
    } else {
        "dia ativo = qualquer estudo, leitura, tarefa ou hábito"
    };
    let names = WEEK
        .iter()
        .map(|name| container(quiet(*name, theme)).center_x(Length::Fill).into());
    let mut body = column![
        headed(Icon::Flame, CategoryColor::Coral, title, hint, theme),
        row(names).spacing(SPACE_2),
    ]
    .spacing(SPACE_2);
    for days in weeks_of(props.today) {
        let cells = days.into_iter().map(|day| match day {
            Some(day) => cell(props, day, theme),
            None => Space::new().width(Length::Fill).into(),
        });
        body = body.push(row(cells).spacing(SPACE_2).height(week));
    }
    let legend = |icon, label: &'static str| {
        row![icon_svg(icon, 14.0, theme.text_muted), quiet(label, theme)]
            .spacing(SPACE_1)
            .align_y(Alignment::Center)
    };
    body = body.push(
        row![
            legend(Icon::Sprout, "dia ativo"),
            legend(Icon::ShieldCheck, "dia protegido, não conta e não quebra"),
        ]
        .spacing(SPACE_4),
    );
    let height = if props.is_stacked() {
        Length::Shrink
    } else {
        Length::Fill
    };
    sheet(body, theme).height(height).into()
}

fn cell<'a>(props: AchievementsProps<'_>, day: NaiveDate, theme: EstudyTheme) -> View<'a> {
    let state = props.state;
    let mark = if state.active.contains(&day) {
        Some((CategoryColor::Sage, Icon::Sprout))
    } else if state.streak.protected.contains(&day) {
        Some((CategoryColor::Slate, Icon::ShieldCheck))
    } else {
        None
    };
    let future = day > props.today;
    let (paint, ink) = match mark {
        Some((color, _)) => (color.chip(theme), color.solid(theme)),
        None if future => (faded(theme.surface_soft), faded(theme.text_muted)),
        None => (theme.surface_soft, theme.text_muted),
    };
    let mut body = column![shaped_text(
        day.day().to_string(),
        theme.fs(FONT_SIZE_BASE),
        FONT_SANS_MEDIUM,
        ink,
    )]
    .align_x(Alignment::Center);
    if let Some((_, icon)) = mark {
        body = body.push(icon_svg(icon, 16.0, ink));
    }
    let today = day == props.today;
    container(body)
        .center(Length::Fill)
        .style(move |_| {
            let mut style = filled(paint, RADIUS_PANEL);
            if today {
                style.border.color = theme.accent;
                style.border.width = 2.0;
            }
            style
        })
        .into()
}

fn faded(color: Color) -> Color {
    Color { a: 0.55, ..color }
}

fn total(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    let streak = &props.state.streak;
    let days = |n: u32| if n == 1 { "dia" } else { "dias" };
    let numbers = column![
        quiet("Dias seguidos", theme),
        shaped_text(
            streak.current.to_string(),
            theme.fs(FONT_SIZE_HERO_TIMER),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        )
        .line_height(1.1),
        quiet(
            format!("recorde: {} {}", streak.best, days(streak.best)),
            theme
        ),
    ]
    .width(Length::Fill);
    let pose = if streak.current == 0 || missed_yesterday(props) {
        PetPose::Sit
    } else {
        PetPose::Cheer
    };
    let side = if props.is_small() { 108.0 } else { 146.0 };
    let line = row![numbers, view_pet(props.look, pose, side)].align_y(Alignment::Center);
    sheet(line, theme).padding([SPACE_3, SPACE_6]).into()
}

fn missed_yesterday(props: AchievementsProps<'_>) -> bool {
    let yesterday = props.today - Days::new(1);
    props.state.streak.protected.contains(&yesterday)
}

/// Situação das proteções e o que esperar de um dia em branco.
fn shield_words(shields: u32, used_yesterday: bool) -> (&'static str, &'static str) {
    const COVERED: &str = "Se um dia passar em branco, uma é usada sozinha.";
    const BARE: &str = "Um dia em branco agora zera a sequência.";
    let after = if shields == 0 { BARE } else { COVERED };
    let now = match (used_yesterday, shields) {
        (true, _) => "Uma foi usada ontem",
        (false, 0) => "Nenhuma guardada",
        (false, 1) => "Você tem uma guardada",
        (false, _) => "Você tem as duas guardadas",
    };
    (now, after)
}

fn shields(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    let streak = &props.state.streak;
    let (now, after) = shield_words(streak.shields, missed_yesterday(props));
    let full = streak.shields >= MAX_SHIELDS;
    let (next, ratio) = if full {
        ("só depois de usar uma".to_string(), 1.0)
    } else {
        let part = |n: u32| f32::from(u8::try_from(n).unwrap_or(u8::MAX));
        (
            format!("{} de {DAYS_PER_SHIELD} dias ativos", streak.toward_next),
            part(streak.toward_next) / part(DAYS_PER_SHIELD),
        )
    };
    let kept = (0..MAX_SHIELDS).map(|n| view_shield(n < streak.shields, 50.0, theme));
    let words = column![strong(now, theme), quiet(after, theme)].width(Length::Fill);
    let body = column![
        headed(
            Icon::ShieldCheck,
            CategoryColor::Slate,
            "Proteções",
            format!("{} de {MAX_SHIELDS}", streak.shields),
            theme,
        ),
        row![row(kept).spacing(SPACE_2), words]
            .spacing(SPACE_3)
            .align_y(Alignment::Center),
        column![
            quiet(format!("Próxima proteção: {next}"), theme),
            progress_track(ratio, CategoryColor::Slate.solid(theme), theme),
        ]
        .spacing(SPACE_1),
    ]
    .spacing(SPACE_3);
    sheet(body, theme).into()
}

fn rules(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    const RULES: [(&str, &str); 4] = [
        ("7 dias ativos", "ganham 1 proteção"),
        ("Até 2", "guardadas ao mesmo tempo"),
        ("Sem moedas", "vem do uso, não se compra"),
        ("Se quebrar", "o recorde fica, e voltar rende uma medalha"),
    ];
    let lines = RULES.map(|(what, how)| {
        row![
            container(strong(what, theme)).width(Length::Fixed(theme.fs(104.0))),
            quiet(how, theme).width(Length::Fill),
        ]
        .align_y(Alignment::Center)
        .into()
    });
    let gap = if props.is_small() { SPACE_1 } else { SPACE_2 };
    let body = column![
        headed(
            Icon::Sprout,
            CategoryColor::Sage,
            "Como funciona",
            "",
            theme
        ),
        Column::with_children(lines).spacing(gap),
    ]
    .spacing(SPACE_3);
    sheet(body, theme).into()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn weeks(year: i32, month: u32) -> Vec<[Option<NaiveDate>; 7]> {
        weeks_of(NaiveDate::from_ymd_opt(year, month, 15).unwrap())
    }

    #[test]
    fn the_month_starts_on_its_weekday_and_has_every_day() {
        // Dezembro de 2026 começa numa terça.
        let december = weeks(2026, 12);
        assert_eq!(december.len(), 5);
        assert_eq!(december[0][0], None);
        assert_eq!(december[0][1].map(|day| day.day()), Some(1));
        // Fevereiro de 2027 ocupa quatro semanas exatas; agosto de 2026, seis.
        assert_eq!(weeks(2027, 2).len(), 4);
        assert_eq!(weeks(2026, 8).len(), 6);
        for month in 1..=12 {
            let days = weeks(2026, month).into_iter().flatten().flatten().count();
            assert!((28..=31).contains(&days), "{month}: {days}");
        }
    }

    #[test]
    fn a_used_shield_is_said_before_the_count() {
        assert_eq!(shield_words(1, true).0, "Uma foi usada ontem");
        assert_eq!(shield_words(2, false).0, "Você tem as duas guardadas");
        assert_ne!(shield_words(0, false).1, shield_words(1, false).1);
    }
}
