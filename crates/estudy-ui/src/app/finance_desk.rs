//! Finanças vistas do app: o olho com senha, o desfazer e o resumo da Início.

use iced::{Element, Size};

use super::{AppMessage, EstudyApp, UndoAction};
use crate::features::finance::{FinanceMessage, FinanceTab, view_finance};
use crate::features::home::HomeMoney;
use crate::features::lock::LockPrompt;
use estudy_ui_kit::EstudyTheme;

impl EstudyApp {
    pub(super) fn handle_finance_message(&mut self, message: FinanceMessage) {
        // Esconder é livre; mostrar pede a senha de quem cadastrou uma.
        let revealing = message == FinanceMessage::ToggleValues && self.finance_state.hidden;
        if revealing && self.lock.has_password {
            self.ask_password(LockPrompt::RevealValues);
            return;
        }
        let today = self.clock.now().date_naive();
        if let Some(removed) = self.finance_state.update(message, today) {
            self.status_banner = Some(removed.notice);
            self.undo_action = Some(UndoAction::RestoreMoney(removed.undo));
        }
    }

    /// `Esc` fecha a ficha do lançamento.
    pub(super) fn close_money_draft(&mut self) -> bool {
        let open = self.route == crate::AppRoute::Finance
            && self.finance_state.tab == FinanceTab::Ledger
            && self.finance_state.draft.is_some();
        if open {
            self.finance_state.draft = None;
        }
        open
    }

    pub(super) fn home_money(&self) -> Option<HomeMoney> {
        let glance = self.finance_state.glance(self.clock.now().date_naive())?;
        Some(HomeMoney {
            free: glance.free,
            note: glance.note,
            used: glance.used,
            next: glance.next,
            hidden: self.finance_state.hidden,
        })
    }

    pub(super) fn view_finance_route(
        &self,
        content_width: f32,
        theme: EstudyTheme,
    ) -> Element<'_, AppMessage> {
        let today = self.clock.now().date_naive();
        let size = Size::new(content_width, self.window_size.1);
        view_finance(&self.finance_state, today, size, theme).map(AppMessage::Finance)
    }
}
