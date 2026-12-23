//! O caderno aberto: sumário à esquerda, anotação à direita e o que está ligado ao lado.

use estudy_domain::{EntityId, StudySubject, SyllabusEntry, same_topic};
use estudy_ui_kit::widgets::{card, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, Density, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM, FONT_SIZE_SM,
    FONT_SIZE_XL, FONT_SIZE_XS, INSET_CARD, INSET_CHIP, Icon, RADIUS_CARD, SPACE_1, SPACE_2,
    SPACE_3, ThemeMode,
};
use iced::widget::{button, canvas, column, container, mouse_area, row, scrollable, space};
use iced::{Alignment, Color, Element, Length, Padding, mouse};

use super::blocks::{filled, tile_heading};
use super::map::{LinkMap, MapNode};
use super::notebook::NotebookPlace;
use super::paper::RuledPaper;
use super::state::{StudiesMessage, StudiesTab};
use super::today_view::{Today, short};
use super::topics::TopicMessage;

/// A anotação desenhada pelo Segundo Cérebro e qual é ela.
pub struct NotebookSlot<'a, Message> {
    /// Página pronta para a anotação aberta.
    pub note: Element<'a, Message>,
    /// Identificador da anotação aberta, se houver.
    pub open: Option<EntityId>,
    /// Aba `Dias`, montada só quando está aberta.
    pub days: Option<DaysSlot<'a, Message>>,
}

/// A página do dia, desenhada por outra fatia.
pub struct DaysSlot<'a, Message> {
    /// Ações do cabeçalho.
    pub actions: Element<'a, Message>,
    /// Corpo da aba.
    pub body: Element<'a, Message>,
}

/// Larguras das colunas do caderno.
const SHELF_WIDTH: f32 = 210.0;
const INDEX_WIDTH: f32 = 300.0;
const SIDE_WIDTH: f32 = 248.0;
/// Abaixo disto as páginas empilham e o lado desce.
const OPEN_BOOK: f32 = 1080.0;
/// Altura da página de anotação quando as colunas empilham.
const STACKED_PAGE: f32 = 520.0;
/// Quantas anotações aparecem em "Últimas anotações".
const RECENT: usize = 4;
/// Início de página oferecido numa folha em branco.
const TEMPLATES: [(&str, &str); 2] = [
    ("Resumo em 3 linhas", "Em três linhas:\n1. \n2. \n3. "),
    ("Pergunta e resposta", "Pergunta: \nResposta: "),
];

impl<'a, Message, F> Today<'a, F>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    /// Monta as três colunas; cada uma rola sozinha.
    pub(super) fn notebook(
        &self,
        content_width: f32,
        slot: NotebookSlot<'a, Message>,
        details: Option<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let inbox = self.state.notebook == NotebookPlace::Inbox;
        let subject = self.state.active_subject();
        let entries = subject.map_or_else(Vec::new, |s| self.state.syllabus_of(s.id));
        let marked = self
            .state
            .current_topic()
            .and_then(|title| entries.iter().find(|e| same_topic(&e.title, &title)));
        let contents = if inbox {
            self.loose_index(slot.open)
        } else {
            subject.map_or_else(|| space().into(), |s| self.page(s, &entries, marked))
        };
        let right_page = if inbox {
            self.loose_page(slot)
        } else {
            subject.map_or_else(|| space().into(), |s| self.leaf(s, marked, slot))
        };
        let side = self.side(content_width, subject.filter(|_| !inbox), marked, details);
        let left_column = scroll(self.shelf(), self);
        if content_width >= OPEN_BOOK {
            let book = self.book(
                row![
                    sheet(
                        scroll(contents, self),
                        self,
                        Length::Fixed(INDEX_WIDTH),
                        Length::Fill
                    ),
                    sheet(right_page, self, Length::Fill, Length::Fill),
                ]
                .spacing(2.0)
                .into(),
            );
            return row![
                container(left_column).width(Length::Fixed(SHELF_WIDTH)),
                book,
                container(scroll(side, self)).width(Length::Fixed(SIDE_WIDTH)),
            ]
            .spacing(SPACE_3)
            .height(Length::Fill)
            .into();
        }
        let pages = column![
            sheet(contents, self, Length::Fill, Length::Shrink),
            sheet(right_page, self, Length::Fill, Length::Fixed(STACKED_PAGE)),
        ]
        .spacing(2.0);
        let stacked = column![container(pages).padding(SPACE_1), side].spacing(SPACE_3);
        row![
            container(left_column).width(Length::Fixed(SHELF_WIDTH)),
            scroll(stacked.into(), self),
        ]
        .spacing(SPACE_3)
        .height(Length::Fill)
        .into()
    }

    /// Capa em volta das duas folhas.
    fn book(&self, pages: Element<'a, Message>) -> Element<'a, Message> {
        // No escuro o tom ocre fica forte demais em volta das folhas.
        let cover = match self.theme.mode {
            ThemeMode::Light => CategoryColor::Ochre.border(self.theme),
            ThemeMode::Dark => self.theme.border_subtle,
        };
        container(pages)
            .padding(SPACE_1)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| filled(cover, RADIUS_CARD))
            .into()
    }

    /// Cadernos, soltas e o que vence hoje.
    fn shelf(&self) -> Element<'a, Message> {
        self.subjects()
    }

    /// Caderno das anotações sem assunto, no fim da estante.
    pub(super) fn inbox_entry(&self) -> Element<'a, Message> {
        let theme = self.theme;
        let loose = self.loose_notes().count();
        let chosen = self.state.notebook == NotebookPlace::Inbox;
        let face = row![
            spine(CategoryColor::Sage.solid(theme)),
            column![
                shaped_text(
                    "Soltas",
                    theme.fs(FONT_SIZE_SM),
                    FONT_SANS_SEMIBOLD,
                    theme.text_primary,
                ),
                self.label(format!("{loose} sem assunto")),
            ]
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
        button(face)
            .on_press(self.send(StudiesMessage::Topic(TopicMessage::OpenInbox)))
            .padding(INSET_CHIP)
            .width(Length::Fill)
            .style(move |_, status| {
                let mut style = theme.subtle_button_style(status);
                if chosen {
                    style.background = Some(theme.surface_soft.into());
                }
                style
            })
            .into()
    }

    fn loose_notes(&self) -> impl Iterator<Item = &super::links::NoteLink> {
        let notes = self.links.notes.iter();
        notes.filter(|n| !n.day && self.state.is_loose(n.id))
    }

    /// Lista das anotações sem assunto, na folha da esquerda.
    fn loose_index(&self, open: Option<EntityId>) -> Element<'a, Message> {
        let theme = self.theme;
        let mut list = column![
            shaped_text(
                "Soltas",
                theme.fs(FONT_SIZE_XL),
                FONT_SERIF_MEDIUM,
                theme.text_primary,
            ),
            self.label("O que você anotou sem assunto. Guarde quando quiser."),
        ]
        .spacing(SPACE_2);
        for note in self.loose_notes() {
            let message = StudiesMessage::Topic(TopicMessage::OpenNote(note.id));
            list = list.push(self.loose_row(note, open == Some(note.id), message));
        }
        list.into()
    }

    fn loose_row(
        &self,
        note: &super::links::NoteLink,
        chosen: bool,
        message: StudiesMessage,
    ) -> Element<'a, Message> {
        let theme = self.theme;
        let face = column![
            shaped_text(
                note.title.clone(),
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
            self.label(note.kind),
        ]
        .spacing(SPACE_1);
        button(face)
            .on_press(self.send(message))
            .padding(INSET_CHIP)
            .width(Length::Fill)
            .style(move |_, status| {
                let mut style = theme.subtle_button_style(status);
                if chosen {
                    style.background = Some(theme.surface_soft.into());
                }
                style
            })
            .into()
    }

    /// Folha da direita nas soltas: a anotação e para onde guardá-la.
    fn loose_page(&self, slot: NotebookSlot<'a, Message>) -> Element<'a, Message> {
        let Some(id) = slot.open.filter(|id| self.state.is_loose(*id)) else {
            return self.label("Nada solto. Tudo já está em algum assunto.");
        };
        let mut file = row![self.label("Guardar em:")]
            .spacing(SPACE_1)
            .align_y(Alignment::Center);
        for subject in &self.state.subjects {
            let message = StudiesMessage::Topic(TopicMessage::FileNote(id, subject.id));
            file = file.push(self.chip(&subject.name, false, message));
        }
        column![
            self.label("Solta · sem assunto"),
            container(slot.note).height(Length::Fill),
            file.wrap(),
        ]
        .spacing(SPACE_2)
        .into()
    }

    /// Folha da direita de um assunto: a anotação dele ou a página em branco.
    fn leaf(
        &self,
        subject: &StudySubject,
        marked: Option<&SyllabusEntry>,
        slot: NotebookSlot<'a, Message>,
    ) -> Element<'a, Message> {
        let Some(entry) = marked else {
            return self.label("Adicione o primeiro assunto no sumário ao lado.");
        };
        let crumb = if entry.part.is_empty() {
            subject.name.clone()
        } else {
            format!("{} › {}", subject.name, entry.part)
        };
        let existing: Vec<EntityId> = self.links.notes.iter().map(|n| n.id).collect();
        let pages = self.state.page_notes(&existing);
        let mut body = column![self.label(crumb)].spacing(SPACE_2);
        if !slot.open.is_some_and(|id| pages.contains(&id)) {
            return body.push(self.blank_page(subject, &entry.title)).into();
        }
        if pages.len() > 1 {
            body = body.push(self.note_tabs(&pages, slot.open));
        }
        let title = entry.title.clone();
        let actions = row![
            self.button(
                "Virar cartão",
                ActionKind::Secondary,
                StudiesMessage::Topic(TopicMessage::CardFromSelection(title)),
            ),
            self.button(
                "Anotar erro",
                ActionKind::Secondary,
                StudiesMessage::SetTab(StudiesTab::ErrorNotebook),
            ),
        ]
        .spacing(SPACE_2)
        .wrap();
        body.push(container(slot.note).height(Length::Fill))
            .push(actions)
            .into()
    }

    fn note_tabs(&self, pages: &[EntityId], open: Option<EntityId>) -> Element<'a, Message> {
        let mut tabs = row![].spacing(SPACE_1);
        for note in self.links.notes.iter().filter(|n| pages.contains(&n.id)) {
            let message = StudiesMessage::Topic(TopicMessage::OpenNote(note.id));
            tabs = tabs.push(self.chip(&short(&note.title), open == Some(note.id), message));
        }
        tabs.wrap().into()
    }

    /// Folha sem anotação, com formas de começar.
    fn blank_page(&self, subject: &StudySubject, title: &str) -> Element<'a, Message> {
        let theme = self.theme;
        let earlier = self.state.topic_note(subject.id, title).to_string();
        let start = |label: &'static str, kind, body: String| {
            let message = TopicMessage::StartPage(title.to_string(), body);
            self.button(label, kind, StudiesMessage::Topic(message))
        };
        let mut starts =
            row![start("Escrever", ActionKind::Primary, earlier.clone())].spacing(SPACE_2);
        for (label, body) in TEMPLATES {
            starts = starts.push(start(label, ActionKind::Secondary, body.to_string()));
        }
        let hint = if earlier.is_empty() {
            "Escreva o que entendeu, com as suas palavras.".to_string()
        } else {
            format!("Sua anotação anterior entra na página: {}", short(&earlier))
        };
        let first_line = TopicMessage::StartPage(title.to_string(), earlier);
        // No escuro a borda é clara demais para uma pauta de fundo.
        let strength = if theme.mode == ThemeMode::Dark {
            0.3
        } else {
            1.0
        };
        let paper = mouse_area(
            canvas(RuledPaper {
                line: Color {
                    a: theme.border_subtle.a * strength,
                    ..theme.border_subtle
                },
                margin: Color {
                    a: 0.35,
                    ..CategoryColor::Coral.solid(theme)
                },
            })
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .on_press(self.send(StudiesMessage::Topic(first_line)))
        .interaction(mouse::Interaction::Text);
        container(
            column![
                shaped_text(
                    title.to_string(),
                    theme.fs(FONT_SIZE_XL),
                    FONT_SERIF_MEDIUM,
                    theme.text_primary,
                ),
                self.label(hint),
                starts.wrap(),
                paper,
            ]
            .spacing(SPACE_3),
        )
        .padding(Padding::ZERO.top(SPACE_2))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    /// Ação do assunto, ligações e últimas anotações.
    fn side(
        &self,
        content_width: f32,
        subject: Option<&StudySubject>,
        marked: Option<&SyllabusEntry>,
        details: Option<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let mut side = column![].spacing(SPACE_3);
        if let Some(details) = details {
            side = side.push(details);
        }
        if self.state.editing_subject().is_some() {
            return side
                .push(self.editor(Density::for_width(content_width)))
                .into();
        }
        if let Some(subject) = subject {
            if let Some(entry) = marked {
                side = side.extend(self.citing(&entry.title));
            }
            side = side.push(self.marker(subject, marked));
        }
        side.push(self.panel(self.recent())).into()
    }

    /// Quem cita a página aberta, com a frase da citação.
    fn citing(&self, title: &str) -> Option<Element<'a, Message>> {
        let theme = self.theme;
        let found: Vec<_> = self
            .links
            .notes
            .iter()
            .filter(|note| !same_topic(&note.title, title))
            .filter_map(|note| {
                let cite = note.cites.iter().find(|c| same_topic(&c.name, title))?;
                Some((note, cite))
            })
            .collect();
        if found.is_empty() {
            return None;
        }
        let head = tile_heading(
            Icon::Quote,
            CategoryColor::Slate,
            "Citada em",
            Some(found.len()),
            theme,
        );
        let mut list = column![head].spacing(SPACE_1);
        for (note, cite) in found.into_iter().take(RECENT) {
            let face = column![
                shaped_text(
                    note.title.clone(),
                    theme.fs(FONT_SIZE_SM),
                    FONT_SANS_SEMIBOLD,
                    theme.text_primary,
                ),
                self.label(cite.line.clone()),
            ];
            let open = StudiesMessage::Topic(TopicMessage::OpenNote(note.id));
            list = list.push(
                button(face)
                    .on_press(self.send(open))
                    .padding(INSET_CHIP)
                    .width(Length::Fill)
                    .style(move |_, status| theme.subtle_button_style(status)),
            );
        }
        Some(self.panel(list))
    }

    fn recent(&self) -> Element<'a, Message> {
        let head = tile_heading(
            Icon::Pencil,
            CategoryColor::Sage,
            "Últimas anotações",
            None,
            self.theme,
        );
        let mut list = column![head].spacing(SPACE_1);
        let mut notes = self.links.notes.iter().filter(|n| !n.day).peekable();
        let blank = notes.peek().is_none();
        for note in notes.take(RECENT) {
            let message = StudiesMessage::Topic(TopicMessage::OpenNote(note.id));
            list = list.push(self.flat_row(short(&note.title), message));
        }
        if blank {
            list = list.push(self.label("Nada anotado ainda."));
        }
        list.push(self.label("Ctrl+K busca notas e assuntos"))
            .into()
    }

    /// Mapa do que o assunto liga: páginas citadas, cartões, erros, livros e tarefas.
    pub(super) fn link_map(
        &self,
        subject: &StudySubject,
        entry: &SyllabusEntry,
    ) -> Option<Element<'a, Message>> {
        let theme = self.theme;
        let topic = self.state.topic(subject.id, &entry.title);
        let node = |label: String, color: CategoryColor, message: StudiesMessage| MapNode {
            label,
            color: color.solid(theme),
            open: self.send(message),
        };
        let mut nodes = Vec::new();
        let own = |id: &EntityId| topic.is_some_and(|t| t.note_ids.contains(id));
        let cited = self.links.notes.iter().filter(|n| own(&n.id));
        for name in cited.flat_map(|n| &n.cites).map(|cite| &cite.name) {
            let message = StudiesMessage::SelectTopic(subject.id, name.clone());
            nodes.push(node(short_label(name), CategoryColor::Slate, message));
        }
        if let Some(topic) = topic {
            let tab = |tab| StudiesMessage::SetTab(tab);
            if !topic.card_ids.is_empty() {
                let label = format!("Cartões: {}", topic.card_ids.len());
                nodes.push(node(
                    label,
                    CategoryColor::Ochre,
                    tab(StudiesTab::Flashcards),
                ));
            }
            if !topic.error_ids.is_empty() {
                let label = format!("Erros: {}", topic.error_ids.len());
                let open = tab(StudiesTab::ErrorNotebook);
                nodes.push(node(label, CategoryColor::Terracotta, open));
            }
        }
        let books = self.links.books.iter();
        for book in books.filter(|b| subject.book_ids.contains(&b.id)).take(2) {
            let message = StudiesMessage::EditSubject(Some(subject.id));
            nodes.push(node(
                short_label(&book.title),
                CategoryColor::Lavender,
                message,
            ));
        }
        if nodes.is_empty() {
            return None;
        }
        let map = LinkMap {
            nodes,
            center: CategoryColor::from_index(subject.color_index).solid(theme),
            line: theme.border_subtle,
            ink: theme.text_primary,
            text_size: theme.fs(FONT_SIZE_XS),
        };
        Some(
            canvas(map)
                .width(Length::Fill)
                .height(Length::Fixed(170.0))
                .into(),
        )
    }
}

/// Lombada colorida de um caderno.
pub(super) fn spine<'a, Message: 'a>(color: Color) -> Element<'a, Message> {
    container(space())
        .width(Length::Fixed(10.0))
        .height(Length::Fixed(22.0))
        .style(move |_| filled(color, 3.0))
        .into()
}

/// Nome curto o bastante para caber sob um ponto do mapa.
fn short_label(name: &str) -> String {
    let mut cut: String = name.chars().take(11).collect();
    if cut.len() < name.len() {
        cut.push('…');
    }
    cut
}

fn scroll<'a, Message, F>(
    content: Element<'a, Message>,
    today: &Today<'a, F>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let theme = today.theme;
    scrollable(container(content).padding(Padding::ZERO.right(SPACE_2)))
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new().width(4).scroller_width(4),
        ))
        .style(move |_, status| theme.subtle_scrollbar_style(status))
        .into()
}

/// Uma folha do caderno.
fn sheet<'a, Message, F>(
    content: Element<'a, Message>,
    today: &Today<'a, F>,
    width: Length,
    height: Length,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    card(content, today.theme)
        .padding(INSET_CARD)
        .width(width)
        .height(height)
        .into()
}
