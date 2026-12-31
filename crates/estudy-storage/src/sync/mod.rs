//! Sincronização entre aparelhos, linha por linha.
//!
//! Cada aparelho publica um [`Snapshot`] com tudo o que tem e lê os dos outros. Para cada linha
//! vence a mudança mais nova, e um item apagado deixa a hora em que foi apagado. O resultado é o
//! mesmo em qualquer ordem de troca, e repetir uma troca não muda nada.
//!
//! O que mudou é descoberto comparando o resumo de cada linha com o da última leitura
//! (`sync_rows`), então nenhum repositório precisa avisar que gravou.

mod ledger;
mod names;
mod rows;
mod tables;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;

use std::collections::{BTreeMap, HashMap};

use rusqlite::{Connection, Transaction, params_from_iter};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use ledger::Coin;

use crate::error::StorageError;
use crate::migrations::LATEST_SCHEMA_VERSION;
use rows::{
    Mark, Reading, key_of, mark_unseen, note_changes, read_marks, read_table, split_key,
    stored_hash, write_mark,
};
use tables::{Shape, shapes};

/// Versões antigas guardadas de cada nota.
const MAX_REVISIONS: u32 = 20;

/// Quem está sincronizando e quando.
#[derive(Debug, Clone, Copy)]
pub struct Here<'a> {
    /// Identificador deste aparelho, sempre o mesmo.
    pub device: &'a str,
    /// Agora em milissegundos UTC de verdade, não a hora de parede usada no resto do banco.
    pub now: i64,
}

/// Linha com a hora e o aparelho da última mudança.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Row {
    stamp: i64,
    device: u32,
    values: Vec<Value>,
}

/// Linhas de uma tabela.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Batch {
    columns: Vec<String>,
    rows: Vec<Row>,
}

impl Batch {
    fn place(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|column| column == name)
    }
}

/// Item apagado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gone {
    table: String,
    pk: String,
    stamp: i64,
    device: u32,
}

/// Tudo o que um aparelho sabe.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    /// Versão do banco de quem escreveu.
    pub schema: u32,
    /// Aparelhos citados em `device` das linhas.
    devices: Vec<String>,
    tables: BTreeMap<String, Batch>,
    gone: Vec<Gone>,
    coins: Vec<Coin>,
}

impl Snapshot {
    /// Troca um identificador em todos os textos.
    fn rename(&mut self, old: &str, new: &str) {
        let fix = |text: &mut String| {
            if text.contains(old) {
                *text = text.replace(old, new);
            }
        };
        for batch in self.tables.values_mut() {
            for value in batch.rows.iter_mut().flat_map(|row| &mut row.values) {
                if let Value::String(text) = value {
                    fix(text);
                }
            }
        }
        self.gone.iter_mut().for_each(|gone| fix(&mut gone.pk));
        self.coins.iter_mut().for_each(|coin| coin.rename(old, new));
    }

    fn device(&self, at: u32) -> &str {
        usize::try_from(at)
            .ok()
            .and_then(|at| self.devices.get(at))
            .map_or("", String::as_str)
    }
}

/// O que uma troca mudou neste aparelho.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Merged {
    /// Linhas criadas ou atualizadas.
    pub updated: usize,
    /// Linhas apagadas.
    pub removed: usize,
    /// Lançamentos de moedas que chegaram.
    pub coins: usize,
    /// Linhas que não couberam agora; voltam a ser tentadas na próxima troca.
    pub skipped: usize,
}

impl Merged {
    /// Se algo mudou no banco.
    #[must_use]
    pub const fn changed(&self) -> bool {
        self.updated + self.removed + self.coins > 0
    }
}

/// Lê e grava o estado de sincronização do banco.
pub struct SyncStore;

impl SyncStore {
    /// Anota o que mudou desde a última vez. Chame também sem internet: a hora anotada decide
    /// quem vence. Devolve quantas linhas mudaram.
    pub fn note(conn: &mut Connection, here: Here<'_>) -> Result<usize, StorageError> {
        let tx = conn.transaction()?;
        let changed = note_all(&tx, &shapes(&tx)?, here)?;
        tx.commit()?;
        Ok(changed)
    }

    /// Tudo o que este aparelho sabe, já com as últimas mudanças anotadas.
    pub fn snapshot(conn: &mut Connection, here: Here<'_>) -> Result<Snapshot, StorageError> {
        let tx = conn.transaction()?;
        let shapes = shapes(&tx)?;
        note_all(&tx, &shapes, here)?;
        let mut devices = Vec::new();
        let mut found = Snapshot {
            schema: LATEST_SCHEMA_VERSION,
            coins: ledger::all_coins(&tx)?,
            ..Snapshot::default()
        };
        for shape in &shapes {
            let marks = read_marks(&tx, shape.table)?;
            let mut batch = Batch {
                columns: shape.columns.clone(),
                rows: Vec::new(),
            };
            for (pk, values) in read_table(&tx, shape)? {
                if let Some(mark) = marks.get(&pk) {
                    batch.rows.push(Row {
                        stamp: mark.stamp,
                        device: device_index(&mut devices, &mark.device),
                        values,
                    });
                }
            }
            let mut gone: Vec<Gone> = marks
                .into_iter()
                .filter(|(_, mark)| mark.gone)
                .map(|(pk, mark)| Gone {
                    table: shape.table.to_string(),
                    pk,
                    stamp: mark.stamp,
                    device: device_index(&mut devices, &mark.device),
                })
                .collect();
            gone.sort_by(|a, b| a.pk.cmp(&b.pk));
            found.gone.append(&mut gone);
            found.tables.insert(shape.table.to_string(), batch);
        }
        found.devices = devices;
        tx.commit()?;
        Ok(found)
    }

    /// Junta o que veio de outro aparelho. Falha sem mexer em nada.
    pub fn merge(
        conn: &mut Connection,
        app_secret: &[u8],
        here: Here<'_>,
        mut remote: Snapshot,
    ) -> Result<Merged, StorageError> {
        if remote.schema > LATEST_SCHEMA_VERSION {
            return Err(StorageError::NewerPeer);
        }
        // Carteira que não confere fica como está: refazê-la apagaria o sinal do problema.
        let wallet_ok = crate::wallet_repo::all_chains_verify(conn, app_secret)?;
        let tx = conn.transaction()?;
        tx.execute_batch("PRAGMA defer_foreign_keys = ON;")?;
        let shapes = shapes(&tx)?;
        note_all(&tx, &shapes, here)?;
        let profile_moved = names::unify(&tx, &shapes, here.device, &mut remote)?;
        let mut merged = apply(&tx, &shapes, here, &remote)?;
        repair_references(&tx)?;
        if wallet_ok {
            merged.coins = ledger::join(&tx, app_secret, &remote.coins, profile_moved)?;
        }
        tx.commit()?;
        Ok(merged)
    }

    /// Faz tudo o que está no banco valer como mudança de agora, depois de voltar uma cópia.
    pub fn favor_local(conn: &Connection) -> Result<(), StorageError> {
        let tx = conn.unchecked_transaction()?;
        tx.execute("UPDATE sync_rows SET hash = '' WHERE gone = 0", [])?;
        // A cópia pode ser de antes do vínculo, sem registro nenhum.
        for shape in &shapes(&tx)? {
            mark_unseen(&tx, shape)?;
        }
        Ok(tx.commit()?)
    }
}

fn device_index(devices: &mut Vec<String>, device: &str) -> u32 {
    let at = devices
        .iter()
        .position(|known| known == device)
        .unwrap_or_else(|| {
            devices.push(device.to_string());
            devices.len() - 1
        });
    u32::try_from(at).unwrap_or(u32::MAX)
}

fn note_all(conn: &Connection, shapes: &[Shape], here: Here<'_>) -> Result<usize, StorageError> {
    let reading = Reading::Edited {
        device: here.device,
        now: here.now,
    };
    let mut changed = ledger::note_coins(conn)?;
    for shape in shapes {
        changed += note_changes(conn, shape, reading)?;
    }
    Ok(changed)
}

/// Marcas deste aparelho, por tabela e chave.
type Marks<'a> = HashMap<&'a str, HashMap<String, Mark>>;

/// Tabelas de uma conta mensal, com o `id` dela no começo da chave.
const PLAN_CHILDREN: &[&str] = &["finance_plan_parts", "finance_plan_months"];

/// Contas mensais apagadas em um aparelho e mudadas depois no outro, com a hora em que saíram.
///
/// A conta volta, e as partes que saíram junto precisam voltar com ela.
fn revived_plans(marks: &Marks<'_>, shapes: &[Shape], remote: &Snapshot) -> HashMap<String, i64> {
    let table = "finance_plans";
    let mut revived = HashMap::new();
    let (Some(known), Some(shape)) = (
        marks.get(table),
        shapes.iter().find(|shape| shape.table == table),
    ) else {
        return revived;
    };
    for gone in remote.gone.iter().filter(|gone| gone.table == table) {
        let kept = known.get(&gone.pk).is_some_and(|mark| {
            !mark.gone && !mark.older_than(gone.stamp, remote.device(gone.device))
        });
        if kept {
            revived.insert(gone.pk.clone(), gone.stamp);
        }
    }
    let Some(batch) = remote.tables.get(table) else {
        return revived;
    };
    let Some(key) = shared_key(shape, batch) else {
        return revived;
    };
    for row in &batch.rows {
        let pk = key_of(&row.values, &key);
        if let Some(mark) = known.get(&pk)
            && mark.gone
            && mark.older_than(row.stamp, remote.device(row.device))
        {
            revived.insert(pk, mark.stamp);
        }
    }
    revived
}

/// Linha que chegou e ganhou da daqui.
struct Incoming<'a> {
    shape: &'a Shape,
    columns: &'a [String],
    pk: String,
    row: &'a Row,
}

fn apply(
    tx: &Transaction<'_>,
    shapes: &[Shape],
    here: Here<'_>,
    remote: &Snapshot,
) -> Result<Merged, StorageError> {
    let mut merged = Merged::default();
    let mut marks: Marks<'_> = HashMap::new();
    for shape in shapes {
        marks.insert(shape.table, read_marks(tx, shape.table)?);
    }
    let wins = |table: &str, pk: &str, stamp: i64, device: &str| {
        marks
            .get(table)
            .and_then(|known| known.get(pk))
            .is_none_or(|mark| mark.older_than(stamp, device))
    };
    let revived = revived_plans(&marks, shapes, remote);
    let left_with_plan = |table: &str, pk: &str, stamp: i64| {
        PLAN_CHILDREN.contains(&table)
            && split_key(pk).next().and_then(|plan| revived.get(plan)) == Some(&stamp)
    };
    for gone in &remote.gone {
        let device = remote.device(gone.device);
        if left_with_plan(&gone.table, &gone.pk, gone.stamp) {
            continue;
        }
        let Some(shape) = shapes.iter().find(|shape| shape.table == gone.table) else {
            continue;
        };
        if shape.accepts(&gone.pk) && wins(shape.table, &gone.pk, gone.stamp, device) {
            merged.removed += remove(tx, shape, &gone.pk)?;
            let mark = Mark {
                hash: String::new(),
                stamp: gone.stamp,
                device: device.to_string(),
                gone: true,
            };
            write_mark(tx, shape.table, &gone.pk, &mark)?;
        }
    }
    let mut waiting = Vec::new();
    for shape in shapes {
        let Some(batch) = remote.tables.get(shape.table) else {
            continue;
        };
        let Some(key) = shared_key(shape, batch) else {
            continue;
        };
        for row in &batch.rows {
            let pk = key_of(&row.values, &key);
            let back = marks[shape.table]
                .get(&pk)
                .is_some_and(|mark| mark.gone && left_with_plan(shape.table, &pk, mark.stamp));
            let newer = wins(shape.table, &pk, row.stamp, remote.device(row.device));
            if shape.accepts(&pk) && (newer || back) {
                waiting.push(Incoming {
                    shape,
                    columns: &batch.columns,
                    pk,
                    row,
                });
            }
        }
    }
    // Uma linha pode esbarrar no nome que outra ainda vai liberar: as que sobram tentam de novo.
    while !waiting.is_empty() {
        let before = waiting.len();
        let mut left = Vec::new();
        for item in waiting {
            if write_row(tx, here, remote, &item)? {
                merged.updated += 1;
            } else {
                left.push(item);
            }
        }
        waiting = left;
        if waiting.len() == before {
            merged.skipped = before;
            break;
        }
    }
    Ok(merged)
}

fn shared_key(shape: &Shape, batch: &Batch) -> Option<Vec<usize>> {
    shape
        .key
        .iter()
        .map(|at| batch.place(&shape.columns[*at]))
        .collect()
}

fn remove(tx: &Transaction<'_>, shape: &Shape, pk: &str) -> Result<usize, StorageError> {
    let filter: Vec<String> = shape
        .key
        .iter()
        .map(|at| format!("{} = ?", shape.columns[*at]))
        .collect();
    let sql = format!("DELETE FROM {} WHERE {}", shape.table, filter.join(" AND "));
    Ok(tx
        .prepare_cached(&sql)?
        .execute(params_from_iter(split_key(pk)))?)
}

/// Grava a linha e a marca dela. `false` quando uma regra do banco não deixou.
fn write_row(
    tx: &Transaction<'_>,
    here: Here<'_>,
    remote: &Snapshot,
    item: &Incoming<'_>,
) -> Result<bool, StorageError> {
    let shape = item.shape;
    // Só as colunas que este banco também tem: o outro aparelho pode ser mais antigo.
    let kept: Vec<usize> = (0..item.columns.len())
        .filter(|at| shape.columns.contains(&item.columns[*at]))
        .collect();
    let names: Vec<&str> = kept.iter().map(|at| item.columns[*at].as_str()).collect();
    let is_key = |name: &str| shape.key.iter().any(|at| shape.columns[*at] == name);
    let sets: Vec<String> = names
        .iter()
        .filter(|name| !is_key(name))
        .map(|name| format!("{name} = excluded.{name}"))
        .collect();
    let keys: Vec<&str> = shape
        .key
        .iter()
        .map(|at| shape.columns[*at].as_str())
        .collect();
    let action = if sets.is_empty() {
        "NOTHING".to_string()
    } else {
        format!("UPDATE SET {}", sets.join(", "))
    };
    let sql = format!(
        "INSERT INTO {} ({}) VALUES ({}) ON CONFLICT({}) DO {action}",
        shape.table,
        names.join(", "),
        vec!["?"; names.len()].join(", "),
        keys.join(", "),
    );
    if shape.table == "notes" {
        keep_revision(tx, here, item)?;
    }
    let values = kept.iter().map(|at| to_sql(&item.row.values[*at]));
    match tx.prepare_cached(&sql)?.execute(params_from_iter(values)) {
        Ok(_) => {}
        Err(rusqlite::Error::SqliteFailure(err, _))
            if err.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            return Ok(false);
        }
        Err(err) => return Err(err.into()),
    }
    let mark = Mark {
        hash: stored_hash(tx, shape, &item.pk)?.unwrap_or_default(),
        stamp: item.row.stamp,
        device: remote.device(item.row.device).to_string(),
        gone: false,
    };
    write_mark(tx, shape.table, &item.pk, &mark)?;
    Ok(true)
}

fn to_sql(value: &Value) -> rusqlite::types::Value {
    use rusqlite::types::Value as Sql;
    match value {
        Value::Null => Sql::Null,
        Value::Bool(flag) => Sql::Integer(i64::from(*flag)),
        Value::Number(number) => number.as_i64().map_or_else(
            || Sql::Real(number.as_f64().unwrap_or_default()),
            Sql::Integer,
        ),
        Value::String(text) => Sql::Text(text.clone()),
        Value::Array(_) | Value::Object(_) => Sql::Text(value.to_string()),
    }
}

/// O texto daqui que vai ser trocado fica guardado como versão antiga da nota.
fn keep_revision(
    tx: &Transaction<'_>,
    here: Here<'_>,
    item: &Incoming<'_>,
) -> Result<(), StorageError> {
    let body = item
        .columns
        .iter()
        .position(|column| column == "body_md")
        .and_then(|at| item.row.values[at].as_str())
        .unwrap_or_default();
    let id = estudy_domain::EntityId::new_v7().to_string();
    let at = chrono::DateTime::from_timestamp_millis(here.now)
        .unwrap_or_default()
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let kept = tx.execute(
        "INSERT INTO note_revisions (id, note_id, body_md, created_at)
         SELECT ?1, n.id, n.body_md, ?3 FROM notes n
         JOIN sync_rows s ON s.tbl = 'notes' AND s.pk = n.id
         WHERE n.id = ?2 AND s.device = ?4 AND n.body_md <> '' AND n.body_md <> ?5",
        [&id, &item.pk, &at, here.device, body],
    )?;
    if kept > 0 {
        tx.execute(
            "DELETE FROM note_revisions WHERE note_id = ?1 AND id NOT IN (
                 SELECT id FROM note_revisions WHERE note_id = ?1
                 ORDER BY created_at DESC, id DESC LIMIT ?2)",
            rusqlite::params![item.pk, MAX_REVISIONS],
        )?;
    }
    Ok(())
}

/// Um lado apagou o item e o outro criou algo dentro dele: solta a referência ou apaga a linha,
/// como o banco faria se tudo tivesse acontecido em um aparelho só.
fn repair_references(tx: &Transaction<'_>) -> Result<(), StorageError> {
    loop {
        let broken: Vec<(String, i64, i64)> = tx
            .prepare_cached("SELECT \"table\", rowid, fkid FROM pragma_foreign_key_check WHERE rowid IS NOT NULL")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect::<Result<_, _>>()?;
        if broken.is_empty() {
            return Ok(());
        }
        for (table, rowid, fkid) in broken {
            let (column, action): (String, String) = tx.query_row(
                "SELECT \"from\", on_delete FROM pragma_foreign_key_list(?1) WHERE id = ?2",
                rusqlite::params![table, fkid],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            let sql = if action == "SET NULL" {
                format!("UPDATE {table} SET {column} = NULL WHERE rowid = ?1")
            } else {
                format!("DELETE FROM {table} WHERE rowid = ?1")
            };
            tx.execute(&sql, [rowid])?;
        }
    }
}
