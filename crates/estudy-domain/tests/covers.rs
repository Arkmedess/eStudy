//! Capas: leitura do campo do livro, da busca e escolha do resultado.

use estudy_domain::{CoverCandidate, CoverQuery, CoverRef, best_cover};

fn found(cover_id: u64, title: &str, author: &str) -> CoverCandidate {
    CoverCandidate {
        cover_id,
        title: title.to_string(),
        author: author.to_string(),
        work: String::new(),
    }
}

#[test]
fn the_book_field_points_to_a_cover_and_back() {
    for (raw, stem) in [
        ("capa:12369648", "id-12369648"),
        ("978-1-4493-7332-0", "isbn-9781449373320"),
        ("85-359-0277-X", "isbn-853590277X"),
        ("ol123456m", "ol-OL123456M"),
    ] {
        let cover = CoverRef::parse(raw);
        assert_eq!(
            cover.as_ref().map(CoverRef::file_stem).as_deref(),
            Some(stem)
        );
        let back = cover.as_ref().and_then(|c| CoverRef::parse(&c.key()));
        assert_eq!(back, cover);
    }
    // Obra não tem capa própria; `desenhada` recusa a busca.
    for raw in ["", "OL27448W", "desenhada", "../../etc/passwd"] {
        assert_eq!(CoverRef::parse(raw), None);
    }
}

#[test]
fn the_search_field_takes_a_title_or_any_known_code() {
    let words = |text: &str| Some(CoverQuery::Words(text.to_string()));
    assert_eq!(CoverQuery::parse("1984"), words("1984"));
    assert_eq!(CoverQuery::parse(" Torto Arado "), words("Torto Arado"));
    assert_eq!(
        CoverQuery::parse("12369648"),
        Some(CoverQuery::Cover(12_369_648))
    );
    assert_eq!(
        CoverQuery::parse("9788535902778"),
        Some(CoverQuery::Isbn("9788535902778".to_string()))
    );
    assert_eq!(
        CoverQuery::parse("https://openlibrary.org/works/OL893414W/Dune?x=1"),
        Some(CoverQuery::Library("OL893414W".to_string()))
    );
    assert_eq!(CoverQuery::parse("  "), None);
}

#[test]
fn only_a_safe_match_becomes_the_cover() {
    let dune = [
        found(1, "Resumo de Duna", "Editora Qualquer"),
        found(2, "Dune", "Frank Herbert"),
        found(3, "Duna", "Frank Herbert"),
    ];
    let pick = |title, author, list: &[CoverCandidate]| {
        best_cover(title, author, list).map(|c| c.cover_id)
    };
    assert_eq!(pick("Duna", "Frank Herbert", &dune), Some(3));
    assert_eq!(pick("Duna", "Frank Herbert", &dune[..2]), Some(2));
    assert_eq!(pick("Duna", "", &dune), Some(3));
    assert_eq!(pick("Duna", "", &dune[..2]), None);
    assert_eq!(pick("Duna", "Outra Pessoa", &dune), None);
    let accents = [found(4, "Habitos Atomicos", "James Clear")];
    assert_eq!(pick("Hábitos Atômicos", "", &accents), Some(4));
}
