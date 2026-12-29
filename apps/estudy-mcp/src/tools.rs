//! Ferramentas expostas aos agentes e a porta por onde as gravações passam.

use chrono::{DateTime, Days, NaiveDate, NaiveTime, Utc};
use estudy_app::{
    AgendaService, AgentAccess, AgentAction, AgentOutcome, AppError, Connection, FinanceService,
    HabitsService, NewEvent, NewNote, NewTask, NotesService, StudiesService, TaskChange,
    TasksService, open_existing, open_read_only,
};
use estudy_domain::{TaskPriority, TaskStatus};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::path::Path;

use crate::views::{AgendaView, MonthView, TaskView};

const MONEY_CLOSED: &str = "A pessoa escondeu os valores de Finanças. Só ela pode mostrar, no olho \
                            da tela de Finanças do eStudy.";
const REFUSED: &str = "A pessoa não liberou alterações por agentes. Ela pode ligar no eStudy, em \
                       Ajustes › Agentes. Nada foi gravado.";
/// Quanto de cada texto recebido fica no registro.
const LOGGED_CHARS: usize = 120;

/// Uma ferramenta do servidor.
#[derive(Debug)]
pub struct Tool {
    name: &'static str,
    description: &'static str,
    writes: bool,
    required: &'static [&'static str],
}

const fn read(name: &'static str, description: &'static str) -> Tool {
    Tool {
        name,
        description,
        writes: false,
        required: &[],
    }
}

const fn write(
    name: &'static str,
    description: &'static str,
    required: &'static [&'static str],
) -> Tool {
    Tool {
        name,
        description,
        writes: true,
        required,
    }
}

const TOOLS: [Tool; 13] = [
    read(
        "estudos_resumo",
        "Matéria da vez no ciclo e revisões pendentes até hoje.",
    ),
    read(
        "materias_lista",
        "Matérias cadastradas, com data da prova e número de cartões.",
    ),
    read(
        "tarefas_abertas",
        "Tarefas ainda não concluídas, com id, prioridade, dia de fazer e prazo de entrega.",
    ),
    read(
        "habitos_hoje",
        "Hábitos, com id, se foram marcados hoje e o andamento da meta semanal.",
    ),
    read(
        "agenda_dia",
        "Compromissos e prazos de um dia, em ordem de horário. Sem `dia`, mostra hoje.",
    ),
    read(
        "financas_mes",
        "Mês corrente em Finanças: entrou, saiu, livre até o fim do mês, contas a vencer e gasto \
         por assunto. Recusa se a pessoa escondeu os valores.",
    ),
    write(
        "tarefa_criar",
        "Cria uma tarefa. Repetir o mesmo título aberto no mesmo dia devolve a que já existe.",
        &["titulo"],
    ),
    write(
        "tarefa_atualizar",
        "Muda título, situação, prioridade ou dia de uma tarefa pelo id de `tarefas_abertas`.",
        &["id"],
    ),
    write(
        "habito_marcar",
        "Marca um hábito como feito pelo id de `habitos_hoje`. Sem `dia`, vale hoje.",
        &["id"],
    ),
    write(
        "compromisso_criar",
        "Cria um compromisso na agenda. Sem `inicio`, ocupa o dia todo; sem `fim`, dura uma hora.",
        &["titulo", "dia"],
    ),
    write(
        "revisao_criar",
        "Põe um assunto na fila de revisão da matéria. Se já está nela, só antecipa a data. \
         Sem `dia`, vale amanhã.",
        &["materia", "assunto"],
    ),
    write(
        "cartoes_criar",
        "Cria até 100 cartões de pergunta e resposta em uma matéria, para revisar hoje. \
         Pergunta repetida fica de fora.",
        &["materia", "cartoes"],
    ),
    write(
        "anotacao_criar",
        "Cria uma anotação em Markdown no Segundo Cérebro.",
        &["titulo"],
    ),
];

/// Ferramenta pelo nome.
pub fn find(name: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|tool| tool.name == name)
}

/// Catálogo no formato de `tools/list`.
pub fn describe() -> Vec<Value> {
    TOOLS
        .iter()
        .map(|tool| {
            json!({
                "name": tool.name,
                "description": tool.description,
                "inputSchema": {
                    "type": "object",
                    "properties": properties(tool.name),
                    "required": tool.required,
                    "additionalProperties": false,
                },
                "annotations": {
                    "readOnlyHint": !tool.writes,
                    "destructiveHint": false,
                    "idempotentHint": true,
                    "openWorldHint": false,
                },
            })
        })
        .collect()
}

fn properties(tool: &str) -> Value {
    let text = |about: &str| json!({ "type": "string", "description": about });
    let day = text("AAAA-MM-DD");
    let title = text("Até 200 caracteres");
    let priority = json!({ "type": "string", "enum": ["baixa", "media", "alta", "urgente"] });
    let subject = text("Nome da matéria, como em `materias_lista`");
    match tool {
        "agenda_dia" => json!({ "dia": day }),
        "tarefa_criar" => json!({
            "titulo": title, "anotacoes": text("Markdown"), "prioridade": priority, "dia": day,
        }),
        "tarefa_atualizar" => json!({
            "id": text("Id da tarefa"),
            "titulo": title,
            "situacao": {
                "type": "string",
                "enum": ["backlog", "a_fazer", "em_andamento", "concluida"],
            },
            "prioridade": priority,
            "dia": text("AAAA-MM-DD; vazio tira a data"),
        }),
        "habito_marcar" => json!({
            "id": text("Id do hábito"),
            "dia": day,
            "feito": { "type": "boolean", "description": "`false` desmarca" },
        }),
        "compromisso_criar" => json!({
            "titulo": title, "dia": day, "inicio": text("HH:MM"), "fim": text("HH:MM"),
            "detalhes": text("Texto livre"),
        }),
        "revisao_criar" => json!({ "materia": subject, "assunto": title, "dia": day }),
        "cartoes_criar" => json!({
            "materia": subject,
            "cartoes": {
                "type": "array",
                "minItems": 1,
                "maxItems": 100,
                "items": {
                    "type": "object",
                    "properties": { "frente": text("Pergunta"), "verso": text("Resposta") },
                    "required": ["frente", "verso"],
                    "additionalProperties": false,
                },
            },
        }),
        "anotacao_criar" => json!({
            "titulo": title,
            "texto": text("Markdown"),
            "etiquetas": { "type": "array", "items": { "type": "string" }, "maxItems": 10 },
        }),
        _ => json!({}),
    }
}

/// Atende um pedido no banco do app.
pub fn run(
    tool: &Tool,
    args: &Value,
    now: DateTime<Utc>,
    db_path: &Path,
) -> Result<Value, AppError> {
    if !tool.writes {
        return consult(&open_read_only(db_path)?, tool.name, args, now);
    }
    let mut conn = open_existing(db_path)?;
    let result = if AgentAccess::may_write(&conn)? {
        change(&mut conn, tool.name, args, now).map_err(|err| (AgentOutcome::Failed, err))
    } else {
        let refused = AppError::Invalid(REFUSED.to_string());
        Err((AgentOutcome::Denied, refused))
    };
    let action = AgentAction {
        tool: tool.name.to_string(),
        args_json: summary(args, result.as_ref().ok()).to_string(),
        outcome: result
            .as_ref()
            .map_or_else(|(outcome, _)| *outcome, |_| AgentOutcome::Done),
        problem: result.as_ref().err().map(|(_, err)| err.to_string()),
        at: now,
    };
    // O pedido já terminou: falhar aqui faria o agente repetir o que foi gravado.
    if let Err(err) = AgentAccess::record(&conn, &action) {
        eprintln!("estudy-mcp: pedido não registrado: {err}");
    }
    result.map_err(|(_, err)| err)
}

/// Argumentos curtos o bastante para o registro, com o título do item mexido.
fn summary(args: &Value, saved: Option<&Value>) -> Value {
    let mut short = shortened(args);
    if let (Some(fields), Some(saved)) = (short.as_object_mut(), saved) {
        if let Some(title) = saved.get("title") {
            fields.entry("titulo").or_insert_with(|| shortened(title));
        }
        if let Some(count) = saved.get("created").filter(|created| created.is_u64()) {
            fields.insert("cartoes".to_string(), count.clone());
        }
    }
    short
}

fn shortened(value: &Value) -> Value {
    match value {
        Value::String(text) => text.chars().take(LOGGED_CHARS).collect::<String>().into(),
        Value::Array(items) => items.len().into(),
        Value::Object(fields) => fields
            .iter()
            .map(|(key, value)| (key.clone(), shortened(value)))
            .collect(),
        other => other.clone(),
    }
}

fn consult(
    conn: &Connection,
    tool: &str,
    args: &Value,
    now: DateTime<Utc>,
) -> Result<Value, AppError> {
    let today = now.date_naive();
    Ok(match tool {
        "estudos_resumo" => json!(StudiesService::summary(conn, today)?),
        "materias_lista" => json!(StudiesService::subjects(conn)?),
        "tarefas_abertas" => {
            let tasks = TasksService::open(conn)?.into_iter();
            json!(tasks.map(TaskView::from).collect::<Vec<_>>())
        }
        "agenda_dia" => {
            let args: DayArgs = read_args(args)?;
            let day = day_or(args.dia, today)?;
            let items = AgendaService::between(conn, day, day)?.into_iter();
            json!(items.map(AgendaView::from).collect::<Vec<_>>())
        }
        "financas_mes" => {
            if !AgentAccess::may_read_money(conn)? {
                return Err(AppError::Invalid(MONEY_CLOSED.to_string()));
            }
            json!(MonthView::from(FinanceService::month(conn, today)?))
        }
        _ => json!(HabitsService::today(conn, today)?),
    })
}

fn change(
    conn: &mut Connection,
    tool: &str,
    args: &Value,
    now: DateTime<Utc>,
) -> Result<Value, AppError> {
    let today = now.date_naive();
    let saved = match tool {
        "tarefa_criar" => {
            let args: TaskArgs = read_args(args)?;
            let new = NewTask {
                title: args.titulo,
                notes_md: args.anotacoes,
                priority: args.prioridade.map_or(TaskPriority::Medium, Into::into),
                day: args.dia.as_deref().map(day).transpose()?,
            };
            TasksService::create(conn, &new, now)?
        }
        "tarefa_atualizar" => {
            let args: TaskChangeArgs = read_args(args)?;
            let change = TaskChange {
                title: args.titulo,
                status: args.situacao.map(Into::into),
                priority: args.prioridade.map(Into::into),
                day: args.dia.as_deref().map(day_or_none).transpose()?,
            };
            TasksService::update(conn, &args.id, &change, now)?
        }
        "habito_marcar" => {
            let args: HabitArgs = read_args(args)?;
            let mark = (day_or(args.dia, today)?, args.feito.unwrap_or(true));
            HabitsService::mark(conn, &args.id, mark, now)?
        }
        "compromisso_criar" => {
            let args: EventArgs = read_args(args)?;
            let new = NewEvent {
                title: args.titulo,
                description: args.detalhes,
                day: day(&args.dia)?,
                start: args.inicio.as_deref().map(hour).transpose()?,
                end: args.fim.as_deref().map(hour).transpose()?,
            };
            AgendaService::create(conn, &new, now)?
        }
        "revisao_criar" => {
            let args: ReviewArgs = read_args(args)?;
            let due = day_or(args.dia, today + Days::new(1))?;
            StudiesService::add_review(conn, &args.materia, &args.assunto, due, now)?
        }
        "cartoes_criar" => {
            let args: CardsArgs = read_args(args)?;
            let cards: Vec<_> = args
                .cartoes
                .into_iter()
                .map(|card| (card.frente, card.verso))
                .collect();
            let created = StudiesService::add_cards(conn, &args.materia, &cards, now)?;
            return Ok(json!({ "created": created, "skipped": cards.len() - created }));
        }
        _ => {
            let args: NoteArgs = read_args(args)?;
            let new = NewNote {
                title: args.titulo,
                body_md: args.texto,
                tags: args.etiquetas,
            };
            NotesService::create(conn, &new, now)?
        }
    };
    Ok(json!(saved))
}

fn read_args<T: DeserializeOwned>(args: &Value) -> Result<T, AppError> {
    T::deserialize(args).map_err(|err| AppError::Invalid(format!("pedido inválido: {err}")))
}

fn day(raw: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(raw, "%Y-%m-%d")
        .map_err(|_| AppError::Invalid(format!("dia: “{raw}” não está em AAAA-MM-DD")))
}

fn day_or(raw: Option<String>, default: NaiveDate) -> Result<NaiveDate, AppError> {
    raw.map_or(Ok(default), |raw| day(&raw))
}

fn day_or_none(raw: &str) -> Result<Option<NaiveDate>, AppError> {
    (!raw.is_empty()).then(|| day(raw)).transpose()
}

fn hour(raw: &str) -> Result<NaiveTime, AppError> {
    NaiveTime::parse_from_str(raw, "%H:%M")
        .map_err(|_| AppError::Invalid(format!("horário: “{raw}” não está em HH:MM")))
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Priority {
    Baixa,
    Media,
    Alta,
    Urgente,
}

impl From<Priority> for TaskPriority {
    fn from(value: Priority) -> Self {
        match value {
            Priority::Baixa => Self::Low,
            Priority::Media => Self::Medium,
            Priority::Alta => Self::High,
            Priority::Urgente => Self::Urgent,
        }
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    Backlog,
    AFazer,
    EmAndamento,
    Concluida,
}

impl From<Status> for TaskStatus {
    fn from(value: Status) -> Self {
        match value {
            Status::Backlog => Self::Backlog,
            Status::AFazer => Self::Todo,
            Status::EmAndamento => Self::InProgress,
            Status::Concluida => Self::Done,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DayArgs {
    dia: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TaskArgs {
    titulo: String,
    #[serde(default)]
    anotacoes: String,
    prioridade: Option<Priority>,
    dia: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TaskChangeArgs {
    id: String,
    titulo: Option<String>,
    situacao: Option<Status>,
    prioridade: Option<Priority>,
    dia: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HabitArgs {
    id: String,
    dia: Option<String>,
    feito: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EventArgs {
    titulo: String,
    dia: String,
    inicio: Option<String>,
    fim: Option<String>,
    #[serde(default)]
    detalhes: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReviewArgs {
    materia: String,
    assunto: String,
    dia: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CardArgs {
    frente: String,
    verso: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CardsArgs {
    materia: String,
    cartoes: Vec<CardArgs>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NoteArgs {
    titulo: String,
    #[serde(default)]
    texto: String,
    #[serde(default)]
    etiquetas: Vec<String>,
}
