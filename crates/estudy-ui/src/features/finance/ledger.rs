//! Lançamentos do mês por dia, com a ficha de um deles ao lado.

use chrono::NaiveDate;
use estudy_domain::{MoneyCategory, MoneyEntry, MoneyPlace};
use estudy_ui_kit::widgets::{hairline_divider, segmented_switch, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_MEDIUM, FONT_SIZE_BASE, FONT_SIZE_SM, INSET_BLOCK, Icon,
    RADIUS_CONTROL, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{Row, button, column, container, row, space, text_input};
use iced::{Alignment, Border, Length};

use super::month::{day_name, entries_of};
use super::parts::{
    View, amount, category_tile, color_of, icon_button, icon_of, line, linked_sheet, pill, plain,
    quiet, sheet, signed_amount,
};
use super::state::{Draft, FinanceMessage, FinanceState, Repeat};
use super::view::Space as Area;
use crate::shared::cards::{choice_pill, stepper};
use crate::shared::page::{spare_scroll, thin_scroll};

const REPEATS: [(Repeat, &str); 3] = [
    (Repeat::Once, "Não"),
    (Repeat::Monthly, "Todo mês"),
    (Repeat::Parts, "Em parcelas"),
];
const PLACES: [(MoneyPlace, &str); 3] = [
    (MoneyPlace::Bank, "Conta"),
    (MoneyPlace::Cash, "Dinheiro"),
    (MoneyPlace::Card, "Cartão"),
];
/// Coluna do dia na lista.
const DAY: f32 = 62.0;

pub(super) fn view_ledger(state: &FinanceState, area: Area, theme: EstudyTheme) -> View<'_> {
    let list = list(state, area.today, theme);
    let mut aside = column![].spacing(SPACE_3);
    if let Some(draft) = &state.draft {
        aside = aside.push(form(state, draft, theme));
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
    let wanted = |entry: &&MoneyEntry| state.filter.is_none_or(|only| entry.category == only);
    let mut day_open: Option<(NaiveDate, iced::widget::Column<'_, FinanceMessage>)> = None;
    let mut empty = true;
    let month = state.month(today);
    for entry in entries_of(state, month).filter(wanted) {
        empty = false;
        let item = entry_line(state, entry, theme);
        day_open = Some(match day_open {
            Some((day, items)) if day == entry.day => (day, items.push(item)),
            before => {
                if let Some(done) = before {
                    body = body
                        .push(hairline_divider(theme))
                        .push(day_group(done, today, theme));
                }
                (entry.day, column![item].width(Length::Fill))
            }
        });
    }
    if let Some(done) = day_open {
        body = body
            .push(hairline_divider(theme))
            .push(day_group(done, today, theme));
    }
    if empty {
        let said = match state.filter {
            Some(category) => format!("Nada de {} neste mês.", category.label()),
            None => "Nada lançado neste mês. Escreva “Mercado 84,90” no campo do topo.".to_string(),
        };
        body = body.push(quiet(said, theme));
    }
    body.into()
}

fn day_group(
    (day, items): (NaiveDate, iced::widget::Column<'_, FinanceMessage>),
    today: NaiveDate,
    theme: EstudyTheme,
) -> View<'_> {
    let name = container(quiet(day_name(day, today), theme))
        .padding([SPACE_3, 0.0])
        .width(Length::Fixed(theme.fs(DAY)));
    row![name, items].spacing(SPACE_2).into()
}

fn filters<'a>(state: &FinanceState, theme: EstudyTheme) -> View<'a> {
    let all = [None]
        .into_iter()
        .chain(MoneyCategory::SPENDING.map(Some))
        .chain([Some(MoneyCategory::Income)]);
    let mut chips = Row::new().spacing(SPACE_2);
    for option in all {
        let active = state.filter == option;
        let message = FinanceMessage::Filter(option);
        chips = chips.push(match option {
            Some(category) => category_chip(category, active, message, theme),
            None => choice_pill("Tudo", active, message, theme),
        });
    }
    chips.wrap().vertical_spacing(SPACE_2).into()
}

/// Assunto na cor dele; contornado quando escolhido.
fn category_chip<'a>(
    category: MoneyCategory,
    active: bool,
    message: FinanceMessage,
    theme: EstudyTheme,
) -> View<'a> {
    let color = color_of(category);
    let label = shaped_text(
        category.label(),
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_MEDIUM,
        color.solid(theme),
    );
    button(label)
        .on_press(message)
        .padding([SPACE_1, SPACE_3])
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
    let part = entry
        .part
        .map(|(at, total)| format!(", parcela {at} de {total}"));
    let detail = format!(
        "{} · {}{}",
        entry.category.label(),
        entry.place.label(),
        part.unwrap_or_default()
    );
    let money = state.money(entry.cents);
    let content = line(
        category_tile(entry.category, theme),
        &entry.title,
        Some(detail),
        signed_amount(entry.category, &money, theme),
        theme,
    );
    button(content)
        .on_press(FinanceMessage::Select(entry.id))
        .padding([SPACE_2, SPACE_3])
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

fn form<'a>(state: &'a FinanceState, draft: &'a Draft, theme: EstudyTheme) -> View<'a> {
    let known = draft.id.and_then(|id| state.entry(id));
    // O valor escondido também não aparece na ficha; o gravado continua valendo.
    let value: View<'a> = if state.hidden && known.is_some() {
        container(plain(state.money(0), theme))
            .padding([SPACE_2, SPACE_3])
            .into()
    } else {
        field("84,90", &draft.value, FinanceMessage::DraftValue, theme)
    };
    let mut body = column![
        labeled(
            "O que foi",
            field("Mercado", &draft.title, FinanceMessage::DraftTitle, theme),
            theme
        ),
        row![
            labeled(value_label(draft.repeat), value, theme),
            labeled(
                "Dia",
                field("23/12", &draft.day, FinanceMessage::DraftDay, theme),
                theme
            ),
        ]
        .spacing(SPACE_2),
    ]
    .spacing(SPACE_3);
    let special = matches!(
        draft.category,
        MoneyCategory::CardBill | MoneyCategory::Savings
    );
    if !special {
        body = body.push(labeled("Assunto", categories(draft, theme), theme));
        let places = segmented_switch(&PLACES, draft.place, FinanceMessage::DraftPlace, theme);
        let name = if draft.category == MoneyCategory::Income {
            "Entrou em"
        } else {
            "Saiu de"
        };
        body = body.push(labeled(name, places, theme));
        if known.is_none_or(|entry| entry.group.is_none()) {
            body = body.push(labeled("Repete", repeat(draft, theme), theme));
        }
    }
    if let Some(problem) = draft.problem {
        let size = theme.fs(FONT_SIZE_SM);
        body = body.push(shaped_text(problem, size, FONT_SANS_MEDIUM, theme.danger));
    }
    body = body.push(actions(known, theme));
    let title = if known.is_some() {
        "Lançamento"
    } else {
        "Novo lançamento"
    };
    let head = (icon_of(draft.category), color_of(draft.category), title);
    sheet(head, None, body, theme)
}

const fn value_label(repeat: Repeat) -> &'static str {
    match repeat {
        Repeat::Parts => "Valor total",
        Repeat::Once | Repeat::Monthly => "Valor",
    }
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
    let all = MoneyCategory::SPENDING
        .into_iter()
        .chain([MoneyCategory::Income]);
    let mut chips = Row::new().spacing(SPACE_2);
    for category in all {
        chips = chips.push(category_chip(
            category,
            draft.category == category,
            FinanceMessage::DraftCategory(category),
            theme,
        ));
    }
    chips.wrap().vertical_spacing(SPACE_2).into()
}

fn repeat<'a>(draft: &Draft, theme: EstudyTheme) -> View<'a> {
    let options = segmented_switch(&REPEATS, draft.repeat, FinanceMessage::DraftRepeat, theme);
    if draft.repeat != Repeat::Parts {
        return options;
    }
    let count = stepper(
        format!("{}x", draft.parts),
        FinanceMessage::DraftParts,
        theme,
    );
    column![options, count].spacing(SPACE_2).into()
}

fn labeled<'a>(name: &'static str, content: impl Into<View<'a>>, theme: EstudyTheme) -> View<'a> {
    column![quiet(name, theme), content.into()]
        .spacing(SPACE_1)
        .width(Length::Fill)
        .into()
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
        let head = (icon_of(category), color_of(category), category.label());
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
