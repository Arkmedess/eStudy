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
    /// Dinheiro que entra.
    Income,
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

    const KEYS: [(Self, &'static str); 10] = [
        (Self::Housing, "housing"),
        (Self::Food, "food"),
        (Self::Transport, "transport"),
        (Self::School, "school"),
        (Self::Fun, "fun"),
        (Self::Health, "health"),
        (Self::Other, "other"),
        (Self::Income, "income"),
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
            Self::Other => "Outros",
            Self::Income => "Entrada",
            Self::CardBill => "Fatura",
            Self::Savings => "Guardado",
        }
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
    /// Primeira vez; o dia do mês vem daqui.
    pub since: NaiveDate,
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
    /// Conta que se repete e ainda não foi lançada no mês.
    Plan(EntityId),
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
        self.dues_where(|category| category != MoneyCategory::Income)
    }

    /// Falta entrar.
    #[must_use]
    pub fn to_receive(&self) -> i64 {
        self.dues_where(|category| category == MoneyCategory::Income)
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
            MoneyChange::DeletePlan(id) => self.plans.retain(|plan| plan.id != id),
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

    /// Valor que se espera de uma conta que se repete: o da última vez.
    #[must_use]
    pub fn expected(&self, plan: &MoneyPlan) -> i64 {
        let last = self.entries.iter().find(|e| e.group == Some(plan.id));
        last.map_or(plan.cents, |entry| entry.cents)
    }

    /// O que falta pagar ou receber no mês de `today`.
    #[must_use]
    pub fn dues(&self, today: NaiveDate) -> Vec<MoneyDue> {
        let (from, to) = (month_start(today), month_end(today));
        let in_month = |entry: &&MoneyEntry| (from..=to).contains(&entry.day);
        let mut dues: Vec<_> = self
            .plans
            .iter()
            .filter(|plan| month_start(plan.since) <= from)
            .filter(|plan| {
                let mut month = self.entries.iter().filter(in_month);
                !month.any(|entry| entry.group == Some(plan.id))
            })
            .map(|plan| MoneyDue {
                kind: DueKind::Plan(plan.id),
                title: plan.title.clone(),
                category: plan.category,
                day: day_in(today, plan.since.day()),
                cents: self.expected(plan),
            })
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
        let (income, out): (Vec<_>, Vec<_>) =
            lived.partition(|entry| entry.category == MoneyCategory::Income);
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
            .filter(|entry| entry.category == category && (from..=to).contains(&entry.day))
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

    /// Categoria do último lançamento com esse nome ou, sem ele, a das palavras conhecidas.
    #[must_use]
    pub fn guess(&self, title: &str) -> MoneyCategory {
        let known = self
            .entries
            .iter()
            .filter(|entry| entry.group.is_none() || entry.part.is_none())
            .find(|entry| entry.title.to_lowercase() == title.to_lowercase());
        known.map_or_else(|| guess_by_words(title), |entry| entry.category)
    }
}

/// O que o lançamento muda em um lugar.
fn effect(entry: &MoneyEntry, place: MoneyPlace) -> i64 {
    let paid_bill = entry.category == MoneyCategory::CardBill && place == MoneyPlace::Card;
    if paid_bill {
        entry.cents
    } else if entry.place != place {
        0
    } else if entry.category == MoneyCategory::Income {
        entry.cents
    } else {
        -entry.cents
    }
}

fn signed(due: &MoneyDue) -> i64 {
    if due.category == MoneyCategory::Income {
        due.cents
    } else {
        -due.cents
    }
}

const WORDS: [(MoneyCategory, &[&str]); 7] = [
    (
        MoneyCategory::Income,
        &[
            "salario",
            "bolsa",
            "mesada",
            "monitoria",
            "estagio",
            "freela",
            "reembolso",
        ],
    ),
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

fn guess_by_words(title: &str) -> MoneyCategory {
    let words: Vec<_> = title.split_whitespace().map(normalize).collect();
    let known = |list: &[&str]| words.iter().any(|word| list.contains(&word.as_str()));
    let found = WORDS.iter().find(|(_, list)| known(list));
    found.map_or(MoneyCategory::Other, |(category, _)| *category)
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
    };
    let mut title = words[..at].to_vec();
    let mut rest = at + 1;
    while let Some(word) = plain.get(rest) {
        match word.as_str() {
            "hoje" | "no" | "na" | "em" | "de" | "dia" => {}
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

    #[test]
    fn a_plan_in_day_31_fits_short_months() {
        let mut book = MoneyBook::default();
        book.apply(MoneyChange::SavePlan(plan(
            "Aluguel",
            55_000,
            MoneyCategory::Housing,
            day(1, 31),
        )));
        assert_eq!(book.dues(day(2, 3))[0].day, day(2, 28));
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
