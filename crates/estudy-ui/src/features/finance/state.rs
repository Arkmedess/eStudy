//! Estado e regras da tela de Finanças.

use chrono::{Datelike, Days, Months, NaiveDate};
use estudy_domain::{
    DueKind, EntityId, MAX_PARTS, MoneyBook, MoneyCategory, MoneyChange, MoneyEntry, MoneyGoal,
    MoneyPlace, MoneyPlan, format_cents, month_end, month_start, parse_cents, parse_goal,
    parse_money_day, parse_money_line, split_in_parts,
};

use crate::shared::day_month;

/// O que aparece no lugar de um valor escondido.
const MASK: &str = "R$ ••••";
/// Primeiro limite sugerido para uma categoria sem histórico.
const FIRST_LIMIT: i64 = 10_000;

/// Visões da tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FinanceTab {
    /// Quanto está livre, limites e contas.
    #[default]
    Month,
    /// Lançamentos por dia e a ficha de um deles.
    Ledger,
    /// Limites, contas que se repetem e metas.
    Plan,
}

/// Quantas vezes o lançamento da ficha acontece.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Repeat {
    /// Uma vez.
    #[default]
    Once,
    /// Todo mês.
    Monthly,
    /// Em parcelas; o valor é o total.
    Parts,
}

/// Ficha de um lançamento novo ou existente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    /// Lançamento sendo corrigido.
    pub id: Option<EntityId>,
    /// O que foi.
    pub title: String,
    /// Valor digitado.
    pub value: String,
    /// Dia digitado.
    pub day: String,
    /// Assunto.
    pub category: MoneyCategory,
    /// De onde sai.
    pub place: MoneyPlace,
    /// Repetição.
    pub repeat: Repeat,
    /// Número de parcelas.
    pub parts: u8,
    /// O que impede de gravar.
    pub problem: Option<&'static str>,
}

/// Mensagens da tela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FinanceMessage {
    /// Mostra ou esconde os valores. Mostrar pode pedir a senha do app.
    ToggleValues,
    /// Troca de visão.
    SetTab(FinanceTab),
    /// Mês anterior ou seguinte.
    StepMonth(i8),
    /// Texto do lançamento rápido.
    Typed(String),
    /// Lança o que foi digitado; vazio abre a ficha.
    Add,
    /// Mostra só uma categoria.
    Filter(Option<MoneyCategory>),
    /// Abre a ficha de um lançamento.
    Select(EntityId),
    /// Nome na ficha.
    DraftTitle(String),
    /// Valor na ficha.
    DraftValue(String),
    /// Dia na ficha.
    DraftDay(String),
    /// Categoria na ficha.
    DraftCategory(MoneyCategory),
    /// Lugar na ficha.
    DraftPlace(MoneyPlace),
    /// Repetição na ficha.
    DraftRepeat(Repeat),
    /// Uma parcela a mais ou a menos.
    DraftParts(i8),
    /// Grava a ficha.
    SaveDraft,
    /// Fecha a ficha sem gravar.
    CloseDraft,
    /// Apaga o lançamento da ficha; em parcelas, também as próximas.
    DeleteDraft,
    /// Marca como pago ou recebido hoje.
    Settle(DueKind),
    /// Para de repetir uma conta.
    StopPlan(EntityId),
    /// Aumenta ou diminui o limite de uma categoria.
    StepLimit(MoneyCategory, i8),
    /// Muda o dia da fatura.
    StepCardDay(i8),
    /// Texto da meta nova.
    GoalTyped(String),
    /// Cria a meta digitada.
    AddGoal,
    /// Guarda o valor do mês para a meta.
    FeedGoal(EntityId),
    /// Apaga a meta.
    DeleteGoal(EntityId),
    /// Abre a correção do saldo de um lugar.
    EditBalance(MoneyPlace),
    /// Saldo digitado.
    BalanceTyped(String),
    /// Grava o saldo digitado.
    SaveBalance,
}

/// Algo apagado, com o que é preciso para voltar atrás.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Removed {
    /// Aviso para a pessoa.
    pub notice: String,
    /// Mudanças que desfazem.
    pub undo: Vec<MoneyChange>,
}

/// Resumo mostrado fora da tela, com os valores já escondidos se for o caso.
#[derive(Debug, Clone, PartialEq)]
pub struct MoneyGlance {
    /// Livre até o fim do mês.
    pub free: String,
    /// Livre por dia, ou quanto falta.
    pub note: String,
    /// O que falta sair, de zero a um, sobre o que há.
    pub used: f32,
    /// Próximas contas: dia, nome e valor.
    pub next: Vec<(String, String, String)>,
}

/// Estado da tela.
#[derive(Debug, Clone, Default)]
pub struct FinanceState {
    /// Tudo o que foi registrado.
    pub book: MoneyBook,
    /// Valores escondidos.
    pub hidden: bool,
    /// Visão aberta.
    pub tab: FinanceTab,
    /// Ficha aberta.
    pub draft: Option<Draft>,
    /// Meses antes do atual.
    pub(super) months_back: u32,
    pub(super) typed: String,
    pub(super) not_understood: bool,
    pub(super) filter: Option<MoneyCategory>,
    pub(super) goal_text: String,
    pub(super) balance: Option<(MoneyPlace, String)>,
    pending: Vec<MoneyChange>,
}

impl FinanceState {
    /// Estado com o que veio do banco.
    #[must_use]
    pub fn with_book(book: MoneyBook) -> Self {
        Self {
            book,
            ..Self::default()
        }
    }

    /// Mudanças à espera de gravação.
    pub fn take_changes(&mut self) -> Vec<MoneyChange> {
        std::mem::take(&mut self.pending)
    }

    /// Devolve à fila o que não foi gravado.
    pub fn put_back(&mut self, mut changes: Vec<MoneyChange>) {
        changes.append(&mut self.pending);
        self.pending = changes;
    }

    /// Mês mostrado, pelo primeiro dia.
    pub(super) fn month(&self, today: NaiveDate) -> NaiveDate {
        month_start(today) - Months::new(self.months_back)
    }

    /// `R$ 84,90`, ou os pontinhos quando escondido.
    pub(super) fn money(&self, cents: i64) -> String {
        if self.hidden {
            MASK.to_string()
        } else {
            let sign = if cents < 0 { "−" } else { "" };
            format!("{sign}R$ {}", format_cents(cents.abs()))
        }
    }

    /// Aplica e guarda para gravar.
    pub fn change(&mut self, change: MoneyChange) {
        self.book.apply(change.clone());
        self.pending.push(change);
    }

    /// Aplica a mensagem; devolve o que foi apagado, para o `Desfazer`.
    pub fn update(&mut self, message: FinanceMessage, today: NaiveDate) -> Option<Removed> {
        match message {
            FinanceMessage::ToggleValues => {
                self.hidden = !self.hidden;
                self.balance = None;
            }
            FinanceMessage::SetTab(tab) => self.tab = tab,
            FinanceMessage::StepMonth(step) => {
                self.months_back = if step < 0 {
                    self.months_back + 1
                } else {
                    self.months_back.saturating_sub(1)
                };
            }
            FinanceMessage::Typed(text) => {
                self.typed = text;
                self.not_understood = false;
            }
            FinanceMessage::Add => self.add_typed(today),
            FinanceMessage::Filter(category) => {
                self.filter = category;
                self.tab = FinanceTab::Ledger;
            }
            FinanceMessage::Select(id) => self.open(id),
            FinanceMessage::Settle(kind) => self.settle(kind, today),
            FinanceMessage::StopPlan(id) => return self.stop_plan(id),
            FinanceMessage::StepLimit(category, step) => self.step_limit(category, step, today),
            FinanceMessage::StepCardDay(step) => {
                let day = self.book.card_day.saturating_add_signed(step.into());
                self.change(MoneyChange::SetCardDay(day.clamp(1, 31)));
            }
            FinanceMessage::GoalTyped(text) => self.goal_text = text,
            FinanceMessage::AddGoal => {
                if let Some(goal) = parse_goal(&self.goal_text) {
                    self.change(MoneyChange::SaveGoal(goal));
                    self.goal_text.clear();
                }
            }
            FinanceMessage::FeedGoal(id) => self.feed_goal(id, today),
            FinanceMessage::DeleteGoal(id) => return self.delete_goal(id),
            FinanceMessage::EditBalance(place) => {
                let now = self.book.balance(place, today);
                self.balance = Some((place, format_cents(now).replace('−', "-")));
            }
            FinanceMessage::BalanceTyped(text) => {
                if let Some((_, typed)) = &mut self.balance {
                    *typed = text;
                }
            }
            FinanceMessage::SaveBalance => self.save_balance(today),
            FinanceMessage::DeleteDraft => return self.delete_draft(),
            FinanceMessage::CloseDraft => self.draft = None,
            FinanceMessage::SaveDraft => self.save_draft(today),
            other => self.edit_draft(other),
        }
        None
    }

    fn edit_draft(&mut self, message: FinanceMessage) {
        let Some(draft) = &mut self.draft else {
            return;
        };
        draft.problem = None;
        match message {
            FinanceMessage::DraftTitle(text) => draft.title = text,
            FinanceMessage::DraftValue(text) => draft.value = text,
            FinanceMessage::DraftDay(text) => draft.day = text,
            FinanceMessage::DraftCategory(category) => draft.category = category,
            FinanceMessage::DraftPlace(place) => draft.place = place,
            FinanceMessage::DraftRepeat(repeat) => draft.repeat = repeat,
            FinanceMessage::DraftParts(step) => {
                draft.parts = draft.parts.saturating_add_signed(step).clamp(2, MAX_PARTS);
            }
            _ => {}
        }
    }

    fn add_typed(&mut self, today: NaiveDate) {
        self.tab = FinanceTab::Ledger;
        if self.typed.trim().is_empty() {
            self.draft = Some(Draft {
                id: None,
                title: String::new(),
                value: String::new(),
                day: day_text(today),
                category: self.filter.unwrap_or(MoneyCategory::Food),
                place: MoneyPlace::Bank,
                repeat: Repeat::Once,
                parts: 2,
                problem: None,
            });
            return;
        }
        let Some(line) = parse_money_line(&self.typed, today) else {
            self.not_understood = true;
            return;
        };
        let category = if line.income {
            MoneyCategory::Income
        } else {
            self.book.guess(&line.title)
        };
        let entry = MoneyEntry {
            id: EntityId::new_v7(),
            title: line.title,
            cents: line.cents,
            category,
            place: line.place,
            day: line.day,
            group: None,
            part: None,
        };
        let id = entry.id;
        self.typed.clear();
        self.filter = None;
        self.show_month_of(entry.day, today);
        if line.parts > 1 {
            self.save_parts(&entry, line.parts);
        } else {
            self.change(MoneyChange::SaveEntry(entry));
        }
        self.open(id);
    }

    /// O lançamento recém-gravado precisa estar no mês à vista.
    fn show_month_of(&mut self, day: NaiveDate, today: NaiveDate) {
        let months = |date: NaiveDate| date.year() * 12 + date.month0().cast_signed();
        self.months_back = u32::try_from(months(today) - months(day)).unwrap_or(0);
    }

    fn save_parts(&mut self, entry: &MoneyEntry, parts: u8) {
        for part in split_in_parts(entry, parts) {
            self.change(MoneyChange::SaveEntry(part));
        }
    }

    fn open(&mut self, id: EntityId) {
        let Some(entry) = self.entry(id) else {
            return;
        };
        self.draft = Some(Draft {
            id: Some(id),
            title: entry.title.clone(),
            value: format_cents(entry.cents),
            day: day_text(entry.day),
            category: entry.category,
            place: entry.place,
            repeat: Repeat::Once,
            parts: 2,
            problem: None,
        });
        self.tab = FinanceTab::Ledger;
    }

    pub(super) fn entry(&self, id: EntityId) -> Option<&MoneyEntry> {
        self.book.entries.iter().find(|entry| entry.id == id)
    }

    fn save_draft(&mut self, today: NaiveDate) {
        let Some(draft) = &mut self.draft else {
            return;
        };
        let title = draft.title.trim().to_string();
        let (cents, day) = (
            parse_cents(&draft.value),
            parse_money_day(&draft.day, today),
        );
        let (cents, day) = match (cents, day) {
            _ if title.is_empty() => {
                draft.problem = Some("Diga o que foi.");
                return;
            }
            (None, _) => {
                draft.problem = Some("Escreva o valor, como 84,90.");
                return;
            }
            (_, None) => {
                draft.problem = Some("Escreva o dia, como 23/12.");
                return;
            }
            (Some(cents), Some(day)) => (cents, day),
        };
        let (repeat, parts) = (draft.repeat, draft.parts);
        let mut entry = MoneyEntry {
            id: draft.id.unwrap_or_else(EntityId::new_v7),
            title,
            cents,
            category: draft.category,
            place: draft.place,
            day,
            group: None,
            part: None,
        };
        if let Some(known) = self.entry(entry.id) {
            (entry.group, entry.part) = (known.group, known.part);
        }
        let id = entry.id;
        match repeat {
            Repeat::Once => self.change(MoneyChange::SaveEntry(entry)),
            Repeat::Parts => self.save_parts(&entry, parts),
            Repeat::Monthly => self.save_monthly(entry, today),
        }
        self.show_month_of(day, today);
        self.draft = None;
        self.open(id);
    }

    /// A conta passa a se repetir; o lançamento deste mês só entra se o dia já chegou.
    fn save_monthly(&mut self, mut entry: MoneyEntry, today: NaiveDate) {
        let plan = MoneyPlan {
            id: EntityId::new_v7(),
            title: entry.title.clone(),
            cents: entry.cents,
            category: entry.category,
            place: entry.place,
            since: entry.day,
        };
        entry.group = Some(plan.id);
        self.change(MoneyChange::SavePlan(plan));
        if entry.day <= today {
            self.change(MoneyChange::SaveEntry(entry));
        } else {
            self.change(MoneyChange::DeleteEntry(entry.id));
        }
    }

    fn delete_draft(&mut self) -> Option<Removed> {
        let chosen = self.draft.take()?.id?;
        let entry = self.entry(chosen)?.clone();
        let next = |other: &&MoneyEntry| {
            entry.part.is_some() && other.group == entry.group && other.day > entry.day
        };
        let mut gone: Vec<_> = self.book.entries.iter().filter(next).cloned().collect();
        gone.push(entry.clone());
        for item in &gone {
            self.change(MoneyChange::DeleteEntry(item.id));
        }
        Some(Removed {
            notice: match gone.len() {
                1 => format!("“{}” apagado.", entry.title),
                count => format!("{count} parcelas de “{}” apagadas.", entry.title),
            },
            undo: gone.into_iter().map(MoneyChange::SaveEntry).collect(),
        })
    }

    fn settle(&mut self, kind: DueKind, today: NaiveDate) {
        let Some(due) = self.book.dues(today).into_iter().find(|d| d.kind == kind) else {
            return;
        };
        let paid = match kind {
            DueKind::Entry(id) => self.entry(id).cloned().map(|entry| MoneyEntry {
                day: today,
                ..entry
            }),
            DueKind::Plan(id) => self
                .book
                .plans
                .iter()
                .find(|plan| plan.id == id)
                .map(|plan| MoneyEntry {
                    id: EntityId::new_v7(),
                    title: due.title.clone(),
                    cents: due.cents,
                    category: due.category,
                    place: plan.place,
                    day: today,
                    group: Some(id),
                    part: None,
                }),
            DueKind::CardBill => Some(MoneyEntry {
                id: EntityId::new_v7(),
                title: due.title.clone(),
                cents: due.cents,
                category: due.category,
                place: MoneyPlace::Bank,
                day: today,
                group: None,
                part: None,
            }),
        };
        if let Some(entry) = paid {
            self.change(MoneyChange::SaveEntry(entry));
        }
    }

    fn stop_plan(&mut self, id: EntityId) -> Option<Removed> {
        let plan = self.book.plans.iter().find(|plan| plan.id == id)?.clone();
        self.change(MoneyChange::DeletePlan(id));
        Some(Removed {
            notice: format!("“{}” não se repete mais.", plan.title),
            undo: vec![MoneyChange::SavePlan(plan)],
        })
    }

    fn delete_goal(&mut self, id: EntityId) -> Option<Removed> {
        let goal = self.book.goals.iter().find(|goal| goal.id == id)?.clone();
        self.change(MoneyChange::DeleteGoal(id));
        Some(Removed {
            notice: format!("Meta “{}” apagada.", goal.title),
            undo: vec![MoneyChange::SaveGoal(goal)],
        })
    }

    fn feed_goal(&mut self, id: EntityId, today: NaiveDate) {
        let Some(goal) = self.book.goals.iter().find(|goal| goal.id == id) else {
            return;
        };
        let cents = goal.monthly.min(goal.target - self.book.saved(id));
        if cents <= 0 {
            return;
        }
        let entry = MoneyEntry {
            id: EntityId::new_v7(),
            title: goal.title.clone(),
            cents,
            category: MoneyCategory::Savings,
            place: MoneyPlace::Bank,
            day: today,
            group: Some(id),
            part: None,
        };
        self.change(MoneyChange::SaveEntry(entry));
    }

    /// Dez reais por passo, cinquenta a partir de duzentos. O primeiro passo parte da média.
    fn step_limit(&mut self, category: MoneyCategory, step: i8, today: NaiveDate) {
        let now = self.book.limits.get(&category).copied().unwrap_or(0);
        let next = if now == 0 {
            if step < 0 {
                return;
            }
            let usual = self
                .book
                .average(category, today)
                .max(self.book.spent(category, today));
            if usual == 0 {
                FIRST_LIMIT
            } else {
                (usual + 999) / 1_000 * 1_000
            }
        } else {
            let edge = if step < 0 { now - 1 } else { now };
            let size = if edge < 20_000 { 1_000 } else { 5_000 };
            // Volta às dezenas redondas mesmo partindo de um valor quebrado.
            if step < 0 {
                edge / size * size
            } else {
                (now / size + 1) * size
            }
        };
        self.change(MoneyChange::SetLimit(category, next));
    }

    /// O saldo digitado vale para hoje: o que muda é o ponto de partida.
    fn save_balance(&mut self, today: NaiveDate) {
        let Some((place, text)) = self.balance.take() else {
            return;
        };
        let text = text.trim();
        let wanted = match text.strip_prefix('-') {
            Some(debt) => parse_cents(debt).map(|cents| -cents),
            None if text.trim_matches(['0', ',', '.']).is_empty() => Some(0),
            None => parse_cents(text),
        };
        let Some(wanted) = wanted else {
            self.balance = Some((place, text.to_string()));
            return;
        };
        let start = self.book.starts.get(&place).copied().unwrap_or(0);
        let missing = wanted - self.book.balance(place, today);
        self.change(MoneyChange::SetStart(place, start + missing));
    }

    /// Resumo para a Início; `None` antes do primeiro registro.
    #[must_use]
    pub fn glance(&self, today: NaiveDate) -> Option<MoneyGlance> {
        if self.book.is_empty() {
            return None;
        }
        let month = self.book.month(today, today);
        let next = month
            .dues
            .iter()
            .map(|due| (day_month(due.day), due.title.clone(), self.money(due.cents)));
        let had = month.opening + month.income + month.to_receive();
        Some(MoneyGlance {
            free: self.money(month.free()),
            note: self.pace(month.free(), today),
            used: ratio(month.out + month.to_pay(), had),
            next: next.collect(),
        })
    }

    /// `R$ 70,28 por dia até o dia 31`.
    pub(super) fn pace(&self, free: i64, today: NaiveDate) -> String {
        let last = month_end(today);
        if free < 0 {
            return "faltam para fechar o mês".to_string();
        }
        let days = (last - today).num_days() + 1;
        format!(
            "{} por dia até o dia {}",
            self.money(free / days),
            last.day()
        )
    }

    /// Mês de exemplo, para capturas e testes.
    #[must_use]
    pub fn sample(today: NaiveDate) -> Self {
        let mut state = Self::default();
        sample_plans(&mut state, today);
        sample_entries(&mut state, today);
        state.pending.clear();
        state
    }
}

/// `23/12`; com o ano quando não é o corrente nem o mais próximo.
pub(super) fn day_text(day: NaiveDate) -> String {
    day.format("%d/%m/%Y").to_string()
}

/// `done / total` preso entre zero e um.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
pub(super) fn ratio(done: i64, total: i64) -> f32 {
    if total <= 0 {
        return if done > 0 { 1.0 } else { 0.0 };
    }
    (done as f64 / total as f64).clamp(0.0, 1.0) as f32
}

fn sample_plans(state: &mut FinanceState, today: NaiveDate) {
    let start = month_start(today) - Months::new(5);
    state.change(MoneyChange::SetStart(MoneyPlace::Bank, 42_000));
    state.change(MoneyChange::SetStart(MoneyPlace::Cash, 4_500));
    state.change(MoneyChange::SetCardDay(28));
    for (category, cents) in [
        (MoneyCategory::Housing, 64_000),
        (MoneyCategory::Food, 45_000),
        (MoneyCategory::Transport, 16_000),
        (MoneyCategory::School, 15_000),
        (MoneyCategory::Fun, 15_000),
        (MoneyCategory::Health, 8_000),
    ] {
        state.change(MoneyChange::SetLimit(category, cents));
    }
    let goal = MoneyGoal {
        id: EntityId::new_v7(),
        title: "Notebook".to_string(),
        target: 350_000,
        monthly: 20_000,
    };
    let saved = goal.id;
    state.change(MoneyChange::SaveGoal(goal));
    for (title, day, category, cents) in [
        ("Bolsa", 5, MoneyCategory::Income, 120_000),
        ("Monitoria", 10, MoneyCategory::Income, 65_000),
        ("Aluguel do quarto", 10, MoneyCategory::Housing, 55_000),
        ("Internet", 26, MoneyCategory::Housing, 4_990),
        ("Celular", 27, MoneyCategory::Housing, 3_500),
    ] {
        let plan = MoneyPlan {
            id: EntityId::new_v7(),
            title: title.to_string(),
            cents,
            category,
            place: MoneyPlace::Bank,
            since: start + Days::new(day - 1),
        };
        for back in 0..6 {
            let paid = start + Months::new(back) + Days::new(day - 1);
            if paid <= today {
                let paid = (title, cents, category, MoneyPlace::Bank, paid);
                put(state, paid, Some(plan.id));
            }
        }
        state.change(MoneyChange::SavePlan(plan));
    }
    for back in 1..=5 {
        let day = month_start(today) - Months::new(back) + Days::new(11);
        let part = (
            "Notebook",
            20_000,
            MoneyCategory::Savings,
            MoneyPlace::Bank,
            day,
        );
        put(state, part, Some(saved));
        // A fatura do mês passado inteiro já foi paga.
        let bill = day + Days::new(16);
        let place = MoneyPlace::Bank;
        put(
            state,
            (
                "Fatura do cartão",
                14_300,
                MoneyCategory::CardBill,
                place,
                bill,
            ),
            None,
        );
    }
}

type Sample = (&'static str, i64, MoneyCategory, MoneyPlace, NaiveDate);

fn put(state: &mut FinanceState, sample: Sample, group: Option<EntityId>) {
    let (title, cents, category, place, day) = sample;
    state.change(MoneyChange::SaveEntry(MoneyEntry {
        id: EntityId::new_v7(),
        title: title.to_string(),
        cents,
        category,
        place,
        day,
        group,
        part: None,
    }));
}

fn sample_entries(state: &mut FinanceState, today: NaiveDate) {
    let (bank, card) = (MoneyPlace::Bank, MoneyPlace::Card);
    let month = [
        ("Passagem", 900, MoneyCategory::Transport, bank, 0),
        ("Mercado", 8_490, MoneyCategory::Food, bank, 0),
        ("Cinema", 3_200, MoneyCategory::Fun, card, 1),
        ("Bandejão, semana", 2_000, MoneyCategory::Food, bank, 2),
        ("Apostila de Redes", 4_500, MoneyCategory::School, card, 3),
        ("Farmácia", 2_790, MoneyCategory::Health, bank, 4),
        ("Pizza com a turma", 4_100, MoneyCategory::Food, card, 5),
        (
            "Recarga do ônibus",
            6_000,
            MoneyCategory::Transport,
            bank,
            8,
        ),
        ("Mercado", 13_260, MoneyCategory::Food, bank, 9),
        ("Livro usado", 3_800, MoneyCategory::School, bank, 11),
        ("Show", 7_000, MoneyCategory::Fun, card, 15),
        ("Mercado", 9_820, MoneyCategory::Food, bank, 18),
        ("Passagem", 4_400, MoneyCategory::Transport, bank, 20),
    ];
    for (title, cents, category, place, ago) in month {
        put(
            state,
            (title, cents, category, place, today - Days::new(ago)),
            None,
        );
    }
    // Gastos fora da rotina, para os meses não saírem iguais.
    for (title, cents, category, back) in [
        ("Passagem para casa", 60_000, MoneyCategory::Transport, 5),
        ("Material do semestre", 30_000, MoneyCategory::School, 4),
        ("Dentista", 40_000, MoneyCategory::Health, 2),
    ] {
        let day = month_start(today) - Months::new(back) + Days::new(15);
        put(state, (title, cents, category, bank, day), None);
    }
    for back in 1..=5_u32 {
        let first = month_start(today) - Months::new(back);
        let more = i64::from(back * 37 % 5) * 1_900;
        for (title, cents, category, place, day) in [
            ("Mercado", 21_000 + more, MoneyCategory::Food, bank, 7),
            (
                "Recarga do ônibus",
                12_000,
                MoneyCategory::Transport,
                bank,
                8,
            ),
            ("Xerox", 5_300 + more, MoneyCategory::School, bank, 13),
            ("Mercado", 17_000 - more, MoneyCategory::Food, bank, 19),
            ("Streaming e lanche", 14_300, MoneyCategory::Fun, card, 20),
        ] {
            put(
                state,
                (title, cents, category, place, first + Days::new(day)),
                None,
            );
        }
    }
    let headphones = MoneyEntry {
        id: EntityId::new_v7(),
        title: "Fone de ouvido".to_string(),
        cents: 25_200,
        category: MoneyCategory::Fun,
        place: card,
        day: month_start(today) + Days::new(1) - Months::new(2),
        group: None,
        part: None,
    };
    // As duas primeiras parcelas foram pagas nas faturas dos meses anteriores.
    state.save_parts(&headphones, 6);
    let paid = month_start(today) - Days::new(1);
    put(
        state,
        (
            "Fatura do cartão",
            8_400,
            MoneyCategory::CardBill,
            bank,
            paid,
        ),
        None,
    );
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 23).unwrap()
    }

    fn send(state: &mut FinanceState, messages: impl IntoIterator<Item = FinanceMessage>) {
        for message in messages {
            state.update(message, today());
        }
    }

    fn typed(text: &str) -> [FinanceMessage; 2] {
        [FinanceMessage::Typed(text.to_string()), FinanceMessage::Add]
    }

    #[test]
    fn a_typed_line_is_saved_and_opened_for_review() {
        let mut state = FinanceState::default();
        send(&mut state, typed("Mercado 84,90 ontem"));
        let entry = state.book.entries[0].clone();
        assert_eq!(entry.category, MoneyCategory::Food);
        let draft = state.draft.clone().unwrap();
        assert_eq!((draft.id, draft.value.as_str()), (Some(entry.id), "84,90"));
        assert_eq!(state.tab, FinanceTab::Ledger);
        assert_eq!(state.take_changes(), [MoneyChange::SaveEntry(entry)]);
        assert_eq!(state.take_changes().len(), 0);

        send(&mut state, typed("Mercado"));
        assert!(state.not_understood);
        assert_eq!(state.typed, "Mercado");
    }

    #[test]
    fn a_line_from_another_month_opens_that_month() {
        let mut state = FinanceState::default();
        send(&mut state, typed("Mercado 20 28/11"));
        assert_eq!(state.month(today()), month_start(state.book.entries[0].day));
        send(&mut state, typed("Matrícula 200 05/01"));
        assert_eq!(state.months_back, 0);
    }

    #[test]
    fn a_bill_that_repeats_is_paid_with_one_click() {
        let mut state = FinanceState::default();
        send(&mut state, typed("Internet 49,90 26/12"));
        send(
            &mut state,
            [
                FinanceMessage::DraftRepeat(Repeat::Monthly),
                FinanceMessage::SaveDraft,
            ],
        );
        // O dia ainda não chegou: fica só a conta a pagar.
        assert_eq!(state.book.entries.len(), 0);
        let due = state.book.dues(today()).remove(0);
        send(&mut state, [FinanceMessage::Settle(due.kind)]);
        assert_eq!(state.book.dues(today()).len(), 0);
        assert_eq!(state.book.entries[0].cents, 4_990);
        assert_eq!(state.book.entries[0].day, today());
    }

    #[test]
    fn deleting_one_part_takes_the_next_ones_and_can_be_undone() {
        let mut state = FinanceState::default();
        send(&mut state, typed("Fone 252 6x cartão 23/10"));
        let before = state.book.clone();
        assert_eq!(before.entries.len(), 6);
        send(&mut state, [FinanceMessage::Select(before.entries[2].id)]);
        let removed = state.update(FinanceMessage::DeleteDraft, today()).unwrap();
        assert_eq!(state.book.entries.len(), 3);
        for change in removed.undo {
            state.change(change);
        }
        assert_eq!(state.book, before);
    }

    #[test]
    fn hidden_values_never_reach_the_text() {
        let mut state = FinanceState::sample(today());
        assert!(state.glance(today()).unwrap().free.contains(','));
        send(&mut state, [FinanceMessage::ToggleValues]);
        let glance = state.glance(today()).unwrap();
        assert_eq!(glance.free, MASK);
        assert!(!glance.note.contains(','));
        assert!(glance.next.iter().all(|(_, _, value)| value == MASK));
    }

    #[test]
    fn a_draft_says_what_is_missing() {
        let mut state = FinanceState::default();
        send(&mut state, [FinanceMessage::Add, FinanceMessage::SaveDraft]);
        assert!(state.draft.as_ref().unwrap().problem.is_some());
        send(
            &mut state,
            [
                FinanceMessage::DraftTitle("Livro".to_string()),
                FinanceMessage::DraftValue("38".to_string()),
                FinanceMessage::DraftDay("31/02".to_string()),
                FinanceMessage::SaveDraft,
            ],
        );
        assert_eq!(state.book.entries.len(), 0);
        send(
            &mut state,
            [
                FinanceMessage::DraftDay("20/12".to_string()),
                FinanceMessage::SaveDraft,
            ],
        );
        assert_eq!(state.book.entries[0].cents, 3_800);
    }

    #[test]
    fn correcting_the_balance_keeps_the_entries() {
        let mut state = FinanceState::default();
        send(&mut state, typed("Mercado 20"));
        let bank = MoneyPlace::Bank;
        for (text, cents) in [("150,75", 15_075), ("0", 0), ("-30", -3_000)] {
            send(
                &mut state,
                [
                    FinanceMessage::EditBalance(bank),
                    FinanceMessage::BalanceTyped(text.to_string()),
                    FinanceMessage::SaveBalance,
                ],
            );
            assert_eq!(state.book.balance(bank, today()), cents, "{text}");
        }
        assert_eq!(state.book.entries.len(), 1);
    }

    #[test]
    fn limits_start_from_the_habit_and_go_down_to_none() {
        let mut state = FinanceState::sample(today());
        let food = MoneyCategory::Food;
        state.change(MoneyChange::SetLimit(food, 0));
        send(&mut state, [FinanceMessage::StepLimit(food, 1)]);
        assert!(state.book.limits[&food] >= state.book.spent(food, today()));
        state.change(MoneyChange::SetLimit(food, 2_000));
        send(
            &mut state,
            [
                FinanceMessage::StepLimit(food, -1),
                FinanceMessage::StepLimit(food, -1),
            ],
        );
        assert_eq!(state.book.limits.get(&food), None);
    }

    #[test]
    fn a_goal_never_takes_more_than_it_needs() {
        let mut state = FinanceState::default();
        send(
            &mut state,
            [
                FinanceMessage::GoalTyped("Mochila 150 100".to_string()),
                FinanceMessage::AddGoal,
            ],
        );
        let id = state.book.goals[0].id;
        send(&mut state, [0; 3].map(|_| FinanceMessage::FeedGoal(id)));
        assert_eq!(state.book.saved(id), 15_000);
    }
}
