//! Planejamento: o que entra e sai todo mês, quanto gastar, parcelas e metas.

use chrono::{Datelike, NaiveDate};
use estudy_domain::{MoneyCategory, MoneyGoal, MoneyPlan, parse_cents};
use estudy_ui_kit::widgets::shaped_text;
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_MD,
    FONT_SIZE_SM, Icon, RADIUS_CONTROL, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{button, column, container, row, space, text_input};
use iced::{Alignment, Border, Length};

use super::month::{goal_bar, goal_note, installments_card};
use super::parts::{
    Piece, PieceKind, View, capsule, card, category_tile, icon_bar, icon_button, labeled, line,
    named_tile, pill, plain, quiet, ruled, sheet, signed_amount, slices_editor, value_field,
    wide_switch,
};
use super::state::{FinanceMessage, FinanceState, PlanEdit, SliceChange};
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
        goals_card(state, theme),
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
    let editor = editor(state, area.today, theme);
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
            "Salário, bolsa: clique em Entrou e escolha Todo mês."
        } else {
            "Aluguel, internet: clique em Saiu e escolha Todo mês."
        };
        rows = rows.push(quiet(said, theme));
    }
    for plan in state.sorted_plans(income) {
        rows = rows.push(plan_line(state, plan, today, theme));
    }
    let head = if income {
        (Icon::ArrowDown, CategoryColor::Sage, "Entra todo mês")
    } else {
        let day = format!("dia {}", state.book.card_day);
        let bill = line(
            category_tile(MoneyCategory::CardBill, theme),
            "Fatura do cartão",
            None,
            capsule(day, 46.0, FinanceMessage::StepCardDay, theme),
            theme,
        );
        rows = rows.push(container(bill).padding([SPACE_1 + 2.0, SPACE_2]));
        (Icon::ArrowUp, CategoryColor::Terracotta, "Sai todo mês")
    };
    let aside = (total > 0).then(|| state.money(total));
    sheet(head, aside, rows, theme)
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
        .is_some_and(|edit| edit.id == plan.id);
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
        named_tile(&plan.title, plan.category, theme),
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

/// Valor, alcance e dias da conta escolhida.
fn editor(state: &FinanceState, today: NaiveDate, theme: EstudyTheme) -> View<'_> {
    let chosen = state.plan_edit.as_ref();
    let Some((edit, plan)) = chosen.and_then(|edit| Some((edit, state.plan(edit.id)?))) else {
        let said = "Escolha uma conta para mudar o valor, os dias ou parar de repetir.";
        return card(quiet(said, theme), theme);
    };
    let size = theme.fs(FONT_SIZE_MD);
    let name = shaped_text(&plan.title, size, FONT_SANS_SEMIBOLD, theme.text_primary);
    let head = row![named_tile(&plan.title, plan.category, theme), name]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
    let mut body = column![head, value(state, edit, today, theme)].spacing(SPACE_3);
    if plan.category.is_income() {
        let split = |two| FinanceMessage::Slice(SliceChange::Two(two));
        let options = wide_switch(&SPLITS, edit.slices.two, split, theme);
        body = body.push(labeled("Cai na conta", options, theme));
    }
    let cents = parse_cents(&edit.value).unwrap_or(0);
    body = body.push(slices_editor(state, edit.slices, cents, theme));
    if let Some(problem) = edit.problem {
        let size = theme.fs(FONT_SIZE_SM);
        body = body.push(shaped_text(problem, size, FONT_SANS_MEDIUM, theme.danger));
    }
    let stop = FinanceMessage::StopPlan(plan.id);
    let actions = row![
        pill("Parar de repetir", false, stop, theme),
        space().width(Length::Fill),
        pill("Salvar", true, FinanceMessage::SavePlan, theme),
    ]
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

fn limits_card<'a>(state: &FinanceState, today: NaiveDate, theme: EstudyTheme) -> View<'a> {
    let total: i64 = state.book.limits.values().sum();
    let rows = MoneyCategory::SPENDING.map(|category| {
        let usual = state.book.average(category, today);
        let detail = (usual > 0).then(|| format!("média de {}", state.money(usual)));
        let limit = state.book.limits.get(&category);
        let said = limit.map_or_else(|| "Sem limite".to_string(), |cents| state.money(*cents));
        let step = move |by| FinanceMessage::StepLimit(category, by);
        line(
            category_tile(category, theme),
            category.label(),
            detail,
            capsule(said, LIMIT, step, theme),
            theme,
        )
    });
    let aside = (total > 0).then(|| state.money(total));
    let head = (Icon::Target, CategoryColor::Coral, "Quanto quero gastar");
    sheet(head, aside, ruled(rows.into(), theme), theme)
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

fn goals_card<'a>(state: &'a FinanceState, theme: EstudyTheme) -> View<'a> {
    let mut rows: Vec<View<'a>> = state
        .book
        .goals
        .iter()
        .map(|goal| goal_line(state, goal, theme))
        .collect();
    let field = text_input("Notebook 3500 200", &state.goal_text)
        .on_input(FinanceMessage::GoalTyped)
        .on_submit(FinanceMessage::AddGoal)
        .padding([SPACE_2, SPACE_3])
        .size(theme.fs(FONT_SIZE_BASE))
        .style(move |_, status| theme.soft_input_style(status));
    rows.push(
        column![
            row![field, pill("Criar", true, FinanceMessage::AddGoal, theme)]
                .spacing(SPACE_2)
                .align_y(Alignment::Center),
            quiet("Nome, quanto juntar e quanto por mês.", theme),
        ]
        .spacing(SPACE_1)
        .into(),
    );
    let head = (Icon::PiggyBank, CategoryColor::Lavender, "Guardando");
    sheet(head, None, ruled(rows, theme), theme)
}

fn goal_line<'a>(state: &FinanceState, goal: &MoneyGoal, theme: EstudyTheme) -> View<'a> {
    let saved = state.book.saved(goal.id);
    let note = goal_note(state, goal, saved);
    let mut end = row![container(quiet(note, theme)).width(Length::Fill)]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
    if saved < goal.target {
        let feed = FinanceMessage::FeedGoal(goal.id);
        end = end.push(pill("Guardei", false, feed, theme));
    }
    let remove = FinanceMessage::DeleteGoal(goal.id);
    end = end.push(icon_button(Icon::X, remove, theme));
    column![goal_bar(state, goal, saved, theme), end]
        .spacing(SPACE_2)
        .into()
}
