//! Estado e regras da tela de Finanças.

use chrono::{Datelike, Days, Months, NaiveDate};
use estudy_domain::{
    DueKind, EntityId, MAX_PARTS, MoneyBook, MoneyCategory, MoneyChange, MoneyEntry, MoneyPlace,
    MoneyPlan, PlanPart, format_cents, month_end, month_start, parse_cents, parse_money_day,
    parse_money_line, share_cents, split_in_parts,
};

use crate::shared::day_month;

mod own;

pub use own::{AccountEdit, GoalEdit, OwnMessage, ThemeEdit};

/// Dados de exemplo para capturas e testes; ficam fora do programa publicado.
#[cfg(any(test, feature = "samples"))]
mod samples;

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

/// Para onde vai o dinheiro da ficha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// Sai.
    Out,
    /// Entra.
    In,
    /// Muda de conta.
    Between,
}

/// Quantas vezes o lançamento da ficha acontece.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Repeat {
    /// Uma vez.
    #[default]
    Once,
    /// Todo mês.
    Monthly,
    /// Em parcelas.
    Parts,
}

/// Dia escolhido na ficha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum When {
    /// Hoje.
    #[default]
    Today,
    /// Ontem.
    Yesterday,
    /// Escrito no campo.
    Other,
}

/// Como uma conta que se repete cai no mês: de uma vez ou em duas partes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slices {
    /// Em duas partes.
    pub two: bool,
    /// Quanto vem na primeira, em centésimos.
    pub percent: u8,
    /// Dia de cada parte.
    pub days: [u32; 2],
}

/// Uma mudança em [`Slices`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SliceChange {
    /// Uma ou duas partes.
    Two(bool),
    /// Um passo a mais ou a menos na primeira parte.
    Percent(i8),
    /// Um dia a mais ou a menos na parte dada.
    Day(usize, i8),
}

impl Slices {
    /// Tudo em um dia, com uma segunda parte pronta para o caso de ser dividida.
    fn on(day: u32) -> Self {
        let day = day.clamp(1, 31);
        Self {
            two: false,
            percent: 50,
            days: [day, if day > 16 { 31 } else { day + 15 }],
        }
    }

    fn of(plan: &MoneyPlan) -> Self {
        match plan.slices()[..] {
            [first, second, ..] => Self {
                two: true,
                percent: first.percent,
                days: [first.day, second.day],
            },
            [only] => Self::on(only.day),
            [] => Self::on(plan.since.day()),
        }
    }

    pub(super) fn parts(self) -> Vec<PlanPart> {
        let part = |at: usize, percent| PlanPart {
            day: self.days[at],
            percent,
        };
        if self.two {
            vec![part(0, self.percent), part(1, 100 - self.percent)]
        } else {
            vec![part(0, 100)]
        }
    }

    /// A segunda parte vem sempre depois da primeira.
    fn apply(&mut self, change: SliceChange) {
        match change {
            SliceChange::Two(two) => {
                self.two = two;
                if two && self.days[1] <= self.days[0] {
                    *self = Self {
                        two,
                        percent: self.percent,
                        ..Self::on(self.days[0].min(30))
                    };
                }
            }
            SliceChange::Percent(step) => {
                let next = self.percent.saturating_add_signed(step.saturating_mul(5));
                self.percent = next.clamp(5, 95);
            }
            SliceChange::Day(at, step) => {
                let [first, second] = self.days;
                let (low, high) = match at {
                    0 if self.two => (1, second - 1),
                    0 => (1, 31),
                    _ => (first + 1, 31),
                };
                let at = at.min(1);
                let next = self.days[at].saturating_add_signed(step.into());
                self.days[at] = next.clamp(low, high);
            }
        }
    }
}

/// Conta que se repete, nova ou aberta para mudar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanEdit {
    /// Conta aberta; `None` numa nova.
    pub id: Option<EntityId>,
    /// Nome.
    pub title: String,
    /// Assunto.
    pub category: MoneyCategory,
    /// De onde sai ou onde entra.
    pub place: MoneyPlace,
    /// Valor digitado.
    pub value: String,
    /// O valor é só deste mês.
    pub month_only: bool,
    /// Quando cai.
    pub slices: Slices,
    /// O que impede de gravar.
    pub problem: Option<&'static str>,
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
    /// Qual atalho de dia está marcado.
    pub when: When,
    /// Assunto.
    pub category: MoneyCategory,
    /// De onde sai.
    pub place: MoneyPlace,
    /// Repetição.
    pub repeat: Repeat,
    /// Número de parcelas.
    pub parts: u8,
    /// O valor digitado é o de cada parcela, e não o da compra.
    pub each: bool,
    /// Numa parcela já lançada: a mudança vale também para as próximas.
    pub spread: bool,
    /// Conta que recebe, quando o dinheiro só muda de lugar.
    pub to: MoneyPlace,
    /// Em que dias cai, quando se repete todo mês.
    pub slices: Slices,
    /// A pessoa escolheu o assunto; o nome não o troca mais.
    pub chosen: bool,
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
    /// Abre a ficha em branco: `true` para dinheiro que entrou.
    New(bool),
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
    /// Troca o sentido da ficha.
    DraftWay(Way),
    /// Atalho de dia na ficha.
    DraftWhen(When),
    /// Preenche a ficha com algo já lançado antes.
    Suggest(EntityId),
    /// Começa uma conta que se repete: `true` para dinheiro que entra.
    NewPlan(bool),
    /// Nome da conta que se repete.
    PlanTitle(String),
    /// Assunto da conta que se repete.
    PlanCategory(MoneyCategory),
    /// De onde ela sai ou onde entra.
    PlanPlace(MoneyPlace),
    /// Muda os dias e as partes da conta à vista.
    Slice(SliceChange),
    /// Abre a correção de uma conta que se repete.
    SelectPlan(EntityId),
    /// Valor digitado da conta.
    PlanValue(String),
    /// Se o valor é só deste mês.
    PlanMonthOnly(bool),
    /// Grava a conta.
    SavePlan,
    /// Categoria na ficha.
    DraftCategory(MoneyCategory),
    /// Lugar na ficha.
    DraftPlace(MoneyPlace),
    /// Repetição na ficha.
    DraftRepeat(Repeat),
    /// Uma parcela a mais ou a menos.
    DraftParts(i8),
    /// O valor é o de cada parcela.
    DraftEach(bool),
    /// A mudança vale também para as próximas parcelas.
    DraftSpread(bool),
    /// Conta que recebe a transferência.
    DraftTo(MoneyPlace),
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
    /// Muda o dia da fatura de um cartão.
    StepCardDay(MoneyPlace, i8),
    /// Contas, temas e metas da pessoa.
    Own(OwnMessage),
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
    pub(super) plan_edit: Option<PlanEdit>,
    pub(super) typed: String,
    pub(super) not_understood: bool,
    pub(super) filter: Option<MoneyCategory>,
    pub(super) account_edit: Option<AccountEdit>,
    pub(super) theme_edit: Option<ThemeEdit>,
    pub(super) goal_edit: Option<GoalEdit>,
    /// Meta que está recebendo dinheiro e quanto.
    pub(super) feed: Option<(EntityId, String)>,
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
                (self.account_edit, self.goal_edit, self.feed) = (None, None, None);
            }
            FinanceMessage::SetTab(tab) => {
                self.tab = tab;
                (self.account_edit, self.theme_edit, self.goal_edit) = (None, None, None);
                match tab {
                    FinanceTab::Ledger if self.draft.is_none() => {
                        self.draft = Some(self.blank(false, today));
                    }
                    FinanceTab::Plan if self.plan_edit.is_none() => {
                        let first = self
                            .sorted_plans(true)
                            .chain(self.sorted_plans(false))
                            .next();
                        if let Some(id) = first.map(|plan| plan.id) {
                            self.select_plan(id, today);
                        }
                    }
                    _ => {}
                }
            }
            FinanceMessage::New(income) => {
                self.tab = FinanceTab::Ledger;
                self.draft = Some(self.blank(income, today));
            }
            FinanceMessage::Suggest(id) => self.suggest(id),
            FinanceMessage::Slice(change) => self.slice(change),
            FinanceMessage::SelectPlan(id) => self.select_plan(id, today),
            FinanceMessage::PlanValue(text) => {
                if let Some(edit) = &mut self.plan_edit {
                    (edit.value, edit.problem) = (text, None);
                }
            }
            FinanceMessage::NewPlan(income) => self.new_plan(income, today),
            FinanceMessage::PlanTitle(title) => {
                if let Some(edit) = &mut self.plan_edit {
                    let known = self.book.recall(title.trim());
                    let same = |c: &MoneyCategory| c.is_income() == edit.category.is_income();
                    if let Some(category) = known.filter(|c| edit.id.is_none() && same(c)) {
                        edit.category = category;
                    }
                    (edit.title, edit.problem) = (title, None);
                }
            }
            FinanceMessage::PlanCategory(category) => {
                if let Some(edit) = &mut self.plan_edit {
                    edit.category = category;
                }
            }
            FinanceMessage::PlanPlace(place) => {
                if let Some(edit) = &mut self.plan_edit {
                    edit.place = place;
                }
            }
            FinanceMessage::Own(message) => return self.update_own(message, today),
            FinanceMessage::PlanMonthOnly(only) => self.scope_plan(only, today),
            FinanceMessage::SavePlan => self.save_plan(today),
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
            FinanceMessage::Select(id) => {
                self.open(id);
                self.mark_when(today);
            }
            FinanceMessage::Settle(kind) => self.settle(kind, today),
            FinanceMessage::StopPlan(id) => return self.stop_plan(id),
            FinanceMessage::StepLimit(category, step) => self.step_limit(category, step, today),
            FinanceMessage::StepCardDay(place, step) => {
                if let Some(mut card) = self.book.account(place).cloned() {
                    let day = card.card_day.saturating_add_signed(step.into());
                    card.card_day = day.clamp(1, 31);
                    self.change(MoneyChange::SaveAccount(card));
                }
            }
            FinanceMessage::DeleteDraft => return self.delete_draft(),
            FinanceMessage::CloseDraft => self.draft = None,
            FinanceMessage::SaveDraft => self.save_draft(today),
            other => self.edit_draft(other, today),
        }
        None
    }

    fn edit_draft(&mut self, message: FinanceMessage, today: NaiveDate) {
        let Some(draft) = &mut self.draft else {
            return;
        };
        draft.problem = None;
        match message {
            FinanceMessage::DraftTitle(text) => {
                draft.title = text;
                let known = self.book.recall(draft.title.trim());
                if let Some(category) = known.filter(|category| {
                    !draft.chosen && category.is_income() == draft.category.is_income()
                }) {
                    draft.category = category;
                }
            }
            FinanceMessage::DraftWay(way) => {
                let income = way == Way::In;
                let known = self.book.recall(draft.title.trim());
                let known = known.filter(|category| category.is_income() == income);
                draft.category = if way == Way::Between {
                    MoneyCategory::Transfer
                } else {
                    known.unwrap_or(usual_category(income))
                };
                draft.chosen = false;
                if way != Way::Out {
                    if self.book.is_card(draft.place) {
                        draft.place = MoneyPlace::Bank;
                    }
                    if way == Way::Between || draft.repeat == Repeat::Parts {
                        draft.repeat = Repeat::Once;
                    }
                }
            }
            FinanceMessage::DraftEach(each) => draft.each = each,
            FinanceMessage::DraftSpread(spread) => draft.spread = spread,
            FinanceMessage::DraftTo(place) => draft.to = place,
            FinanceMessage::DraftWhen(when) => {
                draft.when = when;
                match when {
                    When::Today => draft.day = day_text(today),
                    When::Yesterday => draft.day = day_text(today - Days::new(1)),
                    When::Other => {}
                }
            }
            FinanceMessage::DraftValue(text) => draft.value = text,
            FinanceMessage::DraftDay(text) => draft.day = text,
            FinanceMessage::DraftCategory(category) => {
                (draft.category, draft.chosen) = (category, true);
            }
            FinanceMessage::DraftPlace(place) => draft.place = place,
            FinanceMessage::DraftRepeat(repeat) => {
                draft.repeat = repeat;
                if let Some(day) = parse_money_day(&draft.day, today) {
                    draft.slices = Slices::on(day.day());
                }
            }
            FinanceMessage::DraftParts(step) => {
                draft.parts = draft.parts.saturating_add_signed(step).clamp(2, MAX_PARTS);
            }
            _ => {}
        }
    }

    fn add_typed(&mut self, today: NaiveDate) {
        self.tab = FinanceTab::Ledger;
        if self.typed.trim().is_empty() {
            self.draft = Some(self.blank(false, today));
            return;
        }
        let Some(line) = parse_money_line(&self.typed, &self.book.accounts, today) else {
            self.not_understood = true;
            return;
        };
        let category = match self.book.recall(&line.title) {
            Some(known) if !line.income || known.is_income() => known,
            _ if line.income => MoneyCategory::Income,
            _ => MoneyCategory::Other,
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
            due: None,
            to: None,
        };
        let id = entry.id;
        self.typed.clear();
        self.filter = None;
        if line.monthly {
            self.save_monthly(entry, Slices::on(line.day.day()), today);
            return;
        }
        self.show_month_of(entry.day, today);
        if line.parts > 1 {
            self.save_parts(&entry, line.parts);
        } else {
            self.change(MoneyChange::SaveEntry(entry));
        }
        self.open(id);
        self.mark_when(today);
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
            when: When::Other,
            category: entry.category,
            place: entry.place,
            repeat: Repeat::Once,
            parts: 2,
            each: false,
            spread: false,
            to: entry.destination().unwrap_or(MoneyPlace::Cash),
            slices: Slices::on(entry.day.day()),
            chosen: true,
            problem: None,
        });
        self.tab = FinanceTab::Ledger;
    }

    /// Marca Hoje ou Ontem quando é o dia do lançamento aberto.
    fn mark_when(&mut self, today: NaiveDate) {
        if let Some(draft) = &mut self.draft {
            draft.when = if draft.day == day_text(today) {
                When::Today
            } else if draft.day == day_text(today - Days::new(1)) {
                When::Yesterday
            } else {
                When::Other
            };
        }
    }

    /// Ficha vazia, no assunto do filtro quando ele é do mesmo sentido.
    fn blank(&self, income: bool, today: NaiveDate) -> Draft {
        let filter = self
            .filter
            .filter(|only| only.is_income() == income && *only != MoneyCategory::Income);
        Draft {
            id: None,
            title: String::new(),
            value: String::new(),
            day: day_text(today),
            when: When::Today,
            category: filter.unwrap_or(usual_category(income)),
            place: MoneyPlace::Bank,
            repeat: Repeat::Once,
            parts: 2,
            each: false,
            spread: false,
            to: MoneyPlace::Cash,
            slices: Slices::on(today.day()),
            chosen: false,
            problem: None,
        }
    }

    fn suggest(&mut self, id: EntityId) {
        let Some(entry) = self.entry(id).cloned() else {
            return;
        };
        if let Some(draft) = &mut self.draft {
            draft.title = entry.title;
            draft.value = format_cents(entry.cents);
            draft.category = entry.category;
            draft.place = entry.place;
            draft.problem = None;
        }
    }

    fn slice(&mut self, change: SliceChange) {
        let edited = match self.tab {
            FinanceTab::Plan => self.plan_edit.as_mut().map(|edit| &mut edit.slices),
            _ => self.draft.as_mut().map(|draft| &mut draft.slices),
        };
        if let Some(slices) = edited {
            slices.apply(change);
        }
    }

    /// Contas que se repetem, de um sentido, pelo dia em que caem.
    pub(super) fn sorted_plans(&self, income: bool) -> impl Iterator<Item = &MoneyPlan> {
        let mut plans: Vec<_> = self
            .book
            .plans
            .iter()
            .filter(|plan| plan.category.is_income() == income)
            .collect();
        plans.sort_by_key(|plan| plan.slices()[0].day);
        plans.into_iter()
    }

    pub(super) fn plan(&self, id: EntityId) -> Option<&MoneyPlan> {
        self.book.plans.iter().find(|plan| plan.id == id)
    }

    fn select_plan(&mut self, id: EntityId, today: NaiveDate) {
        self.tab = FinanceTab::Plan;
        let Some(plan) = self.plan(id) else {
            return;
        };
        let expected = self.book.expected(plan, today);
        self.plan_edit = Some(PlanEdit {
            id: Some(id),
            title: plan.title.clone(),
            category: plan.category,
            place: plan.place,
            value: format_cents(expected),
            month_only: expected != plan.cents,
            slices: Slices::of(plan),
            problem: None,
        });
        (self.theme_edit, self.goal_edit) = (None, None);
    }

    fn new_plan(&mut self, income: bool, today: NaiveDate) {
        self.tab = FinanceTab::Plan;
        (self.theme_edit, self.goal_edit) = (None, None);
        self.plan_edit = Some(PlanEdit {
            id: None,
            title: String::new(),
            category: if income {
                MoneyCategory::Salary
            } else {
                MoneyCategory::Housing
            },
            place: MoneyPlace::Bank,
            value: String::new(),
            month_only: false,
            slices: Slices::on(today.day()),
            problem: None,
        });
    }

    /// Trocar o alcance mostra o valor que vale nele, a menos que a pessoa já tenha digitado outro.
    fn scope_plan(&mut self, only: bool, today: NaiveDate) {
        let known = self.plan_edit.as_ref().and_then(|edit| self.plan(edit.id?));
        let Some((month, always)) = known.map(|p| (self.book.expected(p, today), p.cents)) else {
            return;
        };
        if let Some(edit) = &mut self.plan_edit {
            let (was, now) = if only {
                (always, month)
            } else {
                (month, always)
            };
            if edit.value == format_cents(was) {
                edit.value = format_cents(now);
            }
            (edit.month_only, edit.problem) = (only, None);
        }
    }

    fn save_plan(&mut self, today: NaiveDate) {
        let Some(edit) = self.plan_edit.clone() else {
            return;
        };
        let known = edit.id.and_then(|id| self.plan(id)).cloned();
        let title = edit.title.trim().to_string();
        if title.is_empty() {
            self.plan_problem("Diga o que é, como Aluguel.");
            return;
        }
        // Zero só faz sentido em um mês: é o mês pulado.
        let skipped = edit.month_only && edit.value.trim().trim_matches(['0', ',']).is_empty();
        let typed = if skipped && !edit.value.trim().is_empty() {
            Some(0)
        } else {
            parse_cents(&edit.value)
        };
        let Some(cents) = typed else {
            self.plan_problem("Escreva o valor, como 1.800,00.");
            return;
        };
        let mut plan = known.unwrap_or_else(|| MoneyPlan {
            id: EntityId::new_v7(),
            title: String::new(),
            cents,
            category: edit.category,
            place: edit.place,
            since: today,
            parts: Vec::new(),
        });
        let only = (edit.month_only && cents != plan.cents).then_some(cents);
        self.change(MoneyChange::SetPlanMonth(plan.id, today, only));
        if !edit.month_only {
            plan.cents = cents;
        }
        (plan.title, plan.category, plan.place) = (title, edit.category, edit.place);
        plan.parts = edit.slices.parts();
        let id = plan.id;
        if self.plan(id) != Some(&plan) {
            self.change(MoneyChange::SavePlan(plan));
        }
        self.select_plan(id, today);
    }

    fn plan_problem(&mut self, said: &'static str) {
        if let Some(edit) = &mut self.plan_edit {
            edit.problem = Some(said);
        }
    }

    pub(super) fn entry(&self, id: EntityId) -> Option<&MoneyEntry> {
        self.book.entries.iter().find(|entry| entry.id == id)
    }

    fn save_draft(&mut self, today: NaiveDate) {
        let Some(draft) = &mut self.draft else {
            return;
        };
        let between = draft.category == MoneyCategory::Transfer;
        if between && draft.title.trim().is_empty() {
            draft.title = MoneyCategory::Transfer.label().to_string();
        }
        let title = draft.title.trim().to_string();
        let (cents, day) = (
            parse_cents(&draft.value),
            parse_money_day(&draft.day, today),
        );
        let (cents, day) = match (cents, day) {
            _ if between && draft.place == draft.to => {
                draft.problem = Some("Escolha duas contas diferentes.");
                return;
            }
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
        let (repeat, parts, slices) = (draft.repeat, draft.parts, draft.slices);
        let cents = if repeat == Repeat::Parts && draft.each {
            cents * i64::from(parts)
        } else {
            cents
        };
        let (spread, to) = (draft.spread, between.then_some(draft.to));
        let (known, income) = (draft.id, draft.category.is_income());
        let mut entry = MoneyEntry {
            id: draft.id.unwrap_or_else(EntityId::new_v7),
            title,
            cents,
            category: draft.category,
            place: draft.place,
            day,
            group: None,
            part: None,
            due: None,
            to,
        };
        if let Some(known) = self.entry(entry.id) {
            (entry.group, entry.part, entry.due) = (known.group, known.part, known.due);
            entry.to = to.or(known.to);
        }
        let id = entry.id;
        match repeat {
            Repeat::Once => {
                if spread {
                    self.change_next_parts(&entry);
                }
                self.change(MoneyChange::SaveEntry(entry));
            }
            Repeat::Parts => self.save_parts(&entry, parts),
            Repeat::Monthly => {
                self.save_monthly(entry, slices, today);
                return;
            }
        }
        self.show_month_of(day, today);
        self.draft = None;
        if known.is_some() {
            self.open(id);
            self.mark_when(today);
        } else {
            // Pronta para o próximo, que costuma ser do mesmo sentido.
            self.draft = Some(self.blank(income, today));
        }
    }

    /// As parcelas seguintes ficam com o nome, o valor, o assunto e a conta desta.
    fn change_next_parts(&mut self, entry: &MoneyEntry) {
        for next in self.next_parts(entry) {
            self.change(MoneyChange::SaveEntry(MoneyEntry {
                title: entry.title.clone(),
                cents: entry.cents,
                category: entry.category,
                place: entry.place,
                ..next
            }));
        }
    }

    fn next_parts(&self, entry: &MoneyEntry) -> Vec<MoneyEntry> {
        let Some((at, _)) = entry.part else {
            return Vec::new();
        };
        let same = self.book.entries.iter().filter(|e| e.group == entry.group);
        let later = same.filter(|other| other.part.is_some_and(|(part, _)| part > at));
        later.cloned().collect()
    }

    /// A conta passa a se repetir. Um lançamento que já existia quita a parte dele neste mês, se o
    /// dia já chegou; sem ele, nada é dado como pago.
    fn save_monthly(&mut self, mut entry: MoneyEntry, slices: Slices, today: NaiveDate) {
        let parts = slices.parts();
        let saved = self.entry(entry.id).is_some();
        let plan = MoneyPlan {
            id: EntityId::new_v7(),
            title: entry.title.clone(),
            cents: entry.cents,
            category: entry.category,
            place: entry.place,
            since: entry.day,
            parts,
        };
        let id = plan.id;
        if saved && entry.day <= today {
            let near = |part: &PlanPart| part.day.abs_diff(entry.day.day());
            let days = plan.parts.iter().map(near).enumerate();
            let at = days.min_by_key(|(_, far)| *far).map_or(0, |(at, _)| at);
            entry.cents = share_cents(plan.cents, &plan.parts)[at];
            entry.group = Some(id);
            entry.due = u8::try_from(at + 1)
                .ok()
                .map(|slice| (month_start(entry.day), slice));
            self.change(MoneyChange::SaveEntry(entry));
        } else if saved {
            self.change(MoneyChange::DeleteEntry(entry.id));
        }
        self.change(MoneyChange::SavePlan(plan));
        self.draft = None;
        self.select_plan(id, today);
    }

    fn delete_draft(&mut self) -> Option<Removed> {
        let chosen = self.draft.take()?.id?;
        let entry = self.entry(chosen)?.clone();
        let mut gone = self.next_parts(&entry);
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
            DueKind::Plan { id, month, slice } => self.plan(id).map(|plan| MoneyEntry {
                id: EntityId::new_v7(),
                title: due.title.clone(),
                cents: due.cents,
                category: due.category,
                place: plan.place,
                day: today,
                group: Some(id),
                part: None,
                due: Some((month, slice)),
                to: None,
            }),
            DueKind::CardBill(card) => Some(MoneyEntry {
                to: Some(card),
                id: EntityId::new_v7(),
                title: due.title.clone(),
                cents: due.cents,
                category: due.category,
                place: MoneyPlace::Bank,
                day: today,
                group: None,
                part: None,
                due: None,
            }),
        };
        if let Some(entry) = paid {
            self.change(MoneyChange::SaveEntry(entry));
        }
    }

    fn stop_plan(&mut self, id: EntityId) -> Option<Removed> {
        let plan = self.book.plans.iter().find(|plan| plan.id == id)?.clone();
        let months = self.book.plan_months.iter();
        let mut undo: Vec<_> = months
            .filter(|((of, _), _)| *of == id)
            .map(|((_, month), cents)| MoneyChange::SetPlanMonth(id, *month, Some(*cents)))
            .collect();
        self.change(MoneyChange::DeletePlan(id));
        self.plan_edit = None;
        let notice = format!("“{}” não se repete mais.", plan.title);
        undo.push(MoneyChange::SavePlan(plan));
        Some(Removed { notice, undo })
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
}

/// `23/12`; com o ano quando não é o corrente nem o mais próximo.
pub(super) fn day_text(day: NaiveDate) -> String {
    day.format("%d/%m/%Y").to_string()
}

/// Assunto mais comum de cada sentido, quando o nome não diz outro.
const fn usual_category(income: bool) -> MoneyCategory {
    if income {
        MoneyCategory::Salary
    } else {
        MoneyCategory::Food
    }
}

/// `done / total` preso entre zero e um.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
pub(super) fn ratio(done: i64, total: i64) -> f32 {
    if total <= 0 {
        return if done > 0 { 1.0 } else { 0.0 };
    }
    (done as f64 / total as f64).clamp(0.0, 1.0) as f32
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
    fn a_salary_is_split_received_and_changed_for_one_month() {
        let mut state = FinanceState::default();
        send(
            &mut state,
            [
                FinanceMessage::New(true),
                FinanceMessage::DraftTitle("Salário".to_string()),
                FinanceMessage::DraftValue("1.800".to_string()),
                FinanceMessage::DraftRepeat(Repeat::Monthly),
                FinanceMessage::Slice(SliceChange::Two(true)),
                FinanceMessage::Slice(SliceChange::Percent(-2)),
                FinanceMessage::SaveDraft,
            ],
        );
        // Nada é dado como recebido; a tela vai para o planejamento.
        assert_eq!(state.book.entries.len(), 0);
        assert_eq!(state.tab, FinanceTab::Plan);
        let days: Vec<_> = state.book.plans[0].slices();
        assert_eq!((days[0].day, days[0].percent), (23, 40));
        assert_eq!((days[1].day, days[1].percent), (31, 60));
        let dues = state.book.dues(today());
        assert_eq!((dues[0].cents, dues[1].cents), (72_000, 108_000));
        send(&mut state, [FinanceMessage::Settle(dues[0].kind)]);
        assert_eq!(state.book.dues(today()).len(), 1);

        send(
            &mut state,
            [
                FinanceMessage::PlanMonthOnly(true),
                FinanceMessage::PlanValue("2.000".to_string()),
                FinanceMessage::SavePlan,
            ],
        );
        assert_eq!(state.book.plans[0].cents, 180_000);
        assert_eq!(state.book.dues(today())[0].cents, 120_000);
        send(
            &mut state,
            [
                FinanceMessage::PlanValue("0".to_string()),
                FinanceMessage::SavePlan,
            ],
        );
        assert_eq!(state.book.dues(today()).len(), 0);

        let id = state.book.plans[0].id;
        let before = state.book.clone();
        let removed = state.update(FinanceMessage::StopPlan(id), today()).unwrap();
        assert_eq!(state.book.plan_months.len(), 0);
        for change in removed.undo {
            state.change(change);
        }
        assert_eq!(state.book, before);
    }

    #[test]
    fn a_bill_already_paid_settles_its_own_month() {
        let mut state = FinanceState::default();
        send(&mut state, typed("Aluguel 550 10/12"));
        send(
            &mut state,
            [
                FinanceMessage::DraftRepeat(Repeat::Monthly),
                FinanceMessage::SaveDraft,
            ],
        );
        assert_eq!(state.book.entries.len(), 1);
        assert_eq!(state.book.dues(today()).len(), 0);
        send(&mut state, typed("Internet 49,90 dia 26 todo mês"));
        assert_eq!(state.book.entries.len(), 1);
        assert_eq!(state.book.dues(today()).len(), 1);
    }

    #[test]
    fn the_name_picks_the_subject_until_the_person_does() {
        let mut state = FinanceState::default();
        let title = |text: &str| FinanceMessage::DraftTitle(text.to_string());
        let of = |state: &FinanceState| state.draft.as_ref().unwrap().category;
        send(&mut state, [FinanceMessage::New(false), title("Farmácia")]);
        assert_eq!(of(&state), MoneyCategory::Health);
        send(&mut state, [title("Salário")]);
        assert_eq!(of(&state), MoneyCategory::Health);
        let fun = FinanceMessage::DraftCategory(MoneyCategory::Fun);
        send(&mut state, [fun, title("Mercado")]);
        assert_eq!(of(&state), MoneyCategory::Fun);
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
    fn the_value_can_be_of_each_part_and_change_from_one_on() {
        let mut state = FinanceState::default();
        send(
            &mut state,
            [
                FinanceMessage::New(false),
                FinanceMessage::DraftTitle("Celular".to_string()),
                FinanceMessage::DraftValue("199,90".to_string()),
                FinanceMessage::DraftRepeat(Repeat::Parts),
                FinanceMessage::DraftParts(2),
                FinanceMessage::DraftEach(true),
                FinanceMessage::SaveDraft,
            ],
        );
        let cents = |state: &FinanceState| -> Vec<_> {
            let mut parts = state.book.entries.clone();
            parts.sort_by_key(|entry| entry.part);
            parts.iter().map(|entry| entry.cents).collect()
        };
        assert_eq!(cents(&state), [19_990; 4]);
        let second = state.book.entries.iter().find(|e| e.part == Some((2, 4)));
        let second = second.unwrap().id;
        send(
            &mut state,
            [
                FinanceMessage::Select(second),
                FinanceMessage::DraftValue("210".to_string()),
                FinanceMessage::DraftSpread(true),
                FinanceMessage::SaveDraft,
            ],
        );
        assert_eq!(cents(&state), [19_990, 21_000, 21_000, 21_000]);
        send(
            &mut state,
            [
                FinanceMessage::DraftSpread(false),
                FinanceMessage::DraftValue("150".to_string()),
                FinanceMessage::SaveDraft,
            ],
        );
        assert_eq!(cents(&state), [19_990, 15_000, 21_000, 21_000]);
    }

    #[test]
    fn money_can_change_places_without_being_spent() {
        let mut state = FinanceState::default();
        send(
            &mut state,
            [
                FinanceMessage::New(false),
                FinanceMessage::DraftWay(Way::Between),
                FinanceMessage::DraftValue("50".to_string()),
                FinanceMessage::DraftTo(MoneyPlace::Bank),
                FinanceMessage::SaveDraft,
            ],
        );
        assert!(state.draft.as_ref().unwrap().problem.is_some());
        send(
            &mut state,
            [
                FinanceMessage::DraftTo(MoneyPlace::Cash),
                FinanceMessage::SaveDraft,
            ],
        );
        assert_eq!(state.book.balance(MoneyPlace::Cash, today()), 5_000);
        assert_eq!(state.book.month(today(), today()).out, 0);
    }

    #[test]
    fn a_bill_that_repeats_can_be_made_in_the_plan() {
        let mut state = FinanceState::default();
        send(
            &mut state,
            [FinanceMessage::NewPlan(false), FinanceMessage::SavePlan],
        );
        assert!(state.plan_edit.as_ref().unwrap().problem.is_some());
        send(
            &mut state,
            [
                FinanceMessage::PlanTitle("Academia".to_string()),
                FinanceMessage::PlanValue("99,90".to_string()),
                FinanceMessage::Slice(SliceChange::Day(0, 2)),
                FinanceMessage::SavePlan,
            ],
        );
        let plan = state.book.plans[0].clone();
        assert_eq!((plan.cents, plan.category), (9_990, MoneyCategory::Health));
        assert_eq!(state.book.dues(today()).len(), 1);
        assert_eq!(state.plan_edit.as_ref().unwrap().id, Some(plan.id));
        send(
            &mut state,
            [
                FinanceMessage::PlanTitle("Pilates".to_string()),
                FinanceMessage::SavePlan,
            ],
        );
        assert_eq!(state.book.plans.len(), 1);
        assert_eq!(state.book.plans[0].title, "Pilates");
    }
}
