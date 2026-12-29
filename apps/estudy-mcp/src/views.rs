//! Como os dados aparecem para os agentes: em português, com valores e horários prontos para ler.

use chrono::NaiveDate;
use estudy_app::MonthSummary;
use estudy_domain::{CalendarOccurrence, Task, format_cents};
use serde::Serialize;

/// Tarefa ainda não concluída.
#[derive(Serialize)]
pub struct TaskView {
    id: String,
    title: String,
    status: &'static str,
    priority: &'static str,
    day: Option<String>,
    deadline: Option<NaiveDate>,
}

impl From<Task> for TaskView {
    fn from(task: Task) -> Self {
        Self {
            id: task.id.to_string(),
            day: task.planned_stamp().map(str::to_string),
            deadline: task.deadline(),
            title: task.title,
            status: task.status.label(),
            priority: task.priority.label(),
        }
    }
}

/// Compromisso ou prazo; sem horário, ocupa o dia todo.
#[derive(Serialize)]
pub struct AgendaView {
    title: String,
    start: Option<String>,
    end: Option<String>,
    is_task: bool,
    done: bool,
}

impl From<CalendarOccurrence> for AgendaView {
    fn from(item: CalendarOccurrence) -> Self {
        Self {
            start: (!item.all_day).then(|| clock(item.start_minute)),
            end: (!item.all_day).then(|| clock(item.end_minute)),
            is_task: item.is_task_deadline,
            done: item.is_completed,
            title: item.title,
        }
    }
}

fn clock(minute: u16) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

/// O mês corrente, em reais como `1.234,56`.
#[derive(Serialize)]
pub struct MonthView {
    income: String,
    out: String,
    free: String,
    dues: Vec<DueView>,
    categories: Vec<CategoryView>,
}

#[derive(Serialize)]
struct DueView {
    title: String,
    day: NaiveDate,
    amount: String,
    income: bool,
}

#[derive(Serialize)]
struct CategoryView {
    name: String,
    spent: String,
    limit: Option<String>,
}

impl From<MonthSummary> for MonthView {
    fn from(month: MonthSummary) -> Self {
        let dues = month.dues.into_iter().map(|due| DueView {
            title: match due.part {
                Some((at, total)) => format!("{} ({at} de {total})", due.title),
                None => due.title,
            },
            day: due.day,
            amount: format_cents(due.cents),
            income: due.category.is_income(),
        });
        let categories = month.categories.into_iter().map(|category| CategoryView {
            name: category.name,
            spent: format_cents(category.spent),
            limit: category.limit.map(format_cents),
        });
        Self {
            income: format_cents(month.income),
            out: format_cents(month.out),
            free: format_cents(month.free),
            dues: dues.collect(),
            categories: categories.collect(),
        }
    }
}
