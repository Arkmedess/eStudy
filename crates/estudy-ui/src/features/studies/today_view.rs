//! Peças da aba **Central**: revisão em andamento, edição de matéria e primeiro uso.

use chrono::NaiveDate;
use estudy_domain::{EntityId, RecallRating, StudySubject};
use estudy_ui_kit::widgets::{card, pill_chip, progress_track, shaped_text};
use estudy_ui_kit::{
    ActionKind, Density, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_2XL, FONT_SIZE_BASE,
    FONT_SIZE_SM, FONT_SIZE_XS, INSET_CARD, INSET_CHIP, Icon, SPACE_2, SPACE_3, SPACE_4,
    SectionHeading, action_button, list_row, section_card,
};
use iced::widget::{button, column, container, row, space, text_input};
use iced::{Alignment, Element, Length};

use super::links::{LinkItem, StudyLinks};
use super::state::{StudiesMessage, StudiesState};
use super::today::{ReviewItem, ReviewSession};

/// Quantos itens da fila aparecem antes do "e mais N".
const QUEUE_PREVIEW: usize = 5;

/// Dados de desenho compartilhados pelos blocos da aba.
pub(super) struct Today<'a, F> {
    pub(super) state: &'a StudiesState,
    pub(super) links: StudyLinks,
    pub(super) date: NaiveDate,
    pub(super) theme: EstudyTheme,
    pub(super) map: F,
}

impl<'a, Message, F> Today<'a, F>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    pub(super) fn send(&self, message: StudiesMessage) -> Message {
        (self.map)(message)
    }

    pub(super) fn label(&self, content: impl Into<String>) -> Element<'a, Message> {
        shaped_text(
            content.into(),
            self.theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            self.theme.text_muted,
        )
        .into()
    }

    pub(super) fn button(
        &self,
        label: &'static str,
        kind: ActionKind,
        message: StudiesMessage,
    ) -> Element<'a, Message> {
        action_button(label, None, kind, self.send(message), self.theme)
    }

    pub(super) fn input(
        &self,
        placeholder: &str,
        value: &str,
        on_input: impl Fn(String) -> StudiesMessage + 'a,
        on_submit: Option<StudiesMessage>,
    ) -> Element<'a, Message> {
        let theme = self.theme;
        let map = self.map.clone();
        let mut field = text_input(placeholder, value)
            .on_input(move |text| map(on_input(text)))
            .padding(INSET_CHIP)
            .size(theme.fs(FONT_SIZE_SM))
            .width(Length::Fill)
            .style(move |_, status| theme.soft_input_style(status));
        if let Some(message) = on_submit {
            field = field.on_submit(self.send(message));
        }
        field.into()
    }

    fn section(
        &self,
        icon: Icon,
        title: &'static str,
        actions: Vec<Element<'a, Message>>,
        body: impl Into<Element<'a, Message>>,
        density: Density,
    ) -> Element<'a, Message> {
        section_card(
            SectionHeading::new(icon, title),
            actions,
            body,
            density,
            self.theme,
        )
    }

    /// Título, detalhe e matéria de um item da fila.
    pub(super) fn item_facts(&self, item: ReviewItem) -> Option<(String, String, EntityId)> {
        let (title, subject_id, detail) = match item {
            ReviewItem::Topic(id) => {
                let review = self.state.review_by_id(id)?;
                let late = (self.date - review.due_date).num_days();
                let when = match late {
                    0 => "para hoje".to_string(),
                    1 => "atrasado 1 dia".to_string(),
                    days => format!("atrasado {days} dias"),
                };
                (review.topic_title.clone(), review.subject_id, when)
            }
            ReviewItem::Card(id) => {
                let flashcard = self.state.card_by_id(id)?;
                (
                    flashcard.front_md.clone(),
                    flashcard.subject_id,
                    "cartão".to_string(),
                )
            }
        };
        let detail = format!("{} · {detail}", self.state.subject_name(&subject_id));
        Some((title, detail, subject_id))
    }

    fn item_row(&self, item: ReviewItem) -> Option<Element<'a, Message>> {
        let (title, detail, _) = self.item_facts(item)?;
        Some(list_row(None, title, Some(detail), None, self.theme))
    }

    pub(super) fn new_subject_input(&self, placeholder: &str) -> Element<'a, Message> {
        row![
            self.input(
                placeholder,
                &self.state.new_subject_name,
                StudiesMessage::NewSubjectNameChanged,
                Some(StudiesMessage::CreateSubject),
            ),
            self.button("Criar", ActionKind::Primary, StudiesMessage::CreateSubject),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .into()
    }

    fn links_block(
        &self,
        title: &'static str,
        empty: &'static str,
        items: &[LinkItem],
        linked: &[estudy_domain::EntityId],
        toggle: fn(estudy_domain::EntityId) -> StudiesMessage,
    ) -> Element<'a, Message> {
        let mut chips = row![].spacing(SPACE_2);
        // Concluídos só aparecem se já estiverem ligados.
        let shown = items.iter().filter(|i| !i.done || linked.contains(&i.id));
        let mut any = false;
        for item in shown {
            any = true;
            let active = linked.contains(&item.id);
            chips = chips.push(pill_chip(
                short(&item.title),
                None,
                active.then_some(Icon::Check),
                active,
                self.send(toggle(item.id)),
                self.theme,
            ));
        }
        let chips: Element<'a, Message> = if any {
            chips.wrap().into()
        } else {
            self.label(empty)
        };
        column![self.label(title), chips].spacing(SPACE_2).into()
    }

    pub(super) fn editor(&self, density: Density) -> Element<'a, Message> {
        let Some(subject) = self.state.editing_subject() else {
            return space().into();
        };
        let target = row![
            container(self.label(format!("Meta por volta: {} min", subject.target_minutes)))
                .width(Length::Fill),
            self.button(
                "− 15",
                ActionKind::Quiet,
                StudiesMessage::AdjustSubjectTarget(-1)
            ),
            self.button(
                "+ 15",
                ActionKind::Quiet,
                StudiesMessage::AdjustSubjectTarget(1)
            ),
        ]
        .align_y(Alignment::Center);
        let exam = column![
            self.label("Prova ou entrega (opcional)"),
            self.input(
                "dd/mm",
                &self.state.exam_draft,
                StudiesMessage::SubjectExamEdited,
                None,
            ),
        ]
        .spacing(SPACE_2);
        let new_task = self.input(
            "+ Nova tarefa desta matéria",
            &self.state.subject_task_draft,
            StudiesMessage::SubjectTaskTitleChanged,
            Some(StudiesMessage::CreateSubjectTask),
        );
        let footer = row![
            self.button(
                "Mudar cor",
                ActionKind::Quiet,
                StudiesMessage::CycleSubjectColor(subject.id)
            ),
            self.button(
                "Remover matéria",
                ActionKind::Quiet,
                StudiesMessage::RemoveSubject(subject.id)
            ),
        ]
        .spacing(SPACE_2);
        let body = column![
            self.input(
                "Nome",
                &subject.name,
                StudiesMessage::SubjectNameEdited,
                Some(StudiesMessage::EditSubject(None)),
            ),
            target,
            exam,
            self.links_block(
                "Livros da Estante",
                "Adicione livros na Estante para ligar aqui. Focar na leitura conta nesta matéria.",
                &self.links.books,
                &subject.book_ids,
                StudiesMessage::ToggleBookLink,
            ),
            self.links_block(
                "Tarefas",
                "Sem tarefas abertas. Crie uma abaixo ou escreva #matéria na captura de Tarefas.",
                &self.links.tasks,
                &subject.task_ids,
                StudiesMessage::ToggleTaskLink,
            ),
            new_task,
            footer,
        ]
        .spacing(SPACE_3);
        self.section(
            Icon::GraduationCap,
            "Editar matéria",
            vec![self.button(
                "Pronto",
                ActionKind::Secondary,
                StudiesMessage::EditSubject(None),
            )],
            body,
            density,
        )
    }

    pub(super) fn first_use(&self) -> Element<'a, Message> {
        let theme = self.theme;
        let body = column![
            shaped_text(
                "O que você está estudando?",
                theme.fs(FONT_SIZE_2XL),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
            self.label(
                "Vale vestibular, uma tecnologia nova ou um hobby. Comece por uma matéria; o resto é opcional.",
            ),
            self.new_subject_input("Ex.: Matemática, Rust, Violão"),
        ]
        .spacing(SPACE_3);
        container(card(body, theme).max_width(560.0))
            .center_x(Length::Fill)
            .into()
    }

    pub(super) fn review(&self, session: &ReviewSession) -> Element<'a, Message> {
        let theme = self.theme;
        let item = session.queue.get(session.index).copied();
        let (question, subject_id, answer, needs_reveal) = match item {
            Some(ReviewItem::Card(id)) => {
                self.state
                    .card_by_id(id)
                    .map_or_else(Default::default, |c| {
                        (
                            c.front_md.clone(),
                            Some(c.subject_id),
                            Some(c.back_md.clone()),
                            true,
                        )
                    })
            }
            Some(ReviewItem::Topic(id)) => {
                self.state
                    .review_by_id(id)
                    .map_or_else(Default::default, |r| {
                        let correction = self.state.redo_correction(r).map(str::to_string);
                        let hidden = correction.is_some();
                        (
                            r.topic_title.clone(),
                            Some(r.subject_id),
                            correction,
                            hidden,
                        )
                    })
            }
            None => Default::default(),
        };
        let subject = subject_id.map_or("", |id| self.state.subject_name(&id));
        let progress = format!(
            "{} de {} · {subject}",
            session.index + 1,
            session.queue.len()
        );
        let mut body = column![
            row![
                container(self.label(progress)).width(Length::Fill),
                self.button(
                    "Não revisar mais",
                    ActionKind::Quiet,
                    StudiesMessage::DropCurrent
                ),
                self.button("Sair (Esc)", ActionKind::Quiet, StudiesMessage::EndReview),
            ]
            .align_y(Alignment::Center),
            progress_track(
                ratio(session.index, session.queue.len()),
                theme.accent,
                theme
            ),
            shaped_text(
                question,
                theme.fs(FONT_SIZE_2XL),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
        ]
        .spacing(SPACE_4);

        if needs_reveal && !session.revealed {
            body = body.push(self.button(
                "Ver resposta (Espaço)",
                ActionKind::Primary,
                StudiesMessage::RevealAnswer,
            ));
        } else {
            if let Some(answer) = answer {
                body = body.push(shaped_text(
                    answer,
                    theme.fs(FONT_SIZE_BASE),
                    FONT_SANS,
                    theme.text_primary,
                ));
            } else if !needs_reveal {
                body = body.push(self.label("Explique com suas palavras e diga como foi."));
            }
            body = body.push(self.ratings(item));
        }
        let mut upcoming = column![].spacing(SPACE_2);
        let rest = session.queue.iter().skip(session.index + 1);
        for item in rest.take(QUEUE_PREVIEW) {
            if let Some(row) = self.item_row(*item) {
                upcoming = upcoming.push(row);
            }
        }
        let mut page = column![card(body, theme)].spacing(SPACE_3).max_width(720.0);
        if session.index + 1 < session.queue.len() {
            page = page.push(
                card(
                    column![self.label("A seguir"), upcoming].spacing(SPACE_2),
                    theme,
                )
                .width(Length::Fill),
            );
        }
        container(page).center_x(Length::Fill).into()
    }

    /// Cada botão mostra quando o item volta.
    fn ratings(&self, item: Option<ReviewItem>) -> Element<'a, Message> {
        let theme = self.theme;
        let mut buttons = row![].spacing(SPACE_2);
        for (index, rating) in RecallRating::ALL.into_iter().enumerate() {
            let days = item.and_then(|item| self.next_interval(item, rating));
            let face = column![
                shaped_text(
                    format!("{} · {}", index + 1, rating.label()),
                    theme.fs(FONT_SIZE_SM),
                    FONT_SANS_SEMIBOLD,
                    theme.text_primary,
                ),
                self.label(days.map_or_else(String::new, |d| format!("volta em {d}d"))),
            ]
            .align_x(Alignment::Center)
            .width(Length::Fill);
            buttons = buttons.push(
                button(face)
                    .on_press(self.send(StudiesMessage::RateCurrent(rating)))
                    .padding(INSET_CARD)
                    .width(Length::Fill)
                    .style(move |_, status| theme.ghost_button_style(status)),
            );
        }
        buttons.into()
    }

    /// Simula a avaliação numa cópia do item.
    fn next_interval(&self, item: ReviewItem, rating: RecallRating) -> Option<u16> {
        match item {
            ReviewItem::Topic(id) => {
                let mut copy = self.state.review_by_id(id)?.clone();
                copy.apply_review(rating, self.date);
                Some(copy.interval_days)
            }
            ReviewItem::Card(id) => {
                let mut copy = self.state.card_by_id(id)?.clone();
                copy.apply_rating(rating, self.date);
                Some(copy.interval_days)
            }
        }
    }
}

fn ratio(done: usize, total: usize) -> f32 {
    let part = f32::from(u16::try_from(done).unwrap_or(u16::MAX));
    part / f32::from(u16::try_from(total.max(1)).unwrap_or(u16::MAX))
}

pub(super) fn short(title: &str) -> String {
    const LIMIT: usize = 32;
    if title.chars().count() <= LIMIT {
        return title.to_string();
    }
    let cut: String = title.chars().take(LIMIT).collect();
    format!("{}…", cut.trim_end())
}

/// Contagem regressiva da prova; datas passadas somem.
pub(super) fn exam_label(subject: &StudySubject, today: NaiveDate) -> Option<String> {
    let days = (subject.exam_date? - today).num_days();
    match days {
        ..0 => None,
        0 => Some("prova hoje".to_string()),
        1 => Some("prova amanhã".to_string()),
        _ => Some(format!("prova em {days} dias")),
    }
}
