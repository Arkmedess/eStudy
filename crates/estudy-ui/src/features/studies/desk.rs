//! Aba **Hoje**: o que fazer agora, em três passos, e o que vem depois.

use estudy_domain::{StudySubject, current_cycle_subject, week_study_minutes};
use estudy_ui_kit::widgets::{card, icon_svg, progress_track, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_LG, FONT_SIZE_SM,
    FONT_SIZE_XS, INSET_BLOCK, INSET_CARD, INSET_CHIP, Icon, RADIUS_CARD, SPACE_1, SPACE_2,
    SPACE_3, SPACE_4, action_button,
};
use iced::widget::{Column, button, column, container, row, space};
use iced::{Alignment, Border, Element, Length};

use super::blocks::{Kit, badge, filled, hours, tile_heading};
use super::notebook_view::spine;
use super::state::{StudiesMessage, StudiesTab};
use super::syllabus_view::FIRM;
use super::today::ReviewItem;
use super::today_view::{Today, exam_label, short};

/// Abaixo disto a coluna da semana desce para o fim.
const WITH_SIDE: f32 = 1080.0;
/// Abaixo disto os passos e as matérias empilham.
const SIDE_BY_SIDE: f32 = 760.0;
const SIDE_WIDTH: f32 = 320.0;
/// Os três passos têm a mesma altura, com o botão no mesmo lugar.
const STEP_HEIGHT: f32 = 184.0;
/// Itens da fila que aparecem antes do "e mais N".
const QUEUE_PREVIEW: usize = 5;

/// Um dos três passos do dia.
struct Step {
    icon: Icon,
    order: &'static str,
    title: String,
    detail: String,
    action: Option<(&'static str, StudiesMessage)>,
    other: Option<(&'static str, StudiesMessage)>,
    /// O próximo a fazer, que ganha o destaque.
    next: bool,
}

/// Quantos assuntos e cartões há na fila e o tempo que costumam levar.
pub(super) fn queue_summary(queue: &[ReviewItem]) -> String {
    let cards = queue
        .iter()
        .filter(|item| matches!(item, ReviewItem::Card(_)))
        .count();
    let topics = queue.len() - cards;
    let count = |n: usize, one: &str, many: &str| match n {
        0 => None,
        1 => Some(format!("1 {one}")),
        _ => Some(format!("{n} {many}")),
    };
    let parts: Vec<String> = [
        count(topics, "assunto", "assuntos"),
        count(cards, "cartão", "cartões"),
    ]
    .into_iter()
    .flatten()
    .collect();
    // Dois minutos para explicar um assunto, meio para virar um cartão.
    let minutes = topics * 2 + cards.div_ceil(2);
    format!("{}, uns {minutes} min", parts.join(" e "))
}

impl<'a, Message, F> Today<'a, F>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    /// Passos do dia, fila, matérias e a semana ao lado.
    pub(super) fn desk(
        &self,
        content_width: f32,
        details: Option<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let kit = Kit::new(content_width, self.theme, self.map.clone());
        let queue = self.state.due_queue(self.date);
        let wide = content_width >= SIDE_BY_SIDE;
        let mut steps: Vec<Element<'a, Message>> = Vec::new();
        for step in self.steps(&queue) {
            steps.push(self.step(step));
        }
        let steps: Element<'a, Message> = if wide {
            row(steps).spacing(SPACE_3).into()
        } else {
            column(steps).spacing(SPACE_3).into()
        };
        let main = column![steps, self.queue_card(&queue), self.shelf_card(wide)]
            .spacing(SPACE_3)
            .width(Length::Fill);
        let side = column![]
            .push(details)
            .push(self.week_card(&kit))
            .push(kit.forecast(self.state, self.date))
            .spacing(SPACE_3);
        if content_width >= WITH_SIDE {
            row![main, side.width(Length::Fixed(SIDE_WIDTH))]
                .spacing(SPACE_3)
                .into()
        } else {
            column![main, side.width(Length::Fill)]
                .spacing(SPACE_3)
                .into()
        }
    }

    fn steps(&self, queue: &[ReviewItem]) -> Vec<Step> {
        let review = if queue.is_empty() {
            Step {
                icon: Icon::Check,
                order: "1. Relembrar",
                title: "Revisões em dia".to_string(),
                detail: "Nada vence hoje.".to_string(),
                action: None,
                other: None,
                next: false,
            }
        } else {
            Step {
                icon: Icon::RotateCcw,
                order: "1. Relembrar",
                title: match queue.len() {
                    1 => "Revisar 1 item".to_string(),
                    n => format!("Revisar {n} itens"),
                },
                detail: queue_summary(queue),
                action: Some(("Começar revisão", StudiesMessage::StartReview)),
                other: None,
                next: true,
            }
        };
        let mut steps = vec![review];
        if let Some(subject) = current_cycle_subject(&self.state.subjects) {
            steps.push(self.study_step(subject, queue.is_empty()));
        }
        steps.push(Step {
            icon: Icon::Pencil,
            order: "3. Guardar",
            title: "O que ficou de hoje?".to_string(),
            detail: "Uma ou duas frases bastam.".to_string(),
            action: Some(("Abrir o diário", StudiesMessage::SetTab(StudiesTab::Days))),
            other: None,
            next: false,
        });
        steps
    }

    fn study_step(&self, subject: &StudySubject, next: bool) -> Step {
        let entries = self.state.syllabus_of(subject.id);
        let topic = entries.iter().find(|entry| entry.level < FIRM);
        let left = subject
            .target_minutes
            .saturating_sub(subject.completed_minutes);
        let left = format!("faltam {} nesta volta", hours(u32::from(left)));
        Step {
            icon: Icon::GraduationCap,
            order: "2. Estudar",
            title: subject.name.clone(),
            detail: topic.map_or_else(
                || left.clone(),
                |entry| format!("{}, {left}", short(&entry.title)),
            ),
            action: Some(("Estudar", StudiesMessage::StartSubjectFocus(subject.id))),
            other: (self.state.subjects.len() > 1)
                .then_some(("Pular a vez", StudiesMessage::AdvanceCycleTurn)),
            next,
        }
    }

    fn step(&self, step: Step) -> Element<'a, Message> {
        let theme = self.theme;
        let (ink, soft) = if step.next {
            (theme.on_accent, theme.on_accent)
        } else {
            (theme.text_primary, theme.text_muted)
        };
        let head = row![
            icon_svg(step.icon, 16.0, soft),
            shaped_text(step.order, theme.fs(FONT_SIZE_XS), FONT_SANS_SEMIBOLD, soft),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
        let mut actions = row![].spacing(SPACE_2).align_y(Alignment::Center);
        if let Some((label, message)) = step.action {
            actions = actions.push(self.step_button(label, message));
        }
        if let Some((label, message)) = step.other {
            actions = actions.push(self.plain(label, ink, message));
        }
        let face = column![
            head,
            shaped_text(
                step.title,
                theme.title_size(FONT_SIZE_LG),
                theme.title_font(),
                ink,
            ),
            shaped_text(step.detail, theme.fs(FONT_SIZE_XS), FONT_SANS, soft),
            space().height(Length::Fill),
            actions,
        ]
        .spacing(SPACE_2);
        let background = if step.next { theme.accent } else { theme.card };
        container(face)
            .padding(INSET_BLOCK)
            .width(Length::Fill)
            .height(Length::Fixed(theme.fs(STEP_HEIGHT)))
            .style(move |_| filled(background, RADIUS_CARD))
            .into()
    }

    /// Botão claro, igual no passo em destaque e nos outros.
    fn step_button(&self, label: &'static str, message: StudiesMessage) -> Element<'a, Message> {
        let theme = self.theme;
        button(shaped_text(
            label,
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_SEMIBOLD,
            theme.accent,
        ))
        .on_press(self.send(message))
        .padding(INSET_CHIP)
        .style(move |_, status| theme.pill_button_style(false, status))
        .into()
    }

    /// Botão só de texto, legível também sobre o passo em destaque.
    fn plain(
        &self,
        label: &'static str,
        ink: iced::Color,
        message: StudiesMessage,
    ) -> Element<'a, Message> {
        button(shaped_text(
            label,
            self.theme.fs(FONT_SIZE_SM),
            FONT_SANS,
            ink,
        ))
        .on_press(self.send(message))
        .padding(INSET_CHIP)
        .style(move |_, status| button::Style {
            background: None,
            text_color: ink,
            border: Border {
                color: ink,
                width: if status == button::Status::Hovered {
                    1.0
                } else {
                    0.0
                },
                radius: RADIUS_CARD.into(),
            },
            ..button::Style::default()
        })
        .into()
    }

    /// A fila numa lista só, do mais atrasado ao de hoje.
    fn queue_card(&self, queue: &[ReviewItem]) -> Option<Element<'a, Message>> {
        if queue.is_empty() {
            return None;
        }
        let mut list = column![tile_heading(
            Icon::RotateCcw,
            CategoryColor::Terracotta,
            "Fila de hoje",
            Some(queue.len()),
            self.theme,
        )]
        .spacing(SPACE_1);
        for item in queue.iter().take(QUEUE_PREVIEW) {
            list = list.push(self.queue_row(*item));
        }
        if queue.len() > QUEUE_PREVIEW {
            list = list.push(self.label(format!("e mais {}", queue.len() - QUEUE_PREVIEW)));
        }
        Some(self.panel(list))
    }

    fn queue_row(&self, item: ReviewItem) -> Option<Element<'a, Message>> {
        let theme = self.theme;
        let (title, detail, subject_id) = self.item_facts(item)?;
        let (message, action) = match item {
            ReviewItem::Topic(id) => (
                StudiesMessage::SelectTopic(subject_id, title.clone()),
                Some(StudiesMessage::ReviewTopic(id)),
            ),
            ReviewItem::Card(_) => (StudiesMessage::SetTab(StudiesTab::Flashcards), None),
        };
        let face = row![
            spine(self.category_of(subject_id).solid(theme)),
            column![
                shaped_text(title, theme.fs(FONT_SIZE_SM), FONT_SANS, theme.text_primary),
                self.label(detail),
            ]
            .width(Length::Fill),
        ]
        .spacing(SPACE_3)
        .align_y(Alignment::Center);
        let open = button(face)
            .on_press(self.send(message))
            .padding(INSET_CHIP)
            .width(Length::Fill)
            .style(move |_, status| theme.subtle_button_style(status));
        let action = action.map(|message| {
            action_button(
                "Revisar",
                None,
                ActionKind::Quiet,
                self.send(message),
                theme,
            )
        });
        Some(
            row![open]
                .push(action)
                .spacing(SPACE_2)
                .align_y(Alignment::Center)
                .into(),
        )
    }

    /// Matérias com o que falta em cada uma; tocar abre o caderno.
    fn shelf_card(&self, wide: bool) -> Element<'a, Message> {
        let turn = current_cycle_subject(&self.state.subjects).map(|s| s.id);
        let mut body = column![tile_heading(
            Icon::GraduationCap,
            CategoryColor::Ochre,
            "Matérias",
            Some(self.state.subjects.len()),
            self.theme,
        )]
        .spacing(SPACE_3);
        for pair in self.state.subjects.chunks(if wide { 2 } else { 1 }) {
            let mut line = row![].spacing(SPACE_3);
            for subject in pair {
                line = line.push(self.subject_tile(subject, turn == Some(subject.id)));
            }
            if wide && pair.len() == 1 {
                line = line.push(space().width(Length::Fill));
            }
            body = body.push(line);
        }
        body = body.push(self.new_subject_input("Nova matéria"));
        self.panel(body)
    }

    fn subject_tile(&self, subject: &StudySubject, turn: bool) -> Element<'a, Message> {
        let theme = self.theme;
        let color = CategoryColor::from_index(subject.color_index).solid(theme);
        let entries = self.state.syllabus_of(subject.id);
        let firm = entries.iter().filter(|e| e.level >= FIRM).count();
        let mut facts = vec![format!(
            "{} de {}",
            hours(u32::from(subject.completed_minutes)),
            hours(u32::from(subject.target_minutes))
        )];
        if !entries.is_empty() {
            facts.push(format!("{firm} de {} firmes", entries.len()));
        }
        facts.extend(exam_label(subject, self.date));
        let mut head = row![
            spine(color),
            container(shaped_text(
                subject.name.clone(),
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ))
            .width(Length::Fill),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
        if turn {
            head = head.push(badge(
                "da vez".to_string(),
                theme.on_accent,
                theme.accent,
                theme,
            ));
        }
        let face: Column<'a, Message> = column![
            head,
            progress_track(f32::from(subject.progress_pct()) / 100.0, color, theme),
            self.label(facts.join(" · ")),
        ]
        .spacing(SPACE_2);
        button(face)
            .on_press(self.send(StudiesMessage::SelectSubject(subject.id)))
            .padding(INSET_CARD)
            .width(Length::Fill)
            .style(move |_, status| theme.ghost_button_style(status))
            .into()
    }

    /// Minutos de cada dia da semana e a meta.
    fn week_card(&self, kit: &Kit<F>) -> Element<'a, Message> {
        let minutes = week_study_minutes(&self.state.sessions, self.date);
        let labels = ["S", "T", "Q", "Q", "S", "S", "D"];
        let bars = kit.columns(&minutes, labels.map(str::to_string).to_vec());
        card(column![self.week(), bars].spacing(SPACE_4), self.theme)
            .padding(INSET_CARD)
            .width(Length::Fill)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::queue_summary;
    use crate::features::studies::ReviewItem;
    use estudy_domain::EntityId;

    #[test]
    fn the_queue_tells_what_it_holds_and_how_long_it_takes() {
        let topic = ReviewItem::Topic(EntityId::new_v7());
        let card = ReviewItem::Card(EntityId::new_v7());
        assert_eq!(queue_summary(&[topic]), "1 assunto, uns 2 min");
        assert_eq!(
            queue_summary(&[topic, topic, card]),
            "2 assuntos e 1 cartão, uns 5 min"
        );
        assert_eq!(queue_summary(&[card, card]), "2 cartões, uns 1 min");
    }
}
