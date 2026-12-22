//! Mensagens JSON-RPC do MCP: uma requisição por linha, uma resposta por requisição.

use chrono::NaiveDate;
use estudy_app::{Connection, HabitsService, StorageError, StudiesService, TasksService};
use serde_json::{Value, json};

const PROTOCOL_VERSION: &str = "2025-06-18";

/// Ferramentas expostas, todas somente leitura: `(nome, descrição)`.
const TOOLS: [(&str, &str); 3] = [
    (
        "estudos_resumo",
        "Matéria da vez no ciclo e revisões pendentes até hoje.",
    ),
    (
        "tarefas_abertas",
        "Tarefas ainda não concluídas, com prioridade e prazo.",
    ),
    (
        "habitos_hoje",
        "Hábitos marcados hoje e andamento da meta semanal.",
    ),
];

/// Responde a uma linha recebida. Notificações (sem `id`) não têm resposta.
pub fn respond(
    line: &str,
    today: NaiveDate,
    open: &dyn Fn() -> Result<Connection, StorageError>,
) -> Option<Value> {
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
        Some("tools/list") => Ok(json!({ "tools": TOOLS.map(describe) })),
        Some("tools/call") => call(params["name"].as_str().unwrap_or_default(), today, open),
        _ => Err((-32601, "método desconhecido".to_string())),
    };
    Some(match result {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err((code, message)) => failure(id, code, &message),
    })
}

fn describe((name, description): (&str, &str)) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": { "type": "object", "properties": {} },
        "annotations": { "readOnlyHint": true },
    })
}

fn failure(id: &Value, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// Falhas de leitura voltam como resultado com `isError`, para o cliente mostrar a causa.
fn call(
    name: &str,
    today: NaiveDate,
    open: &dyn Fn() -> Result<Connection, StorageError>,
) -> Result<Value, (i32, String)> {
    if !TOOLS.iter().any(|(tool, _)| *tool == name) {
        return Err((-32602, format!("ferramenta desconhecida: {name}")));
    }
    let data = open().and_then(|conn| read(&conn, name, today));
    Ok(match data {
        Ok(data) => content(&data.to_string(), false),
        Err(err) => content(
            &format!("Não foi possível ler o banco do eStudy: {err}"),
            true,
        ),
    })
}

fn content(text: &str, is_error: bool) -> Value {
    json!({ "content": [{ "type": "text", "text": text }], "isError": is_error })
}

fn read(conn: &Connection, name: &str, today: NaiveDate) -> Result<Value, StorageError> {
    Ok(match name {
        "estudos_resumo" => json!(StudiesService::summary(conn, today)?),
        "tarefas_abertas" => json!(TasksService::open_tasks(conn)?),
        _ => json!(HabitsService::today(conn, today)?),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(line: &str) -> Option<Value> {
        let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap_or_default();
        let missing = || estudy_app::open_read_only(std::path::Path::new("/nao/existe.db"));
        respond(line, today, &missing)
    }

    #[test]
    fn lists_only_read_only_tools() {
        let reply = ask(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#).unwrap_or_default();
        let tools = reply["result"]["tools"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert_eq!(tools.len(), 3);
        assert!(
            tools
                .iter()
                .all(|t| t["annotations"]["readOnlyHint"] == true)
        );
    }

    #[test]
    fn notifications_get_no_answer() {
        assert!(ask(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).is_none());
    }

    #[test]
    fn missing_database_is_reported_without_creating_it() {
        let reply = ask(
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"tarefas_abertas"}}"#,
        )
        .unwrap_or_default();
        assert_eq!(reply["result"]["isError"], true);
        assert!(!std::path::Path::new("/nao/existe.db").exists());
    }

    #[test]
    fn unknown_tool_is_rejected() {
        let reply =
            ask(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"apagar"}}"#)
                .unwrap_or_default();
        assert_eq!(reply["error"]["code"], -32602);
    }
}
