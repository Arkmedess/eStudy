//! Capas de livros: como achar a certa e sob que nome guardá-la.

/// Valor gravado no livro quando a pessoa prefere a capa desenhada.
pub const DRAWN_COVER: &str = "desenhada";

/// Prefixo do número de uma capa da Open Library no campo do livro.
const COVER_PREFIX: &str = "capa:";

/// Capa que o livro aponta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoverRef {
    /// Número da capa na Open Library.
    Id(u64),
    /// ISBN de 10 ou 13 dígitos.
    Isbn(String),
    /// Edição da Open Library (`OL…M`).
    Edition(String),
}

impl CoverRef {
    /// Lê o campo do livro; `None` quando ele não aponta uma capa.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        let text = raw.trim();
        if let Some(number) = text.strip_prefix(COVER_PREFIX) {
            return number.trim().parse().ok().map(Self::Id);
        }
        if let Some(isbn) = isbn_of(text) {
            return Some(Self::Isbn(isbn));
        }
        library_code(text)
            .filter(|code| code.ends_with('M'))
            .map(Self::Edition)
    }

    /// Texto que volta a dar esta mesma capa em [`CoverRef::parse`].
    #[must_use]
    pub fn key(&self) -> String {
        match self {
            Self::Id(number) => format!("{COVER_PREFIX}{number}"),
            Self::Isbn(code) | Self::Edition(code) => code.clone(),
        }
    }

    /// Endereço da imagem grande; responde 404 quando não há capa.
    #[must_use]
    pub fn url(&self) -> String {
        let (kind, code) = match self {
            Self::Id(number) => ("id", number.to_string()),
            Self::Isbn(code) => ("isbn", code.clone()),
            Self::Edition(code) => ("olid", code.clone()),
        };
        format!("https://covers.openlibrary.org/b/{kind}/{code}-L.jpg?default=false")
    }

    /// Nome do arquivo local, sem extensão.
    #[must_use]
    pub fn file_stem(&self) -> String {
        match self {
            Self::Id(number) => format!("id-{number}"),
            Self::Isbn(code) => format!("isbn-{code}"),
            Self::Edition(code) => format!("ol-{code}"),
        }
    }
}

/// O que a pessoa digitou para procurar uma capa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoverQuery {
    /// Já é o número da capa: não precisa procurar.
    Cover(u64),
    /// ISBN.
    Isbn(String),
    /// Edição ou obra da Open Library (`OL…M`, `OL…W`).
    Library(String),
    /// Título, com ou sem autor.
    Words(String),
}

impl CoverQuery {
    /// Aceita título, ISBN, código ou endereço da Open Library e número de capa.
    #[must_use]
    pub fn parse(input: &str) -> Option<Self> {
        let text = input.trim();
        if text.is_empty() {
            return None;
        }
        if let Some(CoverRef::Id(number)) = CoverRef::parse(text) {
            return Some(Self::Cover(number));
        }
        if let Some(isbn) = isbn_of(text) {
            return Some(Self::Isbn(isbn));
        }
        if let Some(code) = library_code(text) {
            return Some(Self::Library(code));
        }
        // Títulos numéricos (`1984`) são curtos; o número de uma capa não é.
        let digits = text.chars().all(|c| c.is_ascii_digit());
        match text.parse() {
            Ok(number) if digits && text.len() >= 6 => Some(Self::Cover(number)),
            _ => Some(Self::Words(text.to_string())),
        }
    }
}

/// Capa encontrada na busca.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverCandidate {
    /// Número da capa na Open Library.
    pub cover_id: u64,
    /// Título da obra ou da edição.
    pub title: String,
    /// Autoria; vazia quando não informada.
    pub author: String,
    /// Código da obra (`OL…W`), que leva às outras edições; vazio quando não há.
    pub work: String,
}

/// Resultado que com segurança é o livro procurado; na dúvida, `None`.
///
/// O título pode vir traduzido (`Duna` → `Dune`), então o autor basta; sem autor, o título
/// precisa ser igual.
#[must_use]
pub fn best_cover<'a>(
    title: &str,
    author: &str,
    found: &'a [CoverCandidate],
) -> Option<&'a CoverCandidate> {
    let title = plain(title);
    let same_title = |c: &&CoverCandidate| plain(&c.title) == title;
    if author.trim().is_empty() {
        return found.iter().find(same_title);
    }
    let same_author = |c: &&CoverCandidate| shares_a_name(author, &c.author);
    found
        .iter()
        .filter(same_author)
        .find(same_title)
        .or_else(|| found.iter().find(same_author))
}

/// Dois nomes têm um sobrenome em comum; iniciais e partículas não contam.
fn shares_a_name(left: &str, right: &str) -> bool {
    let right = plain(right);
    plain(left)
        .split_whitespace()
        .filter(|word| word.len() > 3)
        .any(|word| right.split_whitespace().any(|other| other == word))
}

/// Texto em minúsculas, sem acento nem pontuação, para comparar.
fn plain(text: &str) -> String {
    let flat: String = text
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    flat.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// ISBN sem traços; só aceita texto feito de dígitos, traços e espaços.
fn isbn_of(text: &str) -> Option<String> {
    let bare: String = text
        .chars()
        .filter(|c| !matches!(c, '-' | ' '))
        .collect::<String>()
        .to_ascii_uppercase();
    let body = bare.strip_suffix('X').unwrap_or(&bare);
    let digits = !body.is_empty() && body.chars().all(|c| c.is_ascii_digit());
    let long_enough = bare.len() == 10 || (bare.len() == 13 && body.len() == 13);
    (digits && long_enough).then_some(bare)
}

/// Código `OL…M` ou `OL…W`, solto ou dentro de um endereço da Open Library.
fn library_code(text: &str) -> Option<String> {
    text.split(['/', '?', '#'])
        .map(|part| part.trim().to_ascii_uppercase())
        .find(|part| {
            part.strip_prefix("OL")
                .and_then(|rest| rest.strip_suffix(['M', 'W']))
                .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        })
}
