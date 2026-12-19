//! Estado e transições do módulo Estante de Leituras (`Estudy`).

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use estudy_domain::{
    Book, BookFormat, BookQuote, BookStatus, Bookshelf, EntityId, ProgressUnit, ReadingLog,
    pick_tbr_book,
};
use std::collections::{BTreeMap, BTreeSet};

use estudy_ui_kit::Icon;
use iced::widget::image;

use crate::command_palette::{AppRoute, PaletteAction, PaletteCommand};

fn utc_at(day: NaiveDate) -> DateTime<Utc> {
    day.and_hms_opt(12, 0, 0).map_or_else(Utc::now, |naive| {
        DateTime::from_naive_utc_and_offset(naive, Utc)
    })
}

/// Filtro principal de status na Estante de Leituras.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BookshelfFilter {
    /// Exibe todos os títulos da estante.
    #[default]
    All,
    /// Livros em leitura ativa.
    Reading,
    /// Lista de futuras leituras (`TBR`).
    WantToRead,
    /// Livros já concluídos.
    Completed,
    /// Leituras pausadas ou em espera.
    Paused,
}

impl BookshelfFilter {
    /// Lista ordenada de filtros principais.
    pub const ALL: [Self; 5] = [
        Self::All,
        Self::Reading,
        Self::WantToRead,
        Self::Completed,
        Self::Paused,
    ];

    /// Rótulo exibido nas cápsulas de filtro.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "Tudo",
            Self::Reading => "Lendo",
            Self::WantToRead => "Quero ler",
            Self::Completed => "Concluídos",
            Self::Paused => "Pausados",
        }
    }

    /// Informa se um livro com `status` corresponde a este filtro.
    #[must_use]
    pub const fn matches(self, status: BookStatus) -> bool {
        match self {
            Self::All => true,
            Self::Reading => matches!(status, BookStatus::Reading),
            Self::WantToRead => matches!(status, BookStatus::WantToRead),
            Self::Completed => matches!(status, BookStatus::Completed),
            Self::Paused => matches!(status, BookStatus::Paused | BookStatus::Abandoned),
        }
    }
}

/// Conjunto de alterações acumuladas da Estante para gravação em lote no `SQLite`.
#[derive(Debug, Clone, Default)]
pub struct BookshelfDirtyBatch {
    /// Identificadores de prateleiras alteradas ou criadas.
    pub dirty_shelf_ids: BTreeSet<EntityId>,
    /// Identificadores de prateleiras removidas.
    pub deleted_shelf_ids: BTreeSet<EntityId>,
    /// Identificadores de livros alterados ou criados.
    pub dirty_book_ids: BTreeSet<EntityId>,
    /// Identificadores de livros removidos.
    pub deleted_book_ids: BTreeSet<EntityId>,
    /// Registros recentes de avanço de páginas/unidades.
    pub pending_logs: Vec<ReadingLog>,
    /// Indica se a meta anual de leitura mudou.
    pub annual_goal_dirty: bool,
}

impl BookshelfDirtyBatch {
    /// Informa se não há nenhuma alteração pendente para gravar.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.dirty_shelf_ids.is_empty()
            && self.deleted_shelf_ids.is_empty()
            && self.dirty_book_ids.is_empty()
            && self.deleted_book_ids.is_empty()
            && self.pending_logs.is_empty()
            && !self.annual_goal_dirty
    }
}

/// Mensagens de interação da fatia Estante de Leituras.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookshelfMessage {
    /// Filtra a estante pelo status escolhido.
    SetFilter(BookshelfFilter),
    /// Filtra por uma prateleira personalizada (`None` = Todas).
    SelectShelf(Option<EntityId>),
    /// Atualiza a busca instantânea por título, autor ou gênero.
    SearchChanged(String),
    /// Seleciona um livro no *Reader Companion*.
    SelectBook(EntityId),
    /// Atualiza o campo de captura rápida em 1 linha (`Título — Autor`).
    QuickBookTitleChanged(String),
    /// Cria um novo livro a partir do campo inline em 1 linha.
    QuickCreateBook,
    /// Atualiza o campo inline de criação de prateleira.
    NewShelfNameChanged(String),
    /// Cria uma nova prateleira personalizada.
    CreateShelf,
    /// Vincula ou desvincula o livro da prateleira informada.
    ToggleBookShelf {
        /// Identificador do livro.
        book_id: EntityId,
        /// Identificador da prateleira.
        shelf_id: EntityId,
    },
    /// Altera o status de leitura de um livro.
    SetBookStatus {
        /// Identificador do livro.
        book_id: EntityId,
        /// Novo status aplicado.
        status: BookStatus,
    },
    /// Soma unidades (`+5`, `+10`, `+25` ou valor rápido) e promove status automaticamente.
    AdvanceProgress {
        /// Identificador do livro.
        book_id: EntityId,
        /// Quantidade de páginas, minutos ou capítulos avançados.
        delta: u32,
    },
    /// Define a avaliação em meias estrelas (`1..=10`) ou limpa (`None`).
    SetRating {
        /// Identificador do livro.
        book_id: EntityId,
        /// Nota em meias estrelas (`2` = `1.0★`, `9` = `4.5★`, `10` = `5.0★`).
        half_stars: Option<u8>,
    },
    /// Edita o campo de autor do livro selecionado.
    AuthorChanged(String),
    /// Edita o total de unidades (páginas/capítulos) do livro selecionado.
    TotalUnitsChanged(String),
    /// Altera o formato (`Físico`, `eBook`, `Audiobook`, etc.) do livro selecionado.
    FormatChanged(BookFormat),
    /// Edita a chave `Open Library` (`OL...M` ou `ISBN`) do livro selecionado.
    OpenLibraryKeyChanged(String),
    /// Edita o texto de nova citação do livro selecionado.
    NewQuoteTextChanged(String),
    /// Edita a página de referência da nova citação.
    NewQuotePageChanged(String),
    /// Adiciona uma nova citação ao livro selecionado.
    AddQuote,
    /// Sorteia um título da fila `Quero ler` (`TBR`) evitando repetição imediata.
    PickRandomTbr,
    /// Ajusta a meta anual de livros concluídos (`-1` ou `+1`).
    ShiftAnnualGoal(i16),
    /// Inicia um bloco Pomodoro dedicado à leitura do livro escolhido.
    StartReadingFocus(EntityId),
    /// Remove um livro da estante (suporta `Desfazer`).
    RemoveBook(EntityId),
    /// Restaura um livro recém-removido.
    RestoreBook(Box<Book>),
}

/// Estado completo da fatia Estante de Leituras.
#[derive(Debug, Clone)]
pub struct BookshelfState {
    /// Coleção completa de títulos da estante.
    pub books: Vec<Book>,
    /// Prateleiras personalizadas.
    pub shelves: Vec<Bookshelf>,
    /// Meta anual de livros concluídos.
    pub annual_goal_books: u16,
    /// Ano de referência da meta anual.
    pub goal_year: i32,
    /// Filtro de status ativo.
    pub filter: BookshelfFilter,
    /// Prateleira filtrada no momento (`None` = todas).
    pub active_shelf_id: Option<EntityId>,
    /// Texto de busca instantânea.
    pub search_query: String,
    /// Livro aberto no *Reader Companion*.
    pub selected_book_id: Option<EntityId>,
    /// Identificador do último livro efetivamente lido ou atualizado na Estante.
    pub last_read_book_id: Option<EntityId>,
    /// Rascunho de captura rápida em 1 linha (`Título — Autor`).
    pub quick_book_title: String,
    /// Rascunho de nova prateleira.
    pub new_shelf_name: String,
    /// Texto da nova citação em digitação.
    pub new_quote_text: String,
    /// Referência opcional de página para a nova citação.
    pub new_quote_page: String,
    /// Nome do último título sorteado via `Sortear TBR`.
    pub last_tbr_pick: Option<String>,
    tbr_cursor: usize,
    cover_cache: BTreeMap<EntityId, image::Handle>,
    attempted_cover_ids: BTreeSet<EntityId>,
    dirty_shelf_ids: BTreeSet<EntityId>,
    deleted_shelf_ids: BTreeSet<EntityId>,
    dirty_book_ids: BTreeSet<EntityId>,
    deleted_book_ids: BTreeSet<EntityId>,
    pending_logs: Vec<ReadingLog>,
    annual_goal_dirty: bool,
}

impl BookshelfState {
    /// Inicializa uma estante de exemplo com livros lendo, na fila `TBR` e concluídos.
    #[must_use]
    pub fn sample(today: NaiveDate) -> Self {
        let shelves = sample_shelves();
        let (books, first_id) = sample_books(today, &shelves);

        let last_read_book_id = books
            .iter()
            .find(|b| b.status == BookStatus::Reading)
            .map(|b| b.id);

        Self {
            books,
            shelves,
            annual_goal_books: 12,
            goal_year: today.year(),
            filter: BookshelfFilter::All,
            active_shelf_id: None,
            search_query: String::new(),
            selected_book_id: Some(first_id),
            last_read_book_id,
            quick_book_title: String::new(),
            new_shelf_name: String::new(),
            new_quote_text: String::new(),
            new_quote_page: String::new(),
            last_tbr_pick: None,
            tbr_cursor: 0,
            cover_cache: BTreeMap::new(),
            attempted_cover_ids: BTreeSet::new(),
            dirty_shelf_ids: BTreeSet::new(),
            deleted_shelf_ids: BTreeSet::new(),
            dirty_book_ids: BTreeSet::new(),
            deleted_book_ids: BTreeSet::new(),
            pending_logs: Vec::new(),
            annual_goal_dirty: false,
        }
    }

    /// Substitui os dados em memória pelo snapshot carregado do `SQLite`.
    pub fn load_from_parts(
        &mut self,
        books: Vec<Book>,
        shelves: Vec<Bookshelf>,
        annual_goal_books: u16,
        goal_year: i32,
    ) {
        self.books = books;
        self.shelves = shelves;
        self.annual_goal_books = annual_goal_books.max(1);
        self.goal_year = goal_year;
        self.selected_book_id = self
            .books
            .iter()
            .find(|b| b.status == BookStatus::Reading)
            .or_else(|| self.books.first())
            .map(|b| b.id);
        self.last_read_book_id = self
            .books
            .iter()
            .find(|b| b.status == BookStatus::Reading)
            .or_else(|| {
                self.books
                    .iter()
                    .rfind(|b| b.status == BookStatus::Completed)
            })
            .map(|b| b.id);
        self.attempted_cover_ids.clear();
        self.clear_dirty_flags();
    }

    /// Retorna o handle em cache da capa do livro, se já carregado.
    #[must_use]
    pub fn cover_handle(&self, book_id: EntityId) -> Option<&image::Handle> {
        self.cover_cache.get(&book_id)
    }

    /// Converte bytes baixados em `image::Handle` reutilizável e armazena no cache do módulo.
    pub fn store_cover_bytes(&mut self, book_id: EntityId, bytes: Vec<u8>) {
        if !bytes.is_empty() {
            self.cover_cache
                .insert(book_id, image::Handle::from_bytes(bytes));
        }
    }

    /// Retorna `(book_id, cover_url)` do próximo livro sem capa em cache, priorizando a leitura ativa.
    pub fn take_pending_cover_fetch(&mut self) -> Option<(String, String)> {
        if let Some((book_id, cover_url)) = self
            .last_read_book()
            .filter(|book| !self.cover_cache.contains_key(&book.id))
            .and_then(|book| book.open_library_cover_url().map(|url| (book.id, url)))
            && self.attempted_cover_ids.insert(book_id)
        {
            return Some((book_id.to_string(), cover_url));
        }

        for book in &self.books {
            if !self.cover_cache.contains_key(&book.id)
                && let Some(cover_url) = book.open_library_cover_url()
                && self.attempted_cover_ids.insert(book.id)
            {
                return Some((book.id.to_string(), cover_url));
            }
        }

        None
    }

    /// Badge exibida na barra lateral para livros em leitura ativa.
    #[must_use]
    pub(crate) fn nav_badge(&self) -> Option<String> {
        let reading = self
            .books
            .iter()
            .filter(|b| b.status == BookStatus::Reading)
            .count();
        (reading > 0).then(|| reading.to_string())
    }

    /// Entradas pesquisáveis da Estante para a paleta `Ctrl+K`.
    #[must_use]
    pub(crate) fn search_entries(&self) -> Vec<PaletteCommand> {
        self.books
            .iter()
            .map(|book| PaletteCommand {
                id: format!("book:{}", book.id),
                label: book.title.clone(),
                hint: format!("Estante · {} ({})", book.author, book.status.label()),
                shortcut: None,
                icon: Icon::BookOpen,
                action: PaletteAction::Navigate(AppRoute::Bookshelf),
            })
            .collect()
    }

    /// Retira alterações pendentes para gravação incremental no banco local.
    #[must_use]
    pub fn take_dirty(&mut self) -> BookshelfDirtyBatch {
        BookshelfDirtyBatch {
            dirty_shelf_ids: std::mem::take(&mut self.dirty_shelf_ids),
            deleted_shelf_ids: std::mem::take(&mut self.deleted_shelf_ids),
            dirty_book_ids: std::mem::take(&mut self.dirty_book_ids),
            deleted_book_ids: std::mem::take(&mut self.deleted_book_ids),
            pending_logs: std::mem::take(&mut self.pending_logs),
            annual_goal_dirty: std::mem::replace(&mut self.annual_goal_dirty, false),
        }
    }

    fn clear_dirty_flags(&mut self) {
        self.dirty_shelf_ids.clear();
        self.deleted_shelf_ids.clear();
        self.dirty_book_ids.clear();
        self.deleted_book_ids.clear();
        self.pending_logs.clear();
        self.annual_goal_dirty = false;
    }

    /// Quantidade de livros concluídos (total ou dentro da estante) para a barra de meta anual.
    #[must_use]
    pub fn completed_books_count(&self) -> usize {
        self.books
            .iter()
            .filter(|b| b.status == BookStatus::Completed)
            .count()
    }

    /// Lista filtrada de livros de acordo com status, prateleira e busca textual.
    #[must_use]
    pub fn filtered_books(&self) -> Vec<&Book> {
        let query = self.search_query.trim().to_lowercase();
        self.books
            .iter()
            .filter(|book| self.filter.matches(book.status))
            .filter(|book| match &self.active_shelf_id {
                Some(shelf_id) => book.shelf_ids.contains(shelf_id),
                None => true,
            })
            .filter(|book| {
                query.is_empty()
                    || book.title.to_lowercase().contains(&query)
                    || book.author.to_lowercase().contains(&query)
                    || book.genre.to_lowercase().contains(&query)
            })
            .collect()
    }

    /// Livro atualmente selecionado no *Reader Companion*.
    #[must_use]
    pub fn active_book(&self) -> Option<&Book> {
        self.selected_book_id
            .as_ref()
            .and_then(|id| self.books.iter().find(|b| &b.id == id))
            .or_else(|| self.books.first())
    }

    /// Retorna o último livro lido (prioriza o mais recentemente atualizado/selecionado em leitura).
    #[must_use]
    pub fn last_read_book(&self) -> Option<&Book> {
        self.last_read_book_id
            .as_ref()
            .and_then(|id| self.books.iter().find(|b| &b.id == id))
            .or_else(|| self.books.iter().find(|b| b.status == BookStatus::Reading))
            .or_else(|| {
                self.books
                    .iter()
                    .rfind(|b| b.status == BookStatus::Completed)
            })
            .or_else(|| self.books.first())
    }

    /// Aplica uma transição MVU pura no estado da Estante.
    pub fn update(&mut self, message: BookshelfMessage, today: NaiveDate) {
        match message {
            BookshelfMessage::SetFilter(filter) => {
                self.filter = filter;
            }
            BookshelfMessage::SelectShelf(shelf_id) => {
                self.active_shelf_id = shelf_id;
            }
            BookshelfMessage::SearchChanged(q) => {
                self.search_query = q;
            }
            BookshelfMessage::SelectBook(id) | BookshelfMessage::StartReadingFocus(id) => {
                self.select_book(id);
            }
            BookshelfMessage::QuickBookTitleChanged(text) => {
                self.quick_book_title = text;
            }
            BookshelfMessage::QuickCreateBook => self.quick_create_book(),
            BookshelfMessage::NewShelfNameChanged(text) => {
                self.new_shelf_name = text;
            }
            BookshelfMessage::CreateShelf => self.create_shelf(),
            BookshelfMessage::ToggleBookShelf { book_id, shelf_id } => {
                self.toggle_book_shelf(&book_id, &shelf_id);
            }
            BookshelfMessage::SetBookStatus { book_id, status } => {
                self.set_book_status(&book_id, status, today);
            }
            BookshelfMessage::AdvanceProgress { book_id, delta } => {
                self.advance_book_progress(&book_id, delta, today);
            }
            BookshelfMessage::SetRating {
                book_id,
                half_stars,
            } => {
                if let Some(book) = self.books.iter_mut().find(|b| b.id == book_id) {
                    book.set_rating_half_stars(half_stars);
                    self.dirty_book_ids.insert(book_id);
                }
            }
            BookshelfMessage::AuthorChanged(author) => {
                if let Some(id) = self.selected_book_id
                    && let Some(book) = self.books.iter_mut().find(|b| b.id == id)
                {
                    book.author = author;
                    self.dirty_book_ids.insert(id);
                }
            }
            BookshelfMessage::TotalUnitsChanged(raw) => {
                if let Some(id) = self.selected_book_id
                    && let Ok(units) = raw.trim().parse::<u32>()
                    && units > 0
                    && let Some(book) = self.books.iter_mut().find(|b| b.id == id)
                {
                    book.total_units = units;
                    self.dirty_book_ids.insert(id);
                }
            }
            BookshelfMessage::FormatChanged(format) => {
                if let Some(id) = self.selected_book_id
                    && let Some(book) = self.books.iter_mut().find(|b| b.id == id)
                {
                    book.format = format;
                    self.dirty_book_ids.insert(id);
                }
            }
            BookshelfMessage::OpenLibraryKeyChanged(raw) => {
                if let Some(id) = self.selected_book_id
                    && let Some(book) = self.books.iter_mut().find(|b| b.id == id)
                {
                    let trimmed = raw.trim().to_string();
                    book.open_library_key = if trimmed.is_empty() {
                        None
                    } else {
                        Some(trimmed)
                    };
                    self.dirty_book_ids.insert(id);
                }
            }
            BookshelfMessage::NewQuoteTextChanged(text) => {
                self.new_quote_text = text;
            }
            BookshelfMessage::NewQuotePageChanged(page) => {
                self.new_quote_page = page;
            }
            BookshelfMessage::AddQuote => self.add_quote(today),
            BookshelfMessage::PickRandomTbr => self.pick_random_tbr(),
            BookshelfMessage::ShiftAnnualGoal(delta) => {
                let next = (i32::from(self.annual_goal_books) + i32::from(delta)).clamp(1, 200);
                self.annual_goal_books = u16::try_from(next).unwrap_or(12);
                self.annual_goal_dirty = true;
            }
            BookshelfMessage::RemoveBook(id) => self.remove_book(&id),
            BookshelfMessage::RestoreBook(book) => self.restore_book(*book),
        }
    }

    fn select_book(&mut self, id: EntityId) {
        if self
            .books
            .iter()
            .any(|b| b.id == id && b.status == BookStatus::Reading)
        {
            self.last_read_book_id = Some(id);
        }
        self.selected_book_id = Some(id);
    }

    fn quick_create_book(&mut self) {
        let raw = self.quick_book_title.trim().to_string();
        if raw.is_empty() {
            return;
        }
        let (title, author) = if let Some((left, right)) = raw.split_once(" — ") {
            (left.trim().to_string(), right.trim().to_string())
        } else if let Some((left, right)) = raw.split_once(" - ") {
            (left.trim().to_string(), right.trim().to_string())
        } else {
            (raw, String::new())
        };
        if title.is_empty() {
            return;
        }

        let id = EntityId::new_v7();
        let shelf_ids = self.active_shelf_id.iter().copied().collect();
        let book = Book {
            id,
            title,
            author,
            format: BookFormat::Physical,
            status: BookStatus::WantToRead,
            progress_unit: ProgressUnit::Pages,
            total_units: 250,
            current_units: 0,
            rating_half_stars: None,
            genre: "Geral".to_string(),
            open_library_key: None,
            color_index: self.books.len() % 7,
            shelf_ids,
            quotes: Vec::new(),
            started_at: None,
            finished_at: None,
        };
        self.books.insert(0, book);
        self.selected_book_id = Some(id);
        self.quick_book_title.clear();
        self.dirty_book_ids.insert(id);
        self.deleted_book_ids.remove(&id);
    }

    fn create_shelf(&mut self) {
        let name = self.new_shelf_name.trim().to_string();
        if name.is_empty() {
            return;
        }
        let id = EntityId::new_v7();
        let sort_order = i32::try_from(self.shelves.len()).unwrap_or(i32::MAX);
        self.shelves.push(Bookshelf {
            id,
            name,
            description: String::new(),
            sort_order,
        });
        self.active_shelf_id = Some(id);
        self.new_shelf_name.clear();
        self.dirty_shelf_ids.insert(id);
        self.deleted_shelf_ids.remove(&id);
    }

    fn toggle_book_shelf(&mut self, book_id: &EntityId, shelf_id: &EntityId) {
        if let Some(book) = self.books.iter_mut().find(|b| &b.id == book_id) {
            if let Some(pos) = book.shelf_ids.iter().position(|s| s == shelf_id) {
                book.shelf_ids.remove(pos);
            } else {
                book.shelf_ids.push(*shelf_id);
            }
            self.dirty_book_ids.insert(*book_id);
        }
    }

    fn set_book_status(&mut self, book_id: &EntityId, status: BookStatus, today: NaiveDate) {
        if let Some(book) = self.books.iter_mut().find(|b| &b.id == book_id) {
            book.status = status;
            match status {
                BookStatus::Reading => {
                    if book.started_at.is_none() {
                        book.started_at = Some(today);
                    }
                    self.last_read_book_id = Some(*book_id);
                }
                BookStatus::Completed => {
                    if book.total_units > 0 {
                        book.current_units = book.total_units;
                    }
                    if book.finished_at.is_none() {
                        book.finished_at = Some(today);
                    }
                    self.last_read_book_id = Some(*book_id);
                }
                _ => {}
            }
            self.dirty_book_ids.insert(*book_id);
        }
    }

    fn advance_book_progress(&mut self, book_id: &EntityId, delta: u32, today: NaiveDate) {
        if let Some(book) = self.books.iter_mut().find(|b| &b.id == book_id) {
            let log = book.advance_progress(delta, today);
            self.last_read_book_id = Some(*book_id);
            self.pending_logs.push(log);
            self.dirty_book_ids.insert(*book_id);
        }
    }

    fn add_quote(&mut self, today: NaiveDate) {
        let text = self.new_quote_text.trim().to_string();
        if text.is_empty() {
            return;
        }
        let Some(book_id) = self.selected_book_id else {
            return;
        };
        let page_ref = self.new_quote_page.trim().to_string();
        if let Some(book) = self.books.iter_mut().find(|b| b.id == book_id) {
            book.quotes.insert(
                0,
                BookQuote {
                    id: EntityId::new_v7(),
                    book_id,
                    page_ref,
                    quote_text: text,
                    comment: String::new(),
                    created_at: utc_at(today),
                },
            );
            self.dirty_book_ids.insert(book_id);
            self.new_quote_text.clear();
            self.new_quote_page.clear();
        }
    }

    fn pick_random_tbr(&mut self) {
        self.tbr_cursor = self.tbr_cursor.wrapping_add(1);
        if let Some(picked) =
            pick_tbr_book(&self.books, self.active_shelf_id.as_ref(), self.tbr_cursor)
                .or_else(|| pick_tbr_book(&self.books, None, self.tbr_cursor))
        {
            let id = picked.id;
            let title = picked.title.clone();
            self.selected_book_id = Some(id);
            self.last_tbr_pick = Some(title);
        }
    }

    fn remove_book(&mut self, book_id: &EntityId) {
        let before = self.books.len();
        self.books.retain(|b| &b.id != book_id);
        if self.books.len() < before {
            self.dirty_book_ids.remove(book_id);
            self.deleted_book_ids.insert(*book_id);
            if self.selected_book_id.as_ref() == Some(book_id) {
                self.selected_book_id = self.books.first().map(|b| b.id);
            }
            if self.last_read_book_id.as_ref() == Some(book_id) {
                self.last_read_book_id = self
                    .books
                    .iter()
                    .find(|b| b.status == BookStatus::Reading)
                    .map(|b| b.id);
            }
        }
    }

    fn restore_book(&mut self, book: Book) {
        let id = book.id;
        self.deleted_book_ids.remove(&id);
        self.dirty_book_ids.insert(id);
        if !self.books.iter().any(|b| b.id == id) {
            self.books.insert(0, book);
        }
        self.selected_book_id = Some(id);
    }
}

fn sample_shelves() -> Vec<Bookshelf> {
    vec![
        Bookshelf {
            id: EntityId::new_v7(),
            name: "Técnicos".to_string(),
            description: "Engenharia de software e arquitetura".to_string(),
            sort_order: 0,
        },
        Bookshelf {
            id: EntityId::new_v7(),
            name: "Clássicos".to_string(),
            description: "Ficção, ensaios e filosofia".to_string(),
            sort_order: 1,
        },
        Bookshelf {
            id: EntityId::new_v7(),
            name: "Leitura Leve".to_string(),
            description: "Leituras de fim de noite".to_string(),
            sort_order: 2,
        },
    ]
}

struct SampleBookSeed<'a> {
    id: EntityId,
    title: &'a str,
    author: &'a str,
    format: BookFormat,
    status: BookStatus,
    total_units: u32,
    current_units: u32,
    rating: Option<u8>,
    genre: &'a str,
    ol_key: Option<&'a str>,
    color_index: usize,
    shelf_id: EntityId,
    quotes: Vec<BookQuote>,
    started_at: Option<NaiveDate>,
    finished_at: Option<NaiveDate>,
}

impl SampleBookSeed<'_> {
    fn build(self) -> Book {
        Book {
            id: self.id,
            title: self.title.to_string(),
            author: self.author.to_string(),
            format: self.format,
            status: self.status,
            progress_unit: ProgressUnit::Pages,
            total_units: self.total_units,
            current_units: self.current_units,
            rating_half_stars: self.rating,
            genre: self.genre.to_string(),
            open_library_key: self.ol_key.map(str::to_string),
            color_index: self.color_index,
            shelf_ids: vec![self.shelf_id],
            quotes: self.quotes,
            started_at: self.started_at,
            finished_at: self.finished_at,
        }
    }
}

fn sample_books(today: NaiveDate, shelves: &[Bookshelf]) -> (Vec<Book>, EntityId) {
    let first_id = EntityId::new_v7();
    let tech = shelves[0].id;
    let classics = shelves[1].id;
    let light = shelves[2].id;

    let mut books = sample_reading_books(today, first_id, &tech, &light);
    books.extend(sample_archive_and_tbr_books(
        today, &tech, &classics, &light,
    ));
    (books, first_id)
}

fn sample_reading_books(
    today: NaiveDate,
    first_id: EntityId,
    tech: &EntityId,
    light: &EntityId,
) -> Vec<Book> {
    let first_quote = BookQuote {
        id: EntityId::new_v7(),
        book_id: first_id,
        page_ref: "p. 114".to_string(),
        quote_text: "A complexidade não surge da escala sozinha, mas de acoplamentos acidentais entre modelos de dados.".to_string(),
        comment: "Conectar com módulos do eStudy.".to_string(),
        created_at: utc_at(today - Duration::days(3)),
    };
    vec![
        SampleBookSeed {
            id: first_id,
            title: "Designing Data-Intensive Applications",
            author: "Martin Kleppmann",
            format: BookFormat::Physical,
            status: BookStatus::Reading,
            total_units: 616,
            current_units: 248,
            rating: Some(10),
            genre: "Sistemas Distribuídos",
            ol_key: Some("9781449373320"),
            color_index: 2,
            shelf_id: *tech,
            quotes: vec![first_quote],
            started_at: Some(today - Duration::days(18)),
            finished_at: None,
        }
        .build(),
        SampleBookSeed {
            id: EntityId::new_v7(),
            title: "A Arte de Fazer Acontecer",
            author: "David Allen",
            format: BookFormat::Ebook,
            status: BookStatus::Reading,
            total_units: 352,
            current_units: 140,
            rating: Some(8),
            genre: "Produtividade",
            ol_key: None,
            color_index: 0,
            shelf_id: *light,
            quotes: Vec::new(),
            started_at: Some(today - Duration::days(10)),
            finished_at: None,
        }
        .build(),
    ]
}

fn sample_archive_and_tbr_books(
    today: NaiveDate,
    tech: &EntityId,
    classics: &EntityId,
    light: &EntityId,
) -> Vec<Book> {
    let med_id = EntityId::new_v7();
    let med_quote = BookQuote {
        id: EntityId::new_v7(),
        book_id: med_id,
        page_ref: "Livro IV".to_string(),
        quote_text: "Retira-te para dentro de ti mesmo; em nenhum lugar a alma encontra refúgio mais tranquilo.".to_string(),
        comment: String::new(),
        created_at: utc_at(today - Duration::days(24)),
    };
    [
        SampleBookSeed {
            id: med_id,
            title: "Meditações",
            author: "Marco Aurélio",
            format: BookFormat::Physical,
            status: BookStatus::Completed,
            total_units: 208,
            current_units: 208,
            rating: Some(9),
            genre: "Filosofia",
            ol_key: Some("OL27448W"),
            color_index: 3,
            shelf_id: *classics,
            quotes: vec![med_quote],
            started_at: Some(today - Duration::days(45)),
            finished_at: Some(today - Duration::days(20)),
        },
        SampleBookSeed {
            id: EntityId::new_v7(),
            title: "Hábitos Atômicos",
            author: "James Clear",
            format: BookFormat::Physical,
            status: BookStatus::Completed,
            total_units: 320,
            current_units: 320,
            rating: Some(9),
            genre: "Hábitos",
            ol_key: None,
            color_index: 5,
            shelf_id: *light,
            quotes: Vec::new(),
            started_at: Some(today - Duration::days(80)),
            finished_at: Some(today - Duration::days(52)),
        },
        SampleBookSeed {
            id: EntityId::new_v7(),
            title: "O Nome do Vento",
            author: "Patrick Rothfuss",
            format: BookFormat::Physical,
            status: BookStatus::WantToRead,
            total_units: 656,
            current_units: 0,
            rating: None,
            genre: "Fantasia",
            ol_key: Some("9788599296493"),
            color_index: 4,
            shelf_id: *classics,
            quotes: Vec::new(),
            started_at: None,
            finished_at: None,
        },
        SampleBookSeed {
            id: EntityId::new_v7(),
            title: "Rust for Rustaceans",
            author: "Jon Gjengset",
            format: BookFormat::Ebook,
            status: BookStatus::WantToRead,
            total_units: 280,
            current_units: 0,
            rating: None,
            genre: "Linguagens",
            ol_key: Some("9781718501850"),
            color_index: 1,
            shelf_id: *tech,
            quotes: Vec::new(),
            started_at: None,
            finished_at: None,
        },
    ]
    .into_iter()
    .map(SampleBookSeed::build)
    .collect()
}
