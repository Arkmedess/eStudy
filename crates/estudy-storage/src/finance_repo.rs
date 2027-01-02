//! Finanças no `SQLite`: lançamentos, contas que se repetem, metas, limites e saldos iniciais.

use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use estudy_domain::{
    AccountKind, EntityId, MAX_CLOSES_BEFORE, MoneyAccount, MoneyBook, MoneyCategory, MoneyChange,
    MoneyEntry, MoneyGoal, MoneyPlace, MoneyPlan, MoneyTheme, PlanPart, month_start,
};
use rusqlite::{Connection, Row, Transaction, params};

use crate::error::StorageError;

/// Preferência que esconde os valores: `on` ou `off`. Vale também para os agentes.
pub const MONEY_HIDDEN: &str = "finance.hidden";

const LIMIT: &str = "limit.";
const START: &str = "start.";
/// Dias entre o fechamento e o vencimento da fatura, por cartão.
const CLOSES: &str = "closes.";

/// Leitura e gravação das finanças.
pub struct SqliteFinanceRepository;

impl SqliteFinanceRepository {
    /// Carrega tudo; linhas com nomes desconhecidos ficam de fora.
    pub fn load(conn: &Connection) -> Result<MoneyBook, StorageError> {
        let mut book = MoneyBook::default();
        let mut stmt = conn.prepare(
            "SELECT id, title, cents, category, place, day, group_id, part, parts,
                    due_month, slice, to_place
             FROM finance_entries ORDER BY day DESC, id DESC",
        )?;
        for entry in stmt.query_map([], |row| Ok(entry_of(row)))? {
            book.entries.extend(entry??);
        }
        let mut stmt =
            conn.prepare("SELECT id, title, cents, category, place, since FROM finance_plans")?;
        for plan in stmt.query_map([], |row| Ok(plan_of(row)))? {
            if let Some(mut plan) = plan?? {
                plan.parts = parts_of(conn, plan.id)?;
                book.apply(MoneyChange::SavePlan(plan));
            }
        }
        let mut stmt = conn.prepare("SELECT plan_id, month, cents FROM finance_plan_months")?;
        for month in stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))? {
            let (plan, month, cents): (String, String, i64) = month?;
            if let Some(month) = read_day(&month) {
                let plan = EntityId::parse(&plan)?;
                book.apply(MoneyChange::SetPlanMonth(plan, month, Some(cents)));
            }
        }
        let mut stmt = conn.prepare("SELECT id, title, target, monthly FROM finance_goals")?;
        for goal in stmt.query_map([], |row| Ok(goal_of(row)))? {
            book.apply(MoneyChange::SaveGoal(goal??));
        }
        load_own(conn, &mut book)?;
        let mut stmt = conn.prepare("SELECT key, value FROM finance_settings")?;
        for setting in stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))? {
            let (key, value): (String, i64) = setting?;
            if let Some(card) = closing_of(&book, &key, value) {
                book.apply(MoneyChange::SaveAccount(card));
            } else if let Some(change) = setting_of(&key, value) {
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

/// Contas e temas da pessoa, na ordem em que foram criados.
fn load_own(conn: &Connection, book: &mut MoneyBook) -> Result<(), StorageError> {
    let mut stmt =
        conn.prepare("SELECT key, name, kind, card_day FROM finance_accounts ORDER BY key")?;
    let rows = stmt.query_map([], |row| {
        let (key, kind): (String, String) = (row.get(0)?, row.get(2)?);
        let ends = MoneyPlace::from_key(&key).zip(AccountKind::from_key(&kind));
        let (name, card_day) = (row.get(1)?, row.get(3)?);
        Ok(ends.map(|(place, kind)| MoneyAccount {
            place,
            name,
            kind,
            card_day,
            ..MoneyAccount::new(kind)
        }))
    })?;
    for account in rows {
        if let Some(account) = account? {
            book.apply(MoneyChange::SaveAccount(account));
        }
    }
    let mut stmt = conn.prepare("SELECT id, name, icon, color FROM finance_themes")?;
    let rows = stmt.query_map([], |row| {
        let id: String = row.get(0)?;
        Ok((id, row.get(1)?, row.get(2)?, row.get(3)?))
    })?;
    for theme in rows {
        let (id, name, icon, color) = theme?;
        book.apply(MoneyChange::SaveTheme(MoneyTheme {
            id: EntityId::parse(&id)?,
            name,
            icon,
            color,
        }));
    }
    Ok(())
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
    let unset = |key: String| tx.execute("DELETE FROM finance_settings WHERE key = ?1", [key]);
    match change {
        MoneyChange::SaveEntry(entry) => write_entry(tx, entry, at)?,
        MoneyChange::DeleteEntry(id) => tx.execute(
            "DELETE FROM finance_entries WHERE id = ?1",
            [id.to_string()],
        )?,
        MoneyChange::SavePlan(plan) => write_plan(tx, plan, at)?,
        MoneyChange::SetPlanMonth(id, month, Some(cents)) => tx.execute(
            "INSERT INTO finance_plan_months (plan_id, month, cents) VALUES (?1, ?2, ?3)
             ON CONFLICT(plan_id, month) DO UPDATE SET cents = excluded.cents",
            params![id.to_string(), day_text(month_start(*month)), cents],
        )?,
        MoneyChange::SetPlanMonth(id, month, None) => tx.execute(
            "DELETE FROM finance_plan_months WHERE plan_id = ?1 AND month = ?2",
            params![id.to_string(), day_text(month_start(*month))],
        )?,
        MoneyChange::DeletePlan(id) => {
            let id = id.to_string();
            tx.execute("DELETE FROM finance_plan_parts WHERE plan_id = ?1", [&id])?;
            tx.execute("DELETE FROM finance_plan_months WHERE plan_id = ?1", [&id])?;
            tx.execute("DELETE FROM finance_plans WHERE id = ?1", [&id])?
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
        MoneyChange::SaveAccount(account) => {
            let key = account.place.key();
            if account.kind == AccountKind::Card {
                set(format!("{CLOSES}{key}"), account.closes_before.into())?;
            }
            tx.execute(
                "INSERT OR REPLACE INTO finance_accounts (key, name, kind, card_day)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    key,
                    account.name,
                    account.kind.key(),
                    account.card_day.clamp(1, 31),
                ],
            )?
        }
        MoneyChange::DeleteAccount(place) => {
            let key = place.key();
            unset(format!("{START}{key}"))?;
            unset(format!("{CLOSES}{key}"))?;
            tx.execute("DELETE FROM finance_accounts WHERE key = ?1", [key])?
        }
        MoneyChange::SaveTheme(theme) => tx.execute(
            "INSERT OR REPLACE INTO finance_themes (id, name, icon, color)
             VALUES (?1, ?2, ?3, ?4)",
            params![theme.id.to_string(), theme.name, theme.icon, theme.color],
        )?,
        MoneyChange::DeleteTheme(id) => {
            unset(format!("{LIMIT}{}", MoneyCategory::Custom(*id).key()))?;
            tx.execute("DELETE FROM finance_themes WHERE id = ?1", [id.to_string()])?
        }
    };
    Ok(())
}

fn write_entry(tx: &Transaction<'_>, entry: &MoneyEntry, at: &str) -> Result<usize, StorageError> {
    Ok(tx.execute(
        "INSERT OR REPLACE INTO finance_entries
         (id, title, cents, category, place, day, group_id, part, parts, updated_at,
          due_month, slice, to_place)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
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
            entry.due.map(|(month, _)| day_text(month)),
            entry.due.map(|(_, slice)| slice),
            entry.to.map(MoneyPlace::key),
        ],
    )?)
}

fn write_plan(tx: &Transaction<'_>, plan: &MoneyPlan, at: &str) -> Result<usize, StorageError> {
    let id = plan.id.to_string();
    tx.execute("DELETE FROM finance_plan_parts WHERE plan_id = ?1", [&id])?;
    for (seq, part) in (1_i64..).zip(&plan.parts) {
        tx.execute(
            "INSERT INTO finance_plan_parts (plan_id, seq, day, percent) VALUES (?1, ?2, ?3, ?4)",
            params![id, seq, part.day, part.percent],
        )?;
    }
    Ok(tx.execute(
        "INSERT OR REPLACE INTO finance_plans
         (id, title, cents, category, place, since, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            id,
            plan.title,
            plan.cents,
            plan.category.key(),
            plan.place.key(),
            day_text(plan.since),
            at,
        ],
    )?)
}

fn parts_of(conn: &Connection, plan: EntityId) -> Result<Vec<PlanPart>, StorageError> {
    let mut stmt = conn.prepare_cached(
        "SELECT day, percent FROM finance_plan_parts WHERE plan_id = ?1 ORDER BY seq",
    )?;
    let parts = stmt.query_map([plan.to_string()], |row| {
        Ok(PlanPart {
            day: row.get(0)?,
            percent: row.get(1)?,
        })
    })?;
    Ok(parts.collect::<Result<_, _>>()?)
}

/// O cartão com os dias de fechamento guardados.
fn closing_of(book: &MoneyBook, key: &str, days: i64) -> Option<MoneyAccount> {
    let place = MoneyPlace::from_key(key.strip_prefix(CLOSES)?)?;
    let card = book.account(place)?.clone();
    let closes_before = u32::try_from(days).ok()?.min(MAX_CLOSES_BEFORE);
    Some(MoneyAccount {
        closes_before,
        ..card
    })
}

fn setting_of(key: &str, value: i64) -> Option<MoneyChange> {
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
    let due: Option<String> = row.get(9)?;
    let to: Option<String> = row.get(11)?;
    Ok(Some(MoneyEntry {
        id: EntityId::parse(&row.get::<_, String>(0)?)?,
        title: row.get(1)?,
        cents: row.get(2)?,
        category,
        place,
        day,
        group: group.as_deref().map(EntityId::parse).transpose()?,
        part: part.zip(row.get(8)?),
        due: due.as_deref().and_then(read_day).zip(row.get(10)?),
        to: to.as_deref().and_then(MoneyPlace::from_key),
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
        parts: Vec::new(),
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
            due: None,
            to: None,
        };
        let plan = MoneyPlan {
            id: EntityId::new_v7(),
            title: "Internet".to_string(),
            cents: 4_990,
            category: MoneyCategory::Housing,
            place: MoneyPlace::Bank,
            since: day,
            parts: [(5, 40), (20, 60)]
                .map(|(day, percent)| PlanPart { day, percent })
                .to_vec(),
        };
        let received = MoneyEntry {
            id: EntityId::new_v7(),
            group: Some(plan.id),
            due: Some((month_start(day), 2)),
            to: Some(MoneyPlace::Cash),
            ..bought.clone()
        };
        let goal = MoneyGoal {
            id: EntityId::new_v7(),
            title: "Notebook".to_string(),
            target: 350_000,
            monthly: 20_000,
        };
        let card = MoneyAccount {
            name: "Roxo".to_string(),
            card_day: 28,
            closes_before: 10,
            ..MoneyAccount::standard().remove(2)
        };
        let savings = MoneyAccount {
            name: "Reserva".to_string(),
            ..MoneyAccount::new(AccountKind::Savings)
        };
        let theme = MoneyTheme {
            id: EntityId::new_v7(),
            name: "Gatos".to_string(),
            icon: "paw".to_string(),
            color: 2,
        };
        let mut changes: Vec<_> = split_in_parts(&bought, 6)
            .into_iter()
            .map(MoneyChange::SaveEntry)
            .collect();
        changes.extend([
            MoneyChange::SavePlan(plan.clone()),
            MoneyChange::SetPlanMonth(plan.id, day, Some(5_500)),
            MoneyChange::SaveEntry(received),
            MoneyChange::SaveGoal(goal.clone()),
            MoneyChange::SetLimit(MoneyCategory::Food, 45_000),
            MoneyChange::SetStart(MoneyPlace::Bank, -1_200),
            MoneyChange::SaveAccount(card),
            MoneyChange::SaveAccount(savings.clone()),
            MoneyChange::SetStart(savings.place, 7_000),
            MoneyChange::SaveTheme(theme.clone()),
            MoneyChange::SetLimit(theme.category(), 9_000),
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
            MoneyChange::DeleteAccount(savings.place),
            MoneyChange::DeleteTheme(theme.id),
        ];
        for change in gone.clone() {
            book.apply(change);
        }
        SqliteFinanceRepository::save(&mut conn, &gone, Utc::now()).unwrap();
        assert_eq!(SqliteFinanceRepository::load(&conn).unwrap(), book);
    }

    #[test]
    fn plans_saved_before_the_parts_stay_settled_and_keep_the_last_value() {
        let conn = open_in_memory().unwrap();
        for sql in [
            include_str!("../migrations/0001_initial_v1.sql"),
            include_str!("../migrations/0004_finance.sql"),
        ] {
            conn.execute_batch(sql).unwrap();
        }
        let plan = EntityId::new_v7().to_string();
        conn.execute_batch(&format!(
            "INSERT INTO finance_plans VALUES ('{plan}','Luz',9000,'housing','bank','2026-10-12','x');
             INSERT INTO finance_entries (id,title,cents,category,place,day,group_id,updated_at)
             VALUES ('{}','Luz',11050,'housing','bank','2026-12-13','{plan}','x');",
            EntityId::new_v7()
        ))
        .unwrap();
        conn.execute_batch(include_str!("../migrations/0005_finance_parts.sql"))
            .unwrap();
        conn.execute_batch("INSERT INTO finance_settings VALUES ('card_day', 28)")
            .unwrap();
        conn.execute_batch(include_str!("../migrations/0006_finance_accounts.sql"))
            .unwrap();
        let book = SqliteFinanceRepository::load(&conn).unwrap();
        assert_eq!(book.accounts[2].card_day, 28);
        assert_eq!(book.plans[0].cents, 11_050);
        let on = |month, day| NaiveDate::from_ymd_opt(2026, month, day).unwrap();
        assert_eq!(book.dues(on(12, 28)).len(), 0);
        let next = NaiveDate::from_ymd_opt(2027, 1, 5).unwrap();
        assert_eq!(book.dues(next)[0].cents, 11_050);
    }
}
