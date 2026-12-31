//! Tela da página do dia: calendário, folha e o que o aplicativo registrou.

use chrono::{Datelike, Duration, NaiveDate};
use estudy_domain::{EntityId, note_lines, plain_text};
use estudy_ui_kit::widgets::{card, color_dot, hairline_divider, icon_svg, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_MEDIUM,
    FONT_SANS_SEMIBOLD, FONT_SIZE_2XL, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS, INSET_BLOCK, Icon,
    RADIUS_CONTROL, SPACE_1, SPACE_2, SPACE_3, SPACE_6, action_button,
};
use iced::widget::{Column, button, column, container, row, space};
use iced::{Alignment, Border, Element, Length};

use super::state::{DaysMessage, DaysState};
use crate::shared::cards::tile_heading;
use crate::shared::page::{entry_field, thin_scroll};
use crate::shared::{month_name_pt, weekday_full_pt};

const INDEX_WIDTH: f32 = 252.0;
const SIDE_WIDTH: f32 = 330.0;
/// Abaixo desta largura os cartões do dia descem para a coluna do calendário.
const WIDE: f32 = 1080.0;
const CELL: f32 = 28.0;
const RECENT: usize = 4;
const FOUND: usize = 12;
const EXCERPT: usize = 70;

/// Página já escrita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayPage {
    /// Data da página.
    pub day: NaiveDate,
    /// Texto em Markdown.
    pub body: String,
}

/// Algo que o aplicativo registrou no dia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayFact {
    /// Minuto do dia; `None` quando só a data é conhecida.
    pub minute: Option<u32>,
    /// Cor do módulo de origem.
    pub color: CategoryColor,
    /// O que foi feito.
    pub text: String,
}

/// Anotação criada ou mudada no dia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TouchedNote {
    /// Identificador da anotação.
    pub id: EntityId,
    /// Título.
    pub title: String,
    /// Matéria a que pertence, ou `Solta`.
    pub place: String,
}

/// O que a tela precisa saber dos outros módulos.
pub struct DaysProps<'a, Message> {
    /// Estado da fatia.
    pub state: &'a DaysState,
    /// Hoje.
    pub today: NaiveDate,
    /// Dias que têm texto, do mais novo para o mais antigo.
    pub pages: Vec<DayPage>,
    /// O que aconteceu no dia aberto.
    pub facts: Vec<DayFact>,
    /// Anotações mexidas no dia aberto.
    pub touched: Vec<TouchedNote>,
    /// Texto do dia, formatado ou em escrita.
    pub body: Element<'a, Message>,
    /// Rodapé da folha.
    pub footer: Element<'a, Message>,
    /// Largura útil.
    pub content_width: f32,
}

/// Busca nos dias e volta para hoje.
pub fn view_days_actions<'a, Message: Clone + 'a>(
    state: &DaysState,
    content_width: f32,
    theme: EstudyTheme,
    map: impl Fn(DaysMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let on_query = map.clone();
    row![
        entry_field(
            "Buscar nos dias",
            &state.query,
            content_width,
            move |text| on_query(DaysMessage::QueryChanged(text)),
            map(DaysMessage::QueryChanged(state.query.clone())),
            theme,
        ),
        action_button(
            "Hoje",
            None,
            ActionKind::Secondary,
            map(DaysMessage::Today),
            theme
        ),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .into()
}

/// Corpo da aba `Dias`.
pub fn view_days<'a, Message: Clone + 'a>(
    props: DaysProps<'a, Message>,
    theme: EstudyTheme,
    map: impl Fn(DaysMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let desk = Desk {
        state: props.state,
        today: props.today,
        day: props.state.day(props.today),
        pages: &props.pages,
        theme,
        map,
    };
    let mut index = column![desk.calendar(), desk.index()].spacing(SPACE_3);
    let facts = desk.facts(&props.facts);
    let touched = desk.touched(&props.touched);
    let wide = props.content_width >= WIDE;
    let mut side = Column::new().spacing(SPACE_3);
    if wide {
        side = side.push(boxed(facts, theme)).extend(
            touched
                .into_iter()
                .map(|notes| boxed(notes, theme).into())
                .collect::<Vec<Element<'a, Message>>>(),
        );
    } else {
        index = index.push(facts).extend(touched);
    }
    let sheet = column![
        shaped_text(
            "Página do dia",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted
        ),
        shaped_text(
            long_day(desk.day, props.today),
            theme.title_size(FONT_SIZE_2XL),
            theme.title_font(),
            theme.text_primary,
        ),
        container(props.body).height(Length::Fill),
        props.footer,
    ]
    .spacing(SPACE_2);
    let book = card(
        row![
            container(thin_scroll(index, theme))
                .padding(INSET_BLOCK)
                .width(Length::Fixed(INDEX_WIDTH + SPACE_6)),
            container(space())
                .width(1.0)
                .height(Length::Fill)
                .style(move |_| theme.divider_style()),
            container(sheet)
                .padding([INSET_BLOCK, SPACE_6])
                .width(Length::Fill),
        ],
        theme,
    )
    .padding(0)
    .width(Length::Fill)
    .height(Length::Fill);
    let mut page = row![book].spacing(SPACE_3).height(Length::Fill);
    if wide {
        page = page.push(container(thin_scroll(side, theme)).width(Length::Fixed(SIDE_WIDTH)));
    }
    page.into()
}

fn boxed<'a, Message: 'a>(
    content: Element<'a, Message>,
    theme: EstudyTheme,
) -> container::Container<'a, Message> {
    card(content, theme)
        .padding(INSET_BLOCK)
        .width(Length::Fill)
}

/// `Quarta, 23 de dezembro`, com o ano só quando não é o atual.
fn long_day(day: NaiveDate, today: NaiveDate) -> String {
    let name = format!(
        "{}, {} de {}",
        weekday_full_pt(day.weekday()),
        day.day(),
        month_name_pt(day.month())
    );
    if day.year() == today.year() {
        name
    } else {
        format!("{name} de {}", day.year())
    }
}

/// Primeira linha com texto, sem as marcas.
pub(crate) fn excerpt(body: &str) -> String {
    let first = note_lines(body)
        .iter()
        .map(|line| plain_text(&line.spans))
        .find(|line| !line.trim().is_empty());
    let first = first.unwrap_or_default();
    if first.chars().count() <= EXCERPT {
        return first;
    }
    let cut: String = first.chars().take(EXCERPT - 1).collect();
    format!("{}…", cut.trim_end())
}

/// Páginas do mesmo dia do mês anterior ou do mesmo dia em outros anos.
fn same_day_before(pages: &[DayPage], day: NaiveDate) -> Vec<&DayPage> {
    let last_month = day.checked_sub_months(chrono::Months::new(1));
    pages
        .iter()
        .filter(|page| {
            let other_year = page.day.month() == day.month() && page.day.day() == day.day();
            page.day < day && (Some(page.day) == last_month || other_year)
        })
        .take(2)
        .collect()
}

struct Desk<'a, 'p, F> {
    state: &'a DaysState,
    today: NaiveDate,
    day: NaiveDate,
    pages: &'p [DayPage],
    theme: EstudyTheme,
    map: F,
}

impl<'a, Message, F> Desk<'a, '_, F>
where
    Message: Clone + 'a,
    F: Fn(DaysMessage) -> Message + Clone + 'a,
{
    fn send(&self, message: DaysMessage) -> Message {
        (self.map)(message)
    }

    fn label(&self, text: impl Into<String>) -> Element<'a, Message> {
        let theme = self.theme;
        shaped_text(
            text.into(),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        )
        .into()
    }

    fn heading(&self, text: impl Into<String>) -> Element<'a, Message> {
        let theme = self.theme;
        shaped_text(
            text.into(),
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        )
        .into()
    }

    fn calendar(&self) -> Element<'a, Message> {
        let theme = self.theme;
        let first = self.state.month(self.today);
        let mut name = month_name_pt(first.month()).to_string();
        if let Some(initial) = name.get_mut(..1) {
            initial.make_ascii_uppercase();
        }
        if first.year() != self.today.year() {
            name = format!("{name} de {}", first.year());
        }
        let arrow = |icon, message| {
            button(icon_svg(icon, 14.0, theme.text_muted))
                .on_press(self.send(message))
                .padding(SPACE_1)
                .style(move |_, status| theme.subtle_button_style(status))
        };
        let title = row![
            container(shaped_text(
                name,
                theme.heading_size(FONT_SIZE_MD),
                theme.heading_font(),
                theme.text_primary,
            ))
            .width(Length::Fill),
            arrow(Icon::ChevronLeft, DaysMessage::MonthBack),
            arrow(Icon::ChevronRight, DaysMessage::MonthForward),
        ]
        .align_y(Alignment::Center);
        let mut names = row![].spacing(SPACE_1);
        for name in ["S", "T", "Q", "Q", "S", "S", "D"] {
            names = names.push(container(self.label(name)).center_x(Length::Fill));
        }
        let mut grid = column![title, names].spacing(SPACE_1);
        let mut day = first - Duration::days(i64::from(first.weekday().num_days_from_monday()));
        while day.month() == first.month() || day < first {
            let mut week = row![].spacing(SPACE_1);
            for _ in 0..7 {
                week = week.push(self.cell(day, day.month() == first.month()));
                day += Duration::days(1);
            }
            grid = grid.push(week);
        }
        grid.into()
    }

    fn cell(&self, day: NaiveDate, in_month: bool) -> Element<'a, Message> {
        if !in_month {
            return space().width(Length::Fill).height(CELL).into();
        }
        let theme = self.theme;
        let chosen = day == self.day;
        let written = self.pages.iter().any(|page| page.day == day);
        let ink = if chosen {
            theme.on_accent
        } else if day > self.today {
            theme.text_muted
        } else {
            theme.text_primary
        };
        let font = if day == self.today {
            FONT_SANS_SEMIBOLD
        } else {
            FONT_SANS
        };
        let number = shaped_text(day.day().to_string(), theme.fs(FONT_SIZE_XS), font, ink);
        button(container(number).center_x(Length::Fill).center_y(CELL))
            .on_press(self.send(DaysMessage::Open(day)))
            .padding(0)
            .width(Length::Fill)
            .style(move |_, status| {
                let mut style = theme.subtle_button_style(status);
                if chosen {
                    style.background = Some(theme.accent.into());
                } else if written {
                    style.background = Some(theme.surface_soft.into());
                }
                style.border = Border {
                    radius: RADIUS_CONTROL.into(),
                    ..Border::default()
                };
                style
            })
            .into()
    }

    /// Lembranças do mesmo dia e os últimos dias escritos, ou o que a busca achou.
    fn index(&self) -> Element<'a, Message> {
        let query = self.state.query.trim().to_lowercase();
        let mut list = Column::new().spacing(SPACE_1);
        if !query.is_empty() {
            let found: Vec<_> = self
                .pages
                .iter()
                .filter(|page| page.body.to_lowercase().contains(&query))
                .take(FOUND)
                .collect();
            if found.is_empty() {
                return self.label("Nenhum dia com esse texto.");
            }
            list = list.push(self.heading("Encontrados"));
            return list
                .extend(found.into_iter().map(|p| self.entry(p, &query)))
                .into();
        }
        let before = same_day_before(self.pages, self.day);
        if !before.is_empty() {
            list = list.push(self.heading("Neste dia, antes"));
            list = list.extend(before.iter().map(|page| self.entry(page, "")));
        }
        let recent: Vec<_> = self
            .pages
            .iter()
            .filter(|page| page.day != self.day && !before.contains(page))
            .take(RECENT)
            .collect();
        if !recent.is_empty() {
            list = list.push(self.heading("Últimos dias"));
            list = list.extend(recent.into_iter().map(|page| self.entry(page, "")));
        }
        list.into()
    }

    fn entry(&self, page: &DayPage, query: &str) -> Element<'a, Message> {
        let theme = self.theme;
        let line = page
            .body
            .lines()
            .find(|line| !query.is_empty() && line.to_lowercase().contains(query));
        let face = column![
            shaped_text(
                self.short_day(page.day),
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_MEDIUM,
                theme.text_primary,
            ),
            self.label(excerpt(line.unwrap_or(&page.body))),
        ]
        .spacing(2.0);
        button(face)
            .on_press(self.send(DaysMessage::Open(page.day)))
            .padding([SPACE_1, SPACE_2])
            .width(Length::Fill)
            .style(move |_, status| theme.subtle_button_style(status))
            .into()
    }

    fn short_day(&self, day: NaiveDate) -> String {
        match (self.today - day).num_days() {
            0 => "Hoje".to_string(),
            1 => "Ontem".to_string(),
            2..=6 => weekday_full_pt(day.weekday()).to_string(),
            _ if day.year() == self.today.year() => {
                format!("{} de {}", day.day(), month_name_pt(day.month()))
            }
            _ => format!(
                "{} de {} de {}",
                day.day(),
                month_name_pt(day.month()),
                day.year()
            ),
        }
    }

    fn facts(&self, facts: &[DayFact]) -> Element<'a, Message> {
        let theme = self.theme;
        let mut list = column![tile_heading(
            Icon::List,
            CategoryColor::Sage,
            "O que aconteceu",
            None,
            theme
        )]
        .spacing(SPACE_2);
        if facts.is_empty() {
            let text = if self.day > self.today {
                "Esse dia ainda não chegou."
            } else {
                "O app não registrou nada nesse dia."
            };
            return list.push(self.label(text)).into();
        }
        let timed = facts.iter().any(|fact| fact.minute.is_some());
        for (index, fact) in facts.iter().enumerate() {
            if index > 0 {
                list = list.push(hairline_divider(theme));
            }
            let clock = |minute: u32| format!("{:02}:{:02}", minute / 60, minute % 60);
            let hour = timed.then(|| {
                container(shaped_text(
                    fact.minute.map_or_else(String::new, clock),
                    theme.fs(FONT_SIZE_XS),
                    FONT_MONO,
                    theme.text_muted,
                ))
                .width(Length::Fixed(theme.fs(40.0)))
                .into()
            });
            list = list.push(
                row![]
                    .extend(hour)
                    .push(color_dot(fact.color.solid(theme)))
                    .push(
                        container(shaped_text(
                            fact.text.clone(),
                            theme.fs(FONT_SIZE_SM),
                            FONT_SANS,
                            theme.text_primary,
                        ))
                        .width(Length::Fill),
                    )
                    .spacing(SPACE_2)
                    .align_y(Alignment::Center),
            );
        }
        list.into()
    }

    fn touched(&self, notes: &[TouchedNote]) -> Option<Element<'a, Message>> {
        if notes.is_empty() {
            return None;
        }
        let theme = self.theme;
        let title = if self.day == self.today {
            "Notas mexidas hoje"
        } else {
            "Notas mexidas no dia"
        };
        let mut list = column![tile_heading(
            Icon::Pencil,
            CategoryColor::Slate,
            title,
            None,
            theme
        )]
        .spacing(SPACE_1);
        for note in notes {
            let face = column![
                shaped_text(
                    note.title.clone(),
                    theme.fs(FONT_SIZE_SM),
                    FONT_SANS_MEDIUM,
                    theme.text_primary,
                ),
                self.label(note.place.clone()),
            ]
            .spacing(2.0);
            list = list.push(
                button(face)
                    .on_press(self.send(DaysMessage::OpenNote(note.id)))
                    .padding([SPACE_1, SPACE_2])
                    .width(Length::Fill)
                    .style(move |_, status| theme.subtle_button_style(status)),
            );
        }
        Some(list.into())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn page(year: i32, month: u32, day: u32) -> DayPage {
        DayPage {
            day: NaiveDate::from_ymd_opt(year, month, day).unwrap(),
            body: "texto".to_string(),
        }
    }

    #[test]
    fn memories_come_from_last_month_and_other_years() {
        let pages = [
            page(2026, 12, 22),
            page(2026, 11, 23),
            page(2026, 10, 23),
            page(2025, 12, 23),
        ];
        let day = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
        let found: Vec<_> = same_day_before(&pages, day).iter().map(|p| p.day).collect();
        assert_eq!(found, [pages[1].day, pages[3].day]);
    }

    #[test]
    fn the_excerpt_drops_the_marks_and_blank_lines() {
        assert_eq!(excerpt("\n## Dia **bom**\nresto"), "Dia bom");
        assert!(excerpt(&"palavra ".repeat(30)).ends_with('…'));
    }
}
