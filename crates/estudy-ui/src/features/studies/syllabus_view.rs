//! Aba **Central**: matérias à esquerda, o sumário no meio e o marcador à direita.

use estudy_domain::{
    EntityId, StudySubject, SyllabusEntry, current_cycle_subject, same_topic, week_study_minutes,
};
use estudy_ui_kit::widgets::{card, color_dot, progress_track, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, Density, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM,
    FONT_SIZE_2XL, FONT_SIZE_SM, FONT_SIZE_XS, INSET_CARD, INSET_CHIP, Icon, RADIUS_CONTROL,
    SPACE_1, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::text::Wrapping;
use iced::widget::{button, column, container, row, space, text_editor};
use iced::{Alignment, Border, Color, Element, Length};

use super::blocks::{badge, filled, hours, tile_heading};
use super::state::{PartChoice, StudiesMessage};
use super::today::ReviewItem;
use super::today_view::{Today, exam_label, short};
use super::topics::TopicMessage;
use crate::shared::editor_soft_style;

/// Largura da coluna de matérias.
const SUBJECTS_WIDTH: f32 = 210.0;
/// Largura do marcador.
const MARKER_WIDTH: f32 = 248.0;
/// A partir daqui o marcador fica ao lado da página.
const THREE_COLUMNS: f32 = 900.0;
/// Quantos assuntos vencidos aparecem em "Para hoje".
const TODAY_PREVIEW: usize = 6;
/// Memória a partir da qual o assunto conta como firme.
const FIRM: u8 = 3;

impl<'a, Message, F> Today<'a, F>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    /// Sumário da matéria selecionada, ou a revisão em andamento.
    pub(super) fn view(
        &self,
        content_width: f32,
        details: Option<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        if let Some(session) = &self.state.review {
            return self.review(session);
        }
        let Some(subject) = self.state.active_subject() else {
            return self.first_use();
        };
        let density = Density::for_width(content_width);
        let entries = self.state.syllabus_of(subject.id);
        let marked = self.marked(&entries);
        let mut middle = column![].spacing(density.gap()).width(Length::Fill);
        if let Some(details) = details {
            middle = middle.push(details);
        }
        middle = middle.push(self.page(subject, &entries, marked));
        let side = if self.state.editing_subject().is_some() {
            self.editor(density)
        } else {
            self.marker(subject, marked)
        };
        let line = row![container(self.subjects()).width(Length::Fixed(SUBJECTS_WIDTH))]
            .spacing(density.gap());
        let line = if content_width >= THREE_COLUMNS {
            line.push(middle)
                .push(container(side).width(Length::Fixed(MARKER_WIDTH)))
        } else {
            line.push(middle.push(side))
        };
        line.into()
    }

    /// O assunto clicado; sem clique, o que vence primeiro.
    fn marked<'e>(&self, entries: &'e [SyllabusEntry]) -> Option<&'e SyllabusEntry> {
        let chosen = self
            .state
            .selected_topic
            .as_deref()
            .and_then(|title| entries.iter().find(|e| same_topic(&e.title, title)));
        chosen.or_else(|| {
            entries
                .iter()
                .filter(|e| e.due.is_some())
                .min_by_key(|e| e.due)
                .or_else(|| entries.first())
        })
    }

    pub(super) fn heading(&self, content: &'static str) -> Element<'a, Message> {
        shaped_text(
            content,
            self.theme.fs(FONT_SIZE_XS),
            FONT_SANS_SEMIBOLD,
            self.theme.text_muted,
        )
        .into()
    }

    fn subjects(&self) -> Element<'a, Message> {
        let theme = self.theme;
        let turn = current_cycle_subject(&self.state.subjects).map(|s| s.id);
        let active = self.state.active_subject().map(|s| s.id);
        let mut list = column![tile_heading(
            Icon::GraduationCap,
            CategoryColor::Ochre,
            "Matérias",
            Some(self.state.subjects.len()),
            theme,
        )]
        .spacing(SPACE_1);
        for subject in &self.state.subjects {
            let chosen = active == Some(subject.id);
            let color = CategoryColor::from_index(subject.color_index).solid(theme);
            let mut face = row![
                color_dot(color),
                container(shaped_text(
                    subject.name.clone(),
                    theme.fs(FONT_SIZE_SM),
                    if chosen {
                        FONT_SANS_SEMIBOLD
                    } else {
                        FONT_SANS
                    },
                    theme.text_primary,
                ))
                .width(Length::Fill),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center);
            if turn == Some(subject.id) {
                face = face.push(badge(
                    "da vez".to_string(),
                    theme.on_accent,
                    theme.accent,
                    theme,
                ));
            }
            let ratio = f32::from(subject.progress_pct()) / 100.0;
            let face = column![face, progress_track(ratio, color, theme)].spacing(SPACE_2);
            list = list.push(
                button(face)
                    .on_press(self.send(StudiesMessage::SelectSubject(subject.id)))
                    .padding(INSET_CHIP)
                    .width(Length::Fill)
                    .style(move |_, status| {
                        let mut style = theme.subtle_button_style(status);
                        if chosen {
                            style.background = Some(theme.surface_soft.into());
                        }
                        style
                    }),
            );
        }
        list = list.push(self.new_subject_input("+ Matéria"));
        let found = self.found();
        let list = column![self.search(), found.unwrap_or_else(|| list.into())].spacing(SPACE_3);
        let day = column![self.due_today(), self.week()].spacing(SPACE_4);
        column![self.panel(list), self.panel(day)]
            .spacing(SPACE_3)
            .into()
    }

    /// Fundo das peças ao lado da página.
    pub(super) fn panel(&self, content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
        card(content, self.theme)
            .padding(INSET_CARD)
            .width(Length::Fill)
            .into()
    }

    fn search(&self) -> Element<'a, Message> {
        self.input(
            "Buscar assunto",
            &self.state.topic_search,
            |text| StudiesMessage::Topic(TopicMessage::Search(text)),
            None,
        )
    }

    /// Resultado da busca no lugar da lista de matérias.
    fn found(&self) -> Option<Element<'a, Message>> {
        if self.state.topic_search.trim().is_empty() {
            return None;
        }
        let matches = self.state.topic_matches();
        let mut list = column![].spacing(SPACE_1);
        if matches.is_empty() {
            list = list.push(self.label("Nenhum assunto com esse nome."));
        }
        for (subject, entry) in matches.into_iter().take(TODAY_PREVIEW * 2) {
            let message = StudiesMessage::SelectTopic(subject.id, entry.title.clone());
            list = list
                .push(self.flat_row(short(&entry.title), message))
                .push(self.label(subject.name.clone()));
        }
        Some(list.into())
    }

    /// Vencidos de todas as matérias, para nada sumir atrás da página aberta.
    fn due_today(&self) -> Element<'a, Message> {
        let queue = self.state.due_queue(self.date);
        let head = tile_heading(
            Icon::RotateCcw,
            CategoryColor::Terracotta,
            "Para hoje",
            Some(queue.len()),
            self.theme,
        );
        let mut list = column![head].spacing(SPACE_2);
        if queue.is_empty() {
            return list.push(self.label("Nada para revisar.")).into();
        }
        let topics = queue.iter().filter_map(|item| match item {
            ReviewItem::Topic(id) => self.state.review_by_id(*id),
            ReviewItem::Card(_) => None,
        });
        for review in topics.take(TODAY_PREVIEW) {
            let message =
                StudiesMessage::SelectTopic(review.subject_id, review.topic_title.clone());
            let subject = self.state.subject_name(&review.subject_id).to_string();
            let category = self.category_of(review.subject_id);
            list = list.push(self.tinted(short(&review.topic_title), subject, category, message));
        }
        let cards = queue
            .iter()
            .filter(|item| matches!(item, ReviewItem::Card(_)))
            .count();
        if cards > 0 {
            let word = if cards == 1 { "cartão" } else { "cartões" };
            list = list.push(self.label(format!("+ {cards} {word}")));
        }
        list.push(self.button(
            "Começar revisão",
            ActionKind::Primary,
            StudiesMessage::StartReview,
        ))
        .into()
    }

    fn category_of(&self, subject_id: EntityId) -> CategoryColor {
        let subject = self.state.subjects.iter().find(|s| s.id == subject_id);
        CategoryColor::from_index(subject.map_or(0, |s| s.color_index))
    }

    /// Bloco pastel com nome e origem, como os compromissos das Tarefas.
    fn tinted(
        &self,
        title: String,
        detail: String,
        category: CategoryColor,
        message: StudiesMessage,
    ) -> Element<'a, Message> {
        let theme = self.theme;
        let face = column![
            shaped_text(
                title,
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                category.solid(theme),
            ),
            shaped_text(
                detail,
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                category.solid(theme),
            ),
        ]
        .spacing(SPACE_1);
        button(face)
            .on_press(self.send(message))
            .padding(INSET_CARD)
            .width(Length::Fill)
            .style(move |_, _| button::Style {
                background: Some(category.chip(theme).into()),
                text_color: category.solid(theme),
                border: Border {
                    radius: RADIUS_CONTROL.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            })
            .into()
    }

    pub(super) fn flat_row(&self, title: String, message: StudiesMessage) -> Element<'a, Message> {
        let theme = self.theme;
        button(shaped_text(
            title,
            theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            theme.text_primary,
        ))
        .on_press(self.send(message))
        .padding(INSET_CHIP)
        .width(Length::Fill)
        .style(move |_, status| theme.subtle_button_style(status))
        .into()
    }

    fn week(&self) -> Element<'a, Message> {
        let total: u32 = week_study_minutes(&self.state.sessions, self.date)
            .iter()
            .sum();
        let goal = u32::from(self.state.weekly_goal_hours) * 60;
        let headline = if goal == 0 {
            format!("Semana · {}", hours(total))
        } else {
            format!(
                "Semana · {} de {}h",
                hours(total),
                self.state.weekly_goal_hours
            )
        };
        let step = |label, delta| {
            self.button(
                label,
                ActionKind::Quiet,
                StudiesMessage::AdjustWeeklyGoal(delta),
            )
        };
        let mut body = column![
            row![
                container(self.label(headline)).width(Length::Fill),
                step("−", -1),
                step("+", 1),
            ]
            .align_y(Alignment::Center)
        ]
        .spacing(SPACE_2);
        if goal > 0 {
            let ratio = f32::from(u16::try_from(total.min(goal)).unwrap_or(u16::MAX))
                / f32::from(u16::try_from(goal).unwrap_or(u16::MAX));
            body = body.push(progress_track(ratio, self.theme.accent, self.theme));
        }
        body.into()
    }

    fn page(
        &self,
        subject: &StudySubject,
        entries: &[SyllabusEntry],
        marked: Option<&SyllabusEntry>,
    ) -> Element<'a, Message> {
        let theme = self.theme;
        let mut body = column![self.page_head(subject, entries)].spacing(SPACE_1);
        if let Some(draft) = &self.state.syllabus_draft {
            body = body.push(self.syllabus_form(draft));
        } else {
            body = body.push(self.composer(subject, entries));
            let mut part = "";
            for entry in entries {
                if entry.part != part {
                    part = &entry.part;
                    body = body.push(space().height(SPACE_3));
                    body = body.push(self.part_head(subject, part, entries));
                }
                let chosen = marked.is_some_and(|m| same_topic(&m.title, &entry.title));
                body = body.push(self.line(subject, entry, chosen));
            }
            if entries.is_empty() {
                body = body.push(space().height(SPACE_2)).push(
                    container(self.label("Os assuntos aparecem aqui, na ordem em que entrarem."))
                        .center_x(Length::Fill),
                );
            }
        }
        card(body, theme)
            .padding([SPACE_4, SPACE_4])
            .width(Length::Fill)
            .into()
    }

    fn page_head(&self, subject: &StudySubject, entries: &[SyllabusEntry]) -> Element<'a, Message> {
        let theme = self.theme;
        let firm = entries.iter().filter(|e| e.level >= FIRM).count();
        let mut facts = vec![if entries.is_empty() {
            "ainda sem assuntos".to_string()
        } else {
            format!("{firm} de {} firmes", entries.len())
        }];
        let left = subject
            .target_minutes
            .saturating_sub(subject.completed_minutes);
        facts.push(format!("faltam {left} min nesta volta"));
        facts.extend(exam_label(subject, self.date));
        let mut actions = row![self.button(
            "▶ Estudar matéria",
            ActionKind::Primary,
            StudiesMessage::StartSubjectFocus(subject.id),
        )]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
        if current_cycle_subject(&self.state.subjects).is_some_and(|s| s.id == subject.id) {
            actions = actions.push(self.button(
                "Pular a vez",
                ActionKind::Quiet,
                StudiesMessage::AdvanceCycleTurn,
            ));
        }
        actions = actions.push(self.button(
            "Editar",
            ActionKind::Quiet,
            StudiesMessage::EditSubject(Some(subject.id)),
        ));
        column![
            self.heading("Sumário"),
            shaped_text(
                subject.name.clone(),
                theme.fs(FONT_SIZE_2XL),
                FONT_SERIF_MEDIUM,
                theme.text_primary,
            ),
            self.label(facts.join(" · ")),
            container(progress_track(
                ratio_of(firm, entries.len()),
                CategoryColor::from_index(subject.color_index).solid(theme),
                theme,
            ))
            .width(Length::Fixed(220.0)),
            actions,
            space().height(SPACE_2),
        ]
        .spacing(SPACE_2)
        .align_x(Alignment::Center)
        .width(Length::Fill)
        .into()
    }

    /// Nome da parte com a marca da matéria e quantos assuntos ela tem.
    fn part_head(
        &self,
        subject: &StudySubject,
        part: &str,
        entries: &[SyllabusEntry],
    ) -> Element<'a, Message> {
        let theme = self.theme;
        let category = CategoryColor::from_index(subject.color_index);
        let count = entries.iter().filter(|e| e.part == part).count();
        row![
            container(space())
                .width(Length::Fixed(4.0))
                .height(Length::Fixed(14.0))
                .style(move |_| filled(category.solid(theme), 2.0)),
            container(shaped_text(
                part.to_string(),
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ))
            .width(Length::Fill),
            badge(
                count.to_string(),
                category.solid(theme),
                category.chip(theme),
                theme
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .into()
    }

    /// Assunto, pontilhado, memória e próxima revisão, como num índice de livro.
    fn line(
        &self,
        subject: &StudySubject,
        entry: &SyllabusEntry,
        chosen: bool,
    ) -> Element<'a, Message> {
        let theme = self.theme;
        let (when, hot) = self.when(entry);
        let category = CategoryColor::from_index(subject.color_index);
        let terracotta = CategoryColor::Terracotta;
        let when: Element<'a, Message> = if hot {
            badge(when, terracotta.solid(theme), terracotta.chip(theme), theme)
        } else {
            shaped_text(when, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted).into()
        };
        let leader = container(
            shaped_text(
                " .".repeat(120),
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                Color {
                    a: 0.4,
                    ..theme.text_muted
                },
            )
            .wrapping(Wrapping::None),
        )
        .width(Length::Fill)
        .clip(true);
        let face = row![
            shaped_text(
                short(&entry.title),
                theme.fs(FONT_SIZE_SM),
                FONT_SERIF_MEDIUM,
                theme.text_primary,
            ),
            leader,
            self.dots(entry.level, category.solid(theme)),
            container(when).align_right(Length::Fixed(76.0)),
        ]
        .spacing(SPACE_3)
        .align_y(Alignment::Center);
        let message = StudiesMessage::SelectTopic(subject.id, entry.title.clone());
        button(face)
            .on_press(self.send(message))
            .padding(INSET_CHIP)
            .width(Length::Fill)
            .style(move |_, status| {
                let mut style = theme.subtle_button_style(status);
                if chosen {
                    style.background = Some(
                        Color {
                            a: 0.45,
                            ..category.chip(theme)
                        }
                        .into(),
                    );
                }
                style
            })
            .into()
    }

    /// Texto da coluna de revisão e se pede atenção hoje.
    pub(super) fn when(&self, entry: &SyllabusEntry) -> (String, bool) {
        let Some(due) = entry.due else {
            return ("não visto".to_string(), false);
        };
        match (due - self.date).num_days() {
            ..=0 => ("hoje".to_string(), true),
            1 => ("amanhã".to_string(), false),
            days => (format!("em {days} dias"), false),
        }
    }

    fn dots(&self, level: u8, color: Color) -> Element<'a, Message> {
        let theme = self.theme;
        let mut line = row![].spacing(3.0);
        for step in 0..5 {
            let full = step < level;
            line = line.push(
                container(space())
                    .width(Length::Fixed(7.0))
                    .height(Length::Fixed(7.0))
                    .style(move |_| container::Style {
                        background: full.then(|| color.into()),
                        border: Border {
                            color: if full { color } else { theme.text_muted },
                            width: 1.0,
                            radius: 4.0.into(),
                        },
                        ..container::Style::default()
                    }),
            );
        }
        line.into()
    }

    /// Cadastro de assuntos: um campo, a parte escolhida e a opção de colar a ementa.
    fn composer(&self, subject: &StudySubject, entries: &[SyllabusEntry]) -> Element<'a, Message> {
        let add = row![
            self.input(
                "Novo assunto (Enter adiciona)",
                &self.state.topic_draft,
                StudiesMessage::TopicDraftChanged,
                Some(StudiesMessage::SubmitTopicDraft),
            ),
            self.button(
                "Adicionar",
                ActionKind::Primary,
                StudiesMessage::SubmitTopicDraft
            ),
            self.button(
                "Colar ementa",
                ActionKind::Quiet,
                StudiesMessage::OpenSyllabus
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
        let mut body = column![add, self.part_picker(subject, entries)].spacing(SPACE_2);
        if let PartChoice::Naming(name) = &self.state.part_choice {
            body = body.push(self.input(
                "Nome da parte nova",
                name,
                StudiesMessage::PartDraftChanged,
                None,
            ));
        }
        body.into()
    }

    /// Fichas com as partes do sumário; a marcada recebe o próximo assunto.
    fn part_picker(
        &self,
        subject: &StudySubject,
        entries: &[SyllabusEntry],
    ) -> Element<'a, Message> {
        let mut parts: Vec<&str> = vec![""];
        for entry in entries {
            if !parts.contains(&entry.part.as_str()) {
                parts.push(&entry.part);
            }
        }
        let target = self.state.target_part(subject.id);
        let naming = matches!(self.state.part_choice, PartChoice::Naming(_));
        let mut chips = row![self.label("Entra em:")]
            .spacing(SPACE_1)
            .align_y(Alignment::Center);
        for part in parts {
            let name = if part.is_empty() { "Sem parte" } else { part };
            let message = StudiesMessage::PickPart(part.to_string());
            chips = chips.push(self.chip(name, !naming && target == part, message));
        }
        chips = chips.push(self.chip("+ parte", naming, StudiesMessage::NewPart));
        chips.wrap().into()
    }

    fn chip(&self, label: &str, chosen: bool, message: StudiesMessage) -> Element<'a, Message> {
        let theme = self.theme;
        button(shaped_text(
            label.to_string(),
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ))
        .on_press(self.send(message))
        .padding(INSET_CHIP)
        .style(move |_, status| theme.soft_pill_button_style(chosen, status))
        .into()
    }

    fn syllabus_form(&self, draft: &'a text_editor::Content) -> Element<'a, Message> {
        let theme = self.theme;
        let map = self.map.clone();
        column![
            self.label("Um assunto por linha. Uma linha como \"Grafos:\" abre a parte Grafos."),
            text_editor(draft)
                .placeholder("Ordenação:\nMerge sort\nQuick sort")
                .on_action(move |action| map(StudiesMessage::SyllabusAction(action)))
                .height(Length::Fixed(220.0))
                .padding(INSET_CARD)
                .size(theme.fs(FONT_SIZE_SM))
                .style(move |_, status| editor_soft_style(theme, status)),
            row![
                self.button(
                    "Adicionar ao sumário",
                    ActionKind::Primary,
                    StudiesMessage::SubmitSyllabus
                ),
                self.button(
                    "Cancelar",
                    ActionKind::Quiet,
                    StudiesMessage::CancelSyllabus
                ),
            ]
            .spacing(SPACE_2),
        ]
        .spacing(SPACE_3)
        .into()
    }
}

fn ratio_of(part: usize, total: usize) -> f32 {
    let value = |n: usize| f32::from(u16::try_from(n).unwrap_or(u16::MAX));
    value(part) / value(total.max(1))
}
