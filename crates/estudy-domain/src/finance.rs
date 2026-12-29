//! Finanças pessoais: lançamentos, contas que se repetem, limites, metas e o retrato do mês.
//!
//! Valores são centavos inteiros e sempre positivos; o sentido vem da categoria.

use chrono::{Datelike, Days, Months, NaiveDate};
use std::collections::BTreeMap;

use crate::EntityId;
use crate::quick_entry::normalize;

/// Dia da fatura de quem ainda não escolheu.
const DEFAULT_CARD_DAY: u32 = 10;
/// Maior valor aceito, em centavos: dez bilhões de reais.
const MAX_CENTS: i64 = 1_000_000_000_000;
/// Até quantos dias depois uma conta do mês anterior ainda aparece em aberto.
const LATE_DAYS: u64 = 10;
/// Máximo de parcelas de uma compra.
pub const MAX_PARTS: u8 = 48;

/// Assunto de um lançamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MoneyCategory {
    /// Aluguel, luz, internet.
    Housing,
    /// Mercado e refeições.
    Food,
    /// Ônibus, aplicativo, combustível.
    Transport,
    /// Livros, xerox, mensalidade.
    School,
    /// Lazer.
    Fun,
    /// Saúde.
    Health,
    /// O que não coube nas outras.
    Other,
    /// Dinheiro que entra, sem um tipo mais certo.
    Income,
    /// Salário.
    Salary,
    /// Bolsa de estudos, estágio ou monitoria.
    Scholarship,
    /// Trabalho extra.
    Gig,
    /// Algo vendido.
    Sale,
    /// Dinheiro ganho de presente.
    Gift,
    /// Pagamento da fatura: tira da conta e abate do cartão.
    CardBill,
    /// Dinheiro guardado para uma meta.
    Savings,
}

impl MoneyCategory {
    /// As que contam como gasto e podem ter limite.
    pub const SPENDING: [Self; 7] = [
        Self::Housing,
        Self::Food,
        Self::Transport,
        Self::School,
        Self::Fun,
        Self::Health,
        Self::Other,
    ];

    /// Tipos de entrada, na ordem em que aparecem.
    pub const INCOME: [Self; 6] = [
        Self::Salary,
        Self::Scholarship,
        Self::Gig,
        Self::Sale,
        Self::Gift,
        Self::Income,
    ];

    const KEYS: [(Self, &'static str); 15] = [
        (Self::Housing, "housing"),
        (Self::Food, "food"),
        (Self::Transport, "transport"),
        (Self::School, "school"),
        (Self::Fun, "fun"),
        (Self::Health, "health"),
        (Self::Other, "other"),
        (Self::Income, "income"),
        (Self::Salary, "salary"),
        (Self::Scholarship, "scholarship"),
        (Self::Gig, "gig"),
        (Self::Sale, "sale"),
        (Self::Gift, "gift"),
        (Self::CardBill, "card_bill"),
        (Self::Savings, "savings"),
    ];

    /// Nome gravado no banco.
    #[must_use]
    pub fn key(self) -> &'static str {
        key_of(&Self::KEYS, &self)
    }

    /// Categoria pelo nome gravado.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        from_key(&Self::KEYS, key)
    }

    /// Nome mostrado.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Housing => "Moradia",
            Self::Food => "Comida",
            Self::Transport => "Transporte",
            Self::School => "Faculdade",
            Self::Fun => "Lazer",
            Self::Health => "Saúde",
            Self::Other | Self::Income => "Outros",
            Self::Salary => "Salário",
            Self::Scholarship => "Bolsa",
            Self::Gig => "Trabalho extra",
            Self::Sale => "Venda",
            Self::Gift => "Presente",
            Self::CardBill => "Fatura",
            Self::Savings => "Guardado",
        }
    }
}

impl MoneyCategory {
    /// Se é dinheiro que entra.
    #[must_use]
    pub fn is_income(self) -> bool {
        Self::INCOME.contains(&self)
    }

    /// Se conta para `group`; [`Self::Income`] junta todas as entradas.
    #[must_use]
    pub fn belongs_to(self, group: Self) -> bool {
        self == group || (group == Self::Income && self.is_income())
    }
}

/// Onde o dinheiro está, ou de onde sai.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MoneyPlace {
    /// Conta do banco.
    Bank,
    /// Dinheiro vivo.
    Cash,
    /// Cartão de crédito: vira dívida até a fatura ser paga.
    Card,
}

impl MoneyPlace {
    /// Todos, na ordem em que aparecem.
    pub const ALL: [Self; 3] = [Self::Bank, Self::Cash, Self::Card];

    const KEYS: [(Self, &'static str); 3] = [
        (Self::Bank, "bank"),
        (Self::Cash, "cash"),
        (Self::Card, "card"),
    ];

    /// Nome gravado no banco.
    #[must_use]
    pub fn key(self) -> &'static str {
        key_of(&Self::KEYS, &self)
    }

    /// Lugar pelo nome gravado.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        from_key(&Self::KEYS, key)
    }

    /// Nome mostrado.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Bank => "Conta",
            Self::Cash => "Dinheiro",
            Self::Card => "Cartão",
        }
    }
}

fn key_of<T: PartialEq>(table: &[(T, &'static str)], item: &T) -> &'static str {
    table
        .iter()
        .find(|(known, _)| known == item)
        .map_or("", |(_, key)| key)
}

fn from_key<T: Copy>(table: &[(T, &'static str)], key: &str) -> Option<T> {
    let found = table.iter().find(|(_, known)| *known == key);
    found.map(|(item, _)| *item)
}

/// Um gasto, uma entrada, um pagamento de fatura ou um valor guardado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyEntry {
    /// Identificador.
    pub id: EntityId,
    /// O que foi.
    pub title: String,
    /// Valor em centavos, sempre positivo.
    pub cents: i64,
    /// Assunto.
    pub category: MoneyCategory,
    /// De onde saiu ou onde entrou.
    pub place: MoneyPlace,
    /// Dia.
    pub day: NaiveDate,
    /// Conta que se repete, compra parcelada ou meta a que pertence.
    pub group: Option<EntityId>,
    /// Parcela e total de parcelas.
    pub part: Option<(u8, u8)>,
    /// Mês e parte da conta que se repete que este lançamento quitou.
    pub due: Option<(NaiveDate, u8)>,
}

/// Parte do valor de uma conta que se repete e o dia em que ela cai.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanPart {
    /// Dia do mês.
    pub day: u32,
    /// Quanto do total, em centésimos; a última parte leva o que sobrar.
    pub percent: u8,
}

/// Conta que se repete todo mês.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyPlan {
    /// Identificador.
    pub id: EntityId,
    /// Nome.
    pub title: String,
    /// Valor esperado, em centavos.
    pub cents: i64,
    /// Assunto.
    pub category: MoneyCategory,
    /// De onde sai ou onde entra.
    pub place: MoneyPlace,
    /// Primeira vez; o dia do mês vem daqui quando não há partes.
    pub since: NaiveDate,
    /// Quando cai, se não for tudo no dia de `since`.
    pub parts: Vec<PlanPart>,
}

impl MoneyPlan {
    /// As partes, sempre ao menos uma.
    #[must_use]
    pub fn slices(&self) -> Vec<PlanPart> {
        if self.parts.is_empty() {
            return vec![PlanPart {
                day: self.since.day(),
                percent: 100,
            }];
        }
        self.parts.clone()
    }
}

/// Quanto cabe a cada parte; os centavos que sobram ficam na última.
#[must_use]
pub fn share_cents(cents: i64, parts: &[PlanPart]) -> Vec<i64> {
    let mut left = cents;
    let last = parts.len().saturating_sub(1);
    let shares = parts.iter().enumerate().map(|(at, part)| {
        let share = if at == last {
            left
        } else {
            cents * i64::from(part.percent) / 100
        };
        left -= share;
        share
    });
    shares.collect()
}

/// Algo para que a pessoa guarda dinheiro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyGoal {
    /// Identificador.
    pub id: EntityId,
    /// Nome.
    pub title: String,
    /// Quanto precisa juntar.
    pub target: i64,
    /// Quanto quer guardar por mês.
    pub monthly: i64,
}

/// Uma mudança nas finanças; a mesma vale para a memória e para o banco.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoneyChange {
    /// Cria ou troca um lançamento.
    SaveEntry(MoneyEntry),
    /// Apaga um lançamento.
    DeleteEntry(EntityId),
    /// Cria ou troca uma conta que se repete.
    SavePlan(MoneyPlan),
    /// Valor diferente só em um mês; `None` volta ao de sempre e zero pula o mês.
    SetPlanMonth(EntityId, NaiveDate, Option<i64>),
    /// Para de repetir; o que já foi lançado fica.
    DeletePlan(EntityId),
    /// Cria ou troca uma meta.
    SaveGoal(MoneyGoal),
    /// Apaga uma meta; o que foi guardado continua lançado.
    DeleteGoal(EntityId),
    /// Limite do mês; zero tira.
    SetLimit(MoneyCategory, i64),
    /// Quanto havia antes do primeiro lançamento.
    SetStart(MoneyPlace, i64),
    /// Dia em que a fatura vence.
    SetCardDay(u32),
}

/// Tudo o que a pessoa registrou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyBook {
    /// Lançamentos, do mais novo ao mais antigo.
    pub entries: Vec<MoneyEntry>,
    /// Contas que se repetem.
    pub plans: Vec<MoneyPlan>,
    /// Meses em que uma conta tem outro valor.
    pub plan_months: BTreeMap<(EntityId, NaiveDate), i64>,
    /// Metas.
    pub goals: Vec<MoneyGoal>,
    /// Limite de cada categoria no mês.
    pub limits: BTreeMap<MoneyCategory, i64>,
    /// Quanto havia em cada lugar antes do primeiro lançamento.
    pub starts: BTreeMap<MoneyPlace, i64>,
    /// Dia em que a fatura vence.
    pub card_day: u32,
}

impl Default for MoneyBook {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            plans: Vec::new(),
            plan_months: BTreeMap::new(),
            goals: Vec::new(),
            limits: BTreeMap::new(),
            starts: BTreeMap::new(),
            card_day: DEFAULT_CARD_DAY,
        }
    }
}

/// De onde vem algo que falta pagar ou receber.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DueKind {
    /// Parte de uma conta que se repete e ainda não foi lançada.
    Plan {
        /// Conta.
        id: EntityId,
        /// Primeiro dia do mês a que se refere.
        month: NaiveDate,
        /// Qual parte, a partir de um.
        slice: u8,
    },
    /// Lançamento com data adiante.
    Entry(EntityId),
    /// Fatura do cartão.
    CardBill,
}

/// Algo que falta pagar ou receber no mês.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyDue {
    /// Origem.
    pub kind: DueKind,
    /// Nome.
    pub title: String,
    /// Assunto.
    pub category: MoneyCategory,
    /// Vencimento.
    pub day: NaiveDate,
    /// Valor em centavos.
    pub cents: i64,
    /// Parte e total de partes, quando a conta cai em mais de um dia.
    pub part: Option<(u8, u8)>,
}

/// Compra parcelada ainda em andamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installments {
    /// Nome da compra.
    pub title: String,
    /// Valor da parcela corrente.
    pub cents: i64,
    /// Parcelas que já chegaram.
    pub done: u8,
    /// Total de parcelas.
    pub total: u8,
    /// Dia da última.
    pub last: NaiveDate,
}

/// Um mês em números.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyMonth {
    /// O que havia em conta e dinheiro quando o mês começou.
    pub opening: i64,
    /// Entrou.
    pub income: i64,
    /// Saiu da conta e do dinheiro, com faturas e valores guardados.
    pub out: i64,
    /// Falta pagar ou receber.
    pub dues: Vec<MoneyDue>,
}

impl MoneyMonth {
    /// Falta sair.
    #[must_use]
    pub fn to_pay(&self) -> i64 {
        self.dues_where(|category| !category.is_income())
    }

    /// Falta entrar.
    #[must_use]
    pub fn to_receive(&self) -> i64 {
        self.dues_where(MoneyCategory::is_income)
    }

    /// O que sobra depois de tudo o que falta.
    #[must_use]
    pub fn free(&self) -> i64 {
        self.opening + self.income - self.out + self.to_receive() - self.to_pay()
    }

    fn dues_where(&self, wanted: impl Fn(MoneyCategory) -> bool) -> i64 {
        let chosen = self.dues.iter().filter(|due| wanted(due.category));
        chosen.map(|due| due.cents).sum()
    }
}

/// Primeiro dia do mês de `day`.
#[must_use]
pub fn month_start(day: NaiveDate) -> NaiveDate {
    day - Days::new(u64::from(day.day0()))
}

/// Último dia do mês de `day`.
#[must_use]
pub fn month_end(day: NaiveDate) -> NaiveDate {
    month_start(day) + Months::new(1) - Days::new(1)
}

/// Dia `number` do mês, ou o último quando o mês é mais curto.
fn day_in(month: NaiveDate, number: u32) -> NaiveDate {
    let last = month_end(month);
    last.with_day(number.clamp(1, last.day())).unwrap_or(last)
}

impl MoneyBook {
    /// Aplica uma mudança.
    pub fn apply(&mut self, change: MoneyChange) {
        match change {
            MoneyChange::SaveEntry(entry) => {
                self.entries.retain(|known| known.id != entry.id);
                let at = self
                    .entries
                    .partition_point(|known| (known.day, known.id) > (entry.day, entry.id));
                self.entries.insert(at, entry);
            }
            MoneyChange::DeleteEntry(id) => self.entries.retain(|entry| entry.id != id),
            MoneyChange::SavePlan(plan) => {
                self.plans.retain(|known| known.id != plan.id);
                self.plans.push(plan);
                self.plans.sort_by_key(|plan| (plan.since.day(), plan.id));
            }
            MoneyChange::SetPlanMonth(id, month, Some(cents)) => {
                self.plan_months.insert((id, month_start(month)), cents);
            }
            MoneyChange::SetPlanMonth(id, month, None) => {
                self.plan_months.remove(&(id, month_start(month)));
            }
            MoneyChange::DeletePlan(id) => {
                self.plans.retain(|plan| plan.id != id);
                self.plan_months.retain(|(plan, _), _| *plan != id);
            }
            MoneyChange::SaveGoal(goal) => {
                self.goals.retain(|known| known.id != goal.id);
                self.goals.push(goal);
                self.goals.sort_by_key(|goal| goal.id);
            }
            MoneyChange::DeleteGoal(id) => self.goals.retain(|goal| goal.id != id),
            MoneyChange::SetLimit(category, 0) => {
                self.limits.remove(&category);
            }
            MoneyChange::SetLimit(category, cents) => {
                self.limits.insert(category, cents);
            }
            MoneyChange::SetStart(place, cents) => {
                self.starts.insert(place, cents);
            }
            MoneyChange::SetCardDay(day) => self.card_day = day.clamp(1, 31),
        }
    }

    /// Nada registrado ainda.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
            && self.plans.is_empty()
            && self.starts.values().all(|cents| *cents == 0)
    }

    /// Quanto há em um lugar ao fim de um dia; no cartão, a dívida aparece negativa.
    #[must_use]
    pub fn balance(&self, place: MoneyPlace, on: NaiveDate) -> i64 {
        let start = self.starts.get(&place).copied().unwrap_or(0);
        let until = self.entries.iter().filter(|entry| entry.day <= on);
        start + until.map(|entry| effect(entry, place)).sum::<i64>()
    }

    /// Conta e dinheiro juntos.
    #[must_use]
    pub fn at_hand(&self, on: NaiveDate) -> i64 {
        self.balance(MoneyPlace::Bank, on) + self.balance(MoneyPlace::Cash, on)
    }

    /// Valor de uma conta que se repete em um mês: o combinado só para ele ou o de sempre.
    #[must_use]
    pub fn expected(&self, plan: &MoneyPlan, month: NaiveDate) -> i64 {
        let only = self.plan_months.get(&(plan.id, month_start(month)));
        only.copied().unwrap_or(plan.cents)
    }

    /// As partes de uma conta que ainda não foram lançadas em um mês.
    fn open_slices(&self, plan: &MoneyPlan, month: NaiveDate) -> Vec<MoneyDue> {
        let slices = plan.slices();
        let shares = share_cents(self.expected(plan, month), &slices);
        let total = u8::try_from(slices.len()).unwrap_or(u8::MAX);
        (1..=total)
            .zip(slices.iter().zip(shares))
            .map(|(slice, (part, cents))| MoneyDue {
                kind: DueKind::Plan {
                    id: plan.id,
                    month,
                    slice,
                },
                title: plan.title.clone(),
                category: plan.category,
                day: day_in(month, part.day),
                cents,
                part: (total > 1).then_some((slice, total)),
            })
            .filter(|due| due.cents > 0 && due.day >= plan.since)
            .filter(|due| {
                let DueKind::Plan { slice, .. } = due.kind else {
                    return false;
                };
                let paid = |entry: &MoneyEntry| {
                    entry.group == Some(plan.id) && entry.due == Some((month, slice))
                };
                !self.entries.iter().any(paid)
            })
            .collect()
    }

    /// O que falta pagar ou receber no mês de `today`, com o que venceu há pouco no anterior.
    #[must_use]
    pub fn dues(&self, today: NaiveDate) -> Vec<MoneyDue> {
        let (from, to) = (month_start(today), month_end(today));
        let in_month = |entry: &&MoneyEntry| (from..=to).contains(&entry.day);
        // O salário do dia 30 pode cair no dia 2; depois disso, é conta esquecida.
        let recent = today - Days::new(LATE_DAYS);
        let mut dues: Vec<_> = [from - Months::new(1), from]
            .into_iter()
            .flat_map(|month| {
                let open = self.plans.iter().map(move |plan| (plan, month));
                open.flat_map(|(plan, month)| self.open_slices(plan, month))
            })
            .filter(|due| due.day >= from.min(recent))
            .collect();
        let ahead = self.entries.iter().filter(in_month).filter(|entry| {
            // O que ainda vai cair no cartão entra pela fatura.
            entry.day > today && entry.place != MoneyPlace::Card
        });
        dues.extend(ahead.map(|entry| MoneyDue {
            kind: DueKind::Entry(entry.id),
            title: entry.title.clone(),
            category: entry.category,
            day: entry.day,
            cents: entry.cents,
            part: None,
        }));
        dues.extend(self.card_bill(today));
        dues.sort_by_key(|due| due.day);
        dues
    }

    /// Compras até o vencimento deste mês que ainda não foram pagas.
    fn card_bill(&self, today: NaiveDate) -> Option<MoneyDue> {
        let day = day_in(today, self.card_day);
        let bought = self.balance(MoneyPlace::Card, day);
        let later: i64 = self
            .entries
            .iter()
            .filter(|entry| entry.day > day && entry.category == MoneyCategory::CardBill)
            .map(|entry| entry.cents)
            .sum();
        let cents = -(bought + later);
        (cents > 0).then(|| MoneyDue {
            kind: DueKind::CardBill,
            title: "Fatura do cartão".to_string(),
            category: MoneyCategory::CardBill,
            day,
            cents,
            part: None,
        })
    }

    /// Retrato de um mês. Só o mês de `today` tem contas em aberto.
    #[must_use]
    pub fn month(&self, month: NaiveDate, today: NaiveDate) -> MoneyMonth {
        let from = month_start(month);
        let current = from == month_start(today);
        let to = month_end(month).min(today);
        let lived = self
            .entries
            .iter()
            .filter(|entry| (from..=to).contains(&entry.day) && entry.place != MoneyPlace::Card);
        let (income, out): (Vec<_>, Vec<_>) = lived.partition(|entry| entry.category.is_income());
        let sum = |entries: Vec<&MoneyEntry>| entries.iter().map(|entry| entry.cents).sum();
        MoneyMonth {
            opening: self.at_hand(from - Days::new(1)),
            income: sum(income),
            out: sum(out),
            dues: if current {
                self.dues(today)
            } else {
                Vec::new()
            },
        }
    }

    /// Conta e dinheiro ao fim de cada dia do mês: o vivido e, no mês corrente, o previsto.
    #[must_use]
    pub fn daily(&self, month: NaiveDate, today: NaiveDate) -> (Vec<i64>, Vec<i64>) {
        let (from, to) = (month_start(month), month_end(month));
        let days = |from: NaiveDate, to: NaiveDate| from.iter_days().take_while(move |d| *d <= to);
        let lived: Vec<_> = days(from, to.min(today))
            .map(|day| self.at_hand(day))
            .collect();
        let now = lived.last().copied().unwrap_or(0);
        if to <= today {
            return (lived, Vec::new());
        }
        let dues = self.dues(today);
        let planned = days(today, to).map(|day| {
            // Conta vencida e não paga pesa a partir de hoje.
            let until = dues.iter().filter(|due| due.day <= day);
            now + until.map(signed).sum::<i64>()
        });
        (lived, planned.collect())
    }

    /// Gasto de uma categoria no mês, com o que foi no cartão.
    #[must_use]
    pub fn spent(&self, category: MoneyCategory, month: NaiveDate) -> i64 {
        let (from, to) = (month_start(month), month_end(month));
        self.entries
            .iter()
            .filter(|entry| entry.category.belongs_to(category) && (from..=to).contains(&entry.day))
            .map(|entry| entry.cents)
            .sum()
    }

    /// Média de uma categoria nos três meses anteriores; sem histórico, zero.
    #[must_use]
    pub fn average(&self, category: MoneyCategory, month: NaiveDate) -> i64 {
        let first = self.entries.last().map(|entry| month_start(entry.day));
        let months: Vec<_> = (1..=3)
            .map(|back| month_start(month) - Months::new(back))
            .filter(|month| first.is_some_and(|first| first <= *month))
            .collect();
        let total: i64 = months
            .iter()
            .map(|month| self.spent(category, *month))
            .sum();
        i64::try_from(months.len()).map_or(0, |count| total.checked_div(count).unwrap_or(0))
    }

    /// Entradas e gastos dos últimos `count` meses, do mais antigo ao mês pedido.
    #[must_use]
    pub fn history(&self, month: NaiveDate, count: u32) -> Vec<(NaiveDate, i64, i64)> {
        (0..count)
            .rev()
            .map(|back| month_start(month) - Months::new(back))
            .map(|month| {
                let spent = MoneyCategory::SPENDING.map(|category| self.spent(category, month));
                let income = self.spent(MoneyCategory::Income, month);
                (month, income, spent.iter().sum())
            })
            .collect()
    }

    /// Quanto já foi guardado para a meta.
    #[must_use]
    pub fn saved(&self, goal: EntityId) -> i64 {
        let parts = self.entries.iter().filter(|e| e.group == Some(goal));
        parts.map(|entry| entry.cents).sum()
    }

    /// Compras parceladas com parcelas a vencer.
    #[must_use]
    pub fn installments(&self, today: NaiveDate) -> Vec<Installments> {
        let mut groups: BTreeMap<EntityId, Vec<&MoneyEntry>> = BTreeMap::new();
        for entry in &self.entries {
            if let (Some(group), Some(_)) = (entry.group, entry.part) {
                groups.entry(group).or_default().push(entry);
            }
        }
        let open = groups.into_values().filter_map(|parts| {
            // Do mais novo ao mais antigo, como em `entries`.
            let last = parts.first().filter(|entry| entry.day > today)?;
            let now = parts.iter().find(|entry| entry.day <= today);
            let current = now.or(parts.last())?;
            Some(Installments {
                title: current.title.clone(),
                cents: current.cents,
                done: now.and_then(|entry| entry.part).map_or(0, |(at, _)| at),
                total: last.part.map_or(0, |(_, total)| total),
                last: last.day,
            })
        });
        open.collect()
    }

    /// Categoria do último lançamento com esse nome ou, sem ele, a das palavras conhecidas;
    /// `None` quando nada no nome ajuda.
    #[must_use]
    pub fn recall(&self, title: &str) -> Option<MoneyCategory> {
        let known = self
            .entries
            .iter()
            .filter(|entry| entry.group.is_none() || entry.part.is_none())
            .find(|entry| entry.title.to_lowercase() == title.to_lowercase());
        known.map_or_else(|| guess_by_words(title), |entry| Some(entry.category))
    }

    /// A categoria lembrada ou [`MoneyCategory::Other`].
    #[must_use]
    pub fn guess(&self, title: &str) -> MoneyCategory {
        self.recall(title).unwrap_or(MoneyCategory::Other)
    }

    /// Nomes mais usados desde `since`, com o valor e o assunto da última vez.
    #[must_use]
    pub fn usual(&self, income: bool, since: NaiveDate, count: usize) -> Vec<&MoneyEntry> {
        let mut known: Vec<(&MoneyEntry, usize)> = Vec::new();
        let recent = self.entries.iter().filter(|entry| {
            entry.day >= since
                && entry.part.is_none()
                && entry.category.is_income() == income
                && !matches!(
                    entry.category,
                    MoneyCategory::CardBill | MoneyCategory::Savings
                )
        });
        for entry in recent {
            match known.iter_mut().find(|(item, _)| item.title == entry.title) {
                Some((_, times)) => *times += 1,
                None => known.push((entry, 1)),
            }
        }
        known.sort_by_key(|(_, times)| std::cmp::Reverse(*times));
        known.truncate(count);
        known.into_iter().map(|(entry, _)| entry).collect()
    }
}

/// O que o lançamento muda em um lugar.
fn effect(entry: &MoneyEntry, place: MoneyPlace) -> i64 {
    let paid_bill = entry.category == MoneyCategory::CardBill && place == MoneyPlace::Card;
    if paid_bill {
        entry.cents
    } else if entry.place != place {
        0
    } else if entry.category.is_income() {
        entry.cents
    } else {
        -entry.cents
    }
}

fn signed(due: &MoneyDue) -> i64 {
    if due.category.is_income() {
        due.cents
    } else {
        -due.cents
    }
}

const WORDS: [(MoneyCategory, &[&str]); 10] = [
    (MoneyCategory::Salary, &["salario", "ordenado"]),
    (
        MoneyCategory::Scholarship,
        &["bolsa", "monitoria", "estagio"],
    ),
    (MoneyCategory::Gig, &["freela", "freelance", "bico"]),
    (MoneyCategory::Income, &["mesada", "reembolso"]),
    (
        MoneyCategory::Housing,
        &[
            "aluguel",
            "condominio",
            "luz",
            "agua",
            "internet",
            "gas",
            "celular",
            "energia",
        ],
    ),
    (
        MoneyCategory::Food,
        &[
            "mercado",
            "feira",
            "padaria",
            "almoco",
            "janta",
            "jantar",
            "lanche",
            "pizza",
            "cafe",
            "bandejao",
            "restaurante",
            "ifood",
            "acai",
        ],
    ),
    (
        MoneyCategory::Transport,
        &[
            "onibus",
            "passagem",
            "metro",
            "trem",
            "uber",
            "taxi",
            "gasolina",
            "combustivel",
            "estacionamento",
            "recarga",
            "pedagio",
        ],
    ),
    (
        MoneyCategory::School,
        &[
            "livro",
            "apostila",
            "xerox",
            "impressao",
            "curso",
            "mensalidade",
            "caderno",
            "papelaria",
        ],
    ),
    (
        MoneyCategory::Fun,
        &[
            "cinema",
            "show",
            "bar",
            "jogo",
            "festa",
            "viagem",
            "streaming",
            "netflix",
            "spotify",
        ],
    ),
    (
        MoneyCategory::Health,
        &[
            "farmacia", "remedio", "medico", "dentista", "academia", "consulta", "exame",
        ],
    ),
];

fn guess_by_words(title: &str) -> Option<MoneyCategory> {
    let words: Vec<_> = title.split_whitespace().map(normalize).collect();
    let known = |list: &[&str]| words.iter().any(|word| list.contains(&word.as_str()));
    let found = WORDS.iter().find(|(_, list)| known(list));
    found.map(|(category, _)| *category)
}

/// Lançamento escrito em uma linha, como `Mercado 84,90 ontem` ou `Fone 252 6x cartão`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyLine {
    /// O que foi.
    pub title: String,
    /// Valor em centavos; em parcelas, o total.
    pub cents: i64,
    /// Escrito com `+`: é entrada.
    pub income: bool,
    /// De onde sai.
    pub place: MoneyPlace,
    /// Dia.
    pub day: NaiveDate,
    /// Quantas parcelas; `1` é à vista.
    pub parts: u8,
    /// Escrito com `todo mês`: a conta se repete.
    pub monthly: bool,
}

/// Lê uma linha: nome, valor e, depois do valor, dia, lugar e parcelas.
#[must_use]
pub fn parse_money_line(text: &str, today: NaiveDate) -> Option<MoneyLine> {
    let words: Vec<&str> = text
        .split_whitespace()
        .filter(|word| *word != "R$")
        .collect();
    let plain: Vec<String> = words.iter().map(|word| normalize(word)).collect();
    let after_day = |at: usize| at > 0 && plain[at - 1] == "dia";
    let (at, cents) = (0..words.len())
        .rev()
        .filter(|at| !after_day(*at))
        .find_map(|at| Some((at, parse_cents(words[at])?)))?;
    let mut line = MoneyLine {
        title: String::new(),
        cents,
        income: words[at].starts_with('+'),
        place: MoneyPlace::Bank,
        day: today,
        parts: 1,
        monthly: false,
    };
    let mut title = words[..at].to_vec();
    let mut rest = at + 1;
    while let Some(word) = plain.get(rest) {
        match word.as_str() {
            "hoje" | "no" | "na" | "em" | "de" | "dia" | "todo" => {}
            "mes" | "mensal" => line.monthly = true,
            "ontem" => line.day = today - Days::new(1),
            "anteontem" => line.day = today - Days::new(2),
            "cartao" | "credito" => line.place = MoneyPlace::Card,
            "dinheiro" => line.place = MoneyPlace::Cash,
            "conta" | "pix" | "debito" => line.place = MoneyPlace::Bank,
            other => {
                if let Some(parts) = parse_parts(other) {
                    line.parts = parts;
                } else if let Some(day) = parse_money_day(other, today) {
                    line.day = day;
                } else {
                    title.push(words[rest]);
                }
            }
        }
        rest += 1;
    }
    line.title = title.join(" ").trim_end_matches([',', ':']).to_string();
    (!line.title.is_empty()).then_some(line)
}

/// `6x`: de 2 a [`MAX_PARTS`] parcelas.
fn parse_parts(word: &str) -> Option<u8> {
    let count = word.strip_suffix('x')?.parse().ok()?;
    (2..=MAX_PARTS).contains(&count).then_some(count)
}

/// `23`, `23/12` ou `23/12/2026`. Sem ano, vale o dia mais perto de hoje.
#[must_use]
pub fn parse_money_day(text: &str, today: NaiveDate) -> Option<NaiveDate> {
    let numbers = text
        .trim()
        .split('/')
        .map(|part| part.parse::<u32>().ok())
        .collect::<Option<Vec<_>>>()?;
    match numbers[..] {
        [day] => today.with_day(day),
        [day, month] => [-1, 0, 1]
            .into_iter()
            .filter_map(|shift| NaiveDate::from_ymd_opt(today.year() + shift, month, day))
            .min_by_key(|date| (*date - today).num_days().abs()),
        [day, month, year] => NaiveDate::from_ymd_opt(i32::try_from(year).ok()?, month, day)
            .filter(|date| (2000..2200).contains(&date.year())),
        _ => None,
    }
}

/// `84,90`, `1.234,56`, `R$ 20`, `12.5` ou `+650` em centavos; zero e negativos ficam de fora.
#[must_use]
pub fn parse_cents(text: &str) -> Option<i64> {
    let text = text.trim().trim_start_matches('+');
    let text = text.strip_prefix("R$").unwrap_or(text).trim();
    let text = text.trim_end_matches([',', '.', ';']);
    let (whole, decimals) = match text.rsplit_once(',') {
        Some((whole, decimals)) => (whole, decimals),
        // `1.200` é mil e duzentos; `12.5`, doze e cinquenta.
        None => match text.rsplit_once('.') {
            Some((whole, decimals)) if decimals.len() < 3 => (whole, decimals),
            _ => (text, ""),
        },
    };
    let mut groups = whole.split('.');
    let first = groups.next()?;
    let grouped =
        groups.all(|group| group.len() == 3) && (whole.len() == first.len() || first.len() <= 3);
    let digits: String = whole.split('.').collect();
    let all_digits = |text: &str| text.chars().all(|c| c.is_ascii_digit());
    if digits.is_empty() || !grouped || !all_digits(&digits) || !all_digits(decimals) {
        return None;
    }
    let hundredths = match decimals.len() {
        0 => 0,
        1 => decimals.parse::<i64>().ok()? * 10,
        2 => decimals.parse().ok()?,
        _ => return None,
    };
    let cents = digits.parse::<i64>().ok()?.checked_mul(100)? + hundredths;
    (1..=MAX_CENTS).contains(&cents).then_some(cents)
}

/// `123456` vira `1.234,56`; o sinal fica na frente.
#[must_use]
pub fn format_cents(cents: i64) -> String {
    let (whole, rest) = (cents.unsigned_abs() / 100, cents.unsigned_abs() % 100);
    let digits = whole.to_string();
    let mut grouped = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(digit);
    }
    let sign = if cents < 0 { "−" } else { "" };
    format!("{sign}{grouped},{rest:02}")
}

/// Meta escrita em uma linha: `Notebook 3500 200` é quanto juntar e quanto por mês.
/// Sem o segundo valor, divide em doze meses.
#[must_use]
pub fn parse_goal(text: &str) -> Option<MoneyGoal> {
    let (mut title, mut values) = (Vec::new(), Vec::new());
    for word in text.split_whitespace().filter(|word| *word != "R$") {
        match parse_cents(word) {
            Some(cents) if !title.is_empty() => values.push(cents),
            _ if values.is_empty() => title.push(word),
            // `por mês` depois dos valores.
            _ => {}
        }
    }
    let target = *values.first()?;
    let monthly = values
        .get(1)
        .copied()
        .unwrap_or(target / 12)
        .clamp(1, target);
    Some(MoneyGoal {
        id: EntityId::new_v7(),
        title: title.join(" "),
        target,
        monthly,
    })
}

/// Divide uma compra em parcelas mensais; os centavos que sobram vão na primeira.
#[must_use]
pub fn split_in_parts(entry: &MoneyEntry, parts: u8) -> Vec<MoneyEntry> {
    let group = Some(EntityId::new_v7());
    let count = i64::from(parts.max(1));
    let (each, rest) = (entry.cents / count, entry.cents % count);
    (1..=parts.max(1))
        .map(|at| {
            let first = at == 1;
            MoneyEntry {
                id: if first { entry.id } else { EntityId::new_v7() },
                cents: if first { each + rest } else { each },
                day: entry.day + Months::new(u32::from(at) - 1),
                group,
                part: Some((at, parts)),
                ..entry.clone()
            }
        })
        .filter(|part| part.cents > 0)
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn day(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, month, day).unwrap()
    }

    fn entry(
        title: &str,
        cents: i64,
        category: MoneyCategory,
        place: MoneyPlace,
        day: NaiveDate,
    ) -> MoneyEntry {
        MoneyEntry {
            id: EntityId::new_v7(),
            title: title.to_string(),
            cents,
            category,
            place,
            day,
            group: None,
            part: None,
            due: None,
        }
    }

    fn plan(title: &str, cents: i64, category: MoneyCategory, since: NaiveDate) -> MoneyPlan {
        MoneyPlan {
            id: EntityId::new_v7(),
            title: title.to_string(),
            cents,
            category,
            place: MoneyPlace::Bank,
            since,
            parts: Vec::new(),
        }
    }

    /// Dezembro com bolsa, mercado, cinema no cartão e internet a vencer.
    fn december() -> MoneyBook {
        let mut book = MoneyBook::default();
        for change in [
            MoneyChange::SetStart(MoneyPlace::Bank, 12_000),
            MoneyChange::SetCardDay(28),
            MoneyChange::SaveEntry(entry(
                "Bolsa",
                120_000,
                MoneyCategory::Income,
                MoneyPlace::Bank,
                day(12, 5),
            )),
            MoneyChange::SaveEntry(entry(
                "Mercado",
                8_490,
                MoneyCategory::Food,
                MoneyPlace::Bank,
                day(12, 23),
            )),
            MoneyChange::SaveEntry(entry(
                "Cinema",
                3_200,
                MoneyCategory::Fun,
                MoneyPlace::Card,
                day(12, 22),
            )),
            MoneyChange::SavePlan(plan("Internet", 4_990, MoneyCategory::Housing, day(11, 26))),
        ] {
            book.apply(change);
        }
        book
    }

    #[test]
    fn a_line_brings_name_value_day_place_and_parts() {
        let today = day(12, 23);
        let line = parse_money_line("Mercado 84,90 ontem", today).unwrap();
        assert_eq!((line.title.as_str(), line.cents), ("Mercado", 8_490));
        assert_eq!((line.day, line.place), (day(12, 22), MoneyPlace::Bank));
        let line = parse_money_line("Fone de ouvido R$ 1.252,00 6x no cartão", today).unwrap();
        assert_eq!((line.cents, line.parts), (125_200, 6));
        assert_eq!(line.place, MoneyPlace::Card);
        assert_eq!(line.title, "Fone de ouvido");
        let line = parse_money_line("Bolsa +650 dia 10", today).unwrap();
        assert!(line.income);
        assert_eq!((line.cents, line.day), (65_000, day(12, 10)));
        let line = parse_money_line("Linha 4 5,50 02/12", today).unwrap();
        assert_eq!((line.title.as_str(), line.cents), ("Linha 4", 550));
        assert_eq!(line.day, day(12, 2));
        assert_eq!(parse_money_line("20 pão", today).unwrap().title, "pão");
        for text in ["Mercado", "84,90", "", "Mercado 0", "Mercado -5"] {
            assert_eq!(parse_money_line(text, today), None, "{text}");
        }
    }

    #[test]
    fn a_day_without_year_is_the_nearest_one() {
        let january = NaiveDate::from_ymd_opt(2027, 1, 3).unwrap();
        assert_eq!(parse_money_day("28/12", january), Some(day(12, 28)));
        assert_eq!(parse_money_day("31/02", january), None);
        assert_eq!(parse_money_day("abc", january), None);
    }

    #[test]
    fn values_are_read_and_written_the_brazilian_way() {
        for (text, cents) in [
            ("20", 2_000),
            ("12.5", 1_250),
            ("1.200", 120_000),
            ("1.234,56", 123_456),
            ("R$7,05", 705),
        ] {
            assert_eq!(parse_cents(text), Some(cents), "{text}");
        }
        for text in [
            "",
            ",",
            "1,234",
            "12a",
            "1.2.3",
            "-4",
            "99999999999999999999",
        ] {
            assert_eq!(parse_cents(text), None, "{text}");
        }
        assert_eq!(format_cents(123_456_789), "1.234.567,89");
        assert_eq!(format_cents(-705), "−7,05");
    }

    #[test]
    fn what_is_free_already_counts_bills_and_the_card() {
        let book = december();
        let month = book.month(day(12, 1), day(12, 23));
        assert_eq!(
            (month.opening, month.income, month.out),
            (12_000, 120_000, 8_490)
        );
        let titles: Vec<_> = month.dues.iter().map(|due| due.title.as_str()).collect();
        assert_eq!(titles, ["Internet", "Fatura do cartão"]);
        assert_eq!(month.free(), 132_000 - 8_490 - 4_990 - 3_200);
        // O previsto do último dia é o mesmo número.
        let (lived, planned) = book.daily(day(12, 1), day(12, 23));
        assert_eq!((lived.len(), planned.len()), (23, 9));
        assert_eq!(planned.last(), Some(&month.free()));
    }

    #[test]
    fn paying_moves_the_money_without_counting_twice() {
        let mut book = december();
        let today = day(12, 23);
        let free = book.month(today, today).free();
        let mut paid = entry(
            "Internet",
            4_990,
            MoneyCategory::Housing,
            MoneyPlace::Bank,
            today,
        );
        paid.group = Some(book.plans[0].id);
        paid.due = Some((day(12, 1), 1));
        book.apply(MoneyChange::SaveEntry(paid));
        book.apply(MoneyChange::SaveEntry(entry(
            "Fatura do cartão",
            3_200,
            MoneyCategory::CardBill,
            MoneyPlace::Bank,
            today,
        )));
        let month = book.month(today, today);
        assert_eq!(month.dues.len(), 0);
        assert_eq!(month.free(), free);
        assert_eq!(book.balance(MoneyPlace::Card, today), 0);
        // O cinema continua sendo o gasto; pagar a fatura não é outro.
        let (_, _, spent) = book.history(today, 1)[0];
        assert_eq!(spent, 8_490 + 3_200 + 4_990);
    }

    #[test]
    fn a_bill_paid_late_still_closes_the_month() {
        let mut book = december();
        let today = day(12, 30);
        book.apply(MoneyChange::SaveEntry(entry(
            "Fatura do cartão",
            3_200,
            MoneyCategory::CardBill,
            MoneyPlace::Bank,
            today,
        )));
        let dues = book.dues(today);
        assert!(dues.iter().all(|due| due.kind != DueKind::CardBill));
    }

    #[test]
    fn parts_add_up_and_only_the_open_ones_are_listed() {
        let bought = entry(
            "Fone",
            10_000,
            MoneyCategory::Fun,
            MoneyPlace::Card,
            NaiveDate::from_ymd_opt(2026, 10, 31).unwrap(),
        );
        let parts = split_in_parts(&bought, 3);
        assert_eq!(parts.iter().map(|part| part.cents).sum::<i64>(), 10_000);
        assert_eq!(parts[0].id, bought.id);
        assert_eq!(parts[1].day, day(11, 30));
        let mut book = MoneyBook::default();
        for part in parts {
            book.apply(MoneyChange::SaveEntry(part));
        }
        let open = book.installments(day(12, 1));
        assert_eq!((open[0].done, open[0].total, open[0].cents), (2, 3, 3_333));
        assert_eq!(book.installments(day(12, 31)).len(), 0);
    }

    /// Salário de 1.800: 40% no dia 5 e o resto no dia 20, desde outubro.
    fn salary() -> (MoneyBook, EntityId) {
        let mut pay = plan("Salário", 180_000, MoneyCategory::Salary, day(10, 1));
        pay.parts = [(5, 40), (20, 60)]
            .map(|(day, percent)| PlanPart { day, percent })
            .to_vec();
        let id = pay.id;
        let mut book = MoneyBook::default();
        book.apply(MoneyChange::SavePlan(pay));
        (book, id)
    }

    fn receive(book: &mut MoneyBook, due: &MoneyDue, today: NaiveDate) -> EntityId {
        let DueKind::Plan { id, month, slice } = due.kind else {
            unreachable!()
        };
        let mut got = entry(&due.title, due.cents, due.category, MoneyPlace::Bank, today);
        (got.group, got.due) = (Some(id), Some((month, slice)));
        let entry = got.id;
        book.apply(MoneyChange::SaveEntry(got));
        entry
    }

    #[test]
    fn a_salary_in_two_parts_is_received_one_at_a_time() {
        let (mut book, _) = salary();
        let today = day(12, 18);
        let dues = book.dues(today);
        let shown: Vec<_> = dues.iter().map(|due| (due.day, due.cents)).collect();
        assert_eq!(shown, [(day(12, 5), 72_000), (day(12, 20), 108_000)]);
        assert_eq!(dues[1].part, Some((2, 2)));
        let first = receive(&mut book, &dues[0], today);
        assert_eq!(book.dues(today).len(), 1);
        assert_eq!(book.month(today, today).free(), 180_000);
        // Apagar o lançamento reabre a parte.
        book.apply(MoneyChange::DeleteEntry(first));
        assert_eq!(book.dues(today).len(), 2);
    }

    #[test]
    fn a_month_can_have_its_own_value_or_none_at_all() {
        let (mut book, id) = salary();
        let total = |book: &MoneyBook, on| book.dues(on).iter().map(|due| due.cents).sum::<i64>();
        book.apply(MoneyChange::SetPlanMonth(id, day(12, 18), Some(200_001)));
        let dues = book.dues(day(12, 18));
        assert_eq!((dues[0].cents, dues[1].cents), (80_000, 120_001));
        assert_eq!(total(&book, day(11, 18)), 180_000);
        book.apply(MoneyChange::SetPlanMonth(id, day(12, 1), Some(0)));
        assert_eq!(total(&book, day(12, 18)), 0);
        book.apply(MoneyChange::SetPlanMonth(id, day(12, 1), None));
        assert_eq!(total(&book, day(12, 18)), 180_000);
    }

    #[test]
    fn a_part_due_last_month_stays_open_for_a_few_days() {
        let (mut book, _) = salary();
        let days = |book: &MoneyBook, on: NaiveDate| -> Vec<_> {
            book.dues(on).iter().map(|due| due.day).collect()
        };
        let now = [day(12, 5), day(12, 20)];
        assert_eq!(days(&book, day(12, 1)), now);
        let (mut late, id) = (book.plans[0].clone(), book.plans[0].id);
        late.parts[1].day = 30;
        book.apply(MoneyChange::SavePlan(late));
        assert_eq!(
            days(&book, day(12, 2)),
            [day(11, 30), day(12, 5), day(12, 30)]
        );
        assert_eq!(days(&book, day(12, 25)), [day(12, 5), day(12, 30)]);
        // Antes do começo não há o que receber.
        book.plans[0].since = day(12, 10);
        assert_eq!(days(&book, day(12, 12)), [day(12, 30)]);
        assert_eq!(book.plans[0].id, id);
    }

    #[test]
    fn every_kind_of_income_counts_as_money_coming_in() {
        let mut book = december();
        book.apply(MoneyChange::SaveEntry(entry(
            "Freela",
            30_000,
            MoneyCategory::Gig,
            MoneyPlace::Bank,
            day(12, 9),
        )));
        let month = book.month(day(12, 1), day(12, 23));
        assert_eq!(month.income, 150_000);
        assert_eq!(book.spent(MoneyCategory::Income, day(12, 1)), 150_000);
        assert_eq!(book.guess("Salário de dezembro"), MoneyCategory::Salary);
        assert_eq!(book.usual(true, day(12, 1), 1).len(), 1);
        assert!(
            parse_money_line("Aluguel 550 dia 10 todo mês", day(12, 1))
                .unwrap()
                .monthly
        );
    }

    #[test]
    fn a_plan_in_day_31_fits_short_months() {
        let mut book = MoneyBook::default();
        book.apply(MoneyChange::SavePlan(plan(
            "Aluguel",
            55_000,
            MoneyCategory::Housing,
            day(1, 31),
        )));
        // O de janeiro, sem pagar, ainda aparece por uns dias.
        let days: Vec<_> = book.dues(day(2, 3)).iter().map(|due| due.day).collect();
        assert_eq!(days, [day(1, 31), day(2, 28)]);
        // Antes de começar, ela não existe.
        let before = NaiveDate::from_ymd_opt(2025, 12, 5).unwrap();
        assert_eq!(book.dues(before).len(), 0);
    }

    #[test]
    fn the_category_comes_from_the_last_time_or_from_the_words() {
        let mut book = MoneyBook::default();
        assert_eq!(book.guess("Mercado"), MoneyCategory::Food);
        assert_eq!(book.guess("Ônibus"), MoneyCategory::Transport);
        assert_eq!(book.guess("Presente da Ana"), MoneyCategory::Other);
        book.apply(MoneyChange::SaveEntry(entry(
            "Mercado",
            100,
            MoneyCategory::Housing,
            MoneyPlace::Bank,
            day(12, 1),
        )));
        assert_eq!(book.guess("mercado"), MoneyCategory::Housing);
    }

    #[test]
    fn a_goal_takes_the_total_and_the_monthly_value() {
        let goal = parse_goal("Notebook 3.500 200 por mês").unwrap();
        assert_eq!((goal.target, goal.monthly), (350_000, 20_000));
        assert_eq!(goal.title, "Notebook");
        assert_eq!(parse_goal("Viagem 1200").unwrap().monthly, 10_000);
        assert_eq!(parse_goal("Viagem"), None);
    }
}
