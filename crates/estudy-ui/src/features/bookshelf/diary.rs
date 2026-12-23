//! Aba `Diário`: cada leitura, o mês por livro e as marcas.

use chrono::{Datelike, NaiveDate};
use estudy_domain::{ReadingLog, pages_by_day, reading_streaks, split_reading_comment};
use estudy_ui_kit::widgets::{card, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SERIF_ITALIC, FONT_SERIF_MEDIUM, FONT_SIZE_BASE,
    FONT_SIZE_DISPLAY, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XL, FONT_SIZE_XS, Icon, SPACE_1,
    SPACE_2, SPACE_3, SPACE_5,
};
use iced::widget::{column, container, responsive, row};
use iced::{Alignment, Length, Size};

use super::calendar::{MonthSize, month_by_book, month_in_view, view_calendar};
use super::pieces::{
    View, cover, day_label, days_text, fact, faint, one_line, pager, short, span_bar, spotlight,
};
use super::side::view_mood;
use super::state::BookshelfState;
use super::view::FITS_FROM;
use crate::shared::cards::tile_heading;
use crate::shared::page::spare_scroll;
use crate::shared::weekday_full_pt;

/// Registros mostrados.
const LIMIT: usize = 60;
const ROOMY_FROM: f32 = 1500.0;
/// Abaixo disto o calendário desce para a coluna do diário.
const THREE_COLUMNS_FROM: f32 = 1080.0;

/// Janela em que as três colunas cabem sem rolar.
pub(super) fn diary_fits(area: Size) -> bool {
    area.width >= THREE_COLUMNS_FROM && area.height >= FITS_FROM
}

/// Altura do calendário fora da grade de semanas.
const MONTH_FRAME: f32 = 78.0;

pub(super) fn view_diary(
    state: &BookshelfState,
    today: NaiveDate,
    area: Size,
    theme: EstudyTheme,
) -> View<'_> {
    let roomy = area.width >= ROOMY_FROM;
    if area.width >= THREE_COLUMNS_FROM {
        let (left, right) = if roomy {
            (460.0, 320.0)
        } else {
            (330.0, 236.0)
        };
        if diary_fits(area) {
            return fitted_diary(state, today, (left, right), theme);
        }
        let month = view_calendar(state, today, MonthSize::Large(area.height - 190.0), theme);
        row![
            container(entries(state, roomy, None, theme)).width(Length::Fixed(left)),
            container(month).width(Length::Fill),
            container(side(state, today, None, theme)).width(Length::Fixed(right)),
        ]
        .spacing(SPACE_3)
        .into()
    } else {
        let month = view_calendar(state, today, MonthSize::Large(area.height - 190.0), theme);
        let below = row![
            container(entries(state, false, None, theme)).width(Length::FillPortion(3)),
            container(side(state, today, None, theme)).width(Length::FillPortion(2)),
        ];
        column![month, below.spacing(SPACE_3)]
            .spacing(SPACE_3)
            .into()
    }
}

/// As três colunas na altura da janela; o diário passa de página.
fn fitted_diary(
    state: &BookshelfState,
    today: NaiveDate,
    (left, right): (f32, f32),
    theme: EstudyTheme,
) -> View<'_> {
    let roomy = left > 400.0;
    let diary = responsive(move |size| entries(state, roomy, Some(size), theme));
    let month = responsive(move |size| {
        let size = MonthSize::Large(size.height - MONTH_FRAME);
        view_calendar(state, today, size, theme)
    });
    let aside = responsive(move |size| spare_scroll(side(state, today, Some(size), theme), theme));
    row![
        container(diary).width(Length::Fixed(left)),
        month,
        container(aside).width(Length::Fixed(right)),
    ]
    .spacing(SPACE_3)
    .into()
}

/// Altura estimada de um registro; a frase pode quebrar em mais linhas.
fn entry_height(log: &ReadingLog, width: f32, theme: EstudyTheme) -> f32 {
    let (_, line) = split_reading_comment(&log.comment);
    let letters = f32::from(u16::try_from(line.chars().count()).unwrap_or(u16::MAX));
    let size = theme.fs(FONT_SIZE_MD);
    let lines = (letters * size * 0.42 / (width - SPACE_5 * 2.0 - 100.0)).ceil();
    let head = theme.fs(FONT_SIZE_BASE) * 1.4 + theme.fs(FONT_SIZE_XS) * 1.4 + 14.0;
    let quote = if lines > 0.0 { SPACE_1 } else { 0.0 };
    (lines * size).mul_add(1.4, head + quote).max(52.0)
}

/// Onde cada página do diário começa, enchendo `room` sem cortar registro.
fn page_starts(heights: &[f32], room: f32) -> Vec<usize> {
    let mut starts = vec![0];
    let mut used = 0.0;
    for (at, height) in heights.iter().enumerate() {
        if used + height > room && used > 0.0 {
            starts.push(at);
            used = 0.0;
        }
        used += height + ENTRY_GAP;
    }
    starts
}

fn entries(
    state: &BookshelfState,
    roomy: bool,
    area: Option<Size>,
    theme: EstudyTheme,
) -> View<'_> {
    let recent = state.logs.iter().rev().filter(|log| log.delta_units > 0);
    let recent: Vec<_> = recent.collect();
    let (mut visible, mut turn) = (0..recent.len().min(LIMIT), None);
    if let Some(area) = area {
        let heights: Vec<f32> = recent
            .iter()
            .map(|log| entry_height(log, area.width, theme))
            .collect();
        let starts = page_starts(&heights, area.height - SPACE_5 * 2.0 - 30.0 - ENTRY_GAP);
        let page = state.page.min(starts.len() - 1);
        let end = starts.get(page + 1).copied().unwrap_or(recent.len());
        visible = starts[page]..end;
        turn = pager(page, starts.len(), theme);
    }
    let title = tile_heading(Icon::Pencil, CategoryColor::Ochre, "Diário", None, theme);
    let head = row![container(title).width(Length::Fill), turn].align_y(Alignment::Center);
    let mut list = column![head].spacing(ENTRY_GAP);
    if state.logs.is_empty() {
        list = list.push(faint("Cada página salva vira uma linha aqui.", theme));
    }
    for log in &recent[visible] {
        list = list.push(entry(state, log, roomy, theme));
    }
    let frame = card(list, theme).width(Length::Fill);
    if area.is_some() {
        frame.height(Length::Fill).clip(true).into()
    } else {
        frame.into()
    }
}

/// Espaço entre registros.
const ENTRY_GAP: f32 = 16.0;

fn entry<'a>(
    state: &'a BookshelfState,
    log: &'a ReadingLog,
    roomy: bool,
    theme: EstudyTheme,
) -> View<'a> {
    let day = log.logged_at.date_naive();
    let weekday: String = weekday_full_pt(day.weekday()).chars().take(3).collect();
    let date = column![
        shaped_text(
            day.day().to_string(),
            theme.fs(FONT_SIZE_XL),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
        faint(weekday.to_lowercase(), theme),
    ]
    .align_x(Alignment::Center)
    .width(Length::Fixed(34.0));
    let pages = u32::try_from(log.delta_units).unwrap_or(0);
    let from = log.current_units.saturating_sub(pages);
    let (mood, line) = split_reading_comment(&log.comment);
    let mut place = format!("{from} → {}", log.current_units);
    if let Some(mood) = mood {
        place = format!("{place} · {mood}");
    }
    let Some(book) = state.books.iter().find(|b| b.id == log.book_id) else {
        return row![date, faint(format!("Livro removido · {place}"), theme)]
            .spacing(SPACE_3)
            .align_y(Alignment::Center)
            .into();
    };
    let title = short(&book.title, if roomy { 32 } else { 18 });
    let head = row![
        one_line(title, FONT_SIZE_BASE, theme),
        faint(format!("+{pages} págs"), theme),
    ]
    .spacing(SPACE_2);
    let color = theme.book_cloth(book.color_index);
    let range = (from, log.current_units);
    let mut text = column![
        head,
        span_bar(range, book.total_units, color, 6.0, theme),
        faint(place, theme),
    ]
    .spacing(SPACE_1)
    .width(Length::Fill);
    if !line.is_empty() {
        text = text.push(shaped_text(
            line,
            theme.fs(FONT_SIZE_MD),
            FONT_SERIF_ITALIC,
            theme.text_primary,
        ));
    }
    let face = cover(state, book, if roomy { 34.0 } else { 28.0 }, theme);
    row![date, face, text]
        .spacing(SPACE_3)
        .align_y(Alignment::Center)
        .into()
}

/// Alturas fixas da coluna da direita: resumo, molduras, marcas e reação.
const SIDE_FRAME: f32 = 578.0;
const RANKED: f32 = 54.0;
const MARK: f32 = 31.0;
const NARROW: f32 = 280.0;

/// Livros no ranking e marcas mostradas para caber em `room`.
fn side_counts(area: Option<Size>) -> (usize, usize) {
    let Some(area) = area else { return (5, 4) };
    // Na coluna estreita as reações quebram em duas linhas.
    let room = area.height - if area.width < NARROW { 38.0 } else { 0.0 };
    let marks = if room < 3.0_f32.mul_add(RANKED, SIDE_FRAME) {
        1
    } else {
        4
    };
    let spare = room - SIDE_FRAME + if marks == 1 { MARK * 3.0 } else { 0.0 };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let books = (spare / RANKED).clamp(1.0, 5.0) as usize;
    (books, marks)
}

fn side(
    state: &BookshelfState,
    today: NaiveDate,
    area: Option<Size>,
    theme: EstudyTheme,
) -> View<'_> {
    let (ranked, shown_marks) = side_counts(area);
    let letters = area.map_or(28, |area| if area.width < NARROW { 16 } else { 28 });
    let first = month_in_view(state, today);
    let books = month_by_book(state, first);
    let days = pages_by_day(&state.logs);
    let in_month = |day: &NaiveDate| (day.year(), day.month()) == (first.year(), first.month());
    let read_days = days.keys().filter(|day| in_month(day)).count();
    let total: u32 = books.iter().map(|(_, pages)| pages).sum();
    let ink = theme.on_accent;
    let small = |content: String| shaped_text(content, theme.fs(FONT_SIZE_SM), FONT_SANS, ink);
    let summary = spotlight(
        column![
            small("Neste mês".to_string()),
            shaped_text(
                format!("{total} páginas"),
                theme.fs(FONT_SIZE_DISPLAY * 0.86),
                FONT_SERIF_MEDIUM,
                ink,
            ),
            small(match read_days {
                1 => "1 dia de leitura".to_string(),
                n => format!("{n} dias de leitura"),
            }),
        ]
        .spacing(2.0),
        theme,
    );

    let mut ranking = column![tile_heading(
        Icon::BarChart3,
        CategoryColor::Sage,
        "O mês em livros",
        None,
        theme,
    )]
    .spacing(SPACE_3);
    let best = books.first().map_or(1, |(_, pages)| *pages);
    for (id, pages) in books.iter().take(ranked) {
        let Some(book) = state.books.iter().find(|b| b.id == *id) else {
            continue;
        };
        let color = theme.book_cloth(book.color_index);
        let text = column![
            row![
                one_line(short(&book.title, letters), FONT_SIZE_XS, theme),
                faint(pages.to_string(), theme),
            ]
            .spacing(SPACE_2),
            span_bar((0, *pages), best, color, 7.0, theme),
        ];
        ranking = ranking.push(
            row![
                cover(state, book, 28.0, theme),
                text.spacing(SPACE_1).width(Length::Fill)
            ]
            .spacing(SPACE_3)
            .align_y(Alignment::Center),
        );
    }
    if books.is_empty() {
        ranking = ranking.push(faint("Nenhuma leitura neste mês.", theme));
    }

    let mut content = column![summary, card(ranking, theme).width(Length::Fill)];
    if let Some((day, most)) = days.iter().max_by_key(|(_, pages)| **pages) {
        let (streak, record) = reading_streaks(&days, today);
        let count = u32::try_from(days.len()).unwrap_or(1).max(1);
        let average = days.values().sum::<u32>() / count;
        let title = tile_heading(Icon::Trophy, CategoryColor::Coral, "Marcas", None, theme);
        let facts = [
            fact(
                "Melhor dia",
                format!("{} · {most} págs", day_label(*day, today)),
                theme,
            ),
            fact("Sequência", days_text(streak), theme),
            fact("Recorde", days_text(record), theme),
            fact("Média por dia lido", format!("{average} págs"), theme),
        ];
        let marks = facts
            .into_iter()
            .take(shown_marks)
            .fold(column![title], iced::widget::Column::push);
        content = content.push(card(marks.spacing(SPACE_3), theme).width(Length::Fill));
    }
    content
        .push(view_mood(state, today, theme))
        .spacing(SPACE_3)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diary_pages_cover_every_entry_without_overflow() {
        let heights = [52.0, 74.0, 52.0, 96.0, 52.0, 52.0, 400.0, 52.0];
        let starts = page_starts(&heights, 200.0);
        assert_eq!(starts[0], 0);
        for (i, start) in starts.iter().enumerate() {
            let end = starts.get(i + 1).copied().unwrap_or(heights.len());
            assert!(end > *start);
            let gaps = ENTRY_GAP * f32::from(u16::try_from(end - start - 1).unwrap_or(0));
            let used = heights[*start..end].iter().sum::<f32>() + gaps;
            assert!(used <= 200.0 || end - start == 1);
        }
        assert_eq!(page_starts(&[], 200.0), vec![0]);
    }

    #[test]
    fn the_side_column_sheds_items_when_the_window_is_short() {
        assert_eq!(side_counts(None), (5, 4));
        assert_eq!(side_counts(Some(Size::new(236.0, 651.0))), (2, 1));
        assert_eq!(side_counts(Some(Size::new(320.0, 963.0))), (5, 4));
    }
}
