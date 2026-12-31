//! Módulo de Finanças. Valores sempre em centavos.

use chrono::{DateTime, NaiveDate, Utc};
use estudy_domain::{
    EntityId, MoneyBook, MoneyCategory, MoneyChange, MoneyDue, MoneyEntry, parse_money_line,
    split_in_parts,
};
use estudy_storage::{SqliteFinanceRepository, StorageError};
use rusqlite::Connection;

use crate::error::AppError;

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

    /// Lança uma frase como `mercado 35,50 ontem`, na categoria que esse nome já teve.
    pub fn add_line(
        conn: &mut Connection,
        line: &str,
        now: DateTime<Utc>,
    ) -> Result<MoneyEntry, AppError> {
        let book = Self::book(conn)?;
        let line = parse_money_line(line, &book.accounts, now.date_naive()).ok_or_else(|| {
            AppError::Invalid("lançamento: escreva o que foi e o valor, como mercado 35,50".into())
        })?;
        if line.monthly {
            return Err(AppError::Invalid(
                "conta que se repete: crie no computador, em Finanças".into(),
            ));
        }
        let category = match book.recall(&line.title) {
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
        let parts = if line.parts > 1 {
            split_in_parts(&entry, line.parts)
        } else {
            vec![entry.clone()]
        };
        let changes: Vec<_> = parts.into_iter().map(MoneyChange::SaveEntry).collect();
        Self::save(conn, &changes, now)?;
        Ok(entry)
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
