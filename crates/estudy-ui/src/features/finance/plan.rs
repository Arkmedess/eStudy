//! Planejamento: o que entra e sai todo mês, quanto gastar, parcelas e metas.

use chrono::{Datelike, NaiveDate};
use estudy_domain::{AccountKind, MoneyCategory, MoneyPlan, parse_cents};
use estudy_ui_kit::widgets::shaped_text;
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_MD, Icon,
    RADIUS_CONTROL, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{button, column, container, row, space, text_input};
use iced::{Alignment, Border, Length};

use super::ledger::category_grid;
use super::month::installments_card;
use super::own::{goal_editor, goal_line, own, problem, theme_editor};
use super::parts::{
    Piece, PieceKind, View, capsule, card, category_tile, icon_bar, icon_button, labeled, line,
    linked_sheet, named_tile, pill, place_choice, plain, quiet, ruled, sheet, signed_amount,
    slices_editor, value_field, way_amount, wide_switch,
};
use super::state::{FinanceMessage, FinanceState, OwnMessage, PlanEdit, SliceChange};
use super::view::Space as Area;
use crate::shared::month_name_pt;
use crate::shared::page::thin_scroll;

const SPLITS: [(bool, &str); 2] = [(false, "De uma vez"), (true, "Em duas partes")];
/// Largura do valor nos limites.
const LIMIT: f32 = 92.0;

pub(super) fn view_plan(state: &FinanceState, area: Area, theme: EstudyTheme) -> View<'_> {
    let every_month = column![
        plans_card(state, true, area.today, theme),
        plans_card(state, false, area.today, theme),
        goals_card(state, area.today, theme),
    ]
    .spacing(SPACE_3);
    let side = area.side();
    let half = (area.width - side.unwrap_or(0.0)) / 2.0;
    let mut spending = column![
        limits_card(state, area.today, theme),
        forecast_card(state, half, theme),
    ]
    .spacing(SPACE_3);
    let open = state.book.installments(area.today);
    if !open.is_empty() {
        spending = spending.push(installments_card(state, &open, theme));
    }
    let editor = match (&state.goal_edit, &state.theme_edit) {
        (Some(edit), _) => goal_editor(state, edit, area.today, theme),
        (_, Some(edit)) => theme_editor(edit, theme),
        _ => editor(state, area.today, theme),
    };
    let page: View<'_> = match side {
        Some(side) => row![
            every_month.width(Length::Fill),
            spending.width(Length::Fill),
            container(editor).width(Length::Fixed(side)),
        ]
        .spacing(SPACE_3)
        .into(),
        None => column![editor, every_month, spending]
            .spacing(SPACE_3)
            .into(),
    };
    thin_scroll(page, theme)
}

/// Contas de um sentido; clicar abre a correção ao lado.
fn plans_card(
    state: &FinanceState,
    income: bool,
    today: NaiveDate,
    theme: EstudyTheme,
) -> View<'_> {
    let total: i64 = state.sorted_plans(income).map(|plan| plan.cents).sum();
    let mut rows = column![].spacing(2.0);
    if total == 0 {
        let said = if income {
            "Salário, bolsa, mesada: o que cai na conta todo mês."
        } else {
            "Aluguel, internet, academia: o que sai todo mês."
        };
        rows = rows.push(quiet(said, theme));
    }
    for plan in state.sorted_plans(income) {
        rows = rows.push(plan_line(state, plan, today, theme));
    }
    let head = if income {
        (Icon::ArrowDown, CategoryColor::Sage, "Entra todo mês")
    } else {
        let cards = state.book.accounts.iter();
        for card in cards.filter(|account| account.kind == AccountKind::Card) {
            let place = card.place;
            let step = move |by| FinanceMessage::StepCardDay(place, by);
            let bill = line(
                category_tile(&state.book, MoneyCategory::CardBill, theme),
                &card.name,
                Some("dia da fatura".to_string()),
                capsule(format!("dia {}", card.card_day), 46.0, step, theme),
                theme,
            );
            rows = rows.push(container(bill).padding([SPACE_1 + 2.0, SPACE_2]));
        }
        (Icon::ArrowUp, CategoryColor::Terracotta, "Sai todo mês")
    };
    let mut end = row![].spacing(SPACE_3).align_y(Alignment::Center);
    if total > 0 {
        end = end.push(way_amount(income, &state.money(total), theme));
    }
    let new = FinanceMessage::NewPlan(income);
    linked_sheet(head, end.push(add(new, theme)).into(), rows, theme)
}

/// `+ Adicionar` no alto de um cartão.
fn add<'a>(message: FinanceMessage, theme: EstudyTheme) -> View<'a> {
    pill("Adicionar", false, message, theme)
}

fn plan_line<'a>(
    state: &'a FinanceState,
    plan: &'a MoneyPlan,
    today: NaiveDate,
    theme: EstudyTheme,
) -> View<'a> {
    let chosen = state
        .plan_edit
        .as_ref()
        .is_some_and(|edit| edit.id == Some(plan.id))
        && state.goal_edit.is_none()
        && state.theme_edit.is_none();
    let expected = state.book.expected(plan, today);
    let slices = plan.slices();
    let days: Vec<_> = slices
        .iter()
        .map(|part| {
            if slices.len() > 1 {
                format!("{}% dia {}", part.percent, part.day)
            } else {
                format!("dia {}", part.day)
            }
        })
        .collect();
    let mut detail = days.join(", ");
    if expected != plan.cents {
        let month = month_name_pt(today.month());
        detail = format!("{detail}, outro valor em {month}");
    }
    let content = line(
        named_tile(&state.book, &plan.title, plan.category, theme),
        &plan.title,
        Some(detail),
        signed_amount(plan.category, &state.money(expected), theme),
        theme,
    );
    button(content)
        .on_press(FinanceMessage::SelectPlan(plan.id))
        .padding([SPACE_1 + 2.0, SPACE_2])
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

/// Nome, valor, alcance e dias da conta escolhida ou de uma nova.
fn editor(state: &FinanceState, today: NaiveDate, theme: EstudyTheme) -> View<'_> {
    let Some(edit) = &state.plan_edit else {
        let said = "Aqui ficam o valor, o dia e a conta do que se repete. Comece por Adicionar.";
        return card(quiet(said, theme), theme);
    };
    let income = edit.category.is_income();
    let size = theme.fs(FONT_SIZE_MD);
    let said = match (edit.id, income) {
        (Some(_), _) => "Mudar conta fixa",
        (None, true) => "Entra todo mês",
        (None, false) => "Sai todo mês",
    };
    let said = shaped_text(said, size, FONT_SANS_SEMIBOLD, theme.text_primary);
    let head = row![
        named_tile(&state.book, &edit.title, edit.category, theme),
        said
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    let hint = if income { "Salário" } else { "Aluguel" };
    let title = text_input(hint, &edit.title)
        .on_input(FinanceMessage::PlanTitle)
        .on_submit(FinanceMessage::SavePlan)
        .padding([SPACE_2, SPACE_3])
        .size(theme.fs(FONT_SIZE_BASE))
        .style(move |_, status| theme.soft_input_style(status));
    let mut body = column![
        head,
        labeled("O que é", title, theme),
        value(state, edit, today, theme),
        category_grid(state, edit.category, FinanceMessage::PlanCategory, theme),
    ]
    .spacing(SPACE_3);
    if income {
        let split = |two| FinanceMessage::Slice(SliceChange::Two(two));
        let options = wide_switch(&SPLITS, edit.slices.two, split, theme);
        body = body.push(labeled("Cai na conta", options, theme));
    }
    let cents = parse_cents(&edit.value).unwrap_or(0);
    body = body.push(slices_editor(state, edit.slices, cents, theme));
    let accounts = state.book.accounts.iter();
    let accounts: Vec<_> = accounts
        .filter(|account| !income || account.kind != AccountKind::Card)
        .collect();
    let places = place_choice(&accounts, edit.place, FinanceMessage::PlanPlace, theme);
    let name = if income { "Entra em" } else { "Sai de" };
    body = body
        .push(labeled(name, places, theme))
        .push(problem(edit.problem, theme));
    let stop = edit.id.map(FinanceMessage::StopPlan);
    let actions = row![]
        .push(stop.map(|stop| pill("Parar de repetir", false, stop, theme)))
        .push(space().width(Length::Fill))
        .push(pill("Salvar", true, FinanceMessage::SavePlan, theme))
        .align_y(Alignment::Center);
    card(body.push(actions), theme)
}

fn value<'a>(
    state: &FinanceState,
    edit: &'a PlanEdit,
    today: NaiveDate,
    theme: EstudyTheme,
) -> View<'a> {
    let month = month_name_pt(today.month());
    let field: View<'a> = if state.hidden {
        container(plain(state.money(0), theme))
            .padding([SPACE_2, SPACE_3])
            .into()
    } else {
        let save = FinanceMessage::SavePlan;
        value_field(&edit.value, FinanceMessage::PlanValue, save, theme)
    };
    if edit.id.is_none() {
        return labeled("Quanto, por mês", field, theme);
    }
    let name = if edit.month_only {
        format!("Valor de {month}")
    } else {
        "Valor de todo mês".to_string()
    };
    let (only, on) = (format!("Só {month}"), format!("De {month} em diante"));
    let options = [(true, only.as_str()), (false, on.as_str())];
    let scope = wide_switch(
        &options,
        edit.month_only,
        FinanceMessage::PlanMonthOnly,
        theme,
    );
    let mut lines = column![
        labeled(name, field, theme),
        labeled("Vale para", scope, theme),
    ]
    .spacing(SPACE_3);
    if edit.month_only {
        lines = lines.push(quiet(format!("Zero pula {month}."), theme));
    }
    lines.into()
}

fn limits_card(state: &FinanceState, today: NaiveDate, theme: EstudyTheme) -> View<'_> {
    let total: i64 = state.book.limits.values().sum();
    let rows = state.book.spending().into_iter().map(|category| {
        let usual = state.book.average(category, today);
        let detail = (usual > 0).then(|| format!("média de {}", state.money(usual)));
        let limit = state.book.limits.get(&category);
        let said = limit.map_or_else(|| "Sem limite".to_string(), |cents| state.money(*cents));
        let step = move |by| FinanceMessage::StepLimit(category, by);
        let mut end = row![].spacing(SPACE_1).align_y(Alignment::Center);
        if let MoneyCategory::Custom(id) = category {
            let edit = own(OwnMessage::Theme(Some(id)));
            end = end.push(icon_button(Icon::Pencil, edit, theme));
        }
        line(
            category_tile(&state.book, category, theme),
            state.book.category_name(category),
            detail,
            end.push(capsule(said, LIMIT, step, theme)),
            theme,
        )
    });
    let mut end = row![].spacing(SPACE_3).align_y(Alignment::Center);
    if total > 0 {
        end = end.push(quiet(state.money(total), theme));
    }
    let end = end.push(pill(
        "Novo tema",
        false,
        own(OwnMessage::Theme(None)),
        theme,
    ));
    let head = (Icon::Target, CategoryColor::Coral, "Quanto quero gastar");
    linked_sheet(head, end.into(), ruled(rows.collect(), theme), theme)
}

/// O mês padrão, com o que se repete, os limites e as metas.
fn forecast_card<'a>(state: &FinanceState, width: f32, theme: EstudyTheme) -> View<'a> {
    let limits: i64 = state.book.limits.values().sum();
    let head = (Icon::Wallet, CategoryColor::Sage, "Se eu seguir o plano");
    let income: i64 = state.sorted_plans(true).map(|plan| plan.cents).sum();
    if income == 0 {
        let said = "Com o que entra todo mês, aqui aparece quanto sobra.";
        return sheet(head, None, quiet(said, theme), theme);
    }
    // Assunto sem limite entra pelo que se repete nele.
    let unlimited: i64 = state
        .sorted_plans(false)
        .filter(|plan| !state.book.limits.contains_key(&plan.category))
        .map(|plan| plan.cents)
        .sum();
    let spending = limits + unlimited;
    let savings: i64 = state
        .book
        .goals
        .iter()
        .filter(|goal| state.book.saved(goal.id) < goal.target)
        .map(|goal| goal.monthly)
        .sum();
    let left = income - spending - savings;
    let piece = |cents, color, icon, name| Piece {
        cents,
        color,
        icon,
        said: format!("{name}: {}", state.money(cents)),
        kind: PieceKind::Done,
    };
    let pieces = vec![
        piece(spending, CategoryColor::Terracotta, Icon::Target, "Gastos"),
        piece(savings, CategoryColor::Lavender, Icon::PiggyBank, "Metas"),
        piece(left, CategoryColor::Sage, Icon::Check, "Sobra"),
    ];
    let aside = if left < 0 {
        format!("faltam {}", state.money(-left))
    } else {
        format!("{} de sobra", state.money(left))
    };
    let top = income.max(spending + savings);
    let bar = icon_bar(pieces, top, width, theme);
    sheet(head, Some(aside), bar, theme)
}

fn goals_card(state: &FinanceState, today: NaiveDate, theme: EstudyTheme) -> View<'_> {
    let goals = state.book.goals.iter();
    let rows: Vec<_> = goals
        .map(|goal| goal_line(state, goal, today, theme))
        .collect();
    let head = (Icon::PiggyBank, CategoryColor::Lavender, "Guardando");
    let new = pill("Nova meta", false, own(OwnMessage::Goal(None)), theme);
    if rows.is_empty() {
        let said = "Diga para que é e até quando: aqui aparece quanto guardar por mês.";
        return linked_sheet(head, new, quiet(said, theme), theme);
    }
    linked_sheet(head, new, ruled(rows, theme), theme)
}
