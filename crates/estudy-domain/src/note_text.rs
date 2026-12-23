//! Leitura do texto de uma nota: títulos, listas, tarefas, destaques e ligações.

use chrono::NaiveDate;

use crate::quick_entry::parse_quick_entry;
use crate::study_topics::same_topic;

/// Aparência de um trecho dentro da linha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanStyle {
    /// Texto comum.
    Plain,
    /// `**negrito**`.
    Bold,
    /// `*itálico*`.
    Italic,
    /// `` `fórmula` ``.
    Code,
    /// `[[outra nota]]`.
    Link,
    /// `@sexta`: o dia em que o item vira tarefa.
    Day,
}

/// Trecho de uma linha, já sem as marcas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteSpan {
    /// Texto exibido.
    pub text: String,
    /// Aparência.
    pub style: SpanStyle,
}

/// O que a linha é.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    /// Linha vazia.
    Blank,
    /// Parágrafo.
    Text,
    /// `#` (1) ou `##` e abaixo (2).
    Heading(u8),
    /// Item de lista.
    Bullet,
    /// Item numerado.
    Numbered(u32),
    /// Citação.
    Quote,
    /// Tarefa; `true` quando já foi feita.
    Task(bool),
}

/// Uma linha pronta para desenhar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteLine {
    /// Posição no texto original.
    pub index: usize,
    /// Tipo.
    pub kind: LineKind,
    /// Trechos.
    pub spans: Vec<NoteSpan>,
}

/// Uma citação: o nome entre `[[ ]]` e a linha em que ele aparece, sem marcas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Citation {
    /// Nome citado.
    pub name: String,
    /// Linha da citação.
    pub line: String,
}

/// Lê o texto linha a linha.
#[must_use]
pub fn note_lines(body: &str) -> Vec<NoteLine> {
    body.lines()
        .enumerate()
        .map(|(index, raw)| {
            let (kind, rest) = classify(raw.trim());
            NoteLine {
                index,
                kind,
                spans: note_spans(rest),
            }
        })
        .collect()
}

/// Separa o tipo da linha e o que sobra dela.
fn classify(line: &str) -> (LineKind, &str) {
    if line.is_empty() {
        return (LineKind::Blank, "");
    }
    for (mark, kind) in [
        ("- [ ] ", LineKind::Task(false)),
        ("- [x] ", LineKind::Task(true)),
        ("- [X] ", LineKind::Task(true)),
        ("# ", LineKind::Heading(1)),
        ("## ", LineKind::Heading(2)),
        ("### ", LineKind::Heading(2)),
        ("- ", LineKind::Bullet),
        ("* ", LineKind::Bullet),
        ("> ", LineKind::Quote),
    ] {
        if let Some(rest) = line.strip_prefix(mark) {
            return (kind, rest);
        }
    }
    if let Some((number, rest)) = line.split_once(". ")
        && let Ok(number) = number.parse()
    {
        return (LineKind::Numbered(number), rest);
    }
    (LineKind::Text, line)
}

/// Quantos bytes da linha são a marca do tipo (`## `, `- [ ] `), com o recuo.
#[must_use]
pub fn line_mark(line: &str) -> usize {
    let trimmed = line.trim();
    let indent = line.len() - line.trim_start().len();
    indent + trimmed.len() - classify(trimmed).1.len()
}

/// Separa os destaques de uma linha. Marca sem par fica no texto.
#[must_use]
pub fn note_spans(line: &str) -> Vec<NoteSpan> {
    let mut spans: Vec<NoteSpan> = Vec::new();
    let mut plain = String::new();
    let mut rest = line;
    while let Some(first) = rest.chars().next() {
        let starts_word = plain.chars().last().is_none_or(char::is_whitespace);
        let found = marked(rest).or_else(|| starts_word.then(|| day_mark(rest)).flatten());
        if let Some((span, used)) = found {
            push_plain(&mut spans, &mut plain);
            spans.push(span);
            rest = &rest[used..];
        } else {
            plain.push(first);
            rest = &rest[first.len_utf8()..];
        }
    }
    push_plain(&mut spans, &mut plain);
    spans
}

fn push_plain(spans: &mut Vec<NoteSpan>, plain: &mut String) {
    if !plain.is_empty() {
        spans.push(NoteSpan {
            text: std::mem::take(plain),
            style: SpanStyle::Plain,
        });
    }
}

/// Trecho marcado no começo de `rest` e quantos bytes ele ocupa.
fn marked(rest: &str) -> Option<(NoteSpan, usize)> {
    for (open, close, style) in [
        ("[[", "]]", SpanStyle::Link),
        ("**", "**", SpanStyle::Bold),
        ("`", "`", SpanStyle::Code),
        ("*", "*", SpanStyle::Italic),
    ] {
        let Some(inner) = rest.strip_prefix(open) else {
            continue;
        };
        let Some((text, _)) = inner.split_once(close) else {
            continue;
        };
        // `2 * 3 * 4` é conta, não itálico.
        let tight = style == SpanStyle::Link || text.trim() == text;
        if !text.trim().is_empty() && tight {
            let span = NoteSpan {
                text: text.trim().to_string(),
                style,
            };
            return Some((span, open.len() + text.len() + close.len()));
        }
    }
    None
}

fn day_mark(rest: &str) -> Option<(NoteSpan, usize)> {
    let word = rest.strip_prefix('@')?.split_whitespace().next()?;
    // Só importa se a palavra é um dia; a data de referência não muda a resposta.
    parse_quick_entry(&format!("item {word}"), NaiveDate::default()).date?;
    let span = NoteSpan {
        text: word.to_string(),
        style: SpanStyle::Day,
    };
    Some((span, 1 + word.len()))
}

/// O texto da linha sem nenhuma marca.
#[must_use]
pub fn plain_text(spans: &[NoteSpan]) -> String {
    spans.iter().map(|span| span.text.as_str()).collect()
}

/// Marca ou desmarca a tarefa da linha `index`; as demais linhas não mudam.
#[must_use]
pub fn toggle_note_task(body: &str, index: usize) -> String {
    let lines = body.split('\n').enumerate().map(|(at, line)| {
        if at != index {
            return line.to_string();
        }
        if line.contains("- [ ] ") {
            line.replacen("- [ ] ", "- [x] ", 1)
        } else {
            line.replacen("- [x] ", "- [ ] ", 1)
                .replacen("- [X] ", "- [ ] ", 1)
        }
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// Nomes citados e a linha de cada um.
#[must_use]
pub fn citations(body: &str) -> Vec<Citation> {
    let mut found = Vec::new();
    for line in note_lines(body) {
        let text = plain_text(&line.spans);
        for span in line.spans {
            if span.style == SpanStyle::Link {
                found.push(Citation {
                    name: span.text,
                    line: text.clone(),
                });
            }
        }
    }
    found
}

/// Tarefas com dia marcado e ainda abertas, prontas para a captura rápida.
#[must_use]
pub fn dated_tasks(body: &str) -> Vec<String> {
    note_lines(body)
        .into_iter()
        .filter(|line| line.kind == LineKind::Task(false))
        .filter(|line| line.spans.iter().any(|s| s.style == SpanStyle::Day))
        .map(|line| {
            let day = |span: &&NoteSpan| span.style == SpanStyle::Day;
            let title: String = line
                .spans
                .iter()
                .filter(|span| !day(span))
                .map(|span| span.text.as_str())
                .collect();
            let when = line.spans.iter().find(day).map_or("", |s| s.text.as_str());
            format!("{} {when}", title.trim())
        })
        .collect()
}

/// Começo de ligação ainda aberto antes do cursor: `ver [[pil` devolve `pil`.
#[must_use]
pub fn open_link(before_cursor: &str) -> Option<&str> {
    let (_, name) = before_cursor.rsplit_once("[[")?;
    (!name.contains("]]")).then_some(name)
}

/// Nomes que completam o que foi digitado: primeiro os que começam igual.
#[must_use]
pub fn link_suggestions(typed: &str, names: &[String], limit: usize) -> Vec<String> {
    let typed = typed.trim().to_lowercase();
    let mut found: Vec<&String> = names
        .iter()
        .filter(|name| name.to_lowercase().contains(&typed))
        .collect();
    found.sort_by_key(|name| !name.to_lowercase().starts_with(&typed));
    let mut unique: Vec<String> = Vec::new();
    for name in found {
        if unique.len() < limit && !unique.iter().any(|seen| same_topic(seen, name)) {
            unique.push(name.clone());
        }
    }
    unique
}
