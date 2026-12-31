//! Agenda, leitura, anotações e finanças.

use chrono::NaiveTime;
use estudy_app::{AgendaService, BooksService, FinanceService, NewEvent, NewNote, NotesService};
use estudy_domain::{BookStatus, MoneyChange, NoteKind, parse_quick_entry};

use super::{Core, Deleted, EventItem, Failure, FailureKind, event_item, wall};

/// Um dia da agenda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgendaDay {
    /// Dias a partir de hoje.
    pub days_from_today: u32,
    /// Compromissos e prazos, em ordem de horário.
    pub events: Vec<EventItem>,
}

/// Livro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookItem {
    /// Identificador.
    pub id: String,
    /// Título.
    pub title: String,
    /// Autor.
    pub author: String,
    /// Posição na paleta de categorias.
    pub color_index: u32,
    /// Onde parou.
    pub current: u32,
    /// Tamanho; zero quando a pessoa não informou.
    pub total: u32,
    /// `pág.`, `cap.`, `min` ou `%`, conforme o livro.
    pub unit: String,
    /// De 0 a 100.
    pub percent: u32,
}

/// O que a tela Leitura mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShelfView {
    /// Em leitura.
    pub reading: Vec<BookItem>,
    /// Na fila.
    pub waiting: Vec<BookItem>,
    /// Terminados neste ano.
    pub finished: u32,
    /// Meta de livros do ano.
    pub goal: u32,
}

/// Anotação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteItem {
    /// Identificador.
    pub id: String,
    /// Título.
    pub title: String,
    /// Texto em Markdown.
    pub body: String,
    /// Etiquetas.
    pub tags: Vec<String>,
    /// Presa no alto.
    pub pinned: bool,
}

/// Lançamento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyItem {
    /// Identificador.
    pub id: String,
    /// O que foi.
    pub title: String,
    /// Assunto.
    pub category: String,
    /// Valor em centavos.
    pub cents: i64,
    /// Entrou, em vez de sair.
    pub income: bool,
    /// Dias entre hoje e o lançamento; negativo já passou.
    pub days_from_today: i32,
}

/// Quanto foi em um assunto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpendingItem {
    /// Nome.
    pub name: String,
    /// Gasto no mês, em centavos.
    pub spent: i64,
    /// Limite, em centavos.
    pub limit: Option<i64>,
}

/// O que a tela Finanças mostra; valores em centavos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyView {
    /// Entrou no mês.
    pub income: i64,
    /// Saiu no mês.
    pub out: i64,
    /// Livre até o fim do mês.
    pub free: i64,
    /// Gasto por assunto, do maior ao menor.
    pub spending: Vec<SpendingItem>,
    /// Falta pagar ou receber.
    pub dues: Vec<MoneyItem>,
    /// Últimos lançamentos.
    pub recent: Vec<MoneyItem>,
}

impl Core {
    /// Dias com compromisso, de hoje até `days` dias adiante.
    pub fn agenda(&self, days: u32, now: i64) -> Result<Vec<AgendaDay>, Failure> {
        let today = wall(now)?.date_naive();
        let until = today + chrono::Days::new(days.into());
        let mut agenda: Vec<AgendaDay> = Vec::new();
        for event in AgendaService::between(&self.lock().0, today, until)? {
            let at = u32::try_from((event.date - today).num_days()).unwrap_or(0);
            let event = event_item(event);
            match agenda.last_mut() {
                Some(day) if day.days_from_today == at => day.events.push(event),
                _ => agenda.push(AgendaDay {
                    days_from_today: at,
                    events: vec![event],
                }),
            }
        }
        Ok(agenda)
    }

    /// Cria um compromisso a partir de uma frase, como `Dentista sexta 15h`.
    pub fn add_event(&self, line: String, now: i64) -> Result<(), Failure> {
        let now = wall(now)?;
        let typed = parse_quick_entry(&line, now.date_naive());
        let start = typed
            .time
            .and_then(|(hour, minute)| NaiveTime::from_hms_opt(hour.into(), minute.into(), 0));
        let new = NewEvent {
            title: typed.title,
            description: String::new(),
            day: typed.date.unwrap_or_else(|| now.date_naive()),
            start,
            end: None,
        };
        AgendaService::create(&mut self.lock().0, &new, now)?;
        Ok(())
    }

    /// Apaga um compromisso e as repetições dele.
    pub fn delete_event(&self, id: String, now: i64) -> Result<(), Failure> {
        let event = AgendaService::delete(&mut self.lock().0, &id, wall(now)?)?;
        *self.deleted() = Some(Deleted::Event(event));
        Ok(())
    }

    /// Livros em leitura e na fila.
    pub fn shelf(&self, now: i64) -> Result<ShelfView, Failure> {
        let now = wall(now)?;
        let books = BooksService::shelf(&self.lock().0, now)?;
        let year = chrono::Datelike::year(&now);
        let of = |status: BookStatus| {
            books
                .books
                .iter()
                .filter(|book| book.status == status)
                .map(|book| BookItem {
                    id: book.id.to_string(),
                    title: book.title.clone(),
                    author: book.author.clone(),
                    color_index: u32::try_from(book.color_index).unwrap_or(0),
                    current: book.current_units,
                    total: book.total_units,
                    unit: book.progress_unit.short_label().to_string(),
                    percent: book.progress_pct().into(),
                })
                .collect()
        };
        let finished = books.books.iter().filter(|book| {
            book.status == BookStatus::Completed
                && book
                    .finished_at
                    .is_some_and(|day| chrono::Datelike::year(&day) == year)
        });
        Ok(ShelfView {
            reading: of(BookStatus::Reading),
            waiting: of(BookStatus::WantToRead),
            finished: finished.map(|_| 1).sum(),
            goal: books.annual_goal_books.into(),
        })
    }

    /// Diz onde a pessoa parou em um livro.
    pub fn stop_at(&self, id: String, place: u32, now: i64) -> Result<(), Failure> {
        BooksService::stop_at(&mut self.lock().0, &id, place, "", wall(now)?)?;
        Ok(())
    }

    /// Anotações, com as presas na frente e depois as mais novas.
    pub fn notes(&self) -> Result<Vec<NoteItem>, Failure> {
        let mut notes = NotesService::list(&self.lock().0)?;
        notes.retain(|note| note.kind == NoteKind::Note);
        notes.sort_by_key(|note| (!note.pinned, std::cmp::Reverse(note.updated_at)));
        Ok(notes
            .into_iter()
            .map(|note| NoteItem {
                id: note.id.to_string(),
                title: note.title,
                body: note.body_md,
                tags: note.tags,
                pinned: note.pinned,
            })
            .collect())
    }

    /// Cria uma anotação ou, com `id`, troca título e texto; as etiquetas ficam. Devolve o `id`.
    pub fn save_note(
        &self,
        id: Option<String>,
        title: String,
        body: String,
        tags: Vec<String>,
        now: i64,
    ) -> Result<String, Failure> {
        let new = NewNote {
            title,
            body_md: body,
            tags,
        };
        let (conn, now) = (&self.lock().0, wall(now)?);
        let note = match id {
            Some(id) => NotesService::update(conn, &id, &new, now)?,
            None => NotesService::create(conn, &new, now)?,
        };
        Ok(note.id)
    }

    /// Apaga uma anotação.
    pub fn delete_note(&self, id: String, now: i64) -> Result<(), Failure> {
        Ok(NotesService::delete(&self.lock().0, &id, wall(now)?)?)
    }

    /// O mês em dinheiro.
    pub fn money(&self, now: i64) -> Result<MoneyView, Failure> {
        const RECENT: usize = 12;
        let today = wall(now)?.date_naive();
        let conn = &self.lock().0;
        let book = FinanceService::book(conn)?;
        let month = FinanceService::month(conn, today)?;
        let away = |day: chrono::NaiveDate| i32::try_from((day - today).num_days()).unwrap_or(0);
        let mut spending: Vec<SpendingItem> = month
            .categories
            .into_iter()
            .map(|category| SpendingItem {
                name: category.name,
                spent: category.spent,
                limit: category.limit,
            })
            .collect();
        spending.sort_by_key(|category| std::cmp::Reverse(category.spent));
        Ok(MoneyView {
            income: month.income,
            out: month.out,
            free: month.free,
            spending,
            dues: month
                .dues
                .into_iter()
                .enumerate()
                .map(|(at, due)| MoneyItem {
                    id: at.to_string(),
                    category: book.category_name(due.category).to_string(),
                    income: due.category.is_income(),
                    title: due.title,
                    cents: due.cents,
                    days_from_today: away(due.day),
                })
                .collect(),
            recent: book
                .entries
                .iter()
                .filter(|entry| entry.day <= today)
                .take(RECENT)
                .map(|entry| MoneyItem {
                    id: entry.id.to_string(),
                    title: entry.title.clone(),
                    category: book.category_name(entry.category).to_string(),
                    cents: entry.cents,
                    income: entry.category.is_income(),
                    days_from_today: away(entry.day),
                })
                .collect(),
        })
    }

    /// Lança uma frase, como `mercado 35,50 ontem`.
    pub fn add_money(&self, line: String, now: i64) -> Result<(), Failure> {
        FinanceService::add_line(&mut self.lock().0, &line, wall(now)?)?;
        Ok(())
    }

    /// Apaga um lançamento.
    pub fn delete_money(&self, id: String, now: i64) -> Result<(), Failure> {
        let conn = &mut self.lock().0;
        let entry = FinanceService::book(conn)?
            .entries
            .into_iter()
            .find(|entry| entry.id.to_string() == id)
            .ok_or_else(|| Failure {
                kind: FailureKind::NotFound,
                message: "lançamento não encontrado".to_string(),
            })?;
        let change = MoneyChange::DeleteEntry(entry.id);
        FinanceService::save(conn, &[change], wall(now)?)?;
        *self.deleted() = Some(Deleted::Money(entry));
        Ok(())
    }
}
