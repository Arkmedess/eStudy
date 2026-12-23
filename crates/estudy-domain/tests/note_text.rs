//! Texto das notas: o que cada linha vira na tela.

use estudy_domain::{
    LineKind, SpanStyle, citations, dated_tasks, link_suggestions, note_lines, note_spans,
    open_link, plain_text, toggle_note_task,
};

fn styles(line: &str) -> Vec<(String, SpanStyle)> {
    let spans = note_spans(line);
    spans.into_iter().map(|s| (s.text, s.style)).collect()
}

#[test]
fn each_line_knows_what_it_is() {
    let body = "# Um\n## Dois\ntexto\n\n- item\n2. passo\n> fala\n- [ ] abrir\n- [x] feito";
    let kinds: Vec<LineKind> = note_lines(body).iter().map(|l| l.kind).collect();
    assert_eq!(
        kinds,
        [
            LineKind::Heading(1),
            LineKind::Heading(2),
            LineKind::Text,
            LineKind::Blank,
            LineKind::Bullet,
            LineKind::Numbered(2),
            LineKind::Quote,
            LineKind::Task(false),
            LineKind::Task(true),
        ]
    );
}

#[test]
fn marks_become_styles_and_leave_the_text() {
    assert_eq!(
        styles("os **nós** *não* voltam `log n` ver [[Heaps]]"),
        [
            ("os ".into(), SpanStyle::Plain),
            ("nós".into(), SpanStyle::Bold),
            (" ".into(), SpanStyle::Plain),
            ("não".into(), SpanStyle::Italic),
            (" voltam ".into(), SpanStyle::Plain),
            ("log n".into(), SpanStyle::Code),
            (" ver ".into(), SpanStyle::Plain),
            ("Heaps".into(), SpanStyle::Link),
        ]
    );
}

#[test]
fn marks_without_a_pair_stay_as_typed() {
    for line in [
        "2 * 3 * 4",
        "abre ** e só",
        "[[aberto",
        "não é e-mail a@b",
        "@qualquer",
    ] {
        assert_eq!(styles(line), [(line.to_string(), SpanStyle::Plain)]);
    }
}

#[test]
fn a_day_after_the_at_sign_makes_a_task() {
    let body =
        "- [ ] Resolver a **lista 3** @sexta\n- [ ] sem dia\n- [x] pronta @hoje\n@amanhã solto";
    assert_eq!(dated_tasks(body), ["Resolver a lista 3 sexta"]);
}

#[test]
fn toggling_a_task_changes_only_its_line() {
    let body = "- [ ] a\n- [ ] b\n";
    let done = toggle_note_task(body, 1);
    assert_eq!(done, "- [ ] a\n- [x] b\n");
    assert_eq!(toggle_note_task(&done, 1), body);
    assert_eq!(toggle_note_task(body, 9), body);
}

#[test]
fn citations_bring_the_line_without_marks() {
    let found = citations("> Ao contrário da [[Árvore B+]], *não* ordena");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "Árvore B+");
    assert_eq!(found[0].line, "Ao contrário da Árvore B+, não ordena");
}

#[test]
fn an_open_link_suggests_names() {
    assert_eq!(open_link("ver também [[pil"), Some("pil"));
    assert_eq!(open_link("ver [[Heaps]] e"), None);
    let names = [
        "Compilar".into(),
        "Pilhas e filas".into(),
        "pilhas e filas".into(),
    ];
    assert_eq!(
        link_suggestions("pil", &names, 4),
        ["Pilhas e filas", "Compilar"]
    );
}

#[test]
fn plain_text_joins_the_spans() {
    assert_eq!(plain_text(&note_spans("a **b** c")), "a b c");
}
