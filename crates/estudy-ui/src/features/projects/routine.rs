//! `Rotina`: a semana que se repete, editada na própria grade.

use chrono::{DateTime, NaiveDate, Utc};
use estudy_domain::{
    CalendarEvent, DAY_WINDOW_START, EntityId, RoutineBlock, RoutineChange, RoutineKind, fit_block,
    monday_of, routine_blocks, routine_day,
};
use estudy_ui_kit::widgets::{color_dot, hairline_divider, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SIZE_BASE, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS, INSET_BLOCK, INSET_CHIP, Icon,
    SPACE_1, SPACE_2, SPACE_3, action_button,
};
use iced::widget::{button, canvas, column, container, row, text_input};
use iced::{Alignment, Element, Length};

use super::routine_grid::RoutineGrid;
use super::state::{ProjectsMessage, ProjectsState, TasksViewMode};
use super::week::{category_of, clock, hours, label, panel_style, strong, total_free};
use crate::shared::hover::icon_tile;
use crate::shared::page::thin_scroll;

const WEEKDAY_INITIALS: [&str; 7] = ["S", "T", "Q", "Q", "S", "S", "D"];
const SIDE_WIDTH: f32 = 300.0;
const TILE: f32 = 30.0;
/// Largura do campo de hora e duração do bloco criado pelo botão.
const HOUR_FIELD: f32 = 72.0;
const NEW_BLOCK: u16 = 60;
/// O botão procura o primeiro espaço a partir das 9h.
const NEW_BLOCK_FROM: u16 = 9 * 60;

/// Bloco escolhido e os textos em digitação.
#[derive(Debug, Clone, Default)]
pub struct RoutineEditor {
    /// Um dos eventos do bloco escolhido.
    selected: Option<EntityId>,
    title: String,
    start: String,
    end: String,
    notice: Option<&'static str>,
}

/// Ações da aba `Rotina`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoutineMessage {
    /// Abre a aba, escolhendo o bloco com este nome.
    Open(Option<String>),
    /// Escolhe o bloco dono do evento, ou nenhum.
    Select(Option<EntityId>),
    /// Cria um bloco no trecho desenhado.
    Draw {
        /// Dia da semana (`0` = segunda).
        day: usize,
        /// Minuto inicial.
        start: u16,
        /// Minuto final.
        end: u16,
    },
    /// Muda o horário do bloco dono do evento.
    Span {
        /// Um dos eventos do bloco.
        id: EntityId,
        /// Minuto inicial.
        start: u16,
        /// Minuto final.
        end: u16,
    },
    /// Cria um bloco de uma hora no primeiro espaço livre.
    Add,
    /// Nome do bloco.
    Title(String),
    /// Faculdade, trabalho, estudo ou exercício.
    Kind(RoutineKind),
    /// Marca ou desmarca um dia (`0` = segunda).
    ToggleDay(usize),
    /// Hora de início em digitação.
    Start(String),
    /// Hora de fim em digitação.
    End(String),
    /// Vale o que está escrito nos campos de hora.
    CommitHours,
    /// Define se dá para estudar durante o bloco.
    SetOpen(bool),
    /// Deixa o bloco de fora desta semana, ou volta atrás.
    ToggleSkip,
    /// Apaga o bloco.
    Delete,
}

impl ProjectsState {
    /// Aplica a ação e devolve o que precisa mudar na Agenda.
    pub fn change_routine(
        &mut self,
        message: RoutineMessage,
        events: &[CalendarEvent],
        now: DateTime<Utc>,
    ) -> RoutineChange {
        let blocks = routine_blocks(events);
        let monday = monday_of(now.date_naive());
        if let RoutineMessage::Open(title) = message {
            self.view_mode = TasksViewMode::Routine;
            self.context_menu = None;
            let named = |block: &&RoutineBlock| Some(&block.title) == title.as_ref();
            let block = blocks.iter().find(named);
            if block.is_some() || self.routine.chosen(&blocks).is_none() {
                self.routine.select(block.or_else(|| blocks.first()));
            }
            return RoutineChange::default();
        }
        self.routine.apply(message, &blocks, events, (monday, now))
    }
}

impl RoutineEditor {
    fn chosen<'b>(&self, blocks: &'b [RoutineBlock]) -> Option<&'b RoutineBlock> {
        let id = self.selected?;
        blocks.iter().find(|block| block.owns(id))
    }

    /// Escolhe o bloco e passa os dados dele para os campos.
    fn select(&mut self, block: Option<&RoutineBlock>) {
        *self = block.map_or_else(Self::default, |block| Self {
            selected: block.id(),
            title: block.title.clone(),
            start: clock(block.start),
            end: clock(block.end),
            notice: None,
        });
    }

    fn apply(
        &mut self,
        message: RoutineMessage,
        blocks: &[RoutineBlock],
        events: &[CalendarEvent],
        (monday, now): (NaiveDate, DateTime<Utc>),
    ) -> RoutineChange {
        self.notice = None;
        let fresh = match message {
            RoutineMessage::Select(id) => {
                let owner = |block: &&RoutineBlock| id.is_some_and(|id| block.owns(id));
                self.select(blocks.iter().find(owner));
                return RoutineChange::default();
            }
            RoutineMessage::Draw { day, start, end } => {
                Some(RoutineBlock::new(RoutineKind::Study, day, start, end))
            }
            RoutineMessage::Add => Some(first_room(blocks)),
            RoutineMessage::Span { id, .. } => blocks.iter().find(|block| block.owns(id)).cloned(),
            _ => self.chosen(blocks).cloned(),
        };
        let Some(mut block) = fresh else {
            return RoutineChange::default();
        };
        if message == RoutineMessage::Delete {
            self.select(None);
            return RoutineChange {
                save: Vec::new(),
                remove: block.ids().collect(),
            };
        }
        // Enquanto o texto está pela metade, a Agenda continua com o valor anterior.
        if !self.edit(&mut block, message, monday) {
            return RoutineChange::default();
        }
        let change = block.change(events, monday, now);
        self.selected = change.save.first().map(|event| event.id);
        change
    }

    /// Passa a ação para o bloco. Devolve `false` quando ainda não há o que gravar.
    fn edit(
        &mut self,
        block: &mut RoutineBlock,
        message: RoutineMessage,
        monday: NaiveDate,
    ) -> bool {
        match message {
            RoutineMessage::Draw { .. } | RoutineMessage::Add => self.select(Some(block)),
            RoutineMessage::Span { start, end, .. } => {
                (block.start, block.end) = (start, end);
                self.select(Some(block));
            }
            RoutineMessage::Title(title) => {
                self.title = title;
                match self.title.trim() {
                    "" => return false,
                    title => block.title = title.to_string(),
                }
            }
            RoutineMessage::Kind(kind) => {
                // O nome padrão acompanha o tipo; um nome escrito à mão fica.
                if block.title == block.kind.label() {
                    block.title = kind.label().to_string();
                    self.title.clone_from(&block.title);
                }
                block.kind = kind;
            }
            RoutineMessage::ToggleDay(day) => {
                let Some(selected) = block.weekdays.get_mut(day) else {
                    return false;
                };
                *selected = !*selected;
                if !block.weekdays.contains(&true) {
                    self.notice = Some("O bloco precisa de um dia. Para tirar todos, apague.");
                    return false;
                }
            }
            RoutineMessage::Start(start) => {
                self.start = start;
                return written_in_full(&self.start) && self.commit_hours(block);
            }
            RoutineMessage::End(end) => {
                self.end = end;
                return written_in_full(&self.end) && self.commit_hours(block);
            }
            RoutineMessage::CommitHours => {
                let valid = self.commit_hours(block);
                if valid {
                    (self.start, self.end) = (clock(block.start), clock(block.end));
                }
                return valid;
            }
            RoutineMessage::SetOpen(open) => block.open = open,
            RoutineMessage::ToggleSkip => block.toggle_skip(monday),
            RoutineMessage::Open(_) | RoutineMessage::Select(_) | RoutineMessage::Delete => {
                return false;
            }
        }
        true
    }

    fn commit_hours(&mut self, block: &mut RoutineBlock) -> bool {
        let (Some(start), Some(end)) = (parse_time(&self.start), parse_time(&self.end)) else {
            self.notice = Some("Use horários como 08:00 ou 13h30.");
            return false;
        };
        if end <= start {
            self.notice = Some("O fim precisa ser depois do início.");
            return false;
        }
        (block.start, block.end) = (start, end);
        true
    }
}

/// Uma hora de estudo no primeiro dia com espaço, a partir das 9h.
fn first_room(blocks: &[RoutineBlock]) -> RoutineBlock {
    let room = (0..7).find_map(|day| {
        let busy = routine_day(blocks, day);
        fit_block(&busy, NEW_BLOCK_FROM, NEW_BLOCK).map(|span| (day, span))
    });
    let (day, (start, end)) = room.unwrap_or((0, (NEW_BLOCK_FROM, NEW_BLOCK_FROM + NEW_BLOCK)));
    RoutineBlock::new(RoutineKind::Study, day, start, end)
}

/// Aceita `8`, `8:30`, `08h` e `13h30`, em minutos do dia.
fn parse_time(raw: &str) -> Option<u16> {
    let clean = raw.trim().replace(['h', 'H'], ":");
    let (hour, minute) = clean.split_once(':').unwrap_or((&clean, ""));
    let minute = if minute.is_empty() { "0" } else { minute };
    let (hour, minute): (u16, u16) = (hour.parse().ok()?, minute.parse().ok()?);
    (hour < 24 && minute < 60).then_some(hour * 60 + minute)
}

/// Hora com os dois dígitos dos minutos: já vale enquanto se digita.
fn written_in_full(raw: &str) -> bool {
    raw.trim()
        .split_once([':', 'h', 'H'])
        .is_some_and(|(_, minutes)| minutes.len() == 2)
}

/// Grade da semana e, ao lado, o bloco escolhido e o que sobra de tempo.
pub(super) fn view_routine<'a, Message: Clone + 'a>(
    state: &'a ProjectsState,
    events: &'a [CalendarEvent],
    today: NaiveDate,
    theme: EstudyTheme,
    map: impl Fn(ProjectsMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let send = move |message| map(ProjectsMessage::Routine(message));
    let blocks = routine_blocks(events);
    let editor = &state.routine;
    let chosen = editor.chosen(&blocks);

    let mut side = column![].spacing(SPACE_3);
    side = side.push(match chosen {
        Some(block) => view_editor(editor, block, today, theme, send.clone()),
        None => view_hint(blocks.is_empty(), theme),
    });
    side = side.push(view_totals(&blocks, theme));

    let selected = blocks
        .iter()
        .position(|block| editor.selected.is_some_and(|id| block.owns(id)));
    let grid = canvas(RoutineGrid {
        blocks,
        selected,
        theme,
        send,
    })
    .width(Length::Fill)
    .height(Length::Fill);
    let sheet = column![
        grid,
        label(
            "Arraste no espaço vazio para criar. Puxe a borda para mudar a duração.",
            theme.fs(FONT_SIZE_XS),
            theme.text_muted
        ),
    ]
    .spacing(SPACE_2);

    row![
        container(sheet)
            .padding(INSET_BLOCK)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| panel_style(theme, theme.card)),
        container(thin_scroll(side, theme)).width(Length::Fixed(SIDE_WIDTH)),
    ]
    .spacing(SPACE_3)
    .height(Length::Fill)
    .into()
}

/// Cartão lateral com emblema, título e conteúdo.
fn side_card<'a, Message: 'a>(
    (icon, category): (Icon, CategoryColor),
    title: impl Into<Element<'a, Message>>,
    body: impl Into<Element<'a, Message>>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let heading = row![
        icon_tile(icon, category, TILE, theme),
        container(title).width(Length::Fill)
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    container(column![heading, body.into()].spacing(SPACE_3))
        .padding(INSET_BLOCK)
        .width(Length::Fill)
        .style(move |_| panel_style(theme, theme.card))
        .into()
}

fn view_hint<'a, Message: 'a>(empty: bool, theme: EstudyTheme) -> Element<'a, Message> {
    let text = if empty {
        "Desenhe na grade as aulas, o trabalho e o que mais se repete. O resto vira tempo livre."
    } else {
        "Clique em um bloco para mudar os dias, a hora ou o nome."
    };
    side_card(
        (Icon::Calendar, CategoryColor::Lavender),
        strong(
            "Nenhum bloco escolhido",
            theme.fs(FONT_SIZE_MD),
            theme.text_primary,
        ),
        label(text, theme.fs(FONT_SIZE_SM), theme.text_muted),
        theme,
    )
}

const fn kind_icon(kind: RoutineKind) -> Icon {
    match kind {
        RoutineKind::College => Icon::GraduationCap,
        RoutineKind::Work => Icon::Calendar,
        RoutineKind::Study => Icon::BookOpen,
        RoutineKind::Exercise => Icon::Flame,
    }
}

fn view_editor<'a, Message: Clone + 'a>(
    editor: &'a RoutineEditor,
    block: &RoutineBlock,
    today: NaiveDate,
    theme: EstudyTheme,
    send: impl Fn(RoutineMessage) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let caption = |text| label(text, theme.fs(FONT_SIZE_XS), theme.text_muted);
    let choice = |name: &'static str, active: bool, message: RoutineMessage| {
        choice_pill(name, active, send(message), theme)
    };
    let mut kinds = row![].spacing(SPACE_1);
    for kind in RoutineKind::ALL {
        kinds = kinds.push(choice(
            kind.label(),
            block.kind == kind,
            RoutineMessage::Kind(kind),
        ));
    }
    let mut days = row![].spacing(SPACE_1);
    for (day, initial) in WEEKDAY_INITIALS.into_iter().enumerate() {
        days = days.push(day_dot(
            initial,
            block.weekdays[day],
            send(RoutineMessage::ToggleDay(day)),
            theme,
        ));
    }
    let hour = |value: &'a str, wrap: fn(String) -> RoutineMessage| {
        let typed = send.clone();
        text_input("08:00", value)
            .on_input(move |text| typed(wrap(text)))
            .on_submit(send(RoutineMessage::CommitHours))
            .padding([SPACE_1, SPACE_2])
            .size(theme.fs(FONT_SIZE_BASE))
            .font(FONT_MONO)
            .width(Length::Fixed(theme.fs(HOUR_FIELD)))
            .style(move |_, status| theme.soft_input_style(status))
    };
    let hours = row![
        hour(&editor.start, RoutineMessage::Start),
        label("até", theme.fs(FONT_SIZE_BASE), theme.text_primary),
        hour(&editor.end, RoutineMessage::End),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    let mut form = column![
        column![caption("Tipo"), kinds.wrap().vertical_spacing(SPACE_1)].spacing(SPACE_1),
        column![caption("Dias"), days].spacing(SPACE_1),
        column![caption("Horário"), hours].spacing(SPACE_1),
    ]
    .spacing(SPACE_3);
    if let Some(notice) = editor.notice {
        form = form.push(label(notice, theme.fs(FONT_SIZE_SM), theme.danger));
    }
    let busy = row![
        choice("Estou ocupado", !block.open, RoutineMessage::SetOpen(false)),
        choice("Posso estudar", block.open, RoutineMessage::SetOpen(true)),
    ]
    .spacing(SPACE_1);
    let skip = if block.skips(monday_of(today)) {
        "Voltar nesta semana"
    } else {
        "Pular só esta semana"
    };
    form = form
        .push(column![caption("Neste bloco"), busy].spacing(SPACE_1))
        .push(
            row![
                action_button(
                    skip,
                    None,
                    ActionKind::Secondary,
                    send(RoutineMessage::ToggleSkip),
                    theme
                ),
                action_button(
                    "Apagar",
                    Some(Icon::Trash2),
                    ActionKind::Quiet,
                    send(RoutineMessage::Delete),
                    theme
                ),
            ]
            .spacing(SPACE_1)
            .align_y(Alignment::Center),
        );

    let title = text_input("Nome do bloco", &editor.title)
        .on_input(move |text| send(RoutineMessage::Title(text)))
        .padding([SPACE_1, SPACE_2])
        .size(theme.fs(FONT_SIZE_MD))
        .font(FONT_SANS_SEMIBOLD)
        .style(move |_, status| theme.soft_input_style(status));
    let face = (kind_icon(block.kind), category_of(Some(block.kind)));
    side_card(face, title, form, theme)
}

fn choice_pill<'a, Message: Clone + 'a>(
    name: &'static str,
    active: bool,
    on_press: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let ink = if active {
        theme.on_accent
    } else {
        theme.text_primary
    };
    button(shaped_text(
        name,
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_MEDIUM,
        ink,
    ))
    .on_press(on_press)
    .padding([SPACE_1 + 2.0, INSET_CHIP[0]])
    .style(move |_, status| theme.pill_button_style(active, status))
    .into()
}

/// Dia da semana em um botão redondo.
fn day_dot<'a, Message: Clone + 'a>(
    initial: &'static str,
    active: bool,
    on_press: Message,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let ink = if active {
        theme.on_accent
    } else {
        theme.text_primary
    };
    let letter = shaped_text(initial, theme.fs(FONT_SIZE_SM), FONT_SANS_MEDIUM, ink);
    button(container(letter).center(Length::Fill))
        .on_press(on_press)
        .padding(0.0)
        .width(Length::Fixed(TILE))
        .height(Length::Fixed(TILE))
        .style(move |_, status| theme.pill_button_style(active, status))
        .into()
}

/// Horas da semana por tipo, com o tempo livre no alto.
fn view_totals<'a, Message: 'a>(
    blocks: &[RoutineBlock],
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let mut free = 0_u16;
    let mut busy = [0_u16; RoutineKind::ALL.len()];
    for day in 0..7 {
        let day = routine_day(blocks, day);
        free += total_free(&day, DAY_WINDOW_START);
        for (total, kind) in busy.iter_mut().zip(RoutineKind::ALL) {
            let same = day.iter().filter(|block| block.kind == Some(kind));
            *total += same.map(|block| block.end - block.start).sum::<u16>();
        }
    }
    let line = |name: &'static str, minutes: u16, category: CategoryColor| {
        row![
            color_dot(category.solid(theme)),
            container(label(name, theme.fs(FONT_SIZE_SM), theme.text_primary)).width(Length::Fill),
            strong(hours(minutes), theme.fs(FONT_SIZE_SM), theme.text_primary),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
    };
    let mut rows = column![line("Livre", free, CategoryColor::Sage)].spacing(SPACE_2);
    for (kind, minutes) in RoutineKind::ALL.into_iter().zip(busy) {
        if minutes > 0 {
            rows = rows.push(hairline_divider(theme)).push(line(
                kind.label(),
                minutes,
                category_of(Some(kind)),
            ));
        }
    }
    let title = row![
        container(strong(
            "Sobra para você",
            theme.fs(FONT_SIZE_MD),
            theme.text_primary
        ))
        .width(Length::Fill),
        label("por semana", theme.fs(FONT_SIZE_XS), theme.text_muted),
    ]
    .align_y(Alignment::Center);
    side_card((Icon::Clock, CategoryColor::Sage), title, rows, theme)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// Aba com a Agenda ao lado, como o app faz.
    struct Desk {
        state: ProjectsState,
        events: Vec<CalendarEvent>,
    }

    impl Desk {
        fn new() -> Self {
            let today = "2026-12-22".parse().unwrap();
            let state = ProjectsState::sample(today, now());
            Self {
                state,
                events: Vec::new(),
            }
        }

        fn send(&mut self, message: RoutineMessage) {
            let change = self.state.change_routine(message, &self.events, now());
            let gone = |id| change.remove.contains(&id) || change.save.iter().any(|e| e.id == id);
            self.events.retain(|event| !gone(event.id));
            self.events.extend(change.save);
        }

        fn block(&self) -> RoutineBlock {
            let blocks = routine_blocks(&self.events);
            assert_eq!(blocks.len(), 1);
            blocks[0].clone()
        }
    }

    fn now() -> DateTime<Utc> {
        "2026-12-22T15:00:00Z".parse().unwrap()
    }

    #[test]
    fn a_drawn_block_can_be_changed_from_the_side_panel() {
        let mut desk = Desk::new();
        desk.send(RoutineMessage::Draw {
            day: 0,
            start: 480,
            end: 540,
        });
        desk.send(RoutineMessage::ToggleDay(2));
        desk.send(RoutineMessage::Kind(RoutineKind::Work));
        desk.send(RoutineMessage::End("17".into()));
        assert_eq!(desk.block().end, 540);
        desk.send(RoutineMessage::End("17h30".into()));

        let block = desk.block();
        assert_eq!((block.start, block.end), (480, 17 * 60 + 30));
        assert_eq!(block.title, "Trabalho");
        assert!(block.weekdays[0] && block.weekdays[2]);
    }

    #[test]
    fn the_selection_survives_removing_the_first_day() {
        let mut desk = Desk::new();
        desk.send(RoutineMessage::Add);
        desk.send(RoutineMessage::ToggleDay(3));
        desk.send(RoutineMessage::ToggleDay(0));
        desk.send(RoutineMessage::Title("Inglês".into()));
        assert_eq!(desk.block().title, "Inglês");

        // O último dia não some por engano.
        desk.send(RoutineMessage::ToggleDay(3));
        assert!(desk.block().weekdays[3]);
        assert!(desk.state.routine.notice.is_some());

        desk.send(RoutineMessage::Delete);
        assert_eq!(desk.events, []);
    }

    #[test]
    fn a_new_block_goes_to_the_first_free_hour() {
        let busy = RoutineBlock::new(RoutineKind::College, 0, 8 * 60, 12 * 60);
        let made = first_room(&[busy]);
        assert_eq!((made.start, made.weekdays[0]), (12 * 60, true));
    }
}
