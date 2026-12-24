//! Estante, trechos e leituras de exemplo.

use chrono::Duration;

use super::{
    Book, BookFormat, BookQuote, BookStatus, Bookshelf, BookshelfState, Datelike, EntityId,
    NaiveDate, ProgressUnit, ReadingLog, utc_at,
};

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
            logs,
            selected_book_id: Some(first_id),
            last_read_book_id,
            ..Self::empty(today)
        }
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
