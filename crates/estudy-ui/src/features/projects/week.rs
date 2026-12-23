//! Visão `Semana`: pendências ao lado, hoje em destaque e o tempo livre de cada dia.

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use estudy_domain::{
    BusyBlock, CalendarEvent, DAY_WINDOW_END, DAY_WINDOW_START, RoutineKind, Task, TaskPriority,
    TaskStatus, TaskTurn, busy_blocks, classify_task_turn, free_gaps,
};
use estudy_ui_kit::widgets::{
    color_dot, dashed_frame, icon_svg, illustrated_svg_themed, progress_track, radio_check_circle,
    shaped_text, strikethrough_text,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE,
    FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS, INSET_BLOCK, INSET_CARD, INSET_CHIP, INSET_COLUMN,
    Icon, RADIUS_CARD, RADIUS_CHIP, RADIUS_CONTROL, RADIUS_PANEL, SPACE_1, SPACE_2, SPACE_3,
};
use iced::mouse::Interaction;
use iced::widget::tooltip::Position;
use iced::widget::{Space, button, column, container, mouse_area, row, scrollable, text_input};
use iced::{Alignment, Border, Color, Element, Length, Padding};

use super::deadline::{deadline_label, short_day};
use super::routine::RoutineMessage;
use super::state::{DragTarget, ProjectsMessage, ProjectsState, project_color_index};
use super::view::{turn_illustrated_icon, turn_label_color};
use crate::shared::hover::{Summary, hover_card, lift};
use crate::shared::weekday_full_pt;

/// Largura em que as sete colunas deixam de caber e passam a rolar.
const SCROLL_BELOW: f32 = 1180.0;
/// Menor janela livre que vale mostrar, em minutos.
const MIN_GAP: u16 = 30;
/// Duração de um pomodoro, usada para saber se uma tarefa cabe na janela.
const POMODORO_MINUTES: u16 = 25;

/// Prazos listados em `Prazos perto` e até quantos dias à frente.
const DEADLINES: usize = 4;
const DEADLINE_REACH: i64 = 14;
/// Itens por coluna a partir dos quais a lateral comporta todos os blocos.
const ROOMY: usize = 6;
/// Tarefas listadas em `Depois desta semana`.
const AHEAD: usize = 4;
/// Letras de um título nas colunas estreitas; o texto completo aparece no resumo.
const NARROW_TITLE: usize = 17;
/// Altura de linha padrão do Iced, em múltiplos do corpo da letra.
const LINE_HEIGHT: f32 = 1.3;

/// Dados comuns às partes da semana.
struct Week<'a, F> {
    state: &'a ProjectsState,
    events: &'a [CalendarEvent],
    today: NaiveDate,
    now_minute: u16,
    /// Quantos itens cabem em uma coluna sem rolar.
    capacity: usize,
    theme: EstudyTheme,
    map: F,
}

pub(super) fn view_week<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    events: &'a [CalendarEvent],
    now: DateTime<Utc>,
    (window_width, window_height): (f32, f32),
    theme: EstudyTheme,
    map: impl Fn(ProjectsMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let time = now.time();
    let minutes = chrono::Timelike::hour(&time) * 60 + chrono::Timelike::minute(&time);
    let week = Week {
        state,
        events,
        today: now.date_naive(),
        now_minute: u16::try_from(minutes).unwrap_or(0),
        capacity: capacity_for(window_height),
        theme,
        map,
    };

    let scrolls = window_width < SCROLL_BELOW;
    let has_today = (0..7).any(|offset| week.day(offset) == week.today);
    let mut days = row![].spacing(SPACE_2).height(Length::Fill);
    for offset in 0..7 {
        let date = week.day(offset);
        let wide = date == week.today;
        let width = if scrolls {
            Length::Fixed(if wide { 300.0 } else { 156.0 })
        } else if wide {
            Length::FillPortion(25)
        } else if offset >= 5 && has_today {
            Length::FillPortion(10)
        } else {
            Length::FillPortion(11)
        };
        days = days.push(week.day_column(date, width));
    }
    let days: Element<'a, Message> = if scrolls {
        scrollable(days)
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(6).scroller_width(6),
            ))
            .style(move |_, status| theme.subtle_scrollbar_style(status))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        days.width(Length::Fill).into()
    };

    let side_width = if window_width < 1500.0 { 210.0 } else { 252.0 };
    row![week.side_panel(side_width), days]
        .spacing(SPACE_3)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

impl<'a, Message, F> Week<'a, F>
where
    Message: Clone + 'a,
    F: Fn(ProjectsMessage) -> Message + Clone + 'a,
{
    fn day(&self, offset: i64) -> NaiveDate {
        self.state.week_start + Duration::days(offset)
    }

    fn send(&self, message: ProjectsMessage) -> Message {
        (self.map)(message)
    }

    fn side_panel(&self, width: f32) -> Element<'a, Message> {
        let tasks = self.state.filtered_tasks();
        let overdue: Vec<&Task> = tasks
            .iter()
            .copied()
            .filter(|task| task.status != TaskStatus::Done)
            .filter(|task| task.planned_day().is_some_and(|date| date < self.today))
            .collect();
        let unscheduled: Vec<&Task> = tasks
            .iter()
            .copied()
            .filter(|task| task.planned_day().is_none())
            .collect();

        let mut panel = column![].spacing(SPACE_3);
        if !overdue.is_empty() {
            panel = panel.push(self.overdue_block(&overdue));
        }
        let deadlines = self.deadlines_block();
        let crowded = deadlines.is_some() && self.capacity < ROOMY;
        if let Some(deadlines) = deadlines {
            panel = panel.push(deadlines);
        }
        panel = panel.push(self.unscheduled_block(&unscheduled));
        // Em tela baixa os prazos ocupam o lugar do resumo; as horas já estão nas colunas.
        if !crowded {
            panel = panel.push(self.week_block()).extend(self.ahead_block());
        }
        container(panel)
            .width(Length::Fixed(width))
            .height(Length::Fill)
            .into()
    }

    /// Entregas das próximas duas semanas, da mais próxima para a mais longe.
    fn deadlines_block(&self) -> Option<Element<'a, Message>> {
        let theme = self.theme;
        let mut near: Vec<(NaiveDate, &'a Task)> = self
            .state
            .filtered_tasks()
            .into_iter()
            .filter(|task| task.status != TaskStatus::Done)
            .filter_map(|task| Some((task.deadline()?, task)))
            .filter(|(day, _)| (*day - self.today).num_days() <= DEADLINE_REACH)
            .collect();
        if near.is_empty() {
            return None;
        }
        near.sort_by_key(|(day, _)| *day);
        let mut rows = column![self.block_title("Prazos perto", near.len())].spacing(SPACE_2);
        for (day, task) in near.into_iter().take(DEADLINES) {
            let tint = self.project_of(task).map_or(theme.accent, |(_, tint)| tint);
            let ink = if day <= self.today {
                CategoryColor::Terracotta.solid(theme)
            } else {
                theme.text_muted
            };
            let name = label(
                task.title.as_str(),
                theme.fs(FONT_SIZE_SM),
                theme.text_primary,
            );
            let line = row![
                color_dot(tint),
                container(name).width(Length::Fill),
                strong(short_day(day, self.today), theme.fs(FONT_SIZE_XS), ink),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center);
            rows = rows.push(
                button(line)
                    .on_press(self.send(ProjectsMessage::OpenEditTaskModal(task.id)))
                    .padding(0.0)
                    .width(Length::Fill)
                    .style(move |_, status| theme.subtle_button_style(status)),
            );
        }
        let block = container(rows)
            .padding(INSET_BLOCK)
            .width(Length::Fill)
            .style(move |_| panel_style(theme, theme.card));
        Some(block.into())
    }

    /// Aviso no dia da entrega de uma tarefa marcada para outro dia.
    fn deadline_marks(&self, date: NaiveDate) -> Vec<Element<'a, Message>> {
        let theme = self.theme;
        let ink = CategoryColor::Terracotta.solid(theme);
        let tasks = self.state.filtered_tasks().into_iter();
        tasks
            .filter(|task| task.status != TaskStatus::Done)
            .filter(|task| task.deadline() == Some(date) && task.planned_day() != Some(date))
            .map(|task| {
                let text = row![
                    icon_svg(Icon::Flag, 12.0, ink),
                    container(label(
                        format!("Prazo: {}", task.title),
                        theme.fs(FONT_SIZE_XS),
                        ink
                    ))
                    .width(Length::Fill),
                ]
                .spacing(SPACE_1);
                let face = dashed_frame(
                    container(text).padding(INSET_CHIP).width(Length::Fill),
                    CategoryColor::Terracotta.border(theme),
                    None,
                    RADIUS_CONTROL,
                );
                mouse_area(lift(face, RADIUS_CONTROL, theme))
                    .on_press(self.send(ProjectsMessage::OpenEditTaskModal(task.id)))
                    .interaction(Interaction::Pointer)
                    .into()
            })
            .collect()
    }

    /// Horas livres e ocupadas da semana exibida.
    fn week_block(&self) -> Element<'a, Message> {
        let theme = self.theme;
        let mut free = 0_u16;
        let mut busy = [0_u16; 3];
        let mut booked = 0_u16;
        for offset in 0..7 {
            let blocks = busy_blocks(self.events, self.day(offset));
            free = free.saturating_add(total_free(&blocks, DAY_WINDOW_START));
            for block in &blocks {
                if let Some(slot) = RoutineKind::ALL
                    .iter()
                    .position(|kind| block.kind == Some(*kind))
                {
                    busy[slot] = busy[slot].saturating_add(block.end - block.start);
                } else {
                    booked = booked.saturating_add(block.end - block.start);
                }
            }
        }

        let line = |name: &'static str, minutes: u16, tint: Color| {
            row![
                color_dot(tint),
                container(label(name, theme.fs(FONT_SIZE_SM), theme.text_primary))
                    .width(Length::Fill),
                strong(hours(minutes), theme.fs(FONT_SIZE_SM), theme.text_primary),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center)
        };
        let tasks: Vec<&Task> = self
            .state
            .filtered_tasks()
            .into_iter()
            .filter(|task| {
                task.planned_day()
                    .is_some_and(|date| (0..7).any(|day| date == self.day(day)))
            })
            .collect();
        let done = tasks
            .iter()
            .filter(|task| task.status == TaskStatus::Done)
            .count();
        let mut list = column![
            strong("Sua semana", theme.fs(FONT_SIZE_MD), theme.text_primary),
            label(
                format!("{done} de {} tarefas feitas", tasks.len()),
                theme.fs(FONT_SIZE_XS),
                theme.text_muted
            ),
        ]
        .spacing(SPACE_1);
        list = list.push(line("Livre", free, CategoryColor::Sage.solid(theme)));
        for (kind, minutes) in RoutineKind::ALL.into_iter().zip(busy) {
            if minutes > 0 {
                list = list.push(line(
                    kind.label(),
                    minutes,
                    category_of(Some(kind)).solid(theme),
                ));
            }
        }
        if booked > 0 {
            let tint = category_of(None).solid(theme);
            list = list.push(line("Compromissos", booked, tint));
        }
        container(list)
            .padding(INSET_BLOCK)
            .width(Length::Fill)
            .style(move |_| panel_style(theme, theme.card))
            .into()
    }

    /// Próximas tarefas com data depois da semana exibida.
    fn ahead_block(&self) -> Option<Element<'a, Message>> {
        let theme = self.theme;
        let last = self.day(6);
        let mut ahead: Vec<(NaiveDate, &'a Task)> = self
            .state
            .filtered_tasks()
            .into_iter()
            .filter(|task| task.status != TaskStatus::Done)
            .filter_map(|task| Some((task.planned_day()?, task)))
            .filter(|(date, _)| *date > last)
            .collect();
        if ahead.is_empty() {
            return None;
        }
        ahead.sort_by_key(|(date, _)| *date);
        let mut rows =
            column![self.block_title("Depois desta semana", ahead.len())].spacing(SPACE_2);
        for (date, task) in ahead.into_iter().take(AHEAD) {
            let day = container(strong(
                format!("{:02}/{:02}", date.day(), date.month()),
                theme.fs(FONT_SIZE_XS),
                theme.text_muted,
            ))
            .width(Length::Fixed(theme.fs(38.0)));
            let shown = container(label(
                task.title.as_str(),
                theme.fs(FONT_SIZE_SM),
                theme.text_primary,
            ))
            .width(Length::Fill);
            rows = rows.push(
                button(row![day, shown].spacing(SPACE_1))
                    .on_press(self.send(ProjectsMessage::OpenEditTaskModal(task.id)))
                    .padding(0.0)
                    .width(Length::Fill)
                    .style(move |_, status| theme.subtle_button_style(status)),
            );
        }
        let block = container(rows)
            .padding(INSET_BLOCK)
            .width(Length::Fill)
            .style(move |_| panel_style(theme, theme.card));
        Some(block.into())
    }

    fn block_title(&self, title: &'static str, count: usize) -> Element<'a, Message> {
        row![
            strong(title, self.theme.fs(FONT_SIZE_MD), self.theme.text_primary),
            container(label(
                count.to_string(),
                self.theme.fs(FONT_SIZE_XS),
                self.theme.text_muted
            ))
            .align_x(Alignment::End)
            .width(Length::Fill),
        ]
        .align_y(Alignment::Center)
        .into()
    }

    fn overdue_block(&self, overdue: &[&'a Task]) -> Element<'a, Message> {
        let theme = self.theme;
        let mut list = column![self.block_title("Ficou para trás", overdue.len())].spacing(SPACE_2);
        for task in overdue.iter().take(3) {
            list = list.push(self.card(task, true));
        }
        list = list.push(
            button(strong(
                "Trazer para hoje",
                self.theme.fs(FONT_SIZE_SM),
                CategoryColor::Terracotta.solid(theme),
            ))
            .on_press(self.send(ProjectsMessage::BringOverdueToToday(self.today)))
            .padding(INSET_CHIP)
            .style(move |_, status| theme.subtle_button_style(status)),
        );
        container(list)
            .padding(INSET_BLOCK)
            .width(Length::Fill)
            .style(move |_| panel_style(theme, CategoryColor::Terracotta.chip(theme)))
            .into()
    }

    fn unscheduled_block(&self, unscheduled: &[&'a Task]) -> Element<'a, Message> {
        let theme = self.theme;
        let dragging = self.state.dragging_task_id.is_some();
        let hovered = dragging && self.state.hovered_drop_target == Some(DragTarget::Unscheduled);

        let mut list = column![].spacing(SPACE_2);
        for task in unscheduled {
            list = list.push(self.card(task, true));
        }
        let hint = if dragging {
            "Solte aqui para tirar a data"
        } else {
            "+ adicionar sem dia"
        };
        list = list.push(
            button(dashed_frame(
                container(label(hint, self.theme.fs(FONT_SIZE_SM), theme.text_muted))
                    .padding(INSET_CARD)
                    .center_x(Length::Fill),
                if hovered {
                    theme.accent
                } else {
                    theme.border_subtle
                },
                hovered.then_some(theme.accent_subtle),
                RADIUS_CONTROL,
            ))
            .on_press(self.send(ProjectsMessage::OpenCreateTaskModal {
                date: None,
                turn: TaskTurn::Anytime,
            }))
            .padding(0.0)
            .width(Length::Fill)
            .style(|_, _| button::Style::default()),
        );

        // O vão da barra de rolagem sai da folga direita, para os dois lados ficarem iguais.
        let title = container(self.block_title("Sem dia", unscheduled.len()))
            .padding(Padding::ZERO.right(SPACE_3));
        // Com poucas tarefas o bloco tem a altura delas; com muitas, ocupa a sobra e rola.
        let (list, height): (Element<'a, Message>, _) = if unscheduled.len() * 2 <= self.capacity {
            let inset = Padding::ZERO.right(SPACE_3);
            (container(list).padding(inset).into(), Length::Shrink)
        } else {
            (self.scroll(list.into()), Length::Fill)
        };
        let block = container(column![title, list].spacing(SPACE_3))
            .padding(Padding::new(INSET_BLOCK).right(INSET_BLOCK - SPACE_3))
            .width(Length::Fill)
            .height(height)
            .style(move |_| panel_style(theme, theme.card));

        mouse_area(block)
            .on_enter(self.send(ProjectsMessage::HoverDropTarget(Some(
                DragTarget::Unscheduled,
            ))))
            .on_release(self.send(ProjectsMessage::DropTask))
            .into()
    }

    fn scroll(&self, content: Element<'a, Message>) -> Element<'a, Message> {
        let theme = self.theme;
        scrollable(container(content).padding(Padding::ZERO.right(SPACE_3)))
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(4).scroller_width(4),
            ))
            .style(move |_, status| theme.subtle_scrollbar_style(status))
            .height(Length::Fill)
            .into()
    }

    fn day_column(&self, date: NaiveDate, width: Length) -> Element<'a, Message> {
        let theme = self.theme;
        let is_today = date == self.today;
        let mut tasks: Vec<&Task> = self
            .state
            .filtered_tasks()
            .into_iter()
            .filter(|task| task.planned_day() == Some(date))
            .collect();
        tasks.sort_by_key(|task| {
            let turn = TaskTurn::ALL.iter().position(|turn| *turn == turn_of(task));
            (turn, task.status == TaskStatus::Done)
        });
        let blocks = busy_blocks(self.events, date);

        let dragging = self.state.dragging_task_id.is_some();
        // Com poucos itens a coluna se estica até o fim; com muitos, ela rola.
        // `Hoje` ainda leva os três períodos, a tarefa em andamento e a janela livre.
        let extra = if is_today { 4 } else { 0 };
        let marks = self.deadline_marks(date);
        let stretches =
            !dragging && tasks.len() + blocks.len() + marks.len() + extra <= self.capacity;
        let mut content = column![].spacing(SPACE_2);
        if stretches {
            content = content.height(Length::Fill);
        }
        if let Some((draft_day, draft)) = &self.state.inline_day_draft
            && *draft_day == date
        {
            content = content.push(self.draft_box(draft));
        }
        if dragging {
            for turn in TaskTurn::ALL {
                content = content.push(self.drop_slot(date, turn, &tasks));
            }
        } else if is_today {
            content = content.extend(marks);
            content = content.push(self.today_agenda(&tasks, &blocks, stretches));
        } else {
            for block in &blocks {
                content = content.push(self.busy_row(block, false));
            }
            for task in tasks {
                content = content.push(self.card(task, false));
            }
            content = content.extend(marks);
            if stretches {
                content = content.push(self.add_zone(date, TaskTurn::Anytime, Length::Fill));
            }
        }
        let content: Element<'a, Message> = if stretches {
            content.into()
        } else {
            self.scroll(content.into())
        };

        let surface = if is_today {
            theme.card
        } else {
            Color {
                a: 0.55,
                ..theme.surface_soft
            }
        };
        container(
            column![
                self.day_header(date),
                occupation_bar(&blocks, theme),
                strong(
                    self.free_label(date, &blocks),
                    self.theme.fs(FONT_SIZE_XS),
                    CategoryColor::Sage.solid(theme)
                ),
                content,
            ]
            .spacing(SPACE_2),
        )
        .padding(INSET_COLUMN)
        .width(width)
        .height(Length::Fill)
        .style(move |_| panel_style(theme, surface))
        .into()
    }

    fn day_header(&self, date: NaiveDate) -> Element<'a, Message> {
        let theme = self.theme;
        let is_today = date == self.today;
        let (name, color) = if is_today {
            ("Hoje".to_string(), CategoryColor::Terracotta.solid(theme))
        } else {
            (
                weekday_full_pt(date.weekday()).chars().take(3).collect(),
                theme.text_primary,
            )
        };
        row![
            strong(name, self.theme.fs(FONT_SIZE_MD), color),
            label(
                format!("{:02}", date.day()),
                self.theme.fs(FONT_SIZE_SM),
                theme.text_muted
            ),
            container(
                button(icon_svg(Icon::Plus, 14.0, theme.text_muted))
                    .on_press(self.send(ProjectsMessage::OpenInlineDayDraft(date)))
                    .padding(2.0)
                    .style(move |_, status| theme.subtle_button_style(status))
            )
            .align_x(Alignment::End)
            .width(Length::Fill),
        ]
        .spacing(SPACE_1)
        .align_y(Alignment::Center)
        .into()
    }

    fn free_label(&self, date: NaiveDate, blocks: &[BusyBlock]) -> String {
        let from = if date == self.today {
            self.now_minute.clamp(DAY_WINDOW_START, DAY_WINDOW_END)
        } else {
            DAY_WINDOW_START
        };
        let free = total_free(blocks, from);
        let suffix = if date == self.today {
            "livres ainda hoje"
        } else {
            "livres"
        };
        format!("{} {suffix}", hours(free))
    }

    /// Tarefa em andamento, depois manhã, tarde e noite com rotina e janelas livres.
    fn today_agenda(
        &self,
        tasks: &[&'a Task],
        blocks: &[BusyBlock],
        stretches: bool,
    ) -> Element<'a, Message> {
        let mut agenda = column![].spacing(SPACE_2);
        if stretches {
            agenda = agenda.height(Length::Fill);
        }
        let current = tasks
            .iter()
            .find(|task| task.status == TaskStatus::InProgress);
        if let Some(task) = current {
            agenda = agenda.push(self.now_card(task));
        }
        // A tarefa em destaque não se repete na lista do período.
        let tasks: Vec<&'a Task> = tasks
            .iter()
            .copied()
            .filter(|task| current.is_none_or(|now| now.id != task.id))
            .collect();
        for task in tasks
            .iter()
            .filter(|task| turn_of(task) == TaskTurn::Anytime)
        {
            agenda = agenda.push(self.card(task, true));
        }

        let from = self.now_minute.clamp(DAY_WINDOW_START, DAY_WINDOW_END);
        let gaps: Vec<(u16, u16)> = free_gaps(blocks, from, DAY_WINDOW_END)
            .into_iter()
            .filter(|(start, end)| end - start >= MIN_GAP)
            .collect();
        let suggestion = gaps
            .first()
            .and_then(|(start, end)| suggest(self.state, self.today, end - start));

        for turn in [TaskTurn::Morning, TaskTurn::Afternoon, TaskTurn::Evening] {
            let mut section = column![
                row![
                    illustrated_svg_themed(turn_illustrated_icon(turn), 14.0, self.theme),
                    strong(
                        turn.label(),
                        self.theme.fs(FONT_SIZE_XS),
                        turn_label_color(turn, self.theme)
                    ),
                ]
                .spacing(SPACE_1)
                .align_y(Alignment::Center)
            ]
            .spacing(SPACE_2);
            for block in blocks.iter().filter(|block| turn_at(block.start) == turn) {
                section = section.push(self.busy_row(block, true));
            }
            for task in tasks.iter().filter(|task| turn_of(task) == turn) {
                section = section.push(self.card(task, true));
            }
            for (start, end) in gaps.iter().filter(|(start, _)| turn_at(*start) == turn) {
                let first = gaps.first() == Some(&(*start, *end));
                let fits = suggestion.filter(|_| first);
                section = section.push(self.free_row(*start, *end, fits));
            }
            let empty = !blocks.iter().any(|block| turn_at(block.start) == turn)
                && !tasks.iter().any(|task| turn_of(task) == turn)
                && !gaps.iter().any(|(start, _)| turn_at(*start) == turn);
            // Só o último período estica; os outros ficam do tamanho do conteúdo.
            if stretches && turn == TaskTurn::Evening {
                section = section
                    .push(self.add_zone(self.today, turn, Length::Fill))
                    .height(Length::Fill);
            } else if empty {
                section = section.push(self.add_zone(self.today, turn, Length::Fixed(30.0)));
            }
            agenda = agenda.push(section);
        }
        agenda.into()
    }

    fn now_card(&self, task: &'a Task) -> Element<'a, Message> {
        let theme = self.theme;
        let (done, total) = task.checklist_progress();
        let detail = if total > 0 {
            format!("Fazendo · {done} de {total} passos")
        } else {
            "Fazendo agora".to_string()
        };
        let body = row![
            column![
                strong(
                    task.title.as_str(),
                    self.theme.fs(FONT_SIZE_BASE),
                    theme.on_accent
                ),
                label(detail, self.theme.fs(FONT_SIZE_XS), theme.on_accent),
            ]
            .width(Length::Fill),
            button(strong("Focar", self.theme.fs(FONT_SIZE_SM), theme.accent))
                .on_press(self.send(ProjectsMessage::StartFocusForTask(task.id)))
                .padding(INSET_CHIP)
                .style(move |_, status| theme.pill_button_style(false, status)),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
        container(body)
            .padding(SPACE_3)
            .width(Length::Fill)
            .style(move |_| panel_style(theme, theme.accent))
            .into()
    }

    fn busy_row(&self, block: &BusyBlock, wide: bool) -> Element<'a, Message> {
        let theme = self.theme;
        let category = category_of(block.kind);
        let range = format!("{} – {}", clock(block.start), clock(block.end));
        // Na coluna estreita o horário vai encurtado, para caber sem quebrar.
        let shown = if wide {
            range.clone()
        } else {
            format!("{}–{}", short_clock(block.start), short_clock(block.end))
        };
        let title = if wide {
            block.title.clone()
        } else {
            shorten(&block.title, NARROW_TITLE)
        };
        let name = strong(title, theme.fs(FONT_SIZE_XS), category.solid(theme));
        let time = label(shown, theme.fs(FONT_SIZE_XS), category.solid(theme));
        let lines: Element<'a, Message> = if wide {
            row![container(name).width(Length::Fill), time]
                .spacing(SPACE_2)
                .into()
        } else {
            column![name, time].width(Length::Fill).into()
        };
        // Na coluna estreita todo bloco tem a mesma altura: duas linhas de nome e o horário.
        let height = if wide {
            Length::Shrink
        } else {
            let text_lines = (theme.fs(FONT_SIZE_XS) * LINE_HEIGHT).ceil() * 3.0;
            Length::Fixed(text_lines + 2.0 * INSET_CHIP[0])
        };
        let face = container(lines)
            .padding(INSET_CHIP)
            .width(Length::Fill)
            .height(height)
            .clip(true)
            .style(move |_| chip_style(category.chip(theme)));

        let routine = block.kind.is_some();
        let mut target = mouse_area(lift(face, RADIUS_CHIP, theme));
        if routine {
            target = target
                .on_press(self.send(ProjectsMessage::Routine(RoutineMessage::Open)))
                .interaction(Interaction::Pointer);
        }
        let summary = Summary {
            icon: Icon::Clock,
            category,
            title: block.title.clone(),
            rows: vec![
                (Icon::Clock, range),
                (
                    Icon::Timer,
                    format!("{} ocupadas", hours(block.end - block.start)),
                ),
            ],
            progress: None,
            hint: if routine {
                "Clique para abrir Minha rotina"
            } else {
                "Compromisso da Agenda"
            },
        };
        hover_card(target, summary, Position::Right, theme)
    }

    fn free_row(&self, start: u16, end: u16, fits: Option<&'a Task>) -> Element<'a, Message> {
        let theme = self.theme;
        let mut message = format!("Livre {} a partir das {}", hours(end - start), clock(start));
        if let Some(task) = fits {
            message = format!("{message} · cabe “{}”", task.title);
        }
        let face = dashed_frame(
            container(label(
                message,
                theme.fs(FONT_SIZE_XS),
                CategoryColor::Sage.solid(theme),
            ))
            .padding(INSET_CHIP)
            .width(Length::Fill),
            CategoryColor::Sage.border(theme),
            None,
            RADIUS_CONTROL,
        );
        mouse_area(lift(face, RADIUS_CONTROL, theme))
            .on_press(self.send(ProjectsMessage::OpenCreateTaskModal {
                date: Some(self.today),
                turn: turn_at(start),
            }))
            .interaction(Interaction::Pointer)
            .into()
    }

    /// Ocupa o que sobra da coluna; o convite para adicionar aparece sob o ponteiro.
    fn add_zone(&self, date: NaiveDate, turn: TaskTurn, height: Length) -> Element<'a, Message> {
        let theme = self.theme;
        let idle = container(Space::new()).width(Length::Fill).height(height);
        let invite = container(label(
            "+ adicionar",
            theme.fs(FONT_SIZE_XS),
            theme.text_muted,
        ))
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(move |_| container::Style {
            border: Border {
                color: theme.accent,
                width: 1.0,
                radius: RADIUS_CONTROL.into(),
            },
            ..container::Style::default()
        });
        mouse_area(iced::widget::hover(idle, invite))
            .on_press(self.send(ProjectsMessage::OpenCreateTaskModal {
                date: Some(date),
                turn,
            }))
            .interaction(Interaction::Pointer)
            .into()
    }

    /// Cartão da semana: faixa do projeto, título e, se `detailed`, uma linha de apoio.
    fn card(&self, task: &'a Task, detailed: bool) -> Element<'a, Message> {
        let theme = self.theme;
        let done = task.status == TaskStatus::Done;
        let dragged = self.state.dragging_task_id == Some(task.id);
        let size = theme.fs(if detailed { FONT_SIZE_SM } else { FONT_SIZE_XS });
        let shown = if detailed {
            task.title.clone()
        } else {
            shorten(&task.title, NARROW_TITLE)
        };
        let title: Element<'a, Message> = if done {
            strikethrough_text(shown.clone(), size, FONT_SANS_MEDIUM, theme.text_muted)
        } else {
            shaped_text(shown.clone(), size, FONT_SANS_MEDIUM, theme.text_primary).into()
        };

        let mut text = column![
            button(title)
                .on_press(self.send(ProjectsMessage::OpenEditTaskModal(task.id)))
                .padding(0.0)
                .width(Length::Fill)
                .style(|_, _| button::Style::default())
        ]
        .spacing(2.0)
        .width(Length::Fill);
        if let Some((due, close)) = deadline_label(task, self.today) {
            let ink = if close {
                CategoryColor::Terracotta.solid(theme)
            } else {
                theme.text_muted
            };
            text = text.push(label(due, theme.fs(FONT_SIZE_XS), ink));
        }
        let detail = self.detail_of(task);
        if detailed && !detail.is_empty() {
            text = text.push(label(detail, self.theme.fs(FONT_SIZE_XS), theme.text_muted));
        }

        let mut body = row![
            radio_check_circle(
                done,
                CategoryColor::Sage.solid(theme),
                18.0,
                self.send(ProjectsMessage::ToggleTaskDone(task.id)),
                theme,
            ),
            text,
        ]
        .spacing(SPACE_1)
        .align_y(Alignment::Start);
        if detailed && !done {
            body = body.push(
                button(icon_svg(Icon::Play, 12.0, theme.accent))
                    .on_press(self.send(ProjectsMessage::StartFocusForTask(task.id)))
                    .padding(3.0)
                    .style(move |_, status| theme.subtle_button_style(status)),
            );
        }

        let stripe_color = self
            .project_of(task)
            .map_or(theme.border_subtle, |(_, tint)| tint);
        let stripe = container(Space::new())
            .width(Length::Fill)
            .height(Length::Fixed(3.0))
            .style(move |_| chip_style(stripe_color));
        let alpha = if dragged || done { 0.6 } else { 1.0 };
        let surface = container(column![stripe, body].spacing(SPACE_2))
            .padding(INSET_CARD)
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(
                    Color {
                        a: alpha,
                        ..theme.card
                    }
                    .into(),
                ),
                border: Border {
                    color: if dragged {
                        theme.accent
                    } else {
                        theme.border_subtle
                    },
                    width: 1.0,
                    radius: RADIUS_CONTROL.into(),
                },
                ..container::Style::default()
            });

        let target = mouse_area(lift(surface, RADIUS_CONTROL, theme))
            .on_press(self.send(ProjectsMessage::PointerDownTask(task.id)))
            .on_release(self.send(ProjectsMessage::DropTask))
            .on_right_press(self.send(ProjectsMessage::OpenContextMenu(task.id)));
        if self.state.dragging_task_id.is_some() {
            return target.into();
        }
        hover_card(target, self.summary_of(task), self.side_of(task), theme)
    }

    /// Lado do resumo: nas últimas colunas ele abre para a esquerda.
    fn side_of(&self, task: &Task) -> Position {
        let late = task
            .planned_day()
            .is_some_and(|date| date >= self.day(4) && date <= self.day(6));
        if late {
            Position::Left
        } else {
            Position::Right
        }
    }

    fn summary_of(&self, task: &Task) -> Summary {
        let when = task.planned_day().map_or_else(
            || "Sem dia".to_string(),
            |date| {
                let day = format!("{:02}/{:02}", date.day(), date.month());
                match turn_of(task) {
                    TaskTurn::Anytime => day,
                    turn => format!("{day} · {}", turn.label()),
                }
            },
        );
        let project = self
            .project_of(task)
            .map_or_else(String::new, |(name, _)| name.to_string());
        let (done, total) = task.checklist_progress();
        let steps = if total > 0 {
            format!("{done} de {total} passos")
        } else {
            String::new()
        };
        let pomodoros = u16::try_from(task.estimated_pomos.max(1)).unwrap_or(1);
        Summary {
            icon: Icon::CheckSquare,
            category: CategoryColor::Terracotta,
            title: task.title.clone(),
            rows: vec![
                (Icon::Calendar, when),
                (
                    Icon::Flag,
                    deadline_label(task, self.today).map_or_else(String::new, |(due, _)| due),
                ),
                (Icon::FolderKanban, project),
                (Icon::Check, steps),
                (
                    Icon::Clock,
                    format!("cerca de {}", hours(pomodoros * POMODORO_MINUTES)),
                ),
            ],
            progress: (total > 0).then(|| {
                f32::from(u16::try_from(done).unwrap_or(0))
                    / f32::from(u16::try_from(total).unwrap_or(1))
            }),
            hint: "Clique no título para editar · arraste para mover",
        }
    }

    fn project_of(&self, task: &Task) -> Option<(&'a str, Color)> {
        let id = task.project_links.first()?.project_id;
        let (index, project) = self
            .state
            .projects
            .iter()
            .enumerate()
            .find(|(_, project)| project.id == id)?;
        let color = CategoryColor::from_index(project_color_index(&project.color_token, index));
        Some((project.title.as_str(), color.solid(self.theme)))
    }

    fn detail_of(&self, task: &Task) -> String {
        let mut parts = Vec::new();
        let (done, total) = task.checklist_progress();
        if total > 0 {
            parts.push(format!("{done}/{total}"));
        }
        if matches!(task.priority, TaskPriority::High | TaskPriority::Urgent) {
            parts.push("alta".to_string());
        }
        if let Some((name, _)) = self.project_of(task) {
            parts.push(name.to_string());
        }
        parts.join(" · ")
    }

    fn draft_box(&self, draft: &'a str) -> Element<'a, Message> {
        let theme = self.theme;
        let map = self.map.clone();
        row![
            text_input("Nova tarefa… (Enter)", draft)
                .on_input(move |typed| map(ProjectsMessage::InlineDayDraftChanged(typed)))
                .on_submit(self.send(ProjectsMessage::SubmitInlineDayDraft))
                .padding(INSET_CHIP)
                .size(theme.fs(FONT_SIZE_SM))
                .style(move |_, status| theme.soft_input_style(status)),
            button(icon_svg(Icon::X, 12.0, theme.text_muted))
                .on_press(self.send(ProjectsMessage::CloseInlineDayDraft))
                .padding(3.0)
                .style(move |_, status| theme.subtle_button_style(status)),
        ]
        .spacing(SPACE_1)
        .align_y(Alignment::Center)
        .into()
    }

    fn drop_slot(
        &self,
        date: NaiveDate,
        turn: TaskTurn,
        tasks: &[&'a Task],
    ) -> Element<'a, Message> {
        let theme = self.theme;
        let target = DragTarget::DayTurn { date, turn };
        let hovered = self.state.hovered_drop_target == Some(target);
        let mut slot = column![strong(
            turn.label(),
            self.theme.fs(FONT_SIZE_XS),
            turn_label_color(turn, theme)
        )]
        .spacing(SPACE_1);
        for task in tasks.iter().filter(|task| turn_of(task) == turn) {
            slot = slot.push(self.card(task, false));
        }
        let framed = dashed_frame(
            container(slot).padding(SPACE_2).width(Length::Fill),
            if hovered {
                theme.accent
            } else {
                theme.border_subtle
            },
            hovered.then_some(theme.accent_subtle),
            RADIUS_PANEL,
        );
        mouse_area(framed)
            .on_enter(self.send(ProjectsMessage::HoverDropTarget(Some(target))))
            .on_release(self.send(ProjectsMessage::DropTask))
            .into()
    }
}

pub(super) fn label<'a, Message: 'a>(
    content: impl Into<String>,
    size: f32,
    color: Color,
) -> Element<'a, Message> {
    shaped_text(content.into(), size, FONT_SANS, color).into()
}

pub(super) fn strong<'a, Message: 'a>(
    content: impl Into<String>,
    size: f32,
    color: Color,
) -> Element<'a, Message> {
    shaped_text(content.into(), size, FONT_SANS_SEMIBOLD, color).into()
}

/// Acesso à rotina, ao lado dos filtros; as cores são explicadas em `Sua semana`.
pub(super) fn view_routine_button<'a, Message: Clone + 'a>(
    theme: EstudyTheme,
    map: &impl Fn(ProjectsMessage) -> Message,
) -> Element<'a, Message> {
    button(shaped_text(
        "Minha rotina",
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_SEMIBOLD,
        theme.text_primary,
    ))
    .on_press(map(ProjectsMessage::Routine(RoutineMessage::Open)))
    .padding(INSET_CHIP)
    .style(move |_, status| theme.pill_button_style(false, status))
    .into()
}

/// Itens que cabem na coluna: desconta cabeçalhos e considera a altura média de um cartão.
fn capacity_for(window_height: f32) -> usize {
    let mut capacity = 0;
    let mut used = 420.0;
    while used + 72.0 <= window_height {
        used += 72.0;
        capacity += 1;
    }
    capacity
}

pub(super) fn total_free(blocks: &[BusyBlock], from: u16) -> u16 {
    free_gaps(blocks, from, DAY_WINDOW_END)
        .iter()
        .map(|(start, end)| end - start)
        .sum()
}

/// Barra das 07:00 às 23:00 com os trechos ocupados.
pub(super) fn occupation_bar<'a, Message: 'a>(
    blocks: &[BusyBlock],
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let segment = |minutes: u16, color: Color| {
        container(Space::new())
            .width(Length::FillPortion(minutes))
            .height(Length::Fixed(7.0))
            .style(move |_| chip_style(color))
    };
    let free = CategoryColor::Sage.chip(theme);
    let mut bar = row![].width(Length::Fill);
    let mut cursor = DAY_WINDOW_START;
    for block in blocks {
        let start = block.start.clamp(cursor, DAY_WINDOW_END);
        let end = block.end.clamp(start, DAY_WINDOW_END);
        if start > cursor {
            bar = bar.push(segment(start - cursor, free));
        }
        if end > start {
            bar = bar.push(segment(end - start, category_of(block.kind).solid(theme)));
        }
        cursor = end;
    }
    if DAY_WINDOW_END > cursor {
        bar = bar.push(segment(DAY_WINDOW_END - cursor, free));
    }
    bar.into()
}

/// Barra curta de andamento usada nos chips de projeto.
pub(super) fn mini_progress<'a, Message: 'a>(
    ratio: f32,
    tint: Color,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    container(progress_track(ratio, tint, theme))
        .width(Length::Fixed(44.0))
        .into()
}

/// Primeira tarefa aberta, de hoje ou sem dia, cujos pomodoros cabem em `minutes`.
fn suggest(state: &ProjectsState, today: NaiveDate, minutes: u16) -> Option<&Task> {
    state
        .filtered_tasks()
        .into_iter()
        .filter(|task| task.status == TaskStatus::Todo)
        .filter(|task| task.planned_day().is_none_or(|date| date <= today))
        .filter(|task| {
            let pomodoros = u16::try_from(task.estimated_pomos.max(1)).unwrap_or(u16::MAX);
            pomodoros.saturating_mul(POMODORO_MINUTES) <= minutes
        })
        .max_by_key(|task| matches!(task.priority, TaskPriority::High | TaskPriority::Urgent))
}

fn turn_of(task: &Task) -> TaskTurn {
    classify_task_turn(task.planned_stamp(), None, task.priority)
}

const fn turn_at(minute: u16) -> TaskTurn {
    if minute < 12 * 60 {
        TaskTurn::Morning
    } else if minute < 18 * 60 {
        TaskTurn::Afternoon
    } else {
        TaskTurn::Evening
    }
}

pub(super) const fn category_of(kind: Option<RoutineKind>) -> CategoryColor {
    match kind {
        Some(RoutineKind::College) => CategoryColor::Lavender,
        Some(RoutineKind::Work) => CategoryColor::Slate,
        Some(RoutineKind::Study) => CategoryColor::Ochre,
        None => CategoryColor::Coral,
    }
}

/// `150` vira `2h30`.
pub(super) fn hours(minutes: u16) -> String {
    match (minutes / 60, minutes % 60) {
        (0, rest) => format!("{rest}min"),
        (hour, 0) => format!("{hour}h"),
        (hour, rest) => format!("{hour}h{rest:02}"),
    }
}

pub(super) fn clock(minute: u16) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

/// `540` vira `9h`; `570`, `9h30`.
pub(super) fn short_clock(minute: u16) -> String {
    match (minute / 60, minute % 60) {
        (hour, 0) => format!("{hour}h"),
        (hour, rest) => format!("{hour}h{rest:02}"),
    }
}

pub(super) fn shorten(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let head: String = text.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{}…", head.trim_end())
}

pub(super) fn panel_style(theme: EstudyTheme, background: Color) -> container::Style {
    container::Style {
        background: Some(background.into()),
        border: Border {
            radius: RADIUS_CARD.into(),
            ..Border::default()
        },
        shadow: if background == theme.card {
            theme.card_style().shadow
        } else {
            iced::Shadow::default()
        },
        ..container::Style::default()
    }
}

pub(super) fn chip_style(background: Color) -> container::Style {
    container::Style {
        background: Some(background.into()),
        border: Border {
            radius: RADIUS_CHIP.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_durations_and_times_for_the_day_column() {
        assert_eq!(
            (hours(45), hours(120), hours(150), clock(810)),
            (
                "45min".to_string(),
                "2h".to_string(),
                "2h30".to_string(),
                "13:30".to_string()
            )
        );
        assert_eq!(
            (short_clock(540), short_clock(570)),
            ("9h".into(), "9h30".into())
        );
    }

    #[test]
    fn shortens_titles_for_narrow_columns() {
        assert_eq!(
            shorten("Lista 3 de Cálculo Vetorial", 20),
            "Lista 3 de Cálculo…"
        );
    }
}
