//! Visão do mês: quanto está livre, limites, saldo por dia, contas e onde está o dinheiro.

use chrono::{Datelike, Days, NaiveDate};
use estudy_domain::{
    Installments, MoneyCategory, MoneyDue, MoneyEntry, MoneyGoal, MoneyMonth, MoneyPlace, month_end,
};
use estudy_ui_kit::widgets::{icon_svg, progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SERIF_MEDIUM, FONT_SIZE_2XL, FONT_SIZE_BASE,
    FONT_SIZE_DISPLAY, INSET_BLOCK, Icon, RADIUS_CHIP, SPACE_1, SPACE_2, SPACE_3, SPACE_5,
};
use iced::widget::{Row, Space, button, column, container, row, text_input};
use iced::{Alignment, Color, Length};

use super::flow::view_flow;
use super::parts::{
    View, amount, category_tile, color_of, day_mark, icon_button, legend, line, linked_sheet, pill,
    plain, quiet, river, ruled, sheet, signed_amount,
};
use super::state::{FinanceMessage, FinanceState, FinanceTab, ratio};
use super::view::Space as Area;
use crate::shared::cards::filled;
use crate::shared::{day_month, month_name_pt};

/// Colunas do mês a mês.
const HISTORY: u32 = 6;
const BARS: f32 = 104.0;
/// Alturas usadas para saber quantos lançamentos cabem: faixa do topo com o título do cartão,
/// lugares, moldura das contas, cada conta e cada lançamento.
const HEADER: f32 = 190.0;
const PLACES: f32 = 172.0;
const DUES: f32 = 66.0;
const DUE: f32 = 58.0;
const ENTRY: f32 = 57.0;
/// Abaixo disto os blocos do meio ficam um sob o outro.
const PAIR_FROM: f32 = 620.0;

pub(super) fn view_month(state: &FinanceState, area: Area, theme: EstudyTheme) -> View<'_> {
    let numbers = state.book.month(state.month(area.today), area.today);
    let side = area.side();
    let main = area.width - side.unwrap_or(0.0);
    let left = column![
        hero(state, &numbers, (area, main), theme),
        middle(state, (area, main), theme),
    ]
    .spacing(SPACE_3);
    let mut aside = column![].spacing(SPACE_3);
    if state.months_back == 0 {
        aside = aside.push(dues_card(state, &numbers.dues, theme));
        aside = aside.push(places_card(state, area.today, theme));
    }
    let above = (state.months_back == 0).then_some(numbers.dues.len());
    let room = latest_room(area, above, theme);
    aside = aside.push(latest_card(state, area.today, room, theme));
    match side {
        Some(side) => row![left.width(Length::Fill), aside.width(Length::Fixed(side))]
            .spacing(SPACE_3)
            .into(),
        None => column![left, aside].spacing(SPACE_3).into(),
    }
}

/// Quantos lançamentos recentes cabem na coluna sem rolar; nunca menos de dois.
fn latest_room(area: Area, dues: Option<usize>, theme: EstudyTheme) -> usize {
    let above = dues.map_or(0.0, |count| {
        let count = f32::from(u16::try_from(count).unwrap_or(u16::MAX));
        PLACES + DUES + DUE * count
    });
    let free = area.height - HEADER - theme.fs(above);
    let mut room = 2_u8;
    while room < 12 && theme.fs(ENTRY) * f32::from(room + 1) <= free {
        room += 1;
    }
    room.into()
}

/// Antes do primeiro registro: o que fazer e quanto há hoje.
pub(super) fn view_first_steps(state: &FinanceState, area: Area, theme: EstudyTheme) -> View<'_> {
    let question = column![
        shaped_text(
            "Quanto dá para gastar até o fim do mês?",
            theme.fs(FONT_SIZE_2XL),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
        plain("Diga quanto você tem hoje e lance o que entra e o que sai.", theme),
        quiet(
            "No campo do topo, “Mercado 84,90” vale para hoje; “ontem”, “23/12”, “cartão” e “6x” também funcionam depois do valor.",
            theme,
        ),
        quiet(
            "“Aluguel 550 dia 10”, com Todo mês na ficha, vira conta a pagar.",
            theme,
        ),
        row![
            pill("Lançar", true, FinanceMessage::Add, theme),
            pill(
                "Dizer quanto tenho",
                false,
                FinanceMessage::EditBalance(MoneyPlace::Bank),
                theme,
            ),
        ]
        .spacing(SPACE_2),
    ]
    .spacing(SPACE_3);
    let question = container(question)
        .padding(INSET_BLOCK)
        .width(Length::Fill)
        .style(move |_| theme.card_style());
    let places = places_card(state, area.today, theme);
    match area.side() {
        Some(side) => row![question, container(places).width(Length::Fixed(side))]
            .spacing(SPACE_3)
            .into(),
        None => column![question, places].spacing(SPACE_3).into(),
    }
}

fn hero<'a>(
    state: &FinanceState,
    numbers: &MoneyMonth,
    (area, main): (Area, f32),
    theme: EstudyTheme,
) -> View<'a> {
    let running = state.months_back == 0;
    let free = numbers.free();
    let label = if running {
        "Livre até o fim do mês".to_string()
    } else {
        let month = month_name_pt(state.month(area.today).month());
        format!("Você terminou {month} com")
    };
    let note = if running {
        state.pace(free, area.today)
    } else {
        format!("Entrou {}", state.money(numbers.income))
    };
    let ink = if free < 0 && !state.hidden {
        theme.danger
    } else {
        theme.text_primary
    };
    let figure = column![
        quiet(label, theme),
        shaped_text(
            state.money(free),
            theme.fs(FONT_SIZE_DISPLAY),
            FONT_SERIF_MEDIUM,
            ink,
        ),
        quiet(note, theme),
    ];
    let free_name = if running { "Livre" } else { "Ficou" };
    let mut parts = vec![(numbers.out, CategoryColor::Terracotta, "Saiu")];
    if running {
        parts.push((numbers.to_pay(), CategoryColor::Ochre, "Vai sair"));
    }
    parts.push((free, CategoryColor::Sage, free_name));
    let shares: Vec<_> = parts
        .iter()
        .map(|(cents, color, _)| (*cents, *color))
        .collect();
    let mut names = Row::new().spacing(SPACE_5);
    for (cents, color, name) in parts {
        names = names.push(legend(
            color,
            format!("{name} {}", state.money(cents)),
            theme,
        ));
    }
    let picture = column![river(&shares, theme), names.wrap()]
        .spacing(SPACE_3)
        .width(Length::Fill);
    let body: View<'a> = if main >= PAIR_FROM {
        row![figure, picture]
            .spacing(SPACE_5 * 2.0)
            .align_y(Alignment::Center)
            .into()
    } else {
        column![figure, picture].spacing(SPACE_3).into()
    };
    container(body)
        .padding(INSET_BLOCK)
        .width(Length::Fill)
        .style(move |_| theme.card_style())
        .into()
}

fn middle(state: &FinanceState, (area, main): (Area, f32), theme: EstudyTheme) -> View<'_> {
    let month = state.month(area.today);
    let flow = view_flow(state.book.daily(month, area.today), theme);
    let mut first = column![limits_card(state, month, theme)].spacing(SPACE_3);
    let mut second = column![sheet(
        (Icon::TrendingUp, CategoryColor::Sage, "Saldo dia a dia"),
        None,
        flow,
        theme,
    )]
    .spacing(SPACE_3);
    if !state.book.goals.is_empty() {
        second = second.push(goals_card(state, theme));
    }
    let open = state.book.installments(area.today);
    if area.is_tall() || state.book.goals.is_empty() {
        first = first.push(history_card(state, month, theme));
        if !open.is_empty() {
            second = second.push(installments_card(state, &open, theme));
        }
    }
    if main >= PAIR_FROM {
        row![
            first.width(Length::FillPortion(20)),
            second.width(Length::FillPortion(22))
        ]
        .spacing(SPACE_3)
        .into()
    } else {
        column![first, second].spacing(SPACE_3).into()
    }
}

/// Uma barra por categoria com limite ou gasto; o clique mostra os lançamentos dela.
fn limits_card<'a>(state: &FinanceState, month: NaiveDate, theme: EstudyTheme) -> View<'a> {
    let mut list = column![].spacing(SPACE_1);
    let mut empty = true;
    for category in MoneyCategory::SPENDING {
        let spent = state.book.spent(category, month);
        let limit = state.book.limits.get(&category).copied().unwrap_or(0);
        if spent > 0 || limit > 0 {
            empty = false;
            list = list.push(limit_line(state, category, (spent, limit), theme));
        }
    }
    if empty {
        list = list.push(quiet("Os gastos do mês aparecem aqui, por assunto.", theme));
    }
    let title = if state.book.limits.is_empty() {
        "Para onde foi"
    } else {
        "Limites do mês"
    };
    sheet(
        (Icon::Target, CategoryColor::Coral, title),
        None,
        list,
        theme,
    )
}

fn limit_line<'a>(
    state: &FinanceState,
    category: MoneyCategory,
    (spent, limit): (i64, i64),
    theme: EstudyTheme,
) -> View<'a> {
    let over = limit > 0 && spent > limit;
    let said = if limit == 0 {
        state.money(spent)
    } else if over {
        format!("passou {}", state.money(spent - limit))
    } else {
        format!("restam {}", state.money(limit - spent))
    };
    let ink = if over { theme.danger } else { theme.text_muted };
    let color = if over {
        theme.danger
    } else {
        color_of(category).solid(theme)
    };
    let words = row![
        container(plain(category.label(), theme)).width(Length::Fill),
        shaped_text(
            said,
            theme.fs(estudy_ui_kit::FONT_SIZE_SM),
            estudy_ui_kit::FONT_SANS,
            ink
        ),
    ]
    .align_y(Alignment::Center);
    let mut facts = column![words].spacing(SPACE_1).width(Length::Fill);
    if limit > 0 {
        facts = facts.push(progress_track(ratio(spent, limit), color, theme));
    }
    let body = row![category_tile(category, theme), facts]
        .spacing(SPACE_3)
        .align_y(Alignment::Center);
    button(body)
        .on_press(FinanceMessage::Filter(Some(category)))
        .padding([SPACE_1, 0.0])
        .width(Length::Fill)
        .style(move |_, status| theme.subtle_button_style(status))
        .into()
}

fn goals_card(state: &FinanceState, theme: EstudyTheme) -> View<'_> {
    let goals = state.book.goals.iter().map(|goal| {
        let saved = state.book.saved(goal.id);
        let bar = progress(
            &goal.title,
            format!("{} de {}", state.money(saved), state.money(goal.target)),
            ratio(saved, goal.target),
            CategoryColor::Lavender,
            theme,
        );
        let note = goal_note(state, goal, saved);
        column![bar, quiet(note, theme)].spacing(SPACE_1).into()
    });
    let head = (Icon::Target, CategoryColor::Lavender, "Guardando");
    sheet(head, None, ruled(goals.collect(), theme), theme)
}

/// Ritmo da meta e quanto tempo falta nele.
pub(super) fn goal_note(state: &FinanceState, goal: &MoneyGoal, saved: i64) -> String {
    let missing = goal.target - saved;
    if missing <= 0 {
        return "Você chegou lá.".to_string();
    }
    let months = (missing + goal.monthly - 1) / goal.monthly.max(1);
    let time = if months == 1 {
        "falta 1 mês".to_string()
    } else {
        format!("faltam {months} meses")
    };
    format!("{} por mês, {time}", state.money(goal.monthly))
}

/// Nome, situação e barra.
pub(super) fn progress<'a>(
    title: &str,
    said: String,
    done: f32,
    category: CategoryColor,
    theme: EstudyTheme,
) -> View<'a> {
    let words = row![
        container(plain(title, theme)).width(Length::Fill),
        quiet(said, theme),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    column![words, progress_track(done, category.solid(theme), theme)]
        .spacing(SPACE_1)
        .into()
}

pub(super) fn installments_card<'a>(
    state: &FinanceState,
    open: &[Installments],
    theme: EstudyTheme,
) -> View<'a> {
    let items = open.iter().map(|item| {
        let said = format!(
            "{} de {}, {} por mês",
            item.done,
            item.total,
            state.money(item.cents)
        );
        let bar = progress(
            &item.title,
            said,
            ratio(item.done.into(), item.total.into()),
            CategoryColor::Slate,
            theme,
        );
        let end = format!("Termina em {}.", month_name_pt(item.last.month()));
        column![bar, quiet(end, theme)].spacing(SPACE_1).into()
    });
    let head = (Icon::CreditCard, CategoryColor::Slate, "Em parcelas");
    sheet(head, None, ruled(items.collect(), theme), theme)
}

fn history_card<'a>(state: &FinanceState, month: NaiveDate, theme: EstudyTheme) -> View<'a> {
    // Meses antes do primeiro registro não têm o que mostrar.
    let months: Vec<_> = state
        .book
        .history(month, HISTORY)
        .into_iter()
        .skip_while(|(at, income, spent)| *at != month && income + spent == 0)
        .collect();
    let top = months.iter().map(|(_, a, b)| *a.max(b)).max().unwrap_or(0);
    let mut line = Row::new().spacing(SPACE_2);
    for (at, income, spent) in months {
        let bars = row![
            bar(ratio(income, top), CategoryColor::Sage.solid(theme)),
            bar(ratio(spent, top), CategoryColor::Terracotta.solid(theme)),
        ]
        .spacing(SPACE_1)
        .align_y(Alignment::End);
        let name: String = month_name_pt(at.month()).chars().take(3).collect();
        let label = if at == month {
            plain(name, theme)
        } else {
            quiet(name, theme)
        };
        line = line.push(
            column![container(bars).align_bottom(Length::Fixed(BARS)), label]
                .spacing(SPACE_1)
                .align_x(Alignment::Center)
                .width(Length::Fill),
        );
    }
    let names = row![
        legend(CategoryColor::Sage, "entrou", theme),
        legend(CategoryColor::Terracotta, "gastou", theme),
    ]
    .spacing(SPACE_5);
    let head = (Icon::BarChart3, CategoryColor::Slate, "Mês a mês");
    sheet(head, None, column![names, line].spacing(SPACE_2), theme)
}

fn bar<'a>(share: f32, color: Color) -> View<'a> {
    container(Space::new())
        .width(Length::Fixed(18.0))
        .height(Length::Fixed((share * BARS).max(2.0)))
        .style(move |_| filled(color, RADIUS_CHIP))
        .into()
}

fn dues_card<'a>(state: &FinanceState, dues: &[MoneyDue], theme: EstudyTheme) -> View<'a> {
    let receiving = dues.iter().any(|due| due.category == MoneyCategory::Income);
    let title = if receiving {
        "A pagar e receber"
    } else {
        "Contas a pagar"
    };
    let head = (Icon::Calendar, CategoryColor::Ochre, title);
    if dues.is_empty() {
        let said = "Nada a pagar nem a receber até o fim do mês.";
        return sheet(head, None, quiet(said, theme), theme);
    }
    let rows = dues.iter().map(|due| {
        let month: String = month_name_pt(due.day.month()).chars().take(3).collect();
        let income = due.category == MoneyCategory::Income;
        let label = if income { "Recebi" } else { "Paguei" };
        let money = state.money(due.cents);
        let money = if income { format!("+{money}") } else { money };
        let words = column![plain(due.title.as_str(), theme), quiet(money, theme)];
        row![
            day_mark(due.day.day(), month, theme),
            words.width(Length::Fill),
            pill(label, false, FinanceMessage::Settle(due.kind), theme),
        ]
        .spacing(SPACE_3)
        .align_y(Alignment::Center)
        .into()
    });
    let until = dues.last().map(|due| month_end(due.day).day());
    let aside = until.map(|day| format!("{} até dia {day}", dues.len()));
    sheet(head, aside, ruled(rows.collect(), theme), theme)
}

/// Saldo de cada lugar; clicar corrige pelo que a pessoa vê no banco.
fn places_card(state: &FinanceState, today: NaiveDate, theme: EstudyTheme) -> View<'_> {
    let head = (Icon::Wallet, CategoryColor::Slate, "Onde está");
    let rows = MoneyPlace::ALL.map(|place| {
        let cents = state.book.balance(place, today);
        if place == MoneyPlace::Card {
            let title = format!("Fatura, vence dia {}", state.book.card_day);
            return row![
                icon_svg(Icon::CreditCard, 16.0, theme.text_muted),
                container(plain(title, theme)).width(Length::Fill),
                amount(state.money(-cents), theme.text_primary, theme),
            ]
            .spacing(SPACE_3)
            .align_y(Alignment::Center)
            .into();
        }
        match &state.balance {
            Some((editing, text)) if *editing == place => balance_field(place, text, theme),
            _ => balance_line(state, place, cents, theme),
        }
    });
    sheet(head, None, ruled(rows.into(), theme), theme)
}

fn balance_line<'a>(
    state: &FinanceState,
    place: MoneyPlace,
    cents: i64,
    theme: EstudyTheme,
) -> View<'a> {
    let icon = if place == MoneyPlace::Bank {
        Icon::Wallet
    } else {
        Icon::Coins
    };
    let mut body = row![
        icon_svg(icon, 16.0, theme.text_muted),
        container(plain(place.label(), theme)).width(Length::Fill),
        amount(state.money(cents), theme.text_primary, theme),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center);
    // Corrigir mostraria o valor que a pessoa escondeu.
    if !state.hidden {
        let edit = button(icon_svg(Icon::Pencil, 15.0, theme.text_muted))
            .on_press(FinanceMessage::EditBalance(place))
            .padding(SPACE_1)
            .style(move |_, status| theme.subtle_button_style(status));
        body = body.push(edit);
    }
    body.into()
}

fn balance_field(place: MoneyPlace, text: &str, theme: EstudyTheme) -> View<'_> {
    let field = text_input("0,00", text)
        .on_input(FinanceMessage::BalanceTyped)
        .on_submit(FinanceMessage::SaveBalance)
        .padding([SPACE_2, SPACE_3])
        .size(theme.fs(FONT_SIZE_BASE))
        .width(Length::Fill)
        .style(move |_, status| theme.soft_input_style(status));
    row![
        plain(place.label(), theme),
        field,
        pill("Salvar", true, FinanceMessage::SaveBalance, theme),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .into()
}

fn latest_card(
    state: &FinanceState,
    today: NaiveDate,
    room: usize,
    theme: EstudyTheme,
) -> View<'_> {
    let month = state.month(today);
    let lived = entries_of(state, month).filter(|entry| entry.day <= today);
    let rows: Vec<_> = lived
        .take(room)
        .map(|entry| {
            let money = state.money(entry.cents);
            let content = line(
                category_tile(entry.category, theme),
                &entry.title,
                Some(day_name(entry.day, today)),
                signed_amount(entry.category, &money, theme),
                theme,
            );
            button(content)
                .on_press(FinanceMessage::Select(entry.id))
                .padding(0)
                .width(Length::Fill)
                .style(move |_, status| theme.subtle_button_style(status))
                .into()
        })
        .collect();
    let head = (Icon::List, CategoryColor::Terracotta, "Últimos");
    if rows.is_empty() {
        return sheet(head, None, quiet("Nada lançado neste mês.", theme), theme);
    }
    let all = FinanceMessage::SetTab(FinanceTab::Ledger);
    let open = icon_button(Icon::ArrowUpRight, all, theme);
    linked_sheet(head, open, ruled(rows, theme), theme)
}

/// Lançamentos do mês, do mais novo ao mais antigo.
pub(super) fn entries_of(
    state: &FinanceState,
    month: NaiveDate,
) -> impl Iterator<Item = &MoneyEntry> {
    let same = move |day: NaiveDate| (day.year(), day.month()) == (month.year(), month.month());
    state
        .book
        .entries
        .iter()
        .filter(move |entry| same(entry.day))
}

/// `Hoje`, `Ontem` ou `21 dez`.
pub(super) fn day_name(day: NaiveDate, today: NaiveDate) -> String {
    if day == today {
        "Hoje".to_string()
    } else if day == today - Days::new(1) {
        "Ontem".to_string()
    } else {
        day_month(day)
    }
}
