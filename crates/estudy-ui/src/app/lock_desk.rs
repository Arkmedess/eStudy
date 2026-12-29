//! A senha do app e o que ela libera.

use iced::Element;
use iced::widget::stack;

use super::{AppMessage, EstudyApp};
use crate::features::bookshelf::BookshelfMessage;
use crate::features::focus::FocusMessage;
use crate::features::home::HomeMessage;
use crate::features::lock::{LockMessage, LockPrompt, view_lock_dialog, view_lock_screen};
use crate::shell::{top_bar, window_frame};
use estudy_ui_kit::EstudyTheme;

/// Com o app bloqueado passam só a senha, a janela e o que chega sozinho.
pub(super) const fn passes_locked(message: &AppMessage) -> bool {
    matches!(
        message,
        AppMessage::Lock(_)
            | AppMessage::WindowResized(_, _)
            | AppMessage::WindowMinimize
            | AppMessage::WindowToggleMaximize
            | AppMessage::WindowClose
            | AppMessage::WindowBar(_)
            | AppMessage::WindowDrag
            | AppMessage::WindowResize(_)
            | AppMessage::WindowMaximized(_)
            | AppMessage::AnimationTick
            | AppMessage::MinuteTick
            | AppMessage::CheerOver
            | AppMessage::NoticeOver(_)
            | AppMessage::WeatherLoaded(_)
            | AppMessage::Focus(FocusMessage::TickSeconds(_))
            | AppMessage::Home(HomeMessage::SpotifyTrackSynced(_))
            | AppMessage::Bookshelf(
                BookshelfMessage::CoversLoaded(_) | BookshelfMessage::CoverOptionsLoaded { .. }
            )
    )
}

impl EstudyApp {
    pub(super) fn handle_lock_message(&mut self, message: LockMessage) {
        let said = match self.lock.update(message) {
            Some(LockPrompt::AllowWrites) => {
                self.settings_state.agents.may_write = true;
                "Agentes podem criar e mudar itens."
            }
            Some(LockPrompt::RevealValues) => {
                self.finance_state.hidden = false;
                return;
            }
            Some(LockPrompt::Create) => "Senha criada. Ctrl+L bloqueia na hora.",
            Some(LockPrompt::Change) => "Senha trocada.",
            Some(LockPrompt::Remove) => "O app abre sem senha.",
            Some(LockPrompt::Open) | None => return,
        };
        self.status_banner = Some(said.to_string());
    }

    pub(super) fn ask_password(&mut self, prompt: LockPrompt) {
        self.handle_lock_message(LockMessage::Ask(prompt));
    }

    /// Proibir é livre; liberar pede a senha de quem cadastrou uma.
    pub(super) fn set_agent_writes(&mut self, on: bool) {
        if on && self.lock.has_password {
            self.ask_password(LockPrompt::AllowWrites);
        } else {
            self.settings_state.agents.may_write = on;
        }
    }

    pub(super) fn view_locked<'a>(
        &'a self,
        paper: Element<'a, AppMessage>,
        theme: EstudyTheme,
    ) -> Element<'a, AppMessage> {
        stack![
            paper,
            window_frame::view_drag_strip(self.bar_press),
            view_lock_screen(&self.lock, theme).map(AppMessage::Lock),
            top_bar::view_window_controls(theme),
        ]
        .push(self.window_edges())
        .into()
    }

    pub(super) fn lock_layer(&self, theme: EstudyTheme) -> Option<Element<'_, AppMessage>> {
        let prompt = self.lock.prompt?;
        Some(view_lock_dialog(&self.lock, prompt, theme).map(AppMessage::Lock))
    }
}
