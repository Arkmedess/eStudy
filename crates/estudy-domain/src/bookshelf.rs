//! Regras puras da Estante de Leituras: progresso, prateleiras, avaliações, citações e sorteio `TBR`.

use chrono::{DateTime, NaiveDate, Utc};

use crate::ids::EntityId;

/// Formato físico ou digital da obra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BookFormat {
    /// Livro impresso físico.
    Physical,
    /// Livro digital (`EPUB`/`Kindle`).
    Ebook,
    /// Audiolivro.
    Audiobook,
    /// Artigo ou documento `PDF`.
    ArticlePdf,
    /// Mangá, HQ ou webnovel.
    MangaWebnovel,
}

impl BookFormat {
    /// Todos os formatos suportados.
    pub const ALL: [Self; 5] = [
        Self::Physical,
        Self::Ebook,
        Self::Audiobook,
        Self::ArticlePdf,
        Self::MangaWebnovel,
    ];

    /// Representação estável no `SQLite`.
    #[must_use]
    pub const fn as_db_str(self) -> &'static str {
        match self {
            Self::Physical => "physical",
            Self::Ebook => "ebook",
            Self::Audiobook => "audiobook",
            Self::ArticlePdf => "article_pdf",
            Self::MangaWebnovel => "manga_webnovel",
        }
    }

    /// Converte texto do `SQLite` para [`BookFormat`].
    #[must_use]
    pub fn from_db_str(raw: &str) -> Self {
        match raw {
            "ebook" => Self::Ebook,
            "audiobook" => Self::Audiobook,
            "article_pdf" => Self::ArticlePdf,
            "manga_webnovel" => Self::MangaWebnovel,
            _ => Self::Physical,
        }
    }

    /// Rótulo legível em português.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Physical => "Físico",
            Self::Ebook => "E-book",
            Self::Audiobook => "Áudio",
            Self::ArticlePdf => "PDF/Artigo",
            Self::MangaWebnovel => "Mangá",
        }
    }
}

/// Estado atual da leitura na Estante.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BookStatus {
    /// Na fila para ler (`TBR`).
    WantToRead,
    /// Leitura em andamento.
    Reading,
    /// Leitura pausada temporariamente.
    Paused,
    /// Obra concluída.
    Completed,
    /// Leitura abandonada.
    Abandoned,
}

impl BookStatus {
    /// Ordem padrão de exibição em filtros e seletores.
    pub const ALL: [Self; 5] = [
        Self::Reading,
        Self::WantToRead,
        Self::Completed,
        Self::Paused,
        Self::Abandoned,
    ];

    /// Representação estável no `SQLite`.
    #[must_use]
    pub const fn as_db_str(self) -> &'static str {
        match self {
            Self::WantToRead => "want_to_read",
            Self::Reading => "reading",
            Self::Paused => "paused",
            Self::Completed => "completed",
            Self::Abandoned => "abandoned",
        }
    }

    /// Converte texto do `SQLite` para [`BookStatus`].
    #[must_use]
    pub fn from_db_str(raw: &str) -> Self {
        match raw {
            "reading" => Self::Reading,
            "paused" => Self::Paused,
            "completed" => Self::Completed,
            "abandoned" => Self::Abandoned,
            _ => Self::WantToRead,
        }
    }

    /// Rótulo legível em português.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::WantToRead => "Quero ler",
            Self::Reading => "Lendo",
            Self::Paused => "Pausado",
            Self::Completed => "Lido",
            Self::Abandoned => "Abandonado",
        }
    }
}

/// Unidade de medição do progresso de leitura.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProgressUnit {
    /// Páginas.
    Pages,
    /// Porcentagem (`0..=100`).
    Percent,
    /// Minutos de áudio/leitura.
    Minutes,
    /// Capítulos.
    Chapters,
}

impl ProgressUnit {
    /// Todas as unidades disponíveis.
    pub const ALL: [Self; 4] = [Self::Pages, Self::Percent, Self::Minutes, Self::Chapters];

    /// Representação estável no `SQLite`.
    #[must_use]
    pub const fn as_db_str(self) -> &'static str {
        match self {
            Self::Pages => "pages",
            Self::Percent => "percent",
            Self::Minutes => "minutes",
            Self::Chapters => "chapters",
        }
    }

    /// Converte texto do `SQLite` para [`ProgressUnit`].
    #[must_use]
    pub fn from_db_str(raw: &str) -> Self {
        match raw {
            "percent" => Self::Percent,
            "minutes" => Self::Minutes,
            "chapters" => Self::Chapters,
            _ => Self::Pages,
        }
    }

    /// Abreviação curta para exibição junto aos números de progresso.
    #[must_use]
    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Pages => "pág.",
            Self::Percent => "%",
            Self::Minutes => "min",
            Self::Chapters => "cap.",
        }
    }
}

/// Prateleira personalizada criada pelo leitor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bookshelf {
    /// Identificador cronológico (`UUIDv7`).
    pub id: EntityId,
    /// Nome da prateleira.
    pub name: String,
    /// Descrição curta opcional.
    pub description: String,
    /// Ordem de exibição.
    pub sort_order: i32,
}

/// Citação ou trecho marcado pelo leitor em uma obra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookQuote {
    /// Identificador cronológico (`UUIDv7`).
    pub id: EntityId,
    /// Livro correspondente.
    pub book_id: EntityId,
    /// Referência de página ou capítulo.
    pub page_ref: String,
    /// Texto da citação.
    pub quote_text: String,
    /// Comentário pessoal opcional.
    pub comment: String,
    /// Data/hora do registro.
    pub created_at: DateTime<Utc>,
}

/// Registro histórico de avanço em uma leitura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingLog {
    /// Identificador cronológico (`UUIDv7`).
    pub id: EntityId,
    /// Obra associada.
    pub book_id: EntityId,
    /// Quantidade adicionada nessa leitura.
    pub delta_units: i32,
    /// Valor acumulado após o avanço.
    pub current_units: u32,
    /// Comentário opcional de acompanhamento.
    pub comment: String,
    /// Data/hora do registro.
    pub logged_at: DateTime<Utc>,
}

/// Obra cadastrada na Estante de Leituras.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    /// Identificador cronológico (`UUIDv7`).
    pub id: EntityId,
    /// Título do livro ou documento.
    pub title: String,
    /// Autoria principal.
    pub author: String,
    /// Formato da edição.
    pub format: BookFormat,
    /// Estado de leitura atual.
    pub status: BookStatus,
    /// Unidade usada no progresso.
    pub progress_unit: ProgressUnit,
    /// Total esperado (`0` se ainda indefinido).
    pub total_units: u32,
    /// Quantidade já lida.
    pub current_units: u32,
    /// Nota em meios-pontos (`1..=10`, equivalente a `0.5..=5.0` estrelas).
    pub rating_half_stars: Option<u8>,
    /// Gênero ou área temática.
    pub genre: String,
    /// Chave `OL...M` ou `ISBN` para consulta opcional na `Open Library`.
    pub open_library_key: Option<String>,
    /// Índice estável da cor de capa na paleta (`0..7`).
    pub color_index: usize,
    /// Prateleiras em que o livro está incluído.
    pub shelf_ids: Vec<EntityId>,
    /// Citações salvas para este livro.
    pub quotes: Vec<BookQuote>,
    /// Data de início da leitura.
    pub started_at: Option<NaiveDate>,
    /// Data de conclusão da leitura.
    pub finished_at: Option<NaiveDate>,
}

impl Book {
    /// Percentual de avanço (`0..=100`).
    #[must_use]
    pub fn progress_pct(&self) -> u8 {
        if self.total_units == 0 {
            return if self.status == BookStatus::Completed {
                100
            } else {
                0
            };
        }
        let done = self.current_units.min(self.total_units);
        let pct = (u64::from(done) * 100) / u64::from(self.total_units);
        u8::try_from(pct.min(100)).unwrap_or(100)
    }

    /// Soma `delta` ao progresso, ajusta estado (`Reading` / `Completed`) e gera o [`ReadingLog`].
    pub fn advance_progress(&mut self, delta: u32, today: NaiveDate) -> ReadingLog {
        let before = self.current_units;
        let next = before.saturating_add(delta);
        self.current_units = if self.total_units > 0 {
            next.min(self.total_units)
        } else {
            next
        };

        if self.status == BookStatus::WantToRead && delta > 0 {
            self.status = BookStatus::Reading;
        }
        if self.started_at.is_none() && delta > 0 {
            self.started_at = Some(today);
        }
        if self.total_units > 0 && self.current_units >= self.total_units {
            self.status = BookStatus::Completed;
            if self.finished_at.is_none() {
                self.finished_at = Some(today);
            }
        }

        let applied = self.current_units.saturating_sub(before);
        let delta_i32 = i32::try_from(applied).unwrap_or(i32::MAX);
        let logged_at = today.and_hms_opt(12, 0, 0).map_or_else(Utc::now, |naive| {
            DateTime::from_naive_utc_and_offset(naive, Utc)
        });

        ReadingLog {
            id: EntityId::new_v7(),
            book_id: self.id.clone(),
            delta_units: delta_i32,
            current_units: self.current_units,
            comment: String::new(),
            logged_at,
        }
    }

    /// Define avaliação de `1` a `10` meios-pontos (`0.5..=5.0` estrelas) ou limpa a nota.
    pub fn set_rating_half_stars(&mut self, half_stars: Option<u8>) {
        self.rating_half_stars = half_stars.map(|value| value.clamp(1, 10));
    }

    /// Monta a URL pública de capa da `Open Library` a partir de `OL...M` ou `ISBN`.
    #[must_use]
    pub fn open_library_cover_url(&self) -> Option<String> {
        let raw = self.open_library_key.as_deref()?.trim();
        if raw.is_empty() {
            return None;
        }
        let cleaned: String = raw
            .chars()
            .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-')
            .collect();
        if cleaned.is_empty() {
            return None;
        }
        let upper = cleaned.to_ascii_uppercase();
        if upper.starts_with("OL") && upper.ends_with('M') {
            Some(format!(
                "https://covers.openlibrary.org/b/olid/{upper}-M.jpg"
            ))
        } else {
            Some(format!(
                "https://covers.openlibrary.org/b/isbn/{cleaned}-M.jpg"
            ))
        }
    }
}

/// Sorteia o próximo livro na fila `Quero ler` (opcionalmente filtrado por prateleira).
#[must_use]
pub fn pick_tbr_book<'a>(
    books: &'a [Book],
    shelf_id: Option<&EntityId>,
    cursor: usize,
) -> Option<&'a Book> {
    let candidates: Vec<&Book> = books
        .iter()
        .filter(|book| book.status == BookStatus::WantToRead)
        .filter(|book| shelf_id.is_none_or(|target| book.shelf_ids.contains(target)))
        .collect();
    if candidates.is_empty() {
        return None;
    }
    candidates.get(cursor % candidates.len()).copied()
}
