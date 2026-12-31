//! O que liga a página do dia aos outros módulos.

use std::cmp::Reverse;

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use estudy_domain::{ProgressUnit, TaskStatus};
use estudy_ui_kit::widgets::shaped_text;
use estudy_ui_kit::{
    ActionKind, CategoryColor, EstudyTheme, FONT_SANS, FONT_SIZE_XS, Icon, SPACE_2, action_button,
};
use iced::widget::{container, row};
use iced::{Alignment, Element, Length};

use super::{AppMessage, EstudyApp};
use crate::command_palette::AppRoute;
use crate::features::days::{
    DayFact, DayPage, DaysMessage, DaysProps, TouchedNote, view_days, view_days_actions,
};
use crate::features::home::day_plan::wall_minute;
use crate::features::rituals::{Invite, RitualMessage};
use crate::features::second_brain::{BrainEditorTab, SecondBrainMessage, view_note_body};
use crate::features::studies::{DaysSlot, StudiesMessage, StudiesTab};
use crate::shared::month_name_pt;

impl EstudyApp {
    pub(super) fn handle_days_message(&mut self, message: DaysMessage) {
        if let DaysMessage::OpenNote(id) = message {
            return self.open_note_in_notebook(id);
        }
        self.days_state
            .update(message, self.clock.now().date_naive());
    }

    pub(super) fn on_day_page(&self) -> bool {
        self.route == AppRoute::Studies && self.studies_state.active_tab == StudiesTab::Days
    }

    /// Abre a página da data, venha de onde vier.
    pub(super) fn open_day(&mut self, day: NaiveDate) {
        let now = self.clock.now();
        self.route = AppRoute::Studies;
        self.studies_state
            .update(StudiesMessage::SetTab(StudiesTab::Days), now);
        self.days_state
            .update(DaysMessage::Open(day), now.date_naive());
    }

    /// Mantém no editor a página do dia escolhido.
    pub(super) fn sync_day_page(&mut self) {
        let now = self.clock.now();
        let day = self.days_state.day(now.date_naive());
        let open = self.second_brain_state.selected_note();
        if open.and_then(|note| note.day) != Some(day) {
            self.tasks_from_note();
            self.second_brain_state.open_day(day, day_title(day), now);
        }
    }

    /// Cabeçalho e corpo da aba `Dias`.
    pub(super) fn day_slot(
        &self,
        content_width: f32,
        theme: EstudyTheme,
    ) -> DaysSlot<'_, AppMessage> {
        let today = self.clock.now().date_naive();
        let day = self.days_state.day(today);
        let props = DaysProps {
            state: &self.days_state,
            today,
            pages: self.day_pages(),
            facts: self.day_facts(day),
            touched: self.notes_touched_on(day),
            body: view_note_body(
                &self.second_brain_state,
                self.link_names(),
                theme,
                AppMessage::SecondBrain,
            ),
            footer: self.day_footer(theme),
            content_width,
        };
        DaysSlot {
            actions: view_days_actions(&self.days_state, content_width, theme, AppMessage::Days),
            body: view_days(props, theme, AppMessage::Days),
        }
    }

    fn day_footer(&self, theme: EstudyTheme) -> Element<'_, AppMessage> {
        let writing = self.second_brain_state.editor_tab == BrainEditorTab::Write;
        let hint = shaped_text(
            "Escreva o que quiser. Nada aqui é obrigatório.",
            theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            theme.text_muted,
        );
        let done = writing.then(|| {
            action_button(
                "Pronto",
                Some(Icon::Check),
                ActionKind::Secondary,
                AppMessage::SecondBrain(SecondBrainMessage::SetEditorTab(BrainEditorTab::Preview)),
                theme,
            )
        });
        let today = self.clock.now().date_naive();
        let close = (self.days_state.day(today) == today).then(|| {
            action_button(
                "Fechar o dia",
                Some(Icon::Moon),
                ActionKind::Secondary,
                AppMessage::Ritual(RitualMessage::Accept(Invite::CloseDay)),
                theme,
            )
        });
        row![container(hint).width(Length::Fill)]
            .extend(done)
            .extend(close)
            .spacing(SPACE_2)
            .align_y(Alignment::Center)
            .into()
    }

    /// Dias com texto, do mais novo para o mais antigo.
    fn day_pages(&self) -> Vec<DayPage> {
        let notes = self.second_brain_state.notes.iter();
        let mut pages: Vec<_> = notes
            .filter(|note| !note.body_md.trim().is_empty())
            .filter_map(|note| {
                Some(DayPage {
                    day: note.day?,
                    body: note.body_md.clone(),
                })
            })
            .collect();
        pages.sort_by_key(|page| Reverse(page.day));
        pages
    }

    fn notes_touched_on(&self, day: NaiveDate) -> Vec<TouchedNote> {
        let notes = self.second_brain_state.notes.iter();
        notes
            .filter(|note| note.day.is_none() && note.updated_at.date_naive() == day)
            .map(|note| {
                let topics = &self.studies_state.topics;
                let owner = topics.iter().find(|t| t.note_ids.contains(&note.id));
                TouchedNote {
                    id: note.id,
                    title: note.title.clone(),
                    place: owner.map_or_else(
                        || "Solta".to_string(),
                        |topic| {
                            self.studies_state
                                .subject_name(&topic.subject_id)
                                .to_string()
                        },
                    ),
                }
            })
            .collect()
    }

    /// Tudo o que os módulos registraram no dia, em ordem de hora.
    #[must_use]
    pub fn day_facts(&self, day: NaiveDate) -> Vec<DayFact> {
        let mut facts = self.focus_facts(day);
        facts.extend(self.study_facts(day));
        facts.extend(self.reading_facts(day));
        for task in &self.projects_state.tasks {
            if task.status == TaskStatus::Done
                && let Some(minute) = minute_on(task.updated_at, day)
            {
                facts.push(fact(
                    Some(minute),
                    CategoryColor::Terracotta,
                    format!("Terminou “{}”", task.title),
                ));
            }
        }
        for habit in &self.habits_state.habits {
            if habit.is_done_on(day) {
                facts.push(fact(
                    None,
                    CategoryColor::Sage,
                    format!("Marcou {}", habit.title),
                ));
            }
        }
        facts.sort_by_key(|fact| fact.minute.unwrap_or(u32::MAX));
        facts
    }

    fn focus_facts(&self, day: NaiveDate) -> Vec<DayFact> {
        let blocks = self.garden_state.blocks.iter();
        blocks
            .filter(|block| block.minutes > 0)
            .filter_map(|block| {
                let minute = minute_on(block.started_at, day)?;
                let about = block
                    .title
                    .as_ref()
                    .map_or_else(String::new, |title| format!(" em {title}"));
                let text = format!("Focou {} min{about}", block.minutes);
                Some(fact(Some(minute), CategoryColor::Ochre, text))
            })
            .collect()
    }

    /// Estudo registrado à mão, revisões e cartões; o que veio do Foco já está nos blocos.
    fn study_facts(&self, day: NaiveDate) -> Vec<DayFact> {
        let studies = &self.studies_state;
        let mut facts = Vec::new();
        for session in studies.sessions.iter().filter(|s| s.session_date == day) {
            if self.garden_state.blocks.iter().any(|b| b.id == session.id) {
                continue;
            }
            let text = format!(
                "Estudou {} min de {}",
                session.duration_minutes,
                studies.subject_name(&session.subject_id)
            );
            facts.push(fact(None, CategoryColor::Ochre, text));
        }
        for review in &studies.reviews {
            if let Some(minute) = review.completed_at.and_then(|at| minute_on(at, day)) {
                let text = format!("Revisou {}", review.topic_title);
                facts.push(fact(Some(minute), CategoryColor::Ochre, text));
            }
        }
        // O cartão só guarda a última resposta, então o número vale para o dia corrente.
        let cards = studies.flashcards.iter().filter(|card| {
            card.last_rating.is_some()
                && card.due_date - Duration::days(i64::from(card.interval_days)) == day
        });
        let answered = cards.count();
        if answered > 0 && day == self.clock.now().date_naive() {
            let unit = if answered == 1 { "cartão" } else { "cartões" };
            let text = format!("Revisou {answered} {unit}");
            facts.push(fact(None, CategoryColor::Ochre, text));
        }
        facts
    }

    /// Leitura do dia somada por livro: a hora dos registros não é guardada.
    fn reading_facts(&self, day: NaiveDate) -> Vec<DayFact> {
        let library = &self.bookshelf_state;
        let entries: Vec<_> = library
            .logs
            .iter()
            .filter(|log| log.logged_at.date_naive() == day && log.delta_units > 0)
            .collect();
        library
            .books
            .iter()
            .filter_map(|book| {
                let mine = entries.iter().filter(|entry| entry.book_id == book.id);
                let read: i32 = mine.map(|entry| entry.delta_units).sum();
                let amount = match (book.progress_unit, read) {
                    (_, ..=0) => return None,
                    (ProgressUnit::Pages, 1) => "1 página".to_string(),
                    (ProgressUnit::Pages, n) => format!("{n} páginas"),
                    (ProgressUnit::Percent, n) => format!("{n}%"),
                    (ProgressUnit::Minutes, n) => format!("{n} min"),
                    (ProgressUnit::Chapters, 1) => "1 capítulo".to_string(),
                    (ProgressUnit::Chapters, n) => format!("{n} capítulos"),
                };
                let text = format!("Leu {amount} de {}", book.title);
                Some(fact(None, CategoryColor::Lavender, text))
            })
            .collect()
    }
}

/// Título guardado da página: com o ano, para `[[23 de dezembro de 2026]]` achar uma só.
pub(super) fn day_title(day: NaiveDate) -> String {
    format!(
        "{} de {} de {}",
        day.day(),
        month_name_pt(day.month()),
        day.year()
    )
}

fn minute_on(at: DateTime<Utc>, day: NaiveDate) -> Option<u32> {
    (at.date_naive() == day).then(|| u32::from(wall_minute(at)))
}

const fn fact(minute: Option<u32>, color: CategoryColor, text: String) -> DayFact {
    DayFact {
        minute,
        color,
        text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::home::state::{HomeDashboardData, HomeLoadState, HomeMessage};
    use crate::shared::day_view::EarlierHours;
    use estudy_domain::SystemClock;
    use std::sync::Arc;

    #[test]
    fn the_hours_already_gone_fold_again_when_leaving_home() {
        let mut app = EstudyApp::new(
            Arc::new(SystemClock),
            HomeLoadState::Ready(Box::new(HomeDashboardData::empty("Ana"))),
        );
        app.update(AppMessage::Home(HomeMessage::ToggleEarlier));
        assert_eq!(app.earlier_hours, EarlierHours::Shown);
        app.update(AppMessage::Home(HomeMessage::ToggleEarlier));
        assert_eq!(app.earlier_hours, EarlierHours::Folded);

        app.update(AppMessage::Home(HomeMessage::ToggleEarlier));
        app.update(AppMessage::Navigate(AppRoute::Projects));
        assert_eq!(app.earlier_hours, EarlierHours::Folded);
    }
}
