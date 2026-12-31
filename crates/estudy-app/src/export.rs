//! Tudo o que a pessoa registrou, em planilhas (CSV) e textos (Markdown).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use chrono::{DateTime, NaiveDate, Utc};
use estudy_domain::{
    Bookshelf, EntityId, KnowledgeNote, MoneyBook, MoneyEntry, RecurrenceRule, StudySubject,
};
use estudy_storage::{
    BookshelfSnapshot, SqliteBookshelfRepository, SqliteCalendarRepository,
    SqliteFinanceRepository, SqliteFocusRepository, SqliteHabitsRepository,
    SqliteProjectRepository, SqliteSecondBrainRepository, SqliteStudiesRepository, StorageError,
    StudiesSnapshot,
};
use rusqlite::Connection;

/// Maior nome de arquivo de nota, em letras.
const NAME_LETTERS: usize = 80;

/// Arquivo pronto para gravar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportedFile {
    /// Caminho dentro da pasta exportada, com `/`.
    pub path: String,
    /// Conteúdo em UTF-8.
    pub text: String,
}

/// Exportação em formatos que outros programas abrem.
pub struct ExportService;

impl ExportService {
    /// Um arquivo por assunto que tem algo registrado.
    ///
    /// Quem chama grava ou compartilha. As planilhas usam `;` e vírgula decimal, como o Excel e o
    /// `LibreOffice` em português esperam.
    pub fn files(conn: &Connection) -> Result<Vec<ExportedFile>, StorageError> {
        let money = SqliteFinanceRepository::load(conn)?;
        let shelf = SqliteBookshelfRepository::load_all(conn, 0)?;
        let studies = SqliteStudiesRepository::load_all(conn)?;
        let habits = SqliteHabitsRepository::list_habits(conn)?;
        let mut sheets = vec![
            money_entries(&money),
            money_plans(&money),
            money_goals(&money),
            tasks(conn)?,
            agenda(conn)?,
        ];
        sheets.extend(habit_sheets(&habits));
        sheets.extend(reading(&shelf));
        sheets.push(focus(conn)?);
        sheets.extend(study_sheets(&studies));

        let mut files: Vec<_> = sheets.into_iter().filter_map(Sheet::into_file).collect();
        files.extend(notes(&SqliteSecondBrainRepository::list_notes(conn)?));
        Ok(files)
    }
}

/// Planilha em montagem.
struct Sheet {
    name: &'static str,
    text: String,
    rows: usize,
}

impl Sheet {
    fn new(name: &'static str, header: &[&str]) -> Self {
        // A marca no começo faz o Excel ler os acentos.
        let text = format!("\u{feff}{}\r\n", header.join(";"));
        Self {
            name,
            text,
            rows: 0,
        }
    }

    fn row(&mut self, cells: &[String]) {
        let cells: Vec<_> = cells.iter().map(|cell| quoted(cell)).collect();
        self.text.push_str(&cells.join(";"));
        self.text.push_str("\r\n");
        self.rows += 1;
    }

    fn into_file(self) -> Option<ExportedFile> {
        (self.rows > 0).then(|| ExportedFile {
            path: format!("{}.csv", self.name),
            text: self.text,
        })
    }
}

fn quoted(cell: &str) -> String {
    // Um título que começa com `=` rodaria como fórmula ao abrir a planilha.
    let formula = cell.starts_with(['=', '+', '-', '@', '\t', '\r']) && !is_number(cell);
    let guard = if formula { "'" } else { "" };
    if guard.is_empty() && !cell.contains([';', '"', '\n', '\r']) {
        return cell.to_string();
    }
    format!("\"{guard}{}\"", cell.replace('"', "\"\""))
}

fn is_number(cell: &str) -> bool {
    let digits = cell.strip_prefix('-').unwrap_or(cell);
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit() || c == ',')
}

/// `1234,56`, sem separador de milhar.
fn money(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.unsigned_abs();
    format!("{sign}{},{:02}", cents / 100, cents % 100)
}

fn date(day: NaiveDate) -> String {
    day.format("%d/%m/%Y").to_string()
}

fn some_date(day: Option<NaiveDate>) -> String {
    day.map(date).unwrap_or_default()
}

/// Dia e hora. O banco guarda a hora do relógio da pessoa, então não há fuso a converter.
fn moment(at: DateTime<Utc>) -> (String, String) {
    (date(at.date_naive()), at.format("%H:%M").to_string())
}

fn yes(on: bool) -> String {
    if on { "sim" } else { "" }.to_string()
}

fn money_entries(book: &MoneyBook) -> Sheet {
    let mut sheet = Sheet::new(
        "financas",
        &[
            "Dia",
            "O que foi",
            "Entrou",
            "Saiu",
            "Entre contas",
            "Assunto",
            "Conta",
            "Vai para",
            "Parcela",
        ],
    );
    let mut entries: Vec<&MoneyEntry> = book.entries.iter().collect();
    entries.sort_by_key(|entry| entry.day);
    for entry in entries {
        let value = money(entry.cents);
        let none = String::new;
        let to = entry.destination();
        let (income, out, moved) = if entry.category.is_income() {
            (value, none(), none())
        } else if to.is_some() {
            (none(), none(), value)
        } else {
            (none(), value, none())
        };
        sheet.row(&[
            date(entry.day),
            entry.title.clone(),
            income,
            out,
            moved,
            book.category_name(entry.category).to_string(),
            book.place_name(entry.place).to_string(),
            to.map(|place| book.place_name(place).to_string())
                .unwrap_or_default(),
            entry
                .part
                .map(|(part, total)| format!("{part} de {total}"))
                .unwrap_or_default(),
        ]);
    }
    sheet
}

fn money_plans(book: &MoneyBook) -> Sheet {
    let mut sheet = Sheet::new(
        "financas-todo-mes",
        &["Nome", "Entra ou sai", "Valor", "Dias", "Assunto", "Conta"],
    );
    for plan in &book.plans {
        let days: Vec<_> = plan
            .slices()
            .iter()
            .map(|part| part.day.to_string())
            .collect();
        let way = if plan.category.is_income() {
            "Entra"
        } else {
            "Sai"
        };
        sheet.row(&[
            plan.title.clone(),
            way.to_string(),
            money(plan.cents),
            days.join(" e "),
            book.category_name(plan.category).to_string(),
            book.place_name(plan.place).to_string(),
        ]);
    }
    sheet
}

fn money_goals(book: &MoneyBook) -> Sheet {
    let mut sheet = Sheet::new(
        "financas-metas",
        &["Meta", "Quanto custa", "Já guardado", "Por mês"],
    );
    for goal in &book.goals {
        sheet.row(&[
            goal.title.clone(),
            money(goal.target),
            money(book.saved(goal.id)),
            money(goal.monthly),
        ]);
    }
    sheet
}

fn tasks(conn: &Connection) -> Result<Sheet, StorageError> {
    let projects: BTreeMap<EntityId, String> = SqliteProjectRepository::list_projects(conn)?
        .into_iter()
        .map(|project| (project.id, project.title))
        .collect();
    let mut sheet = Sheet::new(
        "tarefas",
        &[
            "Tarefa",
            "Situação",
            "Prioridade",
            "Projeto",
            "Fazer em",
            "Prazo",
            "Repete",
            "Blocos feitos",
            "Blocos previstos",
            "Etiquetas",
            "Passos",
            "Descrição",
        ],
    );
    for task in SqliteProjectRepository::list_tasks(conn)? {
        let names: Vec<_> = task
            .project_links
            .iter()
            .filter_map(|link| projects.get(&link.project_id).cloned())
            .collect();
        let steps: Vec<_> = task
            .checklist
            .iter()
            .map(|step| format!("[{}] {}", if step.done { "x" } else { " " }, step.title))
            .collect();
        sheet.row(&[
            task.title.clone(),
            task.status.label().to_string(),
            task.priority.label().to_string(),
            names.join(", "),
            some_date(task.planned_day()),
            some_date(task.deadline()),
            task.recurrence.clone().unwrap_or_default(),
            task.completed_pomos.to_string(),
            task.estimated_pomos.to_string(),
            task.tags.join(", "),
            steps.join("\n"),
            task.description_md.clone(),
        ]);
    }
    Ok(sheet)
}

fn agenda(conn: &Connection) -> Result<Sheet, StorageError> {
    let mut sheet = Sheet::new(
        "agenda",
        &[
            "Compromisso",
            "Dia",
            "Começo",
            "Fim",
            "Dia inteiro",
            "Repete",
            "Etiquetas",
            "Descrição",
        ],
    );
    let mut events = SqliteCalendarRepository::list_events(conn)?;
    events.sort_by_key(|event| event.starts_at);
    for event in events {
        let (day, start) = moment(event.starts_at);
        let (_, end) = moment(event.ends_at);
        let repeats = event.recurrence.map_or("", |rule| match rule {
            RecurrenceRule::Daily => "todo dia",
            RecurrenceRule::Weekly => "toda semana",
            RecurrenceRule::Monthly => "todo mês",
        });
        sheet.row(&[
            event.title.clone(),
            day,
            start,
            end,
            yes(event.all_day),
            repeats.to_string(),
            event.tags.join(", "),
            event.description.clone(),
        ]);
    }
    Ok(sheet)
}

fn habit_sheets(habits: &[estudy_domain::Habit]) -> [Sheet; 2] {
    let mut list = Sheet::new(
        "habitos",
        &[
            "Hábito",
            "Detalhe",
            "Vezes por semana",
            "Dias feitos",
            "Maior sequência",
        ],
    );
    let mut days = Sheet::new("habitos-dias", &["Dia", "Hábito"]);
    let mut marks = BTreeSet::new();
    for habit in habits {
        list.row(&[
            habit.title.clone(),
            habit.subtitle.clone(),
            habit.weekly_goal.to_string(),
            habit.completed_dates.len().to_string(),
            habit.longest_run().to_string(),
        ]);
        marks.extend(habit.completed_dates.iter().map(|day| (*day, &habit.title)));
    }
    for (day, title) in marks {
        days.row(&[date(day), title.clone()]);
    }
    [list, days]
}

fn reading(shelf: &BookshelfSnapshot) -> [Sheet; 3] {
    let title_of = |id: EntityId| {
        let book = shelf.books.iter().find(|book| book.id == id);
        book.map(|book| book.title.clone()).unwrap_or_default()
    };
    let mut quotes = Sheet::new("leitura-citacoes", &["Livro", "Página", "Citação", "Nota"]);
    for quote in shelf.books.iter().flat_map(|book| &book.quotes) {
        quotes.row(&[
            title_of(quote.book_id),
            quote.page_ref.clone(),
            quote.quote_text.clone(),
            quote.comment.clone(),
        ]);
    }
    let mut logs = Sheet::new(
        "leitura-dias",
        &["Dia", "Livro", "Quanto leu", "Parou em", "Nota"],
    );
    for log in &shelf.logs {
        logs.row(&[
            moment(log.logged_at).0,
            title_of(log.book_id),
            log.delta_units.to_string(),
            log.current_units.to_string(),
            log.comment.clone(),
        ]);
    }
    [books(shelf), logs, quotes]
}

fn books(shelf: &BookshelfSnapshot) -> Sheet {
    let mut sheet = Sheet::new(
        "leitura",
        &[
            "Livro",
            "Autor",
            "Gênero",
            "Formato",
            "Situação",
            "Está em",
            "Total",
            "Medida",
            "Estrelas",
            "Começou",
            "Terminou",
            "Estantes",
        ],
    );
    for book in &shelf.books {
        let shelves: Vec<_> = shelf
            .shelves
            .iter()
            .filter(|item: &&Bookshelf| book.shelf_ids.contains(&item.id))
            .map(|item| item.name.clone())
            .collect();
        let stars = book.rating_half_stars.map(|half| {
            let rest = if half % 2 == 0 { "" } else { ",5" };
            format!("{}{rest}", half / 2)
        });
        sheet.row(&[
            book.title.clone(),
            book.author.clone(),
            book.genre.clone(),
            book.format.label().to_string(),
            book.status.label().to_string(),
            book.current_units.to_string(),
            book.total_units.to_string(),
            book.progress_unit.short_label().to_string(),
            stars.unwrap_or_default(),
            some_date(book.started_at),
            some_date(book.finished_at),
            shelves.join(", "),
        ]);
    }
    sheet
}

fn focus(conn: &Connection) -> Result<Sheet, StorageError> {
    let mut sheet = Sheet::new(
        "foco",
        &["Dia", "Começo", "Minutos", "Em quê", "Parou antes"],
    );
    for block in SqliteFocusRepository::list_since(conn, NaiveDate::default())? {
        let (day, start) = moment(block.started_at);
        sheet.row(&[
            day,
            start,
            block.minutes.to_string(),
            block.title.unwrap_or_default(),
            yes(block.interrupted),
        ]);
    }
    Ok(sheet)
}

fn study_sheets(data: &StudiesSnapshot) -> [Sheet; 4] {
    let subject = |id: EntityId| {
        let found = data
            .subjects
            .iter()
            .find(|item: &&StudySubject| item.id == id);
        found.map(|item| item.name.clone()).unwrap_or_default()
    };
    let mut topics = Sheet::new(
        "estudos",
        &["Matéria", "Parte", "Assunto", "Lembrou", "Esqueceu", "Nota"],
    );
    for topic in &data.topics {
        topics.row(&[
            subject(topic.subject_id),
            topic.part.clone(),
            topic.title.clone(),
            topic.recalled.to_string(),
            topic.forgot.to_string(),
            topic.note.clone(),
        ]);
    }
    let mut sessions = Sheet::new(
        "estudos-dias",
        &["Dia", "Matéria", "Tipo", "Minutos", "Questões", "Acertos"],
    );
    for session in &data.sessions {
        sessions.row(&[
            date(session.session_date),
            subject(session.subject_id),
            session.modality.label().to_string(),
            session.duration_minutes.to_string(),
            session.questions_total.to_string(),
            session.questions_right.to_string(),
        ]);
    }
    let mut cards = Sheet::new(
        "estudos-cartoes",
        &["Matéria", "Frente", "Verso", "Próxima revisão"],
    );
    for card in &data.flashcards {
        cards.row(&[
            subject(card.subject_id),
            card.front_md.clone(),
            card.back_md.clone(),
            date(card.due_date),
        ]);
    }
    let mut errors = Sheet::new(
        "estudos-erros",
        &["Dia", "Matéria", "Questão", "Por que errei", "Correção"],
    );
    for error in &data.error_notes {
        errors.row(&[
            moment(error.created_at).0,
            subject(error.subject_id),
            error.question_summary.clone(),
            error.mistake_reason.clone(),
            error.correction_md.clone(),
        ]);
    }
    [topics, sessions, cards, errors]
}

/// Uma nota por arquivo, com o cabeçalho que o Obsidian e outros leem.
fn notes(notes: &[KnowledgeNote]) -> Vec<ExportedFile> {
    let mut taken = BTreeSet::new();
    notes
        .iter()
        .map(|note| ExportedFile {
            path: format!("notas/{}.md", free_name(&note.title, &mut taken)),
            text: note_text(note),
        })
        .collect()
}

fn note_text(note: &KnowledgeNote) -> String {
    let mut text = format!(
        "---\ntitle: {}\ntype: {}\ncreated: {}\nupdated: {}\n",
        yaml(&note.title),
        yaml(note.kind.label()),
        note.created_at.date_naive(),
        note.updated_at.date_naive(),
    );
    // Escrever em `String` não falha.
    if let Some(day) = note.day {
        let _ = writeln!(text, "day: {day}");
    }
    if let Some(source) = &note.source_url {
        let _ = writeln!(text, "source: {}", yaml(source));
    }
    if !note.tags.is_empty() {
        let tags: Vec<_> = note.tags.iter().map(|tag| yaml(tag)).collect();
        let _ = writeln!(text, "tags: [{}]", tags.join(", "));
    }
    let _ = write!(text, "---\n\n{}\n", note.body_md.trim_end());
    text
}

fn yaml(value: &str) -> String {
    let safe: String = value
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    format!("\"{}\"", safe.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Nome aceito por Windows, Linux e Android, sem repetir outro só por maiúsculas.
fn free_name(title: &str, taken: &mut BTreeSet<String>) -> String {
    let safe: String = title
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let words: Vec<_> = safe.split_whitespace().collect();
    let base: String = words.join(" ").chars().take(NAME_LETTERS).collect();
    let base = match base.trim() {
        "" => "Sem título",
        name => name,
    };
    let mut name = base.to_string();
    let mut copy = 1;
    while !taken.insert(name.to_lowercase()) {
        copy += 1;
        name = format!("{base} {copy}");
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_survive_separators_and_never_become_formulas() {
        assert_eq!(quoted("Pão; leite"), "\"Pão; leite\"");
        assert_eq!(quoted("diz \"oi\""), "\"diz \"\"oi\"\"\"");
        assert_eq!(quoted("=1+1"), "\"'=1+1\"");
        assert_eq!(quoted("-12"), "-12");
        assert_eq!(quoted("- comprar"), "\"'- comprar\"");
        assert_eq!(money(-123_456), "-1234,56");
        assert_eq!(money(5), "0,05");
    }

    #[test]
    fn note_names_are_safe_and_never_overwrite_each_other() {
        let mut taken = BTreeSet::new();
        assert_eq!(free_name("../a: b?", &mut taken), "a b");
        assert_eq!(free_name("A b", &mut taken), "A b 2");
        assert_eq!(free_name("///", &mut taken), "Sem título");
        assert_eq!(free_name(&"é".repeat(200), &mut taken).chars().count(), 80);
    }
}
