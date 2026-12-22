//! Marcador: o assunto aberto, seu placar, suas ligações e o material da matéria.

use estudy_domain::{
    ERROR_CAUSES, StudySubject, StudyTopic, SyllabusEntry, same_topic, split_error_cause,
    topic_score,
};
use estudy_ui_kit::widgets::{pill_chip, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_LG, FONT_SIZE_SM,
    FONT_SIZE_XS, INSET_CARD, INSET_CHIP, Icon, RADIUS_CARD, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{button, column, container, row};
use iced::{Element, Length};

use super::blocks::{Kit, filled, tile_heading, versus};
use super::state::{StudiesMessage, StudiesTab};
use super::today_view::{Today, short};
use super::topics::{RenameDraft, TopicMessage};

impl<'a, Message, F> Today<'a, F>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    /// Ficha do assunto marcado, ligações e material.
    pub(super) fn marker(
        &self,
        subject: &StudySubject,
        marked: Option<&SyllabusEntry>,
    ) -> Element<'a, Message> {
        let mut side = column![].spacing(SPACE_3);
        if let Some(entry) = marked {
            let topic = self.state.topic(subject.id, &entry.title);
            side = side
                .push(self.hero(subject, entry))
                .push(self.panel(self.bookmark(subject, entry)));
            if let Some(score) = topic.and_then(|t| self.score(t)) {
                side = side.push(self.panel(score));
            }
            side = side.push(self.panel(self.links_of(subject, entry, topic)));
        }
        side.push(self.panel(self.material(subject))).into()
    }

    fn topic_button(
        &self,
        label: &'static str,
        kind: ActionKind,
        message: TopicMessage,
    ) -> Element<'a, Message> {
        self.button(label, kind, StudiesMessage::Topic(message))
    }

    /// Destaque escuro com o assunto e a próxima ação, como o "Focar" das Tarefas.
    fn hero(&self, subject: &StudySubject, entry: &SyllabusEntry) -> Element<'a, Message> {
        let theme = self.theme;
        let (when, hot) = self.when(entry);
        let status = match (entry.due, hot) {
            (None, _) => "Ainda não visto".to_string(),
            (Some(_), true) => "Revisar hoje".to_string(),
            (Some(_), false) => format!("Próxima revisão {when}"),
        };
        let study = ("▶ Estudar", StudiesMessage::StartSubjectFocus(subject.id));
        let (first, second) = match entry.review_id {
            Some(id) => {
                let review = StudiesMessage::ReviewTopic(id);
                if hot {
                    (("Revisar", review), study)
                } else {
                    (study, ("Revisar agora", review))
                }
            }
            None => (
                study,
                (
                    "Já estudei",
                    StudiesMessage::MarkTopicSeen(entry.title.clone()),
                ),
            ),
        };
        let action = |(label, message): (&'static str, StudiesMessage)| {
            button(shaped_text(
                label,
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.accent,
            ))
            .on_press(self.send(message))
            .padding(INSET_CHIP)
            .style(move |_, status| theme.pill_button_style(false, status))
        };
        let body = column![
            shaped_text(
                entry.title.clone(),
                theme.fs(FONT_SIZE_LG),
                FONT_SANS_SEMIBOLD,
                theme.on_accent,
            ),
            shaped_text(status, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.on_accent),
            row![action(first), action(second)].spacing(SPACE_2).wrap(),
        ]
        .spacing(SPACE_2);
        container(body)
            .padding(INSET_CARD)
            .width(Length::Fill)
            .style(move |_| filled(theme.accent, RADIUS_CARD))
            .into()
    }

    /// Anotação e ajustes do assunto.
    fn bookmark(&self, subject: &StudySubject, entry: &SyllabusEntry) -> Element<'a, Message> {
        if let Some(draft) = &self.state.rename
            && same_topic(&draft.from, &entry.title)
        {
            return self.rename_form(draft);
        }
        let title = entry.title.clone();
        let note = self.input(
            "Anotação sobre este assunto",
            self.state.topic_note(subject.id, &entry.title),
            move |note| StudiesMessage::TopicNoteChanged(title.clone(), note),
            None,
        );
        let title = || entry.title.clone();
        column![
            self.title(Icon::Pencil, CategoryColor::Ochre, "Anotação"),
            note,
            row![
                self.topic_button("↑", ActionKind::Quiet, TopicMessage::Move(title(), -1)),
                self.topic_button("↓", ActionKind::Quiet, TopicMessage::Move(title(), 1)),
                self.topic_button(
                    "Renomear",
                    ActionKind::Quiet,
                    TopicMessage::OpenRename(title())
                ),
                self.button(
                    "Tirar",
                    ActionKind::Quiet,
                    StudiesMessage::RemoveTopic(title()),
                ),
            ]
            .spacing(SPACE_1)
            .wrap(),
        ]
        .spacing(SPACE_2)
        .into()
    }

    fn title(
        &self,
        icon: Icon,
        category: CategoryColor,
        title: &'static str,
    ) -> Element<'a, Message> {
        tile_heading(icon, category, title, None, self.theme)
    }

    fn rename_form(&self, draft: &RenameDraft) -> Element<'a, Message> {
        let submit = StudiesMessage::Topic(TopicMessage::SubmitRename);
        column![
            self.heading("Renomear"),
            self.input(
                "Nome",
                &draft.name,
                |text| StudiesMessage::Topic(TopicMessage::RenameName(text)),
                Some(submit.clone()),
            ),
            self.input(
                "Parte (opcional)",
                &draft.part,
                |text| StudiesMessage::Topic(TopicMessage::RenamePart(text)),
                Some(submit),
            ),
            row![
                self.topic_button("Salvar", ActionKind::Primary, TopicMessage::SubmitRename),
                self.topic_button("Cancelar", ActionKind::Quiet, TopicMessage::CancelRename),
            ]
            .spacing(SPACE_2),
        ]
        .spacing(SPACE_2)
        .into()
    }

    /// Acertos e erros do assunto; sem nada registrado, não ocupa espaço.
    fn score(&self, topic: &StudyTopic) -> Option<Element<'a, Message>> {
        let (right, total) = topic_score(topic.id, &self.state.sessions);
        let reviews = topic.recalled + topic.forgot;
        let causes = ERROR_CAUSES.iter().filter_map(|cause| {
            let errors = self.state.error_notes.iter();
            let count = errors
                .filter(|e| topic.error_ids.contains(&e.id))
                .filter(|e| split_error_cause(&e.mistake_reason).0 == Some(*cause))
                .count();
            (count > 0).then(|| format!("{cause} {count}"))
        });
        let causes: Vec<String> = causes.collect();
        if total == 0 && reviews == 0 && causes.is_empty() {
            return None;
        }
        let head = self.title(Icon::BarChart3, CategoryColor::Slate, "Acertos e erros");
        let mut body = column![head].spacing(SPACE_2);
        if total > 0 {
            body = body
                .push(versus(right, total - right.min(total), self.theme))
                .push(self.label(format!(
                    "Questões: acertos {right} · erros {}",
                    total.saturating_sub(right)
                )));
        }
        if reviews > 0 {
            body = body
                .push(versus(topic.recalled, topic.forgot, self.theme))
                .push(self.label(format!(
                    "Revisões: lembrou {} · esqueceu {}",
                    topic.recalled, topic.forgot
                )));
        }
        if !causes.is_empty() {
            body = body.push(self.label(format!("Causas: {}", causes.join(" · "))));
        }
        Some(body.into())
    }

    /// Cartões, erros e notas do assunto, como as ligações do Segundo Cérebro.
    fn links_of(
        &self,
        subject: &StudySubject,
        entry: &SyllabusEntry,
        topic: Option<&StudyTopic>,
    ) -> Element<'a, Message> {
        let linking = self.state.linking.as_deref() == Some(entry.title.as_str());
        let title = entry.title.clone();
        let head = self.title(Icon::Brain, CategoryColor::Sage, "Ligados");
        let mut body = column![head].spacing(SPACE_2);
        let cards = self.state.flashcards.iter();
        for card in cards.filter(|f| f.subject_id == subject.id) {
            let linked = topic.is_some_and(|t| t.card_ids.contains(&card.id));
            let toggle = TopicMessage::ToggleCard(title.clone(), card.id);
            let open = StudiesMessage::SetTab(StudiesTab::Flashcards);
            body = body.extend(self.link_row(
                "Cartão",
                &card.front_md,
                (linking, linked),
                toggle,
                open,
            ));
        }
        let errors = self.state.error_notes.iter();
        for error in errors.filter(|e| e.subject_id == subject.id) {
            let linked = topic.is_some_and(|t| t.error_ids.contains(&error.id));
            let toggle = TopicMessage::ToggleError(title.clone(), error.id);
            let open = StudiesMessage::SetTab(StudiesTab::ErrorNotebook);
            let name = &error.question_summary;
            body = body.extend(self.link_row("Erro", name, (linking, linked), toggle, open));
        }
        for note in &self.links.notes {
            let cited = note.cites.iter().any(|name| same_topic(name, &title));
            let linked = cited || topic.is_some_and(|t| t.note_ids.contains(&note.id));
            let toggle = TopicMessage::ToggleNote(title.clone(), note.id);
            let open = StudiesMessage::Topic(TopicMessage::OpenNote(note.id));
            body = body.extend(self.link_row("Nota", &note.title, (linking, linked), toggle, open));
        }
        let create = StudiesMessage::Topic(TopicMessage::CreateCard(title.clone()));
        body = body.push(self.input(
            "+ Cartão: pergunta ; resposta",
            &self.state.card_draft,
            |text| StudiesMessage::Topic(TopicMessage::CardDraft(text)),
            Some(create),
        ));
        let pick = if linking {
            "Pronto"
        } else {
            "Ligar existentes"
        };
        body.push(
            row![
                self.topic_button(
                    pick,
                    ActionKind::Secondary,
                    TopicMessage::ToggleLinks(title.clone())
                ),
                self.topic_button("+ Nota", ActionKind::Quiet, TopicMessage::CreateNote(title)),
            ]
            .spacing(SPACE_2),
        )
        .into()
    }

    /// Ligado: abre ao clicar. Escolhendo: clicar liga e desliga.
    fn link_row(
        &self,
        kind: &'static str,
        name: &str,
        (linking, linked): (bool, bool),
        toggle: TopicMessage,
        open: StudiesMessage,
    ) -> Option<Element<'a, Message>> {
        let label = format!("{kind} · {}", short(name));
        if linking {
            return Some(pill_chip(
                label,
                None,
                linked.then_some(Icon::Check),
                linked,
                self.send(StudiesMessage::Topic(toggle)),
                self.theme,
            ));
        }
        linked.then(|| self.flat_row(label, open))
    }

    fn material(&self, subject: &StudySubject) -> Element<'a, Message> {
        let kit = Kit::new(0.0, self.theme, self.map.clone());
        let books = self.links.books.iter();
        let books = books.filter(|b| subject.book_ids.contains(&b.id));
        let tasks = self.links.tasks.iter();
        let tasks = tasks.filter(|t| !t.done && subject.task_ids.contains(&t.id));
        let head = self.title(Icon::BookOpen, CategoryColor::Lavender, "Material");
        let mut list = column![head].spacing(SPACE_2);
        let mut any = false;
        for item in books.chain(tasks) {
            any = true;
            list = list.push(self.label(short(&item.title)));
        }
        if !any {
            list = list.push(self.label("Ligue livros e tarefas em Editar."));
        }
        list.push(
            row![
                kit.button(
                    "Cartões",
                    ActionKind::Quiet,
                    StudiesMessage::SetTab(StudiesTab::Flashcards)
                ),
                kit.button(
                    "Erros",
                    ActionKind::Quiet,
                    StudiesMessage::SetTab(StudiesTab::ErrorNotebook)
                ),
            ]
            .spacing(SPACE_2),
        )
        .width(Length::Fill)
        .into()
    }
}
