//! Números de acompanhamento dos estudos e causas de erro.

use chrono::{Days, NaiveDate};
use std::collections::BTreeSet;

use crate::studies::StudySessionRecord;

/// Causas sugeridas ao anotar um erro.
pub const ERROR_CAUSES: [&str; 5] = ["Teoria", "Distração", "Interpretação", "Tempo", "Chute"];

/// Separa `Distração: esqueci o raio` em causa e detalhe.
#[must_use]
pub fn split_error_cause(reason: &str) -> (Option<&'static str>, &str) {
    for cause in ERROR_CAUSES {
        if let Some(rest) = reason.strip_prefix(cause) {
            if rest.is_empty() {
                return (Some(cause), "");
            }
            if let Some(detail) = rest.strip_prefix(':') {
                return (Some(cause), detail.strip_prefix(' ').unwrap_or(detail));
            }
        }
    }
    (None, reason)
}

/// Junta causa e detalhe no texto gravado.
#[must_use]
pub fn join_error_cause(cause: Option<&str>, detail: &str) -> String {
    match cause {
        Some(cause) if detail.is_empty() => cause.to_string(),
        Some(cause) => format!("{cause}: {detail}"),
        None => detail.to_string(),
    }
}

/// Dias seguidos com estudo até hoje; o dia de hoje ainda em branco não quebra a sequência.
#[must_use]
pub fn study_streak(sessions: &[StudySessionRecord], today: NaiveDate) -> u32 {
    let days: BTreeSet<NaiveDate> = sessions.iter().map(|s| s.session_date).collect();
    let mut day = if days.contains(&today) {
        Some(today)
    } else {
        today.pred_opt()
    };
    let mut streak = 0;
    while let Some(current) = day.filter(|d| days.contains(d)) {
        streak += 1;
        day = current.pred_opt();
    }
    streak
}

/// Quantos itens vencem em cada um dos próximos `days` dias; atrasados contam hoje.
#[must_use]
pub fn due_forecast(
    dates: impl IntoIterator<Item = NaiveDate>,
    today: NaiveDate,
    days: u16,
) -> Vec<u32> {
    let mut out = vec![0_u32; usize::from(days)];
    let Some(end) = today.checked_add_days(Days::new(u64::from(days))) else {
        return out;
    };
    for date in dates.into_iter().filter(|date| *date < end) {
        let offset = usize::try_from((date.max(today) - today).num_days()).unwrap_or(0);
        if let Some(slot) = out.get_mut(offset) {
            *slot += 1;
        }
    }
    out
}
