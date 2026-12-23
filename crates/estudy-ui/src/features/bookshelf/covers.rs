//! Capas de verdade: fila de busca, imagens prontas e a troca manual de capa.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use estudy_domain::{
    Book, BookStatus, CoverCandidate, CoverQuery, CoverRef, DRAWN_COVER, EntityId,
};
use iced::widget::image;

/// Livro à espera de capa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverJob {
    /// Livro.
    pub book_id: EntityId,
    /// Título usado na busca.
    pub title: String,
    /// Autor usado na busca.
    pub author: String,
    /// Capa que o livro já aponta, se houver.
    pub cover: Option<CoverRef>,
}

/// Resposta para um [`CoverJob`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverOutcome {
    /// O pedido atendido.
    pub job: CoverJob,
    /// Capa encontrada quando o livro não apontava nenhuma.
    pub found: Option<CoverRef>,
    /// Imagem no disco; `None` quando não há capa.
    pub file: Option<PathBuf>,
}

/// O que voltou de uma rodada de busca.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CoverBatch {
    /// Livros resolvidos; os que faltarem voltam para a fila.
    pub outcomes: Vec<CoverOutcome>,
    /// A rede não respondeu: não insistir até a próxima abertura.
    pub offline: bool,
}

/// Capa oferecida na troca manual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverOption {
    /// De que edição ela é.
    pub candidate: CoverCandidate,
    /// Miniatura, só em memória.
    pub image: Vec<u8>,
}

/// Situação da busca manual.
#[derive(Debug, Clone, Default)]
pub(super) enum Search {
    #[default]
    Waiting,
    Running,
    Failed,
    Done(Vec<(CoverCandidate, image::Handle)>),
}

/// Painel de troca de capa aberto.
#[derive(Debug, Clone)]
pub(super) struct Picker {
    pub(super) book_id: EntityId,
    pub(super) query: String,
    pub(super) search: Search,
}

/// Fila e imagens das capas.
#[derive(Debug, Clone, Default)]
pub(super) struct CoverDesk {
    ready: BTreeMap<EntityId, image::Handle>,
    tried: BTreeSet<EntityId>,
    in_flight: bool,
    pub(super) offline: bool,
    pub(super) picker: Option<Picker>,
    request: Option<CoverQuery>,
}

/// O livro que está na mão vem primeiro.
const fn turn_of(status: BookStatus) -> u8 {
    match status {
        BookStatus::Reading => 0,
        BookStatus::WantToRead => 1,
        _ => 2,
    }
}

impl CoverDesk {
    pub(super) fn handle(&self, id: EntityId) -> Option<&image::Handle> {
        self.ready.get(&id)
    }

    /// Todos os livros sem resposta; vazio enquanto uma rodada estiver em andamento.
    pub(super) fn take_jobs(&mut self, books: &[Book]) -> Vec<CoverJob> {
        if self.in_flight {
            return Vec::new();
        }
        let mut waiting: Vec<&Book> = books
            .iter()
            .filter(|book| !self.tried.contains(&book.id) && !book.keeps_drawn_cover())
            .collect();
        waiting.sort_by_key(|book| turn_of(book.status));
        self.in_flight = !waiting.is_empty();
        waiting
            .into_iter()
            .map(|book| CoverJob {
                book_id: book.id,
                title: book.title.clone(),
                author: book.author.clone(),
                cover: book.cover_ref(),
            })
            .collect()
    }

    /// Guarda as imagens e devolve os livros cujo campo de capa mudou.
    pub(super) fn receive(&mut self, batch: CoverBatch, books: &mut [Book]) -> Vec<EntityId> {
        self.in_flight = false;
        self.offline |= batch.offline;
        let mut changed = Vec::new();
        for CoverOutcome { job, found, file } in batch.outcomes {
            let Some(book) = books.iter_mut().find(|b| b.id == job.book_id) else {
                continue;
            };
            // Mudou enquanto a busca corria: a resposta é de outro pedido.
            if book.cover_ref() != job.cover || book.title != job.title || book.keeps_drawn_cover()
            {
                continue;
            }
            self.tried.insert(book.id);
            if let Some(file) = file {
                self.ready.insert(book.id, image::Handle::from_path(file));
            }
            if let Some(found) = found {
                book.open_library_key = Some(found.key());
                changed.push(book.id);
            }
        }
        changed
    }

    /// Esquece a resposta de um livro, para ele voltar à fila.
    pub(super) fn retry(&mut self, id: EntityId) {
        self.tried.remove(&id);
        self.ready.remove(&id);
    }

    /// Esquece as respostas negativas e volta a usar a rede.
    pub(super) fn go_online(&mut self) {
        self.offline = false;
        self.tried.retain(|id| self.ready.contains_key(id));
    }

    pub(super) fn forget_all(&mut self) {
        *self = Self::default();
    }

    pub(super) fn open_picker(&mut self, book: &Book) {
        let query = format!("{} {}", book.title, book.author).trim().to_string();
        self.picker = Some(Picker {
            book_id: book.id,
            query,
            search: Search::Waiting,
        });
        self.search();
    }

    pub(super) fn search(&mut self) {
        let Some(picker) = &mut self.picker else {
            return;
        };
        if let Some(query) = CoverQuery::parse(&picker.query) {
            picker.search = Search::Running;
            self.request = Some(query);
        }
    }

    pub(super) const fn take_search(&mut self) -> Option<CoverQuery> {
        self.request.take()
    }

    /// Mostra o que foi encontrado, se a busca ainda for a que está na tela.
    pub(super) fn show_options(&mut self, query: &CoverQuery, found: Option<Vec<CoverOption>>) {
        let Some(picker) = &mut self.picker else {
            return;
        };
        if CoverQuery::parse(&picker.query).as_ref() != Some(query) {
            return;
        }
        picker.search = found.map_or(Search::Failed, |options| {
            let options = options.into_iter();
            Search::Done(
                options
                    .map(|o| (o.candidate, image::Handle::from_bytes(o.image)))
                    .collect(),
            )
        });
    }
}

/// Aplica a escolha ao livro; `None` fica com a capa desenhada.
pub(super) fn choose(book: &mut Book, cover: Option<&CoverCandidate>) {
    book.open_library_key = Some(cover.map_or_else(
        || DRAWN_COVER.to_string(),
        |c| CoverRef::Id(c.cover_id).key(),
    ));
    if let Some(cover) = cover
        && book.author.trim().is_empty()
    {
        book.author.clone_from(&cover.author);
    }
}
