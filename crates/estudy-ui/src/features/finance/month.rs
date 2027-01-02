//! Visão do mês: quanto está livre, limites, saldo por dia, contas e onde está o dinheiro.

use chrono::{Datelike, Days, NaiveDate};
use estudy_domain::{
    AccountKind, Installments, MoneyAccount, MoneyCategory, MoneyDue, MoneyEntry, MoneyMonth,
    MoneyPlace,
};
use estudy_ui_kit::widgets::{icon_svg, progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SIZE_2XL, FONT_SIZE_DISPLAY, FONT_SIZE_SM,
    INSET_BLOCK, INSET_CARD, Icon, RADIUS_CHIP, RADIUS_CONTROL, SPACE_1, SPACE_2, SPACE_3, SPACE_5,
    SPACE_6,
};
use iced::widget::{Row, Space, button, column, container, row};
use iced::{Alignment, Border, Color, Length};

use super::flow::{Marker, view_flow};
use super::own::{account_editor, goal_line, own};
use super::parts::{
    Piece, PieceKind, View, account_look, amount, card, category_tile, color_of, day_mark,
    icon_bar, icon_button, icon_for, icon_of, legend, line, linked_sheet, named_tile, pill, plain,
    quiet, ruled, sheet, signed_amount, tall_sheet, way_amount, way_ink,
};
use super::state::{FinanceMessage, FinanceState, FinanceTab, OwnMessage, ratio};
use super::view::Space as Area;
use crate::shared::cards::filled;
use crate::shared::hover::icon_tile;
use crate::shared::page::{spare_scroll, thin_scroll};
use crate::shared::{day_month, month_name_pt};

/// Colunas do mês a mês.
const HISTORY: u32 = 6;
const BARS: f32 = 104.0;
/// Alturas usadas para saber quantos lançamentos cabem: moldura dos lugares e cada um, moldura das
/// contas a pagar e cada uma, moldura dos últimos e cada lançamento.
const PLACES: f32 = 78.0;
const PLACE: f32 = 48.0;
const DUES: f32 = 78.0;
const DUE: f32 = 54.0;
const LATEST: f32 = 66.0;
const ENTRY: f32 = 55.0;
/// Menor altura em que o mês cabe sem rolar.
const FITS: f32 = 560.0;
/// Altura do saldo quando a página rola.
const FLOW: f32 = 190.0;
/// Largura do número grande e da legenda das faixas.
const FIGURE: f32 = 256.0;
const NAMES: f32 = 112.0;
/// Quantas entradas e contas grandes são marcadas no saldo, e a partir de quanto.
const MARKERS: usize = 4;
const MARKED_FROM: i64 = 20_000;
/// A partir de quantos assuntos os limites se espalham pela altura.
const SPREAD_FROM: usize = 5;
/// Abaixo disto os blocos do meio ficam um sob o outro.
const PAIR_FROM: f32 = 620.0;

pub(super) fn view_month(state: &FinanceState, area: Area, theme: EstudyTheme) -> View<'_> {
    let numbers = state.book.month(state.month(area.today), area.today);
    let side = area.side();
    let main = area.width - side.unwrap_or(0.0);
    // Com altura para tudo, os cartões preenchem a tela; sem ela, a página rola.
    let fits = side.is_some() && area.body() >= theme.fs(FITS);
    let left = column![
        hero(state, &numbers, (area, main), theme),
        middle(state, (area, main), fits, theme),
    ]
    .spacing(SPACE_3);
    let mut aside = column![].spacing(SPACE_3);
    // O cadastro da conta fica no alto da coluna, no lugar do que não cabe junto dele.
    let editing = state.account_edit.as_ref();
    if let Some(edit) = editing {
        aside = aside.push(account_editor(edit, theme));
    } else if state.months_back == 0 {
        aside = aside.push(dues_card(state, &numbers.dues, area.today, theme));
    }
    if state.months_back == 0 {
        aside = aside.push(places_card(state, area.today, theme));
    }
    let above = (state.months_back == 0).then_some((numbers.dues.len(), state.book.accounts.len()));
    let room = if editing.is_some() {
        0
    } else {
        latest_room(area, above, theme)
    };
    let Some(side) = side else {
        aside = aside.push(latest_card(state, area.today, (4, false), theme));
        return thin_scroll(column![left, aside].spacing(SPACE_3), theme);
    };
    let aside: View<'_> = if room > 0 {
        aside
            .push(latest_card(state, area.today, (room, fits), theme))
            .into()
    } else if fits {
        spare_scroll(aside, theme)
    } else {
        aside.into()
    };
    let page = row![
        left.width(Length::Fill),
        container(aside).width(Length::Fixed(side))
    ]
    .spacing(SPACE_3);
    if fits {
        page.height(Length::Fill).into()
    } else {
        thin_scroll(page, theme)
    }
}

/// Quantos lançamentos recentes cabem na coluna sem rolar.
fn latest_room(area: Area, above: Option<(usize, usize)>, theme: EstudyTheme) -> usize {
    let lines = |count: usize| f32::from(u16::try_from(count.max(1)).unwrap_or(u16::MAX));
    let above = above.map_or(0.0, |(dues, accounts)| {
        PLACES + PLACE * lines(accounts) + DUES + DUE * lines(dues)
    });
    let free = area.body() - theme.fs(above + LATEST);
    let mut room = 0_u8;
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
            theme.title_size(FONT_SIZE_2XL),
            theme.title_font(),
            theme.text_primary,
        ),
        quiet(
            "No campo do topo, “Mercado 84,90” vale para hoje; “ontem”, “23/12”, “cartão” e “6x” também funcionam depois do valor.",
            theme,
        ),
        first_step(
            (Icon::Wallet, CategoryColor::Slate),
            ("Quanto você tem hoje", "O saldo da conta e o dinheiro na carteira."),
            own(OwnMessage::Account(Some(MoneyPlace::Bank))),
            theme,
        ),
        first_step(
            (Icon::Briefcase, CategoryColor::Sage),
            ("O que entra", "Salário, bolsa, estágio: uma vez ou todo mês, inteiro ou em duas partes."),
            FinanceMessage::New(true),
            theme,
        ),
        first_step(
            (Icon::ShoppingCart, CategoryColor::Terracotta),
            ("O que sai", "Mercado, passagem, aluguel: hoje, todo mês ou em parcelas."),
            FinanceMessage::New(false),
            theme,
        ),
    ]
    .spacing(SPACE_3);
    let question = container(question)
        .padding(INSET_BLOCK)
        .width(Length::Fill)
        .style(move |_| theme.card_style());
    let places = match &state.account_edit {
        Some(edit) => column![
            account_editor(edit, theme),
            places_card(state, area.today, theme)
        ]
        .spacing(SPACE_3)
        .into(),
        None => places_card(state, area.today, theme),
    };
    match area.side() {
        Some(side) => row![question, container(places).width(Length::Fixed(side))]
            .spacing(SPACE_3)
            .into(),
        None => column![question, places].spacing(SPACE_3).into(),
    }
}

/// Caminho para o primeiro registro: emblema, nome e o que cabe ali.
fn first_step<'a>(
    (icon, color): (Icon, CategoryColor),
    (title, detail): (&'a str, &str),
    message: FinanceMessage,
    theme: EstudyTheme,
) -> View<'a> {
    let emblem = icon_tile(icon, color, 34.0, theme);
    let open = icon_svg(Icon::ChevronRight, 16.0, theme.text_muted);
    button(line(emblem, title, Some(detail.to_string()), open, theme))
        .on_press(message)
        .padding(INSET_CARD)
        .width(Length::Fill)
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let paint = if hovered {
                theme.card_hover
            } else {
                theme.surface_soft
            };
            button::Style {
                background: Some(paint.into()),
                border: Border {
                    radius: RADIUS_CONTROL.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            }
        })
        .into()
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
    let waiting = numbers.to_receive();
    let note = if !running {
        format!("Gastou {}", state.money(numbers.out))
    } else if waiting > 0 {
        // De onde sai o número grande: o que há, o que entra e o que se paga.
        format!(
            "{} hoje\n+ {} a receber\n− {} a pagar",
            state.money(numbers.in_hand()),
            state.money(waiting),
            state.money(numbers.to_pay())
        )
    } else {
        state.pace(free, area.today)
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
            theme.title_size(FONT_SIZE_DISPLAY),
            theme.title_font(),
            ink,
        ),
        quiet(note, theme),
    ];
    let paired = main >= PAIR_FROM;
    let taken = if paired { FIGURE + SPACE_6 } else { 0.0 };
    let room = main - taken - NAMES - 30.0 - SPACE_3 * 2.0 - INSET_BLOCK * 2.0;
    let bars = both_ways(state, numbers, area.today, room, theme);
    let body: View<'a> = if paired {
        row![figure.width(Length::Fixed(theme.fs(FIGURE))), bars]
            .spacing(SPACE_6)
            .align_y(Alignment::Center)
            .into()
    } else {
        column![figure, bars].spacing(SPACE_3).into()
    };
    card(body, theme)
}

/// O que entra e o que sai, na mesma escala; listrado é o que ainda falta.
fn both_ways<'a>(
    state: &FinanceState,
    numbers: &MoneyMonth,
    today: NaiveDate,
    width: f32,
    theme: EstudyTheme,
) -> View<'a> {
    let month = state.month(today);
    let piece = |cents, color, icon, name: &str, kind| Piece {
        cents,
        color,
        icon,
        said: format!("{name}: {}", state.money(cents)),
        kind,
    };
    let done = PieceKind::Done;
    let mut incoming = vec![piece(
        numbers.opening,
        CategoryColor::Slate,
        Icon::Wallet,
        "Veio do mês anterior",
        PieceKind::Before,
    )];
    let lived: Vec<_> = entries_of(state, month)
        .filter(|entry| entry.day <= today && !state.book.is_card(entry.place))
        .collect();
    let came = lived.iter().rev().filter(|e| e.category.is_income());
    incoming.extend(came.map(|entry| {
        let icon = icon_for(&state.book, &entry.title, entry.category);
        piece(
            entry.cents,
            color_of(&state.book, entry.category),
            icon,
            &entry.title,
            done,
        )
    }));
    let waiting = |cents, color, icon, name| piece(cents, color, icon, name, PieceKind::Waiting);
    let to_come = (numbers.to_receive(), numbers.to_pay());
    incoming.push(waiting(
        to_come.0,
        CategoryColor::Sage,
        Icon::Calendar,
        "Falta entrar",
    ));
    let paid = state
        .book
        .spending()
        .into_iter()
        .chain([MoneyCategory::CardBill, MoneyCategory::Savings]);
    let mut outgoing: Vec<_> = paid
        .map(|category| {
            let of = lived.iter().filter(|entry| entry.category == category);
            let cents = of.map(|entry| entry.cents).sum();
            let (color, icon) = (
                color_of(&state.book, category),
                icon_of(&state.book, category),
            );
            piece(cents, color, icon, state.book.category_name(category), done)
        })
        .collect();
    outgoing.sort_by_key(|piece| -piece.cents);
    outgoing.push(waiting(
        to_come.1,
        CategoryColor::Terracotta,
        Icon::Calendar,
        "Falta sair",
    ));
    let sum = |pieces: &[Piece]| pieces.iter().map(|piece| piece.cents.max(0)).sum::<i64>();
    let top = sum(&incoming).max(sum(&outgoing)).max(1);
    let way = |(icon, color, income), name, cents, pieces| {
        let words = column![
            quiet(name, theme),
            amount(state.money(cents), way_ink(income, theme), theme)
        ];
        row![
            icon_tile(icon, color, 30.0, theme),
            words.width(Length::Fixed(theme.fs(NAMES))),
            icon_bar(pieces, top, width, theme),
        ]
        .spacing(SPACE_3)
        .align_y(Alignment::Center)
    };
    let goes = numbers.out + to_come.1;
    let (comes_in, goes_out) = if state.months_back == 0 {
        ("Entra", "Sai")
    } else {
        ("Entrou", "Saiu")
    };
    column![
        way(
            (Icon::ArrowDown, CategoryColor::Sage, true),
            comes_in,
            numbers.income + to_come.0,
            incoming
        ),
        way(
            (Icon::ArrowUp, CategoryColor::Terracotta, false),
            goes_out,
            goes,
            outgoing
        ),
    ]
    .spacing(SPACE_2)
    .width(Length::Fill)
    .into()
}

fn middle(
    state: &FinanceState,
    (area, main): (Area, f32),
    fits: bool,
    theme: EstudyTheme,
) -> View<'_> {
    let month = state.month(area.today);
    let paired = main >= PAIR_FROM;
    let tall = fits && paired;
    let mut first = column![limits_card(state, (month, area.today), tall, theme)].spacing(SPACE_3);
    let mut second = column![flow_card(state, month, (area.today, tall), theme)].spacing(SPACE_3);
    if !state.book.goals.is_empty() {
        second = second.push(goals_card(state, area.today, theme));
    }
    if area.is_tall() || !fits {
        first = first.push(history_card(state, month, theme));
        let open = state.book.installments(area.today);
        if !open.is_empty() {
            second = second.push(installments_card(state, &open, theme));
        }
    }
    if paired {
        let pair = row![
            first.width(Length::FillPortion(20)),
            second.width(Length::FillPortion(22))
        ]
        .spacing(SPACE_3);
        if tall {
            pair.height(Length::Fill).into()
        } else {
            pair.into()
        }
    } else {
        column![first, second].spacing(SPACE_3).into()
    }
}

fn flow_card<'a>(
    state: &FinanceState,
    month: NaiveDate,
    (today, tall): (NaiveDate, bool),
    theme: EstudyTheme,
) -> View<'a> {
    let head = (Icon::TrendingUp, CategoryColor::Slate, "Saldo dia a dia");
    let height = if tall {
        Length::Fill
    } else {
        Length::Fixed(FLOW)
    };
    let markers = markers(state, month, today);
    let flow = view_flow(state.book.daily(month, today), markers, height, theme);
    if tall {
        tall_sheet(head, None, flow, theme)
    } else {
        sheet(head, None, flow, theme)
    }
}

/// As maiores mudanças do mês, vividas ou previstas.
fn markers(state: &FinanceState, month: NaiveDate, today: NaiveDate) -> Vec<Marker> {
    let lived = entries_of(state, month)
        .filter(|entry| entry.day <= today && !state.book.is_card(entry.place))
        .map(|entry| (entry.day, entry.cents, &entry.title, entry.category));
    let dues = if state.months_back == 0 {
        state.book.dues(today)
    } else {
        Vec::new()
    };
    let ahead = dues
        .iter()
        .map(|due| (due.day.max(today), due.cents, &due.title, due.category));
    let mut big: Vec<_> = lived
        .chain(ahead)
        .filter(|(_, cents, _, _)| *cents >= MARKED_FROM)
        .collect();
    big.sort_by_key(|(_, cents, _, _)| -cents);
    big.truncate(MARKERS);
    big.sort_by_key(|(day, _, _, _)| *day);
    let marker = |(day, _, title, category): (NaiveDate, i64, &String, MoneyCategory)| Marker {
        at: usize::try_from(day.day0()).unwrap_or(0),
        icon: icon_for(&state.book, title, category),
        color: color_of(&state.book, category),
    };
    big.into_iter().map(marker).collect()
}

/// Uma barra por categoria com limite ou gasto; o clique mostra os lançamentos dela.
fn limits_card<'a>(
    state: &FinanceState,
    (month, today): (NaiveDate, NaiveDate),
    tall: bool,
    theme: EstudyTheme,
) -> View<'a> {
    let used = state.book.spending().into_iter().map(|category| {
        let spent = state.book.spent(category, month);
        let limit = state.book.limits.get(&category).copied().unwrap_or(0);
        let planned = if state.months_back == 0 {
            state.book.planned(category, today)
        } else {
            0
        };
        (category, [spent, planned, limit])
    });
    let used: Vec<_> = used
        .filter(|(_, cents)| cents.iter().sum::<i64>() > 0)
        .collect();
    // Poucas linhas espalhadas pareceriam soltas; elas ficam juntas no alto.
    let spread = tall && used.len() >= SPREAD_FROM;
    let mut list = column![].spacing(SPACE_1);
    if used.is_empty() {
        list = list.push(quiet("Os gastos do mês aparecem aqui, por tema.", theme));
    }
    for (category, cents) in used {
        let line = limit_line(state, category, cents, theme);
        list = list.push(if spread {
            container(line).center_y(Length::Fill).into()
        } else {
            line
        });
    }
    let title = if state.book.limits.is_empty() {
        "Para onde foi"
    } else {
        "Limites do mês"
    };
    let head = (Icon::Target, CategoryColor::Coral, title);
    if tall {
        tall_sheet(head, None, list, theme)
    } else {
        sheet(head, None, list, theme)
    }
}

fn limit_line<'a>(
    state: &FinanceState,
    category: MoneyCategory,
    [spent, planned, limit]: [i64; 3],
    theme: EstudyTheme,
) -> View<'a> {
    // Passar do limite com uma conta já marcada é aviso para agora, não para o dia dela.
    let over = limit > 0 && spent + planned > limit;
    let said = if limit == 0 {
        state.money(spent)
    } else {
        format!("{} de {}", state.money(spent), state.money(limit))
    };
    let ink = if over { theme.danger } else { theme.text_muted };
    let color = if over {
        theme.danger
    } else {
        color_of(&state.book, category).solid(theme)
    };
    let mut words =
        row![container(plain(state.book.category_name(category), theme)).width(Length::Fill)];
    if planned > 0 {
        words = words.push(quiet(format!("+ {} a pagar", state.money(planned)), theme));
    }
    let words = words
        .push(shaped_text(said, theme.fs(FONT_SIZE_SM), FONT_SANS, ink))
        .spacing(SPACE_3)
        .align_y(Alignment::Center);
    let mut facts = column![words].spacing(SPACE_1).width(Length::Fill);
    if limit > 0 {
        facts = facts.push(progress_track(ratio(spent, limit), color, theme));
    }
    let body = row![category_tile(&state.book, category, theme), facts]
        .spacing(SPACE_3)
        .align_y(Alignment::Center);
    button(body)
        .on_press(FinanceMessage::Filter(Some(category)))
        .padding([SPACE_1, 0.0])
        .width(Length::Fill)
        .style(move |_, status| theme.subtle_button_style(status))
        .into()
}

fn goals_card(state: &FinanceState, today: NaiveDate, theme: EstudyTheme) -> View<'_> {
    let goals = state.book.goals.iter();
    let goals = goals.map(|goal| goal_line(state, goal, today, theme));
    let head = (Icon::PiggyBank, CategoryColor::Lavender, "Guardando");
    sheet(head, None, ruled(goals.collect(), theme), theme)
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
        let icon = icon_for(&state.book, &item.title, MoneyCategory::CardBill);
        let tile = icon_tile(icon, CategoryColor::Slate, 30.0, theme);
        let end = format!("Termina em {}.", month_name_pt(item.last.month()));
        let facts = column![bar, quiet(end, theme)].spacing(SPACE_1);
        let face = row![tile, facts]
            .spacing(SPACE_3)
            .align_y(Alignment::Center);
        button(face)
            .on_press(FinanceMessage::Select(item.entry))
            .padding(0)
            .style(move |_, status| theme.subtle_button_style(status))
            .into()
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
        legend(CategoryColor::Sage, "Entrou", theme),
        legend(CategoryColor::Terracotta, "Saiu", theme),
    ]
    .spacing(SPACE_5);
    let head = (Icon::BarChart3, CategoryColor::Slate, "Entrou e saiu");
    linked_sheet(head, names.into(), line, theme)
}

fn bar<'a>(share: f32, color: Color) -> View<'a> {
    container(Space::new())
        .width(Length::Fixed(18.0))
        .height(Length::Fixed((share * BARS).max(2.0)))
        .style(move |_| filled(color, RADIUS_CHIP))
        .into()
}

fn dues_card<'a>(
    state: &FinanceState,
    dues: &[MoneyDue],
    today: NaiveDate,
    theme: EstudyTheme,
) -> View<'a> {
    let head = (Icon::Calendar, CategoryColor::Ochre, "Próximos dias");
    if dues.is_empty() {
        return sheet(head, None, quiet("Nada mais para este mês.", theme), theme);
    }
    let rows = dues.iter().map(|due| {
        let month: String = month_name_pt(due.day.month()).chars().take(3).collect();
        let income = due.category.is_income();
        let label = if income { "Recebi" } else { "Paguei" };
        let money = state.money(due.cents);
        let money = way_amount(income, &money, theme);
        let money: View<'_> =
            if state.book.is_card(due.place) && due.category != MoneyCategory::CardBill {
                row![money, quiet("no cartão", theme)]
                    .spacing(SPACE_2)
                    .into()
            } else {
                money
            };
        let late = due.day < today;
        let words = column![plain(due.title.as_str(), theme), money].width(Length::Fill);
        row![
            day_mark(due.day.day(), month, late, theme),
            named_tile(&state.book, &due.title, due.category, theme),
            words,
            pill(label, false, FinanceMessage::Settle(due.kind), theme),
        ]
        .spacing(SPACE_3)
        .align_y(Alignment::Center)
        .into()
    });
    sheet(head, None, ruled(rows.collect(), theme), theme)
}

/// Saldo de cada conta; o lápis muda o nome e corrige pelo que a pessoa vê no banco.
fn places_card(state: &FinanceState, today: NaiveDate, theme: EstudyTheme) -> View<'_> {
    let head = (Icon::Wallet, CategoryColor::Slate, "Onde está");
    let rows = state.book.accounts.iter();
    let rows = rows.map(|account| account_line(state, account, today, theme));
    let add = pill("Nova conta", false, own(OwnMessage::Account(None)), theme);
    linked_sheet(head, add, ruled(rows.collect(), theme), theme)
}

fn account_line<'a>(
    state: &FinanceState,
    account: &'a MoneyAccount,
    today: NaiveDate,
    theme: EstudyTheme,
) -> View<'a> {
    let (icon, color) = account_look(account.kind);
    let cents = state.book.balance(account.place, today);
    let ink = if cents < 0 && !state.hidden {
        theme.danger
    } else {
        theme.text_primary
    };
    let mut name = column![plain(account.name.as_str(), theme)];
    if account.kind == AccountKind::Card {
        name = name.push(quiet(format!("vence dia {}", account.card_day), theme));
    }
    let mut body = row![
        icon_tile(icon, color, 30.0, theme),
        container(name).width(Length::Fill).clip(true),
        amount(state.money(cents), ink, theme),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center);
    // Corrigir mostraria o valor que a pessoa escondeu.
    if !state.hidden {
        let open = own(OwnMessage::Account(Some(account.place)));
        let edit = button(icon_svg(Icon::Pencil, 15.0, theme.text_muted))
            .on_press(open)
            .padding(SPACE_1)
            .style(move |_, status| theme.subtle_button_style(status));
        body = body.push(edit);
    }
    body.into()
}

fn latest_card(
    state: &FinanceState,
    today: NaiveDate,
    (room, tall): (usize, bool),
    theme: EstudyTheme,
) -> View<'_> {
    let month = state.month(today);
    let lived = entries_of(state, month).filter(|entry| entry.day <= today);
    let rows: Vec<_> = lived
        .take(room)
        .map(|entry| {
            let money = state.money(entry.cents);
            let content = line(
                named_tile(&state.book, &entry.title, entry.category, theme),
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
    if tall {
        tall_sheet(head, Some(open), ruled(rows, theme), theme)
    } else {
        linked_sheet(head, open, ruled(rows, theme), theme)
    }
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
