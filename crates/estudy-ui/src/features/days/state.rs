//! Qual dia está aberto e qual mês o calendário mostra.

use chrono::{Datelike, Months, NaiveDate};
use estudy_domain::EntityId;

/// Mensagens da página do dia.
#[derive(Debug, Clone)]
pub enum DaysMessage {
    /// Abre a página da data.
    Open(NaiveDate),
    /// Volta para hoje.
    Today,
    /// Mês anterior no calendário.
    MonthBack,
    /// Mês seguinte no calendário.
    MonthForward,
    /// Texto procurado nos dias.
    QueryChanged(String),
    /// Abre uma anotação mexida no dia.
    OpenNote(EntityId),
}

/// Estado da página do dia.
#[derive(Debug, Clone, Default)]
pub struct DaysState {
    /// Dia escolhido; `None` acompanha hoje, inclusive depois da meia-noite.
    chosen: Option<NaiveDate>,
    /// Primeiro dia do mês visto, quando não é o do dia escolhido.
    month: Option<NaiveDate>,
    /// Texto procurado.
    pub query: String,
}

impl DaysState {
    /// Dia aberto.
    #[must_use]
    pub fn day(&self, today: NaiveDate) -> NaiveDate {
        self.chosen.unwrap_or(today)
    }

    /// Primeiro dia do mês que o calendário mostra.
    #[must_use]
    pub fn month(&self, today: NaiveDate) -> NaiveDate {
        let day = self.month.unwrap_or_else(|| self.day(today));
        day.with_day(1).unwrap_or(day)
    }

    /// Aplica a mensagem.
    pub fn update(&mut self, message: DaysMessage, today: NaiveDate) {
        let one = Months::new(1);
        match message {
            DaysMessage::Open(day) => {
                self.chosen = (day != today).then_some(day);
                self.month = None;
            }
            DaysMessage::Today => {
                self.chosen = None;
                self.month = None;
            }
            DaysMessage::MonthBack => {
                self.month = self.month(today).checked_sub_months(one);
            }
            DaysMessage::MonthForward => {
                self.month = self.month(today).checked_add_months(one);
            }
            DaysMessage::QueryChanged(query) => self.query = query,
            DaysMessage::OpenNote(_) => {}
        }
    }
}
