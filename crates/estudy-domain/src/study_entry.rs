//! Registro de estudo em uma linha: `40min cálculo`, `12/15 história`, `fotossíntese`.

use crate::EntityId;
use crate::quick_entry::normalize;
use crate::studies::StudySubject;

/// O que foi entendido de uma linha de registro.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StudyEntry {
    /// Tempo estudado, quando informado.
    pub minutes: Option<u16>,
    /// Questões como `(acertos, total)`.
    pub questions: Option<(u16, u16)>,
    /// Matéria citada pelo nome.
    pub subject: Option<EntityId>,
    /// O restante da frase: o assunto a revisar depois.
    pub topic: Option<String>,
}

/// Palavras de ligação que não formam um assunto sozinhas.
const FILLERS: [&str; 12] = [
    "de", "da", "do", "em", "e", "estudei", "li", "fiz", "sobre", "questoes", "com", "no",
];

/// Lê uma linha de registro contra as matérias cadastradas.
#[must_use]
pub fn parse_study_entry(input: &str, subjects: &[StudySubject]) -> StudyEntry {
    let mut words: Vec<&str> = input.split_whitespace().collect();
    let mut plain: Vec<String> = words.iter().map(|word| normalize(word)).collect();
    let mut entry = StudyEntry::default();

    let mut index = 0;
    while index < plain.len() {
        let next = plain.get(index + 1).map_or("", String::as_str);
        let used = if let Some(found) = questions_of(&plain[index]) {
            entry.questions = Some(found);
            1
        } else if let Some((minutes, used)) = minutes_of(&plain[index], next) {
            entry.minutes = Some(minutes);
            used
        } else {
            0
        };
        if used == 0 {
            index += 1;
        } else {
            words.drain(index..index + used);
            plain.drain(index..index + used);
        }
    }

    if let Some((id, start, used)) = subject_in(&plain, subjects) {
        entry.subject = Some(id);
        words.drain(start..start + used);
        plain.drain(start..start + used);
    }

    let first = plain.iter().position(|w| !FILLERS.contains(&w.as_str()));
    entry.topic = first.map(|start| words[start..].join(" "));
    entry
}

/// Procura `#matéria` no texto; devolve a matéria e o texto sem a marca.
#[must_use]
pub fn parse_study_tag(input: &str, subjects: &[StudySubject]) -> Option<(EntityId, String)> {
    let words: Vec<&str> = input.split_whitespace().collect();
    let (index, id) = words.iter().enumerate().find_map(|(index, word)| {
        let tag = normalize(word.strip_prefix('#')?);
        let subject = subjects.iter().find(|s| {
            let joined: String = s.name.split_whitespace().map(normalize).collect();
            !tag.is_empty() && joined.starts_with(&tag)
        })?;
        Some((index, subject.id))
    })?;
    let rest: Vec<&str> = words
        .iter()
        .enumerate()
        .filter_map(|(i, word)| (i != index).then_some(*word))
        .collect();
    Some((id, rest.join(" ")))
}

fn questions_of(word: &str) -> Option<(u16, u16)> {
    let (right, total) = word.split_once('/')?;
    let right: u16 = right.parse().ok()?;
    let total: u16 = total.parse().ok().filter(|total| *total > 0)?;
    (right <= total).then_some((right, total))
}

/// `40min`, `40 minutos`, `1h` ou `1h30`; o segundo valor é quantas palavras foram usadas.
fn minutes_of(word: &str, next: &str) -> Option<(u16, usize)> {
    let is_unit = |unit: &str| matches!(unit, "m" | "min" | "mins" | "minutos");
    if let Some(split) = word.find(|c: char| !c.is_ascii_digit()) {
        let (number, unit) = word.split_at(split);
        let number: u16 = number.parse().ok()?;
        if is_unit(unit) {
            return Some((number, 1));
        }
        let rest = unit.strip_prefix('h')?;
        let extra: u16 = if rest.is_empty() {
            0
        } else {
            rest.parse().ok().filter(|m| *m < 60)?
        };
        return Some((number.checked_mul(60)?.checked_add(extra)?, 1));
    }
    let number: u16 = word.parse().ok()?;
    is_unit(next).then_some((number, 2))
}

/// Nome completo da matéria, ou o começo dele (`cálculo` para `Cálculo II`).
fn subject_in(plain: &[String], subjects: &[StudySubject]) -> Option<(EntityId, usize, usize)> {
    let names: Vec<(EntityId, Vec<String>)> = subjects
        .iter()
        .map(|s| (s.id, s.name.split_whitespace().map(normalize).collect()))
        .collect();
    for (id, name) in &names {
        if !name.is_empty()
            && let Some(start) = plain.windows(name.len()).position(|w| w == name.as_slice())
        {
            return Some((*id, start, name.len()));
        }
    }
    plain.iter().enumerate().find_map(|(start, word)| {
        let word = word.trim_start_matches('#');
        let found = names
            .iter()
            .find(|(_, name)| word.len() >= 4 && name.first().is_some_and(|n| n.starts_with(word)));
        found.map(|(id, _)| (*id, start, 1))
    })
}
