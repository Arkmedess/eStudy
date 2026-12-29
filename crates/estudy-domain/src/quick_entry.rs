//! Entrada rápida em português: separa o título da data e do período escritos no fim.

use chrono::{Datelike, Days, Months, NaiveDate, Weekday};

use crate::TaskTurn;

/// Resultado da leitura de uma frase como `Revisar capítulo 4 amanhã à tarde`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickEntry {
    /// Texto sem a expressão de data.
    pub title: String,
    /// Dia citado.
    pub date: Option<NaiveDate>,
    /// Dia da entrega, escrito como `prazo sexta`.
    pub deadline: Option<NaiveDate>,
    /// Período citado, ou o do horário informado.
    pub turn: Option<TaskTurn>,
    /// Horário exato `(hora, minuto)`.
    pub time: Option<(u8, u8)>,
}

/// Lê data, período e horário do fim de `input`. Só o fim da frase é interpretado, para
/// não confundir `Segunda lista de exercícios` com um dia da semana.
#[must_use]
pub fn parse_quick_entry(input: &str, today: NaiveDate) -> QuickEntry {
    let mut words: Vec<&str> = input.split_whitespace().collect();
    let mut plain: Vec<String> = words.iter().map(|word| normalize(word)).collect();
    let mut deadline = None;
    if let Some((from, day)) = trailing_deadline(&plain, today) {
        deadline = Some(day);
        words.truncate(from);
        plain.truncate(from);
    }
    let (mut end, mut date, mut turn, mut time) = (words.len(), None, None, None);

    loop {
        let rest = &plain[..end];
        if time.is_none()
            && let Some((used, found)) = trailing_time(rest)
        {
            (end, time) = (end - used, Some(found));
        } else if turn.is_none()
            && let Some((used, found)) = trailing_period(rest)
        {
            (end, turn) = (end - used, Some(found));
        } else if date.is_none()
            && let Some((used, found)) = trailing_day(rest, today)
        {
            (end, date) = (end - used, Some(found));
        } else {
            break;
        }
    }

    let scheduled = date.is_some() || turn.is_some() || time.is_some();
    if end == 0 || !scheduled {
        return QuickEntry {
            title: joined(&words),
            date: None,
            deadline,
            turn: None,
            time: None,
        };
    }
    QuickEntry {
        title: joined(&words[..end]),
        date: date.or(Some(today)),
        deadline,
        turn: time.map(|(hour, _)| turn_of(hour)).or(turn),
        time,
    }
}

/// Junta as palavras sem a vírgula que separava a data.
fn joined(words: &[&str]) -> String {
    words.join(" ").trim_end_matches(',').to_string()
}

/// `prazo sexta`, `prazo para 28/12`: onde a expressão começa e o dia citado.
fn trailing_deadline(words: &[String], today: NaiveDate) -> Option<(usize, NaiveDate)> {
    let from = words.iter().rposition(|word| word == "prazo")?;
    let day = &words[from + 1..];
    let (used, date) = trailing_day(day, today)?;
    let left = day.len() - used;
    let prefixed = left == 0 || (left == 1 && matches!(day[0].as_str(), "para" | "e" | "ate"));
    (from > 0 && prefixed).then_some((from, date))
}

/// Minúsculas sem acento nem pontuação final.
#[must_use]
pub fn normalize(word: &str) -> String {
    word.to_lowercase()
        .trim_end_matches([',', '.', ';', '!'])
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

const fn turn_of(hour: u8) -> TaskTurn {
    match hour {
        0..12 => TaskTurn::Morning,
        12..18 => TaskTurn::Afternoon,
        _ => TaskTurn::Evening,
    }
}

/// Palavra que vem `back` posições antes do fim; vazia se não houver.
fn from_end(words: &[String], back: usize) -> &str {
    words
        .len()
        .checked_sub(back + 1)
        .map_or("", |index| words[index].as_str())
}

/// `15h`, `15h30`, `15:30` ou `às 15`.
fn trailing_time(words: &[String]) -> Option<(usize, (u8, u8))> {
    let last = from_end(words, 0);
    let previous = from_end(words, 1);
    let after_as = previous == "as";
    let (hour, minute) = match last.split_once(['h', ':']) {
        Some((hour, "")) => (hour, "00"),
        Some((hour, minute)) if minute.len() == 2 => (hour, minute),
        None if after_as => (last, "00"),
        _ => return None,
    };
    let hour: u8 = hour.parse().ok().filter(|hour| *hour < 24)?;
    let minute: u8 = minute.parse().ok().filter(|minute| *minute < 60)?;
    if previous == "de" {
        return None;
    }
    Some((if after_as { 2 } else { 1 }, (hour, minute)))
}

/// `de manhã`, `à tarde`, `pela noite`.
fn trailing_period(words: &[String]) -> Option<(usize, TaskTurn)> {
    let turn = match from_end(words, 0) {
        "manha" => TaskTurn::Morning,
        "tarde" => TaskTurn::Afternoon,
        "noite" => TaskTurn::Evening,
        _ => return None,
    };
    matches!(from_end(words, 1), "de" | "a" | "pela" | "na").then_some((2, turn))
}

fn trailing_day(words: &[String], today: NaiveDate) -> Option<(usize, NaiveDate)> {
    let in_days = |days| today.checked_add_days(Days::new(days));
    let last = from_end(words, 0);
    let previous = from_end(words, 1);
    match (from_end(words, 2), previous, last) {
        ("depois", "de", "amanha") => return Some((3, in_days(2)?)),
        ("semana", "que", "vem") => return Some((3, in_days(7)?)),
        (_, "proxima", "semana") => return Some((2, in_days(7)?)),
        (_, _, "hoje") => return Some((1, today)),
        (_, _, "amanha") => return Some((1, in_days(1)?)),
        (_, "dia", number) if !number.contains('/') => {
            return Some((2, next_month_day(number.parse().ok()?, today)?));
        }
        _ => {}
    }
    trailing_numeric_date(last, previous, today).or_else(|| trailing_weekday(last, previous, today))
}

/// Próximo dia `day` do mês, a partir de hoje.
fn next_month_day(day: u32, today: NaiveDate) -> Option<NaiveDate> {
    (0..3)
        .filter_map(|ahead| today.with_day(1)?.checked_add_months(Months::new(ahead)))
        .filter_map(|month| month.with_day(day))
        .find(|date| *date >= today)
}

/// `28/12`, `05/01`; sem os dois dígitos só vale depois de `em` ou `dia` (`1/2` é fração).
fn trailing_numeric_date(
    last: &str,
    previous: &str,
    today: NaiveDate,
) -> Option<(usize, NaiveDate)> {
    let (day, month) = last.split_once('/')?;
    let prefixed = matches!(previous, "em" | "dia");
    if !prefixed && (day.len() != 2 || month.len() != 2) {
        return None;
    }
    let (day, month) = (day.parse().ok()?, month.parse().ok()?);
    let date = (today.year()..=today.year() + 1)
        .filter_map(|year| NaiveDate::from_ymd_opt(year, month, day))
        .find(|date| *date >= today)?;
    Some((if prefixed { 2 } else { 1 }, date))
}

fn trailing_weekday(last: &str, previous: &str, today: NaiveDate) -> Option<(usize, NaiveDate)> {
    let weekday = match last.strip_suffix("-feira").unwrap_or(last) {
        "segunda" => Weekday::Mon,
        "terca" => Weekday::Tue,
        "quarta" => Weekday::Wed,
        "quinta" => Weekday::Thu,
        "sexta" => Weekday::Fri,
        "sabado" => Weekday::Sat,
        "domingo" => Weekday::Sun,
        _ => return None,
    };
    if matches!(previous, "a" | "o" | "da" | "do" | "de") {
        return None;
    }
    let ahead = (1..=7)
        .filter_map(|days| today.checked_add_days(Days::new(days)))
        .find(|date| date.weekday() == weekday)?;
    let prefixed = matches!(previous, "na" | "no" | "em" | "pra" | "para");
    Some((if prefixed { 2 } else { 1 }, ahead))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Terça-feira.
    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 22).unwrap_or_default()
    }

    type Read = (String, Option<String>, Option<TaskTurn>, Option<(u8, u8)>);

    fn read(input: &str) -> Read {
        let entry = parse_quick_entry(input, today());
        let date = entry.date.map(|d| d.format("%d/%m/%Y").to_string());
        (entry.title, date, entry.turn, entry.time)
    }

    fn found(title: &str, date: &str, turn: Option<TaskTurn>, time: Option<(u8, u8)>) -> Read {
        (title.to_string(), Some(date.to_string()), turn, time)
    }

    #[test]
    fn reads_relative_days_and_periods() {
        use TaskTurn::{Afternoon, Evening, Morning};
        assert_eq!(
            read("Revisar capítulo 4 amanhã à tarde"),
            found("Revisar capítulo 4", "23/12/2026", Some(Afternoon), None)
        );
        assert_eq!(
            read("Ler artigo Hoje de noite"),
            found("Ler artigo", "22/12/2026", Some(Evening), None)
        );
        assert_eq!(
            read("Pagar boleto depois de amanha"),
            found("Pagar boleto", "24/12/2026", None, None)
        );
        assert_eq!(
            read("Correr pela manhã"),
            found("Correr", "22/12/2026", Some(Morning), None)
        );
    }

    #[test]
    fn reads_weekdays_dates_and_times() {
        use TaskTurn::{Afternoon, Evening, Morning};
        assert_eq!(
            read("Entregar relatório na sexta-feira"),
            found("Entregar relatório", "25/12/2026", None, None)
        );
        assert_eq!(
            read("Prova terça de manhã"),
            found("Prova", "29/12/2026", Some(Morning), None)
        );
        assert_eq!(
            read("Reunião quinta às 15h30"),
            found("Reunião", "24/12/2026", Some(Afternoon), Some((15, 30)))
        );
        assert_eq!(
            read("Aula 19:00"),
            found("Aula", "22/12/2026", Some(Evening), Some((19, 0)))
        );
        assert_eq!(
            read("Matrícula dia 5"),
            found("Matrícula", "05/01/2027", None, None)
        );
        assert_eq!(
            read("Seminário em 28/12"),
            found("Seminário", "28/12/2026", None, None)
        );
        assert_eq!(
            read("Planejar estudos semana que vem"),
            found("Planejar estudos", "29/12/2026", None, None)
        );
    }

    #[test]
    fn reads_the_deadline_apart_from_the_day() {
        let entry = parse_quick_entry("Lista 3 quinta, prazo sexta", today());
        assert_eq!(entry.title, "Lista 3");
        assert_eq!(entry.date, NaiveDate::from_ymd_opt(2026, 12, 24));
        assert_eq!(entry.deadline, NaiveDate::from_ymd_opt(2026, 12, 25));
        let entry = parse_quick_entry("Trabalho final, prazo para 08/01", today());
        assert_eq!(entry.title, "Trabalho final");
        assert_eq!(entry.date, None);
        assert_eq!(entry.deadline, NaiveDate::from_ymd_opt(2027, 1, 8));
        let entry = parse_quick_entry("Negociar prazo", today());
        assert_eq!(
            (entry.title.as_str(), entry.deadline),
            ("Negociar prazo", None)
        );
    }

    #[test]
    fn keeps_words_that_are_part_of_the_title() {
        for title in [
            "Segunda lista de exercícios",
            "Refazer a segunda",
            "Comprar o livro da quarta",
            "Fazer exercícios 1/2",
            "Amanhã",
            "Maratona de 24h",
        ] {
            assert_eq!(read(title), (title.to_string(), None, None, None));
        }
    }
}
