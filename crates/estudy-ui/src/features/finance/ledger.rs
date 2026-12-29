//! Lançamentos do mês por dia, com a ficha de um deles ao lado.

use chrono::{Days, NaiveDate};
use estudy_domain::{
    AccountKind, MoneyCategory, MoneyEntry, MoneyPlace, format_cents, parse_cents,
};
use estudy_ui_kit::widgets::{hairline_divider, icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_MEDIUM, FONT_SIZE_BASE, FONT_SIZE_SM, FONT_SIZE_XS,
    INSET_BLOCK, Icon, RADIUS_CONTROL, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{Row, button, column, container, row, space, text, text_input};
use iced::{Alignment, Border, Color, Length};

use super::month::{day_name, entries_of};
use super::own::{own, problem, theme_editor};
use super::parts::{
    View, amount, capsule, card, category_tile, color_of, icon_button, icon_for, icon_of, labeled,
    line, linked_sheet, named_tile, pill, place_choice, plain, quiet, sheet, signed_amount,
    slices_editor, value_field, way_amount, wide_switch,
};
use super::state::{
    Draft, FinanceMessage, FinanceState, OwnMessage, Repeat, SliceChange, Way, When,
};
use super::view::Space as Area;
use crate::shared::cards::choice_pill;
use crate::shared::page::{spare_scroll, thin_scroll};

const WAYS: [(Way, &str); 3] = [
    (Way::Out, "Saiu"),
    (Way::In, "Entrou"),
    (Way::Between, "Entre contas"),
];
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
const EACH: [(bool, &str); 2] = [(false, "Da compra toda"), (true, "De cada parcela")];
const SPREAD: [(bool, &str); 2] = [(false, "Só esta parcela"), (true, "Esta e as próximas")];
/// Largura do valor na ficha, ao lado do nome.
const VALUE: f32 = 122.0;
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
    if let Some(edit) = &state.theme_edit {
        aside = aside.push(theme_editor(edit, theme));
    } else if let Some(draft) = &state.draft {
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
            Some(category) => format!("Nada de {} neste mês.", filter_name(state, category)),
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
            let moved = |e: &&&MoneyEntry| e.category != MoneyCategory::Transfer;
            let same = entries.iter().filter(moved);
            let same = same.filter(|e| e.category.is_income() == income);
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
fn filter_name(state: &FinanceState, category: MoneyCategory) -> &str {
    if category == MoneyCategory::Income {
        "Entradas"
    } else {
        state.book.category_name(category)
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
        .chain(state.book.spending())
    {
        chips = chips.push(category_chip(
            state,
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
    state: &FinanceState,
    category: MoneyCategory,
    active: bool,
    message: FinanceMessage,
    theme: EstudyTheme,
) -> View<'a> {
    let (icon, color) = if category == MoneyCategory::Income {
        (Icon::ArrowDown, CategoryColor::Sage)
    } else {
        (
            icon_of(&state.book, category),
            color_of(&state.book, category),
        )
    };
    let ink = color.solid(theme);
    let size = theme.fs(FONT_SIZE_SM);
    let label = row![
        icon_svg(icon, 14.0, ink),
        shaped_text(
            filter_name(state, category).to_string(),
            size,
            FONT_SANS_MEDIUM,
            ink
        ),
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
    let subject = state.book.category_name(entry.category);
    let detail = match entry.part {
        Some((at, total)) => format!("{subject}, parcela {at} de {total}"),
        None => slice_name(state, entry).unwrap_or_else(|| subject.to_string()),
    };
    let place = state.book.place_name(entry.place);
    let place = match entry.to {
        Some(to) => format!("{place} para {}", state.book.place_name(to)),
        None => place.to_string(),
    };
    let money = state.money(entry.cents);
    let money = signed_amount(entry.category, &money, theme);
    let end = row![
        quiet(place, theme),
        container(money).align_right(Length::Fixed(theme.fs(MONEY))),
    ]
    .align_y(Alignment::Center);
    let tile = named_tile(&state.book, &entry.title, entry.category, theme);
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
    let between = draft.category == MoneyCategory::Transfer;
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
        let way = match (between, income) {
            (true, _) => Way::Between,
            (_, true) => Way::In,
            _ => Way::Out,
        };
        body = body.push(wide_switch(&WAYS, way, FinanceMessage::DraftWay, theme));
    }
    let part = known.and_then(|entry| entry.part);
    let asked = match (draft.repeat, part) {
        (Repeat::Parts, _) if draft.each => "Cada parcela".to_string(),
        (Repeat::Parts, _) => "Valor total".to_string(),
        (_, Some((at, total))) => format!("Quanto, a parcela {at} de {total}"),
        _ => "Quanto".to_string(),
    };
    // O valor e o nome dividem uma linha, para a ficha caber inteira em janelas baixas.
    let short = value_width(draft, part.is_some(), theme);
    let mut first = row![container(labeled(asked, value, theme)).width(short)].spacing(SPACE_2);
    if !between && short != Length::Fill {
        first = first.push(name(draft, theme));
    }
    body = body.push(first);
    if !between && short == Length::Fill {
        body = body.push(name(draft, theme));
    }
    if draft.title.is_empty() && known.is_none() && !between {
        body = body.push(suggestions(state, income, today, theme));
    }
    if part.is_some_and(|(at, total)| at < total) {
        let spread = FinanceMessage::DraftSpread;
        body = body.push(wide_switch(&SPREAD, draft.spread, spread, theme));
    }
    if !special && !between {
        let pick = FinanceMessage::DraftCategory;
        body = body.push(category_grid(state, draft.category, pick, theme));
    }
    let monthly = draft.repeat == Repeat::Monthly;
    if !monthly {
        body = body.push(labeled("Quando", when(draft, theme), theme));
    }
    // Salário quase sempre cai na conta: a escolha some para a ficha caber na tela.
    let usual_place = income && monthly && draft.place == MoneyPlace::Bank;
    if !special && !usual_place {
        body = body.push(places(state, draft, theme));
    }
    let single = known.is_none_or(|entry| entry.group.is_none());
    if !special && !between && single {
        body = body.push(labeled("Repete", repeat(state, draft, theme), theme));
    }
    body = body.push(problem(draft.problem, theme));
    card(body.push(actions(known, theme)), theme)
}

/// Largura do valor ao lado do nome; o rótulo comprido das parcelas pede a linha toda.
fn value_width(draft: &Draft, part: bool, theme: EstudyTheme) -> Length {
    if part || draft.category == MoneyCategory::Transfer {
        Length::Fill
    } else {
        Length::Fixed(theme.fs(VALUE))
    }
}

fn name(draft: &Draft, theme: EstudyTheme) -> View<'_> {
    let income = draft.category.is_income();
    let hint = if income { "Salário" } else { "Mercado" };
    // Da altura do valor ao lado.
    let title = text_input(hint, &draft.title)
        .on_input(FinanceMessage::DraftTitle)
        .on_submit(FinanceMessage::SaveDraft)
        .padding([SPACE_2 + 3.0, SPACE_3])
        .size(theme.fs(FONT_SIZE_BASE))
        .style(move |_, status| theme.soft_input_style(status));
    labeled("O que foi", title, theme)
}

/// De onde sai, onde entra ou as duas pontas.
fn places<'a>(state: &'a FinanceState, draft: &Draft, theme: EstudyTheme) -> View<'a> {
    let between = draft.category == MoneyCategory::Transfer;
    let income = draft.category.is_income();
    let accounts = state.book.accounts.iter();
    let accounts: Vec<_> = accounts
        .filter(|account| !(income || between) || account.kind != AccountKind::Card)
        .collect();
    let from = place_choice(&accounts, draft.place, FinanceMessage::DraftPlace, theme);
    if between {
        let to = place_choice(&accounts, draft.to, FinanceMessage::DraftTo, theme);
        return column![labeled("De", from, theme), labeled("Para", to, theme)]
            .spacing(SPACE_2 + 2.0)
            .into();
    }
    let name = if income { "Entrou em" } else { "Saiu de" };
    labeled(name, from, theme)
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
        let icon = icon_for(&state.book, &entry.title, entry.category);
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

/// Temas em grade; nos gastos, o último cria um novo.
pub(super) fn category_grid<'a>(
    state: &'a FinanceState,
    active: MoneyCategory,
    pick: fn(MoneyCategory) -> FinanceMessage,
    theme: EstudyTheme,
) -> View<'a> {
    let income = active.is_income();
    let all = if income {
        MoneyCategory::INCOME.to_vec()
    } else {
        state.book.spending()
    };
    let mut cells: Vec<View<'a>> = all
        .into_iter()
        .map(|category| category_choice(state, category, active == category, pick, theme))
        .collect();
    if !income {
        cells.push(new_theme_cell(theme));
    }
    let mut lines = column![].spacing(SPACE_1);
    let mut line = Row::new().spacing(SPACE_1);
    let count = cells.len();
    for (at, cell) in cells.into_iter().enumerate() {
        line = line.push(cell);
        if (at + 1) % COLUMNS == 0 {
            lines = lines.push(line);
            line = Row::new().spacing(SPACE_1);
        }
    }
    let missing = (COLUMNS - count % COLUMNS) % COLUMNS;
    for _ in 0..missing {
        line = line.push(space().width(Length::Fill));
    }
    if missing > 0 {
        lines = lines.push(line);
    }
    lines.into()
}

fn new_theme_cell<'a>(theme: EstudyTheme) -> View<'a> {
    let plus = container(icon_svg(Icon::Plus, 16.0, theme.text_muted))
        .center(Length::Fixed(30.0))
        .style(move |_| container::Style {
            border: Border {
                color: theme.border_subtle,
                width: 1.5,
                radius: RADIUS_CONTROL.into(),
            },
            ..container::Style::default()
        });
    grid_cell(
        plus.into(),
        "Novo",
        false,
        own(OwnMessage::Theme(None)),
        theme,
    )
}

fn category_choice(
    state: &FinanceState,
    category: MoneyCategory,
    active: bool,
    pick: fn(MoneyCategory) -> FinanceMessage,
    theme: EstudyTheme,
) -> View<'_> {
    // O nome inteiro não cabe em um quarto da ficha.
    let name = if category == MoneyCategory::Gig {
        "Extra"
    } else {
        state.book.category_name(category)
    };
    let tile = category_tile(&state.book, category, theme);
    grid_cell(tile, name, active, pick(category), theme)
}

fn grid_cell<'a>(
    tile: View<'a>,
    name: &'a str,
    active: bool,
    message: FinanceMessage,
    theme: EstudyTheme,
) -> View<'a> {
    let ink = if active {
        theme.text_primary
    } else {
        theme.text_muted
    };
    let size = theme.fs(FONT_SIZE_XS);
    let name = shaped_text(name, size, FONT_SANS_MEDIUM, ink).wrapping(text::Wrapping::None);
    let face = column![tile, name].spacing(2.0).align_x(Alignment::Center);
    button(container(face).center_x(Length::Fill).clip(true))
        .on_press(message)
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
            let parts = i64::from(draft.parts.max(1));
            let cents = parse_cents(&draft.value).unwrap_or(0);
            // O outro lado da conta: quem digita o total vê a parcela, e o contrário.
            let said = if draft.each {
                format!("{} no total", state.money(cents * parts))
            } else {
                format!("{} por mês", state.money(cents / parts))
            };
            lines = lines
                .push(wide_switch(
                    &EACH,
                    draft.each,
                    FinanceMessage::DraftEach,
                    theme,
                ))
                .push(
                    row![
                        capsule(count, 46.0, FinanceMessage::DraftParts, theme),
                        container(quiet(said, theme)).align_right(Length::Fill),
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
fn summary<'a>(state: &'a FinanceState, today: NaiveDate, theme: EstudyTheme) -> View<'a> {
    let month = state.month(today);
    let pair = |name: &'static str, cents: i64| {
        row![
            container(plain(name, theme)).width(Length::Fill),
            amount(state.money(cents), theme.text_primary, theme),
        ]
        .into()
    };
    let way = |name: &'static str, income: bool, cents: i64| {
        row![
            container(plain(name, theme)).width(Length::Fill),
            way_amount(income, &state.money(cents), theme),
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
        let head = (
            icon_of(&state.book, category),
            color_of(&state.book, category),
            filter_name(state, category),
        );
        let close = icon_button(Icon::X, FinanceMessage::Filter(None), theme);
        return linked_sheet(head, close, super::parts::ruled(rows, theme), theme);
    }
    let (_, income, spent) = state
        .book
        .history(month, 1)
        .first()
        .copied()
        .unwrap_or((month, 0, 0));
    let rows = vec![way("Entrou", true, income), way("Gastou", false, spent)];
    let head = (Icon::BarChart3, CategoryColor::Ochre, "No mês");
    sheet(head, None, super::parts::ruled(rows, theme), theme)
}
