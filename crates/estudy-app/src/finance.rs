//! Resumo do mês em Finanças, só para leitura.

use chrono::NaiveDate;
use estudy_domain::{MoneyCategory, format_cents};
use estudy_storage::{MONEY_HIDDEN, SqliteFinanceRepository, SqlitePreferencesRepository};
use rusqlite::Connection;
use serde::Serialize;

use crate::AppError;

const CLOSED: &str = "A pessoa escondeu os valores de Finanças. Só ela pode mostrar, no olho da \
                      tela de Finanças do eStudy.";

/// O mês corrente; valores em reais, como `1.234,56`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MonthSummary {
    /// O que já entrou.
    pub income: String,
    /// O que já saiu da conta e do dinheiro.
    pub out: String,
    /// Livre até o fim do mês, já contando o que falta pagar e receber.
    pub free: String,
    /// Falta pagar ou receber.
    pub dues: Vec<Due>,
    /// Gasto e limite de cada assunto.
    pub categories: Vec<CategorySpending>,
}

/// Conta que vence até o fim do mês.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Due {
    /// Nome.
    pub title: String,
    /// Vencimento.
    pub day: NaiveDate,
    /// Valor.
    pub amount: String,
    /// `true` quando é dinheiro a receber.
    pub income: bool,
}

/// Quanto foi em um assunto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CategorySpending {
    /// Nome.
    pub name: &'static str,
    /// Gasto no mês.
    pub spent: String,
    /// Limite que a pessoa definiu.
    pub limit: Option<String>,
}

/// Consultas de Finanças.
pub struct FinanceService;

impl FinanceService {
    /// Resume o mês de `today`.
    ///
    /// # Errors
    ///
    /// Recusa quando os valores estão escondidos e repassa falhas do banco.
    pub fn month(conn: &Connection, today: NaiveDate) -> Result<MonthSummary, AppError> {
        let hidden = SqlitePreferencesRepository::get(conn, MONEY_HIDDEN)?;
        if hidden.as_deref() == Some("on") {
            return Err(AppError::Invalid(CLOSED.to_string()));
        }
        let book = SqliteFinanceRepository::load(conn)?;
        let month = book.month(today, today);
        let categories = MoneyCategory::SPENDING.into_iter().filter_map(|category| {
            let spent = book.spent(category, today);
            let limit = book.limits.get(&category).copied();
            (spent > 0 || limit.is_some()).then(|| CategorySpending {
                name: category.label(),
                spent: format_cents(spent),
                limit: limit.map(format_cents),
            })
        });
        Ok(MonthSummary {
            income: format_cents(month.income),
            out: format_cents(month.out),
            free: format_cents(month.free()),
            categories: categories.collect(),
            dues: month
                .dues
                .iter()
                .map(|due| Due {
                    title: match due.part {
                        Some((at, total)) => format!("{} ({at} de {total})", due.title),
                        None => due.title.clone(),
                    },
                    day: due.day,
                    amount: format_cents(due.cents),
                    income: due.category.is_income(),
                })
                .collect(),
        })
    }
}
