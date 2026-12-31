//! Junta itens que são a mesma coisa com identificadores diferentes.
//!
//! Dois aparelhos que criaram a matéria "Cálculo" separados têm duas linhas, e o nome é único no
//! banco. Fica o menor identificador nos dois lados, então a ordem das trocas não importa.

use rusqlite::{Connection, OptionalExtension};
use serde_json::Value;
use std::collections::HashMap;

use super::rows::{Reading, key_text, note_changes, read_table};
use super::tables::{Shape, TABLES};
use super::{Batch, Snapshot};
use crate::error::StorageError;

/// Colunas que identificam o item para a pessoa. As tabelas referidas vêm antes.
const NATURAL_KEYS: &[(&str, &[&str])] = &[
    ("tags", &["name"]),
    ("task_templates", &["name"]),
    ("study_subjects", &["name"]),
    ("study_topics", &["subject_id", "title"]),
    ("bookshelves", &["name"]),
    ("reading_goals", &["period_type", "period_key"]),
    ("mood_logs", &["profile_id", "log_date"]),
    ("inventory_items", &["profile_id", "item_kind", "item_key"]),
];

/// Troca, no banco e no que chegou, os identificadores repetidos pelo que fica.
///
/// Devolve se o perfil mudou de identificador: a carteira é assinada com ele.
pub(super) fn unify(
    conn: &Connection,
    shapes: &[Shape],
    device: &str,
    remote: &mut Snapshot,
) -> Result<bool, StorageError> {
    let mut touched = false;
    let profile = unify_profile(conn, remote)?;
    touched |= profile;
    for (table, columns) in NATURAL_KEYS {
        let pairs = twins(conn, shapes, remote, table, columns)?;
        touched |= apply_pairs(conn, remote, table, pairs)?;
    }
    let pairs = daily_twins(conn, shapes, remote)?;
    touched |= apply_pairs(conn, remote, "notes", pairs)?;
    touched |= separate_slugs(conn, shapes, remote)?;
    if touched {
        for shape in shapes {
            note_changes(conn, shape, Reading::Renamed { device })?;
        }
    }
    Ok(profile)
}

/// Identificadores de duas linhas que são o mesmo item: (daqui, de lá).
type Twin = (String, String);

fn unify_profile(conn: &Connection, remote: &mut Snapshot) -> Result<bool, StorageError> {
    let mine: Option<String> = conn
        .query_row(
            "SELECT id FROM local_profiles WHERE deleted_at IS NULL ORDER BY created_at ASC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let theirs = remote.tables.get("local_profiles").and_then(|batch| {
        let id = batch.place("id")?;
        let created = batch.place("created_at")?;
        batch
            .rows
            .iter()
            .min_by_key(|row| key_text(&row.values[created]))
            .map(|row| key_text(&row.values[id]))
    });
    match (mine, theirs) {
        (Some(mine), Some(theirs)) if mine != theirs => {
            let moved = theirs < mine;
            apply_pairs(conn, remote, "local_profiles", vec![(mine, theirs)])?;
            Ok(moved)
        }
        _ => Ok(false),
    }
}

fn natural_key(batch_columns: &[usize], values: &[Value]) -> String {
    let parts: Vec<String> = batch_columns
        .iter()
        .map(|at| key_text(&values[*at]).to_ascii_lowercase())
        .collect();
    parts.join("\u{1f}")
}

fn places(columns: &[String], wanted: &[&str]) -> Option<Vec<usize>> {
    wanted
        .iter()
        .map(|name| columns.iter().position(|column| column == name))
        .collect()
}

/// Nomes das colunas e as linhas de uma tabela.
type Table = (Vec<String>, Vec<Vec<Value>>);

fn local_rows(
    conn: &Connection,
    shapes: &[Shape],
    table: &str,
) -> Result<Option<Table>, StorageError> {
    let Some(shape) = shapes.iter().find(|shape| shape.table == table) else {
        return Ok(None);
    };
    let rows = read_table(conn, shape)?;
    let values = rows.into_iter().map(|(_, values)| values).collect();
    Ok(Some((shape.columns.clone(), values)))
}

fn twins(
    conn: &Connection,
    shapes: &[Shape],
    remote: &Snapshot,
    table: &str,
    names: &[&str],
) -> Result<Vec<Twin>, StorageError> {
    let Some((columns, rows)) = local_rows(conn, shapes, table)? else {
        return Ok(Vec::new());
    };
    let Some(batch) = remote.tables.get(table) else {
        return Ok(Vec::new());
    };
    Ok(match_rows(&columns, &rows, batch, names, |_, _| true))
}

/// Só a nota do dia é única por data; as outras podem repetir.
fn daily_twins(
    conn: &Connection,
    shapes: &[Shape],
    remote: &Snapshot,
) -> Result<Vec<Twin>, StorageError> {
    let Some((columns, rows)) = local_rows(conn, shapes, "notes")? else {
        return Ok(Vec::new());
    };
    let Some(batch) = remote.tables.get("notes") else {
        return Ok(Vec::new());
    };
    let is_daily = |columns: &[String], values: &[Value]| {
        let get = |name: &str| {
            let at = columns.iter().position(|column| column == name);
            at.map_or(&Value::Null, |at| &values[at])
        };
        get("kind") == "daily" && get("deleted_at").is_null() && !get("note_date").is_null()
    };
    Ok(match_rows(&columns, &rows, batch, &["note_date"], is_daily))
}

fn match_rows(
    columns: &[String],
    rows: &[Vec<Value>],
    batch: &Batch,
    names: &[&str],
    counts: impl Fn(&[String], &[Value]) -> bool,
) -> Vec<Twin> {
    let ids = (places(columns, &["id"]), places(&batch.columns, &["id"]));
    let keys = (places(columns, names), places(&batch.columns, names));
    let ((Some(my_id), Some(their_id)), (Some(my_key), Some(their_key))) = (ids, keys) else {
        return Vec::new();
    };
    let mine: HashMap<String, String> = rows
        .iter()
        .filter(|values| counts(columns, values))
        .map(|values| (natural_key(&my_key, values), key_text(&values[my_id[0]])))
        .collect();
    batch
        .rows
        .iter()
        .filter(|row| counts(&batch.columns, &row.values))
        .filter_map(|row| {
            let id = key_text(&row.values[their_id[0]]);
            let known = mine.get(&natural_key(&their_key, &row.values))?;
            (*known != id).then(|| (known.clone(), id))
        })
        .collect()
}

fn apply_pairs(
    conn: &Connection,
    remote: &mut Snapshot,
    table: &str,
    pairs: Vec<Twin>,
) -> Result<bool, StorageError> {
    let mut touched = false;
    for (mine, theirs) in pairs {
        if theirs < mine {
            rename_everywhere(conn, &mine, &theirs)?;
            conn.execute(
                "UPDATE OR REPLACE sync_rows SET pk = ?3 WHERE tbl = ?1 AND pk = ?2",
                [table, &mine, &theirs],
            )?;
            touched = true;
        } else {
            remote.rename(&theirs, &mine);
        }
    }
    Ok(touched)
}

/// Troca o identificador em todo texto do banco: chaves, referências e campos livres.
///
/// Identificadores são UUIDs, então a mesma sequência de letras é sempre o mesmo item.
fn rename_everywhere(conn: &Connection, old: &str, new: &str) -> Result<(), StorageError> {
    for table in TABLES
        .iter()
        .chain(&["wallet_ledger", "wallet_checkpoints", "sync_ledger"])
    {
        let columns: Vec<String> = conn
            .prepare_cached("SELECT name FROM pragma_table_info(?1) WHERE type = 'TEXT'")?
            .query_map([table], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        for column in columns {
            conn.prepare_cached(&format!(
                "UPDATE {table} SET {column} = replace({column}, ?1, ?2) WHERE instr({column}, ?1) > 0"
            ))?
            .execute([old, new])?;
        }
    }
    Ok(())
}

/// Notas diferentes com o mesmo endereço: a de identificador maior ganha um final próprio.
fn separate_slugs(
    conn: &Connection,
    shapes: &[Shape],
    remote: &mut Snapshot,
) -> Result<bool, StorageError> {
    let pairs = twins(conn, shapes, remote, "notes", &["slug"])?;
    let mut touched = false;
    for (mine, theirs) in pairs {
        if theirs < mine {
            conn.execute(
                "UPDATE notes SET slug = slug || '-' || substr(id, -6) WHERE id = ?1",
                [&mine],
            )?;
            touched = true;
        } else if let Some(batch) = remote.tables.get_mut("notes")
            && let (Some(id), Some(slug)) = (batch.place("id"), batch.place("slug"))
        {
            for row in &mut batch.rows {
                if key_text(&row.values[id]) == theirs {
                    let tail = &theirs[theirs.len().saturating_sub(6)..];
                    row.values[slug] = format!("{}-{tail}", key_text(&row.values[slug])).into();
                }
            }
        }
    }
    Ok(touched)
}
