//! Aba Perfil: quem estuda, o que já construiu e o que está perto de ganhar.

use chrono::{Datelike, Days, NaiveDate};
use estudy_domain::{Medal, Prize};
use estudy_ui_kit::widgets::{icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SIZE_2XL, FONT_SIZE_DISPLAY, Icon, PetPose, RADIUS_CHIP,
    SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_5, view_medal, view_pet,
};
use iced::widget::{Row, Space, button, column, container, responsive, row, stack};
use iced::{Alignment, Length, Padding};

use super::medals::nearest;
use super::parts::{View, headed, quiet, sheet, strong};
use super::state::{AchievementsMessage, AchievementsTab};
use super::view::{AchievementsProps, split};
use crate::shared::cards::filled;
use crate::shared::day_month;
use crate::shared::hover::icon_tile;
use crate::shared::page::{pill, thin_scroll};
use crate::shared::theme_thumb::{Drawing, thumb};

const HERO: f32 = 196.0;
/// Quadradinho de um dia e o espaço entre eles.
const DAY: f32 = 15.0;
const DAY_GAP: f32 = 4.0;
/// Um ano inteiro, quando a janela deixa.
const MOST_WEEKS: u16 = 53;

/// O que já foi construído, somado do histórico.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Built {
    /// Minutos de foco.
    pub focus_minutes: u32,
    /// Blocos concluídos.
    pub blocks: u32,
    /// Páginas lidas.
    pub pages: u32,
    /// Sementes conquistadas e as que existem.
    pub seeds: (usize, usize),
    /// Primeiro dia com atividade.
    pub since: Option<NaiveDate>,
}

pub(super) fn view(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    let main = column![
        hero(props, theme),
        numbers(props, theme),
        days(props, theme),
        latest(props, theme)
    ]
    .spacing(SPACE_3);
    let side = column![nearest(props, theme), wearing(props, theme)].spacing(SPACE_3);
    if props.is_stacked() {
        return split(props, main.into(), side.into(), theme);
    }
    split(props, thin_scroll(main, theme), side.into(), theme)
}

/// Nome, pet e paisagem da pessoa.
fn hero(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    let since = props.built.since.map_or_else(
        || "Seu histórico começa no primeiro estudo.".to_string(),
        |day| format!("Estudando desde {} de {}", day_month(day), day.year()),
    );
    let earned = props.state.log.earned.len();
    let words = column![
        shaped_text(
            props.name.to_string(),
            theme.title_size(FONT_SIZE_DISPLAY),
            theme.title_font(),
            theme.text_primary,
        ),
        quiet(since, theme),
        row![
            chip(
                Icon::Flame,
                CategoryColor::Coral,
                format!("{} dias seguidos", props.state.streak.current),
                theme
            ),
            chip(
                Icon::Trophy,
                CategoryColor::Ochre,
                format!("{earned} de {} medalhas", Medal::ALL.len()),
                theme
            ),
        ]
        .spacing(SPACE_2),
    ]
    .spacing(SPACE_2);
    let plate = container(words)
        .padding([SPACE_4, SPACE_5])
        .style(move |_| theme.card_style());
    let pet = container(view_pet(props.look, PetPose::Sit, 150.0))
        .align_right(Length::Fill)
        .align_bottom(Length::Fixed(HERO))
        .padding(Padding::ZERO.right(SPACE_5 * 2.0));
    stack![
        thumb(Drawing::Wall(props.wall), HERO, theme),
        pet,
        container(plate)
            .padding(SPACE_4)
            .align_bottom(Length::Fixed(HERO)),
    ]
    .height(Length::Fixed(HERO))
    .into()
}

fn chip<'a>(icon: Icon, category: CategoryColor, words: String, theme: EstudyTheme) -> View<'a> {
    row![
        icon_svg(icon, 15.0, category.solid(theme)),
        strong(words, theme)
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center)
    .into()
}

/// Horas de foco por extenso: `4 h 30`.
fn hours(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, rest) => format!("{rest} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, rest) if hours < 100 => format!("{hours} h {rest:02}"),
        (hours, _) => format!("{hours} h"),
    }
}

/// Separador de milhar: `3.475`.
fn thousands(value: u32) -> String {
    if value < 1_000 {
        return value.to_string();
    }
    format!("{}.{:03}", thousands(value / 1_000), value % 1_000)
}

fn numbers(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    let built = props.built;
    let tile = |icon, category, value: String, name: String| {
        let words = column![
            shaped_text(
                value,
                theme.title_size(FONT_SIZE_2XL),
                theme.title_font(),
                theme.text_primary
            )
            .line_height(1.15),
            quiet(name, theme),
        ];
        sheet(
            row![icon_tile(icon, category, 38.0, theme), words]
                .spacing(SPACE_3)
                .align_y(Alignment::Center),
            theme,
        )
    };
    let blocks = if built.blocks == 1 { "bloco" } else { "blocos" };
    let (mine, all) = built.seeds;
    row![
        tile(
            Icon::Timer,
            CategoryColor::Slate,
            hours(built.focus_minutes),
            format!("em {} {blocks}", built.blocks)
        ),
        tile(
            Icon::Flame,
            CategoryColor::Coral,
            format!("{} dias", props.state.streak.best),
            "maior sequência".to_string()
        ),
        tile(
            Icon::BookOpen,
            CategoryColor::Lavender,
            thousands(built.pages),
            "páginas lidas".to_string()
        ),
        tile(
            Icon::Sprout,
            CategoryColor::Sage,
            format!("{mine} de {all}"),
            "sementes".to_string()
        ),
    ]
    .spacing(SPACE_3)
    .into()
}

/// Mapa dos últimos meses: uma coluna por semana, a de hoje no fim.
fn days(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    let active = props.state.active.len();
    let map = responsive(move |size| {
        let fits = (1..=MOST_WEEKS)
            .rev()
            .find(|n| f32::from(*n) * (DAY + DAY_GAP) <= size.width)
            .unwrap_or(1);
        let monday = props.today
            - Days::new(u64::from(props.today.weekday().num_days_from_monday()))
            - Days::new(u64::from(fits - 1) * 7);
        let mut weeks = Row::new().spacing(DAY_GAP);
        for week in 0..u64::from(fits) {
            let mut line = column![].spacing(DAY_GAP);
            for weekday in 0..7 {
                line = line.push(square(props, monday + Days::new(week * 7 + weekday), theme));
            }
            weeks = weeks.push(line);
        }
        container(weeks).center_x(Length::Fill).into()
    })
    .height(Length::Fixed(7.0 * (DAY + DAY_GAP)));
    let words = if active == 1 {
        "dia ativo"
    } else {
        "dias ativos"
    };
    sheet(
        column![
            row![
                headed(
                    Icon::Calendar,
                    CategoryColor::Sage,
                    "Seus dias",
                    format!("{active} {words}"),
                    theme
                )
                .width(Length::Fill),
                pill(
                    "Ver sequência",
                    false,
                    AchievementsMessage::SetTab(AchievementsTab::Streak),
                    theme
                ),
            ]
            .spacing(SPACE_3)
            .align_y(Alignment::Center),
            map
        ]
        .spacing(SPACE_3),
        theme,
    )
    .into()
}

fn square<'a>(props: AchievementsProps<'_>, day: NaiveDate, theme: EstudyTheme) -> View<'a> {
    let state = props.state;
    let paint = if state.active.contains(&day) {
        theme.accent
    } else if state.streak.protected.contains(&day) {
        CategoryColor::Slate.chip(theme)
    } else {
        theme.surface_soft
    };
    let blank = Space::new().width(DAY).height(DAY);
    if day > props.today {
        return blank.into();
    }
    container(blank)
        .style(move |_| filled(paint, RADIUS_CHIP.min(4.0)))
        .into()
}

/// As últimas medalhas ganhas e o caminho para todas.
fn latest(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    const SHOWN: usize = 6;
    let state = props.state;
    let mut earned: Vec<(Medal, NaiveDate)> =
        state.log.earned.iter().map(|(m, day)| (*m, *day)).collect();
    earned.sort_by_key(|(_, day)| std::cmp::Reverse(*day));
    let mut line = Row::new().spacing(SPACE_2);
    for (medal, day) in earned.iter().take(SHOWN) {
        let body = column![
            view_medal(state.face(*medal), 74.0, theme),
            strong(medal.label(), theme).center(),
            quiet(day_month(*day), theme),
        ]
        .spacing(2.0)
        .align_x(Alignment::Center)
        .width(Length::Fill);
        line = line.push(
            button(body)
                .on_press(AchievementsMessage::Open(*medal))
                .padding(SPACE_2)
                .width(Length::FillPortion(1))
                .style(move |_, status| theme.subtle_button_style(status)),
        );
    }
    let line: View<'_> = if earned.is_empty() {
        quiet("A primeira vem com o primeiro bloco de foco.", theme).into()
    } else {
        line.into()
    };
    let all = AchievementsMessage::SetTab(AchievementsTab::Medals);
    sheet(
        column![
            row![
                headed(
                    Icon::Trophy,
                    CategoryColor::Ochre,
                    "Últimas medalhas",
                    "",
                    theme
                )
                .width(Length::Fill),
                pill("Ver todas", false, all, theme),
            ]
            .align_y(Alignment::Center),
            line
        ]
        .spacing(SPACE_3),
        theme,
    )
    .into()
}

/// O que o pet e o jardim estão usando.
fn wearing(props: AchievementsProps<'_>, theme: EstudyTheme) -> View<'_> {
    let log = &props.state.log;
    let pet = log
        .worn
        .map_or("nada na cabeça", |item| Prize::Pet(item).label());
    let garden = log
        .placed
        .map_or("sem enfeite", |item| Prize::Garden(item).label());
    let fact = |icon, category, name: &'static str, value: &'static str| {
        row![
            icon_tile(icon, category, 30.0, theme),
            column![quiet(name, theme), strong(value, theme)],
        ]
        .spacing(SPACE_3)
        .align_y(Alignment::Center)
    };
    let items = AchievementsMessage::SetTab(AchievementsTab::Items);
    sheet(
        column![
            headed(Icon::Gift, CategoryColor::Coral, "Em uso", "", theme),
            fact(Icon::PawPrint, CategoryColor::Ochre, "No pet", pet),
            fact(Icon::Sprout, CategoryColor::Sage, "No jardim", garden),
            pill("Trocar itens", false, items, theme),
        ]
        .spacing(SPACE_3),
        theme,
    )
    .into()
}

#[cfg(test)]
mod tests {
    use super::{hours, thousands};

    #[test]
    fn focus_time_reads_like_people_say_it() {
        assert_eq!(hours(0), "0 min");
        assert_eq!(hours(45), "45 min");
        assert_eq!(hours(120), "2 h");
        assert_eq!(hours(125), "2 h 05");
        assert_eq!(hours(6_010), "100 h");
    }

    #[test]
    fn big_counts_are_split_in_thousands() {
        assert_eq!(thousands(742), "742");
        assert_eq!(thousands(3_475), "3.475");
        assert_eq!(thousands(1_002_003), "1.002.003");
    }
}
