//! Regras puras do módulo de Hábitos (constância semanal, sequência e aderência mensal).

use chrono::{Datelike, Duration, NaiveDate};
use std::collections::BTreeSet;

use crate::ids::EntityId;

/// Hábito recorrente acompanhado diariamente pelo usuário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Habit {
    /// Identificador cronológico (`UUIDv7`).
    pub id: EntityId,
    /// Nome curto do hábito (ex.: `Leitura`, `Academia`, `Estudar Inglês`).
    pub title: String,
    /// Descrição ou meta diária (ex.: `20 minutos por dia`).
    pub subtitle: String,
    /// Índice estável da cor de categoria (`0..7`).
    pub color_index: usize,
    /// Meta de dias ativos por semana (`1..=7`).
    pub weekly_goal: u8,
    /// Datas concluídas (`YYYY-MM-DD`).
    pub completed_dates: BTreeSet<NaiveDate>,
}

impl Habit {
    /// Verifica se o hábito foi cumprido na data informada.
    #[must_use]
    pub fn is_done_on(&self, date: NaiveDate) -> bool {
        self.completed_dates.contains(&date)
    }

    /// Alterna a conclusão do hábito na data informada e retorna o novo estado.
    pub fn toggle_on(&mut self, date: NaiveDate) -> bool {
        if self.completed_dates.remove(&date) {
            false
        } else {
            self.completed_dates.insert(date);
            true
        }
    }

    /// Calcula a sequência atual de dias consecutivos até `today` (ou ontem se hoje ainda não foi marcado).
    #[must_use]
    pub fn current_streak(&self, today: NaiveDate) -> u32 {
        let mut cursor = if self.is_done_on(today) {
            today
        } else {
            today - Duration::days(1)
        };
        let mut streak = 0_u32;
        while self.is_done_on(cursor) {
            streak += 1;
            cursor -= Duration::days(1);
        }
        streak
    }

    /// Sequência na unidade da meta: dias para o diário, semanas na meta para os demais.
    #[must_use]
    pub fn streak(&self, today: NaiveDate) -> Streak {
        if self.weekly_goal >= 7 {
            return Streak::Days(self.current_streak(today));
        }
        let goal = self.weekly_goal.max(1);
        let mut monday = today - Duration::days(i64::from(today.weekday().num_days_from_monday()));
        // A semana em curso só conta quando já bateu a meta; antes disso não quebra nada.
        let mut weeks = u32::from(self.completions_in_week(today) >= goal);
        loop {
            monday -= Duration::days(7);
            if self.completions_in_week(monday + Duration::days(6)) < goal {
                return Streak::Weeks(weeks);
            }
            weeks += 1;
        }
    }

    /// Quanto da meta foi cumprido nos últimos `days` dias, de 0 a 1.
    #[must_use]
    pub fn goal_share(&self, today: NaiveDate, days: u16) -> f32 {
        let first = today - Duration::days(i64::from(days.max(1)) - 1);
        let done = self.completed_dates.range(first..=today).count();
        let expected = f32::from(days.max(1)) * f32::from(self.weekly_goal.clamp(1, 7)) / 7.0;
        let done = u16::try_from(done).unwrap_or(u16::MAX);
        (f32::from(done) / expected).min(1.0)
    }

    /// Maior número de dias seguidos já marcado.
    #[must_use]
    pub fn longest_run(&self) -> u32 {
        let mut best = 0_u32;
        let mut run = 0_u32;
        let mut previous: Option<NaiveDate> = None;
        for date in &self.completed_dates {
            let follows = previous.and_then(|p| p.succ_opt()) == Some(*date);
            run = if follows { run + 1 } else { 1 };
            best = best.max(run);
            previous = Some(*date);
        }
        best
    }

    /// Ainda pede atenção hoje: não foi feito e a meta da semana não fechou.
    #[must_use]
    pub fn is_due(&self, today: NaiveDate) -> bool {
        !self.is_done_on(today) && self.completions_in_week(today) < self.weekly_goal
    }

    /// Se a atividade feita em outro módulo conta para este hábito.
    #[must_use]
    pub fn follows(&self, activity: HabitActivity<'_>) -> bool {
        let title = self.title.trim().to_lowercase();
        match activity {
            HabitActivity::Reading => {
                title.contains("leitura") || title.split_whitespace().next() == Some("ler")
            }
            HabitActivity::Study(subject) => {
                let subject = subject.trim().to_lowercase();
                matches!(title.as_str(), "estudar" | "estudo" | "estudos")
                    || (!subject.is_empty() && title.contains(&subject))
                    || studies_part_of(&title, &subject)
            }
        }
    }

    /// O hábito escrito como se digita, para corrigir no mesmo campo.
    #[must_use]
    pub fn entry_text(&self) -> String {
        let mut text = self.title.clone();
        if !self.subtitle.is_empty() {
            text = format!("{text} — {}", self.subtitle);
        }
        if self.weekly_goal < 7 {
            text = format!("{text} {}x", self.weekly_goal);
        }
        text
    }

    /// Dias marcados desde a segunda-feira da semana de `today`, inclusive.
    #[must_use]
    pub fn completions_in_week(&self, today: NaiveDate) -> u8 {
        let start = today - Duration::days(i64::from(today.weekday().num_days_from_monday()));
        let count = self.completed_dates.range(start..=today).count();
        u8::try_from(count).unwrap_or(u8::MAX)
    }

    /// Quantidade de dias concluídos no mês/ano informado.
    #[must_use]
    pub fn completions_in_month(&self, year: i32, month: u32) -> u32 {
        let count = self
            .completed_dates
            .iter()
            .filter(|d| d.year() == year && d.month() == month)
            .count();
        u32::try_from(count).unwrap_or(u32::MAX)
    }

    /// Porcentagem (`0..=100`) da meta semanal cumprida nos dias decorridos do mês até `today`.
    #[must_use]
    pub fn monthly_adherence_pct(&self, year: i32, month: u32, today: NaiveDate) -> u8 {
        let elapsed_days = elapsed_days_in_month(year, month, today).max(1);
        let goal = u32::from(self.weekly_goal.clamp(1, 7));
        let done = self.completions_in_month(year, month);
        let pct = (done * 700) / (goal * elapsed_days);
        u8::try_from(pct.min(100)).unwrap_or(100)
    }
}

/// Sequência de um hábito, em dias ou em semanas que bateram a meta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Streak {
    /// Dias seguidos.
    Days(u32),
    /// Semanas seguidas na meta.
    Weeks(u32),
}

/// Algo feito em outro módulo que pode marcar um hábito.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HabitActivity<'a> {
    /// Páginas salvas na Leitura.
    Reading,
    /// Estudo ou foco registrado em uma matéria, pelo nome.
    Study(&'a str),
}

/// O que se entende de uma linha de cadastro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HabitEntry {
    /// Nome do hábito.
    pub title: String,
    /// Detalhe depois do travessão; vazio quando não informado.
    pub detail: String,
    /// Dias por semana; sem indicação, todo dia.
    pub weekly_goal: u8,
}

/// Lê `Nome — detalhe 3x`; detalhe e meta são opcionais.
#[must_use]
pub fn parse_habit_entry(input: &str) -> Option<HabitEntry> {
    let mut words: Vec<&str> = input.split_whitespace().collect();
    let weekly_goal = take_goal(&mut words);
    let text = words.join(" ");
    let (title, detail) = [" — ", " – ", " - "]
        .iter()
        .find_map(|separator| text.split_once(separator))
        .unwrap_or((text.as_str(), ""));
    let title = title.trim();
    (!title.is_empty()).then(|| HabitEntry {
        title: title.to_string(),
        detail: detail.trim().to_string(),
        weekly_goal,
    })
}

/// `Estudar Inglês` acompanha a matéria `Inglês Técnico`: basta uma palavra em comum.
/// Palavras curtas (`para`, `com`) não contam.
fn studies_part_of(title: &str, subject: &str) -> bool {
    let mut words = title.split_whitespace();
    if !matches!(words.next(), Some("estudar" | "estudo")) {
        return false;
    }
    words
        .filter(|word| word.chars().count() > 4)
        .any(|word| subject.split_whitespace().any(|part| part == word))
}

/// Retira a meta do fim da linha.
fn take_goal(words: &mut Vec<&str>) -> u8 {
    const DAILY: [&[&str]; 4] = [
        &["todo", "dia"],
        &["todos", "os", "dias"],
        &["diário"],
        &["diariamente"],
    ];
    let lower: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    let ends_with = |tail: &[&str]| {
        lower.len() >= tail.len() && lower[lower.len() - tail.len()..].iter().eq(tail.iter())
    };
    if let Some(tail) = DAILY.iter().find(|tail| ends_with(tail)) {
        words.truncate(words.len() - tail.len());
        return 7;
    }
    let suffix = [&["por", "semana"][..], &["na", "semana"][..]]
        .iter()
        .find(|tail| ends_with(tail))
        .map_or(0, |tail| tail.len());
    let Some(at) = words.len().checked_sub(suffix + 1) else {
        return 7;
    };
    let goal = lower[at]
        .strip_suffix("x/semana")
        .or_else(|| lower[at].strip_suffix(['x', '×']))
        .and_then(|n| n.parse::<u8>().ok())
        .filter(|n| (1..=7).contains(n));
    goal.map_or(7, |goal| {
        words.truncate(at);
        goal
    })
}

/// Calcula o percentual médio mensal (`0..=100`) de um conjunto de hábitos.
#[must_use]
pub fn overall_monthly_adherence_pct(
    habits: &[Habit],
    year: i32,
    month: u32,
    today: NaiveDate,
) -> u8 {
    if habits.is_empty() {
        return 0;
    }
    let total: u32 = habits
        .iter()
        .map(|h| u32::from(h.monthly_adherence_pct(year, month, today)))
        .sum();
    let count = u32::try_from(habits.len()).unwrap_or(1);
    u8::try_from((total / count).min(100)).unwrap_or(100)
}

/// Retorna o total de dias no mês (28..=31).
#[must_use]
pub fn days_in_month(year: i32, month: u32) -> u32 {
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let Some(first_next) = NaiveDate::from_ymd_opt(next_year, next_month, 1) else {
        return 30;
    };
    (first_next - Duration::days(1)).day()
}

fn elapsed_days_in_month(year: i32, month: u32, today: NaiveDate) -> u32 {
    if year == today.year() && month == today.month() {
        today.day()
    } else {
        days_in_month(year, month)
    }
}
