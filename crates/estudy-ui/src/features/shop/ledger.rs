//! Aba `Extrato e check-in`.

use chrono::{Datelike, NaiveDate};
use estudy_domain::{
    CHECKIN_COINS, DAILY_COIN_CAP, checkin_days, checkins_in_month, coins_earned_on,
};
use estudy_ui_kit::widgets::{
    hairline_divider, icon_svg, progress_track, segmented_switch, shaped_text,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM,
    FONT_SIZE_DISPLAY, FONT_SIZE_SM, FONT_SIZE_XS, Icon, RADIUS_CONTROL, SPACE_1, SPACE_2, SPACE_3,
    empty_state,
};
use iced::alignment::Horizontal;
use iced::widget::{Space, button, column, container, row};
use iced::{Alignment, Border, Element, Length};

use super::parts::{View, block, coins, muted, strong};
use super::showcase::checkin_note;
use super::state::{LedgerFilter, LedgerRow, ShopMessage};
use super::view::ShopProps;
use crate::shared::cards::{badge, filled};
use crate::shared::month_name_pt;
use crate::shared::page::thin_scroll;
use crate::shared::switch::switch;

const FILTERS: [(LedgerFilter, &str); 3] = [
    (LedgerFilter::All, "Tudo"),
    (LedgerFilter::Earned, "Ganhos"),
    (LedgerFilter::Spent, "Gastos"),
];
/// Larguras de `Quando`, `Moedas` e `Saldo`.
const WHEN: f32 = 116.0;
const NUMBER: f32 = 62.0;
/// Título, cabeçalho da tabela, rodapé e margens.
const AROUND_LINES: f32 = 158.0;
const LETTERS: [&str; 7] = ["s", "t", "q", "q", "s", "s", "d"];

pub(super) fn view<'a>(props: &ShopProps<'a>, theme: EstudyTheme) -> View<'a> {
    let aside = column![
        rules_card(theme),
        today_card(props, theme),
        hide_card(theme),
    ]
    .spacing(SPACE_3);
    if !props.columns() {
        return thin_scroll(
            column![
                month_card(props, theme),
                aside,
                statement_card(props, theme)
            ]
            .spacing(SPACE_3),
            theme,
        );
    }
    let side = if props.roomy() { 400.0 } else { 290.0 };
    row![
        container(statement_card(props, theme).height(Length::Fill)).width(Length::FillPortion(5)),
        container(month_card(props, theme)).width(Length::FillPortion(4)),
        container(thin_scroll(aside, theme)).width(Length::Fixed(side)),
    ]
    .spacing(SPACE_3)
    .into()
}

fn statement_card<'a>(
    props: &ShopProps<'a>,
    theme: EstudyTheme,
) -> container::Container<'a, ShopMessage> {
    let line_height = if props.roomy() { 42.0 } else { 36.0 };
    let rows = props.state.ledger(props.today);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let fit = ((props.body_height() - AROUND_LINES) / line_height).max(4.0) as usize;
    let pages = rows.len().div_ceil(fit).max(1);
    let page = props.state.page.min(pages - 1);
    let filter = segmented_switch(&FILTERS, props.state.filter, ShopMessage::SetFilter, theme);
    let body: View<'a> = if rows.is_empty() {
        empty_state(Icon::Coins, empty_line(props), theme)
    } else {
        let mut table = column![table_head(theme), hairline_divider(theme)];
        for entry in rows.iter().skip(page * fit).take(fit) {
            table = table
                .push(table_line(entry, line_height - 1.0, theme))
                .push(hairline_divider(theme));
        }
        table.into()
    };
    let mut foot = row![container(seal(props, theme)).width(Length::Fill)]
        .spacing(SPACE_1)
        .align_y(Alignment::Center);
    if pages > 1 {
        foot = foot
            .push(turn(Icon::ChevronLeft, page.checked_sub(1), theme))
            .push(muted(format!("{} de {pages}", page + 1), theme))
            .push(turn(
                Icon::ChevronRight,
                Some(page + 1).filter(|next| *next < pages),
                theme,
            ));
    }
    let space = if props.columns() {
        Length::Fill
    } else {
        Length::Shrink
    };
    block(
        (Icon::TrendingUp, CategoryColor::Ochre, "Extrato"),
        Some(filter),
        column![container(body).height(space), foot].spacing(SPACE_3),
        theme,
    )
}

fn empty_line(props: &ShopProps<'_>) -> &'static str {
    match props.state.filter {
        _ if props.state.entries().is_empty() => {
            "Nada por aqui ainda. Um bloco de foco de 15 minutos ou o check-in de hoje já aparecem."
        }
        LedgerFilter::Spent => "Você ainda não gastou moedas.",
        _ => "Nenhum lançamento desse tipo.",
    }
}

/// O que a carteira conferiu.
fn seal<'a>(props: &ShopProps<'a>, theme: EstudyTheme) -> View<'a> {
    let count = props.state.entries().len();
    let (icon, ink, line) = if props.state.usable() {
        let unit = if count == 1 {
            "lançamento conferido"
        } else {
            "lançamentos conferidos"
        };
        (
            Icon::ShieldCheck,
            theme.text_muted,
            format!("Carteira íntegra · {count} {unit}"),
        )
    } else {
        (
            Icon::Lock,
            theme.danger,
            format!("Carteira travada · {count} conferem"),
        )
    };
    row![
        icon_svg(icon, 13.0, ink),
        shaped_text(line, theme.fs(FONT_SIZE_XS), FONT_SANS_MEDIUM, ink),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center)
    .into()
}

fn turn<'a>(icon: Icon, to: Option<usize>, theme: EstudyTheme) -> View<'a> {
    let ink = if to.is_some() {
        theme.text_primary
    } else {
        theme.border_subtle
    };
    button(icon_svg(icon, 16.0, ink))
        .on_press_maybe(to.map(ShopMessage::ShowPage))
        .padding(SPACE_1)
        .style(move |_, status| theme.subtle_button_style(status))
        .into()
}

fn table_head<'a>(theme: EstudyTheme) -> View<'a> {
    let cell = |label: &'static str| {
        shaped_text(
            label,
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_SEMIBOLD,
            theme.text_muted,
        )
    };
    let number = |label| {
        cell(label)
            .width(Length::Fixed(NUMBER))
            .align_x(Horizontal::Right)
    };
    row![
        cell("Quando").width(Length::Fixed(WHEN)),
        cell("Origem").width(Length::Fill),
        number("Moedas"),
        number("Saldo"),
    ]
    .padding([SPACE_2, SPACE_2])
    .into()
}

fn table_line<'a>(entry: &LedgerRow, height: f32, theme: EstudyTheme) -> View<'a> {
    let (sign, ink) = if entry.coins < 0 {
        ("−", theme.text_muted)
    } else {
        ("+", theme.accent)
    };
    let size = theme.fs(FONT_SIZE_SM);
    let number = |content: String, font, ink| {
        shaped_text(content, size, font, ink)
            .width(Length::Fixed(NUMBER))
            .align_x(Horizontal::Right)
    };
    let line = row![
        shaped_text(entry.when.clone(), size, FONT_SANS, theme.text_muted)
            .width(Length::Fixed(WHEN)),
        container(
            shaped_text(
                entry.origin.clone(),
                size,
                FONT_SANS_MEDIUM,
                theme.text_primary
            )
            .wrapping(iced::widget::text::Wrapping::None)
        )
        .clip(true)
        .width(Length::Fill),
        number(
            format!("{sign}{}", entry.coins.abs()),
            FONT_SANS_SEMIBOLD,
            ink
        ),
        number(entry.balance.to_string(), FONT_SANS, theme.text_primary),
    ]
    .align_y(Alignment::Center);
    container(line)
        .padding([0.0, SPACE_2])
        .center_y(Length::Fixed(height))
        .into()
}

fn month_card<'a>(props: &ShopProps<'a>, theme: EstudyTheme) -> View<'a> {
    let today = props.today;
    let done = checkin_days(props.state.entries());
    let gift = props
        .state
        .usable()
        .then(|| props.state.next_bonus_day(today))
        .flatten();
    let first = today.with_day(1).unwrap_or(today);
    let lead = first.weekday().num_days_from_monday() as usize;
    let days = first
        .iter_days()
        .take_while(|day| day.month() == today.month());
    let height = if props.roomy() { 72.0 } else { 44.0 };
    let mut cells: Vec<View<'a>> = Vec::new();
    for _ in 0..lead {
        cells.push(Space::new().width(Length::Fill).into());
    }
    for day in days {
        let face = DayFace {
            done: done.contains(&day),
            today: day == today,
            gift: gift == Some(day),
        };
        cells.push(day_cell(day, face, height, theme));
    }
    let mut letters = row![].spacing(SPACE_1);
    for letter in LETTERS {
        letters = letters.push(container(muted(letter, theme)).center_x(Length::Fill));
    }
    let mut weeks = column![letters].spacing(SPACE_1);
    let mut cells = cells.into_iter().peekable();
    while cells.peek().is_some() {
        let mut week = row![].spacing(SPACE_1);
        for _ in 0..7 {
            let blank = || Space::new().width(Length::Fill).into();
            week = week.push(cells.next().unwrap_or_else(blank));
        }
        weeks = weeks.push(week);
    }
    let mut marks = row![].spacing(SPACE_2);
    for bonus in props.state.bonuses(today) {
        let status = match (bonus.paid, bonus.missing) {
            (true, _) => "recebido".to_string(),
            (false, 0) => "no próximo".to_string(),
            (false, 1) => "falta 1 dia".to_string(),
            (false, missing) => format!("faltam {missing} dias"),
        };
        let title = format!("{}º dia · +{}", bonus.needed, bonus.coins);
        marks = marks.push(
            container(
                column![strong(title, theme), muted(status, theme)].align_x(Alignment::Center),
            )
            .center_x(Length::Fill)
            .padding([SPACE_2, SPACE_1])
            .style(move |_| filled(theme.surface_soft, RADIUS_CONTROL)),
        );
    }
    let count = checkins_in_month(&done, today);
    let unit = if count == 1 { "dia" } else { "dias" };
    let total = badge(
        format!("{count} {unit} em {}", month_name_pt(today.month())),
        theme.text_primary,
        theme.surface_soft,
        theme,
    );
    block(
        (Icon::Calendar, CategoryColor::Sage, "Check-in"),
        Some(total),
        column![weeks, marks, muted(checkin_note(props), theme)].spacing(SPACE_3),
        theme,
    )
    .into()
}

#[derive(Clone, Copy)]
struct DayFace {
    done: bool,
    today: bool,
    gift: bool,
}

fn day_cell<'a>(day: NaiveDate, face: DayFace, height: f32, theme: EstudyTheme) -> View<'a> {
    let mut content = column![].align_x(Alignment::Center);
    let icon = height * 0.36;
    if face.done {
        content = content.push(icon_svg(Icon::PawPrint, icon, theme.accent));
    } else if face.gift {
        content = content.push(icon_svg(Icon::Star, icon, theme.warning));
    }
    content = content.push(muted(day.day().to_string(), theme));
    let edge = match (face.done || face.today, face.gift) {
        (true, _) => Some(theme.accent),
        (false, true) => Some(theme.warning),
        (false, false) => None,
    };
    let paint = if face.done {
        theme.card
    } else {
        theme.surface_soft
    };
    container(content)
        .center_x(Length::Fill)
        .center_y(Length::Fixed(height))
        .style(move |_| container::Style {
            border: Border {
                color: edge.unwrap_or(paint),
                width: match edge {
                    Some(_) if face.done => 2.0,
                    Some(_) => 1.0,
                    None => 0.0,
                },
                radius: RADIUS_CONTROL.into(),
            },
            ..filled(paint, RADIUS_CONTROL)
        })
        .into()
}

fn rules_card<'a>(theme: EstudyTheme) -> View<'a> {
    let line = |name: &'static str, how: &'static str, value: Option<i64>| -> View<'a> {
        let mut line = row![
            column![strong(name, theme), muted(how, theme)]
                .spacing(1.0)
                .width(Length::Fill)
        ]
        .align_y(Alignment::Center);
        if let Some(value) = value {
            line = line.push(coins(value, theme));
        }
        line.into()
    };
    block(
        (Icon::Sprout, CategoryColor::Coral, "Como ganhar"),
        None,
        column![
            line("Foco", "1 a cada 5 min, em blocos de 15 min ou mais", None),
            hairline_divider(theme),
            line("Check-in", "uma vez por dia", Some(CHECKIN_COINS)),
            hairline_divider(theme),
            line("Bônus do mês", "no 5º, 10º e 20º check-in", None),
            muted(
                format!("Teto de {DAILY_COIN_CAP} por dia, somando tudo."),
                theme
            ),
        ]
        .spacing(SPACE_2),
        theme,
    )
    .into()
}

#[allow(clippy::cast_precision_loss)]
fn today_card<'a>(props: &ShopProps<'a>, theme: EstudyTheme) -> View<'a> {
    let earned = coins_earned_on(props.state.entries(), props.today);
    let figure = row![
        shaped_text(
            format!("+{earned}"),
            theme.fs(FONT_SIZE_DISPLAY),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
        muted(format!("de {DAILY_COIN_CAP}"), theme),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::End);
    block(
        (Icon::Timer, CategoryColor::Slate, "Hoje"),
        None,
        column![
            figure,
            progress_track(earned as f32 / DAILY_COIN_CAP as f32, theme.vivid(), theme),
            muted(
                "Moeda só vem de usar o app. Não há compra com dinheiro nem sorteio.",
                theme
            ),
        ]
        .spacing(SPACE_2),
        theme,
    )
    .into()
}

fn hide_card<'a>(theme: EstudyTheme) -> View<'a> {
    let toggle: Element<'a, ShopMessage> = switch(false, ShopMessage::SetHidden, theme);
    estudy_ui_kit::widgets::card(
        row![
            column![
                strong("Esconder moedas e Loja", theme),
                muted("O saldo continua guardado", theme)
            ]
            .spacing(1.0)
            .width(Length::Fill),
            toggle,
        ]
        .align_y(Alignment::Center),
        theme,
    )
    .padding(estudy_ui_kit::INSET_BLOCK)
    .width(Length::Fill)
    .into()
}
