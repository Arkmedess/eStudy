//! O que a pessoa cadastra em Finanças: contas, temas de gasto e metas.

use chrono::NaiveDate;
use estudy_domain::{
    AccountKind, EntityId, MAX_CLOSES_BEFORE, MoneyAccount, MoneyCategory, MoneyChange, MoneyEntry,
    MoneyGoal, MoneyPlace, MoneyTheme, format_cents, monthly_to_save, months_to_save, parse_cents,
};

use super::{FinanceState, FinanceTab, Removed};

/// Cadastro de uma conta, novo ou aberto para mudar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountEdit {
    /// A conta como vai ficar.
    pub account: MoneyAccount,
    /// Saldo digitado; no cartão não aparece.
    pub balance: String,
    /// Já existe.
    pub known: bool,
    /// O que impede de gravar.
    pub problem: Option<&'static str>,
}

/// Cadastro de um tema de gasto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeEdit {
    /// O tema como vai ficar.
    pub theme: MoneyTheme,
    /// Já existe.
    pub known: bool,
    /// O que impede de gravar.
    pub problem: Option<&'static str>,
}

/// Cadastro de uma meta.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GoalEdit {
    /// Meta aberta para mudar; `None` numa nova.
    pub id: Option<EntityId>,
    /// Para quê.
    pub title: String,
    /// Quanto precisa, como digitado.
    pub target: String,
    /// Quanto por mês, como digitado.
    pub monthly: String,
    /// Prazo escolhido; o valor por mês acompanha o total até a pessoa digitar outro.
    pub months: Option<i64>,
    /// O que impede de gravar.
    pub problem: Option<&'static str>,
}

/// Mudanças nos cadastros da pessoa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnMessage {
    /// Abre uma conta para mudar; `None` começa uma nova.
    Account(Option<MoneyPlace>),
    /// Nome da conta.
    AccountName(String),
    /// Tipo da conta.
    AccountKind(AccountKind),
    /// Dia da fatura, um a mais ou a menos.
    AccountDay(i8),
    /// Dias entre o fechamento e o vencimento da fatura.
    AccountCloses(i8),
    /// Saldo digitado.
    AccountBalance(String),
    /// Grava a conta.
    SaveAccount,
    /// Apaga a conta aberta, se nada passa por ela.
    DeleteAccount,
    /// Abre um tema de gasto para mudar; `None` começa um novo.
    Theme(Option<EntityId>),
    /// Nome do tema.
    ThemeName(String),
    /// Desenho do tema.
    ThemeIcon(&'static str),
    /// Cor do tema.
    ThemeColor(u8),
    /// Grava o tema.
    SaveTheme,
    /// Apaga o tema aberto; o que era dele vai para `Outros`.
    DeleteTheme,
    /// Abre uma meta para mudar; `None` começa uma nova.
    Goal(Option<EntityId>),
    /// Para quê.
    GoalTitle(String),
    /// Quanto precisa.
    GoalTarget(String),
    /// Quanto por mês.
    GoalMonthly(String),
    /// Prazo em meses, que calcula o valor por mês.
    GoalMonths(i64),
    /// Grava a meta.
    SaveGoal,
    /// Apaga a meta aberta.
    DeleteGoal,
    /// Abre ou fecha o campo de guardar para uma meta.
    Feed(Option<EntityId>),
    /// Quanto guardar agora.
    FeedValue(String),
    /// Guarda o valor digitado.
    SaveFeed,
    /// Fecha o cadastro aberto sem gravar.
    Close,
}

/// Desenho com que um tema novo começa.
const FIRST_ICON: &str = "tag";

impl GoalEdit {
    pub(super) fn of(goal: &MoneyGoal) -> Self {
        Self {
            id: Some(goal.id),
            title: goal.title.clone(),
            target: format_cents(goal.target),
            monthly: format_cents(goal.monthly),
            months: None,
            problem: None,
        }
    }

    /// Meses até lá no ritmo digitado; `None` enquanto falta um dos valores.
    pub(crate) fn months_left(&self, saved: i64) -> Option<i64> {
        let (target, monthly) = (parse_cents(&self.target)?, parse_cents(&self.monthly)?);
        Some(months_to_save(target, saved, monthly))
    }

    fn follow_deadline(&mut self, saved: i64) {
        if let Some((months, target)) = self.months.zip(parse_cents(&self.target)) {
            self.monthly = format_cents(monthly_to_save(target, saved, months));
        }
    }
}

impl FinanceState {
    pub(super) fn update_own(&mut self, message: OwnMessage, today: NaiveDate) -> Option<Removed> {
        match message {
            OwnMessage::Account(place) => self.open_account(place, today),
            OwnMessage::Theme(id) => self.open_theme(id),
            OwnMessage::Goal(id) => self.open_goal(id),
            OwnMessage::SaveAccount => self.save_account(today),
            OwnMessage::SaveTheme => self.save_theme(),
            OwnMessage::SaveGoal => self.save_goal(),
            OwnMessage::DeleteAccount => self.delete_account(),
            OwnMessage::DeleteTheme => return self.delete_theme(),
            OwnMessage::DeleteGoal => return self.delete_goal(),
            OwnMessage::Feed(id) => {
                let goal = id.and_then(|id| self.book.goals.iter().find(|goal| goal.id == id));
                self.feed = goal.map(|goal| {
                    let missing = goal.target - self.book.saved(goal.id);
                    (goal.id, format_cents(goal.monthly.min(missing).max(0)))
                });
            }
            OwnMessage::FeedValue(text) => {
                if let Some((_, value)) = &mut self.feed {
                    *value = text;
                }
            }
            OwnMessage::SaveFeed => self.save_feed(today),
            OwnMessage::Close => self.close_own(),
            typed => self.type_own(typed),
        }
        None
    }

    fn close_own(&mut self) {
        (self.account_edit, self.theme_edit, self.goal_edit) = (None, None, None);
    }

    fn type_own(&mut self, message: OwnMessage) {
        if let Some(edit) = &mut self.account_edit {
            edit.problem = None;
            match message {
                OwnMessage::AccountName(name) => edit.account.name = name,
                OwnMessage::AccountKind(kind) => edit.account.kind = kind,
                OwnMessage::AccountBalance(text) => edit.balance = text,
                OwnMessage::AccountDay(step) => {
                    let day = edit.account.card_day.saturating_add_signed(step.into());
                    edit.account.card_day = day.clamp(1, 31);
                }
                OwnMessage::AccountCloses(step) => {
                    let days = edit
                        .account
                        .closes_before
                        .saturating_add_signed(step.into());
                    edit.account.closes_before = days.min(MAX_CLOSES_BEFORE);
                }
                _ => {}
            }
        } else if let Some(edit) = &mut self.theme_edit {
            edit.problem = None;
            match message {
                OwnMessage::ThemeName(name) => edit.theme.name = name,
                OwnMessage::ThemeIcon(icon) => edit.theme.icon = icon.to_string(),
                OwnMessage::ThemeColor(color) => edit.theme.color = color,
                _ => {}
            }
        } else if let Some(edit) = &mut self.goal_edit {
            let saved = edit.id.map_or(0, |id| self.book.saved(id));
            edit.problem = None;
            match message {
                OwnMessage::GoalTitle(title) => edit.title = title,
                OwnMessage::GoalTarget(target) => {
                    edit.target = target;
                    edit.follow_deadline(saved);
                }
                OwnMessage::GoalMonthly(monthly) => {
                    (edit.monthly, edit.months) = (monthly, None);
                }
                OwnMessage::GoalMonths(months) => {
                    edit.months = Some(months);
                    edit.follow_deadline(saved);
                }
                _ => {}
            }
        }
    }

    fn open_account(&mut self, place: Option<MoneyPlace>, today: NaiveDate) {
        self.close_own();
        self.tab = FinanceTab::Month;
        self.months_back = 0;
        let known = place.and_then(|place| self.book.account(place)).cloned();
        let balance = known.as_ref().map_or_else(String::new, |account| {
            format_cents(self.book.balance(account.place, today)).replace('−', "-")
        });
        self.account_edit = Some(AccountEdit {
            known: known.is_some(),
            account: known.unwrap_or_else(|| MoneyAccount::new(AccountKind::Checking)),
            balance,
            problem: None,
        });
    }

    /// O saldo digitado vale para hoje: o que muda é o ponto de partida.
    fn save_account(&mut self, today: NaiveDate) {
        let Some(edit) = &mut self.account_edit else {
            return;
        };
        edit.account.name = edit.account.name.trim().to_string();
        if edit.account.name.is_empty() {
            edit.problem = Some("Dê um nome para a conta.");
            return;
        }
        let Some(wanted) = parse_balance(&edit.balance) else {
            edit.problem = Some("Escreva o saldo, como 1.250,00.");
            return;
        };
        let account = edit.account.clone();
        let place = account.place;
        let is_card = account.kind == AccountKind::Card;
        self.change(MoneyChange::SaveAccount(account));
        let missing = wanted - self.book.balance(place, today);
        if !is_card && missing != 0 {
            let start = self.book.starts.get(&place).copied().unwrap_or(0);
            self.change(MoneyChange::SetStart(place, start + missing));
        }
        self.account_edit = None;
    }

    fn delete_account(&mut self) {
        let Some(edit) = &mut self.account_edit else {
            return;
        };
        let place = edit.account.place;
        if self.book.uses(place) {
            edit.problem = Some("Há lançamentos nesta conta. Mude-os de conta antes de apagar.");
            return;
        }
        self.change(MoneyChange::DeleteAccount(place));
        self.account_edit = None;
    }

    fn open_theme(&mut self, id: Option<EntityId>) {
        self.close_own();
        let known = id.and_then(|id| self.book.themes.iter().find(|theme| theme.id == id));
        let color = u8::try_from(self.book.themes.len() % 5).unwrap_or(0);
        self.theme_edit = Some(ThemeEdit {
            known: known.is_some(),
            theme: known.cloned().unwrap_or_else(|| MoneyTheme {
                id: EntityId::new_v7(),
                name: String::new(),
                icon: FIRST_ICON.to_string(),
                color,
            }),
            problem: None,
        });
    }

    /// Criado no meio de um lançamento, o tema já fica escolhido nele.
    fn save_theme(&mut self) {
        let Some(edit) = &mut self.theme_edit else {
            return;
        };
        edit.theme.name = edit.theme.name.trim().to_string();
        if edit.theme.name.is_empty() {
            edit.problem = Some("Dê um nome para o tema.");
            return;
        }
        let (theme, known) = (edit.theme.clone(), edit.known);
        let category = theme.category();
        self.change(MoneyChange::SaveTheme(theme));
        self.theme_edit = None;
        if known {
            return;
        }
        match (self.tab, &mut self.draft, &mut self.plan_edit) {
            (FinanceTab::Ledger, Some(draft), _) => {
                (draft.category, draft.chosen) = (category, true);
            }
            (FinanceTab::Plan, _, Some(edit)) if edit.id.is_none() => edit.category = category,
            _ => {}
        }
    }

    fn delete_theme(&mut self) -> Option<Removed> {
        let theme = self.theme_edit.take()?.theme;
        let category = theme.category();
        let mut undo = vec![MoneyChange::SaveTheme(theme.clone())];
        if let Some(limit) = self.book.limits.get(&category) {
            undo.push(MoneyChange::SetLimit(category, *limit));
        }
        let entries = self.book.entries.iter().filter(|e| e.category == category);
        let entries: Vec<_> = entries.cloned().map(MoneyChange::SaveEntry).collect();
        let plans = self.book.plans.iter().filter(|p| p.category == category);
        let plans: Vec<_> = plans.cloned().map(MoneyChange::SavePlan).collect();
        for change in entries.iter().chain(&plans).cloned() {
            self.change(without_theme(change));
        }
        undo.extend(entries);
        undo.extend(plans);
        self.change(MoneyChange::DeleteTheme(theme.id));
        if self.filter == Some(category) {
            self.filter = None;
        }
        if let Some(draft) = self.draft.as_mut().filter(|d| d.category == category) {
            draft.category = MoneyCategory::Other;
        }
        if let Some(edit) = self.plan_edit.as_mut().filter(|e| e.category == category) {
            edit.category = MoneyCategory::Other;
        }
        Some(Removed {
            notice: format!(
                "Tema “{}” apagado; o que era dele foi para Outros.",
                theme.name
            ),
            undo,
        })
    }

    fn open_goal(&mut self, id: Option<EntityId>) {
        self.close_own();
        self.tab = FinanceTab::Plan;
        let known = id.and_then(|id| self.book.goals.iter().find(|goal| goal.id == id));
        self.goal_edit = Some(known.map_or_else(
            || GoalEdit {
                months: Some(12),
                ..GoalEdit::default()
            },
            GoalEdit::of,
        ));
    }

    fn save_goal(&mut self) {
        let Some(edit) = &mut self.goal_edit else {
            return;
        };
        let title = edit.title.trim().to_string();
        let (target, monthly) = (parse_cents(&edit.target), parse_cents(&edit.monthly));
        edit.problem = match (target, monthly) {
            _ if title.is_empty() => Some("Diga para que é."),
            (None, _) => Some("Escreva quanto precisa, como 3.500,00."),
            (_, None) => Some("Escreva quanto guardar por mês, ou escolha um prazo."),
            _ => None,
        };
        let (None, Some(target), Some(monthly)) = (edit.problem, target, monthly) else {
            return;
        };
        let id = edit.id.unwrap_or_else(EntityId::new_v7);
        self.change(MoneyChange::SaveGoal(MoneyGoal {
            id,
            title,
            target,
            monthly: monthly.min(target),
        }));
        self.goal_edit = None;
    }

    fn delete_goal(&mut self) -> Option<Removed> {
        let id = self.goal_edit.take()?.id?;
        let goal = self.book.goals.iter().find(|goal| goal.id == id)?.clone();
        self.change(MoneyChange::DeleteGoal(id));
        self.feed = None;
        Some(Removed {
            notice: format!("Meta “{}” apagada.", goal.title),
            undo: vec![MoneyChange::SaveGoal(goal)],
        })
    }

    /// O dinheiro sai da conta e vai para a poupança, se houver uma cadastrada.
    fn save_feed(&mut self, today: NaiveDate) {
        let Some((id, value)) = &self.feed else {
            return;
        };
        let Some(goal) = self.book.goals.iter().find(|goal| goal.id == *id) else {
            return;
        };
        let missing = goal.target - self.book.saved(*id);
        let Some(cents) = parse_cents(value).map(|cents| cents.min(missing)) else {
            return;
        };
        let savings = self
            .book
            .accounts
            .iter()
            .find(|account| account.kind == AccountKind::Savings);
        let entry = MoneyEntry {
            id: EntityId::new_v7(),
            title: goal.title.clone(),
            cents,
            category: MoneyCategory::Savings,
            place: MoneyPlace::Bank,
            day: today,
            group: Some(*id),
            part: None,
            due: None,
            to: savings.map(|account| account.place),
        };
        self.feed = None;
        if cents > 0 {
            self.change(MoneyChange::SaveEntry(entry));
        }
    }
}

/// O mesmo registro, agora em `Outros`.
fn without_theme(change: MoneyChange) -> MoneyChange {
    match change {
        MoneyChange::SaveEntry(entry) => MoneyChange::SaveEntry(MoneyEntry {
            category: MoneyCategory::Other,
            ..entry
        }),
        MoneyChange::SavePlan(mut plan) => {
            plan.category = MoneyCategory::Other;
            MoneyChange::SavePlan(plan)
        }
        other => other,
    }
}

/// Saldo digitado; vazio é zero e `-30` é dívida.
fn parse_balance(text: &str) -> Option<i64> {
    let text = text.trim();
    match text.strip_prefix('-') {
        Some(debt) => parse_cents(debt).map(|cents| -cents),
        None if text.trim_matches(['0', ',', '.']).is_empty() => Some(0),
        None => parse_cents(text),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::features::finance::state::FinanceMessage;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 23).unwrap()
    }

    fn send(state: &mut FinanceState, messages: impl IntoIterator<Item = OwnMessage>) {
        for message in messages {
            state.update(FinanceMessage::Own(message), today());
        }
    }

    fn typed(text: &str) -> String {
        text.to_string()
    }

    #[test]
    fn correcting_the_balance_keeps_the_entries() {
        let mut state = FinanceState::default();
        state.update(FinanceMessage::Typed(typed("Mercado 20")), today());
        state.update(FinanceMessage::Add, today());
        let bank = MoneyPlace::Bank;
        for (text, cents) in [("150,75", 15_075), ("0", 0), ("-30", -3_000)] {
            send(
                &mut state,
                [
                    OwnMessage::Account(Some(bank)),
                    OwnMessage::AccountBalance(typed(text)),
                    OwnMessage::SaveAccount,
                ],
            );
            assert_eq!(state.book.balance(bank, today()), cents, "{text}");
        }
        assert_eq!(state.book.entries.len(), 1);
    }

    #[test]
    fn a_new_account_is_saved_used_and_only_then_kept_from_deletion() {
        let mut state = FinanceState::default();
        send(
            &mut state,
            [OwnMessage::Account(None), OwnMessage::SaveAccount],
        );
        assert!(state.account_edit.as_ref().unwrap().problem.is_some());
        send(
            &mut state,
            [
                OwnMessage::AccountName(typed("Nubank")),
                OwnMessage::AccountBalance(typed("300")),
                OwnMessage::SaveAccount,
            ],
        );
        let place = state.book.accounts[3].place;
        assert_eq!(state.book.balance(place, today()), 30_000);
        state.update(FinanceMessage::Typed(typed("Mercado 20 nubank")), today());
        state.update(FinanceMessage::Add, today());
        send(
            &mut state,
            [OwnMessage::Account(Some(place)), OwnMessage::DeleteAccount],
        );
        assert_eq!(state.book.accounts.len(), 4);
        let id = state.book.entries[0].id;
        state.change(MoneyChange::DeleteEntry(id));
        send(&mut state, [OwnMessage::DeleteAccount]);
        assert_eq!(state.book.accounts.len(), 3);
    }

    #[test]
    fn a_theme_made_while_adding_is_chosen_and_deleting_it_can_be_undone() {
        let mut state = FinanceState::default();
        state.update(FinanceMessage::New(false), today());
        state.update(FinanceMessage::DraftTitle(typed("Ração")), today());
        state.update(FinanceMessage::DraftValue(typed("70")), today());
        send(
            &mut state,
            [
                OwnMessage::Theme(None),
                OwnMessage::ThemeName(typed("Gatos")),
                OwnMessage::SaveTheme,
            ],
        );
        state.update(FinanceMessage::SaveDraft, today());
        let theme = state.book.themes[0].clone();
        assert_eq!(state.book.entries[0].category, theme.category());
        state.change(MoneyChange::SetLimit(theme.category(), 9_000));
        let before = state.book.clone();
        send(&mut state, [OwnMessage::Theme(Some(theme.id))]);
        let removed = state
            .update(FinanceMessage::Own(OwnMessage::DeleteTheme), today())
            .unwrap();
        assert_eq!(state.book.entries[0].category, MoneyCategory::Other);
        for change in removed.undo {
            state.change(change);
        }
        assert_eq!(state.book, before);
    }

    #[test]
    fn a_goal_with_a_deadline_finds_its_monthly_value() {
        let mut state = FinanceState::default();
        send(
            &mut state,
            [
                OwnMessage::Goal(None),
                OwnMessage::GoalTitle(typed("Notebook")),
                OwnMessage::GoalTarget(typed("3.500")),
            ],
        );
        let edit = state.goal_edit.clone().unwrap();
        assert_eq!(
            (edit.monthly.as_str(), edit.months_left(0)),
            ("292,00", Some(12))
        );
        send(
            &mut state,
            [
                OwnMessage::GoalMonths(6),
                OwnMessage::GoalMonthly(typed("500")),
                OwnMessage::GoalTarget(typed("3.000")),
                OwnMessage::SaveGoal,
            ],
        );
        // O valor digitado manda: mudar o total não o recalcula.
        let goal = state.book.goals[0].clone();
        assert_eq!((goal.target, goal.monthly), (300_000, 50_000));
    }

    #[test]
    fn a_goal_never_takes_more_than_it_needs() {
        let mut state = FinanceState::default();
        let goal = MoneyGoal {
            id: EntityId::new_v7(),
            title: typed("Mochila"),
            target: 15_000,
            monthly: 10_000,
        };
        let id = goal.id;
        state.change(MoneyChange::SaveGoal(goal));
        for _ in 0..3 {
            send(
                &mut state,
                [OwnMessage::Feed(Some(id)), OwnMessage::SaveFeed],
            );
        }
        assert_eq!(state.book.saved(id), 15_000);
    }
}
