//! Módulo de Finanças. Valores sempre em centavos.

use chrono::{DateTime, NaiveDate, Utc};
use estudy_domain::{MoneyBook, MoneyChange, MoneyDue};
use estudy_storage::{SqliteFinanceRepository, StorageError};
use rusqlite::Connection;

/// O mês corrente, em centavos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthSummary {
    /// O que já entrou.
    pub income: i64,
    /// O que já saiu da conta e do dinheiro.
    pub out: i64,
    /// Livre até o fim do mês, já contando o que falta pagar e receber.
    pub free: i64,
    /// Falta pagar ou receber.
    pub dues: Vec<MoneyDue>,
    /// Gasto e limite de cada assunto.
    pub categories: Vec<CategorySpending>,
}

/// Quanto foi em um assunto, em centavos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategorySpending {
    /// Nome.
    pub name: String,
    /// Gasto no mês.
    pub spent: i64,
    /// Limite que a pessoa definiu.
    pub limit: Option<i64>,
}

/// Casos de uso de Finanças.
pub struct FinanceService;

impl FinanceService {
    /// Tudo o que a pessoa registrou, com as contas prontas do domínio.
    pub fn book(conn: &Connection) -> Result<MoneyBook, StorageError> {
        SqliteFinanceRepository::load(conn)
    }

    /// Grava as mudanças, todas ou nenhuma.
    pub fn save(
        conn: &mut Connection,
        changes: &[MoneyChange],
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        SqliteFinanceRepository::save(conn, changes, now)
    }

    /// Resume o mês de `today`.
    pub fn month(conn: &Connection, today: NaiveDate) -> Result<MonthSummary, StorageError> {
        let book = Self::book(conn)?;
        let month = book.month(today, today);
        let categories = book.spending().into_iter().filter_map(|category| {
            let spent = book.spent(category, today);
            let limit = book.limits.get(&category).copied();
            (spent > 0 || limit.is_some()).then(|| CategorySpending {
                name: book.category_name(category).to_string(),
                spent,
                limit,
            })
        });
        Ok(MonthSummary {
            income: month.income,
            out: month.out,
            free: month.free(),
            categories: categories.collect(),
            dues: month.dues,
        })
    }
}
