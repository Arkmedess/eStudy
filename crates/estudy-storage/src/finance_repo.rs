//! Finanças no `SQLite`: lançamentos, contas que se repetem, metas, limites e saldos iniciais.

use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use estudy_domain::{
    EntityId, MoneyBook, MoneyCategory, MoneyChange, MoneyEntry, MoneyGoal, MoneyPlace, MoneyPlan,
};
use rusqlite::{Connection, Row, Transaction, params};

use crate::error::StorageError;

/// Preferência que esconde os valores: `on` ou `off`. Vale também para os agentes.
pub const MONEY_HIDDEN: &str = "finance.hidden";

const CARD_DAY: &str = "card_day";
const LIMIT: &str = "limit.";
const START: &str = "start.";

/// Leitura e gravação das finanças.
pub struct SqliteFinanceRepository;

impl SqliteFinanceRepository {
    /// Carrega tudo; linhas com nomes desconhecidos ficam de fora.
    pub fn load(conn: &Connection) -> Result<MoneyBook, StorageError> {
        let mut book = MoneyBook::default();
        let mut stmt = conn.prepare(
            "SELECT id, title, cents, category, place, day, group_id, part, parts
             FROM finance_entries ORDER BY day DESC, id DESC",
        )?;
        for entry in stmt.query_map([], |row| Ok(entry_of(row)))? {
            book.entries.extend(entry??);
        }
        let mut stmt =
            conn.prepare("SELECT id, title, cents, category, place, since FROM finance_plans")?;
        for plan in stmt.query_map([], |row| Ok(plan_of(row)))? {
            if let Some(plan) = plan?? {
                book.apply(MoneyChange::SavePlan(plan));
            }
        }
        let mut stmt = conn.prepare("SELECT id, title, target, monthly FROM finance_goals")?;
        for goal in stmt.query_map([], |row| Ok(goal_of(row)))? {
            book.apply(MoneyChange::SaveGoal(goal??));
        }
        let mut stmt = conn.prepare("SELECT key, value FROM finance_settings")?;
        for setting in stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))? {
            let (key, value): (String, i64) = setting?;
            if let Some(change) = setting_of(&key, value) {
                book.apply(change);
            }
        }
        Ok(book)
    }

    /// Grava as mudanças, todas ou nenhuma.
    pub fn save(
        conn: &mut Connection,
        changes: &[MoneyChange],
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let tx = conn.transaction()?;
        let at = now.to_rfc3339_opts(SecondsFormat::Secs, true);
        for change in changes {
            write(&tx, change, &at)?;
        }
        Ok(tx.commit()?)
    }
}

fn day_text(day: NaiveDate) -> String {
    day.format("%Y-%m-%d").to_string()
}

fn write(tx: &Transaction<'_>, change: &MoneyChange, at: &str) -> Result<(), StorageError> {
    let set = |key: String, value: i64| {
        tx.execute(
            "INSERT INTO finance_settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )
    };
    match change {
        MoneyChange::SaveEntry(entry) => tx.execute(
            "INSERT OR REPLACE INTO finance_entries
             (id, title, cents, category, place, day, group_id, part, parts, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                entry.id.to_string(),
                entry.title,
                entry.cents,
                entry.category.key(),
                entry.place.key(),
                day_text(entry.day),
                entry.group.map(|group| group.to_string()),
                entry.part.map(|(part, _)| part),
                entry.part.map(|(_, parts)| parts),
                at,
            ],
        )?,
        MoneyChange::DeleteEntry(id) => tx.execute(
            "DELETE FROM finance_entries WHERE id = ?1",
            [id.to_string()],
        )?,
        MoneyChange::SavePlan(plan) => tx.execute(
            "INSERT OR REPLACE INTO finance_plans
             (id, title, cents, category, place, since, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                plan.id.to_string(),
                plan.title,
                plan.cents,
                plan.category.key(),
                plan.place.key(),
                day_text(plan.since),
                at,
            ],
        )?,
        MoneyChange::DeletePlan(id) => {
            tx.execute("DELETE FROM finance_plans WHERE id = ?1", [id.to_string()])?
        }
        MoneyChange::SaveGoal(goal) => tx.execute(
            "INSERT OR REPLACE INTO finance_goals (id, title, target, monthly, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                goal.id.to_string(),
                goal.title,
                goal.target,
                goal.monthly,
                at
            ],
        )?,
        MoneyChange::DeleteGoal(id) => {
            tx.execute("DELETE FROM finance_goals WHERE id = ?1", [id.to_string()])?
        }
        MoneyChange::SetLimit(category, cents) => {
            set(format!("{LIMIT}{}", category.key()), *cents)?
        }
        MoneyChange::SetStart(place, cents) => set(format!("{START}{}", place.key()), *cents)?,
        MoneyChange::SetCardDay(day) => set(CARD_DAY.to_string(), i64::from(*day))?,
    };
    Ok(())
}

fn setting_of(key: &str, value: i64) -> Option<MoneyChange> {
    if key == CARD_DAY {
        return u32::try_from(value).ok().map(MoneyChange::SetCardDay);
    }
    if let Some(category) = key.strip_prefix(LIMIT) {
        return MoneyCategory::from_key(category).map(|c| MoneyChange::SetLimit(c, value));
    }
    let place = MoneyPlace::from_key(key.strip_prefix(START)?)?;
    Some(MoneyChange::SetStart(place, value))
}

fn read_day(raw: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(raw, "%Y-%m-%d").ok()
}

fn entry_of(row: &Row<'_>) -> Result<Option<MoneyEntry>, StorageError> {
    let (category, place): (String, String) = (row.get(3)?, row.get(4)?);
    let day: String = row.get(5)?;
    let (Some(category), Some(place), Some(day)) = (
        MoneyCategory::from_key(&category),
        MoneyPlace::from_key(&place),
        read_day(&day),
    ) else {
        return Ok(None);
    };
    let group: Option<String> = row.get(6)?;
    let part: Option<u8> = row.get(7)?;
    Ok(Some(MoneyEntry {
        id: EntityId::parse(&row.get::<_, String>(0)?)?,
        title: row.get(1)?,
        cents: row.get(2)?,
        category,
        place,
        day,
        group: group.as_deref().map(EntityId::parse).transpose()?,
        part: part.zip(row.get(8)?),
    }))
}

fn plan_of(row: &Row<'_>) -> Result<Option<MoneyPlan>, StorageError> {
    let (category, place): (String, String) = (row.get(3)?, row.get(4)?);
    let since: String = row.get(5)?;
    let (Some(category), Some(place), Some(since)) = (
        MoneyCategory::from_key(&category),
        MoneyPlace::from_key(&place),
        read_day(&since),
    ) else {
        return Ok(None);
    };
    Ok(Some(MoneyPlan {
        id: EntityId::parse(&row.get::<_, String>(0)?)?,
        title: row.get(1)?,
        cents: row.get(2)?,
        category,
        place,
        since,
    }))
}

fn goal_of(row: &Row<'_>) -> Result<MoneyGoal, StorageError> {
    Ok(MoneyGoal {
        id: EntityId::parse(&row.get::<_, String>(0)?)?,
        title: row.get(1)?,
        target: row.get(2)?,
        monthly: row.get(3)?,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::{apply_migrations, open_in_memory};
    use estudy_domain::split_in_parts;

    #[test]
    fn what_is_saved_comes_back_the_same() {
        let mut conn = open_in_memory().unwrap();
        apply_migrations(&mut conn, None, Utc::now()).unwrap();
        assert_eq!(
            SqliteFinanceRepository::load(&conn).unwrap(),
            MoneyBook::default()
        );
        let day = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
        let bought = MoneyEntry {
            id: EntityId::new_v7(),
            title: "Fone de ouvido".to_string(),
            cents: 25_200,
            category: MoneyCategory::Fun,
            place: MoneyPlace::Card,
            day,
            group: None,
            part: None,
        };
        let plan = MoneyPlan {
            id: EntityId::new_v7(),
            title: "Internet".to_string(),
            cents: 4_990,
            category: MoneyCategory::Housing,
            place: MoneyPlace::Bank,
            since: day,
        };
        let goal = MoneyGoal {
            id: EntityId::new_v7(),
            title: "Notebook".to_string(),
            target: 350_000,
            monthly: 20_000,
        };
        let mut changes: Vec<_> = split_in_parts(&bought, 6)
            .into_iter()
            .map(MoneyChange::SaveEntry)
            .collect();
        changes.extend([
            MoneyChange::SavePlan(plan.clone()),
            MoneyChange::SaveGoal(goal.clone()),
            MoneyChange::SetLimit(MoneyCategory::Food, 45_000),
            MoneyChange::SetStart(MoneyPlace::Bank, -1_200),
            MoneyChange::SetCardDay(28),
        ]);
        let mut book = MoneyBook::default();
        for change in changes.clone() {
            book.apply(change);
        }
        SqliteFinanceRepository::save(&mut conn, &changes, Utc::now()).unwrap();
        assert_eq!(SqliteFinanceRepository::load(&conn).unwrap(), book);

        let gone = [
            MoneyChange::DeleteEntry(bought.id),
            MoneyChange::DeletePlan(plan.id),
            MoneyChange::DeleteGoal(goal.id),
            MoneyChange::SetLimit(MoneyCategory::Food, 0),
        ];
        for change in gone.clone() {
            book.apply(change);
        }
        SqliteFinanceRepository::save(&mut conn, &gone, Utc::now()).unwrap();
        assert_eq!(SqliteFinanceRepository::load(&conn).unwrap(), book);
    }
}
