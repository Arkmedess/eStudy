//! Mensagens JSON-RPC do MCP: uma requisição por linha, uma resposta por requisição.

use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use std::path::Path;

use crate::tools;

const PROTOCOL_VERSION: &str = "2025-06-18";

/// Responde a uma linha recebida. Notificações (sem `id`) não têm resposta.
pub fn respond(line: &str, now: DateTime<Utc>, db_path: &Path) -> Option<Value> {
    let Ok(request) = serde_json::from_str::<Value>(line) else {
        return Some(failure(&Value::Null, -32700, "JSON inválido"));
    };
    let id = request.get("id")?;
    let params = &request["params"];
    let result = match request["method"].as_str() {
        Some("initialize") => Ok(json!({
            "protocolVersion": params["protocolVersion"].as_str().unwrap_or(PROTOCOL_VERSION),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "estudy", "version": env!("CARGO_PKG_VERSION") },
        })),
        Some("ping") => Ok(json!({})),
        Some("tools/list") => Ok(json!({ "tools": tools::describe() })),
        Some("tools/call") => call(params, now, db_path),
        _ => Err((-32601, "método desconhecido".to_string())),
    };
    Some(match result {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err((code, message)) => failure(id, code, &message),
    })
}

fn failure(id: &Value, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// Pedido recusado volta como resultado com `isError`, para o agente ler a causa.
fn call(params: &Value, now: DateTime<Utc>, db_path: &Path) -> Result<Value, (i32, String)> {
    let name = params["name"].as_str().unwrap_or_default();
    let tool = tools::find(name).ok_or((-32602, format!("ferramenta desconhecida: {name}")))?;
    let args = match &params["arguments"] {
        Value::Null => json!({}),
        args => args.clone(),
    };
    let (text, is_error) = match tools::run(tool, &args, now, db_path) {
        Ok(data) => (data.to_string(), false),
        Err(err) => (err.to_string(), true),
    };
    Ok(json!({ "content": [{ "type": "text", "text": text }], "isError": is_error }))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use estudy_app::{AgentOutcome, open_existing};
    use estudy_storage::{
        AGENT_WRITES, AgentAction, MONEY_HIDDEN, SqliteAgentLogRepository,
        SqlitePreferencesRepository, apply_migrations, open_connection,
    };
    use std::path::PathBuf;
    use tempfile::TempDir;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 23, 12, 0, 0).unwrap()
    }

    fn ask(request: &Value, db: &Path) -> Value {
        respond(&request.to_string(), now(), db).unwrap()
    }

    /// Chama a ferramenta e devolve o texto e se foi recusada.
    fn use_tool(name: &str, args: &Value, db: &Path) -> (String, bool) {
        let params = json!({ "name": name, "arguments": args });
        let reply = ask(
            &json!({ "id": 1, "method": "tools/call", "params": params }),
            db,
        );
        let result = &reply["result"];
        (
            result["content"][0]["text"].as_str().unwrap().to_string(),
            result["isError"].as_bool().unwrap(),
        )
    }

    fn database(writes: &str) -> (TempDir, PathBuf) {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("estudy.db");
        let mut conn = open_connection(&path).unwrap();
        apply_migrations(&mut conn, None, now()).unwrap();
        allow(&path, writes);
        (dir, path)
    }

    fn allow(db: &Path, writes: &str) {
        let conn = open_existing(db).unwrap();
        SqlitePreferencesRepository::set(&conn, AGENT_WRITES, writes, now()).unwrap();
    }

    fn log(db: &Path) -> Vec<AgentAction> {
        SqliteAgentLogRepository::recent(&open_existing(db).unwrap(), 10).unwrap()
    }

    #[test]
    fn every_tool_says_whether_it_writes_and_none_deletes() {
        let reply = ask(&json!({ "id": 1, "method": "tools/list" }), Path::new("x"));
        let tools = reply["result"]["tools"].as_array().unwrap();
        let reads = tools
            .iter()
            .filter(|tool| tool["annotations"]["readOnlyHint"] == true);
        assert_eq!((tools.len(), reads.count()), (13, 6));
        for tool in tools {
            assert_eq!(tool["annotations"]["destructiveHint"], false);
            assert_eq!(tool["inputSchema"]["additionalProperties"], false);
        }
    }

    #[test]
    fn notifications_get_no_answer() {
        let line = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
        assert!(respond(line, now(), Path::new("x")).is_none());
    }

    #[test]
    fn missing_database_is_reported_without_creating_it() {
        let missing = Path::new("/nao/existe.db");
        for tool in ["tarefas_abertas", "tarefa_criar"] {
            assert!(use_tool(tool, &json!({ "titulo": "X" }), missing).1);
        }
        assert!(!missing.exists());
    }

    #[test]
    fn unknown_tool_is_rejected() {
        let request = json!({ "id": 3, "method": "tools/call", "params": { "name": "apagar" } });
        assert_eq!(ask(&request, Path::new("x"))["error"]["code"], -32602);
    }

    #[test]
    fn nothing_is_written_until_the_person_allows_it() {
        let (_dir, db) = database("off");
        let wanted = json!({ "titulo": "Ler capítulo 3", "dia": "2026-12-24" });
        let (text, refused) = use_tool("tarefa_criar", &wanted, &db);
        assert!(refused && text.contains("Ajustes"), "{text}");
        assert_eq!(use_tool("tarefas_abertas", &json!({}), &db).0, "[]");
        assert_eq!(log(&db)[0].outcome, AgentOutcome::Denied);

        allow(&db, "on");
        assert!(!use_tool("tarefa_criar", &wanted, &db).1);
        assert!(
            use_tool("tarefas_abertas", &json!({}), &db)
                .0
                .contains("Ler capítulo 3")
        );
        assert_eq!(log(&db)[0].outcome, AgentOutcome::Done);

        allow(&db, "off");
        assert!(use_tool("tarefa_criar", &wanted, &db).1);
    }

    #[test]
    fn bad_arguments_change_nothing_and_are_logged() {
        let (_dir, db) = database("on");
        for args in [
            json!({}),
            json!({ "titulo": "X", "dia": "amanhã" }),
            json!({ "titulo": "X", "prioridade": "máxima" }),
            json!({ "titulo": "X", "prazo": "2026-12-24" }),
        ] {
            assert!(use_tool("tarefa_criar", &args, &db).1, "{args}");
        }
        assert_eq!(use_tool("tarefas_abertas", &json!({}), &db).0, "[]");
        let log = log(&db);
        assert_eq!(log.len(), 4);
        assert!(log.iter().all(|a| a.outcome == AgentOutcome::Failed));
    }

    #[test]
    fn a_task_is_finished_by_its_id_and_the_log_names_it() {
        let (_dir, db) = database("on");
        let (created, _) = use_tool("tarefa_criar", &json!({ "titulo": "Prova" }), &db);
        let created: Value = serde_json::from_str(&created).unwrap();
        let args = json!({ "id": created["id"], "situacao": "concluida" });
        assert!(!use_tool("tarefa_atualizar", &args, &db).1);
        assert_eq!(use_tool("tarefas_abertas", &json!({}), &db).0, "[]");
        let named = log(&db)
            .iter()
            .filter(|action| action.args_json.contains("Prova"))
            .count();
        assert_eq!(named, 2);
    }

    #[test]
    fn agents_read_hours_and_reais_until_the_person_hides_them() {
        let (_dir, db) = database("on");
        let args = json!({ "titulo": "Aula", "dia": "2026-12-23", "inicio": "08:00" });
        assert!(!use_tool("compromisso_criar", &args, &db).1);
        let (agenda, _) = use_tool("agenda_dia", &json!({}), &db);
        assert!(agenda.contains("08:00") && agenda.contains("09:00"));

        let (month, refused) = use_tool("financas_mes", &json!({}), &db);
        assert!(!refused && month.contains("0,00"), "{month}");
        let conn = open_existing(&db).unwrap();
        SqlitePreferencesRepository::set(&conn, MONEY_HIDDEN, "on", now()).unwrap();
        let (month, refused) = use_tool("financas_mes", &json!({}), &db);
        assert!(refused && month.contains("escondeu") && !month.contains("0,00"));
    }

    #[test]
    fn long_texts_are_kept_short_in_the_log() {
        let (_dir, db) = database("on");
        let args = json!({ "titulo": "Resumo", "texto": "a".repeat(5_000) });
        assert!(!use_tool("anotacao_criar", &args, &db).1);
        assert!(log(&db)[0].args_json.len() < 400);
    }
}
