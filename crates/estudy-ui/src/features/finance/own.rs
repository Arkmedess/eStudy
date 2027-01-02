//! Cadastros de Finanças: uma conta, um tema de gasto, uma meta.

use chrono::{Datelike, Months, NaiveDate};
use estudy_domain::{AccountKind, MoneyGoal, MoneyPlace, monthly_to_save, parse_cents};
use estudy_ui_kit::widgets::{icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_MD,
    FONT_SIZE_SM, Icon, RADIUS_CONTROL, RADIUS_PILL, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{Row, Space, button, column, container, row, space, text_input};
use iced::{Alignment, Border, Color, Length};

use super::parts::{
    THEME_COLORS, THEME_ICONS, View, account_look, capsule, card, icon_button, labeled, pill,
    quiet, theme_icon, value_field, wide_switch,
};
use super::state::{
    AccountEdit, FinanceMessage, FinanceState, GoalEdit, OwnMessage, ThemeEdit, ratio,
};
use crate::shared::hover::icon_tile;
use crate::shared::month_name_pt;

/// Desenhos por linha no cadastro de tema.
const ICONS: usize = 6;
/// Prazos oferecidos para uma meta, em meses.
const DEADLINES: [(i64, &str); 4] = [
    (3, "3 meses"),
    (6, "6 meses"),
    (12, "1 ano"),
    (24, "2 anos"),
];

/// Atalho para uma mensagem de cadastro.
pub(super) const fn own(message: OwnMessage) -> FinanceMessage {
    FinanceMessage::Own(message)
}

fn title<'a>(look: (Icon, CategoryColor), said: &'static str, theme: EstudyTheme) -> View<'a> {
    let size = theme.fs(FONT_SIZE_MD);
    let name = shaped_text(said, size, FONT_SANS_SEMIBOLD, theme.text_primary);
    row![
        icon_tile(look.0, look.1, 30.0, theme),
        name.width(Length::Fill),
        icon_button(Icon::X, own(OwnMessage::Close), theme),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .into()
}

fn field<'a>(
    hint: &str,
    value: &str,
    on_input: fn(String) -> OwnMessage,
    save: OwnMessage,
    theme: EstudyTheme,
) -> View<'a> {
    text_input(hint, value)
        .on_input(move |text| own(on_input(text)))
        .on_submit(own(save))
        .padding([SPACE_2, SPACE_3])
        .size(theme.fs(FONT_SIZE_BASE))
        .style(move |_, status| theme.soft_input_style(status))
        .into()
}

pub(super) fn problem<'a>(said: Option<&'static str>, theme: EstudyTheme) -> Option<View<'a>> {
    let size = theme.fs(FONT_SIZE_SM);
    said.map(|said| shaped_text(said, size, FONT_SANS_MEDIUM, theme.danger).into())
}

fn actions<'a>(delete: Option<OwnMessage>, save: OwnMessage, theme: EstudyTheme) -> View<'a> {
    row![]
        .push(delete.map(|message| pill("Apagar", false, own(message), theme)))
        .push(space().width(Length::Fill))
        .push(pill("Salvar", true, own(save), theme))
        .align_y(Alignment::Center)
        .into()
}

/// Nome, tipo e saldo; no cartão, o dia em que a fatura vence.
pub(super) fn account_editor(edit: &AccountEdit, theme: EstudyTheme) -> View<'_> {
    let account = &edit.account;
    let said = if edit.known {
        "Mudar conta"
    } else {
        "Conta nova"
    };
    let is_card = account.kind == AccountKind::Card;
    let hint = if is_card {
        "Roxinho"
    } else {
        "Nubank, carteira, reserva"
    };
    let name = field(
        hint,
        &account.name,
        OwnMessage::AccountName,
        OwnMessage::SaveAccount,
        theme,
    );
    let mut body = column![
        title(account_look(account.kind), said, theme),
        labeled("Nome", name, theme),
    ]
    .spacing(SPACE_3);
    // As três primeiras são o que os atalhos `dinheiro` e `cartão` querem dizer.
    let own_account = matches!(account.place, MoneyPlace::Own(_));
    if own_account {
        let kinds = AccountKind::ALL.map(|kind| (kind, kind.label()));
        let mut lines = column![].spacing(SPACE_1);
        for pair in kinds.chunks(3) {
            let choose = |kind| own(OwnMessage::AccountKind(kind));
            lines = lines.push(wide_switch(pair, account.kind, choose, theme));
        }
        body = body.push(labeled("Tipo", lines, theme));
    }
    body = body.push(if is_card {
        let day = format!("dia {}", account.card_day);
        let day = capsule(day, 52.0, |step| own(OwnMessage::AccountDay(step)), theme);
        let closes = format!("{} dias antes", account.closes_before);
        let step = |step| own(OwnMessage::AccountCloses(step));
        column![
            labeled("A fatura vence", day, theme),
            labeled("E fecha", capsule(closes, 92.0, step, theme), theme),
            quiet("O que você compra depois de fechar cai na próxima.", theme),
        ]
        .spacing(SPACE_3)
        .into()
    } else {
        let value = value_field(
            &edit.balance,
            |text| own(OwnMessage::AccountBalance(text)),
            own(OwnMessage::SaveAccount),
            theme,
        );
        labeled("Quanto há hoje", value, theme)
    });
    if account.kind == AccountKind::Savings {
        body = body.push(quiet(
            "Fica fora do “Livre”. O que você guardar para uma meta vem para cá.",
            theme,
        ));
    }
    let delete = (edit.known && own_account).then_some(OwnMessage::DeleteAccount);
    body = body.push(problem(edit.problem, theme)).push(actions(
        delete,
        OwnMessage::SaveAccount,
        theme,
    ));
    card(body, theme)
}

/// Nome, desenho e cor de um tema de gasto.
pub(super) fn theme_editor(edit: &ThemeEdit, theme: EstudyTheme) -> View<'_> {
    let (icon, color) = theme_icon(&edit.theme);
    let said = if edit.known {
        "Mudar tema"
    } else {
        "Tema novo"
    };
    let name = field(
        "Gatos, academia, presentes",
        &edit.theme.name,
        OwnMessage::ThemeName,
        OwnMessage::SaveTheme,
        theme,
    );
    let mut icons = column![].spacing(SPACE_1);
    for chunk in THEME_ICONS.chunks(ICONS) {
        let mut line = Row::new().spacing(SPACE_1);
        for (key, option) in chunk {
            let chosen = *option == icon;
            line = line.push(icon_choice(
                *option,
                chosen,
                color,
                own(OwnMessage::ThemeIcon(key)),
                theme,
            ));
        }
        icons = icons.push(line);
    }
    let mut colors = Row::new().spacing(SPACE_2);
    for (index, option) in (0_u8..).zip(THEME_COLORS) {
        colors = colors.push(swatch(
            option,
            option == color,
            own(OwnMessage::ThemeColor(index)),
            theme,
        ));
    }
    let delete = edit.known.then_some(OwnMessage::DeleteTheme);
    let body = column![
        title((icon, color), said, theme),
        labeled("Nome", name, theme),
        labeled("Desenho", icons, theme),
        labeled("Cor", colors, theme),
    ]
    .spacing(SPACE_3)
    .push(problem(edit.problem, theme))
    .push(actions(delete, OwnMessage::SaveTheme, theme));
    card(body, theme)
}

fn icon_choice<'a>(
    icon: Icon,
    chosen: bool,
    color: CategoryColor,
    message: FinanceMessage,
    theme: EstudyTheme,
) -> View<'a> {
    let ink = if chosen {
        color.solid(theme)
    } else {
        theme.text_muted
    };
    button(container(icon_svg(icon, 18.0, ink)).center(Length::Fill))
        .on_press(message)
        .padding(0)
        .width(Length::Fill)
        .height(Length::Fixed(36.0))
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let paint = match (chosen, hovered) {
                (true, _) => color.chip(theme),
                (false, true) => theme.card_hover,
                (false, false) => theme.surface_soft,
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

fn swatch<'a>(
    color: CategoryColor,
    chosen: bool,
    message: FinanceMessage,
    theme: EstudyTheme,
) -> View<'a> {
    let paint = color.solid(theme);
    let dot = button(Space::new())
        .on_press(message)
        .width(Length::Fixed(20.0))
        .height(Length::Fixed(20.0))
        .style(move |_, _| button::Style {
            background: Some(paint.into()),
            border: Border {
                radius: RADIUS_PILL.into(),
                ..Border::default()
            },
            ..button::Style::default()
        });
    container(dot)
        .center(Length::Fixed(28.0))
        .style(move |_| container::Style {
            border: Border {
                color: if chosen {
                    theme.text_primary
                } else {
                    Color::TRANSPARENT
                },
                width: 1.8,
                radius: RADIUS_PILL.into(),
            },
            ..container::Style::default()
        })
        .into()
}

/// Para quê, quanto e até quando; o valor por mês sai do prazo ou da mão da pessoa.
pub(super) fn goal_editor<'a>(
    state: &FinanceState,
    edit: &'a GoalEdit,
    today: NaiveDate,
    theme: EstudyTheme,
) -> View<'a> {
    let said = if edit.id.is_some() {
        "Mudar meta"
    } else {
        "Meta nova"
    };
    let saved = edit.id.map_or(0, |id| state.book.saved(id));
    let name = field(
        "Notebook, viagem, reserva",
        &edit.title,
        OwnMessage::GoalTitle,
        OwnMessage::SaveGoal,
        theme,
    );
    let target = value_field(
        &edit.target,
        |text| own(OwnMessage::GoalTarget(text)),
        own(OwnMessage::SaveGoal),
        theme,
    );
    let chosen = edit.months.unwrap_or_else(|| typed_deadline(edit, saved));
    let choose = |months| own(OwnMessage::GoalMonths(months));
    let deadline = wide_switch(&DEADLINES, chosen, choose, theme);
    let monthly = value_field(
        &edit.monthly,
        |text| own(OwnMessage::GoalMonthly(text)),
        own(OwnMessage::SaveGoal),
        theme,
    );
    let mut body = column![
        title((Icon::PiggyBank, CategoryColor::Lavender), said, theme),
        labeled("Para quê", name, theme),
        labeled("Quanto precisa", target, theme),
        labeled("Quero ter em", deadline, theme),
        labeled("Guardando por mês", monthly, theme),
    ]
    .spacing(SPACE_3);
    if let Some(months) = edit.months_left(saved) {
        body = body.push(quiet(arrival(months, today), theme));
    }
    let delete = edit.id.map(|_| OwnMessage::DeleteGoal);
    body =
        body.push(problem(edit.problem, theme))
            .push(actions(delete, OwnMessage::SaveGoal, theme));
    card(body, theme)
}

/// O prazo que dá no valor digitado, para a escolha não ficar apagada à toa.
fn typed_deadline(edit: &GoalEdit, saved: i64) -> i64 {
    let typed = parse_cents(&edit.target).zip(parse_cents(&edit.monthly));
    let same = |(target, monthly): (i64, i64)| {
        let mut known = DEADLINES.iter().map(|(months, _)| *months);
        known.find(|months| monthly_to_save(target, saved, *months) == monthly)
    };
    typed.and_then(same).unwrap_or(0)
}

/// `Você chega lá em julho de 2027.`
pub(super) fn arrival(months: i64, today: NaiveDate) -> String {
    if months <= 0 {
        return "Você já chegou lá.".to_string();
    }
    let day = u32::try_from(months)
        .ok()
        .and_then(|months| today.checked_add_months(Months::new(months)));
    let Some(day) = day.filter(|day| day.year() < today.year() + 40) else {
        return "Nesse ritmo demora demais; aumente o valor por mês.".to_string();
    };
    format!(
        "Você chega lá em {} de {}.",
        month_name_pt(day.month()),
        day.year()
    )
}

/// Uma meta: quanto falta, quando chega e o botão de guardar.
pub(super) fn goal_line<'a>(
    state: &'a FinanceState,
    goal: &'a MoneyGoal,
    today: NaiveDate,
    theme: EstudyTheme,
) -> View<'a> {
    let saved = state.book.saved(goal.id);
    let reached = saved >= goal.target;
    let months = estudy_domain::months_to_save(goal.target, saved, goal.monthly);
    let note = if reached {
        "Você chegou lá.".to_string()
    } else {
        let day = arrival(months, today);
        let when = day
            .strip_prefix("Você chega lá em ")
            .map_or("mais de 40 anos", |when| when.trim_end_matches('.'));
        format!("{} por mês, até {when}", state.money(goal.monthly))
    };
    let open = state
        .feed
        .as_ref()
        .filter(|(id, _)| *id == goal.id && !state.hidden);
    let mut end = row![]
        .height(Length::Fixed(theme.fs(32.0)))
        .spacing(SPACE_1)
        .align_y(Alignment::Center);
    if !reached && open.is_none() && !state.hidden {
        end = end.push(pill(
            "Guardar",
            false,
            own(OwnMessage::Feed(Some(goal.id))),
            theme,
        ));
    }
    if !state.hidden {
        end = end.push(icon_button(
            Icon::Pencil,
            own(OwnMessage::Goal(Some(goal.id))),
            theme,
        ));
    }
    let bar = super::month::progress(
        &goal.title,
        format!("{} de {}", state.money(saved), state.money(goal.target)),
        ratio(saved, goal.target),
        CategoryColor::Lavender,
        theme,
    );
    let tile = super::parts::named_tile(
        &state.book,
        &goal.title,
        estudy_domain::MoneyCategory::Savings,
        theme,
    );
    let below =
        row![container(quiet(note, theme)).width(Length::Fill), end].align_y(Alignment::Center);
    let facts = column![bar, below].width(Length::Fill);
    let line = row![tile, facts]
        .spacing(SPACE_3)
        .align_y(Alignment::Center);
    let Some((_, value)) = open else {
        return line.into();
    };
    let typed = field(
        "200,00",
        value,
        OwnMessage::FeedValue,
        OwnMessage::SaveFeed,
        theme,
    );
    let feed = row![
        quiet("Guardar agora", theme),
        typed,
        pill("Guardar", true, own(OwnMessage::SaveFeed), theme),
        icon_button(Icon::X, own(OwnMessage::Feed(None)), theme),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    column![line, feed].spacing(SPACE_2).into()
}

#[cfg(test)]
mod tests {
    use super::arrival;
    use chrono::NaiveDate;

    #[test]
    fn the_arrival_is_a_month_or_a_warning() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap_or_default();
        assert_eq!(arrival(12, today), "Você chega lá em dezembro de 2027.");
        assert_eq!(arrival(0, today), "Você já chegou lá.");
        assert!(arrival(9_000, today).starts_with("Nesse ritmo"));
        assert!(arrival(i64::MAX, today).starts_with("Nesse ritmo"));
    }
}
