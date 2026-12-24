//! Planejamento: limites, contas que se repetem, parcelas e metas.

use chrono::{Datelike, NaiveDate};
use estudy_domain::{MoneyCategory, MoneyGoal};
use estudy_ui_kit::{CategoryColor, EstudyTheme, FONT_SIZE_BASE, Icon, SPACE_2, SPACE_3};
use iced::widget::{column, container, row, text_input};
use iced::{Alignment, Length};

use super::month::{goal_note, installments_card, progress};
use super::parts::{
    View, amount, category_tile, day_mark, icon_button, line, money_stepper, pill, plain, quiet,
    river, ruled, sheet, signed_amount,
};
use super::state::{FinanceMessage, FinanceState, ratio};
use super::view::Space as Area;

pub(super) fn view_plan(state: &FinanceState, area: Area, theme: EstudyTheme) -> View<'_> {
    let first = column![
        limits_card(state, area.today, theme),
        forecast_card(state, theme),
    ]
    .spacing(SPACE_3);
    let mut second = column![repeating_card(state, theme)].spacing(SPACE_3);
    let open = state.book.installments(area.today);
    if !open.is_empty() {
        second = second.push(installments_card(state, &open, theme));
    }
    second = second.push(goals_card(state, theme));
    if area.side().is_some() {
        row![
            first.width(Length::FillPortion(11)),
            second.width(Length::FillPortion(10))
        ]
        .spacing(SPACE_3)
        .into()
    } else {
        column![first, second].spacing(SPACE_3).into()
    }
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
            money_stepper(said, step, theme),
            theme,
        )
    });
    let aside = (total > 0).then(|| format!("soma {}", state.money(total)));
    let head = (Icon::Target, CategoryColor::Coral, "Quanto quero gastar");
    sheet(head, aside, ruled(rows.into(), theme), theme)
}

/// O mês padrão, com o que se repete, os limites e as metas.
fn forecast_card<'a>(state: &FinanceState, theme: EstudyTheme) -> View<'a> {
    let plans = &state.book.plans;
    let expected = |income: bool| -> i64 {
        plans
            .iter()
            .filter(|plan| (plan.category == MoneyCategory::Income) == income)
            .map(|plan| state.book.expected(plan))
            .sum()
    };
    let limits: i64 = state.book.limits.values().sum();
    let head = (Icon::Wallet, CategoryColor::Sage, "Se eu seguir o plano");
    let income = expected(true);
    if income == 0 {
        let said = "Lance o que você recebe e escolha Todo mês: aqui aparece quanto sobra.";
        return sheet(head, None, quiet(said, theme), theme);
    }
    // Assunto sem limite entra pelo que se repete nele.
    let unlimited: i64 = plans
        .iter()
        .filter(|plan| plan.category != MoneyCategory::Income)
        .filter(|plan| !state.book.limits.contains_key(&plan.category))
        .map(|plan| state.book.expected(plan))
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
    let ink = if left < 0 && !state.hidden {
        theme.danger
    } else {
        theme.text_primary
    };
    let pair = |name: &'static str, cents: i64, ink| {
        row![
            container(plain(name, theme)).width(Length::Fill),
            amount(state.money(cents), ink, theme),
        ]
        .into()
    };
    let shares = [
        (spending, CategoryColor::Terracotta),
        (savings, CategoryColor::Lavender),
        (left, CategoryColor::Sage),
    ];
    let rows = vec![
        pair("Entra por mês", income, CategoryColor::Sage.solid(theme)),
        pair("Vai para os gastos", spending, theme.text_primary),
        pair("Vai para as metas", savings, theme.text_primary),
        pair(if left < 0 { "Falta" } else { "Sobra" }, left.abs(), ink),
    ];
    let body = column![river(&shares, theme), ruled(rows, theme)].spacing(SPACE_3);
    sheet(head, None, body, theme)
}

fn repeating_card<'a>(state: &'a FinanceState, theme: EstudyTheme) -> View<'a> {
    let head = (Icon::Repeat, CategoryColor::Ochre, "Todo mês");
    let mut rows: Vec<View<'a>> = state
        .book
        .plans
        .iter()
        .map(|plan| {
            let money = state.money(state.book.expected(plan));
            let end = row![
                signed_amount(plan.category, &money, theme),
                icon_button(Icon::X, FinanceMessage::StopPlan(plan.id), theme),
            ]
            .align_y(Alignment::Center);
            let day = day_mark(plan.since.day(), "dia", theme);
            line(day, &plan.title, None, end, theme)
        })
        .collect();
    if rows.is_empty() {
        let said = "Aluguel, bolsa, internet: lance uma vez e escolha Todo mês na ficha.";
        rows.push(quiet(said, theme));
    }
    let day = format!("dia {}", state.book.card_day);
    rows.push(
        row![
            container(plain("Fatura do cartão", theme)).width(Length::Fill),
            money_stepper(day, FinanceMessage::StepCardDay, theme),
        ]
        .align_y(Alignment::Center)
        .into(),
    );
    sheet(head, None, ruled(rows, theme), theme)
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
        .spacing(SPACE_2)
        .into(),
    );
    let head = (Icon::Star, CategoryColor::Lavender, "Guardar para");
    sheet(head, None, ruled(rows, theme), theme)
}

fn goal_line<'a>(state: &FinanceState, goal: &MoneyGoal, theme: EstudyTheme) -> View<'a> {
    let saved = state.book.saved(goal.id);
    let said = format!("{} de {}", state.money(saved), state.money(goal.target));
    let bar = progress(
        &goal.title,
        said,
        ratio(saved, goal.target),
        CategoryColor::Lavender,
        theme,
    );
    let missing = goal.target - saved;
    let note = goal_note(state, goal, saved);
    let mut end = row![container(quiet(note, theme)).width(Length::Fill)]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
    if missing > 0 {
        end = end.push(pill(
            "Guardei",
            false,
            FinanceMessage::FeedGoal(goal.id),
            theme,
        ));
    }
    end = end.push(icon_button(
        Icon::X,
        FinanceMessage::DeleteGoal(goal.id),
        theme,
    ));
    column![bar, end].spacing(SPACE_2).into()
}
