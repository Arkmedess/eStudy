//! Dinheiro de exemplo.

use chrono::Days;
use estudy_domain::MoneyGoal;

use super::{
    EntityId, FinanceState, MoneyCategory, MoneyChange, MoneyEntry, MoneyPlace, MoneyPlan, Months,
    NaiveDate, month_start,
};

impl FinanceState {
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
