//! Estado e transições do módulo Estante de Leituras (`Estudy`).

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use estudy_domain::{
    Book, BookFormat, BookQuote, BookStatus, Bookshelf, CoverQuery, EntityId, ProgressUnit,
    ReadingEntry, ReadingLog, join_reading_comment, parse_reading_entry, pick_tbr_book,
    split_reading_comment,
};
use std::collections::BTreeSet;

use estudy_ui_kit::Icon;
use iced::widget::image;

use super::covers::{CoverBatch, CoverDesk, CoverJob, CoverOption, Search, choose};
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
            Self::WantToRead => "Na fila",
            Self::Completed => "Lidos",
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

/// Ordem dos livros na biblioteca.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BookOrder {
    /// Os terminados há menos tempo primeiro.
    #[default]
    Recent,
    /// Pelo título.
    Title,
    /// Pelo autor.
    Author,
    /// Os mais bem avaliados primeiro.
    Rating,
}

impl BookOrder {
    /// Opções na ordem do menu.
    pub const ALL: [Self; 4] = [Self::Recent, Self::Title, Self::Author, Self::Rating];
}

impl std::fmt::Display for BookOrder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Recent => "Mais recentes",
            Self::Title => "Por título",
            Self::Author => "Por autor",
            Self::Rating => "Melhor nota",
        })
    }
}

/// Jeito de mostrar a biblioteca.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibraryView {
    /// Capas sobre tábuas.
    #[default]
    Covers,
    /// Uma linha por livro.
    List,
}

/// Visões da Leitura.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReadingTab {
    /// Livro aberto, estante, calendário e diário.
    #[default]
    Shelf,
    /// Histórico completo de leituras.
    Diary,
    /// Todos os trechos guardados.
    Quotes,
    /// Páginas por semana e meta anual.
    Pace,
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
    /// Troca a ordem da biblioteca.
    SetOrder(BookOrder),
    /// Capas ou lista.
    SetLibraryView(LibraryView),
    /// Começa ou retoma um livro e o traz para o topo.
    StartBook(EntityId),
    /// Recomeça um livro já lido.
    Reread(EntityId),
    /// Frase sobre a leitura de hoje, em digitação.
    DayNoteChanged(String),
    /// Guarda a frase no registro de hoje.
    SaveDayNote,
    /// Mostra só os trechos de um livro (`None` = todos).
    FilterQuotes(Option<EntityId>),
    /// Outro trecho para reler.
    NextQuote,
    /// Chegou uma rodada de capas.
    CoversLoaded(CoverBatch),
    /// Abre a troca de capa do livro aberto e já procura por ele.
    OpenCoverPicker,
    /// Fecha a troca de capa.
    CloseCoverPicker,
    /// Nome, ISBN ou código digitado na troca de capa.
    CoverQueryChanged(String),
    /// Procura o que está digitado.
    SearchCover,
    /// Chegaram as capas da busca; `None` quando a rede falhou.
    CoverOptionsLoaded {
        /// Busca a que a resposta pertence.
        query: CoverQuery,
        /// Capas encontradas.
        found: Option<Vec<CoverOption>>,
    },
    /// Usa a capa desta posição; `None` fica com a desenhada.
    ChooseCover(Option<usize>),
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
    /// Troca a visão.
    SetTab(ReadingTab),
    /// Vai a uma página da biblioteca ou do diário, contando de zero.
    TurnPage(usize),
    /// Página digitada em `parei na`.
    PageDraftChanged(String),
    /// Grava a página em que a leitura parou.
    SavePage,
    /// Marca ou desmarca a reação da leitura de hoje.
    SetMood(&'static str),
    /// Avança ou recua o mês do calendário.
    ShiftMonth(i32),
    /// Abre ou fecha a ficha do livro.
    ToggleDetails,
    /// Abre ou fecha o campo de novo trecho.
    ToggleQuoteForm,
    /// Cria uma nota a partir de um trecho.
    QuoteToNote {
        /// Livro do trecho.
        book_id: EntityId,
        /// Trecho.
        quote_id: EntityId,
    },
    /// Cria um cartão de revisão a partir de um trecho.
    QuoteToCard {
        /// Livro do trecho.
        book_id: EntityId,
        /// Trecho.
        quote_id: EntityId,
    },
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
    /// Visão ativa.
    pub tab: ReadingTab,
    /// Histórico de leituras, do mais antigo ao mais novo.
    pub logs: Vec<ReadingLog>,
    /// Texto de `parei na`; vazio mostra a página atual.
    pub page_draft: String,
    /// Reação escolhida para hoje.
    pub mood: Option<&'static str>,
    /// Meses de distância entre o calendário e o mês atual.
    pub month_shift: i32,
    /// Ficha do livro aberta.
    pub details_open: bool,
    /// Campo de novo trecho aberto.
    pub quote_form_open: bool,
    /// Ordem da biblioteca.
    pub order: BookOrder,
    /// Capas ou lista.
    pub library_view: LibraryView,
    /// Frase do dia em digitação.
    pub day_note: String,
    /// Livro sorteado como próximo.
    pub next_pick: Option<EntityId>,
    /// Livro que filtra os trechos.
    pub quotes_book: Option<EntityId>,
    /// Página da lista à vista; a tela a limita ao que existe.
    pub page: usize,
    pub(super) quote_turn: usize,
    tbr_cursor: usize,
    pub(super) covers: CoverDesk,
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
        let logs = sample_logs(today, &books);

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
            tab: ReadingTab::Shelf,
            logs,
            page_draft: String::new(),
            mood: None,
            month_shift: 0,
            details_open: false,
            quote_form_open: false,
            order: BookOrder::default(),
            library_view: LibraryView::default(),
            day_note: String::new(),
            next_pick: None,
            quotes_book: None,
            quote_turn: 0,
            page: 0,
            tbr_cursor: 0,
            covers: CoverDesk::default(),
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
        self.covers.forget_all();
        self.clear_dirty_flags();
    }

    /// Capa real do livro, quando já está no disco.
    #[must_use]
    pub fn cover_handle(&self, book_id: EntityId) -> Option<&image::Handle> {
        self.covers.handle(book_id)
    }

    /// Livros à espera de capa, o que está sendo lido primeiro; vazio durante uma busca.
    pub fn take_cover_jobs(&mut self) -> Vec<CoverJob> {
        self.covers.take_jobs(&self.books)
    }

    /// Busca de capa pedida na troca manual.
    pub const fn take_cover_search(&mut self) -> Option<CoverQuery> {
        self.covers.take_search()
    }

    /// A rede falhou nesta sessão?
    #[must_use]
    pub const fn covers_offline(&self) -> bool {
        self.covers.offline
    }

    /// Volta a procurar capas para os livros que ficaram sem.
    pub fn search_covers_again(&mut self) {
        self.covers.go_online();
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
        let mut books: Vec<&Book> = self
            .books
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
            .collect();
        match self.order {
            BookOrder::Recent => books.sort_by_key(|b| std::cmp::Reverse(b.finished_at)),
            BookOrder::Title => books.sort_by_key(|b| b.title.to_lowercase()),
            BookOrder::Author => books.sort_by_key(|b| b.author.to_lowercase()),
            BookOrder::Rating => {
                books.sort_by_key(|b| std::cmp::Reverse(b.rating_half_stars));
            }
        }
        books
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
            BookshelfMessage::SelectBook(id) | BookshelfMessage::StartReadingFocus(id) => {
                self.select_book(id);
            }
            BookshelfMessage::QuickBookTitleChanged(text) => {
                self.quick_book_title = text;
            }
            BookshelfMessage::QuickCreateBook => self.submit_entry(today),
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
            BookshelfMessage::NewQuoteTextChanged(text) => {
                self.new_quote_text = text;
            }
            BookshelfMessage::NewQuotePageChanged(page) => {
                self.new_quote_page = page;
            }
            BookshelfMessage::AddQuote => self.add_quote(today),
            BookshelfMessage::PickRandomTbr => self.pick_random_tbr(),
            BookshelfMessage::ShiftAnnualGoal(delta) => self.shift_goal(delta),
            BookshelfMessage::RemoveBook(id) => self.remove_book(&id),
            BookshelfMessage::RestoreBook(book) => self.restore_book(*book),
            message @ (BookshelfMessage::SetTab(_)
            | BookshelfMessage::SetFilter(_)
            | BookshelfMessage::SelectShelf(_)
            | BookshelfMessage::SearchChanged(_)
            | BookshelfMessage::TurnPage(_)
            | BookshelfMessage::PageDraftChanged(_)
            | BookshelfMessage::SavePage
            | BookshelfMessage::SetMood(_)
            | BookshelfMessage::ShiftMonth(_)
            | BookshelfMessage::ToggleDetails
            | BookshelfMessage::ToggleQuoteForm
            | BookshelfMessage::SetOrder(_)
            | BookshelfMessage::SetLibraryView(_)
            | BookshelfMessage::StartBook(_)
            | BookshelfMessage::Reread(_)
            | BookshelfMessage::DayNoteChanged(_)
            | BookshelfMessage::SaveDayNote
            | BookshelfMessage::FilterQuotes(_)
            | BookshelfMessage::NextQuote) => self.update_view(message, today),
            message @ (BookshelfMessage::CoversLoaded(_)
            | BookshelfMessage::OpenCoverPicker
            | BookshelfMessage::CloseCoverPicker
            | BookshelfMessage::CoverQueryChanged(_)
            | BookshelfMessage::SearchCover
            | BookshelfMessage::CoverOptionsLoaded { .. }
            | BookshelfMessage::ChooseCover(_)) => self.update_covers(message),
            // A nota e o cartão nascem nos módulos donos, pela composição do app.
            BookshelfMessage::QuoteToNote { .. } | BookshelfMessage::QuoteToCard { .. } => {}
        }
    }

    fn shift_goal(&mut self, delta: i16) {
        let next = (i32::from(self.annual_goal_books) + i32::from(delta)).clamp(1, 200);
        self.annual_goal_books = u16::try_from(next).unwrap_or(12);
        self.annual_goal_dirty = true;
    }

    /// Transições da tela nova: abas, página, reação, calendário e painéis.
    fn update_view(&mut self, message: BookshelfMessage, today: NaiveDate) {
        if matches!(
            message,
            BookshelfMessage::SetFilter(_)
                | BookshelfMessage::SelectShelf(_)
                | BookshelfMessage::SearchChanged(_)
                | BookshelfMessage::SetOrder(_)
                | BookshelfMessage::SetLibraryView(_)
                | BookshelfMessage::SetTab(_)
        ) {
            self.page = 0;
        }
        match message {
            BookshelfMessage::SetFilter(filter) => self.filter = filter,
            BookshelfMessage::SelectShelf(shelf_id) => self.active_shelf_id = shelf_id,
            BookshelfMessage::SearchChanged(text) => self.search_query = text,
            BookshelfMessage::SetTab(tab) => self.tab = tab,
            BookshelfMessage::TurnPage(page) => self.page = page,
            BookshelfMessage::PageDraftChanged(text) => {
                if text.len() <= 6 && text.chars().all(|c| c.is_ascii_digit()) {
                    self.page_draft = text;
                }
            }
            BookshelfMessage::SavePage => self.save_page(today),
            BookshelfMessage::SetMood(mood) => self.set_mood(mood, today),
            BookshelfMessage::ShiftMonth(delta) => {
                self.month_shift = (self.month_shift + delta).clamp(-120, 0);
            }
            BookshelfMessage::ToggleDetails => self.details_open = !self.details_open,
            BookshelfMessage::ToggleQuoteForm => self.quote_form_open = !self.quote_form_open,
            BookshelfMessage::SetOrder(order) => self.order = order,
            BookshelfMessage::SetLibraryView(view) => self.library_view = view,
            BookshelfMessage::StartBook(id) => {
                self.set_book_status(&id, BookStatus::Reading, today);
                self.select_book(id);
            }
            BookshelfMessage::Reread(id) => self.reread(id, today),
            BookshelfMessage::DayNoteChanged(text) => self.day_note = text,
            BookshelfMessage::SaveDayNote => self.save_day_note(today),
            BookshelfMessage::FilterQuotes(book) => self.quotes_book = book,
            BookshelfMessage::NextQuote => self.quote_turn = self.quote_turn.wrapping_add(1),
            _ => {}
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
        if self.selected_book_id != Some(id) {
            self.page_draft.clear();
            self.quote_form_open = false;
            self.covers.picker = None;
        }
        self.selected_book_id = Some(id);
    }

    /// Campo rápido: `p. 260` registra a página; qualquer outro texto cria um livro.
    fn submit_entry(&mut self, today: NaiveDate) {
        match parse_reading_entry(&self.quick_book_title) {
            Some(ReadingEntry::Position { page, hint }) => {
                let hint = hint.to_lowercase();
                let target = if hint.is_empty() {
                    self.active_book().map(|b| b.id)
                } else {
                    let found = self.books.iter();
                    found
                        .filter(|b| b.title.to_lowercase().contains(&hint))
                        .min_by_key(|b| b.status != BookStatus::Reading)
                        .map(|b| b.id)
                };
                // Sem livro que combine, o texto fica no campo para ser corrigido.
                if let Some(id) = target {
                    self.select_book(id);
                    self.stop_at(id, page, today);
                    self.quick_book_title.clear();
                }
            }
            Some(ReadingEntry::NewBook { title, author }) => self.create_book(title, author),
            None => {}
        }
    }

    fn save_page(&mut self, today: NaiveDate) {
        if let Some(id) = self.active_book().map(|b| b.id)
            && let Ok(page) = self.page_draft.parse()
        {
            self.stop_at(id, page, today);
            self.page_draft.clear();
        }
    }

    fn stop_at(&mut self, id: EntityId, page: u32, today: NaiveDate) {
        let Some(book) = self.books.iter_mut().find(|b| b.id == id) else {
            return;
        };
        let log = book.stop_at(page, today);
        self.dirty_book_ids.insert(id);
        self.last_read_book_id = Some(id);
        if let Some(log) = log {
            self.record(log);
        }
    }

    fn record(&mut self, mut log: ReadingLog) {
        let line = std::mem::take(&mut self.day_note);
        log.comment = join_reading_comment(self.mood, &line);
        self.logs.push(log.clone());
        self.pending_logs.push(log);
    }

    /// Reação de hoje: a do último registro do dia ou a escolhida antes de registrar.
    #[must_use]
    pub fn mood_of(&self, today: NaiveDate) -> Option<&'static str> {
        self.log_of(today)
            .map_or(self.mood, |log| split_reading_comment(&log.comment).0)
    }

    fn log_of(&self, today: NaiveDate) -> Option<&ReadingLog> {
        let last = self.logs.last();
        last.filter(|log| log.logged_at.date_naive() == today)
    }

    fn set_mood(&mut self, mood: &'static str, today: NaiveDate) {
        self.mood = (self.mood_of(today) != Some(mood)).then_some(mood);
        let mood = self.mood;
        self.comment_today(today, |comment| {
            join_reading_comment(mood, split_reading_comment(comment).1)
        });
    }

    fn save_day_note(&mut self, today: NaiveDate) {
        let line = self.day_note.trim().to_string();
        if line.is_empty() || self.log_of(today).is_none() {
            // Sem registro hoje, a frase espera a próxima página salva.
            return;
        }
        self.comment_today(today, |comment| {
            join_reading_comment(split_reading_comment(comment).0, &line)
        });
        self.day_note.clear();
    }

    fn comment_today(&mut self, today: NaiveDate, change: impl FnOnce(&str) -> String) {
        let Some(last) = self.logs.last_mut() else {
            return;
        };
        if last.logged_at.date_naive() == today {
            last.comment = change(&last.comment);
            let log = last.clone();
            self.pending_logs.retain(|pending| pending.id != log.id);
            self.pending_logs.push(log);
        }
    }

    fn reread(&mut self, id: EntityId, today: NaiveDate) {
        if let Some(book) = self.books.iter_mut().find(|b| b.id == id) {
            book.status = BookStatus::Reading;
            book.current_units = 0;
            book.started_at = Some(today);
            book.finished_at = None;
            self.dirty_book_ids.insert(id);
            self.last_read_book_id = Some(id);
        }
    }

    fn update_covers(&mut self, message: BookshelfMessage) {
        match message {
            BookshelfMessage::CoversLoaded(batch) => {
                let linked = self.covers.receive(batch, &mut self.books);
                self.dirty_book_ids.extend(linked);
            }
            BookshelfMessage::OpenCoverPicker => {
                if let Some(book) = self.active_book().cloned() {
                    self.covers.open_picker(&book);
                }
            }
            BookshelfMessage::CloseCoverPicker => self.covers.picker = None,
            BookshelfMessage::CoverQueryChanged(text) => {
                if let Some(picker) = &mut self.covers.picker {
                    picker.query = text;
                }
            }
            BookshelfMessage::SearchCover => self.covers.search(),
            BookshelfMessage::CoverOptionsLoaded { query, found } => {
                self.covers.show_options(&query, found);
            }
            BookshelfMessage::ChooseCover(index) => self.choose_cover(index),
            _ => {}
        }
    }

    fn choose_cover(&mut self, index: Option<usize>) {
        let Some(picker) = self.covers.picker.take() else {
            return;
        };
        let options = match &picker.search {
            Search::Done(options) => options.as_slice(),
            _ => &[],
        };
        let option = index.and_then(|index| options.get(index));
        if let Some(book) = self.books.iter_mut().find(|b| b.id == picker.book_id) {
            choose(book, option.map(|(candidate, _)| candidate));
            self.dirty_book_ids.insert(book.id);
            self.covers.retry(picker.book_id);
        }
    }

    fn create_book(&mut self, title: String, author: String) {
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
            total_units: 0,
            current_units: 0,
            rating_half_stars: None,
            genre: "Geral".to_string(),
            open_library_key: None,
            color_index: self.books.len() % 9,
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
            self.dirty_book_ids.insert(*book_id);
            self.record(log);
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
            self.next_pick = Some(id);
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

/// Duas semanas de leitura de exemplo para o calendário, o diário e o ritmo.
fn sample_logs(today: NaiveDate, books: &[Book]) -> Vec<ReadingLog> {
    let reading: Vec<&Book> = books
        .iter()
        .filter(|b| b.status == BookStatus::Reading)
        .collect();
    let plan: [(i64, usize, i32, &str); 13] = [
        (13, 0, 14, ""),
        (12, 0, 9, ""),
        (11, 0, 18, "fluiu"),
        (9, 1, 22, ""),
        (8, 1, 16, ""),
        (7, 0, 16, "travou · Reler a parte de índices."),
        (6, 1, 12, ""),
        (5, 1, 30, "fluiu · Regra dos dois minutos: testar amanhã."),
        (4, 0, 12, ""),
        (3, 0, 10, ""),
        (2, 1, 22, "fluiu"),
        (
            1,
            0,
            18,
            "marcou · Replicação sem líder finalmente fez sentido.",
        ),
        (0, 0, 12, ""),
    ];
    let mut logs = Vec::new();
    // Do mais novo ao mais antigo, para a página de cada dia fechar com a atual.
    let mut at: Vec<u32> = reading.iter().map(|b| b.current_units).collect();
    for (ago, index, pages, mood) in plan.into_iter().rev() {
        let Some(book) = reading.get(index) else {
            continue;
        };
        logs.push(ReadingLog {
            id: EntityId::new_v7(),
            book_id: book.id,
            delta_units: pages,
            current_units: at[index],
            comment: mood.to_string(),
            logged_at: utc_at(today - Duration::days(ago)),
        });
        at[index] = at[index].saturating_sub(pages.unsigned_abs());
    }
    logs.extend(books.iter().flat_map(sample_history));
    logs.sort_by_key(|log| log.logged_at);
    logs
}

/// Registros de um livro já lido, espalhados entre o começo e o fim dele.
fn sample_history(book: &Book) -> Vec<ReadingLog> {
    let (Some(start), Some(end)) = (book.started_at, book.finished_at) else {
        return Vec::new();
    };
    let days: Vec<NaiveDate> = start
        .iter_days()
        .take_while(|day| *day <= end)
        .filter(|day| day.ordinal() % 4 != 1 && day.ordinal() % 11 != 3)
        .collect();
    let count = u32::try_from(days.len()).unwrap_or(1).max(1);
    let mut page = 0;
    let mut logs = Vec::new();
    for (i, day) in (1..).zip(days) {
        // Dias desiguais, mas que terminam na última página.
        let next = (book.total_units * i / count + (i * 7) % 9).min(book.total_units);
        let next = if i == count { book.total_units } else { next };
        logs.push(ReadingLog {
            id: EntityId::new_v7(),
            book_id: book.id,
            delta_units: i32::try_from(next.saturating_sub(page)).unwrap_or(0),
            current_units: next,
            comment: String::new(),
            logged_at: utc_at(day),
        });
        page = next.max(page);
    }
    logs
}

/// Trechos dos livros de exemplo: título, frase e página.
const SAMPLE_QUOTES: [(&str, &str, &str); 6] = [
    (
        "Vidas Secas",
        "Fabiano, você é um homem, exclamou em voz alta.",
        "p. 18",
    ),
    (
        "1984",
        "Quem controla o passado controla o futuro.",
        "p. 44",
    ),
    (
        "Hábitos Atômicos",
        "Você não sobe ao nível das suas metas, cai ao nível dos seus sistemas.",
        "p. 27",
    ),
    (
        "Frankenstein",
        "Nada é tão doloroso para a mente humana quanto uma mudança grande e repentina.",
        "cap. 23",
    ),
    (
        "Refatoração",
        "Quando o código não ajudar, primeiro refatore, depois acrescente.",
        "p. 5",
    ),
    (
        "A Arte de Fazer Acontecer",
        "Sua mente serve para ter ideias, não para guardá-las.",
        "p. 31",
    ),
];

fn add_sample_quotes(books: &mut [Book], today: NaiveDate) {
    for (title, text, page) in SAMPLE_QUOTES {
        if let Some(book) = books.iter_mut().find(|b| b.title == title) {
            book.quotes.push(BookQuote {
                id: EntityId::new_v7(),
                book_id: book.id,
                page_ref: page.to_string(),
                quote_text: text.to_string(),
                comment: String::new(),
                created_at: utc_at(today),
            });
        }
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
    add_sample_quotes(&mut books, today);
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
            color_index: 0,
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
            color_index: 4,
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
            color_index: 7,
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
            color_index: 4,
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
            color_index: 8,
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
            color_index: 6,
            shelf_id: *tech,
            quotes: Vec::new(),
            started_at: None,
            finished_at: None,
        },
    ]
    .into_iter()
    .map(SampleBookSeed::build)
    .chain(sample_shelf_fillers(today, [*tech, *classics, *light]))
    .collect()
}

/// Mais lombadas de exemplo, para a estante parecer usada: título, autor, páginas, lido.
fn sample_shelf_fillers(today: NaiveDate, shelves: [EntityId; 3]) -> impl Iterator<Item = Book> {
    let [tech, classics, light] = shelves;
    let seeds: [(&str, &str, u32, bool, EntityId); 12] = [
        ("Duna", "Frank Herbert", 680, false, classics),
        ("Dom Casmurro", "Machado de Assis", 256, false, classics),
        ("O Hobbit", "J. R. R. Tolkien", 336, false, light),
        ("Fundação", "Isaac Asimov", 240, false, classics),
        ("Refatoração", "Martin Fowler", 456, true, tech),
        ("Sapiens", "Yuval Harari", 472, true, light),
        ("O Alquimista", "Paulo Coelho", 208, true, light),
        ("Vidas Secas", "Graciliano Ramos", 176, true, classics),
        ("1984", "George Orwell", 416, true, classics),
        ("Torto Arado", "Itamar Vieira", 264, true, classics),
        ("Código Limpo", "Robert C. Martin", 464, true, tech),
        ("Frankenstein", "Mary Shelley", 280, true, classics),
    ];
    let colors = [2, 1, 3, 5, 0, 2, 6, 4, 5, 3, 8, 7];
    seeds.into_iter().enumerate().map(move |(i, seed)| {
        let (title, author, total, read, shelf_id) = seed;
        let days = i64::try_from(i).unwrap_or(0) * 9;
        SampleBookSeed {
            id: EntityId::new_v7(),
            title,
            author,
            format: BookFormat::Physical,
            status: if read {
                BookStatus::Completed
            } else {
                BookStatus::WantToRead
            },
            total_units: total,
            current_units: if read { total } else { 0 },
            rating: read.then_some(8),
            genre: "Geral",
            ol_key: None,
            color_index: colors[i],
            shelf_id,
            quotes: Vec::new(),
            started_at: read.then(|| today - Duration::days(days + 120)),
            finished_at: read.then(|| today - Duration::days(days + 90)),
        }
        .build()
    })
}
