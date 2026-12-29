//! Lançamentos do mês por dia, com a ficha de um deles ao lado.

use chrono::{Days, NaiveDate};
use estudy_domain::{MoneyCategory, MoneyEntry, MoneyPlace, format_cents, parse_cents};
use estudy_ui_kit::widgets::{hairline_divider, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_MEDIUM, FONT_SIZE_BASE, FONT_SIZE_SM, FONT_SIZE_XS,
    INSET_BLOCK, Icon, RADIUS_CONTROL, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{Row, button, column, container, row, space, text, text_input};
use iced::{Alignment, Border, Color, Length};

use super::month::{day_name, entries_of};
use super::parts::{
    View, amount, capsule, card, category_tile, color_of, icon_button, icon_for, icon_of, labeled,
    line, linked_sheet, named_tile, pill, plain, quiet, sheet, signed_amount, slices_editor,
    value_field, wide_switch,
};
use super::state::{Draft, FinanceMessage, FinanceState, Repeat, SliceChange, When};
use super::view::Space as Area;
use crate::shared::cards::choice_pill;
use crate::shared::page::{spare_scroll, thin_scroll};

const DIRECTIONS: [(bool, &str); 2] = [(false, "Saiu"), (true, "Entrou")];
const DAYS: [(When, &str); 3] = [
    (When::Today, "Hoje"),
    (When::Yesterday, "Ontem"),
    (When::Other, "Outro dia"),
];
const SPLITS: [(bool, &str); 2] = [(false, "De uma vez"), (true, "Em duas partes")];
const REPEATS: [(Repeat, &str); 3] = [
    (Repeat::Once, "Não"),
    (Repeat::Monthly, "Todo mês"),
    (Repeat::Parts, "Parcelas"),
];
const PLACES: [(MoneyPlace, &str); 3] = [
    (MoneyPlace::Bank, "Conta"),
    (MoneyPlace::Cash, "Dinheiro"),
    (MoneyPlace::Card, "Cartão"),
];
/// Coluna do valor na lista.
const MONEY: f32 = 116.0;
/// Assuntos por linha na ficha.
const COLUMNS: usize = 4;
/// Sugestões na ficha vazia, com o que foi lançado nos últimos dias.
const SUGGESTIONS: usize = 3;
const SUGGEST_FROM: u64 = 75;

pub(super) fn view_ledger(state: &FinanceState, area: Area, theme: EstudyTheme) -> View<'_> {
    let list = list(state, area.today, theme);
    let mut aside = column![].spacing(SPACE_3);
    if let Some(draft) = &state.draft {
        aside = aside.push(form(state, draft, area.today, theme));
    }
    // Em telas baixas a ficha ocupa a coluna sozinha.
    if state.draft.is_none() || area.is_tall() {
        aside = aside.push(summary(state, area.today, theme));
    }
    let sheet = |content| {
        container(content)
            .padding(INSET_BLOCK)
            .width(Length::Fill)
            .style(move |_| theme.card_style())
    };
    match area.side() {
        Some(side) => row![
            sheet(thin_scroll(list, theme)).height(Length::Fill),
            container(spare_scroll(aside, theme)).width(Length::Fixed(side)),
        ]
        .spacing(SPACE_3)
        .into(),
        None => thin_scroll(column![aside, sheet(list)].spacing(SPACE_3), theme),
    }
}

fn list(state: &FinanceState, today: NaiveDate, theme: EstudyTheme) -> View<'_> {
    let mut body = column![filters(state, theme)].spacing(SPACE_2);
    let wanted = |entry: &&MoneyEntry| {
        let belongs = |only| entry.category.belongs_to(only);
        state.filter.is_none_or(belongs)
    };
    let shown: Vec<_> = entries_of(state, state.month(today))
        .filter(wanted)
        .collect();
    for group in shown.chunk_by(|one, other| one.day == other.day) {
        body = body
            .push(hairline_divider(theme))
            .push(day_group(state, group, today, theme));
    }
    if shown.is_empty() {
        let said = match state.filter {
            Some(category) => format!("Nada de {} neste mês.", filter_name(category)),
            None => "Nada lançado neste mês. Escreva “Mercado 84,90” no campo do topo.".to_string(),
        };
        body = body.push(quiet(said, theme));
    }
    body.into()
}

/// O dia, a soma dele quando há mais de um lançamento e as linhas.
fn day_group<'a>(
    state: &'a FinanceState,
    entries: &[&'a MoneyEntry],
    today: NaiveDate,
    theme: EstudyTheme,
) -> View<'a> {
    let Some(first) = entries.first() else {
        return space().into();
    };
    let mut head = row![quiet(day_name(first.day, today), theme)].spacing(SPACE_3);
    head = head.push(space().width(Length::Fill));
    if entries.len() > 1 {
        let sum = |income: bool| -> i64 {
            let same = entries.iter().filter(|e| e.category.is_income() == income);
            same.map(|entry| entry.cents).sum()
        };
        let (came, went) = (sum(true), sum(false));
        head = head.push((came > 0).then(|| quiet(format!("+{}", state.money(came)), theme)));
        head = head.push((went > 0).then(|| quiet(format!("−{}", state.money(went)), theme)));
    }
    let head = container(head).padding([0.0, SPACE_3]);
    let lines = entries.iter().map(|entry| entry_line(state, entry, theme));
    column![head].extend(lines).into()
}

/// `Income` filtra todas as entradas, não só as sem tipo.
fn filter_name(category: MoneyCategory) -> &'static str {
    if category == MoneyCategory::Income {
        "Entradas"
    } else {
        category.label()
    }
}

fn filters<'a>(state: &FinanceState, theme: EstudyTheme) -> View<'a> {
    let mut chips = row![choice_pill(
        "Tudo",
        state.filter.is_none(),
        FinanceMessage::Filter(None),
        theme
    )]
    .spacing(SPACE_1)
    .align_y(Alignment::Center);
    for category in [MoneyCategory::Income]
        .into_iter()
        .chain(MoneyCategory::SPENDING)
    {
        chips = chips.push(category_chip(
            category,
            state.filter == Some(category),
            FinanceMessage::Filter(Some(category)),
            theme,
        ));
    }
    chips.wrap().vertical_spacing(SPACE_1).into()
}

/// Assunto na cor dele; contornado quando escolhido.
fn category_chip<'a>(
    category: MoneyCategory,
    active: bool,
    message: FinanceMessage,
    theme: EstudyTheme,
) -> View<'a> {
    let (icon, color) = if category == MoneyCategory::Income {
        (Icon::ArrowDown, CategoryColor::Sage)
    } else {
        (icon_of(category), color_of(category))
    };
    let ink = color.solid(theme);
    let size = theme.fs(FONT_SIZE_SM);
    let label = row![
        icon_svg(icon, 14.0, ink),
        shaped_text(filter_name(category), size, FONT_SANS_MEDIUM, ink),
    ]
    .spacing(SPACE_1)
    .align_y(Alignment::Center);
    button(label)
        .on_press(message)
        .padding([SPACE_1, SPACE_2 + 2.0])
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(color.chip(theme).into()),
                border: Border {
                    color: if active || hovered {
                        color.solid(theme)
                    } else {
                        color.chip(theme)
                    },
                    width: 1.5,
                    radius: RADIUS_PILL.into(),
                },
                ..button::Style::default()
            }
        })
        .into()
}

fn entry_line<'a>(state: &'a FinanceState, entry: &'a MoneyEntry, theme: EstudyTheme) -> View<'a> {
    let chosen = state.draft.as_ref().is_some_and(|d| d.id == Some(entry.id));
    let detail = match entry.part {
        Some((at, total)) => format!("{}, parcela {at} de {total}", entry.category.label()),
        None => slice_name(state, entry).unwrap_or_else(|| entry.category.label().to_string()),
    };
    let money = state.money(entry.cents);
    let money = signed_amount(entry.category, &money, theme);
    let end = row![
        quiet(entry.place.label(), theme),
        container(money).align_right(Length::Fixed(theme.fs(MONEY))),
    ]
    .align_y(Alignment::Center);
    let tile = named_tile(&entry.title, entry.category, theme);
    let content = line(tile, &entry.title, Some(detail), end, theme);
    button(content)
        .on_press(FinanceMessage::Select(entry.id))
        .padding([SPACE_1 + 2.0, SPACE_3])
        .width(Length::Fill)
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: (chosen || hovered).then(|| theme.surface_soft.into()),
                border: Border {
                    radius: RADIUS_CONTROL.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            }
        })
        .into()
}

/// `1ª parte, 40%`, quando a conta cai em mais de um dia.
fn slice_name(state: &FinanceState, entry: &MoneyEntry) -> Option<String> {
    let (_, slice) = entry.due?;
    let slices = state.plan(entry.group?)?.slices();
    let part = slices.get(usize::from(slice).checked_sub(1)?)?;
    (slices.len() > 1).then(|| format!("{slice}ª parte, {}%", part.percent))
}

fn form<'a>(
    state: &'a FinanceState,
    draft: &'a Draft,
    today: NaiveDate,
    theme: EstudyTheme,
) -> View<'a> {
    let known = draft.id.and_then(|id| state.entry(id));
    let income = draft.category.is_income();
    let special = matches!(
        draft.category,
        MoneyCategory::CardBill | MoneyCategory::Savings
    );
    // O valor escondido também não aparece na ficha; o gravado continua valendo.
    let value: View<'a> = if state.hidden && known.is_some() {
        container(plain(state.money(0), theme))
            .padding([SPACE_2, SPACE_3])
            .into()
    } else {
        let save = FinanceMessage::SaveDraft;
        value_field(&draft.value, FinanceMessage::DraftValue, save, theme)
    };
    let mut body = column![].spacing(SPACE_2 + 2.0);
    if !special {
        let turn = FinanceMessage::DraftIncome;
        body = body.push(wide_switch(&DIRECTIONS, income, turn, theme));
    }
    let hint = if income { "Salário" } else { "Mercado" };
    let mut title =
        column![field(hint, &draft.title, FinanceMessage::DraftTitle, theme)].spacing(SPACE_2);
    if draft.title.is_empty() && known.is_none() {
        title = title.push(suggestions(state, income, today, theme));
    }
    let asked = if draft.repeat == Repeat::Parts {
        "Quanto, no total"
    } else {
        "Quanto"
    };
    body = body
        .push(labeled(asked, value, theme))
        .push(labeled("O que foi", title, theme));
    if !special {
        body = body.push(categories(draft, theme));
    }
    let monthly = draft.repeat == Repeat::Monthly;
    if !monthly {
        body = body.push(labeled("Quando", when(draft, theme), theme));
    }
    // Salário quase sempre cai na conta: a escolha some para a ficha caber na tela.
    let usual_place = income && monthly && draft.place == MoneyPlace::Bank;
    if !special && !usual_place {
        let places = if income { &PLACES[..2] } else { &PLACES[..] };
        let name = if income { "Entrou em" } else { "Saiu de" };
        let choice = wide_switch(places, draft.place, FinanceMessage::DraftPlace, theme);
        body = body.push(labeled(name, choice, theme));
    }
    if !special && known.is_none_or(|entry| entry.group.is_none()) {
        body = body.push(labeled("Repete", repeat(state, draft, theme), theme));
    }
    if let Some(problem) = draft.problem {
        let size = theme.fs(FONT_SIZE_SM);
        body = body.push(shaped_text(problem, size, FONT_SANS_MEDIUM, theme.danger));
    }
    card(body.push(actions(known, theme)), theme)
}

/// O que a pessoa costuma lançar, com o valor da última vez.
fn suggestions<'a>(
    state: &FinanceState,
    income: bool,
    today: NaiveDate,
    theme: EstudyTheme,
) -> View<'a> {
    let since = today - Days::new(SUGGEST_FROM);
    let mut chips = Row::new().spacing(SPACE_1);
    for entry in state.book.usual(income, since, SUGGESTIONS) {
        let icon = icon_for(&entry.title, entry.category);
        let said = format!("{} {}", entry.title, format_cents(entry.cents));
        let said = if state.hidden {
            entry.title.clone()
        } else {
            said
        };
        let size = theme.fs(FONT_SIZE_XS);
        let face = row![
            icon_svg(icon, 13.0, theme.text_muted),
            shaped_text(said, size, FONT_SANS_MEDIUM, theme.text_primary),
        ]
        .spacing(SPACE_1)
        .align_y(Alignment::Center);
        chips = chips.push(
            button(face)
                .on_press(FinanceMessage::Suggest(entry.id))
                .padding([SPACE_1, SPACE_2 + 2.0])
                .style(move |_, status| theme.pill_button_style(false, status)),
        );
    }
    chips.wrap().vertical_spacing(SPACE_1).into()
}

fn when(draft: &Draft, theme: EstudyTheme) -> View<'_> {
    let mut lines = column![wide_switch(
        &DAYS,
        draft.when,
        FinanceMessage::DraftWhen,
        theme
    )]
    .spacing(SPACE_2);
    if draft.when == When::Other {
        let day = field("23/12", &draft.day, FinanceMessage::DraftDay, theme);
        lines = lines.push(day);
    }
    lines.into()
}

fn actions<'a>(known: Option<&MoneyEntry>, theme: EstudyTheme) -> View<'a> {
    let mut line = row![].spacing(SPACE_2).align_y(Alignment::Center);
    if let Some(entry) = known {
        let label = match entry.part {
            Some((at, total)) if at < total => "Apagar esta e as próximas",
            _ => "Apagar",
        };
        line = line.push(pill(label, false, FinanceMessage::DeleteDraft, theme));
    } else {
        line = line.push(pill("Cancelar", false, FinanceMessage::CloseDraft, theme));
    }
    line.push(space().width(Length::Fill))
        .push(pill("Salvar", true, FinanceMessage::SaveDraft, theme))
        .into()
}

fn categories<'a>(draft: &Draft, theme: EstudyTheme) -> View<'a> {
    let all: &[MoneyCategory] = if draft.category.is_income() {
        &MoneyCategory::INCOME
    } else {
        &MoneyCategory::SPENDING
    };
    let mut lines = column![].spacing(SPACE_1);
    for chunk in all.chunks(COLUMNS) {
        let mut line = Row::new().spacing(SPACE_1);
        for category in chunk {
            line = line.push(category_choice(
                *category,
                draft.category == *category,
                theme,
            ));
        }
        for _ in chunk.len()..COLUMNS {
            line = line.push(space().width(Length::Fill));
        }
        lines = lines.push(line);
    }
    lines.into()
}

fn category_choice<'a>(category: MoneyCategory, active: bool, theme: EstudyTheme) -> View<'a> {
    let ink = if active {
        theme.text_primary
    } else {
        theme.text_muted
    };
    let size = theme.fs(FONT_SIZE_XS);
    // O nome inteiro não cabe em um quarto da ficha.
    let name = if category == MoneyCategory::Gig {
        "Extra"
    } else {
        category.label()
    };
    let name = shaped_text(name, size, FONT_SANS_MEDIUM, ink).wrapping(text::Wrapping::None);
    let face = column![category_tile(category, theme), name]
        .spacing(2.0)
        .align_x(Alignment::Center);
    button(container(face).center_x(Length::Fill))
        .on_press(FinanceMessage::DraftCategory(category))
        .padding([SPACE_1, 0.0])
        .width(Length::Fill)
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: (active || hovered).then(|| theme.surface_soft.into()),
                border: Border {
                    color: if active {
                        theme.accent
                    } else {
                        Color::TRANSPARENT
                    },
                    width: 1.5,
                    radius: RADIUS_CONTROL.into(),
                },
                ..button::Style::default()
            }
        })
        .into()
}

fn repeat<'a>(state: &FinanceState, draft: &Draft, theme: EstudyTheme) -> View<'a> {
    let income = draft.category.is_income();
    let options = if income { &REPEATS[..2] } else { &REPEATS[..] };
    let options = wide_switch(options, draft.repeat, FinanceMessage::DraftRepeat, theme);
    let mut lines = column![options].spacing(SPACE_2);
    match draft.repeat {
        Repeat::Once => {}
        Repeat::Parts => {
            let count = format!("{}x", draft.parts);
            let share = parse_cents(&draft.value).unwrap_or(0) / i64::from(draft.parts.max(1));
            lines = lines.push(
                row![
                    capsule(count, 46.0, FinanceMessage::DraftParts, theme),
                    container(quiet(format!("{} por mês", state.money(share)), theme))
                        .align_right(Length::Fill),
                ]
                .align_y(Alignment::Center),
            );
        }
        Repeat::Monthly => {
            if income {
                let split = |two| FinanceMessage::Slice(SliceChange::Two(two));
                lines = lines.push(wide_switch(&SPLITS, draft.slices.two, split, theme));
            }
            let cents = parse_cents(&draft.value).unwrap_or(0);
            lines = lines.push(slices_editor(state, draft.slices, cents, theme));
        }
    }
    lines.into()
}

fn field<'a>(
    placeholder: &str,
    value: &str,
    on_input: fn(String) -> FinanceMessage,
    theme: EstudyTheme,
) -> View<'a> {
    text_input(placeholder, value)
        .on_input(on_input)
        .on_submit(FinanceMessage::SaveDraft)
        .padding([SPACE_2, SPACE_3])
        .size(theme.fs(FONT_SIZE_BASE))
        .style(move |_, status| theme.soft_input_style(status))
        .into()
}

/// Totais do mês ou do assunto escolhido.
fn summary<'a>(state: &FinanceState, today: NaiveDate, theme: EstudyTheme) -> View<'a> {
    let month = state.month(today);
    let pair = |name: &'static str, cents: i64| {
        row![
            container(plain(name, theme)).width(Length::Fill),
            amount(state.money(cents), theme.text_primary, theme),
        ]
        .into()
    };
    if let Some(category) = state.filter {
        let spent = state.book.spent(category, month);
        let mut rows: Vec<View<'a>> = vec![pair("Neste mês", spent)];
        let usual = state.book.average(category, month);
        if usual > 0 {
            rows.push(pair("Média dos últimos meses", usual));
        }
        if let Some(limit) = state.book.limits.get(&category) {
            rows.push(pair("Limite", *limit));
        }
        let head = (icon_of(category), color_of(category), filter_name(category));
        let close = icon_button(Icon::X, FinanceMessage::Filter(None), theme);
        return linked_sheet(head, close, super::parts::ruled(rows, theme), theme);
    }
    let (_, income, spent) = state
        .book
        .history(month, 1)
        .first()
        .copied()
        .unwrap_or((month, 0, 0));
    let rows = vec![pair("Entrou", income), pair("Gastou", spent)];
    let head = (Icon::BarChart3, CategoryColor::Ochre, "No mês");
    sheet(head, None, super::parts::ruled(rows, theme), theme)
}
