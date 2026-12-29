//! Aba Ritmo: em que horas, em que assuntos e em que dias o foco acontece.

use std::collections::BTreeMap;

use chrono::{Datelike, Days, NaiveDate, Timelike};
use estudy_domain::{GardenBlock, GardenStats, Species, Stage};
use estudy_ui_kit::widgets::{progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SIZE_XS, FloraMood, Icon, SPACE_1, SPACE_2,
    SPACE_3, SPACE_4, view_plant_portrait,
};
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path};
use iced::widget::{Column, Row, Space, column, container, row, text};
use iced::{Alignment, Color, Length, Point, Rectangle, Renderer, Size, Theme, border, mouse};

use super::parts::{
    View, bars, big, category_of, headed, one_line, quiet, ratio, sprite, strong, tile,
};
use super::state::{WEEKDAYS, area_of, duration, short_month, title_of};
use super::view::GardenProps;
use crate::shared::hover::icon_tile;
use crate::shared::page::thin_scroll;
use crate::shared::plants::blend;

/// Horas do mapa; o que vier antes ou depois conta na ponta.
const FIRST_HOUR: u32 = 7;
const HOURS: usize = 17;
/// Minutos num dia que enchem a escala do ano.
const FULL_DAY: u32 = 200;
/// Largura dos nomes dos dias.
const DAY_NAME: f32 = 30.0;
/// Alturas das fileiras quando a aba rola.
const STACKED_ROW: f32 = 330.0;

pub(super) fn view<'a>(
    props: &GardenProps<'a>,
    stats: &GardenStats,
    theme: EstudyTheme,
) -> View<'a> {
    let year = props.today().year();
    let blocks: Vec<&GardenBlock> = props
        .state
        .blocks
        .iter()
        .filter(|block| block.day().year() == year)
        .collect();
    if blocks.is_empty() {
        let body = quiet(
            "O ritmo aparece aqui depois do primeiro bloco de foco do ano.",
            theme,
        );
        return tile(container(body).center(Length::Fill), Length::Fill, theme).into();
    }
    let [time, count, streak, finished] = tiles(&blocks, stats, theme);
    let hours = hours_card(&blocks, theme);
    let subjects = subjects_card(props, &blocks, theme);
    let days = year_card(props, &blocks, theme);
    let most = most_planted(props, &blocks, theme);
    let best = biggest(props, &blocks, theme);
    if props.is_stacked() {
        let tall = |card| container(card).height(STACKED_ROW);
        let body = column![
            row![time, count].spacing(SPACE_3),
            row![streak, finished].spacing(SPACE_3),
            tall(hours),
            tall(subjects),
            tall(days),
            row![most, best].spacing(SPACE_3).height(STACKED_ROW),
        ]
        .spacing(SPACE_3);
        return thin_scroll(body, theme);
    }
    let share = |card, portion| container(card).width(Length::FillPortion(portion));
    column![
        row![time, count, streak, finished].spacing(SPACE_3),
        row![share(hours, 16), share(subjects, 10)]
            .spacing(SPACE_3)
            .height(Length::FillPortion(11)),
        row![
            share(days, 16),
            row![most, best]
                .spacing(SPACE_3)
                .width(Length::FillPortion(10))
        ]
        .spacing(SPACE_3)
        .height(Length::FillPortion(10)),
    ]
    .spacing(SPACE_3)
    .into()
}

fn total(blocks: &[&GardenBlock]) -> u32 {
    blocks.iter().map(|block| block.minutes).sum()
}

fn tiles<'a>(blocks: &[&GardenBlock], stats: &GardenStats, theme: EstudyTheme) -> [View<'a>; 4] {
    let minutes = total(blocks);
    let count = u32::try_from(blocks.len()).unwrap_or(u32::MAX);
    let finished = blocks.iter().filter(|block| !block.interrupted).count();
    let finished = u32::try_from(finished).unwrap_or(0);
    let days = |n: usize| {
        if n == 1 {
            "1 dia".to_string()
        } else {
            format!("{n} dias")
        }
    };
    let stat = |(icon, category), value: String, label: String| -> View<'a> {
        let body = row![
            icon_tile(icon, category, 34.0, theme),
            column![big(value, theme), quiet(label, theme)].width(Length::Fill),
        ]
        .spacing(SPACE_3)
        .align_y(Alignment::Center);
        tile(body, Length::Shrink, theme).into()
    };
    [
        stat(
            (Icon::Timer, CategoryColor::Coral),
            duration(minutes),
            "em foco este ano".to_string(),
        ),
        stat(
            (Icon::Sprout, CategoryColor::Sage),
            count.to_string(),
            format!("blocos · média de {} min", minutes / count.max(1)),
        ),
        stat(
            (Icon::Flame, CategoryColor::Ochre),
            days(stats.streak),
            format!("seguidos · recorde de {}", days(stats.best_streak)),
        ),
        stat(
            (Icon::CheckCircle2, CategoryColor::Lavender),
            format!("{}%", finished * 100 / count.max(1)),
            "dos blocos chegaram ao fim".to_string(),
        ),
    ]
}

/// Minutos por dia da semana (linha) e hora de início (coluna).
fn by_hour(blocks: &[&GardenBlock]) -> [[u32; HOURS]; 7] {
    let mut grid = [[0; HOURS]; 7];
    for block in blocks {
        let hour = block.started_at.hour().saturating_sub(FIRST_HOUR);
        let hour = usize::try_from(hour).unwrap_or(0).min(HOURS - 1);
        grid[block.day().weekday() as usize][hour] += block.minutes;
    }
    grid
}

fn hours_card<'a>(blocks: &[&GardenBlock], theme: EstudyTheme) -> View<'a> {
    let grid = by_hour(blocks);
    let top = grid.iter().flatten().copied().max().unwrap_or(0);
    let mut best = (0, 0);
    for hour in 0..HOURS {
        let sum: u32 = grid.iter().map(|day| day[hour]).sum();
        if sum > best.1 {
            best = (hour, sum);
        }
    }
    let cells = (0..HOURS)
        .flat_map(|hour| grid.iter().map(move |day| Some(level(day[hour], top))))
        .collect();
    let small = |label: String| {
        shaped_text(label, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted)
            .wrapping(text::Wrapping::None)
    };
    let mut names = Column::new().width(DAY_NAME);
    for day in WEEKDAYS {
        names = names.push(container(small(day.to_string())).center_y(Length::Fill));
    }
    let mut hours = Row::new().push(Space::new().width(DAY_NAME));
    for hour in 0..HOURS {
        let label = if hour % 2 == 0 {
            format!("{}h", hour + 7)
        } else {
            String::new()
        };
        hours = hours.push(container(small(label)).center_x(Length::Fill));
    }
    let aside = format!("mais foco por volta das {}h", best.0 + 7);
    let body = column![
        headed(
            (Icon::Clock, CategoryColor::Slate, "Seus melhores horários"),
            Some(aside),
            theme
        ),
        row![names, view_cells(cells, 4.0, theme)].height(Length::Fill),
        hours,
    ]
    .spacing(SPACE_2);
    tile(body, Length::Fill, theme).into()
}

fn subjects_card<'a>(
    props: &GardenProps<'a>,
    blocks: &[&GardenBlock],
    theme: EstudyTheme,
) -> View<'a> {
    let mut areas: BTreeMap<&str, (u32, CategoryColor)> = BTreeMap::new();
    for block in blocks {
        let color = category_of(block, props.subjects);
        areas.entry(area_of(block)).or_insert((0, color)).0 += block.minutes;
    }
    let mut areas: Vec<_> = areas.into_iter().collect();
    areas.sort_by_key(|(_, (minutes, _))| std::cmp::Reverse(*minutes));
    let top = areas.first().map_or(0, |(_, (minutes, _))| *minutes);
    let room = if props.is_small() { 5 } else { 6 };
    let gap = if props.is_small() { SPACE_2 } else { SPACE_4 };
    let mut list = Column::new().spacing(gap);
    for (name, (minutes, color)) in areas.into_iter().take(room) {
        list = list.push(
            column![
                row![strong(name, theme), Space::new().width(Length::Fill)]
                    .push(quiet(duration(minutes), theme)),
                progress_track(ratio(minutes, top), color.solid(theme), theme),
            ]
            .spacing(SPACE_1),
        );
    }
    let head = headed(
        (
            Icon::GraduationCap,
            CategoryColor::Ochre,
            "Tempo por assunto",
        ),
        None,
        theme,
    );
    tile(column![head, list].spacing(SPACE_3), Length::Fill, theme).into()
}

fn year_card<'a>(props: &GardenProps<'a>, blocks: &[&GardenBlock], theme: EstudyTheme) -> View<'a> {
    let today = props.today();
    let mut days: BTreeMap<NaiveDate, u32> = BTreeMap::new();
    let mut months = [0; 12];
    for block in blocks {
        *days.entry(block.day()).or_default() += block.minutes;
        months[block.day().month0() as usize] += block.minutes;
    }
    let small = props.is_small();
    let months: Vec<_> = (1_u32..)
        .zip(months)
        .map(|(month, minutes)| {
            let name = short_month(month);
            let label = if small {
                name.to_string()
            } else {
                format!("{name} · {}h", minutes / 60)
            };
            (label, minutes, month == today.month())
        })
        .collect();
    let room = if small { 26.0 } else { 58.0 };
    let body = column![
        headed(
            (Icon::Calendar, CategoryColor::Sage, "O ano, dia a dia"),
            None,
            theme
        ),
        view_cells(year_cells(&days, today), 3.0, theme),
        bars(&months, room, theme),
    ]
    .spacing(SPACE_2);
    tile(body, Length::Fill, theme).into()
}

/// Semanas inteiras do ano, a partir de segunda; fora do ano ou no futuro fica vazio.
fn year_cells(days: &BTreeMap<NaiveDate, u32>, today: NaiveDate) -> Vec<Option<u8>> {
    let first = today.with_ordinal(1).unwrap_or(today);
    let start = first - Days::new(u64::from(first.weekday().num_days_from_monday()));
    let cells = start.iter_days().take(53 * 7);
    cells
        .map(|day| {
            let shown = (first..=today).contains(&day);
            shown.then(|| level(days.get(&day).copied().unwrap_or(0), FULL_DAY))
        })
        .collect()
}

fn most_planted<'a>(
    props: &GardenProps<'a>,
    blocks: &[&GardenBlock],
    theme: EstudyTheme,
) -> View<'a> {
    let mut counts: BTreeMap<Species, u32> = BTreeMap::new();
    for block in blocks.iter().filter(|block| block.grew()) {
        *counts.entry(block.species).or_default() += 1;
    }
    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    let room = if props.is_small() { 4 } else { 6 };
    let mut list = Column::new().spacing(SPACE_1);
    for (species, count) in counts.into_iter().take(room) {
        list = list.push(
            row![
                sprite((species, Stage::Full), true, 32.0, theme),
                container(quiet(species.label(), theme)).width(Length::Fill),
                strong(count.to_string(), theme),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    let head = headed(
        (Icon::Sprout, CategoryColor::Sage, "Mais plantadas"),
        None,
        theme,
    );
    tile(column![head, list].spacing(SPACE_2), Length::Fill, theme).into()
}

fn biggest<'a>(props: &GardenProps<'a>, blocks: &[&GardenBlock], theme: EstudyTheme) -> View<'a> {
    let head = headed(
        (Icon::Trophy, CategoryColor::Coral, "Sua maior"),
        None,
        theme,
    );
    let mut body = column![head].spacing(SPACE_2);
    if let Some(block) = blocks.iter().max_by_key(|block| block.minutes) {
        let detail = format!(
            "{} {} · {}",
            block.day().day(),
            short_month(block.day().month()),
            title_of(block)
        );
        body = body
            .push(view_plant_portrait(
                props.light(theme),
                (block.species, block.stage()),
                FloraMood::default(),
                theme.card,
            ))
            .push(column![
                strong(
                    format!("{} de {}", block.species.label(), duration(block.minutes)),
                    theme
                ),
                one_line(
                    &detail,
                    if props.is_small() { 200.0 } else { 280.0 },
                    theme.fs(FONT_SIZE_XS),
                    theme.text_muted,
                    false
                ),
            ]);
    }
    tile(body, Length::Fill, theme).into()
}

/// Intensidade de 0 (nada) a 4.
fn level(value: u32, top: u32) -> u8 {
    if value == 0 || top == 0 {
        return 0;
    }
    u8::try_from(1 + value * 4 / (top + 1)).unwrap_or(4).min(4)
}

/// Grade de sete linhas, preenchida coluna a coluna.
#[derive(Debug, Clone, PartialEq)]
struct Cells {
    levels: Vec<Option<u8>>,
    gap: f32,
    scale: [Color; 5],
}

/// Desenho guardado e o que ele mostra.
#[derive(Default)]
struct CellsCache {
    cache: canvas::Cache,
    shown: std::cell::RefCell<Option<Cells>>,
}

fn view_cells<'a>(levels: Vec<Option<u8>>, gap: f32, theme: EstudyTheme) -> View<'a> {
    let vivid = theme.vivid();
    let tone = |amount| blend(theme.surface_soft, vivid, amount);
    Canvas::new(Cells {
        levels,
        gap,
        scale: [tone(0.0), tone(0.26), tone(0.5), tone(0.75), tone(1.0)],
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

impl<Message> canvas::Program<Message> for Cells {
    type State = CellsCache;

    #[allow(clippy::cast_precision_loss)]
    fn draw(
        &self,
        state: &CellsCache,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        if state.shown.borrow().as_ref() != Some(self) {
            state.cache.clear();
            *state.shown.borrow_mut() = Some(self.clone());
        }
        let columns = self.levels.len().div_ceil(7).max(1) as f32;
        let cell = Size::new(
            ((bounds.width + self.gap) / columns - self.gap).max(2.0),
            ((bounds.height + self.gap) / 7.0 - self.gap).max(2.0),
        );
        let radius = border::radius((cell.width.min(cell.height) * 0.28).min(5.0));
        let drawing = state
            .cache
            .draw(renderer, bounds.size(), |frame: &mut Frame| {
                for (index, level) in self.levels.iter().enumerate() {
                    let Some(level) = level else { continue };
                    let corner = Point::new(
                        (index / 7) as f32 * (cell.width + self.gap),
                        (index % 7) as f32 * (cell.height + self.gap),
                    );
                    let shape = Path::rounded_rectangle(corner, cell, radius);
                    frame.fill(&shape, self.scale[usize::from(*level)]);
                }
            });
        vec![drawing]
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn intensity_starts_at_the_first_minute_and_tops_out() {
        assert_eq!(level(0, 200), 0);
        assert_eq!(level(1, 200), 1);
        assert_eq!(level(200, 200), 4);
        assert_eq!(level(900, 200), 4);
        assert_eq!(level(0, 0), 0);
    }

    #[test]
    fn the_year_starts_on_its_own_weekday_and_stops_today() {
        // 1º de janeiro de 2026 é quinta; 23 de dezembro é o dia 357.
        let today = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
        let cells = year_cells(&BTreeMap::new(), today);
        assert_eq!(cells.iter().position(Option::is_some), Some(3));
        assert_eq!(cells.iter().flatten().count(), 357);
        assert_eq!(cells.len(), 371);
    }
}
