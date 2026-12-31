//! Leitura de linhas como valores e o registro de quando cada uma mudou.

use std::collections::HashMap;

use chrono::DateTime;
use rusqlite::{Connection, params, types::ValueRef};
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::tables::Shape;
use crate::error::StorageError;

/// Separa as partes de uma chave composta.
const KEY_GLUE: &str = "\u{1f}";

/// Última mudança conhecida de uma linha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Mark {
    pub hash: String,
    pub stamp: i64,
    pub device: String,
    pub gone: bool,
}

impl Mark {
    /// Vence quem mudou por último; no empate, o aparelho de nome maior, igual nos dois lados.
    pub(super) fn older_than(&self, stamp: i64, device: &str) -> bool {
        (self.stamp, self.device.as_str()) < (stamp, device)
    }
}

pub(super) fn read_value(raw: ValueRef<'_>) -> Value {
    match raw {
        ValueRef::Integer(number) => number.into(),
        ValueRef::Real(number) => number.into(),
        ValueRef::Text(text) => String::from_utf8_lossy(text).into_owned().into(),
        ValueRef::Null | ValueRef::Blob(_) => Value::Null,
    }
}

pub(super) fn key_text(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_string)
}

pub(super) fn key_of(values: &[Value], key: &[usize]) -> String {
    let parts: Vec<String> = key.iter().map(|at| key_text(&values[*at])).collect();
    parts.join(KEY_GLUE)
}

pub(super) fn split_key(pk: &str) -> impl Iterator<Item = &str> {
    pk.split(KEY_GLUE)
}

/// Resumo do conteúdo. Coluna vazia fica de fora: uma coluna nova em outra versão do banco não
/// pode fazer todas as linhas parecerem mudadas agora.
fn digest(columns: &[String], values: &[Value]) -> String {
    let mut hasher = Sha256::new();
    for (column, value) in columns.iter().zip(values).filter(|(_, v)| !v.is_null()) {
        hasher.update(column.as_bytes());
        hasher.update([0]);
        hasher.update(value.to_string().as_bytes());
        hasher.update([0]);
    }
    hex::encode(&hasher.finalize()[..16])
}

/// Linhas da tabela, com a chave na frente.
pub(super) fn read_table(
    conn: &Connection,
    shape: &Shape,
) -> Result<Vec<(String, Vec<Value>)>, StorageError> {
    let mut stmt = conn.prepare(&shape.select())?;
    let rows = stmt.query_map([], |row| {
        (0..shape.columns.len())
            .map(|at| Ok(read_value(row.get_ref(at)?)))
            .collect::<rusqlite::Result<Vec<Value>>>()
    })?;
    let mut found = Vec::new();
    for values in rows {
        let values = values?;
        found.push((key_of(&values, &shape.key), values));
    }
    Ok(found)
}

pub(super) fn read_marks(
    conn: &Connection,
    table: &str,
) -> Result<HashMap<String, Mark>, StorageError> {
    let mut stmt =
        conn.prepare_cached("SELECT pk, hash, stamp, device, gone FROM sync_rows WHERE tbl = ?1")?;
    let rows = stmt.query_map([table], |row| {
        let mark = Mark {
            hash: row.get(1)?,
            stamp: row.get(2)?,
            device: row.get(3)?,
            gone: row.get(4)?,
        };
        Ok((row.get(0)?, mark))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub(super) fn write_mark(
    conn: &Connection,
    table: &str,
    pk: &str,
    mark: &Mark,
) -> Result<(), StorageError> {
    conn.prepare_cached(
        "INSERT INTO sync_rows (tbl, pk, hash, stamp, device, gone) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(tbl, pk) DO UPDATE SET hash = excluded.hash, stamp = excluded.stamp,
             device = excluded.device, gone = excluded.gone",
    )?
    .execute(params![
        table,
        pk,
        mark.hash,
        mark.stamp,
        mark.device,
        mark.gone
    ])?;
    Ok(())
}

/// O que fazer com uma linha cujo conteúdo mudou desde a última leitura.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Reading<'a> {
    /// A pessoa mexeu neste aparelho, agora.
    Edited { device: &'a str, now: i64 },
    /// Só os identificadores mudaram: a hora da mudança continua a mesma.
    Renamed { device: &'a str },
}

/// Compara a tabela com o último registro e anota o que mudou. Devolve quantas linhas mudaram.
pub(super) fn note_changes(
    conn: &Connection,
    shape: &Shape,
    reading: Reading<'_>,
) -> Result<usize, StorageError> {
    let mut marks = read_marks(conn, shape.table)?;
    let mut changed = 0;
    for (pk, values) in read_table(conn, shape)? {
        let known = marks.remove(&pk);
        let hash = digest(&shape.columns, &values);
        if known
            .as_ref()
            .is_some_and(|mark| !mark.gone && mark.hash == hash)
        {
            continue;
        }
        let mark = fresh_mark(known, hash, row_time(shape, &values), reading);
        write_mark(conn, shape.table, &pk, &mark)?;
        changed += 1;
    }
    for (pk, mark) in marks.into_iter().filter(|(_, mark)| !mark.gone) {
        changed += 1;
        match reading {
            Reading::Edited { device, now } => {
                let gone = Mark {
                    hash: String::new(),
                    stamp: now.max(mark.stamp + 1),
                    device: device.to_string(),
                    gone: true,
                };
                write_mark(conn, shape.table, &pk, &gone)?;
            }
            Reading::Renamed { .. } => {
                conn.execute(
                    "DELETE FROM sync_rows WHERE tbl = ?1 AND pk = ?2",
                    [shape.table, &pk],
                )?;
            }
        }
    }
    Ok(changed)
}

/// Linha nunca vista entra com a própria hora: ligar um aparelho novo não pode vencer o antigo.
fn fresh_mark(known: Option<Mark>, hash: String, row_time: i64, reading: Reading<'_>) -> Mark {
    let (device, stamp) = match (known, reading) {
        (None, Reading::Edited { device, now }) => (device.to_string(), row_time.min(now)),
        (None, Reading::Renamed { device }) => (device.to_string(), row_time),
        (Some(mark), Reading::Edited { device, now }) => {
            (device.to_string(), now.max(mark.stamp + 1))
        }
        (Some(mark), Reading::Renamed { .. }) => (mark.device, mark.stamp),
    };
    Mark {
        hash,
        stamp,
        device,
        gone: false,
    }
}

/// Dá às linhas ainda sem registro um que vai parecer mudado na próxima leitura.
pub(super) fn mark_unseen(conn: &Connection, shape: &Shape) -> Result<(), StorageError> {
    let marks = read_marks(conn, shape.table)?;
    for (pk, values) in read_table(conn, shape)? {
        if !marks.contains_key(&pk) {
            let mark = Mark {
                hash: String::new(),
                stamp: row_time(shape, &values),
                device: String::new(),
                gone: false,
            };
            write_mark(conn, shape.table, &pk, &mark)?;
        }
    }
    Ok(())
}

fn row_time(shape: &Shape, values: &[Value]) -> i64 {
    shape
        .time
        .and_then(|at| values[at].as_str())
        .and_then(|raw| DateTime::parse_from_rfc3339(raw).ok())
        .map_or(0, |at| at.timestamp_millis())
}

/// Resumo da linha como ficou no banco; vazio se ela não está lá.
pub(super) fn stored_hash(
    conn: &Connection,
    shape: &Shape,
    pk: &str,
) -> Result<Option<String>, StorageError> {
    let filter: Vec<String> = shape
        .key
        .iter()
        .map(|at| format!("{} = ?", shape.columns[*at]))
        .collect();
    let sql = format!(
        "SELECT {} FROM {} WHERE {}",
        shape.columns.join(", "),
        shape.table,
        filter.join(" AND ")
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let mut rows = stmt.query(rusqlite::params_from_iter(split_key(pk)))?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    let values = (0..shape.columns.len())
        .map(|at| Ok(read_value(row.get_ref(at)?)))
        .collect::<rusqlite::Result<Vec<Value>>>()?;
    Ok(Some(digest(&shape.columns, &values)))
}
